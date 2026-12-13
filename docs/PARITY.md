# Parity — what ytTrayDL does and does not cover

This page is the single place that states the project's parity
limits. Everything else defers to it.

## Against the original brief — at parity

Clipboard monitoring (event-driven), ask-popup and silent modes,
per-domain ignore / auto-download / allowed rules, per-domain
quality pins, hide-icon with three recovery paths, and settings
for quality, format, folder and notifications are all implemented
and released. See the verification matrix in `DESIGN.md` for the
evidence state of each behaviour.

## Against yt-dlp's full command line — deliberately a subset

ytTrayDL is a front-end, not a re-implementation. The GUI exposes
curated presets plus the user's own extra yt-dlp arguments
(Settings → Advanced → Downloads → Advanced), which is the supported escape hatch for
anything the presets do not cover. Not exposed as first-class
controls: arbitrary format-sort strings beyond the custom preset,
extractor-specific arguments except via extra args, and per-item
playlist picking in the popup (the library and CLI support
`--playlist-items` selections; the popup offers whole-playlist
vs. single-item only).

## Upstream limits — inherited from yt-dlp

- Site breakage, YouTube changes and format or extractor problems come from upstream yt-dlp and the site. ytTrayDL cannot fix them. Update yt-dlp (Settings - Tools) when a site changes.
- A format a site stops offering cannot be downloaded. A format yt-dlp cannot read cannot be offered in the GUI.
- The trust model for tool downloads is in `docs/SECURITY.md`.

## GUI vs. CLI (`yttraydl-cli.exe`)

The CLI covers downloading (inspect / plan / download), local
conversion, tag inspection and copy, artwork export, playlist
inspection and single-file playback. Intentional differences,
all opt-in rather than silent:

- Browser cookies from settings are used only with
  `--with-settings-cookies`.
- Extra yt-dlp arguments from settings are used only with
  `--with-settings-extra-args`.
- The post-download completion hook runs only with
  `--run-completion-hook`.
- The CLI never touches the tray queue, history, saved list or
  download archive, and uses the built-in filename template.
- Interactive-only surfaces have no CLI equivalent: the channel
  watcher, the popup, the player queue, and online lyrics search.

## Against dedicated local-media tools — not the goal

These remain optional extras under the main window's **Local tools…** menu;
the tray and direct-launch entry points remain available.

- **Player:** a queue manager around an external ffplay window;
  ffplay is installed separately, and interactive Windows playback controls
  remain unverified. No embedded playback, streaming or library database.
- **Lyrics & Tags:** edits land in a new copy; some tags, lyrics
  or artwork may not survive an ffmpeg remux (see USER-GUIDE).
- **Video Encoder:** software encoding is the supported path.
  Hardware encoders (NVENC / Quick Sync / AMF) are experimental
  and unverified on real GPUs — see
  `HARDWARE-ENCODING-MATRIX.md`.

## Platform parity

Windows 10/11, 64-bit only. There is no macOS or Linux product;
non-Windows builds exist only so the library and GUI compile and
test during development.
