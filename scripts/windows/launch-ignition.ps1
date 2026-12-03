# Launch Ignition, rebuilding and reinstalling first so the click always runs
# the newest code. Intended target for the desktop shortcut.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File launch-ignition.ps1
#
# Adds -NoBuild to skip the rebuild (useful when offline).
param(
    [switch]$NoBuild,
    [string]$RepoRoot = ""
)

$ErrorActionPreference = "Stop"

$visibleName = "Ignition"
$binName     = "ignition"
$exeName     = "ignition.exe"
$installDir  = Join-Path $env:LOCALAPPDATA $visibleName
$installed   = Join-Path $installDir $exeName
$logFile     = Join-Path $installDir "launch.log"

function Write-Log([string]$Message) {
    $line = "{0}  {1}" -f (Get-Date -Format "yyyy-MM-dd HH:mm:ss"), $Message
    New-Item -ItemType Directory -Force -Path $installDir | Out-Null
    Add-Content -LiteralPath $logFile -Value $line
    Write-Output $line
}

# The shortcut passes no arguments, so the repo is found next to this script,
# then by the usual development location.
if (-not $RepoRoot) {
    $RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..") -ErrorAction SilentlyContinue
    if (-not $RepoRoot) { $RepoRoot = "D:\Ignition\repo" }
}
$targetDir = "D:\cargo-targets\ignition"

function Start-Ignition {
    if (-not (Test-Path $installed)) {
        throw "Missing $installed. Build with: cargo build --release -p termy --bin $binName"
    }
    Start-Process -FilePath $installed -WorkingDirectory $installDir | Out-Null
}

$built = $null
if (-not $NoBuild) {
    $sw = [Diagnostics.Stopwatch]::StartNew()
    Push-Location $RepoRoot
    # Cargo writes progress and warnings to stderr, and "Stop" would turn the
    # first warning into a terminating error. Native exit codes are the real
    # signal here, so relax the preference around the call only.
    $previous = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        # An incremental build is seconds; a code change is the only slow case,
        # and that is exactly when a rebuild is wanted.
        $output = & cargo build --release --target-dir $targetDir -p termy --bin $binName 2>&1
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previous
        Pop-Location
    }
    $sw.Stop()
    if ($code -ne 0) {
        # Never launch a stale binary silently: log why, then use the last good
        # build so the click still opens the app.
        $output | Select-Object -Last 20 | ForEach-Object { Write-Log "build: $_" }
        Write-Log "build failed (exit $code) after $([math]::Round($sw.Elapsed.TotalSeconds,1))s; launching the last good build"
    } else {
        $built = Join-Path $targetDir "release\$exeName"
        Write-Log "build ok in $([math]::Round($sw.Elapsed.TotalSeconds,1))s"
    }
}

# Reinstall when the fresh build differs from what is installed. A hash check
# keeps an unchanged build from rewriting the file on every click.
if ($built -and (Test-Path $built)) {
    $same = (Test-Path $installed) -and
            ((Get-FileHash -Algorithm SHA256 $built).Hash -eq (Get-FileHash -Algorithm SHA256 $installed).Hash)
    if ($same) {
        Write-Log "installed copy already current"
    } else {
        New-Item -ItemType Directory -Force -Path $installDir | Out-Null
        if (Test-Path $installed) {
            $stamp = Get-Date -Format "yyyyMMdd-HHmmss"
            Copy-Item -Force $installed "$installed.$stamp.bak"
            # Keep only the two newest backups so the folder does not grow forever.
            Get-ChildItem -LiteralPath $installDir -Filter "$exeName.*.bak" -File |
                Sort-Object LastWriteTime -Descending |
                Select-Object -Skip 2 |
                ForEach-Object { Remove-Item -LiteralPath $_.FullName -Force }
        }
        Copy-Item -Force $built $installed
        Write-Log "installed new build"
    }
}

Start-Ignition
Write-Log "launched"
