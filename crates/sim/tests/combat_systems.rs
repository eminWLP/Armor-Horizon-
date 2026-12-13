//! Hard-Kill APS, Koaksiyel MG ve STAB_2AXIS stabilizatör testleri.
use std::path::Path;

use content::{Catalog, Team};
use sim::{Control, Event, MatchSim, SimConfig, SpawnOptions};

fn repo_catalog() -> Catalog {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load_dir(&root).expect("data/ yüklenebilmeli")
}

#[test]
fn coax_mg_fires_independently_while_main_gun_reloads() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle("allies-1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default())
        .expect("allies doğmalı");

    // Ana top ateşlenip yüklemeye girdiğinde koaksiyel MG ateş edebilmeli
    sim.set_control(
        "allies-1",
        Control {
            fire: true,
            coax_fire: true,
            ..Default::default()
        },
    )
    .expect("kontrol atanmalı");
    let events = sim.step();
    assert!(events.iter().any(|e| matches!(e, Event::Fire { .. })), "ana top ateşlemeli");
    assert!(events.iter().any(|e| matches!(e, Event::CoaxFire { .. })), "koaksiyel MG ateşlemeli");

    // Yükleme devam ederken sonraki tiklerde tekrar koaksiyel ateş açılabilmeli
    for _ in 0..2 {
        sim.step();
    }
    let next_events = sim.step();
    assert!(
        next_events.iter().any(|e| matches!(e, Event::CoaxFire { .. })),
        "ana top yüklenirken koaksiyel MG bağımsız ateş edebilmeli"
    );
}

#[test]
fn moving_unstabilized_tank_has_gun_bounce_while_stab_2axis_stays_exact() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle("wwii", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default())
        .expect("wwii doğmalı");
    sim.spawn_vehicle("modern", "vehicle-mbt-m1a2-abrams", Team::Axis, SpawnOptions::default())
        .expect("modern doğmalı");

    // İki aracı hızlandır
    for id in ["wwii", "modern"] {
        sim.set_control(
            id,
            Control {
                throttle: 1.0,
                ..Default::default()
            },
        )
        .expect("gaz verilmeli");
    }
    for _ in 0..25 {
        sim.step();
    }

    // Hareket halindeyken nişan almadan ateşle
    for id in ["wwii", "modern"] {
        let yaw = sim.vehicle(id).expect("araç olmalı").turret_yaw;
        sim.set_control(
            id,
            Control {
                throttle: 1.0,
                aim_yaw: Some(yaw),
                aim_pitch: Some(0.0),
                fire: true,
                ..Default::default()
            },
        )
        .expect("ateş verilmeli");
    }
    let events = sim.step();
    let mut modern_dir_y = None;
    let mut wwii_dir_y = None;
    for ev in events {
        if let Event::Fire { shooter_id, direction, .. } = ev {
            if shooter_id == "modern" {
                modern_dir_y = Some(direction.y);
            } else if shooter_id == "wwii" {
                wwii_dir_y = Some(direction.y);
            }
        }
    }
    assert!(modern_dir_y.expect("modern ateş etmeli").abs() < 1e-6, "STAB_2AXIS salınım yapmamalı");
    assert!(wwii_dir_y.expect("wwii ateş etmeli").abs() > 1e-4, "stabilizatörsüz tank hareket halinde salınım yapmalı");
}

#[test]
fn m1a2_abrams_has_iron_fist_aps_charges_loaded_from_data() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-fulda-frontline", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle("abrams", "vehicle-mbt-m1a2-abrams", Team::Allies, SpawnOptions::default())
        .expect("abrams doğmalı");
    let v = sim.vehicle("abrams").expect("abrams bulunmalı");
    assert!(v.aps_charges > 0, "M1A2 Abrams data/ içinden APS yükü almalı");
    assert!(v.capabilities.iter().any(|c| c == "STAB_2AXIS"));
}

#[test]
fn a3_crew_skills_improve_reload_and_mobility_factors() {
    use sim::progression::CrewSkills;

    let rookie = CrewSkills::default();
    let ace = CrewSkills {
        loader_level: 5,
        driver_level: 5,
        repair_level: 5,
        keen_vision_level: 5,
    };
    assert!(ace.reload_multiplier() < rookie.reload_multiplier(), "Usta yükleyici daha hızlı doldurmalı");
    assert!(ace.mobility_multiplier() > rookie.mobility_multiplier(), "Usta sürücü daha çevik olmalı");
    assert!(ace.repair_speed_multiplier() > rookie.repair_speed_multiplier(), "Usta onarım ekibi daha hızlı onarmalı");
    assert!(ace.spotting_multiplier() > rookie.spotting_multiplier(), "Keskin görüş daha uzağı seçmeli");
}
