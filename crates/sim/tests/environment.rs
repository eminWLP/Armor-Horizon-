//! Duman perdesi PVS engellemesi, dinamik hava durumu görüş sınırı ve yangın/FPE testleri.
use std::path::Path;

use content::{Catalog, Team};
use sim::{Control, MatchSim, SimConfig, SpawnOptions, Viewer, WeatherPreset};

fn repo_catalog() -> Catalog {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load_dir(&root).expect("data/ yüklenebilmeli")
}

#[test]
fn smoke_cloud_blocks_enemy_visibility_in_snapshot() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle("allies-1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default())
        .expect("allies doğmalı");
    sim.spawn_vehicle("axis-1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default())
        .expect("axis doğmalı");

    // Düşman başlangıçta görünür veya görüş hattını engellemek için allies-1 önüne duman atar
    sim.set_control(
        "allies-1",
        Control {
            smoke: true,
            ..Default::default()
        },
    )
    .expect("kontrol atanmalı");
    sim.step();

    let snap = sim.snapshot(Viewer::Team(Team::Allies));
    assert_eq!(snap.smoke_clouds.len(), 1, "duman bulutu oluşmalı");
    let enemy_visible = snap.vehicles.iter().any(|v| v.id == "axis-1");
    assert!(!enemy_visible, "duman perdesi arkasındaki düşman snapshot'ta sızmamalı");
}

#[test]
fn weather_preset_restricts_visibility_and_updates_wind() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle("allies-1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default())
        .expect("allies doğmalı");
    sim.spawn_vehicle("axis-1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default())
        .expect("axis doğmalı");

    sim.set_weather(WeatherPreset::HeavyFog);
    let snap = sim.snapshot(Viewer::Team(Team::Allies));
    assert_eq!(snap.weather.preset, "heavy_fog");
    assert_eq!(snap.weather.visibility_m, 260.0);
    // Harita doğma noktaları arası > 260m olduğu için ağır siste düşman görünmez
    assert!(
        !snap.vehicles.iter().any(|v| v.id == "axis-1"),
        "260m ağır siste uzaktaki düşman gizli kalmalı"
    );
}

#[test]
fn a1_weather_presets_preserve_visibility_and_wind_ordering() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita");
    sim.set_weather(WeatherPreset::Clear);
    let clear = sim.snapshot(Viewer::Spectator).weather;
    sim.set_weather(WeatherPreset::WindyGusts);
    let windy = sim.snapshot(Viewer::Spectator).weather;
    sim.set_weather(WeatherPreset::HeavyFog);
    let fog = sim.snapshot(Viewer::Spectator).weather;
    sim.set_weather(WeatherPreset::Sandstorm);
    let sand = sim.snapshot(Viewer::Spectator).weather;
    sim.set_weather(WeatherPreset::NightCombat);
    let night = sim.snapshot(Viewer::Spectator).weather;

    assert!(clear.visibility_m >= windy.visibility_m);
    assert!(windy.visibility_m > fog.visibility_m);
    assert!(windy.wind_speed_mps > clear.wind_speed_mps);
    assert!(sand.wind_speed_mps > clear.wind_speed_mps);
    assert!(fog.fog_density > clear.fog_density);
    assert!(night.visibility_m < clear.visibility_m);
}
