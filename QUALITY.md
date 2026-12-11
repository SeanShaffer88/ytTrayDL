# Quality

## Gate

Every change runs the full repository gate in `AGENTS.md`:
formatting, host clippy, Windows-target clippy, the full locked
test suite, and the Windows-target check. A change is not done
while any part of the gate fails.

## Evidence labels

Claims in `DESIGN.md`, `ROADMAP.md` and release notes use three
labels only: **Verified** (evidence on a real Windows machine or
a cited hosted run for that exact code), **Partially verified**
(some evidence, named limits), and **Unverified** (logic/hosted
tests only). Hosted CI is never presented as interactive
verification.

## Known quality debt (tracked, not hidden)

- **Unverified:** the revised main window, Local tools menu, tool-setup entry and
  Everyday/Advanced Settings on interactive Windows 10/11 desktops. Headless
  tests cover layout, navigation, accessibility metadata and state preservation,
  not native focus, screen readers or real tool downloads.
- **Unverified:** interactive player controls, module launch/shortcut forwarding,
  hotkey recovery and accessibility — `ROADMAP.md` Milestone 1 and the
  [interactive checklist](docs/INTERACTIVE-VERIFICATION.md).
- **Unverified:** the current CrimsonInstall install/upgrade/uninstall lifecycle.
  Source review of the pinned uninstaller (CrimsonInstall v0.7.1 and v0.15.0)
  shows it removes the installation directory's contents, including unrelated
  files. Keep downloads and personal files outside that directory. The
  `windows-installer-previous-stable` hosted job covers a silent upgrade and
  uninstall and records what happens to a file inside the install folder; the
  setup window is not exercised. See the [installer checklist](docs/INSTALLER-VERIFICATION.md).
- Hardware-encoding matrix is empty; hardware encoders are
  labelled experimental in the UI until it is filled —
  `docs/HARDWARE-ENCODING-MATRIX.md`.
- Screenshots predate v0.14.0; the owed captures are listed in
  `docs/screenshots/CAPTURE.md`.
- Popup placement now uses the cursor's monitor work area;
  physical mixed-DPI transitions remain unverified.
