<p align="center"><img src="assets/icon.png" width="96" alt="ytTrayDL icon"></p>

<h1 align="center">ytTrayDL</h1>
<p align="center"><strong>Queue authorized media downloads and organize local files.</strong></p>
<p align="center">Windows tray media tool with download choices, queue controls and local conversion tools.</p>

<div align="center">

[English](README.md) · [Español](docs/i18n/README.es.md) · [Français](docs/i18n/README.fr.md) · [Deutsch](docs/i18n/README.de.md) · [Italiano](docs/i18n/README.it.md) · [Português (Brasil)](docs/i18n/README.pt-BR.md) · [Polski](docs/i18n/README.pl.md) · [日本語](docs/i18n/README.ja.md) · [简体中文](docs/i18n/README.zh-Hans.md)

[![Release](https://img.shields.io/github/v/release/SeanShaffer88/ytTrayDL?label=release)](https://github.com/SeanShaffer88/ytTrayDL/releases/latest) · [![Build checks](https://github.com/SeanShaffer88/ytTrayDL/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/SeanShaffer88/ytTrayDL/actions/workflows/ci.yml) · [![Platform](https://img.shields.io/badge/platform-Windows%20x64-blue)](docs/USER-GUIDE.md) · [![License](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

[Setup EXE](https://github.com/SeanShaffer88/ytTrayDL/releases/download/v0.18.0/ytTrayDL-v0.18.0-x64-Setup.exe) · [PortableApps](https://github.com/SeanShaffer88/ytTrayDL/releases/download/v0.18.0/ytTrayDLPortable_0.18.0.paf.exe) · [SHA-256](https://github.com/SeanShaffer88/ytTrayDL/releases/download/v0.18.0/SHA256SUMS.txt) · [Test evidence](https://github.com/SeanShaffer88/ytTrayDL/releases/download/v0.18.0/ytTrayDL-v0.18.0-real-media-evidence.json) · [Release notes](https://github.com/SeanShaffer88/ytTrayDL/releases/tag/v0.18.0)

</div>

Current stable **0.18.0**. Tested websites and formats are listed in [compatibility](docs/COMPATIBILITY.md); source-site changes may break downloads until the media tools are updated. Download only media you have permission to save. Internet access is required for remote downloads; local media tools are separate. Keep downloaded files outside the installation folder.

The linked localized quick guides are machine-assisted and await native-language review. The English documentation remains the detailed reference; translated documentation does not promise a localized application interface.

Download videos and audio on Windows without typing commands. Paste links into
one box, choose your download defaults, and keep working while ytTrayDL handles
the queue. You can also ask it to watch for links you copy.

**On this page:** [Start here](#start-here) · [Screenshots](#app-preview) · [Guide](#help-and-reference)

## Start here

**Free and open source. For Windows 10 and 11, 64-bit.**

ytTrayDL is free. No ads, no optional donations, no account, no usage caps, no bundled offers, and no telemetry.
[Compatibility: tested sites and formats, last checked 2026-12-19](docs/COMPATIBILITY.md)

[Download the latest release](https://github.com/SeanShaffer88/ytTrayDL/releases/latest)
· [Read the user guide](https://github.com/SeanShaffer88/ytTrayDL/blob/main/docs/USER-GUIDE.md)
· [Report a problem](https://github.com/SeanShaffer88/ytTrayDL/issues)
· [What ytTrayDL does and does not cover](https://github.com/SeanShaffer88/ytTrayDL/blob/main/docs/PARITY.md)

## App preview

![ytTrayDL 0.17.0 Downloads panel with link entry, download defaults, and queue](docs/screenshots/v0.17.0-downloads.png)

Historical native capture: ytTrayDL 0.17.0 on Windows with a fresh portable profile; not a new 0.18.0 capture.

<details>
<summary>See Everyday and Advanced Settings</summary>

**Everyday Settings**

![Everyday General settings for clipboard monitoring, startup, and notifications](docs/screenshots/v0.17.0-settings-everyday.png)

**Advanced Settings**

![Advanced General settings with supported links, tray icon, and docking options](docs/screenshots/v0.17.0-settings-advanced.png)

</details>

## Help and reference

<details>
<summary>Usage and troubleshooting</summary>

## Screenshots

See the [current app screenshots](https://github.com/SeanShaffer88/ytTrayDL#app-preview) online. The portable package does not include the images.

## Get Started

Choose one download from the release page:

- **Installer:** `ytTrayDL-vX.Y.Z-x64-Setup.exe`. Run it for a normal
  Windows installation with a Start-menu shortcut and an uninstaller. You do not
  need administrator access. The installer is built with CrimsonInstall,
  Sean Shaffer's own setup packager.
- **Portable:** `ytTrayDLPortable_X.Y.Z.paf.exe`. Run it and choose a
  folder. It installs the PortableApps.com package and makes
  `ytTrayDLPortable.exe` there. Run that file to start the app.

ytTrayDL uses **yt-dlp** to fetch media and **ffmpeg** to merge video and audio
or convert files. The ffmpeg download includes **ffprobe**, which reads media
information.

The installer does not download these tools. When one is missing, select
**Set up tools** in the main window, then choose **Install** or select a copy
you already have. Start with yt-dlp; repeat for ffmpeg if needed. Tool downloads
require an internet connection, show progress in Downloads and can be cancelled.
You can also find these controls in **Settings → Tools**. Choose your folder and
quality in **Settings → Downloads**.

## Paste Links and Queue Downloads

1. Paste one or more web links into the large box in the main window.
2. Check the link count and the displayed default quality.
3. Click **Queue downloads**, or press **Ctrl+Enter** while editing the box. Or click **Download now** under the box to start the downloads at once with the same defaults.

**Enter adds a new line. Pasting does not start a download.**
You can queue up to 100 unique links at once. ytTrayDL uses your download folder,
quality and other defaults, including quality rules you set for individual sites.
Choose **Review options** instead if you want to choose options for each link.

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

Settings opens with everyday **General**, **Downloads** and **Tools** controls.
Select **Advanced** for site rules, filenames, limits, automation, data management
and the other power-user options; **Everyday** returns to the shorter view. Hidden
settings and rules still apply, and switching views does not reset them. Use
the category buttons and Previous/Next to reach controls
without scrolling.

## Work With Local Media

The optional **Local tools…** menu in the main window contains:

- **Player:** queue local audio and video files. Playback needs **ffplay**, which
  you must install separately; the managed ffmpeg download does not include it.
  The player does not stream web links, and its interactive Windows controls
  remain unverified.
- **Lyrics & Tags:** inspect and edit song details, lyrics and cover art, then
  export a new copy. Optional online lyrics search needs an internet connection.
- **Video Encoder:** convert or trim local video and audio files. Hardware
  encoding is experimental and unverified on real GPUs; it needs a compatible
  GPU, driver and ffmpeg build. Check converted files before relying on them.

## Your Data and Privacy

You do not need an account with ytTrayDL, and the app has no telemetry.
Downloads contact media sites; thumbnails, tool downloads and update checks also
use the network. Clicking **Search** in Lyrics & Tags sends the entered song title
and artist to LRCLIB to look for lyrics.

A normal installation stores settings, history and managed tools in
`%APPDATA%\ytTrayDL`, separate from the application folder. **Before uninstalling,
move or back up any personal files inside the installation folder.** The current
release uninstaller may remove everything in that folder, including downloaded
media and other files you placed there. Keep downloads outside it. See the
[installer verification notes](docs/INSTALLER-VERIFICATION.md#uninstall-data-safety).

The PortableApps.com package stores app data in the `Data` folder inside
the package folder. The launcher points the app at that folder. Keep the
whole package folder if you move or back up the app. An upgrade replaces
the app files and keeps `Data`.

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

</details>
