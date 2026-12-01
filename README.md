# Gemini Go

Shell Android 32-bit yang membuka [Gemini](https://gemini.google.com/) di System WebView. Bukan aplikasi Google, dan bukan klien Gemini resmi.

Rust (`cdylib`) yang memutuskan URL awal, User-Agent, navigasi, dan tombol Back. Kotlin hanya merekatkan widget WebView — System WebView tidak bisa hidup di dalam `NativeActivity`, jadi `cargo-apk` tidak dipakai.

| | |
| --- | --- |
| ABI | `armeabi-v7a` saja |
| minSdk / targetSdk | 24 / 34 |
| Izin | `INTERNET` saja |
| Paket | `com.geminigo.shell` |

## Kenapa bukan cargo-apk atau Tauri

`cargo-apk` (dan penerusnya, `xbuild`) membangun APK di atas `NativeActivity`. Activity itu hanya punya surface native, bukan `android.webkit.WebView`. Menaruh WebView di sana berarti tetap menulis Activity Java/Kotlin — lalu `cargo-apk` tidak lagi membantu.

`wry` bisa memakai WebView, tetapi Activity-nya (`WryActivity`) di-generate saat kompilasi dan indikator loading, layar penuh, serta tombol Back harus diselipkan ke kode generate itu. `cargo-mobile2` juga mudah pecah kalau versi `wry` dan template tidak sepasang. Tauri Android membungkus jalur yang sama dan lebih berat untuk Android Go.

Jalur yang stabil, dan yang sekarang umum untuk Rust di Android: **`cargo-ndk` membangun `libgemini_shell.so`, Gradle yang membungkus APK.**

## Struktur

```
gemini-go/
  Cargo.toml
  src/lib.rs                          JNI
  src/policy.rs                       URL, User-Agent, Back
  scripts/build-apk.sh                Linux / macOS
  scripts/build-apk.ps1               Windows
  android/
    app/src/main/AndroidManifest.xml
    app/src/main/kotlin/com/geminigo/shell/MainActivity.kt
    app/src/main/kotlin/com/geminigo/shell/GeminiBridge.kt
    app/build.gradle.kts              abiFilters armeabi-v7a
```

## Yang dilakukan aplikasi

- Membuka `https://gemini.google.com/` (string-nya ada di Rust).
- User-Agent Chrome Android tanpa token `wv`.
- Layar penuh, status bar dan navigation bar disembunyikan (bisa dimunculkan sesaat dengan geser).
- Progress bar tipis saat halaman dimuat.
- Tombol Back: `goBack()` kalau histori WebView masih ada, kalau tidak aplikasi ditutup. Keputusannya di `policy::should_go_back`.
- Navigasi main-frame hanya `https`, `about:blank`, dan `blob:`. Skema `intent:`, `javascript:`, `file:`, dan `http:` ditolak.
- Kalau proses render WebView mati (umum di RAM kecil), WebView dibuat ulang, maksimal dua kali.

## Prasyarat

1. JDK 17 (`java -version`).
2. Android SDK dengan platform **34**, build-tools, dan platform-tools (`adb`).
3. Android NDK side-by-side. r26 atau r27 cukup. Contoh folder: `$ANDROID_HOME/ndk/26.3.11579264`.
4. Rust stable lewat [rustup](https://rustup.rs).

Variabel lingkungan:

```bash
export JAVA_HOME=/path/ke/jdk-17
export ANDROID_HOME=$HOME/Android/Sdk
export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/26.3.11579264
export PATH="$PATH:$ANDROID_HOME/platform-tools"
```

Windows (PowerShell, sesuaikan path):

```powershell
$env:JAVA_HOME = "$env:LOCALAPPDATA\Programs\Android\Android Studio\jbr"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:ANDROID_NDK_HOME = "$env:ANDROID_HOME\ndk\26.3.11579264"
$env:Path += ";$env:ANDROID_HOME\platform-tools"
```

NDK dipasang dari Android Studio → SDK Manager → SDK Tools → NDK (Side by side).

## Build di GitHub Actions

Workflow [`.github/workflows/build-apk.yml`](.github/workflows/build-apk.yml) memasang JDK 17, Android SDK 34, NDK r26, Rust, dan `cargo-ndk`, lalu mengunggah APK `armeabi-v7a`.

Action jalan saat ada push ke branch `main` atau `gemini-go`. Workflow lama hanya memantau `main`, jadi push ke `gemini-go` tidak pernah membangun apa-apa. Runner GitHub juga tidak diandaikan sudah punya NDK.

Setelah push:

1. Buka tab **Actions** di repo.
2. Pilih run **Build APK (armeabi-v7a)**.
3. Unduh artifact `gemini-go-armeabi-v7a`.
4. Pasang `app-release.apk` yang ada di dalam artifact itu: `adb install -r app-release.apk`.

Tombol **Run workflow** hanya muncul setelah file workflow ini ada di branch default (`main`).

## Build 32-bit di komputer sendiri

Dari folder `gemini-go`:

```bash
chmod +x scripts/build-apk.sh android/gradlew
./scripts/build-apk.sh
```

Windows:

```powershell
.\scripts\build-apk.ps1
```

Skrip itu melakukan hal berikut. Setara manualnya:

```bash
rustup target add armv7-linux-androideabi
cargo install cargo-ndk   # sekali saja

# Hanya armeabi-v7a. --platform 24 mengikuti minSdk.
cargo ndk --target armv7-linux-androideabi --platform 24 \
  -o android/app/src/main/jniLibs \
  build --release

printf 'sdk.dir=%s\n' "$ANDROID_HOME" > android/local.properties
cd android
./gradlew assembleRelease
```

APK yang bisa dipasang:

```text
android/app/build/outputs/apk/release/app-release.apk
```

Release ditandatangani dengan debug keystore supaya bisa di-sideload tanpa setup Play Console. Ganti `signingConfig` di `android/app/build.gradle.kts` sebelum unggah ke toko.

Iterasi lebih cepat (tanpa minify):

```bash
cd android && ./gradlew assembleDebug
# android/app/build/outputs/apk/debug/app-debug.apk
```

`abiFilters` ada di `defaultConfig`, jadi debug maupun release tetap 32-bit saja.

## Cek bahwa APK benar-benar 32-bit

```bash
unzip -l android/app/build/outputs/apk/release/app-release.apk | grep 'lib/'
```

Yang boleh muncul hanya:

```text
lib/armeabi-v7a/libgemini_shell.so
```

Kalau ada `arm64-v8a`, `x86`, atau `x86_64`, build-nya salah. Jangan pasang APK itu di perangkat Go.

## Pasang ke perangkat

USB debugging menyala. Perangkat Android Go 32-bit terdeteksi `adb devices`, lalu:

```bash
adb install -r android/app/build/outputs/apk/release/app-release.apk
```

Log saat navigasi diblokir:

```bash
adb logcat -s gemini-go:I
```

## Uji logika Rust tanpa Android SDK

```bash
cargo test
```

Ini menguji kebijakan Back dan URL. Tidak menghasilkan APK.

## Keterbatasan

- **Login Google di dalam WebView tidak dijamin.** User-Agent sudah dibuat seperti Chrome Mobile dan header `X-Requested-With` memang sudah tidak dikirim WebView modern, tetapi Google tetap bisa menolak sesi dengan `disallowed_useragent`. Tidak ada perbaikan yang jujur dan stabil: Chrome Custom Tabs memakai toples cookie Chrome, jadi login di sana tidak masuk ke WebView aplikasi ini.
- **Mode suara, kamera, berkas, dan lokasi tidak ada.** Hanya izin `INTERNET`. Menambah mikrofon berarti menambah `RECORD_AUDIO` dan alur izin; sengaja tidak dilakukan.
- **Hanya `armeabi-v7a`.** Perangkat 64-bit murni (banyak ponsel Android 14 ke atas, dan image emulator x86) akan menolak APK dengan `INSTALL_FAILED_NO_MATCHING_ABIS`. Emulator untuk uji harus image **ARM 32-bit**, atau uji langsung di perangkat Go.
- **Berat halaman ada di WebView sistem dan situs Gemini**, bukan di `.so` Rust. `.so` di-strip, LTO, dan `opt-level = "z"`. Perangkat tetap perlu Android System WebView yang terbarui dari Play Store — WebView bawaan Go yang sangat tua sering gagal membuka Gemini.
- **Kotlin tetap ada.** Itu lapisan yang wajib untuk System WebView, bukan sisa yang belum dipindah. Keputusan aplikasi ada di `src/policy.rs`.
