ytTrayDL Portable — package source notes
=========================================

This folder holds the PortableApps.com Format package tree for
ytTrayDL. The release workflow stages the built app into
App\ytTrayDL, generates the launcher from
App\AppInfo\Launcher\ytTrayDLPortable.ini, and builds the .paf.exe
with the shared DevTools build (packaging/build-paf.ps1 fetches the
shared tools at the commit pinned in packaging/portableapps.json).

The launcher sets YTTRAYDL_DATA_DIR to the package Data folder.
The app stores all data there. Data stays in place on upgrade.

PortableApps.comInstaller.bmp in this folder is the custom installer
sidebar banner (164x314). It is not committed. The build draws it,
and the app icons, from assets/icon.png at build time. The shared
build brands the installer copy with the banner and with
App\AppInfo\appicon.ico, which is the app icon.

The launcher is a build output. Do not commit a compiled
ytTrayDLPortable.exe here or in the package root.
