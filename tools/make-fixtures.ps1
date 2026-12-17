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

# 9-12. CJK packs (zh-ja, ko). Expected text for the CER check is in tests\cjk.rs.
$zh = @(
    '本文件用于测试中文识别，包括简体字和数字。',
    '会议时间：2026年12月15日 上午9点30分。',
    '請攜帶身分證明文件，並提前十分鐘到達會場。',
    '联系电话：010-1234-5678，邮箱 info@example.com'
)
$p = New-Page 1600 600
Write-Lines $p[1] $zh 'Microsoft YaHei' 40 80 60 120
Save-Page $p 'cjk_zh.png'

$ja = @(
    'この書類は日本語の文字認識を試すためのものです。',
    'ひらがな、カタカナ、漢字が混ざった文章を読みます。',
    '受付時間は午前9時から午後5時までです。',
    'お問い合わせは03-1234-5678までご連絡ください。'
)
$p = New-Page 1600 600
Write-Lines $p[1] $ja 'Yu Gothic' 40 80 60 120
Save-Page $p 'cjk_ja.png'

# Japanese set vertically (tategaki): columns read top to bottom, right to left
$tate = @('縦書きの文章を読む試験です', '列は右から左へ進みます', '最後の列はここで終わります')
$p = New-Page 900 1100
$fmt = New-Object System.Drawing.StringFormat ([System.Drawing.StringFormatFlags]::DirectionVertical)
$font = New-Object System.Drawing.Font 'Yu Mincho', 52, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
$x = 700
foreach ($col in $tate) { $p[1].DrawString($col, $font, [System.Drawing.Brushes]::Black, [float]$x, [float]60, $fmt); $x -= 200 }
Save-Page $p 'cjk_ja_vertical.png'

$ko = @(
    '이 문서는 한국어 문자 인식을 시험하기 위한 것입니다.',
    '회의는 2026년 12월 15일 오전 9시 30분에 시작합니다.',
    '신분증을 지참하시고 십 분 전까지 도착해 주세요.',
    '문의 전화: 02-1234-5678, 이메일 info@example.com'
)
$p = New-Page 1600 600
Write-Lines $p[1] $ko 'Malgun Gothic' 40 80 60 120
Save-Page $p 'cjk_ko.png'

Get-ChildItem $out -Filter *.png | Select-Object Name, Length
