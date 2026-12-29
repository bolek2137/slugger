//! Per-connection WebSocket session lifecycle.

use super::world::{BroadcastMessage, RegisterResponse, WorldCommand};
use crate::game_contract::{
    ArenaConfig, InputCommand, PlayerId, MAX_CLIENT_MESSAGE_BYTES, PROTOCOL_VERSION,
};
use crate::protocol::{
    ClientMessage, ErrorMessage, ProtocolError, ServerHelloMessage, ServerMessage,
    ERROR_BINARY_FRAME, ERROR_HANDSHAKE_REQUIRED, ERROR_HANDSHAKE_TIMEOUT, ERROR_INVALID_INPUT,
    ERROR_INVALID_MESSAGE, ERROR_PRODUCT_VERSION_MISMATCH, ERROR_PROTOCOL_VERSION_MISMATCH,
    ERROR_STALE_INPUT, ERROR_UNKNOWN_PLAYER,
};
use futures_util::stream::{SplitSink, SplitStream};
use futures_util::{SinkExt, StreamExt};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, mpsc, oneshot};
use tokio::time::{timeout, Instant};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;
use tracing::{debug, warn};

type WsSink<S> = SplitSink<WebSocketStream<S>, Message>;
type WsStream<S> = SplitStream<WebSocketStream<S>>;

#[derive(Clone, Debug)]
pub struct SessionConfig {
    pub product_version: String,
    pub tick_rate_hz: u32,
    pub snapshot_rate_hz: u32,
    pub arena: ArenaConfig,
    pub handshake_timeout: Duration,
    pub allowed_origins: Vec<String>,
}

pub(crate) async fn run<S>(
    stream: S,
    peer: SocketAddr,
    config: SessionConfig,
    command_tx: mpsc::Sender<WorldCommand>,
    broadcast_tx: broadcast::Sender<BroadcastMessage>,
    shared_tick: Arc<AtomicU64>,
) where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let ws = match super::accept_websocket(stream, &config).await {
        Ok(ws) => ws,
        Err(error) => {
            debug!(%peer, %error, "WebSocket handshake rejected");
            return;
        }
    };
    let (mut sink, mut stream) = ws.split();

    let hello = match read_hello(&mut sink, &mut stream, config.handshake_timeout).await {
        Some(hello) => hello,
        None => return,
    };

    if hello.product_version != config.product_version {
        send_error(
            &mut sink,
            &ProtocolError {
                code: ERROR_PRODUCT_VERSION_MISMATCH,
                message: format!(
                    "product version mismatch: server is {}, client sent {}",
                    config.product_version, hello.product_version
                ),
                close: true,
            },
        )
        .await;
        return;
    }
    if hello.protocol_version != PROTOCOL_VERSION {
        send_error(
            &mut sink,
            &ProtocolError {
                code: ERROR_PROTOCOL_VERSION_MISMATCH,
                message: format!(
                    "protocol version mismatch: server is {PROTOCOL_VERSION}, client sent {}",
                    hello.protocol_version
                ),
                close: true,
            },
        )
        .await;
        return;
    }

    // Subscribe before registration so join events and snapshots cannot slip
    // between registration and the session loop.
    let mut broadcast_rx = broadcast_tx.subscribe();
    let (response_tx, response_rx) = oneshot::channel();
    if command_tx
        .send(WorldCommand::Register {
            response: response_tx,
        })
        .await
        .is_err()
    {
        return;
    }
    let registered: RegisterResponse = match response_rx.await {
        Ok(Ok(registered)) => registered,
        Ok(Err(error)) => {
            warn!(%peer, %error, "failed to register player");
            send_error(
                &mut sink,
                &ProtocolError {
                    code: ERROR_INVALID_MESSAGE,
                    message: format!("could not join arena: {error}"),
                    close: true,
                },
            )
            .await;
            return;
        }
        Err(_) => return,
    };
    let player_id = registered.player_id;

    let welcome = ServerMessage::Hello(ServerHelloMessage {
        product_version: config.product_version.clone(),
        protocol_version: PROTOCOL_VERSION,
        player_id: player_id.0,
        tick_rate: config.tick_rate_hz,
        snapshot_rate: config.snapshot_rate_hz,
        arena: config.arena.into(),
        server_tick: registered.server_tick,
    });
    if send_server_message(&mut sink, &welcome).await.is_err() {
        let _ = command_tx
            .send(WorldCommand::Disconnect { player_id })
            .await;
        return;
    }
    debug!(%peer, player_id = player_id.0, "session established");

    let mut last_input_sequence: Option<u64> = None;
    loop {
        tokio::select! {
            biased;
            incoming = broadcast_rx.recv() => {
                match incoming {
                    Ok(message) => {
                        if !forward_broadcast(&mut sink, &mut broadcast_rx, message).await {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(skipped)) => {
                        debug!(player_id = player_id.0, skipped, "session skipped obsolete broadcasts");
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            frame = stream.next() => {
                match frame {
                    Some(Ok(Message::Text(text))) => {
                        if !handle_text(
                            &mut sink,
                            &command_tx,
                            &shared_tick,
                            player_id,
                            &mut last_input_sequence,
                            &text,
                        )
                        .await
                        {
                            break;
                        }
                    }
                    Some(Ok(Message::Binary(_))) => {
                        send_error(&mut sink, &binary_frame_error()).await;
                        break;
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(error)) => {
                        debug!(player_id = player_id.0, %error, "WebSocket receive failed");
                        break;
                    }
                }
            }
        }
    }

    let _ = command_tx
        .send(WorldCommand::Disconnect { player_id })
        .await;
    debug!(player_id = player_id.0, "session closed");
}

async fn read_hello<S>(
    sink: &mut WsSink<S>,
    stream: &mut WsStream<S>,
    handshake_timeout: Duration,
) -> Option<crate::protocol::HelloMessage>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let deadline = Instant::now() + handshake_timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            send_error(sink, &handshake_timeout_error()).await;
            return None;
        }
        match timeout(remaining, stream.next()).await {
            Ok(Some(Ok(Message::Text(text)))) => {
                return match crate::protocol::decode_client_message(&text) {
                    Ok(ClientMessage::Hello(hello)) => Some(hello),
                    Ok(_) => {
                        send_error(
                            sink,
                            &ProtocolError {
                                code: ERROR_HANDSHAKE_REQUIRED,
                                message: "first message must be ClientHello".to_owned(),
                                close: true,
                            },
                        )
                        .await;
                        None
                    }
                    Err(error) => {
                        send_error(sink, &error).await;
                        None
                    }
                };
            }
            Ok(Some(Ok(Message::Binary(_)))) => {
                send_error(sink, &binary_frame_error()).await;
                return None;
            }
            Ok(Some(Ok(Message::Close(_)))) | Ok(None) => return None,
            Ok(Some(Ok(_))) => continue,
            Ok(Some(Err(error))) => {
                debug!(%error, "WebSocket handshake receive failed");
                return None;
            }
            Err(_) => {
                send_error(sink, &handshake_timeout_error()).await;
                return None;
            }
        }
    }
}

async fn handle_text<S>(
    sink: &mut WsSink<S>,
    command_tx: &mpsc::Sender<WorldCommand>,
    shared_tick: &Arc<AtomicU64>,
    player_id: PlayerId,
    last_input_sequence: &mut Option<u64>,
    text: &str,
) -> bool
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    match crate::protocol::decode_client_message(text) {
        Ok(ClientMessage::Input(input)) => {
            let (sequence, state) = match input.validate() {
                Ok(validated) => validated,
                Err(error) => {
                    send_error(sink, &error).await;
                    return true;
                }
            };
            if let Some(last) = *last_input_sequence {
                if sequence <= last {
                    send_error(
                        sink,
                        &ProtocolError {
                            code: ERROR_STALE_INPUT,
                            message: format!("input sequence {sequence} is not newer than {last}"),
                            close: false,
                        },
                    )
                    .await;
                    return true;
                }
            }
            *last_input_sequence = Some(sequence);

            let (response_tx, response_rx) = oneshot::channel();
            let command = InputCommand {
                player_id,
                sequence,
                state,
                jump: input.jump,
            };
            if command_tx
                .send(WorldCommand::Input {
                    command,
                    response: response_tx,
                })
                .await
                .is_err()
            {
                return false;
            }
            match response_rx.await {
                Ok(Ok(())) => true,
                Ok(Err(error)) => {
                    let protocol_error = match &error {
                        crate::game_contract::SimulationError::InvalidInput(inner) => {
                            ProtocolError {
                                code: crate::protocol::ERROR_INVALID_INPUT,
                                message: inner.to_string(),
                                close: false,
                            }
                        }
                        crate::game_contract::SimulationError::StaleInput { .. } => ProtocolError {
                            code: ERROR_STALE_INPUT,
                            message: error.to_string(),
                            close: false,
                        },
                        crate::game_contract::SimulationError::PlayerNotFound(_) => ProtocolError {
                            code: ERROR_UNKNOWN_PLAYER,
                            message: error.to_string(),
                            close: true,
                        },
                        crate::game_contract::SimulationError::PlayerNotActive(_) => {
                            ProtocolError {
                                code: ERROR_INVALID_INPUT,
                                message: error.to_string(),
                                close: false,
                            }
                        }
                        crate::game_contract::SimulationError::PlayerAlreadyExists(_) => {
                            ProtocolError {
                                code: ERROR_INVALID_MESSAGE,
                                message: error.to_string(),
                                close: true,
                            }
                        }
                    };
                    let keep_open = !protocol_error.close;
                    send_error(sink, &protocol_error).await;
                    keep_open
                }
                Err(_) => false,
            }
        }
        Ok(ClientMessage::WeaponSelection(selection)) => {
            let weapon_id = selection.weapon_id;
            let (response_tx, response_rx) = oneshot::channel();
            if command_tx
                .send(WorldCommand::WeaponSelection {
                    player_id,
                    weapon_id,
                    response: response_tx,
                })
                .await
                .is_err()
            {
                return false;
            }
            match response_rx.await {
                Ok(Ok(())) => true,
                Ok(Err(error)) => handle_simulation_error(sink, &error).await,
                Err(_) => false,
            }
        }
        Ok(ClientMessage::FireCommand(command)) => {
            let (response_tx, response_rx) = oneshot::channel();
            if command_tx
                .send(WorldCommand::FireCommand {
                    player_id,
                    sequence: command.sequence,
                    weapon_id: command.weapon_id,
                    aim_direction: command.aim_direction,
                    view_tick: command.view_tick,
                    response: response_tx,
                })
                .await
                .is_err()
            {
                return false;
            }
            match response_rx.await {
                Ok(Ok(())) => true,
                Ok(Err(error)) => handle_simulation_error(sink, &error).await,
                Err(_) => false,
            }
        }
        Ok(ClientMessage::Ping(ping)) => {
            let pong = ServerMessage::Pong(crate::protocol::PongMessage {
                nonce: ping.nonce,
                server_tick: shared_tick.load(Ordering::Relaxed),
            });
            send_server_message(sink, &pong).await.is_ok()
        }
        Ok(ClientMessage::WakeCommand(command)) => {
            let (response_tx, response_rx) = oneshot::channel();
            if command_tx
                .send(WorldCommand::WakeCommand {
                    player_id,
                    sequence: command.sequence,
                    response: response_tx,
                })
                .await
                .is_err()
            {
                return false;
            }
            match response_rx.await {
                Ok(Ok(())) => true,
                Ok(Err(error)) => handle_simulation_error(sink, &error).await,
                Err(_) => false,
            }
        }
        Ok(ClientMessage::Hello(_)) => {
            send_error(
                sink,
                &ProtocolError {
                    code: ERROR_HANDSHAKE_REQUIRED,
                    message: "ClientHello is only valid as the first message".to_owned(),
                    close: true,
                },
            )
            .await;
            false
        }
        Err(error) => {
            let keep_open = !error.close;
            send_error(sink, &error).await;
            keep_open
        }
    }
}

/// Maps a simulation error to a protocol error and sends it to the client.
/// Returns whether the connection should stay open.
async fn handle_simulation_error<S>(
    sink: &mut WsSink<S>,
    error: &crate::game_contract::SimulationError,
) -> bool
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let protocol_error = match error {
        crate::game_contract::SimulationError::PlayerNotFound(_) => ProtocolError {
            code: ERROR_UNKNOWN_PLAYER,
            message: error.to_string(),
            close: true,
        },
        crate::game_contract::SimulationError::StaleInput { .. } => ProtocolError {
            code: ERROR_STALE_INPUT,
            message: error.to_string(),
            close: false,
        },
        crate::game_contract::SimulationError::InvalidInput(inner) => ProtocolError {
            code: ERROR_INVALID_INPUT,
            message: inner.to_string(),
            close: false,
        },
        crate::game_contract::SimulationError::PlayerAlreadyExists(_) => ProtocolError {
            code: ERROR_INVALID_MESSAGE,
            message: error.to_string(),
            close: true,
        },
        crate::game_contract::SimulationError::PlayerNotActive(_) => ProtocolError {
            code: ERROR_INVALID_INPUT,
            message: error.to_string(),
            close: false,
        },
    };
    let keep_open = !protocol_error.close;
    send_error(sink, &protocol_error).await;
    keep_open
}

/// Drains currently queued broadcasts, coalescing obsolete snapshots so a
/// slow client skips state it has not sent yet while preserving event order.
async fn forward_broadcast<S>(
    sink: &mut WsSink<S>,
    broadcast_rx: &mut broadcast::Receiver<BroadcastMessage>,
    first: BroadcastMessage,
) -> bool
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let mut latest_snapshot: Option<BroadcastMessage> = None;
    let mut current = Some(first);
    loop {
        match current.take() {
            Some(message @ BroadcastMessage::Snapshot { .. }) => {
                latest_snapshot = Some(message);
            }
            Some(event) => {
                if send_json(sink, event.json()).await.is_err() {
                    return false;
                }
            }
            None => match broadcast_rx.try_recv() {
                Ok(message) => current = Some(message),
                Err(broadcast::error::TryRecvError::Empty)
                | Err(broadcast::error::TryRecvError::Lagged(_))
                | Err(broadcast::error::TryRecvError::Closed) => break,
            },
        }
    }
    if let Some(snapshot) = latest_snapshot {
        if send_json(sink, snapshot.json()).await.is_err() {
            return false;
        }
    }
    true
}

async fn send_server_message<S>(sink: &mut WsSink<S>, message: &ServerMessage) -> Result<(), ()>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    match message.encode() {
        Ok(json) => send_json(sink, &Arc::from(json)).await,
        Err(error) => {
            warn!(%error, "failed to encode server message");
            Err(())
        }
    }
}

async fn send_json<S>(sink: &mut WsSink<S>, json: &Arc<str>) -> Result<(), ()>
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    sink.send(Message::Text(json.to_string().into()))
        .await
        .map_err(|error| {
            debug!(%error, "WebSocket send failed");
        })
}

async fn send_error<S>(sink: &mut WsSink<S>, error: &ProtocolError)
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let message = ServerMessage::Error(ErrorMessage {
        code: error.code,
        message: error.message.clone(),
    });
    let _ = send_server_message(sink, &message).await;
    if error.close {
        let _ = sink.close().await;
    }
}

fn handshake_timeout_error() -> ProtocolError {
    ProtocolError {
        code: ERROR_HANDSHAKE_TIMEOUT,
        message: "ClientHello was not received within the handshake timeout".to_owned(),
        close: true,
    }
}

fn binary_frame_error() -> ProtocolError {
    ProtocolError {
        code: ERROR_BINARY_FRAME,
        message: format!(
            "binary frames are not supported; send JSON text up to {MAX_CLIENT_MESSAGE_BYTES} bytes"
        ),
        close: true,
    }
}
