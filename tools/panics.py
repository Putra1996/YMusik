#!/usr/bin/env python3
"""Keeps the number of ways the app can panic from growing.

Most of what can go wrong in this app is not the app crashing, it is the app taking its
network, playback and file code down with it: a thread that panics while holding a lock
loses whatever the lock protected, and a `.unwrap()` on something that came from the
network is a crash waiting for a bad day. The plan (see AUDIT.md) is to turn those into
`match`/`?`/`unwrap_or` file by file, which is a lot of small edits, so this counts them
per file and fails when a count goes up: ratchet down, never up.

    tools/panics.py            check against tools/panics.json, non-zero if one grew
    tools/panics.py --update   write today's counts back to the baseline
    tools/panics.py --list     print every count, most first

Only code outside the test modules is counted: a test that panics is doing its job.
"""

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "src"
BASELINE = ROOT / "tools" / "panics.json"

# `#[cfg(test)]` on its own line, followed by the test module: everything from there down
# is tests. An inline `#[cfg(test)]` on a single item is left in, since it's code.
TEST_MODULE = re.compile(r"^#\[cfg\(test\)\]\s*\n\s*mod\s+tests?\b", re.MULTILINE)

PATTERNS = [
    (re.compile(r"\.unwrap\(\)"), "unwrap"),
    (re.compile(r"\.expect\("), "expect"),
    (re.compile(r"\bpanic!\("), "panic"),
    (re.compile(r"\bunreachable!\("), "unreachable"),
    (re.compile(r"\btodo!\(|\bunimplemented!\("), "todo"),
]


def counted(path: pathlib.Path) -> dict:
    text = path.read_text(encoding="utf-8", errors="replace")
    cut = TEST_MODULE.search(text)
    if cut:
        text = text[: cut.start()]
    counts = {}
    for pattern, name in PATTERNS:
        found = len(pattern.findall(text))
        if found:
            counts[name] = found
    return counts


def scan() -> dict:
    return {
        str(path.relative_to(ROOT)): counts
        for path in sorted(SRC.rglob("*.rs"))
        # Test-only files: only compiled as tests, so their panics are tests too.
        if not path.name.endswith("_tests.rs") and (counts := counted(path))
    }


def total(counts: dict) -> int:
    return sum(counts.values())


def main(argv: list) -> int:
    current = scan()
    baseline = json.loads(BASELINE.read_text()) if BASELINE.exists() else {}

    if "--update" in argv:
        BASELINE.write_text(json.dumps(current, indent=1, sort_keys=True) + "\n")
        print(f"panics: baseline written, {sum(total(c) for c in current.values())} calls in {len(current)} files")
        return 0

    if "--list" in argv:
        rows = sorted(current.items(), key=lambda kv: -sum(kv[1].values()))
        for path, counts in rows:
            detail = " ".join(f"{k}={v}" for k, v in sorted(counts.items()))
            print(f"{sum(counts.values()):5d}  {path}  ({detail})")
        print(f"{sum(total(c) for c in current.values()):5d}  total")
        return 0

    grew, added = [], []
    for path, counts in current.items():
        before = baseline.get(path)
        if before is None:
            added.append((path, counts))
        elif total(counts) > total(before):
            grew.append((path, total(before), total(counts)))
    gone = sorted(set(baseline) - set(current))

    for path, before, after in grew:
        print(f"::error file={path},title=panic policy::{before} -> {after} ways to panic were added; use `?`, `match` or `unwrap_or` instead")
    for path, counts in added:
        print(f"::error file={path},title=panic policy::new file with {total(counts)} ways to panic; add it to tools/panics.json only if they're unavoidable")
    for path in gone:
        print(f"::notice file={path}::no longer counts; run tools/panics.py --update to drop it from the baseline")
    if grew or added:
        print("\nrun tools/panics.py --update only after removing at least as many as you added")
        return 1
    print(f"panics: {sum(total(c) for c in current.values())} calls in {len(current)} files, none added")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
