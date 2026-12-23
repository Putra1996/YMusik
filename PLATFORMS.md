# Android, web, dan biaya relay: apa yang realistis

Dokumen ini menjawab dua pertanyaan yang sering muncul bersamaan: **apakah relay Jam awet di
Cloudflare gratis**, dan **bisakah Aeri dijalankan di Android atau di browser, dengan musik yang
tetap berbunyi saat layar mati**. Isinya sengaja berisi angka dan batas, bukan janji.

---

## 1. Awet atau tidak di Cloudflare gratis

Angka batasnya (dokumentasi Cloudflare, November 2026):

| | Workers Free | Durable Objects Free |
|---|---|---|
| Permintaan | 100.000 / hari, reset **00:00 UTC** (07:00 WIB), lewat itu **error 1027** | 100.000 / hari |
| Durasi | — | 13.000 GB-s / hari |
| CPU | 10 ms per permintaan | — |

Cara relay ini memakai kuota, dihitung dari kode (bukan kira-kira):

- **Satu koneksi WebSocket = 1 permintaan** ke Worker.
- **Setiap pesan masuk ke room = 1 permintaan** ke Durable Object. Pesan keluar gratis, dan
  ping/pong protokol ditangani runtime (`set_websocket_auto_response`) tanpa membangunkan object.
- Host mengirim **tick tiap 15 detik** saat memutar (`TICK_EVERY` di `src/ui/jam.rs`), tamu tidak
  mengirim apa pun secara berkala. Jadi **4 pesan/menit/room**, bukan per orang.
- Durasi hampir nol karena room memakai WebSocket Hibernation (attachment disimpan di socket), dan
  alarm heartbeat tiap 10 menit hanya membangunkan sebentar.

Perkiraan harian:

| Pemakaian | Permintaan/hari | Muat di 100.000? |
|---|---|---|
| 1 room, 4 jam | ~1.000 | ya, 1% |
| 5 room, 4 jam | ~5.000 | ya, 5% |
| 1 room, 24 jam (musik nonstop) | ~5.800 | ya, 6% |
| 17 room, 24 jam | ~98.000 | hampir penuh |
| 30 room, 24 jam | ~173.000 | **tidak**: room ke-18 dan seterusnya gagal connect sampai 07:00 WIB |

Kesimpulan jujur:

- **Untuk pemakaian pribadi dan teman-teman, awet.** Bahkan satu room yang menyala 24 jam hanya
  memakai 6% kuota harian.
- **Kalau viral, tidak.** Batasnya bukan "per room" tapi satu kuota per akun, dan begitu lewat,
  semua room mati sampai 00:00 UTC. Yang terjadi di aplikasi: koneksi ditolak (`error 1027`),
  muncul pesan gagal gabung — bukan musik yang terpotong di tengah, karena tick yang gagal tidak
  memutus audio lokal.
- **Jalan keluar kalau tumbuh:** paket Workers Paid US$5/bulan (1 juta permintaan DO/bulan +
  10 juta Workers/bulan), atau turunkan biaya tick (30 detik → separuh), atau pindahkan relay ke
  VPS kecil tanpa batas harian. Belum ada yang saya ubah dari ketiganya karena pemakaian sekarang
  belum mendekati batas; mengubah interval tick akan mengorbankan akurasi sinkronisasi.

---

## 2. Android: bukan sekadar "build ulang"

Saya jalankan percobaan nyata, bukan perkiraan: job **Android spike** (`.github/workflows/android-spike.yml`,
hanya manual) mengompilasi aplikasi untuk `aarch64-linux-android` dengan NDK r26d di CI.

Hasil run pertama `51324063449`: **gagal di `openssl-sys v0.9.117`** — `reqwest` memakai
`native-tls` (OpenSSL di Android), dan tidak ada `libssl` di NDK.

Dua langkah pertama sudah dikerjakan, dan hasilnya bergerak maju:

1. **OpenSSL dibangun dari sumber untuk Android** (`[target.'cfg(target_os = "android")'] openssl =
   { version = "0.10", features = ["vendored"] }` di `Cargo.toml`). Ini menghindari keharusan
   memindahkan seluruh aplikasi ke `rustls` hanya demi satu target.
2. **`eframe` memakai backend `android-game-activity`** (fitur yang diteruskan ke `egui-winit` →
   `winit` → `android-activity`), karena `android-activity` menolak dikompilasi tanpa memilih
   backend. Fitur tidak mengubah lockfile, tetapi `android-activity` ternyata menarik satu crate
   opsional baru (`simd_cesu8`) — dan sandbox ini tidak bisa menjalankan `cargo` untuk memperbarui
   `Cargo.lock`. Solusinya sekarang menjadi bagian tetap repo: workflow **Refresh lockfile**
   (`.github/workflows/lockfile.yml`) menjalankan `cargo metadata` di CI, lalu mengomit dan
   mem-push `Cargo.lock` sendiri (`permissions: contents: write`). Commit bot `4f822c7` adalah
   hasilnya.

**Rintangan yang tersisa sesudah dua langkah itu, terbaca dari anotasi run `51363591414`:**

Keduanya sudah beres, dan rintangannya bergeser lagi:

| Rintangan | Keadaan |
|---|---|
| `openssl-sys`: `make` gagal | **Lewat.** `cargo-ndk` (bukan variabel `CC`/`AR` buatan sendiri) yang mengurus toolchain OpenSSL. Run `51369898674`. |
| `rquickjs-sys` tanpa binding android | **Lewat.** `rquickjs-sys` dibangun dengan fitur `bindgen` untuk target android saja (`Cargo.toml`), plus `clang`/`libclang-dev` di runner. Lockfile bertambah 93 baris — dibuat workflow **Refresh lockfile** (commit bot `93b2886`). |
| `muda 0.21.2` (dari `tray-icon`): `unresolved import crate::platform_impl::PlatformIcon` | **Lewat.** `tray-icon` sekarang hanya untuk `cfg(all(not(linux), not(android)))`, dan `src/tray_android.rs` memberi modul `tray` bentuk API yang sama tanpa tray sama sekali (`Cmd`, `take()`, `Unsupported`, `Tray::new` yang menjawab "Android has no tray icon"). UI tidak perlu satu pun `cfg` baru. Desktop tetap hijau: run `51379698485`. |
| `rfd 0.17.2`: `FileDialog: AsyncFilePickerDialogImpl` tidak terpenuhi | **Rintangan sekarang.** Dialog berkas tidak punya backend Android. Ada 12 pemakaian `rfd::` (pilih folder unduhan, impor tema/pengaturan, ekspor riwayat, unggah audio, ganti gambar, dialog pesan di `main.rs`), jadi ini butuh satu modul pembungkus (`src/dialog.rs`) dengan versi Android yang menjawab "tidak didukung" — bukan sekadar memindahkan dependensi. |

Sesudah itu, sisa daftar yang sama: `keyring` (tak ada backend Android), `ort` (Sing), dan yang
paling menentukan, **Foreground Service untuk audio saat layar mati**.

Rintangan berikutnya, dari membaca kodenya:

| Bagian | Keadaan sekarang | Yang harus ada di Android |
|---|---|---|
| Jendela & UI | `egui`/`eframe` + `winit` desktop | Proyek Gradle + `android-activity`; `eframe` mendukung Android, tetapi `tray-icon`, `souvlaki` (MPRIS), `single-instance` dan `awake` harus di-*cfg-gate* |
| Login & halaman web | `wry` (`src/login.rs`, `src/proxy.rs`, `src/turnstile.rs`) | wry punya backend Android, tetapi buildnya butuh JNI + Gradle; alternatifnya login lewat browser sistem |
| Penyimpanan sesi | `keyring` (Windows/secret-service/Apple) | tidak ada backend Android; perlu Android Keystore lewat JNI |
| Unduhan & sebagian sumber | `yt-dlp` **diunduh lalu dijalankan** (`src/ytdlp.rs`) | Android melarang menjalankan biner unduhan dari folder data (sejak API 29). Artinya unduhan/offline harus ditulis ulang native, atau fitur itu hilang di Android |
| Pemutaran | `innertube.rs` + `jsc.rs` (solver QuickJS) bisa langsung ke `googlevideo` | ini bagian yang **tidak** jadi penghalang: jalur tanpa yt-dlp sudah ada |
| **Musik saat layar mati** | di desktop: `awake.rs` menahan mesin tetap bangun | **butuh Foreground Service + MediaSession + audio focus**. Tanpa itu Android membekukan proses dan musik berhenti. Belum ada satu baris pun untuk ini di repo |

Kesimpulan: **versi Android yang benar-benar bisa dipakai (termasuk layar mati) adalah proyek
berminggu-minggu, bukan satu setelan build.** Urutan yang masuk akal:

1. Ganti TLS ke `rustls`, buang OpenSSL (bermanfaat juga untuk desktop).
2. `cfg`-gate crate khusus desktop, lalu buat spike bisa dikompilasi untuk Android.
3. Proyek Gradle + `android-activity`; aplikasi tampil dan bisa login.
4. Foreground Service + MediaSession (Kotlin kecil yang memanggil Rust lewat JNI) → musik jalan
   saat layar mati. Ini bagian yang paling menentukan, dan yang tidak bisa saya buktikan tanpa
   ponsel atau emulator.
5. Ganti atau buang jalur `yt-dlp` (unduhan) untuk Android.

Saya bisa mengerjakan langkah 1–2 di sini dengan bukti CI, karena keduanya soal kode dan build.
Langkah 3–5 butuh perangkat/emulator untuk dibuktikan, jadi hasilnya akan berupa kode yang belum
terbukti — dan itu akan saya sebut apa adanya.

---

## 3. Versi web: bisa dibuka di mana saja, tapi "layar mati" tidak dijamin

Membuat Aeri jadi halaman web berarti **aplikasi baru**, bukan port: UI egui tidak bisa dipakai di
browser, dan pemutaran harus lewat elemen audio/`<video>`.

Yang perlu diketahui sebelum berharap:

- **Audio latar di browser.** Chrome Android mempertahankan audio saat layar mati **hanya** kalau
  sumbernya elemen media biasa dan halaman mendaftarkan MediaSession. Kalau tab dibekukan atau
  iOS Safari mengunci layar, audio berhenti. Jadi "pasti jalan" tidak bisa dijanjikan.
- **Sumber audio.** Memutar audio YouTube Music dari halaman web pihak ketiga yang memisahkan audio
  dari video melanggar ketentuan YouTube, dan YouTube secara aktif memblokirnya pada pemutar
  sematan. Relay kita hanya mengirim pesan JSON kecil, bukan audio — itu sebabnya relay ini sah.
- **Yang realistis:** web hanya untuk *mengendalikan* sesi Jam (lihat antrean, ganti lagu, atur
  volume lewat remote), bukan untuk memutar. Pemutaran tetap di aplikasi desktop atau (nanti) Android.

---

## 4. Ringkasnya

| Pertanyaan | Jawaban |
|---|---|
| Relay awet di Cloudflare gratis? | Ya untuk puluhan jam room per hari; ~17 room yang menyala 24 jam sudah menyentuh batas 100.000/hari, lalu mati sampai 07:00 WIB. |
| Versi Android? | Mungkin, tetapi proyek berminggu-minggu; penghalang pertama sudah terbukti di CI (OpenSSL), penghalang terbesar adalah Foreground Service untuk audio saat layar mati. |
| Versi web? | Bisa untuk mengendalikan, tidak untuk memutar audio YouTube dengan andal, dan tidak menjamin layar mati. |
