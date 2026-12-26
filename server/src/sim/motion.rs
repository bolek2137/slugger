//! Horizontal steering, gravity, integration and speed limits.

use crate::game_contract::{InputState, MovementConfig, PlayerState, Vec3};

/// Step order 1 and 2: world-space steering acceleration, then gravity.
pub(crate) fn apply_steering_and_gravity(
    state: &mut PlayerState,
    input: InputState,
    movement: &MovementConfig,
    timestep_seconds: f32,
) {
    state.velocity.x += input.move_x() * movement.steering_acceleration * timestep_seconds;
    state.velocity.z += input.move_z() * movement.steering_acceleration * timestep_seconds;
    state.velocity.y -= movement.gravity * timestep_seconds;
}

/// Step order 3: semi-implicit Euler integration of position.
pub(crate) fn integrate(state: &mut PlayerState, timestep_seconds: f32) {
    state.position.x += state.velocity.x * timestep_seconds;
    state.position.y += state.velocity.y * timestep_seconds;
    state.position.z += state.velocity.z * timestep_seconds;
}

/// Step order 5: clamp horizontal speed while preserving travel direction.
///
/// If round-off or opposing steering would bring the horizontal velocity to
/// exactly zero, the deterministic spawn heading supplies the direction.
pub(crate) fn clamp_horizontal_speed(
    state: &mut PlayerState,
    movement: &MovementConfig,
    spawn_heading: Vec3,
) {
    let min_speed = movement.min_horizontal_speed.max(0.0);
    let max_speed = movement.max_horizontal_speed.max(min_speed);
    let velocity_x = state.velocity.x;
    let velocity_z = state.velocity.z;
    let speed_squared = velocity_x * velocity_x + velocity_z * velocity_z;

    if !speed_squared.is_finite() {
        state.velocity.x = spawn_heading.x * min_speed;
        state.velocity.z = spawn_heading.z * min_speed;
        return;
    }

    let speed = speed_squared.sqrt();
    if speed > max_speed && speed > 0.0 {
        let scale = max_speed / speed;
        state.velocity.x = velocity_x * scale;
        state.velocity.z = velocity_z * scale;
    } else if speed < min_speed {
        if speed > f32::EPSILON {
            let scale = min_speed / speed;
            state.velocity.x = velocity_x * scale;
            state.velocity.z = velocity_z * scale;
        } else {
            state.velocity.x = spawn_heading.x * min_speed;
            state.velocity.z = spawn_heading.z * min_speed;
        }
    }
}
