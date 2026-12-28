$ErrorActionPreference = "SilentlyContinue"

$AppName = "Aegis Browser"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\AegisBrowser"

Write-Host "Removendo $AppName..." -ForegroundColor Yellow

Get-Process -Name "aegis-browser" | Stop-Process -Force
Start-Sleep -Milliseconds 300

Remove-Item (Join-Path ([Environment]::GetFolderPath("Desktop")) "$AppName.lnk") -Force
Remove-Item (Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\$AppName.lnk") -Force

Remove-Item "HKCU:\Software\Classes\AegisBrowserHTML" -Recurse -Force
Remove-Item "HKCU:\Software\Clients\StartMenuInternet\AegisBrowser" -Recurse -Force
Remove-ItemProperty "HKCU:\Software\RegisteredApplications" -Name "AegisBrowser" -Force
Remove-Item "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AegisBrowser" -Recurse -Force

if (Test-Path $InstallDir) {
    Remove-Item $InstallDir -Recurse -Force
}

Write-Host "$AppName desinstalado." -ForegroundColor Green
