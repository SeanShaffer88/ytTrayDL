# Actual trusted installer execution is restricted to an ephemeral GitHub VM.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('clean','upgrade','upgrade061-off','upgrade070-off','previous-stable')][string]$Scenario,
    [Parameter(Mandatory)][string]$Candidate,
    [Parameter(Mandatory)][string]$CandidateExe,
    [string]$CandidateCliExe,
    [Parameter(Mandatory)][string]$StateProbe,
    [Parameter(Mandatory)][string]$EvidenceRoot,
    [switch]$TrustIsolatedRunner
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (!$IsWindows -or !$TrustIsolatedRunner -or $env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted') {
    throw 'Installer execution requires explicitly trusted GitHub-hosted Windows isolation.'
}
$Candidate = (Resolve-Path -LiteralPath $Candidate).Path
$CandidateExe = (Resolve-Path -LiteralPath $CandidateExe).Path
$StateProbe = (Resolve-Path -LiteralPath $StateProbe).Path
if (Test-Path -LiteralPath $EvidenceRoot) { throw 'EvidenceRoot must be new.' }
$null = New-Item -ItemType Directory -Path $EvidenceRoot
$EvidenceRoot = (Resolve-Path -LiteralPath $EvidenceRoot).Path
$install = Join-Path $env:LOCALAPPDATA 'Programs/ytTrayDL'
$exe = Join-Path $install 'yttraydl.exe'
$data = Join-Path $env:APPDATA 'ytTrayDL'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{F85DF45F-C581-47D6-8605-ADFF0A87D50A}_is1'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$shortcuts = @((Join-Path ([Environment]::GetFolderPath('Programs')) 'ytTrayDL.lnk'), (Join-Path ([Environment]::GetFolderPath('Desktop')) 'ytTrayDL.lnk'))
$moduleLinks = @(
    @{ name='ytTrayDL Downloads.lnk'; argument='--downloads' },
    @{ name='ytTrayDL Video Converter.lnk'; argument='--converter' },
    @{ name='ytTrayDL Lyrics and Tags.lnk'; argument='--tags' },
    @{ name='ytTrayDL Player.lnk'; argument='--player' }
)
$desktop = [Environment]::GetFolderPath('Desktop')
$isUpgrade = $Scenario -ne 'clean'
$baselineVersion = if ($Scenario -eq 'upgrade070-off') { '0.7.0' } else { '0.6.1' }
$candidateTasks = if ($Scenario -like '*-off') { '' } else { 'desktopicon,downloadsicon,convertericon,tagsicon,playericon,startup' }
$candidateVersion = (Select-String -LiteralPath (Join-Path $PSScriptRoot '../Cargo.toml') -Pattern '^version = "([^"]+)"$').Matches.Groups[1].Value
if ([string]::IsNullOrWhiteSpace($candidateVersion)) { throw 'Candidate Cargo version is required.' }
$foreign = Join-Path $install 'user-downloads/original-user-media.txt'
$siblingShortcut = Join-Path ([Environment]::GetFolderPath('Desktop')) 'field-071-unrelated.lnk'
$siblingRunName = 'field-071-unrelated'
$events = [Collections.Generic.List[object]]::new()
function Assert([bool]$Condition, [string]$Message) {
    $events.Add(@{ assertion=$Message; passed=$Condition })
    if (!$Condition) { throw $Message }
}
function Run-Installer([string]$Path, [string[]]$Arguments, [string]$Phase) {
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
    & $StateProbe --run-owned 300 $Path @Arguments *> (Join-Path $EvidenceRoot "$Phase-process.log")
    $code = $LASTEXITCODE
    $events.Add(@{ phase=$Phase; exitCode=$code; arguments=$Arguments; sha256=$hash; containment='production-owned-tree'; processEvidence="$Phase-process.log" })
    if ($code -ne 0) {
        $log = Join-Path $EvidenceRoot "$Phase.log"
        $tail = if (Test-Path -LiteralPath $log) { (Get-Content -LiteralPath $log -Tail 18) -join "`n" } else { 'No installer log' }
        throw "$Phase exit code $code; installer log tail:`n$tail"
    }
    Assert $true "$Phase exit code is zero"
}
function Install([string]$Path, [string]$Phase, [string]$Tasks='desktopicon,startup') {
    # OwnedProcess accepts argv, not a shell command line; Command supplies the
    # Windows quoting. Embedded quote characters become part of the log name.
    # These historical lifecycle scenarios are intentionally offline. Dedicated
    # provisioning jobs exercise the candidate's required-download default.
    Run-Installer $Path @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/SP-','/TOOLSDOWNLOAD=skip',('/TASKS=' + $Tasks), ('/LOG=' + (Join-Path $EvidenceRoot "$Phase.log"))) $Phase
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
$passed = $false
try {
    Assert (!(Test-Path $install) -and !(Test-Path $data) -and !(Test-Path $key)) 'fresh runner has no existing application state'
    foreach ($shortcut in $shortcuts) { Assert (!(Test-Path $shortcut)) 'shortcut absent before test' }
    foreach ($link in $moduleLinks) { Assert (!(Test-Path (Join-Path $desktop $link.name))) "module shortcut $($link.name) absent before test" }
    $existingRun = Get-ItemProperty -LiteralPath $runKey -Name ytTrayDL -ErrorAction SilentlyContinue
    Assert ($null -eq $existingRun) 'no preexisting application startup value'
    Assert (!(Test-Path $siblingShortcut)) 'unrelated shortcut sentinel path initially absent'
    Assert ($null -eq (Get-ItemProperty -LiteralPath $runKey -Name $siblingRunName -ErrorAction SilentlyContinue)) 'unrelated startup sentinel initially absent'
    $sentinelShell = New-Object -ComObject WScript.Shell
    $sentinelLink = $sentinelShell.CreateShortcut($siblingShortcut)
    $sentinelLink.TargetPath = Join-Path $env:SystemRoot 'System32/notepad.exe'
    $sentinelLink.Save()
    $siblingShortcutHash = (Get-FileHash $siblingShortcut).Hash
    if (!(Test-Path -LiteralPath $runKey)) { $null = New-Item -Path $runKey }
    $null = New-ItemProperty -LiteralPath $runKey -Name $siblingRunName -Value 'field-071-unrelated-sentinel' -PropertyType String
    $oldHash = $null
    if ($isUpgrade) {
        if ($Scenario -eq 'previous-stable') {
            # Refuse an unchecked, prerelease or same-version baseline.
            . (Join-Path $PSScriptRoot 'Select-PreviousStable.ps1')
            $releases = Invoke-RestMethod 'https://api.github.com/repos/SeanShaffer88/ytTrayDL/releases?per_page=100' -TimeoutSec 120
            $baselineVersion = Select-PreviousStable -Releases $releases -CandidateVersion $candidateVersion
            Assert $true "selected previous stable $baselineVersion"
        }
        $release = Invoke-RestMethod "https://api.github.com/repos/SeanShaffer88/ytTrayDL/releases/tags/v$baselineVersion" -TimeoutSec 120
        $asset = @($release.assets | Where-Object name -eq "ytTrayDL-Setup-v$baselineVersion-windows-x64.exe")
        $sums = @($release.assets | Where-Object name -eq 'SHA256SUMS.txt')
        Assert ($asset.Count -eq 1 -and $sums.Count -eq 1) "published $baselineVersion installer and checksum assets exist"
        $old = Join-Path $EvidenceRoot $asset[0].name
        Invoke-WebRequest $asset[0].browser_download_url -OutFile $old -TimeoutSec 120
        $checksumPath = Join-Path $EvidenceRoot 'baseline-SHA256SUMS.txt'
        Invoke-WebRequest $sums[0].browser_download_url -OutFile $checksumPath -TimeoutSec 120
        $line = @(Get-Content $checksumPath | Where-Object { $_ -match ('^[0-9a-fA-F]{64}\s+\*?' + [regex]::Escape($asset[0].name) + '$') })
        Assert ($line.Count -eq 1) 'baseline checksum line is unambiguous'
        Assert ((Get-FileHash $old -Algorithm SHA256).Hash -eq $line[0].Substring(0,64)) 'baseline installer SHA256 verified'
        Install $old 'baseline-install'
        Assert ((Get-ItemProperty $key).DisplayVersion -eq $baselineVersion) 'baseline registration version'
        $oldHash = (Get-FileHash $exe -Algorithm SHA256).Hash
        foreach ($shortcut in $shortcuts) { Assert (Test-Path $shortcut) 'baseline optional and mandatory shortcuts exist before upgrade' }
        Assert ((Get-ItemProperty $runKey).ytTrayDL -eq ('"' + $exe + '" --background')) 'baseline startup exists before upgrade'
        Assert ((Get-ItemProperty $key).InstallLocation.TrimEnd('\') -eq $install.TrimEnd('\')) 'baseline uses supported in-place install directory'
    }
    $null = New-Item -ItemType Directory -Path $data -Force
    @{schema_version=1;monitoring_enabled=$false;filename_template='field-071-%(id)s.%(ext)s'} | ConvertTo-Json | Set-Content (Join-Path $data 'settings.json') -Encoding utf8NoBOM
    @{entries=@(@{finished_at_unix=1;url='https://example.invalid/field-071';title='field-071-preserved';status='completed';file=$null;error=$null;preset_label='Best quality'})} | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $data 'history.json') -Encoding utf8NoBOM
    [IO.File]::WriteAllText((Join-Path $data 'download-archive.txt'), "generic field-071`n")
    @{schema_version=1;main=@{x=120;y=140;width=800;height=600;dpi=96}} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'window-state.json') -Encoding utf8NoBOM
    @{version=1;items=@((Join-Path $env:TEMP 'field-071-missing.mp3'))} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'player-queue.json') -Encoding utf8NoBOM
    @{version=1;ffplay_path='field-071-player.exe';volume=47;repeat=$true} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'player-options.json') -Encoding utf8NoBOM
    $hashes = Hash-Data
    Check-Data $hashes
    # Prove actual library assertions reject corrupted synthetic state, then
    # restore bytes even if the negative control itself unexpectedly succeeds.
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
    $null = New-Item -ItemType Directory -Path (Split-Path $foreign) -Force
    [IO.File]::WriteAllText($foreign, 'user-owned media sentinel')
    $foreignHash = (Get-FileHash $foreign).Hash
    Install $Candidate 'candidate-install' $candidateTasks
    Assert (Test-Path $foreign) 'candidate installation preserved preexisting foreign media'
    Assert ((Get-FileHash $foreign).Hash -eq $foreignHash) 'candidate installation preserved foreign media hash'
    Assert ((Get-FileHash $exe -Algorithm SHA256).Hash -eq (Get-FileHash $CandidateExe -Algorithm SHA256).Hash) 'installed executable matches candidate artifact'
    Assert ((Get-FileHash -LiteralPath (Join-Path $install 'THIRD-PARTY-NOTICES.txt')).Hash -eq (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot '../THIRD-PARTY-NOTICES.txt')).Hash) 'installer ships exact dependency notices'
    if ($CandidateCliExe) {
        $cli = Join-Path $install 'yttraydl-cli.exe'
        Assert ((Get-FileHash -LiteralPath $cli).Hash -eq (Get-FileHash -LiteralPath $CandidateCliExe).Hash) 'installed console companion matches candidate artifact'
        $cliHelp = & $cli --help | ConvertFrom-Json
        Assert ($LASTEXITCODE -eq 0 -and $cliHelp.ok -and $cliHelp.result.usage -like '*plan*') 'installed console companion answers without the tray'
    }
    Assert ((Get-Item $exe).VersionInfo.ProductVersion.Trim() -eq $candidateVersion) 'candidate executable product version'
    $registration = Get-ItemProperty $key
    Assert ($registration.DisplayVersion -eq $candidateVersion) 'same AppId registers candidate version'
    Assert ($registration.InstallLocation.TrimEnd('\') -eq $install.TrimEnd('\')) 'registration install path'
    Assert ((Get-ItemProperty $runKey).ytTrayDL -eq ('"' + $exe + '" --background')) 'owned startup command has exact quoted path and background argument'
    $shell = New-Object -ComObject WScript.Shell
    foreach ($shortcut in $shortcuts) {
        Assert (Test-Path $shortcut) 'requested shortcut exists'
        Assert ($shell.CreateShortcut($shortcut).TargetPath -eq $exe) 'shortcut targets candidate'
    }
    foreach ($link in $moduleLinks) {
        $linkPath = Join-Path $desktop $link.name
        if ($Scenario -like '*-off') {
            Assert (!(Test-Path $linkPath)) "unrequested module shortcut $($link.name) absent"
        } else {
            Assert (Test-Path $linkPath) "requested module shortcut $($link.name) exists"
            $shortcut = $shell.CreateShortcut($linkPath)
            Assert ($shortcut.TargetPath -eq $exe) "module shortcut $($link.name) targets candidate"
            Assert ($shortcut.Arguments -ceq $link.argument) "module shortcut $($link.name) has exact launch intent"
        }
    }
    if ($isUpgrade) { Assert ($oldHash -ne (Get-FileHash $exe).Hash) 'upgrade replaced old executable' }
    Check-Data $hashes
    Assert ((Get-FileHash $siblingShortcut).Hash -eq $siblingShortcutHash) 'candidate preserved unrelated sibling shortcut'
    Assert ((Get-ItemProperty -LiteralPath $runKey -Name $siblingRunName).$siblingRunName -eq 'field-071-unrelated-sentinel') 'candidate preserved unrelated startup value'
    Run-Installer (Join-Path $install 'unins000.exe') @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART',('/LOG=' + (Join-Path $EvidenceRoot 'uninstall.log'))) 'uninstall'
    foreach ($file in @('yttraydl.exe','yttraydl-cli.exe','README.md','LICENSE','THIRD-PARTY-NOTICES.txt')) { Assert (!(Test-Path (Join-Path $install $file))) "uninstall removed owned file $file" }
    Assert (!(Test-Path $key)) 'uninstall removed application registration'
    foreach ($shortcut in $shortcuts) { Assert (!(Test-Path $shortcut)) 'uninstall removed owned shortcut' }
    foreach ($link in $moduleLinks) { Assert (!(Test-Path (Join-Path $desktop $link.name))) "uninstall removed module shortcut $($link.name)" }
    Assert ($null -eq (Get-ItemProperty $runKey -Name ytTrayDL -ErrorAction SilentlyContinue)) 'uninstall removed owned startup value'
    Check-Data $hashes
    Assert (Test-Path $foreign) 'uninstall preserved user media inside application directory'
    Assert ((Get-FileHash $foreign).Hash -eq $foreignHash) 'preserved user media hash'
    Assert ((Get-FileHash $siblingShortcut).Hash -eq $siblingShortcutHash) 'uninstall preserved unrelated sibling shortcut'
    Assert ((Get-ItemProperty -LiteralPath $runKey -Name $siblingRunName).$siblingRunName -eq 'field-071-unrelated-sentinel') 'uninstall preserved unrelated startup value'
    if ($Scenario -eq 'clean') {
        Install $Candidate 'after-uninstall-reinstall' $candidateTasks
        Assert ((Get-FileHash $exe -Algorithm SHA256).Hash -eq (Get-FileHash $CandidateExe -Algorithm SHA256).Hash) 'reinstall after uninstall restores candidate executable'
        Assert ((Get-ItemProperty $key).DisplayVersion -eq $candidateVersion) 'reinstall after uninstall restores registration'
        Check-Data $hashes
        Assert ((Get-FileHash $foreign).Hash -eq $foreignHash) 'reinstall after uninstall preserved user media'
        # Inno may retain the first uninstaller briefly while its self-delete
        # finishes and register unins001.exe on reinstall. Resolve the new owned
        # uninstaller from the candidate registration, not a fixed filename.
        $uninstallString = (Get-ItemProperty -LiteralPath $key).UninstallString
        Assert ($uninstallString -match '^"(?<path>[^"\r\n]+)"(?:\s.*)?$') 'reinstall registration has quoted uninstall executable'
        $registeredUninstaller = [IO.Path]::GetFullPath($Matches.path)
        Assert ((Split-Path -Parent $registeredUninstaller).TrimEnd('\') -eq $install.TrimEnd('\')) 'reinstall uninstaller stays inside app directory'
        Assert ((Split-Path -Leaf $registeredUninstaller) -match '^unins[0-9]{3}\.exe$' -and (Test-Path -LiteralPath $registeredUninstaller -PathType Leaf)) 'reinstall registered uninstaller exists'
        Run-Installer $registeredUninstaller @('/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART',('/LOG=' + (Join-Path $EvidenceRoot 'reinstall-uninstall.log'))) 'reinstall-uninstall'
        Assert (!(Test-Path $exe) -and !(Test-Path $key)) 'second uninstall removes candidate and registration'
        Check-Data $hashes
        Assert ((Get-FileHash $foreign).Hash -eq $foreignHash) 'second uninstall preserves user media'
    }
    $passed = $true
} finally {
    @{ scenario=$Scenario; baselineVersion=$baselineVersion; candidateTasks=$candidateTasks; passed=$passed; commit=$env:GITHUB_SHA; os=[Environment]::OSVersion.VersionString; runner=$env:RUNNER_ENVIRONMENT; events=$events.ToArray(); startupExecution='Not exercised; registry command only'; gui='Not exercised in headless installer job' } | ConvertTo-Json -Depth 9 | Set-Content (Join-Path $EvidenceRoot 'evidence.json')
}
