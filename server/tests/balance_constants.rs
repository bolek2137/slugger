//! Gameplay balance constants tests.
//!
//! Verifies that all definitive damage values remain unchanged and that
//! movement constants are consistent with the jump height formula.
//!
//! These are integration tests that use the crate's public API only.

use slugger_server::game_contract::{DEFAULT_HEALTH, NAILGUN_DAMAGE, RAILGUN_DAMAGE};
use slugger_server::sim::constants::*;

#[test]
fn railgun_damage_remains_100_hp() {
    assert_eq!(RAILGUN_DAMAGE, 100);
}

#[test]
fn nailgun_body_damage_remains_5_hp() {
    assert_eq!(NAILGUN_DAMAGE, 5);
}

#[test]
fn spawn_health_remains_100_hp() {
    assert_eq!(DEFAULT_HEALTH, 100);
}

#[test]
fn jump_apex_is_twenty_times_character_height() {
    assert!((JUMP_APEX_M - 36.0).abs() < f32::EPSILON);
    assert!((JUMP_APEX_M / CHARACTER_HEIGHT_M - JUMP_HEIGHT_MULTIPLIER).abs() < f32::EPSILON);
}

#[test]
fn jump_velocity_derives_from_ballistic_formula() {
    let expected = (2.0_f32 * GRAVITY_M_S2 * JUMP_APEX_M).sqrt();
    assert!((JUMP_VELOCITY_M_S - expected).abs() < f32::EPSILON);
}

#[test]
fn arena_height_provides_ceiling_clearance() {
    let minimum = JUMP_APEX_M + CHARACTER_HEIGHT_M + 5.0;
    assert!(ARENA_HEIGHT_M > minimum);
}

#[test]
fn all_constants_are_finite_and_positive() {
    assert!(NAILGUN_PROJECTILE_SPEED.is_finite() && NAILGUN_PROJECTILE_SPEED > 0.0);
    assert!(GRAVITY_M_S2.is_finite() && GRAVITY_M_S2 > 0.0);
    assert!(JUMP_VELOCITY_M_S.is_finite() && JUMP_VELOCITY_M_S > 0.0);
    assert!(STEERING_ACCELERATION_M_S2.is_finite() && STEERING_ACCELERATION_M_S2 > 0.0);
    assert!(MAX_WALK_SPEED_M_S.is_finite() && MAX_WALK_SPEED_M_S > 0.0);
    assert!(GROUND_FRICTION_M_S2.is_finite() && GROUND_FRICTION_M_S2 > 0.0);
    assert!(ARENA_HEIGHT_M.is_finite() && ARENA_HEIGHT_M > 0.0);
    assert!(ARENA_HALF_EXTENT_M.is_finite() && ARENA_HALF_EXTENT_M > 0.0);
    assert!(PLAYER_RADIUS_M.is_finite() && PLAYER_RADIUS_M > 0.0);
}
