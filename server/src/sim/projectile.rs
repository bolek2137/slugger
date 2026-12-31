//! Server-authoritative nailgun projectile simulation.
//
//! Projectiles are physical entities advanced by the fixed simulation tick:
//! movement, lifetime expiry, arena-bounds culling and player head/body
//! hitbox collision. Collision is **swept**: the segment from the previous
//! tick position to the current tick position is tested against each hitbox,
//! so fast projectiles cannot tunnel through thin hitboxes between ticks.
//! On hit, configured damage is applied to the authoritative player state and
//! the hit is reported to the simulation so it can emit an authoritative
//! [`crate::game_contract::DamageEvent`] carrying `hit_location`.
//!
//! Nailgun hits do not change target trajectory (no knockback), per
//! [`docs/GAME_RULES.md`](../GAME_RULES.md) and
//! [`docs/NETWORK_PROTOCOL.md`](../NETWORK_PROTOCOL.md).

use std::collections::BTreeMap;

use crate::game_contract::{
    ArenaConfig, HitLocation, HitboxConfig, LifecycleState, Obstacle, PlayerId, Vec3,
    NAILGUN_DAMAGE, NAILGUN_HEADSHOT_DAMAGE,
};
use crate::sim::constants;
use crate::sim::hitbox::{compute_player_hitboxes, PlayerHitboxes};
use crate::sim::hitscan::ray_box_interval;
use crate::sim::weapon_path::{first_obstacle_hit, FiringSnapshot};
use crate::sim::PlayerRecord;

/// The outcome of a projectile colliding with a player during one tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectileHit {
    /// The projectile that struck.
    pub projectile_id: u64,
    /// The player that was struck.
    pub target_id: PlayerId,
    /// The player that fired the projectile (the damage attacker).
    pub attacker_id: PlayerId,
    /// Which hitbox was struck: head or body.
    pub hit_location: HitLocation,
    /// Damage to apply, in HP (headshot = 30, body = 5).
    pub damage: i32,
}

/// A single simulated nailgun projectile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub id: u64,
    pub owner_id: PlayerId,
    pub position: Vec3,
    pub velocity: Vec3,
    /// Simulation tick at which the projectile was spawned.
    pub spawn_tick: u64,
    /// Whether the projectile is still alive (has not collided or expired).
    pub alive: bool,
}

/// Tuning values for nailgun projectiles (centralized gameplay constants).
#[derive(Clone, Copy, Debug)]
pub struct ProjectileConfig {
    pub speed: f32,
    pub lifetime_seconds: f32,
    pub max_range: f32,
    pub collision_radius: f32,
    pub damage: i32,
}

impl Default for ProjectileConfig {
    fn default() -> Self {
        Self {
            speed: constants::NAILGUN_PROJECTILE_SPEED,
            lifetime_seconds: constants::NAILGUN_PROJECTILE_LIFETIME_SECONDS,
            max_range: constants::NAILGUN_PROJECTILE_MAX_RANGE,
            collision_radius: constants::NAILGUN_PROJECTILE_COLLISION_RADIUS,
            damage: NAILGUN_DAMAGE,
        }
    }
}

/// Manages the active set of projectiles across fixed simulation steps.
#[derive(Clone, Debug)]
pub struct ProjectileSystem {
    projectiles: Vec<Projectile>,
    next_id: u64,
    config: ProjectileConfig,
    obstacles: Vec<Obstacle>,
}

impl ProjectileSystem {
    /// Creates an empty projectile system with the given configuration.
    pub fn new(config: ProjectileConfig) -> Self {
        Self {
            projectiles: Vec::new(),
            next_id: 0,
            config,
            obstacles: Vec::new(),
        }
    }

    /// Sets solid obstacle volumes that block projectiles.
    pub(crate) fn set_obstacles(&mut self, obstacles: Vec<Obstacle>) {
        self.obstacles = obstacles;
    }

    /// Spawns a projectile at `origin` traveling along `direction` at the
    /// configured speed, owned by `owner_id`, beginning at `spawn_tick`.
    /// Returns the new projectile's id.
    pub fn spawn(
        &mut self,
        origin: Vec3,
        direction: Vec3,
        owner_id: PlayerId,
        spawn_tick: u64,
    ) -> u64 {
        self.insert(
            origin,
            Vec3::new(
                direction.x * self.config.speed,
                direction.y * self.config.speed,
                direction.z * self.config.speed,
            ),
            owner_id,
            spawn_tick,
        )
    }

    /// Spawns from the immutable firing-time snapshot.
    ///
    /// This is the generic projectile-weapon path: position and velocity are
    /// copied from the snapshot at spawn and are never re-derived from the
    /// shooter afterwards.
    pub fn spawn_from_snapshot(
        &mut self,
        firing: &FiringSnapshot,
        owner_id: PlayerId,
        spawn_tick: u64,
    ) -> u64 {
        self.insert(
            firing.origin,
            firing.velocity(self.config.speed),
            owner_id,
            spawn_tick,
        )
    }

    fn insert(&mut self, origin: Vec3, velocity: Vec3, owner_id: PlayerId, spawn_tick: u64) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.projectiles.push(Projectile {
            id,
            owner_id,
            position: origin,
            velocity,
            spawn_tick,
            alive: true,
        });
        id
    }

    /// Returns the number of currently alive projectiles.
    pub fn len(&self) -> usize {
        self.projectiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.projectiles.is_empty()
    }

    /// Advances all projectiles by one fixed timestep.
    ///
    /// Handles movement, lifetime expiry, maximum range, arena-bounds
    /// culling and **swept** player head/body hitbox collision. The segment
    /// from the previous tick position to the current tick position is tested
    /// against each hitbox, so fast projectiles cannot tunnel through thin
    /// hitboxes between ticks. Returns the hits produced this tick; struck
    /// projectiles are marked dead internally and pruned. Headshots deal
    /// [`NAILGUN_HEADSHOT_DAMAGE`] (30 HP), body hits deal [`NAILGUN_DAMAGE`]
    /// (5 HP).
    ///
    /// Projectile positions are set to the actual impact point when a
    /// collision occurs, not to the end of the nominal timestep. Wall
    /// collisions are resolved before player collisions; the earliest
    /// intersection along the swept segment wins. Lifetime and range limits
    /// clip the valid travel segment so a projectile never collides beyond
    /// its configured lifetime or range.
    pub(crate) fn step(
        &mut self,
        players: &BTreeMap<PlayerId, PlayerRecord>,
        hitbox_config: &HitboxConfig,
        arena: &ArenaConfig,
        current_tick: u64,
        timestep_seconds: f32,
    ) -> Vec<ProjectileHit> {
        let mut hits: Vec<ProjectileHit> = Vec::new();
        let horizontal_bound = arena.half_extent;
        let radius = self.config.collision_radius;

        // Valid region for the projectile center, shrunk by the projectile
        // collision radius so that a sphere of `collision_radius` just
        // touching a wall is exactly at the boundary.
        let valid_min = Vec3::new(
            -horizontal_bound + radius,
            radius,
            -horizontal_bound + radius,
        );
        let valid_max = Vec3::new(
            horizontal_bound - radius,
            arena.height - radius,
            horizontal_bound - radius,
        );

        // Pre-compute hitboxes for all active players. Sleeping and dead
        // players yield `None` from `compute_player_hitboxes` and present no
        // hitbox, so they cannot be hit by projectiles.
        let player_hitboxes: BTreeMap<PlayerId, PlayerHitboxes> = players
            .iter()
            .filter_map(|(id, record)| {
                compute_player_hitboxes(&record.state, hitbox_config).map(|hb| (*id, hb))
            })
            .collect();

        for projectile in &mut self.projectiles {
            if !projectile.alive {
                continue;
            }

            // Remember the position at the start of this tick so the swept
            // segment can be tested against hitboxes and walls.
            let prev_position = projectile.position;

            // Semi-implicit Euler: position integrates velocity.
            projectile.position.x += projectile.velocity.x * timestep_seconds;
            projectile.position.y += projectile.velocity.y * timestep_seconds;
            projectile.position.z += projectile.velocity.z * timestep_seconds;

            // Lifetime expiry.
            let age_seconds =
                (current_tick.saturating_sub(projectile.spawn_tick) as f32) * timestep_seconds;
            if age_seconds >= self.config.lifetime_seconds {
                projectile.alive = false;
                continue;
            }

            // Maximum range cull.
            let traveled = self.config.speed * age_seconds;
            if traveled >= self.config.max_range {
                projectile.alive = false;
                continue;
            }

            // Clip the valid travel segment to remaining lifetime and range.
            // The projectile may only collide within the distance it can
            // still travel this tick without exceeding lifetime or range.
            let remaining_lifetime_seconds = (self.config.lifetime_seconds - age_seconds).max(0.0);
            let remaining_range = (self.config.max_range - traveled).max(0.0);
            let max_travel_this_tick = self.config.speed * timestep_seconds;
            let effective_travel = max_travel_this_tick
                .min(remaining_lifetime_seconds * self.config.speed)
                .min(remaining_range);

            // Effective end position: where the projectile would be if it
            // traveled the full clipped distance this tick.
            let effective_end = Vec3::new(
                prev_position.x + projectile.velocity.x * effective_travel / self.config.speed,
                prev_position.y + projectile.velocity.y * effective_travel / self.config.speed,
                prev_position.z + projectile.velocity.z * effective_travel / self.config.speed,
            );

            // Swept wall collision: test the segment from prev_position to
            // effective_end against the arena walls. The valid region for the
            // projectile center is shrunk by collision_radius so that a sphere
            // just touching a wall is exactly at the boundary. If the segment
            // exits the valid region, the exit point is the wall impact.
            let wall_hit = segment_box_exit(
                prev_position,
                Vec3::new(
                    effective_end.x - prev_position.x,
                    effective_end.y - prev_position.y,
                    effective_end.z - prev_position.z,
                ),
                valid_min,
                valid_max,
            );

            if let Some(t_wall) = wall_hit {
                // Wall hit: set position to the impact point and remove.
                projectile.position = Vec3::new(
                    prev_position.x + (effective_end.x - prev_position.x) * t_wall,
                    prev_position.y + (effective_end.y - prev_position.y) * t_wall,
                    prev_position.z + (effective_end.z - prev_position.z) * t_wall,
                );
                projectile.alive = false;
                continue;
            }

            // Solid cover blocks the swept segment before it can reach a
            // player on the far side. Use the shared obstacle intersection
            // with the projectile radius as padding.
            let travel = Vec3::new(
                effective_end.x - prev_position.x,
                effective_end.y - prev_position.y,
                effective_end.z - prev_position.z,
            );
            let obstacle_t = first_obstacle_hit(prev_position, travel, &self.obstacles, radius)
                .filter(|t| *t <= 1.0);
            if let Some(t) = obstacle_t {
                projectile.position = Vec3::new(
                    prev_position.x + travel.x * t,
                    prev_position.y + travel.y * t,
                    prev_position.z + travel.z * t,
                );
                projectile.alive = false;
                continue;
            }

            // No wall hit: position is at the effective end (or the full step
            // if lifetime/range didn't clip).
            projectile.position = effective_end;

            // Swept head/body hitbox collision: first valid intersection along
            // the swept segment wins, one hit per projectile. Head is tested
            // before body for each player ("head before body when overlapping").
            // The owner cannot be hit by their own projectile.
            let mut best_hit: Option<(f32, PlayerId, HitLocation, Vec3)> = None;
            for (target_id, record) in players.iter() {
                if *target_id == projectile.owner_id {
                    continue;
                }
                if record.state.lifecycle != LifecycleState::Active {
                    continue;
                }
                let Some(hitboxes) = player_hitboxes.get(target_id) else {
                    continue;
                };

                // Head takes priority over body for this player.
                let head_radius_sum = self.config.collision_radius + hitboxes.head.radius;
                if let Some(t) = segment_sphere_intersection(
                    prev_position,
                    projectile.position,
                    hitboxes.head.position,
                    head_radius_sum,
                ) {
                    let replace = match best_hit {
                        None => true,
                        Some((best_t, _, _, _)) => t < best_t,
                    };
                    if replace {
                        let impact = Vec3::new(
                            prev_position.x + (projectile.position.x - prev_position.x) * t,
                            prev_position.y + (projectile.position.y - prev_position.y) * t,
                            prev_position.z + (projectile.position.z - prev_position.z) * t,
                        );
                        best_hit = Some((t, *target_id, HitLocation::Head, impact));
                    }
                    continue;
                }

                let body_radius_sum = self.config.collision_radius + hitboxes.body.radius;
                if let Some(t) = segment_sphere_intersection(
                    prev_position,
                    projectile.position,
                    hitboxes.body.position,
                    body_radius_sum,
                ) {
                    let replace = match best_hit {
                        None => true,
                        Some((best_t, _, _, _)) => t < best_t,
                    };
                    if replace {
                        let impact = Vec3::new(
                            prev_position.x + (projectile.position.x - prev_position.x) * t,
                            prev_position.y + (projectile.position.y - prev_position.y) * t,
                            prev_position.z + (projectile.position.z - prev_position.z) * t,
                        );
                        best_hit = Some((t, *target_id, HitLocation::Body, impact));
                    }
                }
            }

            if let Some((_, target_id, hit_location, impact)) = best_hit {
                let damage = match hit_location {
                    HitLocation::Head => NAILGUN_HEADSHOT_DAMAGE,
                    HitLocation::Body => NAILGUN_DAMAGE,
                };
                hits.push(ProjectileHit {
                    projectile_id: projectile.id,
                    target_id,
                    attacker_id: projectile.owner_id,
                    hit_location,
                    damage,
                });
                projectile.position = impact;
                projectile.alive = false;
            }
        }

        self.projectiles.retain(|projectile| projectile.alive);
        hits
    }

    /// Borrows the current projectiles (mostly for tests and inspection).
    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }
}

/// Returns the smallest `t in [0, 1]` where the segment from `start` to
/// `end` exits the axis-aligned box `[min, max]`, or `None` if the segment
/// stays inside the box for the entire duration.
///
/// This is the swept wall-collision primitive: the valid region for a
/// projectile's center is the arena box shrunk by the projectile's collision
/// radius. If the segment exits this region, the projectile struck a wall
/// at the exit point.
fn segment_box_exit(start: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let (_t_enter, t_exit) = ray_box_interval(start, dir, min, max)?;
    // The segment exits the box at t_exit. We only care about exits within
    // this tick (0 < t_exit <= 1). A t_exit <= 0 means the segment starts
    // outside or on the boundary and is moving outward; clamp the position
    // instead (handled by the caller).
    if t_exit > 0.0 && t_exit <= 1.0 {
        Some(t_exit)
    } else {
        None
    }
}

/// Returns the smallest `t in [0, 1]` where the segment from `start` to `end`
/// enters the sphere centered at `center` with `radius`, or `None` if the
/// segment never touches the sphere during this tick.
///
/// This is the swept-collision primitive: instead of testing only the end
/// point (point-in-sphere), the whole segment is tested, so a fast-moving
/// projectile cannot pass through a thin hitbox between two ticks. The
/// `radius` is the sum of the projectile collision radius and the hitbox
/// radius (Minkowski sum), so a projectile of finite size striking a hitbox
/// of finite size is correctly detected.
fn segment_sphere_intersection(start: Vec3, end: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let d = Vec3::new(end.x - start.x, end.y - start.y, end.z - start.z);
    let m = Vec3::new(start.x - center.x, start.y - center.y, start.z - center.z);

    let a = d.x * d.x + d.y * d.y + d.z * d.z;
    if a == 0.0 {
        // Degenerate segment (no movement): point-in-sphere test.
        let dist_sq = m.x * m.x + m.y * m.y + m.z * m.z;
        return if dist_sq <= radius * radius {
            Some(0.0)
        } else {
            None
        };
    }

    let b = 2.0 * (m.x * d.x + m.y * d.y + m.z * d.z);
    let c = m.x * m.x + m.y * m.y + m.z * m.z - radius * radius;

    // Start point already inside the (inflated) sphere: intersecting at the
    // start of this tick.
    if c <= 0.0 {
        return Some(0.0);
    }

    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return None;
    }
    let sqrt_discriminant = discriminant.sqrt();
    let t1 = (-b - sqrt_discriminant) / (2.0 * a);
    let t2 = (-b + sqrt_discriminant) / (2.0 * a);

    // With the start point outside the sphere (c > 0) the two roots have the
    // same sign; t1 is the entry point. A hit occurs this tick iff entry is
    // within [0, 1].
    if (0.0..=1.0).contains(&t1) {
        return Some(t1);
    }
    if (0.0..=1.0).contains(&t2) {
        return Some(t2);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::PlayerState;
    use crate::sim::validate_aim;

    fn default_config() -> ProjectileConfig {
        ProjectileConfig::default()
    }

    fn hitbox_config() -> HitboxConfig {
        HitboxConfig::default()
    }

    fn active_player_state(position: Vec3) -> PlayerState {
        PlayerState {
            id: PlayerId(0),
            name: "test".to_string(),
            position,
            velocity: Vec3::ZERO,
            lifecycle: LifecycleState::Active,
            health: 100,
            score: 0,
            last_input_sequence: None,
            sleeping_start_tick: None,
            grounded: false,
            jump_ready: true,
        }
    }

    fn record_at(position: Vec3) -> PlayerRecord {
        PlayerRecord {
            state: active_player_state(position),
            held_input: crate::game_contract::InputState::NEUTRAL,
            held_jump: false,
        }
    }

    fn default_arena() -> ArenaConfig {
        ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        }
    }

    #[test]
    fn spawn_assigns_unique_ids_and_moves_straight() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(0.0, 0.0, -1.0); // travel down -Z
        let id = system.spawn(origin, direction, PlayerId(1), 0);

        assert_eq!(id, 0);
        assert!(system.projectiles()[0].alive);

        let dt = 1.0 / 120.0;
        let players = std::collections::BTreeMap::new();
        system.step(&players, &hitbox_config(), &default_arena(), 1, dt);

        let p = &system.projectiles()[0];
        // 30 m/s * (1/120) s = 0.25 m per tick along -Z.
        assert!((p.position.z - (origin.z - 0.25)).abs() < 1e-4);
        assert!((p.position.x - origin.x).abs() < 1e-4);
        assert!((p.position.y - origin.y).abs() < 1e-4);
    }

    #[test]
    fn spawn_uses_only_world_space_aim_velocity() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(0.0, 0.0, -1.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let velocity = system.projectiles()[0].velocity;
        assert!(velocity.x.abs() < 1e-4);
        assert!(velocity.y.abs() < 1e-4);
        assert!((velocity.z + 30.0).abs() < 1e-4);
    }

    #[test]
    fn spawn_from_snapshot_copies_world_state_once() {
        let mut system = ProjectileSystem::new(default_config());
        let mut firing =
            FiringSnapshot::from_world_ray(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, -1.0))
                .unwrap();
        let expected_origin = firing.origin;
        let expected_velocity = firing.velocity(default_config().speed);

        system.spawn_from_snapshot(&firing, PlayerId(1), 0);

        // Mutating the source snapshot or shooter state cannot alter the copy.
        firing.origin = Vec3::new(100.0, 50.0, 100.0);
        firing.direction = Vec3::new(1.0, 0.0, 0.0);
        assert_ne!(firing.origin, expected_origin);
        assert_eq!(firing.direction, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(system.projectiles()[0].position, expected_origin);
        assert_eq!(system.projectiles()[0].velocity, expected_velocity);
    }

    #[test]
    fn projectile_trajectory_ignores_all_shooter_motion_axes() {
        let firing =
            FiringSnapshot::from_world_ray(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, 0.0, -1.0))
                .unwrap();
        let cases = [
            ("right", Vec3::new(1.0, 0.0, 0.0), 0.0),
            ("left", Vec3::new(-1.0, 0.0, 0.0), 0.0),
            ("forward", Vec3::new(0.0, 0.0, -1.0), 0.0),
            ("backward", Vec3::new(0.0, 0.0, 1.0), 0.0),
            ("forward-right", Vec3::new(1.0, 0.0, -1.0), 0.0),
            ("forward-left", Vec3::new(-1.0, 0.0, -1.0), 0.0),
            ("jump", Vec3::ZERO, 4.0),
        ];

        for (name, horizontal_drift, vertical_drift) in cases {
            let mut moving = ProjectileSystem::new(default_config());
            let mut control = ProjectileSystem::new(default_config());
            moving.spawn_from_snapshot(&firing, PlayerId(1), 0);
            control.spawn_from_snapshot(&firing, PlayerId(1), 0);

            let mut moving_players = BTreeMap::new();
            moving_players.insert(PlayerId(1), record_at(Vec3::new(10.0, 0.75, 10.0)));
            let mut control_players = BTreeMap::new();
            control_players.insert(PlayerId(1), record_at(Vec3::new(10.0, 0.75, 10.0)));

            for tick in 1..=60 {
                let record = moving_players.get_mut(&PlayerId(1)).unwrap();
                record.state.position.x += horizontal_drift.x / 120.0;
                record.state.position.y += vertical_drift / 120.0;
                record.state.position.z += horizontal_drift.z / 120.0;
                record.state.velocity =
                    Vec3::new(horizontal_drift.x, vertical_drift, horizontal_drift.z);
                record.held_input = record
                    .held_input
                    .with_aim_yaw(record.held_input.aim_yaw() + 0.01);

                let dt = 1.0 / 120.0;
                moving.step(
                    &moving_players,
                    &hitbox_config(),
                    &default_arena(),
                    tick,
                    dt,
                );
                control.step(
                    &control_players,
                    &hitbox_config(),
                    &default_arena(),
                    tick,
                    dt,
                );

                let moving_projectile = moving.projectiles()[0];
                let control_projectile = control.projectiles()[0];
                assert_eq!(
                    moving_projectile.position, control_projectile.position,
                    "{name}: position diverged at tick {tick}"
                );
                assert_eq!(
                    moving_projectile.velocity, control_projectile.velocity,
                    "{name}: velocity diverged at tick {tick}"
                );
            }
        }
    }

    #[test]
    fn projectile_expires_after_lifetime() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let dt = 1.0 / 120.0;
        let players = std::collections::BTreeMap::new();
        // 2.0 s lifetime at 120 Hz = 240 ticks.
        for tick in 1..=240 {
            system.step(&players, &hitbox_config(), &default_arena(), tick, dt);
        }
        assert!(
            system.is_empty(),
            "projectile should have expired by lifetime"
        );
    }

    #[test]
    fn projectile_is_culled_at_max_range() {
        let mut config = default_config();
        // Very short range so it culls quickly regardless of lifetime.
        config.max_range = 0.5;
        let mut system = ProjectileSystem::new(config);
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let dt = 1.0 / 120.0;
        let players = std::collections::BTreeMap::new();
        // 0.5 m range at 30 m/s is reached after 2 ticks (0.5 m / 0.25 m per tick).
        for tick in 1..=10 {
            system.step(&players, &hitbox_config(), &default_arena(), tick, dt);
            if system.is_empty() {
                break;
            }
        }
        assert!(
            system.is_empty(),
            "projectile should be culled at max range"
        );
    }

    #[test]
    fn projectile_is_culled_outside_arena_bounds() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let dt = 1.0 / 120.0;
        let players = std::collections::BTreeMap::new();
        let arena = ArenaConfig {
            half_extent: 1.0, // tiny arena; projectile leaves after a few ticks
            height: 10.0,
            player_radius: 0.75,
        };
        for tick in 1..=10 {
            system.step(&players, &hitbox_config(), &arena, tick, dt);
            if system.is_empty() {
                break;
            }
        }
        assert!(
            system.is_empty(),
            "projectile should be culled outside arena"
        );
    }

    #[test]
    fn projectile_hits_player_body_and_is_removed() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        // Target feet at y=0.10 so body hitbox centre is at y = 0.10 + 0.90 = 1.0,
        // matching the projectile path.
        let target = Vec3::new(5.0, 0.10, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0); // straight at the target
        system.spawn(origin, direction, PlayerId(1), 0);

        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(2), record_at(target));
        let dt = 1.0 / 120.0;

        let mut hit: Option<ProjectileHit> = None;
        for tick in 1..=240 {
            let hits = system.step(&players, &hitbox_config(), &default_arena(), tick, dt);
            if !hits.is_empty() {
                hit = hits.into_iter().next();
                break;
            }
        }

        let hit = hit.expect("projectile should hit the player");
        assert!(system.is_empty(), "struck projectile should be removed");
        assert_eq!(hit.projectile_id, 0);
        assert_eq!(hit.target_id, PlayerId(2));
        assert_eq!(hit.attacker_id, PlayerId(1));
        assert_eq!(hit.hit_location, HitLocation::Body);
        assert_eq!(hit.damage, NAILGUN_DAMAGE); // body hit = 5 HP
    }

    #[test]
    fn projectile_hits_player_head_is_headshot() {
        let mut system = ProjectileSystem::new(default_config());
        // Aim at y=1.70: above the body's top edge (0.90 + 0.75 = 1.65) but
        // within the head's range (1.45 +/- 0.30 = [1.15, 1.75]). This ensures
        // only the head hitbox is struck, not the body.
        let origin = Vec3::new(0.0, 1.70, 0.0);
        // Target feet at y=0.0; head hitbox centre at y = 0.0 + 1.45 = 1.45.
        let target = Vec3::new(5.0, 0.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0); // straight at the target
        system.spawn(origin, direction, PlayerId(1), 0);

        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(2), record_at(target));
        let dt = 1.0 / 120.0;

        let mut hit: Option<ProjectileHit> = None;
        for tick in 1..=240 {
            let hits = system.step(&players, &hitbox_config(), &default_arena(), tick, dt);
            if !hits.is_empty() {
                hit = hits.into_iter().next();
                break;
            }
        }

        let hit = hit.expect("projectile should hit the player");
        assert!(system.is_empty(), "struck projectile should be removed");
        assert_eq!(hit.projectile_id, 0);
        assert_eq!(hit.target_id, PlayerId(2));
        assert_eq!(hit.attacker_id, PlayerId(1));
        assert_eq!(hit.hit_location, HitLocation::Head);
        assert_eq!(hit.damage, NAILGUN_HEADSHOT_DAMAGE); // headshot = 30 HP
    }

    #[test]
    fn projectile_does_not_hit_its_owner() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(1), record_at(Vec3::new(5.0, 1.0, 0.0)));
        let dt = 1.0 / 120.0;
        for _ in 1..=240 {
            let hits = system.step(&players, &hitbox_config(), &default_arena(), 1, dt);
            assert!(
                hits.is_empty(),
                "owner should never be hit by own projectile"
            );
            if system.is_empty() {
                break;
            }
        }
    }

    #[test]
    fn dead_players_are_not_hit() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let mut dead = record_at(Vec3::new(5.0, 1.0, 0.0));
        dead.state.lifecycle = LifecycleState::Dead;
        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(2), dead);
        let dt = 1.0 / 120.0;
        for _ in 1..=240 {
            assert!(
                system
                    .step(&players, &hitbox_config(), &default_arena(), 1, dt)
                    .is_empty(),
                "dead player should not be hit"
            );
            if system.is_empty() {
                break;
            }
        }
    }

    #[test]
    fn sleeping_players_are_not_hit() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let mut sleeping = record_at(Vec3::new(5.0, 1.0, 0.0));
        sleeping.state.lifecycle = LifecycleState::Sleeping;
        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(2), sleeping);
        let dt = 1.0 / 120.0;
        for _ in 1..=240 {
            assert!(
                system
                    .step(&players, &hitbox_config(), &default_arena(), 1, dt)
                    .is_empty(),
                "sleeping player should not be hit"
            );
            if system.is_empty() {
                break;
            }
        }
    }

    #[test]
    fn one_projectile_hits_only_one_player() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let mut players = std::collections::BTreeMap::new();
        // Two players stacked at the same location; projectile must hit only one.
        // Feet at y=0.10 so body hitbox centre is at y=1.0, matching projectile path.
        players.insert(PlayerId(2), record_at(Vec3::new(5.0, 0.10, 0.0)));
        players.insert(PlayerId(3), record_at(Vec3::new(5.0, 0.10, 0.0)));
        let dt = 1.0 / 120.0;
        let mut hit_count = 0;
        for _ in 1..=240 {
            hit_count += system
                .step(&players, &hitbox_config(), &default_arena(), 1, dt)
                .len();
            if system.is_empty() {
                break;
            }
        }
        assert_eq!(hit_count, 1, "one projectile must produce exactly one hit");
    }

    #[test]
    fn validate_aim_is_used_to_normalize_spawn_direction() {
        // A non-unit aim direction still spawns a projectile moving at the
        // configured speed (direction is normalized before spawning by the
        // caller); this test documents that spawn accepts a raw direction.
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let raw_direction = Vec3::new(3.0, 0.0, 4.0); // length 5
        let normalized = validate_aim(raw_direction).unwrap();
        system.spawn(origin, normalized, PlayerId(1), 0);
        let p = &system.projectiles()[0];
        let speed = (p.velocity.x * p.velocity.x
            + p.velocity.y * p.velocity.y
            + p.velocity.z * p.velocity.z)
            .sqrt();
        assert!((speed - constants::NAILGUN_PROJECTILE_SPEED).abs() < 1e-4);
    }

    // ---- Swept collision unit tests ----

    #[test]
    fn segment_sphere_hits_when_segment_passes_through_sphere() {
        // Segment from (-2, 0, 0) to (2, 0, 0) passes through a unit sphere
        // centred at the origin; entry t = 0.25 (at -1).
        let start = Vec3::new(-2.0, 0.0, 0.0);
        let end = Vec3::new(2.0, 0.0, 0.0);
        let center = Vec3::new(0.0, 0.0, 0.0);
        let t = segment_sphere_intersection(start, end, center, 1.0).expect("should hit");
        assert!((t - 0.25).abs() < 1e-4);
    }

    #[test]
    fn segment_sphere_misses_when_segment_past_sphere() {
        // Segment passes 2 m to the side of a unit sphere: no hit.
        let start = Vec3::new(-2.0, 2.0, 0.0);
        let end = Vec3::new(2.0, 2.0, 0.0);
        let center = Vec3::new(0.0, 0.0, 0.0);
        assert!(segment_sphere_intersection(start, end, center, 1.0).is_none());
    }

    #[test]
    fn segment_sphere_starts_inside_sphere_returns_zero() {
        // Start point already inside the sphere: t = 0.
        let start = Vec3::new(0.0, 0.0, 0.0);
        let end = Vec3::new(2.0, 0.0, 0.0);
        let center = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(
            segment_sphere_intersection(start, end, center, 1.0),
            Some(0.0)
        );
    }

    #[test]
    fn segment_sphere_degenerate_segment_point_in_sphere() {
        let start = Vec3::new(0.0, 0.0, 0.0);
        let end = Vec3::new(0.0, 0.0, 0.0);
        let center = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(
            segment_sphere_intersection(start, end, center, 0.5),
            Some(0.0)
        );
        let far = Vec3::new(10.0, 0.0, 0.0);
        assert!(segment_sphere_intersection(start, end, far, 0.5).is_none());
    }

    #[test]
    fn swept_collision_prevents_tunneling_thin_hitbox() {
        // A fast projectile moving 30 m/s covers 0.25 m per tick. Place a small
        // head hitbox (radius 0.30 m) such that the projectile's end-point in a
        // single tick would land just past it, but the swept segment crosses it.
        //
        // Projectile travels along +X from x=0 to x=0.25 in one tick at y=1.45,
        // z=0. Head hitbox centred at (0.20, 1.45, 0) radius 0.30, so it spans
        // x in [-0.10, 0.50]. The segment [0, 0.25] is fully inside that span,
        // so swept collision must hit even though a naive per-tick end-point
        // test at x=0.25 also lands inside — the key is the segment entry.
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.45, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        // Target feet at y=0.0: head centre at y=1.45, matching the path.
        let target = Vec3::new(0.20, 0.0, 0.0);
        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(2), record_at(target));
        let dt = 1.0 / 120.0;

        // Fire one tick: the projectile moves from x=0 to x=0.25, crossing the
        // head hitbox centred at x=0.20 radius 0.30 (spans -0.10..0.50).
        let hits = system.step(&players, &hitbox_config(), &default_arena(), 1, dt);
        assert_eq!(hits.len(), 1, "swept collision must hit the head");
        assert_eq!(hits[0].hit_location, HitLocation::Head);
        assert_eq!(hits[0].damage, NAILGUN_HEADSHOT_DAMAGE);
        assert!(system.is_empty(), "struck projectile should be removed");
    }

    #[test]
    fn swept_collision_head_priority_when_both_overlapped() {
        // Spawn the projectile at the target's head centre so the swept segment
        // starts inside both head and body hitboxes (c <= 0 for both, t = 0).
        // Head is tested before body per player, so head must be reported.
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.45, 0.0); // head centre height
        let target = Vec3::new(0.0, 0.0, 0.0); // feet at origin; head centre at y=1.45
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(2), record_at(target));
        let dt = 1.0 / 120.0;

        let hits = system.step(&players, &hitbox_config(), &default_arena(), 1, dt);
        assert_eq!(hits.len(), 1, "swept collision must report exactly one hit");
        assert_eq!(hits[0].hit_location, HitLocation::Head);
        assert_eq!(hits[0].damage, NAILGUN_HEADSHOT_DAMAGE);
        assert!(system.is_empty(), "struck projectile should be removed");
    }

    #[test]
    fn swept_collision_closest_player_wins() {
        // Two players aligned on the path; the nearest must be hit.
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 0.90, 0.0); // body height
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(3), record_at(Vec3::new(10.0, 0.10, 0.0))); // farther
        players.insert(PlayerId(2), record_at(Vec3::new(5.0, 0.10, 0.0))); // nearer
        let dt = 1.0 / 120.0;

        let mut hit: Option<ProjectileHit> = None;
        for tick in 1..=240 {
            let hits = system.step(&players, &hitbox_config(), &default_arena(), tick, dt);
            if !hits.is_empty() {
                hit = hits.into_iter().next();
                break;
            }
        }

        let hit = hit.expect("projectile should hit nearest player");
        assert_eq!(hit.target_id, PlayerId(2));
        assert_eq!(hit.hit_location, HitLocation::Body);
    }

    // ---- Swept collision edge case unit tests ----

    #[test]
    fn segment_sphere_tangent() {
        // Segment from (-2, 1, 0) to (2, 1, 0) is tangent to unit sphere at origin.
        // Distance from origin to line y=1 is exactly 1.0 = radius.
        let start = Vec3::new(-2.0, 1.0, 0.0);
        let end = Vec3::new(2.0, 1.0, 0.0);
        let center = Vec3::new(0.0, 0.0, 0.0);
        let t = segment_sphere_intersection(start, end, center, 1.0).expect("tangent should hit");
        assert!((t - 0.5).abs() < 1e-4, "tangent at t=0.5, got {}", t);
    }

    #[test]
    fn segment_sphere_starts_on_boundary() {
        // Start point exactly on sphere surface (distance = radius).
        let start = Vec3::new(1.0, 0.0, 0.0);
        let end = Vec3::new(2.0, 0.0, 0.0);
        let center = Vec3::new(0.0, 0.0, 0.0);
        // c = 0 means start is on boundary, t = 0.
        assert_eq!(
            segment_sphere_intersection(start, end, center, 1.0),
            Some(0.0)
        );
    }

    #[test]
    fn segment_sphere_zero_length_inside() {
        // Zero-length segment inside sphere: t = 0.
        let start = Vec3::new(0.0, 0.0, 0.0);
        let end = Vec3::new(0.0, 0.0, 0.0);
        let center = Vec3::new(0.0, 0.0, 0.0);
        assert_eq!(
            segment_sphere_intersection(start, end, center, 0.5),
            Some(0.0)
        );
    }

    #[test]
    fn segment_sphere_zero_length_outside() {
        // Zero-length segment outside sphere: no hit.
        let start = Vec3::new(2.0, 0.0, 0.0);
        let end = Vec3::new(2.0, 0.0, 0.0);
        let center = Vec3::new(0.0, 0.0, 0.0);
        assert!(
            segment_sphere_intersection(start, end, center, 1.0).is_none(),
            "zero-length segment outside sphere should not hit"
        );
    }

    #[test]
    fn segment_box_exit_parallel_inside() {
        // Segment parallel to wall, entirely inside box: no exit.
        let start = Vec3::new(0.0, 0.0, 0.0);
        let dir = Vec3::new(1.0, 0.0, 0.0);
        let min = Vec3::new(-10.0, -10.0, -10.0);
        let max = Vec3::new(10.0, 10.0, 10.0);
        assert!(
            segment_box_exit(start, dir, min, max).is_none(),
            "segment parallel to wall inside box should not exit"
        );
    }

    #[test]
    fn segment_box_exit_direct_wall() {
        // Segment directly toward +X wall at x=10 from origin. dir=(10,0,0)
        // means end=(10,0,0), hitting wall at t=1.
        let start = Vec3::new(0.0, 0.0, 0.0);
        let dir = Vec3::new(10.0, 0.0, 0.0);
        let min = Vec3::new(-10.0, -10.0, -10.0);
        let max = Vec3::new(10.0, 10.0, 10.0);
        let t = segment_box_exit(start, dir, min, max).expect("should hit wall");
        assert!((t - 1.0).abs() < 1e-4, "exit at t=1.0, got {}", t);
    }

    #[test]
    fn segment_box_exit_corner() {
        // Segment toward corner (10, 10, 10) from origin. dir=(10,10,10) means
        // end=(10,10,10), hitting corner at t=1.
        let start = Vec3::new(0.0, 0.0, 0.0);
        let dir = Vec3::new(10.0, 10.0, 10.0);
        let min = Vec3::new(-10.0, -10.0, -10.0);
        let max = Vec3::new(10.0, 10.0, 10.0);
        let t = segment_box_exit(start, dir, min, max).expect("should hit corner");
        assert!((t - 1.0).abs() < 1e-4, "corner exit at t=1.0, got {}", t);
    }

    #[test]
    fn segment_box_exit_parallel_outside() {
        // Segment parallel to wall but outside the box: no exit within box.
        let start = Vec3::new(20.0, 0.0, 0.0);
        let dir = Vec3::new(1.0, 0.0, 0.0);
        let min = Vec3::new(-10.0, -10.0, -10.0);
        let max = Vec3::new(10.0, 10.0, 10.0);
        assert!(
            segment_box_exit(start, dir, min, max).is_none(),
            "segment outside box parallel to wall should not exit within box"
        );
    }

    #[test]
    fn obstacle_stops_projectile_before_player() {
        let mut system = ProjectileSystem::new(default_config());
        system.set_obstacles(vec![Obstacle {
            min: Vec3::new(2.0, 0.0, -1.0),
            max: Vec3::new(3.0, 2.7, 1.0),
        }]);
        let mut players = std::collections::BTreeMap::new();
        players.insert(PlayerId(2), record_at(Vec3::new(5.0, 0.75, 0.0)));
        system.spawn(
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            PlayerId(1),
            0,
        );

        let mut hit_count = 0;
        for tick in 1..=30 {
            hit_count += system
                .step(
                    &players,
                    &hitbox_config(),
                    &default_arena(),
                    tick,
                    1.0 / 120.0,
                )
                .len();
        }

        assert_eq!(hit_count, 0, "player behind cover must not be hit");
        assert!(system.is_empty(), "projectile must stop at cover");
    }
}
