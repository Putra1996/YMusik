# Android

Proyek Gradle kecil yang membungkus pustaka Rust menjadi APK. Isinya sengaja sesedikit mungkin:
**tidak ada kode Java/Kotlin sama sekali**, karena aktivitasnya adalah `NativeActivity` bawaan
Android. `NativeActivity` memuat `libytm_rs.so` (dibangun `cargo ndk`) lalu memanggil
`android_main` di dalamnya.

```
android/
  settings.gradle.kts      satu modul (:app)
  build.gradle.kts         versi plugin Android (AGP 8.5.2)
  gradle.properties
  app/build.gradle.kts     compileSdk 34, minSdk 26, applicationId io.github.putra1996.aeri
  app/src/main/AndroidManifest.xml
  app/src/main/jniLibs/    diisi `cargo ndk -o` (tidak di-commit)
```

## Membangun APK

Butuh JDK 17, Android SDK, NDK, `cargo-ndk`, dan `clang`/`libclang-dev` (untuk `rquickjs-sys`).
Persis seperti yang dipasang `.github/workflows/android-apk.yml`:

```sh
export ANDROID_NDK_HOME=/path/ke/ndk/26.3.11579264
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --lib --locked
cd android && gradle assembleDebug
# hasil: app/build/outputs/apk/debug/app-debug.apk
```

Pasang dengan `adb install -r android/app/build/outputs/apk/debug/app-debug.apk`.

Di GitHub, APK yang sama keluar sebagai artefak **aeri-android-debug-apk** pada run workflow
**Android APK** (`.github/workflows/android-apk.yml`), dan langkah terakhirnya memeriksa bahwa
`lib/arm64-v8a/libytm_rs.so` benar-benar ada di dalam APK. Workflow itu juga menjalankan
`llvm-strip` pada pustakanya sebelum dibungkus: build debug membawa simbol, dan tanpa strip APK-nya
224 MB, sesudahnya 29 MB (run `51506417909`).

## Yang sudah dibuktikan, dan yang belum

**Sudah:** `cargo ndk -t arm64-v8a check --locked` lulus sejak run `51403841280`, dan APK debug
terbentuk di workflow **Android APK** (run `51503646584`) — di dalamnya ada
`lib/arm64-v8a/libytm_rs.so`, diperiksa langkah terakhir workflow itu.

Tiga hal yang baru ketahuan saat membangun APK pertama:

| Hal | Sebab dan jalan keluarnya |
|---|---|
| `error: could not compile eframe`: `accesskit` hanya boleh dengan `android-game-activity` | eframe menolak `accesskit` + `NativeActivity`, jadi daftar fitur eframe dipisah per target di `Cargo.toml`: desktop tetap dengan `accesskit`, Android tanpa. Akibatnya Android belum punya pembaca layar. |
| `ld.lld: error: unable to find library -laaudio` | AAudio (dipakai cpal di Android) baru ada sejak API 26, sedangkan cargo-ndk bawaannya 21. Workflow menyetel `CARGO_NDK_PLATFORM=26`, sama dengan `minSdk`. |
| `oboe` (backend audio cpal) berbahasa C++ | `cargo ndk … --link-libcxx-shared` supaya `libc++_shared.so` ikut masuk APK. |

**Belum — dan ini bukan soal build:**

| Hal | Akibatnya di Android |
|---|---|
| Baru sekali dijalankan di perangkat (24 Des 2026) | `android_main` dipanggil dan pustakanya termuat; ia berhenti di `no home directory` — sebabnya sudah diperbaiki (folder aplikasi = penyimpanan internal aktivitas), tetapi apakah jendelanya tampil belum diketahui |
| Tidak ada Foreground Service + MediaSession | Android membekukan proses saat layar mati, jadi musik berhenti |
| `keyring` tidak punya backend Android | `vault` memakai berkas di folder data aplikasi: sesi bertahan, tetapi tidak di Android Keystore |
| `yt-dlp` tidak bisa dijalankan dari folder data (sejak API 29) | unduhan/offline tidak jalan |
| `wry` butuh JNI + Gradle | login di dalam aplikasi belum ada; sementara pakai browser sistem |

Rinciannya, termasuk urutan yang masuk akal, ada di [PLATFORMS.md](../PLATFORMS.md).
