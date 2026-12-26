//! Deterministic player spawn sequence.
//!
//! Spawn points use a sunflower/phyllotaxis sequence: the golden angle spaces
//! headings while a square-root radius spreads points over the arena floor.
//! The sequence depends only on the monotonically increasing spawn ordinal, so
//! joining order is reproducible and removing/re-adding a player never reuses
//! an earlier ordinal.

use crate::game_contract::{SimulationConfig, Vec3};

/// Golden angle in radians: pi * (3 - sqrt(5)).
const GOLDEN_ANGLE_RADIANS: f32 = 2.399_963_2;

/// Clearance multiplier: adjacent low-ordinal spawns are 2.5 radii apart.
const RADIAL_STEP_IN_RADII: f32 = 2.5;

pub(crate) struct Spawn {
    pub(crate) position: Vec3,
    pub(crate) velocity: Vec3,
    pub(crate) heading: Vec3,
}

pub(crate) fn spawn_for(ordinal: u64, config: &SimulationConfig) -> Spawn {
    let arena = &config.arena;
    let movement = &config.movement;
    let radius = arena.player_radius.max(0.0);

    let angle = ordinal as f32 * GOLDEN_ANGLE_RADIANS;
    let (sin_angle, cos_angle) = angle.sin_cos();
    let heading = Vec3::new(cos_angle, 0.0, sin_angle);

    // Keep the whole sphere inside the walls with one radius of clearance.
    let max_spawn_radius = (arena.half_extent - 2.0 * radius).max(0.0);
    let radial_step = if radius > 0.0 {
        RADIAL_STEP_IN_RADII * radius
    } else {
        1.0
    };
    let spawn_radius = (radial_step * (ordinal as f32).sqrt()).min(max_spawn_radius);

    let floor_y = radius;
    let ceiling_y = (arena.height - radius).max(floor_y);
    let spawn_y = if ceiling_y > floor_y {
        (floor_y + ceiling_y) * 0.5
    } else {
        floor_y
    };

    let min_speed = movement.min_horizontal_speed.max(0.0);
    let max_speed = movement.max_horizontal_speed.max(min_speed);
    let horizontal_speed = movement
        .spawn_horizontal_speed
        .max(min_speed)
        .min(max_speed);

    Spawn {
        position: Vec3::new(heading.x * spawn_radius, spawn_y, heading.z * spawn_radius),
        velocity: Vec3::new(
            heading.x * horizontal_speed,
            movement.spawn_vertical_speed,
            heading.z * horizontal_speed,
        ),
        heading,
    }
}
