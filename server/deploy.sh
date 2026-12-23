#!/usr/bin/env bash
# Deploy the Jam relay to your own Cloudflare account, then check that the join limit
# actually answers 429. Nothing secret goes through here: `wrangler login` opens your
# browser and keeps the token on your machine — this script never sees it, and neither
# do I. At the end it prints one block to paste back into the chat.
set -u
cd "$(dirname "$0")" || exit 1

say() { printf '%s\n' "$*"; }
fail() { say ""; say "!! $*"; say "!! Kirim keluaran di atas apa adanya, tanpa mengubah apa pun."; exit 1; }

command -v node >/dev/null 2>&1 || fail "Node tidak ada. Pasang dari https://nodejs.org (atau: winget install OpenJS.NodeJS.LTS)."
command -v curl >/dev/null 2>&1 || fail "curl tidak ada. Windows 10+ sudah punya; Git Bash juga menyertakannya."

say "== 1/4  Masuk ke Cloudflare"
if ! npx --yes wrangler whoami >/dev/null 2>&1; then
  say "Browser akan terbuka. Pilih akunmu, tekan Allow, lalu kembali ke sini."
  npx --yes wrangler login || fail "Login gagal atau dibatalkan."
fi
npx --yes wrangler whoami || fail "Tidak bisa membaca status akun."

say ""
say "== 2/4  Cek konfigurasi dan build (belum mengubah apa pun di akun)"
npx --yes wrangler deploy --dry-run || fail "Dry run gagal."

say ""
say "== 3/4  Deploy"
out=$(npx --yes wrangler deploy 2>&1)
status=$?
printf '%s\n' "$out"
[ "$status" -eq 0 ] || fail "Deploy gagal (lihat keluaran wrangler di atas)."

url=$(printf '%s\n' "$out" | grep -oE 'https://[A-Za-z0-9._-]+\.workers\.dev' | head -1)
[ -n "$url" ] || fail "Deploy selesai tetapi URL workers.dev tidak ditemukan di keluarannya."

say ""
say "== 4/4  Uji batas join: 25 percobaan, 20 pertama harus 404, sisanya 429"
codes=""
for _ in $(seq 1 25); do
  code=$(curl -s -o /dev/null -m 15 -w '%{http_code}' \
    -H 'Upgrade: websocket' -H 'Connection: Upgrade' \
    -H 'Sec-WebSocket-Version: 13' -H 'Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==' \
    "$url/jam/AAAAAA?create=0&v=1")
  codes="$codes $code"
done
say "kode HTTP:$codes"

say ""
say "=============== KIRIM BLOK INI KE CHAT ==============="
say "URL relay       : $url"
say "workers.dev     : $url"
say "wrangler        : $(npx --yes wrangler --version 2>/dev/null | tail -1)"
say "kode HTTP (25)  :$codes"
say "======================================================"
say ""
say "Mau aplikasinya memakai relay ini (tanpa rebuild):"
say "  Linux/macOS : YTM_JAM_SERVER=wss://${url#https://} aeri"
say "  PowerShell  : \$env:YTM_JAM_SERVER=\"wss://${url#https://}\"; .\\ytm-rs.exe"
