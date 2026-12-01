#[path = "yttraydl-cli/local_media.rs"]
mod local_media;

use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
    time::Duration,
};
use yttraydl::{
    converter::{self, ConversionOptions, EncodingQuality, TrimRange, VideoProfile},
    player,
    process::{
        run_capture, CancellationToken, OutputStream, OwnedProcess, ProcessLimits, ProcessSpec,
    },
    rules::preset_for_url,
    settings::{Preset, Settings},
    url_detect::host_of,
    ytdlp::{
        build_download_args_selected, build_info_args, locate_ytdlp, parse_progress_line,
        validate_playlist_items, ProgressEvent,
    },
};

const HELP: &str = "yttraydl-cli --help | --version | presets | history | saved
yttraydl-cli inspect <URL> [--playlist] [--timeout SECONDS]
yttraydl-cli plan <URL> [--output DIR] [--preset PRESET] [--playlist]
yttraydl-cli download <URL> [--output DIR] [--preset PRESET] [--playlist | --playlist-items ITEMS] [--timeout SECONDS] [--with-settings-cookies] [--with-settings-extra-args] [--run-completion-hook]
yttraydl-cli conversion-profiles
yttraydl-cli convert <INPUT> <OUTPUT> [--profile PROFILE] [--quality QUALITY] [--start SECONDS] [--end SECONDS] [--dry-run]
yttraydl-cli audio-tags <FILE> | playlist <FILE>
yttraydl-cli tag-copy <INPUT> <OUTPUT> <EDITS_JSON> [--artwork FILE]
yttraydl-cli export-artwork <INPUT> <OUTPUT>
yttraydl-cli play <INPUT> [--volume 0-100]
Each command emits one JSON object. See README for what is shared with the tray app.";

type Failure = (u8, String);

#[derive(Default)]
struct Options {
    playlist: bool,
    output: Option<PathBuf>,
    preset: Option<Preset>,
    timeout: Option<u64>,
    playlist_items: Option<String>,
    with_settings_cookies: bool,
    with_settings_extra_args: bool,
    run_completion_hook: bool,
}

fn parse_options(command: &str, args: &[String]) -> Result<Options, Failure> {
    let mut options = Options::default();
    let mut args = args.iter();
    let value = |option: &str, value: Option<&String>| {
        value
            .filter(|v| !v.is_empty() && !v.starts_with("--"))
            .cloned()
            .ok_or_else(|| (2, format!("{option} needs a value.")))
    };
    while let Some(option) = args.next() {
        match option.as_str() {
            "--playlist" if !options.playlist && options.playlist_items.is_none() => {
                options.playlist = true
            }
            "--playlist-items"
                if options.playlist_items.is_none()
                    && !options.playlist
                    && command == "download" =>
            {
                let raw = value(option, args.next())?;
                options.playlist_items =
                    Some(validate_playlist_items(&raw).ok_or_else(|| {
                        (2, "Playlist items must look like 1,3,5-8.".to_string())
                    })?);
            }
            "--with-settings-cookies" if !options.with_settings_cookies && command != "plan" => {
                options.with_settings_cookies = true
            }
            "--with-settings-extra-args"
                if !options.with_settings_extra_args && command == "download" =>
            {
                options.with_settings_extra_args = true
            }
            "--run-completion-hook" if !options.run_completion_hook && command == "download" => {
                options.run_completion_hook = true
            }
            "--output" if options.output.is_none() && command != "inspect" => {
                options.output = Some(value(option, args.next())?.into());
            }
            "--preset" if options.preset.is_none() && command != "inspect" => {
                let preset = serde_json::from_value(json!(value(option, args.next())?))
                    .map_err(|_| (2, "Unknown preset. Run 'presets' to list names.".into()))?;
                options.preset = Some(preset);
            }
            "--timeout" if options.timeout.is_none() && command != "plan" => {
                options.timeout = Some(
                    value(option, args.next())?
                        .parse::<u64>()
                        .ok()
                        .filter(|v| (1..=86_400).contains(v))
                        .ok_or_else(|| (2, "Timeout must be 1 to 86400 seconds.".into()))?,
                );
            }
            _ => return Err((2, format!("Unsupported or repeated option: {option}."))),
        }
    }
    Ok(options)
}

const CONVERSION_PROFILES: [(&str, VideoProfile); 11] = [
    ("mp4", VideoProfile::Mp4),
    ("mkv", VideoProfile::Mkv),
    ("webm", VideoProfile::Webm),
    ("mp4-hevc", VideoProfile::Mp4Hevc),
    ("mkv-hevc", VideoProfile::MkvHevc),
    ("mp4-av1", VideoProfile::Mp4Av1),
    ("webm-av1", VideoProfile::WebmAv1),
    ("mp3", VideoProfile::Mp3Audio),
    ("m4a", VideoProfile::M4aAudio),
    ("flac", VideoProfile::FlacAudio),
    ("opus", VideoProfile::OpusAudio),
];

fn read_settings() -> Result<Settings, Failure> {
    // Unlike the tray loader, planning never renames a broken settings file.
    match std::fs::read_to_string(Settings::settings_path()) {
        Ok(text) => Settings::from_json(&text).map_err(|e| (2, e)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err((2, format!("Could not read ytTrayDL settings: {e}"))),
    }
}

fn ffmpeg() -> Result<PathBuf, Failure> {
    let exe = std::env::current_exe().ok();
    converter::locate_ffmpeg(&read_settings()?, exe.as_deref().and_then(Path::parent)).ok_or_else(
        || {
            (
                3,
                "ffmpeg was not found. Set it up in the tray app or put it on PATH.".into(),
            )
        },
    )
}

fn convert(input: &str, output: &str, args: &[String]) -> Result<Value, Failure> {
    let mut dry_run = false;
    let mut values = std::collections::BTreeMap::new();
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--dry-run" if !dry_run => dry_run = true,
            "--profile" | "--quality" | "--start" | "--end"
                if !values.contains_key(flag.as_str()) =>
            {
                let value = args
                    .next()
                    .filter(|v| !v.is_empty() && !v.starts_with("--"))
                    .ok_or_else(|| (2, format!("{flag} needs a value.")))?;
                values.insert(flag.as_str(), value.as_str());
            }
            _ => return Err((2, "Unknown or repeated conversion option.".into())),
        }
    }
    let value = |key, default| values.get(key).copied().unwrap_or(default);
    let profile_name = value("--profile", "mp4");
    let profile = CONVERSION_PROFILES
        .iter()
        .find_map(|(name, profile)| (*name == profile_name).then_some(*profile))
        .ok_or_else(|| {
            (
                2,
                "Unknown profile. Run 'conversion-profiles' to list names.".into(),
            )
        })?;
    let quality_name = value("--quality", "default");
    let quality = match quality_name {
        "default" => EncodingQuality::EncoderDefault,
        "high" => EncodingQuality::High,
        "balanced" => EncodingQuality::Balanced,
        "smaller" => EncodingQuality::Smaller,
        _ => {
            return Err((
                2,
                "Quality must be default, high, balanced, or smaller.".into(),
            ))
        }
    };
    let start = value("--start", "");
    let end = value("--end", "");
    let trim = TrimRange::parse(start, end).map_err(|e| (2, e))?;
    // Planning uses a placeholder and never starts or resolves the tool.
    let binary = if dry_run {
        PathBuf::from("ffmpeg")
    } else {
        ffmpeg()?
    };
    let spec = converter::build_conversion_with_options(
        &binary,
        Path::new(input),
        Path::new(output),
        profile,
        ConversionOptions {
            trim,
            quality,
            ..Default::default()
        },
    )
    .map_err(|e| (2, e))?;
    let destination = PathBuf::from(
        spec.args
            .last()
            .ok_or_else(|| (4, "Internal conversion plan has no output.".into()))?,
    );
    if !dry_run {
        local_media::write_output(spec)?;
    }
    Ok(
        json!({ "input": input, "output": destination, "profile": profile_name,
        "quality": quality_name, "startSeconds": start, "endSeconds": end, "dryRun": dry_run }),
    )
}

fn run(args: &[String]) -> Result<Value, Failure> {
    match args {
        [arg] if arg == "--help" => return Ok(json!({ "usage": HELP })),
        [arg] if arg == "--version" => return Ok(json!({ "version": env!("CARGO_PKG_VERSION") })),
        [arg] if arg == "presets" => return Ok(json!(Preset::ALL)),
        [arg] if arg == "history" => {
            return Ok(json!(yttraydl::history::History::load().recent(50)))
        }
        [arg] if arg == "saved" => return Ok(json!(yttraydl::saved::load_saved())),
        [arg] if arg == "conversion-profiles" => return Ok(json!(CONVERSION_PROFILES.map(
            |(id, profile)| json!({ "id": id, "label": profile.label(), "extension": profile.extension() })
        ))),
        [arg, input, output, rest @ ..] if arg == "convert" => return convert(input, output, rest),
        [arg, path] if arg == "playlist" => {
            let list = player::import_playlist(Path::new(path), 5000).map_err(|e| (2, e))?;
            return Ok(json!({ "files": list.files, "skipped": list.skipped, "limitReached": list.limit_reached }));
        }
        [arg, input, output, edits, rest @ ..] if arg == "tag-copy" => return local_media::tag_copy(input, output, edits, rest),
        [arg, input, output] if arg == "export-artwork" => return local_media::export_artwork(input, output),
        [arg, input, rest @ ..] if arg == "play" => return local_media::play(input, rest),
        [arg, path] if arg == "audio-tags" => {
            let (_, found) = local_media::probe(Path::new(path))?;
            return Ok(json!({ "title": found.title, "artist": found.artist, "album": found.album,
                "albumArtist": found.album_artist, "track": found.track, "date": found.date,
                "genre": found.genre, "lyrics": found.lyrics, "lyricsPresent": found.lyrics_present,
                "artwork": found.artwork.map(|art| json!({ "streamIndex": art.stream_index, "extension": art.extension })) }));
        }
        _ => {}
    }
    let [command, url, rest @ ..] = args else {
        return Err((2, "Expected a command and URL. Run --help.".into()));
    };
    if !matches!(command.as_str(), "inspect" | "plan" | "download") {
        return Err((2, "Unknown command. Run --help.".into()));
    }
    if !(url.starts_with("https://") || url.starts_with("http://"))
        || host_of(url).is_empty()
        || url.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err((2, "Enter one HTTP or HTTPS URL without spaces.".into()));
    }
    let options = parse_options(command, rest)?;
    let mut settings = read_settings()?;
    settings.allow_playlists = options.playlist || options.playlist_items.is_some();
    if !options.with_settings_cookies {
        settings.cookies_from_browser.clear();
    }
    if !options.with_settings_extra_args {
        settings.extra_args.clear();
    }
    let completion_hook = if options.run_completion_hook {
        settings.post_download_command.trim().to_string()
    } else {
        String::new()
    };
    let preset = options
        .preset
        .or_else(|| preset_for_url(url, &settings))
        .unwrap_or(settings.default_preset);
    // A GUI filename template can contain a full path. Unattended downloads
    // honor the selected folder, not local template overrides.
    settings.filename_template = Settings::default().filename_template;
    let output = std::path::absolute(options.output.as_ref().unwrap_or(&settings.download_folder))
        .map_err(|e| (2, format!("Invalid output folder: {e}")))?;
    let plan = json!({ "url": url, "preset": preset, "playlist": options.playlist,
        "playlistItems": options.playlist_items, "output": output,
        "settingsCookies": options.with_settings_cookies,
        "settingsExtraArgs": options.with_settings_extra_args,
        "completionHook": options.run_completion_hook });
    if command == "plan" {
        return Ok(plan);
    }
    let exe = std::env::current_exe().ok();
    let binary = locate_ytdlp(&settings, exe.as_deref().and_then(std::path::Path::parent))
        .ok_or_else(|| {
            (
                3,
                "yt-dlp was not found. Set it up in the tray app or put it on PATH.".into(),
            )
        })?;
    let token = CancellationToken::default();
    let limits = ProcessLimits {
        timeout: Duration::from_secs(options.timeout.unwrap_or(if command == "inspect" {
            30
        } else {
            3600
        })),
        ..Default::default()
    };
    let spec = ProcessSpec::new(binary.path).args([
        "--ignore-config",
        "--no-plugin-dirs",
        "--no-cache-dir",
    ]);
    if command == "inspect" {
        let result = run_capture(&spec.args(build_info_args(&settings, url)), limits, &token)
            .map_err(|e| (4, e.to_string()))?;
        if !result.status.success() {
            return Err((
                4,
                format!(
                    "yt-dlp failed: {}",
                    String::from_utf8_lossy(&result.stderr).trim()
                ),
            ));
        }
        return serde_json::from_slice(&result.stdout)
            .map_err(|e| (4, format!("yt-dlp produced invalid metadata: {e}")));
    }
    let spec = spec
        .arg("--no-overwrites")
        .args(build_download_args_selected(
            &settings,
            preset,
            url,
            false,
            Some(options.playlist),
            Some(&output),
            options.playlist_items.as_deref(),
        ));
    let mut files = Vec::<PathBuf>::new();
    let mut pending = Vec::new();
    let mut collect_path = |line: &[u8]| {
        if files.len() < 10_000 {
            if let ProgressEvent::FinalPath(path) =
                parse_progress_line(&String::from_utf8_lossy(line))
            {
                files.push(path);
            }
        }
    };
    let result = OwnedProcess::spawn(&spec)
        .and_then(|child| {
            child.stream(limits, &token, |stream, chunk| {
                if stream == OutputStream::Stdout {
                    for segment in chunk.split_inclusive(|b| *b == b'\n' || *b == b'\r') {
                        pending.extend_from_slice(segment);
                        if matches!(segment.last(), Some(b'\n' | b'\r')) {
                            collect_path(&pending);
                            pending.clear();
                        }
                    }
                }
            })
        })
        .map_err(|e| (4, e.to_string()))?;
    collect_path(&pending);
    if !result.status.success() {
        return Err((
            4,
            format!(
                "yt-dlp failed: {}",
                String::from_utf8_lossy(&result.stderr).trim()
            ),
        ));
    }
    let mut hook_error: Option<String> = None;
    if !completion_hook.is_empty() {
        if let Some(file) = files.first() {
            let dir = file
                .parent()
                .map(|d| d.to_string_lossy().to_string())
                .unwrap_or_default();
            let title = file
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            match yttraydl::hooks::HookSpec::parse(&completion_hook) {
                Ok(hook) => {
                    let hook = hook.expand(&file.to_string_lossy(), &dir, url, &title);
                    if let Err(e) = std::process::Command::new(&hook.executable)
                        .args(&hook.args)
                        .spawn()
                    {
                        hook_error = Some(format!("Completion hook failed: {e}"));
                    }
                }
                Err(e) => hook_error = Some(e),
            }
        }
    }
    Ok(
        json!({ "plan": plan, "files": files, "fileListPossiblyTruncated": files.len() == 10_000,
        "completionHookError": hook_error }),
    )
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect::<Result<Vec<_>, _>>();
    let (code, response) = match args
        .map_err(|_| (2, "Arguments must be valid Unicode.".into()))
        .and_then(|args| run(&args))
    {
        Ok(result) => (0, json!({ "ok": true, "result": result })),
        Err((code, error)) => (
            code,
            json!({ "ok": false, "error": error, "exitCode": code }),
        ),
    };
    println!("{response}");
    ExitCode::from(code)
}
