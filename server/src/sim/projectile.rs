//! Server-authoritative nailgun projectile simulation.
//
//! Projectiles are physical entities advanced by the fixed simulation tick:
//! movement, lifetime expiry, arena-bounds culling and player-sphere
//! collision. On hit, configured damage is applied to the authoritative
//! player state and the hit is reported to the simulation so it can emit an
//! authoritative [`crate::game_contract::DamageEvent`].
//!
//! Nailgun hits do not change target trajectory (no knockback), per
//! [`docs/GAME_RULES.md`](../GAME_RULES.md) and [`docs/NETWORK_PROTOCOL.md`](../NETWORK_PROTOCOL.md).

use std::collections::BTreeMap;

use crate::game_contract::{
    ArenaConfig, HitLocation, HitboxConfig, LifecycleState, PlayerId, Vec3, NAILGUN_DAMAGE,
    NAILGUN_HEADSHOT_DAMAGE,
};
use crate::sim::constants;
use crate::sim::hitbox::{compute_player_hitboxes, PlayerHitboxes};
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
}

impl ProjectileSystem {
    /// Creates an empty projectile system with the given configuration.
    pub fn new(config: ProjectileConfig) -> Self {
        Self {
            projectiles: Vec::new(),
            next_id: 0,
            config,
        }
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
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        self.projectiles.push(Projectile {
            id,
            owner_id,
            position: origin,
            velocity: Vec3::new(
                direction.x * self.config.speed,
                direction.y * self.config.speed,
                direction.z * self.config.speed,
            ),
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
    /// culling and player-head/body-hitbox collision. Returns the hits
    /// produced this tick; struck projectiles are marked dead internally and
    /// pruned. Headshots deal `NAILGUN_HEADSHOT_DAMAGE` (30 HP), body hits
    /// deal `NAILGUN_DAMAGE` (5 HP).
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

        // Pre-compute hitboxes for all active players.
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

            // Arena bounds cull (projectiles do not bounce).
            if projectile.position.x < -horizontal_bound
                || projectile.position.x > horizontal_bound
                || projectile.position.z < -horizontal_bound
                || projectile.position.z > horizontal_bound
                || projectile.position.y < 0.0
                || projectile.position.y > arena.height
            {
                projectile.alive = false;
                continue;
            }

            // Player head/body hitbox collision: first struck player wins,
            // one hit per projectile. Head is tested before body ("head before
            // body when overlapping"). The owner cannot be hit by their own
            // projectile.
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

                let dx_head = projectile.position.x - hitboxes.head.position.x;
                let dy_head = projectile.position.y - hitboxes.head.position.y;
                let dz_head = projectile.position.z - hitboxes.head.position.z;
                let dist_head_sq = dx_head * dx_head + dy_head * dy_head + dz_head * dz_head;
                let head_radius = hitboxes.head.radius;
                if dist_head_sq <= head_radius * head_radius {
                    hits.push(ProjectileHit {
                        projectile_id: projectile.id,
                        target_id: *target_id,
                        attacker_id: projectile.owner_id,
                        hit_location: HitLocation::Head,
                        damage: NAILGUN_HEADSHOT_DAMAGE,
                    });
                    projectile.alive = false;
                    break;
                }

                let dx_body = projectile.position.x - hitboxes.body.position.x;
                let dy_body = projectile.position.y - hitboxes.body.position.y;
                let dz_body = projectile.position.z - hitboxes.body.position.z;
                let dist_body_sq = dx_body * dx_body + dy_body * dy_body + dz_body * dz_body;
                let body_radius = hitboxes.body.radius;
                if dist_body_sq <= body_radius * body_radius {
                    hits.push(ProjectileHit {
                        projectile_id: projectile.id,
                        target_id: *target_id,
                        attacker_id: projectile.owner_id,
                        hit_location: HitLocation::Body,
                        damage: NAILGUN_DAMAGE,
                    });
                    projectile.alive = false;
                    break;
                }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::PlayerState;
    use crate::sim::validate_aim;

    fn default_config() -> ProjectileConfig {
        ProjectileConfig::default()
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
        let arena = ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        };
        let hitbox_config = HitboxConfig::default();
        system.step(&players, &hitbox_config, &arena, 1, dt);

        let p = &system.projectiles()[0];
        // 30 m/s * (1/120) s = 0.25 m per tick along -Z.
        assert!((p.position.z - (origin.z - 0.25)).abs() < 1e-4);
        assert!((p.position.x - origin.x).abs() < 1e-4);
        assert!((p.position.y - origin.y).abs() < 1e-4);
    }

    #[test]
    fn projectile_expires_after_lifetime() {
        let mut system = ProjectileSystem::new(default_config());
        let origin = Vec3::new(0.0, 1.0, 0.0);
        let direction = Vec3::new(1.0, 0.0, 0.0);
        system.spawn(origin, direction, PlayerId(1), 0);

        let dt = 1.0 / 120.0;
        let players = std::collections::BTreeMap::new();
        let arena = ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        };
        let hitbox_config = HitboxConfig::default();
        // 2.0 s lifetime at 120 Hz = 240 ticks.
        for tick in 1..=240 {
            system.step(&players, &hitbox_config, &arena, tick, dt);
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
        let arena = ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        };
        let hitbox_config = HitboxConfig::default();
        // 0.5 m range at 30 m/s is reached after 2 ticks (0.5 m / 0.25 m per tick).
        for tick in 1..=10 {
            system.step(&players, &hitbox_config, &arena, tick, dt);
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
        let hitbox_config = HitboxConfig::default();
        for tick in 1..=10 {
            system.step(&players, &hitbox_config, &arena, tick, dt);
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
        let arena = ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        };
        let dt = 1.0 / 120.0;
        let hitbox_config = HitboxConfig::default();

        let mut hit: Option<ProjectileHit> = None;
        for tick in 1..=240 {
            let hits = system.step(&players, &hitbox_config, &arena, tick, dt);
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
        let arena = ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        };
        let dt = 1.0 / 120.0;
        let hitbox_config = HitboxConfig::default();

        let mut hit: Option<ProjectileHit> = None;
        for tick in 1..=240 {
            let hits = system.step(&players, &hitbox_config, &arena, tick, dt);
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
        let arena = ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        };
        let dt = 1.0 / 120.0;
        let hitbox_config = HitboxConfig::default();
        for _ in 1..=240 {
            let hits = system.step(&players, &hitbox_config, &arena, 1, dt);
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
        let arena = ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        };
        let dt = 1.0 / 120.0;
        let hitbox_config = HitboxConfig::default();
        for _ in 1..=240 {
            assert!(
                system
                    .step(&players, &hitbox_config, &arena, 1, dt)
                    .is_empty(),
                "dead player should not be hit"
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
        let arena = ArenaConfig {
            half_extent: 24.0,
            height: 10.0,
            player_radius: 0.75,
        };
        let dt = 1.0 / 120.0;
        let hitbox_config = HitboxConfig::default();
        let mut hit_count = 0;
        for _ in 1..=240 {
            hit_count += system.step(&players, &hitbox_config, &arena, 1, dt).len();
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
}
