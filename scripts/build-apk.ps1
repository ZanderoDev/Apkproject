# Build a sideloadable armeabi-v7a release APK (Windows PowerShell).
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $Root

if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
    throw "rustup tidak ditemukan. Pasang dari https://rustup.rs"
}
if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) {
    cargo install cargo-ndk
}

$Sdk = $env:ANDROID_HOME
if (-not $Sdk) { $Sdk = $env:ANDROID_SDK_ROOT }
if (-not $Sdk) { throw "Set ANDROID_HOME ke folder Android SDK." }
if (-not $env:ANDROID_NDK_HOME -and -not $env:ANDROID_NDK_ROOT) {
    throw "Set ANDROID_NDK_HOME ke folder NDK, contoh `$env:ANDROID_HOME\ndk\26.3.11579264"
}

rustup target add armv7-linux-androideabi

$sdkForward = $Sdk -replace '\\', '/'
"sdk.dir=$sdkForward" | Set-Content -Encoding ascii "$Root\android\local.properties"

New-Item -ItemType Directory -Force -Path "$Root\android\app\src\main\jniLibs" | Out-Null
cargo ndk --target armv7-linux-androideabi --platform 24 -o "$Root\android\app\src\main\jniLibs" build --release

Set-Location "$Root\android"
.\gradlew.bat assembleRelease --no-daemon

$Apk = Join-Path $Root "android\app\build\outputs\apk\release\app-release.apk"
Write-Host ""
Write-Host "APK 32-bit: $Apk"
Write-Host "Pasang    : adb install -r `"$Apk`""
