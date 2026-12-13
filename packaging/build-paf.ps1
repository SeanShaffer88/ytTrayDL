# ytTrayDL — build the PortableApps.com package (.paf.exe).
#
# This is a thin per-project wrapper. It holds no PAF build logic of
# its own: it fetches the shared DevTools build
# (portableapps/tools/build-paf.ps1 + check-package.py +
# tools-manifest.json) at the commit pinned in
# packaging/portableapps.json, verifies every fetched file against
# its recorded size and SHA-256, downloads the pinned
# PortableApps.com Installer and Launcher packages (also hash-pinned),
# stages this repo's package tree (packaging/paf/ytTrayDLPortable)
# with the payload, and invokes the shared build. The shared build
# runs the release-mode preflight, generates the launcher, brands a
# copy of the installer in the builder slot, runs the wizard with a
# time cap, normalizes the output name, and runs the read-back check.
#
# The package tree in git holds text files only. The wrapper makes
# the binary pieces at build time from committed sources:
# appicon.ico is a copy of assets/icon.ico, the appicon PNG frames
# are resized from assets/icon.png, and the installer banner is
# drawn from assets/icon.png. No binary can drift from the app icon.
#
# Usage:
#   pwsh -File packaging/build-paf.ps1 -PayloadDir portable `
#       -Version 0.16.2 [-OutputDir release]
#
# -Version stamps the staged appinfo.ini (DisplayVersion = the
# version, PackageVersion = the version padded to 4 parts), so the
# shipped version cannot drift from the release version.
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)] [string] $PayloadDir,
    [Parameter(Mandatory = $true)] [string] $Version,
    [string] $OutputDir = "release"
)

$ErrorActionPreference = "Stop"
$repo = Split-Path -Parent $PSScriptRoot

if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Expected a stable X.Y.Z version; got $Version" }
$parts = @($Version.Split('.'))
while ($parts.Count -lt 4) { $parts += "0" }
$PackageVersion = ($parts[0..3] -join '.')

$payloadPath = Join-Path $repo $PayloadDir
if (-not (Test-Path (Join-Path $payloadPath "yttraydl.exe"))) {
    throw "Payload '$payloadPath' has no yttraydl.exe at its root - build the app first."
}

$pins = Get-Content -Raw (Join-Path $repo "packaging/portableapps.json") | ConvertFrom-Json
$toolsCache = Join-Path $repo "packaging/.tools"
New-Item -ItemType Directory -Force $toolsCache | Out-Null

function Get-PinnedFile([string] $Url, [string] $Dest, [long] $Size, [string] $Sha256, [string] $Label) {
    if (Test-Path $Dest) {
        $ok = ((Get-Item $Dest).Length -eq $Size) -and
              ((Get-FileHash $Dest -Algorithm SHA256).Hash.ToLower() -eq $Sha256)
        if ($ok) { Write-Host "Pin OK (cached): $Label"; return }
        Remove-Item -LiteralPath $Dest -Force
    }
    Write-Host "Downloading $Label ..."
    $curl = Get-Command curl.exe -ErrorAction SilentlyContinue
    if ($curl) {
        & curl.exe -L --fail --retry 3 -o $Dest $Url
        if ($LASTEXITCODE -ne 0) { throw "Download failed for $Label ($Url)" }
    } else {
        Invoke-WebRequest -Uri $Url -OutFile $Dest
    }
    if ((Get-Item $Dest).Length -ne $Size) { throw "Size mismatch for ${Label}: got $((Get-Item $Dest).Length), pin says $Size" }
    $hash = (Get-FileHash $Dest -Algorithm SHA256).Hash.ToLower()
    if ($hash -ne $Sha256) { throw "SHA-256 mismatch for ${Label}: got $hash, pin says $Sha256" }
    Write-Host "Pin OK: $Label"
}

# --- Shared DevTools PAF tools, fetched at the pinned commit -------
$sharedDir = Join-Path $toolsCache "paf-tools"
New-Item -ItemType Directory -Force $sharedDir | Out-Null
$commit = $pins.devtools_paf_tools.commit
foreach ($name in @("build-paf.ps1", "check-package.py", "tools-manifest.json")) {
    $pin = $pins.devtools_paf_tools.files.$name
    Get-PinnedFile "https://raw.githubusercontent.com/SeanShaffer88/DevTools/$commit/portableapps/tools/$name" `
        (Join-Path $sharedDir $name) $pin.size $pin.sha256 "DevTools portableapps/tools/$name"
}

# --- Pinned PortableApps.com packages ------------------------------
$installerPkg = Join-Path $toolsCache $pins.portableapps_installer.asset
Get-PinnedFile $pins.portableapps_installer.url $installerPkg `
    $pins.portableapps_installer.size $pins.portableapps_installer.sha256 "PortableApps.com Installer $($pins.portableapps_installer.version)"
$launcherPkg = Join-Path $toolsCache $pins.portableapps_launcher.asset
Get-PinnedFile $pins.portableapps_launcher.url $launcherPkg `
    $pins.portableapps_launcher.size $pins.portableapps_launcher.sha256 "PortableApps.com Launcher $($pins.portableapps_launcher.version)"

# --- Extract the packages with 7-Zip -------------------------------
$sevenZip = (Get-Command "7z.exe" -ErrorAction SilentlyContinue).Source
if (-not $sevenZip -and (Test-Path "C:\Program Files\7-Zip\7z.exe")) { $sevenZip = "C:\Program Files\7-Zip\7z.exe" }
if (-not $sevenZip) { throw "7-Zip (7z.exe) not found - needed to extract the PortableApps.com packages." }

function Expand-Package([string] $Pkg, [string] $Dir, [string] $ExeName) {
    if (Test-Path $Dir) { Remove-Item -Recurse -Force $Dir }
    New-Item -ItemType Directory -Force $Dir | Out-Null
    & $sevenZip x -y "-o$Dir" $Pkg | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "7-Zip could not extract $Pkg (exit $LASTEXITCODE)" }
    $exe = Get-ChildItem -LiteralPath $Dir -Recurse -Filter $ExeName | Select-Object -First 1
    if (-not $exe) { throw "$ExeName not found inside $Pkg" }
    return $exe.Directory.FullName
}

$installerDir = Expand-Package $installerPkg (Join-Path $toolsCache "installer") "PortableApps.comInstaller.exe"
$launcherDir  = Expand-Package $launcherPkg  (Join-Path $toolsCache "launcher")  "PortableApps.comLauncherGenerator.exe"

# --- Make the binary package pieces from the app icon --------------
function New-PackageImages([string] $AppInfoDir, [string] $BannerInTree, [string] $BannerCopy) {
    Add-Type -AssemblyName System.Drawing
    $iconPng = Join-Path $repo "assets/icon.png"
    $source = [System.Drawing.Image]::FromFile($iconPng)
    try {
        foreach ($size in @(16, 32, 48, 128)) {
            $frame = New-Object System.Drawing.Bitmap($size, $size)
            try {
                $g = [System.Drawing.Graphics]::FromImage($frame)
                try {
                    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                    $g.DrawImage($source, 0, 0, $size, $size)
                } finally { $g.Dispose() }
                $frame.Save((Join-Path $AppInfoDir "appicon_$size.png"), [System.Drawing.Imaging.ImageFormat]::Png)
            } finally { $frame.Dispose() }
        }
        # Installer sidebar banner, 164x314: dark ground, the app
        # icon, the name, and a soft red rule. Drawn here so the
        # banner always matches the shipped icon.
        $banner = New-Object System.Drawing.Bitmap(164, 314, [System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
        try {
            $g = [System.Drawing.Graphics]::FromImage($banner)
            try {
                $g.Clear([System.Drawing.Color]::FromArgb(24, 18, 17))
                $accent = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(176, 44, 38))
                try { $g.FillRectangle($accent, 0, 0, 164, 6) } finally { $accent.Dispose() }
                $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
                $g.DrawImage($source, 52, 36, 60, 60)
                $nameFont = New-Object System.Drawing.Font("Arial", 15, [System.Drawing.FontStyle]::Bold)
                $subFont = New-Object System.Drawing.Font("Arial", 9)
                $cream = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(245, 238, 228))
                $dim = New-Object System.Drawing.SolidBrush([System.Drawing.Color]::FromArgb(176, 166, 156))
                try {
                    $center = New-Object System.Drawing.StringFormat
                    try {
                        $center.Alignment = [System.Drawing.StringAlignment]::Center
                        $g.DrawString("ytTrayDL", $nameFont, $cream, (New-Object System.Drawing.RectangleF(0, 112, 164, 24)), $center)
                        $g.DrawString("Portable", $subFont, $dim, (New-Object System.Drawing.RectangleF(0, 140, 164, 18)), $center)
                    } finally { $center.Dispose() }
                } finally { $nameFont.Dispose(); $subFont.Dispose(); $cream.Dispose(); $dim.Dispose() }
            } finally { $g.Dispose() }
            $banner.Save($BannerInTree, [System.Drawing.Imaging.ImageFormat]::Bmp)
        } finally { $banner.Dispose() }
    } finally { $source.Dispose() }
    Copy-Item $BannerInTree $BannerCopy -Force
}

# --- Stage the package tree with the payload -----------------------
$stage = Join-Path ([System.IO.Path]::GetTempPath()) ("yttraydl-paf-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force $stage | Out-Null
try {
    $tree = Join-Path $stage "ytTrayDLPortable"
    Copy-Item -Recurse (Join-Path $repo "packaging/paf/ytTrayDLPortable") $tree
    Get-ChildItem -LiteralPath $tree -Recurse -Filter ".gitkeep" | Remove-Item -Force
    $appDir = Join-Path $tree "App\ytTrayDL"
    New-Item -ItemType Directory -Force $appDir | Out-Null
    Copy-Item (Join-Path $payloadPath "*") $appDir -Recurse -Force
    # The PortableApps package does not use the portable.txt marker:
    # the launcher sets the data dir. A marker in the tree would put
    # data inside App, which an upgrade replaces.
    Remove-Item -LiteralPath (Join-Path $appDir "portable.txt") -Force -ErrorAction SilentlyContinue

    $appInfoDir = Join-Path $tree "App\AppInfo"
    Copy-Item (Join-Path $repo "assets/icon.ico") (Join-Path $appInfoDir "appicon.ico") -Force

    # Keep a banner copy OUTSIDE the package tree and pass it to the
    # shared build with -Banner. The installer wizard deletes
    # tree-side bitmaps before it compiles (DevTools portableapps
    # docs/21 trap 1, docs/24 class 1), so the shared build's in-tree
    # default banner path no longer exists when its read-back check
    # hashes the source banner, and the check fails on a good build.
    # The out-of-tree copy survives the build, so the read-back can
    # compare the compiled banner against it. The in-tree copy stays:
    # the preflight expects the tree to carry it.
    $bannerInTree = Join-Path $tree "Other\Source\PortableApps.comInstaller.bmp"
    $bannerCopy = Join-Path $stage "PortableApps.comInstaller.bmp"
    New-PackageImages $appInfoDir $bannerInTree $bannerCopy
    if (-not (Test-Path $bannerInTree)) { throw "Custom banner was not drawn: $bannerInTree" }

    # Stamp the staged appinfo.ini with the release version.
    $appinfo = Join-Path $appInfoDir "appinfo.ini"
    $text = Get-Content -Raw $appinfo
    $text = $text -replace '(?m)^PackageVersion=.*$', "PackageVersion=$PackageVersion"
    $text = $text -replace '(?m)^DisplayVersion=.*$', "DisplayVersion=$Version"
    Set-Content -LiteralPath $appinfo -Value $text -Encoding ascii -NoNewline

    # --- Run the shared build --------------------------------------
    $python = (Get-Command python -ErrorAction SilentlyContinue).Source
    if (-not $python) { $python = (Get-Command py -ErrorAction SilentlyContinue).Source }
    if (-not $python) { throw "Python not found - the shared preflight needs it." }

    & (Join-Path $sharedDir "build-paf.ps1") -PackageDir $tree -InstallerDir $installerDir `
        -LauncherGeneratorDir $launcherDir -SevenZip $sevenZip -Python $python `
        -Banner $bannerCopy
    if ($LASTEXITCODE -ne 0) { throw "The shared PAF build failed (exit $LASTEXITCODE)" }

    $built = Join-Path $stage "ytTrayDLPortable_$Version.paf.exe"
    if (-not (Test-Path $built)) { throw "Built package not found: $built" }
    $outDirPath = Join-Path $repo $OutputDir
    New-Item -ItemType Directory -Force $outDirPath | Out-Null
    Copy-Item $built (Join-Path $outDirPath "ytTrayDLPortable_$Version.paf.exe") -Force
    Write-Host "Packed ytTrayDLPortable_$Version.paf.exe (PackageVersion $PackageVersion)"
}
finally {
    Remove-Item -Recurse -Force $stage -ErrorAction SilentlyContinue
}
