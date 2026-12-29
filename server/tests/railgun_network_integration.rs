//! Two-client regression for railgun trace origin and recovery cadence.

use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use slugger_server::game_contract::PROTOCOL_VERSION;
use slugger_server::network::{self, ServerConfig};
use slugger_server::sim::constants::{HITBOX_HEAD_OFFSET_Y_M, PLAYER_EYE_HEIGHT_M};
use slugger_server::sim::Simulation;
use tokio::net::TcpListener;
use tokio::time::{sleep, timeout};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

const RECOVERY_TICKS: u64 = 360;
/// Allow for scheduling/snapshot jitter around the 3-second recovery boundary.
const RECOVERY_BOUNDARY_TOLERANCE_TICKS: u64 = 30;

struct TestClient {
    ws: Ws,
    player_id: u64,
    hello_tick: u64,
}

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
    loop {
        let message = next_json(ws).await;
        if message.get("type").and_then(Value::as_str) == Some(wanted) {
            return message;
        }
    }
}

async fn connect_client(addr: std::net::SocketAddr) -> TestClient {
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
    let hello = next_of_type(&mut ws, "hello").await;
    let player_id = hello["playerId"].as_u64().expect("hello player id");
    let hello_tick = hello["serverTick"].as_u64().expect("hello server tick");
    TestClient {
        ws,
        player_id,
        hello_tick,
    }
}

async fn wait_for_two_players(ws: &mut Ws) {
    loop {
        let snapshot = next_of_type(ws, "snapshot").await;
        if snapshot["players"]
            .as_array()
            .is_some_and(|players| players.len() >= 2)
        {
            return;
        }
    }
}

async fn wait_until_server_tick(ws: &mut Ws, target_tick: u64) -> Value {
    loop {
        let snapshot = next_of_type(ws, "snapshot").await;
        if snapshot["serverTick"].as_u64().unwrap_or(0) >= target_tick {
            return snapshot;
        }
    }
}

fn player_position(snapshot: &Value, player_id: u64) -> (f32, f32, f32) {
    let player = snapshot["players"]
        .as_array()
        .expect("players array")
        .iter()
        .find(|player| player["playerId"].as_u64() == Some(player_id))
        .expect("player in snapshot");
    (
        player["position"]["x"].as_f64().unwrap() as f32,
        player["position"]["y"].as_f64().unwrap() as f32,
        player["position"]["z"].as_f64().unwrap() as f32,
    )
}

fn record_railgun_shot(message: Value, shooter_id: u64, shots: &mut Vec<Value>) {
    if message.get("type").and_then(Value::as_str) == Some("shotResult")
        && message.get("weaponId").and_then(Value::as_str) == Some("railgun")
        && message.get("shooterId").and_then(Value::as_u64) == Some(shooter_id)
    {
        shots.push(message);
    }
}

#[tokio::test]
async fn railgun_trace_uses_eye_origin_and_recovery_blocks_until_three_seconds() {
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
    wait_for_two_players(&mut attacker.ws).await;
    wait_for_two_players(&mut observer.ws).await;

    // Start firing immediately after both clients are ready; the railgun no
    // longer has a charge delay.
    let attacker_snapshot = wait_until_server_tick(&mut attacker.ws, attacker.hello_tick).await;
    let _ = wait_until_server_tick(&mut observer.ws, attacker.hello_tick).await;
    let fire_start_tick = attacker_snapshot["serverTick"].as_u64().unwrap();

    let (shooter_x, shooter_y, shooter_z) = player_position(&attacker_snapshot, attacker.player_id);
    let (target_x, target_y, target_z) = player_position(&attacker_snapshot, observer.player_id);
    let eye_y = shooter_y + PLAYER_EYE_HEIGHT_M;
    let target_head_y = target_y + HITBOX_HEAD_OFFSET_Y_M;
    let aim = [
        target_x - shooter_x,
        target_head_y - eye_y,
        target_z - shooter_z,
    ];
    let length = (aim[0] * aim[0] + aim[1] * aim[1] + aim[2] * aim[2]).sqrt();
    let aim = serde_json::json!({
        "x": aim[0] / length,
        "y": aim[1] / length,
        "z": aim[2] / length,
    });

    let mut attacker_shots = Vec::new();
    let mut observer_shots = Vec::new();
    let mut sequence = 0_u64;
    let mut fire_interval = tokio::time::interval(Duration::from_millis(50));
    fire_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let deadline = sleep(Duration::from_secs(8));
    tokio::pin!(deadline);

    loop {
        if attacker_shots.len() >= 2 && observer_shots.len() >= 2 {
            break;
        }
        tokio::select! {
            _ = fire_interval.tick() => {
                sequence += 1;
                send(
                    &mut attacker.ws,
                    serde_json::json!({
                        "type": "fireCommand",
                        "sequence": sequence,
                        "weaponId": "railgun",
                        "aimDirection": aim,
                        "viewTick": 0,
                    }),
                )
                .await;
            }
            message = next_json(&mut attacker.ws) => {
                record_railgun_shot(message, attacker.player_id, &mut attacker_shots);
            }
            message = next_json(&mut observer.ws) => {
                record_railgun_shot(message, attacker.player_id, &mut observer_shots);
            }
            _ = &mut deadline => break,
        }
    }

    assert!(
        attacker_shots.len() >= 2,
        "attacker should observe two authoritative railgun shots, got {}",
        attacker_shots.len()
    );
    assert!(
        observer_shots.len() >= 2,
        "observer should observe two authoritative railgun shots, got {}",
        observer_shots.len()
    );

    let first = &attacker_shots[0];
    let second = &attacker_shots[1];
    let first_tick = first["serverTick"].as_u64().unwrap();
    let second_tick = second["serverTick"].as_u64().unwrap();

    // The first click fires immediately; no charge wait is required.
    assert!(
        first_tick >= fire_start_tick,
        "first shot at tick {first_tick} predates firing start {fire_start_tick}"
    );
    assert!(
        first_tick <= fire_start_tick + RECOVERY_BOUNDARY_TOLERANCE_TICKS,
        "first shot at tick {first_tick} was delayed past {fire_start_tick}"
    );

    // The live hit/trace origin is on the shooter's eye line, not at their feet.
    let origin_y = first["origin"]["y"].as_f64().unwrap();
    assert!(
        (origin_y - f64::from(eye_y)).abs() < 0.05,
        "shot origin y={origin_y} should match eye y={eye_y}"
    );
    assert_eq!(first["shooterId"].as_u64(), Some(attacker.player_id));
    assert_eq!(first["targetId"].as_u64(), Some(observer.player_id));
    assert_eq!(first["hit"].as_bool(), Some(true));

    // Both clients see exactly the same authoritative trace.
    assert_eq!(first, &observer_shots[0]);

    // Repeated fire during recovery cannot produce a shot. The next accepted
    // shot is at the 3-second boundary (plus scheduling tolerance).
    let cadence = second_tick - first_tick;
    assert!(
        cadence >= RECOVERY_TICKS,
        "recovery was bypassed: only {cadence} ticks between shots"
    );
    assert!(
        cadence <= RECOVERY_TICKS + RECOVERY_BOUNDARY_TOLERANCE_TICKS,
        "recovery should last about three seconds: {cadence} ticks"
    );

    let _ = shutdown_tx.send(());
    let _ = timeout(Duration::from_secs(2), server).await;
}
