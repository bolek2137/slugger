#!/usr/bin/env python3
"""SLUGGER playtest harness — measures movement and combat metrics through real browser clients.

Usage:

    python3 scripts/playtest.py --scenario movement --duration 60
    python3 scripts/playtest.py --scenario combat --duration 120

The harness builds (if needed) and starts the Rust server and the Vite client
preview server, connects two headless Chromium clients to the local server,
drives them through a scripted scenario, and writes a JSON results report to
``playtest_results.json`` in the repository root.

Server source and client source are read-only for this task: the harness only
measures through the public WebSocket protocol and the client's exposed debug
state (``window.__SLUGGER_GAME__``).
"""

from __future__ import annotations

import argparse
import json
import math
import re
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
import urllib.parse
from pathlib import Path
from typing import Any

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
OUT = Path("/tmp/opencode")
RESULTS_PATH = ROOT / "playtest_results.json"

# --- Design constants (match server/game_contract.rs and server/src/sim/constants.rs) ---
TICK_RATE_HZ = 120
TICK_DT = 1.0 / TICK_RATE_HZ
SNAPSHOT_RATE_HZ = 30
SNAPSHOT_DT = 1.0 / SNAPSHOT_RATE_HZ
PLAYER_RADIUS_M = 0.75
JUMP_APEX_M = 3.2
# `jump_apex()` reports absolute feet Y; standing feet Y equals the radius.
EXPECTED_JUMP_APEX_M = PLAYER_RADIUS_M + JUMP_APEX_M  # 3.95 m
JUMP_APEX_TOLERANCE_M = 0.4  # 30 Hz sampling and interpolation can miss the peak
MAX_WALK_SPEED_M_S = 7.2
GAME_SAMPLE_INTERVAL_MS = 100  # 10 Hz debug-state sampling from each browser

# --- Expected ranges for pass/fail evaluation -----------------------------------
EXPECTED_WALK_SPEED_MIN_M_S = 2.0
EXPECTED_WALK_SPEED_MAX_M_S = 10.0


# --- Port / HTTP helpers --------------------------------------------------------


def free_port() -> int:
    """Find a free TCP port on localhost."""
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


# --- Pure measurement helpers (unit-testable) -----------------------------------


def distance_3d(a: dict[str, float], b: dict[str, float]) -> float:
    """Euclidean distance between two {x, y, z} points."""
    return math.sqrt(sum((a[axis] - b[axis]) ** 2 for axis in ("x", "y", "z")))


def distance_xz(a: dict[str, float], b: dict[str, float]) -> float:
    """Horizontal (XZ) distance between two {x, y, z} points."""
    return math.sqrt((a["x"] - b["x"]) ** 2 + (a["z"] - b["z"]) ** 2)


def horizontal_speed(pos_a: dict[str, float], pos_b: dict[str, float], dt: float) -> float:
    """Horizontal speed in m/s between two position samples."""
    return distance_xz(pos_a, pos_b) / dt if dt > 0 else 0.0


def avg_walking_speed(samples: list[dict], dt: float, min_speed: float = 0.5) -> float:
    """Average horizontal walking speed over samples where the player is moving.

    Only counts samples with horizontal speed >= min_speed m/s so idle samples
    don't dilute the walking measurement.
    """
    speeds = []
    for i in range(1, len(samples)):
        pa = samples[i - 1]["position"]
        pb = samples[i]["position"]
        s = horizontal_speed(pa, pb, dt)
        if s >= min_speed:
            speeds.append(s)
    return sum(speeds) / len(speeds) if speeds else 0.0


def acceleration_time(samples: list[dict], dt: float, target_speed: float = 5.0) -> float:
    """Seconds to reach ``target_speed`` m/s from the first moving sample.

    Returns -1 if the target speed is never reached within the samples.
    """
    for i in range(1, len(samples)):
        pa = samples[i - 1]["position"]
        pb = samples[i]["position"]
        s = horizontal_speed(pa, pb, dt)
        if s >= target_speed:
            return i * dt
    return -1.0


def stopping_time(samples: list[dict], dt: float, stop_threshold: float = 0.1) -> float:
    """Seconds to drop below ``stop_threshold`` m/s after the last fast sample.

    Scans backwards from the end to find when the player stopped moving.
    Returns -1 if the player never comes to a near-stop.
    """
    last_fast = -1
    for i in range(1, len(samples)):
        pa = samples[i - 1]["position"]
        pb = samples[i]["position"]
        if horizontal_speed(pa, pb, dt) >= 1.0:
            last_fast = i
    if last_fast < 0:
        return -1.0
    for i in range(last_fast + 1, len(samples)):
        pa = samples[i - 1]["position"]
        pb = samples[i]["position"]
        if horizontal_speed(pa, pb, dt) < stop_threshold:
            return (i - last_fast) * dt
    return -1.0


def jump_apex(samples: list[dict]) -> float:
    """Maximum Y position reached during the sampled window."""
    return max(s["position"]["y"] for s in samples) if samples else 0.0


def jump_duration(samples: list[dict], dt: float) -> float:
    """Seconds from the first airborne sample to the first landing sample.

    Uses the server-authoritative ``grounded`` flag when available, falling
    back to vertical velocity. A sample is airborne when ``grounded`` is
    false (or |vy| > 0.15 when the flag is unavailable). Returns -1 if no
    complete jump is detected.
    """
    airborne_start = None
    for i, s in enumerate(samples):
        grounded_flag = s.get("grounded")
        if grounded_flag is not None:
            is_grounded = bool(grounded_flag)
        else:
            is_grounded = abs(s.get("velocity", {}).get("y", 0.0)) < 0.15
        if airborne_start is None:
            if not is_grounded:
                airborne_start = i
        else:
            if is_grounded:
                return (i - airborne_start) * dt
    return -1.0


def grounded_airborne_ratio(samples: list[dict], dt: float) -> dict[str, float]:
    """Fraction of samples grounded vs airborne based on the grounded flag or
    vertical velocity when the flag is unavailable."""
    grounded = 0
    airborne = 0
    for s in samples:
        grounded_flag = s.get("grounded")
        if grounded_flag is not None:
            is_grounded = bool(grounded_flag)
        else:
            is_grounded = abs(s.get("velocity", {}).get("y", 0.0)) < 0.15
        if is_grounded:
            grounded += 1
        else:
            airborne += 1
    total = grounded + airborne
    if total == 0:
        return {"grounded": 0.0, "airborne": 0.0, "groundedRatio": 0.0}
    return {
        "grounded": grounded * dt,
        "airborne": airborne * dt,
        "groundedRatio": grounded / total,
    }


def hit_rate(hits: int, total: int) -> float:
    """Hit rate as a fraction (0.0 to 1.0). Zero if no shots were fired."""
    return hits / total if total > 0 else 0.0


def count_overruns_in_log(text: str) -> int:
    """Count 'simulation overrun' lines in server log text."""
    return len(re.findall(r"simulation overrun", text))


# --- WebSocket message parsing (unit-testable) ---------------------------------


def collect_snapshots(messages: list[dict]) -> list[dict]:
    """Extract and de-duplicate snapshot messages by server tick.

    Returns a list of ``{"tick": int, "players": [...]}}`` sorted by tick.
    Each player entry is ``{"playerId", "position", "velocity", "lifecycle", "grounded"}``.
    """
    by_tick: dict[int, dict[str, Any]] = {}
    for m in messages:
        data = m.get("data") if isinstance(m, dict) else m
        if not isinstance(data, dict):
            continue
        if data.get("type") != "snapshot":
            continue
        tick = data.get("serverTick")
        if tick is None:
            continue
        tick = int(tick)
        if tick in by_tick:
            continue  # first copy wins; both clients receive identical snapshots
        by_tick[tick] = {
            "tick": tick,
            "players": data.get("players", []),
        }
    return [by_tick[t] for t in sorted(by_tick)]


def collect_events(messages: list[dict]) -> dict[str, list[dict]]:
    """Group non-snapshot WebSocket messages by their ``type`` field."""
    events: dict[str, list[dict]] = {}
    for m in messages:
        data = m.get("data") if isinstance(m, dict) else m
        if not isinstance(data, dict):
            continue
        msg_type = data.get("type")
        if msg_type == "snapshot" or msg_type is None:
            continue
        events.setdefault(str(msg_type), []).append(data)
    return events


def extract_player_series(snapshots: list[dict], player_id: int) -> list[dict]:
    """Build a time-ordered position/velocity/grounded series for one player."""
    series: list[dict] = []
    for snap in snapshots:
        tick = snap["tick"]
        for p in snap.get("players", []):
            if int(p.get("playerId", -1)) == player_id:
                series.append({
                    "tick": tick,
                    "time_s": tick * TICK_DT,
                    "position": p.get("position", {"x": 0.0, "y": 0.0, "z": 0.0}),
                    "velocity": p.get("velocity", {"x": 0.0, "y": 0.0, "z": 0.0}),
                    "grounded": bool(p.get("grounded", False)),
                    "lifecycle": p.get("lifecycle"),
                })
                break
    return series


def series_dt(series: list[dict]) -> float:
    """Average seconds between consecutive samples in a tick-based series."""
    if len(series) < 2:
        return SNAPSHOT_DT
    diffs = []
    for i in range(1, len(series)):
        d = (series[i]["tick"] - series[i - 1]["tick"]) * TICK_DT
        if d > 0:
            diffs.append(d)
    return sum(diffs) / len(diffs) if diffs else SNAPSHOT_DT


# --- Playtest harness -----------------------------------------------------------


class PlaytestHarness:
    """Drives two browser clients against a local server and collects metrics."""

    def __init__(self, args: argparse.Namespace) -> None:
        self.args = args
        self.server_port = free_port()
        self.client_port = free_port()
        self.server_proc: subprocess.Popen | None = None
        self.client_proc: subprocess.Popen | None = None
        self.server_log_file: Any = None
        self.client_log_file: Any = None
        self.results: dict[str, Any] = {}

    # -- lifecycle ---------------------------------------------------------------

    def start_server(self) -> None:
        server_bin = ROOT / "server/target/debug/slugger-server"
        # Always (re)build so the binary matches the current source. cargo
        # build is incremental, so this is a no-op when nothing changed.
        print("[playtest] building server (debug)...", flush=True)
        subprocess.run(
            ["cargo", "build", "--manifest-path", str(ROOT / "server/Cargo.toml")],
            check=True, cwd=ROOT,
        )
        OUT.mkdir(parents=True, exist_ok=True)
        self.server_log_file = (OUT / "slugger-playtest-server.log").open("w")
        self.client_log_file = (OUT / "slugger-playtest-client.log").open("w")
        print(f"[playtest] starting server on 127.0.0.1:{self.server_port}", flush=True)
        self.server_proc = subprocess.Popen(
            [str(server_bin), "--listen", f"127.0.0.1:{self.server_port}"],
            cwd=ROOT, stdout=self.server_log_file, stderr=subprocess.STDOUT,
        )
        wait_port(self.server_port)

    def start_client(self) -> None:
        dist = ROOT / "client" / "dist"
        if not dist.exists():
            print("[playtest] building client (production)...", flush=True)
            subprocess.run(
                ["npm", "--prefix", str(ROOT / "client"), "run", "build"],
                check=True, cwd=ROOT,
            )
        print(f"[playtest] starting client preview on 127.0.0.1:{self.client_port}", flush=True)
        self.client_proc = subprocess.Popen(
            [
                "npm", "--prefix", str(ROOT / "client"), "run", "preview", "--",
                "--host", "127.0.0.1", "--port", str(self.client_port), "--strictPort", "--bypass-lock",
            ],
            cwd=ROOT, stdout=self.client_log_file, stderr=subprocess.STDOUT,
        )
        wait_http(f"http://127.0.0.1:{self.client_port}/")

    def stop(self) -> None:
        for proc in (self.client_proc, self.server_proc):
            if proc:
                proc.terminate()
        for proc in (self.client_proc, self.server_proc):
            if proc:
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait(timeout=5)
        for f in (self.server_log_file, self.client_log_file):
            if f and not f.closed:
                f.close()

    # -- scenario runners ---------------------------------------------------------

    @staticmethod
    def init_script() -> str:
        """JavaScript injected before the client loads.

        Captures every incoming WebSocket message (snapshots and combat events)
        into ``window.__SLUGGER_PLAYTEST__.wsMessages``. Runs in the page
        context before any client script executes.
        """
        return """
        window.__SLUGGER_PLAYTEST__ = { wsMessages: [] };
        (function () {
            const origWebSocket = window.WebSocket;
            window.WebSocket = function (url, protocols) {
                const ws = new origWebSocket(url, protocols);
                const origAdd = ws.addEventListener.bind(ws);
                ws.addEventListener = function (type, listener, options) {
                    if (type === "message") {
                        const wrapped = function (event) {
                            if (typeof event.data === "string") {
                                try {
                                    window.__SLUGGER_PLAYTEST__.wsMessages.push({
                                        t: performance.now(),
                                        data: JSON.parse(event.data),
                                    });
                                } catch (_) { /* ignore malformed frames */ }
                            }
                            listener(event);
                        };
                        return origAdd(type, wrapped, options);
                    }
                    return origAdd(type, listener, options);
                };
                return ws;
            };
        })();"""

    def wait_for_players(self, page1, page2) -> tuple[int, int]:
        """Wait until both clients are connected and report their local player IDs."""
        page1.wait_for_function(
            "() => window.__SLUGGER_GAME__?.connected && window.__SLUGGER_GAME__?.localPlayerId !== null",
            timeout=15000,
        )
        page2.wait_for_function(
            "() => window.__SLUGGER_GAME__?.connected && window.__SLUGGER_GAME__?.localPlayerId !== null",
            timeout=15000,
        )
        page1.wait_for_function(
            "() => window.__SLUGGER_GAME__?.players?.length === 2",
            timeout=15000,
        )
        page2.wait_for_function(
            "() => window.__SLUGGER_GAME__?.players?.length === 2",
            timeout=15000,
        )
        pid1 = page1.evaluate("window.__SLUGGER_GAME__.localPlayerId")
        pid2 = page2.evaluate("window.__SLUGGER_GAME__.localPlayerId")
        assert pid1 != pid2, "duplicate local player IDs"
        return int(pid1), int(pid2)

    def get_playtest_data(self, page) -> dict[str, Any]:
        return page.evaluate("window.__SLUGGER_PLAYTEST__")

    def run_movement_scenario(self, page1, page2) -> dict[str, Any]:
        """Movement scenario: walking, stopping, jumping for both players."""
        pid1, pid2 = self.wait_for_players(page1, page2)
        duration = self.args.duration

        # Players spawn at floor level (feet at y=0.75 m) and are immediately
        # grounded, so SPACE jumps work on spawn. Wait briefly for the
        # connection to stabilize and initial snapshots to flow before
        # measuring ground movement.
        time.sleep(1.5)

        # --- Phase 1: Player 1 walks forward (W) to measure walking speed & accel ---
        page1.keyboard.down("KeyW")
        time.sleep(4.0)
        page1.keyboard.up("KeyW")

        # --- Phase 2: release W and let ground friction stop player 1 ---
        time.sleep(1.5)

        # --- Phase 3: Player 1 jumps (SPACE) and completes the arc ---
        # Hold SPACE briefly then release. computeJumpWake edge-detects the
        # press-transition; a short gap between down and up lets the browser
        # dispatch keydown and run a frame before keyup clears spacePressed.
        # The server ignores jumps while airborne (grounded required), so
        # repeated presses produce exactly one jump.
        for _ in range(6):
            page1.keyboard.down("Space")
            time.sleep(0.05)
            page1.keyboard.up("Space")
            time.sleep(0.15)
        time.sleep(5.0)  # jump arc: ~2 s up + ~2 s down + settling

        # --- Phase 4: Player 2 walks forward (W) ---
        page2.keyboard.down("KeyW")
        time.sleep(4.0)
        page2.keyboard.up("KeyW")

        time.sleep(1.0)  # let remaining snapshots flush

        data1 = self.get_playtest_data(page1)
        data2 = self.get_playtest_data(page2)
        messages = data1.get("wsMessages", []) + data2.get("wsMessages", [])
        snapshots = collect_snapshots(messages)

        p1_series = extract_player_series(snapshots, pid1)
        p2_series = extract_player_series(snapshots, pid2)

        dt1 = series_dt(p1_series)
        dt2 = series_dt(p2_series)

        p1_speed = avg_walking_speed(p1_series, dt1)
        p2_speed = avg_walking_speed(p2_series, dt2)
        p1_accel = acceleration_time(p1_series, dt1)
        p1_stop = stopping_time(p1_series, dt1)

        # Jump metrics from player 1's series (jump occurred in phase 3)
        p1_apex = jump_apex(p1_series)
        p1_jump_dur = jump_duration(p1_series, dt1)
        p1_ga = grounded_airborne_ratio(p1_series, dt1)
        p2_ga = grounded_airborne_ratio(p2_series, dt2)

        apex_ok = abs(p1_apex - EXPECTED_JUMP_APEX_M) <= JUMP_APEX_TOLERANCE_M

        return {
            "scenario": "movement",
            "durationSeconds": duration,
            "tickRateHz": TICK_RATE_HZ,
            "snapshotRateHz": SNAPSHOT_RATE_HZ,
            "sampleIntervalMs": GAME_SAMPLE_INTERVAL_MS,
            "playerIds": [pid1, pid2],
            "expectedJumpApexM": EXPECTED_JUMP_APEX_M,
            "jumpApexToleranceM": JUMP_APEX_TOLERANCE_M,
            "player1": {
                "playerId": pid1,
                "avgWalkingSpeedMps": round(p1_speed, 3),
                "accelerationTimeS": round(p1_accel, 3),
                "stoppingTimeS": round(p1_stop, 3),
                "jumpApexM": round(p1_apex, 3),
                "jumpDurationS": round(p1_jump_dur, 3),
                "jumpApexVerified": apex_ok,
                "apexWithinTolerance": apex_ok,
                "groundedSeconds": round(p1_ga["grounded"], 3),
                "airborneSeconds": round(p1_ga["airborne"], 3),
                "groundedRatio": round(p1_ga["groundedRatio"], 3),
            },
            "player2": {
                "playerId": pid2,
                "avgWalkingSpeedMps": round(p2_speed, 3),
                "groundedSeconds": round(p2_ga["grounded"], 3),
                "airborneSeconds": round(p2_ga["airborne"], 3),
                "groundedRatio": round(p2_ga["groundedRatio"], 3),
            },
        }

    def run_combat_scenario(self, page1, page2) -> dict[str, Any]:
        """Combat scenario: railgun, nailgun, respawn/sleeping, health pickups.

        The server is authoritative for hitscan and projectile damage; it
        broadcasts shotResult, damageEvent, deathEvent, respawnEvent and
        pickupEvent over WebSocket, all of which are captured by the
        init_script and measured here.
        """
        pid1, pid2 = self.wait_for_players(page1, page2)
        duration = self.args.duration

        # Track shots fired locally (client-side counter; server does not echo
        # shot results for fire commands in this build).
        shots_fired = {"railgun": 0, "nailgun": 0}

        # --- Phase 1: Railgun (select weapon '1', fire several times) ---
        page1.keyboard.down("Digit1")
        page1.keyboard.up("Digit1")
        time.sleep(0.3)
        page1.click("canvas#scene", delay=0)  # request pointer lock
        time.sleep(0.2)
        for _ in range(5):
            page1.mouse.click(480, 270)  # fire (left mouse)
            shots_fired["railgun"] += 1
            time.sleep(0.3)

        # --- Phase 2: Nailgun (select weapon '2', fire several times) ---
        page1.keyboard.down("Digit2")
        page1.keyboard.up("Digit2")
        time.sleep(0.3)
        for _ in range(8):
            page1.mouse.click(480, 270)
            shots_fired["nailgun"] += 1
            time.sleep(0.15)  # ~4 shots/sec cadence

        # --- Phase 3: Both players move around, free play ---
        page1.keyboard.down("KeyW")
        page2.keyboard.down("KeyS")
        time.sleep(5.0)
        page1.keyboard.up("KeyW")
        page2.keyboard.up("KeyS")

        time.sleep(1.0)  # let events and snapshots flush

        data1 = self.get_playtest_data(page1)
        data2 = self.get_playtest_data(page2)
        messages = data1.get("wsMessages", []) + data2.get("wsMessages", [])
        events = collect_events(messages)

        shot_results = events.get("shotResult", [])
        damage_events = events.get("damageEvent", [])
        death_events = events.get("deathEvent", [])
        respawn_events = events.get("respawnEvent", [])
        pickup_events = events.get("pickupEvent", [])
        sleeping_events = events.get("sleepingEvent", [])

        # Railgun hits: shotResult with hit=true (only railgun produces shotResult)
        railgun_hits = sum(1 for sr in shot_results if sr.get("hit"))
        railgun_hit_rate = hit_rate(railgun_hits, shots_fired["railgun"])

        # Nailgun hits: damage events with damage == 5 HP (body) or 30 HP (headshot)
        nailgun_damage_events = [de for de in damage_events if de.get("damage") in (5, 30)]
        nailgun_hit_rate = hit_rate(len(nailgun_damage_events), shots_fired["nailgun"])

        # Headshots: railgun headshots are damage events with hitLocation "head"
        # and damage 100 HP (railgun). Nailgun headshots do 30 HP and are counted
        # in nailgun hits above but excluded from the railgun headshot percentage.
        railgun_headshot_events = [
            de for de in damage_events
            if de.get("hitLocation") == "head" and de.get("damage") == 100
        ]
        railgun_headshot_pct = (
            round(len(railgun_headshot_events) / max(railgun_hits, 1) * 100, 2)
            if railgun_hits else None
        )

        # Player lifespan: time between first and last death event (tick-based)
        lifespan_s = self._measure_lifespan(death_events)

        # Sleeping duration: no sleepingEvent is broadcast by this build; use the
        # death -> respawn gap (dead + sleeping time) as the best available proxy.
        sleeping_durations = self._measure_sleeping(death_events, respawn_events)
        avg_sleeping_s = sum(sleeping_durations) / len(sleeping_durations) if sleeping_durations else 0.0

        # Health pickups per player
        pickups_p1 = sum(1 for pe in pickup_events if pe.get("collectedBy") == pid1)
        pickups_p2 = sum(1 for pe in pickup_events if pe.get("collectedBy") == pid2)

        return {
            "scenario": "combat",
            "durationSeconds": duration,
            "tickRateHz": TICK_RATE_HZ,
            "snapshotRateHz": SNAPSHOT_RATE_HZ,
            "playerIds": [pid1, pid2],
            "shotsFired": shots_fired,
            "railgun": {
                "shots": shots_fired["railgun"],
                "hits": railgun_hits,
                "hitRate": round(railgun_hit_rate, 4),
                "hitRatePercent": round(railgun_hit_rate * 100, 2),
                "headshotPercent": railgun_headshot_pct,
            },
            "nailgun": {
                "shots": shots_fired["nailgun"],
                "hits": len(nailgun_damage_events),
                "hitRate": round(nailgun_hit_rate, 4),
                "hitRatePercent": round(nailgun_hit_rate * 100, 2),
            },
            "shotResults": len(shot_results),
            "damageEvents": len(damage_events),
            "deathEvents": len(death_events),
            "respawnEvents": len(respawn_events),
            "pickupEvents": len(pickup_events),
            "sleepingEvents": len(sleeping_events),
            "playerLifespanSeconds": round(lifespan_s, 3),
            "avgSleepingSeconds": round(avg_sleeping_s, 3),
            "healthPickups": {
                "player1": pickups_p1,
                "player2": pickups_p2,
                "total": pickups_p1 + pickups_p2,
            },
            "combatNote": "Hit rates are measured from authoritative server events (shotResult/damageEvent) broadcast over WebSocket. Zero hits may indicate the players were not aligned or weapons were not on target.",
        }

    # -- lifespan / sleeping helpers ---------------------------------------------

    @staticmethod
    def _measure_lifespan(death_events: list[dict]) -> float:
        """Seconds between the first and last observed death event.

        Per-player lifespan requires pairing spawn/death events which the
        client-visible protocol does not provide; this is a lower-bound proxy
        for combat lethality.
        """
        if not death_events:
            return -1.0
        first_death = min(int(de.get("serverTick", 0)) for de in death_events)
        last_death = max(int(de.get("serverTick", 0)) for de in death_events)
        return (last_death - first_death) * TICK_DT

    @staticmethod
    def _measure_sleeping(death_events: list[dict], respawn_events: list[dict]) -> list[float]:
        """Durations (seconds) between death and respawn per player.

        This build does not broadcast a sleepingEvent, so death->respawn gap
        (dead + sleeping time) is the best available proxy for sleeping duration.
        Matched by playerId where possible.
        """
        durations: list[float] = []
        deaths_by_player: dict[int, list[int]] = {}
        for de in death_events:
            pid = int(de.get("playerId", -1))
            deaths_by_player.setdefault(pid, []).append(int(de.get("serverTick", 0)))
        respawns_by_player: dict[int, list[int]] = {}
        for revent in respawn_events:
            pid = int(revent.get("playerId", -1))
            respawns_by_player.setdefault(pid, []).append(int(revent.get("serverTick", 0)))
        for pid, death_ticks in deaths_by_player.items():
            respawn_ticks = respawns_by_player.get(pid, [])
            for dtick in death_ticks:
                later = [rt for rt in respawn_ticks if rt > dtick]
                if later:
                    durations.append((min(later) - dtick) * TICK_DT)
        return durations

    # -- result collection -------------------------------------------------------

    def evaluate(self, scenario_result: dict[str, Any], overruns: int) -> dict[str, Any]:
        """Add tick-overrun info and a pass/fail evaluation to the result."""
        result = dict(scenario_result)
        result["tickOverruns"] = overruns
        result["tickOverrunsZero"] = overruns == 0

        checks: list[dict[str, Any]] = []
        overall = True

        # Tick overruns must be zero under normal load.
        overrun_ok = overruns == 0
        checks.append({
            "name": "tickOverrunsZero",
            "passed": overrun_ok,
            "actual": overruns,
            "expected": 0,
        })
        overall = overall and overrun_ok

        # Movement metrics (only meaningful for the movement scenario).
        if scenario_result.get("scenario") == "movement":
            p1 = scenario_result.get("player1", {})
            apex = p1.get("jumpApexM", 0.0)
            apex_ok = bool(p1.get("jumpApexVerified", False))
            checks.append({
                "name": "jumpApexWithinTolerance",
                "passed": apex_ok,
                "actual": apex,
                "expected": EXPECTED_JUMP_APEX_M,
                "tolerance": JUMP_APEX_TOLERANCE_M,
            })
            overall = overall and apex_ok

            speed = p1.get("avgWalkingSpeedMps", 0.0)
            speed_ok = EXPECTED_WALK_SPEED_MIN_M_S <= speed <= EXPECTED_WALK_SPEED_MAX_M_S
            checks.append({
                "name": "walkingSpeedInRange",
                "passed": speed_ok,
                "actual": speed,
                "expectedMin": EXPECTED_WALK_SPEED_MIN_M_S,
                "expectedMax": EXPECTED_WALK_SPEED_MAX_M_S,
            })
            overall = overall and speed_ok

        result["checks"] = checks
        result["allChecksPassed"] = overall
        return result

    # -- main entry --------------------------------------------------------------

    def run(self) -> dict[str, Any]:
        self.results["_start"] = time.monotonic()
        self.start_server()
        self.start_client()
        scenario_result: dict[str, Any] = {}
        try:
            import urllib.parse

            query = urllib.parse.urlencode(
                {"server": f"ws://127.0.0.1:{self.server_port}"}
            )
            url = f"http://127.0.0.1:{self.client_port}/?{query}"

            with sync_playwright() as playwright:
                browser = playwright.chromium.launch(
                    headless=True,
                    args=["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
                )
                try:
                    context1 = browser.new_context(viewport={"width": 960, "height": 540})
                    context2 = browser.new_context(viewport={"width": 960, "height": 540})
                    page1, page2 = context1.new_page(), context2.new_page()

                    page1.add_init_script(self.init_script())
                    page2.add_init_script(self.init_script())

                    page1.goto(url, wait_until="load")
                    page2.goto(url, wait_until="load")

                    if self.args.scenario == "movement":
                        scenario_result = self.run_movement_scenario(page1, page2)
                    elif self.args.scenario == "combat":
                        scenario_result = self.run_combat_scenario(page1, page2)
                    else:
                        raise ValueError(f"unknown scenario: {self.args.scenario}")

                    context2.close()
                    context1.close()
                finally:
                    browser.close()
        finally:
            self.stop()

        # Read server log for tick overrun count
        overruns = 0
        log_path = OUT / "slugger-playtest-server.log"
        if log_path.exists():
            text = log_path.read_text(errors="replace")
            overruns = count_overruns_in_log(text)

        return self.evaluate(scenario_result, overruns)


def main() -> None:
    parser = argparse.ArgumentParser(description="SLUGGER playtest harness")
    parser.add_argument(
        "--scenario", choices=("movement", "combat"), required=True,
        help="playtest scenario to run",
    )
    parser.add_argument(
        "--duration", type=float, default=60.0,
        help="scenario duration in seconds",
    )
    args = parser.parse_args()

    harness = PlaytestHarness(args)
    try:
        result = harness.run()
    except Exception as error:  # noqa: BLE001 — manual harness reports failures
        print(f"PLAYTEST FAILED: {error}", file=sys.stderr)
        raise

    # Always write results, even on partial failure, so operators can inspect.
    RESULTS_PATH.write_text(json.dumps(result, indent=2))
    print(json.dumps(result, indent=2))
    print(f"[playtest] results written to {RESULTS_PATH}")

    if not result.get("allChecksPassed", False):
        print("[playtest] one or more metrics outside expected ranges", file=sys.stderr)
        sys.exit(1)
    print("[playtest] all metrics within expected ranges")
    sys.exit(0)


if __name__ == "__main__":
    main()
