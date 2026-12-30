//! Shared weapon trajectory construction.
//!
//! Every weapon must originate at the shooter's eye and travel along the
//! normalized aim direction. Keeping this construction in one place prevents
//! a weapon-specific muzzle offset from diverging from the authoritative path.

use crate::game_contract::{Obstacle, Vec3};
use crate::sim::constants::PLAYER_EYE_HEIGHT_M;

/// A weapon's authoritative ray/trajectory in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponRay {
    pub origin: Vec3,
    pub direction: Vec3,
}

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

/// Builds the shared eye-origin, normalized-aim weapon ray.
pub fn weapon_ray(player_position: Vec3, aim: Vec3) -> Option<WeaponRay> {
    Some(WeaponRay {
        origin: eye_origin(player_position),
        direction: normalize_aim(aim)?,
    })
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
}
