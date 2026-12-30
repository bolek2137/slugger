#!/usr/bin/env python3
"""Unit tests for the SLUGGER playtest harness measurement and parsing helpers.

These tests exercise the pure functions in ``scripts/playtest.py`` without
starting a server or browser, so they run quickly and deterministically.

Run with:

    python3 scripts/playtest_test.py
    # or
    python3 -m unittest scripts.playtest_test -v
"""

from __future__ import annotations

import sys
import unittest
from pathlib import Path

# Make `scripts` importable when run directly.
sys.path.insert(0, str(Path(__file__).resolve().parent))

import playtest  # noqa: E402


class TestDistanceHelpers(unittest.TestCase):
    def test_distance_3d(self):
        self.assertAlmostEqual(playtest.distance_3d({"x": 0, "y": 0, "z": 0}, {"x": 3, "y": 4, "z": 0}), 5.0)
        self.assertAlmostEqual(playtest.distance_3d({"x": 1, "y": 2, "z": 3}, {"x": 1, "y": 2, "z": 3}), 0.0)

    def test_distance_xz(self):
        self.assertAlmostEqual(playtest.distance_xz({"x": 0, "y": 100, "z": 0}, {"x": 3, "y": 0, "z": 4}), 5.0)

    def test_horizontal_speed(self):
        self.assertAlmostEqual(
            playtest.horizontal_speed({"x": 0, "y": 0, "z": 0}, {"x": 6, "y": 0, "z": 0}, 1.0), 6.0
        )
        self.assertEqual(playtest.horizontal_speed({"x": 0, "y": 0, "z": 0}, {"x": 0, "y": 0, "z": 0}, 0.0), 0.0)


class TestWalkingSpeed(unittest.TestCase):
    def test_avg_walking_speed_filters_idle(self):
        samples = [
            {"position": {"x": 0, "y": 0, "z": 0}},
            {"position": {"x": 3, "y": 0, "z": 0}},   # 3 m/s -> counted
            {"position": {"x": 6, "y": 0, "z": 0}},   # 3 m/s -> counted
            {"position": {"x": 6.01, "y": 0, "z": 0}},  # ~0 -> idle, filtered
        ]
        self.assertAlmostEqual(playtest.avg_walking_speed(samples, 1.0), 3.0)

    def test_avg_walking_speed_empty(self):
        self.assertEqual(playtest.avg_walking_speed([], 1.0), 0.0)
        samples = [{"position": {"x": 0, "y": 0, "z": 0}}, {"position": {"x": 0, "y": 0, "z": 0}}]
        self.assertEqual(playtest.avg_walking_speed(samples, 1.0, min_speed=0.5), 0.0)

    def test_acceleration_time(self):
        # position advances 1 m per sample at dt=1 -> speed 1 m/s each step
        samples = [
            {"position": {"x": 0, "y": 0, "z": 0}},
            {"position": {"x": 1, "y": 0, "z": 0}},
            {"position": {"x": 3, "y": 0, "z": 0}},   # speed 2
            {"position": {"x": 6, "y": 0, "z": 0}},   # speed 3
            {"position": {"x": 10, "y": 0, "z": 0}},  # speed 4
            {"position": {"x": 15, "y": 0, "z": 0}},  # speed 5 -> target reached at i=5, t=5.0
        ]
        self.assertAlmostEqual(playtest.acceleration_time(samples, 1.0, target_speed=5.0), 5.0)
        self.assertEqual(playtest.acceleration_time(samples, 1.0, target_speed=99.0), -1.0)

    def test_stopping_time(self):
        # fast then slows to a stop
        samples = [
            {"position": {"x": 0, "y": 0, "z": 0}},
            {"position": {"x": 5, "y": 0, "z": 0}},   # 5 m/s (fast)
            {"position": {"x": 9, "y": 0, "z": 0}},   # 4 m/s (fast)
            {"position": {"x": 12, "y": 0, "z": 0}},  # 3 m/s (fast)
            {"position": {"x": 12.05, "y": 0, "z": 0}},  # ~0.05 -> stop at i=4, (4-3)*1=1.0
        ]
        self.assertAlmostEqual(playtest.stopping_time(samples, 1.0), 1.0)
        # never stops
        samples2 = [
            {"position": {"x": 0, "y": 0, "z": 0}},
            {"position": {"x": 5, "y": 0, "z": 0}},
            {"position": {"x": 10, "y": 0, "z": 0}},
        ]
        self.assertEqual(playtest.stopping_time(samples2, 1.0), -1.0)


class TestJumpMetrics(unittest.TestCase):
    def test_expected_apex_matches_current_tuning(self):
        self.assertAlmostEqual(playtest.JUMP_APEX_M, 3.2)
        self.assertAlmostEqual(playtest.EXPECTED_JUMP_APEX_M, 3.95)

    def test_jump_apex(self):
        samples = [
            {"position": {"x": 0, "y": 0, "z": 0}},
            {"position": {"x": 0, "y": 18, "z": 0}},
            {"position": {"x": 0, "y": 36, "z": 0}},
            {"position": {"x": 0, "y": 10, "z": 0}},
        ]
        self.assertAlmostEqual(playtest.jump_apex(samples), 36.0)
        self.assertEqual(playtest.jump_apex([]), 0.0)

    def test_jump_duration(self):
        # vy > 0.5 then drops below 0.1 at index 4 -> 3 * dt
        samples = [
            {"velocity": {"y": 0.0}},
            {"velocity": {"y": 36.0}},
            {"velocity": {"y": 18.0}},
            {"velocity": {"y": 0.0}},
            {"velocity": {"y": -1.0}},
        ]
        self.assertAlmostEqual(playtest.jump_duration(samples, 1.0 / 120.0), 2.0 / 120.0)
        self.assertEqual(playtest.jump_duration([], 1.0), -1.0)
        # never airborne
        samples2 = [{"velocity": {"y": 0.0}}, {"velocity": {"y": 0.0}}]
        self.assertEqual(playtest.jump_duration(samples2, 1.0), -1.0)

    def test_grounded_airborne_ratio(self):
        samples = [
            {"velocity": {"y": 0.0}},   # grounded
            {"velocity": {"y": 0.0}},   # grounded
            {"velocity": {"y": 10.0}},  # airborne
            {"velocity": {"y": 10.0}},  # airborne
        ]
        r = playtest.grounded_airborne_ratio(samples, 0.1)
        self.assertAlmostEqual(r["groundedRatio"], 0.5)
        self.assertAlmostEqual(r["grounded"], 0.2)
        self.assertAlmostEqual(r["airborne"], 0.2)


class TestHitRateAndOverruns(unittest.TestCase):
    def test_hit_rate(self):
        self.assertEqual(playtest.hit_rate(0, 0), 0.0)
        self.assertEqual(playtest.hit_rate(3, 10), 0.3)
        self.assertEqual(playtest.hit_rate(10, 10), 1.0)

    def test_count_overruns_in_log(self):
        text = "info: simulation started\nwarn: simulation overrun; dropped_steps=2\nerror: something\nwarn: simulation overrun again\n"
        self.assertEqual(playtest.count_overruns_in_log(text), 2)
        self.assertEqual(playtest.count_overruns_in_log("no overruns here"), 0)


class TestSnapshotParsing(unittest.TestCase):
    def make_snapshot(self, tick, players):
        return {"t": 0.0, "data": {
            "type": "snapshot",
            "serverTick": tick,
            "snapshotSequence": tick // 4,
            "players": players,
        }}

    def test_collect_snapshots_dedupes_by_tick(self):
        messages = [
            self.make_snapshot(8, [{"playerId": 1, "position": {"x": 0, "y": 0, "z": 0}}]),
            self.make_snapshot(8, [{"playerId": 2, "position": {"x": 1, "y": 0, "z": 0}}]),  # dup tick
            self.make_snapshot(12, [{"playerId": 1, "position": {"x": 1, "y": 0, "z": 0}}]),
            {"t": 0.0, "data": {"type": "shotResult", "sequence": 1, "hit": True}},  # not a snapshot
        ]
        snaps = playtest.collect_snapshots(messages)
        self.assertEqual(len(snaps), 2)
        self.assertEqual(snaps[0]["tick"], 8)
        self.assertEqual(snaps[1]["tick"], 12)
        self.assertEqual(snaps[0]["players"][0]["playerId"], 1)

    def test_collect_events_groups_by_type(self):
        messages = [
            {"t": 0.0, "data": {"type": "snapshot", "serverTick": 1}},
            {"t": 0.0, "data": {"type": "damageEvent", "damage": 5}},
            {"t": 0.0, "data": {"type": "damageEvent", "damage": 100}},
            {"t": 0.0, "data": {"type": "deathEvent", "playerId": 2}},
        ]
        events = playtest.collect_events(messages)
        self.assertEqual(len(events["damageEvent"]), 2)
        self.assertEqual(len(events["deathEvent"]), 1)
        self.assertNotIn("snapshot", events)

    def test_extract_player_series(self):
        snapshots = playtest.collect_snapshots([
            self.make_snapshot(0, [
                {"playerId": 1, "position": {"x": 0, "y": 0, "z": 0}, "velocity": {"x": 0, "y": 0, "z": 0}, "grounded": True},
            ]),
            self.make_snapshot(4, [
                {"playerId": 1, "position": {"x": 6, "y": 0, "z": 0}, "velocity": {"x": 6, "y": 0, "z": 0}, "grounded": True},
            ]),
        ])
        series = playtest.extract_player_series(snapshots, 1)
        self.assertEqual(len(series), 2)
        self.assertEqual(series[0]["position"]["x"], 0)
        self.assertEqual(series[1]["position"]["x"], 6)
        self.assertTrue(series[0]["grounded"])
        # wrong player id -> empty
        self.assertEqual(playtest.extract_player_series(snapshots, 99), [])

    def test_series_dt(self):
        snapshots = playtest.collect_snapshots([
            self.make_snapshot(0, [{"playerId": 1, "position": {"x": 0, "y": 0, "z": 0}}]),
            self.make_snapshot(4, [{"playerId": 1, "position": {"x": 0, "y": 0, "z": 0}}]),
            self.make_snapshot(8, [{"playerId": 1, "position": {"x": 0, "y": 0, "z": 0}}]),
        ])
        series = playtest.extract_player_series(snapshots, 1)
        self.assertAlmostEqual(playtest.series_dt(series), 4.0 / 120.0)


class TestLifecycleHelpers(unittest.TestCase):
    def test_measure_lifespan(self):
        deaths = [
            {"serverTick": 120},
            {"serverTick": 240},
        ]
        self.assertAlmostEqual(playtest.PlaytestHarness._measure_lifespan(deaths), 1.0)
        self.assertEqual(playtest.PlaytestHarness._measure_lifespan([]), -1.0)

    def test_measure_sleeping_matches_death_to_respawn(self):
        harness = playtest.PlaytestHarness.__new__(playtest.PlaytestHarness)
        deaths = [
            {"playerId": 1, "serverTick": 120},
            {"playerId": 2, "serverTick": 240},
        ]
        respawns = [
            {"playerId": 1, "serverTick": 200},  # gap 80 ticks = 0.667 s
            {"playerId": 2, "serverTick": 360},  # gap 120 ticks = 1.0 s
        ]
        durations = harness._measure_sleeping(deaths, respawns)
        self.assertAlmostEqual(durations[0], 80.0 / 120.0)
        self.assertAlmostEqual(durations[1], 120.0 / 120.0)

    def test_measure_sleeping_respawn_before_death_ignored(self):
        harness = playtest.PlaytestHarness.__new__(playtest.PlaytestHarness)
        deaths = [{"playerId": 1, "serverTick": 300}]
        respawns = [{"playerId": 1, "serverTick": 100}]  # before death -> ignored
        self.assertEqual(harness._measure_sleeping(deaths, respawns), [])


if __name__ == "__main__":
    unittest.main()
