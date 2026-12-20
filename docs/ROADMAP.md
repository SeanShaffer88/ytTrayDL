# Roadmap and prioritization

This is a lightweight roadmap. It orders work by impact and risk, not by who asked loudest, and it is not a promise of dates. **There is no guaranteed response time** — see `docs/SUPPORT.md`.

## Priority order

Work is taken in this order:

1. **Data loss and security first.** Anything that deletes, corrupts, or exposes a user's files or data, or that creates a security risk, comes before everything else.
2. **Widespread breakages.** A site or core workflow that many people use stops working — for example, YouTube downloads failing after a site change, or a broken yt-dlp update.
3. **Confusing workflows.** Steps users repeatedly misunderstand or report as hard to find — for example, choosing a save location, format, or quality, or understanding a failure message.
4. **Smaller enhancements.** Nice-to-have features, extra formats, cosmetic improvements, and minor conveniences.

Within a level, a fix that is small and safe can be done first; a large change that touches downloads or file handling waits until it is understood and tested.

## What this means in practice

- A report of lost or damaged files is investigated before a feature request, even if the feature request is older or has more comments.
- A broken widely used site is fixed before a rarely used site, and before a new feature.
- A confusing setting is clarified (better label, visible destination, clearer default) before adding a new setting.
- Enhancements are added only after the higher-priority work above is stable.

## Current focus (2026-12-19, v0.18.0)

- Clear, classified failure messages (unsupported link, temporary site change, network trouble, local file-permission problem), each with a safe next step.
- Visible settings: save location, format and quality defaults, remembering choices, and showing the selected destination before a download starts.
- Compatibility list with a last-checked date, and wording that does not promise permanent support for any site.
- Support and feedback that is honest about response time and about what reports can and cannot show.

## How reports feed this roadmap

Reports are tracked by category (compatibility, usability, bugs, feature requests) and severity (Critical, High, Medium, Low) — see `docs/SUPPORT.md`. Frequency is reviewed when a release is planned. Reports are not a representative survey: people who hit a problem report far more often than people for whom the app works.

## Changelog

Each release is recorded in `CHANGELOG.md` using the header `## [x.x.x] - YYYY-MM-DD`, with the sections Added, Changed, Deprecated, Removed, Fixed, and Security in that order. The roadmap above is the order work is chosen; the changelog is the record of what was actually done.
