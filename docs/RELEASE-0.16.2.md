# ytTrayDL 0.16.2

This Windows 10/11 x64 patch fixes the release shape. It does not change the app look or features.

- The portable ZIP is gone. The portable download is now a real PortableApps.com package: `ytTrayDLPortable_0.16.2.paf.exe`.
- The package uses the PortableApps.com Launcher. The launcher points the app at the package `Data` folder, so settings, history and managed tools live in `Data`.
- An upgrade replaces the app files and keeps `Data`.
- The installer icon and the launcher icon match the app icon. The installer carries a custom left-side banner.
- The build uses the shared DevTools PAF tools at a pinned commit. It checks the package tree before the build and reads the built package back after it.

The release holds `ytTrayDL-v0.16.2-x64-Setup.exe`, `ytTrayDLPortable_0.16.2.paf.exe`, the real-media evidence file, and `SHA256SUMS.txt`.

The portable package run is verified by the automated build checks. It is not yet tried by hand on Windows.
