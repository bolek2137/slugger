//! Public-API tests for wall, floor, ceiling and corner contacts.

use slugger_server::game_contract::{InputCommand, InputState, PlayerId, SimulationConfig};
use slugger_server::sim::Simulation;

const EPSILON: f32 = 1.0e-4;

fn assert_close(actual: f32, expected: f32) {
    let tolerance = EPSILON * expected.abs().max(1.0);
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual} (tolerance {tolerance})"
    );
}

fn assert_inside_arena(simulation: &Simulation, id: PlayerId) {
    let player = simulation.player(id).expect("player must exist");
    let arena = &simulation.config().arena;
    let horizontal_bound = arena.half_extent - arena.player_radius;
    let ceiling = arena.height - arena.player_radius;

    assert!(
        player.position.x >= -horizontal_bound - EPSILON
            && player.position.x <= horizontal_bound + EPSILON,
        "x penetrated wall: {player:?}"
    );
    assert!(
        player.position.z >= -horizontal_bound - EPSILON
            && player.position.z <= horizontal_bound + EPSILON,
        "z penetrated wall: {player:?}"
    );
    assert!(
        player.position.y >= arena.player_radius - EPSILON
            && player.position.y <= ceiling + EPSILON,
        "y penetrated arena: {player:?}"
    );
}

/// Small arena, zero gravity and zero initial speed for controlled contacts.
fn contact_config() -> SimulationConfig {
    let mut config = SimulationConfig::default();
    config.arena.half_extent = 6.0;
    config.arena.height = 6.0;
    config.arena.player_radius = 0.5;
    config.movement.gravity = 0.0;
    config.movement.steering_acceleration = 4.0;
    config.movement.min_horizontal_speed = 0.0;
    config.movement.max_horizontal_speed = 8.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config
}

fn command(sequence: u64, state: InputState) -> InputCommand {
    InputCommand {
        player_id: PlayerId(1),
        sequence,
        state,
    }
}

#[derive(Clone, Copy)]
enum Wall {
    NegativeX,
    PositiveX,
    NegativeZ,
    PositiveZ,
}

fn assert_wall_bounce(wall: Wall) {
    let mut simulation = Simulation::new(contact_config());
    simulation.add_player(PlayerId(1)).unwrap();
    let input = match wall {
        Wall::NegativeX => InputState::try_new(-1.0, 0.0).unwrap(),
        Wall::PositiveX => InputState::try_new(1.0, 0.0).unwrap(),
        Wall::NegativeZ => InputState::try_new(0.0, -1.0).unwrap(),
        Wall::PositiveZ => InputState::try_new(0.0, 1.0).unwrap(),
    };
    simulation.set_input(command(1, input)).unwrap();

    let bound = simulation.config().arena.half_extent - simulation.config().arena.player_radius;
    let mut hit = false;
    for _ in 0..600 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));

        let at_wall = match wall {
            Wall::NegativeX => {
                (player.position.x + bound).abs() <= EPSILON && player.velocity.x > 0.0
            }
            Wall::PositiveX => {
                (player.position.x - bound).abs() <= EPSILON && player.velocity.x < 0.0
            }
            Wall::NegativeZ => {
                (player.position.z + bound).abs() <= EPSILON && player.velocity.z > 0.0
            }
            Wall::PositiveZ => {
                (player.position.z - bound).abs() <= EPSILON && player.velocity.z < 0.0
            }
        };
        if at_wall {
            hit = true;
            break;
        }
    }
    assert!(hit, "player never reached {wall:?}");
}

impl core::fmt::Debug for Wall {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NegativeX => formatter.write_str("-X wall"),
            Self::PositiveX => formatter.write_str("+X wall"),
            Self::NegativeZ => formatter.write_str("-Z wall"),
            Self::PositiveZ => formatter.write_str("+Z wall"),
        }
    }
}

#[test]
fn negative_x_wall_corrects_position_and_reflects_velocity() {
    assert_wall_bounce(Wall::NegativeX);
}

#[test]
fn positive_x_wall_corrects_position_and_reflects_velocity() {
    assert_wall_bounce(Wall::PositiveX);
}

#[test]
fn negative_z_wall_corrects_position_and_reflects_velocity() {
    assert_wall_bounce(Wall::NegativeZ);
}

#[test]
fn positive_z_wall_corrects_position_and_reflects_velocity() {
    assert_wall_bounce(Wall::PositiveZ);
}

#[test]
fn wall_restitution_is_configurable() {
    let mut config = contact_config();
    config.movement.wall_restitution = 0.5;
    config.movement.max_horizontal_speed = 100.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    simulation
        .set_input(command(1, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();

    let bound = simulation.config().arena.half_extent - simulation.config().arena.player_radius;
    let mut observed = None;
    for _ in 0..600 {
        let before = simulation.player(PlayerId(1)).unwrap().clone();
        simulation.step();
        let after = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));

        if before.position.x < bound - EPSILON
            && (after.position.x - bound).abs() <= EPSILON
            && after.velocity.x < 0.0
        {
            let impact_velocity = before.velocity.x
                + simulation.config().movement.steering_acceleration
                    * simulation.config().timestep_seconds;
            observed = Some((after.velocity.x, -impact_velocity * 0.5));
            break;
        }
    }

    let (actual, expected) = observed.expect("player must hit +X wall");
    assert_close(actual, expected);
}

#[test]
fn floor_bounce_uses_configured_restitution_and_positional_correction() {
    let mut config = SimulationConfig::default();
    config.movement.gravity = 18.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.min_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.movement.steering_acceleration = 0.0;
    config.movement.floor_restitution = 0.5;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    let radius = simulation.config().arena.player_radius;
    let mut observed = None;
    for _ in 0..600 {
        let before = simulation.player(PlayerId(1)).unwrap().clone();
        simulation.step();
        let after = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));

        if before.position.y > radius + EPSILON
            && (after.position.y - radius).abs() <= EPSILON
            && after.velocity.y > 0.0
        {
            let impact_velocity = before.velocity.y
                - simulation.config().movement.gravity * simulation.config().timestep_seconds;
            observed = Some((after.position.y, after.velocity.y, -impact_velocity * 0.5));
            break;
        }
    }

    let (position_y, actual_velocity, expected_velocity) =
        observed.expect("player must fall to the floor");
    assert_close(position_y, radius);
    assert_close(actual_velocity, expected_velocity);
}

#[test]
fn ceiling_bounce_uses_configured_restitution_and_positional_correction() {
    let mut config = SimulationConfig::default();
    config.movement.gravity = 18.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.min_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 20.0;
    config.movement.steering_acceleration = 0.0;
    config.movement.floor_restitution = 0.25;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    let ceiling = simulation.config().arena.height - simulation.config().arena.player_radius;
    let mut observed = None;
    for _ in 0..600 {
        let before = simulation.player(PlayerId(1)).unwrap().clone();
        simulation.step();
        let after = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));

        if before.position.y < ceiling - EPSILON
            && (after.position.y - ceiling).abs() <= EPSILON
            && after.velocity.y < 0.0
        {
            let impact_velocity = before.velocity.y
                - simulation.config().movement.gravity * simulation.config().timestep_seconds;
            observed = Some((after.position.y, after.velocity.y, -impact_velocity * 0.25));
            break;
        }
    }

    let (position_y, actual_velocity, expected_velocity) =
        observed.expect("player must rise to the ceiling");
    assert_close(position_y, ceiling);
    assert_close(actual_velocity, expected_velocity);
}

#[test]
fn default_vertical_bounce_reaches_floor_and_ceiling() {
    let mut config = SimulationConfig::default();
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.min_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 14.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    let radius = simulation.config().arena.player_radius;
    let ceiling = simulation.config().arena.height - radius;
    let mut floor_contacts = 0;
    let mut ceiling_contacts = 0;
    for _ in 0..2_000 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));
        if (player.position.y - radius).abs() <= EPSILON && player.velocity.y > 0.0 {
            floor_contacts += 1;
        }
        if (player.position.y - ceiling).abs() <= EPSILON && player.velocity.y < 0.0 {
            ceiling_contacts += 1;
        }
    }

    assert!(floor_contacts > 0, "no floor bounce observed");
    assert!(ceiling_contacts > 0, "no ceiling bounce observed");
}

#[test]
fn corner_contact_resolves_both_walls_without_penetration() {
    let mut simulation = Simulation::new(contact_config());
    simulation.add_player(PlayerId(1)).unwrap();
    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    simulation
        .set_input(command(1, InputState::try_new(diagonal, diagonal).unwrap()))
        .unwrap();

    let bound = simulation.config().arena.half_extent - simulation.config().arena.player_radius;
    let mut hit_corner = false;
    for _ in 0..600 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));

        if (player.position.x - bound).abs() <= EPSILON
            && (player.position.z - bound).abs() <= EPSILON
            && player.velocity.x < 0.0
            && player.velocity.z < 0.0
        {
            hit_corner = true;
            break;
        }
    }
    assert!(hit_corner, "player did not hit the +X/+Z corner");

    simulation.step();
    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(player.position.x < bound);
    assert!(player.position.z < bound);
    assert_inside_arena(&simulation, PlayerId(1));
}
