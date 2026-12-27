//! Death state and automatic respawn.
//!
//! When a player's health reaches zero they enter the Dead lifecycle state and
//! automatically respawn at a valid spawn point with exactly DEFAULT_HEALTH.
//! Respawning always resets health to 100 HP, regardless of accumulated health.

use crate::game_contract::{LifecycleState, PlayerState, SimulationConfig, DEFAULT_HEALTH};
use crate::sim::spawn;

/// Transitions `state` to the Dead lifecycle state.
pub fn mark_dead(state: &mut PlayerState) {
    state.lifecycle = LifecycleState::Dead;
}

/// Respawns `state` at `spawn`: returns to Active, resets health to exactly
/// [`DEFAULT_HEALTH`] (100 HP), and places the player at the spawn position and
/// velocity.
pub(crate) fn respawn(state: &mut PlayerState, spawn: &spawn::Spawn) {
    state.lifecycle = LifecycleState::Active;
    state.health = DEFAULT_HEALTH;
    state.position = spawn.position;
    state.velocity = spawn.velocity;
    state.grounded = false;
    state.jump_ready = true;
}

/// Selects the next valid spawn point for a (re)spawn.
///
/// Uses the deterministic golden-angle spawn sequence, which always yields a
/// point inside the arena with one radius of clearance.
pub(crate) fn spawn_for_player(ordinal: u64, config: &SimulationConfig) -> spawn::Spawn {
    spawn::spawn_for(ordinal, config)
}

/// Returns `true` when the player is dead and eligible for automatic respawn.
pub fn should_respawn(state: &PlayerState) -> bool {
    state.lifecycle == LifecycleState::Dead
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::{PlayerId, Vec3, DEFAULT_HEALTH};

    fn state_dead() -> PlayerState {
        PlayerState {
            id: PlayerId(1),
            name: "test".to_string(),
            position: Vec3::new(1.0, 2.0, 3.0),
            velocity: Vec3::new(4.0, 5.0, 6.0),
            lifecycle: LifecycleState::Dead,
            health: 0,
            score: 0,
            last_input_sequence: None,
            sleeping_start_tick: None,
            grounded: false,
            jump_ready: true,
        }
    }

    #[test]
    fn mark_dead_transitions_to_dead() {
        let mut state = PlayerState {
            id: PlayerId(1),
            position: Default::default(),
            velocity: Default::default(),
            lifecycle: LifecycleState::Active,
            health: 50,
            name: "test".to_string(),
            score: 0,
            last_input_sequence: None,
            sleeping_start_tick: None,
            grounded: false,
            jump_ready: true,
        };
        mark_dead(&mut state);
        assert_eq!(state.lifecycle, LifecycleState::Dead);
    }

    #[test]
    fn respawn_resets_health_to_exactly_default_and_clears_dead() {
        let mut state = state_dead();
        state.health = 450; // accumulated health
        let spawn = spawn::spawn_for(0, &SimulationConfig::default());
        respawn(&mut state, &spawn);
        assert_eq!(state.lifecycle, LifecycleState::Active);
        assert_eq!(state.health, DEFAULT_HEALTH);
        assert_eq!(state.position, spawn.position);
        assert_eq!(state.velocity, spawn.velocity);
    }

    #[test]
    fn should_respawn_true_only_for_dead() {
        let dead = state_dead();
        assert!(should_respawn(&dead));
        let mut active = state_dead();
        active.lifecycle = LifecycleState::Active;
        assert!(!should_respawn(&active));
    }

    #[test]
    fn spawn_for_player_is_always_inside_arena() {
        let config = SimulationConfig::default();
        let radius = config.arena.player_radius;
        let bound = config.arena.half_extent - radius;
        for ordinal in 0..64 {
            let spawn = spawn_for_player(ordinal, &config);
            assert!(spawn.position.x >= -bound && spawn.position.x <= bound);
            assert!(spawn.position.z >= -bound && spawn.position.z <= bound);
        }
    }
}
