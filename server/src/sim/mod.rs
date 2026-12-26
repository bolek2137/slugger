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
//! - [`nailgun`]: per-player firing cadence (4 shots/second) and aim
//!   validation.
//! - [`projectile`]: server-authoritative physical nailgun projectiles
//!   (movement, lifetime, collision, damage).
//! - [`constants`]: centralized gameplay tuning values for weapons and
//!   projectiles.
//!
//! All distances are metres, times are seconds, and world space is
//! right-handed with +Y up (see `shared/protocol/PHASE1.md`).

mod collision;
mod constants;
mod motion;
mod nailgun;
mod projectile;
mod spawn;

use std::collections::BTreeMap;

pub use self::constants::*;
pub use self::nailgun::{fire_interval_ticks, validate_aim, Nailgun, NailgunError};
pub use self::projectile::{Projectile, ProjectileConfig, ProjectileHit, ProjectileSystem};
use crate::game_contract::{
    DamageEvent, InputCommand, InputState, LifecycleState, PlayerId, PlayerState, ShotResult,
    SimulationConfig, SimulationError, SimulationSnapshot, Vec3,
};
pub use crate::game_contract::{FixedStepAccumulator, SimulationApi, StepAdvance};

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
    nailguns: BTreeMap<PlayerId, Nailgun>,
    projectiles: ProjectileSystem,
    nailgun_fire_interval_ticks: u64,
    pending_damage_events: Vec<DamageEvent>,
    next_damage_event_id: u64,
}

#[derive(Clone, Debug)]
pub(crate) struct PlayerRecord {
    state: PlayerState,
    held_input: InputState,
    spawn_heading: crate::game_contract::Vec3,
}

impl Simulation {
    /// Creates an empty simulation at tick zero.
    pub fn new(config: SimulationConfig) -> Self {
        let timestep = config.timestep_seconds;
        let nailgun_fire_interval_ticks = crate::sim::nailgun::fire_interval_ticks(timestep);
        Self {
            config,
            tick: 0,
            players: BTreeMap::new(),
            next_spawn_ordinal: 0,
            nailguns: BTreeMap::new(),
            projectiles: ProjectileSystem::new(ProjectileConfig::default()),
            nailgun_fire_interval_ticks,
            pending_damage_events: Vec::new(),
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
        self.players.insert(
            id,
            PlayerRecord {
                state: PlayerState {
                    id,
                    position: spawn.position,
                    velocity: spawn.velocity,
                    lifecycle: LifecycleState::Active,
                    health: crate::game_contract::DEFAULT_HEALTH,
                    last_input_sequence: None,
                },
                held_input: InputState::NEUTRAL,
                spawn_heading: spawn.heading,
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
        player.held_input = command.state;
        Ok(())
    }

    /// Advances the simulation by exactly one configured fixed timestep.
    pub fn step(&mut self) {
        let timestep = self.config.timestep_seconds;
        let movement = self.config.movement;
        let arena = &self.config.arena;

        for player in self.players.values_mut() {
            motion::apply_steering_and_gravity(
                &mut player.state,
                player.held_input,
                &movement,
                timestep,
            );
            motion::integrate(&mut player.state, timestep);
            collision::resolve_arena_contacts(&mut player.state, arena, &movement);
            motion::clamp_horizontal_speed(&mut player.state, &movement, player.spawn_heading);
        }

        self.tick = self.tick.wrapping_add(1);
        let current_tick = self.tick;

        // Advance server-authoritative projectiles and apply any damage they
        // dealt this tick to the authoritative player state.
        let hits = self
            .projectiles
            .step(&self.players, arena, current_tick, timestep);
        self.pending_damage_events.clear();
        for hit in hits {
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
                });
                self.next_damage_event_id = self.next_damage_event_id.saturating_add(1);
            }
        }
    }

    /// Fires a nailgun shot on behalf of `player_id` at `current_tick`.
    ///
    /// Enforces the per-player cadence limit, validates the aim direction,
    /// spawns a server-authoritative projectile and returns a [`ShotResult`].
    /// The shot is rejected with [`NailgunError`] when the player is unknown,
    /// unselected, or on cooldown.
    pub fn fire_nailgun(
        &mut self,
        player_id: PlayerId,
        aim_direction: Vec3,
        sequence: u64,
        current_tick: u64,
    ) -> Result<ShotResult, NailgunError> {
        let nailgun = self
            .nailguns
            .get_mut(&player_id)
            .ok_or(NailgunError::PlayerNotFound)?;
        nailgun.can_fire(current_tick)?;
        let direction = validate_aim(aim_direction)?;
        let player = self
            .players
            .get(&player_id)
            .ok_or(NailgunError::PlayerNotFound)?;
        let origin = player.state.position;
        nailgun.record_fire(current_tick);
        self.projectiles
            .spawn(origin, direction, player_id, current_tick);
        Ok(ShotResult {
            sequence,
            hit: false,
            target_id: None,
            server_tick: current_tick,
        })
    }

    /// Drains and returns the authoritative damage events produced by the
    /// most recent [`step`], if any.
    pub fn take_damage_events(&mut self) -> Vec<DamageEvent> {
        std::mem::take(&mut self.pending_damage_events)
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
}

impl SimulationApi for Simulation {
    fn new(config: SimulationConfig) -> Self {
        Simulation::new(config)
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

    fn snapshot(&self) -> SimulationSnapshot {
        Simulation::snapshot(self)
    }
}

fn validate_input(state: InputState) -> Result<(), SimulationError> {
    InputState::try_new(state.move_x(), state.move_z())?;
    Ok(())
}
