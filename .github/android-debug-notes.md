# Aeri untuk Android — debug, arm64

APK percobaan dari branch `arena/2f74a4f4-ymusik`, dibangun CI setiap kali kode Rust atau proyek
Gradle-nya berubah. Rilis ini **selalu ditimpa** (tag `android-debug`), jadi tautannya tetap sama.

## Apa ini

Aeri untuk Android yang sama kodenya dengan versi desktop, dibungkus `NativeActivity` — tanpa kode
Java/Kotlin. Isinya `lib/arm64-v8a/libytm_rs.so`.

## Sebelum memasang, baca ini

- **Sudah pernah dijalankan sekali di perangkat (24 Des 2026)**: `android_main` dipanggil, jadi
  pustakanya termuat — lalu berhenti karena Android tidak punya `HOME` (`no home directory`,
  `src/app.rs:714`). Itu sudah diperbaiki: folder aplikasi sekarang memakai penyimpanan internal
  aktivitas. Apakah jendelanya sudah tampil sesudah perbaikan itu — belum ada yang tahu.
- **Hanya arm64** (`arm64-v8a`). Ponsel 64-bit dari sekitar 2016 ke atas. Emulator x86_64 di PC
  tidak bisa memasangnya.
- **Debug build**: ditandatangani kunci debug Android, jadi Android akan menganggapnya aplikasi
  berbeda dari versi rilis mana pun. Tidak ada pembaruan otomatis.

## Yang belum ada

| Hal | Akibatnya |
|---|---|
| Foreground Service + MediaSession | musik berhenti saat layar mati |
| Penyimpanan sesi | `keyring` tidak dikompilasi di Android, jadi `vault` memakai berkas di folder data aplikasi: sesi bertahan, tetapi **tidak** di Android Keystore |
| `yt-dlp` (dilarang dijalankan dari folder data sejak API 29) | unduhan/offline tidak jalan |
| `accesskit` (eframe menolaknya dengan `NativeActivity`) | tidak ada pembaca layar |

## Memasang

```sh
unzip aeri-android-arm64-debug.apk.zip   # kalau diunduh lewat peramban, namanya sudah .apk
adb install -r aeri-android-arm64-debug.apk
```

Tanpa `adb`: kirim APK-nya ke ponsel, buka, izinkan "instal dari sumber tak dikenal" untuk aplikasi
berkas yang dipakai.

## Kalau gagal

Yang paling berguna: keluaran `adb logcat -s ytm-rs:V RustStdoutStderr:V AndroidRuntime:E` saat
aplikasi dibuka. Itu yang memberi tahu apakah ia berhenti di pustaka, di jendela, atau di grafis.
