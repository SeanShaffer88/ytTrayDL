//! Folder choices affect the requested job and only explicitly confirmed defaults.
use std::path::{Path, PathBuf};
use yttraydl::{
    download::DownloadManager,
    download_folder::DownloadFolderChoice,
    settings::{Preset, Settings},
    ytdlp::{build_download_args_full, effective_destination},
};

fn queue_choice(manager: &mut DownloadManager, choice: &DownloadFolderChoice) {
    manager.enqueue_job(
        "https://example.invalid/synthetic".into(),
        "Synthetic".into(),
        Preset::Best,
        false,
        0,
        None,
        choice.selected().map(Path::to_path_buf),
    );
}

#[test]
fn one_download_override_is_independent_of_the_default_and_future_changes() {
    let original = PathBuf::from("fixtures/default");
    let chosen = PathBuf::from("fixtures/one download");
    let mut settings = Settings {
        download_folder: original.clone(),
        ..Settings::default()
    };
    let mut choice = DownloadFolderChoice::default();
    choice.choose(Some(chosen.clone()), &settings.download_folder);
    assert!(!choice.apply_on_download(&mut settings.download_folder));
    assert_eq!(settings.download_folder, original);

    let mut manager = DownloadManager::new();
    queue_choice(&mut manager, &choice);
    let job = manager.queued_jobs().next().unwrap();
    settings.download_folder = PathBuf::from("fixtures/a later default");
    assert_eq!(job.output_dir.as_deref(), Some(chosen.as_path()));
    assert_eq!(
        effective_destination(&settings, job.output_dir.as_deref()),
        chosen
    );
    let args = build_download_args_full(
        &settings,
        job.preset,
        &job.url,
        job.use_archive,
        job.playlist_all,
        job.output_dir.as_deref(),
    );
    let output = args.iter().position(|arg| arg == "-o").unwrap();
    assert_eq!(
        args[output + 1],
        chosen.join(&settings.filename_template).to_string_lossy()
    );
}

#[test]
fn confirmed_opt_in_survives_real_settings_save_and_reload() {
    const CHILD: &str = "YTTRAYDL_POPUP_FOLDER_TEST_ROOT";
    if let Some(root) = std::env::var_os(CHILD).map(PathBuf::from) {
        let original = root.join("old-default");
        let selected = root.join("new-default");
        let mut settings = Settings {
            download_folder: original.clone(),
            ..Settings::default()
        };
        let mut choice = DownloadFolderChoice::default();
        choice.choose(Some(selected.clone()), &settings.download_folder);
        choice.request_set_as_default(true, &settings.download_folder);
        assert_eq!(settings.download_folder, original);
        assert!(choice.apply_on_download(&mut settings.download_folder));
        assert_eq!(
            Settings::settings_path(),
            root.join("ytTrayDL/settings.json")
        );
        settings.save().unwrap();
        let reloaded = Settings::load();
        assert_eq!(reloaded.download_folder, selected);

        let mut manager = DownloadManager::new();
        queue_choice(&mut manager, &choice);
        let job = manager.queued_jobs().next().unwrap();
        assert_eq!(job.output_dir.as_deref(), Some(selected.as_path()));
        assert_eq!(effective_destination(&reloaded, None), selected);
        return;
    }

    // Environment is isolated to a child process; no real profile is touched.
    let root = std::env::temp_dir().join(format!(
        "yttraydl-folder-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "confirmed_opt_in_survives_real_settings_save_and_reload",
            "--nocapture",
        ])
        .env(CHILD, &root)
        .env("APPDATA", &root)
        .env("HOME", &root)
        .env("USERPROFILE", &root)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    assert!(
        result.status.success(),
        "isolated settings test failed:\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn dismissed_or_reset_prompt_leaves_the_default_and_next_prompt_untouched() {
    let original = PathBuf::from("fixtures/default");
    let mut settings = Settings {
        download_folder: original.clone(),
        ..Settings::default()
    };
    {
        let mut dismissed = DownloadFolderChoice::default();
        dismissed.choose(
            Some(PathBuf::from("fixtures/other")),
            &settings.download_folder,
        );
        dismissed.request_set_as_default(true, &settings.download_folder);
        // Later, Not now, Ignore, window close, and timeout discard the choice.
    }
    assert_eq!(settings.download_folder, original);

    let mut next = DownloadFolderChoice::default();
    assert!(!next.can_set_as_default(&settings.download_folder));
    next.choose(
        Some(PathBuf::from("fixtures/other")),
        &settings.download_folder,
    );
    assert!(!next.set_as_default_requested());
    next.request_set_as_default(true, &settings.download_folder);
    next.reset();
    assert!(!next.apply_on_download(&mut settings.download_folder));
    assert_eq!(settings.download_folder, original);
}
