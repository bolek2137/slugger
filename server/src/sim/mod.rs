//! Deterministic fixed-timestep gameplay simulation.
//!
//! The simulation is server-authoritative and deliberately independent of
//! Tokio, transport, serialization and rendering. Callers advance it with
//! explicit [`Simulation::step`] calls; no wall-clock time is read here.
//!
//! The public surface is [`Simulation`], which implements
//! [`crate::game_contract::SimulationApi`]. Internal responsibilities are split
//! into:
//!
//! - [`spawn`]: deterministic golden-angle/radial spawn sequence.
//! - [`motion`]: steering, gravity, integration and speed limits.
//! - [`collision`]: positional correction and reflection against the arena.
//! - [`health`]: current hit points, healing and the damage application interface.
//! - [`damage`]: damage subtraction and death detection.
//! - [`lifecycle`]: death state and automatic respawn at a valid spawn point.
//! - [`pickup`]: server-authoritative health pickup spawning, collection and +1 HP healing.
//! - [`weapon`]: per-player weapon state and selection.
//! - [`weapon_path`]: shared eye-origin/aim ray used by every weapon.
//! - [`hitscan`]: ray-vs-sphere hitscan collision with arena wall occlusion.
//! - [`railgun`]: railgun charge timing, fire validation and knockback.
//! - [`nailgun`]: per-player firing cadence (4 shots/second) and aim validation.
//! - [`projectile`]: server-authoritative physical nailgun projectiles (movement,
//!   lifetime, collision, damage).
//! - [`constants`]: centralized gameplay tuning values for weapons and projectiles.
//!
//! All distances are metres, times are seconds, and world space is
//! right-handed with +Y up (see `shared/protocol/PHASE1.md`).

pub mod damage;
pub mod health;
pub mod lifecycle;
mod motion;
pub mod pickup;
mod spawn;

pub mod hitbox;
pub mod hitscan;
pub mod railgun;
pub mod weapon;
pub mod weapon_path;

pub mod collision;
pub mod constants;
pub mod nailgun;
pub mod projectile;

use std::collections::BTreeMap;

use crate::game_contract::{
    ArenaConfig, DamageEvent, DeathEvent, InputCommand, InputState, LifecycleState, PickupEvent,
    PlayerId, PlayerState, ProjectileState, RespawnEvent, ShotResult, SimulationConfig,
    SimulationError, SimulationSnapshot, Vec3,
};
pub use crate::game_contract::{FixedStepAccumulator, SimulationApi, StepAdvance};
pub use crate::sim::nailgun::{fire_interval_ticks, validate_aim, Nailgun, NailgunError};
use crate::sim::pickup::HealthPickup;
use crate::sim::projectile::{ProjectileConfig, ProjectileSystem};
use crate::sim::weapon_path::FiringSnapshot;

/// Authoritative fixed-timestep simulation for any number of sphere players.
///
/// Players are stored in a [`BTreeMap`] so both update order and snapshots are
/// deterministic and sorted by ascending [`PlayerId`]. Held input persists
/// until replaced; neutral input does not damp momentum.
///
/// The simulation also owns the nailgun subsystem: per-player firing cadence
/// ([`Nailgun`]) and the active projectile set ([`ProjectileSystem`]).
#[derive(Clone, Debug)]
pub struct Simulation {
    config: SimulationConfig,
    tick: u64,
    players: BTreeMap<PlayerId, PlayerRecord>,
    next_spawn_ordinal: u64,
    pickups: BTreeMap<u64, HealthPickup>,
    next_pickup_id: u64,
    pickup_timer: u64,
    nailguns: BTreeMap<PlayerId, Nailgun>,
    projectiles: ProjectileSystem,
    nailgun_fire_interval_ticks: u64,
    pending_damage_events: Vec<DamageEvent>,
    pending_death_events: Vec<DeathEvent>,
    pending_respawn_events: Vec<RespawnEvent>,
    pending_projectile_spawns: Vec<ProjectileState>,
    next_damage_event_id: u64,
}

#[derive(Clone, Debug)]
pub(crate) struct PlayerRecord {
    state: PlayerState,
    held_input: InputState,
    held_jump: bool,
}

impl Simulation {
    /// Creates an empty simulation at tick zero.
    pub fn new(config: SimulationConfig) -> Self {
        let timestep = config.timestep_seconds;
        let nailgun_fire_interval_ticks = crate::sim::nailgun::fire_interval_ticks(timestep);
        let mut projectiles = ProjectileSystem::new(ProjectileConfig::default());
        projectiles.set_obstacles(config.obstacles.clone());
        Self {
            config,
            tick: 0,
            players: BTreeMap::new(),
            next_spawn_ordinal: 0,
            pickups: BTreeMap::new(),
            next_pickup_id: 0,
            pickup_timer: 0,
            nailguns: BTreeMap::new(),
            projectiles,
            nailgun_fire_interval_ticks,
            pending_damage_events: Vec::new(),
            pending_death_events: Vec::new(),
            pending_respawn_events: Vec::new(),
            pending_projectile_spawns: Vec::new(),
            next_damage_event_id: 1,
        }
    }

    /// Returns the active immutable configuration.
    pub fn config(&self) -> &SimulationConfig {
        &self.config
    }

    /// Adds a player at the next deterministic spawn point.
    pub fn add_player(&mut self, id: PlayerId) -> Result<(), SimulationError> {
        if self.players.contains_key(&id) {
            return Err(SimulationError::PlayerAlreadyExists(id));
        }

        let spawn = spawn::spawn_for(self.next_spawn_ordinal, &self.config);
        self.next_spawn_ordinal = self.next_spawn_ordinal.wrapping_add(1);
        let player_number = self.next_spawn_ordinal; // 1-based join order
        self.players.insert(
            id,
            PlayerRecord {
                state: PlayerState {
                    id,
                    name: format!("PLAYER{}", player_number),
                    position: spawn.position,
                    velocity: spawn.velocity,
                    lifecycle: LifecycleState::Active,
                    health: crate::game_contract::DEFAULT_HEALTH,
                    score: 0,
                    last_input_sequence: None,
                    sleeping_start_tick: None,
                    grounded: false,
                    jump_ready: true,
                },
                held_input: InputState::NEUTRAL,
                held_jump: false,
            },
        );
        self.nailguns
            .insert(id, Nailgun::new(self.nailgun_fire_interval_ticks));
        Ok(())
    }

    /// Removes a player and all of its per-player simulation state.
    pub fn remove_player(&mut self, id: PlayerId) -> Result<(), SimulationError> {
        self.players
            .remove(&id)
            .map(|_| ())
            .ok_or(SimulationError::PlayerNotFound(id))?;
        self.nailguns.remove(&id);
        Ok(())
    }

    /// Accepts a strictly newer input sequence and stores it as held input.
    pub fn set_input(&mut self, command: InputCommand) -> Result<(), SimulationError> {
        let player = self
            .players
            .get_mut(&command.player_id)
            .ok_or(SimulationError::PlayerNotFound(command.player_id))?;

        validate_input(command.state)?;

        let last = player.state.last_input_sequence;
        let stale = command.sequence == 0
            || last.is_some_and(|last_sequence| command.sequence <= last_sequence);
        if stale {
            return Err(SimulationError::StaleInput {
                last,
                received: command.sequence,
            });
        }

        player.state.last_input_sequence = Some(command.sequence);

        // Jump release re-arms jump_ready so the player can jump again once
        // grounded. Holding jump=true does not re-arm on its own.
        if !command.jump {
            player.state.jump_ready = true;
        }
        player.held_input = command.state;
        player.held_jump = command.jump;
        Ok(())
    }

    /// Advances the simulation by exactly one configured fixed timestep.
    pub fn step(&mut self) {
        let timestep = self.config.timestep_seconds;
        let movement = self.config.movement;
        let arena = self.config.arena; // Clone (Copy type) to allow mutable borrows later

        for player in self.players.values_mut() {
            // 1. Jump input: one jump per press, only when grounded && jump_ready.
            //    held_jump is consumed after the jump so holding SPACE does not repeat.
            if player.held_jump && player.state.grounded && player.state.jump_ready {
                player.state.velocity.y = movement.jump_velocity;
                player.state.grounded = false;
                player.state.jump_ready = false;
                player.held_jump = false;
            }

            // 2. World-space steering (reduced by air_control when airborne).
            motion::apply_steering(&mut player.state, player.held_input, &movement, timestep);

            // 3. Ground friction: stops the player when grounded with no input.
            motion::apply_ground_friction(
                &mut player.state,
                player.held_input,
                &movement,
                timestep,
            );

            // 4. Gravity.
            motion::apply_gravity(&mut player.state, &movement, timestep);

            // 5. Semi-implicit Euler integration of position.
            motion::integrate(&mut player.state, timestep);

            // 6. Arena contact resolution: floor stops + grounded, ceiling stops,
            //    walls reflect with restitution.
            collision::resolve_arena_contacts(&mut player.state, &arena, &movement);

            // 7. Obstacle contact resolution: solid cover blocks.
            collision::resolve_player_obstacles(
                &mut player.state,
                &self.config.obstacles,
                arena.player_radius,
            );

            // 8. Clamp horizontal speed to max_walk_speed (no minimum; can stop).
            motion::clamp_horizontal_speed(&mut player.state, &movement);
        }

        // 9. Resolve player-player overlap so models cannot occupy the same
        // horizontal space. A final obstacle/arena pass keeps everyone in
        // bounds and out of cover.
        self.resolve_player_collisions(&arena);
        for player in self.players.values_mut() {
            if player.state.lifecycle == LifecycleState::Active {
                collision::resolve_player_obstacles(
                    &mut player.state,
                    &self.config.obstacles,
                    arena.player_radius,
                );
                collision::resolve_arena_contacts(&mut player.state, &arena, &movement);
            }
        }

        self.tick = self.tick.wrapping_add(1);

        // Players who died this tick transition to Sleeping. Sleeping players
        // whose maximum sleeping duration has elapsed auto-respawn.
        let respawn_events = self.process_lifecycle(self.tick);
        self.pending_respawn_events.extend(respawn_events);

        // Health pickup spawning, collection and despawn.
        self.update_pickups(self.tick);

        let current_tick = self.tick;

        // Advance server-authoritative projectiles and apply any damage they
        // dealt this tick to the authoritative player state.
        let hits = self.projectiles.step(
            &self.players,
            &self.config.hitbox,
            &arena,
            current_tick,
            timestep,
        );
        for hit in hits {
            let mut death_event = None;
            if let Some(record) = self.players.get_mut(&hit.target_id) {
                record.state.health = record.state.health.saturating_sub(hit.damage).max(0);
                self.pending_damage_events.push(DamageEvent {
                    event_id: self.next_damage_event_id,
                    attacker_id: hit.attacker_id,
                    target_id: hit.target_id,
                    damage: hit.damage,
                    remaining_health: record.state.health,
                    knockback: crate::game_contract::Vec3::ZERO,
                    server_tick: current_tick,
                    hit_location: hit.hit_location,
                });
                self.next_damage_event_id = self.next_damage_event_id.saturating_add(1);
                if record.state.health <= 0 {
                    if record.state.lifecycle != LifecycleState::Dead {
                        lifecycle::mark_dead(&mut record.state);
                        death_event = Some(DeathEvent {
                            player_id: hit.target_id,
                            server_tick: current_tick,
                        });
                    }
                    // Award kill point to the attacker if the target died.
                    if let Some(attacker) = self.players.get_mut(&hit.attacker_id) {
                        attacker.state.score += 1;
                    }
                }
            }
            if let Some(event) = death_event {
                self.pending_death_events.push(event);
            }
        }
    }

    /// Resolves horizontal overlap between active players using deterministic
    /// pairwise positional correction. Vertical separation is intentionally
    /// ignored so jumping over another player remains possible.
    fn resolve_player_collisions(&mut self, arena: &ArenaConfig) {
        let min_distance = arena.player_radius.max(0.0) * 2.0;
        if min_distance <= 0.0 {
            return;
        }
        let ids: Vec<PlayerId> = self.players.keys().copied().collect();
        for _ in 0..4 {
            let mut corrections: Vec<(PlayerId, f32, f32)> = Vec::new();
            for (index, first_id) in ids.iter().enumerate() {
                for second_id in ids.iter().skip(index + 1) {
                    let Some(first) = self.players.get(first_id) else {
                        continue;
                    };
                    let Some(second) = self.players.get(second_id) else {
                        continue;
                    };
                    if first.state.lifecycle != LifecycleState::Active
                        || second.state.lifecycle != LifecycleState::Active
                    {
                        continue;
                    }
                    let dx = second.state.position.x - first.state.position.x;
                    let dz = second.state.position.z - first.state.position.z;
                    let distance_squared = dx * dx + dz * dz;
                    if distance_squared >= min_distance * min_distance {
                        continue;
                    }
                    let (nx, nz, overlap) = if distance_squared > 1.0e-8 {
                        let distance = distance_squared.sqrt();
                        (dx / distance, dz / distance, min_distance - distance)
                    } else {
                        (1.0, 0.0, min_distance)
                    };
                    corrections.push((*first_id, -nx * overlap * 0.5, -nz * overlap * 0.5));
                    corrections.push((*second_id, nx * overlap * 0.5, nz * overlap * 0.5));
                }
            }
            if corrections.is_empty() {
                break;
            }
            for (id, correction_x, correction_z) in corrections {
                if let Some(player) = self.players.get_mut(&id) {
                    player.state.position.x += correction_x;
                    player.state.position.z += correction_z;
                }
            }
        }
    }

    /// Accumulates elapsed real time and runs only whole fixed steps.
    ///
    /// The variable elapsed value is consumed by the accumulator; physics always
    /// advances by exactly [`SimulationConfig::timestep_seconds`] per step. The
    /// returned value reports bounded catch-up and any dropped-step overrun,
    /// which is also retained in `accumulator` counters.
    pub fn advance_fixed_steps(
        &mut self,
        accumulator: &mut FixedStepAccumulator,
        elapsed_seconds: f64,
    ) -> StepAdvance {
        let advance = accumulator.advance(elapsed_seconds);
        for _ in 0..advance.steps {
            self.step();
        }
        advance
    }

    /// Returns the current fixed-step tick.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Returns a player by ID.
    pub fn player(&self, id: PlayerId) -> Option<&PlayerState> {
        self.players.get(&id).map(|player| &player.state)
    }

    /// Returns a mutable player state by ID.
    pub fn player_mut(&mut self, id: PlayerId) -> Option<&mut PlayerState> {
        self.players.get_mut(&id).map(|player| &mut player.state)
    }

    /// Returns all active players sorted by ascending ID at the current tick.
    pub fn snapshot(&self) -> SimulationSnapshot {
        SimulationSnapshot {
            tick: self.tick,
            players: self
                .players
                .values()
                .map(|player| player.state.clone())
                .collect(),
        }
    }

    /// Applies `damage` to `target`, reducing health and detecting death.
    /// Returns a [`DeathEvent`] when the player was killed; the player is
    /// transitioned to Dead and will respawn on the next tick.
    pub fn apply_damage(
        &mut self,
        target: PlayerId,
        damage: i32,
        tick: u64,
    ) -> Result<Option<DeathEvent>, SimulationError> {
        let player = self
            .players
            .get_mut(&target)
            .ok_or(SimulationError::PlayerNotFound(target))?;

        if player.state.lifecycle == LifecycleState::Dead {
            return Ok(None);
        }

        let outcome = damage::apply_damage(&mut player.state, damage);
        if outcome.killed {
            lifecycle::mark_dead(&mut player.state);
            return Ok(Some(DeathEvent {
                player_id: target,
                server_tick: tick,
            }));
        }
        Ok(None)
    }

    /// Fires the railgun for `player_id` with the given aim direction at the
    /// given tick and sequence. Returns a [`ShotResult`] indicating whether
    /// the shot hit, the target if any, and the server tick. Rejects if the
    /// railgun is on cooldown or the player doesn't exist.
    pub fn fire_railgun(
        &mut self,
        player_id: PlayerId,
        aim_direction: Vec3,
        sequence: u64,
        current_tick: u64,
    ) -> Result<ShotResult, SimulationError> {
        let player = self
            .players
            .get(&player_id)
            .ok_or(SimulationError::PlayerNotFound(player_id))?;
        if player.state.lifecycle != LifecycleState::Active {
            return Err(SimulationError::PlayerNotActive(player_id));
        }
        let firing = FiringSnapshot::capture(player.state.position, aim_direction)
            .ok_or(crate::sim::nailgun::NailgunError::InvalidAim)?;
        Ok(ShotResult {
            sequence,
            shooter_id: player_id,
            weapon_id: crate::game_contract::WeaponId::Railgun,
            origin: firing.origin,
            end: firing.point_at(100.0),
            hit: false,
            target_id: None,
            server_tick: current_tick,
        })
    }

    /// Fires the nailgun for `player_id` with the given aim direction at the
    /// given tick and sequence. Returns a [`ShotResult`] indicating whether
    /// the shot hit and any targets hit. Returns [`SimulationError`] if the
    /// player doesn't exist or is on cooldown.
    pub fn fire_nailgun(
        &mut self,
        player_id: PlayerId,
        aim_direction: Vec3,
        sequence: u64,
        current_tick: u64,
    ) -> Result<ShotResult, SimulationError> {
        let player = self
            .players
            .get(&player_id)
            .ok_or(SimulationError::PlayerNotFound(player_id))?;
        if player.state.lifecycle != LifecycleState::Active {
            return Err(SimulationError::PlayerNotActive(player_id));
        }

        let nailgun = self
            .nailguns
            .get_mut(&player_id)
            .ok_or(SimulationError::PlayerNotFound(player_id))?;
        nailgun.can_fire(current_tick)?;

        let firing = FiringSnapshot::capture(player.state.position, aim_direction)
            .ok_or(crate::sim::nailgun::NailgunError::InvalidAim)?;
        nailgun.record_fire(current_tick);
        let origin = firing.origin;
        let aim = firing.direction;
        let projectile_id = self
            .projectiles
            .spawn_from_snapshot(&firing, player_id, current_tick);
        let velocity = self
            .projectiles
            .projectiles()
            .last()
            .map(|projectile| projectile.velocity)
            .unwrap_or(Vec3::ZERO);
        self.pending_projectile_spawns.push(ProjectileState {
            projectile_id,
            owner_id: player_id,
            position: origin,
            velocity,
            weapon_id: crate::game_contract::WeaponId::Nailgun,
        });

        Ok(ShotResult {
            sequence,
            shooter_id: player_id,
            weapon_id: crate::game_contract::WeaponId::Nailgun,
            origin,
            end: Vec3 {
                x: origin.x + aim.x * 100.0,
                y: origin.y + aim.y * 100.0,
                z: origin.z + aim.z * 100.0,
            },
            hit: false,
            target_id: None,
            server_tick: current_tick,
        })
    }

    /// Drains and returns all pending damage events accumulated during the
    /// most recent [`step`].
    pub fn take_damage_events(&mut self) -> Vec<DamageEvent> {
        std::mem::take(&mut self.pending_damage_events)
    }

    /// Drains projectile spawn events produced by nailgun fire.
    pub fn take_projectile_spawns(&mut self) -> Vec<ProjectileState> {
        std::mem::take(&mut self.pending_projectile_spawns)
    }

    /// Drains death events produced by combat damage.
    pub fn take_death_events(&mut self) -> Vec<DeathEvent> {
        std::mem::take(&mut self.pending_death_events)
    }

    /// Drains respawn events produced by the lifecycle step.
    pub fn take_respawn_events(&mut self) -> Vec<RespawnEvent> {
        std::mem::take(&mut self.pending_respawn_events)
    }

    /// Processes the player lifecycle at the end of each tick:
    ///
    /// - Dead players transition to `Sleeping`, recording `sleeping_start_tick`.
    /// - Sleeping players whose maximum sleeping duration (`SLEEPING_MAX_MS`)
    ///   has elapsed auto-respawn at a valid spawn point.
    ///
    /// Returns any respawn events. Called at the end of each tick.
    pub fn process_lifecycle(&mut self, tick: u64) -> Vec<RespawnEvent> {
        let sleeping_ticks = crate::game_contract::SLEEPING_MAX_MS
            * u64::from(crate::game_contract::DEFAULT_TICK_RATE_HZ)
            / 1000;

        // Dead -> Sleeping: mark all dead players as sleeping this tick.
        let dead: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, record)| record.state.lifecycle == LifecycleState::Dead)
            .map(|(id, _)| *id)
            .collect();
        for id in dead {
            if let Some(player) = self.players.get_mut(&id) {
                player.state.lifecycle = LifecycleState::Sleeping;
                player.state.sleeping_start_tick = Some(tick);
            }
        }

        // Sleeping -> auto-respawn after the maximum sleeping duration.
        let ready: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|(_, record)| {
                record.state.lifecycle == LifecycleState::Sleeping
                    && record
                        .state
                        .sleeping_start_tick
                        .is_some_and(|start| tick.saturating_sub(start) >= sleeping_ticks)
            })
            .map(|(id, _)| *id)
            .collect();

        ready
            .into_iter()
            .filter_map(|id| self.respawn_player(id, tick).ok())
            .collect()
    }

    /// Respawns a dead or sleeping player at the next valid spawn point with
    /// exactly [`DEFAULT_HEALTH`](crate::game_contract::DEFAULT_HEALTH).
    /// Returns a [`RespawnEvent`].
    pub fn respawn_player(
        &mut self,
        id: PlayerId,
        tick: u64,
    ) -> Result<RespawnEvent, SimulationError> {
        let player = self
            .players
            .get_mut(&id)
            .ok_or(SimulationError::PlayerNotFound(id))?;

        if player.state.lifecycle != LifecycleState::Dead
            && player.state.lifecycle != LifecycleState::Sleeping
        {
            return Err(SimulationError::PlayerNotFound(id));
        }

        let spawn = lifecycle::spawn_for_player(self.next_spawn_ordinal, &self.config);
        self.next_spawn_ordinal = self.next_spawn_ordinal.wrapping_add(1);
        lifecycle::respawn(&mut player.state, &spawn);

        Ok(RespawnEvent {
            player_id: id,
            server_tick: tick,
        })
    }

    /// Runs health pickup spawning, collection and despawn for this tick,
    /// returning collection events. Called at the end of each tick.
    pub fn update_pickups(&mut self, tick: u64) -> Vec<PickupEvent> {
        let mut events = Vec::new();

        // Spawn a new pickup when the interval elapses and we are under the cap.
        self.pickup_timer = self.pickup_timer.saturating_add(1);
        if self.pickup_timer >= pickup::SPAWN_INTERVAL_TICKS
            && (self.pickups.len() as u64) < pickup::MAX_PICKUPS
        {
            self.pickup_timer = 0;
            let id = self.next_pickup_id;
            self.next_pickup_id = self.next_pickup_id.wrapping_add(1);
            let seed = id.wrapping_mul(31).wrapping_add(tick);
            let mut rng = pickup::SimpleRng::new(seed);
            let pickup = pickup::spawn_pickup(&mut rng, id, tick, &self.config);
            self.pickups.insert(id, pickup);
        }

        // Find collections: overlapping, not-yet-collected, not-expired pickups.
        let player_radius = self.config.arena.player_radius;
        let mut collections: Vec<(u64, PlayerId)> = Vec::new();
        for (pickup_id, pickup) in &self.pickups {
            if pickup.collected || pickup::is_expired(pickup, tick) {
                continue;
            }
            for player in self.players.values() {
                if player.state.lifecycle == LifecycleState::Dead {
                    continue;
                }
                if pickup::player_in_range(&player.state, pickup, player_radius) {
                    collections.push((*pickup_id, player.state.id));
                    break;
                }
            }
        }

        // Apply collections (heal +1 HP, no cap).
        for (pickup_id, player_id) in &collections {
            let pickup = match self.pickups.get_mut(pickup_id) {
                Some(pickup) => pickup,
                None => continue,
            };
            let player = match self.players.get_mut(player_id) {
                Some(player) => &mut player.state,
                None => continue,
            };
            if pickup.collected {
                continue;
            }
            if let Some(event) = pickup::try_collect(pickup, *player_id, player, tick) {
                events.push(event);
            }
        }

        // Despawn collected or expired pickups.
        let mut to_remove = Vec::new();
        for (id, pickup) in &self.pickups {
            if pickup.collected || pickup::is_expired(pickup, tick) {
                to_remove.push(*id);
            }
        }
        for id in to_remove {
            self.pickups.remove(&id);
        }

        events
    }

    /// Returns a health pickup by ID, if present (collected or not).
    pub fn pickup(&self, id: u64) -> Option<&HealthPickup> {
        self.pickups.get(&id)
    }

    /// Returns all health pickups currently tracked by the simulation.
    pub fn pickups(&self) -> &BTreeMap<u64, HealthPickup> {
        &self.pickups
    }
}

impl SimulationApi for Simulation {
    fn new(config: SimulationConfig) -> Self {
        Simulation::new(config)
    }

    fn config(&self) -> &SimulationConfig {
        Simulation::config(self)
    }

    fn add_player(&mut self, id: PlayerId) -> Result<(), SimulationError> {
        Simulation::add_player(self, id)
    }

    fn remove_player(&mut self, id: PlayerId) -> Result<(), SimulationError> {
        Simulation::remove_player(self, id)
    }

    fn set_input(&mut self, command: InputCommand) -> Result<(), SimulationError> {
        Simulation::set_input(self, command)
    }

    fn step(&mut self) {
        Simulation::step(self);
    }

    fn tick(&self) -> u64 {
        Simulation::tick(self)
    }

    fn player(&self, id: PlayerId) -> Option<&PlayerState> {
        Simulation::player(self, id)
    }

    fn player_mut(&mut self, id: PlayerId) -> Option<&mut PlayerState> {
        Simulation::player_mut(self, id)
    }

    fn snapshot(&self) -> SimulationSnapshot {
        Simulation::snapshot(self)
    }

    fn respawn_player(&mut self, id: PlayerId, tick: u64) -> Result<RespawnEvent, SimulationError> {
        Simulation::respawn_player(self, id, tick)
    }

    fn take_projectile_spawns(&mut self) -> Vec<ProjectileState> {
        Simulation::take_projectile_spawns(self)
    }

    fn take_damage_events(&mut self) -> Vec<DamageEvent> {
        Simulation::take_damage_events(self)
    }

    fn take_death_events(&mut self) -> Vec<DeathEvent> {
        Simulation::take_death_events(self)
    }

    fn take_respawn_events(&mut self) -> Vec<RespawnEvent> {
        Simulation::take_respawn_events(self)
    }

    fn fire_nailgun(
        &mut self,
        player_id: PlayerId,
        aim_direction: Vec3,
        sequence: u64,
        tick: u64,
    ) -> Result<ShotResult, SimulationError> {
        Simulation::fire_nailgun(self, player_id, aim_direction, sequence, tick)
    }
}

fn validate_input(state: InputState) -> Result<(), SimulationError> {
    InputState::try_new(state.move_x(), state.move_z())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::{PlayerId, SimulationConfig};

    fn simulation_with_player() -> (Simulation, PlayerId) {
        let mut sim = Simulation::new(SimulationConfig::default());
        sim.add_player(PlayerId(1)).unwrap();
        (sim, PlayerId(1))
    }

    #[test]
    fn fired_nailgun_trajectory_is_independent_of_later_input_and_rotation() {
        let cases = [
            ("right", 1.0, 0.0),
            ("left", -1.0, 0.0),
            ("forward", 0.0, -1.0),
            ("backward", 0.0, 1.0),
            ("forward-right", 0.7, -0.7),
            ("forward-left", -0.7, -0.7),
        ];

        for (name, move_x, move_z) in cases {
            let (mut moving, id) = simulation_with_player();
            let (mut control, control_id) = simulation_with_player();
            for sim in [&mut moving, &mut control] {
                let player = sim.players.get_mut(&id).unwrap();
                player.state.position = Vec3::new(0.0, 0.75, 0.0);
                player.state.velocity = Vec3::ZERO;
            }

            moving
                .fire_nailgun(id, Vec3::new(0.0, 0.0, -1.0), 1, 1)
                .unwrap();
            control
                .fire_nailgun(control_id, Vec3::new(0.0, 0.0, -1.0), 1, 1)
                .unwrap();

            for tick in 2..=46 {
                let moving_input = InputState::try_new(move_x, move_z)
                    .unwrap()
                    .with_aim_yaw(tick as f32 * 0.1);
                moving
                    .set_input(InputCommand {
                        player_id: id,
                        sequence: tick,
                        state: moving_input,
                        jump: false,
                    })
                    .unwrap();
                if tick == 2 {
                    control
                        .set_input(InputCommand {
                            player_id: control_id,
                            sequence: tick,
                            state: InputState::NEUTRAL,
                            jump: false,
                        })
                        .unwrap();
                }

                moving.step();
                control.step();

                let moving_projectile = moving.projectiles.projectiles()[0];
                let control_projectile = control.projectiles.projectiles()[0];
                assert_eq!(
                    moving_projectile.position, control_projectile.position,
                    "{name}: world position changed at tick {tick}"
                );
                assert_eq!(
                    moving_projectile.velocity, control_projectile.velocity,
                    "{name}: world velocity changed at tick {tick}"
                );
            }
        }
    }

    #[test]
    fn dead_player_transitions_to_sleeping_after_death_tick() {
        let (mut sim, id) = simulation_with_player();
        sim.apply_damage(id, 100, 0).unwrap();
        assert_eq!(sim.player(id).unwrap().lifecycle, LifecycleState::Dead);
        // End of tick: dead -> sleeping.
        sim.process_lifecycle(0);
        assert_eq!(sim.player(id).unwrap().lifecycle, LifecycleState::Sleeping);
        assert!(sim.player(id).unwrap().sleeping_start_tick.is_some());
    }

    #[test]
    fn sleeping_player_auto_respawns_after_max_sleeping_duration() {
        let (mut sim, id) = simulation_with_player();
        sim.apply_damage(id, 100, 0).unwrap();
        sim.process_lifecycle(0);
        assert_eq!(sim.player(id).unwrap().lifecycle, LifecycleState::Sleeping);

        // Not yet ready to respawn (less than SLEEPING_TICKS elapsed).
        let events_before = sim.process_lifecycle(1);
        assert!(events_before.is_empty());
        assert_eq!(sim.player(id).unwrap().lifecycle, LifecycleState::Sleeping);

        // Advance past the maximum sleeping duration: auto-respawn.
        let sleeping_ticks = crate::game_contract::SLEEPING_MAX_MS
            * u64::from(crate::game_contract::DEFAULT_TICK_RATE_HZ)
            / 1000;
        let events_after = sim.process_lifecycle(sleeping_ticks);
        assert_eq!(events_after.len(), 1);
        assert_eq!(events_after[0].player_id, id);
        assert_eq!(sim.player(id).unwrap().lifecycle, LifecycleState::Active);
        assert_eq!(
            sim.player(id).unwrap().health,
            crate::game_contract::DEFAULT_HEALTH
        );
    }

    #[test]
    fn respawn_player_accepts_sleeping() {
        let (mut sim, id) = simulation_with_player();
        sim.apply_damage(id, 100, 0).unwrap();
        sim.process_lifecycle(0);
        assert_eq!(sim.player(id).unwrap().lifecycle, LifecycleState::Sleeping);

        let event = sim.respawn_player(id, 10).unwrap();
        assert_eq!(event.player_id, id);
        assert_eq!(sim.player(id).unwrap().lifecycle, LifecycleState::Active);
    }

    #[test]
    fn respawn_player_rejects_active_player() {
        let (mut sim, id) = simulation_with_player();
        // Player is active, not dead or sleeping.
        let result = sim.respawn_player(id, 0);
        assert!(result.is_err());
    }
}
