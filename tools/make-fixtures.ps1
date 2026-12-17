# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Renders the synthetic test pages in tests\fixtures with Windows fonts (no real documents, no one's data).
#   .\tools\make-fixtures.ps1
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$out = Join-Path $PSScriptRoot '..\tests\fixtures'
New-Item -ItemType Directory -Force $out | Out-Null

function New-Page([int]$W, [int]$H, [string]$Back = 'White') {
    $bmp = New-Object System.Drawing.Bitmap $W, $H
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.Clear([System.Drawing.Color]::FromName($Back))
    $g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    return @($bmp, $g)
}

function Write-Lines($g, [string[]]$Lines, [string]$Font, [float]$Size, [float]$X, [float]$Y, [float]$Step, [string]$Color = 'Black') {
    $f = New-Object System.Drawing.Font $Font, $Size, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
    $b = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromName($Color))
    foreach ($line in $Lines) { $g.DrawString($line, $f, $b, $X, $Y); $Y += $Step }
}

function Save-Page($pair, [string]$Name) {
    $pair[1].Dispose()
    $pair[0].Save((Join-Path $out $Name), [System.Drawing.Imaging.ImageFormat]::Png)
    $pair[0].Dispose()
}

$para = @(
    'หนังสือฉบับนี้จัดทำขึ้นเพื่อทดสอบการอ่านตัวอักษรภาษาไทยด้วยเครื่อง',
    'โปรแกรมต้องอ่านสระบน สระล่าง และวรรณยุกต์ได้ครบทุกตัว เช่น น้ำ ผู้ใหญ่ ปั้นจั่น',
    'วันที่ ๑๕ ธันวาคม พ.ศ. ๒๕๖๙ เวลา ๐๙.๓๐ น. ณ ห้องประชุมชั้น ๕',
    'ผู้ขอรับบริการโปรดนำเอกสารมาให้ครบถ้วนก่อนวันนัดหมาย',
    'ราคาสินค้ารวมภาษีมูลค่าเพิ่มแล้ว 1,250.75 บาท',
    'Invoice No. INV-2026-0042 issued to Example Trading Co., Ltd.',
    'ติดต่อสอบถาม โทร 02-123-4567 หรืออีเมล info@example.com'
)

# 1. Plain Thai/English paragraph, Tahoma (looped Thai)
$p = New-Page 1600 900
Write-Lines $p[1] $para 'Tahoma' 34 80 80 90
Save-Page $p 'para_tahoma.png'

# 2. The same in Leelawadee UI (loopless Thai: the rec2 path)
$p = New-Page 1600 900
Write-Lines $p[1] $para 'Leelawadee UI' 36 80 80 90
Save-Page $p 'para_loopless.png'

# 3. A small table: label / quantity / amount
$p = New-Page 1400 700
$rows = @(('รายการ', 'จำนวน', 'ราคา'), ('กระดาษ A4', '2', '240.00'), ('หมึกพิมพ์สีดำ', '1', '1,150.00'),
          ('แฟ้มเอกสาร', '12', '360.00'), ('รวมทั้งสิ้น', '', '1,750.00'))
$y = 60
$pen = New-Object System.Drawing.Pen ([System.Drawing.Color]::Black), 2
foreach ($r in $rows) {
    Write-Lines $p[1] @($r[0]) 'Tahoma' 32 80 $y 0
    Write-Lines $p[1] @($r[1]) 'Tahoma' 32 760 $y 0
    Write-Lines $p[1] @($r[2]) 'Tahoma' 32 1040 $y 0
    $p[1].DrawLine($pen, 60, $y + 62, 1340, $y + 62)
    $y += 110
}
foreach ($x in 60, 720, 1000, 1340) { $p[1].DrawLine($pen, $x, 50, $x, $y - 48) }
Save-Page $p 'table.png'

# 4. Two prose columns (reading order)
$p = New-Page 2000 1500
$left = 1..14 | ForEach-Object { "คอลัมน์ซ้ายบรรทัดที่ $_ เนื้อหาต่อเนื่องจนเต็มความกว้าง" }
$right = 1..14 | ForEach-Object { "คอลัมน์ขวาบรรทัดที่ $_ ข้อความอ่านต่อจากด้านซ้าย" }
Write-Lines $p[1] @('หัวเรื่องของเอกสารสองคอลัมน์') 'Tahoma' 44 600 40 0
Write-Lines $p[1] $left 'Tahoma' 28 60 160 88
Write-Lines $p[1] $right 'Tahoma' 28 1040 160 88
Save-Page $p 'two_columns.png'

# 5. Light text on a dark coloured band (the "flatten" crop path)
$p = New-Page 1600 500 'White'
$p[1].FillRectangle((New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(20, 60, 120))), 0, 0, 1600, 220)
Write-Lines $p[1] @('ประกาศรับสมัครพนักงาน ตำแหน่งเจ้าหน้าที่ธุรการ') 'Tahoma' 44 80 80 0 'White'
Write-Lines $p[1] @('ยื่นใบสมัครได้ตั้งแต่วันนี้ถึง ๓๐ มกราคม ๒๕๗๐') 'Tahoma' 34 80 300 0 'DarkRed'
Save-Page $p 'dark_band.png'

# 6. A page turned 4 degrees (deskew path)
$src = New-Page 1600 900
Write-Lines $src[1] $para 'Tahoma' 34 80 80 90
$src[1].Dispose()
$p = New-Page 1700 1050
$p[1].TranslateTransform(850, 525)
$p[1].RotateTransform(4)
$p[1].DrawImage($src[0], -800, -450)
$src[0].Dispose()
Save-Page $p 'skew4.png'

# 7. One line, tight crop (the whole-image fallback)
$p = New-Page 900 70
Write-Lines $p[1] @('เลขประจำตัวผู้เสียภาษี 0105566012345') 'Tahoma' 34 10 12 0
Save-Page $p 'single_line.png'

# 8. Thai digits five and nine in a typewriter-like face
$p = New-Page 1400 400
Write-Lines $p[1] @('เลขที่ ๙๕๙/๒๕๖๙ ลงวันที่ ๕ กันยายน ๒๕๖๙', 'จำนวนเงิน ๙,๕๐๐ บาท (เก้าพันห้าร้อยบาทถ้วน)') 'Courier New' 34 60 80 110
Save-Page $p 'thai_digits.png'

Get-ChildItem $out -Filter *.png | Select-Object Name, Length
