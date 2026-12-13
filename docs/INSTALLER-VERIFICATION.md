# Installer verification checklist

Run on a disposable Windows 10 and Windows 11 machine or VM using the exact
candidate installer. Capture the installer version and SHA-256, OS build, logs,
exit codes, test steps and results. These interactive checks are **unverified**;
existing hosted CI scenarios do not establish physical desktop behaviour.
Use only disposable paths and synthetic files. Current release Setup uses
CrimsonInstall and does not download media tools; the older
[Inno tool notes](INSTALLER-TOOLS.md) apply only to the superseded installer.

- [ ] Clean per-user install: verify launch, shortcuts and tool discovery.
- [ ] Upgrade from the previous stable release: verify launch, settings and
  user data survive; check the candidate and baseline versions.
- [ ] Uninstall and reinstall: verify application files and registration are
  removed as intended and that settings, tools and user files **outside** the
  installation directory are preserved. In a disposable test directory only,
  use a synthetic unrelated file to record whether in-directory content is also
  removed; see the source-reviewed warning below. Never use real user files.
- [ ] Install without network access; confirm current release Setup does not
  provision media tools, then open the app and verify its missing-tool guidance.
- [ ] Run `yttraydl.exe --provision-tools all --report C:\ExistingFolder\new-report.json`
  with a new absolute report path after explicitly opting in to network access;
  verify exit status, report and managed-tool resolution. Do not reuse a stale report.
- [ ] In the app, exercise a tool download failure, retry and cancellation;
  document outcomes and confirm existing managed tools are preserved.

Retain sanitized evidence with the exact release candidate; do not publish user
paths, tokens, private media or credentials. Hosted installer CI and its artifacts
provide separate automated evidence. The candidate release workflow attaches a sanitized real-media evidence summary.
Hosted preflight [45547968517](https://github.com/SeanShaffer88/ytTrayDL/actions/runs/45547968517)
passed for commit `e588cb5`; actual tagged publication and draft repair remain
unverified.

## Uninstall data safety

**Source-reviewed risk; released-binary and interactive behavior unverified.**
Releases up to v0.15.4 pinned CrimsonInstall v0.7.1; the pin is now v0.15.0
(`tools/Get-CrimsonInstallStub.ps1`). Both the
[v0.7.1 uninstaller source](https://github.com/SeanShaffer88/CrimsonInstall/blob/37181d9665a143a54c0f52ee88a169f9e7296f57/src/install.rs#L535-L549)
and the
[v0.15.0 uninstaller source](https://github.com/SeanShaffer88/CrimsonInstall/blob/df4f87e35c3c84a8da46413e2da9e5e63caf77ff/src/install.rs#L870-L883)
iterate over the chosen installation directory and remove its contents,
including subdirectories, without limiting removal to installer-owned files.
Personal files or downloads placed there may therefore be deleted on uninstall.
Keep them outside that directory, and move or back them up before uninstalling.

App-owned files in the install folder are only the program files Setup put
there: `yttraydl.exe`, `yttraydl-cli.exe`, `LICENSE`, `README.md` and
`THIRD-PARTY-NOTICES.txt`. Every other file in that folder is user data at
risk on uninstall, because the current uninstaller does not separate the two
groups. Mitigations in the app: the default download folder sits outside the
install folder (under your Videos or Downloads folder), app data sits in
`%APPDATA%\ytTrayDL`, and since 0.16.1 Settings warns when the chosen
download folder is inside the install folder. A fix inside the uninstaller
itself belongs to CrimsonInstall and is not claimed here.
The normal app-data directory is separate, but do not choose it as the installation
directory. This source review does not substitute for testing the released binary.

## Historical hosted Inno automation

The hosted runs below used the superseded Inno package, not the current release
installer. They remain regression evidence for that specific code only.

The historical CI candidate adds disposable-hosted scenarios for the newest published
stable version strictly older than the candidate (selected from the first 100
releases and checked against its published checksum), uninstall followed by
reinstall, and installed-app `--provision-tools all` with a fresh report. The
report scenario also checks that an existing report is refused without changing
its bytes or the managed-tool manifest, and compares report paths and hashes to
the actual activated tools. Hosted CI [45547947249](https://github.com/SeanShaffer88/ytTrayDL/actions/runs/45547947249)
passed these scenarios for commit `e588cb5`. These silent tests cannot establish
interactive wizard or physical desktop behaviour, or qualify the current release
installer. Historical baseline jobs remain separate regression tests.

### Previous-stable upgrade with the release installer

The Inno matrix's `previous-stable` scenario failed in hosted
[47611136270](https://github.com/SeanShaffer88/ytTrayDL/actions/runs/47611136270)
because published releases since v0.15.1 are CrimsonInstall packages, while the
job built an Inno candidate and used Inno options, registration and uninstall
semantics. It is replaced by the `windows-installer-previous-stable` job
(`tools/Invoke-CrimsonUpgradeLifecycle.ps1`), which on a disposable hosted runner:

- installs the newest published stable Setup older than the candidate, after
  checking its published checksum (`--install --silent --scope user`);
- packs the candidate with `packaging/build-setup.ps1` and the same pinned,
  checksum-verified CrimsonInstall stub as `release.yml`;
- upgrades in place and checks the registered version, the installed
  executables and dependency notices against the candidate, that portable mode
  is off, that settings, history and the other app-data files are unchanged
  (through the actual library loaders), and that `--verify` passes;
- uninstalls with the registered `QuietUninstallString` and checks that the
  program files, registration and Start menu shortcuts are gone while app data
  and a user file outside the install folder are kept.

A synthetic user file inside the install folder is **recorded, not asserted**,
after upgrade and after uninstall (see [Uninstall data safety](#uninstall-data-safety));
the job's `installer-previous-stable-evidence` artifact holds the result. The
silent run does not exercise the setup window. The other hosted installer jobs
still build and test the superseded Inno package.

The GitHub release API and published checksum are from the same repository and
do not provide independent authentication of the old installer.
