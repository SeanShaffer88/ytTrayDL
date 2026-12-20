# Compatibility

**Last checked: 2026-12-19.**

## What this means

Compatibility is a snapshot, not a promise. Video and audio sites change their pages, players, and access rules without notice, and yt-dlp — the tool ytTrayDL uses for downloads — is updated to keep up. A site listed here as working on 2026-12-19 may stop working later, and a site not listed may still work. This app does not promise permanent support for any site or format.

## Tested sites (2026-12-19)

These are the sites covered in `docs/USER-GUIDE.md` as tested and working:

| Site | Tested use |
| --- | --- |
| YouTube (`youtube.com`, `youtu.be`, `music.youtube.com`) | Videos, playlists, Shorts, live streams, YouTube Music |
| Vimeo | Videos |
| SoundCloud | Tracks |
| Twitch | Clips and videos |
| Bandcamp | Tracks |
| Dailymotion | Videos |
| Mixcloud | Shows |

Other sites may work through yt-dlp, which supports many more sites, but they were not tested for this release and are not listed here as tested.

## Supported formats

- Video: MP4, WebM
- Audio: MP3, M4A, Opus, WAV, FLAC
- Video quality: Best, 1080p, 720p, 480p, 360p, Audio only
- Audio quality: Best, 320 kbps, 256 kbps, 192 kbps, 128 kbps, 96 kbps

Defaults are Best video quality and MP3 audio (see `docs/USER-GUIDE.md` and Settings in the app). A format or quality may be unavailable for a particular video; that is a limitation of the source, not a guarantee in this list.

## If a site stops working

In the app, the About / Help area and the download-failure message say:

> "A site that worked before can stop working when that site changes. Check for an app update, try again later, and report the problem if it continues."

That is the in-app notice mechanism for this release: it is plain text shown in About / Help and in the `SiteChanged` download-failure message (see `src/download_failure.rs`), rather than a live status feed, because the app has no telemetry or remote status check. The failure message classifies the problem and gives a safe next step instead of a vague error.

If a download fails:

1. Note the failure category shown by the app (unsupported link, temporary site change, network trouble, or local file-permission problem).
2. Retry once.
3. Check for an app update — an updated yt-dlp often restores a broken site.
4. If it still fails, report it using the steps in `docs/SUPPORT.md`. Include the app version and a redacted error log. Never include passwords, cookies, or session tokens.

## How this file is maintained

- Update the "Last checked" date and the tested-site table with each release that re-tests sites.
- Do not add a site to the tested table without testing it.
- When a listed site is confirmed broken, move it to a "Known issues" note in the release notes / CHANGELOG instead of deleting the history silently.
