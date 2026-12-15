# Build the release exe and zip it with the player notes into dist\.
#   .\scripts\package.ps1            -> dist\runaway-minecart-<version>-windows-x64.zip
param([string]$Version = "")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
if ($Version -eq "") {
    $Version = (Select-String -Path "Cargo.toml" -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value
}
cargo build --release -p minecart
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
$name = "runaway-minecart-$Version-windows-x64"
$stage = Join-Path $root "dist\$name"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path (Join-Path $stage "assets") | Out-Null
Copy-Item "target\release\minecart.exe" $stage
Copy-Item "assets\gamepad_mappings.txt" (Join-Path $stage "assets")
Copy-Item "LICENSE" $stage
Copy-Item "scripts\README-players.txt" (Join-Path $stage "README.txt")
$zip = Join-Path $root "dist\$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path "$stage\*" -DestinationPath $zip
Write-Host "wrote $zip"
