//! Regression coverage for three human clients sharing one authoritative world.

#[allow(dead_code)]
mod bot_combat_support;

use std::time::Duration;

use bot_combat_support::{start_server_with_config, wait_until, Bot, Recorder};
use slugger_server::network::ServerConfig;

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn three_humans_share_one_world_without_practice_bot() {
    let server = start_server_with_config(ServerConfig {
        practice_bot: true,
        ..ServerConfig::default()
    })
    .await;
    let mut recorder = Recorder::new("multiplayer_capacity");
    let mut clients = Vec::new();
    for _ in 0..3 {
        clients.push(Bot::connect(server.addr).await);
    }

    assert_eq!(
        clients.iter().map(|client| client.id).collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    for (index, client) in clients.iter_mut().enumerate() {
        client
            .send_input_with_yaw(0.0, 0.0, false, (index as f32 + 1.0) * 0.5)
            .await;
    }

    for client in &mut clients {
        let snapshot = wait_until(client, &mut recorder, Duration::from_secs(5), |message| {
            if message.get("type").and_then(|value| value.as_str()) != Some("snapshot") {
                return false;
            }
            let Some(players) = message["players"].as_array() else {
                return false;
            };
            let ids: Vec<u64> = players
                .iter()
                .filter_map(|player| player["playerId"].as_u64())
                .collect();
            if ids.len() != 3 || ![1, 2, 3].iter().all(|expected| ids.contains(expected)) {
                return false;
            }
            (1..=3).all(|id| {
                let expected = id as f64 * 0.5;
                players
                    .iter()
                    .find(|player| player["playerId"].as_u64() == Some(id))
                    .and_then(|player| player["aimYaw"].as_f64())
                    .is_some_and(|yaw| (yaw - expected).abs() < 1.0e-4)
            })
        })
        .await
        .expect("every client should see all three humans and no practice bot");

        let names: Vec<&str> = snapshot["players"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|player| player["name"].as_str())
            .collect();
        assert!(!names.contains(&"BOT"));
    }

    recorder.finish();
    drop(clients);
    server.stop().await;
}
