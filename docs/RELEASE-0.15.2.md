# ytTrayDL 0.15.2

- Installer-only release. The program itself is unchanged from 0.15.1 — only the installer is new. The installer file is `ytTrayDL-v0.15.2-x64-Setup.exe`.
- The installer is re-packed with CrimsonInstall v0.7.1, which fixes three installer bugs:
  - **Installer options now work.** The install-scope choices and the checkboxes never held a checked state, so no marks showed and your choices were silently ignored during setup. They now register, and show bold marks — a solid dot in the chosen option, a white check on crimson in a ticked box.
  - **The installer shows the ytTrayDL icon** in its title bar and in the taskbar. Before, a bug in the packager hid the packed icon from Windows, so the generic Windows icon showed instead.
  - **The welcome screen is cleaned up.** The tagline now sits under the program name in smaller text and wraps instead of running off the edge. The version is on its own line. The "View License Agreement" link is gone, and the button that opens the license is now called **Read License**. The crimson accent is darker.
- The installer still does not download yt-dlp and ffmpeg during setup. If you need them, install the tools afterwards in **Settings → Tools**.
- The optional desktop shortcuts for the Downloads, Converter, and Lyrics and Tags / Player modes are still not offered during setup. The Start Menu shortcut works as before.
- An installed copy keeps its data in `%APPDATA%\ytTrayDL`, as before. The installed payload does not include `portable.txt`.

The Windows installer and portable ZIP both include the console companion. Local playback needs ffplay if it is not already installed.
