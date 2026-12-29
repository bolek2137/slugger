//! Integration tests for the nailgun firing cadence and aim validation.
//!
//! These exercise the public simulation API (`Nailgun`, `validate_aim`,
//! `fire_interval_ticks` and `Simulation::fire_nailgun`) to prove the
//! server-enforced 4 shots/second (250 ms) cadence.

use slugger_server::game_contract::SimulationError;
use slugger_server::game_contract::{LifecycleState, PlayerId, SimulationConfig, Vec3};
use slugger_server::sim::{fire_interval_ticks, validate_aim, Nailgun, NailgunError, Simulation};

fn cadence_at_120hz() -> Nailgun {
    // 250 ms at 120 Hz = exactly 30 ticks.
    Nailgun::new(fire_interval_ticks(1.0 / 120.0))
}

#[test]
fn fire_interval_is_thirty_ticks_at_120hz() {
    assert_eq!(fire_interval_ticks(1.0 / 120.0), 30);
}

#[test]
fn first_shot_is_always_allowed() {
    let mut gun = cadence_at_120hz();
    assert!(gun.can_fire(0).is_ok());
    gun.record_fire(0);
    assert!(gun.can_fire(0).is_err());
}

#[test]
fn cooldown_blocks_shots_until_the_interval_elapses() {
    let mut gun = cadence_at_120hz();
    gun.record_fire(0);

    // Ticks 1..29 are within the 30-tick interval and must be rejected.
    for tick in 1..29 {
        assert!(
            gun.can_fire(tick).is_err(),
            "tick {tick} should be on cooldown"
        );
    }
    assert_eq!(
        gun.can_fire(29),
        Err(NailgunError::OnCooldown { ready_in_ticks: 1 })
    );
    // Tick 30 is exactly one interval after tick 0 and is allowed.
    assert!(gun.can_fire(30).is_ok());
}

#[test]
fn recording_a_fire_resets_the_cooldown() {
    let mut gun = cadence_at_120hz();
    gun.record_fire(0);
    assert!(gun.can_fire(15).is_err());
    gun.record_fire(15);
    assert!(gun.can_fire(44).is_err());
    assert!(gun.can_fire(45).is_ok());
}

#[test]
fn players_have_independent_cooldowns() {
    let mut a = cadence_at_120hz();
    let b = cadence_at_120hz();
    a.record_fire(0);
    assert!(a.can_fire(10).is_err());
    assert!(b.can_fire(10).is_ok());
}

#[test]
fn validate_aim_rejects_malformed_directions() {
    assert!(validate_aim(Vec3::new(f32::NAN, 0.0, 0.0)).is_err());
    assert!(validate_aim(Vec3::new(0.0, f32::INFINITY, 0.0)).is_err());
    assert!(validate_aim(Vec3::new(-f32::INFINITY, 0.0, 0.0)).is_err());
    assert!(validate_aim(Vec3::ZERO).is_err());
}

#[test]
fn validate_aim_normalizes_the_direction() {
    let aimed = validate_aim(Vec3::new(3.0, 0.0, 4.0)).unwrap();
    let length = (aimed.x * aimed.x + aimed.y * aimed.y + aimed.z * aimed.z).sqrt();
    assert!((length - 1.0).abs() < 1e-5);
    assert!((aimed.x - 0.6).abs() < 1e-5);
    assert!((aimed.z - 0.8).abs() < 1e-5);
}

#[test]
fn fire_nailgun_enforces_per_player_cadence_through_the_simulation() {
    let mut sim = Simulation::new(test_config());
    sim.add_player(PlayerId(1)).unwrap();
    let origin = sim.player(PlayerId(1)).unwrap().position;

    // First shot at tick 1 is allowed.
    assert!(sim
        .fire_nailgun(PlayerId(1), Vec3::new(0.0, 0.0, -1.0), 1, 1)
        .is_ok());
    // Immediate second shot at the same tick is on cooldown.
    assert!(matches!(
        sim.fire_nailgun(PlayerId(1), Vec3::new(0.0, 0.0, -1.0), 2, 1),
        Err(SimulationError::InvalidInput(_))
    ));
    // One full cadence interval (30 ticks) later, at tick 31, it is allowed.
    assert!(sim
        .fire_nailgun(PlayerId(1), Vec3::new(0.0, 0.0, -1.0), 3, 31)
        .is_ok());
    assert_eq!(origin, sim.player(PlayerId(1)).unwrap().position);
}

/// An open, gravity-free arena so players stay at their deterministic spawn
/// points for the duration of these tests.
fn test_config() -> SimulationConfig {
    let mut config = SimulationConfig::default();
    config.arena.half_extent = 100.0;
    config.arena.height = 100.0;
    config.movement.gravity = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.movement.max_walk_speed = 100.0;
    config
}

#[test]
fn dead_or_sleeping_player_cannot_fire_nailgun() {
    let mut sim = Simulation::new(test_config());
    sim.add_player(PlayerId(1)).unwrap();
    let aim = Vec3::new(0.0, 0.0, -1.0);

    sim.player_mut(PlayerId(1)).unwrap().lifecycle = LifecycleState::Dead;
    assert_eq!(
        sim.fire_nailgun(PlayerId(1), aim, 1, 0),
        Err(SimulationError::PlayerNotActive(PlayerId(1)))
    );

    sim.player_mut(PlayerId(1)).unwrap().lifecycle = LifecycleState::Sleeping;
    assert_eq!(
        sim.fire_nailgun(PlayerId(1), aim, 2, 1),
        Err(SimulationError::PlayerNotActive(PlayerId(1)))
    );
}
