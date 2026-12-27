//! Health pickups: server-authoritative spawning, collection and healing.
//!
//! Health pickups are entities owned by the simulation. Collecting one restores
//! exactly [`crate::sim::health::HEALTH_PICKUP_AMOUNT`] (1 HP) with no maximum
//! health cap, and pickups can be collected repeatedly. Spawn, collection and
//! despawn are deterministic and server-authoritative.

use crate::game_contract::{PlayerId, PlayerState, SimulationConfig, Vec3};
use crate::sim::health::{apply_healing_to_state, HEALTH_PICKUP_AMOUNT};

/// Ticks between pickup spawn attempts (120 Hz -> 360 ticks = 3 seconds).
pub(crate) const SPAWN_INTERVAL_TICKS: u64 = 360;
/// Maximum concurrent health pickups in the arena.
pub(crate) const MAX_PICKUPS: u64 = 4;
/// Pickup lifetime in ticks before despawning (900 ticks = 7.5 seconds).
const LIFETIME_TICKS: u64 = 900;
/// Pickup collision radius in metres.
const PICKUP_RADIUS: f32 = 0.35;

/// A health pickup entity.
#[derive(Clone, Debug, PartialEq)]
pub struct HealthPickup {
    pub id: u64,
    pub position: Vec3,
    pub collected: bool,
    pub spawn_tick: u64,
}

/// Tiny deterministic LCG so pickup placement is reproducible for a given
/// (pickup id, tick) seed and independent of wall clock.
pub(crate) struct SimpleRng {
    state: u64,
}

const LCG_MULT: u64 = 6364136223846793005;
const LCG_INC: u64 = 1442695040888963407;

impl SimpleRng {
    pub(crate) fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(LCG_MULT).wrapping_add(LCG_INC);
        self.state
    }

    /// Returns a float in `[0, 1)`.
    pub(crate) fn next_f32(&mut self) -> f32 {
        // 2^53 = 9007199254740992, the contiguous-integer range of f64.
        let value = (self.next_u64() >> 11) as f64 / 9007199254740992.0;
        value as f32
    }
}

/// Spawns a pickup at a random valid position inside the arena, on the floor.
///
/// The position depends only on `(id, tick)`, so placement is deterministic.
pub(crate) fn spawn_pickup(
    rng: &mut SimpleRng,
    id: u64,
    tick: u64,
    config: &SimulationConfig,
) -> HealthPickup {
    let arena = &config.arena;
    let radius = arena.player_radius.max(0.0);
    // Keep the whole pickup inside the walls with one radius of clearance.
    let bound = (arena.half_extent - radius - PICKUP_RADIUS).max(0.0);
    let x = -bound + rng.next_f32() * (2.0 * bound);
    let z = -bound + rng.next_f32() * (2.0 * bound);
    let y = radius; // resting on the floor

    HealthPickup {
        id,
        position: Vec3::new(x, y, z),
        collected: false,
        spawn_tick: tick,
    }
}

/// Returns `true` when `pickup` has expired and should be despawned.
pub fn is_expired(pickup: &HealthPickup, tick: u64) -> bool {
    tick >= pickup.spawn_tick + LIFETIME_TICKS
}

/// Returns `true` when `player` is close enough to `pickup` to collect it.
pub fn player_in_range(player: &PlayerState, pickup: &HealthPickup, player_radius: f32) -> bool {
    let dx = player.position.x - pickup.position.x;
    let dz = player.position.z - pickup.position.z;
    let reach = player_radius + PICKUP_RADIUS;
    dx * dx + dz * dz <= reach * reach
}

/// Collects `pickup` for `player`, healing [`HEALTH_PICKUP_AMOUNT`] with no cap.
/// Returns a [`crate::game_contract::PickupEvent`] on first collection;
/// subsequent calls return `None`.
pub fn try_collect(
    pickup: &mut HealthPickup,
    player_id: PlayerId,
    player: &mut PlayerState,
    tick: u64,
) -> Option<crate::game_contract::PickupEvent> {
    if pickup.collected {
        return None;
    }
    pickup.collected = true;
    apply_healing_to_state(player, HEALTH_PICKUP_AMOUNT);
    Some(crate::game_contract::PickupEvent {
        pickup_id: pickup.id,
        collected_by: Some(player_id),
        server_tick: tick,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::{LifecycleState, SimulationConfig};

    fn config() -> SimulationConfig {
        SimulationConfig::default()
    }

    fn player_at(x: f32, z: f32, health: i32) -> PlayerState {
        PlayerState {
            id: PlayerId(1),
            name: "test".to_string(),
            position: Vec3::new(x, 0.75, z),
            velocity: Default::default(),
            lifecycle: LifecycleState::Active,
            health,
            score: 0,
            last_input_sequence: None,
            sleeping_start_tick: None,
            grounded: false,
            jump_ready: true,
        }
    }

    #[test]
    fn spawn_pickup_is_inside_arena_and_deterministic() {
        let config = config();
        let radius = config.arena.player_radius;
        let bound = config.arena.half_extent - radius;
        let mut rng_a = SimpleRng::new(7);
        let mut rng_b = SimpleRng::new(7);
        let a = spawn_pickup(&mut rng_a, 1, 100, &config);
        let b = spawn_pickup(&mut rng_b, 1, 100, &config);
        assert_eq!(a, b); // same seed -> same position
        assert!(a.position.x >= -bound && a.position.x <= bound);
        assert!(a.position.z >= -bound && a.position.z <= bound);
        assert!(!a.collected);
        assert_eq!(a.spawn_tick, 100);
    }

    #[test]
    fn different_seed_gives_different_position() {
        let config = config();
        let mut rng_a = SimpleRng::new(1);
        let mut rng_b = SimpleRng::new(2);
        let a = spawn_pickup(&mut rng_a, 1, 100, &config);
        let b = spawn_pickup(&mut rng_b, 1, 100, &config);
        assert_ne!(a.position, b.position);
    }

    #[test]
    fn is_expired_after_lifetime() {
        let pickup = HealthPickup {
            id: 1,
            position: Default::default(),
            collected: false,
            spawn_tick: 100,
        };
        assert!(!is_expired(&pickup, 100 + LIFETIME_TICKS - 1));
        assert!(is_expired(&pickup, 100 + LIFETIME_TICKS));
    }

    #[test]
    fn collect_heals_exactly_one_and_marks_collected() {
        let mut pickup = HealthPickup {
            id: 1,
            position: Default::default(),
            collected: false,
            spawn_tick: 100,
        };
        let mut player = player_at(0.0, 0.0, 100);
        let event = try_collect(&mut pickup, player.id, &mut player, 101).unwrap();
        assert!(pickup.collected);
        assert_eq!(player.health, 101);
        assert_eq!(event.pickup_id, 1);
        assert_eq!(event.collected_by, Some(PlayerId(1)));
        assert_eq!(event.server_tick, 101);
    }

    #[test]
    fn repeated_collection_accumulates_without_cap() {
        let mut player = player_at(0.0, 0.0, 100);
        // Collect 50 pickups -> 150 HP, never clamped at 100/101.
        for i in 0..50 {
            let mut pickup = HealthPickup {
                id: i,
                position: Default::default(),
                collected: false,
                spawn_tick: 0,
            };
            try_collect(&mut pickup, player.id, &mut player, 100 + i).unwrap();
        }
        assert_eq!(player.health, 150);
    }

    #[test]
    fn already_collected_pickup_returns_none() {
        let mut pickup = HealthPickup {
            id: 1,
            position: Default::default(),
            collected: true,
            spawn_tick: 0,
        };
        let mut player = player_at(0.0, 0.0, 100);
        assert!(try_collect(&mut pickup, player.id, &mut player, 100).is_none());
    }

    #[test]
    fn player_in_range_radius_is_symmetric() {
        let config = config();
        let pickup = HealthPickup {
            id: 1,
            position: Vec3::new(0.0, 0.0, 0.0),
            collected: false,
            spawn_tick: 0,
        };
        let player = player_at(0.0, 0.0, 100);
        assert!(player_in_range(
            &player,
            &pickup,
            config.arena.player_radius
        ));
        let far = player_at(100.0, 100.0, 100);
        assert!(!player_in_range(&far, &pickup, config.arena.player_radius));
    }
}
