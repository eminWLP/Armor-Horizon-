//! 16v16 (32 araç) stres/fuzz testi ve Keşif İHA (ReconDrone) + LWR doğrulama testleri.
use std::path::Path;
use std::time::Instant;

use content::{Catalog, Team};
use sim::{Control, MatchSim, SimConfig, SpawnOptions, Viewer};

fn repo_catalog() -> Catalog {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load_dir(&root).expect("data/ yüklenebilmeli")
}

#[test]
fn qa_fuzz_16v16_300_ticks_no_nan_and_replay_verifies() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    let templates = [
        "vehicle-medium-tank-m4",
        "vehicle-heavy-tank-tiger",
        "vehicle-tank-destroyer-m18",
        "vehicle-spaag-test",
        "vehicle-spg-m7-priest",
    ];

    for i in 0..16 {
        let tpl = templates[i % templates.len()];
        sim.spawn_vehicle(
            &format!("allies-{i}"),
            tpl,
            Team::Allies,
            SpawnOptions { is_bot: true, ..Default::default() },
        )
        .expect("allies bot doğmalı");
        sim.spawn_vehicle(
            &format!("axis-{i}"),
            tpl,
            Team::Axis,
            SpawnOptions { is_bot: true, ..Default::default() },
        )
        .expect("axis bot doğmalı");
    }

    let start = Instant::now();
    for tick in 0..300_u64 {
        sim.step_bots();
        if tick == 5 {
            let _ = sim.set_control(
                "allies-0",
                Control {
                    launch_drone: true,
                    ..Default::default()
                },
            );
        }
        if tick % 30 == 10 {
            let _ = sim.set_control(
                "axis-0",
                Control {
                    smoke: true,
                    coax_fire: true,
                    ..Default::default()
                },
            );
        }
        sim.step();
    }
    let elapsed = start.elapsed();
    let avg_ms = elapsed.as_secs_f64() * 1000.0 / 300.0;

    assert_eq!(sim.tick(), 300);
    assert!(sim.verify_replay().is_ok(), "300 tik sonunda replay zinciri doğrulanmalı");
    assert!(
        avg_ms < 5.0,
        "16v16 tik ortalaması bütçeyi aşmamalı (ölçülen: {avg_ms:.3} ms/tik)"
    );

    for viewer in [Viewer::Team(Team::Allies), Viewer::Team(Team::Axis)] {
        let snap = sim.snapshot(viewer);
        for v in &snap.vehicles {
            assert!(v.position.x.is_finite() && v.position.y.is_finite() && v.position.z.is_finite());
            assert!(v.speed.is_finite() && v.yaw.is_finite() && v.turret_yaw.is_finite() && v.gun_pitch.is_finite());
        }
    }
}

#[test]
fn recon_drone_spots_enemy_within_120m_and_triggers_lwr() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");

    sim.spawn_vehicle(
        "scout-allies",
        "vehicle-tank-destroyer-m18",
        Team::Allies,
        SpawnOptions::default(),
    )
    .expect("allies doğmalı");
    sim.spawn_vehicle(
        "target-axis",
        "vehicle-heavy-tank-tiger",
        Team::Axis,
        SpawnOptions::default(),
    )
    .expect("axis doğmalı");

    let allies_pos = sim
        .snapshot(Viewer::Team(Team::Allies))
        .vehicles
        .iter()
        .find(|v| v.id == "scout-allies")
        .expect("allies görünmeli")
        .position;
    let axis_pos = sim
        .snapshot(Viewer::Team(Team::Axis))
        .vehicles
        .iter()
        .find(|v| v.id == "target-axis")
        .expect("axis kendi takımında görünmeli")
        .position;
    let yaw = (axis_pos.z - allies_pos.z).atan2(axis_pos.x - allies_pos.x);

    // Kuleyi düşman yönüne çevir
    for _ in 0..60 {
        let _ = sim.set_control(
            "scout-allies",
            Control {
                aim_yaw: Some(yaw),
                ..Default::default()
            },
        );
        sim.step();
    }

    // Allies duman atarak kendi doğrudan görüşünü keser ve düşman yönüne İHA fırlatır
    let _ = sim.set_control(
        "scout-allies",
        Control {
            aim_yaw: Some(yaw),
            smoke: true,
            launch_drone: true,
            ..Default::default()
        },
    );
    sim.step();
    let _ = sim.set_control("scout-allies", Control::default());

    let snap_after_smoke = sim.snapshot(Viewer::Team(Team::Allies));
    assert_eq!(snap_after_smoke.drones.len(), 1, "keşif İHA'sı aktif olmalı");
    assert!(
        !snap_after_smoke.vehicles.iter().any(|v| v.id == "target-axis"),
        "duman perdesi doğrudan tank görüşünü kesmeli"
    );

    // İHA dumanın ötesine uçup 120 m menzilinde düşmanı tespit edene kadar ilerlet
    let mut spotted = false;
    let mut lwr_triggered = false;
    for _ in 0..600 {
        sim.step();
        let snap_allies = sim.snapshot(Viewer::Team(Team::Allies));
        let snap_axis = sim.snapshot(Viewer::Team(Team::Axis));
        if snap_allies.vehicles.iter().any(|v| v.id == "target-axis") {
            spotted = true;
        }
        if snap_axis
            .vehicles
            .iter()
            .find(|v| v.id == "target-axis")
            .map_or(false, |v| v.lwr_warning)
        {
            lwr_triggered = true;
        }
        if spotted && lwr_triggered {
            break;
        }
    }

    assert!(spotted, "120 m menzilli keşif İHA'sı düşmanı PVS içinde görünür kılmalı");
    assert!(lwr_triggered, "düşman araçta LWR uyarısı tetiklenmeli");
}

#[test]
fn e6_modern_16v16_combined_arms_no_nan_and_spectator_pvs_clean() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-fulda-frontline", SimConfig::default()).expect("harita");
    let templates = [
        "vehicle-mbt-m1a2-abrams",
        "vehicle-mbt-leopard2a6",
        "vehicle-ifv-bradley-m3",
        "vehicle-mbt-m60a1",
        "vehicle-mbt-t55a",
    ];
    for i in 0..16 {
        let tpl = templates[i % templates.len()];
        sim.spawn_vehicle(
            &format!("mod-a-{i}"),
            tpl,
            Team::Allies,
            SpawnOptions { is_bot: true, ..Default::default() },
        )
        .expect("allies");
        sim.spawn_vehicle(
            &format!("mod-x-{i}"),
            tpl,
            Team::Axis,
            SpawnOptions { is_bot: true, ..Default::default() },
        )
        .expect("axis");
    }
    for tick in 0..180_u64 {
        sim.step_bots();
        if tick == 10 {
            let _ = sim.set_control("mod-a-0", Control { launch_drone: true, ..Default::default() });
        }
        sim.step();
    }
    assert!(sim.verify_replay().is_ok(), "Modern 16v16 replay zinciri geçerli olmalı");
    let spec = sim.snapshot(Viewer::Spectator);
    assert!(spec.vehicles.is_empty(), "İzleyici snapshot'ında araç sızıntısı olmamalı");
    let allies = sim.snapshot(Viewer::Team(Team::Allies));
    for v in &allies.vehicles {
        assert!(v.position.x.is_finite() && v.position.z.is_finite() && v.yaw.is_finite());
    }
}
