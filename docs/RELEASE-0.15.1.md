# ytTrayDL 0.15.1

- The Windows installer is now built with CrimsonInstall instead of Inno Setup, and the installer file is renamed to `ytTrayDL-v0.15.1-x64-Setup.exe`. The program itself is unchanged from 0.15.0 — only the packaging is new.
- The installer no longer downloads yt-dlp and ffmpeg during setup. If you need them, install the tools afterwards in **Settings → Tools**.
- The optional desktop shortcuts for the Downloads, Converter, and Lyrics and Tags / Player modes are no longer offered during setup. The Start Menu shortcut works as before.
- An installed copy keeps its data in `%APPDATA%\ytTrayDL`, as before.

The Windows installer and portable ZIP both include the console companion. Local playback needs ffplay if it is not already installed.
