# Interactive Windows verification checklist

**Unverified:** this checklist is a plan, not evidence that the current UI,
player, shortcuts, accessibility or any GPU has been tested. Run it on both
Windows 10 and Windows 11 desktops before changing the corresponding roadmap
items. A hosted VM is useful separate evidence but does not replace physical
keyboard, display, screen-reader or GPU testing.

## Prepare and record

- Record the candidate version and commit or executable SHA-256, Windows edition
  and build, physical machine or VM, display scale, monitor arrangement, tool
  versions and whether the app is installed or portable. Record screen reader
  and version when applicable.
- Use a disposable Windows user or VM, synthetic files and URLs, and a writable
  portable copy with its `portable.txt` marker for isolation. Do not delete or
  overwrite a real user's settings, tools, media or clipboard data. Keep any
  PATH changes limited to the test process. Test a normal installation separately;
  its app data belongs in `%APPDATA%\ytTrayDL`, not the portable folder. Use an
  empty test install directory; the current uninstaller may remove its entire
  contents, as explained in the [installer warning](INSTALLER-VERIFICATION.md#uninstall-data-safety).
- Use only media you have permission to test. Tool installation requires an
  explicit action and network access. Media downloads also need the network and
  can start when a link is copied if auto-download is enabled; keep it disabled
  for offline cases. Sanitize logs and screenshots before sharing them.

## Core flow, setup and settings

- [ ] With neither tool discoverable, wait for the status check. Paste a synthetic
  link, try to queue it and confirm the draft remains. Select **Set up tools**;
  confirm the yt-dlp section offers **Install** and **Choose**. Opening the
  section alone must not start a tool download.
- [ ] Choose a trusted existing yt-dlp, or explicitly install it online. Observe
  progress, cancel a separate test operation and retry if needed. With yt-dlp
  found and ffmpeg missing, use **Set up tools** again and confirm it opens the
  ffmpeg section. Repeat with an earlier yt-dlp row keyboard-focused and confirm
  the ffmpeg section stays selected without starting an installation. For an
  invalid custom ffmpeg path, verify the warning and choose or clear the path;
  installing a managed copy does not override it.
- [ ] With usable tools, queue multiple permitted links using the defaults and
  inspect Downloads while the app stays responsive. Separately test **Review
  Options**, invalid lines, clipboard Ask mode and auto-download. Confirm that
  settings and previously configured site rules still apply.
- [ ] In the download popup, choose a different synthetic folder. Confirm **Set
  as Default** appears beside **Change…**, starts unchecked and fits with a
  long path at the display scales used in the test. Download once unchecked and
  verify the selected folder is used without changing Settings. Download again
  with it checked, restart and confirm the new default persists. Test reselecting
  the current default, picker cancellation, changing to another folder, Reset,
  Later, Not now, Ignore, window close and timeout; none should silently set a
  default. Check the checkbox with keyboard and Windows UI Automation too.
- [ ] Open Settings at its default and minimum sizes. Confirm everyday General,
  Downloads and Tools are reachable; select **Advanced**, visit Rules and other
  advanced controls, then return to **Everyday**. Check that saved preferences,
  custom formats, paths and unfinished rule drafts are not silently changed.
  Repeat with tool progress visible and at the display scales used in the test.
- [ ] In Tools with no custom paths, confirm both show automatic selection and
  their Copy actions are disabled without changing the test clipboard. Choose
  synthetic existing tools, copy each full path, and clear one override without
  changing the other. Check that **Jump to** reaches the selected section even
  when a page contains multiple sections.
- [ ] With only the keyboard, navigate the main controls and **Local tools…**,
  open each local window and return to Downloads. Check visible focus, activation
  and escape/close behavior. Verify the paste editor's Enter and Ctrl+Enter
  behavior without accidentally submitting a stale draft.

## Native launch, recovery and accessibility

- [ ] With the app stopped and again with an existing instance running, exercise
  `--show`, `--downloads`, `--converter`, `--tags` and `--player`. Check the
  intended window, existing-instance forwarding, focus, tray behavior and state
  retention.
- [ ] Create and activate Windows shortcuts for each of the four module arguments
  above, with the executable path quoted and the argument after it. Test each
  with the app stopped and already running. Current release Setup does not offer
  separate module shortcuts; also test legacy installer shortcuts if present.
- [ ] Hide the main window and tray icon using the confirmation; physically press
  Ctrl+Alt+G, then separately test `--show`/relaunch. Record registration
  conflicts, foreground focus and whether the tray icon is restored.
- [ ] Inspect the main clipboard and auto-download switches, **Set up tools**,
  **Local tools…**, Settings mode controls and download popup with Windows UI
  Automation and a screen reader. Record their actual names, roles, checked
  states and keyboard behavior; headless AccessKit metadata is not proof of what
  Windows exposes.

## Player and hardware

- [ ] Install ffplay separately. With synthetic local audio/video, exercise queue
  add/remove/reorder, repeat, previous/next, stop, closing/reopening the manager,
  and ffplay's own pause, seek and volume controls. Record failures and behavior
  when ffplay is missing or an explicit path is invalid.
- [ ] Test software conversion first, then each available hardware encoder with
  known local input. Record GPU, driver, Windows build, ffmpeg build, codec,
  settings and verified output or failure in the
  [hardware matrix](HARDWARE-ENCODING-MATRIX.md). Availability alone is not a
  successful encode, and hardware encoding remains experimental without evidence.

## Evidence template

For each case record: date; tester; candidate version and commit/hash; OS build;
physical/VM; display scale; relevant tool/GPU/screen-reader versions; exact
steps; expected and observed result; pass/fail/blocked; and a sanitized evidence
location. Keep incomplete or failed cases open in the roadmap; never infer a
physical pass from hosted or headless tests.
