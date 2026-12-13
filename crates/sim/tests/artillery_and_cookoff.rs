//! Karşı-batarya CEP daralması (250m -> 60m -> 15m), SPG FO ve mühimmat pişmesi testleri.
use std::path::Path;

use ballistics::geometry::Vec3;
use content::{Catalog, Team};
use sim::{Control, Event, MatchSim, SimConfig, SpawnOptions, Viewer};

fn repo_catalog() -> Catalog {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load_dir(&root).expect("data/ yüklenebilmeli")
}

#[test]
fn counter_battery_narrows_cep_across_three_105mm_plus_shots() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle("spg-1", "vehicle-spg-m7-priest", Team::Allies, SpawnOptions::default())
        .expect("spg doğmalı");
    sim.spawn_vehicle("obs-axis", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default())
        .expect("gözlemci doğmalı");

    let mut ceps = Vec::new();
    for _ in 0..3 {
        sim.set_control(
            "spg-1",
            Control {
                fire: true,
                ..Default::default()
            },
        )
        .expect("ateş verilmeli");
        // İlk tikte ateş etsin, sonra yükleme süresi dolana kadar ilerlet
        let events = sim.step();
        for ev in events {
            if let Event::CounterBatteryPing { cep_radius_m, team, .. } = ev {
                assert_eq!(team, Team::Axis);
                ceps.push(cep_radius_m);
            }
        }
        sim.set_control("spg-1", Control::default()).expect("durmalı");
        for _ in 0..300 {
            sim.step();
        }
    }
    assert_eq!(ceps, vec![250.0, 60.0, 15.0], "CEP 250 -> 60 -> 15 daralmalı");

    // Karşı-batarya yalnızca düşman takıma (Axis) görünür, Allies'a sızmaz
    let axis_snap = sim.snapshot(Viewer::Team(Team::Axis));
    let allies_snap = sim.snapshot(Viewer::Team(Team::Allies));
    assert_eq!(axis_snap.counter_battery.len(), 1);
    assert_eq!(allies_snap.counter_battery.len(), 0);
}

#[test]
fn fo_ping_clears_spg_blind_indirect_dispersion() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle("spg-1", "vehicle-spg-m7-priest", Team::Allies, SpawnOptions::default())
        .expect("spg doğmalı");
    sim.spawn_vehicle("fo-1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default())
        .expect("fo doğmalı");

    assert!(sim.add_ping("fo-1", "enemy_armor", Vec3::new(100.0, 0.0, 0.0)));
    let yaw = sim.vehicle("spg-1").expect("spg olmalı").turret_yaw;
    sim.set_control(
        "spg-1",
        Control {
            aim_yaw: Some(yaw),
            aim_pitch: Some(0.1),
            fire: true,
            ..Default::default()
        },
    )
    .expect("ateş verilmeli");
    let events = sim.step();
    let fired = events.iter().find_map(|e| match e {
        Event::Fire { direction, .. } => Some(*direction),
        _ => None,
    });
    let dir = fired.expect("SPG ateş etmeli");
    assert!((dir.y - 0.1_f64.sin()).abs() < 1e-6, "FO pingi varken kör sapma uygulanmamalı");
}

#[test]
fn a1_spg_without_fo_ping_applies_blind_dispersion() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita");
    sim.spawn_vehicle("spg-1", "vehicle-spg-m7-priest", Team::Allies, SpawnOptions::default()).expect("spg");
    let yaw = sim.vehicle("spg-1").expect("spg").turret_yaw;
    sim.set_control(
        "spg-1",
        Control {
            aim_yaw: Some(yaw),
            aim_pitch: Some(0.15),
            fire: true,
            ..Default::default()
        },
    )
    .expect("ctrl");
    let events = sim.step();
    let dir = events
        .iter()
        .find_map(|e| match e {
            Event::Fire { direction, .. } => Some(*direction),
            _ => None,
        })
        .expect("SPG ateş etmeli");
    assert!((dir.y - 0.15_f64.sin()).abs() > 1e-4, "FO pingi yokken kör dolaylı sapma uygulanmalı");
}
