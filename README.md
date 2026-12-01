# ytTrayDL

Download videos and audio on Windows without typing commands. Paste links into
one box, choose your download defaults, and keep working while ytTrayDL handles
the queue. You can also ask it to watch for links you copy.

**Free and open source. For Windows 10 and 11, 64-bit.**

[Download the latest release](https://github.com/SeanShaffer88/ytTrayDL/releases/latest)
· [Read the user guide](https://github.com/SeanShaffer88/ytTrayDL/blob/main/docs/USER-GUIDE.md)
· [Report a problem](https://github.com/SeanShaffer88/ytTrayDL/issues)
· [What ytTrayDL does and does not cover](https://github.com/SeanShaffer88/ytTrayDL/blob/main/docs/PARITY.md)

## Get Started

Choose one download from the release page:

- **Installer:** `ytTrayDL-Setup-v0.15.0-windows-x64.exe`. Run it for a normal
  Windows installation with Start-menu shortcuts and an uninstaller. You do not
  need administrator access.
- **Portable:** `ytTrayDL-v0.15.0-windows-x64.zip`. Extract the whole ZIP to a
  writable folder and run `yttraydl.exe`. Keep its included files together.

During installation, leave **Download Tools** enabled to reuse available tools
and download any missing ones. ytTrayDL uses **yt-dlp** to fetch media and
**ffmpeg** to merge video and audio or convert files. The ffmpeg download includes
**ffprobe**, which reads media information. Setup does not update existing tools.
You can choose **Skip Downloads — Install Offline** and add tools later.

Open **Settings → Tools** to install missing tools or choose copies you already
have. Tool downloads need an internet connection; you can see progress and cancel
an operation in the app. Then choose your folder and quality in
**Settings → Downloads**.

## Paste Links and Queue Downloads

1. Paste one or more web links into the large box in the main window.
2. Check the link count and the displayed default quality.
3. Click **Queue N Links**, or press **Ctrl+Enter** while editing the box.

**Enter adds a new line. Pasting does not start a download.**
You can queue up to 100 unique links at once. ytTrayDL uses your download folder,
quality and other defaults, including quality rules you set for individual sites.
Choose **Review Options** instead if you want to choose options for each link.

Use **Paste** to append text from your clipboard. **Clear** empties the box;
**Undo Clear** restores that draft while the box is still empty. This backup stays
in memory and ends after a successful submission.

Invalid lines stay in the box so you can fix them. The summary tells you about
duplicates and links already in the queue. If a batch exceeds an input limit,
ytTrayDL rejects it without submitting part of it.

Open **Downloads** to see progress, pause or cancel jobs, retry failures, reorder
the queue, and return to links you saved for later.

## Download Links You Copy

Turn on clipboard monitoring in **Settings → General**. By default, ytTrayDL asks
before downloading a recognized media link. You can switch to automatic downloads
with your defaults, or set different behavior for particular sites.

The app uses yt-dlp's supported sites. A site's changes, sign-in requirements or
restrictions can prevent a download. Ordinary web links do not trigger the default
clipboard rules; you can change the detection scope in Settings.

Use the tray icon near the Windows clock to show the main window or open the
right-click menu. If you hide the icon, relaunch ytTrayDL or press **Ctrl+Alt+G**
to bring it back. Closing the main window follows the close action you choose in Settings.

## Make It Work Your Way

Settings has four tabs, with a section menu and Previous/Next page buttons.
You can reach its controls and long lists without scrolling.

- **General:** clipboard behavior, notifications, startup, tray icon and closing.
- **Downloads:** folder, video or audio quality, subtitles, filenames and limits.
- **Rules:** ignored or allowed sites, automatic downloads, quality by site,
  watched channels and links to ignore.
- **Tools:** yt-dlp and ffmpeg locations, updates, settings import/export and data.

## Work With Local Media

The main window also has shortcuts for:

- **Player:** queue local audio and video files. Playback needs **ffplay**, which
  you must install separately; the managed ffmpeg download does not include it.
  The player does not stream web links.
- **Lyrics & Tags:** inspect and edit song details, lyrics and cover art, then
  export a new copy. Optional online lyrics search needs an internet connection.
- **Video Encoder:** convert or trim local video and audio files. Hardware
  encoding needs a compatible GPU, driver and ffmpeg build; real-hardware testing
  remains incomplete. Check converted files before relying on them.

## Your Data and Privacy

You do not need an account with ytTrayDL, and the app has no telemetry.
Downloads contact media sites; thumbnails, tool downloads and update checks also
use the network. Clicking **Search** in Lyrics & Tags sends the entered song title
and artist to LRCLIB to look for lyrics.

A normal installation stores settings, history and managed tools in
`%APPDATA%\ytTrayDL`. Uninstalling keeps this data and your downloaded media.
The portable ZIP stores app data in `ytTrayDL-data` beside the executable through
its included `portable.txt` marker. Keep that folder if you move or back up the app.

## Help and Development

The [user guide](https://github.com/SeanShaffer88/ytTrayDL/blob/main/docs/USER-GUIDE.md)
includes troubleshooting, detailed media-tool limits, command-line examples and
build instructions. A separate `yttraydl-cli.exe` supports scripts and local AI
tools without starting the tray app.

For a problem report, include your app version, what you tried and the error text.
Remove private URLs, file paths and credentials before sharing logs.
Developers can start with the
[contribution guide](https://github.com/SeanShaffer88/ytTrayDL/blob/main/CONTRIBUTING.md)
and [CI checks](https://github.com/SeanShaffer88/ytTrayDL/actions/workflows/ci.yml).
Report security issues through the
[security policy](https://github.com/SeanShaffer88/ytTrayDL/blob/main/SECURITY.md).

## License

ytTrayDL uses the [MIT license](https://github.com/SeanShaffer88/ytTrayDL/blob/main/LICENSE).
yt-dlp, ffmpeg and other components have their own licenses. Downloads include
third-party notices; managed media-tool downloads retain their license details.
