//! Public manual-input contract. Never pumps downloads or starts external processes.
use yttraydl::url_detect::{
    parse_batch_input, BatchInputError, MAX_BATCH_BYTES, MAX_BATCH_URLS, MAX_BATCH_URL_BYTES,
};

#[test]
fn mixed_paste_preserves_first_spelling_order_and_invalid_lines_for_correction() {
    let input = "HTTPS://Example.Invalid:443/first#chapter\r\n  fix this café link  \r\nhttps://example.invalid/first\r\nhttps://second.invalid/watch?id=2\r\nftp://unsupported.invalid/video\r\nhttps:///missing-host\r\n";
    let unchanged = input.to_owned();
    let parsed = parse_batch_input(input).unwrap();
    assert_eq!(
        parsed.urls,
        [
            "HTTPS://Example.Invalid:443/first#chapter",
            "https://second.invalid/watch?id=2"
        ]
    );
    assert_eq!(parsed.duplicate_count, 1);
    assert_eq!(parsed.invalid_line_count, 3);
    assert_eq!(
        parsed.remaining_text,
        "  fix this café link  \nftp://unsupported.invalid/video\nhttps:///missing-host"
    );
    assert_eq!(input, unchanged);
}

#[test]
fn hundred_unique_links_are_allowed_but_one_more_rejects_the_whole_batch() {
    let hundred = (0..MAX_BATCH_URLS)
        .map(|i| format!("https://example.invalid/video/{i}"))
        .collect::<Vec<_>>();
    let mut with_duplicates = hundred.join("\n");
    for _ in 0..20 {
        with_duplicates.push_str("\nhttps://example.invalid/video/0");
    }
    let parsed = parse_batch_input(&with_duplicates).unwrap();
    assert_eq!(parsed.urls, hundred);
    assert_eq!(parsed.duplicate_count, 20);
    with_duplicates.push_str("\nhttps://example.invalid/video/one-too-many");
    assert_eq!(
        parse_batch_input(&with_duplicates),
        Err(BatchInputError::TooManyUrls)
    );
}

#[test]
fn byte_limits_are_exact_and_include_utf8_instead_of_character_counts() {
    let exact = "é".repeat(MAX_BATCH_BYTES / 2);
    assert_eq!(exact.len(), MAX_BATCH_BYTES);
    assert_eq!(parse_batch_input(&exact).unwrap().remaining_text, exact);
    assert_eq!(
        parse_batch_input(&(exact + "x")),
        Err(BatchInputError::InputTooLarge)
    );
    let prefix = "https://example.invalid/";
    let exact_url = format!("{prefix}{}", "x".repeat(MAX_BATCH_URL_BYTES - prefix.len()));
    assert_eq!(
        parse_batch_input(&exact_url).unwrap().urls.as_slice(),
        std::slice::from_ref(&exact_url)
    );
    assert_eq!(
        parse_batch_input(&(exact_url + "x")),
        Err(BatchInputError::UrlTooLong)
    );
}

#[test]
fn whitespace_does_not_queue_and_invalid_input_is_not_silently_cleared() {
    let empty = parse_batch_input("\r\n\t  \n").unwrap();
    assert!(empty.urls.is_empty() && empty.remaining_text.is_empty());
    let invalid = "not a URL\nfile:///private/example\nhttps://";
    let parsed = parse_batch_input(invalid).unwrap();
    assert!(parsed.urls.is_empty());
    assert_eq!(parsed.remaining_text, invalid);
    assert_eq!(parsed.invalid_line_count, 3);
}

#[test]
fn duplicate_occurrences_on_one_line_are_counted_without_reordering() {
    let parsed = parse_batch_input(
        "https://example.invalid/a https://example.invalid/a HTTPS://EXAMPLE.INVALID:443/a#part",
    )
    .unwrap();
    assert_eq!(parsed.urls, ["https://example.invalid/a"]);
    assert_eq!(parsed.duplicate_count, 2);
    assert!(parsed.remaining_text.is_empty());
}

#[test]
fn manual_batch_directly_admits_every_link_using_defaults_and_domain_pins_without_pumping() {
    use yttraydl::{
        download::{DownloadManager, JobState},
        settings::{DefaultAction, DomainPreset, Preset, Settings},
    };
    let settings = Settings {
        monitoring_enabled: false,
        default_action: DefaultAction::Prompt,
        ignored_domains: vec!["pinned.invalid".into()],
        default_preset: Preset::P720,
        domain_presets: vec![DomainPreset {
            domain: "pinned.invalid".into(),
            preset: Preset::AudioMp3,
        }],
        skip_already_downloaded: true,
        allow_playlists: true,
        download_folder: "C:/private-fixture/output with spaces".into(),
        ..Settings::default()
    };
    let batch = parse_batch_input("https://pinned.invalid/a\nkeep this invalid line\nhttps://other.invalid/b\nhttps://cdn.pinned.invalid/c").unwrap();
    let mut manager = DownloadManager::new();
    let summary = manager.enqueue_manual_batch(&batch.urls, &settings);
    assert_eq!((summary.queued, summary.already_queued), (3, 0));
    let jobs = manager.queued_jobs().collect::<Vec<_>>();
    assert_eq!(
        jobs.iter().map(|job| job.url.clone()).collect::<Vec<_>>(),
        batch.urls
    );
    assert_eq!(
        jobs.iter().map(|job| job.preset).collect::<Vec<_>>(),
        [Preset::AudioMp3, Preset::P720, Preset::AudioMp3]
    );
    assert_eq!(batch.remaining_text, "keep this invalid line");
    for job in jobs {
        assert_eq!(job.state, JobState::Queued);
        assert!(job.use_archive);
        assert_eq!(job.playlist_all, None);
        assert_eq!(job.output_dir, None);
        assert_eq!(
            yttraydl::ytdlp::effective_destination(&settings, job.output_dir.as_deref()),
            settings.download_folder
        );
        let args = yttraydl::ytdlp::build_download_args_full(
            &settings,
            job.preset,
            &job.url,
            job.use_archive,
            job.playlist_all,
            job.output_dir.as_deref(),
        );
        assert!(args.iter().any(|arg| arg == "--yes-playlist"));
        assert!(args.iter().any(|arg| arg == "--download-archive"));
        assert_eq!(args[args.len() - 2], "--");
        assert_eq!(args.last(), Some(&job.url));
    }
    assert_eq!(manager.running_jobs().count(), 0);
    assert!(
        manager.rx.try_recv().is_err(),
        "Admission must not launch download work"
    );
}

#[test]
fn repeated_batch_and_paused_jobs_do_not_create_duplicate_queue_entries() {
    use yttraydl::{
        download::DownloadManager,
        settings::{Preset, Settings},
    };
    let mut settings = Settings {
        skip_already_downloaded: false,
        allow_playlists: false,
        ..Settings::default()
    };
    let urls = parse_batch_input("https://example.invalid/a\nhttps://example.invalid/b")
        .unwrap()
        .urls;
    let mut manager = DownloadManager::new();
    assert_eq!(manager.enqueue_manual_batch(&urls, &settings).queued, 2);
    let first_id = manager.queued_jobs().next().unwrap().id;
    manager.pause(first_id);
    let summary = manager.enqueue_manual_batch(&urls, &settings);
    assert_eq!((summary.queued, summary.already_queued), (0, 2));
    assert_eq!(manager.queued_jobs().count(), 1);
    assert_eq!(manager.paused_jobs().len(), 1);
    assert!(manager.queued_jobs().all(|job| !job.use_archive));
    settings.default_preset = Preset::AudioMp3;
    assert_eq!(
        manager.enqueue_manual_batch(&urls[..1], &settings).queued,
        1,
        "An explicit different preset remains a separate job"
    );
    assert_eq!(manager.running_jobs().count(), 0);
}
