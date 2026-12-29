//! Shared helpers for headless two-bot combat scenarios.
//!
//! These helpers use the real WebSocket protocol and an in-process
//! authoritative server. They intentionally do not call simulation internals
//! to decide hits, so scenario data reflects the same path a browser client
//! uses.

use std::io::{BufWriter, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use slugger_server::game_contract::PROTOCOL_VERSION;
use slugger_server::network::{self, ServerConfig};
use slugger_server::sim::constants::PLAYER_EYE_HEIGHT_M;
use slugger_server::sim::Simulation;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;
use tokio::time::{timeout, Instant};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};

pub type Ws = WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>;

#[derive(Clone, Copy, Debug)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn normalized(self) -> Self {
        let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        assert!(length > 0.0, "cannot normalize a zero vector");
        Self::new(self.x / length, self.y / length, self.z / length)
    }
}

pub struct TestServer {
    pub addr: SocketAddr,
    shutdown: Option<tokio::sync::oneshot::Sender<()>>,
    task: JoinHandle<()>,
}

impl TestServer {
    pub async fn stop(mut self) {
        if let Some(shutdown) = self.shutdown.take() {
            let _ = shutdown.send(());
        }
        let _ = timeout(Duration::from_secs(2), self.task).await;
    }
}

pub async fn start_server() -> TestServer {
    start_server_with_config(ServerConfig::default()).await
}

pub async fn start_server_with_config(config: ServerConfig) -> TestServer {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    let task = tokio::spawn(async move {
        let _ = network::serve_listener::<Simulation, _>(listener, config, None, async move {
            let _ = shutdown_rx.await;
        })
        .await;
    });
    TestServer {
        addr,
        shutdown: Some(shutdown_tx),
        task,
    }
}

pub struct Bot {
    pub id: u64,
    pub hello_tick: u64,
    ws: Ws,
    input_sequence: u64,
    fire_sequence: u64,
}

impl Bot {
    pub async fn connect(addr: SocketAddr) -> Self {
        let (mut ws, _response) = connect_async(format!("ws://{addr}"))
            .await
            .expect("connect bot websocket");
        send_json(
            &mut ws,
            json!({
                "type": "hello",
                "productVersion": slugger_server::version::version(),
                "protocolVersion": PROTOCOL_VERSION,
            }),
        )
        .await;
        let hello = next_json_from(&mut ws).await;
        assert_eq!(hello["type"], "hello");
        Self {
            id: hello["playerId"].as_u64().expect("hello player id"),
            hello_tick: hello["serverTick"].as_u64().expect("hello tick"),
            ws,
            input_sequence: 0,
            fire_sequence: 0,
        }
    }

    pub async fn next_json(&mut self) -> Value {
        loop {
            let frame = self
                .ws
                .next()
                .await
                .unwrap_or_else(|| panic!("bot {} websocket closed", self.id))
                .expect("valid websocket frame");
            if let Message::Text(text) = frame {
                return serde_json::from_str(text.as_str()).expect("json server message");
            }
        }
    }

    pub async fn send_input(&mut self, move_x: f32, move_z: f32, jump: bool) {
        self.send_input_with_yaw(move_x, move_z, jump, 0.0).await;
    }

    pub async fn send_input_with_yaw(
        &mut self,
        move_x: f32,
        move_z: f32,
        jump: bool,
        aim_yaw: f32,
    ) {
        assert!(
            move_x.is_finite() && move_x.abs() <= 1.0 && move_z.is_finite() && move_z.abs() <= 1.0,
            "bot {} invalid input axes ({move_x}, {move_z})",
            self.id
        );
        self.input_sequence += 1;
        send_json(
            &mut self.ws,
            json!({
                "type": "input",
                "sequence": self.input_sequence,
                "moveX": move_x,
                "moveZ": move_z,
                "jump": jump,
                "aimYaw": aim_yaw,
            }),
        )
        .await;
    }

    pub async fn select_weapon(&mut self, weapon_id: &str) {
        send_json(
            &mut self.ws,
            json!({"type": "weaponSelect", "weaponId": weapon_id}),
        )
        .await;
    }

    pub async fn fire(&mut self, weapon_id: &str, aim: Vec3, view_tick: u64) {
        self.fire_sequence += 1;
        send_json(
            &mut self.ws,
            json!({
                "type": "fireCommand",
                "sequence": self.fire_sequence,
                "weaponId": weapon_id,
                "aimDirection": {"x": aim.x, "y": aim.y, "z": aim.z},
                "viewTick": view_tick,
            }),
        )
        .await;
    }
}

pub struct Recorder {
    path: PathBuf,
    writer: BufWriter<std::fs::File>,
}

impl Recorder {
    pub fn new(scenario: &str) -> Self {
        let root = output_root();
        std::fs::create_dir_all(&root).expect("create bot combat output directory");
        let path = root.join(format!("{scenario}.jsonl"));
        let file = std::fs::File::create(&path).expect("create scenario JSONL");
        Self {
            path,
            writer: BufWriter::new(file),
        }
    }

    pub fn record(&mut self, bot_id: u64, message: &Value) {
        let line = json!({"botId": bot_id, "message": message});
        serde_json::to_writer(&mut self.writer, &line).expect("write scenario JSONL");
        self.writer.write_all(b"\n").expect("write JSONL newline");
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn finish(mut self) {
        self.writer.flush().expect("flush scenario JSONL");
    }
}

pub fn output_root() -> PathBuf {
    std::env::var_os("BOT_COMBAT_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("target")
                .join("bot-combat")
        })
}

pub fn write_summary(scenario: &str, summary: &Value) {
    let path = output_root().join(format!("{scenario}.summary.json"));
    let mut file = std::fs::File::create(&path).expect("create scenario summary");
    serde_json::to_writer_pretty(&mut file, summary).expect("write scenario summary");
    file.write_all(b"\n").expect("finish scenario summary");
}

pub fn player_position(snapshot: &Value, player_id: u64) -> Vec3 {
    let player = snapshot["players"]
        .as_array()
        .expect("players array")
        .iter()
        .find(|player| player["playerId"].as_u64() == Some(player_id))
        .expect("player present in snapshot");
    Vec3::new(
        player["position"]["x"].as_f64().unwrap() as f32,
        player["position"]["y"].as_f64().unwrap() as f32,
        player["position"]["z"].as_f64().unwrap() as f32,
    )
}

pub fn aim_at(snapshot: &Value, shooter_id: u64, target_id: u64, target_y_offset: f32) -> Vec3 {
    let shooter = player_position(snapshot, shooter_id);
    let target = player_position(snapshot, target_id);
    let origin = Vec3::new(shooter.x, shooter.y + PLAYER_EYE_HEIGHT_M, shooter.z);
    let destination = Vec3::new(target.x, target.y + target_y_offset, target.z);
    Vec3::new(
        destination.x - origin.x,
        destination.y - origin.y,
        destination.z - origin.z,
    )
    .normalized()
}

pub fn player_health(snapshot: &Value, player_id: u64) -> i64 {
    snapshot["players"]
        .as_array()
        .expect("players array")
        .iter()
        .find(|player| player["playerId"].as_u64() == Some(player_id))
        .and_then(|player| player["health"].as_i64())
        .expect("player health")
}

pub async fn wait_for_settled_pair(
    bot_a: &mut Bot,
    bot_b: &mut Bot,
    recorder: &mut Recorder,
) -> Value {
    let future = async {
        let mut settled = None;
        while settled.is_none() {
            tokio::select! {
                message = bot_a.next_json() => {
                    let done = is_settled_snapshot(&message);
                    recorder.record(bot_a.id, &message);
                    if done {
                        settled = Some(message);
                    }
                }
                message = bot_b.next_json() => {
                    recorder.record(bot_b.id, &message);
                }
            }
        }
        settled.unwrap()
    };
    timeout(Duration::from_secs(8), future)
        .await
        .expect("players did not settle")
}

fn is_settled_snapshot(message: &Value) -> bool {
    if message.get("type").and_then(Value::as_str) != Some("snapshot") {
        return false;
    }
    let Some(players) = message["players"].as_array() else {
        return false;
    };
    players.len() >= 2
        && players.iter().all(|player| {
            let grounded = player["grounded"].as_bool().unwrap_or(false);
            let vx = player["velocity"]["x"].as_f64().unwrap_or(0.0);
            let vy = player["velocity"]["y"].as_f64().unwrap_or(0.0);
            let vz = player["velocity"]["z"].as_f64().unwrap_or(0.0);
            grounded && vx.abs() < 0.01 && vy.abs() < 0.01 && vz.abs() < 0.01
        })
}

pub async fn wait_for_type(
    bot: &mut Bot,
    recorder: &mut Recorder,
    wanted: &str,
    duration: Duration,
) -> Option<Value> {
    wait_until(bot, recorder, duration, |message| {
        message.get("type").and_then(Value::as_str) == Some(wanted)
    })
    .await
}

pub async fn wait_until<F>(
    bot: &mut Bot,
    recorder: &mut Recorder,
    duration: Duration,
    mut predicate: F,
) -> Option<Value>
where
    F: FnMut(&Value) -> bool,
{
    let future = async {
        loop {
            let message = bot.next_json().await;
            let matched = predicate(&message);
            recorder.record(bot.id, &message);
            if matched {
                return message;
            }
        }
    };
    timeout(duration, future).await.ok()
}

pub async fn collect_until_tick(
    bot: &mut Bot,
    recorder: &mut Recorder,
    target_tick: u64,
    duration: Duration,
) -> Vec<Value> {
    let mut messages = Vec::new();
    let future = async {
        loop {
            let message = bot.next_json().await;
            let done = message.get("type").and_then(Value::as_str) == Some("snapshot")
                && message["serverTick"].as_u64().unwrap_or(0) >= target_tick;
            recorder.record(bot.id, &message);
            messages.push(message);
            if done {
                return messages;
            }
        }
    };
    timeout(duration, future)
        .await
        .expect("timed out collecting messages")
}

pub async fn fire_until_shot(
    bot: &mut Bot,
    recorder: &mut Recorder,
    weapon_id: &str,
    aim: Vec3,
    max_wait: Duration,
) -> Value {
    let deadline = Instant::now() + max_wait;
    loop {
        let view_tick = 0;
        bot.fire(weapon_id, aim, view_tick).await;
        if let Ok(message) = timeout(Duration::from_millis(50), bot.next_json()).await {
            let is_shot = message.get("type").and_then(Value::as_str) == Some("shotResult")
                && message["shooterId"].as_u64() == Some(bot.id);
            recorder.record(bot.id, &message);
            if is_shot {
                return message;
            }
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for {weapon_id} shot from bot {}",
            bot.id
        );
    }
}

async fn send_json(ws: &mut Ws, value: Value) {
    ws.send(Message::Text(value.to_string().into()))
        .await
        .expect("send websocket message");
}

async fn next_json_from(ws: &mut Ws) -> Value {
    loop {
        let frame = ws
            .next()
            .await
            .expect("websocket closed")
            .expect("valid websocket frame");
        if let Message::Text(text) = frame {
            return serde_json::from_str(text.as_str()).expect("json server message");
        }
    }
}
