#requires -Version 7.0
# Upgrade from the newest published stable ytTrayDL release to a candidate
# packed with the pinned CrimsonInstall stub, then uninstall. Runs real
# installers, so it is restricted to an ephemeral GitHub-hosted Windows VM.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Payload,
    [Parameter(Mandatory)][string]$Stub,
    [Parameter(Mandatory)][string]$StateProbe,
    [Parameter(Mandatory)][string]$EvidenceRoot,
    [switch]$TrustIsolatedRunner
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (!$IsWindows -or !$TrustIsolatedRunner -or $env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Installer execution requires explicitly trusted GitHub-hosted Windows isolation.'
}
$Payload = (Resolve-Path -LiteralPath $Payload).Path
$Stub = (Resolve-Path -LiteralPath $Stub).Path
$StateProbe = (Resolve-Path -LiteralPath $StateProbe).Path
if (Test-Path -LiteralPath $EvidenceRoot) { throw 'EvidenceRoot must be new.' }
$null = New-Item -ItemType Directory -Path $EvidenceRoot
$EvidenceRoot = (Resolve-Path -LiteralPath $EvidenceRoot).Path

$install = Join-Path $env:LOCALAPPDATA 'Programs\ytTrayDL'
$exe = Join-Path $install 'yttraydl.exe'
$data = Join-Path $env:APPDATA 'ytTrayDL'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\ytTrayDL'
$startMenu = [Environment]::GetFolderPath('Programs')
$candidateVersion = (Select-String -LiteralPath (Join-Path $PSScriptRoot '../Cargo.toml') -Pattern '^version = "([^"]+)"$').Matches.Groups[1].Value
if ([string]::IsNullOrWhiteSpace($candidateVersion)) { throw 'Candidate Cargo version is required.' }
# A synthetic user file outside the install folder must survive everything.
$outside = Join-Path $env:LOCALAPPDATA 'ytTrayDL-field-outside\user-media.txt'
# A synthetic user file inside the install folder. CrimsonInstall's uninstall
# empties the whole folder (see docs/INSTALLER-VERIFICATION.md), so its fate is
# recorded as evidence, not asserted.
$inside = Join-Path $install 'user-downloads\user-media.txt'
$events = [Collections.Generic.List[object]]::new()
$observations = [ordered]@{}
$baselineVersion = $null

function Assert([bool]$Condition, [string]$Message) {
    $events.Add(@{ assertion=$Message; passed=$Condition })
    if (!$Condition) { throw $Message }
}
function Observe([string]$Name, $Value) {
    $observations[$Name] = $Value
    $events.Add(@{ observation=$Name; value=$Value })
}
function Run-Setup([string]$Path, [string[]]$Arguments, [string]$Phase) {
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
    $log = Join-Path $EvidenceRoot "$Phase.log"
    $all = @($Arguments) + @('--json', '--log', $log)
    & $StateProbe --run-owned 300 $Path @all *> (Join-Path $EvidenceRoot "$Phase-process.log")
    $code = $LASTEXITCODE
    $events.Add(@{ phase=$Phase; exitCode=$code; arguments=$all; sha256=$hash; containment='production-owned-tree'; processEvidence="$Phase-process.log" })
    if ($code -ne 0) {
        $tail = if (Test-Path -LiteralPath $log) { (Get-Content -LiteralPath $log -Tail 18) -join "`n" } else { 'No installer log' }
        throw "$Phase exit code $code; installer log tail:`n$tail"
    }
    Assert $true "$Phase exit code is zero"
}
function Hash-Data {
    $result = @{}
    foreach ($name in @('settings.json','history.json','download-archive.txt','window-state.json','player-queue.json','player-options.json')) {
        $result[$name] = (Get-FileHash -LiteralPath (Join-Path $data $name) -Algorithm SHA256).Hash
    }
    return $result
}
function Check-Data($Expected) {
    $actual = Hash-Data
    foreach ($name in $Expected.Keys) { Assert ($actual[$name] -eq $Expected[$name]) "$name bytes preserved" }
    & $StateProbe --run-owned 30 $StateProbe *> (Join-Path $EvidenceRoot "state-probe-$($events.Count).log")
    Assert ($LASTEXITCODE -eq 0) 'actual library state loaders preserve sentinels'
}
function Find-Shortcuts {
    return @(Get-ChildItem -LiteralPath $startMenu -Filter 'ytTrayDL*.lnk' -Recurse -File -ErrorAction SilentlyContinue | ForEach-Object FullName)
}
function Wait-Gone([string]$Path, [int]$Seconds = 30) {
    $deadline = [DateTime]::UtcNow.AddSeconds($Seconds)
    while ((Test-Path -LiteralPath $Path) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 250 }
    return !(Test-Path -LiteralPath $Path)
}

$passed = $false
try {
    Assert (!(Test-Path $install) -and !(Test-Path $data) -and !(Test-Path $key)) 'fresh runner has no existing application state'
    Assert (@(Find-Shortcuts).Count -eq 0) 'no ytTrayDL Start menu shortcut before test'

    # Baseline: the newest published stable release strictly older than the
    # candidate, verified against its published checksum.
    . (Join-Path $PSScriptRoot 'Select-PreviousStable.ps1')
    $releases = Invoke-RestMethod 'https://api.github.com/repos/SeanShaffer88/ytTrayDL/releases?per_page=100' -TimeoutSec 120
    $baselineVersion = Select-PreviousStable -Releases $releases -CandidateVersion $candidateVersion
    Assert $true "selected previous stable $baselineVersion for candidate $candidateVersion"
    $release = Invoke-RestMethod "https://api.github.com/repos/SeanShaffer88/ytTrayDL/releases/tags/v$baselineVersion" -TimeoutSec 120
    $assetName = "ytTrayDL-v$baselineVersion-x64-Setup.exe"
    $asset = @($release.assets | Where-Object name -eq $assetName)
    $sums = @($release.assets | Where-Object name -eq 'SHA256SUMS.txt')
    Assert ($asset.Count -eq 1 -and $sums.Count -eq 1) "published $baselineVersion CrimsonInstall setup and checksum assets exist"
    $baseline = Join-Path $EvidenceRoot $assetName
    Invoke-WebRequest $asset[0].browser_download_url -OutFile $baseline -TimeoutSec 120
    $checksumPath = Join-Path $EvidenceRoot 'baseline-SHA256SUMS.txt'
    Invoke-WebRequest $sums[0].browser_download_url -OutFile $checksumPath -TimeoutSec 120
    $line = @(Get-Content $checksumPath | Where-Object { $_ -match ('^[0-9a-fA-F]{64}\s+\*?' + [regex]::Escape($assetName) + '$') })
    Assert ($line.Count -eq 1) 'baseline checksum line is unambiguous'
    Assert ((Get-FileHash $baseline -Algorithm SHA256).Hash -eq $line[0].Substring(0, 64).ToUpperInvariant()) 'baseline setup SHA256 verified'

    # Candidate: packed exactly as release.yml packs it.
    $candidateDir = Join-Path $EvidenceRoot 'candidate'
    & (Join-Path $PSScriptRoot '../packaging/build-setup.ps1') -PayloadDir $Payload -Version $candidateVersion -StubPath $Stub -OutputDir $candidateDir *> (Join-Path $EvidenceRoot 'candidate-pack.log')
    $candidate = Join-Path $candidateDir "ytTrayDL-v$candidateVersion-x64-Setup.exe"
    Assert (Test-Path -LiteralPath $candidate) 'candidate setup packed with pinned CrimsonInstall stub'

    Run-Setup $baseline @('--install', '--silent', '--scope', 'user') 'baseline-install'
    $registration = Get-ItemProperty -LiteralPath $key
    Assert ($registration.DisplayVersion -eq $baselineVersion) 'baseline registration version'
    Assert ($registration.InstallLocation.TrimEnd('\') -eq $install.TrimEnd('\')) 'baseline installs to the per-user Programs folder'
    Assert (Test-Path -LiteralPath $exe) 'baseline executable installed'
    Assert (Test-Path -LiteralPath (Join-Path $install 'install.json')) 'baseline wrote its install record'
    Assert (!(Test-Path -LiteralPath (Join-Path $install 'portable.txt'))) 'baseline install is not in portable mode'
    $oldHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
    Observe 'baselineStartMenuShortcuts' (Find-Shortcuts)

    # Synthetic user state that an upgrade must keep.
    $null = New-Item -ItemType Directory -Path $data -Force
    @{schema_version=1;monitoring_enabled=$false;filename_template='field-071-%(id)s.%(ext)s'} | ConvertTo-Json | Set-Content (Join-Path $data 'settings.json') -Encoding utf8NoBOM
    @{entries=@(@{finished_at_unix=1;url='https://example.invalid/field-071';title='field-071-preserved';status='completed';file=$null;error=$null;preset_label='Best quality'})} | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $data 'history.json') -Encoding utf8NoBOM
    [IO.File]::WriteAllText((Join-Path $data 'download-archive.txt'), "generic field-071`n")
    @{schema_version=1;main=@{x=120;y=140;width=800;height=600;dpi=96}} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'window-state.json') -Encoding utf8NoBOM
    @{version=1;items=@((Join-Path $env:TEMP 'field-071-missing.mp3'))} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'player-queue.json') -Encoding utf8NoBOM
    @{version=1;ffplay_path='field-071-player.exe';volume=47;repeat=$true} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'player-options.json') -Encoding utf8NoBOM
    $hashes = Hash-Data
    Check-Data $hashes
    # Prove the library assertions reject corrupted state, then restore it.
    $settingsPath = Join-Path $data 'settings.json'
    $originalSettings = [IO.File]::ReadAllBytes($settingsPath)
    try {
        [IO.File]::WriteAllText($settingsPath, '{}')
        & $StateProbe --run-owned 30 $StateProbe *> (Join-Path $EvidenceRoot 'state-probe-negative.log')
        Assert ($LASTEXITCODE -eq 101) 'actual state probe rejects corrupted synthetic sentinel with assertion panic'
    } finally {
        [IO.File]::WriteAllBytes($settingsPath, $originalSettings)
    }
    Check-Data $hashes
    foreach ($path in @($outside, $inside)) {
        $null = New-Item -ItemType Directory -Path (Split-Path $path) -Force
        [IO.File]::WriteAllText($path, 'synthetic user-owned media sentinel')
    }
    $outsideHash = (Get-FileHash -LiteralPath $outside).Hash

    # Upgrade in place.
    Run-Setup $candidate @('--install', '--silent', '--scope', 'user') 'candidate-upgrade'
    $registration = Get-ItemProperty -LiteralPath $key
    Assert ($registration.DisplayVersion -eq $candidateVersion) 'upgrade registers candidate version'
    Assert ($registration.InstallLocation.TrimEnd('\') -eq $install.TrimEnd('\')) 'upgrade keeps the install folder'
    Assert ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -eq (Get-FileHash -LiteralPath (Join-Path $Payload 'yttraydl.exe') -Algorithm SHA256).Hash) 'installed executable matches candidate artifact'
    Assert ((Get-FileHash -LiteralPath (Join-Path $install 'yttraydl-cli.exe')).Hash -eq (Get-FileHash -LiteralPath (Join-Path $Payload 'yttraydl-cli.exe')).Hash) 'installed console companion matches candidate artifact'
    Assert ((Get-FileHash -LiteralPath (Join-Path $install 'THIRD-PARTY-NOTICES.txt')).Hash -eq (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot '../THIRD-PARTY-NOTICES.txt')).Hash) 'installer ships exact dependency notices'
    Assert ($oldHash -ne (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash) 'upgrade replaced the baseline executable'
    Assert ((Get-Item -LiteralPath $exe).VersionInfo.ProductVersion.Trim() -eq $candidateVersion) 'candidate executable product version'
    Assert (!(Test-Path -LiteralPath (Join-Path $install 'portable.txt'))) 'upgraded install is not in portable mode'
    $cliHelp = & (Join-Path $install 'yttraydl-cli.exe') --help | ConvertFrom-Json
    Assert ($LASTEXITCODE -eq 0 -and $cliHelp.ok) 'installed console companion answers without the tray'
    Check-Data $hashes
    Assert ((Get-FileHash -LiteralPath $outside).Hash -eq $outsideHash) 'upgrade preserved user file outside the install folder'
    Observe 'insideFileSurvivedUpgrade' (Test-Path -LiteralPath $inside)
    Run-Setup $candidate @('--verify', '--dir', $install) 'candidate-verify'

    # Uninstall with the registered quiet command, as Windows would run it.
    $quiet = (Get-ItemProperty -LiteralPath $key).QuietUninstallString
    Assert ($quiet -match '^"(?<path>[^"\r\n]+)"\s+--uninstall\s+--silent$') 'registration has a quoted quiet uninstall command'
    $uninstaller = [IO.Path]::GetFullPath($Matches.path)
    Assert ((Split-Path -Parent $uninstaller).TrimEnd('\') -eq $install.TrimEnd('\')) 'uninstaller lives in the install folder'
    Run-Setup $uninstaller @('--uninstall', '--silent', '--scope', 'user') 'uninstall'
    Assert (Wait-Gone $exe) 'uninstall removed the application executable'
    Assert (!(Test-Path -LiteralPath (Join-Path $install 'yttraydl-cli.exe'))) 'uninstall removed the console companion'
    Assert (!(Test-Path -LiteralPath $key)) 'uninstall removed the application registration'
    Assert (@(Find-Shortcuts).Count -eq 0) 'uninstall removed ytTrayDL Start menu shortcuts'
    Check-Data $hashes
    Assert ((Get-FileHash -LiteralPath $outside).Hash -eq $outsideHash) 'uninstall preserved user file outside the install folder'
    Observe 'insideFileSurvivedUninstall' (Test-Path -LiteralPath $inside)
    Observe 'installFolderRemains' (Test-Path -LiteralPath $install)
    $passed = $true
} finally {
    [ordered]@{
        scenario='previous-stable-crimsoninstall'; baselineVersion=$baselineVersion; candidateVersion=$candidateVersion
        stubSha256=(Get-FileHash -LiteralPath $Stub -Algorithm SHA256).Hash; passed=$passed; commit=$env:GITHUB_SHA
        os=[Environment]::OSVersion.VersionString; runner=$env:RUNNER_ENVIRONMENT; observations=$observations; events=$events.ToArray()
        gui='Not exercised: silent command-line install, upgrade and uninstall only'
    } | ConvertTo-Json -Depth 9 | Set-Content (Join-Path $EvidenceRoot 'evidence.json')
}
