$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
$CargoToml = Get-Content (Join-Path $Root "Cargo.toml") -Raw
$Ver = if ($CargoToml -match 'version\s*=\s*"([^"]+)"') { $Matches[1] } else { "1.4.1" }
$Exe = Join-Path $Root "target\release\aegis-browser.exe"
$Icon = Join-Path $Root "assets\aegis.ico"
$DistDir = Join-Path $Root "dist\AegisBrowser-v$Ver"
$ZipPath = Join-Path $Root "dist\AegisBrowser-v$Ver-Windows-x64.zip"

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
Write-Host "Pacote portatil pronto: $ZipPath ($mb MB)" -ForegroundColor Green

$SetupDir = Join-Path $PSScriptRoot "setup-app"
if (Test-Path (Join-Path $SetupDir "Cargo.toml")) {
    Push-Location $SetupDir
    try {
        cargo build --release --offline
        if ($LASTEXITCODE -eq 0) {
            $SetupOut = Join-Path $Root "dist\AegisBrowser-WindowsSetup-v$Ver.exe"
            Copy-Item (Join-Path $SetupDir "target\release\aegis-setup.exe") -Destination $SetupOut -Force
            $smb = [math]::Round((Get-Item $SetupOut).Length / 1MB, 2)
            Write-Host "Instalador padrao pronto: $SetupOut ($smb MB)" -ForegroundColor Green
        }
    } finally {
        Pop-Location
    }
}
