//! Combat message handling: validation and duplicate suppression for client
//! combat intents before they reach the authoritative simulation.
//!
//! The simulation-side combat application (hit resolution, damage and health
//! changes) is owned by COMBAT-001 / the weapon tasks. This module owns the
//! protocol-level concerns: validating incoming weapon-selection and
//! fire-command messages and rejecting duplicate or stale fire commands so an
//! effect can never be applied more than once.

use crate::game_contract::{PlayerId, Vec3, WeaponId};
use crate::protocol::{validate_fire_command, ClientMessage, ProtocolError};
use std::collections::HashMap;

/// A validated client combat intent, ready to be applied by the simulation.
#[derive(Clone, Debug, PartialEq)]
pub enum CombatRequest {
    WeaponSelection {
        weapon_id: WeaponId,
    },
    FireCommand {
        sequence: u64,
        weapon_id: WeaponId,
        aim_direction: Vec3,
        view_tick: u64,
    },
}

/// Tracks the newest accepted fire-command sequence per player.
///
/// A fire command whose sequence is not strictly newer than the last accepted
/// one for the same player is a duplicate or stale command and is rejected
/// before it can apply an effect more than once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FireCommandDedup {
    last_sequence: HashMap<PlayerId, u64>,
}

impl FireCommandDedup {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the newest accepted fire-command sequence for `player_id`, if any.
    pub fn last_sequence(&self, player_id: PlayerId) -> Option<u64> {
        self.last_sequence.get(&player_id).copied()
    }

    /// Returns `true` if `sequence` is a duplicate or stale fire command for
    /// `player_id` (i.e. not strictly newer than the last accepted one).
    pub fn is_duplicate(&self, player_id: PlayerId, sequence: u64) -> bool {
        self.last_sequence
            .get(&player_id)
            .is_some_and(|last| sequence <= *last)
    }

    /// Records `sequence` as the newest accepted fire command for `player_id`.
    pub fn record(&mut self, player_id: PlayerId, sequence: u64) {
        self.last_sequence.insert(player_id, sequence);
    }
}

impl CombatRequest {
    /// Decodes and validates a combat `ClientMessage` into a request.
    pub fn from_client_message(message: ClientMessage) -> Result<Self, ProtocolError> {
        match message {
            ClientMessage::WeaponSelection(selection) => Ok(Self::WeaponSelection {
                weapon_id: selection.weapon_id,
            }),
            ClientMessage::FireCommand(command) => {
                validate_fire_command(&command)?;
                Ok(Self::FireCommand {
                    sequence: command.sequence,
                    weapon_id: command.weapon_id,
                    aim_direction: command.aim_direction,
                    view_tick: command.view_tick,
                })
            }
            _ => Err(ProtocolError::invalid_message("expected a combat message")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_contract::WeaponId;

    #[test]
    fn fire_command_dedup_rejects_duplicates_and_stale_sequences() {
        let mut dedup = FireCommandDedup::new();
        let player = PlayerId(1);

        assert!(!dedup.is_duplicate(player, 1));
        dedup.record(player, 1);
        assert!(dedup.is_duplicate(player, 1));
        assert!(dedup.is_duplicate(player, 0));
        assert!(!dedup.is_duplicate(player, 2));

        dedup.record(player, 5);
        assert!(dedup.is_duplicate(player, 4));
        assert!(dedup.is_duplicate(player, 5));
        assert!(!dedup.is_duplicate(player, 6));
        assert_eq!(dedup.last_sequence(player), Some(5));
    }

    #[test]
    fn fire_command_dedup_is_per_player() {
        let mut dedup = FireCommandDedup::new();
        assert!(!dedup.is_duplicate(PlayerId(1), 1));
        dedup.record(PlayerId(1), 1);
        // A different player may reuse sequence 1.
        assert!(!dedup.is_duplicate(PlayerId(2), 1));
        assert!(dedup.is_duplicate(PlayerId(1), 1));
    }

    #[test]
    fn combat_request_from_client_message_converts_weapon_ids() {
        let message = ClientMessage::WeaponSelection(crate::protocol::WeaponSelectionMessage {
            weapon_id: WeaponId::Nailgun,
        });
        match CombatRequest::from_client_message(message).unwrap() {
            CombatRequest::WeaponSelection { weapon_id } => {
                assert_eq!(weapon_id, WeaponId::Nailgun);
            }
            other => panic!("expected weapon selection, got {other:?}"),
        }
    }
}
