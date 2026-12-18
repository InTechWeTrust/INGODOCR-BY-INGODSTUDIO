# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Puts the native libraries the Android app carries into resources\android\jniLibs\<abi> (git-ignored), which
# src-tauri\gen\android\app\build.gradle.kts packs into the APK:
#   libpdfium.so      PDFium (bblanchon/pdfium-binaries, BSD-3-Clause / Apache-2.0), pinned release and SHA-256
#   libc++_shared.so  the C++ runtime from the Android NDK (ONNX Runtime needs it)
# and their licence texts into resources\android\assets\licenses (the APK's assets/licenses).
# No model goes into the APK: people download the models from their owners' pages and add them in the app.
#   .\tools\stage-android.ps1
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$tag = 'chromium/8206'
$abis = @(
    @{ abi = 'arm64-v8a'; file = 'pdfium-android-arm64.tgz'; sha = 'd8112248d71d55a8a6d95377ae3fb9a683fdc795f29577d41c11fc6d9646ff9f'; ndk = 'aarch64-linux-android' },
    @{ abi = 'x86_64'; file = 'pdfium-android-x64.tgz'; sha = '19d6d72a623590912d43ffddbdc07fc34904d91932c143f2b7829b182a2b9ce0'; ndk = 'x86_64-linux-android' }
)
$root = Split-Path $PSScriptRoot -Parent
$ndkHome = if ($env:NDK_HOME) { $env:NDK_HOME } else { 'D:\Programs\Android\sdk\ndk\27.3.13750724' }
$sysroot = Join-Path $ndkHome 'toolchains\llvm\prebuilt\windows-x86_64\sysroot\usr\lib'
if (-not (Test-Path $sysroot)) { throw "Android NDK not found at $ndkHome; run .\tools\android-setup.ps1 -Packages or set NDK_HOME" }
$tmp = 'D:\Tmp\INGODOCR\pdfium'
New-Item -ItemType Directory -Force $tmp | Out-Null
foreach ($a in $abis) {
    $dest = Join-Path $root "resources\android\jniLibs\$($a.abi)"
    New-Item -ItemType Directory -Force $dest | Out-Null
    $file = Join-Path $tmp $a.file
    if (-not (Test-Path $file)) {
        Invoke-WebRequest "https://github.com/bblanchon/pdfium-binaries/releases/download/$tag/$($a.file)" -OutFile $file -UseBasicParsing
    }
    $got = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
    if ($got -ne $a.sha) { Remove-Item $file; throw "$($a.file) SHA-256 $got does not match the pinned value" }
    $x = Join-Path $tmp "x-$($a.abi)"
    if (Test-Path $x) { Remove-Item -Recurse -Force $x }
    New-Item -ItemType Directory $x | Out-Null
    & "$env:SystemRoot\System32\tar.exe" -xzf $file -C $x
    Copy-Item (Join-Path $x 'lib\libpdfium.so') $dest -Force
    Copy-Item (Join-Path $sysroot "$($a.ndk)\libc++_shared.so") $dest -Force
    $lic = Join-Path $root 'resources\android\assets\licenses'
    New-Item -ItemType Directory -Force $lic | Out-Null
    Copy-Item (Join-Path $x 'LICENSE') (Join-Path $lic 'LICENSE-pdfium.txt') -Force
    Get-ChildItem (Join-Path $x 'licenses') -ErrorAction SilentlyContinue | ForEach-Object { Copy-Item $_.FullName (Join-Path $lic ("LICENSE-pdfium-" + $_.Name)) -Force }
}
$lic = Join-Path $root 'resources\android\assets\licenses'
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $lic 'LICENSE-INGODOCR.txt') -Force
Copy-Item (Join-Path $root 'THIRD_PARTY_NOTICES.md') $lic -Force
Get-ChildItem (Join-Path $root 'third-party') -File | ForEach-Object { Copy-Item $_.FullName $lic -Force }  # Apache-2.0, OpenThai NOTICE, ONNX Runtime MIT
Get-ChildItem (Join-Path $root 'ui\fonts') -Filter 'OFL-*.txt' | ForEach-Object { Copy-Item $_.FullName $lic -Force }
$llvm = Join-Path $ndkHome 'toolchains\llvm\prebuilt\windows-x86_64\NOTICE'
if (Test-Path $llvm) { Copy-Item $llvm (Join-Path $lic 'NOTICE-android-ndk-llvm.txt') -Force }
Get-ChildItem -Recurse (Join-Path $root 'resources\android') -File | Select-Object FullName, Length
