# Changelog

## [0.18.0] - 2026-12-19

### Added
- docs/COMPATIBILITY.md (tested sites and formats, last checked 2026-12-19).
- docs/SUPPORT.md (report categories; no guaranteed response time).
- docs/ROADMAP.md (data loss and security first).
- SiteChanged and Permission failure kinds with next steps.

### Changed
- Free offer stated plainly in README.md and About: no ads, donations, account, caps, bundled offers, or telemetry.
- Failure messages cover unsupported links, site changes, network trouble, and permission problems.

### Deprecated
- None.

### Removed
- None.

### Fixed
- None.

### Security
- None.

## [0.17.0] - 2026-12-17

### Added

- Add separate areas for links, defaults, tool status, and the queue. Keep the charcoal theme with a faint crimson edge.
- Explain common download failures and show a next step. Copy a short problem report without links, local paths, or raw logs.

### Changed

- Dock the Downloads panel at the bottom right on Windows. A tray click opens or hides it, and the window X hides it without quitting.
- Make Everyday and Advanced Settings clear. Keep advanced choices available and remove the section dropdown.
- Use a common opening size for the main work windows when space permits. Keep the tray panel compact.
- The Windows x64 release includes Setup, a PortableApps.com package, real-media test evidence, and SHA-256 checksums. Keep downloaded files outside the installation folder.
- This release does not restore download queues after a restart or measure the resolution of completed files. Downloads still depend on the source site and installed media tools.

### Deprecated

-

### Removed

-

### Fixed

- Label the quality shown in History as the requested preset, not the size of the finished video.

### Security

-

## [0.16.3] - 2026-12-13

- Add a Download Now button under the link box on the main window.
- The button uses your current defaults. It starts the downloads at once, with no separate queue step.
- The button stays off when the box holds no valid link. Bad lines stay in the box, as with Queue.
- The Queue button, Review Options, and Ctrl+Enter keep their current behavior.
- The Windows look of the new button is not yet tried by hand on Windows.

## [0.16.2] - 2026-12-13

- Replace the portable ZIP with a real PortableApps.com package, `ytTrayDLPortable_0.16.2.paf.exe`.
- Build the package with the shared DevTools PAF tools. The build checks the package tree before the build and reads the built file back after it.
- Keep all app data in the package `Data` folder. The launcher points the app at that folder. An upgrade replaces the app files and keeps `Data`.
- Use the app icon for the installer icon and the launcher icon. The installer carries a custom left-side banner.
- The release holds the Setup program, the PortableApps.com package, the media evidence file, and `SHA256SUMS.txt`. It holds no ZIP.
- The Windows look and the portable package run are not yet tried by hand on Windows.

## [0.16.1] - 2026-12-13

- Warn in Settings when the download folder sits inside the app folder. The uninstaller removes the app folder and all files in it.
- Keep the default download folder outside the app folder in all cases. The last-resort fallback now uses the system temp folder, not a folder next to the program.
- Show the 100-link queue limit in the main window, before you queue.
- Make the ffplay missing message clearer. It states that ffplay ships with full FFmpeg builds and that the managed ffmpeg download does not include it.
- Add an About note on site changes, network use and the local-only player.
- Add `docs/SECURITY.md`. It states the tool trust model in plain words: ffmpeg uses a SHA-256 check only; yt-dlp uses a pinned OpenPGP key.
- Add an upstream limits section to `docs/PARITY.md`. Site breakage and format problems come from yt-dlp and the site.
- List the app-owned files in `docs/INSTALLER-VERIFICATION.md`. All other files in the app folder are user data at risk on uninstall.
- Hardware encoding stays off by default and stays labelled experimental. It is not verified on real GPUs.

## [0.16.0] - 2026-12-13

- Redesign the full interface for a calmer, more premium feel.
- Use a deeper, softer red accent. Primary buttons and selected chips now use a soft red fill with a thin accent line and cream text.
- Make the header band quieter. Reduce the red tint and use a thinner edge line.
- Put the paste area in a recessed well with a soft border.
- Group defaults, toggles and status in one quiet card on the main window.
- Use pill tabs on a quiet card in Settings. Make the section selector label smaller and lighter.
- Make Previous and Next controls in Settings thin text buttons.
- Show the site domain in each History line, before the time and quality.
- Tighten the type scale. Use wider, more consistent spacing and softer shadows.
- Keep all features, layout structure, keyboard shortcuts and contrast rules.
- Setup is now built with CrimsonInstall 0.17.0.

- Setup is now built with a newer version of the installer builder (CrimsonInstall
  0.15.0). If an upgrade fails or you press Cancel, Setup now puts your previous
  version back instead of leaving it broken. Uninstalling still removes
  everything inside the installation folder, so keep your downloads elsewhere.
  Not yet tried by hand on Windows.
- Behind the scenes: automatic testing now upgrades from the last published
  release to the new Setup and then uninstalls, using the same installer the
  release uses.

- Behind the scenes: update the JSON library to a version that fixes two
  reported security issues, and replace four withdrawn library versions.

## [0.15.4] - 2026-12-06

- Clarify empty custom tool paths and disable their Copy buttons, so they cannot
  replace the clipboard with an empty value. Give path-copy and clear actions
  distinct accessible names and avoid reserving space for unavailable clear actions.
- Label the Settings section menu **Jump to** to show that it navigates rather
  than filters the current page.
- Add user-provided v0.15.3 screenshots to the README with personal paths redacted.

## [0.15.3] - 2026-12-06

- Keep Downloads, Output Folder and Settings visible in the main window; move
  Player, Lyrics & Tags and Video Encoder into an optional **Local tools…** menu.
  Existing tray and direct-launch entry points remain available.
- Add an Everyday/Advanced Settings view. Everyday shows common download,
  monitoring and media-tool controls; Advanced retains rules and all existing
  options. Switching views does not change settings or discard rule drafts.
- Guide missing yt-dlp/ffmpeg setup from the main window to the relevant existing
  Settings section; installing or selecting tools remains an explicit action.
  Explain that an invalid custom ffmpeg path overrides managed copies.
- Give the main clipboard switches accessible names and checkbox roles; add
  headless coverage and an interactive Windows verification checklist. Actual
  Windows accessibility, player controls, shortcuts and hardware encoding remain
  unverified. The current release installer still does not download media tools.
- Document a source-reviewed uninstall data-safety risk in the current release
  installer: personal files inside its installation folder may be removed.
  Installer behavior was not changed or interactively verified here.

## [0.15.2] - 2026-12-02

- **Installer-only release; the program is unchanged from 0.15.1.**
  The setup is re-packed with CrimsonInstall v0.7.1, which fixes
  three installer bugs: the scope choices and checkboxes never held
  a checked state, so no marks showed and choices were silently
  ignored at install time (they now register, with bold marks); the
  packed installer icon was hidden from Windows by a
  resource-ordering bug in the packager, so the generic icon showed
  in the title bar and taskbar (fixed); and the welcome screen is
  cleaned up — tagline under the program name in smaller text that
  wraps, version on its own line, "View License Agreement" link
  removed, license button renamed **Read License**, darker crimson
  accent.

## [0.15.1] - 2026-12-01

- **Setup packager switched from Inno Setup to CrimsonInstall.**
  The release workflow now packs the portable payload with
  `packaging/build-setup.ps1` and `packaging/installer.toml` against
  the CrimsonInstall v0.6.0 stub, and the installer asset is renamed
  to `ytTrayDL-v<Version>-x64-Setup.exe`. `installer/yttraydl.iss`
  is kept in the tree, superseded. Two Inno-era behaviours are not
  carried over: the installer no longer downloads yt-dlp/ffmpeg
  during setup (install tools afterwards in **Settings → Tools**),
  and the optional desktop shortcuts for the Downloads / Converter /
  Lyrics and Tags / Player modes are no longer offered. The
  installed payload no longer includes `portable.txt`, so an
  installed copy keeps its data in `%APPDATA%\ytTrayDL` as before.

## 0.15.0 — Review fixes

- **Multi-monitor popup placement.** The download popup now
  positions inside the work area of the monitor containing the
  cursor, in DPI-converted points, instead of always using the
  primary monitor's size. Physical mixed-DPI behaviour remains
  unverified.
- **Playlist item selection.** The download argument builder
  accepts a validated `--playlist-items` selection
  (`build_download_args_selected` / `validate_playlist_items`);
  the CLI exposes it as `--playlist-items 1,3,5-8`. Invalid
  selections are rejected, never passed to yt-dlp raw.
- **CLI parity, opt-in.** `yttraydl-cli download` gains
  `--with-settings-cookies`, `--with-settings-extra-args` and
  `--run-completion-hook`. Defaults are unchanged: unattended
  calls still ignore the user's browser session, extra args and
  completion hook unless the matching flag is passed.
- **Hardware encoders labelled experimental** in the converter
  (labels and warning), matching the empty hardware matrix;
  software encoding remains the supported default. The Player
  window likewise states playback is unverified on real
  desktops.
- **Settings schema migration.** Settings now carry an explicit
  migration path (`CURRENT_SCHEMA_VERSION` = 2); v1 and
  pre-versioning files migrate upward on load/import, and a
  newer file's version is never downgraded.
- **Docs.** New `docs/PARITY.md` (single statement of GUI/CLI,
  yt-dlp-subset and platform limits) and `QUALITY.md` (gate and
  evidence labels); screenshot capture list refreshed for the
  current windows.


## 0.14.0 — Compact Command Center and Batch Links

- Match Settings to the main window with a compact header, recessed tabs and section navigation, framed content and anchored page controls; choice menus use bounded pages without scrollbars.

- Condense the main window into a compact header, fixed two-row shortcut grid and larger multiline link editor.
- Queue multiple links with the current defaults and domain quality pins using Queue N Links or Ctrl+Enter; Enter remains a newline, and Review Options preserves per-link choices.
- Add explicit Paste, Clear and in-memory Undo Clear, with visible defaults, accepted/invalid/duplicate feedback and no automatic action on paste.
- Bound batches to 64 KiB, 8 KiB per link and 100 unique links; retain invalid lines and reject whole oversized edits or batches without partial queueing.
- Recognize uppercase HTTP(S) schemes and prevent duplicate in-flight URL/preset jobs across the running, queued and paused collections.

## 0.13.6 - Command line for local AI

- Local AI and scripts can now preview downloads, check video details, and download media without opening the tray app.
- Convert or play local media, inspect playlists, and update tags or export cover art without changing the source file.

## 0.13.5 — Main window spacing and placement

- Fill the main window space above the footer with navigation buttons.
- Open auxiliary windows at the main window position when possible, clamped to the monitor work area.

## 0.13.4 — Main window layout

- Remove the main window scrollbar and use the requested module button order and labels.
- Move detailed activity, saved links, ignored links, failure actions and tool progress to Downloads; configure tools in Settings.

## 0.13.3 — Trimming and verification

- Attempt compatible single and batch trims using stream-copy, with keyframe
  limitations, safe no-overwrite publication, and explicit re-encoding fallback.
- Improve ffplay discovery guidance and link to the official FFmpeg downloads.
- Add release real-media evidence, installer lifecycle and previous-stable
  checks, provisioning report verification, and release-repair asset tests.
- Record outstanding physical Windows, GPU and accessibility verification in
  the roadmap; mixed-DPI validation is deferred.

## 0.13.2 — Security and maintenance

- Added a private disclosure policy and dependency advisory tracking, plus
  dependency audit/policy and scheduled URL, clipboard and release-signature
  fuzz-smoke workflows.
- Added deterministic generated input checks, a cross-platform native fake
  downloader queue, cancellation, history and failure scenarios, contributor examples and extracted common
  GUI widgets into their own module.
- Documented least-privilege/offline tool setup and the current release-metadata
  checksum trust model. Added fail-closed yt-dlp release-signature verification
  against the pinned key; see the security policy for scope and rotation limits.
- See the security audit addendum for verification and limitations. Interactive
  Windows desktop behavior is not established by Linux or hosted CI alone.


## 0.13.1 — Installer and window improvements

### Module window focus

- Repeated module requests from the main panel and tray now request focus on
  the existing window, matching the single-instance launch-intent behavior.

### Main window and Rules navigation

- Use a non-resizable main window sized to the supplied reference, retaining
  saved position but not legacy sizes; small work areas can constrain it.
- Show Rules categories as a radio-button group when space permits, with a
  compact radio menu on smaller Settings windows.

### Reuse installed media tools

- Setup reuses available yt-dlp and ffmpeg and downloads only missing families;
  existing tools are not executed, overwritten or automatically updated.

## 0.13.0 — Window layout and Settings refresh

### Window layout refresh

- Refresh the main panel with a narrower default layout, a distinct status
  band, grouped link and engine cards, stacked controls and full-width module
  navigation. The body scrolls at compact sizes; footer actions stay fixed.
- Add direct radio-menu section navigation and section dividers in Settings.

### Settings choices

- Replace cyclic arrows for setting values with radio button groups. Large
  groups use a radio-button menu to fit compact Settings windows.

## 0.12.0 — Player playlist export and queue management

### Player queue management

- Remove duplicate queue paths on request while retaining order and selection.
- Defer queue clearing until after row rendering to avoid stale row indices.

### Module intent forwarding validation

- Exercise URL and all four module intents through the real Windows message
  receiver in a bounded two-process fixture, including a repeated player intent.


### Modular installation checks

- Extend installer lifecycle checks to cover requested and unrequested module
  shortcuts, their exact launch arguments, and preservation of saved player data.
- Add cross-module and malformed launch-intent tests.

### Player playlist export

- Export a local queue to a new UTF-8 M3U/M3U8 file without overwriting existing
  files. Reject paths that cannot safely round-trip in a local playlist.

## 0.11.0 — Converter, player and dark theme

### Player playlist import

- Import bounded UTF-8 M3U/M3U8 playlists into the local queue, without fetching
  URLs or opening referenced files during import.

### Player options

- Explicitly save and restore the player executable path, starting volume and
  repeat preference without starting playback. Bound the options panel height.

### Player folder scan

- Add local folders recursively using a cancellable, bounded background scan;
  skip symlinks and reparse points and report limits or inaccessible entries.

### Player queue search

- Filter queue paths without changing playback order; preserve the selected
  track when an earlier entry is removed.

### Optional saved player queue

- Explicitly save, append or delete a player queue in app data; no media or
  playback position is stored and nothing is automatically resumed.

### Dark theme tokens

- Align the shared dark canvas, surfaces, text and accent with FluentGruv dark
  tokens, use inverse text on bright primary actions, and strengthen custom
  focus outlines. Full light-theme, keyboard and Windows DPI validation remains.

### Converter progress

- Show approximate per-file progress and ETA using a bounded, cancellable
  ffprobe duration lookup; fall back to encoded time when duration is unknown.

### Hardware encoding

- Add opt-in NVENC, Quick Sync and AMF encoding for H.264/HEVC MP4 and MKV.
  Compatible hardware, drivers and ffmpeg encoders are required; real Windows
  hardware validation is outstanding.

## 0.10.0 — Local player foundation

- Add a separate local playback queue with repeat, reorder, remove and track controls.
- Add panel, tray and optional desktop shortcut access. Playback requires a
  separately installed ffplay and Windows interactive behavior is unverified.

## 0.9.0 — Converter and Lyrics & Tags

- Added audio download quality choices and an optional Downloads shortcut.
- Added an independent local video/audio converter, including sequential batches,
  trim, crop, resize, rotation, audio removal, quality and codec profiles.
- Added local lyrics/tag editing and artwork extraction/replacement in new copies,
  and opt-in online lyrics search. Existing files are not overwritten.
- Added panel, tray and optional desktop shortcut access for both modules.

Windows interactive behavior for the new modules and live online lyrics lookup
remain unverified. See the release notes and verification matrix for limitations.

## 0.8.2 — Settings Without Scrolling

- Replace the Settings scroll container with responsive pages, bounded section navigation and independently paginated rule lists.
- Keep draft inputs, custom values, tool progress and Cancel available as page capacity changes; preserve automatic saving and window geometry.
- Use bounded quality/browser choices so Settings popups do not introduce scrollbars.

## 0.8.1 — GUI Responsiveness Candidate

- Remove measured GUI stalls from cross-thread window-title queries; cache validated owned window handles and capture active geometry once per frame.
- Resolve tool/autostart status off-thread and reject stale snapshots instead of probing files and registry from status rendering.
- Show shared tool-download stage, bytes/total, speed/ETA and per-operation Cancel in Main and Settings; clear disconnected workers and allow retry.
- Keep the manual URL editor and progress/Cancel ahead of long warnings, elide tool paths with full-path Copy, and use supported Close text.
- Preserve existing small synchronous settings saves and the native-event repaint fallback; no zero-idle-CPU claim is made.

## Unreleased — Installer Tools

- Offer verified latest stable yt-dlp, ffmpeg, and ffprobe downloads during per-user setup, with an explicit offline option.
- Reuse the application's transactional managed-tool provider before installing application files; retain settings and prior tool generations on failure.
- Add unattended required/skip download modes and independent hosted install, upgrade, offline-failure, and uninstall preservation checks.

## Unreleased — Audit Fixes

- Preserve explicit clipboard reads after listener notifications and retry failed notification reads.
- Forward URL arguments to the running instance and restore hidden windows for the recovery hotkey.
- Stop repeated failed thumbnail requests and bound decoded image dimensions and allocation.
- Honor case-sensitive archive video IDs and enforce every quality preset's height cap.
- Ignore pending results for removed channel subscriptions and reject malformed playlist URLs.
- Keep cancelled download history within the existing 50-job limit and check disk space for new folders.
- Balance native mutex, event, registry and taskbar COM resources.
- Update locked rustix to 1.1.6 for RUSTSEC-2026-0486.

## 0.8.0 — 2026-11-04

Promotes the unpublished 0.7.1 validation candidate; its actual field results
remain historical evidence, with final 0.8.0 qualification required before release.

- Use a compact 600×420 main default, a scrolling body with reachable fixed footer, and an 800px-wide Downloads window with a shorter fresh empty default; preserve saved custom bounds.
- Let video-name columns expand around measured actions instead of fixed character cuts; keep full hover details and wrap narrow missing-engine actions.
- Paint subtle row/cell gridlines without changing list geometry; keep Monitoring and Auto-download controls exclusive to Main.
- Remember normal Main, Settings and Downloads window size/position; retain About position and keep transient prompts within the monitor work area.
- Preserve UTF-8 final paths, report subtitle-only output paths, enforce single-item playlist selection, and restore hidden windows reliably.
- Add real-tool media/process field validation and separate disposable Windows VM clean-install and 0.6.1-upgrade checks.
- Verify installed executable identity, shortcuts, startup command, uninstall registration, and synthetic user-data preservation using the actual library loaders.
- Update locked clipboard-win to 5.4.3 and async-executor to 1.14.1 while preserving Tokio 1.54.1 and Rust 1.89.
- Replace unsafe legacy uninstall records and retain exact optional-resource cleanup when upgrading from verified 0.6.1/0.7.0 inventories. See the [qualification contract](docs/RELEASE-0.8.0.md) for required gates and limits.

## 0.7.0 — 2026-11-04

- Reject malformed or unterminated clipboard text within the allocation's actual bounds.
- Run completion hooks as an executable plus arguments. Shell commands and scripts now fail visibly; see the [migration guide](docs/RELEASE-0.7.0.md#completion-hook-migration).
- Track the final merged or extracted output path before reporting a download complete.
- Check free space on each download's selected destination, allowing eligible downloads on other destinations to proceed.
- Recheck disk-blocked downloads periodically so the queue can resume when space becomes available.
- Bound background probes, update/install operations and captured output so stalled or noisy processes cannot hold work indefinitely.
- Own child process trees and wait for cleanup during pause, cancellation and shutdown.
- Raise the minimum Rust version to 1.89 and add locked, all-target minimum-toolchain checks on Linux and Windows.
- **Security:** Update locked Tokio from 1.54.0 to 1.54.1 to address RUSTSEC-2026-0384.

Published as [v0.7.0](https://github.com/SeanShaffer88/ytTrayDL/releases/tag/v0.7.0).
Additional Windows field qualification is tracked in the 0.8.0 verification matrix.

## 0.6.1 — 2026-10-27

- **Performance improvements — no behaviour changes.**
  Everything works exactly as in 0.6.0; the work is under
  the hood.
- **Faster link detection.** Checking a copied link against
  the known sites and your domain rules no longer builds
  throwaway text for every comparison, so the
  pop-up-or-download decision comes back several times
  faster.
- **Less work while downloading.** Progress updates are
  now only passed to the window when a displayed value
  actually changes, instead of on every line of yt-dlp
  output.
- **Lighter idle tray upkeep.** The tray icon's tooltip
  and menu ticks are now only updated when they change,
  and the start-with-Windows registry check runs once a
  second instead of on every screen refresh.

## 0.6.0 — 2026-10-27

- **Premium visual pass — no behaviour changes.** A second
  design layer over 0.5.0: raised cards with a light top
  edge and soft shadow, recessed wells for inset areas, and
  gradient accents throughout, in the same black/red look.
- **Control panel.** A gradient header band (near-black
  shading into a deep-red tint) carries the logo tile, title
  and status pill; the yt-dlp/ffmpeg status sits in a
  recessed "Engine" well; the Monitoring / Auto-download
  checkboxes are now toggle switches; the Settings /
  Downloads / Download folder buttons use drawn line icons;
  the link field shows an accent focus ring; Recent entries
  are cards with a thumbnail tile and a second info line;
  the footer is a recessed bar.
- **Download popup.** A full-width hero thumbnail with
  rounded corners, a source chip, a duration chip and a play
  badge; a two-line title; a channel row; and the quality
  choices as selectable chips (selected = deep red) instead
  of a drop-down list. The playlist choice uses chips too.
- **Settings.** The tab bar is a segmented control on a
  recessed track with the selected tab filled in red; the
  clipboard / tray / startup toggles are switches; the
  Default action is a segmented choice; sliders have a thin
  track, a white thumb, and their value in a chip ("30 s",
  "300 s").
- **Downloads, toasts, dialogs.** The same depth and
  gradient language: cards with light top edges and shadows,
  gradient primary buttons, brighter red progress bars.

## 0.5.1 — 2026-10-27

- **Settings opens in its own window.** Settings no longer
  slides out from the side of the main window; it opens as a
  separate window, like Downloads and About.
- **Control panel clipping fixed.** At the default and
  minimum window widths the status pill, the manual-link
  Download button, the Recent list and the footer buttons
  could run past the window's right edge; every row now
  stays inside the window.
- **Status dots render correctly.** The status dots in the
  panel, Recent list and Downloads history showed as hollow
  squares; they are now drawn as filled circles.
- **Tray Start with Windows fix.** Unticking "Start with
  Windows" in the tray menu could close the program; the
  tray toggles no longer change menu checkmarks from inside
  the menu's own event handling.


## 0.5.0 — 2026-10-27

- **Visual polish pass — no behaviour changes.** Every window
  (control panel, download popup, Settings, Downloads, toasts,
  About, and the confirmation dialogs) now uses one design
  system: rounded corners, a consistent spacing grid, larger
  and clearer type, and styled buttons, checkboxes, sliders,
  dropdowns, scrollbars and progress bars in the existing
  black/red look.
- **Control panel.** The monitoring status is now a pill with
  a coloured dot; the yt-dlp/ffmpeg status sits in a card;
  recent downloads truncate cleanly with the full title on
  hover; the Hide tray icon / Exit footer is pinned to the
  bottom of the window behind a divider.
- **Settings.** Each section is a card with its own heading,
  the tab bar uses filled pills for the active tab, and
  slider rows line up in columns — fixed-width label, slider,
  and a value with a unit ("30 s", "300 s").
- **Popup.** A larger title, a thumbnail with rounded
  corners, aligned Quality / Save to rows, and a bright red
  Download button as the clear primary action.
- **64-bit only.** Releases are 64-bit (x64) only from this
  version; there are no 32-bit (x86) builds.
- **Downloads, toasts, dialogs.** Downloads sections are
  cards; each toast is a rounded card with a coloured accent
  bar for its kind (green success, red error); dialog action
  buttons share the panel's primary/secondary styling.

## 0.4.1 — 2026-10-23

- **Fix: blank window after restoring from the tray.** Closing
  the window (to tray, via the ✕ Close button, or hiding the
  icon) while the Settings panel was open reset the panel and
  hid the window in the same instant, so the window came back
  blank. The Settings panel now always closes first — sliding
  shut and shrinking the window back to its normal width —
  and only then does the window minimize to the tray.

## 0.4.0 — 2026-10-23

- **Channel watcher.** Settings → Domains & rules → Channel
  watcher: subscribe to channels or playlists with a quality
  preset; ytTrayDL polls on an interval (default hourly) and
  auto-downloads new uploads. The first poll only baselines —
  no back-catalogue dumps. "Check now" polls on demand.
- **Subtitles-only downloads.** A new quality preset fetches
  just the subtitle files (converted to `.srt`, languages from
  the subtitle setting) — no video, no audio.
- **More audio formats.** The audio presets now cover MP3,
  M4A, Opus, FLAC and WAV alongside the original-format
  option.
- **A smarter popup.** It now shows the video's thumbnail,
  resolution and approximate size before you commit, offers
  a per-download "Save to" folder, and gains a "Later"
  button that parks the link in the panel's Saved list.
- **Save for later.** Parked links live in the panel with a
  one-click Download; the list persists across restarts.
- **Failure banner.** The most recent failed download shows
  in the panel with its error and a one-click Retry, instead
  of only landing in the Downloads window.
- **Split chapters** (Settings → Downloads): chaptered
  videos download as one file per chapter.
- **When the queue empties…** (Settings → General): play a
  sound, sleep the PC, or exit ytTrayDL — once, when a busy
  queue fully drains.
- **Low-disk guard** (Settings → Downloads): queued
  downloads wait while the download drive is under a free-
  space threshold you set.
- **Post-download command** (Settings → Downloads): a shell
  command run after each successful download, with `{file}`,
  `{dir}`, `{url}` and `{title}` placeholders.
- **Portable mode.** Put a `portable.txt` next to the exe
  and all ytTrayDL data lives in a `ytTrayDL-data` folder
  beside it instead of `%APPDATA%`.
- **Settings animation toggle** (Settings → General): turn
  off the Settings drawer slide for instant open/close.

## 0.3.0 — 2026-10-23

- **Quality by domain.** Settings → Domains & rules gains
  per-domain quality pins: links from a pinned domain start
  with that quality in the popup (still changeable there)
  and use it for auto-downloads, instead of the global
  default.
- **A playlist choice in every popup.** When a copied link
  is a playlist, the popup now asks: "Just this video" or
  "Whole playlist" — per download, whatever the global
  playlist setting says.
- **SponsorBlock removal** (Settings → Downloads): yt-dlp
  cuts SponsorBlock-marked segments (sponsors, self-promos,
  interaction reminders) from the downloaded file.
- **Taskbar progress.** The Windows taskbar button shows
  overall download progress while the queue is active.
- **Drag-and-drop.** Drop a text file of links (`.txt`,
  `.url`, …) onto the panel and the links are processed
  exactly like copied links.
- **Finish sound** (Settings → General → Notifications):
  the standard Windows notification sound when a download
  completes. Off by default.
- **Export / import settings** (Settings → yt-dlp): all
  settings — domain rules and quality pins included — as a
  JSON file, for backup or moving to another PC. Importing
  applies immediately.
- **Check for yt-dlp updates** (Settings → yt-dlp): compares
  the yt-dlp copy in use with the latest GitHub release and
  tells you where you stand. Runs only when clicked.
- **Cookies from browser is now a dropdown** (Chrome, Edge,
  Firefox, Brave, Opera, Vivaldi, Chromium); a custom value
  from an older version stays editable as text.

## 0.2.9 — 2026-10-23

- **Full queue management in the Downloads window.** Reorder
  queued downloads with ↑/↓ (each waiting row shows its place,
  "#2 in queue"), pause and resume individual downloads —
  pausing keeps the partial file and resuming continues it
  instead of restarting — retry failed or cancelled downloads
  with their original quality, remove finished entries or
  clear the finished list, and Pause all / Resume all /
  Cancel all for the whole queue. The tray menu gains a
  Pause all / Resume all item too.
- **More popup positions**: Top-left, Bottom-left, and Center
  of the screen join Bottom-right, Top-right, and Near the
  mouse cursor in Settings → General.
- **New download options** (Settings → Downloads): a speed
  limit (KB/s, passed to yt-dlp as `--limit-rate`) and
  auto-retry — failed downloads retry up to N times with
  their original quality before giving up (a manual cancel
  is never retried).
- **Open the download folder when a download finishes** —
  a new option with the notification settings (off by
  default).

## 0.2.8 — 2026-10-23

- **Single left-click on the tray icon now toggles the
  window**: click once to show it, click again to hide it.
  The toggle reads the window's real visibility each time,
  and quick double-clicks are debounced so they can't
  toggle twice.
- **Cleaner tray Exit.** The 0.2.7 exit path could panic
  inside the menu library while tearing down (the app still
  exited, but abruptly). Exit now goes through the app's
  normal graceful shutdown — cancelling downloads and
  saving state — with a forced fallback only if the UI
  loop never responds.

## 0.2.7 — 2026-10-23

- **Tray menu actions now execute where the click lands.**
  Field logs from 0.2.5/0.2.6 showed tray clicks being
  delivered reliably, but the app's UI loop could stop
  scheduling frames after the tray's context menu had been
  shown (an eframe repaint-scheduling quirk), so anything
  waiting for the UI loop waited forever. Exit, the
  Monitoring / Auto-download / Start-with-Windows toggles,
  Open download folder, and Hide tray icon now run directly
  in the tray event handler — no UI frame involved — and
  tray-made setting changes are written to the settings file,
  which the app now watches and reloads when it changes.
  The remaining menu items (Downloads, Settings, About,
  Download from clipboard) still go through the app, and
  choosing one now also raises the main window immediately.
  Note: hiding the icon from the tray menu now hides it
  right away; the explanatory confirmation dialog still
  guards the same action inside the main window.

## 0.2.6 — 2026-10-23

- **Tray restore hardened.** Clicking the tray icon now also
  restores the window at the OS level, immediately — it no
  longer waits for the app's next UI frame to process the
  request. The tray-event plumbing was also made self-healing
  (the event channel is replaced rather than set-once, and
  delivery failures are logged instead of swallowed), with
  counters in the diagnostic log so any remaining delivery
  problem can be pinpointed from the log alone.

## 0.2.5 — 2026-10-23

- **The window no longer changes height when Settings
  opens** (SEAN). The drawer still slides out and the window
  grows wider by the drawer's width — and shrinks back on
  close — but the height stays exactly where you left it.
  Drawer content scrolls, so any height works.

## 0.2.4 — 2026-10-23

- **32-bit (x86) builds added**: every release now ships a
  portable zip and an installer for 32-bit Windows alongside
  the 64-bit ones, and CI compiles both architectures.
- **Fixed: tray icon and tray menu clicks never reached the
  app.** Root cause found from a 0.2.3 diagnostic log: the app
  polled tray-icon's global event receivers, which delivered
  nothing in this eframe setup — the icon rendered and the
  menu opened, but no click (icon or menu, including Exit)
  ever arrived. The app now uses the integration the tray
  library documents for winit-based apps: registered event
  handlers that forward clicks into the app's own queue and
  wake the UI immediately. Side benefit: tray clicks now
  respond instantly instead of within the ~200 ms poll.

## 0.2.3 — 2026-10-20

- **Tray icon clicks behave the way Windows users expect**
  (SEAN): a single left-click opens the window (and focuses
  it); the menu appears on right-click only. Before, left-click
  both toggled the window *and* popped the menu.
- **Better field diagnostics for the exit reports.** The
  diagnostic log now records the app version at launch and every
  tray-menu click by name, so a click that "does nothing" can be
  traced: either it reached the app (and the log shows it) or it
  never arrived (stale instance / event problem). Note: if an
  older ytTrayDL is still running, launching a newer copy just
  wakes the old one — exit the old copy first (Task Manager if
  its Exit won't respond) before judging the new build.

## 0.2.2 — 2026-10-20

- **X button fixed (field report).** Clicking the main window's
  X exited the app instead of showing the close-choice dialog:
  the app reacted to the close request but never sent egui's
  `CancelClose` veto, and an unanswered close request closes the
  window anyway. (This bug was present since the dialog's
  introduction in 0.2.0.) Every non-exit close action now vetoes
  the close first, then acts — Ask shows the dialog, Tray /
  Taskbar / Hide do what they say, Exit still quits.
- **Settings button toggles.** The panel's ⚙ Settings button now
  slides the drawer out *and* back in, instead of only opening.

## 0.2.1 — 2026-10-20

- **Exit fixed (field report).** Tray-menu Exit appeared to do
  nothing — the quit relied on the window stack unwinding after a
  graceful close, and that handshake could stall invisibly. Exit
  is now deterministic: running downloads are cancelled (their
  yt-dlp children are killed), settings/history are saved, the
  exit is written to the diagnostic log, and the process ends.
  The close-choice logic also never intercepts a close while an
  exit is already in progress.
- **Installer build.** Releases now also ship
  `ytTrayDL-Setup-v0.2.1-windows-x64.exe` (Inno Setup): per-user
  install, Start-menu entry, optional desktop shortcut and
  start-with-Windows, standard uninstaller that keeps your
  `%APPDATA%\ytTrayDL` data. The portable zip remains available.
- **Settings slide out.** Settings are no longer a separate
  window: the main window grows and the settings drawer slides
  out from its right side (✕ or the Settings button slides it
  back). Layout inside is condensed too — tighter row spacing,
  and the Notifications and Advanced sections are collapsible
  (collapsed by default).

## 0.2.0 — 2026-10-20

### Added

- **Install ffmpeg from inside the app** (SEAN's request). When
  ffmpeg is missing, the control panel and Settings → yt-dlp offer
  "⬇ Install ffmpeg": it downloads the GyanD essentials build
  (the Windows build ffmpeg.org links to, ~110 MB) from gyan.dev
  using Windows' bundled curl.exe, unpacks it with the bundled
  tar.exe, and puts ffmpeg.exe + ffprobe.exe in
  `%APPDATA%\ytTrayDL\bin` next to the managed yt-dlp. No new
  dependencies were added. The managed ffmpeg is now also passed
  to yt-dlp explicitly (`--ffmpeg-location`) when no custom path
  is set, so an in-app install takes effect even when yt-dlp
  itself lives elsewhere.
- **Closing the main window asks what to do** (SEAN's request):
  Exit / Minimize to tray / Minimize to taskbar / Hide entirely
  (keeps running in the background; Ctrl+Alt+G, relaunching, or
  `--show` brings it back). A "Remember my choice" checkbox in
  the dialog — and the "When I close the main window" setting in
  Settings → General — controls it; the default is to ask.

## 0.1.2 — 2026-10-20

### Fixed

- **The actual startup crash.** The 0.1.1 diagnostic log captured
  it on the reporter's machine: the app panicked inside wgpu —
  "No wgpu backend feature that is implemented for the target
  platform was enabled." The build had enabled eframe's `wgpu`
  renderer (with `default-features = false`) without any wgpu
  backend feature, so window creation panicked before anything
  could appear — in both 0.1.0 and 0.1.1. This, not a hidden
  tray icon, is why double-clicking "did nothing".
- Switched the renderer to **glow (OpenGL)**: eframe feature
  changed in Cargo.toml and `Renderer::Glow` pinned in
  NativeOptions. Glow runs on effectively every Windows 10/11
  machine and is ample for this UI.
- Startup is now wrapped in `catch_unwind`: any future startup
  panic shows the error dialog and lands in the log, instead of
  exiting silently.

## 0.1.1 — 2026-10-20

### Fixed

- **First launch looked like nothing happened.** A manual launch
  (double-click, Start menu) now opens the control panel so the
  app is visibly alive. Only Start-with-Windows launches go
  straight to the tray (the Run entry now passes `--background`).
  Root cause of the field report: v0.1.0 started fully hidden and
  only auto-opened the panel when yt-dlp was missing; with yt-dlp
  present the only trace was a tray icon that Windows 11 tucks
  into the hidden-icons overflow by default.
- If tray-icon creation fails, the control panel opens instead of
  leaving an invisible process.

### Added

- Local diagnostic log at `%APPDATA%\ytTrayDL\yttraydl.log`:
  launch milestones, yt-dlp/ffmpeg detection, tray creation, and
  panics are recorded (local only, never sent anywhere).
- A fatal startup failure now shows an error dialog naming the
  log file, instead of exiting silently.

## 0.1.0 — 2026-10-20

> Renamed before first publication: the working title
> "ClipGrab" already belongs to a long-running video downloader,
> and SEAN settled on the final name **ytTrayDL**. Nothing was ever
> published under either earlier name.



First version.

- System-tray app (Rust + egui) with a native right-click tray menu:
  monitoring pause/resume, auto-download toggle, Download from
  clipboard, Downloads, download folder, Settings, start-with-Windows,
  hide tray icon, About, Exit. Left-click opens the control panel.
- Clipboard monitoring via the Win32 clipboard format listener API
  (`AddClipboardFormatListener` / `WM_CLIPBOARDUPDATE`) on a
  message-only window — event-driven, no polling.
- URL extraction from arbitrary clipboard text, normalized-URL dedupe
  (configurable window), and a pure-logic decision engine:
  ignored URLs → ignored domains → already-downloaded → detection
  scope → auto-download domains → default action.
- Download popup (bottom-right / top-right / near cursor): title,
  uploader, duration and thumbnail-free metadata from a yt-dlp
  `--dump-single-json` probe, quality preset picker, per-popup
  "always auto-download from this domain", Ignore menu (this link /
  this domain), "already downloaded" state with Download-anyway,
  auto-close timer that never downloads by itself.
- Silent auto-download mode with toast notifications (starts optional,
  completions and failures per settings).
- yt-dlp engine: locating order (user path → beside exe → managed →
  PATH), one-click install/update of the official standalone build into
  `%APPDATA%\ytTrayDL\bin` using Windows' bundled curl, ffmpeg presence
  detection, per-preset argument building, progress parsing with %,
  speed and ETA, queue with configurable concurrency, cancel with
  resume-later (`.part` + `--continue`), download archive support.
- Settings window with four sections (General, Downloads, Domains &
  rules, yt-dlp) — every control tooltip-explained; settings are
  schema-versioned JSON with atomic saves and corrupt-file recovery.
- Hide-tray-icon with triple recovery: relaunch (single-instance mutex
  + named show event), Ctrl+Alt+G hotkey, `--show` flag; the hide
  confirmation explains all three before the icon disappears.
- Downloads window with active jobs (progress/ETA/cancel), session
  results (open/retry), and persisted history (200 entries).
- Start-with-Windows via the per-user Run key; no elevation anywhere.
- Core library unit-tested (URL/rules/dedupe/args/progress/info);
  Windows-target compile + clippy gates in CI.

Known limitations are listed in `docs/DESIGN.md`.
