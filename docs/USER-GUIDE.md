# ytTrayDL User Guide

Use the [short introduction](../README.md) to install ytTrayDL and queue your first
links. This guide covers settings, media tools, command-line use and known limits.

## Main Window and Batch Links

On Windows, Downloads opens by the bottom-right corner of the work area.
Its default height is about 60% of the usable screen. One left-click on the tray
icon opens it, and the next hides it. The window X also hides it; downloads
continue. To quit, choose **Exit ytTrayDL**. Turn off **Dock Downloads by the
tray** in Settings > Advanced > General > Tray & Startup to use the normal resizable
window and your saved close action.

To hide the icon itself, open Settings > Advanced > General and turn off
**Show Tray Icon**. ytTrayDL asks you to confirm and explains how to get it back.

Paste one or more web links into the multiline editor. Enter adds a line;
**Queue downloads** or **Ctrl+Enter** queues valid links with your defaults and
per-domain quality rules. **Review options** opens the per-link download prompts.
Paste alone does not start a download. You can use **Paste** to append clipboard
text, **Clear** to empty the editor and **Undo Clear** to recover that draft while
the editor is empty. The one-level backup stays in memory and ends after a
successful submission.

A batch accepts up to 100 unique links, 64 KiB of text and 8 KiB per URL.
Oversized input is rejected as a whole. Within those limits, invalid lines remain
in the editor after valid links queue; the summary counts duplicates and links
already queued with the same quality. See the [batch-input details](MANUAL-BATCH-INPUT.md).

The queue is in the main Downloads window. Use job controls to pause, cancel,
resume or reorder jobs. Open **Finished this session** or **History** to see
earlier jobs. **Saved links and notices** appears when it has entries.

A failed job explains the problem next to its controls. **Open Tools** goes to
ffmpeg settings when the error points there; it never installs anything.
**Details** shows the original error. **Copy problem report** copies only the app
version, platform, and problem type. It sends nothing and omits links, titles,
paths, and logs. The quality label on a finished job names the requested preset,
not the resolution confirmed in the file. If a job failed, its folder may contain
incomplete files.

Select the top-right gear to open Settings. **Edit defaults** opens Downloads
settings, where you can change the quality and destination. **Open folder**
opens the current destination. **Local tools** opens Player, Lyrics & Tags or
Video Encoder. Each required tool has a status; **Set up tools** opens Settings
when a tool is missing. Tool setup progress shows its stage, bytes, speed and
ETA when available. Its Cancel button affects only that tool operation.

Settings, the separate Downloads window, Player, Lyrics & Tags, and Video
Encoder share a 760 × 640 default size when space allows. You can still resize
them. The tray panel and quick prompts keep their own sizes.

In Settings, the highlighted **View** button shows whether you are in
**Everyday** or **Advanced**. Choose **General**, **Downloads**, **Rules** or
**Tools** in the row below. You can open **Rules** from either view; it switches
to Advanced automatically. **Everyday** shows common options. Detailed tray
behavior, audio quality, subtitle languages and playlist rules are in
**Advanced**. Hidden options still apply, and switching views does not reset
values or rule drafts.

Use **Previous** or **Next** at the bottom to move through a category's pages.
On the Rules page, choose a rule group directly, or use **Back** and **Next
group** at compact sizes. Lists and value choices still use pages where
necessary. The older [Settings layout notes](SETTINGS-POLISH-0.14.0.md)
describe a previous layout.

## Everyday Use

1. Run `yttraydl.exe` to open the main window. Closing it follows your chosen
   close action; the default asks what you want to do. Start-with-Windows and
   `--background` launches begin in the tray without opening the main window.
2. Paste links into the main editor and click Queue or Review Options to submit
   them. To act on links you copy, enable clipboard monitoring.
3. **Ask mode (default):** copying a recognized media link opens a prompt with
   the video's title, quality choice and Download / Later / Not now / Ignore.
4. **Auto-download mode:** clipboard links download with your default quality
   and folder. Notification settings control completion and failure notices;
   you can inspect results and errors in Downloads.

The optional **Video Encoder** opens from **Local tools…**, the tray, or
`yttraydl.exe --converter`. It converts local files to MP4, MKV or WebM using
ffmpeg. Video profiles include
H.264, HEVC, VP9 and AV1, plus selectable encoding quality. Audio-only MP3,
M4A, FLAC and Opus profiles extract or convert the first audio stream, with
optional lossy bitrate selection; FLAC remains lossless. HEVC and AV1
require an ffmpeg build with the corresponding encoder; AV1 can be slow.
For one file, select a new output filename with the matching extension. For a batch, select multiple
files and an existing output folder; files are converted sequentially to
`<name>.converted.<extension>`. Before starting, the batch rejects existing
outputs and colliding names. A batch stops on the first error or cancellation;
completed outputs are kept and a partial output may remain. Closing the
window leaves conversion running. An optional start/end trim in seconds can be
applied to a single file or every item in a batch. For compatible codecs and
encoder-default settings, ffprobe is used to attempt lossless stream-copy;
otherwise the selected profile is re-encoded. Stream-copy cuts can start at an
earlier keyframe and are not frame-accurate; timestamps and duration can differ
from the requested range. Set a quality, crop, resize, rotation, bitrate or hardware encoder
to require re-encoding. Removing audio alone can still use stream-copy. If ffprobe is missing or cannot determine compatibility,
the app re-encodes. A failed copy attempt falls back to re-encoding only after
its isolated partial file is cleaned up. Copy output is published without
overwriting via a hard link, which requires filesystem support; publication failure
stops the batch. Interruptions may leave a temporary `.yttraydl-trim-*` directory.
Status and the completion summary identify the methods used. Optional numeric cropping is
applied before a fit-within resize preset (480p through 4K); resizing preserves
aspect ratio and does not upscale. Rotation (90°, 180° or 270°) is applied
after cropping and before resizing. Audio can be removed from video outputs.
Crop coordinates are in source pixels, and
ffmpeg can adjust offsets at frame edges; some encoders require even crop
dimensions. Batch inputs can be reordered or removed before conversion. Live
status reports the current file and encoded media time. When ffprobe can read
a container duration, an approximate per-file percentage and ETA are also shown;
trim, unusual timestamps and variable encoding speed can make estimates
inaccurate. If duration is unavailable, conversion still runs without an
estimate. Optional NVIDIA NVENC, Intel Quick Sync and AMD AMF video encoders are
available for H.264 or HEVC MP4/MKV profiles. They require a compatible GPU,
driver and ffmpeg build; failures do not silently fall back to software. Hardware
uses encoder-default quality rather than the software CRF choices. Hardware
encoding has not been tested on real Windows hardware.

The optional **Lyrics & Tags** window opens from **Local tools…**, the tray,
or `yttraydl.exe --tags`. Load a local MP3, M4A, FLAC, OGG or Opus
file to inspect title, artist, album, album artist, track, date, genre and
lyrics detected by ffprobe. Embedded JPEG or PNG artwork can be exported to a
new image file without modifying the input. You can also choose a JPEG or PNG
(up to 10 MiB) to replace embedded artwork in a new MP3, M4A or FLAC copy.
Edit the fields or enter missing lyrics manually. An optional online search sends
the entered title and artist to LRCLIB only when you click Search; review and
choose a result to fill an empty lyrics field. Search needs an internet
connection and curl; results may be inaccurate or unavailable. Export creates a
new file with the same extension. The original and existing output files are not overwritten. Detected
lyrics are not deliberately replaced; ffmpeg remuxing may omit or alter tags,
lyrics or artwork it cannot represent, so verify the copy. ffmpeg and ffprobe
are required for tag inspection and export, and a failed or cancelled export
may leave a partial output. Closing the window leaves the job running.

The [roadmap](../ROADMAP.md) records outstanding interactive Windows and release
verification; see the [hardware matrix](HARDWARE-ENCODING-MATRIX.md) and
[installer checklist](INSTALLER-VERIFICATION.md). Earlier hosted installer CI
covers a superseded installer; physical interactive checks and qualification of
the current release installer remain separate.

The optional **Player** opens from **Local tools…**, the tray, or
`yttraydl.exe --player`. If ffplay is missing, playback does not start. Use
Media & playback options to select it or open the official FFmpeg downloads
page; clear an invalid explicit path to allow auto-detection next to ffmpeg or
on PATH. The managed ffmpeg download does not include ffplay. Network URL
playback was evaluated and remains deferred; the player is local-only.
It manages a queue of up to 500 local audio and video files, with reorder,
remove, repeat, previous, next and stop. Add a folder to scan for supported media
in its subfolders; the cancellable scan skips symbolic links and Windows reparse
points and has entry, depth and queue limits. Inaccessible entries are reported.
You can also import UTF-8 M3U/M3U8 playlists: relative paths resolve against the
playlist folder, while URLs, network-share entries and nested playlists are
skipped. Import appends paths only; it never fetches media or starts playback.
Export writes a UTF-8 M3U/M3U8 with absolute paths to a new file; existing
files are never overwritten. It rejects queues containing network shares, URLs,
non-UTF-8 or multiline paths, and an I/O failure may leave a partial file.
Filter the queue by path without changing
playback order; Up and Down move entries within the full queue, including hidden
items. Remove duplicate paths keeps the first occurrence and preserves the
selected track; it compares paths lexically without accessing files or ignoring
case. In Media & playback options, you can
explicitly save or replace one queue, append its entries later, or delete the
saved queue. Saving records file paths in `player-queue.json` in the normal or
portable app data folder; it does not save media or automatically resume
playback. The queue is otherwise session-only. A normal installation stores app
data separately from the application folder; see the
[uninstall data-safety warning](INSTALLER-VERIFICATION.md#uninstall-data-safety).
Playback uses a separate ffplay window: Space pauses, arrows seek, 9/0 adjust volume and
M mutes. Closing that playback window advances the queue; closing the manager
does not stop playback. The starting volume applies when each track starts.
Use Save player options and Restore player options to explicitly store or
restore the ffplay path, starting volume and repeat preference in app data.
Restoring options never starts playback. The options section scrolls separately
on smaller windows.
ffplay is **not** included in the managed ffmpeg download or installer; install
it separately, put it next to the selected ffmpeg or on PATH, or select its
executable in the player options. Network playback is not supported; playlist files are imported into the queue,
not played directly. The player and its Windows shortcuts have not yet been interactively
verified on Windows.

Launch `yttraydl.exe --downloads` to request the Downloads window, including
from an already running instance. The current release installer does not offer
separate desktop shortcuts for individual modules.

Right-click the tray icon to pause monitoring, switch modes, open Settings,
open the download folder, and more. Left-click toggles the control panel —
click once to show it, click again to hide it.

## Highlights

- **Real clipboard events, not polling** — ytTrayDL registers as a Windows
  clipboard format listener (`AddClipboardFormatListener` /
  `WM_CLIPBOARDUPDATE`), so clipboard detection uses Windows notifications instead of a polling loop. This is not a zero-CPU guarantee.
- **Per-domain rules** — ignore a domain forever, auto-download from the
  ones you trust, allow extra domains beyond the built-in list.
- **Sensible scope** — by default only known video/audio sites trigger it;
  ordinary web links don't. Switch to "any link" if you use yt-dlp's
  long-tail sites.
- **Duplicate checks** — re-copying a link within the configured dedupe window
  does not trigger it again. When the download archive is enabled, yt-dlp skips
  previously downloaded videos; the popup offers "Download anyway".
- **Progress you can see** — live percent, speed and ETA in the Downloads
  window, parsed from yt-dlp's own output.
- **Full queue control** — in the main Downloads window: reorder what's next,
  pause and resume (yt-dlp can continue a partial file when the source permits),
  retry failures with their original quality, and pause
  or cancel everything at once — Pause all is in the tray menu too.
- **Quality by domain** — pin a quality per site ("this domain always
  ≤720p, that one always MP3"): the popup starts there and
  auto-downloads use it too.
- **Playlists, your call each time** — a playlist link asks in the popup:
  just this video, or the whole playlist.
- **Cleaner downloads** — optional SponsorBlock segment removal,
  a Windows taskbar progress bar while downloads run, an optional
  finish sound, and drag-and-drop: drop a text file of links onto
  the panel and they're processed like copied links.
- **A popup that shows its work** — thumbnail, resolution and
  approximate size before you commit, a per-download "Save to"
  folder, and a "Later" button that parks the link in the Downloads window's
  Saved for later list for when you're ready.
- **Subtitles-only and audio your way** — a preset that fetches
  just the subtitle files (`.srt`, no video or audio), and audio
  presets for MP3, M4A, Opus, FLAC, WAV or the original format.
  Settings → Downloads → Quality offers encoder quality or 128–320 kbps
  for MP3, M4A and Opus; this cannot improve the source quality.
  Original and lossless audio are unaffected. yt-dlp may preserve an
  existing matching audio format instead of re-encoding it, so the chosen
  bitrate is a conversion target, not a guarantee.
- **Channel watcher** — subscribe to channels or playlists and
  new uploads download themselves on an interval you choose
  (hourly by default).
  The first check only takes stock; no back-catalogue dumps.
- **Set-and-forget safety nets** — a failure banner with one-click
  retry, a low-disk-space guard that pauses the queue, an optional
  action when the queue empties (sound / sleep the PC / exit),
  a post-download command hook, chapter splitting, and a true
  portable mode (`portable.txt` next to the exe).
- **Hide the tray icon if you want** — with three ways back: relaunch
  ytTrayDL, press **Ctrl+Alt+G**, or run `yttraydl.exe --show`. The
  confirmation dialog explains this before hiding, so you can't lock
  yourself out.
- **Guided tool setup** — when yt-dlp or ffmpeg is missing, **Set up tools**
  opens the corresponding Settings section. Explicitly choose an existing copy
  or install a managed one from the provider. Best-quality merging and MP3
  conversion need ffmpeg; Setup itself does not download either tool.
- **Visible tool updates** — Downloads and Settings show the actual download
  stage, bytes, total, speed and ETA when available. Cancel stops that operation
  and preserves the previous managed tools; a failed worker offers retry.
- **Closing the main window is your choice** — the X button asks: Exit,
  minimize to tray, minimize to taskbar, or hide entirely (keeps
  running in the background; **Ctrl+Alt+G**, relaunching, or `--show`
  brings it back). Tick "Remember my choice" to stop being asked, and
  change it any time in Settings → General.
- **Private by design** — no accounts or telemetry. Network traffic includes
  yt-dlp requests, thumbnail fetches, and explicit update checks or component
  install/update requests. Settings and history stay on your PC in
  `%APPDATA%\ytTrayDL` (or the portable data folder).

## Historical Screenshots

These older captures show layouts before v0.15.3. See the [README](../README.md#screenshots)
for newer user-provided captures. The main window and Settings use compact framed
panels and paged controls.

![Control panel](screenshots/panel.png)

Copy a link and the popup asks first — title, quality, one click
to download:

![Link detected popup](screenshots/popup.png)

Settings opens in its own window — one tab at a time. General: clipboard behaviour, tray & startup, popup
position, what happens when the queue empties:

![Settings — General](screenshots/settings.png)

Downloads: folder, filename template, default quality,
subtitles, SponsorBlock, split chapters, the low-disk guard
and a post-download command:

![Settings — Downloads](screenshots/settings-downloads.png)

Domains & rules: ignored / auto-download / allowed domains,
quality pins per domain, and the channel watcher:

![Settings — Domains & rules](screenshots/settings-domains.png)

yt-dlp: managed yt-dlp and ffmpeg updates, settings
export/import, and the data folder:

![Settings — yt-dlp](screenshots/settings-ytdlp.png)

Hiding the tray icon is always explained first — and always
recoverable:

![Hide the tray icon dialog](screenshots/hide-icon.png)

## Quick start

Two ways to get it from the
[Releases page](https://github.com/SeanShaffer88/ytTrayDL/releases)
— downloads are 64-bit (`-x64`) builds. The release workflow is configured
to attach a checksummed, sanitized summary of its synthetic real-media field
run and converter-media tests;
that summary does not establish physical hardware or interactive GUI behaviour:


- **Installer** — `ytTrayDL-vX.Y.Z-x64-Setup.exe`: a per-user installation is
  available without admin rights, with a Start-menu shortcut and uninstaller.
  The current release installer does not download media tools or offer separate
  module desktop shortcuts. Settings and history normally live separately in
  `%APPDATA%\ytTrayDL`. **Keep personal files and downloads outside the chosen
  install folder:** the uninstaller may remove everything inside it. Move or
  back up any such files before uninstalling; see the
  [data-safety warning](INSTALLER-VERIFICATION.md#uninstall-data-safety).
- **Portable** — `ytTrayDLPortable_X.Y.Z.paf.exe`: run it and choose a
  writable folder. Run `ytTrayDLPortable.exe` in that folder to start the
  app. The launcher keeps app data in the package `Data` folder.

Then:

1. Run the app. If yt-dlp is missing, select **Set up tools** and then **Install**
   for an online managed download, or **Choose…** to select an existing copy.
   Opening Settings alone does not download tools. Progress and cancellation are
   available in Downloads and Settings.
2. If ffmpeg is missing, use **Set up tools** again and install or choose it.
   It is needed for merging and conversion; the managed package includes ffprobe.
   A configured ffmpeg path overrides managed copies even when that path is
   missing: choose a valid file or clear the custom path in **Settings → Tools**.
3. Paste permitted links into the main window and queue them, or enable clipboard
   monitoring and copy a supported link.

Optional: enable **Start with Windows** in Settings (per-user, no admin needed).
Existing tools may also be placed beside the application or on PATH. Tool presence
alone does not verify that an existing executable works. The old Inno Setup tool
page and `/TOOLSDOWNLOAD` options apply only to the superseded Inno installer,
not the current release installer.

The same provider is available without the GUI:
`yttraydl.exe --provision-tools all --report C:\\ExistingFolder\\new-report.json`.
Selection may be `all`, `yt-dlp`, or `ffmpeg`; the report path must be new and
its parent must exist. This mode does not start clipboard monitoring or a
second UI instance. See the historical [Inno tool notes](INSTALLER-TOOLS.md)
and [security details](../SECURITY.md) for provider verification limits.

## Configuration tour

Select **Advanced** first to see every section described below. Everyday mode
shows the common subset; any hidden values and rules remain in effect.

**Settings → General** — monitoring on/off, default action (Ask /
Auto-download), detection scope, popup position and auto-close timer,
dedupe window, which notifications you want (finished / failed /
auto-start, an optional finish sound, opening the download folder
on finish), tray icon visibility,
start-with-Windows, and what
happens when the download queue empties (nothing / a sound / sleep
the PC / exit).

**Settings → Downloads** — download folder, file-name template, default
quality preset (Best, up to 2160p/1440p/1080p/720p/480p/360p, audio
MP3/M4A/Opus/FLAC/WAV/original, subtitles-only, or a custom yt-dlp
format string), container (MP4/MKV/original), embed
thumbnail/metadata/subtitles, playlist behaviour, SponsorBlock
segment removal, chapter splitting, simultaneous download count, a
speed limit, auto-retry for failed downloads, a low-disk-space
guard, a post-download command, extra yt-dlp arguments, and
browser cookies from a dropdown (Chrome, Edge, Firefox, Brave, Opera,
Vivaldi, Chromium, or a custom value for signed-in content; yt-dlp handles
browser-cookie access).

**Settings → Rules** — the ignored / auto-download / allowed
domain lists, per-domain quality pins, the channel watcher
(subscriptions + poll interval), and ignored specific links, with
the rule order explained.

**Settings → Tools** — the yt-dlp/ffmpeg copies in use, one-click
install/update, a "Check for yt-dlp updates" button that compares
your copy against the latest GitHub release, and export/import of
all settings (rules included) as a JSON file — plus the config
folder, clear-download-history, and a reset-all-settings
Danger zone.

**Tray menu** — pause/resume monitoring, auto-download toggle, "Download
from clipboard" (acts on what's copied *now*), Downloads, download
folder, pause/resume all downloads, Settings, start-with-Windows,
hide icon, About, Exit.

**Command line**

| Argument | Effect |
| --- | --- |
| `yttraydl.exe --show` (or `--settings`) | Open the main window; an existing instance also restores its tray icon. The legacy `--settings` alias does not open Settings directly. |
| `yttraydl.exe --background` | Start in the tray without opening the panel (used by Start-with-Windows). |
| `yttraydl.exe https://…` | Treat the URL like a copied link (opens the download popup). |

**Your data** — a normal installation keeps app data in `%APPDATA%\ytTrayDL`:
`settings.json`, `download-archive.txt` (yt-dlp's already-downloaded
list), `history.json`, `saved.json` (Saved-for-later links),
`watch.json` (channel-watcher state), `yttraydl.log` (diagnostics),
and `bin\` (the managed yt-dlp/ffmpeg copies). Portable mode moves
this app data into a `ytTrayDL-data` folder beside the exe when a
`portable.txt` file sits next to it. Keep personal files and download folders
outside an installed app's directory; the current release uninstaller may remove
all files and subfolders inside that directory, not just the program's files.

## Window geometry module

On Windows, the application keeps normal window bounds in `window-state.json` in its own
configuration directory, alongside settings. Main retains its position; Settings
and Downloads retain their sizes but open at the main window's current position.
Auxiliary windows are clamped to the main monitor's work area and can be moved
independently while open. Hidden, minimized and maximized states are not restored.
Transient prompts keep their separate anchors. Missing or invalid saved geometry
uses the normal defaults.

The MIT-licensed `window_geometry` library module provides serializable bounds,
DPI scaling and work-area translation without starting background work. Native
window queries and changes stay in the platform adapter. Consumers can inspect
saved bounds explicitly:

```rust,no_run
use yttraydl::window_geometry::{WindowGeometries, WindowKind};
let saved = WindowGeometries::load();
let main_bounds = saved.get(WindowKind::Main);
```
## Building

Rust 1.89+ (stable). On Windows, install the MSVC C++ build tools and Windows
SDK for the `x86_64-pc-windows-msvc` target. The library (settings, URL detection, rules,
yt-dlp command building, download manager) is platform-independent and
covered by automated tests; the tray/Win32 parts compile for Windows.

```powershell
cargo build --release --locked --bin yttraydl --bin yttraydl-cli # produces target\release\yttraydl.exe on Windows
cargo test --locked            # full test suite
cargo clippy --all-targets --locked -- -D warnings
```

Windows 10 and 11, 64-bit, are the product target. Release downloads include the
tray application, a console companion, documentation and license notices.
yt-dlp and ffmpeg remain separate tools; install them through Settings, place
them beside the app, or select existing copies. Current release Setup does not
install them.

## Verification and Known Limits

Check the [CI results](https://github.com/SeanShaffer88/ytTrayDL/actions/workflows/ci.yml)
for the commit you use. Required checks cover formatting, linting, the full locked
test suite, Windows compilation and the supported Rust version. Hosted tests also
exercise synthetic local media and installer lifecycle scenarios on disposable VMs.
Those checks do not prove compatibility with every website, device or GPU.

See [DESIGN.md](DESIGN.md) for verification scopes and remaining limits.
The [0.8.0 qualification report](RELEASE-0.8.0.md),
[0.8.1 responsiveness notes](GUI-RESPONSIVENESS-0.8.1.md) and older
screenshots record historical work; their results do not qualify a newer binary.
Physical DPI transitions, monitor changes and hardware encoding need separate
runtime checks. Consult the [hardware matrix](HARDWARE-ENCODING-MATRIX.md)
and [installer checklist](INSTALLER-VERIFICATION.md) before relying on those paths.
## Contributing

Issues and pull requests are welcome. If you're changing code,
please run the project gate first (see [AGENTS.md](../AGENTS.md)):
`cargo fmt`, clippy on the host and the x86_64 Windows target,
and the full test suite — CI runs the same
checks. Historical screenshots in this guide are real captures from a
Windows machine; please don't add placeholder images.

## License

MIT — see [LICENSE](../LICENSE). ytTrayDL drives yt-dlp as a separate
program; yt-dlp is published by its authors under the Unlicense.

Settings value choices use radio buttons. Short groups are visible directly;
larger groups open in a radio-button menu. Use the category buttons and
Previous/Next to navigate Settings. Pages and long lists remain
paginated to keep Settings usable at compact sizes.

## Command line for local AI and scripts

Run the console companion next to the tray app. It does not start or control the tray.

```powershell
.\yttraydl-cli.exe --help
.\yttraydl-cli.exe presets
.\yttraydl-cli.exe plan "https://www.youtube.com/watch?v=VIDEO_ID" --preset p720 --output "D:\Media"
.\yttraydl-cli.exe inspect "https://www.youtube.com/watch?v=VIDEO_ID"
.\yttraydl-cli.exe download "https://www.youtube.com/watch?v=VIDEO_ID" --output "D:\Media"
.\yttraydl-cli.exe history
.\yttraydl-cli.exe saved
```

Every call returns one JSON object on standard output. Exit codes: 0 success,
2 bad arguments/settings, 3 yt-dlp unavailable, 4 download or inspection
failed. Plan is offline and writes nothing. Inspect fetches metadata only.
An explicit download writes media; only one item is selected unless you pass
`--playlist`. The download result lists reported final files when available.

The console uses the existing tool locations and download settings, including
quality, container and destination. For safety it ignores yt-dlp config
files and plugins, and by default also ignores browser sign-ins, custom
yt-dlp arguments, and the post-download command — pass
`--with-settings-cookies`, `--with-settings-extra-args`, or
`--run-completion-hook` to a download to opt in to exactly that one
setting. Use `--playlist-items 1,3,5-8` to download selected items of a
playlist. It uses the built-in filename template and leaves the tray queue,
settings, history, saved links, and archive unchanged. The history and
saved commands only read the existing tray records. A separate MCP server
is not required to call these commands from an AI with terminal access.
See [PARITY.md](PARITY.md) for the full GUI/CLI comparison.

For local media:

```powershell
.\yttraydl-cli.exe conversion-profiles
.\yttraydl-cli.exe convert ".\Input.mp4" ".\Output.webm" --profile webm --quality balanced --start 2.5 --end 8 --dry-run
.\yttraydl-cli.exe audio-tags ".\Song.mp3"
.\yttraydl-cli.exe playlist ".\Set.m3u"
.\yttraydl-cli.exe tag-copy ".\Song.mp3" ".\Tagged.mp3" ".\Edits.json"
.\yttraydl-cli.exe export-artwork ".\Song.mp3" ".\Cover.jpg"
.\yttraydl-cli.exe play ".\Song.mp3" --volume 40
```

Remove `--dry-run` to convert with ffmpeg. Conversion never overwrites an
existing output; create its parent folder first. If conversion fails after
starting, an incomplete output may remain. Audio tag inspection uses ffprobe
only on the selected file. Playlist inspection reports up to 5,000 local
entries without opening them, and skips remote entries. Playback opens ffplay
for one local file and returns once it closes; ffplay is not installed by the
app. To tag a copy, supply a JSON object such as `{"title":"New title"}`.
Accepted keys are title, artist, album, albumArtist, track, date, genre, and
lyrics. Unspecified fields and existing lyrics are kept; some other tags may
not survive remuxing. Use an optional `--artwork FILE` for a local JPEG or PNG.
The tray still handles online lyric lookup and its interactive player queue.
