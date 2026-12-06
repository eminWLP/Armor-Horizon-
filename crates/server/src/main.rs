//! Armor Horizon Faz 2 — Yetkili Rust Oyun Sunucusu Başlatıcısı.
#![deny(unsafe_code)]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use content::Catalog;
use server::{start_server, ServerState};
use sim::SimConfig;

fn main() {
    let repo_root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let data_dir = repo_root.join("data");
    let catalog = Catalog::load_dir(&data_dir).unwrap_or_else(|err| {
        eprintln!("Veri kataloğu yüklenemedi: {err}");
        std::process::exit(1);
    });
    let map_id = if catalog.maps.contains_key("map-test-range") {
        "map-test-range".to_string()
    } else {
        match catalog.maps.keys().next() {
            Some(id) => id.clone(),
            None => {
                eprintln!("Harita bulunamadı");
                std::process::exit(1);
            }
        }
    };

    let state = ServerState::new(catalog, &map_id, SimConfig::default()).unwrap_or_else(|err| {
        eprintln!("Maç başlatılamadı: {err}");
        std::process::exit(1);
    });
    let shared = Arc::new(Mutex::new(state));
    let stop = Arc::new(AtomicBool::new(false));
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let bind = format!("127.0.0.1:{port}");

    let addr = start_server(&bind, repo_root, shared, Arc::clone(&stop)).unwrap_or_else(|err| {
        eprintln!("Sunucu dinlemeye başlayamadı ({bind}): {err}");
        std::process::exit(1);
    });
    println!("Armor Horizon authoritative Rust server listening on http://{addr}");

    while !stop.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_secs(1));
    }
}
