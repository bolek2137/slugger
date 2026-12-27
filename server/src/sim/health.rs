//! Health domain: current hit points, healing and the damage application interface.
//!
//! Health is stored as [`i32`] on [`crate::game_contract::PlayerState`] and
//! accumulates indefinitely: there is no maximum health cap. Spawn and respawn
//! restore exactly [`DEFAULT_HEALTH`] (100 HP), and every health pickup heals
//! exactly [`HEALTH_PICKUP_AMOUNT`] (1 HP). See ADR-0008 (cumulative health).

use crate::game_contract::PlayerState;

/// Healing granted by collecting one health pickup. Pickups stack indefinitely;
/// there is no gameplay maximum health cap.
pub const HEALTH_PICKUP_AMOUNT: i32 = 1;

/// Returns `true` when `health` is at or below zero (the player is dead).
#[inline]
pub fn is_dead(health: i32) -> bool {
    health <= 0
}

/// Applies `damage` to `state`, subtracting from health without ever going
/// below zero. Returns the resulting health.
///
/// This is the damage application interface: it performs the subtraction and
/// leaves the death / respawn decision to the caller (see [`crate::sim::damage`]
/// and [`crate::sim::lifecycle`]). Damage is clamped to non-negative, so
/// negative damage is treated as zero and cannot heal through this path.
pub fn apply_damage_to_state(state: &mut PlayerState, damage: i32) -> i32 {
    let damage = damage.max(0);
    state.health = state.health.saturating_sub(damage).max(0);
    state.health
}

/// Applies `amount` of healing to `state`, adding to health with no upper cap.
/// Health accumulates indefinitely (100, 101, 102, ...).
///
/// Healing is clamped to non-negative, so negative healing is treated as zero.
pub fn apply_healing_to_state(state: &mut PlayerState, amount: i32) -> i32 {
    let amount = amount.max(0);
    state.health = state.health.saturating_add(amount);
    state.health
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with(health: i32) -> PlayerState {
        PlayerState {
            id: crate::game_contract::PlayerId(0),
            position: Default::default(),
            velocity: Default::default(),
            lifecycle: crate::game_contract::LifecycleState::Active,
            health,
            name: "test".to_string(),
            score: 0,
            last_input_sequence: None,
            sleeping_start_tick: None,
            grounded: false,
            jump_ready: true,
        }
    }

    #[test]
    fn is_dead_below_or_equal_zero() {
        assert!(is_dead(0));
        assert!(is_dead(-1));
        assert!(!is_dead(1));
        assert!(!is_dead(100));
    }

    #[test]
    fn damage_subtracts_and_floors_at_zero() {
        let mut state = state_with(100);
        assert_eq!(apply_damage_to_state(&mut state, 30), 70);
        assert_eq!(apply_damage_to_state(&mut state, 80), 0);
        // Never below zero.
        assert_eq!(apply_damage_to_state(&mut state, 1000), 0);
        assert_eq!(state.health, 0);
    }

    #[test]
    fn negative_damage_is_treated_as_zero() {
        let mut state = state_with(50);
        assert_eq!(apply_damage_to_state(&mut state, -10), 50);
        assert_eq!(state.health, 50);
    }

    #[test]
    fn healing_accumulates_indefinitely_without_cap() {
        let mut state = state_with(100);
        assert_eq!(apply_healing_to_state(&mut state, 1), 101);
        assert_eq!(apply_healing_to_state(&mut state, 1), 102);
        // Collect 200 pickups -> 302 HP, no clamp at 100 or 101.
        for _ in 0..200 {
            apply_healing_to_state(&mut state, HEALTH_PICKUP_AMOUNT);
        }
        assert_eq!(state.health, 302);
    }

    #[test]
    fn negative_healing_is_treated_as_zero() {
        let mut state = state_with(50);
        assert_eq!(apply_healing_to_state(&mut state, -5), 50);
        assert_eq!(state.health, 50);
    }
}
