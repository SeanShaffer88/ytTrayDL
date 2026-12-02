[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$PayloadDir,
    [string]$Version,
    [Parameter(Mandatory)][string]$StubPath,
    [string]$PackTool,
    [string]$OutputDir
)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path $PSScriptRoot -Parent
$manifest = Join-Path $PSScriptRoot 'installer.toml'
if (-not (Test-Path -LiteralPath $manifest)) { throw "Packaging manifest is missing: $manifest" }
if (-not (Test-Path -LiteralPath $PayloadDir)) { throw "Payload directory is missing: $PayloadDir" }
if (-not (Test-Path -LiteralPath $StubPath)) { throw "CrimsonInstall stub is missing: $StubPath" }
if (-not $Version) {
    $Version = (Select-String -Path (Join-Path $repoRoot 'Cargo.toml') -Pattern '^version = "([^"]+)"$').Matches.Groups[1].Value
}
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Invalid application version: $Version" }
if (-not $PackTool) { $PackTool = $StubPath }
if (-not $OutputDir) { $OutputDir = Join-Path $repoRoot 'dist' }
$null = New-Item -ItemType Directory -Path $OutputDir -Force
$OutputDir = (Resolve-Path -LiteralPath $OutputDir).Path
$outFile = Join-Path $OutputDir "ytTrayDL-v$Version-x64-Setup.exe"

# Stage the payload. portable.txt is the portable build's mode marker
# (src/settings.rs): an installed copy must not carry it, or the app
# would keep its data next to the exe instead of in %APPDATA%\ytTrayDL.
$stage = Join-Path ([IO.Path]::GetTempPath()) "yttraydl-pack-$([guid]::NewGuid().ToString('N'))"
try {
    $null = New-Item -ItemType Directory -Path $stage
    Copy-Item -Path (Join-Path $PayloadDir '*') -Destination $stage -Recurse
    $marker = Join-Path $stage 'portable.txt'
    if (Test-Path -LiteralPath $marker) { Remove-Item -LiteralPath $marker }
    if (-not (Test-Path -LiteralPath (Join-Path $stage 'yttraydl.exe'))) { throw 'Payload does not contain yttraydl.exe' }

    $packJson = & $PackTool pack --manifest $manifest --payload $stage --stub $StubPath --out $outFile --version $Version --json
    if ($LASTEXITCODE -ne 0) { throw "CrimsonInstall pack failed: $LASTEXITCODE" }
    $pack = $packJson | ConvertFrom-Json
    if (-not $pack.ok -or -not $pack.stamped.version -or -not $pack.stamped.icon) { throw 'Pack did not stamp the project identity' }

    $inspectJson = & $PackTool inspect $outFile --json
    if ($LASTEXITCODE -ne 0) { throw "CrimsonInstall inspect failed: $LASTEXITCODE" }
    $inspect = $inspectJson | ConvertFrom-Json
    if (-not $inspect.bundle -or -not $inspect.crc_ok) { throw 'Packed installer failed bundle verification' }
    if ($inspect.program_name -ne 'ytTrayDL' -or $inspect.version -ne $Version -or $inspect.exe_name -ne 'yttraydl.exe') {
        throw "Packed installer identity mismatch: $($inspect.program_name) $($inspect.version) $($inspect.exe_name)"
    }
    $info = $inspect.version_info
    if ($info.ProductName -ne 'ytTrayDL' -or $info.FileVersion -ne $Version -or $info.CompanyName -ne 'Sean Shaffer') {
        throw "Stamped version info mismatch: $($info.ProductName) $($info.FileVersion) $($info.CompanyName)"
    }
    if (-not $inspect.icon.sizes -or $inspect.icon.sizes.Count -eq 0) { throw 'Packed installer carries no icon' }
    $payloadNames = @($inspect.payload | ForEach-Object { $_.path } | Sort-Object)
    $stagedNames = @(Get-ChildItem -LiteralPath $stage -File -Recurse | ForEach-Object { $_.FullName.Substring($stage.Length + 1).Replace('\', '/') } | Sort-Object)
    if (Compare-Object $payloadNames $stagedNames) { throw "Packed payload does not match the staged payload: $payloadNames vs $stagedNames" }
    Write-Output "Packed $outFile ($($pack.size) bytes, sha256 $($pack.sha256))"
} finally {
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
}
