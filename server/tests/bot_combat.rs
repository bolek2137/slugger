//! Headless two-bot combat scenarios with JSONL data capture.
//!
//! Run all scenarios:
//! `cargo test --manifest-path server/Cargo.toml --test bot_combat -- --nocapture`
//!
//! Run one scenario:
//! `BOT_COMBAT_SCENARIO=railgun_headshot cargo test ... --test bot_combat -- --nocapture`
//!
//! Output defaults to `target/bot-combat/`; override with `BOT_COMBAT_OUT`.

mod bot_combat_support;

use std::collections::HashMap;
use std::time::Duration;

use serde_json::{json, Value};
use slugger_server::sim::constants::{
    HITBOX_BODY_OFFSET_Y_M, HITBOX_BODY_RADIUS_M, HITBOX_HEAD_OFFSET_Y_M, HITBOX_HEAD_RADIUS_M,
    PLAYER_EYE_HEIGHT_M,
};
use tokio::time::sleep;

use bot_combat_support::{
    aim_at, collect_until_tick, fire_until_shot, output_root, player_health, player_position,
    start_server, wait_for_settled_pair, wait_for_type, write_summary, Bot, Recorder, TestServer,
};

#[derive(Clone, Copy)]
enum Scenario {
    RailgunBodyHit,
    RailgunHeadshot,
    RailgunHeadMiss,
    FreeFight,
}

impl Scenario {
    const ALL: [Scenario; 4] = [
        Scenario::RailgunBodyHit,
        Scenario::RailgunHeadshot,
        Scenario::RailgunHeadMiss,
        Scenario::FreeFight,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::RailgunBodyHit => "railgun_body_hit",
            Self::RailgunHeadshot => "railgun_headshot",
            Self::RailgunHeadMiss => "railgun_head_miss",
            Self::FreeFight => "free_fight",
        }
    }

    fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|scenario| scenario.name() == name)
    }

    async fn run(self) -> Value {
        match self {
            Self::RailgunBodyHit => railgun_body_hit().await,
            Self::RailgunHeadshot => railgun_headshot().await,
            Self::RailgunHeadMiss => railgun_head_miss().await,
            Self::FreeFight => free_fight().await,
        }
    }
}

async fn setup(scenario: &str) -> (TestServer, Bot, Bot, Recorder, Value) {
    let server = start_server().await;
    let mut bot_a = Bot::connect(server.addr).await;
    let mut bot_b = Bot::connect(server.addr).await;
    let mut recorder = Recorder::new(scenario);
    let snapshot = wait_for_settled_pair(&mut bot_a, &mut bot_b, &mut recorder).await;
    (server, bot_a, bot_b, recorder, snapshot)
}

fn assert_hit(
    scenario: &str,
    shot: &Value,
    damage: &Value,
    target_id: u64,
    expected_location: &str,
) {
    assert_eq!(shot["hit"].as_bool(), Some(true), "{scenario}: shot missed");
    assert_eq!(shot["targetId"].as_u64(), Some(target_id));
    assert_eq!(
        damage["attackerId"].as_u64(),
        Some(shot["shooterId"].as_u64().unwrap())
    );
    assert_eq!(damage["targetId"].as_u64(), Some(target_id));
    assert_eq!(damage["damage"].as_i64(), Some(100));
    assert_eq!(damage["remainingHealth"].as_i64(), Some(0));
    assert_eq!(damage["hitLocation"].as_str(), Some(expected_location));
    assert_eq!(damage["serverTick"], shot["serverTick"]);
}

async fn railgun_body_hit() -> Value {
    let name = Scenario::RailgunBodyHit.name();
    let (server, mut shooter, mut target, mut recorder, snapshot) = setup(name).await;

    let shooter_position = player_position(&snapshot, shooter.id);
    let target_position = player_position(&snapshot, target.id);
    let aim = aim_at(&snapshot, shooter.id, target.id, HITBOX_BODY_OFFSET_Y_M);
    let shot = fire_until_shot(
        &mut shooter,
        &mut recorder,
        "railgun",
        aim,
        Duration::from_secs(2),
    )
    .await;
    let damage = wait_for_type(
        &mut target,
        &mut recorder,
        "damageEvent",
        Duration::from_secs(2),
    )
    .await
    .expect("body hit damage event");
    let death = wait_for_type(
        &mut target,
        &mut recorder,
        "deathEvent",
        Duration::from_secs(2),
    )
    .await
    .expect("body hit death event");

    assert_hit(name, &shot, &damage, target.id, "body");
    assert_eq!(death["playerId"].as_u64(), Some(target.id));
    assert_eq!(death["serverTick"], damage["serverTick"]);
    assert!(shot["serverTick"].as_u64().unwrap() >= shooter.hello_tick + 240);
    assert!(
        (shot["origin"]["y"].as_f64().unwrap()
            - f64::from(shooter_position.y + PLAYER_EYE_HEIGHT_M))
        .abs()
            < 0.01
    );
    let end = &shot["end"];
    let body_center = (
        target_position.x,
        target_position.y + HITBOX_BODY_OFFSET_Y_M,
        target_position.z,
    );
    let end_distance = ((end["x"].as_f64().unwrap() as f32 - body_center.0).powi(2)
        + (end["y"].as_f64().unwrap() as f32 - body_center.1).powi(2)
        + (end["z"].as_f64().unwrap() as f32 - body_center.2).powi(2))
    .sqrt();
    assert!(
        (end_distance - HITBOX_BODY_RADIUS_M).abs() < 0.02,
        "body endpoint should lie on the authoritative body hitbox"
    );

    let summary = json!({
        "scenario": name,
        "status": "pass",
        "data": recorder.path(),
        "shooterId": shooter.id,
        "targetId": target.id,
        "shot": shot,
        "damage": damage,
        "death": death,
    });
    write_summary(name, &summary);
    recorder.finish();
    server.stop().await;
    summary
}

async fn railgun_headshot() -> Value {
    let name = Scenario::RailgunHeadshot.name();
    let (server, mut shooter, mut target, mut recorder, snapshot) = setup(name).await;

    let target_position = player_position(&snapshot, target.id);
    let aim = aim_at(&snapshot, shooter.id, target.id, HITBOX_HEAD_OFFSET_Y_M);
    let shot = fire_until_shot(
        &mut shooter,
        &mut recorder,
        "railgun",
        aim,
        Duration::from_secs(2),
    )
    .await;
    let damage = wait_for_type(
        &mut target,
        &mut recorder,
        "damageEvent",
        Duration::from_secs(2),
    )
    .await
    .expect("headshot damage event");

    let death = wait_for_type(
        &mut target,
        &mut recorder,
        "deathEvent",
        Duration::from_secs(2),
    )
    .await
    .expect("headshot instant death event");

    assert_hit(name, &shot, &damage, target.id, "head");
    assert_eq!(death["playerId"].as_u64(), Some(target.id));
    assert_eq!(death["serverTick"], damage["serverTick"]);
    let end = &shot["end"];
    let head_center = (
        target_position.x,
        target_position.y + HITBOX_HEAD_OFFSET_Y_M,
        target_position.z,
    );
    let end_distance = ((end["x"].as_f64().unwrap() as f32 - head_center.0).powi(2)
        + (end["y"].as_f64().unwrap() as f32 - head_center.1).powi(2)
        + (end["z"].as_f64().unwrap() as f32 - head_center.2).powi(2))
    .sqrt();
    assert!(
        (end_distance - HITBOX_HEAD_RADIUS_M).abs() < 0.02,
        "head endpoint should lie on the authoritative head hitbox"
    );

    let summary = json!({
        "scenario": name,
        "status": "pass",
        "data": recorder.path(),
        "shooterId": shooter.id,
        "targetId": target.id,
        "shot": shot,
        "damage": damage,
        "death": death,
    });
    write_summary(name, &summary);
    recorder.finish();
    server.stop().await;
    summary
}

async fn railgun_head_miss() -> Value {
    let name = Scenario::RailgunHeadMiss.name();
    let (server, mut shooter, mut target, mut recorder, snapshot) = setup(name).await;

    // Aim just above the head hitbox and above the body hitbox: this must miss.
    let aim = aim_at(
        &snapshot,
        shooter.id,
        target.id,
        HITBOX_HEAD_OFFSET_Y_M + HITBOX_HEAD_RADIUS_M + 0.10,
    );
    let shot = fire_until_shot(
        &mut shooter,
        &mut recorder,
        "railgun",
        aim,
        Duration::from_secs(2),
    )
    .await;
    assert_eq!(shot["hit"].as_bool(), Some(false));
    assert!(shot["targetId"].is_null());
    let shot_tick = shot["serverTick"].as_u64().unwrap();

    let messages = collect_until_tick(
        &mut target,
        &mut recorder,
        shot_tick + 30,
        Duration::from_secs(2),
    )
    .await;
    let damage = messages.iter().find(|message| {
        message.get("type").and_then(Value::as_str) == Some("damageEvent")
            && message["targetId"].as_u64() == Some(target.id)
    });
    assert!(damage.is_none(), "miss produced damage: {damage:?}");
    let final_snapshot = messages
        .iter()
        .rev()
        .find(|message| message.get("type").and_then(Value::as_str) == Some("snapshot"))
        .expect("final snapshot");
    assert_eq!(player_health(final_snapshot, target.id), 100);

    let summary = json!({
        "scenario": name,
        "status": "pass",
        "data": recorder.path(),
        "shooterId": shooter.id,
        "targetId": target.id,
        "shot": shot,
        "damageObserved": false,
        "targetHealth": 100,
    });
    write_summary(name, &summary);
    recorder.finish();
    server.stop().await;
    summary
}

#[derive(Default)]
struct FightStats {
    snapshots: u64,
    railgun_shots: u64,
    nailgun_shots: u64,
    hits: u64,
    damage_events: u64,
    deaths: u64,
    projectiles: u64,
    headshots: u64,
    pending_railgun_damage: HashMap<(u64, u64, u64), u64>,
    errors: Vec<String>,
}

impl FightStats {
    fn observe(&mut self, message: &Value) {
        match message.get("type").and_then(Value::as_str) {
            Some("snapshot") => {
                self.snapshots += 1;
                if let Some(players) = message["players"].as_array() {
                    for player in players {
                        let x = player["position"]["x"].as_f64().unwrap_or(f64::NAN);
                        let y = player["position"]["y"].as_f64().unwrap_or(f64::NAN);
                        let z = player["position"]["z"].as_f64().unwrap_or(f64::NAN);
                        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
                            self.errors.push(format!(
                                "non-finite position at tick {}",
                                message["serverTick"]
                            ));
                        }
                    }
                }
            }
            Some("shotResult") => match message["weaponId"].as_str() {
                Some("railgun") => {
                    self.railgun_shots += 1;
                    if message["hit"].as_bool().unwrap_or(false) {
                        self.hits += 1;
                        let key = (
                            message["serverTick"].as_u64().unwrap_or(0),
                            message["shooterId"].as_u64().unwrap_or(0),
                            message["targetId"].as_u64().unwrap_or(0),
                        );
                        if message["targetId"].is_null() {
                            self.errors.push("railgun hit without target".to_string());
                        } else {
                            *self.pending_railgun_damage.entry(key).or_default() += 1;
                        }
                    }
                }
                Some("nailgun") => self.nailgun_shots += 1,
                _ => {}
            },
            Some("damageEvent") => {
                self.damage_events += 1;
                if message["hitLocation"].as_str() == Some("head") {
                    self.headshots += 1;
                }
                let key = (
                    message["serverTick"].as_u64().unwrap_or(0),
                    message["attackerId"].as_u64().unwrap_or(0),
                    message["targetId"].as_u64().unwrap_or(0),
                );
                if let Some(count) = self.pending_railgun_damage.get_mut(&key) {
                    *count -= 1;
                    if *count == 0 {
                        self.pending_railgun_damage.remove(&key);
                    }
                }
            }
            Some("deathEvent") => self.deaths += 1,
            Some("projectileSpawn") => self.projectiles += 1,
            _ => {}
        }
    }

    fn summary(&self) -> Value {
        json!({
            "snapshots": self.snapshots,
            "railgunShots": self.railgun_shots,
            "nailgunShots": self.nailgun_shots,
            "hits": self.hits,
            "damageEvents": self.damage_events,
            "deaths": self.deaths,
            "projectiles": self.projectiles,
            "headshots": self.headshots,
            "unmatchedRailgunHits": self.pending_railgun_damage.len(),
            "errors": self.errors,
        })
    }
}

fn movement_input(snapshot: &Value, bot_id: u64, opponent_id: u64, tick: u64) -> (f32, f32) {
    let me = player_position(snapshot, bot_id);
    let opponent = player_position(snapshot, opponent_id);
    let dx = opponent.x - me.x;
    let dz = opponent.z - me.z;
    let length = (dx * dx + dz * dz).sqrt().max(0.001);
    if length > 3.0 {
        (dx / length, dz / length)
    } else {
        // Strafe around the opponent instead of standing inside them.
        let direction = if (tick / 60).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        (-dz / length * direction, dx / length * direction)
    }
}

async fn free_fight() -> Value {
    let name = Scenario::FreeFight.name();
    let (server, mut bot_a, mut bot_b, mut recorder, snapshot) = setup(name).await;

    bot_a.select_weapon("railgun").await;
    bot_b.select_weapon("nailgun").await;
    let mut latest_snapshot = snapshot;
    let mut stats = FightStats::default();
    let mut step = 0_u64;

    let mut interval = tokio::time::interval(Duration::from_millis(50));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let deadline = sleep(Duration::from_secs(6));
    tokio::pin!(deadline);

    loop {
        tokio::select! {
            _ = interval.tick() => {
                step += 1;
                if step.is_multiple_of(2) {
                    let tick = latest_snapshot["serverTick"].as_u64().unwrap_or(0);
                    let (ax, az) = movement_input(&latest_snapshot, bot_a.id, bot_b.id, tick);
                    let (bx, bz) = movement_input(&latest_snapshot, bot_b.id, bot_a.id, tick);
                    bot_a.send_input(ax, az, false).await;
                    bot_b.send_input(bx, bz, false).await;
                }
                if step.is_multiple_of(10) {
                    let tick = latest_snapshot["serverTick"].as_u64().unwrap_or(0);
                    let aim_a = aim_at(&latest_snapshot, bot_a.id, bot_b.id, HITBOX_BODY_OFFSET_Y_M);
                    let aim_b = aim_at(&latest_snapshot, bot_b.id, bot_a.id, HITBOX_BODY_OFFSET_Y_M);
                    bot_a.fire("railgun", aim_a, tick).await;
                    bot_b.fire("nailgun", aim_b, tick).await;
                }
            }
            message = bot_a.next_json() => {
                if message.get("type").and_then(Value::as_str) == Some("snapshot") {
                    latest_snapshot = message.clone();
                }
                stats.observe(&message);
                recorder.record(bot_a.id, &message);
            }
            message = bot_b.next_json() => {
                recorder.record(bot_b.id, &message);
            }
            _ = &mut deadline => break,
        }
    }

    let final_tick = latest_snapshot["serverTick"].as_u64().unwrap_or(0) + 30;
    for message in collect_until_tick(
        &mut bot_a,
        &mut recorder,
        final_tick,
        Duration::from_secs(2),
    )
    .await
    {
        stats.observe(&message);
    }

    assert!(stats.snapshots > 0, "free fight produced no snapshots");
    assert!(stats.railgun_shots > 0, "railgun bot never fired");
    assert!(stats.nailgun_shots > 0, "nailgun bot never fired");
    assert!(
        stats.projectiles > 0,
        "nailgun fired but no projectile spawned"
    );
    assert!(
        stats.pending_railgun_damage.is_empty(),
        "railgun hits without matching damage events: {:?}",
        stats.pending_railgun_damage
    );
    assert!(
        stats.errors.is_empty(),
        "free fight errors: {:?}",
        stats.errors
    );

    let summary = json!({
        "scenario": name,
        "status": "pass",
        "data": recorder.path(),
        "botA": {"id": bot_a.id, "weapon": "railgun"},
        "botB": {"id": bot_b.id, "weapon": "nailgun"},
        "stats": stats.summary(),
    });
    write_summary(name, &summary);
    recorder.finish();
    server.stop().await;
    summary
}

#[tokio::test]
async fn bot_combat_scenarios() {
    if std::env::var_os("BOT_COMBAT_DEBUG").is_some() {
        let _ = tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .try_init();
    }
    let selected = std::env::var("BOT_COMBAT_SCENARIO").ok();
    if let Some(name) = &selected {
        let scenario = Scenario::from_name(name)
            .unwrap_or_else(|| panic!("unknown BOT_COMBAT_SCENARIO={name}"));
        let summary = scenario.run().await;
        assert_eq!(summary["status"], "pass");
        println!(
            "scenario {} passed; data in {}",
            scenario.name(),
            output_root().display()
        );
        return;
    }

    for scenario in Scenario::ALL {
        let summary = scenario.run().await;
        assert_eq!(summary["status"], "pass", "{} failed", scenario.name());
        println!(
            "scenario {} passed; data in {}",
            scenario.name(),
            output_root().display()
        );
    }
}
