//! Phase 1 WebSocket JSON protocol.
//!
//! The wire contract is defined in `shared/protocol/PHASE1.md`: camelCase JSON
//! text messages with a `type` discriminator. Inbound payloads are validated
//! here before any gameplay state is touched.

use crate::game_contract::{
    HitLocation, InputState, LifecycleState, PlayerState, Vec3, WeaponId, PROTOCOL_VERSION,
};
use serde::{Deserialize, Serialize};

/// Largest safe integer representable exactly by a JavaScript client.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

pub const ERROR_INVALID_MESSAGE: &str = "invalid_message";
pub const ERROR_MESSAGE_TOO_LARGE: &str = "message_too_large";
pub const ERROR_BINARY_FRAME: &str = "binary_frame";
pub const ERROR_HANDSHAKE_REQUIRED: &str = "handshake_required";
pub const ERROR_HANDSHAKE_TIMEOUT: &str = "handshake_timeout";
pub const ERROR_PRODUCT_VERSION_MISMATCH: &str = "product_version_mismatch";
pub const ERROR_PROTOCOL_VERSION_MISMATCH: &str = "protocol_version_mismatch";
pub const ERROR_STALE_INPUT: &str = "stale_input";
pub const ERROR_INVALID_INPUT: &str = "invalid_input";
pub const ERROR_UNKNOWN_PLAYER: &str = "unknown_player";
pub const ERROR_SERVER_SHUTDOWN: &str = "server_shutdown";

/// Stable error categories. `close` indicates whether the envelope is invalid
/// enough that the connection must be terminated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtocolError {
    pub code: &'static str,
    pub message: String,
    pub close: bool,
}

impl ProtocolError {
    fn new(code: &'static str, message: impl Into<String>, close: bool) -> Self {
        Self {
            code,
            message: message.into(),
            close,
        }
    }

    pub fn invalid_message(message: impl Into<String>) -> Self {
        Self::new(ERROR_INVALID_MESSAGE, message, true)
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ClientMessage {
    Hello(HelloMessage),
    Input(InputMessage),
    Ping(PingMessage),
    #[serde(rename = "weaponSelect")]
    WeaponSelection(WeaponSelectionMessage),
    #[serde(rename = "fireCommand")]
    FireCommand(FireCommandMessage),
    #[serde(rename = "wakeCommand")]
    WakeCommand(WakeCommandMessage),
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HelloMessage {
    pub product_version: String,
    pub protocol_version: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InputMessage {
    pub sequence: u64,
    pub move_x: f32,
    pub move_z: f32,
    /// Discrete jump intent (true on press frame; server validates grounded).
    pub jump: bool,
    /// Cosmetic camera yaw in radians. Defaults to 0 for older clients.
    #[serde(default)]
    pub aim_yaw: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PingMessage {
    pub nonce: u64,
}

impl InputMessage {
    /// Validates the wire sequence and movement ranges without mutating state.
    pub fn validate(&self) -> Result<(u64, InputState), ProtocolError> {
        if self.sequence == 0 || self.sequence > MAX_SAFE_INTEGER {
            return Err(ProtocolError::new(
                ERROR_INVALID_INPUT,
                "input sequence must be a positive safe integer",
                false,
            ));
        }
        InputState::try_new(self.move_x, self.move_z)
            .map(|state| (self.sequence, state.with_aim_yaw(self.aim_yaw)))
            .map_err(|error| ProtocolError::new(ERROR_INVALID_INPUT, error.to_string(), false))
    }
}

impl PingMessage {
    pub fn validate(&self) -> Result<(), ProtocolError> {
        if self.nonce > MAX_SAFE_INTEGER {
            return Err(ProtocolError::new(
                ERROR_INVALID_MESSAGE,
                "ping nonce must be a non-negative safe integer",
                true,
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Vec3Message {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl From<Vec3> for Vec3Message {
    fn from(value: Vec3) -> Self {
        Self {
            x: value.x,
            y: value.y,
            z: value.z,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaMessage {
    pub half_extent: f32,
    pub height: f32,
    pub player_radius: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LifecycleMessage {
    Active,
    Dead,
    Sleeping,
}

impl From<LifecycleState> for LifecycleMessage {
    fn from(value: LifecycleState) -> Self {
        match value {
            LifecycleState::Active => Self::Active,
            LifecycleState::Dead => Self::Dead,
            LifecycleState::Sleeping => Self::Sleeping,
        }
    }
}

impl From<crate::game_contract::ArenaConfig> for ArenaMessage {
    fn from(value: crate::game_contract::ArenaConfig) -> Self {
        Self {
            half_extent: value.half_extent,
            height: value.height,
            player_radius: value.player_radius,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerSnapshotMessage {
    pub player_id: u64,
    pub name: String,
    pub position: Vec3Message,
    pub velocity: Vec3Message,
    pub lifecycle: LifecycleMessage,
    pub health: i32,
    pub score: i32,
    pub last_input_sequence: Option<u64>,
    pub sleeping_start_tick: Option<u64>,
    /// Server-authoritative grounded state, synchronized to clients.
    pub grounded: bool,
    /// Cosmetic camera yaw in radians; used for model facing, never hit tests.
    pub aim_yaw: f32,
}

impl From<&PlayerState> for PlayerSnapshotMessage {
    fn from(value: &PlayerState) -> Self {
        Self {
            player_id: value.id.0,
            name: value.name.clone(),
            position: value.position.into(),
            velocity: value.velocity.into(),
            lifecycle: value.lifecycle.into(),
            health: value.health,
            score: value.score,
            last_input_sequence: value.last_input_sequence,
            sleeping_start_tick: value.sleeping_start_tick,
            grounded: value.grounded,
            aim_yaw: 0.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ServerMessage {
    Hello(ServerHelloMessage),
    Snapshot(WorldSnapshotMessage),
    PlayerJoined(PlayerJoinedMessage),
    PlayerLeft(PlayerLeftMessage),
    Pong(PongMessage),
    Error(ErrorMessage),
    ShotResult(ShotResultMessage),
    DamageEvent(DamageEventMessage),
    DeathEvent(DeathEventMessage),
    RespawnEvent(RespawnEventMessage),
    PickupEvent(PickupEventMessage),
    ProjectileSpawn(ProjectileSpawnMessage),
    ProjectileImpact(ProjectileImpactMessage),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerHelloMessage {
    pub product_version: String,
    pub protocol_version: u16,
    pub player_id: u64,
    pub tick_rate: u32,
    pub snapshot_rate: u32,
    pub arena: ArenaMessage,
    pub server_tick: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldSnapshotMessage {
    pub server_tick: u64,
    pub snapshot_sequence: u64,
    pub players: Vec<PlayerSnapshotMessage>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerJoinedMessage {
    pub player_id: u64,
    pub server_tick: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerLeftMessage {
    pub player_id: u64,
    pub server_tick: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PongMessage {
    pub nonce: u64,
    pub server_tick: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorMessage {
    pub code: &'static str,
    pub message: String,
}

/// Client → server: weapon selection intent.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WeaponSelectionMessage {
    pub weapon_id: WeaponId,
}

/// Client → server: fire command intent.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FireCommandMessage {
    pub sequence: u64,
    pub weapon_id: WeaponId,
    pub aim_direction: Vec3,
    pub view_tick: u64,
}

/// Client → server: wake/respawn intent from sleeping or dead state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WakeCommandMessage {
    pub sequence: u64,
}

/// Server → client: confirmed shot result.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShotResultMessage {
    pub sequence: u64,
    pub shooter_id: u64,
    pub weapon_id: WeaponId,
    pub origin: Vec3,
    pub end: Vec3,
    pub hit: bool,
    pub target_id: Option<u64>,
    pub server_tick: u64,
}

/// Server → client: authoritative damage event.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DamageEventMessage {
    pub event_id: u64,
    pub attacker_id: u64,
    pub target_id: u64,
    pub damage: i32,
    pub remaining_health: i32,
    pub knockback: Vec3,
    pub server_tick: u64,
    /// Which hitbox was struck: head or body. Server-authoritative.
    pub hit_location: HitLocation,
}

/// Server → client: player death.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeathEventMessage {
    pub player_id: u64,
    pub server_tick: u64,
}

/// Server → client: player respawn.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RespawnEventMessage {
    pub player_id: u64,
    pub server_tick: u64,
}

/// Server → client: health pickup event.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickupEventMessage {
    pub pickup_id: u64,
    pub collected_by: Option<u64>,
    pub server_tick: u64,
}

/// Server → client: projectile spawned (fired) event, for client rendering.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectileSpawnMessage {
    pub projectile_id: u64,
    pub owner_id: u64,
    pub position: Vec3Message,
    pub velocity: Vec3Message,
    pub weapon_id: WeaponId,
    pub server_tick: u64,
}

/// Server → client: projectile impact event, for client rendering hit effects.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectileImpactMessage {
    pub projectile_id: u64,
    pub target_id: Option<u64>,
    pub attacker_id: u64,
    pub hit_location: HitLocation,
    pub damage: i32,
    pub position: Vec3Message,
    pub server_tick: u64,
}

impl ServerMessage {
    pub fn error(error: &ProtocolError) -> Self {
        Self::Error(ErrorMessage {
            code: error.code,
            message: error.message.clone(),
        })
    }

    pub fn encode(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

/// Validates a fire command's sequence and aim direction without mutating
/// state. The aim vector must be finite, non-zero and not exceed magnitude 1
/// (a small tolerance allows non-perfectly-normalized client input).
pub fn validate_fire_command(command: &FireCommandMessage) -> Result<(), ProtocolError> {
    if command.sequence == 0 || command.sequence > MAX_SAFE_INTEGER {
        return Err(ProtocolError::new(
            ERROR_INVALID_INPUT,
            "fire command sequence must be a positive safe integer",
            false,
        ));
    }
    validate_aim_direction(command.aim_direction)?;
    Ok(())
}

fn validate_aim_direction(aim: Vec3) -> Result<(), ProtocolError> {
    if !aim.x.is_finite() || !aim.y.is_finite() || !aim.z.is_finite() {
        return Err(ProtocolError::new(
            ERROR_INVALID_INPUT,
            "aim direction must be finite",
            false,
        ));
    }
    let magnitude_squared = aim.x * aim.x + aim.y * aim.y + aim.z * aim.z;
    if magnitude_squared <= 0.0 {
        return Err(ProtocolError::new(
            ERROR_INVALID_INPUT,
            "aim direction must be non-zero",
            false,
        ));
    }
    let magnitude = magnitude_squared.sqrt();
    if magnitude > 1.0 + 1.0e-3 {
        return Err(ProtocolError::new(
            ERROR_INVALID_INPUT,
            "aim direction magnitude must not exceed 1",
            false,
        ));
    }
    Ok(())
}

/// Decodes one inbound text frame. Unknown fields, unknown types and values
/// outside the protocol's safe ranges are rejected before simulation access.
pub fn decode_client_message(payload: &str) -> Result<ClientMessage, ProtocolError> {
    if payload.len() > crate::game_contract::MAX_CLIENT_MESSAGE_BYTES {
        return Err(ProtocolError::new(
            ERROR_MESSAGE_TOO_LARGE,
            format!(
                "message exceeds {} bytes",
                crate::game_contract::MAX_CLIENT_MESSAGE_BYTES
            ),
            true,
        ));
    }

    let message: ClientMessage = serde_json::from_str(payload)
        .map_err(|error| ProtocolError::invalid_message(format!("malformed message: {error}")))?;
    match &message {
        ClientMessage::Hello(hello) => {
            if hello.product_version.trim().is_empty() {
                return Err(ProtocolError::invalid_message(
                    "productVersion must not be empty",
                ));
            }
            if hello.protocol_version == 0 {
                return Err(ProtocolError::invalid_message(
                    "protocolVersion must be positive",
                ));
            }
        }
        ClientMessage::Input(input) => {
            input.validate()?;
        }
        ClientMessage::Ping(ping) => {
            ping.validate()?;
        }
        ClientMessage::WeaponSelection(_) => {
            // Weapon selection is an enum-constrained intent; deserialization
            // already validates the weapon identifier.
        }
        ClientMessage::WakeCommand(_) => {
            // Wake command is sequence-constrained; deserialization already
            // validates the sequence field.
        }
        ClientMessage::FireCommand(command) => {
            validate_fire_command(command)?;
        }
    }
    Ok(message)
}

pub fn protocol_version() -> u16 {
    PROTOCOL_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::{InputValidationError, MAX_CLIENT_MESSAGE_BYTES};

    #[test]
    fn decodes_valid_messages() {
        assert_eq!(
            decode_client_message(
                r#"{"type":"hello","productVersion":"0.1.0","protocolVersion":1}"#
            )
            .unwrap(),
            ClientMessage::Hello(HelloMessage {
                product_version: "0.1.0".to_owned(),
                protocol_version: 1,
            })
        );
        assert_eq!(
            decode_client_message(
                r#"{"type":"input","sequence":1,"moveX":0.0,"moveZ":-1.0,"jump":true}"#
            )
            .unwrap(),
            ClientMessage::Input(InputMessage {
                sequence: 1,
                move_x: 0.0,
                move_z: -1.0,
                jump: true,
                aim_yaw: 0.0,
            })
        );
        assert_eq!(
            decode_client_message(
                r#"{"type":"input","sequence":2,"moveX":0.5,"moveZ":0.0,"jump":false}"#
            )
            .unwrap(),
            ClientMessage::Input(InputMessage {
                sequence: 2,
                move_x: 0.5,
                move_z: 0.0,
                jump: false,
                aim_yaw: 0.0,
            })
        );
        assert_eq!(
            decode_client_message(
                r#"{"type":"input","sequence":3,"moveX":0.0,"moveZ":0.0,"jump":false,"aimYaw":1.25}"#
            )
            .unwrap(),
            ClientMessage::Input(InputMessage {
                sequence: 3,
                move_x: 0.0,
                move_z: 0.0,
                jump: false,
                aim_yaw: 1.25,
            })
        );
        assert_eq!(
            decode_client_message(r#"{"type":"ping","nonce":42}"#).unwrap(),
            ClientMessage::Ping(PingMessage { nonce: 42 })
        );
    }

    #[test]
    fn rejects_unknown_fields_and_types() {
        let extra = decode_client_message(
            r#"{"type":"input","sequence":1,"moveX":0.0,"moveZ":0.0,"position":{"x":1}}"#,
        )
        .unwrap_err();
        assert_eq!(extra.code, ERROR_INVALID_MESSAGE);
        assert!(extra.close);

        let unknown = decode_client_message(r#"{"type":"fire","sequence":1}"#).unwrap_err();
        assert_eq!(unknown.code, ERROR_INVALID_MESSAGE);
    }

    #[test]
    fn rejects_invalid_sequence_ranges_and_axes() {
        for message in [
            r#"{"type":"input","sequence":0,"moveX":0.0,"moveZ":0.0,"jump":false}"#,
            r#"{"type":"input","sequence":9007199254740992,"moveX":0.0,"moveZ":0.0,"jump":false}"#,
            r#"{"type":"input","sequence":1,"moveX":1.5,"moveZ":0.0,"jump":false}"#,
            r#"{"type":"input","sequence":1,"moveX":1.0,"moveZ":1.0,"jump":false}"#,
            r#"{"type":"ping","nonce":9007199254740992}"#,
        ] {
            assert!(decode_client_message(message).is_err(), "{message}");
        }
    }

    #[test]
    fn rejects_oversized_messages() {
        let oversized = " ".repeat(MAX_CLIENT_MESSAGE_BYTES + 1);
        let error = decode_client_message(&oversized).unwrap_err();
        assert_eq!(error.code, ERROR_MESSAGE_TOO_LARGE);
        assert!(error.close);
    }

    #[test]
    fn serializes_camel_case_server_messages() {
        let hello = ServerMessage::Hello(ServerHelloMessage {
            product_version: "0.1.0".to_owned(),
            protocol_version: PROTOCOL_VERSION,
            player_id: 7,
            tick_rate: 60,
            snapshot_rate: 30,
            arena: ArenaMessage {
                half_extent: 24.0,
                height: 10.0,
                player_radius: 0.75,
            },
            server_tick: 12,
        })
        .encode()
        .unwrap();
        assert_eq!(
            hello,
            r#"{"type":"hello","productVersion":"0.1.0","protocolVersion":4,"playerId":7,"tickRate":60,"snapshotRate":30,"arena":{"halfExtent":24.0,"height":10.0,"playerRadius":0.75},"serverTick":12}"#
        );

        let snapshot = ServerMessage::Snapshot(WorldSnapshotMessage {
            server_tick: 5,
            snapshot_sequence: 2,
            players: vec![PlayerSnapshotMessage {
                player_id: 1,
                name: "PLAYER1".to_owned(),
                position: Vec3Message {
                    x: 1.0,
                    y: 2.0,
                    z: -3.0,
                },
                velocity: Vec3Message {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                lifecycle: LifecycleMessage::Active,
                health: 100,
                score: 3,
                last_input_sequence: Some(9),
                sleeping_start_tick: Some(12),
                grounded: true,
                aim_yaw: 0.0,
            }],
        })
        .encode()
        .unwrap();
        assert!(snapshot.contains(r#""snapshotSequence":2"#));
        assert!(snapshot.contains(r#""lifecycle":"active""#));
        assert!(snapshot.contains(r#""lastInputSequence":9"#));
        assert!(snapshot.contains(r#""grounded":true"#));
        assert!(snapshot.contains(r#""name":"PLAYER1""#));
        assert!(snapshot.contains(r#""health":100"#));
        assert!(snapshot.contains(r#""score":3"#));
        assert!(snapshot.contains(r#""sleepingStartTick":12"#));
    }

    #[test]
    fn input_validation_maps_errors() {
        let error = InputState::try_new(2.0, 0.0).unwrap_err();
        assert_eq!(error, InputValidationError::AxisOutOfRange);
        let error = decode_client_message(
            r#"{"type":"input","sequence":1,"moveX":0.6,"moveZ":0.8,"jump":false}"#,
        )
        .unwrap();
        let ClientMessage::Input(input) = error else {
            panic!("expected input");
        };
        assert_eq!(
            input.validate().unwrap().1,
            InputState::try_new(0.6, 0.8).unwrap()
        );
    }

    #[test]
    fn wake_command_decodes() {
        let message = decode_client_message(r#"{"type":"wakeCommand","sequence":7}"#).unwrap();
        assert_eq!(
            message,
            ClientMessage::WakeCommand(WakeCommandMessage { sequence: 7 })
        );
    }

    #[test]
    fn wake_command_rejects_unknown_fields() {
        let error =
            decode_client_message(r#"{"type":"wakeCommand","sequence":7,"bogus":1}"#).unwrap_err();
        assert!(error.close);
    }
}
