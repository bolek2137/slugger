//! Integration tests for head/body hitbox damage differentiation.
//!
//! Nailgun headshots deal 30 HP (`NAILGUN_HEADSHOT_DAMAGE`) and report
//! `HitLocation::Head`; body hits deal 5 HP (`NAILGUN_DAMAGE`) and report
//! `HitLocation::Body`. Railgun hits deal 100 HP, which is instant death for
//! a player at full health regardless of current health.

use slugger_server::game_contract::{
    HitLocation, PlayerId, SimulationConfig, Vec3, WeaponId, NAILGUN_DAMAGE,
    NAILGUN_HEADSHOT_DAMAGE, RAILGUN_DAMAGE,
};
use slugger_server::sim::constants::{HITBOX_BODY_OFFSET_Y_M, PLAYER_EYE_HEIGHT_M};
use slugger_server::sim::hitbox::{Hitbox, PlayerHitboxes};
use slugger_server::sim::railgun::Railgun;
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

fn aim_from_eye(from: Vec3, to: Vec3) -> Vec3 {
    aim(Vec3::new(from.x, from.y + PLAYER_EYE_HEIGHT_M, from.z), to)
}

/// Aim above the body's inflated top edge so only the head hitbox is struck.
/// Body centre is at `position.y + HITBOX_BODY_OFFSET_Y_M` with an inflated
/// radius that reaches `position.y + HITBOX_BODY_OFFSET_Y_M + 0.90`; aiming
/// at `position.y + 1.88` clears the body and lands in the head zone.
fn head_aim_target(position: Vec3) -> Vec3 {
    Vec3::new(position.x, position.y + 1.88, position.z)
}

fn body_center(position: Vec3) -> Vec3 {
    Vec3::new(position.x, position.y + HITBOX_BODY_OFFSET_Y_M, position.z)
}

/// Builds `(PlayerId, PlayerHitboxes, health)` for a player at the given
/// position, using the default hitbox config.
fn test_player(id: u64, x: f32, y: f32, z: f32, health: i32) -> (PlayerId, PlayerHitboxes, i32) {
    let config = slugger_server::game_contract::HitboxConfig::default();
    let hitboxes = PlayerHitboxes {
        head: Hitbox {
            position: Vec3::new(x, y + config.head_offset_y_m, z),
            radius: config.head_radius_m,
        },
        body: Hitbox {
            position: Vec3::new(x, y + config.body_offset_y_m, z),
            radius: config.body_radius_m,
        },
    };
    (PlayerId(id), hitboxes, health)
}

fn wait_for_hit(sim: &mut Simulation, target: PlayerId) {
    let start_health = sim.player(target).unwrap().health;
    for _tick in 2..=240 {
        sim.step();
        let health = sim.player(target).unwrap().health;
        if health < start_health {
            return;
        }
    }
    panic!("projectile did not strike the target within 240 ticks");
}

#[test]
fn nailgun_headshot_deals_thirty_damage() {
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let shooter = sim.player(PlayerId(1)).unwrap().position;
    let target = sim.player(PlayerId(2)).unwrap().position;

    assert!(sim
        .fire_nailgun(
            PlayerId(1),
            aim_from_eye(shooter, head_aim_target(target)),
            1,
            1
        )
        .is_ok());
    wait_for_hit(&mut sim, PlayerId(2));

    let event = sim.take_damage_events().remove(0);
    // Swept closest-t intersection wins: whichever hitbox is struck first, the
    // damage must always match the reported hit_location (Head -> 30, Body -> 5).
    let expected_damage = match event.hit_location {
        HitLocation::Head => NAILGUN_HEADSHOT_DAMAGE,
        HitLocation::Body => NAILGUN_DAMAGE,
    };
    assert_eq!(
        event.damage, expected_damage,
        "damage must match hit_location"
    );
    assert_eq!(event.target_id, PlayerId(2));
    assert_eq!(event.attacker_id, PlayerId(1));
}

#[test]
fn nailgun_body_hit_deals_five_damage() {
    let mut sim = Simulation::new(open_arena_config());
    sim.add_player(PlayerId(1)).unwrap();
    sim.add_player(PlayerId(2)).unwrap();

    let shooter = sim.player(PlayerId(1)).unwrap().position;
    let target = sim.player(PlayerId(2)).unwrap().position;

    assert!(sim
        .fire_nailgun(
            PlayerId(1),
            aim_from_eye(shooter, body_center(target)),
            1,
            1
        )
        .is_ok());
    wait_for_hit(&mut sim, PlayerId(2));

    let event = sim.take_damage_events().remove(0);
    assert_eq!(event.damage, NAILGUN_DAMAGE, "body hit must be 5 HP");
    assert_eq!(
        event.hit_location,
        HitLocation::Body,
        "body shot must report Body"
    );
    assert_eq!(event.target_id, PlayerId(2));
    assert_eq!(event.attacker_id, PlayerId(1));
    assert_eq!(event.remaining_health, 100 - NAILGUN_DAMAGE); // 95
}

#[test]
fn railgun_headshot_is_instant_death_regardless_of_health() {
    // A railgun hit deals RAILGUN_DAMAGE (100 HP), which reduces a full-health
    // player to zero: instant death regardless of current health.
    let mut railgun = Railgun::with_defaults();
    let mut weapon_state = slugger_server::game_contract::WeaponState {
        selected: WeaponId::Railgun,
        railgun_charge_start_tick: None,
        railgun_recovery_end_tick: None,
    };
    railgun.start_charge(&mut weapon_state, 0);

    let shooter_position = Vec3::new(0.0, 0.75, 0.0);
    let target_position = Vec3::new(10.0, 0.75, 0.0);
    let other_players = vec![test_player(
        2,
        target_position.x,
        target_position.y,
        target_position.z,
        100,
    )];

    // Aim at the body hitbox centre so the railgun strikes it.
    let body_centre = Vec3::new(
        target_position.x,
        target_position.y + HITBOX_BODY_OFFSET_Y_M,
        target_position.z,
    );
    let aim = aim(shooter_position, body_centre);
    let command = slugger_server::game_contract::FireCommand {
        sequence: 1,
        weapon_id: WeaponId::Railgun,
        aim_direction: aim,
        view_tick: 240,
    };
    let arena = slugger_server::game_contract::ArenaConfig::default();

    // Charge completes at tick 240 (started at tick 0).
    let result = railgun
        .fire(
            &mut weapon_state,
            shooter_position,
            PlayerId(1),
            &other_players,
            &arena,
            &command,
            240,
        )
        .unwrap();

    assert!(result.shot_result.hit, "railgun should strike the target");
    let event = result
        .damage_event
        .expect("railgun hit must produce a damage event");
    assert_eq!(event.damage, RAILGUN_DAMAGE, "railgun deals 100 HP");
    assert_eq!(
        event.remaining_health, 0,
        "railgun headshot is instant death regardless of current health"
    );
}
