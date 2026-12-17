# ytTrayDL — design notes

## Current download-focused UI

The downloads-first window uses the existing Rust, eframe and egui stack.
The operating system paints the title bar. The main content has a named Settings
gear, the existing batch editor and intent handlers, the current quality and
folder, tool readiness and the live queue. The tray and command-line Downloads
entry points still open the companion window, which shares the same job renderer
and actions. Link entry, defaults, tool status and the queue have distinct panels.
Finished jobs, history and saved links are collapsed in the main
window. Settings shortcuts change navigation only. The palette uses charcoal,
dark crimson and neutral text.

Windows docks the main window to the lower-right work area by default. It
uses the owned HWND and native DPI, not virtual desktop width. The initial
window is 520 logical points wide and about 60% of the work area high, unless
the minimum usable size needs more height. Resizing keeps the lower-right
anchor once the pointer is released. Maximized or minimized windows retain
standard Windows behavior. Docking does not replace the saved normal-window
bounds or close action. In dock mode, X hides without exiting; the tray's
single left-click toggles visibility and Exit remains explicit.

**Partially verified (v0.15.3 rendering only):** user-provided captures show the
main window, Everyday General/Downloads/Tools and Advanced Tools in the states
pictured in the [README](../README.md#screenshots). They do not establish behavior,
OS version, DPI transitions or the rendering of later code changes.

**Unverified:** interactive Windows behavior for the downloads-first layout,
missing-tool setup shortcut, Everyday/Advanced Settings, path-copy corrections
and accessible clipboard switches. Headless regression tests cover intended
rendering, navigation and state preservation but cannot establish native focus,
UI Automation, screen reader behavior or real tool installation. The
[interactive checklist](INTERACTIVE-VERIFICATION.md) and [roadmap](../ROADMAP.md)
track the remaining work. The release installer since 0.15.1 does not install
media tools; older Inno evidence below applies only to that superseded installer
and exact historical candidates.

## Subsequent hosted validation

The Windows CI run 45482072492 passed the owned two-process fixture for URL,
Downloads, Converter, Tags and repeated Player intent delivery through the
native platform receiver. This does not verify interactive shortcut activation,
window focus, physical hotkeys or display behavior.

## 2026-11-21 Audit Verification

| Area | Status | Scope |
|---|---|---|
| Audit library regressions | Verified | Full native Windows suite: 121 passed, no filtered/ignored tests; archive ID case, every capped format alternative, removed subscriptions, HTTP(S) playlist parsing, thumbnail retry/decode budgets and cancelled-history cap covered |
| Windows build graph | Verified | Rust 1.100 format, host and explicit Windows Clippy, all-target check, optional field-harness Clippy, debug and release application builds passed with exit 0 |
| Dependency advisory check | Partially verified | rustix 1.1.6 removes RUSTSEC-2026-0486; fresh known-advisory scan has zero vulnerability entries and six retained maintenance/optional-platform notices |
| Native forwarding and hidden hotkey recovery | Partially verified | Owned native run passed four assertions: close-to-tray hidden root restored by WM_HOTKEY dispatch, second-launch URL popup, normal exit 0, exact URL received through actual platform two-process fixture. Physical hotkey input and exact popup UIA text remain unverified (provider returned no nodes) |
| Refreshed real-media tools | Verified locally | Version-addressed, SHA256/size-pinned ffmpeg/ffprobe 9.1 plus unchanged yt-dlp 2026.10.26 passed actual acquisition/version probes and all nine loopback media scenarios; updated hosted CI still required |
| Installer, external extractors, sign-in and mixed DPI | Unverified by this audit | Historical evidence remains scoped to its recorded candidate; no host installer or physical display/sign-in testing performed |

See the [audit report](AUDIT-2026-11-21.md) for findings, commands and limits.

## Purpose

Make yt-dlp feel like a built-in Windows feature: copy a link, get the
video. Two equally first-class flows:

- **Ask** — a small popup with the essentials (title, quality, download /
  not now / ignore). For people who pick quality case by case.
- **Silent** — zero interruption. Defaults + per-domain rules decide;
  toasts report outcomes (failures always, starts only if asked).

## Stack decision

- **Rust** (the project-family default), single static `.exe`, no runtime.
- **egui/eframe 0.33** for the popup/panel/settings — same UI stack as
  InstallScope, immediate-mode viewports map naturally to "small popup
  window + a few utility windows".
- **`tray-icon` 0.21** for the notification-area icon and its native
  context menu (the menu is the primary configuration surface, per the
  product brief).
- **`windows-sys` 0.59** for the Win32 pieces egui doesn't cover:
  clipboard listener window, single-instance mutex/event, hotkey,
  registry autostart, ShellExecute.
- Product-family look: the black/red Command Deck identity
  (near-black panels `#101010`, hairlines `#242424`, red accent
  `#E5484D` / deep red `#6B0700`, text `#F5F5F5`/`#A8A8A8`/`#6E6E6E`).

Alternatives considered: C#/WinForms (`NotifyIcon`) is the classic tray
stack and would be equally valid, but splits the toolchain from the rest
of the family for no user-visible gain; a WebView shell was rejected as
heavyweight for a tray utility.

## Clipboard monitoring

Per Microsoft Learn ("Using the Clipboard"), a **clipboard format
listener** is the recommended mechanism: `AddClipboardFormatListener`
on a window, `WM_CLIPBOARDUPDATE` when content changes. ytTrayDL runs a
message-only window (`HWND_MESSAGE`) on a dedicated thread, reads
`CF_UNICODETEXT` with a short retry (the clipboard is often momentarily
locked by the app that set it), suppresses repeats via
`GetClipboardSequenceNumber`, and forwards text to the UI over an mpsc
channel. No polling anywhere.

## Decision pipeline

clipboard text → `extract_urls` (hand parser; strips prose punctuation,
keeps balanced parentheses, dedupes within the text) → `SeenCache`
(configurable window, default 5 min, keyed on the normalized URL) →
`rules::decide`:

1. exact URL on the ignore list → Ignore
2. host matches an ignored domain (host or any subdomain) → Ignore
3. already-downloaded (only when known from an info probe) → Ignore
4. out of detection scope → Ignore
5. host matches an auto-download domain → AutoDownload
6. global default action → Prompt / AutoDownload

Ignored detections are listed in the panel ("Ignored recently") so the
behaviour is transparent and debuggable, not magic.

### Already-downloaded, honestly

An archive hit can only be *known* after an info probe (the archive
stores `extractor id` pairs). Two layers handle it:

- **Download time (authoritative):** every download passes
  `--download-archive` (when enabled), so yt-dlp itself skips repeats
  and reports "has already been downloaded" — surfaced in the UI, no
  bytes re-fetched.
- **Popup time (advisory):** the popup's background info probe checks
  the archive; on a hit the popup labels the item and its button
  becomes "Download anyway", which runs that one job without the
  archive so the user can force a fresh copy.

## The hidden tray icon problem

Hiding the icon is a requested feature and a classic footgun. ytTrayDL's
rules:

- Hiding always goes through a confirmation that lists the recovery
  paths *before* the icon disappears (tray menu, panel button, and the
  Settings checkbox all route there).
- Recovery is triple-redundant:
  1. **Relaunch** — a named mutex (`Local\ytTrayDL_SingleInstance_v1`)
     detects the second launch; a named event
     (`Local\ytTrayDL_ShowYourself_v1`) tells the running instance to
     restore its icon and open Settings; the second process exits.
  2. **Ctrl+Alt+G** hotkey registered on the listener window.
  3. **`yttraydl.exe --show`** — same named-event path.
- `tray_icon_visible` is persisted, so a restart respects the choice —
  and the setting is a plain JSON field the user can flip by hand in
  the worst case.

## yt-dlp integration

- **Locating:** user path → beside the exe → managed copy
  (`%APPDATA%\ytTrayDL\bin\yt-dlp.exe`) → PATH. The found source and
  version are always visible in the panel/Settings.
- **Installing/updating the managed copy:** downloaded from the official
  GitHub release URL using Windows' bundled `curl.exe` (Windows 10
  1803+), written to a temp file and renamed into place. No downloader
  code of our own to get wrong.
- **Downloads:** a job thread per download running yt-dlp with
  `--newline --no-colors --continue --no-mtime`, the preset's `-f`
  selector, `--merge-output-format` for video, `-o <folder>\<template>`,
  `--download-archive`, playlist/embed/cookies options per settings, and
  the user's extra args last (so they override). stdout+stderr lines are
  merged and parsed for `Destination:`, `% of … at … ETA …`, merger /
  extractor lines and `ERROR` lines. Cancel kills the child; the `.part`
  file remains and `--continue` resumes it later. Progress % and ETA —
  a standing family requirement — come from yt-dlp's own reporting.
- **Info probe:** `--dump-single-json` on a worker thread; the popup
  opens instantly and fills in. Failure degrades to "download anyway?"
  with the bare URL — never a blocked popup.
- **ffmpeg** is detected (user path / beside exe / managed bin / PATH)
  and its absence is surfaced in the panel, because merging and MP3
  conversion silently degrade without it.

## Data & safety

- `settings.json` — schema-versioned, every field serde-defaulted so
  older files keep loading; saves are write-temp-then-rename; a corrupt
  file is renamed to `settings.json.bad` and defaults are used (the app
  always starts).
- `history.json` — newest 200 results; same atomic save.
- `download-archive.txt` — yt-dlp's own format, owned by yt-dlp.
- No elevation anywhere; autostart is the per-user `Run` key.
- URLs are passed to yt-dlp as a single argv element after `--`, never
  through a shell, so clipboard content can't become shell syntax.

## Known limitations (current)

- Popup position on multi-monitor setups uses the work area of
  the monitor containing the cursor (0.15.0, `platform::place_popup`);
  physical mixed-DPI transitions remain unverified.
- History timestamps render as UTC time-of-day in the Downloads window
  (no datetime dependency); full unix timestamps are in `history.json`.
- The tray icon is created inside egui's event loop (the documented
  pattern for `tray-icon` + winit); if a future eframe version changes
  its threading, tray creation may need to move to a `resumed` hook.
- Playlist info probing is flat; per-item selection UI is future work.
- yt-dlp/ffmpeg *runtime* behaviour depends on the user's copies; only
  ytTrayDL's own argument construction is verified here.

## Queue management (0.2.9)

The Downloads window is the management surface for the
manager's three lists — queue, paused, finished:

- **Reorder**: queued jobs swap neighbours (the pump takes
  from the front, so order is download order).
- **Pause/resume**: pausing a running job kills its yt-dlp
  child and files the job as Paused — not finished, so it
  never lands in history as a failure. The `.part` file is
  kept, and because every download runs with `--continue`,
  a resume picks up where it stopped. Paused jobs hold no
  process and survive until resumed or cancelled.
- **Retry**: a finished Failed/Cancelled job requeues with
  its original preset and archive choice. **Auto-retry**
  (a setting, default off) does the same automatically for
  failures, carrying an attempt count on the job; a manual
  cancel is never auto-retried, and an intermediate failure
  that will be retried is not written to history.
- **Housekeeping**: finished entries can be removed one by
  one or cleared wholesale (files always stay), and Cancel
  all moves queued/paused jobs to finished-as-Cancelled
  while flagging running jobs — the same path app exit uses.

Popup placement gained Top-left, Bottom-left, and Center
(primary monitor, like the existing corners) alongside
Bottom-right, Top-right, and Near-cursor.

## 0.3.0 additions

- **Quality by domain**: `Settings::domain_presets` (domain +
  preset pairs, normalized/sorted/deduped like the other rule
  lists). `rules::preset_for_url` resolves the pin for a URL;
  it seeds the popup's quality combo and replaces the global
  default for auto-downloads. The popup choice stays per-
  download — the pin is a starting point, not a lock.
- **Per-download playlist choice**: `Job::playlist_all`
  (`Option<bool>`) travels from the popup through
  `enqueue_full` into `build_download_args_with_playlist`;
  `None` follows the global `allow_playlists`. Retries
  (manual and automatic) carry the choice forward. The popup
  grows an extra row only when the probe identifies a
  playlist.
- **SponsorBlock**: a settings flag adds
  `--sponsorblock-remove all` to the argument vector.
- **Taskbar progress**: `platform::set_taskbar_progress`
  drives `ITaskbarList3`. windows-sys 0.59 ships the CLSID
  and TBPFLAG constants but not the interface, so the three
  vtbl slots used (HrInit, SetProgressValue,
  SetProgressState) are called by index from
  `windows_impl.rs`, with the object cached in a
  thread-local (COM apartment rules). The app sends the mean
  completion across active jobs, and only on change.
- **Finish sound**: `platform::play_notification_sound`
  (`MessageBeep(MB_ICONASTERISK)`), fired from the same
  completion branch as the toast.
- **Drag-and-drop**: files dropped on the panel are read as
  text (≤ 1 MiB), URLs extracted and routed through the
  standard dedupe + rules pipeline — a drop behaves like a
  series of copies.
- **Settings export/import**: export writes the live
  settings as pretty JSON; import parses via
  `Settings::from_json` (same normalization as load),
  replaces the live settings, re-applies autostart, and
  re-localizes the tool binaries.
- **Update check**: `fetch_latest_ytdlp_tag` reads the
  GitHub releases API with the bundled curl (the same
  transport as the managed downloads) and the yt-dlp tab
  compares it with the running copy's version. It runs
  only from the button — no background phoning home.

## 0.4.0 additions

- **Channel watcher**: `Settings::subscriptions` (URL +
  preset). A worker thread per poll runs
  `fetch_playlist_entries` (`--flat-playlist --dump-json
  --playlist-end 10`) per subscription; `saved::WatchData`
  (`watch.json`) records the entry ids each URL has shown.
  First poll of a URL baselines only. New ids enqueue via
  the normal download path (archive dedupe still applies).
- **Subtitles-only preset**: no `-f` at all; the arg vector
  carries `--skip-download --write-subs --write-auto-subs
  --sub-langs <setting> --convert-subs srt`. Merge-format,
  embed-subs and split-chapters are suppressed for it.
- **Audio convert presets**: MP3/M4A/Opus/FLAC/WAV share one
  arg shape (`-x --audio-format <fmt> --audio-quality 0`)
  via `Preset::audio_format`.
- **Popup upgrades**: `VideoInfo` gained
  height/format_note/filesize(_approx); the popup meta line
  shows resolution + size. The thumbnail URL is fetched
  with the bundled curl (`fetch_url_bytes`, 3 MB cap) and
  decoded with the `image` crate (JPEG/PNG only) on a
  worker thread, then uploaded as an egui texture.
  `PopupRequest::folder` carries a per-download output
  folder into `Job::output_dir` / `build_download_args_full`.
  "Later" parks the link via `saved.rs` (`saved.json`).
- **Failure banner**: final failures (after auto-retry)
  set `App::failure_notice`; Retry requeues the finished
  job (original preset + folder preserved).
- **Queue-empty action**: fires once when a queue that had
  active work drains completely (nothing queued/running/
  paused): sound, `SetSuspendState`, or graceful exit.
- **Low-disk guard**: `platform::free_disk_bytes`
  (`GetDiskFreeSpaceExW`) gates `pump_downloads` — queued
  jobs wait under the threshold; running jobs finish.
- **Post-download command**: on success, the user's command
  line runs through the shell with `{file}`/`{dir}`/
  `{url}`/`{title}` substituted.
- **Portable mode**: `settings::config_dir` checks once
  for `portable.txt` next to the exe; when present, all
  data resolves to `<exe dir>/ytTrayDL-data`. Every stored
  file already funnels through `config_dir()`.
- **Settings animation toggle**: `animate_settings_drawer`
  false snaps the drawer animation value to its target;
  the window resize runs once at the final width.
- **Batch paste** needed no change: the clipboard handler
  already routes every extracted URL (verified by reading
  `process_platform_events`); popups queue in order.

## 0.4.1 fix

- **Settings closes before the window hides.** Field
  report on 0.4.0: closing the window to the tray with the
  Settings drawer open brought back a blank window on
  restore — the close paths reset the drawer state and hid
  the window in the same frame, so the OS window kept its
  drawer-open width while hidden and the shrink-back resize
  never ran. All panel-hiding paths (X with CloseAction
  Tray, the close-choice dialog's Tray choice, the panel's
  ✕ Close button, and `hide_entirely`) now route through
  `App::begin_panel_hide`: the drawer closes like a normal
  Settings close (slide or snap per the animation setting,
  window shrinks to panel width) and `pending_panel_hide`
  hides the panel only once `settings_anim` reaches 0.
  Reopening Settings mid-close cancels the hide.

## 0.5.0 polish pass

Visual only — no behaviour, settings, or argument changes.
`apply_theme` (src/gui.rs) now sets the full egui style
instead of only swapping colours onto egui's defaults:

- **Tokens:** corner radius 8 (windows 10), card fill
  `#1A1A1A` on the `#101010` panel, control fills
  `#1C1C1C` / hover `#282828`, hairlines `#242424`, hover
  outline `#3A3A3A`, selection deep red `#6B0700`, accent
  `#E5484D`. Shared helpers: `card_frame`, `section_card`,
  `section_heading`, `primary_button` (bright accent fill),
  `status_pill`.
- **Type/spacing:** Heading 20 / Body 14 / Button 14 /
  Small 12 / Monospace 13; spacing on a 4/8 grid
  (item spacing 8×6, button padding 10×5, window margin 12,
  interact height 24). Sliders, combo boxes, checkboxes,
  radio buttons, scrollbars and progress bars all read
  their look from these visuals/spacing values; sliders
  show a filled (selection-colour) trail.
- **Panel:** status pill, yt-dlp status in a card, the
  manual-link field stretches to the row width, Recent
  titles truncate with an ellipsis (full title on hover),
  and the footer is pinned to the window bottom by a
  flexible spacer above a hairline.
- **Settings:** sections are cards with headings, tabs are
  selectable pill buttons, slider rows use a fixed 190px
  label column so sliders and value boxes align; slider
  suffixes read "30 s" style. The drawer's old 6×3 row
  spacing override now matches the central grid.
- **Popup / Downloads / toasts / dialogs:** popup title at
  16px, thumbnail with rounded corners (`Image`
  corner-radius), aligned Quality / Save-to label columns,
  bright primary Download; Downloads sections are cards;
  toasts are per-toast cards with a coloured accent bar on
  a transparent viewport panel; About and both dialogs use
  the same cards and primary/secondary buttons.
- **Known egui limits:** one corner radius per widget state
  (no separate small-control radius, so small buttons share
  the 8px radius), and no per-widget shadow/blur styling —
  polish is limited to what egui 0.33's style system can
  express.

## 0.5.1 fixes

Field-driven (eleventh field report, on v0.5.0):

- **Settings is its own window again.** The slide-out drawer
  (0.2.1–0.5.0) is removed: `settings_ui` renders a separate
  viewport (600×640 default, 480×420 minimum), built like
  Downloads/About and reusing the same tab content functions
  and 0.5.0 styling. The drawer animation, the window
  grow/shrink resize, and the 0.4.1 deferred panel hide are
  gone with it; `begin_panel_hide` is direct again and also
  closes the Settings window so nothing floats alone while
  the app sits in the tray. The `animate_settings_drawer`
  settings field remains in the file format, unused, and
  its Settings row is removed.
- **Panel width budgets.** The status pill truncates its
  suffix inside the pill (full line on hover); the
  manual-link row reserves its Download button first and
  subtracts the text field's frame margin (egui's TextEdit
  outer width is desired_width + margin — the 0.5.0 budget
  missed it, and treated the button's min_size as its
  width); the Settings/Downloads/Download-folder buttons
  and the footer buttons get explicit sizes with truncating
  labels; Recent rows budget the title before the folder
  button instead of placing the button with a
  right-to-left sub-layout first (which claimed the whole
  row, starved the title, and landed the button on the
  panel's extreme edge). The panel also clips at its own
  content rect, so any residual overflow is cut at the
  panel edge. The budgets hold at the 400px default and
  the 340px minimum width.
- **Painted status dots.** The ● character (U+25CF) is
  not in egui's default font and rendered as a hollow
  square; status dots (panel pill, Recent rows, Downloads
  history) are now painted filled circles (`status_dot`).
- **Tray toggles no longer mutate muda in-dispatch.** The
  tray handlers keep their settings-file/registry work but
  no longer call `set_checked` inside muda's menu dispatch
  (the RefCell-borrowed panic class proven in the eighth
  report; prime suspect — not yet proven — for the tray
  "Start with Windows" untick exiting the program).
  `sync_tray`, in app context, owns all three checkmarks:
  monitoring and auto-download follow the live settings,
  autostart is read back from the registry and pushed only
  on change. The autostart handler branch logs each step
  so a recurrence is pinpointed by the log. The hide-icon
  branch keeps its in-handler `set_visible` — it mutates
  the tray icon itself, not a menu item, and has worked in
  the field since 0.2.7; a judgment call, recorded here.

## 0.6.0 premium polish pass

Visual only — no behaviour, settings, or argument changes,
and the 0.5.1 width budgets + hard panel clip are untouched
in behaviour (the panel body moved into an inset child of a
now margin-free root frame so the band and footer bar can
run full-bleed; every row still budgets from
`available_width` exactly as in 0.5.1). Built to the
approved mockups in `mockups-v060/` (kept local, not
shipped). The system:

- **Depth.** Two new surface tokens: raised `CARD2`
  (#1E1E1F) for controls sitting on cards, recessed `WELL`
  (#0B0B0C) for inset areas (text fields via
  `extreme_bg_color`, the engine well, the segmented track,
  the footer bar). Cards keep a real `Frame` shadow and gain
  a painter-drawn 1px top highlight (`premium_card` /
  `paint_top_highlight`); wells get the inverse — a dark
  inset line at the top (`premium_well`).
- **Gradients.** egui has no gradient fill, so
  `paint_vertical_gradient` draws horizontal strips clipped
  by the corner circles. It powers the panel header band
  (near-black → deep-red tint, full-bleed), the primary
  buttons (light accent → deep red, pill-shaped, with a
  nested-rect fake glow in deep red — egui's painter has no
  blur), the selected Settings segment, and the selected
  format chip (darker pair + accent outline). Primary
  buttons are a custom `GradientButton` widget so every
  0.5.0 call site (add / add_enabled / add_sized /
  min_size) is unchanged; interaction is the stock
  `Sense::click` path.
- **Panel.** Gradient band with a drawn logo tile; status
  pill recoloured for the band; ENGINE micro-label over the
  engine well (dot + item + faint right-aligned note rows);
  Monitoring / Auto-download are painter-drawn switches
  (`switch`, 36×20, white knob); the Settings / Downloads /
  Download-folder trio are custom buttons with drawn line
  icons (gear / download / folder — `paint_icon`), labels
  truncate inside the same 0.5.1 fixed shares; the link
  field paints an accent focus ring + deep-red outer glow
  while focused; Recent entries are mini cards with a
  gradient thumbnail tile + play triangle and a two-line
  text block (title + host · quality · time — history
  records no uploader/duration, so the mockup's meta line
  is built from what history has); the footer buttons keep
  their 0.5.1 fixed sizes inside the recessed bar.
- **Popup.** Hero layout (430 wide, height computed from
  the sections shown): full-width thumbnail, centre-cropped
  to the hero aspect at decode time (`process_thumbs`) so
  the exact-fit paint does not distort; source chip,
  duration chip, and a painted play badge over it (or the
  mockup's gradient placeholder before the thumbnail
  lands). Two-line wrapped title in a clipped fixed zone;
  channel row with an initial avatar + the old meta facts.
  The quality combo box is now chips for all 15 presets
  (compact labels, full label on hover, wrapping rows are
  counted when sizing the window); the playlist choice is
  chips too. Actions follow the mockup's order (Download,
  Later, Not now, Ignore) at 36px tall.
- **Settings.** Segmented tab bar on a recessed track
  (selected = gradient, `settings_tab_bar`); the General
  tab's Default action is a two-way segmented control with
  the old radio tooltips on the segments; clipboard / tray
  / startup toggles are switches (the tray-icon switch
  keeps the checkbox's confirm-first semantics exactly);
  section headings are micro-labels (small, strong,
  uppercase — egui has no letter-spacing API, so the
  mockups' letterspaced headings are approximated by case,
  size and weight). Sliders: 4px rail and accent trail from
  the theme, the editable value box replaced by a value
  chip, and the thumb painted white at the exact position
  the vendored slider code computes (`slider_with_chip`;
  egui exposes no thumb colour).
- **Everywhere else.** Downloads cards, toasts (with a
  Frame shadow), About and the dialogs use the same
  `premium_card`, gradient primaries, and theme: control
  rest fill is CARD2, hairlines are #2B2B2C, and the
  selection colour is the bright accent — which also makes
  progress bars and slider trails bright red.
- **Known limits.** No blur exists in egui's painter, so
  shadows/glows are nested-alpha approximations (cards use
  the real `Frame` shadow where a frame exists); stock
  buttons/checkboxes can't take a painted top highlight, so
  that cue lives on cards, chips, segments and the custom
  buttons; the segmented labels and headings approximate
  letter-spacing as described above. All of it is
  **Unverified** on-machine until a real Windows run.

## Verification matrix

0.16.1 safety labels: **Unverified** interactively on Windows. Automated
tests cover the install-folder path check, the queue limit text and the
full gate. The Settings warning, the ffplay message and the About note
are not yet seen on a real Windows machine. Hardware encoding stays
**Unverified** on real GPUs.

0.16.0 calm redesign: **Unverified** interactively on Windows. Automated GUI
tests check the shared palette, contrast pairs, layout fit and control order.
The soft accent fills, quieter header band, recessed paste well, group card,
pill tabs and thin text buttons are not yet seen on a real Windows machine.


Historical Inno module shortcut and saved-player-data installer lifecycle:
**Partially verified** for those candidates only. Hosted Windows CI executed
clean and published-baseline upgrade/uninstall scenarios with requested module
shortcuts and with optional shortcuts disabled.
It checks each shortcut target and exact argument, removal, and byte preservation
and real library loading of saved player queue/options. This does not exercise
shortcut activation, module GUI lifecycle, physical input or display scaling.


FluentGruv dark token alignment: **Partially verified**. Automated GUI tests
check selected palette assignments and key text/background contrast ratios.
The application still contains custom legacy styling; light-theme switching,
complete keyboard and focus behavior, actual contrast in every widget, and
interactive Windows DPI/monitor validation remain unverified. These partial
changes do not establish full FluentGruv compliance.


Player M3U export: **Unverified** interactively on Windows. Unit tests cover
UTF-8 queue round-trips, existing-file protection and invalid paths, including
Windows verbatim drive and UNC path classification. File dialogs, portable use,
external player compatibility and actual Windows export need validation. An
I/O failure after file creation may leave a partial playlist.

Player M3U import: **Unverified** interactively on Windows. Unit tests cover
UTF-8 parsing, bounds, relative paths, rejected URL/share entries and queue
capacity. File-picker behavior, encoding compatibility, drive/UNC paths and
actual playback require Windows validation. Import does not fetch media.

Player option storage: **Unverified** interactively on Windows. Unit tests
cover bounded, versioned option files, validation and round-trip behavior; the
player stores options only on explicit request and never autoplays when loading.
Small-window scrolling, keyboard access, portable storage and real Windows
lifecycle need interactive validation.

Player folder scan: **Unverified** interactively on Windows. Library tests cover
supported extensions, ordering, bounds, cancellation and Unix symlinks. Windows
reparse-point behavior, cancellation during a scan, inaccessible folders and
interactive queue updates require Windows validation.

Player queue filtering: **Unverified** interactively on Windows. Queue filter
matching, underlying indices and selection after removal have unit coverage;
filtered list accessibility, keyboard navigation and rendering require Windows
validation. Filtering changes only the view, not playback order.

Optional saved player queue: **Unverified** interactively on Windows. Tests
cover bounded versioned storage, overwrite and invalid-file handling. Storage is
explicitly requested, keeps paths but not media, and is not auto-loaded. A normal
installation stores app data outside the application folder; current installer
uninstall behavior has not been verified, and its
[data-safety warning](INSTALLER-VERIFICATION.md#uninstall-data-safety) applies.
GUI lifecycle, inaccessible media and portable-mode storage still require
interactive Windows validation.

Local player: **Unverified** on Windows and no real ffplay playback has been
run in the development sandbox. An isolated Linux harness covers queue bounds,
ordering, progression/repeat, local argv construction and cancellation of an
owned fixture process independently of other jobs. These are not full app,
installer or GUI tests. Actual audio/video playback, ffplay keyboard controls,
Windows window lifecycle, tray/shortcut launch and high-DPI accessibility need
real Windows validation. The managed ffmpeg download does not include ffplay.


Lyrics and tags: **Unverified** on Windows. An isolated Linux harness passed
unit tests and real ffmpeg/ffprobe tagged-copy tests for MP3, M4A, FLAC, OGG
and Opus, including preservation of test lyrics and original file bytes; JPEG
and PNG artwork were extracted byte-for-byte from MP3 test fixtures. Real
ffmpeg/ffprobe tests also cover replacing artwork in MP3, M4A and FLAC copies,
with and without an existing cover. Lyrics search request construction and
response parsing have isolated unit tests; the external service is inaccessible
from the local sandbox, so live lookup remains unverified. These
are not full app, installer or Windows tests. Run the opt-in media test with
`YTTRAYDL_TEST_FFMPEG` and `YTTRAYDL_TEST_FFPROBE` set. Other tag encodings,
artwork, window lifecycle, cancellation, shortcut forwarding and installer
upgrade/uninstall remain unverified. ffprobe may not expose every lyrics frame;
remuxing may not preserve every tag or artwork. The original remains untouched.

Converter percentage and ETA: **Unverified** on Windows. The optional ffprobe
lookup and trim-aware estimate are approximate, especially with unusual
containers or variable encoding speed. Cancellation, fallback and visual updates
need interactive Windows testing.

Hardware converter encoders: **Unverified** on real Windows hardware. Unit tests
cover encoder selection, profile restrictions and quality-option validation;
no claim is made that a particular GPU, driver or ffmpeg build supports these
encoders. Software remains the default, with no silent hardware fallback.

Video converter including batch, trim, crop, resize, queue editing, codec
profiles, quality presets, encoded-time progress, rotation, audio removal and
audio-only profiles: **Unverified** on Windows.
Argument/path, trim, crop, resize and batch worker tests were added. An isolated
Linux harness using the real converter and owned-process modules passed unit,
batch and opt-in ffmpeg integration tests including trim, crop, resize, progress,
HEVC, AV1, audio extraction and rotation; it is not the full application suite. The integration tests can
also be run with `YTTRAYDL_TEST_FFMPEG` set when running `cargo test --locked`;
set `YTTRAYDL_TEST_FFMPEG_ADVANCED` as well for HEVC and AV1. Real Windows
conversion, cancellation, window lifecycle, tray launch, direct launch,
installer shortcut behavior and batch conflicts still require Windows testing.

Downloads direct-launch intent and optional desktop shortcut: **Unverified**
on Windows. Cold launch, running-instance delivery, focus, installer upgrade
and uninstall require real Windows validation.

Audio encoding quality selection: **Unverified** on a real Windows machine.
Argument construction and settings compatibility have regression tests; a Windows
run with actual yt-dlp and ffmpeg is still required to verify UI and output.

The release target is **0.8.0**. Its exact-version field and release gates remain
pending until recorded; the [release contract](RELEASE-0.8.0.md) preserves actual
0.7.1 candidate qualification separately as historical baseline evidence. CI
script generation and static checks do not establish runtime verification.

### 0.7.0 validation

These rows distinguish native Windows fixture evidence from manual application
behavior. Historical field reports below remain scoped to their original versions.
See the [migration and validation contract](RELEASE-0.7.0.md).

The final disk-correction run passed all five repository gates: `cargo fmt --all`,
host clippy, Windows-target clippy, `cargo test --locked` and the Windows-target
all-target check (each exited 0). The native suite passed 98 tests: 83 library,
1 hook integration, 4 manager/background and 10 process lifecycle tests. These
fixtures use controlled local executables; they do not download real media.

| Area | State | Evidence and remaining scope |
| --- | --- | --- |
| Clipboard allocation bounds | Verified (native controlled memory); application acquisition partially verified | `clipboard_allocation_must_hold_whole_units`, `bounded_clipboard_requires_terminator` and `native_owned_allocation_is_bounded` pass. Malformed data through the real Windows clipboard listener has not been exercised. |
| Executable/argv completion hooks | Verified (native fixture) | `completion_hook_passes_exact_argv_to_native_fixture`, single-pass expansion and rejected-template tests pass. A configured hook after a real media download remains unverified. |
| Final download path | Verified (logic and native fixture) | Final-marker/postprocessing parsing, late-intermediate handling and `final_paths_are_applied_before_immediate_exit_acknowledgement` pass. Real media merge/extraction remains unverified. |
| Destination-specific disk admission | Verified (injected provider) | Override/default destination, unknown-space and eligible-queue tests pass. Actual multi-volume low-space behavior remains unverified. |
| Automatic disk recovery | Verified (injected clock) | Blocked-to-ready recovery, occupied-slot cadence and `missing_binary_defers_expired_disk_rechecks_and_recovers` pass. Manual low-space recovery remains unverified. |
| Bounded background processes | Verified (native fixtures) | Hang, flood, line/output caps, cancellation, watcher isolation, background shutdown and failed-install preservation tests pass. Real network probe/install behavior remains unverified. |
| Process-tree lifecycle | Verified (native Windows fixtures); Unix runtime unverified | Ten process tests plus manager pause/cancel/shutdown tests pass, including descendant-write cessation, inherited pipes, owner drop, callback failure and repeated cleanup. `termination_failure_with_inherited_pipe_returns_promptly` covers cleanup failure. These results do not verify GUI interactions or Unix execution. |
| Rust 1.89 minimum | Partially verified | Local native Windows `cargo +1.89.0 check --locked --all-targets` exited 0. Linux and Windows minimum-toolchain CI results remain pending until push. |

The locked graph declares Rust 1.89 for `uuid` 1.28.0 and Rust 1.88 for the
GUI/image dependencies. CI checks the supported Linux library and native Windows
application graphs using an explicit minimal 1.89.0 toolchain, alongside stable
verification and packaging jobs. Linux minimum-toolchain and Unix runtime results
are not established by the local Windows checks. Final independent review,
refreshed release artifacts and packed-crate consumption are tracked by the
[release contract](RELEASE-0.7.0.md#release-checklist).

### Historical evidence (through 0.6.1)

| Area | State | Evidence |
| --- | --- | --- |
| URL extraction / normalization | Verified | Unit tests in `url_detect.rs` |
| Domain rules + decision engine | Verified | Unit tests in `rules.rs` / `settings.rs` |
| Dedupe window | Verified | Unit tests in `dedupe.rs` |
| yt-dlp argument building | Verified | Unit tests in `ytdlp.rs` (arg vectors per preset) |
| Progress line parsing | Verified | Unit tests against real yt-dlp line shapes |
| Info JSON parsing | Verified | Unit tests in `ytdlp.rs` |
| Download manager queueing/cancel logic | Verified (logic) | Unit tests; process plumbing partially verified |
| Queue management + popup positions (0.2.9) | Logic verified; UI **Unverified** on-machine | Manager unit tests cover pause/resume/reorder/retry/remove/clear/cancel-all and the paused-event routing; `--limit-rate` covered by arg-building tests. The Downloads-window controls, tray Pause-all item, and the three new popup positions need a real-machine pass |
| 0.3.0 feature set | Logic verified; UI **Unverified** on-machine | Arg tests cover SponsorBlock + playlist override; rules tests cover domain-preset resolution. The popup playlist row, taskbar progress bar, finish sound, drag-and-drop, settings import/export, and the update check need a real-machine pass |
| 0.4.0 feature set | Logic verified; UI **Partially verified** on-machine (rendering) | Arg tests cover subtitles-only, audio-convert formats, split-chapters and the output-dir override; unit tests cover playlist-entry parsing and the watcher's baseline/new-entry diffing. SEAN's 2026-10-23 captures of a real 0.4.0 run show the panel and all four Settings tabs rendering with the new controls present (animation toggle + queue-empty action; split chapters + disk guard + post-download command; channel watcher editor; quality-by-domain) and the hide-icon dialog. The behaviours themselves — watcher end-to-end, popup thumbnail, per-download folder, saved list, failure banner, queue-empty actions, disk guard, post-download command, portable mode — still need a real-machine pass |
| Ninth field report (2026-10-23) | Blank window on restore from tray (0.4.0) | SEAN ran 0.4.0 (captures above; a completed download sits in Recent, ffmpeg found, managed yt-dlp 2026.08.19). Closing the window to the tray with the Settings drawer open, then restoring, showed a blank window. Cause: the close paths reset the drawer state and hid the window in the same frame — the OS window kept its drawer-open width while hidden and the shrink-back resize never ran. 0.4.1 routes every panel hide through `begin_panel_hide` (drawer closes fully first, then the hide lands) |
| Tenth field report (2026-10-23) | v0.4.1 fix **Verified** | SEAN ran 0.4.1 and confirmed "all good" — restoring from the tray after closing with Settings open now returns a working window; the settings-close-first fix is field-verified |
| Eleventh field report (2026-10-27) | Panel right-edge clipping + tray autostart exit on v0.5.0 | SEAN's captures of the real v0.5.0 install: at launch the status pill and the manual-link Download button run off the panel's right edge and the footer Exit button truncates; after a resize Exit still clips and a Recent row's folder button sits half off the edge; with the Settings drawer open, panel content paints under the drawer. The status dots also render as hollow squares (the ● character, U+25CF, is missing from egui's default font). Separately: unticking "Start with Windows" in the tray menu exits the program — prime suspect is the handler calling set_checked on the muda item inside muda's own dispatch (the RefCell-borrowed panic class proven in the eighth report); mechanism not yet proven, so the 0.5.1 autostart branch logs every step (current → target, registry done, settings saved) to pinpoint it if it recurs. 0.5.1: Settings is its own window (drawer machinery removed), panel rows are width-budgeted with a hard clip at the panel rect, dots are painted circles, and tray checkmarks are owned by sync_tray in app context. Fix **Unverified** until SEAN's next run (see the twelfth report for what that run showed) |
| Twelfth field report (2026-10-27) | v0.6.0 premium design renders on-machine; 0.5.1 fixes visible | SEAN's captures of the real v0.6.0 install (now the README screenshots): the premium panel (gradient header band, Engine well, switches, drawn-icon buttons, Recent card with painted play triangle and filled status dot, recessed footer) and the Settings window on all four tabs (segmented tab bar, switches, segmented Default action, thin-track sliders with white thumbs and value chips; Downloads checkboxes; Domains editors; yt-dlp/ffmpeg/data cards) all render on-machine. The same captures show the 0.5.1 fixes holding: Settings sits in its own window, and panel rows stay inside the window edges — the status-pill text and the Settings…/Downloads…/Download…/Hide tray icon… labels truncate inside their controls instead of running off. The tray "Start with Windows" untick is not exercised by these captures, so that part of 0.5.1 remains **Unverified** |
| 0.5.0 polish pass (theme, panel, settings, popup, downloads, toasts, dialogs) | **Partially verified** on-machine (rendering) | Theme/layout code compiles and passes the full gate on the build VM; egui style values were checked against the vendored egui 0.33.3 source. SEAN's 2026-10-27 captures of a real v0.5.0 install show the new look rendering (panel, cards, pill tabs, primary buttons) — and found the right-edge clipping defect fixed in 0.5.1 (eleventh field report) |
| 0.6.0 premium polish pass (depth system, gradient band + primary buttons, hero popup, segmented Settings, chips, switches) | **Verified** on-machine (rendering, panel + Settings — from captures); popup/Downloads/toasts rendering still **Unverified** | Code compiles and passes the full gate on the build VM; custom-painted pieces (gradient strips, slider thumb overlay, chip/segment geometry) were derived from the vendored egui 0.33.3 source. SEAN's 2026-10-27 captures of the real v0.6.0 install (twelfth field report) show the panel and all four Settings tabs rendering with the premium system in place, including the white slider thumbs aligned on their tracks and the value chips. The hero popup's computed height against real video info, the Downloads window and the toasts were not captured and still need a real-machine pass |
| Whole-crate compile, Windows target | Partially verified | `cargo check/clippy --target x86_64-pc-windows-msvc` + Windows CI |
| Eighth field report (2026-10-23) | "Everything works fine" on 0.2.7, with full log | FIELD-CONFIRMED: sends=drained (29/29, 38/38), heartbeats continue across tray interactions, left-click OS restore fires (`show_main_window -> true`), handler-direct Exit executes. Two findings in the same log: (1) the exit path PANICKED — `muda windows mod.rs:122: RefCell already borrowed`, then "panic in a function that cannot unwind" — because the handler dropped the tray handles (muda objects) inside muda's own menu dispatch, which holds that RefCell; the process aborted mid-drop, which still read as "exited" to the user. (2) Menu-ID correction: the handler log proves MenuId 1011 = **Exit** (the 0.2.7 handler names it from the stored ids) — the sixth/seventh reports' arithmetic inference (1011 = Hide icon) was wrong; in 0.2.5 SEAN was clicking Exit ×3 + one other item. Code never relied on the arithmetic (ids are captured from the item objects), only the report narrative did. 0.2.8: Exit routes through the app's graceful shutdown (event forwarded) + a 750 ms forced-exit fallback thread; nothing is dropped inside the dispatch. SEAN-requested in the same report: single left-click toggles the window — `platform::toggle_main_window` (reads real OS visibility; SW_HIDE/SW_SHOW+foreground), handler sends `TrayUiEvent::WindowToggled(visible)` which the app adopts as `show_panel`; 350 ms debounce because Windows delivers a second Up for double-clicks (visible in this very log), which would toggle twice. |
| In-app ffmpeg install (0.2.0) | **Unverified** on-machine | Download/unpack logic mirrors the yt-dlp installer (curl.exe + tar.exe, both in-box); the archive-layout finder `find_ffmpeg_exes` and the managed `--ffmpeg-location` wiring are unit-tested. Needs a real click-through. |
| Close-window choice dialog (0.2.0) | **Unverified** on-machine | CloseAction setting: default/serde/legacy-load unit-tested; the four outcomes reuse proven paths (exit flow, tray hide, hide_entirely, ViewportCommand::Minimized). Needs a real click-through of each choice. |
| Seventh field report (2026-10-23) | Tray menu still not working on 0.2.6, with full log | The 0.2.6 instrumentation pays off: `app created` ×1 (no recreation), `channel replaced: false` (fresh channel), hb at +5 s shows frames=713 (update running at ~140 fps, panel visible) — then handler lines for two menu picks (later handler-proven to be Exit picks — see the eighth report's MenuId correction) and NOTHING further: no consumption lines, no later heartbeats, while handlers keep firing. Reading eframe 0.33.3's vendored runner explains the wedge: repaint scheduling (`request_repaint_after` delay dedup, `UserEvent::RequestRepaint` cumulative-pass staleness check, `RepaintAt` bookkeeping) is left permanently disarmed by the tray menu's nested TrackPopupMenu message loop on the winit thread — winit keeps dispatching window messages (tray callbacks fire, handlers log) but no egui pass is ever scheduled again, so events queued for `update()` wait forever. 0.2.7 removes egui from the critical path: tray handles live in a thread-local cell (tray-icon/muda handles are `Rc`-based and thread-affine — a shared `Mutex` cell does not compile); the menu handler EXECUTES exit, the three toggles and hide-icon (settings-file writes + checkmark/visibility under the same access), and open-folder directly; only downloads/settings/about/download-from-clipboard are forwarded (and now also raise the window at OS level). App reloads settings when the file's mtime changes so handler writes are adopted, not overwritten. (Resolved by the eighth report.) |
| Installer (Inno Setup, 0.2.1) | Build verified in CI; install behavior **unverified** | `installer/yttraydl.iss` — per-user, no admin, Start-menu entry, optional desktop/startup tasks, uninstaller keeps `%APPDATA%\ytTrayDL`. |
| Sixth field report (2026-10-23) | Tray menu still doesn't work; tray click doesn't restore window (0.2.5 + screenshots + full log) | The 0.2.5 log splits the bug precisely: handlers FIRE for every icon/menu click (production leg fixed by 0.2.4), but ZERO consumption lines — events die between handler and `process_tray_events`. Two live suspects: (a) the `OnceLock` sender strands sends on a dead channel if the app object is ever recreated (send errors were swallowed by `let _ =`); (b) `update()` stops running while the root viewport is hidden, so nobody drains. 0.2.6 attacks both: sender slot is replaceable (`Mutex`, overwritten at install) + send results/count failures logged; update heartbeat (frames/sends/errs/drained/panel every 5 s) + "app created" log to prove (b) or a recreation; and the left-click handler restores the window at OS level (`platform::show_main_window`, EnumWindows by PID+title) independent of egui scheduling. SEAN's screenshots also confirm: panel, Settings drawer (width-only expansion working), and the hide-icon dialog all render correctly on 0.2.5. (Answered by the seventh report.) |
| Fifth field report (2026-10-23) | Window changes height when Settings opens | By design of the 0.2.1 drawer animation (height grew toward 580 px while widening) — SEAN's call: expansion should be width-only. 0.2.5 pins the height to the window's live height during the animation; the drawer content already scrolls, so no minimum-height need remains. Same release train: SEAN also asked for a 32-bit version — i686 check/clippy joined the gate, CI builds both architectures (x86 exe verified PE32), and v0.2.4 gained x86 installer + portable assets. SEAN also confirmed detection scope stays Known-sites-only by default (69 built-in domains + user allow list). Drawer behaviour confirmed via SEAN's 0.2.5 screenshots (sixth report); dual-arch assets ship since 0.2.4. |
| Fourth field report (2026-10-20) | "Exit doesn't work"; tray click behavior wrong | Tray clicks were genuinely wrong and are fixed in 0.2.3: menu popped on left-click (tray-icon default) while the same click toggled the window; now left-click opens+focuses, menu is right-click only (`with_menu_on_left_click(false)`). The Exit half was then NOT the stale-instance suspect: **closed by SEAN's 0.2.3 log (2026-10-23)** — a clean `launch: v0.2.3` with `already_running=false`, tray created, and then *zero* tray-menu click lines despite a right-click → Exit. Delivery itself was dead: polling `TrayIconEvent::receiver()` / `MenuEvent::receiver()` yielded nothing under eframe, in every version — the icon rendered and the menu displayed (both native-side), so the app looked alive while deaf. (The 0.2.1 "tray Exit" report was this same bug, misattributed twice.) **0.2.4 fix:** the integration tray-icon documents for winit apps — `TrayIconEvent::set_event_handler` + `MenuEvent::set_event_handler` forwarding into an app-owned channel, installed before the icon is built, waking the UI via `Context::request_repaint`, and logging at production (handler) and consumption (named click) so any residual failure localizes from the log alone. Global receivers remain drained as a documented no-op fallback. Delivery confirmed by the 0.2.5 log (handlers fire for every click — sixth report); the consumption half of the fix landed in 0.2.7 and was field-confirmed in the eighth report. |
| Third field report (2026-10-20) | X button exited instead of prompting | Root cause found in egui's close protocol: an unanswered `close_requested` closes the viewport — the app must answer with `ViewportCommand::CancelClose` to hold the window open. The 0.2.0 close-choice code reacted but never vetoed, so the dialog design never actually worked on a real machine (SEAN's click-through is what caught it). 0.2.2 vetoes for Ask/Tray/Taskbar/Hide; Exit needs no veto. Also in 0.2.2: the panel Settings button toggles the drawer. Pending SEAN's confirmation. |
| Second field report (2026-10-20) | Tray Exit appeared to do nothing | The 0.2.0 quit path saved state, sent `ViewportCommand::Close` to the root, and relied on the window stack unwinding to end the process — on SEAN's machine it did not end. 0.2.1 makes exit deterministic (cancel downloads → save → diag-log → `process::exit(0)`), logs tray Exit requests, and the close-choice logic never intercepts a close while exit is in progress. (The Exit clicks themselves were victims of the fourth report's dead delivery; final confirmation in the eighth report.) |
| First field report (2026-10-20) | Root cause CONFIRMED via the 0.1.1 diagnostic log | v0.1.0/0.1.1 exe "did nothing" on a real PC. The log captured a panic in wgpu 27.0.1 instance creation: "No wgpu backend feature that is implemented for the target platform was enabled" — the build enabled eframe's wgpu feature without any backend (DX12/Vulkan). The hidden-by-design first launch was a real design flaw but NOT the cause of this crash. Fixed in 0.1.2: glow (OpenGL) renderer via Cargo feature + pinned `Renderer::Glow`, plus catch_unwind around startup so any startup panic shows the error dialog. Awaiting re-test of 0.1.2 on the same machine. |
| Settings slide-out drawer + condensed layout (0.2.1) | Code-reviewed; visual check pending | Settings moved from a separate window into a right-side drawer in the main window: opening animates the window wider over ~220 ms (ease-out), content is fixed-width and clipped mid-slide, closing reverses it; window size while closed is tracked so the animation base follows user resizes. Drawer content: tighter row spacing, Notifications + Advanced collapsible (collapsed by default). All open paths (panel button, tray menu, relaunch/--show) show the panel first; tray/hide close actions snap the drawer shut with the window. |
| Clipboard listener on a real PC | Partially verified | SEAN's captures (2026-10-23) show the detection popup on his machine mid-countdown with probe-filled title/uploader/duration for a copied YouTube link; no log examined |
| Tray menu actions | Verified | 0.2.7 field log (eighth report): every action executes; sends=drained |
| Hide icon + relaunch recovery | Partially verified | Hide confirmation dialog captured from a real run (0.2.5); since 0.2.7 the handler hides the icon directly. The full hide → relaunch/Ctrl+Alt+G/`--show` recovery cycle has not been reported end-to-end |
| Popup placement / DPI behaviour | **Unverified** | Needs an on-machine run |
| End-to-end download of a real video | Partially verified | SEAN's panel capture (2026-10-23) shows the same video from the popup capture listed under Recent, with "ffmpeg found" and the managed yt-dlp copy reported in the panel; no log examined |

## Roadmap ideas (post-v0.1)

- Per-monitor popup placement + remember last position.
- Playlist item picker in the popup.
- ~~Thumbnail image in the popup~~ — shipped in 0.4.0 (bundled curl
  for bytes + the `image` crate for decode).
- Drag-and-drop a URL/text file onto the panel to queue downloads.
- Optional global hotkey "download clipboard now" (bypasses the popup).
- ~~Signed release + GitHub Releases publishing with checksums~~ —
  publishing + SHA256SUMS done (since v0.2.1); signing intentionally
  not pursued (owner's rule: no signing unless a platform requires
  it).

## Historical 0.7.1 candidate field qualification

| Area | Status | Scope / evidence |
|---|---|---|
| Real-media pipeline | Verified | Nine original loopback scenarios against real yt-dlp/ffmpeg/ffprobe, locally and hosted CI; final output/history/hooks and process cleanup asserted |
| Popup work-area placement | Verified | Actual decorated rectangle translated from [1478,516,446,591] to [1462,437,446,591] inside work area [0,0,1920,1040], unchanged size |
| Saved normal window size and position | Verified | Main, Settings, Downloads moved/resized, closed/reopened and app restarted; exact rectangles and unchanged window-state JSON hashes verified on Windows 11 at 96 DPI |
| Exit during real ffmpeg | Verified | Actual GUI Download and named main Exit, observed ffmpeg, exit0 and all five owned descendants gone; no completed history or subsequent writes |
| DPI / monitor recovery | Partially verified | Pure boundary tests include negative origins, scaled dimensions across saved-state limits and oversized alignment; no physical display/DPI change performed |
| Installer lifecycle | Verified for the historical candidate | Corrected hosted clean, 0.6.1 optional tasks on, 0.6.1 on-to-off and 0.7.0 on-to-off jobs passed on b25047b (53/63/63/63 assertions). Exact 0.8.0 jobs remain pending; interactive installer wizard and actual sign-in are not covered |
| Headless console companion | Verified on Windows for local media | Process fixtures and actual yt-dlp/ffmpeg/ffprobe verified no-write previews, loopback download, file conversion and tag reading. Installer installation and removal remain covered by the isolated CI job. |
| Other feature runtime coverage | Unverified by this pass | This does not extend qualification to channel watching, external extractor changes, actual sign-in/reboot, in-app tool installation or accessibility |

The [release contract](RELEASE-0.8.0.md) describes current automated checks and
limits. Preserve earlier field reports as historical observations; this table
supersedes their pending status only for the exact areas listed above.

## Historical 0.8.2 Settings Verification

The [Settings without scrolling contract](SETTINGS-NO-SCROLL-0.8.2.md) records
that candidate's bounded-page behavior and verification matrix. Settings has since
changed; see the [current guide](USER-GUIDE.md). Earlier field reports and 0.8.1
responsiveness results above remain historical.

| Area | Candidate status | Scope / limitation |
|---|---|---|
| Settings actual-widget bounds and state | Locally verified by headless egui regression tests | Required practical size/text/DPI/progress matrix, all conditional fields, six paginated lists, actual add/remove/navigation and focused editor repacking; final exact-head Rust gates required before merge |
| Physical DPI / monitor transitions | Not performed in this pass | Headless pixels-per-point tests do not establish physical display behavior |
| Native Settings UI | Required before delivery | Owned private-profile inspection; does not certify accessibility |
| Exact-head CI and installer lifecycle | Required before merge | Full hosted matrix; no installer executes on the developer host |

### Playback and trim roadmap decision

Playback remains local-only. Network URL playback is deferred pending an
explicit opt-in and a reviewed URL/redirect, protocol, privacy and timeout
policy; this decision adds no network request. The player exposes the official
FFmpeg download page and explains explicit-path precedence if ffplay is missing.
Compatible trims may use stream-copy after bounded local ffprobe inspection;
unknown codecs or options requiring encoding use the existing re-encoder. Copy
cuts can begin at earlier keyframes and need not be frame-accurate. Explicit
hardware encoder choices always use that encoder and never fall back to software.
A copy attempt writes in a freshly created sibling directory and publishes with a
non-overwriting hard link. Only a nonzero ffmpeg copy exit, after cleanup, permits
fallback; cancellation, timeouts, I/O and publication failures stop the batch.
Filesystems without hard links cannot publish a copy; interruptions can leave a
temporary directory. Progress reports the current method and final counts.
See [ROADMAP.md](../ROADMAP.md) for validation status.


### Historical main window no-scroll revision

The previous fixed main panel used a six-button navigation grid for Player,
Lyrics & Tags, Video Encoder, Settings, Downloads and Output Folder. That grid
was superseded by the download-focused navigation described at the top of this
document. Its headless layout evidence and screenshots apply only to that earlier
candidate, not the revised UI.

Active downloads, history, saved links, ignored links, failure retry/dismissal,
and managed-tool progress/cancellation remain reachable in Downloads; tool setup
remains in Settings → Tools. Starting a tool operation opens Downloads for
progress. Interactive Windows rendering, focus and high-DPI behaviour of the
revised UI remain unverified.


### Main panel spacing and auxiliary window placement

The fixed main panel reserves space for its controls and gives additional
vertical space to the batch editor. Settings, Downloads, Player, Lyrics & Tags,
Video Encoder and About align their outer top-left corner to the
main window once per opening on Windows. The target keeps its size and is
clamped to the main monitor work area, so edge cases can change its exact
position. Existing Settings and Downloads saved sizes are restored first; their
saved positions no longer override this opening anchor. A user may move a
window freely while it is open; focusing an existing window does not reposition
it. Transient prompts keep their existing positioning rules.

Pure geometry and headless egui layout tests cover clamping and button bounds;
interactive Windows placement, visual spacing and mixed-DPI behaviour are
unverified for this revision. Historical verification above applies to its
original candidate, not the new alignment policy.

## Historical 0.14.0 Main Window and Batch Input

The 0.14.0 candidate added compact layout and explicit multi-link queueing. The
[current batch-input notes](MANUAL-BATCH-INPUT.md) describe the present controls;
the evidence in this table applies to the historical candidate.

| Area | Candidate status | Scope |
|---|---|---|
| Canonical batch parser and queue admission | Verified locally | Ordered normalized dedupe, invalid retention, byte/count boundaries, per-domain/default presets, archive and in-flight identity; no test pumps external downloads |
| Actual main widgets | Verified by headless rendering | Compact grid, bounded multiline editor, visible defaults, Enter/Ctrl+Enter, Paste/Clear/Undo and minimum/default-size bounds |
| Settings and other feature regressions | Verified for existing automated coverage | Full locked Rust suite and all-target checks retain the existing no-scroll Settings and feature actions |
| Native UI and physical DPI | Unverified for this candidate until owned UI check | Owned private-profile UI check; headless DPI simulations do not qualify physical monitor transitions or accessibility |
| Hosted CI and installer lifecycle | Unverified for exact candidate until hosted run | Exact-head full matrix; no installer runs on the developer host |

## Historical 0.14.0 Settings Polish

The [Settings polish contract](SETTINGS-POLISH-0.14.0.md) records that candidate's
header, navigation and content surfaces without changing preference semantics.
The table is historical and does not verify the revised UI.

| Area | Status | Scope |
|---|---|---|
| Settings renderer and retained state | Verified by local headless tests | Existing 3,009 required size/text/DPI/progress cases, all active values, six independent lists, focus and cancellation; targeted card/menu checks extend this coverage |
| Main and batch behavior | Verified by existing automated coverage | The Settings-only change preserves the separately tested main editor, batch parser and canonical queue admission |
| Native Settings image and interaction | Unverified until exact-candidate owned check | Private profile only; no host clipboard/startup changes or external downloads |
| Hosted CI and installer lifecycle | Unverified until exact-head hosted run | Final candidate requires the complete hosted matrix; no host installer execution |
