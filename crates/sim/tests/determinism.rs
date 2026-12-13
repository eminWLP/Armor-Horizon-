//! Deterministik tekrar: aynı tohum ve aynı girdi aynı zinciri üretir; tampon sarmasında doğrulama geçerli kalır.
use std::path::Path;

use content::{Catalog, Team};
use sim::{Control, MatchSim, SimConfig, SpawnOptions};

fn scenario(seed: u32) -> MatchSim {
    let catalog = Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("veri yüklenmeli");
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig { seed, ..SimConfig::default() }).expect("sim kurulmalı");
    sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
    sim.spawn_vehicle("x1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default()).expect("x1");
    sim
}

fn drive(sim: &mut MatchSim, tick: u64) {
    let steer = (tick as f64 / 40.0).sin() * 0.6;
    sim.set_control(
        "a1",
        Control {
            throttle: 0.7,
            steer,
            aim_yaw: Some(0.3),
            aim_pitch: Some(0.0),
            fire: tick % 90 == 0,
            ..Control::default()
        },
    )
    .expect("a1 kontrol");
    sim.set_control(
        "x1",
        Control {
            throttle: 0.4,
            steer: -steer,
            aim_yaw: Some(3.0),
            aim_pitch: Some(0.0),
            fire: tick % 75 == 0,
            ..Control::default()
        },
    )
    .expect("x1 kontrol");
}

#[test]
fn identical_seed_and_inputs_produce_identical_chain() {
    let mut a = scenario(42);
    let mut b = scenario(42);
    for tick in 0..900 {
        drive(&mut a, tick);
        drive(&mut b, tick);
        a.step();
        b.step();
        assert_eq!(a.replay_head(), b.replay_head(), "tik {tick} üzerinde ayrıştı");
    }
    assert_eq!(a.state_digest(), b.state_digest());
}

#[test]
fn different_seed_diverges() {
    let a = scenario(42);
    let b = scenario(43);
    assert_ne!(a.state_digest(), b.state_digest());
}

#[test]
fn replay_chain_verifies_across_buffer_wrap() {
    let mut sim = scenario(7);
    for tick in 0..3700 {
        drive(&mut sim, tick);
        sim.step();
    }
    let verified = sim.verify_replay().expect("tampon sarmasına rağmen zincir geçerli olmalı");
    assert_eq!(verified, 3600);
}

#[test]
fn b014_bot_match_replay_resimulation_matches_state_digest() {
    let catalog = Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("veri");
    let cfg = SimConfig { seed: 777, ..SimConfig::default() };
    let mut sim1 = MatchSim::new(&catalog, "map-test-range", cfg.clone()).expect("sim1");
    let mut sim2 = MatchSim::new(&catalog, "map-test-range", cfg).expect("sim2");
    for (id, tpl, team) in [
        ("b-a1", "vehicle-medium-tank-m4", Team::Allies),
        ("b-x1", "vehicle-heavy-tank-tiger", Team::Axis),
    ] {
        sim1.spawn_vehicle(id, tpl, team, SpawnOptions { is_bot: true, ..Default::default() }).expect("spawn1");
        sim2.spawn_vehicle(id, tpl, team, SpawnOptions { is_bot: true, ..Default::default() }).expect("spawn2");
    }
    for _ in 0..1000 {
        sim1.step_bots();
        sim1.step();
        sim2.step_bots();
        sim2.step();
    }
    let archive = sim1.export_replay_archive();
    let encoded = archive.encode_text();
    let decoded = sim::replay::ReplayArchive::decode_text(&encoded).expect("decode");
    assert!(sim::replay::ReplayLog::from_archive(&decoded, 3600).is_ok());
    assert_eq!(sim1.state_digest(), sim2.state_digest());
    assert_eq!(sim1.replay_head(), sim2.replay_head());
}
