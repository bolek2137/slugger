//! Walking, jumping, friction, air control, integration and speed limits.
//!
//! Movement is server-authoritative. Players walk on the arena floor with
//! WASD, jump with SPACE (one jump per press, only when grounded), and land
//! cleanly without automatic bouncing.

use crate::game_contract::{InputState, MovementConfig, PlayerState};

/// Threshold below which input is treated as neutral (no active steering).
const NEUTRAL_INPUT_THRESHOLD: f32 = 0.01;

/// Step order 1: world-space steering acceleration.
///
/// When grounded, full `steering_acceleration` applies. When airborne,
/// acceleration is scaled by `air_control` for reduced aerial control.
pub(crate) fn apply_steering(
    state: &mut PlayerState,
    input: InputState,
    movement: &MovementConfig,
    timestep_seconds: f32,
) {
    let acceleration = if state.grounded {
        movement.steering_acceleration
    } else {
        movement.steering_acceleration * movement.air_control
    };
    state.velocity.x += input.move_x() * acceleration * timestep_seconds;
    state.velocity.z += input.move_z() * acceleration * timestep_seconds;
}

/// Step order 2: ground friction.
///
/// Decelerates horizontal velocity toward zero when the player is grounded
/// and not actively steering, so players can come to a complete stop. Has no
/// effect while airborne.
pub(crate) fn apply_ground_friction(
    state: &mut PlayerState,
    input: InputState,
    movement: &MovementConfig,
    timestep_seconds: f32,
) {
    if !state.grounded {
        return;
    }
    let input_magnitude =
        (input.move_x() * input.move_x() + input.move_z() * input.move_z()).sqrt();
    if input_magnitude >= NEUTRAL_INPUT_THRESHOLD {
        return;
    }
    let speed_squared = state.velocity.x * state.velocity.x + state.velocity.z * state.velocity.z;
    if !speed_squared.is_finite() || speed_squared == 0.0 {
        return;
    }
    let speed = speed_squared.sqrt();
    let delta = movement.ground_friction * timestep_seconds;
    if speed <= delta {
        state.velocity.x = 0.0;
        state.velocity.z = 0.0;
    } else {
        let scale = (speed - delta) / speed;
        state.velocity.x *= scale;
        state.velocity.z *= scale;
    }
}

/// Step order 3: gravity.
pub(crate) fn apply_gravity(
    state: &mut PlayerState,
    movement: &MovementConfig,
    timestep_seconds: f32,
) {
    state.velocity.y -= movement.gravity * timestep_seconds;
}

/// Step order 4: semi-implicit Euler integration of position.
pub(crate) fn integrate(state: &mut PlayerState, timestep_seconds: f32) {
    state.position.x += state.velocity.x * timestep_seconds;
    state.position.y += state.velocity.y * timestep_seconds;
    state.position.z += state.velocity.z * timestep_seconds;
}

/// Step order 6: clamp horizontal speed to max_walk_speed.
///
/// Players can stop completely (no minimum speed).
pub(crate) fn clamp_horizontal_speed(state: &mut PlayerState, movement: &MovementConfig) {
    let max_speed = movement.max_walk_speed.max(0.0);
    let velocity_x = state.velocity.x;
    let velocity_z = state.velocity.z;
    let speed_squared = velocity_x * velocity_x + velocity_z * velocity_z;

    if !speed_squared.is_finite() {
        state.velocity.x = 0.0;
        state.velocity.z = 0.0;
        return;
    }

    let speed = speed_squared.sqrt();
    if speed > max_speed && speed > 0.0 {
        let scale = max_speed / speed;
        state.velocity.x = velocity_x * scale;
        state.velocity.z = velocity_z * scale;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::{InputState, MovementConfig, Vec3};

    fn default_movement() -> MovementConfig {
        MovementConfig::default()
    }

    fn player_at(position: Vec3, velocity: Vec3, grounded: bool) -> PlayerState {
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
            grounded,
            jump_ready: true,
        }
    }

    #[test]
    fn steering_accelerates_in_input_direction() {
        let mut state = player_at(Vec3::ZERO, Vec3::ZERO, true);
        let movement = default_movement();
        let input = InputState::try_new(1.0, 0.0).unwrap();
        let timestep = 1.0 / 120.0;
        apply_steering(&mut state, input, &movement, timestep);
        let expected = movement.steering_acceleration * timestep;
        assert!((state.velocity.x - expected).abs() < 1.0e-6);
        assert!((state.velocity.z).abs() < 1.0e-6);
    }

    #[test]
    fn diagonal_input_is_normalized_no_speed_boost() {
        let mut state = player_at(Vec3::ZERO, Vec3::ZERO, true);
        let movement = default_movement();
        let diagonal = std::f32::consts::FRAC_1_SQRT_2;
        let input = InputState::try_new(diagonal, diagonal).unwrap();
        let timestep = 1.0 / 120.0;
        apply_steering(&mut state, input, &movement, timestep);
        let step = movement.steering_acceleration * timestep;
        assert!((state.velocity.x - diagonal * step).abs() < 1.0e-6);
        assert!((state.velocity.z - diagonal * step).abs() < 1.0e-6);
        let speed =
            (state.velocity.x * state.velocity.x + state.velocity.z * state.velocity.z).sqrt();
        assert!((speed - step).abs() < 1.0e-6);
    }

    #[test]
    fn air_control_reduces_acceleration_when_airborne() {
        let mut state = player_at(Vec3::ZERO, Vec3::ZERO, false);
        let movement = default_movement();
        let input = InputState::try_new(1.0, 0.0).unwrap();
        let timestep = 1.0 / 120.0;
        apply_steering(&mut state, input, &movement, timestep);
        let expected = movement.steering_acceleration * movement.air_control * timestep;
        assert!((state.velocity.x - expected).abs() < 1.0e-6);
    }

    #[test]
    fn ground_friction_brings_player_to_complete_stop() {
        let mut state = player_at(Vec3::ZERO, Vec3::new(6.0, 0.0, 0.0), true);
        let movement = default_movement();
        let input = InputState::NEUTRAL;
        let timestep = 1.0 / 120.0;
        // Friction reduces speed by ground_friction * dt = 10 * (1/120) = 0.0833 per step.
        // From 6.0 m/s, needs 6.0 / 0.0833 = 72 steps to stop.
        for _ in 0..80 {
            apply_ground_friction(&mut state, input, &movement, timestep);
        }
        assert!((state.velocity.x).abs() < 1.0e-6);
        assert!((state.velocity.z).abs() < 1.0e-6);
    }

    #[test]
    fn ground_friction_has_no_effect_while_airborne() {
        let mut state = player_at(Vec3::ZERO, Vec3::new(6.0, 0.0, 0.0), false);
        let movement = default_movement();
        let input = InputState::NEUTRAL;
        let timestep = 1.0 / 120.0;
        let before = state.velocity;
        apply_ground_friction(&mut state, input, &movement, timestep);
        assert_eq!(state.velocity, before);
    }

    #[test]
    fn ground_friction_has_no_effect_with_active_input() {
        let mut state = player_at(Vec3::ZERO, Vec3::new(6.0, 0.0, 0.0), true);
        let movement = default_movement();
        let input = InputState::try_new(1.0, 0.0).unwrap();
        let timestep = 1.0 / 120.0;
        let before = state.velocity.x;
        apply_ground_friction(&mut state, input, &movement, timestep);
        assert!((state.velocity.x - before).abs() < 1.0e-6);
    }

    #[test]
    fn clamp_limits_to_max_walk_speed() {
        let mut state = player_at(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), true);
        let movement = default_movement();
        clamp_horizontal_speed(&mut state, &movement);
        let speed =
            (state.velocity.x * state.velocity.x + state.velocity.z * state.velocity.z).sqrt();
        assert!((speed - movement.max_walk_speed).abs() < 1.0e-6);
    }

    #[test]
    fn clamp_allows_complete_stop() {
        let mut state = player_at(Vec3::ZERO, Vec3::ZERO, true);
        let movement = default_movement();
        clamp_horizontal_speed(&mut state, &movement);
        assert!((state.velocity.x).abs() < 1.0e-6);
        assert!((state.velocity.z).abs() < 1.0e-6);
    }

    #[test]
    fn jump_velocity_reaches_20x_character_height() {
        let movement = default_movement();
        let h_character = 1.8;
        let h_jump = 20.0 * h_character; // 36 m
                                         // v^2 = 2 * g * h  =>  v = sqrt(2 * 18 * 36) = 36
        let expected_v = (2.0 * movement.gravity * h_jump).sqrt();
        assert!((movement.jump_velocity - expected_v).abs() < 1.0e-6);
        // Time to apex = v / g = 36 / 18 = 2 seconds = 240 ticks at 120 Hz.
        let ticks_to_apex = (movement.jump_velocity / movement.gravity * 120.0) as u32;
        assert_eq!(ticks_to_apex, 240);
    }
}
