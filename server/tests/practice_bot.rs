//! Protocol-level verification for the server-managed practice bot.

#[allow(dead_code)]
mod bot_combat_support;

use std::time::Duration;

use bot_combat_support::{
    aim_at, player_health, start_server_with_config, wait_until, Bot, Recorder,
};
use slugger_server::network::ServerConfig;
use tokio::time::sleep;

fn snapshot_has_settled_bot(message: &serde_json::Value) -> bool {
    if message.get("type").and_then(|value| value.as_str()) != Some("snapshot") {
        return false;
    }
    let Some(players) = message["players"].as_array() else {
        return false;
    };
    let has_bot = players
        .iter()
        .any(|player| player["name"].as_str() == Some("BOT"));
    let all_settled = players.iter().all(|player| {
        let grounded = player["grounded"].as_bool().unwrap_or(false);
        let vx = player["velocity"]["x"].as_f64().unwrap_or(1.0);
        let vy = player["velocity"]["y"].as_f64().unwrap_or(1.0);
        let vz = player["velocity"]["z"].as_f64().unwrap_or(1.0);
        grounded && vx.abs() < 0.01 && vy.abs() < 0.01 && vz.abs() < 0.01
    });
    has_bot && all_settled
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn practice_bot_is_visible_and_takes_authoritative_damage() {
    let server = start_server_with_config(ServerConfig {
        practice_bot: true,
        ..ServerConfig::default()
    })
    .await;
    let mut shooter = Bot::connect(server.addr).await;
    let mut recorder = Recorder::new("practice_bot");

    let snapshot = wait_until(
        &mut shooter,
        &mut recorder,
        Duration::from_secs(5),
        snapshot_has_settled_bot,
    )
    .await
    .expect("practice bot should appear in a settled snapshot");

    let bot = snapshot["players"]
        .as_array()
        .unwrap()
        .iter()
        .find(|player| player["name"].as_str() == Some("BOT"))
        .expect("BOT player");
    let bot_id = bot["playerId"].as_u64().expect("bot id");
    assert_eq!(bot_id, 0);
    assert_ne!(bot_id, shooter.id);
    assert_eq!(player_health(&snapshot, bot_id), 100);

    shooter.select_weapon("nailgun").await;
    sleep(Duration::from_millis(100)).await;
    let aim = aim_at(&snapshot, shooter.id, bot_id, 0.9);
    shooter.fire("nailgun", aim, 0).await;

    let damage = wait_until(
        &mut shooter,
        &mut recorder,
        Duration::from_secs(5),
        |message| {
            message.get("type").and_then(|value| value.as_str()) == Some("damageEvent")
                && message["targetId"].as_u64() == Some(bot_id)
        },
    )
    .await
    .expect("nailgun should damage the practice bot");

    assert_eq!(damage["attackerId"].as_u64(), Some(shooter.id));
    assert!(damage["damage"].as_i64().unwrap_or(0) > 0);
    assert!(damage["remainingHealth"].as_i64().unwrap_or(100) < 100);

    recorder.finish();
    server.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn practice_bot_leaves_when_second_human_joins_and_returns() {
    let server = start_server_with_config(ServerConfig {
        practice_bot: true,
        ..ServerConfig::default()
    })
    .await;
    let mut first = Bot::connect(server.addr).await;
    let mut recorder = Recorder::new("practice_bot_lifecycle");

    wait_until(
        &mut first,
        &mut recorder,
        Duration::from_secs(5),
        |message| {
            message.get("type").and_then(|value| value.as_str()) == Some("snapshot")
                && message["players"].as_array().is_some_and(|players| {
                    players
                        .iter()
                        .any(|player| player["name"].as_str() == Some("BOT"))
                })
        },
    )
    .await
    .expect("solo player should see the practice bot");

    let second = Bot::connect(server.addr).await;
    let snapshot = wait_until(
        &mut first,
        &mut recorder,
        Duration::from_secs(5),
        |message| {
            if message.get("type").and_then(|value| value.as_str()) != Some("snapshot") {
                return false;
            }
            let Some(players) = message["players"].as_array() else {
                return false;
            };
            players.len() == 2
                && players
                    .iter()
                    .all(|player| player["name"].as_str() != Some("BOT"))
        },
    )
    .await
    .expect("second human should remove the practice bot");
    assert_eq!(snapshot["players"].as_array().unwrap().len(), 2);

    drop(second);
    wait_until(
        &mut first,
        &mut recorder,
        Duration::from_secs(5),
        |message| {
            message.get("type").and_then(|value| value.as_str()) == Some("snapshot")
                && message["players"].as_array().is_some_and(|players| {
                    players
                        .iter()
                        .any(|player| player["name"].as_str() == Some("BOT"))
                })
        },
    )
    .await
    .expect("practice bot should return for solo play");

    recorder.finish();
    server.stop().await;
}
