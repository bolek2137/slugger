//! Fixed-tick world owner. No transport types live here.

use crate::game_contract::{
    FixedStepAccumulator, InputCommand, PlayerId, SimulationApi, SimulationConfig, SimulationError,
    Vec3, WeaponId,
};
use crate::network::combat::FireCommandDedup;
use crate::protocol::{
    PlayerSnapshotMessage, RespawnEventMessage, ServerMessage, WorldSnapshotMessage,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::time::{self, MissedTickBehavior};
use tracing::{debug, warn};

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
}

struct World<S> {
    simulation: S,
    next_player_id: u64,
    sessions: HashMap<PlayerId, ()>,
    snapshot_sequence: u64,
    last_snapshot_tick: Option<u64>,
    fire_dedup: FireCommandDedup,
    wake_dedup: HashMap<PlayerId, u64>,
}

impl<S: SimulationApi> World<S> {
    fn new(simulation: S) -> Self {
        Self {
            simulation,
            next_player_id: 1,
            sessions: HashMap::new(),
            snapshot_sequence: 0,
            last_snapshot_tick: None,
            fire_dedup: FireCommandDedup::new(),
            wake_dedup: HashMap::new(),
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
                let _ = response.send(result);
            }
            WorldCommand::Input { command, response } => {
                let result = self.simulation.set_input(command);
                let _ = response.send(result);
            }
            WorldCommand::Disconnect { player_id } => {
                if self.sessions.remove(&player_id).is_some() {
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
                }
            }
            WorldCommand::WeaponSelection {
                player_id,
                weapon_id,
                response,
            } => {
                let accepted = self.sessions.contains_key(&player_id);
                if accepted {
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
                let accepted = self.sessions.contains_key(&player_id)
                    && !self.fire_dedup.is_duplicate(player_id, sequence);
                if accepted {
                    self.fire_dedup.record(player_id, sequence);
                    debug!(
                        player_id = player_id.0,
                        ?weapon_id,
                        sequence,
                        view_tick,
                        aim = ?aim_direction,
                        "fire command accepted"
                    );
                }
                let last = self.fire_dedup.last_sequence(player_id);
                let _ = response.send(if accepted {
                    Ok(())
                } else {
                    Err(SimulationError::StaleInput {
                        last,
                        received: sequence,
                    })
                });
            }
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
                .map(PlayerSnapshotMessage::from)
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
    let mut world = World::new(S::new(config.simulation));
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
                    shared_tick.store(world.simulation.tick(), Ordering::Relaxed);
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
    use crate::game_contract::DEFAULT_MAX_CATCH_UP_STEPS;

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
