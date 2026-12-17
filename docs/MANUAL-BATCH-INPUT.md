# Manual Batch Input

The main editor accepts explicit user intent, independently of clipboard
monitoring. Pasting never queues or probes links. Enter inserts a newline;
Ctrl+Enter and Queue downloads submit the complete current batch. Review options
uses the existing per-link popup route instead of immediately queueing downloads.
A Download now button sits under the editor. It submits the same batch through
the same admission path and starts the downloads at once.

`url_detect::parse_batch_input` is the canonical pure parser. It returns ordered
first-spelling URLs, invalid nonempty lines for correction, and duplicate/invalid
counts. Normalization is used only for identity; video IDs, paths and query values
retain their case. Its limits are 64 KiB of input, 8 KiB per URL, and 100 unique
URLs. Exceeding a limit returns an error for the entire batch.

```rust
let batch = yttraydl::url_detect::parse_batch_input(
    "https://example.invalid/first\nhttps://example.invalid/second"
)?;
assert_eq!(batch.urls.len(), 2);
# Ok::<(), yttraydl::url_detect::BatchInputError>(())
```

`DownloadManager::enqueue_manual_batch` accepts these validated URLs and Settings,
resolves each domain quality pin or global preset, and preserves the archive,
playlist, output-folder and concurrency behavior of the existing manager. It
only admits jobs; the application pumps once afterward. A canonical URL/preset
already running, queued or paused is reported as Already Queued. Completed jobs
remain governed by the normal download archive settings.

Missing yt-dlp, an empty valid result, or a parser-limit error leaves the editor
unchanged. Successful submission replaces it with invalid lines only and shows a
summary. No URL is shell text: existing downloads still use argv and `--`.

Paste appends with a newline boundary. Oversized clipboard/keyboard input keeps
the preceding draft. Clear keeps one backup in memory; Undo Clear is enabled only
for an empty editor, never overwrites new text, and expires on successful
submission. No draft or backup is added to persisted settings or logs.

The editor scrolls within the link area. In a taller window, the queue scrolls
separately so the editor stays visible. At short window heights, scroll the
main content to reach the queue. The title, Settings gear and quit controls stay
outside that scroll area. Settings continues to use pages, not a scrolling form.

Verification uses pure parser/admission tests and the actual egui renderer:
600×450 and 480×420 logical sizes, pixels-per-point 1–2, long multiline inputs,
explicit keyboard/paste intent, current-default labels, bounded insertion,
clear/undo state and existing Settings tests. Native UI and exact-head hosted CI
are separate gates; headless tests do not qualify physical monitor transitions,
spoken accessibility output or installer lifecycle behavior.
