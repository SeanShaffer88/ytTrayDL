# Execute only on an explicitly trusted, disposable GitHub-hosted Windows VM.
# The baseline is the published release; the candidate uses release packaging.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('clean','previous-stable')][string]$Scenario,
    [Parameter(Mandatory)][string]$Candidate,
    [Parameter(Mandatory)][string]$CandidateExe,
    [Parameter(Mandatory)][string]$CandidateCliExe,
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
$CandidateCliExe = (Resolve-Path -LiteralPath $CandidateCliExe).Path
$StateProbe = (Resolve-Path -LiteralPath $StateProbe).Path
if (Test-Path -LiteralPath $EvidenceRoot) { throw 'EvidenceRoot must be new.' }
$null = New-Item -ItemType Directory -Path $EvidenceRoot
$EvidenceRoot = (Resolve-Path -LiteralPath $EvidenceRoot).Path
. (Join-Path $PSScriptRoot 'Select-PreviousStable.ps1')
. (Join-Path $PSScriptRoot 'Select-PublishedInstaller.ps1')

$install = Join-Path $env:LOCALAPPDATA 'Programs/ytTrayDL'
$exe = Join-Path $install 'yttraydl.exe'
$cli = Join-Path $install 'yttraydl-cli.exe'
$uninstaller = Join-Path $install 'Uninstall.exe'
$recordPath = Join-Path $install 'install.json'
$data = Join-Path $env:APPDATA 'ytTrayDL'
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\ytTrayDL'
$legacyKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{F85DF45F-C581-47D6-8605-ADFF0A87D50A}_is1'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$desktop = [Environment]::GetFolderPath('Desktop')
$programs = [Environment]::GetFolderPath('Programs')
$startMenu = Join-Path $programs 'ytTrayDL'
$links = @(
    @{path=(Join-Path $desktop 'ytTrayDL.lnk'); target=$exe},
    @{path=(Join-Path $startMenu 'ytTrayDL.lnk'); target=$exe},
    @{path=(Join-Path $startMenu 'Uninstall ytTrayDL.lnk'); target=$uninstaller}
)
$foreign = Join-Path $install 'user-downloads/original-user-media.txt'
$foreignMenu = Join-Path $startMenu 'field-unrelated.txt'
$siblingShortcut = Join-Path $desktop 'field-crimson-unrelated.lnk'
$siblingRunName = 'field-crimson-unrelated'
$candidateVersion = (Select-String -LiteralPath (Join-Path $PSScriptRoot '../Cargo.toml') -Pattern '^version = "([^"]+)"$').Matches.Groups[1].Value
if ($candidateVersion -notmatch '^\d+\.\d+\.\d+$') { throw 'Valid candidate Cargo version is required.' }
$events = [Collections.Generic.List[object]]::new()
$baselineVersion = $null
$baselineAsset = $null
$passed = $false

function Assert([bool]$Condition, [string]$Message) {
    $events.Add(@{assertion=$Message; passed=$Condition})
    if (!$Condition) { throw $Message }
}
function Run-Phase([string]$Path, [string[]]$Arguments, [string]$Phase, [int]$ExpectedExit=0) {
    $hash = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash
    $processLog = Join-Path $EvidenceRoot "$Phase-process.log"
    & $StateProbe --run-owned 300 $Path @Arguments *> $processLog
    $code = $LASTEXITCODE
    $events.Add(@{phase=$Phase; exitCode=$code; expectedExit=$ExpectedExit; arguments=$Arguments; sha256=$hash; containment='production-owned-tree'; processEvidence=(Split-Path -Leaf $processLog)})
    if ($code -ne $ExpectedExit) {
        $tail = if (Test-Path -LiteralPath $processLog) { (Get-Content -LiteralPath $processLog -Tail 20) -join "`n" } else { 'No process log' }
        throw "$Phase exit code $code; expected $ExpectedExit; process log tail:`n$tail"
    }
    Assert $true "$Phase exited $ExpectedExit"
}
function Install([string]$Path, [string]$Phase, [switch]$Force, [int]$ExpectedExit=0) {
    $arguments = @('--install','--silent','--scope','user','--dir',$install,'--desktop','--start-menu','--autostart','--log',(Join-Path $EvidenceRoot "$Phase.log"))
    if ($Force) { $arguments += '--force' }
    Run-Phase $Path $arguments $Phase $ExpectedExit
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
function Check-Registration([string]$Version) {
    $registration = Get-ItemProperty -LiteralPath $key
    Assert ($registration.DisplayVersion -eq $Version) "registration version is $Version"
    Assert ($registration.InstallLocation.TrimEnd('\') -eq $install.TrimEnd('\')) 'registration points to the supported install directory'
    Assert ($registration.UninstallString -eq ('"' + $uninstaller + '" --uninstall')) 'registration points to the installed uninstaller'
    $record = Get-Content -LiteralPath $recordPath -Raw | ConvertFrom-Json
    Assert ($record.program_name -eq 'ytTrayDL' -and $record.version -eq $Version -and $record.scope -eq 'user') 'install record has the expected project, version, and scope'
    Assert ((Get-ItemProperty -LiteralPath $runKey -Name ytTrayDL).ytTrayDL -eq ('"' + $exe + '"')) 'requested startup command has the installer-produced quoted path'
    $shell = New-Object -ComObject WScript.Shell
    foreach ($link in $links) {
        Assert (Test-Path -LiteralPath $link.path -PathType Leaf) "requested shortcut exists: $($link.path)"
        Assert ($shell.CreateShortcut($link.path).TargetPath -eq $link.target) "shortcut targets the installed executable: $($link.path)"
    }
}
function Check-Unrelated([string]$MediaHash, [string]$MenuHash, [string]$ShortcutHash) {
    Assert (Test-Path -LiteralPath $foreign -PathType Leaf) 'unrelated in-directory media remains'
    Assert ((Get-FileHash -LiteralPath $foreign).Hash -eq $MediaHash) 'unrelated in-directory media bytes preserved'
    Assert ((Get-FileHash -LiteralPath $foreignMenu).Hash -eq $MenuHash) 'unrelated Start-menu folder content preserved'
    Assert ((Get-FileHash -LiteralPath $siblingShortcut).Hash -eq $ShortcutHash) 'unrelated desktop shortcut preserved'
    Assert ((Get-ItemProperty -LiteralPath $runKey -Name $siblingRunName).$siblingRunName -eq 'field-crimson-unrelated-sentinel') 'unrelated startup value preserved'
}
function Check-Uninstalled {
    foreach ($file in @('yttraydl.exe','yttraydl-cli.exe','README.md','LICENSE','THIRD-PARTY-NOTICES.txt','install.json')) {
        Assert (!(Test-Path -LiteralPath (Join-Path $install $file))) "uninstall removed owned file $file"
    }
    Assert (!(Test-Path -LiteralPath $key)) 'uninstall removed application registration'
    foreach ($link in $links) { Assert (!(Test-Path -LiteralPath $link.path)) "uninstall removed owned shortcut $($link.path)" }
    Assert ($null -eq (Get-ItemProperty -LiteralPath $runKey -Name ytTrayDL -ErrorAction SilentlyContinue)) 'uninstall removed owned startup value'
}

try {
    Assert (!(Test-Path -LiteralPath $install) -and !(Test-Path -LiteralPath $data) -and !(Test-Path -LiteralPath $key) -and !(Test-Path -LiteralPath $legacyKey)) 'fresh runner has no existing application state'
    Assert (!(Test-Path -LiteralPath $startMenu)) 'application Start-menu folder initially absent'
    foreach ($link in $links) { Assert (!(Test-Path -LiteralPath $link.path)) 'application shortcut initially absent' }
    Assert ($null -eq (Get-ItemProperty -LiteralPath $runKey -Name ytTrayDL -ErrorAction SilentlyContinue)) 'application startup value initially absent'
    Assert (!(Test-Path -LiteralPath $siblingShortcut)) 'unrelated shortcut sentinel initially absent'
    Assert ($null -eq (Get-ItemProperty -LiteralPath $runKey -Name $siblingRunName -ErrorAction SilentlyContinue)) 'unrelated startup sentinel initially absent'
    $sentinelShell = New-Object -ComObject WScript.Shell
    $sentinelLink = $sentinelShell.CreateShortcut($siblingShortcut)
    $sentinelLink.TargetPath = Join-Path $env:SystemRoot 'System32/notepad.exe'
    $sentinelLink.Save()
    $siblingShortcutHash = (Get-FileHash -LiteralPath $siblingShortcut).Hash
    if (!(Test-Path -LiteralPath $runKey)) { $null = New-Item -Path $runKey }
    $null = New-ItemProperty -LiteralPath $runKey -Name $siblingRunName -Value 'field-crimson-unrelated-sentinel' -PropertyType String

    $oldExeHash = $null
    if ($Scenario -eq 'previous-stable') {
        $apiHeaders = @{Accept='application/vnd.github+json'; 'User-Agent'='ytTrayDL-installer-field'}
        if ($env:GH_TOKEN) { $apiHeaders.Authorization = "Bearer $env:GH_TOKEN" }
        $releases = Invoke-RestMethod -Uri 'https://api.github.com/repos/SeanShaffer88/ytTrayDL/releases?per_page=100' -Headers $apiHeaders -TimeoutSec 120
        $baselineVersion = Select-PreviousStable -Releases $releases -CandidateVersion $candidateVersion
        Assert $true "selected strictly older stable $baselineVersion"
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/SeanShaffer88/ytTrayDL/releases/tags/v$baselineVersion" -Headers $apiHeaders -TimeoutSec 120
        Assert (!$release.draft -and !$release.prerelease -and $release.tag_name -ceq "v$baselineVersion") 'baseline metadata is the selected published stable release'
        $selected = Select-PublishedInstaller -Assets $release.assets -Version $baselineVersion
        Assert ($selected.Kind -eq 'CrimsonInstall') 'previous stable and candidate use compatible CrimsonInstall packaging'
        $asset = $selected.Asset
        $baselineAsset = $asset.name
        $sums = @($release.assets | Where-Object { $_.name -ceq 'SHA256SUMS.txt' })
        Assert ($sums.Count -eq 1) 'one published baseline checksum asset exists'
        $baseUrl = "https://github.com/SeanShaffer88/ytTrayDL/releases/download/v$baselineVersion/"
        Assert ($asset.browser_download_url -ceq ($baseUrl + $asset.name) -and $sums[0].browser_download_url -ceq ($baseUrl + 'SHA256SUMS.txt')) 'baseline download URLs match the selected repository and tag'
        $old = Join-Path $EvidenceRoot $asset.name
        $checksumPath = Join-Path $EvidenceRoot 'baseline-SHA256SUMS.txt'
        Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $old -TimeoutSec 120
        Invoke-WebRequest -Uri $sums[0].browser_download_url -OutFile $checksumPath -TimeoutSec 120
        $expectedHash = Get-PublishedInstallerChecksum -Lines @(Get-Content -LiteralPath $checksumPath) -AssetName $asset.name
        $actualHash = (Get-FileHash -LiteralPath $old -Algorithm SHA256).Hash
        Assert ($actualHash -ceq $expectedHash) 'published baseline installer SHA256 verified'
        $digestProperty = $asset.PSObject.Properties['digest']
        if ($null -ne $digestProperty -and $digestProperty.Value) {
            Assert ($digestProperty.Value.ToLowerInvariant() -ceq ('sha256:' + $actualHash.ToLowerInvariant())) 'GitHub asset digest matches the downloaded baseline'
        }
        Install $old 'baseline-install'
        Check-Registration $baselineVersion
        $oldExeHash = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash
    }

    # These are synthetic state files, consumed by the application's real library.
    $null = New-Item -ItemType Directory -Path $data -Force
    @{schema_version=1;monitoring_enabled=$false;filename_template='field-071-%(id)s.%(ext)s'} | ConvertTo-Json | Set-Content (Join-Path $data 'settings.json') -Encoding utf8NoBOM
    @{entries=@(@{finished_at_unix=1;url='https://example.invalid/field-071';title='field-071-preserved';status='completed';file=$null;error=$null;preset_label='Best quality'})} | ConvertTo-Json -Depth 5 | Set-Content (Join-Path $data 'history.json') -Encoding utf8NoBOM
    [IO.File]::WriteAllText((Join-Path $data 'download-archive.txt'), "generic field-071`n")
    @{schema_version=1;main=@{x=120;y=140;width=800;height=600;dpi=96}} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'window-state.json') -Encoding utf8NoBOM
    @{version=1;items=@((Join-Path $env:TEMP 'field-071-missing.mp3'))} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'player-queue.json') -Encoding utf8NoBOM
    @{version=1;ffplay_path='field-071-player.exe';volume=47;repeat=$true} | ConvertTo-Json -Depth 4 | Set-Content (Join-Path $data 'player-options.json') -Encoding utf8NoBOM
    $hashes = Hash-Data
    Check-Data $hashes
    $settingsPath = Join-Path $data 'settings.json'
    $originalSettings = [IO.File]::ReadAllBytes($settingsPath)
    try {
        [IO.File]::WriteAllText($settingsPath, '{}')
        & $StateProbe --run-owned 30 $StateProbe *> (Join-Path $EvidenceRoot 'state-probe-negative.log')
        Assert ($LASTEXITCODE -eq 101) 'actual state probe rejects a corrupted synthetic sentinel'
    } finally { [IO.File]::WriteAllBytes($settingsPath, $originalSettings) }
    Check-Data $hashes

    if ($Scenario -eq 'previous-stable') {
        $null = New-Item -ItemType Directory -Path (Split-Path $foreign) -Force
        [IO.File]::WriteAllText($foreign, 'user-owned media sentinel')
        [IO.File]::WriteAllText($foreignMenu, 'unrelated Start-menu sentinel')
        $foreignHash = (Get-FileHash -LiteralPath $foreign).Hash
        $foreignMenuHash = (Get-FileHash -LiteralPath $foreignMenu).Hash
    }
    # No --force: an actual previous installation must be recognized in place.
    Install $Candidate 'candidate-install'
    Check-Registration $candidateVersion
    Assert ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -eq (Get-FileHash -LiteralPath $CandidateExe -Algorithm SHA256).Hash) 'installed application matches candidate artifact'
    Assert ((Get-FileHash -LiteralPath $cli -Algorithm SHA256).Hash -eq (Get-FileHash -LiteralPath $CandidateCliExe -Algorithm SHA256).Hash) 'installed CLI matches candidate artifact'
    Assert ((Get-FileHash -LiteralPath (Join-Path $install 'THIRD-PARTY-NOTICES.txt')).Hash -eq (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot '../THIRD-PARTY-NOTICES.txt')).Hash) 'installer contains exact dependency notices'
    Assert (!(Test-Path -LiteralPath (Join-Path $install 'portable.txt'))) 'installed application does not contain the portable marker'
    Assert ((Get-Item -LiteralPath $exe).VersionInfo.ProductVersion.Trim() -eq $candidateVersion) 'installed application product version'
    Assert ((Get-FileHash -LiteralPath $uninstaller -Algorithm SHA256).Hash -eq (Get-FileHash -LiteralPath $Candidate -Algorithm SHA256).Hash) 'installed uninstaller retains the packed candidate project identity'
    $cliHelp = & $cli --help | ConvertFrom-Json
    Assert ($LASTEXITCODE -eq 0 -and $cliHelp.ok -and $cliHelp.result.usage -like '*plan*') 'installed CLI answers without launching the tray'
    if ($Scenario -eq 'previous-stable') {
        Assert ($oldExeHash -ne (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash) 'upgrade replaced the published baseline executable'
    } else {
        $null = New-Item -ItemType Directory -Path (Split-Path $foreign) -Force
        [IO.File]::WriteAllText($foreign, 'user-owned media sentinel')
        [IO.File]::WriteAllText($foreignMenu, 'unrelated Start-menu sentinel')
        $foreignHash = (Get-FileHash -LiteralPath $foreign).Hash
        $foreignMenuHash = (Get-FileHash -LiteralPath $foreignMenu).Hash
    }
    Check-Data $hashes
    Check-Unrelated $foreignHash $foreignMenuHash $siblingShortcutHash

    # Negative controls exercise the actual installed uninstaller. A corrupt
    # record or a junction escaping the install folder must fail before removal.
    $originalRecord = [IO.File]::ReadAllBytes($recordPath)
    try {
        [IO.File]::WriteAllText($recordPath, '{}')
        Run-Phase $uninstaller @('--uninstall','--silent','--log',(Join-Path $EvidenceRoot 'invalid-record.log')) 'invalid-record' 1
        Assert ((Test-Path -LiteralPath $exe) -and (Test-Path -LiteralPath $key)) 'invalid record did not remove application or registration'
    } finally { [IO.File]::WriteAllBytes($recordPath, $originalRecord) }
    $outside = Join-Path $EvidenceRoot 'junction-target'
    $null = New-Item -ItemType Directory -Path $outside
    [IO.File]::WriteAllText((Join-Path $outside 'victim.txt'), 'outside synthetic sentinel')
    $junction = Join-Path $install 'field-junction'
    try {
        $null = New-Item -ItemType Junction -Path $junction -Target $outside
        $modified = Get-Content -LiteralPath $recordPath -Raw | ConvertFrom-Json
        $modified.files = @($modified.files) + @('field-junction/victim.txt')
        $modified | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath $recordPath -Encoding utf8NoBOM
        Run-Phase $uninstaller @('--uninstall','--silent','--log',(Join-Path $EvidenceRoot 'junction-record.log')) 'junction-record' 1
        Assert ((Test-Path -LiteralPath $exe) -and (Test-Path -LiteralPath $key)) 'junction record did not remove application or registration'
        Assert ([IO.File]::ReadAllText((Join-Path $outside 'victim.txt')) -ceq 'outside synthetic sentinel') 'junction target remains unchanged'
    } finally {
        [IO.File]::WriteAllBytes($recordPath, $originalRecord)
        if (Test-Path -LiteralPath $junction) { [IO.Directory]::Delete($junction) }
    }

    Run-Phase $uninstaller @('--uninstall','--silent','--log',(Join-Path $EvidenceRoot 'uninstall.log')) 'uninstall'
    Check-Uninstalled
    Check-Data $hashes
    Check-Unrelated $foreignHash $foreignMenuHash $siblingShortcutHash

    if ($Scenario -eq 'clean') {
        # The retained foreign media makes the now-unregistered directory
        # foreign. Verify refusal, then explicitly consent to the reinstall.
        Install $Candidate 'foreign-reinstall-refused' -ExpectedExit 1
        Assert (!(Test-Path -LiteralPath $exe) -and !(Test-Path -LiteralPath $key)) 'foreign-directory refusal made no application changes'
        Check-Unrelated $foreignHash $foreignMenuHash $siblingShortcutHash
        Install $Candidate 'after-uninstall-reinstall' -Force
        Check-Registration $candidateVersion
        Assert ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -eq (Get-FileHash -LiteralPath $CandidateExe -Algorithm SHA256).Hash) 'explicit reinstall restores candidate executable'
        Check-Data $hashes
        Check-Unrelated $foreignHash $foreignMenuHash $siblingShortcutHash
        Run-Phase $uninstaller @('--uninstall','--silent','--log',(Join-Path $EvidenceRoot 'reinstall-uninstall.log')) 'reinstall-uninstall'
        Check-Uninstalled
        Check-Data $hashes
        Check-Unrelated $foreignHash $foreignMenuHash $siblingShortcutHash
    }
    $passed = $true
} finally {
    @{scenario=$Scenario; baselineVersion=$baselineVersion; baselineAsset=$baselineAsset; candidateVersion=$candidateVersion; passed=$passed; commit=$env:GITHUB_SHA; os=[Environment]::OSVersion.VersionString; runner=$env:RUNNER_ENVIRONMENT; events=$events.ToArray(); startupExecution='Not exercised; registry command only'; gui='Not exercised in headless installer job'; uninstallerSelfRemoval='May leave a retired copy when Windows cannot schedule deletion'} | ConvertTo-Json -Depth 10 | Set-Content (Join-Path $EvidenceRoot 'evidence.json') -Encoding utf8NoBOM
}
