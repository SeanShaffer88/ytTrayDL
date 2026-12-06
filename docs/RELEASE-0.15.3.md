# ytTrayDL 0.15.3

This release focuses the Windows 10/11 x64 app on pasting links and queueing
downloads with your existing defaults.

- Downloads, Output Folder and Settings remain visible in the main window.
  Player, Lyrics & Tags and Video Encoder remain available under **Local tools…**,
  from the tray and through their existing launch arguments.
- Settings starts in an Everyday view; choose **Advanced** for site rules and
  the remaining options. Switching views does not reset saved values or drafts.
- When yt-dlp or ffmpeg is missing, **Set up tools** opens the relevant Settings
  section. Choose an existing copy or explicitly start a managed download;
  the release installer does not download media tools automatically. A custom
  ffmpeg path takes precedence even when it is invalid.
- The main clipboard switches expose accessible names and checkbox roles. The
  [interactive verification checklist](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.3/docs/INTERACTIVE-VERIFICATION.md) records the
  Windows desktop checks still needed.

## Important before uninstalling

Keep downloads and other personal files **outside the installation folder**.
Source review of the CrimsonInstall v0.7.1 uninstaller used by this release
indicates that it removes the folder's contents, including unrelated files. Move
or back up any personal files inside it before uninstalling. Actual released-binary
and interactive uninstall behavior remain unverified; see the
[installer verification notes](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.3/docs/INSTALLER-VERIFICATION.md#uninstall-data-safety).
A normal installed app stores its settings and managed tools separately in
`%APPDATA%\ytTrayDL`; the portable ZIP uses its `portable.txt` marker and keeps
app data under `ytTrayDL-data` beside the executable.

## Verification and limits

Physical Windows interaction, screen-reader behavior, player controls, shortcut
activation and hardware encoding remain unverified. The player requires a
separately installed ffplay; hardware encoding is experimental. Hosted CI's
previous-stable installer job still assumes the historical Inno packaging and
cannot qualify an upgrade of the current CrimsonInstall release. See the
[roadmap](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.3/ROADMAP.md)
and [installer checklist](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.3/docs/INSTALLER-VERIFICATION.md)
for the open work. Do not interpret automated or headless tests as physical
Windows verification.
