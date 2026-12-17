# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Builds the Android app (INGODOCR-android.apk) on Windows.
#   .\tools\build-android.ps1                         # phones (arm64): target\INGODOCR-android.apk
#   .\tools\build-android.ps1 -Abi arm64,x86_64        # phones and the x86_64 emulator in one APK (twice the size)
# Before the first build: .\tools\android-setup.ps1 (and -Packages), .\tools\stage-resources.ps1,
# .\tools\stage-android.ps1.
#
# Tauri links the Rust library into the Android project with a symbolic link, which Windows allows only in
# Developer Mode. Without it Tauri stops after compiling; this script then copies the library itself and runs
# Gradle without Tauri's own Rust step. Release builds are signed with a key from
# src-tauri\gen\android\keystore.properties if there is one (git-ignored), else with the Android debug key
# (fine for installing by hand, not for the Play Store).
[CmdletBinding()]
param(
    [ValidateSet('arm64', 'x86_64')]
    [string[]]$Abi = @('arm64'),
    [string]$Out = ''
)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'D:\Programs\Android\jdk-17' }
if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = 'D:\Programs\Android\sdk' }
if (-not $env:NDK_HOME) { $env:NDK_HOME = Join-Path $env:ANDROID_HOME 'ndk\27.3.13750724' }
$map = @{
    arm64  = @{ tauri = 'aarch64'; triple = 'aarch64-linux-android'; abi = 'arm64-v8a'; task = 'Arm64' }
    x86_64 = @{ tauri = 'x86_64'; triple = 'x86_64-linux-android'; abi = 'x86_64'; task = 'X86_64' }
}
foreach ($f in 'resources\packs\OpenThai2.2-OCR-Text-20261127\det.onnx', 'resources\android\jniLibs\arm64-v8a\libpdfium.so') {
    if (-not (Test-Path (Join-Path $root $f))) { throw "$f is missing: run tools\stage-resources.ps1 and tools\stage-android.ps1 first" }
}
$android = Join-Path $root 'src-tauri\gen\android'
Push-Location (Join-Path $root 'src-tauri')
try {
    foreach ($a in $Abi) {
        $m = $map[$a]
        $lib = Join-Path $root "target\$($m.triple)\release\libingodocr_app.so"
        # Compiles the library (and refreshes the Gradle files Tauri generates); may stop at the symbolic link.
        # (Windows PowerShell treats a native program's stderr as errors: let it through as text)
        $ErrorActionPreference = 'Continue'
        $log = & cargo tauri android build --apk --target $m.tauri --ci 2>&1 | ForEach-Object { "$_" }
        $ErrorActionPreference = 'Stop'
        $log | Out-Host
        if ($log -match 'could not compile|error\[|Failed to run `cargo build`') { throw "the Rust library for $a did not compile" }
        if (-not (Test-Path $lib)) { throw "the Rust library for $a was not built" }
        $jni = Join-Path $android "app\src\main\jniLibs\$($m.abi)"
        New-Item -ItemType Directory -Force $jni | Out-Null
        $dest = Join-Path $jni 'libingodocr_app.so'
        if (Test-Path $dest) { Remove-Item -Force $dest }
        Copy-Item $lib $dest
    }
} finally { Pop-Location }

$abis = ($Abi | ForEach-Object { $map[$_].abi }) -join ','
$arch = ($Abi | ForEach-Object { if ($_ -eq 'arm64') { 'arm64' } else { 'x86_64' } }) -join ','
$targets = ($Abi | ForEach-Object { $map[$_].tauri }) -join ','
$skip = $Abi | ForEach-Object { '-x'; "rustBuild$($map[$_].task)Release" }
Push-Location $android
try {
    & .\gradlew.bat --no-daemon assembleUniversalRelease "-PabiList=$abis" "-ParchList=$arch" "-PtargetList=$targets" @skip
    if ($LASTEXITCODE -ne 0) { throw 'gradle failed' }
} finally { Pop-Location }
$apk = Get-ChildItem (Join-Path $android 'app\build\outputs\apk\universal\release') -Filter '*.apk' | Select-Object -First 1
if (-not $apk) { throw 'no APK was made' }
if (-not $Out) { $Out = Join-Path $root 'target\INGODOCR-android.apk' }
Copy-Item $apk.FullName $Out -Force
Get-Item $Out | Select-Object FullName, Length
