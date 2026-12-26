//! Centralized gameplay constants for weapons and projectiles.
//
//! Every nailgun/projectile tuning value lives here so there is a single
//! place to rebalance the weapon. Values already settled by the Lead-owned
//! contract (`crate::game_contract`) are referenced directly from there
//! rather than duplicated:
//! - `NAILGUN_DAMAGE` (5 HP) and `NAILGUN_FIRE_INTERVAL_MS` (250 ms) are
//!   defined in `game_contract.rs`.
//!
//! Projectile speed, lifetime, range and collision radius are open tuning
//! decisions (ADR-0011 is proposed, not decided). The values below are the
//! initial baseline and must remain editable in this one file.

/// Nailgun projectile speed in metres per second.
pub const NAILGUN_PROJECTILE_SPEED: f32 = 30.0;

/// Nailgun projectile lifetime in seconds before it expires.
pub const NAILGUN_PROJECTILE_LIFETIME_SECONDS: f32 = 2.0;

/// Nailgun projectile maximum range in metres (speed * lifetime = 60 m).
pub const NAILGUN_PROJECTILE_MAX_RANGE: f32 = 60.0;

/// Nailgun projectile collision radius in metres.
pub const NAILGUN_PROJECTILE_COLLISION_RADIUS: f32 = 0.15;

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
}
