# Build release package: MonsterBrowser.exe + NOTICES.txt + optional installer
# Usage: .\scripts\build-release.ps1 [-Installer]
param([switch]$Installer)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent

Push-Location $root
try {
    Write-Host "==> cargo build --release" -ForegroundColor Cyan
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "Build failed" }

    $exe = "$root\target\release\MonsterBrowser.exe"
    if (-not (Test-Path $exe)) { throw "Binary not found: $exe" }

    $dist = "$root\dist"
    New-Item -ItemType Directory -Force -Path $dist | Out-Null

    Copy-Item $exe              "$dist\MonsterBrowser.exe" -Force
    Copy-Item "$root\NOTICES.txt" "$dist\NOTICES.txt"     -Force

    $sizeMB = [math]::Round((Get-Item "$dist\MonsterBrowser.exe").Length / 1MB, 2)
    Write-Host "==> dist\MonsterBrowser.exe  ($sizeMB MB)" -ForegroundColor Green
    Write-Host "==> dist\NOTICES.txt" -ForegroundColor Green

    if ($Installer) {
        $makensis = Get-Command makensis -ErrorAction SilentlyContinue
        if (-not $makensis) {
            Write-Warning "makensis not found in PATH -- skipping installer build."
            Write-Warning "Install NSIS from https://nsis.sourceforge.io/ and re-run with -Installer."
        } else {
            Write-Host "==> makensis installer\MonsterBrowser.nsi" -ForegroundColor Cyan
            & makensis "$root\installer\MonsterBrowser.nsi"
            if ($LASTEXITCODE -ne 0) { throw "NSIS build failed" }
            $setupSize = [math]::Round((Get-Item "$dist\MonsterBrowserSetup.exe").Length / 1MB, 2)
            Write-Host "==> dist\MonsterBrowserSetup.exe  ($setupSize MB)" -ForegroundColor Green
        }
    }

    Write-Host "`nRelease package ready in .\dist" -ForegroundColor Green
} finally {
    Pop-Location
}
