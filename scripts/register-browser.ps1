# Register MonsterBrowser as an OS-level browser for http/https.
# Run this once after building so Windows shows it in "Default apps" and
# opens links from other apps in MonsterBrowser.
#
# Usage:
#   .\scripts\register-browser.ps1               # uses release build
#   .\scripts\register-browser.ps1 -Debug        # uses debug build
#   .\scripts\register-browser.ps1 -Unregister   # removes all entries
param(
    [switch]$Debug,
    [switch]$Unregister
)

$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent

if ($Unregister) {
    Write-Host "Removing MonsterBrowser browser registration..." -ForegroundColor Yellow
    Remove-Item -Path "HKCU:\Software\Classes\MonsterBrowserURL"                         -Recurse -ErrorAction SilentlyContinue
    Remove-Item -Path "HKCU:\Software\Clients\StartMenuInternet\MonsterBrowser"          -Recurse -ErrorAction SilentlyContinue
    Remove-Item -Path "HKCU:\Software\RegisteredApplications\MonsterBrowser"             -ErrorAction SilentlyContinue
    Remove-Item -Path "HKLM:\Software\Classes\MonsterBrowserURL"                         -Recurse -ErrorAction SilentlyContinue
    Remove-Item -Path "HKLM:\Software\Clients\StartMenuInternet\MonsterBrowser"          -Recurse -ErrorAction SilentlyContinue
    Remove-Item -Path "HKLM:\Software\RegisteredApplications\MonsterBrowser"             -ErrorAction SilentlyContinue
    Write-Host "Done. You may need to re-open Default Apps settings." -ForegroundColor Green
    return
}

$profile_dir = if ($Debug) { "debug" } else { "release" }
$exe = "$root\target\$profile_dir\MonsterBrowser.exe"

if (-not (Test-Path $exe)) {
    $build_flag = if ($Debug) { "" } else { "--release" }
    Write-Host "Binary not found — building..." -ForegroundColor Cyan
    Push-Location $root
    cargo build $build_flag.Split()
    Pop-Location
}

if (-not (Test-Path $exe)) {
    Write-Error "Build failed or exe not found at: $exe"
    exit 1
}

Write-Host "Registering: $exe" -ForegroundColor Cyan

# ---------------------------------------------------------------------------
# HKCU registration (no elevation required; works on Windows 10/11)
# ---------------------------------------------------------------------------

# ProgID — maps http/https URLs to the open command
$progid = "HKCU:\Software\Classes\MonsterBrowserURL"
New-Item -Path $progid                              -Force | Out-Null
Set-ItemProperty -Path $progid -Name "(Default)"   -Value "MonsterBrowser URL"
Set-ItemProperty -Path $progid -Name "URL Protocol" -Value ""
New-Item -Path "$progid\DefaultIcon"                -Force | Out-Null
Set-ItemProperty -Path "$progid\DefaultIcon" -Name "(Default)" -Value "`"$exe`",0"
New-Item -Path "$progid\shell\open\command"         -Force | Out-Null
Set-ItemProperty -Path "$progid\shell\open\command" -Name "(Default)" -Value "`"$exe`" `"%1`""

# StartMenuInternet entry — shows in "Choose a browser" list
$smi = "HKCU:\Software\Clients\StartMenuInternet\MonsterBrowser"
New-Item -Path $smi                           -Force | Out-Null
Set-ItemProperty -Path $smi -Name "(Default)" -Value "MonsterBrowser"
New-Item -Path "$smi\DefaultIcon"             -Force | Out-Null
Set-ItemProperty -Path "$smi\DefaultIcon" -Name "(Default)" -Value "`"$exe`",0"
New-Item -Path "$smi\shell\open\command"      -Force | Out-Null
Set-ItemProperty -Path "$smi\shell\open\command" -Name "(Default)" -Value "`"$exe`""

$caps = "$smi\Capabilities"
New-Item -Path $caps                                               -Force | Out-Null
Set-ItemProperty -Path $caps -Name "ApplicationName"              -Value "MonsterBrowser"
Set-ItemProperty -Path $caps -Name "ApplicationDescription"       -Value "A fast, native Windows browser"
New-Item -Path "$caps\URLAssociations"                             -Force | Out-Null
Set-ItemProperty -Path "$caps\URLAssociations" -Name "http"        -Value "MonsterBrowserURL"
Set-ItemProperty -Path "$caps\URLAssociations" -Name "https"       -Value "MonsterBrowserURL"

# RegisteredApplications pointer
$ra = "HKCU:\Software\RegisteredApplications"
New-Item -Path $ra -Force | Out-Null
Set-ItemProperty -Path $ra -Name "MonsterBrowser" -Value "Software\Clients\StartMenuInternet\MonsterBrowser\Capabilities"

Write-Host @"

Registration complete.

To set MonsterBrowser as your default browser:
  Settings > Apps > Default apps > search "MonsterBrowser" > set Browser

To test URL opening immediately:
  Start-Process "https://example.com"   (should open in MonsterBrowser if set as default)
  or:
  & "$exe" "https://example.com"

"@ -ForegroundColor Green
