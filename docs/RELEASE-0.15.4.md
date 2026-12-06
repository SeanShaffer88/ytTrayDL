# ytTrayDL 0.15.4

This Windows 10/11 x64 patch improves the clarity of media-tool settings.

- An empty custom yt-dlp or ffmpeg path now displays **Automatic (no custom
  path)**. Its Copy button is disabled instead of replacing the clipboard with
  empty text. Use **Choose…** to select a custom path, and **Clear Custom Path**
  to return to automatic selection.
- Path-copy and clear actions have distinct accessibility labels. The Settings
  section selector is labeled **Jump to** because a page can show more than one
  section. Tools pages no longer reserve space for unavailable clear actions.
- The [README screenshots](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.4/README.md#screenshots)
  are user-provided v0.15.3 captures with personal paths redacted. They do not
  show the changes in this release.

The installer does not download yt-dlp or ffmpeg automatically. Install or
choose them explicitly in **Settings → Tools**.

## Important before uninstalling

Keep downloads and other personal files **outside the installation folder**.
Source review of the CrimsonInstall v0.7.1 uninstaller used by this release
indicates that it removes the folder's contents, including unrelated files. Move
or back up any personal files inside it before uninstalling. Actual released-binary
and interactive uninstall behavior remain unverified; see the
[installer verification notes](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.4/docs/INSTALLER-VERIFICATION.md#uninstall-data-safety).
A normal installed app stores its settings and managed tools separately in
`%APPDATA%\ytTrayDL`; the portable ZIP uses its `portable.txt` marker and keeps
app data under `ytTrayDL-data` beside the executable.

## Verification and limits

The tool-path and navigation changes have headless regression coverage, but
interactive Windows rendering, keyboard focus, clipboard behavior and screen-reader
behavior for this release remain unverified. The
[interactive checklist](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.4/docs/INTERACTIVE-VERIFICATION.md)
records the remaining desktop checks. Player controls, shortcut activation and
hardware encoding also remain unverified.

Hosted CI's previous-stable installer job still assumes historical Inno packaging
and cannot qualify an upgrade of the current CrimsonInstall release. See the
[installer checklist](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.4/docs/INSTALLER-VERIFICATION.md)
and [roadmap](https://github.com/SeanShaffer88/ytTrayDL/blob/v0.15.4/ROADMAP.md)
for open work. Do not interpret automated or headless tests as physical Windows
verification.
