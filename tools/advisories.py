#!/usr/bin/env python3
"""Cek Cargo.lock terhadap RustSec advisory database, tanpa cargo dan tanpa network.

Ini pengganti `cargo deny check advisories` / `cargo audit` untuk mesin yang tidak
bisa menghubungi crates.io. Hasilnya sama untuk hal yang penting: paket mana yang
terkunci, advisory mana yang berlaku, dan statusnya (vulnerability, unsound,
unmaintained, notice).

Pakai:

    git clone --depth 1 https://github.com/rustsec/advisory-db /tmp/advisory-db
    python3 tools/advisories.py Cargo.lock /tmp/advisory-db

Exit code 0 kalau tidak ada vulnerability, 1 kalau ada (sama seperti cargo-deny
dengan setelan bawaan). Advisory "unmaintained"/"unsound" tetap dicetak tapi tidak
menggagalkan, karena sebagian berasal dari GTK 0.18 (lihat AUDIT.md).
"""

from __future__ import annotations

import argparse
import pathlib
import re
import sys
import tomllib

# Advisory yang tidak bisa dihilangkan tanpa mengganti dependensi besar. Dicetak
# sebagai "ignored" supaya daftarnya tetap terlihat.
IGNORED = {
    # GTK 3 / gtk-rs 0.18: dibawa oleh tray icon dan dialog file (rfd). Ganti ke
    # gtk-rs 0.20+ berarti menulis ulang lapisan tray/dialog di Linux.
    "RUSTSEC-2024-0411", "RUSTSEC-2024-0412", "RUSTSEC-2024-0413",
    "RUSTSEC-2024-0414", "RUSTSEC-2024-0415", "RUSTSEC-2024-0416",
    "RUSTSEC-2024-0417", "RUSTSEC-2024-0418", "RUSTSEC-2024-0419",
    "RUSTSEC-2024-0420", "RUSTSEC-2024-0429",
    # Dependensi langsung, tapi penggantinya belum ada yang jelas: dirs/directories
    # dua-duanya dianggap unmaintained oleh RustSec.
    "RUSTSEC-2020-0053", "RUSTSEC-2020-0054",
    # Dipakai hanya saat build (proc-macro) atau lewat crate perantara.
    "RUSTSEC-2022-0048", "RUSTSEC-2024-0370", "RUSTSEC-2024-0436",
    "RUSTSEC-2026-0370", "RUSTSEC-2026-0371", "RUSTSEC-2026-0372",
}

FAILING = {"vulnerability"}


def parse_version(text: str) -> tuple[int, int, int]:
    match = re.match(r"^(\d+)(?:\.(\d+))?(?:\.(\d+))?", text.strip())
    if not match:
        raise ValueError(f"not a version: {text!r}")
    return tuple(int(part or 0) for part in match.groups())  # type: ignore[return-value]


def matches(version: str, requirement: str) -> bool:
    """Satu requirement cargo (`>=1.2.3`, `^0.14`, `~1.2`, boleh dipisah koma)."""
    current = parse_version(version)
    for part in requirement.split(","):
        part = part.strip()
        if not part:
            continue
        match = re.match(r"^(\^|~|>=|<=|>|<|=)?\s*v?(\d\S*)$", part)
        if not match:
            raise ValueError(f"not a requirement: {requirement!r}")
        op, wanted_text = match.group(1) or "^", match.group(2)
        wanted = parse_version(wanted_text)
        if op == ">=":
            ok = current >= wanted
        elif op == ">":
            ok = current > wanted
        elif op == "<=":
            ok = current <= wanted
        elif op == "<":
            ok = current < wanted
        elif op == "=":
            ok = current == wanted
        elif op == "~":
            ok = current >= wanted and current[:2] == wanted[:2]
        else:  # caret: naik selama angka paling kiri tidak berubah (0.x tetap 0.x)
            ok = current >= wanted and current[:1] == wanted[:1]
        if not ok:
            return False
    return True


def advisories(db: pathlib.Path):
    for path in sorted((db / "crates").glob("*/RUSTSEC-*.md")):
        text = path.read_text(encoding="utf-8", errors="replace")
        front = re.search(r"```toml\n(.*?)```", text, re.S)
        if not front:
            continue
        try:
            data = tomllib.loads(front.group(1))
        except tomllib.TOMLDecodeError:
            continue
        yield {**data, **(data.get("advisory") or {})}


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lockfile", type=pathlib.Path, nargs="?", default=pathlib.Path("Cargo.lock"))
    parser.add_argument("advisory_db", type=pathlib.Path, nargs="?", default=pathlib.Path("/tmp/advisory-db"))
    parser.add_argument("--strict", action="store_true", help="gagalkan juga untuk unmaintained/unsound")
    args = parser.parse_args(argv)

    lock = tomllib.loads(args.lockfile.read_text(encoding="utf-8"))
    locked: dict[str, list[str]] = {}
    for package in lock.get("package", []):
        locked.setdefault(package["name"], []).append(package["version"])

    hits, ignored = [], []
    for advisory in advisories(args.advisory_db):
        name = advisory.get("package")
        versions = locked.get(name or "")
        if not versions:
            continue
        ranges = advisory.get("versions") or {}
        patched = ranges.get("patched") or []
        unaffected = ranges.get("unaffected") or []
        for version in versions:
            if unaffected and any(matches(version, rule) for rule in unaffected):
                continue
            if patched and any(matches(version, rule) for rule in patched):
                continue
            hit = {
                "id": advisory.get("id", "?"),
                "crate": name,
                "version": version,
                "kind": advisory.get("informational") or "vulnerability",
                "title": " ".join((advisory.get("title") or "").split()),
                "patched": ", ".join(patched) or "belum ada rilis yang menambal",
            }
            (ignored if hit["id"] in IGNORED else hits).append(hit)

    if ignored:
        print(f"{len(ignored)} advisory diabaikan (ada di IGNORED):")
        for hit in ignored:
            print(f"  {hit['id']}  {hit['crate']} {hit['version']}  [{hit['kind']}]")
        print()

    hits.sort(key=lambda hit: (hit["kind"] not in FAILING, hit["id"]))
    for hit in hits:
        print(f"{hit['id']}  {hit['crate']} {hit['version']}  [{hit['kind']}]")
        print(f"    {hit['title']}")
        print(f"    ditambal di: {hit['patched']}")
    if hits:
        print()

    failing = [hit for hit in hits if hit["kind"] in FAILING or (args.strict and hit["kind"] in {"unsound", "unmaintained"})]
    print(f"{len(lock.get('package', []))} paket diperiksa: {len(failing)} bermasalah, {len(ignored)} diabaikan.")
    return 1 if failing else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
