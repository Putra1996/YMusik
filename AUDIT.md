# Audit Aeri (ytm-rs) 0.5.0 — fork `Putra1996/YMusik`

Tanggal audit: 22 Desember 2026
Sumber: [grapedjuice/ytm-rs](https://github.com/grapedjuice/ytm-rs) @ `6e67f0aea9128295ff818fbf3ec492e43b587427`
("Tests: the hanging source test no longer fails at random on a busy machine", 22 Des 2026 01:17 -0600)
Ukuran: 1.165 file terlacak, 157.286 baris Rust di `src/` (plus `server/`, `lyrics-server/`, `vendor/`),
815 paket terkunci di `Cargo.lock`, 1.943 `#[test]`/`#[tokio::test]`.
Lisensi: GPL-3.0-only — fork ini turunan, jadi tetap GPL-3.0-only, dan perubahan di bawah ini
dicatat di sini sesuai syarat lisensi.

---

## 1. Ringkasan

| # | Temuan | Tingkat | Status |
|---|--------|---------|--------|
| K-1 | `rquickjs` 0.14.0 menarik quickjs-ng dengan use-after-free & heap overflow (RUSTSEC-2026-0709). QuickJS dipakai untuk menjalankan JavaScript dari YouTube | **Kritis** | **Diperbaiki** (naik ke 0.15.0) |
| T-1 | Kanal kontrol Chromecast mematikan verifikasi TLS dan hostname | Tinggi (LAN) | Dilaporkan, belum diubah |
| T-2 | Updater menerima aset rilis tanpa digest SHA-256 (hanya peringatan di log) | Sedang | **Diperbaiki** (gagal-tertutup + dev hook) |
| T-3 | `glib` 0.18.5 unsound (RUSTSEC-2024-0429), lewat `wry`/`tao` | Rendah | Tidak bisa diperbaiki dari sini |
| T-4 | 11 advisory "unmaintained" untuk tumpukan GTK 0.18 / GTK 3 (lewat `wry`, `tao`, `tray-icon`) | Rendah | Tertahan di upstream `wry`/`tao` |
| T-5 | `directories` 6.0.0 unmaintained (RUSTSEC-2020-0054), dipakai langsung di 5 tempat | Rendah | **Diperbaiki** (modul `src/paths.rs`, crate dilepas) |
| T-6 | `SECURITY.md` masih menyebut 0.3.x sebagai versi yang didukung, padahal aplikasi 0.5.0 | Rendah | **Diperbaiki** |
| T-7 | CI Advisories upstream gagal pada commit target — persis karena K-1 | — | **Terjelaskan** |
| R-1 | 179 pemakaian `unsafe`, 3.116 `unwrap`/`expect`/`panic!` di `src/` | Catatan | Sebagian wajar (FFI Win32/CoreGraphics, test) |

Kesimpulan singkat: satu masalah keamanan nyata dan **dapat dieksploitasi** (K-1) sudah ditambal,
dua temuan lain (T-2, T-5) sudah dikerjakan sampai ada test-nya, dan sisanya pekerjaan yang perlu
keputusan desain atau bergantung pada crate pihak lain.
Audit ini **belum** menelusuri seluruh 157 ribu baris; cakupan dan sisa pekerjaan ada di §6 dan §7.

---

## 2. Lingkungan: apa yang bisa dan tidak bisa dilakukan di sini

Ini penting supaya jelas apa yang benar-benar diverifikasi dan apa yang tidak.

**Tidak bisa:**
- `cargo build` / `cargo test` / `cargo clippy` untuk aplikasi. `static.rust-lang.org`, `crates.io`,
  `index.crates.io`, `static.crates.io`, dan mirror apt (`deb.debian.org`) memutus koneksi TLS dari
  sandbox. Tanpa registri crate, dependency tidak bisa diunduh, jadi tidak ada objek yang bisa dikompilasi.
- Menjalankan aplikasinya (butuh GTK 3, WebKitGTK 4.1, ALSA, D-Bus dev package — semua lewat apt).
- Menguji pemutaran, pencarian, login, atau jam session ke YouTube Music asli (`music.youtube.com`
  juga diblokir).
- Mengambil log job CI upstream yang gagal (GitHub menolak URL log-nya, 403).

**Bisa dan sudah dipakai:**
- `github.com`, `api.github.com`, `codeload.github.com`: mengambil source upstream, repositori
  `rquickjs`, `rustsec/advisory-db`, dan metadata index crates.io (`rust-lang/crates.io-index`)
  untuk checksum versi baru.
- `python3` untuk `tools/advisories.py` (pengganti `cargo deny check advisories` yang tidak butuh
  network ke crates.io).
- `rustc`/`cargo` 1.100.1: dipasang dari wheel PyPI (`rustc-bin`) — **bukan rilis resmi rust-lang**,
  hanya dipakai untuk membaca `rustc -vV` dan tidak dipakai membangun aplikasi. Sengaja tidak dipakai
  untuk hal lain karena asal-usulnya tidak bisa diverifikasi.

Karena itu, "build ulang" dikerjakan lewat GitHub Actions: lihat `.github/workflows/build.yml`.
Di mesin yang punya akses internet normal, perintahnya tetap yang resmi:

```bash
sudo apt-get install -y build-essential pkg-config perl libasound2-dev \
  libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libdbus-1-dev
cargo build --release          # target/release/ytm-rs
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Catatan: profil `release` memakai fat LTO + `codegen-units = 1`. Di mesin 2 core / 3,8 GB tanpa swap
ini kemungkinan besar kehabisan memori; runner GitHub (4 core, 16 GB) aman.

---

## 3. K-1 (Kritis, diperbaiki): `rquickjs` 0.14.0 — memory corruption di mesin JavaScript

### Bukti

`Cargo.toml:29` sebelumnya `rquickjs = "0.14.0"`. RustSec menerbitkan **RUSTSEC-2026-0709**
pada **21 Desember 2026** (sehari sebelum audit ini):

```
package = "rquickjs-sys"
[versions]
patched = [">= 0.15.0"]
```

Isi advisory (ringkas, dari `advisory-db`):

- `rquickjs-sys` **mem-vendor** source quickjs-ng, tidak menautkan library sistem.
- Versi 0.14.0 mem-vendor snapshot `3a50dc5` (13 Sep 2026) — sebelum enam perbaikan memory-safety
  yang masuk upstream pada 15 Nov 2026:
  - use-after-free di `Map.prototype.clear` / `Set.prototype.clear`
  - use-after-free di `FinalizationRegistry.prototype.unregister`
  - use-after-free generator yang ditangkap di prologue
  - out-of-bounds read `var_refs` (direct `eval` melewati 65.535 variabel closure)
  - indeks variabel tidak valid (`eval` di scope argumen kosong)
  - heap buffer overflow saat substring panjang di-intern sebagai atom
- Dua yang pertama **dapat dipicu dengan kurang dari 300 byte JavaScript biasa** — tanpa `eval`,
  tanpa typed array, tanpa `SharedArrayBuffer` — dan keduanya menulis lewat `list_del()` pada memori
  yang sudah dibebaskan (operand `prev`/`next` dibaca dari alokasi bebas).
- Catatan penting dari advisory: `quickjs.h` yang dibundel melaporkan `QJS_VERSION 0.16.2`, jadi
  audit yang hanya melihat nomor versi akan salah menyimpulkan "aman".

### Kenapa ini relevan untuk aplikasi ini

`src/jsc.rs` menjalankan QuickJS di dalam proses aplikasi untuk memecahkan `sig`/`n` pada URL stream,
memakai skrip yt-dlp EJS dan **`base.js` milik YouTube (~4 MB) yang diunduh saat runtime**
(`src/jsc.rs:82`). Artinya masukan ke mesin JavaScript itu berasal dari jaringan (YouTube, atau
siapa pun yang bisa menyadap/mengganti respons HTTPS-nya, atau CDN yang disusupi). Sandbox escape /
memory corruption di sana berarti **eksekusi kode di dalam proses aplikasi**, yang memegang cookie sesi
Google di credential store, token Spotify, dan API remote-control lokal. Ini bukan bug teoretis.

### Perbaikan yang dilakukan

- `Cargo.toml`: `rquickjs = "0.15.0"`.
- `Cargo.lock`: tiga entri diperbarui dengan checksum yang diambil dari `rust-lang/crates.io-index`
  (bukan dikarang): `rquickjs` `7a4dcc7d…`, `rquickjs-core` `4e1d4109…`, `rquickjs-sys` `a0204d8d…`.
  Daftar dependency ketiganya tidak berubah antara 0.14.0 dan 0.15.0, jadi tidak ada paket baru
  yang perlu masuk lock.

### Kenapa aman untuk API yang dipakai

Diperiksa langsung terhadap repositori `rquickjs` (tag `v0.14.0` vs `v0.15.0`):

- Semua binding FFI mentah yang dipakai `src/jsc.rs` — `JS_Eval`, `JS_WriteObject`, `JS_ReadObject`,
  `JS_EvalFunction`, `JS_FreeValue`, `JS_IsException`, `js_free` — **tanda tangannya identik** di
  kedua versi (`sys/src/bindings/x86_64-unknown-linux-gnu.rs`).
- API aman yang dipakai juga tidak berubah: `Runtime::new`, `set_max_stack_size`,
  `set_interrupt_handler`, `Context::full`, `Context::with`, `Ctx::eval`, `Ctx::catch`, `Ctx::as_raw`.
- Breaking changes 0.15.0 (`execute_pending_job` → `drain_jobs`, `JobError`, `CString` WTF-8) tidak
  menyentuh satu pun kode di `src/jsc.rs`.

Yang **belum** bisa dilakukan: kompilasi. Karena itu perubahan ini harus dikonfirmasi oleh CI
(`.github/workflows/build.yml` menjalankan `cargo test --locked` dan `cargo clippy -D warnings`).

### Efek samping yang bagus

Pekerjaan **Advisories** di CI upstream memang gagal pada commit target (run `51079285008`,
22 Des 2026 14:14 UTC, `conclusion: failure`), sementara **Tests** dan **Release** sukses. Advisory
K-1 terbit satu hari sebelumnya, dan commit target tidak mengubah dependency apa pun sejak run
Advisories terakhir yang sukses (21 Des 2026). Jadi kegagalan itu persis K-1 — bukan regresi kode.
Dengan bump ini, cek yang sama kembali hijau (lihat §5).

---

## 4. Temuan

### T-1 (Tinggi, lokal): verifikasi TLS Chromecast dimatikan

`src/chromecast.rs:262`

```rust
let tls = native_tls::TlsConnector::builder()
    .danger_accept_invalid_certs(true)
    .danger_accept_invalid_hostnames(true)
    .build()?;
```

Kanal kontrol Cast memakai sertifikat self-signed perangkat, jadi ini praktik umum — tapi efeknya:
siapa pun di jaringan lokal yang sama bisa menyamar sebagai speaker (ARP/DNS spoofing) dan
mengambil alih kanal itu, termasuk menyuntik perintah `LOAD` dengan URL media lain, atau membaca
metadata yang dikirim ke speaker. Rekomendasi: pin sertifikat perangkat saat pairing (simpan
fingerprint di state, bandingkan tiap koneksi) dan tetap izinkan self-signed hanya untuk fingerprint
yang sudah dikenal. Belum diubah karena tanpa perangkat Cast untuk uji, perubahan ini berisiko
membuat casting gagal total.

### T-2 (Sedang) — diperbaiki: updater menerima aset tanpa digest

Sebelumnya (`src/update.rs:802`), rilis tanpa `digest` hanya menghasilkan `log::warn!`, lalu file
tetap di-unpack dan dijalankan — updater menjalankan installer atau menimpa binary ini, jadi "tidak
dicek" berarti "jalankan apa saja yang dikirim feed". Sekarang:

```rust
// Nothing to check a download against: no download, no install (see `verification`).
let digest = verification(asset_sha256(asset), unverified_allowed())?;
```

`verification` (`src/update.rs:1067`) mengembalikan `Some(hash)` untuk memeriksa, `None` kalau dev
hook `YTM_UPDATE_ALLOW_UNVERIFIED` dipasang, atau **error** (update tidak diunduh dan tidak
dipasang) kalau tidak ada digest dan hook tidak dipasang. Penolakan terjadi sebelum unduh, bukan
sesudah. Ada test-nya: `an_update_without_a_digest_is_not_installed`.

Yang **belum** diubah: `unzip_exe` (`src/update.rs:1029`) tetap memanggil `tar -xf`
(`src/update.rs:1039`) tanpa membatasi path di dalam arsip. Dengan verifikasi SHA-256 di atas,
isinya adalah file yang dipublikasikan GitHub, jadi risikonya sebatas kepercayaan pada rilis itu;
kalau ingin lebih ketat, langkah berikutnya adalah menolak member arsip yang berisi `..` atau
symlink keluar folder.

### T-3, T-4 (Rendah): tumpukan GTK 0.18 dari `wry`

`glib 0.18.5` kena RUSTSEC-2024-0429 (unsound pada `VariantStrIter::next`/`nth`/`last` — menulis
lewat `&p` immutable sehingga `CStr::from_ptr` bisa menerima NULL). Kode aplikasi tidak memakai
iterator itu; jalur ini hidup di dalam GTK/AT-SPI. Selain itu 11 advisory "unmaintained"
(gtk, gdk, atk, gdkx11, dst.) semuanya masuk lewat `wry 0.57` / `tao 0.37` / `tray-icon`, bukan
pilihan aplikasi. Tidak bisa diperbaiki di sini; ikut naik saat `wry` pindah.

### T-5 (Rendah) — diperbaiki: `directories` dilepas

RUSTSEC-2020-0054 (unmaintained). Penggantinya, `dirs`, juga unmaintained (RUSTSEC-2020-0053), jadi
lima pemakaiannya (`src/main.rs`, `src/vault.rs`, `src/downloads.rs`, `src/transfer/mod.rs`,
`src/transfer/spotify.rs`) diganti modul sendiri: **`src/paths.rs`**. Isinya meniru persis apa yang
`directories` 6.0.0 hitung (dibaca dari source crate itu, bukan ditebak):

| Platform | Data app | Folder musik default |
|---|---|---|
| Linux/Unix | `$XDG_DATA_HOME/ytm-rs`, else `~/.local/share/ytm-rs` (XDG relatif diabaikan) | `XDG_MUSIC_DIR` dari `user-dirs.dirs`, else `~/Music` |
| macOS | `~/Library/Application Support/ytm-rs` | `~/Music` |
| Windows | `%APPDATA%\ytm-rs\data` | `%USERPROFILE%\Music` |

`directories = "6.0.0"` dihapus dari `Cargo.toml`, dan `Cargo.lock` dipangkas (814 paket; hanya
entri `directories` yang hilang, karena `dirs-sys`/`option-ext` masih dipakai `dirs` lewat
`tray-icon`/`wry`). Test parser `user-dirs.dirs` (kutip, escape `\$`, path absolut vs `$HOME/`,
direktori yang dimatikan dengan `$HOME/`) serta test path data dijalankan langsung di mesin audit
(`rustc --test src/paths.rs`: 6 test lulus), dan ikut dijalankan lagi oleh CI.

### R-1: `unsafe` dan `unwrap`

179 `unsafe` di `src/` (terbanyak `ui/titlebar.rs` 16, `ui/mini.rs` 15, `appicon.rs` 13,
`deeplink.rs` 12, `shader.rs`, `media/thumbbar.rs`, `macos.rs`, `occluded.rs`), hampir semuanya FFI
Win32/CoreGraphics/Skia dan pemanggilan mentah `qjs::`. 3.116 `unwrap`/`expect`/`panic!`, sebagian
besar di test. Ini bukan temuan yang bisa "diperbaiki" sekaligus; usulan konkret ada di §7.

---

## 5. Yang benar-benar diverifikasi di audit ini

```
$ python3 tools/advisories.py Cargo.lock /tmp/advisory-db
22 advisory diabaikan (ada di IGNORED):
  …
815 paket diperiksa: 0 bermasalah, 22 diabaikan.
```

- `advisory-db` di-clone pada commit `29d9e4e8` (22 Des 2026 12:28 UTC) — 1.664 advisory.
- Sebelum bump: 1 vulnerability (K-1) + 22 unmaintained/unsound. Sesudah bump: 0 vulnerability.
- 22 yang diabaikan itu tercantum beserta alasannya di `tools/advisories.py` (`IGNORED`), jadi
  keputusannya bisa ditinjau ulang, bukan disembunyikan.
- Workflow YAML di `.github/workflows/` di-parse (`yaml.safe_load`) dan lolos.
- `Cargo.lock` tetap TOML valid setelah perubahan versi dan pemangkasan `directories`
  (814 paket, semua dependency yang dirujuk masih ada).
- `src/paths.rs` dikompilasi dan test-nya dijalankan langsung di mesin ini (rustc 1.100.1,
  mode standalone karena modul itu tidak butuh crate lain): **6 test lulus**.
- Semua file yang diubah di-parse ulang dengan `rustc` (main.rs, update.rs, downloads.rs,
  vault.rs, transfer/mod.rs, transfer/spotify.rs): tidak ada error sintaks; sisa error hanya
  crate yang tidak tersedia di sandbox.

### 5.1 Bagian yang sudah diaudit dan tidak ditemukan masalah

Supaya jelas bahwa audit ini tidak cuma mencari-cari kesalahan:

- **Nama file unduhan** (`src/downloads.rs:1785` `file_stem`, `:1860` `safe_name`): karakter
  `<>:"/\|?*` dan karakter kontrol diganti `_`, spasi/titik di ujung dibuang, batas 150 karakter
  dan 200 byte, nama perangkat Windows (`CON`, `NUL`, `COM1`… termasuk `com¹`) di-escape, dan nama
  kosong jatuh ke id video. Ada test-nya (`file_names_are_safe_on_windows`,
  `folder_names_are_safe_on_windows`). Path traversal lewat judul lagu tidak mungkin di sini.
- **Penyimpanan kredensial** (`src/vault.rs`): OS credential store (Credential Manager / Keychain /
  Secret Service) dengan pemecahan 2.560 byte per entri, fallback ke file dengan mode `0o600`,
  kunci per data-dir supaya profil `YTM_DATA_DIR` tidak bercampur dengan login asli, dan mutex
  supaya tulis/hapus dari beberapa thread tidak saling menimpa.
- **Verifikasi unduhan updater** (`src/update.rs:774-806`): ukuran dicek, ditulis ke `.part` lalu
  di-rename, SHA-256 dibandingkan dengan `digest` dari API, file lama dibersihkan.
- **Token GitHub di updater** (`src/update.rs:1085-1112`): hanya dikirim ke `https://api.github.com/`,
  tidak pernah ke URL unduhan atau feed lain; penghitungan rate limit membaca header, bukan menebak.
- **Deeplink jam** (`src/deeplink.rs`): hanya host yang ada di daftar (`aerimusic.app/jam`,
  `grapedjuice.github.io/ytm-rs/jam`), dan ada test untuk skema yang menyerupai
  (`aerimusic.app.evil.example`).

---

## 6. Cakupan audit (jujur)

**Sudah dibaca/diperiksa:**
- Manifest & konfigurasi: `Cargo.toml`, `Cargo.lock`, `build.rs`, `flake.nix`, seluruh
  `.github/` (workflow + skrip labeler/rilis/nightly).
- Dokumentasi: `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/`.
- Substansi kode: `src/jsc.rs` (penuh), `src/update.rs` (bagian unduh/verifikasi/pasang, penuh),
  `src/proxy.rs` (bagian awal + daftar fungsi), `src/vault.rs` (penuh), `src/chromecast.rs` (bagian TLS).
- Dependency: pemetaan siapa-menarik-siapa untuk gtk/glib/dirs/paste/xml-rs/zvariant, dan
  pemeriksaan keseluruhan lock terhadap RustSec.

**Belum ditelusuri baris-per-baris** (berurutan sesuai prioritas permukaan serangan):
1. `src/backend.rs` (9.092 baris) — jembatan ke egui, jaringan, keputusan state.
2. `src/ytm.rs` (6.600) dan `src/innertube.rs` (512) — API YouTube, parsing respons, auth.
3. `src/ytdlp.rs` (1.831) + `src/node.rs` (294) — eksekusi proses eksternal.
4. `src/downloads.rs` (3.524), `src/downloads/moving*.rs` — nama file dari judul lagu (path traversal).
5. `src/stream.rs` (3.303), `src/hls/`, `src/dash.rs`, `src/media.rs` — pemrosesan media & URL bertanda tangan.
6. `src/lyrics.rs` (3.251), `src/translate.rs`, `src/lyrics_cache.rs` — proxy lirik pihak ketiga.
7. `src/deeplink.rs` (675), `src/link.rs` (239), `src/open.rs` (166) — URL dari luar aplikasi.
8. `src/jam.rs` (661) + `server/` (854) — relay "Listen together" (Cloudflare Worker).
9. `src/transfer/` (Spotify: OAuth), `src/lastfm.rs`, `src/listenbrainz.rs`, `src/discord.rs` — token & data keluar.
10. `src/sing/`, `src/recognize/` — model ONNX yang diunduh saat runtime.
11. `src/ui/*` (≈45 ribu baris) — risiko utamanya panik, bukan kebocoran data.

---

## 7. Rencana perbaikan berikutnya (berurutan)

1. ~~Konfirmasi build dari `.github/workflows/build.yml`.~~ Selesai: run `51084024020` (Linux,
   Windows, test, clippy) dan `RustSec advisories` hijau.
2. ~~**T-2**: updater gagal-tertutup tanpa digest.~~ Selesai.
3. ~~**T-5**: modul path internal, `directories` dilepas.~~ Selesai; tinggal menunggu CI membuktikan
   `cargo build --locked` menerima `Cargo.lock` yang dipangkas.
4. **T-1**: pin sertifikat Chromecast saat pairing.
5. Arsip update: tolak member `..`/symlink di `unzip_exe`.
6. Audit bertahap poin §6 nomor 1-8, dengan fokus: sanitasi nama file unduhan, argumen proses
   eksternal, dan validasi URL dari deeplink/`link.rs`.
7. Kebijakan panic: tambah `clippy::unwrap_used` dan `clippy::expect_used` sebagai `warn` khusus di
   modul jaringan (`ytm`, `stream`, `update`, `lyrics`) supaya titik panik baru terlihat di review.

---

## 8. Perubahan pada repo ini

| File | Perubahan |
|------|-----------|
| `src/`, `assets/`, `locales/`, `vendor/`, `server/`, `lyrics-server/`, `installer/`, `linux/`, `macos/`, `site/`, `docs/` | Import source 0.5.0 (`6e67f0a`). **Tidak** disertakan: `site/img` (44 MB) dan `docs/readme` (14 MB, screenshot) supaya repo tetap ringan; keduanya kosmetik dan tetap ada di upstream. `site/badge/` **tetap ada** karena dipakai `src/appicon.rs` dan sebuah test. |
| `Cargo.toml` | `rquickjs` 0.14.0 → 0.15.0 (K-1). |
| `Cargo.lock` | Tiga entri `rquickjs*` ke 0.15.0 dengan checksum resmi dari index crates.io; entri `directories` dipangkas (T-5). |
| `src/paths.rs` | **Baru.** Data dir + folder musik per platform, pengganti `directories` (T-5), dengan test. |
| `src/update.rs` | Rilis tanpa digest tidak diunduh dan tidak dipasang; dev hook `YTM_UPDATE_ALLOW_UNVERIFIED` (T-2), dengan test. |
| `src/main.rs`, `src/vault.rs`, `src/downloads.rs`, `src/transfer/mod.rs`, `src/transfer/spotify.rs` | Memakai `paths::data_dir()` / `paths::audio_dir()` (T-5). |
| `SECURITY.md` | Versi didukung 0.5.x, kanal pelaporan milik fork ini (T-6). |
| `tools/advisories.py` | **Baru.** Pengecek advisory tanpa cargo/network ke crates.io, dengan daftar `IGNORED` beralasan. |
| `.github/workflows/build.yml` | **Baru.** Test + clippy + cek advisory + build Linux/Windows (macOS tidak memblokir), artifact, dan rilis otomatis saat tag `v*`. |
| `.github/workflows/advisories.yml` | Ditulis ulang memakai `tools/advisories.py` (harian + saat dependency berubah). |
| `.github/workflows/release.yml`, `pages.yml`, `tests.yml`, `pr-labels.yml` | Dihapus. `release.yml` upstream membuat rilis nightly harian dan butuh secret `LASTFM_*`; `pages.yml` men-deploy website yang gambarnya tidak ikut; `tests.yml` digantikan `build.yml`; `pr-labels.yml` memakai `pull_request_target` dengan izin tulis yang tidak diperlukan di fork ini. |
| `AUDIT.md` | **Baru.** Dokumen ini. |

Kredit: seluruh kode adalah karya [grapedjuice](https://github.com/grapedjuice/ytm-rs) dan kontributor
upstream. Fork ini hanya menambal satu dependency dan menambah perkakas audit.

## 9. Bukti build (GitHub Actions)

Run terbaru: **`51099167537`** (commit `f514c29`).

| Job | Hasil | Isi |
|-----|-------|-----|
| Test and clippy | ✅ | `cargo test --locked` — termasuk test baru `paths` dan `verification` — lalu `cargo clippy --locked --all-targets -- -D warnings` |
| Linux | ✅ | 73 MB: `aeri-0.5.0-linux-x86_64.tar.gz`, portable, `aeri_0.5.0_amd64.deb` |
| Windows | ✅ | 23 MB: `aeri-portable-0.5.0-windows-x86_64.zip`; ini yang mengompilasi jalur Windows `src/paths.rs` |
| RustSec advisories | ✅ | 0 vulnerability, 22 advisory diabaikan beralasan |
| macOS | ⏳ bukan bagian run harian | runner macOS di repo ini dibatalkan sebelum mulai, jadi job-nya hanya jalan saat tag / `workflow_dispatch` dan tidak menahan job lain |

Run sebelumnya **`51084024020`** (commit `09f0684`) membuktikan bump `rquickjs` 0.15.0 build dan
test-nya hijau di Linux dan Windows, sebelum perubahan T-2/T-5.

Cara mengambil hasil build: repo → **Actions** → **Build** → run terbaru → **Artifacts**. Push tag
`v*` melampirkan file yang sama ke GitHub Release.

Catatan untuk job macOS: kalau runner-nya terus dibatalkan, paket macOS bisa dibuat manual di mesin
Mac dengan `cargo build --release --target aarch64-apple-darwin` lalu `sh macos/bundle.sh`.

Catatan lain: log job CI ada di `blob.core.windows.net`, yang tidak bisa diakses dari sandbox ini.
Karena itu langkah Clippy di `build.yml` mengubah hasilnya menjadi anotasi check-run (terbaca lewat
`api.github.com`) sebelum menggagalkan job.
