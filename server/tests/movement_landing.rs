//! Integration tests for landing and contact resolution through [`Simulation::step`].
//!
//! Covers: landing stops downward motion without bounce, grounded tracking,
//! ceiling collision stops upward movement, wall collision reflects, and
//! jump readiness after landing.

use slugger_server::game_contract::{InputCommand, InputState, PlayerId, SimulationConfig};
use slugger_server::sim::Simulation;

const EPSILON: f32 = 1.0e-4;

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
fn landing_stops_downward_motion_without_bounce() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    let player = simulation.player(PlayerId(1)).unwrap();
    let radius = simulation.config().arena.player_radius;

    // Player is on the floor: position at radius, no downward velocity.
    assert_close(player.position.y, radius);
    assert_close(player.velocity.y, 0.0);
    assert!(player.grounded, "player must be grounded after landing");
}

#[test]
fn landing_does_not_bounce_player_back_up() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    let radius = simulation.config().arena.player_radius;
    let mut bounced_up = false;
    // Stand still for many ticks: each tick gravity pulls slightly below the
    // floor then collision corrects; velocity must never become positive.
    for _ in 0..1200 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert_close(player.position.y, radius);
        if player.velocity.y > 0.0 {
            bounced_up = true;
        }
    }
    assert!(!bounced_up, "no bounce on landing");
}

#[test]
fn ceiling_collision_stops_upward_movement() {
    // Small arena so the ceiling is reachable with a jump.
    let mut config = movement_config();
    config.arena.height = 12.0;
    config.arena.player_radius = 0.75;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    let ceiling = simulation.config().arena.height - simulation.config().arena.player_radius;

    // Jump upward; in a 12 m arena the jump (36 m/s) easily hits the ceiling.
    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();

    let mut hit_ceiling = false;
    for _ in 0..600 {
        let before = simulation.player(PlayerId(1)).unwrap().clone();
        simulation.step();
        let after = simulation.player(PlayerId(1)).unwrap();
        assert!(
            after.position.y <= ceiling + EPSILON,
            "player must not penetrate ceiling: y={} ceiling={}",
            after.position.y,
            ceiling
        );
        if before.position.y < ceiling - EPSILON && (after.position.y - ceiling).abs() <= EPSILON {
            // Upward velocity killed at ceiling, no bounce downward reversal.
            assert_close(after.velocity.y, 0.0);
            hit_ceiling = true;
            break;
        }
    }
    assert!(hit_ceiling, "player must hit the ceiling in a 12 m arena");
}

#[test]
fn wall_collision_reflects_with_restitution() {
    let mut config = movement_config();
    config.movement.gravity = 0.0; // stay at floor level, no falling
    config.arena.height = 10.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.movement.air_control = 1.0; // full steering while airborne

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    // With gravity=0 the player never lands; stay airborne so steering works.
    let bound = simulation.config().arena.half_extent - simulation.config().arena.player_radius;
    simulation
        .set_input(command(1, 1, InputState::try_new(1.0, 0.0).unwrap(), false))
        .unwrap();

    let mut hit_wall = false;
    for _ in 0..2000 {
        let before = simulation.player(PlayerId(1)).unwrap().clone();
        simulation.step();
        let after = simulation.player(PlayerId(1)).unwrap();
        assert!(after.position.x <= bound + EPSILON, "x must not pass wall");
        if before.position.x < bound - EPSILON
            && (after.position.x - bound).abs() <= EPSILON
            && after.velocity.x < 0.0
        {
            // Reflected with wall_restitution = 0.3.
            let impact = before.velocity.x
                + simulation.config().movement.steering_acceleration
                    * simulation.config().timestep_seconds;
            assert_close(after.velocity.x, -impact * 0.3);
            hit_wall = true;
            break;
        }
    }
    assert!(hit_wall, "player must reach the wall");
}

#[test]
fn jump_ready_after_landing_and_release_allows_another_jump() {
    let mut simulation = Simulation::new(movement_config());
    simulation.add_player(PlayerId(1)).unwrap();
    wait_until_grounded(&mut simulation, PlayerId(1));

    let jump_vel = simulation.config().movement.jump_velocity;

    // First jump.
    simulation
        .set_input(command(1, 1, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    assert!(!simulation.player(PlayerId(1)).unwrap().jump_ready);

    // Release jump.
    simulation
        .set_input(command(1, 2, InputState::NEUTRAL, false))
        .unwrap();
    assert!(simulation.player(PlayerId(1)).unwrap().jump_ready);

    // Land.
    for _ in 0..1000 {
        simulation.step();
        if simulation.player(PlayerId(1)).unwrap().grounded {
            break;
        }
    }
    assert!(simulation.player(PlayerId(1)).unwrap().grounded);

    // Jump again: grounded && jump_ready.
    simulation
        .set_input(command(1, 3, InputState::NEUTRAL, true))
        .unwrap();
    simulation.step();
    let player = simulation.player(PlayerId(1)).unwrap();
    // One gravity step reduces velocity.y by gravity*dt (~0.15), so check
    // it is just below jump_vel.
    assert!(
        player.velocity.y > jump_vel - 1.0,
        "second jump velocity should be near {jump_vel}, got {}",
        player.velocity.y
    );
    assert!(!player.jump_ready);
}

fn assert_close(actual: f32, expected: f32) {
    let tolerance = EPSILON * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual} (tolerance {tolerance})"
    );
}
