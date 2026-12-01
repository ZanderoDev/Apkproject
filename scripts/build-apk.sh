#!/usr/bin/env bash
# Build a sideloadable armeabi-v7a release APK.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if ! command -v rustup >/dev/null 2>&1; then
  echo "rustup tidak ditemukan. Pasang dari https://rustup.rs" >&2
  exit 1
fi

if ! command -v cargo-ndk >/dev/null 2>&1; then
  echo "Memasang cargo-ndk…" >&2
  cargo install cargo-ndk
fi

SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [[ -z "$SDK" ]]; then
  echo "Set ANDROID_HOME (atau ANDROID_SDK_ROOT) ke folder Android SDK." >&2
  exit 1
fi
if [[ -z "${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}" ]]; then
  echo "Set ANDROID_NDK_HOME ke folder NDK side-by-side, contoh:" >&2
  echo "  export ANDROID_NDK_HOME=\"\$ANDROID_HOME/ndk/26.3.11579264\"" >&2
  exit 1
fi

rustup target add armv7-linux-androideabi

# Gradle accepts forward slashes in local.properties on every OS.
printf 'sdk.dir=%s\n' "${SDK//\\//}" > "$ROOT/android/local.properties"

mkdir -p "$ROOT/android/app/src/main/jniLibs"
cargo ndk --target armv7-linux-androideabi --platform 24 \
  -o "$ROOT/android/app/src/main/jniLibs" \
  build --release

cd "$ROOT/android"
chmod +x ./gradlew
./gradlew assembleRelease --no-daemon

APK="$ROOT/android/app/build/outputs/apk/release/app-release.apk"
echo ""
echo "APK 32-bit: $APK"
echo "Cek ABI : unzip -l \"$APK\" | grep 'lib/'"
echo "Pasang  : adb install -r \"$APK\""
