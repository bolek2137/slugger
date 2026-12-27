//! Public-API tests for movement, steering, momentum and spawn behavior.

use slugger_server::game_contract::{
    InputCommand, InputState, InputValidationError, LifecycleState, PlayerId, PlayerState,
    SimulationConfig, SimulationError, Vec3,
};
use slugger_server::sim::{Simulation, SimulationApi};

const EPSILON: f32 = 1.0e-4;

fn horizontal_speed(player: &PlayerState) -> f32 {
    (player.velocity.x * player.velocity.x + player.velocity.z * player.velocity.z).sqrt()
}

fn assert_close(actual: f32, expected: f32) {
    let tolerance = EPSILON * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual} (tolerance {tolerance})"
    );
}

fn assert_vec_close(actual: Vec3, expected: Vec3) {
    assert_close(actual.x, expected.x);
    assert_close(actual.y, expected.y);
    assert_close(actual.z, expected.z);
}

fn assert_inside_arena(simulation: &Simulation, id: PlayerId) {
    let player = simulation.player(id).expect("player must exist");
    let arena = &simulation.config().arena;
    let horizontal_bound = arena.half_extent - arena.player_radius;
    let ceiling = arena.height - arena.player_radius;

    assert!(
        player.position.x >= -horizontal_bound - EPSILON
            && player.position.x <= horizontal_bound + EPSILON,
        "x escaped arena: {player:?}"
    );
    assert!(
        player.position.z >= -horizontal_bound - EPSILON
            && player.position.z <= horizontal_bound + EPSILON,
        "z escaped arena: {player:?}"
    );
    assert!(
        player.position.y >= arena.player_radius - EPSILON
            && player.position.y <= ceiling + EPSILON,
        "y escaped arena: {player:?}"
    );
}

/// Large, zero-gravity arena used to isolate steering and momentum.
fn open_arena_config() -> SimulationConfig {
    let mut config = SimulationConfig::default();
    config.arena.half_extent = 1_000.0;
    config.arena.height = 1_000.0;
    config.movement.gravity = 0.0;
    config.movement.steering_acceleration = 6.0;
    config.movement.air_control = 1.0; // full steering; isolates steering from air control
    config.movement.max_walk_speed = 100.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config
}

fn command(player_id: u64, sequence: u64, state: InputState) -> InputCommand {
    InputCommand {
        player_id: PlayerId(player_id),
        sequence,
        state,
        jump: false,
    }
}

#[test]
fn initial_state_and_valid_spawn_are_deterministic() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    assert_eq!(simulation.tick(), 0);
    assert_eq!(simulation.snapshot().tick, 0);
    assert!(simulation.snapshot().players.is_empty());

    simulation.add_player(PlayerId(7)).unwrap();
    let player = simulation.player(PlayerId(7)).unwrap();
    let config = simulation.config();

    assert_eq!(player.id, PlayerId(7));
    assert_eq!(player.lifecycle, LifecycleState::Active);
    assert_eq!(player.last_input_sequence, None);
    assert!(!player.grounded, "spawns mid-air, not yet grounded");
    assert!(player.jump_ready, "jump ready at spawn");
    assert_inside_arena(&simulation, PlayerId(7));
    assert_close(
        horizontal_speed(player),
        config.movement.spawn_horizontal_speed,
    );
    assert!(horizontal_speed(player) > 0.0);
    assert_close(player.velocity.y, config.movement.spawn_vertical_speed);

    assert_eq!(
        simulation.add_player(PlayerId(7)),
        Err(SimulationError::PlayerAlreadyExists(PlayerId(7)))
    );

    simulation.remove_player(PlayerId(7)).unwrap();
    assert!(simulation.player(PlayerId(7)).is_none());
    assert_eq!(
        simulation.remove_player(PlayerId(7)),
        Err(SimulationError::PlayerNotFound(PlayerId(7)))
    );
}

#[test]
fn spawn_sequence_places_many_players_at_distinct_valid_points() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    for id in 1..=64 {
        simulation.add_player(PlayerId(id)).unwrap();
    }

    let snapshot = simulation.snapshot();
    assert_eq!(snapshot.players.len(), 64);
    for (index, player) in snapshot.players.iter().enumerate() {
        assert_inside_arena(&simulation, player.id);
        assert_close(
            horizontal_speed(player),
            simulation.config().movement.spawn_horizontal_speed,
        );
        for other in &snapshot.players[index + 1..] {
            let dx = player.position.x - other.position.x;
            let dz = player.position.z - other.position.z;
            let distance = (dx * dx + dz * dz).sqrt();
            assert!(
                distance > simulation.config().arena.player_radius * 2.0,
                "spawned players overlap: {} and {} at distance {distance}",
                player.id.0,
                other.id.0
            );
        }
    }
}

#[test]
fn failed_duplicate_add_does_not_advance_spawn_sequence() {
    let mut first = Simulation::new(SimulationConfig::default());
    first.add_player(PlayerId(1)).unwrap();
    assert!(first.add_player(PlayerId(1)).is_err());
    first.add_player(PlayerId(2)).unwrap();

    let mut second = Simulation::new(SimulationConfig::default());
    second.add_player(PlayerId(1)).unwrap();
    second.add_player(PlayerId(2)).unwrap();

    assert_eq!(first.snapshot(), second.snapshot());
}

#[test]
fn player_comes_to_stop_with_neutral_input_when_grounded() {
    // Default config: gravity pulls player to floor, then ground friction
    // with neutral input brings them to a complete stop (no min speed).
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();

    let mut stopped = false;
    for _ in 0..1200 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));
        if player.grounded {
            let speed = horizontal_speed(player);
            if speed <= EPSILON {
                stopped = true;
                break;
            }
        }
    }
    assert!(
        stopped,
        "player with neutral input should come to a complete stop"
    );
    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(player.grounded);
    assert!((horizontal_speed(player)).abs() <= EPSILON);
}

#[test]
fn walking_accelerates_and_clamps_to_max_walk_speed() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();

    let max_speed = simulation.config().movement.max_walk_speed;
    let mut reached_max = false;
    for _ in 0..1200 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));
        let speed = horizontal_speed(player);
        assert!(
            speed <= max_speed + EPSILON,
            "speed {speed} exceeds max {max_speed}"
        );
        if (speed - max_speed).abs() <= EPSILON {
            reached_max = true;
        }
    }
    assert!(reached_max, "player should accelerate to max_walk_speed");
}

#[test]
fn walking_with_input_then_neutral_stops_via_friction() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    // Accelerate forward first.
    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();
    for _ in 0..120 {
        simulation.step();
    }
    let moving = horizontal_speed(simulation.player(PlayerId(1)).unwrap());
    assert!(moving > 1.0, "player should be moving: {moving}");

    // Release input: ground friction brings to a stop.
    simulation
        .set_input(command(1, 2, InputState::NEUTRAL))
        .unwrap();
    let mut stopped = false;
    for _ in 0..600 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        if player.grounded && horizontal_speed(player) <= EPSILON {
            stopped = true;
            break;
        }
    }
    assert!(
        stopped,
        "player should stop via ground friction after releasing input"
    );
}

#[test]
fn each_steering_axis_is_world_space_and_bounded() {
    let cases = [
        (1.0, 0.0, 1.0, 0.0),
        (-1.0, 0.0, -1.0, 0.0),
        (0.0, 1.0, 0.0, 1.0),
        (0.0, -1.0, 0.0, -1.0),
    ];

    for (move_x, move_z, expected_x, expected_z) in cases {
        let mut simulation = Simulation::new(open_arena_config());
        simulation.add_player(PlayerId(1)).unwrap();
        simulation
            .set_input(command(1, 1, InputState::try_new(move_x, move_z).unwrap()))
            .unwrap();
        simulation.step();

        let player = simulation.player(PlayerId(1)).unwrap();
        let acceleration_step = simulation.config().movement.steering_acceleration
            * simulation.config().timestep_seconds;
        assert_close(player.velocity.x, expected_x * acceleration_step);
        assert_close(player.velocity.z, expected_z * acceleration_step);
        assert_close(player.velocity.y, 0.0);
    }
}

#[test]
fn combined_steering_uses_validated_magnitude_without_diagonal_boost() {
    let mut simulation = Simulation::new(open_arena_config());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation
        .set_input(command(
            1,
            1,
            InputState::try_new(0.6, 0.8).expect("magnitude-one diagonal is valid"),
        ))
        .unwrap();
    simulation.step();

    let config = simulation.config();
    let acceleration_step = config.movement.steering_acceleration * config.timestep_seconds;
    let player = simulation.player(PlayerId(1)).unwrap();
    assert_close(player.velocity.x, 0.6 * acceleration_step);
    assert_close(player.velocity.z, 0.8 * acceleration_step);
    assert_close(horizontal_speed(player), acceleration_step);

    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    let mut simulation = Simulation::new(open_arena_config());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation
        .set_input(command(
            1,
            1,
            InputState::try_new(diagonal, diagonal).unwrap(),
        ))
        .unwrap();
    simulation.step();
    let player = simulation.player(PlayerId(1)).unwrap();
    assert_close(player.velocity.x, player.velocity.z);
    assert_close(horizontal_speed(player), acceleration_step);
}

#[test]
fn invalid_input_axes_and_magnitudes_are_rejected() {
    assert_eq!(
        InputState::try_new(f32::NAN, 0.0),
        Err(InputValidationError::NonFiniteAxis)
    );
    assert_eq!(
        InputState::try_new(0.0, f32::INFINITY),
        Err(InputValidationError::NonFiniteAxis)
    );
    assert_eq!(
        InputState::try_new(1.01, 0.0),
        Err(InputValidationError::AxisOutOfRange)
    );
    assert_eq!(
        InputState::try_new(0.0, -1.01),
        Err(InputValidationError::AxisOutOfRange)
    );
    assert_eq!(
        InputState::try_new(1.0, 1.0),
        Err(InputValidationError::MagnitudeOutOfRange)
    );
    assert_eq!(
        InputState::try_new(0.8, 0.8),
        Err(InputValidationError::MagnitudeOutOfRange)
    );
}

#[test]
fn releasing_input_preserves_horizontal_momentum() {
    let mut simulation = Simulation::new(open_arena_config());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation
        .set_input(command(1, 1, InputState::try_new(0.0, 1.0).unwrap()))
        .unwrap();
    for _ in 0..12 {
        simulation.step();
    }

    simulation
        .set_input(command(1, 2, InputState::NEUTRAL))
        .unwrap();
    let before = simulation.player(PlayerId(1)).unwrap().clone();
    for _ in 0..12 {
        simulation.step();
    }
    let after = simulation.player(PlayerId(1)).unwrap();

    assert_vec_close(after.velocity, before.velocity);
    let timestep = simulation.config().timestep_seconds;
    assert_vec_close(
        after.position,
        Vec3::new(
            before.position.x + before.velocity.x * timestep * 12.0,
            before.position.y,
            before.position.z + before.velocity.z * timestep * 12.0,
        ),
    );
}

#[test]
fn opposing_steering_can_bring_player_to_stop_no_min_speed() {
    let mut config = open_arena_config();
    config.movement.gravity = 0.0; // never grounded, friction off; pure steering
    config.movement.max_walk_speed = 2.0;
    config.movement.steering_acceleration = 120.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    // Accelerate to max speed.
    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();
    for _ in 0..120 {
        simulation.step();
    }
    let fast = horizontal_speed(simulation.player(PlayerId(1)).unwrap());
    assert!((fast - 2.0).abs() < EPSILON, "speed should clamp at {fast}");

    // Apply full opposing steering: with no min speed, player decelerates.
    simulation
        .set_input(command(1, 2, InputState::try_new(-1.0, 0.0).unwrap()))
        .unwrap();
    let mut stopped = false;
    for _ in 0..1200 {
        simulation.step();
        let speed = horizontal_speed(simulation.player(PlayerId(1)).unwrap());
        if speed <= EPSILON {
            stopped = true;
            break;
        }
    }
    assert!(
        stopped,
        "opposing steering should be able to stop the player (no min speed)"
    );
}

#[test]
fn speed_bounds_hold_over_long_multi_player_runs() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    for id in 1..=4 {
        simulation.add_player(PlayerId(id)).unwrap();
    }
    simulation
        .set_input(command(2, 1, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();
    simulation
        .set_input(command(3, 1, InputState::try_new(0.0, -1.0).unwrap()))
        .unwrap();
    simulation
        .set_input(command(4, 1, InputState::try_new(0.6, 0.8).unwrap()))
        .unwrap();

    let max_speed = simulation.config().movement.max_walk_speed;
    let mut observed_min = f32::INFINITY;
    let mut observed_max = 0.0_f32;

    for _ in 0..10_000 {
        simulation.step();
        for id in 1..=4 {
            let player = simulation.player(PlayerId(id)).unwrap();
            let speed = horizontal_speed(player);
            observed_min = observed_min.min(speed);
            observed_max = observed_max.max(speed);
            assert!(
                speed <= max_speed + EPSILON,
                "speed {speed} exceeded max_walk_speed {max_speed} at tick {}",
                simulation.tick()
            );
            assert_inside_arena(&simulation, PlayerId(id));
        }
    }

    assert!(
        observed_min >= 0.0 - EPSILON,
        "no minimum speed; players can stop"
    );
    assert!(observed_max <= max_speed + EPSILON);
    assert!(
        observed_max > observed_min,
        "some players keep moving with input"
    );
}

#[test]
fn fixed_timestep_drives_exact_public_state_progression() {
    let mut config = open_arena_config();
    config.movement.spawn_horizontal_speed = 3.0;
    config.movement.max_walk_speed = 3.0;
    config.movement.steering_acceleration = 0.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    let timestep = simulation.config().timestep_seconds;

    simulation.step();
    assert_eq!(simulation.tick(), 1);
    assert_close(
        simulation.player(PlayerId(1)).unwrap().position.x,
        3.0 * timestep,
    );

    for _ in 1..120 {
        simulation.step();
    }
    assert_eq!(simulation.tick(), 120);
    assert_eq!(simulation.snapshot().tick, 120);
    assert_close(
        simulation.player(PlayerId(1)).unwrap().position.x,
        3.0 * timestep * 120.0,
    );

    let mut custom = open_arena_config();
    custom.timestep_seconds = 0.01;
    custom.movement.spawn_horizontal_speed = 3.0;
    custom.movement.max_walk_speed = 3.0;
    custom.movement.steering_acceleration = 0.0;
    let mut simulation = Simulation::new(custom);
    simulation.add_player(PlayerId(1)).unwrap();
    simulation.step();
    assert_close(simulation.player(PlayerId(1)).unwrap().position.x, 0.03);
}

#[test]
fn simulation_api_trait_is_implemented() {
    let mut simulation = <Simulation as SimulationApi>::new(SimulationConfig::default());
    SimulationApi::add_player(&mut simulation, PlayerId(1)).unwrap();
    SimulationApi::set_input(
        &mut simulation,
        command(1, 1, InputState::try_new(1.0, 0.0).unwrap()),
    )
    .unwrap();
    SimulationApi::step(&mut simulation);
    assert_eq!(SimulationApi::tick(&simulation), 1);
    assert!(SimulationApi::player(&simulation, PlayerId(1)).is_some());
    assert_eq!(SimulationApi::snapshot(&simulation).players.len(), 1);
    SimulationApi::remove_player(&mut simulation, PlayerId(1)).unwrap();
}
