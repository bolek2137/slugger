//! Integration tests for the combat networking layer: weapon-selection and
//! fire-command message serialization, validation, and duplicate-command
//! suppression.

use slugger_server::game_contract::{HitLocation, PlayerId, Vec3, WeaponId};
use slugger_server::network::combat::FireCommandDedup;
use slugger_server::protocol::{
    decode_client_message, validate_fire_command, ClientMessage, DamageEventMessage,
    DeathEventMessage, FireCommandMessage, PickupEventMessage, RespawnEventMessage, ServerMessage,
    ShotResultMessage, ERROR_INVALID_INPUT, ERROR_INVALID_MESSAGE,
};

#[test]
fn decodes_weapon_selection_and_fire_command() {
    let selection =
        decode_client_message(r#"{"type":"weaponSelect","weaponId":"nailgun"}"#).unwrap();
    assert_eq!(
        selection,
        ClientMessage::WeaponSelection(slugger_server::protocol::WeaponSelectionMessage {
            weapon_id: WeaponId::Nailgun,
        })
    );

    let fire = decode_client_message(
        r#"{"type":"fireCommand","sequence":7,"weaponId":"railgun","aimDirection":{"x":0.0,"y":0.0,"z":-1.0},"viewTick":120}"#,
    )
    .unwrap();
    assert_eq!(
        fire,
        ClientMessage::FireCommand(slugger_server::protocol::FireCommandMessage {
            sequence: 7,
            weapon_id: WeaponId::Railgun,
            aim_direction: Vec3::new(0.0, 0.0, -1.0),
            view_tick: 120,
        })
    );
}

#[test]
fn rejects_invalid_fire_commands_over_wire() {
    // sequence must be positive; aim must be non-zero and magnitude <= 1.
    for message in [
        r#"{"type":"fireCommand","sequence":0,"weaponId":"railgun","aimDirection":{"x":0,"y":0,"z":-1},"viewTick":1}"#,
        r#"{"type":"fireCommand","sequence":1,"weaponId":"railgun","aimDirection":{"x":0,"y":0,"z":0},"viewTick":1}"#,
        r#"{"type":"fireCommand","sequence":1,"weaponId":"railgun","aimDirection":{"x":2,"y":0,"z":0},"viewTick":1}"#,
    ] {
        let error = decode_client_message(message).unwrap_err();
        assert_eq!(error.code, ERROR_INVALID_INPUT, "{message}");
        assert!(!error.close, "{message}");
    }

    // An unknown weapon identifier is a malformed envelope.
    let error = decode_client_message(
        r#"{"type":"fireCommand","sequence":1,"weaponId":"laser","aimDirection":{"x":0,"y":0,"z":-1},"viewTick":1}"#,
    )
    .unwrap_err();
    assert_eq!(error.code, ERROR_INVALID_MESSAGE);
}

#[test]
fn rejects_non_finite_and_out_of_range_aim_directly() {
    let base = FireCommandMessage {
        sequence: 1,
        weapon_id: WeaponId::Railgun,
        aim_direction: Vec3::new(0.0, 0.0, -1.0),
        view_tick: 1,
    };
    for aim in [
        Vec3::new(f32::NAN, 0.0, -1.0),
        Vec3::new(f32::INFINITY, 0.0, -1.0),
        Vec3::new(0.0, f32::NEG_INFINITY, 0.0),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.5, 0.0, 0.0),
    ] {
        let message = FireCommandMessage {
            aim_direction: aim,
            ..base
        };
        let error = validate_fire_command(&message).unwrap_err();
        assert_eq!(error.code, ERROR_INVALID_INPUT, "aim={aim:?}");
        assert!(!error.close, "aim={aim:?}");
    }
}

#[test]
fn serializes_server_combat_events() {
    let shot = ServerMessage::ShotResult(ShotResultMessage {
        sequence: 3,
        shooter_id: 1,
        weapon_id: slugger_server::game_contract::WeaponId::Railgun,
        origin: Vec3::new(0.0, 1.0, 0.0),
        end: Vec3::new(10.0, 1.0, 0.0),
        hit: true,
        target_id: Some(2),
        server_tick: 120,
    })
    .encode()
    .unwrap();
    assert!(shot.contains(r#""type":"shotResult""#));
    assert!(shot.contains(r#""sequence":3"#));
    assert!(shot.contains(r#""shooterId":1"#));
    assert!(shot.contains(r#""weaponId":"railgun""#));
    assert!(shot.contains(r#""origin":{"x":0.0,"y":1.0,"z":0.0}"#));
    assert!(shot.contains(r#""end":{"x":10.0,"y":1.0,"z":0.0}"#));
    assert!(shot.contains(r#""hit":true"#));
    assert!(shot.contains(r#""targetId":2"#));
    assert!(shot.contains(r#""serverTick":120"#));

    let damage = ServerMessage::DamageEvent(DamageEventMessage {
        event_id: 1,
        attacker_id: 1,
        target_id: 2,
        damage: 100,
        remaining_health: 150, // health is a number, supports values above 100
        knockback: Vec3::new(1.0, 0.0, 0.0),
        server_tick: 120,
        hit_location: HitLocation::Body,
    })
    .encode()
    .unwrap();
    assert!(damage
        .contains(r#""type":"damageEvent","eventId":1,"attackerId":1,"targetId":2,"damage":100,"remainingHealth":150,"knockback":{"x":1.0,"y":0.0,"z":0.0},"serverTick":120,"hitLocation":"body""#));

    let death = ServerMessage::DeathEvent(DeathEventMessage {
        player_id: 2,
        server_tick: 120,
    })
    .encode()
    .unwrap();
    assert!(death.contains(r#""type":"deathEvent","playerId":2,"serverTick":120"#));

    let respawn = ServerMessage::RespawnEvent(RespawnEventMessage {
        player_id: 2,
        server_tick: 130,
    })
    .encode()
    .unwrap();
    assert!(respawn.contains(r#""type":"respawnEvent","playerId":2,"serverTick":130"#));

    let pickup = ServerMessage::PickupEvent(PickupEventMessage {
        pickup_id: 9,
        collected_by: Some(1),
        server_tick: 120,
    })
    .encode()
    .unwrap();
    assert!(
        pickup.contains(r#""type":"pickupEvent","pickupId":9,"collectedBy":1,"serverTick":120"#)
    );
}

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
    // A different player may legitimately reuse sequence 1.
    assert!(!dedup.is_duplicate(PlayerId(2), 1));
    assert!(dedup.is_duplicate(PlayerId(1), 1));
}
