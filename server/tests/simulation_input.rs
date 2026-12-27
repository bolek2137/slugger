//! Public-API tests for input sequencing, held input and disconnect cleanup.

use slugger_server::game_contract::{
    InputCommand, InputState, PlayerId, SimulationConfig, SimulationError,
};
use slugger_server::sim::Simulation;

fn command(player_id: u64, sequence: u64, state: InputState) -> InputCommand {
    InputCommand {
        player_id: PlayerId(player_id),
        sequence,
        state,
        jump: false,
    }
}

fn quiet_config() -> SimulationConfig {
    let mut config = SimulationConfig::default();
    config.movement.gravity = 0.0;
    config.movement.steering_acceleration = 5.0;
    config.movement.air_control = 1.0; // full steering for input-sequencing tests
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.movement.max_walk_speed = 7.0;
    config
}

#[test]
fn first_sequence_must_be_at_least_one() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    let before = simulation.snapshot();

    let result = simulation.set_input(command(1, 0, InputState::NEUTRAL));
    assert_eq!(
        result,
        Err(SimulationError::StaleInput {
            last: None,
            received: 0
        })
    );
    assert_eq!(simulation.snapshot(), before);
    assert_eq!(
        simulation.player(PlayerId(1)).unwrap().last_input_sequence,
        None
    );
}

#[test]
fn stale_and_duplicate_sequences_are_rejected_without_state_change() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation
        .set_input(command(1, 5, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();
    let accepted = simulation.snapshot();

    let rejected = [
        (5, InputState::try_new(0.0, 1.0).unwrap()),
        (4, InputState::try_new(-1.0, 0.0).unwrap()),
        (1, InputState::NEUTRAL),
        (0, InputState::NEUTRAL),
    ];
    for (sequence, state) in rejected {
        let result = simulation.set_input(command(1, sequence, state));
        assert_eq!(
            result,
            Err(SimulationError::StaleInput {
                last: Some(5),
                received: sequence,
            })
        );
        assert_eq!(simulation.snapshot(), accepted);
    }
}

#[test]
fn rejected_input_does_not_replace_held_input_or_sequence() {
    let mut rejected = Simulation::new(quiet_config());
    let mut control = Simulation::new(quiet_config());
    rejected.add_player(PlayerId(1)).unwrap();
    control.add_player(PlayerId(1)).unwrap();

    let held = InputState::try_new(0.0, 1.0).unwrap();
    rejected.set_input(command(1, 1, held)).unwrap();
    control.set_input(command(1, 1, held)).unwrap();

    let result = rejected.set_input(command(1, 1, InputState::try_new(-1.0, 0.0).unwrap()));
    assert_eq!(
        result,
        Err(SimulationError::StaleInput {
            last: Some(1),
            received: 1,
        })
    );
    assert_eq!(
        rejected.player(PlayerId(1)).unwrap().last_input_sequence,
        Some(1)
    );

    for _ in 0..120 {
        rejected.step();
        control.step();
    }
    assert_eq!(rejected.snapshot(), control.snapshot());
}

#[test]
fn held_input_persists_until_replaced() {
    let mut simulation = Simulation::new(quiet_config());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();
    simulation.step();
    let first_velocity = simulation.player(PlayerId(1)).unwrap().velocity;

    simulation.step();
    let second_velocity = simulation.player(PlayerId(1)).unwrap().velocity;
    let acceleration_step =
        simulation.config().movement.steering_acceleration * simulation.config().timestep_seconds;
    assert_eq!(second_velocity.x, first_velocity.x + acceleration_step);

    simulation
        .set_input(command(1, 2, InputState::try_new(0.0, 1.0).unwrap()))
        .unwrap();
    simulation.step();
    let replaced_velocity = simulation.player(PlayerId(1)).unwrap().velocity;
    assert_eq!(replaced_velocity.x, second_velocity.x);
    assert!(replaced_velocity.z > 0.0);
    assert_eq!(
        simulation.player(PlayerId(1)).unwrap().last_input_sequence,
        Some(2)
    );
}

#[test]
fn input_for_unknown_or_disconnected_player_is_rejected() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    assert_eq!(
        simulation.set_input(command(42, 1, InputState::NEUTRAL)),
        Err(SimulationError::PlayerNotFound(PlayerId(42)))
    );

    simulation.add_player(PlayerId(42)).unwrap();
    simulation.remove_player(PlayerId(42)).unwrap();
    assert_eq!(
        simulation.set_input(command(42, 1, InputState::NEUTRAL)),
        Err(SimulationError::PlayerNotFound(PlayerId(42)))
    );
}

#[test]
fn removed_players_no_longer_update() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation.add_player(PlayerId(2)).unwrap();
    simulation.remove_player(PlayerId(2)).unwrap();

    let first_before = simulation.player(PlayerId(1)).unwrap().clone();
    for _ in 0..120 {
        simulation.step();
    }

    let snapshot = simulation.snapshot();
    assert_eq!(snapshot.players.len(), 1);
    assert_eq!(snapshot.players[0].id, PlayerId(1));
    assert_ne!(snapshot.players[0].position, first_before.position);
    assert!(simulation.player(PlayerId(2)).is_none());
}
