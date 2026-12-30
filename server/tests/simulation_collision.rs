//! Public-API tests for wall, floor, ceiling and corner contacts.

use slugger_server::game_contract::{
    InputCommand, InputState, LifecycleState, Obstacle, PlayerId, SimulationConfig, Vec3,
};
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
    config.movement.max_walk_speed = 8.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config
}

fn command(sequence: u64, state: InputState) -> InputCommand {
    InputCommand {
        player_id: PlayerId(1),
        sequence,
        state,
        jump: false,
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
    config.movement.max_walk_speed = 100.0;
    config.movement.air_control = 1.0; // full steering for this restitution test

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
fn floor_contact_stops_downward_motion_without_bounce_and_marks_grounded() {
    let mut config = SimulationConfig::default();
    config.movement.gravity = 18.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.movement.steering_acceleration = 0.0;
    config.movement.max_walk_speed = 100.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    let radius = simulation.config().arena.player_radius;
    // Spawn player above the floor so they fall and land.
    let start_height = radius + 5.0;
    let player = simulation.player_mut(PlayerId(1)).unwrap();
    player.position.y = start_height;

    let mut landed = false;
    for _ in 0..600 {
        let before = simulation.player(PlayerId(1)).unwrap().clone();
        simulation.step();
        let after = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));

        // Detect first floor contact: was above floor, now at floor.
        if before.position.y > radius + EPSILON && (after.position.y - radius).abs() <= EPSILON {
            // Downward motion stopped cleanly, no bounce, grounded set.
            assert!(
                (after.velocity.y).abs() <= EPSILON,
                "floor contact must kill downward velocity, got {}",
                after.velocity.y
            );
            assert!(after.grounded, "floor contact must mark grounded");
            landed = true;
            break;
        }
    }
    assert!(landed, "player must fall to the floor");
}

#[test]
fn floor_does_not_bounce_player_back_up() {
    let mut config = SimulationConfig::default();
    config.movement.gravity = 18.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = -20.0; // start moving downward
    config.movement.steering_acceleration = 0.0;
    config.movement.max_walk_speed = 100.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    let radius = simulation.config().arena.player_radius;
    let mut floor_hit = false;
    let mut bounced_up = false;
    for _ in 0..600 {
        simulation.step();
        let player = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));

        if (player.position.y - radius).abs() <= EPSILON {
            floor_hit = true;
            // After floor contact, velocity should not be positive (no bounce up).
            if player.velocity.y > 0.0 {
                bounced_up = true;
            }
            break;
        }
    }
    assert!(floor_hit, "player must hit the floor");
    assert!(
        !bounced_up,
        "player must not bounce back up after floor contact"
    );
}

#[test]
fn ceiling_contact_stops_upward_motion_without_bounce() {
    // Small arena so the ceiling is reachable; radius 0.5, height 6 -> ceiling 5.5.
    let mut config = SimulationConfig::default();
    config.arena.half_extent = 100.0;
    config.arena.height = 6.0;
    config.arena.player_radius = 0.5;
    config.movement.gravity = 18.0;
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 20.0; // start moving upward
    config.movement.steering_acceleration = 0.0;
    config.movement.max_walk_speed = 100.0;

    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();

    let ceiling = simulation.config().arena.height - simulation.config().arena.player_radius;
    let mut hit_ceiling = false;
    for _ in 0..600 {
        let before = simulation.player(PlayerId(1)).unwrap().clone();
        simulation.step();
        let after = simulation.player(PlayerId(1)).unwrap();
        assert_inside_arena(&simulation, PlayerId(1));

        if before.position.y < ceiling - EPSILON && (after.position.y - ceiling).abs() <= EPSILON {
            // Upward motion stopped at ceiling, no bounce.
            assert!(
                (after.velocity.y).abs() <= EPSILON,
                "ceiling contact must kill upward velocity, got {}",
                after.velocity.y
            );
            hit_ceiling = true;
            break;
        }
    }
    assert!(hit_ceiling, "player must rise to the ceiling");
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

#[test]
fn overlapping_players_are_separated_horizontally() {
    let mut simulation = Simulation::new(contact_config());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation.add_player(PlayerId(2)).unwrap();
    simulation.player_mut(PlayerId(1)).unwrap().position = Vec3::new(0.0, 0.5, 0.0);
    simulation.player_mut(PlayerId(2)).unwrap().position = Vec3::new(0.25, 0.5, 0.0);

    simulation.step();

    let first = simulation.player(PlayerId(1)).unwrap().position;
    let second = simulation.player(PlayerId(2)).unwrap().position;
    let distance = ((second.x - first.x).powi(2) + (second.z - first.z).powi(2)).sqrt();
    assert!(
        distance >= 1.0 - EPSILON,
        "players still overlap: {distance}"
    );
    assert_inside_arena(&simulation, PlayerId(1));
    assert_inside_arena(&simulation, PlayerId(2));
}

#[test]
fn coincident_players_separate_deterministically() {
    let mut first_run = Simulation::new(contact_config());
    first_run.add_player(PlayerId(1)).unwrap();
    first_run.add_player(PlayerId(2)).unwrap();
    first_run.player_mut(PlayerId(1)).unwrap().position = Vec3::new(0.0, 0.5, 0.0);
    first_run.player_mut(PlayerId(2)).unwrap().position = Vec3::new(0.0, 0.5, 0.0);
    first_run.step();

    let mut second_run = Simulation::new(contact_config());
    second_run.add_player(PlayerId(1)).unwrap();
    second_run.add_player(PlayerId(2)).unwrap();
    second_run.player_mut(PlayerId(1)).unwrap().position = Vec3::new(0.0, 0.5, 0.0);
    second_run.player_mut(PlayerId(2)).unwrap().position = Vec3::new(0.0, 0.5, 0.0);
    second_run.step();

    for id in [PlayerId(1), PlayerId(2)] {
        let a = first_run.player(id).unwrap().position;
        let b = second_run.player(id).unwrap().position;
        assert_close(a.x, b.x);
        assert_close(a.z, b.z);
    }
    let first = first_run.player(PlayerId(1)).unwrap().position;
    let second = first_run.player(PlayerId(2)).unwrap().position;
    let distance = ((second.x - first.x).powi(2) + (second.z - first.z).powi(2)).sqrt();
    assert!(distance >= 1.0 - EPSILON);
}

#[test]
fn sleeping_players_do_not_collide() {
    let mut simulation = Simulation::new(contact_config());
    simulation.add_player(PlayerId(1)).unwrap();
    simulation.add_player(PlayerId(2)).unwrap();
    simulation.player_mut(PlayerId(1)).unwrap().position = Vec3::new(0.0, 0.5, 0.0);
    simulation.player_mut(PlayerId(2)).unwrap().position = Vec3::new(0.0, 0.5, 0.0);
    simulation.player_mut(PlayerId(2)).unwrap().lifecycle = LifecycleState::Sleeping;

    simulation.step();

    let first = simulation.player(PlayerId(1)).unwrap().position;
    let second = simulation.player(PlayerId(2)).unwrap().position;
    let distance = ((second.x - first.x).powi(2) + (second.z - first.z).powi(2)).sqrt();
    assert!(distance < EPSILON);
}

#[test]
fn player_cannot_walk_through_cover() {
    let mut config = contact_config();
    config.obstacles = vec![Obstacle {
        min: Vec3::new(-1.0, 0.0, -1.0),
        max: Vec3::new(1.0, 2.7, 1.0),
    }];
    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    simulation.player_mut(PlayerId(1)).unwrap().position = Vec3::new(-2.0, 0.5, 0.0);
    simulation
        .set_input(command(1, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();

    for _ in 0..120 {
        simulation.step();
    }

    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(
        player.position.x <= -1.5 + EPSILON,
        "player clipped through cover: x={}",
        player.position.x
    );
    assert_inside_arena(&simulation, PlayerId(1));
}

#[test]
fn player_can_jump_onto_cover_at_tuned_height() {
    let mut config = SimulationConfig::default();
    config.movement.spawn_horizontal_speed = 0.0;
    config.movement.spawn_vertical_speed = 0.0;
    config.obstacles = vec![Obstacle {
        min: Vec3::new(2.0, 0.0, -1.0),
        max: Vec3::new(5.0, 2.7, 1.0),
    }];
    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    simulation.player_mut(PlayerId(1)).unwrap().position = Vec3::new(1.0, 0.75, 0.0);
    simulation.player_mut(PlayerId(1)).unwrap().grounded = true;

    // Jump straight up until the sphere centre clears the box top plus radius.
    simulation
        .set_input(InputCommand {
            player_id: PlayerId(1),
            sequence: 1,
            state: InputState::NEUTRAL,
            jump: true,
        })
        .unwrap();
    simulation.step();
    simulation
        .set_input(InputCommand {
            player_id: PlayerId(1),
            sequence: 2,
            state: InputState::NEUTRAL,
            jump: false,
        })
        .unwrap();
    for _ in 0..60 {
        simulation.step();
        if simulation.player(PlayerId(1)).unwrap().position.y > 3.45 {
            break;
        }
    }
    assert!(simulation.player(PlayerId(1)).unwrap().position.y > 3.45);

    // Move over the box, then stop input and land on its top.
    simulation
        .set_input(command(3, InputState::try_new(1.0, 0.0).unwrap()))
        .unwrap();
    for _ in 0..120 {
        simulation.step();
        if simulation.player(PlayerId(1)).unwrap().position.x > 2.5 {
            break;
        }
    }
    simulation
        .set_input(command(4, InputState::NEUTRAL))
        .unwrap();
    for _ in 0..120 {
        simulation.step();
        if simulation.player(PlayerId(1)).unwrap().grounded {
            break;
        }
    }

    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(player.grounded, "player should land on the box: {player:?}");
    assert_close(player.position.y, 3.45);
    assert!(player.position.x >= 2.0 && player.position.x <= 5.0);
    assert!(player.position.z >= -1.0 && player.position.z <= 1.0);
}

#[test]
fn player_can_land_on_cover_without_falling_through() {
    let mut config = contact_config();
    config.movement.gravity = 18.0;
    config.obstacles = vec![Obstacle {
        min: Vec3::new(-1.0, 0.0, -1.0),
        max: Vec3::new(1.0, 2.7, 1.0),
    }];
    let mut simulation = Simulation::new(config);
    simulation.add_player(PlayerId(1)).unwrap();
    simulation.player_mut(PlayerId(1)).unwrap().position = Vec3::new(0.0, 4.0, 0.0);
    simulation.player_mut(PlayerId(1)).unwrap().velocity = Vec3::new(0.0, -1.0, 0.0);

    for _ in 0..120 {
        simulation.step();
    }

    let player = simulation.player(PlayerId(1)).unwrap();
    assert!(player.grounded);
    assert!((player.position.y - 3.2).abs() < EPSILON);
    assert!(player.position.x.abs() <= 1.0);
    assert!(player.position.z.abs() <= 1.0);
}
