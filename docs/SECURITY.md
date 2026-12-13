# Security and trust model

This page states what ytTrayDL verifies, what it does not verify, and what network use it makes. It claims no stronger check than the code performs.

## Managed tool downloads

- yt-dlp: the app checks the downloaded file with SHA-256 and verifies a detached OpenPGP signature against a pinned upstream public key. This is strong only if the pinned key is the real upstream key. A compromise of the upstream key or of the release process before signing is outside this check.
- ffmpeg: the app checks the downloaded file with SHA-256 only. It does not verify a detached signature for ffmpeg, because the upstream build in use gives no signature that the app checks. A SHA-256 check proves the file matches the published hash. It does not prove who published the hash.
- Tool updates use the same checks as first installs.

## Downloads

- yt-dlp does the downloading. Site rules, sign-in needs and extractor behaviour come from yt-dlp and the site. See `docs/PARITY.md`.
- Links from the clipboard are data, never shell text. The app starts yt-dlp with an argument list and puts the link after `--`.

## Privacy

- The app sends no telemetry. It has no accounts and no analytics.
- The app uses the network only for these tasks: downloads you start, tool downloads and update checks, and lyrics search if you start it.
- Settings, history and the download archive stay on this PC.

## Uninstaller

- The uninstaller removes the install folder and its contents. Keep downloads and personal files outside the install folder. See `docs/INSTALLER-VERIFICATION.md`.
