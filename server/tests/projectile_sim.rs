//! Integration tests for nailgun projectiles and server-authoritative damage.
//!
//! These drive the public `Simulation` API (fire nailgun, fixed-step advance,
//! damage events and player health) to prove projectiles move, collide and
//! apply exactly 5 HP of damage server-side, with no trajectory disruption.
//! Projectiles now collide with head/body hitboxes; aim targets the body
//! hitbox centre (feet position + body offset).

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

/// Vertical offset from feet to body hitbox centre.
const BODY_OFFSET_Y: f32 = 0.90;

/// Normalizes `from` -> `to` so the nailgun receives a unit aim direction.
/// Aims at the target's body hitbox centre (feet Y + body offset).
fn aim(from: Vec3, to: Vec3) -> Vec3 {
    let body_center = Vec3::new(to.x, to.y + BODY_OFFSET_Y, to.z);
    let delta = Vec3::new(
        body_center.x - from.x,
        body_center.y - from.y,
        body_center.z - from.z,
    );
    let length = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();
    assert!(length > 0.0, "aim source and target must differ");
    Vec3::new(delta.x / length, delta.y / length, delta.z / length)
}

fn is_zero(v: Vec3) -> bool {
    v.x == 0.0 && v.y == 0.0 && v.z == 0.0
}

/// The body hitbox centre for a player at `position` (feet position + body
/// vertical offset). Projectiles must aim here to strike the body.
fn body_center(position: Vec3) -> Vec3 {
    Vec3::new(position.x, position.y + HITBOX_BODY_OFFSET_Y_M, position.z)
}

#[test]
fn nailgun_shot_deals_exactly_five_damage_to_the_target() {
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let shooter = sim.player(PlayerId(1)).unwrap().position;
    let target = sim.player(PlayerId(2)).unwrap().position;

    // Fire at tick 1; the projectile travels server-side and collides later.
    assert!(sim
        .fire_nailgun(PlayerId(1), aim(shooter, body_center(target)), 1, 1)
        .is_ok());

    let mut hit_seen = false;
    for _tick in 2..=120 {
        sim.step();
        for event in sim.take_damage_events() {
            assert_eq!(event.damage, 5, "nailgun damage must be exactly 5 HP");
            assert_eq!(
                event.hit_location,
                HitLocation::Body,
                "body shot must report Body"
            );
            assert_eq!(event.target_id, PlayerId(2));
            assert_eq!(event.attacker_id, PlayerId(1));
            assert_eq!(event.remaining_health, 95);
            assert!(
                is_zero(event.knockback),
                "nailgun hits must not disrupt trajectory"
            );
            hit_seen = true;
        }
        if sim.player(PlayerId(2)).unwrap().health <= 95 {
            hit_seen = true;
            break;
        }
    }
    assert!(
        hit_seen,
        "the projectile should strike the target within 120 ticks"
    );
    assert_eq!(sim.player(PlayerId(2)).unwrap().health, 95);
    // The shooter is not damaged by their own projectile.
    assert_eq!(sim.player(PlayerId(1)).unwrap().health, 100);
}

#[test]
fn nailgun_shot_that_misses_everyone_deals_no_damage() {
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    // Aim directly away from the arena center so nothing is in range.
    let away = Vec3::new(1.0, 0.0, 0.0);
    assert!(sim.fire_nailgun(PlayerId(1), away, 1, 1).is_ok());

    let mut hit_seen = false;
    // 300 ticks exceeds the 2.0 s (240 tick) lifetime, so the projectile
    // must expire without striking anything.
    for _tick in 2..=300 {
        sim.step();
        if !sim.take_damage_events().is_empty() {
            hit_seen = true;
        }
    }
    assert!(!hit_seen, "a missing projectile must deal no damage");
    assert_eq!(sim.player(PlayerId(2)).unwrap().health, 100);
}

#[test]
fn repeated_nailgun_shots_are_each_authoritative_and_non_disruptive() {
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let shooter = sim.player(PlayerId(1)).unwrap().position;
    let target = sim.player(PlayerId(2)).unwrap().position;

    // Fire once per cadence interval so every shot is allowed.
    for shot in 1..=3 {
        let tick = 1 + (shot - 1) * 31; // 31 ticks apart > 30-tick interval
        assert!(
            sim.fire_nailgun(PlayerId(1), aim(shooter, body_center(target)), shot, tick)
                .is_ok(),
            "shot {shot} at tick {tick} should be allowed"
        );
        // Advance past the collision point of this shot before firing again.
        for _ in tick..tick + 40 {
            sim.step();
        }
    }

    // Three hits of 5 HP each.
    assert_eq!(sim.player(PlayerId(2)).unwrap().health, 85);
    assert_eq!(sim.player(PlayerId(1)).unwrap().health, 100);
}

#[test]
fn knockback_is_always_zero_on_a_nailgun_hit() {
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let shooter = sim.player(PlayerId(1)).unwrap().position;
    let target = sim.player(PlayerId(2)).unwrap().position;
    assert!(sim
        .fire_nailgun(PlayerId(1), aim(shooter, body_center(target)), 1, 1)
        .is_ok());

    let mut knockback_seen = None;
    for _tick in 2..=120 {
        sim.step();
        for event in sim.take_damage_events() {
            assert_eq!(
                event.hit_location,
                HitLocation::Body,
                "body shot must report Body"
            );
            knockback_seen = Some(event.knockback);
        }
        if knockback_seen.is_some() {
            break;
        }
    }
    let knockback = knockback_seen.expect("a hit should produce a damage event");
    assert!(is_zero(knockback), "nailgun knockback must be zero");
}
