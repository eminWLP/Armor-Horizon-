//! Faz 3 (RFC-2026-007) — Godot Rust istemcisinin yetkili Rust sunucuya karşı başsız maç testi.
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use content::{Catalog, Team};
use godot_client::{GodotClient, GodotControlInput, ServerMessage};
use server::{start_server, ServerState};
use sim::SimConfig;

#[test]
fn godot_rust_client_completes_headless_match_against_server() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    let mut client = GodotClient::connect(&addr.to_string()).expect("Godot istemcisi bağlanmalı");
    client
        .send_join("vehicle-medium-tank-m4", Team::Allies, "GodotTester")
        .expect("join gönderilmeli");

    let mut saw_welcome = false;
    let mut saw_state = false;
    for _ in 0..40 {
        for msg in client.poll_messages().expect("mesajlar okunmalı") {
            match msg {
                ServerMessage::Welcome { team, tick_rate, .. } => {
                    assert_eq!(team, Team::Allies);
                    assert_eq!(tick_rate, 30);
                    saw_welcome = true;
                }
                ServerMessage::State { snapshot } => {
                    let vehicles = snapshot["vehicles"].as_array().expect("vehicles dizisi olmalı");
                    assert!(!vehicles.is_empty());
                    saw_state = true;
                }
                ServerMessage::Radio { .. } => {}
            }
        }
        if saw_welcome && saw_state {
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(saw_welcome && saw_state, "welcome ve ilk state alınmalı");

    client
        .send_control(&GodotControlInput {
            throttle: 0.75,
            fire: true,
            smoke: true,
            ..GodotControlInput::default()
        })
        .expect("kontrol gönderilmeli");
    client
        .send_ping(25.0, -10.0, "enemy", Some("bot-axis-1"))
        .expect("ping gönderilmeli");
    client
        .send_select_respawn("vehicle-heavy-tank-tiger")
        .expect("select_respawn gönderilmeli");

    let mut updated = false;
    for _ in 0..30 {
        let msgs = client.poll_messages().expect("güncel mesajlar okunmalı");
        if msgs.iter().any(|m| matches!(m, ServerMessage::State { .. })) {
            updated = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(updated, "kontrol sonrası güncel snapshot alınmalı");
    assert!(client.latest_snapshot.is_some());

    stop.store(true, Ordering::Relaxed);
}
