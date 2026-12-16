# ytTrayDL — agent notes

- Architecture rule: all decision logic lives in the library
  (`settings`, `url_detect`, `rules`, `dedupe`, `ytdlp`, `download`,
  `history`) and must stay testable off-Windows. The GUI
  (`src/gui.rs`, `src/gui/gui_windows.rs`) renders state and collects
  intent; it does not invent rules.
- Win32 surface lives only in `src/platform/windows_impl.rs`. Keep it
  narrow: clipboard listener, single-instance/show event, hotkey,
  autostart, ShellExecute, cursor position.
- Gate (all of it, every change):
  `cargo fmt --all`,
  `cargo clippy --all-targets -- -D warnings`,
  `cargo clippy --target x86_64-pc-windows-msvc --all-targets -- -D warnings`
  (host clippy never sees `cfg(windows)` code),
  `cargo test --locked` (full suite — never a filtered subset),
  `cargo check --target x86_64-pc-windows-msvc --all-targets`.
- Never claim Windows runtime behaviour is verified until it has run
  on a real Windows machine; keep the verification matrix in
  `docs/DESIGN.md` current with Verified / Partially verified /
  Unverified labels.
- URLs from the clipboard are data, never shell text: yt-dlp is always
  spawned with an argv vector and the URL after `--`.
- Documentation names no third-party products beyond components
  actually used (yt-dlp, ffmpeg, Windows APIs).
- License: MIT. Look: black/red Command Deck family identity.

<!-- toolbox-contract:begin -->
## Toolbox handoff

Use the [shared Toolbox guide](https://github.com/SeanShaffer88/aitools/blob/main/docs/LOCAL-TOOLBOX.md) before planning a build, test, package check, or release check. Use the project's own instructions and pinned tool versions first.

- On a configured Windows workbench, run the local Toolbox status check and use the relevant Headroom preflight before a large job. For GateRunner, preview the project gate, review its commands and checkout, then run the reviewed gate. Without the workbench, use the same repository-native commands and report which Toolbox checks were not run.
- Delegate only named, reviewed checks. Pass the checkout and revision, the files or fixture, the expected result, and the evidence to return. Use Toolbox handoff for supported offline evidence checks. Do not give another worker release, publish, credential, or cleanup authority through a handoff.
- Reuse PublishPilot for release-file verification, PortableProfiles for portable launcher checks, and the project's documented tools for native tests. A helper result is evidence for that check only; it cannot waive any required project or release gate.
<!-- toolbox-contract:end -->
