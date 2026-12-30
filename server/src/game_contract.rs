//! Shared Phase 1 gameplay contracts.
//!
//! This module is owned by the Lead. Simulation and networking code depend on
//! these types; transport serialization stays outside the simulation boundary.

/// Compatibility identifier for the Phase 2 client/server protocol.
pub const PROTOCOL_VERSION: u16 = 4;
pub const PRODUCT_VERSION: &str = "0.37.3";
pub const DEFAULT_TICK_RATE_HZ: u32 = 120;
pub const DEFAULT_SNAPSHOT_RATE_HZ: u32 = 30;
pub const DEFAULT_INPUT_RATE_HZ: u32 = 60;
pub const DEFAULT_MAX_CATCH_UP_STEPS: u32 = 8;
pub const DEFAULT_LISTEN_ADDR: &str = "127.0.0.1:10003";
pub const MAX_CLIENT_MESSAGE_BYTES: usize = 4096;

pub const ARENA_HALF_EXTENT: f32 = 24.0;
pub const ARENA_HEIGHT: f32 = 45.0;
pub const PLAYER_RADIUS: f32 = 0.75;

/// Right-handed world space: +Y up, one unit = one metre.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub struct PlayerId(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum LifecycleState {
    Active,
    Dead,
    Sleeping,
}

/// Where a server-authoritative hitscan beam or projectile struck a player:
/// head or body. The client never decides this; it is computed on the server
/// from the separate head and body hitboxes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HitLocation {
    Head,
    Body,
}

/// Separate head and body hitbox dimensions, configurable via the simulation
/// config. Hitboxes are separate from the visible character geometry; they
/// drive all server-authoritative hit registration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HitboxConfig {
    /// Head hitbox radius in metres, centred above the torso.
    pub head_radius_m: f32,
    /// Body hitbox radius in metres, centred on the torso.
    pub body_radius_m: f32,
    /// Vertical offset from the player's feet position to the head hitbox centre
    /// (up axis +Y).
    pub head_offset_y_m: f32,
    /// Vertical offset from the player's feet position to the body hitbox centre.
    pub body_offset_y_m: f32,
}

impl Default for HitboxConfig {
    fn default() -> Self {
        Self {
            head_radius_m: crate::sim::constants::HITBOX_HEAD_RADIUS_M,
            body_radius_m: crate::sim::constants::HITBOX_BODY_RADIUS_M,
            head_offset_y_m: crate::sim::constants::HITBOX_HEAD_OFFSET_Y_M,
            body_offset_y_m: crate::sim::constants::HITBOX_BODY_OFFSET_Y_M,
        }
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PlayerState {
    pub id: PlayerId,
    pub name: String,
    pub position: Vec3,
    pub velocity: Vec3,
    pub lifecycle: LifecycleState,
    pub health: i32,
    pub score: i32,
    pub last_input_sequence: Option<u64>,
    pub sleeping_start_tick: Option<u64>,
    /// True when the player is in contact with the arena floor (server-authoritative).
    pub grounded: bool,
    /// True when the player may jump again (set false on jump, true on jump release).
    pub jump_ready: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InputValidationError {
    NonFiniteAxis,
    AxisOutOfRange,
    MagnitudeOutOfRange,
}

impl core::fmt::Display for InputValidationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NonFiniteAxis => f.write_str("input axis must be finite"),
            Self::AxisOutOfRange => f.write_str("input axis must be in [-1, 1]"),
            Self::MagnitudeOutOfRange => f.write_str("combined input magnitude must not exceed 1"),
        }
    }
}

impl std::error::Error for InputValidationError {}

/// Validated world-space XZ movement intention. Y is never client-controlled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InputState {
    move_x: f32,
    move_z: f32,
    aim_yaw: f32,
}

impl InputState {
    pub const NEUTRAL: Self = Self {
        move_x: 0.0,
        move_z: 0.0,
        aim_yaw: 0.0,
    };

    pub fn try_new(move_x: f32, move_z: f32) -> Result<Self, InputValidationError> {
        if !move_x.is_finite() || !move_z.is_finite() {
            return Err(InputValidationError::NonFiniteAxis);
        }
        if !(-1.0..=1.0).contains(&move_x) || !(-1.0..=1.0).contains(&move_z) {
            return Err(InputValidationError::AxisOutOfRange);
        }
        if (move_x * move_x + move_z * move_z).sqrt() > 1.0 + 1.0e-4 {
            return Err(InputValidationError::MagnitudeOutOfRange);
        }
        Ok(Self {
            move_x,
            move_z,
            aim_yaw: 0.0,
        })
    }

    /// Adds the cosmetic camera yaw. Non-finite values are ignored.
    pub fn with_aim_yaw(mut self, aim_yaw: f32) -> Self {
        if aim_yaw.is_finite() {
            self.aim_yaw = aim_yaw;
        }
        self
    }

    pub const fn move_x(self) -> f32 {
        self.move_x
    }

    pub const fn move_z(self) -> f32 {
        self.move_z
    }

    pub const fn aim_yaw(self) -> f32 {
        self.aim_yaw
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputCommand {
    pub player_id: PlayerId,
    pub sequence: u64,
    pub state: InputState,
    /// Discrete jump intent (one jump per press; holding does not repeat).
    pub jump: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArenaConfig {
    pub half_extent: f32,
    pub height: f32,
    pub player_radius: f32,
}

impl Default for ArenaConfig {
    fn default() -> Self {
        Self {
            half_extent: ARENA_HALF_EXTENT,
            height: ARENA_HEIGHT,
            player_radius: PLAYER_RADIUS,
        }
    }
}

/// Axis-aligned obstacle volume in world space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    pub min: Vec3,
    pub max: Vec3,
}

/// Cover height = 1.5 × the 1.8 m gameplay character height. Kept low
/// enough that a 2.8 m jump can mount it.
pub const OBSTACLE_HEIGHT_M: f32 = 2.7;

/// Three rectangular dark-green metal cover blocks used by the live arena.
pub const ARENA_OBSTACLES: [Obstacle; 3] = [
    Obstacle {
        min: Vec3 {
            x: -11.0,
            y: 0.0,
            z: -2.0,
        },
        max: Vec3 {
            x: -8.0,
            y: OBSTACLE_HEIGHT_M,
            z: 2.0,
        },
    },
    Obstacle {
        min: Vec3 {
            x: 8.0,
            y: 0.0,
            z: -2.0,
        },
        max: Vec3 {
            x: 11.0,
            y: OBSTACLE_HEIGHT_M,
            z: 2.0,
        },
    },
    Obstacle {
        min: Vec3 {
            x: -2.0,
            y: 0.0,
            z: 9.0,
        },
        max: Vec3 {
            x: 2.0,
            y: OBSTACLE_HEIGHT_M,
            z: 12.0,
        },
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementConfig {
    pub gravity: f32,
    pub steering_acceleration: f32,
    pub jump_velocity: f32,
    pub air_control: f32,
    pub ground_friction: f32,
    pub max_walk_speed: f32,
    pub spawn_horizontal_speed: f32,
    pub spawn_vertical_speed: f32,
    pub wall_restitution: f32,
    pub floor_restitution: f32,
}

use crate::sim::constants::*;

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            gravity: GRAVITY_M_S2,
            steering_acceleration: STEERING_ACCELERATION_M_S2,
            jump_velocity: JUMP_VELOCITY_M_S,
            air_control: AIR_CONTROL_FACTOR,
            ground_friction: GROUND_FRICTION_M_S2,
            max_walk_speed: MAX_WALK_SPEED_M_S,
            spawn_horizontal_speed: MAX_WALK_SPEED_M_S * 2.0 / 3.0, // 4.0 m/s
            spawn_vertical_speed: 4.5,
            wall_restitution: WALL_RESTITUTION,
            floor_restitution: FLOOR_RESTITUTION,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimulationConfig {
    pub timestep_seconds: f32,
    pub arena: ArenaConfig,
    pub movement: MovementConfig,
    pub hitbox: HitboxConfig,
    /// Obstacles used by movement, hitscan and projectiles. Empty by default
    /// for deterministic tests; production populates `ARENA_OBSTACLES`.
    pub obstacles: Vec<Obstacle>,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            timestep_seconds: 1.0 / DEFAULT_TICK_RATE_HZ as f32,
            arena: ArenaConfig::default(),
            movement: MovementConfig::default(),
            hitbox: HitboxConfig::default(),
            obstacles: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StepAdvance {
    pub steps: u32,
    pub overrun: bool,
    pub dropped_steps: u64,
}

/// Accumulates real elapsed time into fixed physics steps (ADR-0006).
///
/// At most `max_catch_up_steps` are returned. Excess whole steps are counted
/// as an overrun and discarded while retaining only the sub-step remainder;
/// this prevents an unbounded catch-up spiral without hiding the overrun.
#[derive(Clone, Debug)]
pub struct FixedStepAccumulator {
    timestep_seconds: f64,
    max_catch_up_steps: u32,
    accumulator_seconds: f64,
    overruns: u64,
    dropped_steps: u64,
}

impl FixedStepAccumulator {
    pub fn new(timestep_seconds: f64, max_catch_up_steps: u32) -> Self {
        assert!(
            timestep_seconds.is_finite() && timestep_seconds > 0.0,
            "fixed timestep must be finite and positive"
        );
        assert!(max_catch_up_steps > 0, "catch-up bound must be positive");
        Self {
            timestep_seconds,
            max_catch_up_steps,
            accumulator_seconds: 0.0,
            overruns: 0,
            dropped_steps: 0,
        }
    }

    pub fn with_defaults(tick_rate_hz: u32) -> Self {
        Self::new(1.0 / f64::from(tick_rate_hz), DEFAULT_MAX_CATCH_UP_STEPS)
    }

    pub const fn timestep_seconds(&self) -> f64 {
        self.timestep_seconds
    }

    pub const fn max_catch_up_steps(&self) -> u32 {
        self.max_catch_up_steps
    }

    pub const fn accumulator_seconds(&self) -> f64 {
        self.accumulator_seconds
    }

    pub const fn overruns(&self) -> u64 {
        self.overruns
    }

    pub const fn dropped_steps(&self) -> u64 {
        self.dropped_steps
    }

    pub fn reset(&mut self) {
        self.accumulator_seconds = 0.0;
    }

    pub fn advance(&mut self, elapsed_seconds: f64) -> StepAdvance {
        let elapsed_seconds = if elapsed_seconds.is_finite() && elapsed_seconds > 0.0 {
            elapsed_seconds
        } else {
            0.0
        };
        self.accumulator_seconds += elapsed_seconds;

        let mut steps = 0;
        while steps < self.max_catch_up_steps && self.accumulator_seconds >= self.timestep_seconds {
            self.accumulator_seconds -= self.timestep_seconds;
            steps += 1;
        }

        let mut dropped_steps = 0;
        if self.accumulator_seconds >= self.timestep_seconds {
            let pending = (self.accumulator_seconds / self.timestep_seconds).floor();
            dropped_steps = if pending >= u64::MAX as f64 {
                u64::MAX
            } else {
                (pending as u64).max(1)
            };
            self.accumulator_seconds %= self.timestep_seconds;
            self.overruns = self.overruns.saturating_add(1);
            self.dropped_steps = self.dropped_steps.saturating_add(dropped_steps);
        }

        StepAdvance {
            steps,
            overrun: dropped_steps > 0,
            dropped_steps,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimulationSnapshot {
    pub tick: u64,
    pub players: Vec<PlayerState>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SimulationError {
    PlayerAlreadyExists(PlayerId),
    PlayerNotFound(PlayerId),
    /// Player exists but is dead/sleeping and cannot perform the action.
    PlayerNotActive(PlayerId),
    InvalidInput(InputValidationError),
    StaleInput {
        last: Option<u64>,
        received: u64,
    },
}

impl core::fmt::Display for SimulationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::PlayerAlreadyExists(id) => write!(f, "player {} already exists", id.0),
            Self::PlayerNotFound(id) => write!(f, "player {} does not exist", id.0),
            Self::PlayerNotActive(id) => {
                write!(f, "player {} is not active", id.0)
            }
            Self::InvalidInput(error) => write!(f, "invalid input: {error}"),
            Self::StaleInput { last, received } => {
                write!(f, "stale input sequence {received}; last accepted {last:?}")
            }
        }
    }
}

impl std::error::Error for SimulationError {}

impl From<InputValidationError> for SimulationError {
    fn from(value: InputValidationError) -> Self {
        Self::InvalidInput(value)
    }
}

impl From<crate::sim::nailgun::NailgunError> for SimulationError {
    fn from(_: crate::sim::nailgun::NailgunError) -> Self {
        Self::InvalidInput(InputValidationError::AxisOutOfRange)
    }
}

/// Public simulation API implemented by `sim::Simulation`.
pub trait SimulationApi {
    fn new(config: SimulationConfig) -> Self;
    fn config(&self) -> &SimulationConfig;
    fn add_player(&mut self, id: PlayerId) -> Result<(), SimulationError>;
    fn remove_player(&mut self, id: PlayerId) -> Result<(), SimulationError>;
    fn set_input(&mut self, command: InputCommand) -> Result<(), SimulationError>;
    fn step(&mut self);
    fn tick(&self) -> u64;
    fn player(&self, id: PlayerId) -> Option<&PlayerState>;
    fn player_mut(&mut self, id: PlayerId) -> Option<&mut PlayerState>;
    fn snapshot(&self) -> SimulationSnapshot;
    fn respawn_player(&mut self, id: PlayerId, tick: u64) -> Result<RespawnEvent, SimulationError>;
    fn take_projectile_spawns(&mut self) -> Vec<ProjectileState>;
    fn take_damage_events(&mut self) -> Vec<DamageEvent>;
    fn take_death_events(&mut self) -> Vec<DeathEvent>;
    fn take_respawn_events(&mut self) -> Vec<RespawnEvent>;
    fn fire_nailgun(
        &mut self,
        player_id: PlayerId,
        aim_direction: Vec3,
        sequence: u64,
        tick: u64,
    ) -> Result<ShotResult, SimulationError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_step_accumulator_bounds_catch_up_and_reports_overruns() {
        let dt = 1.0 / 120.0;
        let mut accumulator = FixedStepAccumulator::with_defaults(120);
        assert_eq!(accumulator.timestep_seconds(), dt);
        assert_eq!(accumulator.max_catch_up_steps(), 8);

        let advance = accumulator.advance(dt * 3.0);
        assert_eq!(advance.steps, 3);
        assert!(!advance.overrun);
        assert_eq!(advance.dropped_steps, 0);

        let advance = accumulator.advance(dt * 20.0);
        assert_eq!(advance.steps, 8);
        assert!(advance.overrun);
        assert_eq!(advance.dropped_steps, 12);
        assert_eq!(accumulator.overruns(), 1);
        assert_eq!(accumulator.dropped_steps(), 12);
        assert!(accumulator.accumulator_seconds() < dt);

        accumulator.reset();
        assert_eq!(accumulator.accumulator_seconds(), 0.0);
        assert_eq!(accumulator.advance(dt * 0.5).steps, 0);
        assert_eq!(accumulator.advance(f64::NAN).steps, 0);
    }

    #[test]
    fn input_validation_rejects_malformed_ranges() {
        assert!(InputState::try_new(0.0, 0.0).is_ok());
        assert!(InputState::try_new(1.0, 0.0).is_ok());
        assert!(InputState::try_new(0.6, 0.8).is_ok());
        assert_eq!(
            InputState::try_new(f32::NAN, 0.0),
            Err(InputValidationError::NonFiniteAxis)
        );
        assert_eq!(
            InputState::try_new(1.1, 0.0),
            Err(InputValidationError::AxisOutOfRange)
        );
        assert_eq!(
            InputState::try_new(1.0, 1.0),
            Err(InputValidationError::MagnitudeOutOfRange)
        );
    }

    #[test]
    fn cover_blocks_are_2_7m_tall() {
        assert!((OBSTACLE_HEIGHT_M - 2.7).abs() < f32::EPSILON);
        assert_eq!(ARENA_OBSTACLES.len(), 3);
        for obstacle in ARENA_OBSTACLES {
            assert_eq!(obstacle.min.y, 0.0);
            assert!((obstacle.max.y - OBSTACLE_HEIGHT_M).abs() < f32::EPSILON);
        }
    }
}

/* ========================================================================
Phase 2 combat contracts (Lead-owned).
These types are shared between client and server via the protocol.
======================================================================== */

/** Weapon identifier. */
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponId {
    Railgun,
    Nailgun,
}

/** Weapon selection state for a player. */
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponState {
    pub selected: WeaponId,
    pub railgun_charge_start_tick: Option<u64>,
    /// Server tick at which post-shot recovery ends (exclusive boundary for firing).
    pub railgun_recovery_end_tick: Option<u64>,
}

/** Client → server: weapon selection intent. */
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WeaponSelection {
    pub weapon_id: WeaponId,
}

/** Client → server: fire command intent. */
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct FireCommand {
    pub sequence: u64,
    pub weapon_id: WeaponId,
    pub aim_direction: Vec3,
    pub view_tick: u64,
}

/** Server → client: confirmed shot result. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ShotResult {
    pub sequence: u64,
    pub shooter_id: PlayerId,
    pub weapon_id: WeaponId,
    pub origin: Vec3,
    pub end: Vec3,
    pub hit: bool,
    pub target_id: Option<PlayerId>,
    pub server_tick: u64,
}

/** Server → client: authoritative damage event. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DamageEvent {
    pub event_id: u64,
    pub attacker_id: PlayerId,
    pub target_id: PlayerId,
    pub damage: i32,
    pub remaining_health: i32,
    pub knockback: Vec3,
    pub server_tick: u64,
    /// Which hitbox was struck: head or body. Server-authoritative.
    pub hit_location: HitLocation,
}

/** Server → client: player death. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DeathEvent {
    pub player_id: PlayerId,
    pub server_tick: u64,
}

/** Server → client: player respawn. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct RespawnEvent {
    pub player_id: PlayerId,
    pub server_tick: u64,
}

/** Server → client: health pickup event. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct PickupEvent {
    pub pickup_id: u64,
    pub collected_by: Option<PlayerId>,
    pub server_tick: u64,
}

/** Server → client: projectile state snapshot entry. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct ProjectileState {
    pub projectile_id: u64,
    pub owner_id: PlayerId,
    pub position: Vec3,
    pub velocity: Vec3,
    pub weapon_id: WeaponId,
}

/** Server → client: health pickup snapshot entry. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct HealthPickupState {
    pub pickup_id: u64,
    pub position: Vec3,
    pub collected: bool,
}

/** Extended world snapshot with combat state. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct CombatSnapshot {
    pub server_tick: u64,
    pub snapshot_sequence: u64,
    pub players: Vec<PlayerState>,
    pub projectiles: Vec<ProjectileState>,
    pub health_pickups: Vec<HealthPickupState>,
}

/** Default weapon state for a new player. */
pub const DEFAULT_WEAPON_STATE: WeaponState = WeaponState {
    selected: WeaponId::Railgun,
    railgun_charge_start_tick: None,
    railgun_recovery_end_tick: None,
};

/** Legacy railgun charge duration; firing no longer waits for a charge. */
pub const RAILGUN_CHARGE_MS: u64 = 0;
/** Railgun post-shot recovery duration in milliseconds (authoritative). */
pub const RAILGUN_RECOVERY_MS: u64 = 3000;

/** Nailgun minimum fire interval in milliseconds (4 shots/second = 250ms). */
pub const NAILGUN_FIRE_INTERVAL_MS: u64 = 250;

/** Railgun damage per hit. */
pub const RAILGUN_DAMAGE: i32 = 100;

/** Nailgun damage per hit. */
pub const NAILGUN_DAMAGE: i32 = 5;

/** Nailgun headshot damage in HP (a body hit is `NAILGUN_DAMAGE` = 5 HP). */
pub const NAILGUN_HEADSHOT_DAMAGE: i32 = 30;

/** Default health at spawn/respawn. */
pub const DEFAULT_HEALTH: i32 = 100;

/** Maximum sleeping duration in milliseconds (5 seconds). */
pub const SLEEPING_MAX_MS: u64 = 5000;

/** Client → server: wake/respawn intent from sleeping or dead state. */
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub struct WakeCommand {
    pub sequence: u64,
}

/** Server → client: player entered sleeping state. */
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub struct SleepingEvent {
    pub player_id: PlayerId,
    pub sleeping_start_tick: u64,
    pub max_sleeping_ms: u64,
}
