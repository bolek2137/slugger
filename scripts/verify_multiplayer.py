#!/usr/bin/env python3
"""Local two-browser MILESTONE-001 verification against a real server.

Build client and server first. This is a manual/local check, not a CI gate:

    npm --prefix client run build
    cargo build --manifest-path server/Cargo.toml
    python3 scripts/verify_multiplayer.py --duration 10
"""

from __future__ import annotations

import argparse
import json
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

from playwright.sync_api import sync_playwright

from verify_browser import CHROMIUM_ARGS, FIREFOX_PREFS

ROOT = Path(__file__).resolve().parent.parent
OUT = Path("/tmp/opencode")


def free_port() -> int:
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        return int(sock.getsockname()[1])


def wait_http(url: str, timeout: float = 15.0) -> None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=1) as response:
                if response.status == 200:
                    return
        except (OSError, urllib.error.URLError):
            time.sleep(0.1)
    raise RuntimeError(f"HTTP endpoint did not become ready: {url}")


def wait_port(port: int, timeout: float = 15.0) -> None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            with socket.create_connection(("127.0.0.1", port), timeout=0.25):
                return
        except OSError:
            time.sleep(0.1)
    raise RuntimeError(f"server port did not become ready: {port}")


def rss_kib(pid: int) -> int | None:
    try:
        for line in Path(f"/proc/{pid}/status").read_text().splitlines():
            if line.startswith("VmRSS:"):
                return int(line.split()[1])
    except (OSError, ValueError, IndexError):
        pass
    return None


def player_distance(a: dict, b: dict) -> float:
    pa, pb = a["position"], b["position"]
    return sum((pa[axis] - pb[axis]) ** 2 for axis in ("x", "y", "z")) ** 0.5


def state(page: object) -> dict:
    return page.evaluate("() => window.__SLUGGER_GAME__")


def trace_player(page: object, player_id: int, duration_ms: int = 1500) -> list[dict]:
    return page.evaluate(
        """async ({ playerId, durationMs }) => new Promise((resolve) => {
          const samples = [];
          const start = performance.now();
          const frame = (now) => {
            const state = window.__SLUGGER_GAME__;
            const player = state?.players.find((p) => p.playerId === playerId);
            if (player) samples.push({ t: now, ...player.position });
            if (now - start < durationMs) requestAnimationFrame(frame);
            else resolve(samples);
          };
          requestAnimationFrame(frame);
        })""",
        {"playerId": player_id, "durationMs": duration_ms},
    )


def wait_game(page: object, expression: str, timeout: int = 15000) -> None:    page.wait_for_function(
        f"() => {{ const s = window.__SLUGGER_GAME__; return Boolean(s && ({expression})); }}",
        timeout=timeout,
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--browser", choices=("chromium", "firefox"), default="chromium")
    parser.add_argument("--duration", type=float, default=10.0, help="observation seconds")
    parser.add_argument("--headed", action="store_true", help="run a visible browser")
    args = parser.parse_args()

    OUT.mkdir(parents=True, exist_ok=True)
    server_port, client_port = free_port(), free_port()
    server_log = (OUT / "slugger-multiplayer-server.log").open("w")
    client_log = (OUT / "slugger-multiplayer-client.log").open("w")

    server = subprocess.Popen(
        [
            str(ROOT / "server/target/debug/slugger-server"),
            "--listen",
            f"127.0.0.1:{server_port}",
        ],
        cwd=ROOT,
        stdout=server_log,
        stderr=subprocess.STDOUT,
    )
    client = subprocess.Popen(
        [
            "npm",
            "--prefix",
            "client",
            "run",
            "preview",
            "--",
            "--host",
            "127.0.0.1",
            "--port",
            str(client_port),
            "--strictPort",
        ],
        cwd=ROOT,
        stdout=client_log,
        stderr=subprocess.STDOUT,
    )

    result: dict[str, object] = {
        "browser": args.browser,
        "server": f"127.0.0.1:{server_port}",
        "clientCount": 2,
        "durationSeconds": args.duration,
    }
    started = time.monotonic()
    try:
        wait_http(f"http://127.0.0.1:{client_port}/")
        wait_port(server_port)
        query = urllib.parse.urlencode({"server": f"ws://127.0.0.1:{server_port}"})
        url = f"http://127.0.0.1:{client_port}/?{query}"

        with sync_playwright() as playwright:
            if args.browser == "chromium":
                browser = playwright.chromium.launch(
                    headless=not args.headed, args=CHROMIUM_ARGS
                )
            else:
                browser = playwright.firefox.launch(
                    headless=not args.headed, firefox_user_prefs=FIREFOX_PREFS
                )
            try:
                result["browserVersion"] = browser.version
                context1 = browser.new_context(viewport={"width": 960, "height": 540})
                context2 = browser.new_context(viewport={"width": 960, "height": 540})
                page1, page2 = context1.new_page(), context2.new_page()
                console_errors: list[str] = []
                for page in (page1, page2):
                    page.on(
                        "console",
                        lambda message: console_errors.append(message.text)
                        if message.type == "error"
                        else None,
                    )
                    page.goto(url, wait_until="load")

                wait_game(page1, "s.connected && s.localPlayerId !== null")
                wait_game(page2, "s.connected && s.localPlayerId !== null")
                wait_game(page1, "s.players.length === 2")
                wait_game(page2, "s.players.length === 2")
                wait_game(page1, "s.serverTick > 5")

                first1, first2 = state(page1), state(page2)
                assert first1["localPlayerId"] != first2["localPlayerId"], "duplicate IDs"
                assert first1["tickRate"] == 120, first1["tickRate"]
                assert first1["snapshotRate"] == 30, first1["snapshotRate"]
                assert first1["protocolVersion"] == 2, first1["protocolVersion"]

                time.sleep(args.duration)
                later1, later2 = state(page1), state(page2)
                assert later1["serverTick"] > first1["serverTick"], "server tick stalled"
                assert later1["players"] and later2["players"], "missing players"

                moved = [
                    player_distance(before, after)
                    for before, after in zip(first1["players"], later1["players"])
                ]
                assert max(moved) > 0.1, f"players did not move: {moved}"

                page1.keyboard.down("KeyW")
                time.sleep(0.4)
                page1.keyboard.up("KeyW")
                time.sleep(0.2)
                after_input1 = state(page1)
                assert after_input1["serverTick"] > later1["serverTick"], "input stalled tick"

                remote_trace = trace_player(page1, int(first2["localPlayerId"]))
                trace_steps = [
                    player_distance(
                        {"position": before},
                        {"position": after},
                    )
                    for before, after in zip(remote_trace, remote_trace[1:])
                ]
                assert len(remote_trace) > 5, "insufficient animation samples"
                assert max(trace_steps, default=0.0) < 1.5, trace_steps

                page1.screenshot(path=str(OUT / "slugger-phase1-player1.png"))
                page2.screenshot(path=str(OUT / "slugger-phase1-player2.png"))

                heap = page1.evaluate(
                    "() => performance.memory ? performance.memory.usedJSHeapSize : null"
                )
                result.update(
                    {
                        "playerIds": [first1["localPlayerId"], first2["localPlayerId"]],
                        "tickRate": first1["tickRate"],
                        "snapshotRate": first1["snapshotRate"],
                        "protocolVersion": first1["protocolVersion"],
                        "serverTickStart": first1["serverTick"],
                        "serverTickEnd": later1["serverTick"],
                        "interpolatedMotionDistance": moved,
                        "remoteTraceSamples": len(remote_trace),
                        "remoteTraceMaxFrameStep": max(trace_steps, default=0.0),
                        "drawCalls": later1["drawCalls"],
                        "playerInstances": later1["playerInstances"],
                        "frameCpuMs": later1["frameCpuMs"],
                        "browserHeapBytes": heap,
                        "serverRssKiB": rss_kib(server.pid),
                        "consoleErrors": console_errors,
                    }
                )

                context2.close()
                wait_game(page1, "s.players.length === 1")
                result["disconnectCleanup"] = "PASS"
                context1.close()
            finally:
                browser.close()
    finally:
        for process in (client, server):
            process.terminate()
        for process in (client, server):
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=5)
        server_log.close()
        client_log.close()

    result["wallSeconds"] = round(time.monotonic() - started, 3)
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    try:
        main()
    except Exception as error:  # noqa: BLE001 - manual harness reports failures
        print(f"MULTIPLAYER VERIFICATION FAILED: {error}", file=sys.stderr)
        raise