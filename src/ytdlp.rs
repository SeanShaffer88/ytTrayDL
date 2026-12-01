//! Everything about talking to yt-dlp: locating the binary,
//! building its command line from settings, parsing its progress
//! output, and parsing `--dump-single-json` info.
//!
//! ytTrayDL never reimplements downloading — yt-dlp is the engine.
//! The official release is a single self-contained `yt-dlp.exe`
//! (github.com/yt-dlp/yt-dlp releases); ffmpeg is only needed for
//! merging separate video+audio streams and for MP3 conversion,
//! both of which yt-dlp delegates to it.

use crate::settings::{Preset, Settings};
use serde::Deserialize;
use std::path::PathBuf;

pub const FINAL_PATH_MARKER: &str = "yttraydl:final:";

/// Shared by command construction and disk admission.
pub fn effective_destination<'a>(
    settings: &'a Settings,
    output_dir: Option<&'a std::path::Path>,
) -> &'a std::path::Path {
    output_dir.unwrap_or(&settings.download_folder)
}

/// Where a yt-dlp binary was found, in search order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum YtDlpSource {
    /// Path the user set explicitly in Settings.
    UserConfigured,
    /// `yt-dlp.exe` sitting next to yttraydl.exe.
    BesideExe,
    /// ytTrayDL's managed copy in `%APPDATA%\ytTrayDL\bin` —
    /// downloaded (with the user's approval) from the official
    /// GitHub release, and the target of "Update yt-dlp".
    Managed,
    /// Found on PATH.
    Path,
}

#[derive(Debug, Clone)]
pub struct YtDlpBinary {
    pub path: PathBuf,
    pub source: YtDlpSource,
}

/// Locate yt-dlp. Pure with respect to its inputs (the caller passes
/// the exe directory) apart from PATH lookup and existence checks.
pub fn locate_ytdlp(settings: &Settings, exe_dir: Option<&std::path::Path>) -> Option<YtDlpBinary> {
    locate_ytdlp_with_managed(settings, exe_dir, &crate::tools::managed_ytdlp_path())
}

pub(crate) fn locate_ytdlp_with_managed(
    settings: &Settings,
    exe_dir: Option<&std::path::Path>,
    managed: &std::path::Path,
) -> Option<YtDlpBinary> {
    let file = if cfg!(windows) {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    };

    if !settings.ytdlp_path.as_os_str().is_empty() && settings.ytdlp_path.is_file() {
        return Some(YtDlpBinary {
            path: settings.ytdlp_path.clone(),
            source: YtDlpSource::UserConfigured,
        });
    }
    if let Some(dir) = exe_dir {
        let candidate = dir.join(file);
        if candidate.is_file() {
            return Some(YtDlpBinary {
                path: candidate,
                source: YtDlpSource::BesideExe,
            });
        }
    }
    if managed.is_file() {
        return Some(YtDlpBinary {
            path: managed.to_path_buf(),
            source: YtDlpSource::Managed,
        });
    }
    if let Some(path) = find_on_path(file) {
        return Some(YtDlpBinary {
            path,
            source: YtDlpSource::Path,
        });
    }
    None
}

pub fn find_on_path(file: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(file);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Is ffmpeg available (explicit path, beside the exe, managed bin,
/// or PATH)? Drives an honest warning: without it, separate
/// video+audio streams can't merge and MP3 extraction can't convert.
pub fn ffmpeg_available(settings: &Settings, exe_dir: Option<&std::path::Path>) -> bool {
    ffmpeg_available_with_managed(settings, exe_dir, &crate::tools::managed_ffmpeg_path())
}

pub(crate) fn ffmpeg_available_with_managed(
    settings: &Settings,
    exe_dir: Option<&std::path::Path>,
    managed: &std::path::Path,
) -> bool {
    let file = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    if !settings.ffmpeg_path.as_os_str().is_empty() {
        return settings.ffmpeg_path.is_file();
    }
    if let Some(dir) = exe_dir {
        if dir.join(file).is_file() {
            return true;
        }
    }
    if managed.is_file() {
        return true;
    }
    find_on_path(file).is_some()
}

/// The official download URL for the standalone Windows build.
pub const YTDLP_WINDOWS_URL: &str =
    "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe";

/// Where the in-app ffmpeg install downloads from: the GyanD
/// "essentials" build — the Windows build ffmpeg.org itself
/// links to. The URL redirects to the current versioned package
/// (a zip with `bin/ffmpeg.exe` + `bin/ffprobe.exe` inside a
/// top-level folder). ~110 MB; static, no DLLs needed.
pub const FFMPEG_WINDOWS_URL: &str =
    "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";

/// Find ffmpeg.exe (+ ffprobe.exe when present) inside an
/// extracted ffmpeg distribution tree. Handles the packaged
/// layout (`<root>/bin/ffmpeg.exe`), the package nested one
/// level down (`<root>/<package>/bin/ffmpeg.exe`), and a bare
/// `ffmpeg.exe` sitting directly in the tree. Pure filesystem
/// scan, depth-limited — unit-tested.
pub fn find_ffmpeg_exes(
    root: &std::path::Path,
) -> Option<(std::path::PathBuf, Option<std::path::PathBuf>)> {
    let exe_name = if cfg!(windows) {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    let probe_name = if cfg!(windows) {
        "ffprobe.exe"
    } else {
        "ffprobe"
    };
    // Candidates in preference order: root/bin, root/*/bin, root.
    let mut bin_dirs: Vec<std::path::PathBuf> = vec![root.join("bin"), root.to_path_buf()];
    if let Ok(entries) = std::fs::read_dir(root) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                bin_dirs.insert(1, p.join("bin"));
            }
        }
    }
    for dir in bin_dirs {
        let ffmpeg = dir.join(exe_name);
        if ffmpeg.is_file() {
            let probe = dir.join(probe_name);
            return Some((ffmpeg, probe.is_file().then_some(probe)));
        }
    }
    None
}

/// Build the argument vector for a download (excluding argv[0]).
/// Order matters to yt-dlp only in that later options can override
/// earlier ones; user `extra_args` go last so they win.
/// `use_archive` is normally `settings.skip_already_downloaded`;
/// a "download anyway" request from the popup passes false.
pub fn build_download_args(
    settings: &Settings,
    preset: Preset,
    url: &str,
    use_archive: bool,
) -> Vec<String> {
    build_download_args_with_playlist(settings, preset, url, use_archive, None)
}

/// `build_download_args` with a per-download playlist choice:
/// `Some(true)` downloads the whole playlist, `Some(false)`
/// only the linked item, `None` follows the global
/// `Settings::allow_playlists`.
pub fn build_download_args_with_playlist(
    settings: &Settings,
    preset: Preset,
    url: &str,
    use_archive: bool,
    playlist_override: Option<bool>,
) -> Vec<String> {
    build_download_args_full(settings, preset, url, use_archive, playlist_override, None)
}

/// The full argument builder: playlist choice + a per-download
/// output-folder override (`None` = `settings.download_folder`).
pub fn build_download_args_full(
    settings: &Settings,
    preset: Preset,
    url: &str,
    use_archive: bool,
    playlist_override: Option<bool>,
    output_dir: Option<&std::path::Path>,
) -> Vec<String> {
    build_download_args_selected(
        settings,
        preset,
        url,
        use_archive,
        playlist_override,
        output_dir,
        None,
    )
}

/// Validate a yt-dlp `--playlist-items` selection ("1,3,5-8").
/// Returns the normalized selection, or `None` when the text is
/// not a safe selection: only digits, commas and single ranges,
/// at most 200 characters, item numbers 1..=100000, ranges ascending.
pub fn validate_playlist_items(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty() || text.len() > 200 {
        return None;
    }
    let mut parts = Vec::new();
    for part in text.split(',') {
        let part = part.trim();
        if part.is_empty() {
            return None;
        }
        if let Some((a, b)) = part.split_once('-') {
            let a: u32 = a.trim().parse().ok()?;
            let b: u32 = b.trim().parse().ok()?;
            if a == 0 || b == 0 || a > 100_000 || b > 100_000 || a > b {
                return None;
            }
            parts.push(format!("{a}-{b}"));
        } else {
            let n: u32 = part.parse().ok()?;
            if n == 0 || n > 100_000 {
                return None;
            }
            parts.push(n.to_string());
        }
    }
    Some(parts.join(","))
}

/// `build_download_args_full` plus an optional per-item playlist
/// selection. A valid selection implies the whole-playlist path
/// with `--playlist-items` restricting which items download; an
/// invalid selection is ignored (never passed to yt-dlp raw).
#[allow(clippy::too_many_arguments)]
pub fn build_download_args_selected(
    settings: &Settings,
    preset: Preset,
    url: &str,
    use_archive: bool,
    playlist_override: Option<bool>,
    output_dir: Option<&std::path::Path>,
    playlist_items: Option<&str>,
) -> Vec<String> {
    let playlist_items = playlist_items.and_then(validate_playlist_items);
    // Machine-parseable, line-at-a-time progress; resume partial
    // downloads instead of restarting them; don't let a page's own
    // timestamps confuse file sorting.
    let mut args: Vec<String> = vec![
        "--newline".into(),
        "--no-colors".into(),
        // stdout is decoded as UTF-8 by the process consumer, including paths.
        "--encoding".into(),
        "utf-8".into(),
        "--progress".into(),
        "--continue".into(),
        "--no-mtime".into(),
    ];

    // Format selection.
    match preset {
        Preset::Best => {
            args.push("-f".into());
            args.push("bv*+ba/b".into());
        }
        Preset::AudioOriginal => {
            args.push("-f".into());
            args.push("ba/b".into());
            args.push("-x".into());
        }
        Preset::SubtitlesOnly => {
            // No media format at all: `--skip-download` below
            // means only subtitle files are written.
            args.push("--skip-download".into());
            args.push("--write-subs".into());
            args.push("--write-auto-subs".into());
            args.push("--sub-langs".into());
            args.push(settings.subtitle_languages.clone());
            args.push("--convert-subs".into());
            args.push("srt".into());
        }
        Preset::Custom => {
            args.push("-f".into());
            args.push(settings.custom_format.clone());
        }
        other => {
            if let Some(fmt) = other.audio_format() {
                // Extract-and-convert audio presets (MP3/M4A/…).
                args.push("-x".into());
                args.push("--audio-format".into());
                args.push(fmt.into());
                if matches!(
                    other,
                    Preset::AudioMp3 | Preset::AudioM4a | Preset::AudioOpus
                ) {
                    args.push("--audio-quality".into());
                    args.push(settings.audio_quality.ytdlp_value().into());
                }
            } else {
                // Height-capped video presets.
                let h = other.max_height().unwrap_or(4320);
                args.push("-f".into());
                args.push(format!("bv*[height<={h}]+ba/b[height<={h}]"));
            }
        }
    }

    if !preset.is_audio() && preset != Preset::SubtitlesOnly {
        if let Some(fmt) = settings.container.merge_format() {
            args.push("--merge-output-format".into());
            args.push(fmt.into());
        }
    }

    // Output location + name (per-download folder wins).
    let template = effective_destination(settings, output_dir)
        .join(&settings.filename_template)
        .to_string_lossy()
        .to_string();
    args.push("-o".into());
    args.push(template);

    // Duplicate protection across sessions.
    if use_archive {
        args.push("--download-archive".into());
        args.push(Settings::archive_path().to_string_lossy().to_string());
    }

    if let Some(items) = &playlist_items {
        args.push("--yes-playlist".into());
        args.push("--playlist-items".into());
        args.push(items.clone());
    } else if playlist_override.unwrap_or(settings.allow_playlists) {
        args.push("--yes-playlist".into());
    } else {
        args.push("--no-playlist".into());
        // A bare playlist (including generic multi-video pages) has no
        // linked video for --no-playlist to select. Still honor one item.
        args.push("--playlist-items".into());
        args.push("1".into());
    }

    // Optional bandwidth cap (0 = no limit). yt-dlp accepts a
    // rate with a K/M suffix; the setting is stored in KiB/s.
    if settings.rate_limit_kbps > 0 {
        args.push("--limit-rate".into());
        args.push(format!("{}K", settings.rate_limit_kbps));
    }

    // SponsorBlock: cut the marked segments (sponsor, self-promo,
    // interaction reminders, …) from the downloaded file.
    if settings.sponsorblock_remove {
        args.push("--sponsorblock-remove".into());
        args.push("all".into());
    }

    // Chaptered downloads become one file per chapter.
    if settings.split_chapters && preset != Preset::SubtitlesOnly {
        args.push("--split-chapters".into());
    }

    if settings.embed_metadata {
        args.push("--embed-metadata".into());
    }
    if settings.embed_thumbnail {
        // Thumbnail embedding works for video containers and for
        // extracted audio (cover art); yt-dlp warns harmlessly when
        // a container can't hold it.
        args.push("--embed-thumbnail".into());
    }
    if settings.write_subtitles {
        args.push("--write-subs".into());
        args.push("--write-auto-subs".into());
        args.push("--sub-langs".into());
        args.push(settings.subtitle_languages.clone());
        if !preset.is_audio() && preset != Preset::SubtitlesOnly {
            args.push("--embed-subs".into());
        }
    }

    // Effective ffmpeg location: the user's explicit path wins;
    // otherwise the managed copy (Settings' bin folder) is passed
    // explicitly — a yt-dlp installed elsewhere would never look
    // in ytTrayDL's folder on its own. When neither exists we pass
    // nothing and yt-dlp falls back to its own search (beside
    // itself, then PATH).
    if !settings.ffmpeg_path.as_os_str().is_empty() {
        args.push("--ffmpeg-location".into());
        args.push(settings.ffmpeg_path.to_string_lossy().to_string());
    } else {
        let managed = crate::tools::managed_ffmpeg_path();
        if managed.is_file() {
            args.push("--ffmpeg-location".into());
            args.push(managed.to_string_lossy().to_string());
        }
    }

    let cookies = settings.cookies_from_browser.trim();
    if !cookies.is_empty() {
        args.push("--cookies-from-browser".into());
        args.push(cookies.to_string());
    }

    args.extend(split_extra_args(&settings.extra_args));

    args.push("--print".into());
    args.push(format!("after_move:{FINAL_PATH_MARKER}%(filepath)s"));
    if preset == Preset::SubtitlesOnly {
        // skip-download does not run the media after_move print stage.
        // after_video exposes converted subtitle paths, including SRT output.
        args.push("--print".into());
        args.push("after_video:yttraydl:subtitles:%(requested_subtitles)j".into());
    }

    args.push("--".into());
    args.push(url.to_string());
    args
}

/// Arguments for the info probe that fills in the popup
/// (title/uploader/duration) without downloading anything.
pub fn build_info_args(settings: &Settings, url: &str) -> Vec<String> {
    let mut args = vec![
        "--dump-single-json".to_string(),
        "--encoding".into(),
        "utf-8".into(),
        "--no-warnings".to_string(),
        "--no-colors".to_string(),
    ];
    if settings.allow_playlists {
        args.push("--flat-playlist".into());
    } else {
        args.push("--no-playlist".into());
    }
    let cookies = settings.cookies_from_browser.trim();
    if !cookies.is_empty() {
        args.push("--cookies-from-browser".into());
        args.push(cookies.to_string());
    }
    args.push("--".into());
    args.push(url.to_string());
    args
}

/// Split a user-supplied extra-args string into arguments.
/// Whitespace separates; single and double quotes group. Backslash
/// follows Windows conventions — it is a literal character (paths!)
/// except directly before a quote, where it escapes that quote.
pub fn split_extra_args(input: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut has_cur = false;
    let mut quote: Option<char> = None;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else if c == '\\' && chars.peek() == Some(&'"') && q == '"' {
                    chars.next();
                    cur.push('"');
                } else {
                    cur.push(c);
                }
            }
            None => match c {
                '"' | '\'' => {
                    quote = Some(c);
                    has_cur = true;
                }
                '\\' if chars.peek() == Some(&'"') || chars.peek() == Some(&'\'') => {
                    let n = chars.next().unwrap();
                    cur.push(n);
                    has_cur = true;
                }
                c if c.is_whitespace() => {
                    if has_cur || !cur.is_empty() {
                        out.push(std::mem::take(&mut cur));
                        has_cur = false;
                    }
                }
                _ => {
                    cur.push(c);
                    has_cur = true;
                }
            },
        }
    }
    if has_cur || !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// One parsed progress/state event from a yt-dlp output line.
#[derive(Debug, Clone, PartialEq)]
pub enum ProgressEvent {
    /// `[download] Destination: <path>`
    Destination(PathBuf),
    /// Authoritative after-move path, never overwritten by intermediate output.
    FinalPath(PathBuf),
    /// Merger / extracted-audio path before the authoritative marker.
    ProcessedPath(PathBuf),
    /// Percent complete 0.0–100.0 with optional total size text,
    /// speed text and ETA text as yt-dlp printed them.
    Progress {
        percent: f32,
        total: Option<String>,
        speed: Option<String>,
        eta: Option<String>,
    },
    /// The file was already fully present.
    AlreadyDownloaded,
    /// `[Merger] Merging formats into "<path>"` or an
    /// `[ExtractAudio]` destination — post-processing started.
    PostProcessing(String),
    /// Output with no recognized progress or path event.
    Other,
}

/// Parse one line of yt-dlp stdout/stderr. yt-dlp writes progress
/// lines to stderr when not a TTY in some versions, so the caller
/// feeds both streams through here.
pub fn parse_progress_line(line: &str) -> ProgressEvent {
    let line = line.trim();
    if let Some(json) = line.strip_prefix("yttraydl:subtitles:") {
        if let Ok(serde_json::Value::Object(languages)) = serde_json::from_str(json) {
            for subtitle in languages.values() {
                if let Some(path) = subtitle.get("filepath").and_then(|p| p.as_str()) {
                    if !path.is_empty() {
                        return ProgressEvent::FinalPath(PathBuf::from(path));
                    }
                }
            }
        }
        return ProgressEvent::Other;
    }
    if let Some(path) = line.strip_prefix(FINAL_PATH_MARKER) {
        return ProgressEvent::FinalPath(PathBuf::from(path));
    }
    if let Some(rest) = line.strip_prefix("[download] Destination: ") {
        return ProgressEvent::Destination(PathBuf::from(rest.trim()));
    }
    if line.contains("has already been downloaded") {
        return ProgressEvent::AlreadyDownloaded;
    }
    if let Some(rest) = line.strip_prefix("[Merger] Merging formats into ") {
        return ProgressEvent::ProcessedPath(PathBuf::from(rest.trim().trim_matches('"')));
    }
    if let Some(path) = line.strip_prefix("[ExtractAudio] Destination: ") {
        return ProgressEvent::ProcessedPath(PathBuf::from(path));
    }
    if line.starts_with("[ExtractAudio]") || line.starts_with("[ffmpeg]") {
        return ProgressEvent::PostProcessing(line.to_string());
    }
    if let Some(rest) = line.strip_prefix("[download]") {
        // "[download]  42.3% of  123.45MiB at  5.67MiB/s ETA 00:12"
        // "[download] 100% of  123.45MiB in 00:00:23 at 5.67MiB/s"
        let rest = rest.trim();
        if let Some(pct_end) = rest.find('%') {
            if let Ok(percent) = rest[..pct_end].trim().parse::<f32>() {
                let tail = &rest[pct_end + 1..];
                let total = extract_between(tail, " of ", &[" at ", " in "]);
                let speed = extract_between(tail, " at ", &[" ETA "])
                    .or_else(|| extract_between(tail, " at ", &[]));
                let eta = extract_between(tail, " ETA ", &[]);
                return ProgressEvent::Progress {
                    percent: percent.clamp(0.0, 100.0),
                    total,
                    speed,
                    eta,
                };
            }
        }
    }
    ProgressEvent::Other
}

fn extract_between(text: &str, start: &str, ends: &[&str]) -> Option<String> {
    let begin = text.find(start)? + start.len();
    let mut end = text.len();
    for e in ends {
        if let Some(pos) = text[begin..].find(e) {
            end = end.min(begin + pos);
        }
    }
    let value = text[begin..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

/// The subset of yt-dlp's info JSON the popup and history use.
#[derive(Debug, Clone, Deserialize)]
pub struct VideoInfo {
    pub id: Option<String>,
    pub title: Option<String>,
    pub uploader: Option<String>,
    pub channel: Option<String>,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
    pub extractor_key: Option<String>,
    pub webpage_url: Option<String>,
    #[serde(rename = "_type")]
    pub kind: Option<String>,
    pub playlist_count: Option<u32>,
    /// Height of the (best) video format, when known.
    pub height: Option<u32>,
    /// yt-dlp's short format description (e.g. "1080p").
    pub format_note: Option<String>,
    /// Exact size of the chosen format(s) when yt-dlp knows it.
    pub filesize: Option<u64>,
    /// Approximate size (most common for merged formats).
    pub filesize_approx: Option<u64>,
}

impl VideoInfo {
    pub fn display_title(&self) -> String {
        self.title
            .clone()
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| "Untitled".to_string())
    }
    pub fn display_uploader(&self) -> Option<String> {
        self.uploader
            .clone()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| self.channel.clone().filter(|s| !s.trim().is_empty()))
    }
    pub fn is_playlist(&self) -> bool {
        self.kind.as_deref() == Some("playlist") || self.playlist_count.unwrap_or(0) > 1
    }

    /// Best-known download size in bytes (exact beats approx).
    pub fn size_bytes(&self) -> Option<u64> {
        self.filesize.or(self.filesize_approx)
    }

    /// Whether `size_bytes` is only an approximation.
    pub fn size_is_approx(&self) -> bool {
        self.filesize.is_none() && self.filesize_approx.is_some()
    }

    /// Short resolution text for the popup: yt-dlp's own note
    /// ("1080p") when present, else derived from the height.
    pub fn resolution_text(&self) -> Option<String> {
        if let Some(note) = &self.format_note {
            let note = note.trim();
            if !note.is_empty() {
                return Some(note.to_string());
            }
        }
        self.height.map(|h| format!("{h}p"))
    }
}

/// Human file size: 1536 → "1.5 KB", 358_000_000 → "341 MB".
pub fn format_bytes(n: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let v = n as f64;
    let (value, unit) = if v >= GB {
        (v / GB, "GB")
    } else if v >= MB {
        (v / MB, "MB")
    } else if v >= KB {
        (v / KB, "KB")
    } else {
        return format!("{n} B");
    };
    if value >= 100.0 {
        format!("{value:.0} {unit}")
    } else {
        format!("{value:.1} {unit}")
    }
}

/// One entry of a flat playlist probe, used by the channel
/// watcher to spot new uploads on a channel/playlist page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistEntry {
    pub id: String,
    /// A directly downloadable page URL for the entry.
    pub url: String,
    pub title: String,
}

/// Parse `--flat-playlist --dump-json` output (one JSON object
/// per line) into entries. Lines that don't parse, and entries
/// without a usable http(s) URL, are skipped — a flat probe of
/// some sites yields bare ids, which can't be downloaded
/// directly and are safer ignored than guessed at.
pub fn parse_playlist_entries(text: &str) -> Vec<PlaylistEntry> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with('{') {
            continue;
        }
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let url = v
            .get("webpage_url")
            .and_then(|u| u.as_str())
            .filter(|u| crate::url_detect::is_http_url(u))
            .or_else(|| {
                v.get("url")
                    .and_then(|u| u.as_str())
                    .filter(|u| crate::url_detect::is_http_url(u))
            });
        let Some(url) = url else { continue };
        let id = v
            .get("id")
            .and_then(|i| i.as_str())
            .unwrap_or(url)
            .to_string();
        let title = v
            .get("title")
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        out.push(PlaylistEntry {
            id,
            url: url.to_string(),
            title,
        });
    }
    out
}

/// Arguments for the watcher's flat probe of a channel/playlist
/// page: metadata for the newest `limit` entries, no downloads.
pub fn build_playlist_probe_args(settings: &Settings, url: &str, limit: u32) -> Vec<String> {
    let mut args = vec![
        "--flat-playlist".to_string(),
        "--encoding".into(),
        "utf-8".into(),
        "--dump-json".to_string(),
        "--no-warnings".to_string(),
        "--no-colors".to_string(),
        "--playlist-end".to_string(),
        limit.max(1).to_string(),
    ];
    let cookies = settings.cookies_from_browser.trim();
    if !cookies.is_empty() {
        args.push("--cookies-from-browser".into());
        args.push(cookies.to_string());
    }
    args.push("--".into());
    args.push(url.to_string());
    args
}

pub fn parse_info_json(text: &str) -> Result<VideoInfo, serde_json::Error> {
    serde_json::from_str::<VideoInfo>(text)
}

/// Human duration: 3661 → "1:01:01", 61 → "1:01", 9 → "0:09".
pub fn format_duration(seconds: f64) -> String {
    if !seconds.is_finite() || seconds < 0.0 {
        return String::new();
    }
    let total = seconds.round() as u64;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Does the yt-dlp download archive already contain this URL's
/// video? The archive stores `<extractor> <id>` lines, so the check
/// needs the info probe's extractor + id. When either is unknown we
/// answer `false` (don't suppress on a guess).
pub fn archive_contains(archive_text: &str, extractor: &str, id: &str) -> bool {
    if extractor.is_empty() || id.is_empty() {
        return false;
    }
    archive_text.lines().any(|line| {
        line.trim()
            .split_once(' ')
            .is_some_and(|(stored_extractor, stored_id)| {
                stored_extractor.eq_ignore_ascii_case(extractor) && stored_id == id
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn final_path_marker_and_postprocessing_paths_are_distinct() {
        for (line, expected) in [
            (
                "yttraydl:final:C:\\Videos\\雪.mp4",
                ProgressEvent::FinalPath(PathBuf::from("C:\\Videos\\雪.mp4")),
            ),
            (
                "[Merger] Merging formats into \"video.mp4\"",
                ProgressEvent::ProcessedPath(PathBuf::from("video.mp4")),
            ),
            (
                "[ExtractAudio] Destination: audio.mp3",
                ProgressEvent::ProcessedPath(PathBuf::from("audio.mp3")),
            ),
        ] {
            assert_eq!(parse_progress_line(line), expected);
        }
        let args =
            build_download_args_full(&Settings::default(), Preset::Best, "url", false, None, None);
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--print", "after_move:yttraydl:final:%(filepath)s"]));
        assert_eq!(&args[args.len() - 2..], ["--", "url"]);
        assert!(args.windows(2).any(|pair| pair == ["--encoding", "utf-8"]));
    }

    fn settings() -> Settings {
        Settings::default()
    }

    #[test]
    fn subtitle_final_marker_reports_converted_path() {
        assert_eq!(
            parse_progress_line(
                r#"yttraydl:subtitles:{"en":{"ext":"srt","filepath":"C:\\field café\\captions.en.srt"}}"#
            ),
            ProgressEvent::FinalPath(PathBuf::from("C:\\field café\\captions.en.srt"))
        );
        assert_eq!(
            parse_progress_line("yttraydl:subtitles:NA"),
            ProgressEvent::Other
        );
        assert_eq!(
            parse_progress_line("yttraydl:subtitles:{}"),
            ProgressEvent::Other
        );
        let args = build_download_args(&settings(), Preset::SubtitlesOnly, "url", false);
        assert!(args
            .iter()
            .any(|arg| arg == "after_video:yttraydl:subtitles:%(requested_subtitles)j"));
    }

    #[test]
    fn metadata_probes_emit_utf8_for_redirected_output() {
        for args in [
            build_info_args(&settings(), "url"),
            build_playlist_probe_args(&settings(), "url", 2),
        ] {
            assert!(args.windows(2).any(|pair| pair == ["--encoding", "utf-8"]));
            assert_eq!(&args[args.len() - 2..], ["--", "url"]);
        }
    }

    #[test]
    fn find_ffmpeg_exes_handles_packaged_layouts() {
        let exe = if cfg!(windows) {
            "ffmpeg.exe"
        } else {
            "ffmpeg"
        };
        let probe = if cfg!(windows) {
            "ffprobe.exe"
        } else {
            "ffprobe"
        };
        let base = std::env::temp_dir().join(format!("yttraydl-ff-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);

        // Nothing there yet.
        std::fs::create_dir_all(&base).unwrap();
        assert!(find_ffmpeg_exes(&base).is_none());

        // Packaged layout: <root>/<package>/bin/ffmpeg.exe (+probe).
        let bin = base.join("ffmpeg-9.0-essentials_build").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join(exe), b"x").unwrap();
        let (found, found_probe) = find_ffmpeg_exes(&base).unwrap();
        assert_eq!(found, bin.join(exe));
        assert!(found_probe.is_none(), "no ffprobe in tree yet");
        std::fs::write(bin.join(probe), b"x").unwrap();
        let (_, found_probe) = find_ffmpeg_exes(&base).unwrap();
        assert_eq!(found_probe, Some(bin.join(probe)));

        // Bare layout: ffmpeg.exe directly in the root also works.
        let bare = base.join("bare");
        std::fs::create_dir_all(&bare).unwrap();
        std::fs::write(bare.join(exe), b"x").unwrap();
        assert_eq!(find_ffmpeg_exes(&bare).unwrap().0, bare.join(exe));

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn best_args_shape() {
        let args = build_download_args(&settings(), Preset::Best, "https://youtu.be/x", true);
        assert!(args.contains(&"-f".to_string()));
        assert!(args.contains(&"bv*+ba/b".to_string()));
        assert!(args.contains(&"--merge-output-format".to_string()));
        assert!(args.contains(&"--no-playlist".to_string()));
        assert_eq!(args.last().unwrap(), "https://youtu.be/x");
        assert_eq!(args[args.len() - 2], "--");
    }

    #[test]
    fn capped_preset_uses_height_filter() {
        for preset in Preset::ALL {
            let Some(height) = preset.max_height() else {
                continue;
            };
            let args = build_download_args(&settings(), preset, "https://youtu.be/x", true);
            let format = &args[args.iter().position(|arg| arg == "-f").unwrap() + 1];
            for alternative in format.split('/') {
                assert!(
                    alternative.contains(&format!("[height<={height}]")),
                    "{preset:?}: {alternative}"
                );
            }
        }
    }

    #[test]
    fn audio_quality_only_applies_to_lossy_conversions() {
        use crate::settings::AudioQuality;
        for quality in AudioQuality::ALL {
            let settings = Settings {
                audio_quality: quality,
                ..settings()
            };
            for preset in [Preset::AudioMp3, Preset::AudioM4a, Preset::AudioOpus] {
                let args = build_download_args(&settings, preset, "url", false);
                assert!(args
                    .windows(2)
                    .any(|pair| pair == ["--audio-quality", quality.ytdlp_value()]));
            }
            for preset in [
                Preset::AudioOriginal,
                Preset::AudioFlac,
                Preset::AudioWav,
                Preset::Best,
                Preset::SubtitlesOnly,
            ] {
                let args = build_download_args(&settings, preset, "url", false);
                assert!(!args.iter().any(|arg| arg == "--audio-quality"));
            }
        }
        let legacy: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(legacy.audio_quality, AudioQuality::Best);
        let json = serde_json::to_string(&Settings {
            audio_quality: AudioQuality::Kbps320,
            ..settings()
        })
        .unwrap();
        assert_eq!(
            serde_json::from_str::<Settings>(&json)
                .unwrap()
                .audio_quality,
            AudioQuality::Kbps320
        );
    }

    #[test]
    fn audio_mp3_extracts_without_merge_format() {
        let args = build_download_args(&settings(), Preset::AudioMp3, "https://youtu.be/x", true);
        assert!(args.contains(&"-x".to_string()));
        assert!(args.contains(&"mp3".to_string()));
        assert!(!args.contains(&"--merge-output-format".to_string()));
    }

    #[test]
    fn subtitles_only_skips_download_and_media() {
        let args = build_download_args(
            &settings(),
            Preset::SubtitlesOnly,
            "https://youtu.be/x",
            true,
        );
        assert!(args.contains(&"--skip-download".to_string()));
        assert!(args.contains(&"--write-subs".to_string()));
        assert!(args.contains(&"--convert-subs".to_string()));
        assert!(args.contains(&"srt".to_string()));
        // No media format selection, no merge container.
        assert!(!args.contains(&"-f".to_string()));
        assert!(!args.contains(&"--merge-output-format".to_string()));
        assert!(!args.contains(&"--embed-subs".to_string()));
    }

    #[test]
    fn audio_convert_presets_use_their_format() {
        for (preset, fmt) in [
            (Preset::AudioMp3, "mp3"),
            (Preset::AudioM4a, "m4a"),
            (Preset::AudioOpus, "opus"),
            (Preset::AudioFlac, "flac"),
            (Preset::AudioWav, "wav"),
        ] {
            let args = build_download_args(&settings(), preset, "https://youtu.be/x", true);
            assert!(args.contains(&"-x".to_string()), "{preset:?}");
            assert!(args.contains(&fmt.to_string()), "{preset:?}");
            assert!(preset.is_audio());
        }
        assert_eq!(Preset::ALL.len(), 15);
    }

    #[test]
    fn split_chapters_arg_only_when_enabled() {
        let mut s = settings();
        let args = build_download_args(&s, Preset::Best, "https://youtu.be/x", true);
        assert!(!args.contains(&"--split-chapters".to_string()));
        s.split_chapters = true;
        let args = build_download_args(&s, Preset::Best, "https://youtu.be/x", true);
        assert!(args.contains(&"--split-chapters".to_string()));
        // …but never for subtitles-only (nothing to split).
        let args = build_download_args(&s, Preset::SubtitlesOnly, "https://youtu.be/x", true);
        assert!(!args.contains(&"--split-chapters".to_string()));
    }

    #[test]
    fn output_dir_override_wins_over_settings_folder() {
        let s = settings();
        let dir = std::path::Path::new("/somewhere/else");
        let args = build_download_args_full(
            &s,
            Preset::Best,
            "https://youtu.be/x",
            true,
            None,
            Some(dir),
        );
        let pos = args.iter().position(|a| a == "-o").unwrap();
        assert!(
            args[pos + 1].starts_with("/somewhere/else"),
            "{}",
            args[pos + 1]
        );
    }

    #[test]
    fn format_bytes_scales() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1536), "1.5 KB");
        assert_eq!(format_bytes(341_000_000), "325 MB");
        assert_eq!(format_bytes(2_500_000_000), "2.3 GB");
    }

    #[test]
    fn playlist_entries_parse_and_skip_unusable() {
        let text = concat!(
            "{\"id\":\"v1\",\"title\":\"One\",\"webpage_url\":\"https://youtu.be/v1\"}\n",
            "WARNING: something\n",
            "{\"id\":\"v2\",\"title\":\"Two\",\"url\":\"https://youtu.be/v2\"}\n",
            "{\"id\":\"v3\",\"title\":\"No URL at all\"}\n",
            "{\"id\":\"v4\",\"url\":\"v4\"}\n",
        );
        let entries = parse_playlist_entries(text);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, "v1");
        assert_eq!(entries[1].url, "https://youtu.be/v2");
    }

    #[test]
    fn info_size_and_resolution_helpers() {
        let info =
            parse_info_json("{\"id\":\"x\",\"height\":1080,\"filesize_approx\":5242880}").unwrap();
        assert_eq!(info.size_bytes(), Some(5_242_880));
        assert!(info.size_is_approx());
        assert_eq!(info.resolution_text().as_deref(), Some("1080p"));
    }

    #[test]
    fn sponsorblock_arg_only_when_enabled() {
        let args = build_download_args(&settings(), Preset::Best, "https://youtu.be/x", true);
        assert!(!args.contains(&"--sponsorblock-remove".to_string()));
        let mut s = settings();
        s.sponsorblock_remove = true;
        let args = build_download_args(&s, Preset::Best, "https://youtu.be/x", true);
        let pos = args
            .iter()
            .position(|a| a == "--sponsorblock-remove")
            .unwrap();
        assert_eq!(args[pos + 1], "all");
    }

    #[test]
    fn playlist_override_beats_global_setting() {
        // Global off + per-download "whole playlist".
        let args = build_download_args_with_playlist(
            &settings(),
            Preset::Best,
            "https://youtu.be/x",
            true,
            Some(true),
        );
        assert!(args.contains(&"--yes-playlist".to_string()));
        assert!(!args.contains(&"--no-playlist".to_string()));
        assert!(!args.contains(&"--playlist-items".to_string()));
        // Global on + per-download "just this video".
        let mut s = settings();
        s.allow_playlists = true;
        let args = build_download_args_with_playlist(
            &s,
            Preset::Best,
            "https://youtu.be/x",
            true,
            Some(false),
        );
        assert!(args.contains(&"--no-playlist".to_string()));
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--playlist-items", "1"]));
        // No override follows the global setting.
        let args = build_download_args(&s, Preset::Best, "https://youtu.be/x", true);
        assert!(args.contains(&"--yes-playlist".to_string()));
    }

    #[test]
    fn rate_limit_arg_only_when_set() {
        let args = build_download_args(&settings(), Preset::Best, "https://youtu.be/x", true);
        assert!(!args.contains(&"--limit-rate".to_string()));
        let mut s = settings();
        s.rate_limit_kbps = 2048;
        let args = build_download_args(&s, Preset::Best, "https://youtu.be/x", true);
        let pos = args.iter().position(|a| a == "--limit-rate").unwrap();
        assert_eq!(args[pos + 1], "2048K");
    }

    #[test]
    fn extra_args_come_before_url_and_win() {
        let mut s = settings();
        s.extra_args = "--limit-rate 5M --retries 3".into();
        let args = build_download_args(&s, Preset::Best, "https://youtu.be/x", true);
        let pos = args.iter().position(|a| a == "--limit-rate").unwrap();
        assert!(pos < args.len() - 2);
        assert!(args.contains(&"5M".to_string()));
    }

    #[test]
    fn split_extra_args_handles_quotes() {
        assert_eq!(
            split_extra_args(r#"--remux-video mp4 --write-info-json --paths "D:\My Videos""#),
            vec![
                "--remux-video",
                "mp4",
                "--write-info-json",
                "--paths",
                r"D:\My Videos"
            ]
        );
        assert_eq!(split_extra_args(""), Vec::<String>::new());
        assert_eq!(split_extra_args("  --a  'b c' "), vec!["--a", "b c"]);
    }

    #[test]
    fn playlist_items_validation_and_args() {
        assert_eq!(
            validate_playlist_items("1, 3,5-8").as_deref(),
            Some("1,3,5-8")
        );
        assert_eq!(validate_playlist_items(" 2 ").as_deref(), Some("2"));
        for bad in [
            "", "0", "3-1", "1,,2", "1; rm", "abc", "1-", "-3", "100001", "1 - x",
        ] {
            assert_eq!(validate_playlist_items(bad), None, "{bad}");
        }
        let args = build_download_args_selected(
            &Settings::default(),
            Preset::Best,
            "https://example.com/list",
            false,
            None,
            None,
            Some("2,4-5"),
        );
        let pos = args.iter().position(|a| a == "--playlist-items").unwrap();
        assert_eq!(args[pos + 1], "2,4-5");
        assert!(args.contains(&"--yes-playlist".to_string()));
        let args = build_download_args_selected(
            &Settings::default(),
            Preset::Best,
            "https://example.com/list",
            false,
            None,
            None,
            Some("1;evil"),
        );
        assert!(!args.iter().any(|a| a.contains("evil")));
    }

    #[test]
    fn progress_parsing() {
        match parse_progress_line("[download]  42.3% of  123.45MiB at  5.67MiB/s ETA 00:12") {
            ProgressEvent::Progress {
                percent,
                total,
                speed,
                eta,
            } => {
                assert!((percent - 42.3).abs() < 0.01);
                assert_eq!(total.as_deref(), Some("123.45MiB"));
                assert_eq!(speed.as_deref(), Some("5.67MiB/s"));
                assert_eq!(eta.as_deref(), Some("00:12"));
            }
            other => panic!("unexpected: {other:?}"),
        }
        assert!(matches!(
            parse_progress_line("[download] Destination: C:\\Videos\\a.mp4"),
            ProgressEvent::Destination(_)
        ));
        assert_eq!(
            parse_progress_line("[download] C:\\Videos\\a.mp4 has already been downloaded"),
            ProgressEvent::AlreadyDownloaded
        );
        assert_eq!(parse_progress_line("random noise"), ProgressEvent::Other);
    }

    #[test]
    fn info_parsing() {
        let info = parse_info_json(
            r#"{"id":"abc","title":"Hello","uploader":"Chan","duration":61.0,
                "extractor_key":"Youtube","webpage_url":"https://youtu.be/abc"}"#,
        )
        .unwrap();
        assert_eq!(info.display_title(), "Hello");
        assert_eq!(info.display_uploader().as_deref(), Some("Chan"));
        assert_eq!(format_duration(61.0), "1:01");
        assert_eq!(format_duration(3661.0), "1:01:01");
        assert!(!info.is_playlist());
    }

    #[test]
    fn archive_matching() {
        let text = "youtube abc123\nvimeo 999\n";
        assert!(archive_contains(text, "YouTube", "abc123"));
        assert!(!archive_contains(text, "YouTube", "Abc123"));
        assert!(archive_contains("YouTube AbC123\n", "youtube", "AbC123"));
        assert!(!archive_contains("YouTube AbC123\n", "youtube", "abc123"));
        assert!(!archive_contains(text, "youtube", "nope"));
        assert!(!archive_contains(text, "", "abc123"));
    }

    #[test]
    fn playlist_rejects_invalid_schemes_and_uses_valid_fallback() {
        let entries = parse_playlist_entries(concat!(
            "{\"webpage_url\":\"httpx://invalid.example/video\",\"url\":\"https://valid.example/video\"}\n",
            "{\"url\":\"http:garbage\"}\n",
            "{\"url\":\"https:///no-host\"}\n",
            "{\"url\":\"ftp://invalid.example/video\"}\n"
        ));
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].url, "https://valid.example/video");
    }
}
