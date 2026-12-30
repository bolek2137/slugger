//! Integration tests for jumping through [`Simulation::step`].
//!
//! Covers: jump velocity (sqrt(2*g*h) for a 2.8 m apex), grounded-only
//! jumping, jump readiness (no repeat while holding), jump-while-airborne
//! rejection, jump apex height, gravity pull-down, and multiple simultaneous
//! jumpers.

use slugger_server::game_contract::{InputCommand, InputState, PlayerId, SimulationConfig};
use slugger_server::sim::Simulation;

const EPSILON: f32 = 1.0e-2;

fn command(player_id: u64, sequence: u64, state: InputState, jump: bool) -> InputCommand {
    InputCommand {
        player_id: PlayerId(player_id),
        sequence,
        state,
        jump,
    }
}

fn movement_config() -> SimulationConfig {
    SimulationConfig::default()
}

/// Steps until the player is resting on the arena floor (grounded, jump_ready).
fn wait_until_grounded(simulation: &mut Simulation, id: PlayerId) {
    for _ in 0..2000 {
        simulation.step();
        if simulation.player(id).unwrap().grounded {
            return;
        }
    }
    panic!("player never reached the floor");
}

fn player_y(simulation: &Simulation, id: PlayerId) -> f32 {
    simulation.player(id).unwrap().position.y
}

fn player_velocity_y(simulation: &Simulation, id: PlayerId) -> f32 {
    simulation.player(id).unwrap().velocity.y
}

fn post_jump_velocity(simulation: &Simulation) -> f32 {
    let movement = simulation.config().movement;
    movement.jump_velocity - movement.gravity * simulation.config().timestep_seconds
}

#[test]
fn jump_velocity_equals_sqrt_2gh_for_2_8m_apex() {
    let config = movement_config();
    let movement = config.movement;
    let h_jump = 2.8;
    let expected_v = (2.0 * movement.gravity * h_jump).sqrt();
    assert!((movement.jump_velocity - expected_v).abs() < 1.0e-4);
    // Time to apex: v / g ≈ 0.319 s ≈ 38 ticks at 120 Hz.
    let ticks_to_apex = (movement.jump_velocity / movement.gravity * 120.0) as u32;
    assert_eq!(ticks_to_apex, 38);
}

#[test]
fn jump_only_when_grounded() {
    // Zero gravity: player never touches the floor, never grounded.
    let mut config = movement_config();
    config.movement.gravity = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    // Not grounded: jump input must be rejected.
    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    assert!(
        !simulation.player(PlayerId(1)).unwrap().grounded,
        "player should be airborne"
    );
    assert_close(player_velocity_y(&simulation, PlayerId(1)), 0.0);
}

#[test]
fn jump_sets_vertical_velocity_and_clears_readiness() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();

    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(!player.grounded, "jumping makes player airborne");
    assert!(!player.jump_ready, "jump_ready cleared after jump");
    assert_close(player.velocity.y, post_jump_velocity(&simulation));
}

#[test]
fn holding_jump_does_not_repeat() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    let jump_vel = simulation.config().movement.jump_velocity;
    // Press jump.
    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    let player = simulation.player(PlayerId(1)).unwrap();
    assert_close(player.velocity.y, post_jump_velocity(&simulation));
    assert!(!player.jump_ready);

    // Keep holding jump=true for many ticks while airborne: no repeat jump.
    for i in 0..240 {
        simulation
            .set_input(command(1, 2 + i as u64, InputState::NEUTRAL, true))
            .unwrap();
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert!(!player.jump_ready, "jump_ready stays false while holding");
    }

    // velocity.y should have decayed from jump_vel under gravity, not reset to jump_vel.
    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(
        player.velocity.y < jump_vel,
        "no repeated jump while holding"
    );
}

#[test]
fn jump_while_airborne_is_rejected() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    // Jump once.
    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    assert!(!simulation.player(PlayerId(1)).unwrap().grounded);

    // Try jumping again while airborne: must be rejected.
    simulation
        .set_input(command(1, 2, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(!player.grounded, "still airborne");
    assert!(!player.jump_ready, "still not ready");
}

#[test]
fn jump_ready_rearmed_on_release_then_can_jump_again_after_landing() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    // First jump.
    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    assert!(!simulation.player(PlayerId(1)).unwrap().jump_ready);

    // Release jump: re-arms jump_ready even while airborne.
    simulation
        .set_input(command(1, 2, InputState::NEUTRAL, false))
        .unwrap();
    assert!(simulation.player(PlayerId(1)).unwrap().jump_ready);

    // Wait until the player lands (grounded again).
    for _ in 0..1000 {
        simulation.step();
        if simulation.player(PlayerId(1)).unwrap().grounded {
            break;
        }
    }
    assert!(simulation.player(PlayerId(1)).unwrap().grounded);
    assert!(simulation.player(PlayerId(1)).unwrap().jump_ready);

    // Jump again: allowed because grounded && jump_ready.
    simulation
        .set_input(command(1, 3, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(!player.grounded);
    assert!(!player.jump_ready);
    assert_close(player.velocity.y, post_jump_velocity(&simulation));
}

#[test]
fn jump_apex_is_capped_at_2_8m() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    let radius = simulation.config().arena.player_radius;
    let jump_vel = simulation.config().movement.jump_velocity;
    let gravity = simulation.config().movement.gravity;
    // Expected apex above floor: v^2 / (2g) = 2.8 m. Position.y includes radius.
    let expected_apex_y = radius + (jump_vel * jump_vel) / (2.0 * gravity);

    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();

    let mut max_y = player_y(&simulation, PlayerId(1));
    let mut ticks = 0;
    for _ in 0..600 {
        simulation.step();
        ticks += 1;
        let y = player_y(&simulation, PlayerId(1));
        max_y = max_y.max(y);
        if simulation.player(PlayerId(1)).unwrap().grounded {
            break;
        }
    }

    // Apex around 38 ticks; landing around 77 ticks.
    assert!(
        ticks > 65 && ticks < 90,
        "jump should take about 77 ticks to land, got {ticks}"
    );
    assert!(
        (max_y - expected_apex_y).abs() < 0.2,
        "apex {max_y} should be near expected {expected_apex_y} (2.8 m above floor)"
    );
}

#[test]
fn gravity_pulls_player_back_down_after_jump() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();

    // At the first step after jumping, vertical velocity is positive (upward).
    assert!(player_velocity_y(&simulation, PlayerId(1)) > 0.0);

    // Step until the player lands again; velocity must be downward before landing.
    let mut saw_negative_velocity = false;
    for _ in 0..600 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        if player.velocity.y < 0.0 {
            saw_negative_velocity = true;
        }
        if player.grounded {
            break;
        }
    }
    assert!(saw_negative_velocity, "gravity must pull player back down");
    assert!(simulation.player(PlayerId(1)).unwrap().grounded);
}

#[test]
fn multiple_players_jump_simultaneously() {
    let mut simulation = Simulation::new(movement_config());
    for id in 1..=4 {
        simulation.add_player(PlayerId(id)).unwrap();
    }
    for id in 1..=4 {
        wait_until_grounded(&mut simulation, PlayerId(id));
    }

    for id in 1..=4 {
        simulation
            .set_input(command(id, 1, InputState::NEUTRAL, true))
            .unwrap();
    }
    simulation.step();

    for id in 1..=4 {
        let player = simulation.player(PlayerId(id)).unwrap();
        assert!(!player.grounded, "P{id} should be airborne");
        assert!(!player.jump_ready, "P{id} jump_ready cleared");
        assert_close(player.velocity.y, post_jump_velocity(&simulation));
    }
}

fn assert_close(actual: f32, expected: f32) {
    let tolerance = EPSILON * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual} (tolerance {tolerance})"
    );
}
