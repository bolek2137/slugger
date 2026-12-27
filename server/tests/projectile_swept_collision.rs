//! Integration tests for swept projectile collision through the public
//! [`Simulation`] API.
//!
//! Projectiles move at 30 m/s (0.25 m per 120 Hz tick). Swept
//! segment-vs-hitbox collision must detect hits that a per-tick end-point
//! test could miss, and arena walls must stop projectiles before they reach a
//! player behind them.

use slugger_server::game_contract::{HitLocation, PlayerId, SimulationConfig, Vec3};
use slugger_server::sim::constants::HITBOX_BODY_OFFSET_Y_M;
use slugger_server::sim::Simulation;

fn open_arena_config() -> SimulationConfig {
    let mut config = SimulationConfig::default();
    config.arena.half_extent = 100.0;
    config.arena.height = 100.0;
    config.movement.gravity = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.max_walk_speed = 100.0;
    config
}

/// Normalizes `from` -> `to` so the nailgun receives a unit aim direction.
fn aim(from: Vec3, to: Vec3) -> Vec3 {
    let delta = Vec3::new(to.x - from.x, to.y - from.y, to.z - from.z);
    let length = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
    assert!(length > 0.0, "aim source and target must differ");
    Vec3::new(delta.x / length, delta.y / length, delta.z / length)
}

/// The body hitbox centre for a player at `position` (feet position plus the
/// body vertical offset).
fn body_center(position: Vec3) -> Vec3 {
    Vec3::new(position.x, position.y + HITBOX_BODY_OFFSET_Y_M, position.z)
}

#[test]
fn fast_projectile_hits_player_via_swept_collision() {
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let shooter = sim.player(PlayerId(1)).unwrap().position;
    let target = sim.player(PlayerId(2)).unwrap().position;

    assert!(sim
        .fire_nailgun(PlayerId(1), aim(shooter, body_center(target)), 1, 1)
        .is_ok());

    // 30 m/s crosses the body hitbox; swept collision must detect the hit.
    let mut hit_seen = false;
    for _tick in 2..=240 {
        sim.step();
        for event in sim.take_damage_events() {
            assert_eq!(event.damage, 5, "nailgun body hit must be exactly 5 HP");
            assert_eq!(
                event.hit_location,
                HitLocation::Body,
                "body shot must report Body"
            );
            assert_eq!(event.target_id, PlayerId(2));
            hit_seen = true;
        }
        if hit_seen {
            break;
        }
    }
    assert!(
        hit_seen,
        "30 m/s projectile should strike the player via swept collision"
    );
    assert_eq!(sim.player(PlayerId(2)).unwrap().health, 95);
    // The shooter is not damaged by their own projectile.
    assert_eq!(sim.player(PlayerId(1)).unwrap().health, 100);
}

#[test]
fn projectile_stopped_by_arena_wall_deals_no_damage() {
    let mut config = open_arena_config();
    config.arena.half_extent = 2.0; // tiny arena; the wall is close
    let mut sim = Simulation::new(config);
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let shooter = sim.player(PlayerId(1)).unwrap().position;
    let target = sim.player(PlayerId(2)).unwrap().position;

    // Fire directly away from the other player, toward the arena wall. The
    // projectile must be stopped by the wall (arena-bounds cull) before it can
    // reach the player.
    let away_from_target = Vec3::new(shooter.x - target.x, 0.0, shooter.z - target.z);
    let away_length =
        (away_from_target.x * away_from_target.x + away_from_target.z * away_from_target.z).sqrt();
    let wall_dir = if away_length > 0.0 {
        Vec3::new(
            away_from_target.x / away_length,
            0.0,
            away_from_target.z / away_length,
        )
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };

    assert!(sim.fire_nailgun(PlayerId(1), wall_dir, 1, 1).is_ok());

    let mut damage_seen = false;
    for _tick in 2..=300 {
        sim.step();
        if !sim.take_damage_events().is_empty() {
            damage_seen = true;
        }
    }
    assert!(
        !damage_seen,
        "projectile stopped by the wall must deal no damage"
    );
    assert_eq!(sim.player(PlayerId(2)).unwrap().health, 100);
}
