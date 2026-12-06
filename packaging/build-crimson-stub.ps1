# Build the candidate and release packager from the same pinned source + patch.
# The patch must apply exactly; it is not a replacement downloaded binary.
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Source,
    [Parameter(Mandatory)][string]$Destination
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if (-not $IsWindows) { throw 'CrimsonInstall release stub must be built on Windows.' }
$Source = (Resolve-Path -LiteralPath $Source).Path
$patch = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot 'crimsoninstall-v0.7.1-safety.patch')).Path
$expectedCommit = '37181d9665a143a54c0f52ee88a169f9e7296f57'
$head = (& git -C $Source rev-parse --verify HEAD).Trim()
if ($LASTEXITCODE -ne 0 -or $head -cne $expectedCommit) { throw "Unexpected CrimsonInstall source commit: $head" }
$changes = @(& git -C $Source status --porcelain '--untracked-files=all')
if ($LASTEXITCODE -ne 0 -or $changes.Count -ne 0) { throw 'CrimsonInstall source checkout must be clean.' }
# The checked-in patch has zero context to keep blank diff-context lines out
# of the repository; the exact commit check above is therefore mandatory.
& git -C $Source apply --unidiff-zero --check -- $patch
if ($LASTEXITCODE -ne 0) { throw 'CrimsonInstall safety patch does not apply to the pinned source.' }
& git -C $Source apply --unidiff-zero -- $patch
if ($LASTEXITCODE -ne 0) { throw 'Could not apply CrimsonInstall safety patch.' }

# Match the upstream v0.7.1 release target: GNU builds the stamped Windows
# resource tree with windres. Fail packaging instead of emitting an unstamped
# or untested fallback stub.
Push-Location $Source
try {
    # This is native Windows Clippy, so it also checks the patched Win32 path.
    $logBase = Join-Path ([IO.Path]::GetTempPath()) "crimson-clippy-$([guid]::NewGuid().ToString('N'))"
    $clippyOut = "$logBase.out"
    $clippyErr = "$logBase.err"
    $cargo = (Get-Command cargo -CommandType Application -ErrorAction Stop).Source
    $clippy = Start-Process -FilePath $cargo -ArgumentList 'clippy --locked --all-targets -- -D warnings' -WorkingDirectory $Source -Wait -NoNewWindow -PassThru -RedirectStandardOutput $clippyOut -RedirectStandardError $clippyErr
    $details = (@(Get-Content -LiteralPath $clippyOut -Tail 45) + @(Get-Content -LiteralPath $clippyErr -Tail 45)) -join "`n"
    if ($details) { Write-Host $details }
    if ($clippy.ExitCode -ne 0) {
        $annotation = $details.Replace('%', '%25').Replace("`r", '%0D').Replace("`n", '%0A')
        Write-Host "::error title=CrimsonInstall Windows Clippy::$annotation"
        throw "Patched CrimsonInstall Windows Clippy failed: $($clippy.ExitCode)"
    }
    & cargo test --locked --test yttraydl_uninstall_regressions
    if ($LASTEXITCODE -ne 0) { throw 'CrimsonInstall safety regression tests failed.' }
    & cargo build --release --locked --target x86_64-pc-windows-gnu --bin crimsoninstall
    if ($LASTEXITCODE -ne 0) { throw 'Patched CrimsonInstall release build failed.' }
} finally {
    Pop-Location
}
$built = Join-Path $Source 'target/x86_64-pc-windows-gnu/release/crimsoninstall.exe'
if (-not (Test-Path -LiteralPath $built -PathType Leaf)) { throw 'Expected CrimsonInstall stub was not built.' }
$parent = Split-Path -Parent ([IO.Path]::GetFullPath($Destination))
if (-not (Test-Path -LiteralPath $parent -PathType Container)) { throw 'Stub destination parent does not exist.' }
Copy-Item -LiteralPath $built -Destination $Destination
$stubHash = (Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash
$patchHash = (Get-FileHash -LiteralPath $patch -Algorithm SHA256).Hash
Write-Host "CrimsonInstall source $expectedCommit; patch SHA256 $patchHash; stub SHA256 $stubHash"
