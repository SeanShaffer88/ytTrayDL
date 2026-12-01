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

- Interactive Windows 10/11 verification for the player,
  module shortcuts, hotkey recovery and accessibility —
  `ROADMAP.md` Milestone 1.
- Hardware-encoding matrix is empty; hardware encoders are
  labelled experimental in the UI until it is filled —
  `docs/HARDWARE-ENCODING-MATRIX.md`.
- Screenshots predate v0.14.0; the owed captures are listed in
  `docs/screenshots/CAPTURE.md`.
- Popup placement now uses the cursor's monitor work area;
  physical mixed-DPI transitions remain unverified.
