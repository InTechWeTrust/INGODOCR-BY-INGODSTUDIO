# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Draws INGODOCR's icon as icons\source.png: GODO, the mascot from the INGOD Studio logo (assets\brand\godo-mark.png),
# on the logo's cream on a rounded square. Then `cargo tauri icon src-tauri\icons\source.png` makes every size and
# writes the Android ones into src-tauri\gen\android; set ic_launcher_background.xml there to #FCEFDC (the cream).
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
$out = Join-Path $root 'src-tauri\icons\source.png'
$mark = [System.Drawing.Image]::FromFile((Join-Path $root 'assets\brand\godo-mark.png'))
$n = 1024
$bmp = New-Object System.Drawing.Bitmap $n, $n
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = 'AntiAlias'
$g.InterpolationMode = 'HighQualityBicubic'
$g.PixelOffsetMode = 'HighQuality'
$g.Clear([System.Drawing.Color]::Transparent)
$p = New-Object System.Drawing.Drawing2D.GraphicsPath
$x = 40; $w = 944; $r = 210
$p.AddArc($x, $x, 2*$r, 2*$r, 180, 90); $p.AddArc($x+$w-2*$r, $x, 2*$r, 2*$r, 270, 90)
$p.AddArc($x+$w-2*$r, $x+$w-2*$r, 2*$r, 2*$r, 0, 90); $p.AddArc($x, $x+$w-2*$r, 2*$r, 2*$r, 90, 90)
$p.CloseFigure()
$cream = [System.Drawing.Color]::FromArgb(255, 252, 239, 220)   # the logo's background, #FCEFDC
$g.FillPath((New-Object System.Drawing.SolidBrush $cream), $p)
# GODO fills 60 % of the height (inside Android's adaptive-icon safe zone), centred
$h = 0.60 * $n
$mw = $h * $mark.Width / $mark.Height
$g.DrawImage($mark, [single](($n - $mw) / 2), [single](($n - $h) / 2), [single]$mw, [single]$h)
$bmp.Save($out, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $mark.Dispose()
"wrote $out"
