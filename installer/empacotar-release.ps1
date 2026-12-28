$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$Exe = Join-Path $Root "target\release\aegis-browser.exe"
$Icon = Join-Path $Root "assets\aegis.ico"
$DistDir = Join-Path $Root "dist\AegisBrowser-v1.4"
$ZipPath = Join-Path $Root "dist\AegisBrowser-v1.4-Windows-x64.zip"

if (-not (Test-Path $Exe)) {
    throw "Compile primeiro com .\build-release.ps1"
}

if (Test-Path $DistDir) { Remove-Item $DistDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

Copy-Item $Exe -Destination $DistDir -Force
Copy-Item $Icon -Destination $DistDir -Force
Copy-Item (Join-Path $PSScriptRoot "Instalar-Aegis.bat") -Destination $DistDir -Force
Copy-Item (Join-Path $PSScriptRoot "Instalar-Aegis.ps1") -Destination $DistDir -Force
Copy-Item (Join-Path $PSScriptRoot "Desinstalar-Aegis.ps1") -Destination $DistDir -Force

if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($DistDir, $ZipPath)

$mb = [math]::Round((Get-Item $ZipPath).Length / 1MB, 2)
Write-Host "Pacote pronto para distribuicao: $ZipPath ($mb MB)" -ForegroundColor Green
