//! Centralized gameplay constants for weapons, projectiles, movement, and arena.
//
//! Every tuning value lives here so there is a single place to rebalance the
//! game. Values already settled by the Lead-owned contract (`crate::game_contract`)
//! are referenced directly from there rather than duplicated:
//! - `NAILGUN_DAMAGE` (5 HP) and `NAILGUN_FIRE_INTERVAL_MS` (250 ms) are
//!   defined in `game_contract.rs`.
//! - `RAILGUN_DAMAGE` (100 HP), `RAILGUN_CHARGE_MS` (0 ms, immediate fire) are
//!   defined in `game_contract.rs`.
//! - `DEFAULT_HEALTH` (100 HP) is defined in `game_contract.rs`.
//!
//! Movement, arena, and jump values are centralized here. `MovementConfig::default()`
//! in `game_contract.rs` references these constants so values are not scattered.
//!
//! Jump height formula: H_jump = 20 × H_character = 20 × 1.8 m = 36 m.
//! Jump velocity: v0 = sqrt(2 × g × H_jump) = sqrt(2 × 18 × 36) = 36 m/s.
//! Time to apex: v0 / g = 36 / 18 = 2 seconds = 240 ticks at 120 Hz.

/// Nailgun projectile speed in metres per second.
pub const NAILGUN_PROJECTILE_SPEED: f32 = 30.0;

/// Nailgun projectile lifetime in seconds before it expires.
pub const NAILGUN_PROJECTILE_LIFETIME_SECONDS: f32 = 2.0;

/// Nailgun projectile maximum range in metres (speed * lifetime = 60 m).
pub const NAILGUN_PROJECTILE_MAX_RANGE: f32 = 60.0;

/// Nailgun projectile collision radius in metres.
pub const NAILGUN_PROJECTILE_COLLISION_RADIUS: f32 = 0.15;

/// Character standing height in metres (gameplay collision dimension).
/// Used to compute jump height: H_jump = 20 × H_character.
pub const CHARACTER_HEIGHT_M: f32 = 1.8;

/// Target jump apex as a multiple of character height (20× per design directive).
pub const JUMP_HEIGHT_MULTIPLIER: f32 = 20.0;

/// Target jump apex in metres: 20 × 1.8 = 36 m.
pub const JUMP_APEX_M: f32 = CHARACTER_HEIGHT_M * JUMP_HEIGHT_MULTIPLIER;

/// Arena half-extent in metres (square arena, -halfExtent..+halfExtent).
pub const ARENA_HALF_EXTENT_M: f32 = 24.0;

/// Arena height in metres. Must exceed JUMP_APEX_M + CHARACTER_HEIGHT_M + safety margin.
/// 45 m = 36 m jump + 1.8 m character + ~7.2 m clearance margin.
pub const ARENA_HEIGHT_M: f32 = 45.0;

/// Player collision radius in metres (sphere/hitbox radius).
pub const PLAYER_RADIUS_M: f32 = 0.75;

/// Head hitbox radius in metres, centred above the torso.
pub const HITBOX_HEAD_RADIUS_M: f32 = 0.30;

/// Body hitbox radius in metres, centred on the torso.
pub const HITBOX_BODY_RADIUS_M: f32 = 0.75;

/// Vertical offset from the player's feet position to the head hitbox centre (+Y up).
pub const HITBOX_HEAD_OFFSET_Y_M: f32 = 1.45;

/// Vertical offset from the player's feet position to the body hitbox centre.
pub const HITBOX_BODY_OFFSET_Y_M: f32 = 0.90;

/// First-person eye/aim-line height above the player's feet (+Y up).
///
/// This matches the browser camera's eye height so authoritative hitscan
/// origins line up with the player's crosshair.
pub const PLAYER_EYE_HEIGHT_M: f32 = 1.6;

/// Nailgun muzzle offset forward from the eye along the aim direction.
///
/// Keeps the projectile from spawning inside a nearby target's inflated body
/// hitbox when the shooter is face-to-face with them.
pub const NAILGUN_MUZZLE_OFFSET_M: f32 = 0.5;

/// Gravity in metres per second squared.
pub const GRAVITY_M_S2: f32 = 18.0;

/// Jump initial vertical velocity in metres per second.
/// Derived: v0 = sqrt(2 × g × H_jump) = sqrt(2 × 18 × 36) = 36 m/s.
pub const JUMP_VELOCITY_M_S: f32 = 36.0;

/// Horizontal walking acceleration in metres per second squared.
///
/// Tuned for responsive first-person control: at 120 Hz the player reaches the
/// 6 m/s walking cap in about 0.15 s from rest.
pub const STEERING_ACCELERATION_M_S2: f32 = 40.0;

/// Maximum horizontal walking speed in metres per second.
pub const MAX_WALK_SPEED_M_S: f32 = 6.0;

/// Ground friction deceleration in metres per second squared (applied when grounded with no input).
///
/// Matches the responsive acceleration tuning so releasing input stops the
/// player from full walking speed in about 0.15 s.
pub const GROUND_FRICTION_M_S2: f32 = 40.0;

/// Airborne horizontal control factor (0 = no air control, 1 = full ground control).
pub const AIR_CONTROL_FACTOR: f32 = 0.4;

/// Wall collision restitution (0 = stop, 1 = perfect bounce).
pub const WALL_RESTITUTION: f32 = 0.3;

/// Floor collision restitution (0 = no bounce on landing).
pub const FLOOR_RESTITUTION: f32 = 0.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_are_finite_and_positive() {
        assert!(NAILGUN_PROJECTILE_SPEED.is_finite() && NAILGUN_PROJECTILE_SPEED > 0.0);
        assert!(
            NAILGUN_PROJECTILE_LIFETIME_SECONDS.is_finite()
                && NAILGUN_PROJECTILE_LIFETIME_SECONDS > 0.0
        );
        assert!(NAILGUN_PROJECTILE_MAX_RANGE.is_finite() && NAILGUN_PROJECTILE_MAX_RANGE > 0.0);
        assert!(
            NAILGUN_PROJECTILE_COLLISION_RADIUS.is_finite()
                && NAILGUN_PROJECTILE_COLLISION_RADIUS > 0.0
        );
    }

    #[test]
    fn jump_apex_is_twenty_times_character_height() {
        let expected = CHARACTER_HEIGHT_M * JUMP_HEIGHT_MULTIPLIER;
        assert!((JUMP_APEX_M - expected).abs() < f32::EPSILON);
        assert!((JUMP_APEX_M - 36.0).abs() < f32::EPSILON);
    }

    #[test]
    fn jump_velocity_matches_ballistic_formula() {
        // v0 = sqrt(2 * g * H_jump)
        let expected = (2.0 * GRAVITY_M_S2 * JUMP_APEX_M).sqrt();
        assert!((JUMP_VELOCITY_M_S - expected).abs() < f32::EPSILON);
        assert!((JUMP_VELOCITY_M_S - 36.0).abs() < f32::EPSILON);
    }

    #[test]
    fn time_to_apex_is_consistent_with_120hz() {
        // t = v0 / g = 36 / 18 = 2 seconds = 240 ticks at 120 Hz
        let time_to_apex = JUMP_VELOCITY_M_S / GRAVITY_M_S2;
        assert!((time_to_apex - 2.0).abs() < f32::EPSILON);
        let ticks_to_apex = (time_to_apex * 120.0) as u32;
        assert_eq!(ticks_to_apex, 240);
    }

    #[test]
    fn arena_height_exceeds_jump_apex_with_margin() {
        // Arena height must exceed jump apex + character height + safety margin
        let minimum = JUMP_APEX_M + CHARACTER_HEIGHT_M + 5.0;
        assert!(ARENA_HEIGHT_M > minimum, "arena too low for jump height");
    }

    #[test]
    fn movement_values_are_reasonable() {
        const {
            assert!(STEERING_ACCELERATION_M_S2 > 0.0);
        }
        const {
            assert!(MAX_WALK_SPEED_M_S > 0.0);
        }
        const {
            assert!(GROUND_FRICTION_M_S2 > 0.0);
        }
        const {
            assert!(AIR_CONTROL_FACTOR >= 0.0 && AIR_CONTROL_FACTOR <= 1.0);
        }
        const {
            assert!(WALL_RESTITUTION >= 0.0 && WALL_RESTITUTION <= 1.0);
        }
        const {
            assert!(FLOOR_RESTITUTION >= 0.0 && FLOOR_RESTITUTION <= 1.0);
        }
    }

    #[test]
    fn hitbox_head_is_smaller_than_body() {
        const { assert!(HITBOX_HEAD_RADIUS_M < HITBOX_BODY_RADIUS_M) };
    }

    #[test]
    fn hitbox_head_is_above_body() {
        const { assert!(HITBOX_HEAD_OFFSET_Y_M > HITBOX_BODY_OFFSET_Y_M) };
    }

    #[test]
    fn hitbox_dimensions_are_positive() {
        const {
            assert!(HITBOX_HEAD_RADIUS_M > 0.0);
            assert!(HITBOX_BODY_RADIUS_M > 0.0);
            assert!(HITBOX_HEAD_OFFSET_Y_M > 0.0);
            assert!(HITBOX_BODY_OFFSET_Y_M > 0.0);
        };
    }
}
