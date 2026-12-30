//! Sphere-vs-arena contact resolution without bouncing.
//!
//! Positions are corrected first so the sphere never remains penetrating a
//! surface. Floor contact stops downward motion and marks the player grounded;
//! ceiling contact stops upward motion. Walls reflect with the configured
//! restitution (no perfect bounce).

use crate::game_contract::{ArenaConfig, MovementConfig, Obstacle, PlayerState, Vec3};

/// Resolves a player sphere against solid obstacle boxes.
///
/// The player is treated as a sphere centred at `state.position`. Outside
/// contact pushes along the closest-point normal; if the centre is already
/// inside, the nearest face is used. Landing on top sets `grounded` and clears
/// downward velocity.
pub(crate) fn resolve_player_obstacles(
    state: &mut PlayerState,
    obstacles: &[Obstacle],
    radius: f32,
) {
    for obstacle in obstacles {
        let closest = Vec3::new(
            state.position.x.clamp(obstacle.min.x, obstacle.max.x),
            state.position.y.clamp(obstacle.min.y, obstacle.max.y),
            state.position.z.clamp(obstacle.min.z, obstacle.max.z),
        );
        let delta = Vec3::new(
            state.position.x - closest.x,
            state.position.y - closest.y,
            state.position.z - closest.z,
        );
        let distance_squared = delta.x * delta.x + delta.y * delta.y + delta.z * delta.z;
        if distance_squared > radius * radius {
            continue;
        }

        let normal = if distance_squared > 1.0e-8 {
            let distance = distance_squared.sqrt();
            let push = radius - distance;
            let normal = Vec3::new(delta.x / distance, delta.y / distance, delta.z / distance);
            state.position.x += normal.x * push;
            state.position.y += normal.y * push;
            state.position.z += normal.z * push;
            normal
        } else {
            // Centre is inside the box: choose the nearest face.
            let faces = [
                (state.position.x - obstacle.min.x, Vec3::new(-1.0, 0.0, 0.0)),
                (obstacle.max.x - state.position.x, Vec3::new(1.0, 0.0, 0.0)),
                (state.position.y - obstacle.min.y, Vec3::new(0.0, -1.0, 0.0)),
                (obstacle.max.y - state.position.y, Vec3::new(0.0, 1.0, 0.0)),
                (state.position.z - obstacle.min.z, Vec3::new(0.0, 0.0, -1.0)),
                (obstacle.max.z - state.position.z, Vec3::new(0.0, 0.0, 1.0)),
            ];
            let (distance, normal) = faces
                .into_iter()
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap();
            let push = distance.max(0.0) + radius;
            state.position.x += normal.x * push;
            state.position.y += normal.y * push;
            state.position.z += normal.z * push;
            normal
        };

        if normal.y > 0.5 {
            state.grounded = true;
            if state.velocity.y < 0.0 {
                state.velocity.y = 0.0;
            }
        } else if normal.y < -0.5 && state.velocity.y > 0.0 {
            state.velocity.y = 0.0;
        }
    }
}

/// Step order 5: resolve floor, ceiling and all four walls.
///
/// On floor contact the player is snapped to the floor, downward velocity is
/// killed, and `state.grounded` is set to `true`. On ceiling contact upward
/// velocity is killed. Walls reflect with `wall_restitution`.
pub(crate) fn resolve_arena_contacts(
    state: &mut PlayerState,
    arena: &ArenaConfig,
    movement: &MovementConfig,
) {
    let radius = arena.player_radius.max(0.0);
    let horizontal_bound = (arena.half_extent - radius).max(0.0);
    let floor_y = radius;
    let ceiling_y = (arena.height - radius).max(floor_y);

    // Floor contact: stop downward motion, mark grounded (no bounce).
    if state.position.y < floor_y {
        state.position.y = floor_y;
        if state.velocity.y < 0.0 {
            state.velocity.y = 0.0;
        }
        state.grounded = true;
    } else if state.position.y > ceiling_y {
        // Ceiling contact: stop upward motion (no bounce).
        state.position.y = ceiling_y;
        if state.velocity.y > 0.0 {
            state.velocity.y = 0.0;
        }
    }

    // Walls: reflect with restitution.
    if state.position.x < -horizontal_bound {
        state.position.x = -horizontal_bound;
        if state.velocity.x < 0.0 {
            state.velocity.x = -state.velocity.x * movement.wall_restitution;
        }
    } else if state.position.x > horizontal_bound {
        state.position.x = horizontal_bound;
        if state.velocity.x > 0.0 {
            state.velocity.x = -state.velocity.x * movement.wall_restitution;
        }
    }

    if state.position.z < -horizontal_bound {
        state.position.z = -horizontal_bound;
        if state.velocity.z < 0.0 {
            state.velocity.z = -state.velocity.z * movement.wall_restitution;
        }
    } else if state.position.z > horizontal_bound {
        state.position.z = horizontal_bound;
        if state.velocity.z > 0.0 {
            state.velocity.z = -state.velocity.z * movement.wall_restitution;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::{ArenaConfig, MovementConfig, PlayerState, Vec3};

    fn default_arena() -> ArenaConfig {
        ArenaConfig {
            half_extent: 24.0,
            height: 45.0,
            player_radius: 0.75,
        }
    }

    fn default_movement() -> MovementConfig {
        MovementConfig::default()
    }

    fn player_at(position: Vec3, velocity: Vec3) -> PlayerState {
        PlayerState {
            id: crate::game_contract::PlayerId(1),
            name: "test".to_string(),
            position,
            velocity,
            lifecycle: crate::game_contract::LifecycleState::Active,
            health: 100,
            score: 0,
            last_input_sequence: None,
            sleeping_start_tick: None,
            grounded: false,
            jump_ready: true,
        }
    }

    #[test]
    fn floor_contact_stops_downward_motion_without_bounce() {
        let mut state = player_at(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.0, -10.0, 0.0));
        let arena = default_arena();
        let movement = default_movement();
        assert!(!state.grounded);
        resolve_arena_contacts(&mut state, &arena, &movement);
        assert!((state.position.y - 0.75).abs() < 1.0e-6);
        assert!((state.velocity.y).abs() < 1.0e-6);
        assert!(state.grounded);
    }

    #[test]
    fn floor_contact_does_not_bounce_upward_velocity() {
        let mut state = player_at(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 5.0, 0.0));
        let arena = default_arena();
        let movement = default_movement();
        resolve_arena_contacts(&mut state, &arena, &movement);
        // Position is above floor, no correction; velocity unchanged.
        assert!((state.position.y - 1.0).abs() < 1.0e-6);
        assert!((state.velocity.y - 5.0).abs() < 1.0e-6);
    }

    #[test]
    fn ceiling_contact_stops_upward_motion_without_bounce() {
        let radius = 0.75;
        let ceiling = 45.0 - radius;
        let mut state = player_at(
            Vec3::new(0.0, ceiling + 1.0, 0.0),
            Vec3::new(0.0, 10.0, 0.0),
        );
        let arena = default_arena();
        let movement = default_movement();
        resolve_arena_contacts(&mut state, &arena, &movement);
        assert!((state.position.y - ceiling).abs() < 1.0e-6);
        assert!((state.velocity.y).abs() < 1.0e-6);
    }

    #[test]
    fn wall_contact_reflects_with_restitution() {
        let radius = 0.75;
        let bound = 24.0 - radius;
        let mut state = player_at(Vec3::new(bound + 1.0, 0.75, 0.0), Vec3::new(5.0, 0.0, 0.0));
        let arena = default_arena();
        let movement = default_movement();
        resolve_arena_contacts(&mut state, &arena, &movement);
        assert!((state.position.x - bound).abs() < 1.0e-6);
        // Reflected: -5.0 * 0.3 = -1.5
        assert!((state.velocity.x - (-5.0 * 0.3)).abs() < 1.0e-6);
    }

    #[test]
    fn wall_restitution_is_configurable() {
        let radius = 0.75;
        let bound = 24.0 - radius;
        let mut state = player_at(Vec3::new(bound + 1.0, 0.75, 0.0), Vec3::new(10.0, 0.0, 0.0));
        let arena = default_arena();
        let mut movement = default_movement();
        movement.wall_restitution = 0.5;
        resolve_arena_contacts(&mut state, &arena, &movement);
        assert!((state.velocity.x - (-10.0 * 0.5)).abs() < 1.0e-6);
    }

    #[test]
    fn corner_contact_resolves_both_walls_without_penetration() {
        let radius = 0.75;
        let bound = 24.0 - radius;
        let mut state = player_at(
            Vec3::new(bound + 1.0, 0.75, bound + 1.0),
            Vec3::new(5.0, 0.0, 5.0),
        );
        let arena = default_arena();
        let movement = default_movement();
        resolve_arena_contacts(&mut state, &arena, &movement);
        assert!(state.position.x <= bound + 1.0e-6);
        assert!(state.position.z <= bound + 1.0e-6);
        assert!(state.position.x >= -bound - 1.0e-6);
        assert!(state.position.z >= -bound - 1.0e-6);
    }
}
