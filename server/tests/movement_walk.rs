//! Integration tests for walking movement (WASD) through [`Simulation::step`].
//!
//! Covers: ground acceleration, diagonal normalization, stopping via ground
//! friction, speed clamping, air control, configurable friction/speed, and
//! multiple players walking simultaneously.

use slugger_server::game_contract::{InputCommand, InputState, PlayerId, SimulationConfig};
use slugger_server::sim::Simulation;

const EPSILON: f32 = 1.0e-4;

fn horizontal_speed(velocity_x: f32, velocity_z: f32) -> f32 {
    (velocity_x * velocity_x + velocity_z * velocity_z).sqrt()
}

fn assert_close(actual: f32, expected: f32) {
    let tolerance = EPSILON * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual} (tolerance {tolerance})"
    );
}

fn command(player_id: u64, sequence: u64, state: InputState, jump: bool) -> InputCommand {
    InputCommand {
        player_id: PlayerId(player_id),
        sequence,
        state,
        jump,
    }
}

/// Default arena with gravity so the player falls to the floor and can walk.
fn walk_config() -> SimulationConfig {
    SimulationConfig::default()
}

/// Steps until the player is resting on the arena floor (grounded).
fn wait_until_grounded(simulation: &mut Simulation, id: PlayerId) {
    for _ in 0..2000 {
        simulation.step();
        if simulation.player(id).unwrap().grounded {
            return;
        }
    }
    panic!("player never reached the floor");
}

#[test]
fn wasd_walking_moves_player_in_input_direction() {
    let mut simulation = Simulation::new(walk_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();

    // Walk forward for a full second (120 ticks).
    for _ in 0..120 {
        simulation.step();
    }

    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(
        player.velocity.x > 0.0,
        "player should move +X with W input"
    );
    assert!(
        (player.velocity.z).abs() < EPSILON,
        "no Z movement for pure X input"
    );
    assert!(player.grounded);
}

#[test]
fn diagonal_input_is_normalized_no_speed_boost() {
    // Start from rest on the floor so full ground acceleration applies.
    let mut config = walk_config();
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.movement.max_walk_speed = 100.0; // no clamping for this check
    config.arena.half_extent = 1000.0; // avoid wall contact
    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    simulation
        .set_input(command(
            1,
            1,
            InputState::try_new(diagonal, diagonal).unwrap(),
            false,
        ))
        .unwrap();

    let acceleration_step =
        simulation.config().movement.steering_acceleration * simulation.config().timestep_seconds;
    for _ in 0..120 {
        simulation.step();
    }

    let player = simulation.player(PlayerId(1)).unwrap();
    let speed = horizontal_speed(player.velocity.x, player.velocity.z);
    // Diagonal input must not produce a speed boost: axis-aligned and diagonal
    // at magnitude 1 give the same speed.
    let expected_speed = acceleration_step * 120.0;
    assert!(
        (speed - expected_speed).abs() < 0.5,
        "diagonal speed {speed} should match axis-aligned {expected_speed} (no boost)"
    );
    // Components should be equal for diagonal input.
    assert!(
        (player.velocity.x - player.velocity.z).abs() < 0.5,
        "diagonal components should be equal: x={} z={}",
        player.velocity.x,
        player.velocity.z
    );
}

#[test]
fn player_can_stop_completely_no_min_speed() {
    let mut simulation = Simulation::new(walk_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    // Accelerate to a walk.
    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();
    for _ in 0..120 {
        simulation.step();
    }
    let moving = horizontal_speed(
        simulation.player(PlayerId(1)).unwrap().velocity.x,
        simulation.player(PlayerId(1)).unwrap().velocity.z,
    );
    assert!(moving > 1.0, "player should be moving: {moving}");

    // Release input: ground friction brings to a complete stop (no min speed).
    simulation
        .set_input(command(1, 2, InputState::NEUTRAL, false))
        .unwrap();
    let mut stopped = false;
    for _ in 0..600 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert!(player.grounded);
        if horizontal_speed(player.velocity.x, player.velocity.z) <= EPSILON {
            stopped = true;
            break;
        }
    }
    assert!(
        stopped,
        "player should come to a complete stop with no min speed"
    );
    let player = simulation.player(PlayerId(1)).unwrap();
    assert_close(horizontal_speed(player.velocity.x, player.velocity.z), 0.0);
}

#[test]
fn ground_walk_reaches_max_speed_quickly() {
    let mut config = walk_config();
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.arena.half_extent = 1000.0;
    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();

    let max_speed = simulation.config().movement.max_walk_speed;
    let mut ticks_to_max = None;
    for tick in 1..=60 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        let speed = horizontal_speed(player.velocity.x, player.velocity.z);
        if (speed - max_speed).abs() <= EPSILON {
            ticks_to_max = Some(tick);
            break;
        }
    }

    let ticks = ticks_to_max.expect("player should reach max walking speed");
    assert!(
        ticks <= 24,
        "walking should reach 7.2 m/s within 0.2 s, took {ticks} ticks"
    );
}

#[test]
fn ground_walk_stops_quickly_after_input_release() {
    let mut config = walk_config();
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.arena.half_extent = 1000.0;
    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();
    for _ in 0..30 {
        simulation.step();
    }
    simulation
        .set_input(command(1, 2, InputState::NEUTRAL, false))
        .unwrap();

    let mut ticks_to_stop = None;
    for tick in 1..=60 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        if horizontal_speed(player.velocity.x, player.velocity.z) <= EPSILON {
            ticks_to_stop = Some(tick);
            break;
        }
    }

    let ticks = ticks_to_stop.expect("player should stop after releasing input");
    assert!(
        ticks <= 24,
        "walking should stop within 0.2 s, took {ticks} ticks"
    );
}

#[test]
fn speed_clamps_to_max_walk_speed() {
    let mut simulation = Simulation::new(walk_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();

    let max_speed = simulation.config().movement.max_walk_speed;
    let mut reached_max = false;
    for _ in 0..1200 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        let speed = horizontal_speed(player.velocity.x, player.velocity.z);
        assert!(
            speed <= max_speed + EPSILON,
            "speed {speed} exceeds max_walk_speed {max_speed}"
        );
        if (speed - max_speed).abs() <= EPSILON {
            reached_max = true;
        }
    }
    assert!(reached_max, "player should reach max_walk_speed");
}

#[test]
fn ground_friction_is_configurable() {
    // High friction stops quickly; low friction lets the player drift longer.
    // Large arena to avoid wall contact.
    let mut fast_config = walk_config();
    fast_config.movement.spawn_horizontal_speed = 0.0;
    fast_config.movement.spawn_vertical_speed = 0.0;
    fast_config.movement.ground_friction = 100.0;
    fast_config.arena.half_extent = 1000.0;
    let mut fast_stop = Simulation::new(fast_config);
    fast_stop.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut fast_stop, PlayerId(1));
    fast_stop
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();
    for _ in 0..60 {
        fast_stop.step();
    }
    fast_stop
        .set_input(command(1, 2, InputState::NEUTRAL, false))
        .unwrap();
    for _ in 0..30 {
        fast_stop.step();
    }
    let fast_stop_speed = horizontal_speed(fast_stop.player(PlayerId(1)).unwrap().velocity.x, 0.0);

    let mut slow_config = walk_config();
    slow_config.movement.spawn_horizontal_speed = 0.0;
    slow_config.movement.spawn_vertical_speed = 0.0;
    slow_config.movement.ground_friction = 0.1;
    slow_config.arena.half_extent = 1000.0;
    let mut slow_stop = Simulation::new(slow_config);
    slow_stop.add_player(PlayerId(2)).unwrap();
    wait_until_grounded(&mut slow_stop, PlayerId(2));
    slow_stop
        .set_input(command(2, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();
    for _ in 0..60 {
        slow_stop.step();
    }
    slow_stop
        .set_input(command(2, 2, InputState::NEUTRAL, false))
        .unwrap();
    for _ in 0..30 {
        slow_stop.step();
    }
    let slow_stop_speed = horizontal_speed(slow_stop.player(PlayerId(2)).unwrap().velocity.x, 0.0);

    assert!(
        fast_stop_speed < slow_stop_speed,
        "higher friction should stop faster: {fast_stop_speed} vs {slow_stop_speed}"
    );
}

#[test]
fn movement_speed_is_configurable() {
    // Large arena so the player never reaches a wall during the test.
    let mut slow_config = walk_config();
    slow_config.movement.spawn_horizontal_speed = 0.0;
    slow_config.movement.spawn_vertical_speed = 0.0;
    slow_config.movement.max_walk_speed = 2.0;
    slow_config.arena.half_extent = 1000.0;
    let mut slow = Simulation::new(slow_config);
    slow.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut slow, PlayerId(1));
    slow.set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();
    for _ in 0..1200 {
        slow.step();
    }
    let player = slow.player(PlayerId(1)).unwrap();
    let slow_speed = horizontal_speed(player.velocity.x, player.velocity.z);
    assert_close(slow_speed, 2.0);

    let mut fast_config = walk_config();
    fast_config.movement.spawn_horizontal_speed = 0.0;
    fast_config.movement.spawn_vertical_speed = 0.0;
    fast_config.movement.max_walk_speed = 12.0;
    fast_config.arena.half_extent = 1000.0;
    let mut fast = Simulation::new(fast_config);
    fast.add_player(PlayerId(2)).unwrap();
    wait_until_grounded(&mut fast, PlayerId(2));
    fast.set_input(command(2, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();
    for _ in 0..1200 {
        fast.step();
    }
    let player = fast.player(PlayerId(2)).unwrap();
    let fast_speed = horizontal_speed(player.velocity.x, player.velocity.z);
    assert_close(fast_speed, 12.0);
}

#[test]
fn air_control_is_configurable_and_reduces_acceleration() {
    let mut config = walk_config();
    config.movement.gravity = 0.0; // never grounded: pure air control
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.movement.max_walk_speed = 100.0;
    config.movement.air_control = 0.0; // no air control at all
    config.arena.half_extent = 1000.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();
    simulation.step();
    let player = simulation.player(PlayerId(1)).unwrap();
    // With air_control = 0, no horizontal acceleration in the air.
    assert_close(player.velocity.x, 0.0);
}

#[test]
fn multiple_players_walk_simultaneously() {
    let mut simulation = Simulation::new(walk_config());
    for id in 1..=4 {
        simulation.add_player(PlayerId(id)).unwrap();
    }
    wait_until_grounded(&mut simulation, PlayerId(1));
    wait_until_grounded(&mut simulation, PlayerId(2));
    wait_until_grounded(&mut simulation, PlayerId(3));
    wait_until_grounded(&mut simulation, PlayerId(4));

    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();
    simulation
        .set_input(command(
            2,
            1,
            InputState::try_new(-1.0, 0.0).unwrap(),
            false,
        ))
        .unwrap();
    simulation
        .set_input(command(3, 1, InputState::try_new(0.0, 1.0).unwrap(), false))
        .unwrap();
    simulation
        .set_input(command(
            4,
            1,
            InputState::try_new(0.0, -1.0).unwrap(),
            false,
        ))
        .unwrap();

    for _ in 0..120 {
        simulation.step();
    }

    let p1 = simulation.player(PlayerId(1)).unwrap();
    let p2 = simulation.player(PlayerId(2)).unwrap();
    let p3 = simulation.player(PlayerId(3)).unwrap();
    let p4 = simulation.player(PlayerId(4)).unwrap();
    assert!(p1.velocity.x > 0.0, "P1 walks +X");
    assert!(p2.velocity.x < 0.0, "P2 walks -X");
    assert!(p3.velocity.z > 0.0, "P3 walks +Z");
    assert!(p4.velocity.z < 0.0, "P4 walks -Z");
    for id in 1..=4 {
        assert!(simulation.player(PlayerId(id)).unwrap().grounded);
    }
}
