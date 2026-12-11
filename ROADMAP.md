# Roadmap

Status below is deliberately evidence-based. Hosted automated tests are not a
substitute for interactive testing on a physical Windows desktop.

## Milestone 1 — interactive and hardware verification

- [ ] Windows 10 and 11: exercise the player queue, repeat, previous/next,
  stop, and ffplay's own playback controls on interactive desktops.
- [ ] Exercise the five launch intents (main, Downloads, converter, tags and
  Player), including manually created shortcuts and forwarding to an existing
  instance. The current release installer does not offer module desktop
  shortcuts; check legacy installer shortcuts only when testing that installer.
- [ ] Exercise the main queue, Local tools menu, missing-tool setup and
  Everyday/Advanced Settings on Windows 10 and 11, including keyboard use,
  compact sizes, existing settings and retained drafts.
- [ ] Verify physical Ctrl+Alt+G and `--show` recovery when the main window is
  hidden, including focus and tray behaviour.
- [ ] Inspect main-window switches, menu, Settings and popup controls with
  Windows UI Automation and a screen reader; record actual names and results.
- [ ] Record real GPU and driver results in the
  [hardware matrix](docs/HARDWARE-ENCODING-MATRIX.md).

All items above are **Unverified** on physical Windows hardware for the current
UI. The [interactive checklist](docs/INTERACTIVE-VERIFICATION.md) provides
repeatable steps and an evidence template. Record OS build, app version,
environment, steps and outcomes when evidence becomes available; headless UI
tests and hosted jobs do not close these items.

## Code-side review fixes (0.15.0)

- [x] Multi-monitor popup placement uses the cursor monitor's
  work area (`platform::place_popup`); physical mixed-DPI
  validation stays in Milestone 1 / the deferred DPI item.
- [x] Playlist item selection in the library and CLI
  (`--playlist-items`); a popup item picker remains future work
  and is stated as such in `docs/PARITY.md`.
- [x] CLI opt-ins for settings cookies, extra args and the
  completion hook; hardware encoders and Player labelled
  experimental/unverified in the UI until evidence exists.

## Milestone 2 — playback and trimming polish

- [x] Exercise stream-copy trimming with pinned real ffmpeg/ffprobe on hosted
  Windows, including batch copy, transform-driven re-encoding and a publication
  collision. Offline tests cover fallback and cancellation. Hosted CI
  [45542476148](https://github.com/SeanShaffer88/ytTrayDL/actions/runs/45542476148)
  passed for commit `4a5b9b8`.
- [ ] Verify keyframe limitations, method reporting and safe fallback in an
  interactive Windows session. Physical GPU encoding remains unverified.
- [x] Provide a direct ffplay download link and explain discovery and refusal.
- [x] Evaluate network URL playback: defer it. The current player is local-only;
  network playback would require an explicit opt-in, URL and redirect policy,
  protocol restrictions, privacy disclosure and cancellation/timeout design.
  No streaming implementation or background request is included in this decision.

## Milestone 3 — installer and release hardening

- [x] Exercise clean install, previous-stable upgrade, uninstall/reinstall,
  offline skip and fresh provisioning report in disposable hosted Windows CI
  [45547947249](https://github.com/SeanShaffer88/ytTrayDL/actions/runs/45547947249)
  for commit `e588cb5` using the since-superseded Inno installer. The release
  installer changed in 0.15.1; its interactive steps in the
  [installer checklist](docs/INSTALLER-VERIFICATION.md) remain open, and the
  older hosted evidence does not qualify it.
- [ ] Restore meaningful previous-stable hosted coverage for the current release
  installer while retaining the legacy Inno coverage. The
  `windows-installer-previous-stable` job now upgrades from the newest published
  CrimsonInstall release to a candidate packed like `release.yml`; tick this
  after it passes in hosted CI on `main`. See the
  [installer checklist](docs/INSTALLER-VERIFICATION.md#previous-stable-upgrade-with-the-release-installer).
- [ ] Address and test the current uninstaller's in-directory data-safety risk.
  Source review of CrimsonInstall v0.7.1 and the newly pinned v0.15.0 indicates that uninstall
  removes the installation directory's contents, including unrelated files.
  Keep user files outside that directory; actual released-binary behavior is
  unverified. See the [warning](docs/INSTALLER-VERIFICATION.md#uninstall-data-safety).
- [x] Verify the release packaging preflight with sanitized real-media evidence
  and checksums: hosted [45542474505](https://github.com/SeanShaffer88/ytTrayDL/actions/runs/45542474505)
  passed for commit `4a5b9b8` (workflow dispatch, no publication).
- [x] Exercise the repair verifier against built packages with simulated remote
  metadata in hosted [45547968517](https://github.com/SeanShaffer88/ytTrayDL/actions/runs/45547968517)
  for commit `e588cb5`, plus offline positive and negative tests.
- [ ] Verify actual tagged publication and draft repair using a future release;
  the simulated verification did not publish or repair a real draft.

## Deferred / Out of Scope

- Mixed-DPI interactive validation belongs to a dedicated display-behaviour
  milestone; it is explicitly not a release blocker for this roadmap.
- Full network streaming, accounts, telemetry and new background network calls
  are out of scope. Preserve the single-binary Rust/egui architecture.
