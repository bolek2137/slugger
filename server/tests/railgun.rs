//! Integration tests for the railgun weapon system.
//!
//! Exercises the public `sim` API: hitscan tracing, railgun charge timing,
//! fire validation, knockback and duplicate-command protection.

use slugger_server::game_contract::{
    ArenaConfig, FireCommand, PlayerId, Vec3, WeaponId, RAILGUN_DAMAGE,
};
use slugger_server::sim::hitscan::{trace_beam, SphereTarget};
use slugger_server::sim::railgun::{Railgun, RailgunError};
use slugger_server::sim::weapon::{WeaponError, WeaponInventory};

const PLAYER_RADIUS: f32 = 0.75;

fn arena() -> ArenaConfig {
    ArenaConfig::default()
}

fn target(id: u64, x: f32, y: f32, z: f32) -> SphereTarget {
    SphereTarget {
        id: PlayerId(id),
        position: Vec3::new(x, y, z),
        radius: PLAYER_RADIUS,
    }
}

fn railgun_player(id: u64, x: f32, y: f32, z: f32, health: i32) -> (PlayerId, Vec3, i32) {
    (PlayerId(id), Vec3::new(x, y, z), health)
}

fn fire_cmd(sequence: u64, aim: Vec3, view_tick: u64) -> FireCommand {
    FireCommand {
        sequence,
        weapon_id: WeaponId::Railgun,
        aim_direction: aim,
        view_tick,
    }
}

#[test]
fn hitscan_hits_player_in_front() {
    let origin = Vec3::new(0.0, PLAYER_RADIUS, 0.0);
    let direction = Vec3::new(1.0, 0.0, 0.0);
    let targets = vec![target(2, 5.0, PLAYER_RADIUS, 0.0)];
    let result = trace_beam(origin, direction, &targets, &arena(), PlayerId(1));

    assert!(result.hit);
    assert_eq!(result.target_id, Some(PlayerId(2)));
    assert!(!result.wall_blocked);
}

#[test]
fn hitscan_misses_when_player_off_path() {
    let origin = Vec3::new(0.0, PLAYER_RADIUS, 0.0);
    let direction = Vec3::new(1.0, 0.0, 0.0);
    let targets = vec![target(2, 0.0, PLAYER_RADIUS, 30.0)];
    let result = trace_beam(origin, direction, &targets, &arena(), PlayerId(1));

    assert!(!result.hit);
    assert!(result.wall_blocked);
}

#[test]
fn hitscan_excludes_shooter() {
    let origin = Vec3::new(0.0, PLAYER_RADIUS, 0.0);
    let direction = Vec3::new(1.0, 0.0, 0.0);
    let targets = vec![
        target(1, 0.0, PLAYER_RADIUS, 0.0),
        target(2, 6.0, PLAYER_RADIUS, 0.0),
    ];
    let result = trace_beam(origin, direction, &targets, &arena(), PlayerId(1));

    assert!(result.hit);
    assert_eq!(result.target_id, Some(PlayerId(2)));
}

#[test]
fn hitscan_closest_player_wins() {
    let origin = Vec3::new(0.0, PLAYER_RADIUS, 0.0);
    let direction = Vec3::new(1.0, 0.0, 0.0);
    let targets = vec![
        target(3, 12.0, PLAYER_RADIUS, 0.0),
        target(2, 6.0, PLAYER_RADIUS, 0.0),
    ];
    let result = trace_beam(origin, direction, &targets, &arena(), PlayerId(1));

    assert!(result.hit);
    assert_eq!(result.target_id, Some(PlayerId(2)));
}

#[test]
fn hitscan_wall_blocks_beyond_arena() {
    let origin = Vec3::new(0.0, PLAYER_RADIUS, 0.0);
    let direction = Vec3::new(1.0, 0.0, 0.0);
    let targets = vec![target(2, 100.0, PLAYER_RADIUS, 0.0)];
    let result = trace_beam(origin, direction, &targets, &arena(), PlayerId(1));

    assert!(!result.hit);
    assert!(result.wall_blocked);
}

#[test]
fn railgun_defaults() {
    let railgun = Railgun::with_defaults();
    assert_eq!(railgun.charge_duration_ms(), 2000);
    assert_eq!(railgun.charge_duration_ticks(), 240);
}

#[test]
fn railgun_charge_timing() {
    let railgun = Railgun::with_defaults();
    let mut state = slugger_server::game_contract::WeaponState {
        selected: WeaponId::Railgun,
        railgun_charge_start_tick: None,
    };
    railgun.start_charge(&mut state, 100);
    assert!(!railgun.is_charge_complete(&state, 339)); // 100 + 239
    assert!(railgun.is_charge_complete(&state, 340)); // 100 + 240
}

#[test]
fn railgun_fire_hit_and_damage() {
    let mut railgun = Railgun::with_defaults();
    let mut state = slugger_server::game_contract::WeaponState {
        selected: WeaponId::Railgun,
        railgun_charge_start_tick: Some(0),
    };
    let shooter = Vec3::new(0.0, 0.75, 0.0);
    let others = vec![railgun_player(2, 10.0, 0.75, 0.0, 100)];

    let result = railgun
        .fire(
            &mut state,
            shooter,
            PlayerId(1),
            &others,
            &arena(),
            &fire_cmd(1, Vec3::new(1.0, 0.0, 0.0), 100),
            300,
        )
        .unwrap();

    assert!(result.shot_result.hit);
    assert_eq!(result.shot_result.target_id, Some(PlayerId(2)));
    let event = result.damage_event.unwrap();
    assert_eq!(event.damage, RAILGUN_DAMAGE);
    assert_eq!(event.remaining_health, 0);
    assert!((result.knockback.x - 8.0).abs() < 1e-3);
    assert!(state.railgun_charge_start_tick.is_none());
}

#[test]
fn railgun_duplicate_sequence_rejected() {
    let mut railgun = Railgun::with_defaults();
    let mut state = slugger_server::game_contract::WeaponState {
        selected: WeaponId::Railgun,
        railgun_charge_start_tick: Some(0),
    };
    let shooter = Vec3::new(0.0, 0.75, 0.0);
    let others = vec![railgun_player(2, 10.0, 0.75, 0.0, 100)];

    railgun
        .fire(
            &mut state,
            shooter,
            PlayerId(1),
            &others,
            &arena(),
            &fire_cmd(7, Vec3::new(1.0, 0.0, 0.0), 100),
            300,
        )
        .unwrap();

    let err = railgun
        .fire(
            &mut state,
            shooter,
            PlayerId(1),
            &others,
            &arena(),
            &fire_cmd(7, Vec3::new(1.0, 0.0, 0.0), 100),
            300,
        )
        .unwrap_err();
    assert_eq!(
        err,
        RailgunError::DuplicateFireCommand {
            last: 7,
            received: 7
        }
    );
}

#[test]
fn railgun_charge_not_complete_rejected() {
    let mut railgun = Railgun::with_defaults();
    let mut state = slugger_server::game_contract::WeaponState {
        selected: WeaponId::Railgun,
        railgun_charge_start_tick: Some(100),
    };
    let shooter = Vec3::new(0.0, 0.75, 0.0);

    let err = railgun
        .fire(
            &mut state,
            shooter,
            PlayerId(1),
            &[],
            &arena(),
            &fire_cmd(1, Vec3::new(1.0, 0.0, 0.0), 100),
            100 + 100,
        )
        .unwrap_err();
    assert_eq!(err, RailgunError::ChargeNotComplete);
}

#[test]
fn weapon_inventory_select_and_clear_charge() {
    let mut inventory = WeaponInventory::new();
    inventory.ensure_player(PlayerId(1));
    assert_eq!(
        inventory.selected_weapon(PlayerId(1)),
        Some(WeaponId::Railgun)
    );

    inventory
        .weapon_state_mut(PlayerId(1))
        .unwrap()
        .railgun_charge_start_tick = Some(50);
    inventory
        .select_weapon(PlayerId(1), WeaponId::Nailgun)
        .unwrap();
    assert_eq!(
        inventory.selected_weapon(PlayerId(1)),
        Some(WeaponId::Nailgun)
    );
    assert!(inventory
        .weapon_state(PlayerId(1))
        .unwrap()
        .railgun_charge_start_tick
        .is_none());
}

#[test]
fn weapon_inventory_unknown_player_errors() {
    let mut inventory = WeaponInventory::new();
    let err = inventory
        .select_weapon(PlayerId(9), WeaponId::Nailgun)
        .unwrap_err();
    assert_eq!(err, WeaponError::PlayerNotFound(PlayerId(9)));
}
