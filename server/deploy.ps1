# Deploy the Jam relay to your own Cloudflare account (Windows, PowerShell), then check
# that the join limit answers 429. Nothing secret goes through here: `wrangler login`
# opens your browser and keeps the token on your machine. At the end it prints one block
# to paste back into the chat.
$ErrorActionPreference = 'Continue'
Set-Location -Path $PSScriptRoot

function Fail($msg) {
  Write-Host ""
  Write-Host "!! $msg" -ForegroundColor Red
  Write-Host "!! Kirim keluaran di atas apa adanya, tanpa mengubah apa pun."
  exit 1
}

if (-not (Get-Command node -ErrorAction SilentlyContinue)) {
  Fail "Node tidak ada. Pasang dari https://nodejs.org atau: winget install OpenJS.NodeJS.LTS"
}

Write-Host "== 1/4  Masuk ke Cloudflare"
npx --yes wrangler whoami *> $null
if ($LASTEXITCODE -ne 0) {
  Write-Host "Browser akan terbuka. Pilih akunmu, tekan Allow, lalu kembali ke sini."
  npx --yes wrangler login
  if ($LASTEXITCODE -ne 0) { Fail "Login gagal atau dibatalkan." }
}
npx --yes wrangler whoami
if ($LASTEXITCODE -ne 0) { Fail "Tidak bisa membaca status akun." }

Write-Host ""
Write-Host "== 2/4  Cek konfigurasi dan build (belum mengubah apa pun di akun)"
npx --yes wrangler deploy --dry-run
if ($LASTEXITCODE -ne 0) { Fail "Dry run gagal." }

Write-Host ""
Write-Host "== 3/4  Deploy"
$out = (npx --yes wrangler deploy 2>&1 | Out-String)
Write-Host $out
if ($LASTEXITCODE -ne 0) { Fail "Deploy gagal (lihat keluaran wrangler di atas)." }

$url = ([regex]::Match($out, 'https://[A-Za-z0-9._-]+\.workers\.dev')).Value
if (-not $url) { Fail "Deploy selesai tetapi URL workers.dev tidak ditemukan di keluarannya." }

Write-Host ""
Write-Host "== 4/4  Uji batas join: 25 percobaan, 20 pertama harus 404, sisanya 429"
$codes = @()
for ($i = 0; $i -lt 25; $i++) {
  $code = curl.exe -s -o NUL -m 15 -w "%{http_code}" `
    -H "Upgrade: websocket" -H "Connection: Upgrade" `
    -H "Sec-WebSocket-Version: 13" -H "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==" `
    "$url/jam/AAAAAA?create=0&v=1"
  $codes += $code
}
$joined = $codes -join ' '
Write-Host "kode HTTP: $joined"

$version = (npx --yes wrangler --version 2>&1 | Select-Object -Last 1)
Write-Host ""
Write-Host "=============== KIRIM BLOK INI KE CHAT ==============="
Write-Host "URL relay       : $url"
Write-Host "wrangler        : $version"
Write-Host "kode HTTP (25)  : $joined"
Write-Host "======================================================"
Write-Host ""
Write-Host "Mau aplikasinya memakai relay ini (tanpa rebuild):"
Write-Host ("  PowerShell : `$env:YTM_JAM_SERVER=`"wss://" + $url.Replace('https://','') + "`"; .\ytm-rs.exe")
