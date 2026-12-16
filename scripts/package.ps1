# Build the release exe and zip it with the player notes into dist\.
#   .\scripts\package.ps1 [-Version vX.Y.Z]   -> dist\runaway-minecart-windows-x64.zip
# The zip name carries no version, so the site can link releases/latest/download/<name>;
# the version goes into the README's first line. scripts/package-macos.sh is the Mac twin.
param([string]$Version = "")
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
if ($Version -eq "") {
    $Version = "v" + (Select-String -Path "Cargo.toml" -Pattern '^version = "(.*)"' | Select-Object -First 1).Matches[0].Groups[1].Value
}
cargo build --release -p minecart
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
$name = "runaway-minecart-windows-x64"
$stage = Join-Path $root "dist\$name"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force -Path (Join-Path $stage "assets") | Out-Null
Copy-Item "target\release\minecart.exe" $stage
Copy-Item "assets\gamepad_mappings.txt" (Join-Path $stage "assets")
Copy-Item "LICENSE" $stage
$readme = Get-Content "scripts\README-players.txt"
$readme[0] = "$($readme[0]) $Version"
Set-Content -Path (Join-Path $stage "README.txt") -Value $readme
$zip = Join-Path $root "dist\$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path "$stage\*" -DestinationPath $zip
Write-Host "wrote $zip"
