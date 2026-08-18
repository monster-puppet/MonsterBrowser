# smoke.ps1 — MonsterBrowser post-build smoke test
# Usage:  .\tests\smoke.ps1            (debug build, default)
#         .\tests\smoke.ps1 -Release   (release build)
# Exit code: 0 = all checks passed, 1 = one or more checks failed.

[CmdletBinding()]
param(
    [switch]$Release
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------
$script:Failures = 0

function Pass([string]$msg) {
    Write-Host "  [PASS] $msg" -ForegroundColor Green
}

function Fail([string]$msg) {
    Write-Host "  [FAIL] $msg" -ForegroundColor Red
    $script:Failures++
}

function Section([string]$title) {
    Write-Host ""
    Write-Host "=== $title ===" -ForegroundColor Cyan
}

# ---------------------------------------------------------------------------
# Resolve paths
# ---------------------------------------------------------------------------
$RepoRoot = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $RepoRoot

$BuildMode   = if ($Release) { "release" } else { "debug" }
$CargoFlags  = if ($Release) { "--release" } else { "" }
$ExePath     = Join-Path $RepoRoot "target\$BuildMode\MonsterBrowser.exe"

# ---------------------------------------------------------------------------
# Step 1: cargo build
# ---------------------------------------------------------------------------
Section "Step 1: Build ($BuildMode)"
Write-Host "Running: cargo build $CargoFlags"

$buildArgs = @("build")
if ($Release) { $buildArgs += "--release" }

$proc = Start-Process -FilePath "cargo" `
    -ArgumentList $buildArgs `
    -WorkingDirectory $RepoRoot `
    -NoNewWindow -Wait -PassThru

if ($proc.ExitCode -eq 0) {
    Pass "cargo build completed with exit code 0"
} else {
    Fail "cargo build failed with exit code $($proc.ExitCode)"
    Write-Host "Build failed — aborting remaining checks." -ForegroundColor Yellow
    exit 1
}

# ---------------------------------------------------------------------------
# Step 2: Verify .exe exists and has size > 1 MB
# ---------------------------------------------------------------------------
Section "Step 2: Binary verification"

if (Test-Path $ExePath) {
    Pass "Executable found: $ExePath"
} else {
    Fail "Executable not found at: $ExePath"
    exit 1
}

$SizeBytes = (Get-Item $ExePath).Length
$SizeMB    = [math]::Round($SizeBytes / 1MB, 2)
Write-Host "  Executable size: $SizeMB MB ($SizeBytes bytes)"

if ($SizeBytes -gt 1MB) {
    Pass "Executable size > 1 MB"
} else {
    Fail "Executable too small: $SizeMB MB (expected > 1 MB)"
}

# ---------------------------------------------------------------------------
# Step 3: Launch, wait 3 seconds, check process is alive, then kill it
# ---------------------------------------------------------------------------
Section "Step 3: Process launch check"

Write-Host "  Launching MonsterBrowser.exe ..."
$appProc = Start-Process -FilePath $ExePath -PassThru -ErrorAction SilentlyContinue

if ($null -eq $appProc) {
    Fail "Could not start MonsterBrowser.exe"
} else {
    Write-Host "  PID $($appProc.Id) started — waiting 3 seconds ..."
    Start-Sleep -Seconds 3

    $appProc.Refresh()
    if (-not $appProc.HasExited) {
        Pass "Process is still alive after 3 seconds (no immediate crash)"
        # Terminate cleanly.
        try {
            $appProc.Kill()
            $appProc.WaitForExit(5000) | Out-Null
            Write-Host "  Process terminated."
        } catch {
            Write-Host "  Note: could not kill process — it may have already exited." -ForegroundColor Yellow
        }
    } else {
        Fail "Process exited within 3 seconds (exit code: $($appProc.ExitCode))"
    }
}

# ---------------------------------------------------------------------------
# Summary
# ---------------------------------------------------------------------------
Section "Summary"

if ($script:Failures -eq 0) {
    Write-Host "All checks PASSED." -ForegroundColor Green
    exit 0
} else {
    Write-Host "$($script:Failures) check(s) FAILED." -ForegroundColor Red
    exit 1
}
