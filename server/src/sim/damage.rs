//! Damage subtraction and death detection.
//!
//! Applies damage to a player's health and reports whether the blow killed
//! them. The caller (lifecycle) decides what to do with a dead player.

use crate::game_contract::PlayerState;
use crate::sim::health::{apply_damage_to_state, is_dead};

/// Outcome of applying damage to a player.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DamageOutcome {
    /// Health remaining after the damage was applied.
    pub remaining_health: i32,
    /// `true` when the damage brought health to zero or below.
    pub killed: bool,
}

/// Subtracts `damage` from `state.health` and detects death.
///
/// Uses saturating subtraction so health never drops below zero. When
/// `killed` is `true`, `state.lifecycle` is left unchanged here; the caller
/// transitions it to [`crate::game_contract::LifecycleState::Dead`] (see
/// [`crate::sim::lifecycle`]).
pub fn apply_damage(state: &mut PlayerState, damage: i32) -> DamageOutcome {
    let remaining = apply_damage_to_state(state, damage);
    DamageOutcome {
        remaining_health: remaining,
        killed: is_dead(remaining),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with(health: i32) -> PlayerState {
        PlayerState {
            id: crate::game_contract::PlayerId(0),
            name: "test".to_string(),
            position: Default::default(),
            velocity: Default::default(),
            lifecycle: crate::game_contract::LifecycleState::Active,
            health,
            score: 0,
            last_input_sequence: None,
            sleeping_start_tick: None,
            grounded: false,
            jump_ready: true,
        }
    }

    #[test]
    fn railgun_damage_leaves_zero_health_and_reports_killed() {
        let mut state = state_with(100);
        let outcome = apply_damage(&mut state, 100);
        assert!(outcome.killed);
        assert_eq!(outcome.remaining_health, 0);
        assert_eq!(state.health, 0);
    }

    #[test]
    fn damage_below_zero_floors_and_reports_killed() {
        let mut state = state_with(10);
        let outcome = apply_damage(&mut state, 100);
        assert!(outcome.killed);
        assert_eq!(outcome.remaining_health, 0);
        assert_eq!(state.health, 0);
    }

    #[test]
    fn non_fatal_damage_reports_not_killed() {
        let mut state = state_with(100);
        let outcome = apply_damage(&mut state, 99);
        assert!(!outcome.killed);
        assert_eq!(outcome.remaining_health, 1);
        assert_eq!(state.health, 1);
    }

    #[test]
    fn damage_exactly_to_zero_is_a_kill() {
        let mut state = state_with(5);
        let outcome = apply_damage(&mut state, 5);
        assert!(outcome.killed);
        assert_eq!(outcome.remaining_health, 0);
    }

    #[test]
    fn zero_damage_never_kills() {
        let mut state = state_with(1);
        let outcome = apply_damage(&mut state, 0);
        assert!(!outcome.killed);
        assert_eq!(outcome.remaining_health, 1);
    }
}
