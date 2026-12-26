#!/usr/bin/env python3
"""Validate the unified SLUGGER product version and built client/server parity."""

from __future__ import annotations

import argparse
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VERSION_FILE = ROOT / "VERSION"
VERSION_PATTERN = re.compile(r"^\d+\.\d+\.\d+$")


def validate_version(value: str) -> bool:
    return bool(VERSION_PATTERN.fullmatch(value.strip()))


def read_version(path: Path) -> str:
    if not path.is_file():
        raise SystemExit(f"version check failed: missing root version file {path}")
    value = path.read_text(encoding="utf-8").strip()
    if not validate_version(value):
        raise SystemExit(
            f"version check failed: invalid version {value!r} in {path}; "
            "expected MAJOR.MINOR.PATCH (e.g. 0.1.0)"
        )
    return value


def check_built(version: str) -> None:
    client_assets = sorted((ROOT / "client" / "dist").rglob("*.js"))
    client_index = ROOT / "client" / "dist" / "index.html"
    client_files = ([client_index] if client_index.is_file() else []) + client_assets
    if not client_files:
        raise SystemExit(
            "version check failed: no client build found in client/dist (run npm --prefix client run build)"
        )
    if not any(version in path.read_text(encoding="utf-8") for path in client_files):
        raise SystemExit(
            f"version check failed: client build does not contain root VERSION {version}"
        )
    print(f"client build version: {version} OK")

    candidates = [
        ROOT / "server" / "target" / "debug" / "slugger-server",
        ROOT / "server" / "target" / "release" / "slugger-server",
    ]
    server_bin = next((p for p in candidates if p.is_file()), None)
    if server_bin is None:
        raise SystemExit(
            "version check failed: missing server binary (looked for "
            + ", ".join(str(p) for p in candidates)
            + "). Run cargo build --manifest-path server/Cargo.toml"
        )
    result = subprocess.run(
        [str(server_bin), "--version"],
        capture_output=True,
        text=True,
        check=False,
    )
    reported = result.stdout.strip()
    expected = f"slugger-server {version}"
    if result.returncode != 0 or reported != expected:
        raise SystemExit(
            f"version check failed: server reported {reported!r} (exit {result.returncode}), "
            f"expected {expected!r}"
        )
    print(f"server build version: {reported} OK")


def self_test() -> None:
    for valid in ("0.1.0", "1.2.3", "10.20.30"):
        assert validate_version(valid), f"expected valid version: {valid}"
    for invalid in ("", "0.1", "0.1.0-rc1", "v0.1.0", "0.1.0.1", "abc", "0.1.0\n1.2.3"):
        assert not validate_version(invalid), f"expected invalid version: {invalid!r}"
    print("version validator self-test: OK")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--version-file",
        type=Path,
        default=VERSION_FILE,
        help="override VERSION file path (used for validation tests)",
    )
    parser.add_argument(
        "--validate-only",
        action="store_true",
        help="only validate the root VERSION file",
    )
    parser.add_argument(
        "--built",
        action="store_true",
        help="also verify built client and server artifacts report root VERSION",
    )
    parser.add_argument(
        "--self-test",
        action="store_true",
        help="run version validator unit assertions",
    )
    args = parser.parse_args()

    if args.self_test:
        self_test()
    version = read_version(args.version_file)
    print(f"root VERSION: {version} OK")
    if args.built and not args.validate_only:
        check_built(version)


if __name__ == "__main__":
    main()
