#requires -Version 7.0
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'Select-PublishedInstaller.ps1')

function Expect-Refusal([scriptblock]$Action, [string]$Description) {
    $refused = $false
    try { & $Action | Out-Null } catch { $refused = $true }
    if (-not $refused) { throw "Unexpected acceptance: $Description" }
}

$current = @{name='ytTrayDL-v0.15.3-x64-Setup.exe'}
$old = @{name='ytTrayDL-Setup-v0.6.1-windows-x64.exe'}
$other = @{name='ytTrayDL-v0.15.3-windows-x64.zip'}
$found = Select-PublishedInstaller -Assets @($current, $other) -Version '0.15.3'
if ($found.Kind -ne 'CrimsonInstall' -or $found.Asset.name -ne $current.name) { throw 'Current published Setup selection failed' }
$found = Select-PublishedInstaller -Assets @($old) -Version '0.6.1'
if ($found.Kind -ne 'Inno' -or $found.Asset.name -ne $old.name) { throw 'Historical Setup selection failed' }
Expect-Refusal { Select-PublishedInstaller -Assets @($other) -Version '0.15.3' } 'missing Setup'
Expect-Refusal { Select-PublishedInstaller -Assets @($current, $current) -Version '0.15.3' } 'duplicate Setup'
Expect-Refusal { Select-PublishedInstaller -Assets @($current, @{name='ytTrayDL-Setup-v0.15.3-windows-x64.exe'}) -Version '0.15.3' } 'ambiguous installer technologies'
Expect-Refusal { Select-PublishedInstaller -Assets @($current) -Version '0.15.3-rc' } 'non-stable version'
Expect-Refusal { Select-PublishedInstaller -Assets @(@{name='yttraydl-v0.15.3-x64-Setup.exe'}) -Version '0.15.3' } 'case-changed asset name'

$hash = 'a' * 64
$line = "$hash  $($current.name)"
if ((Get-PublishedInstallerChecksum -Lines @($line, (('b' * 64) + '  unrelated.exe')) -AssetName $current.name) -cne $hash.ToUpperInvariant()) { throw 'Published checksum selection failed' }
if ((Get-PublishedInstallerChecksum -Lines @("$hash *$($current.name)") -AssetName $current.name) -cne $hash.ToUpperInvariant()) { throw 'Binary checksum format failed' }
Expect-Refusal { Get-PublishedInstallerChecksum -Lines @($line, $line) -AssetName $current.name } 'duplicate checksum'
Expect-Refusal { Get-PublishedInstallerChecksum -Lines @(('z' * 64) + "  $($current.name)") -AssetName $current.name } 'invalid checksum'
Expect-Refusal { Get-PublishedInstallerChecksum -Lines @($line) -AssetName 'other.exe' } 'missing checksum'
Write-Output 'Published installer selection and checksum tests passed.'
