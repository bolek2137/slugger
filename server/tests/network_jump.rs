//! Integration tests for jump command over the network protocol.
//!
//! Covers: jump flag deserialization from client movement input, jump
//! validation through [`Simulation::set_input`], grounded-state rejection,
//! jump_ready rejection, no-repeat while holding, and grounded state in
//! snapshots.

use slugger_server::game_contract::{InputCommand, InputState, PlayerId, SimulationConfig};
use slugger_server::protocol::{decode_client_message, ClientMessage};
use slugger_server::sim::Simulation;

fn input_command(player_id: u64, sequence: u64, state: InputState, jump: bool) -> InputCommand {
    InputCommand {
        player_id: PlayerId(player_id),
        sequence,
        state,
        jump,
    }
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

/// Protocol layer: jump flag is deserialized from client movement input.
#[test]
fn input_message_deserializes_jump_flag_true() {
    let message = decode_client_message(
        r#"{"type":"input","sequence":1,"moveX":0.0,"moveZ":0.0,"jump":true}"#,
    )
    .unwrap();
    match message {
        ClientMessage::Input(input) => {
            assert_eq!(input.sequence, 1);
            assert!(input.jump);
        }
        other => panic!("expected input, got {other:?}"),
    }
}

/// Protocol layer: jump flag false is deserialized correctly.
#[test]
fn input_message_deserializes_jump_flag_false() {
    let message = decode_client_message(
        r#"{"type":"input","sequence":2,"moveX":0.5,"moveZ":0.0,"jump":false}"#,
    )
    .unwrap();
    match message {
        ClientMessage::Input(input) => {
            assert_eq!(input.sequence, 2);
            assert!(!input.jump);
        }
        other => panic!("expected input, got {other:?}"),
    }
}

/// Protocol layer: the jump field is required (missing field is rejected).
#[test]
fn input_message_requires_jump_field() {
    let error = decode_client_message(r#"{"type":"input","sequence":1,"moveX":0.0,"moveZ":0.0}"#)
        .unwrap_err();
    assert_eq!(error.code, slugger_server::protocol::ERROR_INVALID_MESSAGE);
}

/// Simulation layer: jump is accepted when grounded && jump_ready.
#[test]
fn jump_accepted_when_grounded_and_ready() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    assert!(simulation
        .set_input(input_command(1, 1, InputState::NEUTRAL, true))
        .is_ok());
    simulation.step();

    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(!player.grounded, "jumping makes player airborne");
    assert!(!player.jump_ready, "jump_ready cleared after jump");
}

/// Simulation layer: jump is rejected when airborne (not grounded).
#[test]
fn jump_rejected_when_airborne() {
    let mut config = SimulationConfig::default();
    config.movement.gravity = 0.0;
    config.movement.spawn_vertical_speed = 0.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    // Zero gravity: player never touches the floor, never grounded.
    simulation
        .set_input(input_command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();

    assert!(
        !simulation.player(PlayerId(1)).unwrap().grounded,
        "player should be airborne"
    );
    assert_eq!(
        simulation.player(PlayerId(1)).unwrap().velocity.y,
        0.0,
        "no jump velocity applied when airborne"
    );
}

/// Simulation layer: jump is rejected when jump_ready is false (held key).
#[test]
fn jump_rejected_when_jump_ready_false() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    // First jump: consumes jump_ready.
    simulation
        .set_input(input_command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    assert!(!simulation.player(PlayerId(1)).unwrap().jump_ready);

    // Second jump while jump_ready is false: rejected, no repeat.
    simulation
        .set_input(input_command(1, 2, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(!player.jump_ready, "jump_ready stays false");
}

/// Simulation layer: holding jump flag does not cause repeated jumps.
#[test]
fn holding_jump_does_not_repeat() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    let jump_vel = simulation.config().movement.jump_velocity;
    simulation
        .set_input(input_command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();

    // Keep holding jump=true for many ticks while airborne: no repeat jump.
    for i in 0..240 {
        simulation
            .set_input(input_command(1, 2 + i, InputState::NEUTRAL, true))
            .unwrap();
        simulation.step();
    }

    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(
        player.velocity.y < jump_vel,
        "velocity should decay under gravity, not reset to jump_vel"
    );
}

/// Simulation layer: jump_ready is re-armed on jump release (jump=false).
#[test]
fn jump_ready_rearmed_on_release() {
    let mut simulation = Simulation::new(SimulationConfig::default());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    // Jump: clears jump_ready.
    simulation
        .set_input(input_command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    assert!(!simulation.player(PlayerId(1)).unwrap().jump_ready);

    // Release jump: re-arms jump_ready even while airborne.
    simulation
        .set_input(input_command(1, 2, InputState::NEUTRAL, false))
        .unwrap();
    assert!(simulation.player(PlayerId(1)).unwrap().jump_ready);
}

/// Protocol layer: jump flag flows into InputCommand.jump.
#[test]
fn input_command_populated_from_protocol_jump_flag() {
    // Simulate what session.rs does: decode the protocol message, then build
    // an InputCommand with jump taken from the deserialized input.
    let message = decode_client_message(
        r#"{"type":"input","sequence":7,"moveX":0.0,"moveZ":-1.0,"jump":true}"#,
    )
    .unwrap();
    let ClientMessage::Input(input) = message else {
        panic!("expected input message");
    };

    let command = InputCommand {
        player_id: PlayerId(3),
        sequence: input.sequence,
        state: InputState::try_new(input.move_x, input.move_z).unwrap(),
        jump: input.jump,
    };

    assert_eq!(command.player_id, PlayerId(3));
    assert_eq!(command.sequence, 7);
    assert!(
        command.jump,
        "jump flag must flow from protocol to InputCommand"
    );
}

/// Snapshot layer: grounded state is included in PlayerSnapshotMessage.
#[test]
fn grounded_in_player_snapshot_message() {
    use slugger_server::protocol::{LifecycleMessage, PlayerSnapshotMessage, Vec3Message};

    let snapshot = PlayerSnapshotMessage {
        player_id: 1,
        name: "PLAYER1".to_owned(),
        position: Vec3Message {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        velocity: Vec3Message {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        lifecycle: LifecycleMessage::Active,
        health: 100,
        score: 0,
        last_input_sequence: Some(5),
        sleeping_start_tick: None,
        grounded: true,
        aim_yaw: 0.0,
    };

    let json = slugger_server::protocol::ServerMessage::Snapshot(
        slugger_server::protocol::WorldSnapshotMessage {
            server_tick: 10,
            snapshot_sequence: 1,
            players: vec![snapshot],
        },
    )
    .encode()
    .unwrap();

    assert!(
        json.contains(r#""grounded":true"#),
        "grounded must appear in snapshot JSON"
    );
    assert!(json.contains(r#""playerId":1"#));
    assert!(json.contains(r#""name":"PLAYER1""#));
    assert!(json.contains(r#""health":100"#));
    assert!(json.contains(r#""score":0"#));
}
