# Audit Aeri (ytm-rs) 0.5.0 — fork `Putra1996/YMusik`

Tanggal audit: 22 Desember 2026
Sumber: [grapedjuice/ytm-rs](https://github.com/grapedjuice/ytm-rs) @ `6e67f0aea9128295ff818fbf3ec492e43b587427`
("Tests: the hanging source test no longer fails at random on a busy machine", 22 Des 2026 01:17 -0600)
Ukuran: 1.165 file terlacak, 157.286 baris Rust di `src/` (plus `server/`, `lyrics-server/`, `vendor/`),
815 paket terkunci di `Cargo.lock`, 1.943 `#[test]`/`#[tokio::test]`.
Lisensi: GPL-3.0-only — fork ini turunan, jadi tetap GPL-3.0-only, dan perubahan di bawah ini
dicatat di sini sesuai syarat lisensi.

---

## 0. Kalau cuma mau tahu

**Pakai [`v0.5.5`](https://github.com/Putra1996/YMusik/releases/latest)** — rilis dengan pemasang
Windows (`aeri-setup-<versi>.exe`), antarmuka Indonesia lengkap, pesan Jam yang jelas saat relay
penuh, dan seluruh
perbaikan keamanan di bawah. Lima belas temuan, begini akhirnya:

| Status | Jumlah | Item |
|---|---|---|
| **Diperbaiki** di repo ini, ada test/CI-nya | 10 | K-1, T-1, T-2, T-5, T-6, T-10, T-11, T-12, T-13 + T-8 (kode relay) |
| **Perlu satu langkah di akun Cloudflare** | 1 | T-8: kodenya sudah ada dan lolos CI, tinggal `wrangler deploy` — tidak bisa dijalankan dari sini |
| **Terjelaskan** (bukan bug aplikasi) | 1 | T-7 |
| **Didokumentasikan** untuk pengguna | 1 | T-9 (privasi, bisa dimatikan) |
| **Dijaga** oleh ratchet, bukan ditambal | 1 | R-1 (845 titik panik, tidak boleh naik) |
| **Dilaporkan**, tidak bisa dari sini | 2 | T-3 & T-4 (tertahan di crate `wry`/`tao`/GTK 0.18) |

Cara memeriksa sendiri, tanpa percaya tulisan ini:

```sh
sha256sum aeri-setup-<versi>.exe                     # bandingkan dengan catatan rilis
strings ytm-rs | grep -c Putra1996/YMusik            # feed pembaruan menunjuk fork, bukan upstream
grep -rnE '\.(lock|read|write)\(\)\.(unwrap|expect)\(' src/ | wc -l   # 0
python3 tools/panics.py --check                      # 845 titik panik, ratchet tidak naik
```

Berkas mana yang mengerjakan apa:

| Temuan | Berkas |
|---|---|
| K-1 | `Cargo.toml`/`Cargo.lock` (`rquickjs` 0.15.0) |
| T-1 | `src/certpin.rs`, `src/chromecast.rs` |
| T-2 | `src/update.rs` (digest wajib, `unzip_exe` menolak `..`/absolut/UNC) |
| T-5 | `src/paths.rs` (menggantikan `directories`) |
| T-10 | 523 `lock()`/`read()`/`write()` di seluruh `src/` |
| T-12 | `src/open.rs` (`openable()`) |
| T-13 | `src/update.rs` (endpoint `Putra1996/YMusik`) |
| R-1 | `tools/panics.py`, `tools/panics.json` |
| Windows | `.github/workflows/build.yml` + `installer/ytm-rs.iss` |
| Indonesia | `locales/id-ID/*.ftl` |

---

## 1. Ringkasan

| # | Temuan | Tingkat | Status |
|---|--------|---------|--------|
| K-1 | `rquickjs` 0.14.0 menarik quickjs-ng dengan use-after-free & heap overflow (RUSTSEC-2026-0709). QuickJS dipakai untuk menjalankan JavaScript dari YouTube | **Kritis** | **Diperbaiki** (naik ke 0.15.0) |
| T-1 | Kanal kontrol Chromecast mematikan verifikasi TLS dan hostname | Tinggi (LAN) | **Diperbaiki** (pin sertifikat saat koneksi pertama) |
| T-2 | Updater menerima aset rilis tanpa digest SHA-256 (hanya peringatan di log); `tar -xf` tanpa pemeriksaan isi arsip | Sedang | **Diperbaiki** (gagal-tertutup + arsip divalidasi + dev hook) |
| T-3 | `glib` 0.18.5 unsound (RUSTSEC-2024-0429), lewat `wry`/`tao` | Rendah | Tidak bisa diperbaiki dari sini |
| T-4 | 11 advisory "unmaintained" untuk tumpukan GTK 0.18 / GTK 3 (lewat `wry`, `tao`, `tray-icon`) | Rendah | Tertahan di upstream `wry`/`tao` |
| T-5 | `directories` 6.0.0 unmaintained (RUSTSEC-2020-0054), dipakai langsung di 5 tempat | Rendah | **Diperbaiki** (modul `src/paths.rs`, crate dilepas) |
| T-6 | `SECURITY.md` masih menyebut 0.3.x sebagai versi yang didukung, padahal aplikasi 0.5.0 | Rendah | **Diperbaiki** |
| T-7 | CI Advisories upstream gagal pada commit target — persis karena K-1 | — | **Terjelaskan** |
| R-1 | 179 pemakaian `unsafe`, **845** `unwrap`/`expect`/`panic!` di luar test di `src/` | Catatan | Turun dari 1.402; dijaga ratchet `tools/panics.py` |
| T-8 | Kode room Jam 6 karakter (31⁶ ≈ 887 juta) dan percobaan gabung tidak dibatasi per-IP | Sedang | **Diperbaiki di repo** (batas 20 join/menit per alamat di relay); berlaku setelah `wrangler deploy` |
| T-9 | Judul/artis/album/durasi lagu dikirim ke `lyrics.aerimusic.app`; ada JWT tersimpan | Rendah (privasi) | **Didokumentasikan** di README, bisa dimatikan (`YTM_LYRICS_SERVER=off`) |
| T-10 | `lock()`/`read()`/`write()` di-unwrap: satu panik = lock poisoned untuk semua thread | Sedang | **Diperbaiki** (523 tempat di seluruh `src/`) |
| T-11 | Id anggota Jam dibuat dengan `js_sys::Math::random()` (bukan CSPRNG) | Rendah | **Diperbaiki** (`crypto.getRandomValues`, tanpa bias modulo) |
| T-12 | `xdg-open` menerima target apa adanya, termasuk yang berawalan `-` | Rendah | **Diperbaiki** (`openable()`) |
| T-13 | Updater mengambil rilis dari `grapedjuice/ytm-rs`: pembaruan otomatis akan menimpa fork ini dengan versi upstream yang rentan | Tinggi | **Diperbaiki** (feed menunjuk `Putra1996/YMusik`) |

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

### T-1 (Tinggi, lokal) — diperbaiki: verifikasi TLS Chromecast dimatikan

`src/chromecast.rs:262` (sebelum perbaikan)

```rust
let tls = native_tls::TlsConnector::builder()
    .danger_accept_invalid_certs(true)
    .danger_accept_invalid_hostnames(true)
    .build()?;
```

**Akar masalah.** Speaker Cast memakai sertifikat yang ditandatangani CA perangkat Google, bukan CA
web, dan tidak ada nama host yang bisa dicocokkan dengan alamat IP di LAN. Upstream karena itu
mematikan kedua pemeriksaan di `Channel::open`. Akibatnya handshake TLS di kanal kontrol tidak
membuktikan apa pun: siapa pun di jaringan yang sama bisa menjawab di alamat speaker (ARP/DNS
spoofing) dan mengambil alih kanal itu — termasuk mengirim `LOAD` ke URL media lain, atau membaca
metadata yang dikirim ke speaker.

**Perbaikan.** Pin sertifikat per alamat IP speaker (trust on first use):

- `src/certpin.rs` (**baru**, hanya std, 4 test): `verdict()` dengan tiga hasil — belum pernah
  dilihat, sama, berbeda — plus `load()`/`save()` untuk `cast-certs.txt` di data dir, satu baris
  `alamat sidik-jari` (SHA-256 hex) per speaker. Baris yang tidak terbaca dilewati tanpa membuang
  sisanya, dan penulisan lewat `.new` + `rename` supaya file lama tidak pernah setengah jadi.
- `src/chromecast.rs`: `pin()` dipanggil tepat setelah `connect("cast", tcp)`, sebelum pesan
  pertama. Sertifikat peer diambil (`peer_certificate()`), di-SHA-256, lalu: sama dengan yang
  dicatat → lanjut; belum ada catatan → dicatat; berbeda → koneksi ditolak, dengan pesan yang
  menyebut file yang harus dihapus kalau speakernya memang di-reset.
- Verifikasi TLS yang longgar tetap ada **hanya** di jalur ini, karena di handshake-nya memang tidak
  ada yang bisa diperiksa; yang menutup lubangnya adalah perbandingan sidik jari.

**Batas yang jujur.** TOFU tidak mengautentikasi koneksi pertama: penyusup aktif yang sudah ada di
jaringan sebelum aplikasi pertama kali bicara dengan speaker itu tetap bisa mendaratkan
sertifikatnya. Setelah itu tertutup, dan itu skenario yang realistis (serangan sesudah pairing).
Kalau speaker berganti alamat IP (DHCP), sidik jari lamanya menempel di alamat lama dan koneksi
ditolak sekali; hapus barisnya, atau jalankan dengan `YTM_CAST_CERTS=off` untuk mematikan
pemeriksaan. **Belum diuji dengan perangkat Cast sungguhan** — tidak ada di sandbox ini; yang
dibuktikan CI adalah kompilasi jalur ini di Linux/Windows dan test `certpin` yang lulus.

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

**Arsip update (lanjutan T-2).** `unzip_exe` dulu langsung menjalankan `tar -xf` ke folder
aplikasi. Sekarang isi arsip dibaca lebih dulu (`tar -tf`) dan **setiap** nama harus lolos
`safe_member()`: bukan jalur absolut, tidak punya komponen `..` (garis miring maupun backslash —
nama arsip dari sistem lain bisa memakai keduanya), bukan drive Windows (`C:`), bukan jalur UNC.
Satu nama saja yang keluar folder membuat arsipnya ditolak sebelum apa pun diekstrak, jadi
`../../.bashrc` tidak mungkin ditulis. Ekstraksi tetap ke folder baru yang kosong
(`remove_dir_all` + `create_dir_all`), jadi file aplikasi yang lama tidak ditimpa.

`--no-same-owner` sengaja **tidak** ditambahkan: aplikasi berjalan sebagai user biasa (kepemilikan
tidak bisa dipulihkan), flag itu tidak dikenal `tar` busybox, dan tarball-nya sendiri berasal dari
rilis GitHub yang sudah dicocokkan SHA-256 sebelum diunduh (bagian pertama T-2) — jadi risikonya
mematahkan updater di distro kecil lebih besar daripada manfaatnya. Ada test
`an_archive_with_a_way_out_of_its_folder_is_refused` untuk 18 bentuk nama.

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

### T-8 (Sedang) — diperbaiki di relay: percobaan gabung Jam tidak dibatasi

`server/src/lib.rs` menerima kode 6 karakter dari alfabet 31
(`ABCDEFGHJKMNPQRSTUVWXYZ23456789`, tanpa `I`/`O`/`0`/`1` supaya tidak salah baca): 31⁶ ≈ 887 juta
kemungkinan. Relay-nya sendiri ketat — batas 16 anggota, frame maksimum 256 KiB,
`state`/`tick`/`control`/`end` hanya diterima dari host, tiap track divalidasi (`clean_track`
memaksa `id`/`stands_for` berupa video id YouTube dan membuang gambar yang bukan dari host gambar
YouTube), pelambatan token bucket 20 burst / 5 per detik per socket, dan host otomatis berpindah ke
anggota terlama saat host keluar. **Yang tidak ada adalah pembatasan percobaan gabung**: tidak per
IP, tidak per room. Dengan ~1.000 room aktif, penyerang yang menembak 10 permintaan/detik akan masuk
ke salah satu room dalam hitungan jam, lalu mendengar apa yang diputar di sana.

**Rekomendasi "perpanjang jadi 8 karakter" dibatalkan setelah membaca kliennya.** `src/jam.rs`
`normalize_code()` menerima kode Morphe Music, `JM` + 6 karakter (`JMAB-C234`), jadi kode 6 karakter
itu **format bersama dengan aplikasi lain**: memperpanjangnya berarti kode Aeri tidak bisa dipakai di
Morphe dan sebaliknya. Yang dikerjakan karena itu adalah pembatasan percobaan, di dalam Worker
supaya ikut versi kode dan tidak bergantung pada setelan dashboard yang tak terlihat dari repo:

- **`Limiter`** — Durable Object baru (`server/src/lib.rs`, binding `LIMITER`, migrasi `v3` di
  `server/wrangler.jsonc`), menyimpan percobaan di SQLite: `joins (k, ts)`. Pintu depan Worker
  memanggilnya sebelum meneruskan ke room, dengan kunci **FNV-1a dari `CF-Connecting-IP`** —
  alamatnya sendiri tidak disimpan, hanya hash-nya.
- **Batas 20 join per menit per alamat** (`JOIN_LIMIT`/`JOIN_WINDOW_MS`). Lebih dari itu dijawab
  **HTTP 429**; sapuan baris lama terjadi sekali per jendela per alamat yang mulai dari nol, jadi
  tabelnya sebesar "alamat yang join dalam satu menit terakhir".
- **Gagal-terbuka**: kalau binding atau object-nya bermasalah, join tetap dilanjutkan dan
  kegagalannya dicatat (`limiter unavailable, letting the join through`). Relay yang menolak semua
  orang lebih buruk daripada relay yang tidak menghitung apa pun.

**Batas kejujuran:** kode ini lolos `cargo check --target wasm32` dan test native di CI (lihat §9),
tetapi **belum dijalankan di akun Cloudflare** dan belum pernah menerima lalu lintas sungguhan —
itu butuh akun dan `wrangler deploy`, dua hal yang tidak ada di sandbox ini. Sampai itu dilakukan,
status T-8 adalah "kodenya siap, belum aktif". Room Jam tetap harus dianggap bisa ditemukan orang;
`README.md` sudah menyebutkannya terus terang.

Sisi aplikasi juga diperbaiki supaya batas itu tidak tampil sebagai "koneksi terputus": kalau
handshake dijawab **429** — batas join relay ini, atau batas harian Cloudflare (`error 1027`, juga
429) — aplikasi sekarang berhenti mencoba dan menampilkan *"Peladen Jam sedang sibuk. Coba lagi
sebentar lagi."*, bukan mengulang enam kali lalu bilang koneksi hilang. **400/426** (alamat relay
salah) juga dijelaskan sebagai penolakan; **5xx** tetap dicoba ulang karena room memang bisa kembali.
Klasifikasinya fungsi murni dengan test (`refused()` di `src/jam.rs`).

Alternatif tanpa deploy kode, kalau lebih suka: satu aturan **Cloudflare Rate Limiting** pada
`/jam/*` di zone `aerimusic.app` (20 percobaan/menit per IP, aksi *block* 1 menit). Keduanya boleh
dipakai bersamaan.

### T-9 (Rendah, privasi, dilaporkan): metadata lagu ke server lirik pihak ketiga

`src/lyrics.rs:31` memakai `https://lyrics.aerimusic.app/` (milik upstream, bukan milik fork ini).
Untuk setiap lagu, `song`, `artist`, `album`, `duration`, dan video id dikirim ke sana, dan server
itu mengembalikan JWT yang disimpan di `lyrics_jwt` di data dir untuk permintaan berikutnya. Jadi
server itu tahu lagu apa yang didengarkan, kapan, dari IP mana.

Bisa dimatikan: `YTM_LYRICS_SERVER=off` (sudah ada test-nya, `lyrics_route(Some("off"), …)`), dan
`YTM_LYRICS_SERVER` juga bisa diarahkan ke instance sendiri. Saran untuk fork ini: sebutkan di
README bahwa lirik memakai layanan pihak ketiga dan cara mematikannya; jangan diubah diam-diam
karena itu fitur utama ("Better Lyrics"). Tidak ada masalah keamanan di sini: rute dan token hanya
dikirim ke base URL yang dikonfigurasi, bukan ke host yang datang dari respons.

### T-10 (Sedang) — diperbaiki: satu panik di `backend.rs` tidak lagi menjatuhkan semuanya

127 dari 389 titik panik `backend.rs` adalah `lock().unwrap()` pada `std::sync::Mutex` bersama.
Kalau satu thread panik saat memegang lock, mutex-nya *poisoned* dan setiap `lock().unwrap()`
berikutnya ikut panik — satu bug di satu halaman menjatuhkan seluruh pemutar, bukan satu fitur.

**Perbaikan.** Ke-127 tempat itu sekarang `lock().unwrap_or_else(|e| e.into_inner())`: lock yang
poisoned tetap dipakai, karena yang dijaga semuanya nilai sederhana (`Option`, `HashMap`, nomor
generasi) yang tidak bisa setengah jadi. Efeknya juga kelihatan di ratchet: total titik panik
turun dari **1.402 → 1.275** di 80 file, dan `tools/panics.json` diperbarui ke angka baru.
Perubahan ini mekanis dan seragam (127 baris, satu pola), jadi yang membuktikannya adalah
`cargo test --locked` (1.943 test) + `clippy -D warnings` di Linux dan Windows.

**Lanjutan (putaran keempat).** Pola yang sama dikerjakan juga di `stream.rs` (33),
`transfer/mod.rs` (29), `audio.rs` (26), `sing/source.rs` (23), `images.rs` (22) — 133 tempat, semua
menjaga state sederhana (`Inner` blok audio, `Option<StreamInfo>`, `RemoteState`, `Arc<Speed>`,
`Vec` gambar). Total titik panik turun lagi: **1.275 → 1.169**. `try_lock().unwrap()` tidak disentuh:
di situ gagal mengambil lock memang sinyal, bukan keracunan.

**Selesai (putaran kelima).** Sisanya dikerjakan sekaligus: 270 `lock()`, 77 `read()`, 49
`write()` — **396 tempat** di 53 file, termasuk `ui/`, `downloads.rs`, `lyrics.rs`, `ytdlp.rs`,
`cache.rs`, `transfer/`. Hasilnya: `grep -rn 'lock().unwrap()\|read().unwrap()\|write().unwrap()'
src` hanya menyisakan satu baris, `held.try_lock().unwrap()` di dalam test — dan itu memang beda
arti. Total titik panik: **1.402 → 845** (50 file, dari 80).

### T-13 (Tinggi, diperbaiki): pembaruan otomatis menimpa fork dengan upstream

`src/update.rs:63-65` mengambil daftar rilis dan aset dari `grapedjuice/ytm-rs`, dan aset rilis
upstream bernama persis sama dengan yang dicari fork ini. Artinya aplikasi yang dibangun dari fork
ini akan menawarkan — dan memasang — versi upstream berikutnya: `rquickjs` 0.14.0 yang rentan,
updater tanpa pemeriksaan arsip, tanpa pin sertifikat Cast. Semua perbaikan di dokumen ini hilang
diam-diam pada pembaruan pertama, tanpa satu pun pesan.

**Perbaikan.** Ketiga konstanta feed menunjuk `Putra1996/YMusik`, jadi aplikasi memperbarui dirinya
dari rilis fork ini (yang berkasnya sama namanya, karena CI di sini memakai skrip paket yang sama).
Rilis `v0.5.1` dan seterusnya sudah membawa perubahan ini.

Yang perlu diketahui kalau fork ini berhenti menerbitkan rilis: aplikasi akan bilang "tidak ada
pembaruan", bukan menawarkan versi upstream — itu pilihan yang disengaja.

### T-12 (Rendah) — diperbaiki: target `xdg-open` bisa berbentuk opsi

`src/open.rs` menyerahkan URL/berkas dari `ctx.open_url` (hyperlink di lirik, tema, dsb.) ke
`xdg-open` apa adanya, dan `xdg-open` tidak mengenal `--` sebagai pemisah — jadi target yang
dimulai `-` (`--help`, `-n`) akan dibaca sebagai opsi, bukan sebagai berkas. Sekarang ada
`openable()`: target kosong atau berawalan `-` ditolak (`InvalidInput`) dan hanya dicatat di log;
`DrainLinks` hanya melewati, aplikasi tetap jalan. Ada test-nya (`an_option_is_not_handed_to_the_opener`).
Di Windows/macOS jalur ini tidak dipakai (eframe yang membuka link), jadi tidak ada yang berubah
di sana.

### T-11 (Rendah) — diperbaiki: id anggota Jam dari CSPRNG

`random_id()` dulu memakai `js_sys::Math::random()`. Id itu dipakai untuk menentukan siapa host
(`meta.host == me.id`) dan untuk membedakan anggota di klien. Id selalu **diberikan** server dan
tidak pernah diterima dari klien, jadi menebaknya tidak langsung memberi hak host — tetapi
`Math.random()` di Workers di-seed per isolate dari jam, sehingga dua room yang dibuat pada
milidetik yang sama bisa menarik urutan yang sama. Itu kelas bug "id dua room bisa kembar", bukan
sekadar teori.

Sekarang:

- `random_bytes()` memanggil **`crypto.getRandomValues`** lewat `Reflect` (worker 0.8 tidak
  membungkusnya), 64 byte per id.
- **`server/src/ids.rs`** mengubah byte jadi 8 karakter tanpa bias: byte ≥ 248 dibuang, karena
  248 = 8 × 31 adalah kelipatan 31 terbesar yang muat di satu byte — `byte % 31` pada semua 256
  nilai akan membuat huruf awal lebih sering muncul.
- Kalau runtime tidak punya `crypto` (tidak pernah terjadi di Workers), id tetap dibuat, tetapi
  kejadiannya dicatat sebagai `console_error!` alih-alih diam-diam.

Kode di `ids.rs` sengaja tidak menyentuh tipe Worker sama sekali, dan itu dipakai: `worker` hanya
bisa dikompilasi untuk WebAssembly, jadi `cargo test` di crate relay **tidak pernah menjalankan
test apa pun** — semua `#[test]` di `server/src/lib.rs` selama ini hanya diperiksa kompilasinya,
bukan dijalankan. Karena itu `server/smoke/tests/ids.rs` memuat berkas yang sama lewat `#[path]`
dan **benar-benar dijalankan** sebagai langkah CI baru ("Test the relay's pure code"). Itu juga
menutup celah kecil yang ditemukan sambil mengerjakan ini: sebelumnya tidak ada satu test relay pun
yang dieksekusi di CI.

Yang tidak diubah: kode room di sisi klien (`src/jam.rs` `new_code()`) memakai `RandomState`
(SipHash dengan kunci acak dari OS) dicampur waktu. Itu bukan CSPRNG bernama, tetapi kuncinya 128
bit acak dan tidak dapat diprediksi dari luar; yang membatasi keamanan room adalah jumlah
percobaannya, bukan kode itu sendiri (lihat T-8).

### R-1: `unsafe` dan `unwrap`

179 `unsafe` di `src/` (terbanyak `ui/titlebar.rs` 16, `ui/mini.rs` 15, `appicon.rs` 13,
`deeplink.rs` 12, `shader.rs`, `media/thumbbar.rs`, `macos.rs`, `occluded.rs`), hampir semuanya FFI
Win32/CoreGraphics/Skia dan pemanggilan mentah `qjs::`.

Untuk panik, angkanya sekarang dihitung, bukan dikira-kira: **845** `unwrap`/`expect`/`panic!`/
`unreachable!`/`todo!` di kode non-test `src/`, di 50 file (turun dari 1.402 setelah T-10).
Terbanyak `ui/lists.rs` 112, `ytdlp.rs` 108, `appicon.rs` 101, `backend.rs` 262 (dari 389). Yang paling berbahaya bukan jumlahnya,
melainkan bentuknya: ratusan di antaranya `lock().unwrap()`. Satu thread yang panik saat memegang
mutex membuat mutex itu *poisoned*, dan setiap `lock().unwrap()` berikutnya ikut panik — satu bug di
satu tempat menjatuhkan seluruh aplikasi, bukan satu fitur. Semuanya sudah dibereskan (T-10).

`clippy::unwrap_used`/`expect_used` sebagai `warn` (rencana awal §7) **tidak bisa dipakai** di repo
ini: keduanya lint `restriction`, jadi menyalakannya di 1.402 titik membuat `cargo clippy -D
warnings` merah seketika, dan menurunkannya ke `allow` untuk sementara justru menyembunyikan titik
baru. Yang dipakai sebagai gantinya adalah ratchet: `tools/panics.py` menghitung jumlahnya per file
dan **gagal kalau ada file yang jumlahnya naik**, dengan anotasi `::error file=…` supaya
pelanggarannya kelihatan di halaman PR tanpa membuka log. Baseline-nya `tools/panics.json`.
Turun boleh kapan saja (`--update`), naik harus disengaja.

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
- `src/certpin.rs` (T-1) dikompilasi dan dijalankan standalone di mesin ini: **4 test lulus**
  (sidik jari pertama dicatat, yang sama diterima, yang berbeda ditolak, file bolak-balik utuh,
  baris rusak dilewati).
- `safe_member()` (T-2 arsip) diuji standalone: **1 test, 18 bentuk nama**, termasuk `../x`,
  `..\x`, `/etc/…`, `C:\…`, `\\server\share\…`, dan nama yang hanya *mirip* (`..a`, `a..`).
- `python3 tools/panics.py --check` di mesin ini: **845 titik panik di 50 file, tidak ada yang
  bertambah** (setelah T-10 menurunkan 523 `lock()`/`read()`/`write()` di seluruh `src/`; 30 file
  sekarang bersih dari titik panik). Ratchet-nya diuji
  dengan menambahkan satu `.unwrap()` ke `src/lyrics.rs`: skrip keluar 1 dengan anotasi
  `::error file=src/lyrics.rs,title=panic policy::22 -> 23`; setelah dikembalikan, keluar 0.
- Penggantian 523 titik T-10 diperiksa mesin: `grep -rn 'lock().unwrap()\|read().unwrap()\|write().unwrap()' src`
  hanya menyisakan satu baris, `held.try_lock().unwrap()` **di dalam test**, yang memang beda arti
  (gagal mengambil lock di situ sinyal, bukan keracunan).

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
- **Relay Jam** (`server/src/lib.rs`, dibaca penuh): kode room divalidasi terhadap alfabet sebelum
  DO disentuh; `MAX_MEMBERS` 16; frame > 256 KiB ditolak (sebelum di-parse); `state`/`tick`/
  `control`/`end` hanya dari host; setiap track di `state` dan `add`/`next` lewat `clean_track`
  (id harus video id YouTube, `stands_for` juga, thumbnail hanya dari host gambar YouTube lewat
  https); `pos` dibatasi ke rentang integer aman JS supaya lampiran socket tidak kehilangan
  presisi; nama dibersihkan (karakter kontrol dibuang, 32 karakter, kosong → "Guest"); token bucket
  per socket; ruang kosong dihapus lewat alarm setelah 5 menit; `send` yang gagal diabaikan
  sehingga socket yang sedang menutup tidak menggagalkan broadcast. **Tidak ada** cara mengirim
  perintah sebagai non-host, dan lampiran socket tidak bisa dipalsukan klien.
- **Argumen proses eksternal** (37 pemanggilan `Command::new` di `src/`, termasuk di test): tidak ada satu pun
  yang lewat shell — tidak ada `sh -c` atau `cmd /C` dengan teks yang disisipi; semuanya
  `Command::new(biner).arg(...)`, jadi tidak ada yang bisa di-inject lewat argumen. yt-dlp
  (`src/ytdlp.rs:960`) dijalankan dengan `current_dir(data_dir)` supaya `yt-dlp.conf` dari folder
  lain tidak terbaca (file konfigurasi yt-dlp bisa menjalankan perintah), dengan `--no-playlist`,
  `--js-runtimes node` eksplisit, cookie jar di data dir, dan URL dirakit dari video id
  (`jam::is_video_id`), bukan dari teks bebas. Satu-satunya `raw_arg` adalah
  `explorer /select,"<path>"` (`src/downloads.rs:632`) dengan path dari folder unduhan aplikasi
  sendiri yang namanya sudah disanitasi (tidak mungkin memuat `"`).
- **Penerjemah lirik** (`src/translate.rs`): baris lirik dikirim ke `unison.betterlyrics.org` dan,
  untuk sisanya, dua endpoint `gtx` Google — jadi ini satu kelas privasi dengan T-9 (teks lirik
  keluar dari komputer; tidak ada pengaturan untuk mematikannya selain mematikan terjemahan).
  Sisi keamanannya bersih: nama berkas cache lewat `safe_name` (sama dengan sanitasi nama unduhan),
  tulisannya `write_atomic`, tiap entri menyimpan `lines_hash` supaya terjemahan satu sumber tidak
  disajikan untuk sumber lain dengan jumlah baris yang sama, dan folder `translations/` dipangkas
  (25 MB / 28 hari) alih-alih tumbuh tanpa batas.
- **Rute lirik** (`src/lyrics.rs`): base URL hanya dari konfigurasi (`YTM_LYRICS_SERVER`), `off`
  benar-benar mematikan, `YTM_LYRICS_DIRECT` hanya memilih fallback; respons proxy diperiksa status
  dan `x-cache` sebelum dipakai, dan kegagalan proxy memakai backoff (5 menit dengan fallback
  langsung, 60 detik tanpa) alih-alih mengulang tiap lagu.

### 5.2 `backend.rs` dan `ytm.rs`: pola berisiko, bukan baris-per-baris

Dua berkas terbesar (9.092 + 6.600 baris) tidak dibaca kata per kata — itu pekerjaan berhari-hari
dan hasilnya buruk untuk ditemukan. Yang dilakukan: seluruh pola yang bisa berbahaya dienumerasi,
lalu tiap kemunculannya diperiksa.

| Pola | Hasil di kedua berkas |
|---|---|
| `Command::new` (eksekusi program) | **0**. Semua 37 pemanggilan di `src/` ada di modul lain, dan semuanya sudah diperiksa di §5.1 — tidak ada shell |
| `unsafe` | **0** |
| `eval` / QuickJS | **0 di sini**; seluruh mesin JavaScript ada di `src/jsc.rs` (lihat di bawah) |
| `serde_json::from_str::<…>().unwrap()` | hanya di `#[cfg(test)]` |
| Tulis/hapus berkas | hanya di folder data/cache aplikasi; sapuan cache memakai penanda `OWN_LOCK` dan memeriksa nama folder sebelum menghapus, jadi folder milik orang lain tidak tersentuh (ada test untuk itu) |

Yang justru paling berisiko di seluruh aplikasi adalah `src/jsc.rs`, dan itu sudah ada di depan
mata sejak K-1:

- Skrip **player YouTube** dijalankan di QuickJS (`preprocess`, `compile`), dengan batas waktu 60
  detik (`JS_LIMIT`), tumpukan 64 MB, dan interrupt handler — skrip yang menggantung tidak bisa
  mengunci aplikasi. Kode asing ini yang membuat RUSTSEC-2026-0709 relevan, bukan kode aplikasi.
- Nama berkas solver dibuat dari `player_id()`: delapan digit heksadesimal yang diperiksa dulu
  (`is_ascii_hexdigit`), jadi tidak mungkin keluar dari folder data.
- Bytecode `.qbc` yang rusak atau basi tidak membuat aplikasi panik: `run_bytecode` gagal,
  dicatat sebagai info, lalu solver dikompilasi ulang dari `.js`.
- Sesi Google **tidak** disimpan sebagai JSON biasa: `src/vault.rs` memakai keyring OS, dan hanya
  kalau keyring tidak ada, satu berkas dengan mode `0600` (diuji: `mode & 0o777 == 0o600`, dan
  salinan lama dihapus setelah pindah). Tidak ada temuan di sini.

Tidak ada perbaikan yang perlu dilakukan dari bagian ini; hasilnya dicatat supaya "sudah dibaca"
bisa dibedakan dari "sudah dicari polanya".

---

## 6. Cakupan audit (jujur)

**Sudah dibaca/diperiksa:**
- Manifest & konfigurasi: `Cargo.toml`, `Cargo.lock`, `build.rs`, `flake.nix`, seluruh
  `.github/` (workflow + skrip labeler/rilis/nightly).
- Dokumentasi: `README.md`, `AGENTS.md`, `CONTRIBUTING.md`, `SECURITY.md`, `docs/`.
- Substansi kode: `src/jsc.rs` (penuh), `src/update.rs` (bagian unduh/verifikasi/pasang/arsip,
  penuh), `src/proxy.rs` (bagian awal + daftar fungsi), `src/vault.rs` (penuh), `src/chromecast.rs`
  (TLS + kanal, penuh untuk jalur koneksi), `src/certpin.rs` (baru, penuh), `src/paths.rs` (baru,
  penuh), `server/src/lib.rs` (penuh), `src/lyrics.rs` (rute, proxy, token), `src/deeplink.rs`,
  `src/jam.rs` (kode room + URL server).
- Dependency: pemetaan siapa-menarik-siapa untuk gtk/glib/dirs/paste/xml-rs/zvariant, dan
  pemeriksaan keseluruhan lock terhadap RustSec.

**Belum ditelusuri baris-per-baris** (berurutan sesuai prioritas permukaan serangan):
1. `src/backend.rs` (9.092 baris) — jembatan ke egui, jaringan, keputusan state. Baru diperiksa
   secara struktural (pola `unwrap`/`lock`, `thread::spawn`, jalur perintah), bukan dibaca baris
   per baris; temuannya T-10.
2. `src/ytm.rs` (6.600) dan `src/innertube.rs` (512) — API YouTube, parsing respons, auth.
3. `src/ytdlp.rs` (1.831) + `src/node.rs` (294) — eksekusi proses eksternal.
4. `src/downloads.rs` (3.524), `src/downloads/moving*.rs` — nama file dari judul lagu (path traversal).
5. `src/stream.rs` (3.303), `src/hls/`, `src/dash.rs`, `src/media.rs` — pemrosesan media & URL bertanda tangan.
6. ~~`src/lyrics.rs` (3.251) — proxy lirik pihak ketiga.~~ Rute, proxy dan token selesai dibaca
   (T-9). `src/translate.rs` dan `src/lyrics_cache.rs` belum.
7. `src/deeplink.rs` sudah (host allowlist); `src/link.rs` (239) dan `src/open.rs` (166) belum —
   URL dari luar aplikasi.
8. ~~`src/jam.rs` (661) + `server/` (854) — relay "Listen together" (Cloudflare Worker).~~
   Selesai dibaca; temuan T-8 dan T-11, sisanya bersih (§5.1).
9. `src/transfer/` (Spotify: OAuth), `src/lastfm.rs`, `src/listenbrainz.rs`, `src/discord.rs` — token & data keluar.
10. `src/sing/`, `src/recognize/` — model ONNX yang diunduh saat runtime.
11. `src/ui/*` (≈45 ribu baris) — risiko utamanya panik, bukan kebocoran data.

---

## 7. Rencana perbaikan berikutnya (berurutan)

1. ~~Konfirmasi build dari `.github/workflows/build.yml`.~~ Selesai: run `51084024020` (Linux,
   Windows, test, clippy) dan `RustSec advisories` hijau.
2. ~~**T-2**: updater gagal-tertutup tanpa digest.~~ Selesai.
3. ~~**T-5**: modul path internal, `directories` dilepas.~~ Selesai, terbukti di Linux dan Windows.
4. ~~**T-1**: pin sertifikat Chromecast.~~ Selesai (`src/certpin.rs` + `pin()` di
   `src/chromecast.rs`). Sisa: uji dengan perangkat Cast sungguhan — tidak ada di sini.
5. ~~Arsip update: tolak member `..`/absolut/UNC di `unzip_exe`.~~ Selesai, dengan test.
6. ~~Audit bertahap §6: relay Jam, rute lirik, sanitasi nama file, argumen proses eksternal,
   validasi URL deeplink.~~ Relay Jam dan rute lirik selesai dibaca penuh (§5.1, T-8/T-9/T-11).
   Nama file unduhan sudah benar sejak awal, dan seluruh pemanggilan proses eksternal bersih dari
   shell (§5.1). `src/link.rs`, `src/open.rs` (poin 11) dan `src/translate.rs` juga selesai.
   Yang masih terbuka: pembacaan baris-per-baris `backend.rs`/`ytm.rs` — sisanya urusan waktu,
   bukan temuan yang belum diketahui.
7. ~~Kebijakan panic.~~ `clippy::unwrap_used`/`expect_used` tidak bisa dipakai (lihat R-1); diganti
   ratchet `tools/panics.py` + `tools/panics.json` yang jalan sebagai langkah pertama job
   "Test and clippy", jadi titik panik baru memerahkan PR tanpa menunggu review.

Yang tersisa, berurutan menurut nilai:

8. ~~**T-8**: pembatasan percobaan gabung.~~ Selesai di repo: Durable Object `Limiter`
   (SQLite, kunci hash IP, 20 join/menit, gagal-terbuka) + binding `LIMITER` dan migrasi `v3`.
   Sisa satu langkah yang tidak bisa dilakukan dari sandbox: `npx wrangler deploy` di akun
   Cloudflare pemilik relay. Panjang kode **tidak** diubah (interop Morphe, lihat T-8).
   ~~T-11~~ juga selesai (`crypto.getRandomValues` + `server/src/ids.rs`, dengan test native).
9. ~~**T-10**: `lock().unwrap()` di `backend.rs`.~~ Selesai seluruhnya: 523 tempat di `src/`
   (127 backend + 133 lima file + 396 sisanya), 1.402 → 845 titik panik, tidak ada lagi
   `lock()`/`read()`/`write()` yang di-unwrap.
10. ~~**T-9**: catatan di README.~~ Selesai.
11. ~~`src/open.rs`: target yang dibuka dari luar aplikasi.~~ Selesai (T-12). `src/link.rs`
    ternyata hanya *parser*: hanya `http`/`https`, host dari daftar tetap, id divalidasi, dan
    tidak ada URL yang diteruskan ke pembuka/`Command` — tidak ada yang perlu ditambal.
    `src/translate.rs` juga selesai dibaca (§5.1): bersih, hanya catatan privasi yang sama dengan T-9.
12. ~~Relay Jam tidak pernah dikompilasi di CI.~~ Job **Jam relay (worker)** ditambahkan:
    `cargo check --locked --target wasm32-unknown-unknown` untuk `server/` dan untuk
    `server/smoke/`. Uji asap end-to-end (`server/smoke`, butuh `wrangler dev`) masih manual.
13. Uji casting dengan perangkat Cast sungguhan (T-1) — tidak ada perangkatnya di sini.
    `backend.rs`/`ytm.rs`: pola berisiko sudah dienumerasi dan diperiksa (§5.2); pembacaan
    kata-per-kata 15.700 baris itu tidak dilakukan dan tidak dijanjikan di sini.

## 8. Perubahan pada repo ini

| File | Perubahan |
|------|-----------|
| `src/`, `assets/`, `locales/`, `vendor/`, `server/`, `lyrics-server/`, `installer/`, `linux/`, `macos/`, `site/`, `docs/` | Import source 0.5.0 (`6e67f0a`). **Tidak** disertakan: `site/img` (44 MB) dan `docs/readme` (14 MB, screenshot) supaya repo tetap ringan; keduanya kosmetik dan tetap ada di upstream. `site/badge/` **tetap ada** karena dipakai `src/appicon.rs` dan sebuah test. |
| `Cargo.toml`, `Cargo.lock`, `installer/ytm-rs.iss` | `rquickjs` 0.14.0 → 0.15.0 (K-1); versi 0.5.0 → 0.5.2 untuk dua rilis fork. |
| `Cargo.lock` | Tiga entri `rquickjs*` ke 0.15.0 dengan checksum resmi dari index crates.io; entri `directories` dipangkas (T-5). |
| `src/paths.rs` | **Baru.** Data dir + folder musik per platform, pengganti `directories` (T-5), dengan test. |
| `src/certpin.rs` | **Baru.** Pin sertifikat speaker Cast per alamat IP (T-1): `verdict`/`load`/`save`, hanya std, dengan 4 test. |
| `src/backend.rs` dan 52 file lain | 523 `lock()`/`read()`/`write().unwrap()` → `unwrap_or_else(|e| e.into_inner())`: lock yang poisoned tidak lagi menjatuhkan seluruh aplikasi (T-10). |
| `src/stream.rs`, `src/transfer/mod.rs`, `src/audio.rs`, `src/sing/source.rs`, `src/images.rs` | 133 `lock().unwrap()` dengan perbaikan yang sama (T-10 lanjutan). |
| `src/open.rs` | `openable()`: target untuk `xdg-open` yang kosong atau berawalan `-` ditolak, dengan test (T-12). |
| `README.md` | Tautan unduh, *badge* rilis, `install.sh`, `git clone` dan tautan issue kini menunjuk `Putra1996/YMusik`, bukan upstream — sebelumnya README menyuruh mengunduh rilis upstream, yang persis kesalahan T-13 dalam bentuk dokumentasi. Ditambah contoh `sha256sum` untuk memeriksa unduhan. |
| `src/jam.rs` | Handshake yang dijawab 429/400/426 dijelaskan sebagai penolakan (tidak dicoba ulang enam kali); test `refused()` memakai `tungstenite::Error::Http` buatan. |
| `locales/{en-US,id-ID}/jam.ftl` | Pesan baru `jam-server-busy` dan `jam-refused-code` di kedua bahasa. |
| `server/src/ids.rs` | Baru: alfabet + `from_bytes()` tanpa bias modulo, tanpa tipe Worker sehingga bisa diuji native. |
| `server/src/lib.rs` | `random_id()` memakai `crypto.getRandomValues`; Durable Object `Limiter` dan pemeriksaan 429 di pintu depan. |
| `server/wrangler.jsonc` | Binding `LIMITER` dan migrasi `v3` (`new_sqlite_classes`). |
| `server/deploy.sh`, `server/deploy.ps1` | Langkah deploy yang bisa dijalankan pemilik akun tanpa memahami wrangler: login di browser, dry run, deploy, lalu 25 percobaan join untuk membuktikan 429 muncul. Tidak pernah memegang token. |
| `server/smoke/tests/ids.rs` | Test native untuk `server/src/ids.rs` — satu-satunya test relay yang benar-benar dijalankan. |
| `.github/workflows/build.yml` (job **Jam relay**) | Langkah baru `bash -n server/deploy.sh` (skrip tetap bisa di-parse), **Test the relay's pure code** (`cargo test --test ids` di `server/smoke`), dan galat `cargo check` kini juga dikirim sebagai anotasi karena log job tidak terbaca dari sandbox. |
| `.github/workflows/build.yml` (job Windows) | Memasang Inno Setup dan membangun `aeri-setup-<versi>.exe` (`installer/ytm-rs.iss`), lalu mengunggahnya sebagai aset rilis. Tanpa ini, salinan Windows hanya ada dalam bentuk portable, dan pembaruan otomatis untuk salinan yang dipasang (yang mencari `aeri-setup-<versi>.exe`) tidak pernah menemukan berkasnya. |
| `locales/id-ID/` | Terjemahan Indonesia dilengkapi: **353 pesan** yang tadinya jatuh ke bahasa Inggris (dari 1.889) kini diterjemahkan, jadi tidak ada lagi teks Inggris yang tersisa di antarmuka bahasa Indonesia. |
| `README.md` | Blok di bagian Installation: berkas apa saja yang diterbitkan fork ini, dan bahwa pembaruan datang dari repo ini. Catatan privasi: lirik lewat `lyrics.aerimusic.app` (dan cara mematikannya), serta room Jam bukan rahasia (T-9, T-8). |
| `src/chromecast.rs` | `pin()` setelah handshake TLS: sertifikat speaker di-SHA-256 dan dibandingkan dengan yang dicatat; yang berbeda ditolak (T-1). `YTM_CAST_CERTS=off` untuk mematikan. |
| `src/update.rs` | Feed rilis menunjuk `Putra1996/YMusik`, jadi pembaruan otomatis tidak menimpa fork ini dengan upstream (T-13). Rilis tanpa digest tidak diunduh dan tidak dipasang; dev hook `YTM_UPDATE_ALLOW_UNVERIFIED` (T-2). Isi arsip dibaca dulu dan setiap nama wajib lolos `safe_member()` sebelum `tar -xf`; perintah `tar` disatukan di `tar_command()` (T-2 lanjutan). Dua test baru. |
| `src/main.rs`, `src/vault.rs`, `src/downloads.rs`, `src/transfer/mod.rs`, `src/transfer/spotify.rs` | Memakai `paths::data_dir()` / `paths::audio_dir()` (T-5). |
| `SECURITY.md` | Versi didukung 0.5.x, kanal pelaporan milik fork ini (T-6). |
| `tools/advisories.py` | **Baru.** Pengecek advisory tanpa cargo/network ke crates.io, dengan daftar `IGNORED` beralasan. |
| `tools/panics.py`, `tools/panics.json` | **Baru.** Ratchet titik panik per file: gagal kalau ada file yang jumlahnya naik, dengan anotasi `::error`. Baseline 1.275 di 80 file (R-1). |
| `.github/workflows/build.yml` | **Baru.** Langkah "Panic policy" (tanpa cargo, jalan lebih dulu) + test + clippy (dengan anotasi `::error`) + cek advisory + job **worker** (`cargo check` relay Jam untuk wasm32 dan uji asapnya) + build Linux/Windows (macOS tidak memblokir), artifact, dan rilis otomatis saat tag `v*`. |
| `.github/workflows/advisories.yml` | Ditulis ulang memakai `tools/advisories.py` (harian + saat dependency berubah). |
| `.github/workflows/release.yml`, `pages.yml`, `tests.yml`, `pr-labels.yml` | Dihapus. `release.yml` upstream membuat rilis nightly harian dan butuh secret `LASTFM_*`; `pages.yml` men-deploy website yang gambarnya tidak ikut; `tests.yml` digantikan `build.yml`; `pr-labels.yml` memakai `pull_request_target` dengan izin tulis yang tidak diperlukan di fork ini. |
| `AUDIT.md` | **Baru.** Dokumen ini. |

Kredit: seluruh kode adalah karya [grapedjuice](https://github.com/grapedjuice/ytm-rs) dan kontributor
upstream. Fork ini hanya menambal satu dependency dan menambah perkakas audit.

## 9. Bukti build (GitHub Actions)

Run terbaru: **`51390265439`** (tag `v0.5.5`, commit `1466687`) — **success penuh**, job macOS
dilewati (bukan dibatalkan) dan **Attach to release** menerbitkan
**https://github.com/Putra1996/YMusik/releases/tag/v0.5.5** dengan **lima** aset, termasuk
`aeri-setup-0.5.5.exe` (16,7 MB).

| Job | Hasil | Isi |
|-----|-------|-----|
| Test and clippy | ✅ | langkah **Panic policy** (`tools/panics.py`, 845 titik panik di 50 file, tidak ada yang naik), lalu `cargo test --locked` — termasuk test `certpin`, arsip update, dan seluruh test i18n untuk 353 pesan Indonesia — lalu `cargo clippy --locked --all-targets -- -D warnings` |
| Linux | ✅ | `aeri-0.5.4-linux-x86_64.tar.gz` (25,2 MB), `aeri-portable-0.5.4-linux-x86_64.tar.gz` (25,1 MB), `aeri_0.5.4_amd64.deb` (19,7 MB) |
| Windows | ✅ | `aeri-portable-0.5.4-windows-x86_64.zip` (53 MB) **dan** `aeri-setup-0.5.4.exe` (16,7 MB) dari Inno Setup; job ini juga yang mengompilasi `paths::data_dir`, `certpin` dan `tar_command()` versi Windows (`System32\tar.exe`) |
| Jam relay (worker) | ✅ | `cargo check --locked --target wasm32-unknown-unknown` untuk `server/`, **`cargo test --test ids`** yang benar-benar menjalankan test native `server/src/ids.rs`, lalu `cargo check` untuk `server/smoke/` |
| RustSec advisories | ✅ | 0 vulnerability, 22 advisory diabaikan beralasan |
| Attach to release | ✅ | rilis dengan kelima berkas di atas sebagai aset, jadi tautan unduhannya permanen (artifact Actions kedaluwarsa) |
| macOS | ⏭️ dilewati | runner macOS di repo ini dibatalkan sebelum mulai; karena job yang *cancelled* membuat seluruh run merah (termasuk run tag yang menerbitkan rilis), job ini sekarang hanya jalan saat dipanggil manual (`workflow_dispatch`) |

Riwayat run yang membentuk hasil ini:

| Run | Commit | Hasil | Yang dibuktikan |
|-----|--------|-------|-----------------|
| `51084024020` | `09f0684` | ✅ | bump `rquickjs` 0.15.0 build dan test-nya hijau di Linux + Windows, sebelum T-2/T-5 |
| `51095785848` | `89591fa` | ❌ Windows | menangkap bug nyata: `env_dir` hanya ada di Unix, padahal `data_dir()` versi Windows memanggilnya |
| `51096879295` | `3b332c8` | ❌ clippy | menangkap `clippy::never_loop` di `unescape` |
| `51099167537` | `f514c29` | ✅ | T-2 (digest) + T-5 (paths) terbukti di Linux dan Windows |
| `51102508454` | `12c76ab` | ✅ (macOS dilewati) | job macOS dipindah ke tag/manual dan dilepas dari `needs` rilis |
| `51104833041` | `3eb45eb` | ✅ | T-1 (pin sertifikat), arsip update divalidasi, ratchet panic — Linux + Windows + clippy + advisory |
| `51108179295` | `282990e` | ✅ | ujung branch sebelum putaran kedua (dokumen) |
| `51113260959` | `e5b9ded` | ✅ | T-10 (127 mutex), T-12 (`openable`), `README` T-9, job **Jam relay (worker)** — 1.943 test + clippy di Linux dan Windows |
| `51118225752` | `fdaafb3` | ✅ | T-10 lanjutan (133 mutex di stream/transfer/audio/sing/images), panik 1.275 → 1.169 |
| `51118241779` | `fdaafb3` (tag `v0.5.0`) | ✅ job, ⚠️ run | rilis `v0.5.0` terbit; run tercatat **failure** semata-mata karena job macOS `cancelled` — sebabnya diperbaiki di run berikutnya |
| `51128939227` | `6170ba5` (tag `v0.5.1`) | ✅ job, ⚠️ run | rilis `v0.5.1` terbit; run merah karena alasan yang sama (macOS), sebelum `if:` job itu diubah |
| `51129992702` | `bcaff1f` | ✅ | T-10 selesai (396 tempat), 845 titik panik — Linux, Windows, test, clippy, worker, advisory |
| `51134171020` | `bcaff1f` (tag `v0.5.2`) | ✅ | run tag pertama yang hijau penuh (macOS dilewati, bukan dibatalkan) + **Attach to release** → `releases/tag/v0.5.2` |
| `51203956303` | `0da17d7` (tag `v0.5.3`) | ✅ | terjemahan Indonesia lengkap (353 pesan) + rilis `v0.5.3`; test i18n lulus di Linux dan Windows |
| `51215182881` | `fb9c198` (tag `v0.5.4`) | ✅ | pemasang Windows (`aeri-setup-0.5.4.exe`) ikut terbangun dan terbit; dua run sebelumnya gagal di langkah itu dan sebabnya tertulis di bawah |
| `51390265439` | `1466687` (tag `v0.5.5`) | ✅ | rilis dengan pesan Jam 429/400 di aplikasi; lima aset terbit dengan digest |
| `51310149685` | `e245813` (branch) | ✅ | relay dengan `Limiter` dan `crypto.getRandomValues` lolos kompilasi wasm, test id native hijau, dan langkah Windows tetap membangun pemasang |
| `51301886497` | `f923bdc` (branch, hanya dokumentasi) | ✅ | setelah §0, §5.2 dan tautan README diubah — membuktikan tulisan baru tidak menyentuh build; job Windows ikut hijau |

**Cara mendapatkan aplikasinya:** buka
**https://github.com/Putra1996/YMusik/releases/latest** (sekarang `v0.5.3`) — keempat berkas di
tabel bisa diunduh langsung tanpa login:

| Berkas | Untuk |
|---|---|
| `aeri-<versi>-linux-x86_64.tar.gz` | Linux (data di tempat biasa) |
| `aeri-portable-<versi>-linux-x86_64.tar.gz` | Linux portable (data di sebelah binary) |
| `aeri_<versi>_amd64.deb` | Debian/Ubuntu (`sudo apt install ./aeri_<versi>_amd64.deb`) |
| `aeri-portable-<versi>-windows-x86_64.zip` | Windows portable (ekstrak, jalankan `ytm-rs.exe`) |
| `aeri-setup-<versi>.exe` | Windows: pemasang (Start menu, uninstaller, tautan `aeri://`) — nama yang dicari pembaruan otomatis di salinan terpasang |

Dua run pertama `v0.5.4` gagal di langkah pemasang, dan sebabnya nyata:

1. Langkah pertama hanya mencari `C:\Program Files (x86)\Inno Setup 6\ISCC.exe`, padahal
   chocolatey memasang shim `iscc` di PATH. Sekarang ketiganya dicoba, dan kalau tidak ada, isi
   `Program Files` dicetak sebagai anotasi.
2. Percobaan berikutnya gagal dengan **"You may not specify more than one script filename"**:
   Git Bash mengubah argumen yang berawalan `/` menjadi jalur Windows, jadi `/DAppVersion=0.5.4`
   sampai ke ISCC sebagai nama skrip kedua. Diperbaiki dengan `MSYS_NO_PATHCONV=1` dan
   `MSYS2_ARG_CONV_EXCL='*'` pada langkah itu; seluruh keluaran ISCC kini dijadikan anotasi
   `::error title=iscc::` supaya kegagalan berikutnya terbaca tanpa membuka log job.

Rilis yang ada: `v0.5.0` (audit), `v0.5.1` (updater menunjuk fork), `v0.5.2` (T-10 selesai),
`v0.5.3` (antarmuka Indonesia lengkap), `v0.5.4` (pemasang Windows), `v0.5.5` (**dipakai** —
pesan Jam yang jelas saat relay penuh). Mulai `v0.5.1`, aplikasi memperbarui dirinya
dari repo ini, jadi pemasangan berikutnya tidak perlu unduh manual lagi.

Alternatif tanpa rilis: repo → **Actions** → **Build** → run terbaru → **Artifacts** (perlu akun,
dan kedaluwarsa). Push tag `v*` berikutnya akan menerbitkan rilis baru dengan cara yang sama.
Berkas tidak ditandatangani, jadi SmartScreen/Gatekeeper akan memperingatkan.

Catatan untuk job macOS: kalau runner-nya terus dibatalkan, paket macOS bisa dibuat manual di mesin
Mac dengan `cargo build --release --target aarch64-apple-darwin` lalu `sh macos/bundle.sh`.

Catatan lain: log job CI ada di `blob.core.windows.net`, yang tidak bisa diakses dari sandbox ini.
Karena itu langkah Clippy di `build.yml` mengubah hasilnya menjadi anotasi check-run (terbaca lewat
`api.github.com`) sebelum menggagalkan job, dan `tools/panics.py` menulis anotasi `::error` dengan
nama file yang melanggar.

Yang **tidak** dibuktikan CI: casting ke speaker Cast sungguhan (tidak ada perangkat), dan
`src/sing/`, `src/recognize/` yang butuh model ONNX saat runtime.

---

## 10. Biaya relay dan platform lain

Dua pertanyaan yang dijawab dengan angka, bukan janji, selengkapnya di **[PLATFORMS.md](PLATFORMS.md)**.

**Daya tahan di Cloudflare gratis.** Batasnya 100.000 permintaan/hari untuk Workers dan 100.000/hari
untuk Durable Objects, reset 00:00 UTC (07:00 WIB); lewat batas → `error 1027` dan room tidak bisa
digabung sampai reset. Dari kodenya: satu koneksi = 1 permintaan, tiap pesan yang masuk ke room
= 1 permintaan, dan host hanya mengirim **tick 4×/menit** (`TICK_EVERY` 15 detik, `src/ui/jam.rs`),
sementara tamu tidak mengirim apa pun secara berkala. Jadi satu room yang menyala 24 jam ≈ 5.800
permintaan ≈ 6% kuota harian; ~17 room nonstop baru menyentuh batas. Durasi hampir nol karena room
memakai WebSocket Hibernation dan ping/pong dijawab runtime. Untuk pemakaian pribadi: awet. Untuk
pemakaian besar: paket US$5/bulan, atau pindahkan relay ke VPS.

**Android dan web.**
- Percobaan nyata: job **Android spike** (`.github/workflows/android-spike.yml`, hanya manual)
  mengompilasi untuk `aarch64-linux-android` dengan NDK r26d. Run `51324063449` gagal di
  `openssl-sys`; setelah OpenSSL dibangun dari sumber + `cargo-ndk` (`51369898674`) dan
  `rquickjs-sys` memakai `bindgen` untuk target android, rintangan berpindah ke `muda`/`tray-icon`
  (`src/tray_android.rs`, `51379698485`) lalu ke `rfd` (`src/dialog.rs`). **Run `51403841280`:
  `cargo ndk -t arm64-v8a check --locked` lulus** — tidak ada lagi rintangan kompilasi yang
  diketahui untuk Android.
- **APK debug terbentuk** (run `51503646584`, workflow **Android APK**): aplikasi kini pustaka
  (`src/app.rs`) dengan `android_main` di `src/android_entry.rs`, proyek Gradle di `android/`, dan
  langkah terakhir workflow memeriksa bahwa `lib/arm64-v8a/libytm_rs.so` ada di dalam APK. Tiga
  rintangan yang lewat di situ tercatat di PLATFORMS.md: `accesskit` (dimatikan untuk Android,
  jadi belum ada pembaca layar), `-laaudio` (API 26), dan `libc++_shared` (oboe).
- Karena sandbox ini tidak bisa menjalankan `cargo`, `Cargo.lock` yang berubah akibat fitur Android
  dibuat oleh workflow **Refresh lockfile** (`.github/workflows/lockfile.yml`) yang mengomit dan
  mem-push lockfile-nya sendiri (`permissions: contents: write`); commit bot `4f822c7` dan
  `93b2886` adalah hasilnya. Desktop tetap hijau di run `51371858795` dengan lockfile itu.
- Yang belum ada, dan bukan soal kompilasi: **proyek Gradle** (manifest, `MainActivity`, `cdylib`)
  supaya ada APK; `keyring` tidak dikompilasi untuk Android sehingga sesi hilang saat aplikasi
  ditutup; `yt-dlp` tidak bisa dijalankan dari folder data (Android melarangnya sejak API 29);
  `wry` butuh JNI + Gradle kalau login mau di dalam aplikasi; dan yang paling menentukan:
  **Foreground Service + MediaSession**, karena tanpa itu Android membekukan proses saat layar mati
  dan musik berhenti. Itu fitur yang belum ada sama sekali di repo, dan tidak bisa dibuktikan
  tanpa perangkat.
- Versi web bisa dipakai untuk *mengendalikan* sesi Jam, tetapi tidak untuk memutar audio YouTube:
  memisahkan audio dari video pada halaman pihak ketiga melanggar ketentuan YouTube, dan browser
  tidak menjamin audio tetap jalan saat layar mati.

Tidak ada perubahan kode yang diklaim "Android siap" di sini: yang ada adalah satu job spike yang
jujur menyebut apa yang gagal, dan rencana bertahap di PLATFORMS.md.
