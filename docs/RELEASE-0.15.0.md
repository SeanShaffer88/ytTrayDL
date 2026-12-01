# ytTrayDL 0.15.0

- The download popup now appears on the monitor you are actually using, in the right place on multi-monitor and scaled displays.
- You can now download chosen items from a playlist instead of all or one: in the console companion, use `--playlist-items 1,3,5-8`.
- The console companion can now use your saved browser sign-in, extra yt-dlp arguments, and post-download command — only when you ask it to, with `--with-settings-cookies`, `--with-settings-extra-args`, or `--run-completion-hook`. Nothing changes unless you pass one of those flags.
- Hardware video encoding (NVIDIA, Intel, AMD) is now clearly labelled experimental in the converter, since it has not yet been verified on real graphics cards. Software encoding stays the default.
- Settings files now upgrade through an explicit migration step, so future updates will not silently lose older settings.

The Windows installer and portable ZIP both include the console companion. Local playback needs ffplay if it is not already installed.
