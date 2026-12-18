# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Puts what the installer carries into resources\ (git-ignored): PDFium (tools\fetch-pdfium.ps1). No model: INGODOCR
# ships none; people download the models from their owners' pages into the Models folder (README, Models).
#   .\tools\stage-resources.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
if (-not (Test-Path (Join-Path $root 'resources\pdfium\pdfium.dll'))) { & (Join-Path $PSScriptRoot 'fetch-pdfium.ps1') }
Get-ChildItem -Recurse (Join-Path $root 'resources') -File | Select-Object FullName, Length
