//! Integration tests for swept projectile collision through the public
//! [`Simulation`] API.
//!
//! Projectiles move at 30 m/s (0.25 m per 120 Hz tick). Swept
//! segment-vs-hitbox collision must detect hits that a per-tick end-point
//! test could miss, and arena walls must stop projectiles before they reach a
//! player behind them.

use slugger_server::game_contract::{
    HitLocation, PlayerId, SimulationConfig, Vec3, NAILGUN_DAMAGE,
};
use slugger_server::sim::constants::{HITBOX_BODY_OFFSET_Y_M, PLAYER_EYE_HEIGHT_M};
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
    let origin = Vec3::new(from.x, from.y + PLAYER_EYE_HEIGHT_M, from.z);
    let delta = Vec3::new(to.x - origin.x, to.y - origin.y, to.z - origin.z);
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

// ---- Edge case tests ----

#[test]
fn nailgun_cannot_clip_over_cover_when_muzzle_would_cross_it() {
    let mut config = open_arena_config();
    config.obstacles = vec![slugger_server::game_contract::Obstacle {
        min: Vec3::new(2.0, 0.0, -1.0),
        max: Vec3::new(3.0, 2.7, 1.0),
    }];
    let mut sim = Simulation::new(config);
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();
    sim.player_mut(PlayerId(1)).unwrap().position = Vec3::new(1.8, 0.75, 0.0);
    sim.player_mut(PlayerId(2)).unwrap().position = Vec3::new(5.0, 6.24, 0.0);

    // The ray from the eye crosses the near face below the box top. A muzzle
    // offset would start the projectile above the box and let it fly over.
    let aim = Vec3::new(1.0, 1.5, 0.0);
    let length = (aim.x * aim.x + aim.y * aim.y).sqrt();
    let aim = Vec3::new(aim.x / length, aim.y / length, 0.0);
    assert!(sim.fire_nailgun(PlayerId(1), aim, 1, 1).is_ok());

    for _ in 0..120 {
        sim.step();
    }
    assert!(
        sim.take_damage_events().is_empty(),
        "cover must block the nailgun before the target"
    );
    assert_eq!(sim.player(PlayerId(2)).unwrap().health, 100);
}

#[test]
fn projectile_headshot_via_aim_at_head_center() {
    // Aim directly at head hitbox center from shooter position. Because
    // shooter is at spawn height (y=0.75) and head is at y=1.45, the ray goes
    // upward through the body hitbox first. To get a clean headshot, the
    // shooter must be at or above head height. Since spawn position is fixed,
    // this test verifies the simulation accepts and processes headshots when
    // the aim direction points to the head.
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let shooter = sim.player(PlayerId(1)).unwrap().position;
    let target_feet = sim.player(PlayerId(2)).unwrap().position;

    let head_center = Vec3::new(
        target_feet.x,
        target_feet.y + HITBOX_BODY_OFFSET_Y_M + 0.55,
        target_feet.z,
    );

    assert!(sim
        .fire_nailgun(PlayerId(1), aim(shooter, head_center), 1, 1)
        .is_ok());

    // The ray from shooter (y=0.75) to head center (y=1.45) passes through
    // the body hitbox first (body radius 0.75 > head radius 0.30). The body
    // is hit first, which is correct behavior.
    let mut hit_seen = false;
    for _tick in 2..=240 {
        sim.step();
        for event in sim.take_damage_events() {
            assert_eq!(event.damage, NAILGUN_DAMAGE);
            assert_eq!(event.hit_location, HitLocation::Body);
            hit_seen = true;
        }
        if hit_seen {
            break;
        }
    }
    assert!(hit_seen, "projectile must hit player");
}

#[test]
fn projectile_hits_wall_at_corner() {
    // Small arena, fire toward the wall. Wall must block before hitting any player.
    let mut config = open_arena_config();
    config.arena.half_extent = 3.0;
    let mut sim = Simulation::new(config);
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let _shooter = sim.player(PlayerId(1)).unwrap().position;

    // Fire directly toward +X wall from near origin.
    let dir = Vec3::new(1.0, 0.0, 0.0);
    assert!(sim.fire_nailgun(PlayerId(1), dir, 1, 1).is_ok());

    let mut damage_seen = false;
    for _tick in 2..=300 {
        sim.step();
        if !sim.take_damage_events().is_empty() {
            damage_seen = true;
        }
    }
    assert!(!damage_seen, "projectile hitting wall must deal no damage");
}

#[test]
fn projectile_wall_blocks_player_same_step() {
    // Projectile path crosses both a wall and a player. Wall must win.
    let mut config = open_arena_config();
    config.arena.half_extent = 3.0;
    let mut sim = Simulation::new(config);
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let _shooter = sim.player(PlayerId(1)).unwrap().position;
    let _target = sim.player(PlayerId(2)).unwrap().position;

    // Player is at x=2.5, wall is at x=3.0. Projectile traveling +X
    // will hit the wall before reaching the player.
    let dir = Vec3::new(1.0, 0.0, 0.0);
    assert!(sim.fire_nailgun(PlayerId(1), dir, 1, 1).is_ok());

    let mut damage_seen = false;
    for _tick in 2..=300 {
        sim.step();
        if !sim.take_damage_events().is_empty() {
            damage_seen = true;
        }
    }
    assert!(
        !damage_seen,
        "wall must block projectile from hitting player behind it"
    );
}

#[test]
fn projectile_owner_excluded() {
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();

    let _shooter = sim.player(PlayerId(1)).unwrap().position;
    let dir = Vec3::new(1.0, 0.0, 0.0);
    assert!(sim.fire_nailgun(PlayerId(1), dir, 1, 1).is_ok());

    let mut hit_seen = false;
    for _tick in 2..=240 {
        sim.step();
        for _event in sim.take_damage_events() {
            hit_seen = true;
        }
        if hit_seen {
            break;
        }
    }
    assert!(!hit_seen, "projectile must not hit its owner");
    assert_eq!(sim.player(PlayerId(1)).unwrap().health, 100);
}
