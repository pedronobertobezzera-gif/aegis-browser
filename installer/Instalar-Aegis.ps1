$ErrorActionPreference = "Stop"

$AppName = "Aegis Browser"
$AppVersion = "1.4.0"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\AegisBrowser"
$ExeDest = Join-Path $InstallDir "aegis-browser.exe"
$IconDest = Join-Path $InstallDir "aegis.ico"
$UninstDest = Join-Path $InstallDir "Desinstalar-Aegis.ps1"

# Localiza aegis-browser.exe ao lado do instalador ou em ..\target\release\
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ExeSrc = Join-Path $ScriptDir "aegis-browser.exe"
if (-not (Test-Path $ExeSrc)) {
    $ExeSrc = Join-Path (Split-Path -Parent $ScriptDir) "target\release\aegis-browser.exe"
}
$IconSrc = Join-Path $ScriptDir "aegis.ico"
if (-not (Test-Path $IconSrc)) {
    $IconSrc = Join-Path (Split-Path -Parent $ScriptDir) "assets\aegis.ico"
}
$UninstSrc = Join-Path $ScriptDir "Desinstalar-Aegis.ps1"

if (-not (Test-Path $ExeSrc)) {
    throw "Executavel aegis-browser.exe nao encontrado."
}

Write-Host "Instalando $AppName $AppVersion..." -ForegroundColor Cyan

# Fecha instancia aberta se houver
Get-Process -Name "aegis-browser" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 300

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
Copy-Item -Path $ExeSrc -Destination $ExeDest -Force
if (Test-Path $IconSrc) {
    Copy-Item -Path $IconSrc -Destination $IconDest -Force
}
if (Test-Path $UninstSrc) {
    Copy-Item -Path $UninstSrc -Destination $UninstDest -Force
}

# Cria atalhos na Area de Trabalho e Menu Iniciar
$WshShell = New-Object -ComObject WScript.Shell
$DesktopLnk = Join-Path ([Environment]::GetFolderPath("Desktop")) "$AppName.lnk"
$StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$StartMenuLnk = Join-Path $StartMenuDir "$AppName.lnk"

foreach ($lnkPath in @($DesktopLnk, $StartMenuLnk)) {
    $sc = $WshShell.CreateShortcut($lnkPath)
    $sc.TargetPath = $ExeDest
    $sc.WorkingDirectory = $InstallDir
    $sc.Description = "Navegador leve em Rust com AdBlock embutido"
    if (Test-Path $IconDest) {
        $sc.IconLocation = "$IconDest,0"
    } else {
        $sc.IconLocation = "$ExeDest,0"
    }
    $sc.Save()
}

# Registra Aegis Browser na lista de Aplicativos Padrao do Windows (HKCU, sem precisar de Admin)
$ProgId = "AegisBrowserHTML"
$CapKey = "HKCU:\Software\Clients\StartMenuInternet\AegisBrowser\Capabilities"

New-Item -Path "HKCU:\Software\Classes\$ProgId\DefaultIcon" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$ProgId" -Name "(Default)" -Value "Aegis Browser Document"
Set-ItemProperty -Path "HKCU:\Software\Classes\$ProgId\DefaultIcon" -Name "(Default)" -Value "`"$ExeDest`",0"
New-Item -Path "HKCU:\Software\Classes\$ProgId\shell\open\command" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\$ProgId\shell\open\command" -Name "(Default)" -Value "`"$ExeDest`" `"%1`""

New-Item -Path "$CapKey\URLAssociations" -Force | Out-Null
New-Item -Path "$CapKey\FileAssociations" -Force | Out-Null
Set-ItemProperty -Path $CapKey -Name "ApplicationName" -Value $AppName
Set-ItemProperty -Path $CapKey -Name "ApplicationDescription" -Value "Navegador leve em Rust com AdBlock embutido e downloads rapidos"
Set-ItemProperty -Path "$CapKey\URLAssociations" -Name "http" -Value $ProgId
Set-ItemProperty -Path "$CapKey\URLAssociations" -Name "https" -Value $ProgId
Set-ItemProperty -Path "$CapKey\FileAssociations" -Name ".htm" -Value $ProgId
Set-ItemProperty -Path "$CapKey\FileAssociations" -Name ".html" -Value $ProgId

New-Item -Path "HKCU:\Software\RegisteredApplications" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\RegisteredApplications" -Name "AegisBrowser" -Value "Software\Clients\StartMenuInternet\AegisBrowser\Capabilities"

# Registra Desinstalador em Aplicativos Instalados do Windows
$UninstReg = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\AegisBrowser"
New-Item -Path $UninstReg -Force | Out-Null
Set-ItemProperty -Path $UninstReg -Name "DisplayName" -Value $AppName
Set-ItemProperty -Path $UninstReg -Name "DisplayVersion" -Value $AppVersion
Set-ItemProperty -Path $UninstReg -Name "Publisher" -Value "Aegis Browser"
Set-ItemProperty -Path $UninstReg -Name "DisplayIcon" -Value $ExeDest
Set-ItemProperty -Path $UninstReg -Name "InstallLocation" -Value $InstallDir
Set-ItemProperty -Path $UninstReg -Name "NoModify" -Value 1 -Type DWord
Set-ItemProperty -Path $UninstReg -Name "NoRepair" -Value 1 -Type DWord
Set-ItemProperty -Path $UninstReg -Name "UninstallString" -Value "powershell.exe -NoProfile -ExecutionPolicy Bypass -File `"$UninstDest`""

Write-Host ""
Write-Host "$AppName instalado com sucesso em $InstallDir" -ForegroundColor Green
Write-Host "Atalhos criados na Area de Trabalho e Menu Iniciar."
Write-Host "Dica: voce pode definir o Aegis como navegador padrao em Configuracoes > Aplicativos > Aplicativos padrao."
Write-Host ""

Start-Process -FilePath $ExeDest
