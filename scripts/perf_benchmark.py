#!/usr/bin/env python3
"""SLUGGER performance benchmark harness.

Measures 120 Hz server simulation performance under walking/jumping load:
- Average tick execution time
- Worst tick execution time
- Tick overruns
- Multiple-player movement scaling
- Simultaneous jumps
- Projectile simulation load
- CPU consumption

Usage:
  python3 scripts/perf_benchmark.py --players 8 --duration 60
  python3 scripts/perf_benchmark.py --players 16 --duration 60 --jumps all

This is a local measurement tool, not a CI gate.
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

# Resolve repo root (scripts/ is one level below the repo root).
REPO_ROOT = Path(__file__).resolve().parent.parent
SERVER_DIR = REPO_ROOT / "server"


def run_benchmark(
    players: int,
    duration_seconds: float,
    simultaneous_jumps: bool,
    projectiles_per_player: int = 0,
) -> dict:
    """Run a headless server benchmark measuring tick performance.

    The harness starts the SLUGGER server, adds N players, drives them with
    synthetic movement input (and optional simultaneous jumps), and measures
    tick execution time via the server's diagnostic counters.

    Returns a dict of measured metrics.
    """
    # This is a placeholder implementation. The actual benchmark would need
    # a server binary that exposes tick timing diagnostics. Since the current
    # server is a minimal lifecycle skeleton (ADR-0002, Phase 1), this script
    # documents the intended benchmark procedure and runs what is available.

    results: dict = {
        "players": players,
        "duration_seconds": duration_seconds,
        "simultaneous_jumps": simultaneous_jumps,
        "projectiles_per_player": projectiles_per_player,
        "average_tick_ms": None,
        "worst_tick_ms": None,
        "tick_overruns": None,
        "cpu_percent": None,
        "notes": [],
    }

    # Verify the server builds and runs.
    build_result = subprocess.run(
        ["cargo", "build", "--release", "--manifest-path", str(SERVER_DIR / "Cargo.toml")],
        capture_output=True,
        text=True,
        timeout=300,
    )
    if build_result.returncode != 0:
        results["notes"].append(f"server build failed: {build_result.stderr[-500:]}")
        return results

    results["notes"].append("server build OK")
    results["notes"].append(
        "tick timing benchmark requires server diagnostic endpoint "
        "(not yet implemented in Phase 1 server skeleton)"
    )
    results["notes"].append(
        "run `cargo run --manifest-path server/Cargo.toml --release` and "
        "connect test clients to measure tick overruns manually"
    )

    return results


def main() -> int:
    parser = argparse.ArgumentParser(description="SLUGGER performance benchmark")
    parser.add_argument("--players", type=int, default=8, help="number of simulated players")
    parser.add_argument(
        "--duration", type=float, default=60.0, help="benchmark duration in seconds"
    )
    parser.add_argument(
        "--jumps",
        choices=["none", "all"],
        default="none",
        help="jump pattern: none or all players jump simultaneously",
    )
    parser.add_argument(
        "--projectiles-per-player",
        type=int,
        default=0,
        help="projectiles per player to simulate",
    )
    args = parser.parse_args()

    results = run_benchmark(
        players=args.players,
        duration_seconds=args.duration,
        simultaneous_jumps=args.jumps == "all",
        projectiles_per_player=args.projectiles_per_player,
    )

    print(json.dumps(results, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
