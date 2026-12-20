# Support and feedback

## Free and clear

**ytTrayDL is free.** There are no ads, no optional donations, no account requirement, no usage caps, and no bundled offers. The app collects no telemetry and does not send usage data anywhere. Downloads go through yt-dlp and FFmpeg, which the app can install and update; the app itself does not require a sign-in. See `README.md` and the About / Help area in the app for the same statement.

Evidence in code: `Cargo.toml` lists no analytics, advertising, payment, or telemetry dependency; `src/settings.rs` stores settings locally and `src/gui/gui_windows.rs` (About window) states that there is no telemetry and no account. No donation, paywall, or bundled-offer code is present.

## How to report a problem

Use GitHub Issues: https://github.com/SeanShaffer88/ytTrayDL/issues — click **New issue** and choose the closest category below. A short optional feedback link is also in the app's About / Help area and in `README.md`.

### Categories

- **Compatibility** — a site or format that used to work, or should work, no longer downloads. Say which site and link type it was.
- **Usability** — a workflow, label, or setting is confusing or hard to find.
- **Bugs** — the app crashes, freezes, or does something wrong.
- **Feature requests** — a new capability or improvement.

### What to include

- App version (Help / About, or the release tag, for example `v0.18.0`).
- Windows version.
- The site and link type, and whether it worked before.
- The exact failure message the app showed, and a **redacted** error log if you have one. Remove personal information first.
- What you already tried (retry, app update, different format).

**Never include passwords, cookies, or session tokens** in an issue, log, or screenshot. If a log contains them, remove them before posting. Reports that contain credentials will be removed.

## Response time

**There is no guaranteed response time.** This is a small, volunteer-maintained project. Issues are normally reviewed in batches, not on a fixed schedule. Data-loss and security reports are reviewed first (see `docs/ROADMAP.md`), then widespread breakages, then confusing workflows, then smaller enhancements. A report does not guarantee a fix or a reply by a particular date.

## How reports are tracked

Reports are tracked in GitHub Issues by category (compatibility, usability, bugs, feature requests) and by severity:

- **Critical** — data loss, security, or the app is unusable.
- **High** — a widely used site or core workflow is broken.
- **Medium** — a single site, format, or workflow is broken or confusing.
- **Low** — a small improvement, wording fix, or edge case.

Frequency is reviewed when a release is planned: how many reports describe the same site, failure, or workflow, and how widespread it is. A count is a signal, not a vote.

**Reports are not a representative survey.** People who hit a problem are far more likely to report than people for whom the app works, and the reporters are self-selected. Do not treat issue counts as a measure of all users' experience.

## Before you report

1. Retry the download once.
2. Check for an app update (`README.md` / Releases) — an updated yt-dlp often restores a broken site.
3. Check `docs/COMPATIBILITY.md` — the site may be listed as untested, or as known to have stopped working.
4. Check existing issues for the same site or error.
