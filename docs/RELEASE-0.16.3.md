# ytTrayDL 0.16.3

This Windows 10/11 x64 patch adds one control to the main window.

- A Download Now button now sits under the link box.
- The button takes the links in the box, uses the current defaults, and starts the downloads at once.
- It runs the same admission path as Queue. The 100-link limit, duplicate checks, and invalid-line handling do not change.
- The button stays off when the box holds no valid link.
- Queue, Review Options, and Ctrl+Enter keep their current behavior.

The release holds `ytTrayDL-v0.16.3-x64-Setup.exe`, `ytTrayDLPortable_0.16.3.paf.exe`, the real-media evidence file, and `SHA256SUMS.txt`.

The new button is covered by headless widget tests. Its Windows look is not yet tried by hand on Windows.
