//! Sphere-vs-arena contact resolution.
//!
//! Positions are corrected first so the sphere never remains penetrating a
//! surface. Velocity is reflected only when it points into the contacted
//! surface, which makes wall-wall corners and repeated floor contacts stable.

use crate::game_contract::{ArenaConfig, MovementConfig, PlayerState};

/// Step order 4: resolve floor, ceiling and all four walls.
pub(crate) fn resolve_arena_contacts(
    state: &mut PlayerState,
    arena: &ArenaConfig,
    movement: &MovementConfig,
) {
    let radius = arena.player_radius.max(0.0);
    let horizontal_bound = (arena.half_extent - radius).max(0.0);
    let floor_y = radius;
    let ceiling_y = (arena.height - radius).max(floor_y);

    if state.position.y < floor_y {
        state.position.y = floor_y;
        if state.velocity.y < 0.0 {
            state.velocity.y = -state.velocity.y * movement.floor_restitution;
        }
    } else if state.position.y > ceiling_y {
        state.position.y = ceiling_y;
        if state.velocity.y > 0.0 {
            state.velocity.y = -state.velocity.y * movement.floor_restitution;
        }
    }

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
