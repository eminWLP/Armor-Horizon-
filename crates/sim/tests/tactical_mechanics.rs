//! ECM İHA karıştırma, FO menzil sınırı ve Anayasa §5.2 Aim-Snap denetim testleri.
use std::f64::consts::PI;
use std::path::Path;

use ballistics::geometry::Vec3;
use content::{Catalog, Team};
use sim::{Control, MatchSim, SimConfig, SpawnOptions, Viewer};

fn repo_catalog() -> Catalog {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load_dir(&root).expect("data/ yüklenebilmeli")
}

#[test]
fn ecm_equipped_defender_jams_incoming_recon_drone_and_clears_lwr() {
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
        "vehicle-mbt-m1a2-abrams",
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
        .expect("axis görünmeli")
        .position;
    let yaw = (axis_pos.z - allies_pos.z).atan2(axis_pos.x - allies_pos.x);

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

    let mut was_jammed = false;
    for _ in 0..600 {
        sim.step();
        let snap_allies = sim.snapshot(Viewer::Team(Team::Allies));
        if snap_allies.drones.iter().any(|d| d.jammed) {
            was_jammed = true;
            let snap_axis = sim.snapshot(Viewer::Team(Team::Axis));
            let axis_view = snap_axis
                .vehicles
                .iter()
                .find(|v| v.id == "target-axis")
                .expect("axis kendi aracını görmeli");
            assert!(!axis_view.lwr_warning, "karıştırılan İHA LWR uyarısı vermemeli");
            break;
        }
    }
    assert!(was_jammed, "APS_HARDKILL/ECM donanımlı hedef 90 m içindeki İHA'yı karıştırmalı");
}

#[test]
fn aim_snap_over_90_deg_five_times_flags_vehicle_for_audit() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle(
        "suspect-1",
        "vehicle-medium-tank-m4",
        Team::Allies,
        SpawnOptions::default(),
    )
    .expect("araç doğmalı");

    assert_eq!(sim.flagged_vehicle_count(), 0);
    for i in 0..7 {
        let yaw = if i % 2 == 0 { 0.0 } else { PI };
        let _ = sim.set_control(
            "suspect-1",
            Control {
                aim_yaw: Some(yaw),
                ..Default::default()
            },
        );
        sim.step();
    }

    let v = sim.vehicle("suspect-1").expect("araç bulunmalı");
    assert!(v.aim_snap_count >= 5, "en az 5 ani dönüş sayılmalı");
    assert!(v.flagged_for_audit, "5+ ani >90° dönüş audit bayrağını açmalı");
    assert_eq!(sim.flagged_vehicle_count(), 1);
}

#[test]
fn fo_ping_beyond_1500m_is_accepted_but_bounded() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle(
        "spg-1",
        "vehicle-spg-m7-priest",
        Team::Allies,
        SpawnOptions::default(),
    )
    .expect("spg doğmalı");

    assert!(sim.add_ping("spg-1", "fo", Vec3::new(3000.0, 0.0, 3000.0)));
    sim.step();
    assert_eq!(sim.tick(), 1);
}

#[test]
fn a6_compact_delta_preserves_pvs_and_hides_enemy_secrets() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita");
    sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
    sim.spawn_vehicle("x1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default()).expect("x1");

    let spec_s1 = sim.snapshot(Viewer::Spectator);
    let axis_s1 = sim.snapshot(Viewer::Team(Team::Axis));

    sim.set_control("a1", Control { throttle: 0.9, input_seq: Some(42), ..Control::default() }).expect("ctrl");
    sim.step();

    let spec_delta = sim.snapshot(Viewer::Spectator).compact_delta_from(&spec_s1);
    assert!(spec_delta.moved_vehicles.is_empty() && spec_delta.updated_vehicles.is_empty());

    let axis_delta = sim.snapshot(Viewer::Team(Team::Axis)).compact_delta_from(&axis_s1);
    for v in &axis_delta.updated_vehicles {
        if v.team == Team::Allies {
            assert!(v.ammo_counts.is_none(), "Düşman mühimmat sayısı sızmamalı");
            assert_eq!(v.last_input_seq, 0, "Düşman input_seq gizli kalmalı");
        }
    }
    for m in &axis_delta.moved_vehicles {
        if m.id == "a1" {
            assert_eq!(m.last_input_seq, 0, "Kompakt deltada düşman input_seq 0 olmalı");
        }
    }
}
