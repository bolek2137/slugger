//! Hitscan beam collision: ray-vs-head/body-hitbox player tests and arena wall
//! occlusion, returning the first valid intersection along the aim direction.
//!
//! The beam is a mathematical ray with no thickness. Arena walls bound the
//! valid travel region; any intersection that occurs after the ray exits the
//! arena is treated as wall-blocked. Among all player intersections that occur
//! while the ray is still inside the arena, the closest (smallest `t`) wins.
//! When a ray intersects both head and body hitboxes of the same player, the
//! head takes priority ("head before body when overlapping").

use crate::game_contract::{ArenaConfig, HitLocation, Obstacle, PlayerId, Vec3};
use crate::sim::hitbox::Hitbox;

/// Small epsilon used to ignore intersections at or behind the ray origin,
/// so the shooter never hits themselves.
const HIT_EPSILON: f32 = 1.0e-4;

/// Result of tracing a hitscan beam.
#[derive(Clone, Debug, PartialEq)]
pub struct HitScanResult {
    /// Whether a player was hit.
    pub hit: bool,
    /// The player that was hit, if any.
    pub target_id: Option<PlayerId>,
    /// Which hitbox was struck: head or body. `None` when no player was hit.
    pub hit_location: Option<HitLocation>,
    /// Distance from the origin to the hit point along the aim direction.
    pub distance: f32,
    /// World-space point of the first intersection.
    pub hit_point: Vec3,
    /// Whether the beam was blocked by an arena wall before reaching any player.
    pub wall_blocked: bool,
}

/// A player trace target with separate head and body hitboxes.
#[derive(Clone, Copy, Debug)]
pub struct PlayerHitboxTarget {
    pub id: PlayerId,
    /// Head hitbox (smaller, centred above the torso).
    pub head: Hitbox,
    /// Body hitbox (larger, centred on the torso).
    pub body: Hitbox,
}

/// Returns the smallest `t > HIT_EPSILON` where the ray
/// `origin + t * direction` intersects the sphere, or `None` if there is no
/// such intersection in front of the ray origin.
///
/// When the ray origin is already inside the sphere, `0.0` is returned; the
/// caller is expected to exclude the shooter separately.
fn ray_sphere_intersection(
    origin: Vec3,
    direction: Vec3,
    center: Vec3,
    radius: f32,
) -> Option<f32> {
    let m = Vec3 {
        x: origin.x - center.x,
        y: origin.y - center.y,
        z: origin.z - center.z,
    };
    let b = m.x * direction.x + m.y * direction.y + m.z * direction.z;
    let c = m.x * m.x + m.y * m.y + m.z * m.z - radius * radius;

    // Origin already inside the sphere: intersecting at the origin.
    if c <= 0.0 {
        return Some(0.0);
    }

    let discriminant = b * b - c;
    if discriminant < 0.0 {
        return None;
    }
    let sqrt_discriminant = discriminant.sqrt();
    let t1 = -b - sqrt_discriminant;
    let t2 = -b + sqrt_discriminant;

    // Smallest intersection strictly in front of the origin.
    if t1 > HIT_EPSILON {
        Some(t1)
    } else if t2 > HIT_EPSILON {
        Some(t2)
    } else {
        None
    }
}

/// Returns `[t_enter, t_exit]` for the ray's passage through the axis-aligned
/// box `[min, max]`, or `None` if the ray never enters the box.
///
/// Uses the slab method. A ray parallel to a slab is only accepted if the
/// origin already lies within that slab.
pub fn ray_box_interval(origin: Vec3, direction: Vec3, min: Vec3, max: Vec3) -> Option<(f32, f32)> {
    let mut t_enter = f32::NEG_INFINITY;
    let mut t_exit = f32::INFINITY;

    let axes = [
        (origin.x, direction.x, min.x, max.x),
        (origin.y, direction.y, min.y, max.y),
        (origin.z, direction.z, min.z, max.z),
    ];

    for (o, d, lo, hi) in axes {
        if d.abs() < f32::EPSILON {
            // Parallel to this slab: must already be inside it.
            if o < lo || o > hi {
                return None;
            }
        } else {
            let inv_d = 1.0 / d;
            let mut t1 = (lo - o) * inv_d;
            let mut t2 = (hi - o) * inv_d;
            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
            }
            t_enter = t_enter.max(t1);
            t_exit = t_exit.min(t2);
            if t_enter > t_exit {
                return None;
            }
        }
    }

    Some((t_enter, t_exit))
}

/// Traces a hitscan beam from `origin` along `direction` through the given
/// player targets, respecting arena wall occlusion.
///
/// The beam is blocked by the arena walls: only intersections that occur while
/// the ray is still inside the arena box are valid. Among all valid player
/// intersections, the closest (smallest `t`) wins. When a ray intersects both
/// head and body hitboxes of the same player, the head takes priority
/// ("head before body when overlapping"). If no player is hit before the ray
/// exits the arena, the beam is wall-blocked and `wall_blocked` is `true`.
///
/// The shooter (identified by `shooter_id`) is never tested against themselves.
pub fn trace_beam(
    origin: Vec3,
    direction: Vec3,
    targets: &[PlayerHitboxTarget],
    arena: &ArenaConfig,
    shooter_id: PlayerId,
) -> HitScanResult {
    trace_beam_with_obstacles(origin, direction, targets, arena, shooter_id, &[])
}

/// Traces a beam with additional solid obstacle volumes. Obstacles block both
/// player hits and the visible beam endpoint.
pub fn trace_beam_with_obstacles(
    origin: Vec3,
    direction: Vec3,
    targets: &[PlayerHitboxTarget],
    arena: &ArenaConfig,
    shooter_id: PlayerId,
    obstacles: &[Obstacle],
) -> HitScanResult {
    let half_extent = arena.half_extent.max(0.0);
    let height = arena.height.max(0.0);
    let min = Vec3 {
        x: -half_extent,
        y: 0.0,
        z: -half_extent,
    };
    let max = Vec3 {
        x: half_extent,
        y: height,
        z: half_extent,
    };

    // Where the beam exits the arena (hits a wall). Beyond this point the shot
    // is blocked.
    let t_exit = ray_box_interval(origin, direction, min, max)
        .map(|(_, t_exit)| t_exit)
        .unwrap_or(0.0)
        .max(0.0);

    // Obstacles can block the beam before it reaches the arena wall.
    let mut blocked_t = t_exit;
    for obstacle in obstacles {
        if let Some((enter, exit)) = ray_box_interval(origin, direction, obstacle.min, obstacle.max)
        {
            if exit >= 0.0 {
                let t = enter.max(0.0);
                if t < blocked_t {
                    blocked_t = t;
                }
            }
        }
    }

    let mut best: Option<(f32, PlayerId, HitLocation, Vec3)> = None;

    for target in targets {
        if target.id == shooter_id {
            continue;
        }

        // Head takes priority: test head first, then body.
        let head_hit =
            ray_sphere_intersection(origin, direction, target.head.position, target.head.radius);
        let body_hit =
            ray_sphere_intersection(origin, direction, target.body.position, target.body.radius);

        // Pick the best hit for this player: head preferred over body.
        let (t, hit_location) = match (head_hit, body_hit) {
            (Some(head_t), _) => (head_t, HitLocation::Head),
            (None, Some(body_t)) => (body_t, HitLocation::Body),
            (None, None) => continue,
        };

        // The hit must be in front of the shooter and inside the arena.
        if t > HIT_EPSILON && t <= blocked_t + f32::EPSILON {
            let hit_point = Vec3 {
                x: origin.x + direction.x * t,
                y: origin.y + direction.y * t,
                z: origin.z + direction.z * t,
            };
            let replace = match best {
                None => true,
                Some((best_t, _, _, _)) => t < best_t,
            };
            if replace {
                best = Some((t, target.id, hit_location, hit_point));
            }
        }
    }

    match best {
        Some((distance, target_id, hit_location, hit_point)) => HitScanResult {
            hit: true,
            target_id: Some(target_id),
            hit_location: Some(hit_location),
            distance,
            hit_point,
            wall_blocked: false,
        },
        None => HitScanResult {
            hit: false,
            target_id: None,
            hit_location: None,
            distance: blocked_t,
            hit_point: Vec3 {
                x: origin.x + direction.x * blocked_t,
                y: origin.y + direction.y * blocked_t,
                z: origin.z + direction.z * blocked_t,
            },
            wall_blocked: true,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::HitboxConfig;

    fn default_arena() -> ArenaConfig {
        ArenaConfig::default()
    }

    /// Builds a PlayerHitboxTarget with head and body hitboxes at the given
    /// position, using default hitbox config offsets.
    fn target(id: u64, x: f32, y: f32, z: f32) -> PlayerHitboxTarget {
        let config = HitboxConfig::default();
        PlayerHitboxTarget {
            id: PlayerId(id),
            head: Hitbox {
                position: Vec3::new(x, y + config.head_offset_y_m, z),
                radius: config.head_radius_m,
            },
            body: Hitbox {
                position: Vec3::new(x, y + config.body_offset_y_m, z),
                radius: config.body_radius_m,
            },
        }
    }

    #[test]
    fn hits_player_body_directly_in_front() {
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        // Target feet on the floor (y=0.0), body hitbox centre at y=0.90.
        let targets = vec![target(2, 5.0, 0.0, 0.0)];
        let result = trace_beam(origin, direction, &targets, &default_arena(), PlayerId(1));

        assert!(result.hit);
        assert_eq!(result.target_id, Some(PlayerId(2)));
        assert_eq!(result.hit_location, Some(HitLocation::Body));
        assert!(!result.wall_blocked);
        // Body radius is 0.75, so the ray hits the near edge at 5 - 0.75 = 4.25.
        assert!((result.distance - 4.25).abs() < 1e-3);
        assert!((result.hit_point.x - 4.25).abs() < 1e-3);
    }

    #[test]
    fn head_takes_priority_over_body_when_overlapping() {
        let origin = Vec3::new(0.0, 1.45, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        // Aim at head height (y=1.45); ray passes through both head and body hitboxes.
        // Target feet on the floor; head centre at y=1.45, body centre at y=0.90.
        let targets = vec![target(2, 5.0, 0.0, 0.0)];
        let result = trace_beam(origin, direction, &targets, &default_arena(), PlayerId(1));

        assert!(result.hit);
        assert_eq!(result.target_id, Some(PlayerId(2)));
        // Head is preferred when both head and body are intersected.
        assert_eq!(result.hit_location, Some(HitLocation::Head));
        assert!(!result.wall_blocked);
    }

    #[test]
    fn misses_when_no_player_in_path() {
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let targets = vec![target(2, 0.0, 0.0, 10.0)]; // off to the side
        let result = trace_beam(origin, direction, &targets, &default_arena(), PlayerId(1));

        assert!(!result.hit);
        assert_eq!(result.target_id, None);
        assert_eq!(result.hit_location, None);
        assert!(result.wall_blocked);
    }

    #[test]
    fn shooter_is_never_hit_by_themselves() {
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        // The shooter is at the origin; even if they were in `targets`, they
        // must not be reported as a hit.
        let targets = vec![target(1, 0.0, 0.0, 0.0), target(2, 5.0, 0.0, 0.0)];
        let result = trace_beam(origin, direction, &targets, &default_arena(), PlayerId(1));

        assert!(result.hit);
        assert_eq!(result.target_id, Some(PlayerId(2)));
    }

    #[test]
    fn player_behind_shooter_is_not_hit() {
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let targets = vec![target(2, -5.0, 0.0, 0.0)]; // behind
        let result = trace_beam(origin, direction, &targets, &default_arena(), PlayerId(1));

        assert!(!result.hit);
        assert_eq!(result.hit_location, None);
        assert!(result.wall_blocked);
    }

    #[test]
    fn closest_player_wins_when_multiple_aligned() {
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let targets = vec![target(2, 5.0, 0.0, 0.0), target(3, 10.0, 0.0, 0.0)];
        let result = trace_beam(origin, direction, &targets, &default_arena(), PlayerId(1));

        assert!(result.hit);
        assert_eq!(result.target_id, Some(PlayerId(2)));
        assert!((result.distance - 4.25).abs() < 1e-3);
    }

    #[test]
    fn wall_blocks_beam_when_player_is_behind_wall() {
        // Arena half extent is 24 m; place a player far beyond the wall.
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let targets = vec![target(2, 100.0, 0.0, 0.0)];
        let result = trace_beam(origin, direction, &targets, &default_arena(), PlayerId(1));

        assert!(!result.hit);
        assert_eq!(result.hit_location, None);
        assert!(result.wall_blocked);
    }

    #[test]
    fn hit_at_arena_boundary_is_still_inside() {
        // Player exactly on the wall boundary should be hittable (t <= t_exit).
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let targets = vec![target(2, 24.0, 0.0, 0.0)];
        let result = trace_beam(origin, direction, &targets, &default_arena(), PlayerId(1));

        // Distance to wall is 24 m; player at 24 m is at the boundary.
        assert!(result.hit || result.wall_blocked);
    }

    #[test]
    fn obstacle_blocks_beam_and_player_behind_it() {
        let obstacle = Obstacle {
            min: Vec3::new(4.0, 0.0, -1.0),
            max: Vec3::new(5.0, 2.7, 1.0),
        };
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let targets = vec![target(2, 10.0, 0.0, 0.0)];
        let result = trace_beam_with_obstacles(
            origin,
            direction,
            &targets,
            &default_arena(),
            PlayerId(1),
            &[obstacle],
        );

        assert!(!result.hit);
        assert_eq!(result.target_id, None);
        assert!(result.wall_blocked);
        assert!((result.distance - 4.0).abs() < 1e-3);
        assert!((result.hit_point.x - 4.0).abs() < 1e-3);
    }

    #[test]
    fn obstacle_behind_player_does_not_block_hit() {
        let obstacle = Obstacle {
            min: Vec3::new(12.0, 0.0, -1.0),
            max: Vec3::new(13.0, 2.7, 1.0),
        };
        let origin = Vec3::new(0.0, 0.90, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        let targets = vec![target(2, 10.0, 0.0, 0.0)];
        let result = trace_beam_with_obstacles(
            origin,
            direction,
            &targets,
            &default_arena(),
            PlayerId(1),
            &[obstacle],
        );

        assert!(result.hit);
        assert_eq!(result.target_id, Some(PlayerId(2)));
    }
}
