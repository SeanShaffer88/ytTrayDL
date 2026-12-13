# ytTrayDL 0.16.1

This Windows 10/11 x64 patch adds safety warnings and honest limits. It does not change the 0.16.0 look.

- Settings now warns when the download folder sits inside the app folder. The uninstaller removes the app folder and all files in it. Keep downloads outside the app folder.
- The main window shows the 100-link queue limit before you queue.
- The ffplay missing message now gives clear install steps.
- A new `docs/SECURITY.md` states the tool trust model. ffmpeg uses a SHA-256 check only. yt-dlp uses a pinned OpenPGP key.
- `docs/PARITY.md` now states the upstream limits. Site breakage and format problems come from yt-dlp and the site.
- Hardware encoding stays off by default and stays experimental. It is not verified on real GPUs.

The new warnings are verified by the full automated gate. They are not yet tried by hand on Windows.

## Important before uninstalling

Uninstalling removes everything inside the installation folder. Keep your downloads in another folder.
