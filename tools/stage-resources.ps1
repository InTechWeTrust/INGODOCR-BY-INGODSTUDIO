# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Puts what the installer carries into resources\ (git-ignored): PDFium (tools\fetch-pdfium.ps1) and the
# OpenThai2.2-OCR-Text model pack (about 8 MB, Apache-2.0, iApp Technology) from INGODOCR_OPENTHAI or the
# machine's model folder.
#   .\tools\stage-resources.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$pack = 'OpenThai2.2-OCR-Text-20261127'
$src = if ($env:INGODOCR_OPENTHAI) { $env:INGODOCR_OPENTHAI } else { "F:\Models\Vision\$pack" }
if (-not (Test-Path (Join-Path $src 'det.onnx'))) { throw "OpenThai pack not found at $src; set INGODOCR_OPENTHAI" }
$dest = Join-Path $root "resources\packs\$pack"
New-Item -ItemType Directory -Force $dest | Out-Null
foreach ($f in 'det.onnx','rec.onnx','rec2.onnx','judge9.onnx','rec_dict.txt','det.yml','config.json','NOTICE') {
    Copy-Item (Join-Path $src $f) $dest -Force
}
if (-not (Test-Path (Join-Path $root 'resources\pdfium\pdfium.dll'))) { & (Join-Path $PSScriptRoot 'fetch-pdfium.ps1') }
Get-ChildItem -Recurse (Join-Path $root 'resources') -File | Select-Object FullName, Length
