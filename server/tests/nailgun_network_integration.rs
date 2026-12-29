//! Two-client regression: nailgun fire must replicate a projectile and damage.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use slugger_server::game_contract::PROTOCOL_VERSION;
use slugger_server::network::{self, ServerConfig};
use slugger_server::sim::constants::{NAILGUN_MUZZLE_OFFSET_M, PLAYER_EYE_HEIGHT_M};
use slugger_server::sim::Simulation;
use tokio::net::TcpListener;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

async fn send(ws: &mut Ws, value: Value) {
    ws.send(Message::Text(value.to_string().into()))
        .await
        .expect("send websocket message");
}

async fn next_json(ws: &mut Ws) -> Value {
    loop {
        let frame = timeout(Duration::from_secs(3), ws.next())
            .await
            .expect("timed out waiting for websocket frame")
            .expect("websocket closed")
            .expect("valid websocket frame");
        if let Message::Text(text) = frame {
            return serde_json::from_str(text.as_str()).expect("json server message");
        }
    }
}

async fn next_of_type(ws: &mut Ws, wanted: &str) -> Value {
    timeout(Duration::from_secs(3), async {
        loop {
            let message = next_json(ws).await;
            if message.get("type").and_then(Value::as_str) == Some(wanted) {
                return message;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timed out waiting for {wanted} message"))
}

async fn connect_client(addr: std::net::SocketAddr) -> Ws {
    let (mut ws, _response) = connect_async(format!("ws://{addr}"))
        .await
        .expect("connect websocket");
    send(
        &mut ws,
        serde_json::json!({
            "type": "hello",
            "productVersion": slugger_server::version::version(),
            "protocolVersion": PROTOCOL_VERSION,
        }),
    )
    .await;
    next_of_type(&mut ws, "hello").await;
    ws
}

async fn wait_for_two_players(ws: &mut Ws) -> (u64, u64) {
    loop {
        let snapshot = next_of_type(ws, "snapshot").await;
        let players = snapshot["players"].as_array().expect("players array");
        if players.len() >= 2 {
            let ids: Vec<u64> = players
                .iter()
                .map(|player| player["playerId"].as_u64().expect("player id"))
                .collect();
            return (ids[0], ids[1]);
        }
    }
}

async fn wait_for_settled_players(ws: &mut Ws) -> Value {
    loop {
        let snapshot = next_of_type(ws, "snapshot").await;
        let players = snapshot["players"].as_array().expect("players array");
        if players.len() < 2 {
            continue;
        }
        let settled = players.iter().all(|player| {
            let grounded = player["grounded"].as_bool().unwrap_or(false);
            let vx = player["velocity"]["x"].as_f64().unwrap_or(0.0);
            let vy = player["velocity"]["y"].as_f64().unwrap_or(0.0);
            let vz = player["velocity"]["z"].as_f64().unwrap_or(0.0);
            grounded && vx.abs() < 0.01 && vy.abs() < 0.01 && vz.abs() < 0.01
        });
        if settled {
            return snapshot;
        }
    }
}

fn player_position(snapshot: &Value, player_id: u64) -> (f32, f32, f32) {
    let player = snapshot["players"]
        .as_array()
        .unwrap()
        .iter()
        .find(|player| player["playerId"].as_u64() == Some(player_id))
        .expect("player in snapshot");
    (
        player["position"]["x"].as_f64().unwrap() as f32,
        player["position"]["y"].as_f64().unwrap() as f32,
        player["position"]["z"].as_f64().unwrap() as f32,
    )
}

#[tokio::test]
async fn nailgun_spawn_and_damage_reach_other_client() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(async move {
        let _ = network::serve_listener::<Simulation, _>(
            listener,
            ServerConfig::default(),
            None,
            async move {
                let _ = shutdown_rx.await;
            },
        )
        .await;
    });

    let mut attacker = connect_client(addr).await;
    let mut observer = connect_client(addr).await;
    let (first_id, second_id) = wait_for_two_players(&mut attacker).await;
    wait_for_two_players(&mut observer).await;
    let snapshot = wait_for_settled_players(&mut attacker).await;

    let (target_x, target_y, target_z) = player_position(&snapshot, second_id);
    let (shooter_x, shooter_y, shooter_z) = player_position(&snapshot, first_id);
    let aim = [
        target_x - shooter_x,
        target_y + 0.9 - (shooter_y + PLAYER_EYE_HEIGHT_M),
        target_z - shooter_z,
    ];
    let length = (aim[0] * aim[0] + aim[1] * aim[1] + aim[2] * aim[2]).sqrt();
    let aim = serde_json::json!({
        "x": aim[0] / length,
        "y": aim[1] / length,
        "z": aim[2] / length,
    });

    send(
        &mut attacker,
        serde_json::json!({"type": "weaponSelect", "weaponId": "nailgun"}),
    )
    .await;
    send(
        &mut attacker,
        serde_json::json!({
            "type": "fireCommand",
            "sequence": 1,
            "weaponId": "nailgun",
            "aimDirection": aim,
            "viewTick": 0,
        }),
    )
    .await;
    // Same-tick cadence rejection must be a gameplay outcome, not a
    // transport failure.
    send(
        &mut attacker,
        serde_json::json!({
            "type": "fireCommand",
            "sequence": 2,
            "weaponId": "nailgun",
            "aimDirection": aim,
            "viewTick": 0,
        }),
    )
    .await;

    let spawn = next_of_type(&mut observer, "projectileSpawn").await;
    assert_eq!(spawn["ownerId"].as_u64(), Some(first_id));
    assert_eq!(spawn["weaponId"], "nailgun");
    assert!(
        (spawn["position"]["y"].as_f64().unwrap()
            - f64::from(
                shooter_y
                    + PLAYER_EYE_HEIGHT_M
                    + aim["y"].as_f64().unwrap() as f32 * NAILGUN_MUZZLE_OFFSET_M,
            ))
        .abs()
            < 0.001
    );

    let damage = next_of_type(&mut observer, "damageEvent").await;
    assert_eq!(damage["attackerId"].as_u64(), Some(first_id));
    assert_eq!(damage["targetId"].as_u64(), Some(second_id));
    assert_eq!(damage["damage"].as_i64(), Some(5));
    assert_eq!(damage["remainingHealth"].as_i64(), Some(95));

    // The immediate second fire was rejected by cadence. Reaching the damage
    // event and a later snapshot proves that rejection did not close the
    // attacker's WebSocket.
    let barrier_tick = damage["serverTick"].as_u64().unwrap();
    timeout(Duration::from_secs(2), async {
        loop {
            let message = next_json(&mut attacker).await;
            if message.get("type").and_then(Value::as_str) == Some("snapshot")
                && message["serverTick"].as_u64().unwrap_or(0) > barrier_tick
            {
                break;
            }
        }
    })
    .await
    .expect("client should remain connected after nailgun cooldown rejection");

    let _ = shutdown_tx.send(());
    let _ = timeout(Duration::from_secs(2), server).await;
}
