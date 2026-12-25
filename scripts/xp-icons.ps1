# Renders assets/xp/icons.svg (the pause screen's icons, our own drawings) to assets/xp/icons.png, 128 px a cell.
# Needs Edge (headless), as make-icons.ps1 does.
#   powershell -ExecutionPolicy Bypass -File scripts\xp-icons.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$svg = Join-Path $root "assets\xp\icons.svg"
$out = Join-Path $root "assets\xp\icons.png"
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
if (-not (Test-Path $edge)) { $edge = "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe" }
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("minecart-xp-" + [guid]::NewGuid())
New-Item -ItemType Directory -Force $tmp | Out-Null
$html = Join-Path $tmp "page.html"
$uri = ([Uri]$svg).AbsoluteUri
"<!DOCTYPE html><html><body style='margin:0;background:transparent'><img src='$uri' width='1024' height='384' style='display:block'></body></html>" |
    Out-File -Encoding ascii $html
if (Test-Path $out) { Remove-Item $out }
$ErrorActionPreference = "Continue"
& $edge --headless=new --disable-gpu --hide-scrollbars --allow-file-access-from-files `
    --user-data-dir="$tmp\profile" --default-background-color=00000000 `
    --window-size="1024,384" --screenshot="$out" ([Uri]$html).AbsoluteUri 2>&1 | Out-Null
$i = 0
while (-not (Test-Path $out) -and $i -lt 100) { Start-Sleep -Milliseconds 100; $i++ }
if (-not (Test-Path $out)) { throw "Edge did not render $svg" }
Start-Sleep -Milliseconds 300
Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
Get-Item $out | Select-Object Name, Length
