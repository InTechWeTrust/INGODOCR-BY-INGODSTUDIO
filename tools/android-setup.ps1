# Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
# Sets up the Android build tools for INGODOCR without Android Studio.
#
#   .\tools\android-setup.ps1                 # step 1: JDK 17, Android command-line tools, Rust targets, user env vars
#   .\tools\android-setup.ps1 -Packages       # step 2: you read and accept Google's SDK licences, then the SDK packages install
#   .\tools\android-setup.ps1 -Packages -Emulator   # also the emulator and an Android 15 x86_64 image (about 2 GB), for testing
#
# Step 2 shows the Android SDK licence texts and asks you to accept them yourself; nothing accepts them for you.
[CmdletBinding()]
param(
    [string]$Root = 'D:\Programs\Android',
    [switch]$Packages,
    [switch]$Emulator,
    [string]$Platform = 'android-35',
    [string]$BuildTools = '35.0.0',
    [string]$Ndk = '27.3.13750724'
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$jdk = Join-Path $Root 'jdk-17'
$sdk = Join-Path $Root 'sdk'
$tmp = 'D:\Tmp\INGODOCR\android-setup'

function Set-UserVar($Name, $Value) {
    [Environment]::SetEnvironmentVariable($Name, $Value, 'User')
    Set-Item -Path "Env:$Name" -Value $Value
}

function Get-Zip($Url, $File) {
    if (-not (Test-Path $File)) {
        Write-Host "download $Url"
        Invoke-WebRequest -Uri $Url -OutFile "$File.part" -UseBasicParsing
        Move-Item "$File.part" $File
    }
}

New-Item -ItemType Directory -Force $Root, $tmp | Out-Null

if (-not $Packages) {
    # JDK 17 (Eclipse Temurin, GPL-2.0 with Classpath Exception)
    if (-not (Test-Path (Join-Path $jdk 'bin\java.exe'))) {
        $zip = Join-Path $tmp 'temurin17.zip'
        Get-Zip 'https://api.adoptium.net/v3/binary/latest/17/ga/windows/x64/jdk/hotspot/normal/eclipse?project=jdk' $zip
        $out = Join-Path $tmp 'jdk'
        if (Test-Path $out) { Remove-Item -Recurse -Force $out }
        Expand-Archive $zip $out
        $inner = Get-ChildItem $out -Directory | Select-Object -First 1
        Move-Item $inner.FullName $jdk
    }
    # Android command-line tools: newest Windows build listed in Google's repository index
    $cmdline = Join-Path $sdk 'cmdline-tools\latest'
    if (-not (Test-Path (Join-Path $cmdline 'bin\sdkmanager.bat'))) {
        [xml]$index = (Invoke-WebRequest 'https://dl.google.com/android/repository/repository2-3.xml' -UseBasicParsing).Content
        $name = $index.SelectNodes('//remotePackage[starts-with(@path,"cmdline-tools;")]') |
            Where-Object { $_.path -match '^cmdline-tools;\d+(\.\d+)+$' } |
            Sort-Object { [version](($_.path -split ';')[1]) } |
            Select-Object -Last 1 |
            ForEach-Object { $_.archives.archive } |
            Where-Object { $_.'host-os' -eq 'windows' } |
            ForEach-Object { $_.complete.url } | Select-Object -First 1
        if (-not $name) { throw 'cmdline-tools not found in repository2-3.xml' }
        $zip = Join-Path $tmp $name
        Get-Zip "https://dl.google.com/android/repository/$name" $zip
        $out = Join-Path $tmp 'cmdline'
        if (Test-Path $out) { Remove-Item -Recurse -Force $out }
        Expand-Archive $zip $out
        New-Item -ItemType Directory -Force (Split-Path $cmdline) | Out-Null
        Move-Item (Join-Path $out 'cmdline-tools') $cmdline
    }
    Set-UserVar JAVA_HOME $jdk
    Set-UserVar ANDROID_HOME $sdk
    Set-UserVar NDK_HOME (Join-Path $sdk "ndk\$Ndk")
    rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android i686-linux-android
    Write-Host 'Step 1 done. Next: .\tools\android-setup.ps1 -Packages (you accept the SDK licences there).'
    exit 0
}

# Step 2: licences are shown and accepted by the person running this, then packages install.
$env:JAVA_HOME = $jdk
$sdkmanager = Join-Path $sdk 'cmdline-tools\latest\bin\sdkmanager.bat'
& $sdkmanager --sdk_root=$sdk --licenses
# names with '/' (newer sdkmanager): a ';' would split the argument when PowerShell hands it to the .bat
& $sdkmanager --sdk_root=$sdk 'platform-tools' "platforms/$Platform" "build-tools/$BuildTools" "ndk/$Ndk"
if ($LASTEXITCODE -ne 0) { throw 'sdkmanager failed' }
if ($Emulator) {
    & $sdkmanager --sdk_root=$sdk 'emulator' "system-images/$Platform/default/x86_64"
    if ($LASTEXITCODE -ne 0) { throw 'sdkmanager failed (emulator)' }
}
Write-Host "Android SDK ready in $sdk"
