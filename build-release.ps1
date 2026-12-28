$ErrorActionPreference = "Stop"

$sdk = (Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\Lib" | Sort-Object Name -Descending | Select-Object -First 1).Name
$vcBase = (Get-ChildItem "C:\Program Files\Microsoft Visual Studio\2022\*\VC\Tools\MSVC" -ErrorAction SilentlyContinue | Sort-Object Name -Descending | Select-Object -First 1).FullName

if ($vcBase -and $sdk) {
    $env:PATH = "$vcBase\bin\Hostx64\x64;C:\Program Files (x86)\Windows Kits\10\bin\$sdk\x64;" + $env:PATH
    $env:LIB = "$vcBase\lib\x64;C:\Program Files (x86)\Windows Kits\10\Lib\$sdk\ucrt\x64;C:\Program Files (x86)\Windows Kits\10\Lib\$sdk\um\x64"
    $env:INCLUDE = "$vcBase\include;C:\Program Files (x86)\Windows Kits\10\Include\$sdk\ucrt;C:\Program Files (x86)\Windows Kits\10\Include\$sdk\um;C:\Program Files (x86)\Windows Kits\10\Include\$sdk\shared"
}

cargo build --release --offline
$exe = Join-Path $PSScriptRoot "target\release\aegis-browser.exe"
if (Test-Path $exe) {
    $mb = [math]::Round((Get-Item $exe).Length / 1MB, 2)
    Write-Host "`nBuild concluido com sucesso! Executavel: $exe ($mb MB)" -ForegroundColor Green
}
