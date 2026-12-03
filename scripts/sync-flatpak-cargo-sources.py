#!/usr/bin/env python3
"""Synchronize or validate packaging/flatpak/cargo-sources.json against Cargo.lock."""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

CRATES_IO_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
ARCHIVE_RE = re.compile(r"^https://static\.crates\.io/crates/([^/]+)/\1-([^/]+)\.crate$")
DEST_RE = re.compile(r"^cargo/vendor/([^/]+)-([^/]+)$")

CARGO_CONFIG_ENTRY = {
    "type": "inline",
    "contents": "[source.vendored-sources]\ndirectory = \"cargo/vendor\"\n\n[source.crates-io]\nreplace-with = \"vendored-sources\"\n",
    "dest": "cargo",
    "dest-filename": "config",
}


def load_lock_crates(lock_path: Path) -> dict[tuple[str, str], str]:
    with lock_path.open("rb") as f:
        lock = tomllib.load(f)

    crates: dict[tuple[str, str], str] = {}
    for pkg in lock.get("package", []):
        source = pkg.get("source")
        if not source:
            continue  # workspace package
        if source != CRATES_IO_SOURCE:
            raise SystemExit(
                f"Unsupported external Cargo source for {pkg.get('name')} {pkg.get('version')}: {source}"
            )
        checksum = pkg.get("checksum")
        if not checksum:
            raise SystemExit(f"Missing checksum in Cargo.lock for {pkg.get('name')} {pkg.get('version')}")
        crates[(pkg["name"], pkg["version"])] = checksum
    return crates


def build_sources(lock_crates: dict[tuple[str, str], str]) -> list[dict[str, str]]:
    entries: list[dict[str, str]] = []
    for name, version in sorted(lock_crates, key=lambda kv: (kv[0].lower(), kv[0], kv[1])):
        sha = lock_crates[(name, version)]
        dest = f"cargo/vendor/{name}-{version}"
        entries.append(
            {
                "type": "archive",
                "archive-type": "tar-gzip",
                "url": f"https://static.crates.io/crates/{name}/{name}-{version}.crate",
                "sha256": sha,
                "dest": dest,
            }
        )
        entries.append(
            {
                "type": "inline",
                "contents": json.dumps({"package": sha, "files": {}}),
                "dest": dest,
                "dest-filename": ".cargo-checksum.json",
            }
        )
    entries.append(CARGO_CONFIG_ENTRY)
    return entries


def check_sources(lock_crates: dict[tuple[str, str], str], sources_path: Path) -> int:
    if not sources_path.is_file():
        print(f"Missing Flatpak cargo sources file: {sources_path}", file=sys.stderr)
        return 1

    with sources_path.open("r", encoding="utf-8") as f:
        items = json.load(f)

    archives: dict[tuple[str, str], str] = {}
    checksums_by_dest: dict[str, str] = {}
    has_config = False

    for item in items:
        kind = item.get("type")
        if kind == "archive":
            url = item.get("url", "")
            m = ARCHIVE_RE.match(url)
            if not m:
                print(f"Unexpected archive URL in {sources_path}: {url}", file=sys.stderr)
                return 1
            key = (m.group(1), m.group(2))
            archives[key] = item.get("sha256", "")
        elif kind == "inline":
            if item.get("dest") == "cargo" and item.get("dest-filename") == "config":
                has_config = True
            elif item.get("dest-filename") == ".cargo-checksum.json":
                dest = item.get("dest", "")
                try:
                    payload = json.loads(item.get("contents", "{}"))
                except json.JSONDecodeError:
                    print(f"Corrupt .cargo-checksum.json for {dest}", file=sys.stderr)
                    return 1
                checksums_by_dest[dest] = payload.get("package", "")

    checksums = {
        key: checksums_by_dest.get(f"cargo/vendor/{key[0]}-{key[1]}", "")
        for key in archives
    }

    missing = sorted(set(lock_crates) - set(archives))
    extra = sorted(set(archives) - set(lock_crates))
    bad_sha = [
        (k, lock_crates[k], archives[k])
        for k in sorted(set(lock_crates) & set(archives))
        if archives[k] != lock_crates[k] or checksums.get(k) != lock_crates[k]
    ]

    if missing or extra or bad_sha or not has_config:
        if missing:
            print(f"Missing crates in {sources_path}: {missing}", file=sys.stderr)
        if extra:
            print(f"Stale crates in {sources_path}: {extra}", file=sys.stderr)
        if bad_sha:
            print(f"Checksum mismatch in {sources_path}: {bad_sha}", file=sys.stderr)
        if not has_config:
            print(f"Missing cargo/config vendoring entry in {sources_path}", file=sys.stderr)
        print("Run: python3 scripts/sync-flatpak-cargo-sources.py", file=sys.stderr)
        return 1

    print(f"{sources_path} OK: {len(lock_crates)} crates synced with Cargo.lock")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail if cargo-sources.json is out of sync")
    parser.add_argument("--lock", type=Path, default=Path("Cargo.lock"))
    parser.add_argument(
        "--output",
        type=Path,
        default=Path("packaging/flatpak/cargo-sources.json"),
    )
    args = parser.parse_args()

    lock_crates = load_lock_crates(args.lock)
    if args.check:
        return check_sources(lock_crates, args.output)

    rendered = json.dumps(build_sources(lock_crates), indent=4)
    args.output.write_text(rendered + "\n", encoding="utf-8")
    print(f"Updated {args.output} with {len(lock_crates)} crates from {args.lock}")
    return check_sources(lock_crates, args.output)


if __name__ == "__main__":
    raise SystemExit(main())
