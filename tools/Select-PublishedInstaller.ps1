#requires -Version 7.0
# Pure helpers: the caller supplies release metadata and checksum text.
function Select-PublishedInstaller {
    param([Parameter(Mandatory)][object[]]$Assets, [Parameter(Mandatory)][string]$Version)
    if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid release version' }
    $current = "ytTrayDL-v$Version-x64-Setup.exe"
    $historical = "ytTrayDL-Setup-v$Version-windows-x64.exe"
    $selected = @($Assets | Where-Object { $_.name -ceq $current -or $_.name -ceq $historical })
    if ($selected.Count -ne 1) { throw "Expected exactly one recognized Setup for v$Version; found $($selected.Count)" }
    $kind = if ($selected[0].name -ceq $current) { 'CrimsonInstall' } else { 'Inno' }
    return [pscustomobject]@{ Kind=$kind; Asset=$selected[0] }
}

function Get-PublishedInstallerChecksum {
    param([Parameter(Mandatory)][string[]]$Lines, [Parameter(Mandatory)][string]$AssetName)
    $pattern = '^[0-9a-fA-F]{64}\s+\*?' + [regex]::Escape($AssetName) + '$'
    $matching = @($Lines | Where-Object { $_ -cmatch $pattern })
    if ($matching.Count -ne 1) { throw "Expected exactly one checksum for $AssetName; found $($matching.Count)" }
    return $matching[0].Substring(0, 64).ToUpperInvariant()
}
