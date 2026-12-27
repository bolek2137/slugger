//! Integration tests for health, healing and the damage application interface.
//!
//! Game rules (ADR-0008 / Part 2 correction): spawn health is exactly 100 HP,
//! every health pickup heals exactly 1 HP with no maximum cap, and respawn
//! resets health to exactly 100 HP.

use slugger_server::game_contract::{
    LifecycleState, PlayerId, PlayerState, SimulationConfig, DEFAULT_HEALTH,
};
use slugger_server::sim::health::{
    apply_damage_to_state, apply_healing_to_state, is_dead, HEALTH_PICKUP_AMOUNT,
};
use slugger_server::sim::Simulation;

#[test]
fn spawn_health_is_exactly_default() {
    let mut sim = Simulation::new(SimulationConfig::default());
    sim.add_player(PlayerId(1)).unwrap();
    let player = sim.player(PlayerId(1)).unwrap();
    assert_eq!(player.health, DEFAULT_HEALTH);
    assert_eq!(player.lifecycle, LifecycleState::Active);
}

#[test]
fn apply_damage_reduces_health_via_simulation() {
    let mut sim = Simulation::new(SimulationConfig::default());
    sim.add_player(PlayerId(1)).unwrap();
    sim.apply_damage(PlayerId(1), 30, 1).unwrap();
    assert_eq!(sim.player(PlayerId(1)).unwrap().health, 70);
}

#[test]
fn damage_kills_player_marks_dead() {
    let mut sim = Simulation::new(SimulationConfig::default());
    sim.add_player(PlayerId(1)).unwrap();
    let event = sim.apply_damage(PlayerId(1), 100, 5).unwrap();
    assert!(event.is_some());
    let event = event.unwrap();
    assert_eq!(event.player_id, PlayerId(1));
    assert_eq!(event.server_tick, 5);
    let player = sim.player(PlayerId(1)).unwrap();
    assert_eq!(player.health, 0);
    assert_eq!(player.lifecycle, LifecycleState::Dead);
}

#[test]
fn damage_against_dead_player_has_no_effect() {
    let mut sim = Simulation::new(SimulationConfig::default());
    sim.add_player(PlayerId(1)).unwrap();
    sim.apply_damage(PlayerId(1), 100, 5).unwrap();
    let event = sim.apply_damage(PlayerId(1), 100, 6).unwrap();
    assert!(event.is_none());
    assert_eq!(sim.player(PlayerId(1)).unwrap().health, 0);
}

#[test]
fn health_never_below_zero() {
    let mut sim = Simulation::new(SimulationConfig::default());
    sim.add_player(PlayerId(1)).unwrap();
    sim.apply_damage(PlayerId(1), 1000, 1).unwrap();
    let player = sim.player(PlayerId(1)).unwrap();
    assert_eq!(player.health, 0);
    assert!(is_dead(player.health));
}

#[test]
fn healing_accumulates_indefinitely_without_cap() {
    let mut state = PlayerState {
        id: PlayerId(1),
        name: "test".to_string(),
        position: Default::default(),
        velocity: Default::default(),
        lifecycle: LifecycleState::Active,
        health: DEFAULT_HEALTH,
        score: 0,
        last_input_sequence: None,
        sleeping_start_tick: None,
        grounded: false,
        jump_ready: true,
    };
    for _ in 0..200 {
        apply_healing_to_state(&mut state, HEALTH_PICKUP_AMOUNT);
    }
    assert_eq!(state.health, DEFAULT_HEALTH + 200);
}

#[test]
fn respawn_resets_health_to_exactly_default() {
    let mut sim = Simulation::new(SimulationConfig::default());
    sim.add_player(PlayerId(1)).unwrap();
    sim.apply_damage(PlayerId(1), 100, 5).unwrap(); // dead
    assert_eq!(
        sim.player(PlayerId(1)).unwrap().lifecycle,
        LifecycleState::Dead
    );

    sim.process_lifecycle(5); // dead -> sleeping
    sim.respawn_player(PlayerId(1), 6).unwrap(); // sleeping -> active
    let player = sim.player(PlayerId(1)).unwrap();
    assert_eq!(player.lifecycle, LifecycleState::Active);
    assert_eq!(player.health, DEFAULT_HEALTH);
}
#[test]
fn damage_application_interface_floors_at_zero() {
    let mut state = PlayerState {
        id: PlayerId(1),
        name: "test".to_string(),
        position: Default::default(),
        velocity: Default::default(),
        lifecycle: LifecycleState::Active,
        health: 5,
        score: 0,
        last_input_sequence: None,
        sleeping_start_tick: None,
        grounded: false,
        jump_ready: true,
    };
    assert_eq!(apply_damage_to_state(&mut state, 5), 0);
    assert_eq!(apply_damage_to_state(&mut state, 100), 0);
    assert_eq!(state.health, 0);
}
