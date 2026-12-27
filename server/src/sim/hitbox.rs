//! Head and body hitboxes for server-authoritative hit registration.
//!
//! Each active player has two separate spherical hitboxes:
//! - a **head** hitbox centred above the torso, and
//! - a **body** hitbox centred on the torso.
//!
//! Hitboxes are computed from the authoritative player position and the
//! configurable [`HitboxConfig`]. They are separate from the visible character
//! geometry and are the only shapes the server tests for hitscan and projectile
//! collisions. Sleeping and dead players have no active hitbox.

use crate::game_contract::{HitLocation, HitboxConfig, LifecycleState, PlayerState, Vec3};

/// A single spherical hitbox in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hitbox {
    /// World-space centre of the hitbox.
    pub position: Vec3,
    /// Radius in metres.
    pub radius: f32,
}

/// The separate head and body hitboxes for one player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerHitboxes {
    /// Head hitbox (smaller, centred above the torso).
    pub head: Hitbox,
    /// Body hitbox (larger, centred on the torso).
    pub body: Hitbox,
}

/// Which hitbox a server-authoritative shot struck.
pub type HitboxHit = HitLocation;

/// Computes the head and body hitboxes for a player from their authoritative
/// state.
///
/// Returns [`None`] when the player is not `Active` (sleeping or dead), so
/// sleeping/dead players present no hitbox and cannot be hit.
pub fn compute_player_hitboxes(
    state: &PlayerState,
    config: &HitboxConfig,
) -> Option<PlayerHitboxes> {
    if state.lifecycle != LifecycleState::Active {
        return None;
    }

    let head_position = Vec3::new(
        state.position.x,
        state.position.y + config.head_offset_y_m,
        state.position.z,
    );
    let body_position = Vec3::new(
        state.position.x,
        state.position.y + config.body_offset_y_m,
        state.position.z,
    );

    Some(PlayerHitboxes {
        head: Hitbox {
            position: head_position,
            radius: config.head_radius_m,
        },
        body: Hitbox {
            position: body_position,
            radius: config.body_radius_m,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::{HitboxConfig, PlayerId, DEFAULT_HEALTH};

    fn active_state(position: Vec3) -> PlayerState {
        PlayerState {
            id: PlayerId(1),
            name: "test".to_string(),
            position,
            velocity: Vec3::ZERO,
            lifecycle: LifecycleState::Active,
            health: DEFAULT_HEALTH,
            score: 0,
            last_input_sequence: None,
            sleeping_start_tick: None,
            grounded: false,
            jump_ready: true,
        }
    }

    #[test]
    fn head_hitbox_is_above_body_hitbox() {
        let state = active_state(Vec3::new(0.0, 0.0, 0.0));
        let config = HitboxConfig::default();
        let hitboxes = compute_player_hitboxes(&state, &config).unwrap();

        assert!(hitboxes.head.position.y > hitboxes.body.position.y);
        assert!(hitboxes.head.radius < hitboxes.body.radius);
    }

    #[test]
    fn head_follows_player_vertical_offset() {
        let state = active_state(Vec3::new(3.0, 2.0, -5.0));
        let config = HitboxConfig::default();
        let hitboxes = compute_player_hitboxes(&state, &config).unwrap();

        assert!((hitboxes.head.position.x - 3.0).abs() < 1e-4);
        assert!((hitboxes.head.position.z - (-5.0)).abs() < 1e-4);
        assert!((hitboxes.head.position.y - (2.0 + config.head_offset_y_m)).abs() < 1e-4);
    }

    #[test]
    fn body_follows_player_torso_offset() {
        let state = active_state(Vec3::new(3.0, 2.0, -5.0));
        let config = HitboxConfig::default();
        let hitboxes = compute_player_hitboxes(&state, &config).unwrap();

        assert!((hitboxes.body.position.y - (2.0 + config.body_offset_y_m)).abs() < 1e-4);
    }

    #[test]
    fn sleeping_player_has_no_hitboxes() {
        let mut state = active_state(Vec3::ZERO);
        state.lifecycle = LifecycleState::Sleeping;
        let config = HitboxConfig::default();
        assert!(compute_player_hitboxes(&state, &config).is_none());
    }

    #[test]
    fn dead_player_has_no_hitboxes() {
        let mut state = active_state(Vec3::ZERO);
        state.lifecycle = LifecycleState::Dead;
        let config = HitboxConfig::default();
        assert!(compute_player_hitboxes(&state, &config).is_none());
    }

    #[test]
    fn custom_hitbox_dimensions_are_used() {
        let state = active_state(Vec3::ZERO);
        let config = HitboxConfig {
            head_radius_m: 0.25,
            body_radius_m: 0.60,
            head_offset_y_m: 1.60,
            body_offset_y_m: 1.00,
        };
        let hitboxes = compute_player_hitboxes(&state, &config).unwrap();

        assert!((hitboxes.head.radius - 0.25).abs() < 1e-4);
        assert!((hitboxes.body.radius - 0.60).abs() < 1e-4);
        assert!((hitboxes.head.position.y - 1.60).abs() < 1e-4);
        assert!((hitboxes.body.position.y - 1.00).abs() < 1e-4);
    }
}
