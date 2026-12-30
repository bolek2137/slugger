//! Architecture guard: authoritative movement executes in the Rust server.
//!
//! This test intentionally drives the Rust simulation API directly. The only
//! client-originated data is a validated movement intention; positions and
//! velocities remain server-owned. There is no Node/TypeScript server in this
//! path.

use slugger_server::game_contract::{
    FixedStepAccumulator, InputCommand, InputState, PlayerId, SimulationConfig, SimulationError,
    DEFAULT_MAX_CATCH_UP_STEPS, DEFAULT_TICK_RATE_HZ,
};
use slugger_server::sim::Simulation;

#[test]
fn rust_simulation_owns_authoritative_movement() {
    assert_eq!(DEFAULT_TICK_RATE_HZ, 120);
    let config = SimulationConfig::default();
    assert!((config.timestep_seconds - 1.0 / 120.0).abs() < 1.0e-6);

    let player_id = PlayerId(7);
    let mut simulation = Simulation::new(config.clone());
    simulation.add_player(player_id).unwrap();
    let initial = simulation.player(player_id).unwrap().clone();

    simulation
        .set_input(InputCommand {
            player_id,
            sequence: 1,
            state: InputState::try_new(0.0, -1.0).unwrap(),
            jump: false,
        })
        .unwrap();
    for _ in 0..120 {
        simulation.step();
    }

    let after = simulation.player(player_id).unwrap();
    assert_eq!(simulation.tick(), 120);
    assert_eq!(after.last_input_sequence, Some(1));
    assert_ne!(after.position, initial.position);
    assert_ne!(after.velocity, initial.velocity);
    assert!(after.position.x.is_finite());
    assert!(after.position.y.is_finite());
    assert!(after.position.z.is_finite());
    assert!(after.position.y >= config.arena.player_radius);

    let before_rejected = after.clone();
    assert_eq!(
        simulation
            .set_input(InputCommand {
                player_id,
                sequence: 1,
                state: InputState::NEUTRAL,
                jump: false,
            })
            .unwrap_err(),
        SimulationError::StaleInput {
            last: Some(1),
            received: 1,
        }
    );
    assert_eq!(simulation.player(player_id), Some(&before_rejected));
}

#[test]
fn rust_runtime_bounds_fixed_step_catch_up() {
    let timestep = 1.0 / 120.0;
    let mut accumulator = FixedStepAccumulator::with_defaults(DEFAULT_TICK_RATE_HZ);
    assert_eq!(accumulator.max_catch_up_steps(), DEFAULT_MAX_CATCH_UP_STEPS);

    let advance = accumulator.advance(timestep * 20.0);
    assert_eq!(advance.steps, DEFAULT_MAX_CATCH_UP_STEPS);
    assert!(advance.overrun);
    assert_eq!(advance.dropped_steps, 12);
    assert_eq!(accumulator.dropped_steps(), 12);
}
