# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Draws INGODOCR's icon (a page with text lines and a scan bar on the brand blue) as icons\source.png;
# then `cargo tauri icon src-tauri\icons\source.png` makes every size.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
$out = Join-Path $root 'src-tauri\icons\source.png'
New-Item -ItemType Directory -Force (Split-Path $out) | Out-Null
$n = 1024
$bmp = New-Object System.Drawing.Bitmap $n, $n
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'
$g.Clear([System.Drawing.Color]::Transparent)
function RoundRect($x, $y, $w, $h, $r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $p.AddArc($x, $y, 2*$r, 2*$r, 180, 90); $p.AddArc($x+$w-2*$r, $y, 2*$r, 2*$r, 270, 90)
    $p.AddArc($x+$w-2*$r, $y+$h-2*$r, 2*$r, 2*$r, 0, 90); $p.AddArc($x, $y+$h-2*$r, 2*$r, 2*$r, 90, 90)
    $p.CloseFigure(); $p
}
$blue = [System.Drawing.Color]::FromArgb(255, 37, 99, 235)
$g.FillPath((New-Object System.Drawing.SolidBrush $blue), (RoundRect 40 40 944 944 210))
$g.FillPath([System.Drawing.Brushes]::White, (RoundRect 262 170 500 684 56))
$ink = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 15, 27, 45))
foreach ($i in 0..5) {
    $w = @(380, 330, 380, 280, 360, 220)[$i]
    $g.FillPath($ink, (RoundRect 322 (262 + $i * 92) $w 40 20))
}
$scan = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(235, 18, 135, 90))
$g.FillPath($scan, (RoundRect 190 500 644 46 23))
$bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
"wrote $out"
