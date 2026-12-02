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

# Run the CrimsonInstall tool and parse its --json output. The tool is
# a GUI-subsystem exe, and capturing its stdout through a PowerShell
# pipe is unreliable: the pipe can close before the JSON is read (that
# is what failed the first v0.15.1 release run — the tool died with
# "failed printing to stdout: The pipe is being closed", the script
# saw empty output and reported a stamp failure). Redirect stdout and
# stderr to files via Start-Process -Wait instead; that also yields
# the tool's real exit code, which a pipe capture of a GUI exe does
# not guarantee.
function Invoke-CrimsonJson([string[]]$Arguments) {
    $tag = [guid]::NewGuid().ToString('N')
    $stdoutPath = Join-Path ([IO.Path]::GetTempPath()) "crimson-$tag.out"
    $stderrPath = Join-Path ([IO.Path]::GetTempPath()) "crimson-$tag.err"
    try {
        $argLine = ($Arguments | ForEach-Object { '"' + $_ + '"' }) -join ' '
        $proc = Start-Process -FilePath $PackTool -ArgumentList $argLine -Wait -PassThru -NoNewWindow -RedirectStandardOutput $stdoutPath -RedirectStandardError $stderrPath
        $raw = Get-Content -LiteralPath $stdoutPath -Raw
        if ($proc.ExitCode -ne 0) {
            $errText = Get-Content -LiteralPath $stderrPath -Raw
            throw "CrimsonInstall $($Arguments[0]) failed (exit $($proc.ExitCode)): $errText $raw"
        }
        if (-not $raw) { throw "CrimsonInstall $($Arguments[0]) produced no output" }
        return ($raw | ConvertFrom-Json)
    } finally {
        Remove-Item -LiteralPath $stdoutPath, $stderrPath -Force -ErrorAction SilentlyContinue
    }
}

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

    $pack = Invoke-CrimsonJson @('pack', '--manifest', $manifest, '--payload', $stage, '--stub', $StubPath, '--out', $outFile, '--version', $Version, '--json')
    if (-not $pack.ok -or -not $pack.stamped.version -or -not $pack.stamped.icon) { throw "Pack did not stamp the project identity (stamped: $($pack.stamped | ConvertTo-Json -Compress))" }

    $inspect = Invoke-CrimsonJson @('inspect', $outFile, '--json')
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
