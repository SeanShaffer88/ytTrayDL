#requires -Version 7.0
# Download the pinned CrimsonInstall stub and verify it against the
# release's published SHA256SUMS.txt. Release packaging and the installer
# upgrade CI job both use this, so the pin lives in one place.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Destination,
    [string]$Version = '0.15.0'
)
$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Invalid CrimsonInstall version: $Version" }
$null = New-Item -ItemType Directory -Path $Destination -Force
$name = "CrimsonInstall-v$Version-x64-Setup.exe"
$base = "https://github.com/SeanShaffer88/CrimsonInstall/releases/download/v$Version"
$stub = Join-Path $Destination 'CrimsonInstall.exe'
$sums = Join-Path $Destination 'SHA256SUMS.txt'
Invoke-WebRequest "$base/$name" -OutFile $stub -TimeoutSec 120
Invoke-WebRequest "$base/SHA256SUMS.txt" -OutFile $sums -TimeoutSec 120
$line = @(Get-Content -LiteralPath $sums | Where-Object { $_ -match ('^[0-9a-fA-F]{64}\s+\*?' + [regex]::Escape($name) + '$') })
if ($line.Count -ne 1) { throw "CrimsonInstall checksum entry for $name is missing or ambiguous" }
$expected = $line[0].Substring(0, 64).ToLowerInvariant()
$actual = (Get-FileHash -LiteralPath $stub -Algorithm SHA256).Hash.ToLowerInvariant()
if ($actual -ne $expected) { throw "CrimsonInstall stub hash mismatch: expected $expected, got $actual" }
Write-Host "CrimsonInstall v$Version stub verified: $stub (sha256 $actual)"
return (Resolve-Path -LiteralPath $stub).Path
