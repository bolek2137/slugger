//! Nailgun weapon cadence and firing validation.
//
//! Enforces the server-authoritative 4 shots/second (250 ms) minimum fire
//! interval per player against the monotonic simulation tick clock, and
//! validates fire intents before a projectile is spawned. The nailgun never
//! trusts client-reported timing.

use crate::game_contract::{Vec3, NAILGUN_FIRE_INTERVAL_MS};

/// Error returned when a nailgun fire intent is ineligible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NailgunError {
    /// The player is not registered in the simulation.
    PlayerNotFound,
    /// The aim direction is not finite or is a zero vector.
    InvalidAim,
    /// The player is still on cooldown from a previous shot.
    OnCooldown { ready_in_ticks: u64 },
}

/// Per-player nailgun state.
///
/// Tracks the simulation tick of the last shot so the 250 ms cadence limit
/// can be enforced against the monotonic, server-authoritative tick clock.
/// Each player maintains an independent cooldown.
#[derive(Clone, Copy, Debug)]
pub struct Nailgun {
    fire_interval_ticks: u64,
    last_fire_tick: Option<u64>,
}
impl Nailgun {
    /// Creates a nailgun with the given cadence expressed in simulation
    /// ticks. `fire_interval_ticks` must be at least 1.
    pub fn new(fire_interval_ticks: u64) -> Self {
        Self {
            fire_interval_ticks: fire_interval_ticks.max(1),
            last_fire_tick: None,
        }
    }

    /// Returns `Ok` when a shot at `current_tick` respects the cadence
    /// limit, otherwise an [`NailgunError::OnCooldown`] reporting how many
    /// ticks remain before the next shot is allowed.
    pub fn can_fire(&self, current_tick: u64) -> Result<(), NailgunError> {
        match self.last_fire_tick {
            None => Ok(()),
            Some(last) => {
                let next_allowed = last.saturating_add(self.fire_interval_ticks);
                if current_tick >= next_allowed {
                    Ok(())
                } else {
                    Err(NailgunError::OnCooldown {
                        ready_in_ticks: next_allowed - current_tick,
                    })
                }
            }
        }
    }

    /// Records that a shot was fired at `current_tick`, starting the cooldown.
    pub fn record_fire(&mut self, current_tick: u64) {
        self.last_fire_tick = Some(current_tick);
    }

    pub const fn fire_interval_ticks(&self) -> u64 {
        self.fire_interval_ticks
    }

    pub const fn last_fire_tick(&self) -> Option<u64> {
        self.last_fire_tick
    }
}

/// Computes the number of simulation ticks between nailgun shots from the
/// configured fixed timestep and the contract fire interval (250 ms).
pub fn fire_interval_ticks(timestep_seconds: f32) -> u64 {
    assert!(timestep_seconds.is_finite() && timestep_seconds > 0.0);
    let interval_seconds = NAILGUN_FIRE_INTERVAL_MS as f64 / 1000.0;
    let ticks = interval_seconds / f64::from(timestep_seconds);
    ticks.round().max(1.0) as u64
}

/// Validates and normalizes an aim direction for a nailgun shot.
///
/// Client-reported aim is never trusted raw: it must be finite and
/// non-zero, and is normalized server-side before the projectile is spawned.
pub fn validate_aim(aim: Vec3) -> Result<Vec3, NailgunError> {
    if !aim.x.is_finite() || !aim.y.is_finite() || !aim.z.is_finite() {
        return Err(NailgunError::InvalidAim);
    }
    let squared = aim.x * aim.x + aim.y * aim.y + aim.z * aim.z;
    if squared <= 0.0 || !squared.is_finite() {
        return Err(NailgunError::InvalidAim);
    }
    let inv_length = 1.0 / squared.sqrt();
    Ok(Vec3::new(
        aim.x * inv_length,
        aim.y * inv_length,
        aim.z * inv_length,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nailgun_at_120hz() -> Nailgun {
        // 250 ms at 120 Hz = exactly 30 ticks.
        Nailgun::new(fire_interval_ticks(1.0 / 120.0))
    }

    #[test]
    fn fire_interval_is_thirty_ticks_at_120hz() {
        assert_eq!(fire_interval_ticks(1.0 / 120.0), 30);
    }

    #[test]
    fn first_shot_always_allowed() {
        let mut gun = nailgun_at_120hz();
        assert!(gun.can_fire(0).is_ok());
        gun.record_fire(0);
        assert!(gun.can_fire(0).is_err());
    }

    #[test]
    fn cooldown_blocks_shots_until_interval_elapses() {
        let mut gun = nailgun_at_120hz();
        gun.record_fire(0);
        // Shots at ticks 1..29 are on cooldown (30 tick interval).
        for tick in 1..29 {
            assert!(
                gun.can_fire(tick).is_err(),
                "tick {tick} should be on cooldown"
            );
        }
        // Tick 30 is exactly one interval later and is allowed.
        assert_eq!(
            gun.can_fire(29),
            Err(NailgunError::OnCooldown { ready_in_ticks: 1 })
        );
        assert!(gun.can_fire(30).is_ok());
    }

    #[test]
    fn recording_a_new_fire_resets_the_cooldown() {
        let mut gun = nailgun_at_120hz();
        gun.record_fire(0);
        assert!(gun.can_fire(15).is_err());
        gun.record_fire(15); // server would reject, but state tracks the attempt
        assert!(gun.can_fire(44).is_err());
        assert!(gun.can_fire(45).is_ok());
    }

    #[test]
    fn players_have_independent_cooldowns() {
        // Each `Nailgun` is per-player; two instances do not share state.
        let mut a = nailgun_at_120hz();
        let b = nailgun_at_120hz();
        a.record_fire(0);
        assert!(a.can_fire(10).is_err());
        assert!(b.can_fire(10).is_ok());
    }

    #[test]
    fn validate_aim_rejects_non_finite_and_zero() {
        assert!(validate_aim(Vec3::new(f32::NAN, 0.0, 0.0)).is_err());
        assert!(validate_aim(Vec3::new(0.0, f32::INFINITY, 0.0)).is_err());
        assert!(validate_aim(Vec3::ZERO).is_err());
    }

    #[test]
    fn validate_aim_normalizes() {
        let aimed = validate_aim(Vec3::new(3.0, 0.0, 4.0)).unwrap();
        let len = (aimed.x * aimed.x + aimed.y * aimed.y + aimed.z * aimed.z).sqrt();
        assert!((len - 1.0).abs() < 1e-5);
        assert!((aimed.x - 0.6).abs() < 1e-5);
        assert!((aimed.z - 0.8).abs() < 1e-5);
    }
}
