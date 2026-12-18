# Renders the app icon from assets/icon/cart.svg (48 px and up) and cart-small.svg (16 and 32 px):
#   assets/icon/icon-<size>.png, assets/icon/minecart.ico (Windows exe), assets/icon/minecart.icns (macOS app),
#   site/favicon.ico, site/apple-touch-icon.png.
# Needs only Edge (headless, to rasterize the SVGs) and .NET's System.Drawing (to scale), both on Windows.
#   powershell -ExecutionPolicy Bypass -File scripts\make-icons.ps1
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$icon = Join-Path $root "assets\icon"
$site = Join-Path $root "site"
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
if (-not (Test-Path $edge)) { $edge = "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe" }
$tmp = Join-Path ([IO.Path]::GetTempPath()) ("minecart-icons-" + [guid]::NewGuid())
New-Item -ItemType Directory -Force $tmp | Out-Null

function Render-Svg($svg, $size, $out) {
    # A page holding just the SVG at $size px, screenshotted on a transparent background.
    $uri = ([Uri](Resolve-Path $svg).Path).AbsoluteUri
    $html = Join-Path $tmp ("page-" + $size + ".html")
    "<!DOCTYPE html><html><body style='margin:0;background:transparent'><img src='$uri' width='$size' height='$size' style='display:block'></body></html>" |
        Out-File -Encoding ascii $html
    $pageUri = ([Uri]$html).AbsoluteUri
    # Edge logs noise on stderr, which PowerShell 5.1 would turn into a stop
    $ErrorActionPreference = "Continue"
    & $edge --headless=new --disable-gpu --hide-scrollbars --allow-file-access-from-files `
        --user-data-dir="$tmp\profile" --default-background-color=00000000 `
        --window-size="$size,$size" --screenshot="$out" $pageUri 2>&1 | Out-Null
    $ErrorActionPreference = "Stop"
    $i = 0
    while (-not (Test-Path $out) -and $i -lt 50) { Start-Sleep -Milliseconds 100; $i++ }
    if (-not (Test-Path $out)) { throw "Edge did not render $svg" }
}

function Scale-Png($src, $size, $out) {
    $img = [Drawing.Image]::FromFile($src)
    $bmp = New-Object Drawing.Bitmap $size, $size, ([Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [Drawing.Graphics]::FromImage($bmp)
    $g.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.CompositingQuality = [Drawing.Drawing2D.CompositingQuality]::HighQuality
    $g.Clear([Drawing.Color]::Transparent)
    $g.DrawImage($img, 0, 0, $size, $size)
    $g.Dispose(); $img.Dispose()
    $bmp.Save($out, [Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

$bigMaster = Join-Path $tmp "cart-1024.png"
$smallMaster = Join-Path $tmp "cart-small-512.png"
Render-Svg (Join-Path $icon "cart.svg") 1024 $bigMaster
Render-Svg (Join-Path $icon "cart-small.svg") 512 $smallMaster

$png = @{}
foreach ($s in 16, 32) { $p = Join-Path $icon "icon-$s.png"; Scale-Png $smallMaster $s $p; $png[$s] = $p }
foreach ($s in 48, 64, 128, 180, 256, 512, 1024) { $p = Join-Path $icon "icon-$s.png"; Scale-Png $bigMaster $s $p; $png[$s] = $p }

function Write-Ico($out, $sizes) {
    # ICONDIR, one ICONDIRENTRY per size, then the PNGs (PNG entries: Windows Vista and later).
    $datas = $sizes | ForEach-Object { , [IO.File]::ReadAllBytes($png[$_]) }
    $fs = [IO.File]::Create($out); $w = New-Object IO.BinaryWriter $fs
    $w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$sizes.Count)
    $offset = 6 + 16 * $sizes.Count
    for ($i = 0; $i -lt $sizes.Count; $i++) {
        $s = $sizes[$i]; $d = $datas[$i]
        $dim = if ($s -ge 256) { 0 } else { $s }
        $w.Write([byte]$dim); $w.Write([byte]$dim); $w.Write([byte]0); $w.Write([byte]0)
        $w.Write([uint16]1); $w.Write([uint16]32); $w.Write([uint32]$d.Length); $w.Write([uint32]$offset)
        $offset += $d.Length
    }
    foreach ($d in $datas) { $w.Write($d) }
    $w.Close()
}

function Write-BE32($w, $v) { $b = [BitConverter]::GetBytes([uint32]$v); [Array]::Reverse($b); $w.Write($b) }

function Write-Icns($out, $entries) {
    # 'icns', total length, then (type, length, PNG) per entry; lengths big-endian and inclusive.
    $parts = $entries | ForEach-Object { , @($_[0], [IO.File]::ReadAllBytes($png[$_[1]])) }
    $total = 8; foreach ($p in $parts) { $total += 8 + $p[1].Length }
    $fs = [IO.File]::Create($out); $w = New-Object IO.BinaryWriter $fs
    $w.Write([Text.Encoding]::ASCII.GetBytes("icns")); Write-BE32 $w $total
    foreach ($p in $parts) {
        $w.Write([Text.Encoding]::ASCII.GetBytes($p[0])); Write-BE32 $w (8 + $p[1].Length); $w.Write($p[1])
    }
    $w.Close()
}

Write-Ico (Join-Path $icon "minecart.ico") @(16, 32, 48, 64, 256)
Write-Ico (Join-Path $site "favicon.ico") @(16, 32, 48)
Copy-Item $png[180] (Join-Path $site "apple-touch-icon.png") -Force
Write-Icns (Join-Path $icon "minecart.icns") @(
    @("ic04", 16), @("ic05", 32), @("ic11", 32), @("ic12", 64), @("ic07", 128),
    @("ic13", 256), @("ic08", 256), @("ic14", 512), @("ic09", 512), @("ic10", 1024))

Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
Get-ChildItem $icon, (Join-Path $site "favicon.ico"), (Join-Path $site "apple-touch-icon.png") -File |
    Select-Object Name, Length | Format-Table -AutoSize
