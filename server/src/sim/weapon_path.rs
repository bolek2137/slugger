//! Shared weapon trajectory construction.
//!
//! Every weapon must originate at the shooter's eye and travel along the
//! normalized aim direction. Keeping this construction in one place prevents
//! a weapon-specific muzzle offset from diverging from the authoritative path.
//!
//! The central invariant is that a [`FiringSnapshot`] is captured exactly once
//! when the fire event is accepted. Projectile and hitscan weapons may use it
//! differently, but neither may consult the shooter's transform or velocity
//! after capture.

use crate::game_contract::{Obstacle, Vec3};
use crate::sim::constants::PLAYER_EYE_HEIGHT_M;

/// Immutable world-space firing state captured at the firing event.
///
/// `origin` and `direction` are a snapshot, not references to the shooter.
/// Moving, rotating, accelerating or changing the shooter's velocity after
/// capture cannot alter a projectile or hitscan derived from this value.
/// Shooter velocity is intentionally not part of the contract: any future
/// weapon that needs explicit velocity-based mechanics must opt into a
/// separate, documented extension rather than silently inheriting it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FiringSnapshot {
    pub origin: Vec3,
    pub direction: Vec3,
}

impl FiringSnapshot {
    /// Captures the shared eye-origin and normalized world-space aim direction.
    pub fn capture(shooter_position: Vec3, aim: Vec3) -> Option<Self> {
        Some(Self {
            origin: eye_origin(shooter_position),
            direction: normalize_aim(aim)?,
        })
    }

    /// Captures an already world-space ray, normalizing its direction.
    pub fn from_world_ray(origin: Vec3, direction: Vec3) -> Option<Self> {
        Some(Self {
            origin,
            direction: normalize_aim(direction)?,
        })
    }

    /// Returns the world-space point `distance` metres along the captured ray.
    pub fn point_at(self, distance: f32) -> Vec3 {
        Vec3::new(
            self.origin.x + self.direction.x * distance,
            self.origin.y + self.direction.y * distance,
            self.origin.z + self.direction.z * distance,
        )
    }

    /// Returns world-space velocity for a projectile fired along this snapshot.
    ///
    /// The result depends only on the captured direction and the supplied
    /// weapon speed. Shooter velocity and later transforms cannot affect it.
    pub fn velocity(self, speed: f32) -> Vec3 {
        Vec3::new(
            self.direction.x * speed,
            self.direction.y * speed,
            self.direction.z * speed,
        )
    }
}

/// Backwards-compatible name for the shared weapon ray/snapshot.
pub type WeaponRay = FiringSnapshot;

/// Returns the eye-level origin shared by hitscan and projectile weapons.
pub fn eye_origin(player_position: Vec3) -> Vec3 {
    Vec3::new(
        player_position.x,
        player_position.y + PLAYER_EYE_HEIGHT_M,
        player_position.z,
    )
}

/// Normalizes a non-zero finite aim direction.
pub fn normalize_aim(aim: Vec3) -> Option<Vec3> {
    if !aim.x.is_finite() || !aim.y.is_finite() || !aim.z.is_finite() {
        return None;
    }
    let length_squared = aim.x * aim.x + aim.y * aim.y + aim.z * aim.z;
    if length_squared <= 0.0 || !length_squared.is_finite() {
        return None;
    }
    let inv_length = 1.0 / length_squared.sqrt();
    Some(Vec3::new(
        aim.x * inv_length,
        aim.y * inv_length,
        aim.z * inv_length,
    ))
}

/// Builds the shared firing-time snapshot from a player position and aim.
pub fn weapon_ray(player_position: Vec3, aim: Vec3) -> Option<FiringSnapshot> {
    FiringSnapshot::capture(player_position, aim)
}

/// Returns `[t_enter, t_exit]` for the ray's passage through the axis-aligned
/// box `[min, max]`, or `None` if the ray never enters the box.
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

/// Returns the first obstacle intersection along `origin + t * direction`.
///
/// `padding` expands each box for weapons with a physical collision radius.
/// The same function serves hitscan rays and projectile swept segments, so
/// every weapon shares identical obstacle semantics.
pub fn first_obstacle_hit(
    origin: Vec3,
    direction: Vec3,
    obstacles: &[Obstacle],
    padding: f32,
) -> Option<f32> {
    let mut best: Option<f32> = None;
    for obstacle in obstacles {
        let min = Vec3::new(
            obstacle.min.x - padding,
            obstacle.min.y - padding,
            obstacle.min.z - padding,
        );
        let max = Vec3::new(
            obstacle.max.x + padding,
            obstacle.max.y + padding,
            obstacle.max.z + padding,
        );
        if let Some((enter, exit)) = ray_box_interval(origin, direction, min, max) {
            if exit >= 0.0 {
                let t = enter.max(0.0);
                if best.is_none_or(|best_t| t < best_t) {
                    best = Some(t);
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eye_origin_uses_player_position_plus_eye_height() {
        let origin = eye_origin(Vec3::new(1.0, 0.75, -2.0));
        assert_eq!(origin, Vec3::new(1.0, 0.75 + PLAYER_EYE_HEIGHT_M, -2.0));
    }

    #[test]
    fn normalize_aim_rejects_invalid_vectors() {
        assert!(normalize_aim(Vec3::ZERO).is_none());
        assert!(normalize_aim(Vec3::new(f32::NAN, 0.0, 0.0)).is_none());
        assert!(normalize_aim(Vec3::new(0.0, f32::INFINITY, 0.0)).is_none());
    }

    #[test]
    fn weapon_ray_shares_eye_origin_for_any_aim() {
        let position = Vec3::new(3.0, 0.75, 4.0);
        let a = weapon_ray(position, Vec3::new(1.0, 0.0, 0.0)).unwrap();
        let b = weapon_ray(position, Vec3::new(0.0, 1.0, 0.0)).unwrap();
        assert_eq!(a.origin, eye_origin(position));
        assert_eq!(a.origin, b.origin);
        assert_eq!(a.direction, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(b.direction, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn firing_snapshot_is_independent_of_later_shooter_motion() {
        let mut shooter_position = Vec3::new(1.0, 0.75, 2.0);
        let mut aim = Vec3::new(0.0, 0.0, -2.0);
        let snapshot = FiringSnapshot::capture(shooter_position, aim).unwrap();
        let expected_origin = snapshot.origin;
        let expected_direction = snapshot.direction;

        shooter_position = Vec3::new(20.0, 6.0, -10.0);
        aim = Vec3::new(1.0, 0.0, 0.0);

        assert_eq!(snapshot.origin, expected_origin);
        assert_eq!(snapshot.direction, expected_direction);
        assert_eq!(snapshot.velocity(30.0), Vec3::new(0.0, 0.0, -30.0));
        assert_eq!(snapshot.point_at(2.0), Vec3::new(1.0, 2.35, 0.0));
        assert_ne!(shooter_position, expected_origin);
        assert_ne!(normalize_aim(aim).unwrap(), expected_direction);
    }
}
