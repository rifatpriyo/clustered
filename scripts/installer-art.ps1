# Renders the NSIS installer header (150 x 57) and sidebar (164 x 314) from
# docs/brand/oriole-mark.svg, as the 24-bit BMPs NSIS needs.
#
#   powershell -ExecutionPolicy Bypass -File scripts/installer-art.ps1
#
# Uses Microsoft Edge (installed with Windows) in headless mode to draw the SVG
# and text, and System.Drawing to write the BMP. Nothing is downloaded.

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'src-tauri/icons/installer'
$work = Join-Path ([IO.Path]::GetTempPath()) ('oriole-installer-art-' + [guid]::NewGuid())
New-Item -ItemType Directory -Force $out, $work | Out-Null

$edge = @(
  "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe",
  "$env:ProgramFiles\Microsoft\Edge\Application\msedge.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $edge) { throw 'Microsoft Edge is needed to render the installer art.' }

# The mark's own file paints the eye and wing in the tile colour, which is
# exactly the background here.
$mark = Get-Content -Raw (Join-Path $root 'docs/brand/oriole-mark.svg')
$mark = $mark -replace '<title>.*?</title>', ''

function Render($name, $width, $height, $body) {
  $html = @"
<!doctype html>
<html><head><meta charset="utf-8"><style>
  html, body { margin: 0; width: ${width}px; height: ${height}px; overflow: hidden; background: #1C1916; }
  body { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 14px; }
  svg { display: block; }
  .word { color: #E4DCD0; font: 600 22px 'Segoe UI Variable Display', 'Segoe UI', sans-serif; letter-spacing: -0.02em; }
</style></head><body>$body</body></html>
"@
  $page = Join-Path $work "$name.html"
  $png = Join-Path $work "$name.png"
  Set-Content -Encoding utf8 $page $html
  $edgeData = Join-Path $work "edge-$name"
  # Start-Process keeps Edge's console chatter out of this script's error stream.
  Start-Process -Wait -WindowStyle Hidden -FilePath $edge -ArgumentList @(
    '--headless=new', '--disable-gpu', '--disable-lcd-text', '--hide-scrollbars', '--force-device-scale-factor=1',
    "--user-data-dir=`"$edgeData`"", "--window-size=$width,$height", "--screenshot=`"$png`"",
    ([Uri]$page).AbsoluteUri
  )
  if (-not (Test-Path $png)) { throw "Edge did not render $name." }

  $source = [Drawing.Image]::FromFile($png)
  try {
    $bitmap = New-Object Drawing.Bitmap $width, $height, ([Drawing.Imaging.PixelFormat]::Format24bppRgb)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $graphics.DrawImage($source, 0, 0, $width, $height)
    $graphics.Dispose()
    $bitmap.Save((Join-Path $out "$name.bmp"), [Drawing.Imaging.ImageFormat]::Bmp)
    $bitmap.Dispose()
  } finally {
    $source.Dispose()
  }
}

$sized = { param($height) $mark -replace 'width="16" height="24"', "width=`"$([math]::Round($height * 88 / 132))`" height=`"$height`"" }

Render 'header' 150 57 (& $sized 40)
Render 'sidebar' 164 314 ((& $sized 84) + '<div class="word">Oriole</div>')

Remove-Item -Recurse -Force $work
Get-ChildItem $out -Filter *.bmp | ForEach-Object { "{0}  {1} bytes" -f $_.Name, $_.Length }
