//! Fixed-tick world owner. No transport types live here.

use crate::game_contract::{
    FireCommand, FixedStepAccumulator, InputCommand, PlayerId, SimulationApi, SimulationConfig,
    SimulationError, Vec3, WeaponId, WeaponState, DEFAULT_WEAPON_STATE,
};
use crate::network::combat::FireCommandDedup;
use crate::protocol::{
    DamageEventMessage, DeathEventMessage, PlayerJoinedMessage, PlayerLeftMessage,
    PlayerSnapshotMessage, ProjectileSpawnMessage, RespawnEventMessage, ServerMessage,
    ShotResultMessage, WorldSnapshotMessage,
};
use crate::sim::constants::PLAYER_EYE_HEIGHT_M;
use crate::sim::hitbox::compute_player_hitboxes;
use crate::sim::railgun::{Railgun, RailgunError};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::time::{self, MissedTickBehavior};
use tracing::{debug, warn};

/// Reserved ID for the optional server-managed practice target. Network
/// sessions allocate IDs from 1 upward, so this cannot collide with a client.
pub(crate) const PRACTICE_BOT_ID: PlayerId = PlayerId(0);
const PRACTICE_BOT_NAME: &str = "BOT";

#[derive(Clone, Debug)]
pub(crate) enum BroadcastMessage {
    Event(Arc<str>),
    #[allow(dead_code)]
    Snapshot {
        json: Arc<str>,
        server_tick: u64,
        snapshot_sequence: u64,
    },
}

impl BroadcastMessage {
    pub(crate) fn json(&self) -> &Arc<str> {
        match self {
            Self::Event(json) | Self::Snapshot { json, .. } => json,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct RegisterResponse {
    pub player_id: PlayerId,
    pub server_tick: u64,
}

pub(crate) enum WorldCommand {
    Register {
        response: oneshot::Sender<Result<RegisterResponse, SimulationError>>,
    },
    Input {
        command: InputCommand,
        response: oneshot::Sender<Result<(), SimulationError>>,
    },
    Disconnect {
        player_id: PlayerId,
    },
    WeaponSelection {
        player_id: PlayerId,
        weapon_id: WeaponId,
        response: oneshot::Sender<Result<(), SimulationError>>,
    },
    WakeCommand {
        player_id: PlayerId,
        sequence: u64,
        response: oneshot::Sender<Result<(), SimulationError>>,
    },
    FireCommand {
        player_id: PlayerId,
        sequence: u64,
        weapon_id: WeaponId,
        aim_direction: Vec3,
        view_tick: u64,
        response: oneshot::Sender<Result<(), SimulationError>>,
    },
}

pub(crate) struct WorldConfig {
    pub tick_rate_hz: u32,
    pub snapshot_rate_hz: u32,
    pub max_catch_up_steps: u32,
    pub simulation: SimulationConfig,
    pub practice_bot: bool,
}

struct World<S> {
    simulation: S,
    next_player_id: u64,
    sessions: HashMap<PlayerId, ()>,
    snapshot_sequence: u64,
    last_snapshot_tick: Option<u64>,
    fire_dedup: FireCommandDedup,
    wake_dedup: HashMap<PlayerId, u64>,
    weapon_states: HashMap<PlayerId, WeaponState>,
    railgun: Railgun,
    practice_bot: bool,
    facing_yaws: HashMap<PlayerId, f32>,
}

impl<S: SimulationApi> World<S> {
    fn new(simulation: S, practice_bot: bool) -> Self {
        let mut world = Self {
            simulation,
            next_player_id: 1,
            sessions: HashMap::new(),
            snapshot_sequence: 0,
            last_snapshot_tick: None,
            fire_dedup: FireCommandDedup::new(),
            wake_dedup: HashMap::new(),
            weapon_states: HashMap::new(),
            railgun: Railgun::with_defaults(),
            practice_bot,
            facing_yaws: HashMap::new(),
        };
        if practice_bot {
            world.add_practice_bot();
        }
        world
    }

    /// Adds a server-owned target using the normal simulation player,
    /// hitboxes, damage and respawn lifecycle. It has no network session.
    fn add_practice_bot(&mut self) {
        if self.simulation.add_player(PRACTICE_BOT_ID).is_err() {
            return;
        }
        let floor_y = self.simulation.config().arena.player_radius;
        if let Some(bot) = self.simulation.player_mut(PRACTICE_BOT_ID) {
            bot.name = PRACTICE_BOT_NAME.to_owned();
            bot.position.y = floor_y;
            bot.velocity = Vec3::ZERO;
            bot.grounded = true;
        }
        self.facing_yaws.insert(PRACTICE_BOT_ID, 0.0);
        debug!(player_id = PRACTICE_BOT_ID.0, "practice bot joined");
    }

    /// Keeps the practice target available for solo play. Once two human
    /// sessions are present the bot leaves, and it returns if the server drops
    /// back to one human.
    fn sync_practice_bot(&mut self, broadcast_tx: &broadcast::Sender<BroadcastMessage>) {
        if !self.practice_bot {
            return;
        }
        let present = self.simulation.player(PRACTICE_BOT_ID).is_some();
        let should_be_present = self.sessions.len() < 2;
        if should_be_present && !present {
            self.add_practice_bot();
            let message = ServerMessage::PlayerJoined(PlayerJoinedMessage {
                player_id: PRACTICE_BOT_ID.0,
                server_tick: self.simulation.tick(),
            });
            broadcast_event(broadcast_tx, &message);
        } else if !should_be_present
            && present
            && self.simulation.remove_player(PRACTICE_BOT_ID).is_ok()
        {
            self.facing_yaws.remove(&PRACTICE_BOT_ID);
            let message = ServerMessage::PlayerLeft(PlayerLeftMessage {
                player_id: PRACTICE_BOT_ID.0,
                server_tick: self.simulation.tick(),
            });
            broadcast_event(broadcast_tx, &message);
            debug!(player_id = PRACTICE_BOT_ID.0, "practice bot left");
        }
    }

    /// Keeps the practice target predictable. The existing simulation
    /// lifecycle still owns death and respawn.
    fn maintain_practice_bot(&mut self) {
        if !self.practice_bot {
            return;
        }
        if let Some(bot) = self.simulation.player_mut(PRACTICE_BOT_ID) {
            if bot.lifecycle == crate::game_contract::LifecycleState::Active {
                bot.velocity = Vec3::ZERO;
            }
        }
        // Face the nearest human so the target reads as a character rather
        // than a statue. This is cosmetic; hitboxes are unchanged.
        let snapshot = self.simulation.snapshot();
        let Some(bot) = snapshot
            .players
            .iter()
            .find(|player| player.id == PRACTICE_BOT_ID)
        else {
            return;
        };
        let nearest = snapshot
            .players
            .iter()
            .filter(|player| {
                player.id != PRACTICE_BOT_ID
                    && player.lifecycle == crate::game_contract::LifecycleState::Active
            })
            .min_by(|a, b| {
                let da = (a.position.x - bot.position.x).powi(2)
                    + (a.position.z - bot.position.z).powi(2);
                let db = (b.position.x - bot.position.x).powi(2)
                    + (b.position.z - bot.position.z).powi(2);
                da.total_cmp(&db)
            });
        if let Some(target) = nearest {
            let dx = target.position.x - bot.position.x;
            let dz = target.position.z - bot.position.z;
            if dx * dx + dz * dz > 1.0e-4 {
                // Camera yaw convention: forward = [sin(yaw), -cos(yaw)].
                let model_yaw = (-dx).atan2(-dz);
                self.facing_yaws.insert(PRACTICE_BOT_ID, -model_yaw);
            }
        }
    }

    fn handle(
        &mut self,
        command: WorldCommand,
        broadcast_tx: &broadcast::Sender<BroadcastMessage>,
    ) {
        match command {
            WorldCommand::Register { response } => {
                let player_id = PlayerId(self.next_player_id);
                self.next_player_id = self.next_player_id.saturating_add(1);
                let result = self.simulation.add_player(player_id).map(|()| {
                    self.sessions.insert(player_id, ());
                    self.facing_yaws.insert(player_id, 0.0);
                    let mut ws = DEFAULT_WEAPON_STATE;
                    // Start initial railgun charge so first shot can fire after charge duration.
                    self.railgun.start_charge(&mut ws, self.simulation.tick());
                    self.weapon_states.insert(player_id, ws);
                    RegisterResponse {
                        player_id,
                        server_tick: self.simulation.tick(),
                    }
                });
                if let Ok(registered) = &result {
                    let message =
                        ServerMessage::PlayerJoined(crate::protocol::PlayerJoinedMessage {
                            player_id: registered.player_id.0,
                            server_tick: registered.server_tick,
                        });
                    broadcast_event(broadcast_tx, &message);
                    debug!(player_id = player_id.0, "player registered");
                }
                self.sync_practice_bot(broadcast_tx);
                let _ = response.send(result);
            }
            WorldCommand::Input { command, response } => {
                let player_id = command.player_id;
                let aim_yaw = command.state.aim_yaw();
                let result = self.simulation.set_input(command);
                if result.is_ok() {
                    self.facing_yaws.insert(player_id, aim_yaw);
                }
                let _ = response.send(result);
            }
            WorldCommand::Disconnect { player_id } => {
                if self.sessions.remove(&player_id).is_some() {
                    self.weapon_states.remove(&player_id);
                    self.facing_yaws.remove(&player_id);
                    match self.simulation.remove_player(player_id) {
                        Ok(()) => {
                            let message =
                                ServerMessage::PlayerLeft(crate::protocol::PlayerLeftMessage {
                                    player_id: player_id.0,
                                    server_tick: self.simulation.tick(),
                                });
                            broadcast_event(broadcast_tx, &message);
                            debug!(player_id = player_id.0, "player disconnected");
                        }
                        Err(error) => {
                            warn!(player_id = player_id.0, %error, "failed to remove player");
                        }
                    }
                    self.sync_practice_bot(broadcast_tx);
                }
            }
            WorldCommand::WeaponSelection {
                player_id,
                weapon_id,
                response,
            } => {
                let accepted = self.sessions.contains_key(&player_id);
                if accepted {
                    if let Some(state) = self.weapon_states.get_mut(&player_id) {
                        state.selected = weapon_id;
                        // Selecting a weapon clears in-progress railgun charge.
                        state.railgun_charge_start_tick = None;
                        // Re-arm railgun charge when selecting railgun.
                        if weapon_id == WeaponId::Railgun
                            && !self.railgun.is_in_recovery(state, self.simulation.tick())
                        {
                            self.railgun.start_charge(state, self.simulation.tick());
                        }
                    }
                    debug!(
                        player_id = player_id.0,
                        ?weapon_id,
                        "weapon selection accepted"
                    );
                }
                let _ = response.send(if accepted {
                    Ok(())
                } else {
                    Err(SimulationError::PlayerNotFound(player_id))
                });
            }
            WorldCommand::WakeCommand {
                player_id,
                sequence,
                response,
            } => {
                let tick = self.simulation.tick();
                let session_exists = self.sessions.contains_key(&player_id);
                let not_duplicate = self
                    .wake_dedup
                    .get(&player_id)
                    .is_none_or(|&last| sequence > last);

                let result = if session_exists && not_duplicate {
                    self.wake_dedup.insert(player_id, sequence);
                    match self.simulation.respawn_player(player_id, tick) {
                        Ok(event) => {
                            let message = ServerMessage::RespawnEvent(RespawnEventMessage {
                                player_id: event.player_id.0,
                                server_tick: event.server_tick,
                            });
                            broadcast_event(broadcast_tx, &message);
                            debug!(player_id = player_id.0, sequence, "wake command applied");
                            Ok(())
                        }
                        Err(error) => Err(error),
                    }
                } else {
                    Err(SimulationError::StaleInput {
                        last: Some(self.wake_dedup.get(&player_id).copied().unwrap_or(0)),
                        received: sequence,
                    })
                };
                let _ = response.send(result);
            }
            WorldCommand::FireCommand {
                player_id,
                sequence,
                weapon_id,
                aim_direction,
                view_tick,
                response,
            } => {
                let tick = self.simulation.tick();
                let session_exists = self.sessions.contains_key(&player_id);
                let duplicate = self.fire_dedup.is_duplicate(player_id, sequence);
                if !session_exists {
                    let _ = response.send(Err(SimulationError::PlayerNotFound(player_id)));
                    return;
                }
                if duplicate {
                    let last = self.fire_dedup.last_sequence(player_id);
                    let _ = response.send(Err(SimulationError::StaleInput {
                        last,
                        received: sequence,
                    }));
                    return;
                }

                // Mark sequence as seen before execution so replays are rejected.
                self.fire_dedup.record(player_id, sequence);

                let result = match weapon_id {
                    WeaponId::Railgun => {
                        let Some(weapon_state) = self.weapon_states.get_mut(&player_id) else {
                            let _ = response.send(Err(SimulationError::PlayerNotFound(player_id)));
                            return;
                        };
                        // Ensure selected weapon matches command.
                        weapon_state.selected = WeaponId::Railgun;

                        // Lazy charge start: first fire intent begins charging when not
                        // in recovery and no charge is in progress. This preserves the
                        // 2s charge mechanic without a separate charge input message.
                        if weapon_state.railgun_charge_start_tick.is_none()
                            && !self.railgun.is_in_recovery(weapon_state, tick)
                        {
                            self.railgun.start_charge(weapon_state, tick);
                        }

                        let Some(shooter) = self.simulation.player(player_id) else {
                            let _ = response.send(Err(SimulationError::PlayerNotFound(player_id)));
                            return;
                        };
                        let shooter_position = Vec3 {
                            x: shooter.position.x,
                            y: shooter.position.y + PLAYER_EYE_HEIGHT_M,
                            z: shooter.position.z,
                        };

                        // Build targets from active players.
                        let snapshot = self.simulation.snapshot();
                        let mut other_players = Vec::new();
                        for p in &snapshot.players {
                            if p.id == player_id {
                                continue;
                            }
                            if let Some(hitboxes) =
                                compute_player_hitboxes(p, &self.simulation.config().hitbox)
                            {
                                other_players.push((p.id, hitboxes, p.health));
                            }
                        }

                        let command = FireCommand {
                            sequence,
                            weapon_id,
                            aim_direction,
                            view_tick,
                        };
                        match self.railgun.fire(
                            weapon_state,
                            shooter_position,
                            player_id,
                            &other_players,
                            &self.simulation.config().arena,
                            &command,
                            tick,
                        ) {
                            Ok(fire) => {
                                let shot_msg = ServerMessage::ShotResult(ShotResultMessage {
                                    sequence: fire.shot_result.sequence,
                                    shooter_id: fire.shot_result.shooter_id.0,
                                    weapon_id: fire.shot_result.weapon_id,
                                    origin: fire.shot_result.origin,
                                    end: fire.shot_result.end,
                                    hit: fire.shot_result.hit,
                                    target_id: fire.shot_result.target_id.map(|id| id.0),
                                    server_tick: fire.shot_result.server_tick,
                                });
                                broadcast_event(broadcast_tx, &shot_msg);

                                if let Some(damage) = fire.damage_event {
                                    let damage_msg =
                                        ServerMessage::DamageEvent(DamageEventMessage {
                                            event_id: damage.event_id,
                                            attacker_id: damage.attacker_id.0,
                                            target_id: damage.target_id.0,
                                            damage: damage.damage,
                                            remaining_health: damage.remaining_health,
                                            knockback: damage.knockback,
                                            server_tick: damage.server_tick,
                                            hit_location: damage.hit_location,
                                        });
                                    broadcast_event(broadcast_tx, &damage_msg);

                                    // Apply authoritative damage.
                                    if let Some(target) =
                                        self.simulation.player_mut(damage.target_id)
                                    {
                                        if target.lifecycle
                                            == crate::game_contract::LifecycleState::Active
                                        {
                                            target.health = damage.remaining_health;
                                            if target.health <= 0 {
                                                target.lifecycle =
                                                    crate::game_contract::LifecycleState::Dead;
                                                let death_msg =
                                                    ServerMessage::DeathEvent(DeathEventMessage {
                                                        player_id: damage.target_id.0,
                                                        server_tick: tick,
                                                    });
                                                broadcast_event(broadcast_tx, &death_msg);
                                            }
                                        }
                                    }
                                }
                                debug!(
                                    player_id = player_id.0,
                                    sequence, view_tick, "railgun fire accepted"
                                );
                                Ok(())
                            }
                            Err(err) => {
                                // Return sequence errors as stale input; others rejected authoritatively.
                                match err {
                                    RailgunError::DuplicateFireCommand { last, received } => {
                                        Err(SimulationError::StaleInput {
                                            last: Some(last),
                                            received,
                                        })
                                    }
                                    RailgunError::RecoveryNotComplete
                                    | RailgunError::ChargeNotComplete
                                    | RailgunError::WeaponNotRailgun
                                    | RailgunError::InvalidAimDirection => {
                                        debug!(
                                            player_id = player_id.0,
                                            sequence,
                                            ?err,
                                            "railgun fire rejected"
                                        );
                                        Ok(())
                                    }
                                    RailgunError::PlayerNotFound(id) => {
                                        Err(SimulationError::PlayerNotFound(id))
                                    }
                                }
                            }
                        }
                    }
                    WeaponId::Nailgun => {
                        match self
                            .simulation
                            .fire_nailgun(player_id, aim_direction, sequence, tick)
                        {
                            Ok(shot) => {
                                let shot_msg = ServerMessage::ShotResult(ShotResultMessage {
                                    sequence: shot.sequence,
                                    shooter_id: shot.shooter_id.0,
                                    weapon_id: shot.weapon_id,
                                    origin: shot.origin,
                                    end: shot.end,
                                    hit: shot.hit,
                                    target_id: shot.target_id.map(|id| id.0),
                                    server_tick: shot.server_tick,
                                });
                                broadcast_event(broadcast_tx, &shot_msg);
                                self.drain_combat_events(broadcast_tx);
                                Ok(())
                            }
                            Err(SimulationError::PlayerNotFound(id)) => {
                                Err(SimulationError::PlayerNotFound(id))
                            }
                            Err(error) => {
                                // Cadence/validation rejections are expected
                                // gameplay outcomes, not transport failures.
                                debug!(
                                    player_id = player_id.0,
                                    sequence,
                                    ?error,
                                    "nailgun fire rejected"
                                );
                                Ok(())
                            }
                        }
                    }
                };

                let _ = response.send(result);
            }
        }
    }

    fn drain_combat_events(&mut self, broadcast_tx: &broadcast::Sender<BroadcastMessage>) {
        for spawn in self.simulation.take_projectile_spawns() {
            let message = ServerMessage::ProjectileSpawn(ProjectileSpawnMessage {
                projectile_id: spawn.projectile_id,
                owner_id: spawn.owner_id.0,
                position: spawn.position.into(),
                velocity: spawn.velocity.into(),
                weapon_id: spawn.weapon_id,
                server_tick: self.simulation.tick(),
            });
            broadcast_event(broadcast_tx, &message);
        }
        for event in self.simulation.take_damage_events() {
            let message = ServerMessage::DamageEvent(DamageEventMessage {
                event_id: event.event_id,
                attacker_id: event.attacker_id.0,
                target_id: event.target_id.0,
                damage: event.damage,
                remaining_health: event.remaining_health,
                knockback: event.knockback,
                server_tick: event.server_tick,
                hit_location: event.hit_location,
            });
            broadcast_event(broadcast_tx, &message);
        }
        for event in self.simulation.take_death_events() {
            let message = ServerMessage::DeathEvent(DeathEventMessage {
                player_id: event.player_id.0,
                server_tick: event.server_tick,
            });
            broadcast_event(broadcast_tx, &message);
        }
        for event in self.simulation.take_respawn_events() {
            let message = ServerMessage::RespawnEvent(RespawnEventMessage {
                player_id: event.player_id.0,
                server_tick: event.server_tick,
            });
            broadcast_event(broadcast_tx, &message);
        }
    }

    fn broadcast_snapshot(&mut self, broadcast_tx: &broadcast::Sender<BroadcastMessage>) {
        let mut snapshot = self.simulation.snapshot();
        if self.last_snapshot_tick == Some(snapshot.tick) {
            return;
        }
        self.last_snapshot_tick = Some(snapshot.tick);
        self.snapshot_sequence = self.snapshot_sequence.saturating_add(1);
        snapshot.players.sort_by_key(|player| player.id.0);
        let message = ServerMessage::Snapshot(WorldSnapshotMessage {
            server_tick: snapshot.tick,
            snapshot_sequence: self.snapshot_sequence,
            players: snapshot
                .players
                .iter()
                .map(|player| {
                    let mut message = PlayerSnapshotMessage::from(player);
                    message.aim_yaw = self.facing_yaws.get(&player.id).copied().unwrap_or(0.0);
                    message
                })
                .collect(),
        });
        match message.encode() {
            Ok(json) => {
                let _ = broadcast_tx.send(BroadcastMessage::Snapshot {
                    json: Arc::from(json),
                    server_tick: snapshot.tick,
                    snapshot_sequence: self.snapshot_sequence,
                });
            }
            Err(error) => warn!(%error, "failed to encode world snapshot"),
        }
    }
}

pub(crate) async fn run<S>(
    config: WorldConfig,
    mut commands: mpsc::Receiver<WorldCommand>,
    broadcast_tx: broadcast::Sender<BroadcastMessage>,
    shared_tick: Arc<AtomicU64>,
) where
    S: SimulationApi + Send + 'static,
{
    let timestep_seconds = 1.0 / f64::from(config.tick_rate_hz);
    let mut world = World::new(S::new(config.simulation), config.practice_bot);
    let mut accumulator = FixedStepAccumulator::new(timestep_seconds, config.max_catch_up_steps);
    let mut step_interval = time::interval(Duration::from_secs_f64(timestep_seconds));
    step_interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut snapshot_interval = time::interval(Duration::from_secs_f64(
        1.0 / f64::from(config.snapshot_rate_hz),
    ));
    snapshot_interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
    // The first interval tick completes immediately; consume it so timing
    // starts from a real cadence boundary.
    step_interval.tick().await;
    snapshot_interval.tick().await;
    let mut last_step_instant = time::Instant::now();

    loop {
        tokio::select! {
            biased;
            _ = step_interval.tick() => {
                let now = time::Instant::now();
                let elapsed = now.saturating_duration_since(last_step_instant);
                last_step_instant = now;
                let advance = accumulator.advance(elapsed.as_secs_f64());
                if advance.overrun {
                    warn!(
                        dropped_steps = advance.dropped_steps,
                        total_overruns = accumulator.overruns(),
                        total_dropped_steps = accumulator.dropped_steps(),
                        "simulation overrun; discarded excess fixed steps"
                    );
                }
                for _ in 0..advance.steps {
                    world.simulation.step();
                    world.maintain_practice_bot();
                    shared_tick.store(world.simulation.tick(), Ordering::Relaxed);
                }
                world.drain_combat_events(&broadcast_tx);
                // Keep railgun charging whenever a charge is not in progress.
                // Charging intentionally overlaps post-shot recovery: the 2 s
                // charge may complete during the 3 s recovery, but firing
                // remains blocked until the recovery boundary.
                let tick = world.simulation.tick();
                for state in world.weapon_states.values_mut() {
                    if state.selected == WeaponId::Railgun
                        && state.railgun_charge_start_tick.is_none()
                    {
                        world.railgun.start_charge(state, tick);
                    }
                }
                while let Ok(command) = commands.try_recv() {
                    world.handle(command, &broadcast_tx);
                }
            }
            _ = snapshot_interval.tick() => {
                world.broadcast_snapshot(&broadcast_tx);
            }
            command = commands.recv() => {
                match command {
                    Some(command) => world.handle(command, &broadcast_tx),
                    None => break,
                }
            }
        }
    }

    for player_id in world.sessions.keys() {
        let _ = world.simulation.remove_player(*player_id);
    }
}

fn broadcast_event(broadcast_tx: &broadcast::Sender<BroadcastMessage>, message: &ServerMessage) {
    match message.encode() {
        Ok(json) => {
            let _ = broadcast_tx.send(BroadcastMessage::Event(Arc::from(json)));
        }
        Err(error) => warn!(%error, "failed to encode server event"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::{
        LifecycleState, SimulationConfig, DEFAULT_HEALTH, DEFAULT_MAX_CATCH_UP_STEPS,
        SLEEPING_MAX_MS,
    };
    use crate::sim::Simulation;

    fn practice_world(enabled: bool) -> World<Simulation> {
        World::new(Simulation::new(SimulationConfig::default()), enabled)
    }

    #[test]
    fn practice_bot_joins_only_when_enabled() {
        let world = practice_world(true);
        let snapshot = world.simulation.snapshot();
        assert_eq!(snapshot.players.len(), 1);
        let bot = &snapshot.players[0];
        assert_eq!(bot.id, PRACTICE_BOT_ID);
        assert_eq!(bot.name, PRACTICE_BOT_NAME);
        assert_eq!(bot.lifecycle, LifecycleState::Active);
        assert!(!world.sessions.contains_key(&PRACTICE_BOT_ID));

        let without_bot = practice_world(false);
        assert!(without_bot.simulation.snapshot().players.is_empty());
    }

    #[test]
    fn practice_bot_leaves_when_second_human_joins_and_returns_when_alone() {
        let mut world = practice_world(true);
        let (broadcast_tx, _broadcast_rx) = broadcast::channel(8);
        world.sessions.insert(PlayerId(1), ());
        world.simulation.add_player(PlayerId(1)).unwrap();
        world.sync_practice_bot(&broadcast_tx);
        assert!(world.simulation.player(PRACTICE_BOT_ID).is_some());

        world.sessions.insert(PlayerId(2), ());
        world.simulation.add_player(PlayerId(2)).unwrap();
        world.sync_practice_bot(&broadcast_tx);
        assert!(world.simulation.player(PRACTICE_BOT_ID).is_none());

        world.sessions.remove(&PlayerId(2));
        world.simulation.remove_player(PlayerId(2)).unwrap();
        world.sync_practice_bot(&broadcast_tx);
        assert!(world.simulation.player(PRACTICE_BOT_ID).is_some());
    }

    #[test]
    fn practice_bot_faces_nearest_player() {
        let mut world = practice_world(true);
        world.simulation.add_player(PlayerId(1)).unwrap();
        {
            let bot = world.simulation.player_mut(PRACTICE_BOT_ID).unwrap();
            bot.position = Vec3::new(0.0, 0.75, 0.0);
        }
        {
            let human = world.simulation.player_mut(PlayerId(1)).unwrap();
            human.position = Vec3::new(0.0, 0.75, 5.0);
        }

        world.maintain_practice_bot();
        let aim_yaw = world.facing_yaws[&PRACTICE_BOT_ID];
        assert!((aim_yaw - std::f32::consts::PI).abs() < 1.0e-5);
    }

    #[test]
    fn practice_bot_stays_stationary() {
        let mut world = practice_world(true);
        for _ in 0..120 {
            world.simulation.step();
            world.maintain_practice_bot();
        }

        let bot = world.simulation.player(PRACTICE_BOT_ID).unwrap();
        assert!(bot.grounded);
        assert_eq!(bot.velocity.x, 0.0);
        assert_eq!(bot.velocity.z, 0.0);
        assert_eq!(
            bot.position.y,
            world.simulation.config().arena.player_radius
        );
    }

    #[test]
    fn practice_bot_auto_respawns_after_death() {
        let mut world = practice_world(true);
        {
            let bot = world.simulation.player_mut(PRACTICE_BOT_ID).unwrap();
            bot.health = 0;
            bot.lifecycle = LifecycleState::Dead;
        }

        let sleeping_ticks = (SLEEPING_MAX_MS * 120 / 1000) as usize;
        for _ in 0..sleeping_ticks + 3 {
            world.simulation.step();
            world.maintain_practice_bot();
        }

        let bot = world.simulation.player(PRACTICE_BOT_ID).unwrap();
        assert_eq!(bot.lifecycle, LifecycleState::Active);
        assert_eq!(bot.health, DEFAULT_HEALTH);
        assert_eq!(bot.velocity.x, 0.0);
        assert_eq!(bot.velocity.z, 0.0);
    }

    #[test]
    fn broadcast_message_exposes_json() {
        let event = BroadcastMessage::Event(Arc::from("event"));
        assert_eq!(event.json().as_ref(), "event");
        let snapshot = BroadcastMessage::Snapshot {
            json: Arc::from("snapshot"),
            server_tick: 2,
            snapshot_sequence: 1,
        };
        assert_eq!(snapshot.json().as_ref(), "snapshot");
    }

    #[test]
    fn world_config_uses_contract_catch_up_bound() {
        assert_eq!(DEFAULT_MAX_CATCH_UP_STEPS, 8);
    }
}
