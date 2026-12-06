# Modular product direction

This document records the existing module boundaries and their verification
limits. Downloads is central; the local video converter, lyrics/tags and Player
are optional extras in the main window's **Local tools…** menu. The tray and
direct-launch intents remain available. The current release installer does not
create separate module desktop shortcuts. Windows runtime behavior still needs
verification.

The converter supports local video/audio and batches. Lyrics/tags supports
local editing, opt-in online lyrics search and artwork handling. The local
player uses separately installed ffplay; playback remains unverified on real
Windows desktops. ytTrayDL remains a Windows 10/11 64-bit-only tray application.

## Product surfaces

- **Downloader:** the existing panel, download popup and queue remain available.
- **Video converter:** a separate window for converting local media, including
  output choices and a sequential batch queue.
- **Lyrics and tags:** a separate window for working with local audio metadata,
  artwork and lyrics. Existing lyrics must not be silently overwritten.
- **Player:** a separate window for music and video playback, with its own
  playback controls and queue. Online playback and account integration need
  their own service, privacy and dependency review.

Each implemented module remains reachable from the main panel, the tray menu
and its direct-launch argument. A manually created shortcut can use that
argument; it should open the requested module whether ytTrayDL is already
running or not. Interactive forwarding and focus remain unverified. Portable
use must not silently create shortcuts.

## Architecture and integration

Keep one app instance and one tray icon. Module windows should use independent
viewports and state, so opening or closing one does not close another, stop
unrelated jobs or shut down the tray app. Preserve the existing recovery paths
for a hidden tray icon and the existing panel close behavior. Long-running
conversion, lookup and playback operations must not block the UI thread.

A launch intent should identify the requested module by a fixed, validated
identifier. On a cold start the primary instance opens that window. On a later
launch the request must be delivered to the existing instance and acknowledged;
the secondary process must report delivery failures rather than silently doing
nothing. The current show event cannot encode a module, while the existing
bounded `WM_COPYDATA` URL path illustrates the necessary single-instance
handoff. Module intents must be distinct from URLs and must not be interpreted
as shell commands. Repeated requests should focus the existing module window.

Module decision logic and persistence belong in testable library code; GUI
views collect intent and render state. Shared tools and process lifecycle
handling should be reused without coupling the modules' queues or settings.
The installer should add a shortcut only when its matching launch intent and
working module are shipped, and remove its own shortcuts on uninstall.

## Design and validation

Use the project's FluentGruv design standard across the main panel and module
windows, with consistent accessible controls, keyboard navigation, contrast,
window sizing and high-DPI behavior. Reconcile the current Command Deck theme
with that standard as part of implementation rather than assuming existing
styling is already compliant. Preserve the bounded, non-scrolling Settings
layout.

For every module, test library logic and cold-start/running-instance intent
routing, window lifecycle and shortcut creation/removal. Exercise actual UI,
tray, shortcuts, job behavior and multiple DPI settings on Windows before
claiming runtime verification. Follow the full repository gate in `AGENTS.md`.

## Completion status and remaining validation

- **Implemented:** downloader, converter, lyrics/tags and local player windows;
  each has panel, tray and direct-launch entry points. Module operations have
  separate state and use owned background workers. Repeated open requests ask
  the existing module viewport for focus rather than creating another window.
- **Partially verified:** historical hosted Inno installer checks cover shortcut
  metadata; native two-process module intent delivery and headless focus-command
  tests have separate coverage. These do not qualify current release installer
  shortcuts or establish actual foreground activation.
- **Still unverified:** interactive cold and repeated shortcut launches, tray
  and module window lifecycle, concurrent real jobs, ffplay playback, accessibility
  and keyboard navigation, and physical mixed-DPI behavior on Windows 10/11.
- **Not complete:** full FluentGruv compliance and the light theme. Online player
  integration remains a future direction requiring separate service, privacy and
  dependency decisions; it is not implemented.

Roadmap completion requires closing these gaps with real Windows evidence and
any resulting fixes. Automated results alone must not be presented as interactive
verification.
