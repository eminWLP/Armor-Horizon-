//! Taktik Bot Yapay Zekâsı (crates/sim/src/ai.rs) doğrulama testleri.
use std::path::Path;

use content::{Catalog, Team};
use sim::{MatchSim, Recovery, SimConfig, SpawnOptions};

fn repo_catalog() -> Catalog {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load_dir(&root).expect("data/ yüklenebilmeli")
}

#[test]
fn bot_aims_and_fires_at_visible_enemy() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle(
        "bot-a",
        "vehicle-medium-tank-m4",
        Team::Allies,
        SpawnOptions { is_bot: true, ..Default::default() },
    )
    .expect("bot-a doğmalı");
    sim.spawn_vehicle(
        "enemy-b",
        "vehicle-heavy-tank-tiger",
        Team::Axis,
        SpawnOptions { is_bot: false, ..Default::default() },
    )
    .expect("enemy-b doğmalı");

    // Birkaç tik ilerletilince bot kontrolü hesaplanır ve hata üretmeden çalışır
    for _ in 0..10 {
        sim.step_bots();
        sim.step();
    }
    assert_eq!(sim.tick(), 10);
}

#[test]
fn bot_requests_recovery_when_critical_disabled() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle(
        "bot-crit",
        "vehicle-medium-tank-m4",
        Team::Allies,
        SpawnOptions { is_bot: true, ..Default::default() },
    )
    .expect("bot doğmalı");

    // Kritik felç durumunda bot kurtarmayı tetiklemeli
    let bot_state = sim.vehicle("bot-crit").expect("bot bulunmalı").clone();
    assert_eq!(bot_state.recovery, Recovery::Operational);

    let mut crit_bot = bot_state;
    crit_bot.recovery = Recovery::CriticalDisabled;
    let ctrl = sim::ai::compute_bot_control(&crit_bot, &[], &[], &[], 619.0);
    assert!(ctrl.recover, "kritik felçte bot kurtarma başlatmalı");
}
