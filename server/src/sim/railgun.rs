//! Railgun charge timing, fire validation and knockback.
//!
//! The railgun is a server-authoritative hitscan weapon. Charge duration,
//! tick rate and knockback magnitude are configurable so the unresolved
//! charge-input semantics (ADR-0010) can be settled independently of this
//! module. All hit, damage and knockback decisions are made here on the
//! server; clients cannot claim a hit.

use crate::game_contract::{
    ArenaConfig, DamageEvent, FireCommand, Obstacle, PlayerId, ShotResult, Vec3, WeaponId,
    WeaponState, RAILGUN_CHARGE_MS, RAILGUN_DAMAGE, RAILGUN_RECOVERY_MS,
};
use crate::sim::hitbox::PlayerHitboxes;
use crate::sim::hitscan::{trace_beam_with_obstacles, PlayerHitboxTarget};
use crate::sim::weapon_path::FiringSnapshot;

/// Default knockback impulse magnitude applied to a hit target (m/s).
const DEFAULT_KNOCKBACK_MAGNITUDE: f32 = 8.0;

/// Default simulation tick rate in Hz, used to convert charge duration from
/// milliseconds to ticks.
const DEFAULT_TICK_RATE_HZ: u32 = 120;

/// Error returned by railgun operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RailgunError {
    /// The player does not have the railgun selected.
    WeaponNotRailgun,
    /// The railgun charge is not yet complete.
    ChargeNotComplete,
    /// The railgun is still in post-shot recovery.
    RecoveryNotComplete,
    /// The targeted player was not found.
    PlayerNotFound(PlayerId),
    /// A duplicate or replayed fire command sequence was received.
    DuplicateFireCommand { last: u64, received: u64 },
    /// The aim direction is not a valid non-zero finite vector.
    InvalidAimDirection,
}

/// Outcome of a validated railgun shot.
#[derive(Clone, Debug, PartialEq)]
pub struct RailgunFireResult {
    /// The authoritative shot result to broadcast to clients.
    pub shot_result: ShotResult,
    /// The damage event to apply, if a player was hit.
    pub damage_event: Option<DamageEvent>,
    /// Knockback vector to apply to the target (if any).
    pub knockback: Vec3,
}

/// Server-authoritative railgun logic.
pub struct Railgun {
    /// Charge duration in milliseconds.
    charge_duration_ms: u64,
    /// Post-shot recovery duration in milliseconds.
    recovery_duration_ms: u64,
    /// Simulation tick rate in Hz, used to convert ms to ticks.
    tick_rate_hz: u32,
    /// Knockback impulse magnitude applied to a hit target (m/s).
    knockback_magnitude: f32,
    /// Last processed fire command sequence per player, for duplicate
    /// detection. `None` means the player has never fired.
    last_fire_sequence: std::collections::BTreeMap<PlayerId, Option<u64>>,
    /// Monotonically increasing damage event ID counter.
    next_event_id: u64,
}

impl Railgun {
    /// Creates a railgun with the given charge duration and tick rate.
    pub fn new(charge_duration_ms: u64, tick_rate_hz: u32) -> Self {
        Self::with_recovery(
            charge_duration_ms,
            RAILGUN_RECOVERY_MS,
            tick_rate_hz,
            DEFAULT_KNOCKBACK_MAGNITUDE,
        )
    }

    /// Creates a railgun with defaults (`RAILGUN_CHARGE_MS`, 120 Hz).
    pub fn with_defaults() -> Self {
        Self::with_recovery(
            RAILGUN_CHARGE_MS,
            RAILGUN_RECOVERY_MS,
            DEFAULT_TICK_RATE_HZ,
            DEFAULT_KNOCKBACK_MAGNITUDE,
        )
    }

    fn with_recovery(
        charge_duration_ms: u64,
        recovery_duration_ms: u64,
        tick_rate_hz: u32,
        knockback_magnitude: f32,
    ) -> Self {
        Self {
            charge_duration_ms,
            recovery_duration_ms,
            tick_rate_hz,
            knockback_magnitude,
            last_fire_sequence: std::collections::BTreeMap::new(),
            next_event_id: 1,
        }
    }

    /// Charge duration in milliseconds.
    pub fn charge_duration_ms(&self) -> u64 {
        self.charge_duration_ms
    }

    /// Post-shot recovery duration in milliseconds.
    pub fn recovery_duration_ms(&self) -> u64 {
        self.recovery_duration_ms
    }

    /// Charge duration in simulation ticks, rounded up.
    pub fn charge_duration_ticks(&self) -> u64 {
        let timestep_ms = 1000.0 / f64::from(self.tick_rate_hz);
        (self.charge_duration_ms as f64 / timestep_ms).ceil() as u64
    }

    /// Recovery duration in simulation ticks, rounded up.
    pub fn recovery_duration_ticks(&self) -> u64 {
        let timestep_ms = 1000.0 / f64::from(self.tick_rate_hz);
        (self.recovery_duration_ms as f64 / timestep_ms).ceil() as u64
    }

    /// Returns the tick at which a charge begun at `start_tick` completes.
    pub fn charge_complete_tick(&self, start_tick: u64) -> u64 {
        start_tick.saturating_add(self.charge_duration_ticks())
    }

    /// Returns the tick at which post-shot recovery ends (firing becomes allowed).
    pub fn recovery_end_tick(&self, fire_tick: u64) -> u64 {
        fire_tick.saturating_add(self.recovery_duration_ticks())
    }

    /// Returns `true` if the railgun is still in post-shot recovery.
    pub fn is_in_recovery(&self, weapon_state: &WeaponState, current_tick: u64) -> bool {
        match weapon_state.railgun_recovery_end_tick {
            Some(end) => current_tick < end,
            None => false,
        }
    }

    /// Returns `true` if the railgun charge is complete at `current_tick`.
    ///
    /// A charge is only in progress when
    /// [`WeaponState::railgun_charge_start_tick`] is `Some`.
    pub fn is_charge_complete(&self, weapon_state: &WeaponState, current_tick: u64) -> bool {
        match weapon_state.railgun_charge_start_tick {
            Some(start) => current_tick >= self.charge_complete_tick(start),
            None => false,
        }
    }

    /// Records that the player began charging at `tick`.
    ///
    /// The exact input trigger (press vs release) is ADR-0010 and is left to
    /// the caller; this module only tracks the timing once charging begins.
    pub fn start_charge(&self, weapon_state: &mut WeaponState, tick: u64) {
        weapon_state.railgun_charge_start_tick = Some(tick);
    }

    /// Clears any in-progress charge state.
    pub fn clear_charge(&self, weapon_state: &mut WeaponState) {
        weapon_state.railgun_charge_start_tick = None;
    }

    /// Clears post-shot recovery state.
    pub fn clear_recovery(&self, weapon_state: &mut WeaponState) {
        weapon_state.railgun_recovery_end_tick = None;
    }

    /// Validates and executes a railgun fire command.
    ///
    /// # Validation
    /// - The railgun must be selected.
    /// - The fire command sequence must be strictly newer than the last
    ///   processed sequence for this player (duplicate/replay protection).
    /// - The railgun must not be in post-shot recovery.
    /// - The aim direction must be a valid non-zero finite vector.
    ///
    /// On success, the charge is cleared, recovery is started, and a
    /// [`ShotResult`] plus an optional [`DamageEvent`] with knockback are
    /// returned.
    #[allow(clippy::too_many_arguments)]
    pub fn fire(
        &mut self,
        weapon_state: &mut WeaponState,
        shooter_position: Vec3,
        shooter_id: PlayerId,
        other_players: &[(PlayerId, PlayerHitboxes, i32)],
        arena: &ArenaConfig,
        command: &FireCommand,
        server_tick: u64,
    ) -> Result<RailgunFireResult, RailgunError> {
        self.fire_with_obstacles(
            weapon_state,
            shooter_position,
            shooter_id,
            other_players,
            arena,
            command,
            server_tick,
            &[],
        )
    }

    /// Variant of [`Self::fire`] that also treats obstacle volumes as solid
    /// beam blockers.
    #[allow(clippy::too_many_arguments)]
    pub fn fire_with_obstacles(
        &mut self,
        weapon_state: &mut WeaponState,
        shooter_position: Vec3,
        shooter_id: PlayerId,
        other_players: &[(PlayerId, PlayerHitboxes, i32)],
        arena: &ArenaConfig,
        command: &FireCommand,
        server_tick: u64,
        obstacles: &[Obstacle],
    ) -> Result<RailgunFireResult, RailgunError> {
        let firing = FiringSnapshot::from_world_ray(shooter_position, command.aim_direction)
            .ok_or(RailgunError::InvalidAimDirection)?;
        self.fire_with_snapshot(
            weapon_state,
            &firing,
            shooter_id,
            other_players,
            arena,
            command.sequence,
            server_tick,
            obstacles,
        )
    }

    /// Resolves a hitscan shot from an immutable firing-time snapshot.
    ///
    /// The ray origin and direction come exclusively from `firing`; the
    /// shooter's position, orientation, and velocity are not consulted after
    /// this snapshot is captured.
    #[allow(clippy::too_many_arguments)]
    pub fn fire_with_snapshot(
        &mut self,
        weapon_state: &mut WeaponState,
        firing: &FiringSnapshot,
        shooter_id: PlayerId,
        other_players: &[(PlayerId, PlayerHitboxes, i32)],
        arena: &ArenaConfig,
        sequence: u64,
        server_tick: u64,
        obstacles: &[Obstacle],
    ) -> Result<RailgunFireResult, RailgunError> {
        if weapon_state.selected != WeaponId::Railgun {
            return Err(RailgunError::WeaponNotRailgun);
        }

        // Duplicate/replayed fire command protection: a sequence must be
        // strictly newer than the last accepted one for this player. `None`
        // means the player has never fired, so any sequence (including 0) is
        // accepted the first time.
        let last = self.last_fire_sequence.get(&shooter_id).copied().flatten();
        if let Some(last_sequence) = last {
            if sequence <= last_sequence {
                return Err(RailgunError::DuplicateFireCommand {
                    last: last_sequence,
                    received: sequence,
                });
            }
        }

        if self.is_in_recovery(weapon_state, server_tick) {
            return Err(RailgunError::RecoveryNotComplete);
        }

        let aim_direction = normalize_direction(firing.direction)?;
        let origin = firing.origin;

        // Build head/body hitbox targets for the hitscan trace.
        let targets: Vec<PlayerHitboxTarget> = other_players
            .iter()
            .map(|(id, hitboxes, _health)| PlayerHitboxTarget {
                id: *id,
                head: hitboxes.head,
                body: hitboxes.body,
            })
            .collect();

        let scan = trace_beam_with_obstacles(
            origin,
            aim_direction,
            &targets,
            arena,
            shooter_id,
            obstacles,
        );

        // Clear the charge and start post-shot recovery.
        self.clear_charge(weapon_state);
        weapon_state.railgun_recovery_end_tick = Some(self.recovery_end_tick(server_tick));

        // Record the accepted sequence so duplicates are rejected.
        self.last_fire_sequence.insert(shooter_id, Some(sequence));

        let shot_result = ShotResult {
            sequence,
            shooter_id,
            weapon_id: WeaponId::Railgun,
            origin,
            end: scan.hit_point,
            hit: scan.hit,
            target_id: scan.target_id,
            server_tick,
        };

        let (damage_event, knockback) = if let Some(target_id) = scan.target_id {
            let (target_hitboxes, target_health) = other_players
                .iter()
                .find(|(id, _, _)| *id == target_id)
                .map(|(_, hitboxes, health)| (hitboxes, *health))
                .ok_or(RailgunError::PlayerNotFound(target_id))?;

            let knockback = compute_knockback(
                origin,
                target_hitboxes.body.position,
                aim_direction,
                self.knockback_magnitude,
            );

            let hit_location = scan
                .hit_location
                .expect("hit location must be set when a player is hit");

            let damage_event = DamageEvent {
                event_id: self.next_event_id,
                attacker_id: shooter_id,
                target_id,
                damage: RAILGUN_DAMAGE,
                remaining_health: target_health.saturating_sub(RAILGUN_DAMAGE),
                knockback,
                server_tick,
                hit_location,
            };
            self.next_event_id = self.next_event_id.saturating_add(1);
            (Some(damage_event), knockback)
        } else {
            (None, Vec3::ZERO)
        };

        Ok(RailgunFireResult {
            shot_result,
            damage_event,
            knockback,
        })
    }
}

/// Normalizes a direction vector, returning an error if it is not finite and
/// non-zero.
fn normalize_direction(direction: Vec3) -> Result<Vec3, RailgunError> {
    crate::sim::weapon_path::normalize_aim(direction).ok_or(RailgunError::InvalidAimDirection)
}

/// Computes the knockback vector: direction from shooter to target, scaled by
/// `magnitude`. If shooter and target coincide, falls back to the aim
/// direction.
fn compute_knockback(
    shooter_position: Vec3,
    target_position: Vec3,
    aim_direction: Vec3,
    magnitude: f32,
) -> Vec3 {
    let diff = Vec3 {
        x: target_position.x - shooter_position.x,
        y: target_position.y - shooter_position.y,
        z: target_position.z - shooter_position.z,
    };
    let length_squared = diff.x * diff.x + diff.y * diff.y + diff.z * diff.z;
    let direction = if length_squared > 0.0 && length_squared.is_finite() {
        let length = length_squared.sqrt();
        Vec3 {
            x: diff.x / length,
            y: diff.y / length,
            z: diff.z / length,
        }
    } else {
        aim_direction
    };
    Vec3 {
        x: direction.x * magnitude,
        y: direction.y * magnitude,
        z: direction.z * magnitude,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::HitLocation;
    use crate::sim::hitbox::Hitbox;

    fn default_arena() -> ArenaConfig {
        ArenaConfig::default()
    }

    fn player(id: u64, x: f32, y: f32, z: f32, health: i32) -> (PlayerId, PlayerHitboxes, i32) {
        let config = crate::game_contract::HitboxConfig::default();
        let hitboxes = PlayerHitboxes {
            head: Hitbox {
                position: Vec3::new(x, y + config.head_offset_y_m, z),
                radius: config.head_radius_m,
            },
            body: Hitbox {
                position: Vec3::new(x, y + config.body_offset_y_m, z),
                radius: config.body_radius_m,
            },
        };
        (PlayerId(id), hitboxes, health)
    }

    fn fire_command(sequence: u64, aim: Vec3, view_tick: u64) -> FireCommand {
        FireCommand {
            sequence,
            weapon_id: WeaponId::Railgun,
            aim_direction: aim,
            view_tick,
        }
    }

    #[test]
    fn charge_duration_is_zero_by_default() {
        let railgun = Railgun::with_defaults();
        assert_eq!(railgun.charge_duration_ms(), RAILGUN_CHARGE_MS);
        assert_eq!(railgun.charge_duration_ms(), 0);
    }

    #[test]
    fn charge_duration_ticks_are_zero() {
        let railgun = Railgun::with_defaults();
        assert_eq!(railgun.charge_duration_ticks(), 0);
    }

    #[test]
    fn charge_completes_immediately() {
        let railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: None,
            railgun_recovery_end_tick: None,
        };
        railgun.start_charge(&mut weapon_state, 100);
        assert!(railgun.is_charge_complete(&weapon_state, 100));
    }

    #[test]
    fn charge_complete_at_start_tick() {
        let railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: None,
            railgun_recovery_end_tick: None,
        };
        railgun.start_charge(&mut weapon_state, 100);
        assert!(railgun.is_charge_complete(&weapon_state, 100));
        assert!(railgun.is_charge_complete(&weapon_state, 100 + 1));
    }

    #[test]
    fn no_charge_means_not_complete() {
        let railgun = Railgun::with_defaults();
        let weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: None,
            railgun_recovery_end_tick: None,
        };
        assert!(!railgun.is_charge_complete(&weapon_state, 10_000));
    }

    #[test]
    fn fire_rejects_when_railgun_not_selected() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Nailgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let result = railgun.fire(
            &mut weapon_state,
            Vec3::ZERO,
            PlayerId(1),
            &[],
            &default_arena(),
            &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
            1000,
        );
        assert_eq!(result, Err(RailgunError::WeaponNotRailgun));
    }

    #[test]
    fn fire_succeeds_without_waiting_for_charge() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(100),
            railgun_recovery_end_tick: None,
        };
        let result = railgun.fire(
            &mut weapon_state,
            Vec3::ZERO,
            PlayerId(1),
            &[],
            &default_arena(),
            &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
            100,
        );
        assert!(result.is_ok());
    }

    #[test]
    fn fire_hits_player_body_and_applies_damage() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        // Shooter at body-hitbox height (feet_y + body_offset_y = 0 + 0.90).
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        // Target feet on the floor; body hitbox centre at y = 0.90.
        let other_players = vec![player(2, 10.0, 0.0, 0.0, 100)];

        let result = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
                300, // charge complete (0 + 240 <= 300)
            )
            .unwrap();

        assert!(result.shot_result.hit);
        assert_eq!(result.shot_result.target_id, Some(PlayerId(2)));
        assert_eq!(result.shot_result.sequence, 1);
        assert_eq!(result.shot_result.server_tick, 300);

        let damage_event = result.damage_event.expect("damage event on hit");
        assert_eq!(damage_event.attacker_id, PlayerId(1));
        assert_eq!(damage_event.target_id, PlayerId(2));
        assert_eq!(damage_event.damage, RAILGUN_DAMAGE);
        assert_eq!(damage_event.remaining_health, 0); // 100 - 100
        assert_eq!(damage_event.server_tick, 300);
        assert_eq!(damage_event.hit_location, HitLocation::Body);

        // Knockback points from shooter to target (+X).
        assert!((result.knockback.x - DEFAULT_KNOCKBACK_MAGNITUDE).abs() < 1e-3);
        assert!(result.knockback.y.abs() < 1e-3);
        assert!(result.knockback.z.abs() < 1e-3);

        // Charge cleared after firing.
        assert!(weapon_state.railgun_charge_start_tick.is_none());
    }

    #[test]
    fn fire_hits_player_head_records_headshot() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        // Shooter at head-hitbox height (feet_y + head_offset_y = 0 + 1.45).
        let shooter_position = Vec3::new(0.0, 1.45, 0.0);
        // Target feet on the floor; head hitbox centre at y = 1.45.
        let other_players = vec![player(2, 10.0, 0.0, 0.0, 100)];

        let result = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
                300,
            )
            .unwrap();

        assert!(result.shot_result.hit);
        assert_eq!(result.shot_result.target_id, Some(PlayerId(2)));
        let damage_event = result.damage_event.expect("damage event on hit");
        assert_eq!(damage_event.hit_location, HitLocation::Head);
    }

    #[test]
    fn fire_miss_produces_no_damage_event() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        // Player far off to the side (+Z), not in the beam path (+X).
        let other_players = vec![player(2, 0.0, 0.0, 50.0, 100)];

        let result = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(2, Vec3::new(1.0, 0.0, 0.0), 100),
                300,
            )
            .unwrap();

        assert!(!result.shot_result.hit);
        assert_eq!(result.shot_result.target_id, None);
        assert!(result.damage_event.is_none());
    }

    #[test]
    fn duplicate_fire_command_is_rejected() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        let other_players = vec![player(2, 10.0, 0.0, 0.0, 100)];

        // First shot succeeds.
        railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(5, Vec3::new(1.0, 0.0, 0.0), 100),
                300,
            )
            .unwrap();

        // Replaying the same sequence is rejected.
        let result = railgun.fire(
            &mut weapon_state,
            shooter_position,
            PlayerId(1),
            &other_players,
            &default_arena(),
            &fire_command(5, Vec3::new(1.0, 0.0, 0.0), 100),
            300,
        );
        assert_eq!(
            result,
            Err(RailgunError::DuplicateFireCommand {
                last: 5,
                received: 5
            })
        );

        // An older sequence is also rejected.
        let result = railgun.fire(
            &mut weapon_state,
            shooter_position,
            PlayerId(1),
            &other_players,
            &default_arena(),
            &fire_command(3, Vec3::new(1.0, 0.0, 0.0), 100),
            300,
        );
        assert_eq!(
            result,
            Err(RailgunError::DuplicateFireCommand {
                last: 5,
                received: 3
            })
        );
    }

    #[test]
    fn sequence_zero_is_allowed_then_duplicate_protection_applies() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        let other_players = vec![];

        // Sequence 0 is accepted (no previous sequence).
        let result = railgun.fire(
            &mut weapon_state,
            shooter_position,
            PlayerId(1),
            &other_players,
            &default_arena(),
            &fire_command(0, Vec3::new(1.0, 0.0, 0.0), 100),
            300,
        );
        assert!(result.is_ok());

        // Replaying sequence 0 is now a duplicate.
        let result = railgun.fire(
            &mut weapon_state,
            shooter_position,
            PlayerId(1),
            &other_players,
            &default_arena(),
            &fire_command(0, Vec3::new(1.0, 0.0, 0.0), 100),
            300,
        );
        assert_eq!(
            result,
            Err(RailgunError::DuplicateFireCommand {
                last: 0,
                received: 0
            })
        );
    }

    #[test]
    fn invalid_aim_direction_is_rejected() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };

        let result = railgun.fire(
            &mut weapon_state,
            Vec3::ZERO,
            PlayerId(1),
            &[],
            &default_arena(),
            &fire_command(1, Vec3::new(0.0, 0.0, 0.0), 100),
            300,
        );
        assert_eq!(result, Err(RailgunError::InvalidAimDirection));

        let result = railgun.fire(
            &mut weapon_state,
            Vec3::ZERO,
            PlayerId(1),
            &[],
            &default_arena(),
            &fire_command(1, Vec3::new(f32::NAN, 0.0, 0.0), 100),
            300,
        );
        assert_eq!(result, Err(RailgunError::InvalidAimDirection));
    }

    #[test]
    fn closest_player_is_hit_when_multiple_in_path() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        let other_players = vec![
            player(3, 20.0, 0.0, 0.0, 100), // farther
            player(2, 10.0, 0.0, 0.0, 100), // closer
        ];

        let result = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
                300,
            )
            .unwrap();

        assert!(result.shot_result.hit);
        assert_eq!(result.shot_result.target_id, Some(PlayerId(2)));
        let damage_event = result.damage_event.unwrap();
        assert_eq!(damage_event.target_id, PlayerId(2));
    }

    #[test]
    fn wall_blocks_shot_behind_arena() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        // Player beyond the arena wall (half extent is 24 m).
        let other_players = vec![player(2, 100.0, 0.0, 0.0, 100)];

        let result = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
                300,
            )
            .unwrap();

        assert!(!result.shot_result.hit);
        assert_eq!(result.shot_result.target_id, None);
        assert!(result.damage_event.is_none());
    }

    #[test]
    fn knockback_points_from_shooter_to_target() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        // Shooter at body-hitbox height, target to the north (+Z).
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        let other_players = vec![player(2, 0.0, 0.0, 10.0, 100)];

        let result = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(1, Vec3::new(0.0, 0.0, 1.0), 100),
                300,
            )
            .unwrap();

        let damage_event = result.damage_event.unwrap();
        assert!((damage_event.knockback.z - DEFAULT_KNOCKBACK_MAGNITUDE).abs() < 1e-3);
        assert!(damage_event.knockback.x.abs() < 1e-3);
        assert!(damage_event.knockback.y.abs() < 1e-3);
    }

    #[test]
    fn firing_snapshot_fixes_railgun_origin_and_direction() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: None,
            railgun_recovery_end_tick: None,
        };
        let mut shooter_position = Vec3::new(0.0, 0.90, 0.0);
        let mut aim = Vec3::new(1.0, 0.0, 0.0);
        let firing = FiringSnapshot::from_world_ray(shooter_position, aim).unwrap();
        let captured_origin = firing.origin;
        let other_players = vec![player(2, 10.0, 0.0, 0.0, 100)];

        let result = railgun
            .fire_with_snapshot(
                &mut weapon_state,
                &firing,
                PlayerId(1),
                &other_players,
                &default_arena(),
                1,
                300,
                &[],
            )
            .unwrap();
        let resolved_end = result.shot_result.end;

        // Shooter translation and camera/aim rotation after firing cannot
        // alter the already-resolved hitscan or its captured ray.
        shooter_position = Vec3::new(-12.0, 8.0, 6.0);
        aim = Vec3::new(-1.0, 0.0, 1.0);
        assert_ne!(shooter_position, captured_origin);
        assert_ne!(normalize_direction(aim).unwrap(), firing.direction);
        assert_eq!(firing.origin, captured_origin);
        assert_eq!(result.shot_result.origin, captured_origin);
        assert_eq!(result.shot_result.end, resolved_end);
        assert!(result.shot_result.hit);
        assert_eq!(result.shot_result.target_id, Some(PlayerId(2)));
    }

    #[test]
    fn recovery_duration_is_3000_ms_by_default() {
        let railgun = Railgun::with_defaults();
        assert_eq!(railgun.recovery_duration_ms(), RAILGUN_RECOVERY_MS);
        assert_eq!(railgun.recovery_duration_ms(), 3000);
        // 3000 ms / (1000/120 ms per tick) = 360 ticks.
        assert_eq!(railgun.recovery_duration_ticks(), 360);
    }

    #[test]
    fn fire_sets_recovery_and_clears_charge() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        let other_players = vec![player(2, 10.0, 0.0, 0.0, 100)];

        let result = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
                300,
            )
            .unwrap();

        assert!(result.shot_result.hit);
        assert_eq!(weapon_state.railgun_charge_start_tick, None);
        assert_eq!(weapon_state.railgun_recovery_end_tick, Some(300 + 360));
        assert!(railgun.is_in_recovery(&weapon_state, 300));
        assert!(railgun.is_in_recovery(&weapon_state, 300 + 359));
        assert!(!railgun.is_in_recovery(&weapon_state, 300 + 360));
    }

    #[test]
    fn recovery_blocks_fire_until_complete() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        let other_players = vec![player(2, 10.0, 0.0, 0.0, 100)];

        // First shot succeeds at tick 300 (charge complete).
        railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
                300,
            )
            .unwrap();

        // Start a new charge immediately after firing (simulates holding charge).
        railgun.start_charge(&mut weapon_state, 301);
        assert!(railgun.is_charge_complete(&weapon_state, 301 + 240));

        // Premature fire during recovery is rejected.
        let err = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(2, Vec3::new(1.0, 0.0, 0.0), 100),
                301 + 240,
            )
            .unwrap_err();
        assert_eq!(err, RailgunError::RecoveryNotComplete);

        // Still rejected one tick before recovery ends.
        let err = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(2, Vec3::new(1.0, 0.0, 0.0), 100),
                300 + 359,
            )
            .unwrap_err();
        assert_eq!(err, RailgunError::RecoveryNotComplete);
    }

    #[test]
    fn fire_succeeds_again_after_recovery_completes() {
        let mut railgun = Railgun::with_defaults();
        let mut weapon_state = WeaponState {
            selected: WeaponId::Railgun,
            railgun_charge_start_tick: Some(0),
            railgun_recovery_end_tick: None,
        };
        let shooter_position = Vec3::new(0.0, 0.90, 0.0);
        let other_players = vec![player(2, 10.0, 0.0, 0.0, 100)];

        railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(1, Vec3::new(1.0, 0.0, 0.0), 100),
                300,
            )
            .unwrap();

        // Recharge during/after recovery window.
        railgun.start_charge(&mut weapon_state, 400);
        let fire_tick = 300 + 360; // recovery end
        assert!(!railgun.is_in_recovery(&weapon_state, fire_tick));
        assert!(railgun.is_charge_complete(&weapon_state, fire_tick));

        let result = railgun
            .fire(
                &mut weapon_state,
                shooter_position,
                PlayerId(1),
                &other_players,
                &default_arena(),
                &fire_command(2, Vec3::new(1.0, 0.0, 0.0), 100),
                fire_tick,
            )
            .unwrap();
        assert!(result.shot_result.hit);
        assert_eq!(result.shot_result.sequence, 2);
        assert_eq!(
            weapon_state.railgun_recovery_end_tick,
            Some(fire_tick + 360)
        );
    }
}
