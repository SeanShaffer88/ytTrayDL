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
- [ ] Uninstall and reinstall: verify application-owned files and registration
  are removed as intended while settings, tools and user files are preserved.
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

### Current hosted gate limitation

The retained `previous-stable` job failed in hosted
[47611136270](https://github.com/SeanShaffer88/ytTrayDL/actions/runs/47611136270)
for commit `b5d9137`, before it installed a baseline. It selected v0.15.1 but
expected an Inno-named installer; the published v0.15.1 Setup was built with
CrimsonInstall v0.6.0. The job also builds an Inno candidate and assumes Inno
command-line options, registration, shortcuts and uninstall semantics. Changing
only the asset name would not test a valid upgrade. The gate remains enabled;
reconciling it with the current release installer and qualifying that upgrade
are still open work. The other hosted installer jobs in that run exercised Inno,
not the release installer.

The GitHub release API and published checksum are from the same repository and
do not provide independent authentication of the old installer.
