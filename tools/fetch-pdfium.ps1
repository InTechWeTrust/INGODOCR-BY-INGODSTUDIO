# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Downloads PDFium (bblanchon/pdfium-binaries, BSD-3-Clause / Apache-2.0) into resources\pdfium for the build and
# the installer. Pinned release and SHA-256: a changed file is refused.
#   .\tools\fetch-pdfium.ps1
$ErrorActionPreference = 'Stop'
$tag = 'chromium/8206'
$sha = @{ 'pdfium-win-x64.tgz' = '6b24b1d1247e2471ef90042546ec8500bffc3d6948b03c367bc148e87dd45489' }
$root = Split-Path $PSScriptRoot -Parent
$dest = Join-Path $root 'resources\pdfium'
$tmp = 'D:\Tmp\INGODOCR\pdfium'
New-Item -ItemType Directory -Force $dest, $tmp | Out-Null
foreach ($name in $sha.Keys) {
    $file = Join-Path $tmp $name
    if (-not (Test-Path $file)) {
        Invoke-WebRequest "https://github.com/bblanchon/pdfium-binaries/releases/download/$tag/$name" -OutFile $file -UseBasicParsing
    }
    $got = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
    if ($got -ne $sha[$name]) { Remove-Item $file; throw "$name SHA-256 $got does not match the pinned value" }
    $x = Join-Path $tmp 'x'
    if (Test-Path $x) { Remove-Item -Recurse -Force $x }
    New-Item -ItemType Directory $x | Out-Null
    & "$env:SystemRoot\System32\tar.exe" -xzf $file -C $x
    Copy-Item (Join-Path $x 'bin\pdfium.dll') $dest -Force
    Copy-Item (Join-Path $x 'LICENSE') (Join-Path $dest 'LICENSE-pdfium.txt') -Force
    Get-ChildItem (Join-Path $x 'licenses') -ErrorAction SilentlyContinue | ForEach-Object { Copy-Item $_.FullName (Join-Path $dest ("LICENSE-pdfium-" + $_.Name)) -Force }
}
Get-ChildItem $dest | Select-Object Name, Length
