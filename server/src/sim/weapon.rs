//! Per-player weapon state and selection.
//!
//! Tracks which weapon each player has selected and clears any in-progress
//! railgun charge when the selection changes. The weapon state itself
//! (`WeaponState`) lives in `crate::game_contract`; this module owns the
//! per-player collection and selection transitions.

use crate::game_contract::{PlayerId, WeaponId, WeaponState, DEFAULT_WEAPON_STATE};

/// Error returned by weapon selection operations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WeaponError {
    PlayerNotFound(PlayerId),
}

/// Manages weapon state for all players.
#[derive(Clone, Debug, Default)]
pub struct WeaponInventory {
    states: std::collections::BTreeMap<PlayerId, WeaponState>,
}

impl WeaponInventory {
    /// Creates an empty weapon inventory.
    pub fn new() -> Self {
        Self {
            states: std::collections::BTreeMap::new(),
        }
    }

    /// Ensures a weapon state entry exists for `id`, inserting the default
    /// state (railgun selected, no charge) if absent.
    pub fn ensure_player(&mut self, id: PlayerId) {
        self.states.entry(id).or_insert(DEFAULT_WEAPON_STATE);
    }

    /// Returns the weapon state for `id`, if the player is known.
    pub fn weapon_state(&self, id: PlayerId) -> Option<&WeaponState> {
        self.states.get(&id)
    }

    /// Returns a mutable reference to the weapon state for `id`, if known.
    pub fn weapon_state_mut(&mut self, id: PlayerId) -> Option<&mut WeaponState> {
        self.states.get_mut(&id)
    }

    /// Returns the currently selected weapon for `id`, if known.
    pub fn selected_weapon(&self, id: PlayerId) -> Option<WeaponId> {
        self.states.get(&id).map(|state| state.selected)
    }

    /// Selects `weapon_id` for `id`.
    ///
    /// Selecting a weapon other than the railgun clears any in-progress railgun
    /// charge. Returns [`WeaponError::PlayerNotFound`] when `id` is unknown.
    pub fn select_weapon(&mut self, id: PlayerId, weapon_id: WeaponId) -> Result<(), WeaponError> {
        let state = self
            .states
            .get_mut(&id)
            .ok_or(WeaponError::PlayerNotFound(id))?;
        state.selected = weapon_id;
        if weapon_id != WeaponId::Railgun {
            state.railgun_charge_start_tick = None;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_railgun_with_no_charge() {
        let mut inventory = WeaponInventory::new();
        inventory.ensure_player(PlayerId(1));
        assert_eq!(
            inventory.selected_weapon(PlayerId(1)),
            Some(WeaponId::Railgun)
        );
        assert!(inventory
            .weapon_state(PlayerId(1))
            .unwrap()
            .railgun_charge_start_tick
            .is_none());
    }

    #[test]
    fn select_weapon_updates_and_clears_charge() {
        let mut inventory = WeaponInventory::new();
        inventory.ensure_player(PlayerId(1));

        // Start a charge, then switch away: charge must be cleared.
        let state = inventory.weapon_state_mut(PlayerId(1)).unwrap();
        state.railgun_charge_start_tick = Some(100);
        let _ = state;

        inventory
            .select_weapon(PlayerId(1), WeaponId::Nailgun)
            .unwrap();
        assert_eq!(
            inventory.selected_weapon(PlayerId(1)),
            Some(WeaponId::Nailgun)
        );
        assert!(inventory
            .weapon_state(PlayerId(1))
            .unwrap()
            .railgun_charge_start_tick
            .is_none());
    }

    #[test]
    fn select_unknown_player_errors() {
        let mut inventory = WeaponInventory::new();
        assert_eq!(
            inventory.select_weapon(PlayerId(99), WeaponId::Nailgun),
            Err(WeaponError::PlayerNotFound(PlayerId(99)))
        );
    }
}
