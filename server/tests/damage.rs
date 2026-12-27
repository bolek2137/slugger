//! Integration tests for damage subtraction and death detection.

use slugger_server::game_contract::{LifecycleState, PlayerId, PlayerState, SimulationConfig};
use slugger_server::sim::damage::apply_damage;
use slugger_server::sim::Simulation;

fn state_with(health: i32) -> PlayerState {
    PlayerState {
        id: PlayerId(1),
        name: "test".to_string(),
        position: Default::default(),
        velocity: Default::default(),
        lifecycle: LifecycleState::Active,
        health,
        score: 0,
        last_input_sequence: None,
        sleeping_start_tick: None,
        grounded: false,
        jump_ready: true,
    }
}

#[test]
fn railgun_damage_leaves_zero_health_and_reports_killed() {
    let mut state = state_with(100);
    let outcome = apply_damage(&mut state, 100);
    assert!(outcome.killed);
    assert_eq!(outcome.remaining_health, 0);
    assert_eq!(state.health, 0);
}

#[test]
fn damage_below_zero_floors_and_reports_killed() {
    let mut state = state_with(10);
    let outcome = apply_damage(&mut state, 100);
    assert!(outcome.killed);
    assert_eq!(outcome.remaining_health, 0);
    assert_eq!(state.health, 0);
}

#[test]
fn non_fatal_damage_reports_not_killed() {
    let mut state = state_with(100);
    let outcome = apply_damage(&mut state, 99);
    assert!(!outcome.killed);
    assert_eq!(outcome.remaining_health, 1);
    assert_eq!(state.health, 1);
}

#[test]
fn damage_exactly_to_zero_is_a_kill() {
    let mut state = state_with(5);
    let outcome = apply_damage(&mut state, 5);
    assert!(outcome.killed);
    assert_eq!(outcome.remaining_health, 0);
}

#[test]
fn zero_damage_never_kills() {
    let mut state = state_with(1);
    let outcome = apply_damage(&mut state, 0);
    assert!(!outcome.killed);
    assert_eq!(outcome.remaining_health, 1);
}

#[test]
fn negative_damage_is_treated_as_zero() {
    let mut state = state_with(50);
    let outcome = apply_damage(&mut state, -10);
    assert!(!outcome.killed);
    assert_eq!(outcome.remaining_health, 50);
    assert_eq!(state.health, 50);
}

#[test]
fn nailgun_damage_does_not_kill_at_full_health() {
    let mut sim = Simulation::new(SimulationConfig::default());
    sim.add_player(PlayerId(1)).unwrap();
    sim.apply_damage(
        PlayerId(1),
        slugger_server::game_contract::NAILGUN_DAMAGE,
        1,
    )
    .unwrap();
    assert_eq!(
        sim.player(PlayerId(1)).unwrap().health,
        100 - slugger_server::game_contract::NAILGUN_DAMAGE
    );
    assert_eq!(
        sim.player(PlayerId(1)).unwrap().lifecycle,
        LifecycleState::Active
    );
}
