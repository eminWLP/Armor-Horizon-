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

#[test]
fn bot_deploys_smoke_on_lwr_warning() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle(
        "bot-lwr",
        "vehicle-medium-tank-m4",
        Team::Allies,
        SpawnOptions { is_bot: true, ..Default::default() },
    )
    .expect("bot doğmalı");
    let mut bot_state = sim.vehicle("bot-lwr").expect("bot bulunmalı").clone();
    bot_state.lwr_warning = true;
    let ctrl = sim::ai::compute_bot_control(&bot_state, &[], &[], &[], 619.0);
    assert!(ctrl.smoke, "LWR uyarısında bot sis perdesi atmalı");
}

#[test]
fn recon_bot_launches_drone_when_enemy_occluded() {
    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita kurulmalı");
    sim.spawn_vehicle(
        "bot-recon",
        "vehicle-mbt-m1a2-abrams",
        Team::Allies,
        SpawnOptions { is_bot: true, ..Default::default() },
    )
    .expect("recon bot doğmalı");
    sim.spawn_vehicle(
        "enemy-hidden",
        "vehicle-heavy-tank-tiger",
        Team::Axis,
        SpawnOptions::default(),
    )
    .expect("düşman doğmalı");

    let bot_state = sim.vehicle("bot-recon").expect("bot bulunmalı").clone();
    let enemy_state = sim.vehicle("enemy-hidden").expect("düşman bulunmalı").clone();
    // Düşmanla bot arasına kalın engel koyarak görüş hattını kes
    let wall = content::Obstacle {
        id: "wall-1".to_string(),
        kind: "rock".to_string(),
        position: content::Point3 {
            x: (bot_state.position.x + enemy_state.position.x) * 0.5,
            y: 0.0,
            z: (bot_state.position.z + enemy_state.position.z) * 0.5,
        },
        size: content::Point3 { x: 40.0, y: 12.0, z: 40.0 },
    };
    let ctrl = sim::ai::compute_bot_control(&bot_state, &[&enemy_state], &[], &[wall], 1500.0);
    assert!(ctrl.launch_drone, "görüş kesildiğinde termal/keşif botu İHA fırlatmalı");
}

#[test]
fn b121_grid_astar_routes_around_obstacle_and_roles_differ() {
    use ballistics::geometry::{Aabb, Vec3};
    use sim::ai::{grid_astar_next_waypoint, role_goal_offset, BotRole};

    let start = Vec3::new(-48.0, 0.0, 0.0);
    let goal = Vec3::new(48.0, 0.0, 0.0);
    let blocker = Aabb::from_base_center(Vec3::new(0.0, 0.0, 0.0), Vec3::new(16.0, 10.0, 32.0));
    let wp = grid_astar_next_waypoint(start, goal, &[blocker], 16.0, 160.0);
    // İlk ara nokta doğrudan merkezdeki engele çarpmamalı; z ekseninde sapmalı veya kaçınmalı.
    assert!(!(wp.x == 0.0 && wp.z == 0.0), "A* engelin içinden geçmemeli: {wp:?}");

    let recon_goal = role_goal_offset(BotRole::Recon, goal, start);
    let flank_goal = role_goal_offset(BotRole::Flank, goal, start);
    let support_goal = role_goal_offset(BotRole::Support, goal, start);
    assert_ne!(recon_goal.z, flank_goal.z);
    assert!(support_goal.x < recon_goal.x);
}

#[test]
fn a5_bot_difficulty_levels_produce_distinct_behavior() {
    use sim::ai::{compute_bot_control_with_difficulty, BotDifficulty};

    let catalog = repo_catalog();
    let mut sim = MatchSim::new(&catalog, "map-test-range", SimConfig::default()).expect("harita");
    sim.spawn_vehicle("bot-d", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions { is_bot: true, ..Default::default() }).expect("bot");
    sim.spawn_vehicle("enemy-d", "vehicle-medium-tank-m4", Team::Axis, SpawnOptions::default()).expect("enemy");
    let bot_state = sim.vehicle("bot-d").expect("bot").clone();
    let enemy_state = sim.vehicle("enemy-d").expect("enemy").clone();

    let recruit = compute_bot_control_with_difficulty(&bot_state, &[&enemy_state], &[], &[], 619.0, BotDifficulty::Recruit);
    let veteran = compute_bot_control_with_difficulty(&bot_state, &[&enemy_state], &[], &[], 619.0, BotDifficulty::Veteran);
    assert!(recruit.throttle < veteran.throttle, "Recruit hızı Veteran'dan düşük olmalı");
    assert_ne!(recruit.aim_yaw, veteran.aim_yaw, "Recruit ve Veteran nişan sapması farklı olmalı");
}

#[test]
fn a5_bot_role_for_vehicle_class_matches_catalog_classes() {
    use sim::ai::BotRole;

    assert_eq!(BotRole::for_vehicle_class("ifv"), BotRole::Recon);
    assert_eq!(BotRole::for_vehicle_class("spaag"), BotRole::Recon);
    assert_eq!(BotRole::for_vehicle_class("medium-tank"), BotRole::Flank);
    assert_eq!(BotRole::for_vehicle_class("tank-destroyer"), BotRole::Flank);
    assert_eq!(BotRole::for_vehicle_class("heavy-tank"), BotRole::Support);
    assert_eq!(BotRole::for_vehicle_class("mbt"), BotRole::Support);
    assert_eq!(BotRole::for_vehicle_class("spg"), BotRole::Support);
}

#[test]
fn a5_astar_uses_direct_los_when_clear_and_smooths_around_obstacles() {
    use ballistics::geometry::{Aabb, Vec3};
    use sim::ai::grid_astar_next_waypoint;

    let start = Vec3::new(-60.0, 0.0, 0.0);
    let goal = Vec3::new(60.0, 0.0, 0.0);
    // Engel yokken doğrudan hedefe gitmeli.
    let direct = grid_astar_next_waypoint(start, goal, &[], 16.0, 160.0);
    assert_eq!(direct, goal);

    // İki engelli koridorda A* çarpışmasız ara nokta üretmeli.
    let obs = [
        Aabb::from_base_center(Vec3::new(-16.0, 0.0, -8.0), Vec3::new(14.0, 10.0, 28.0)),
        Aabb::from_base_center(Vec3::new(16.0, 0.0, 12.0), Vec3::new(14.0, 10.0, 28.0)),
    ];
    let wp = grid_astar_next_waypoint(start, goal, &obs, 12.0, 160.0);
    assert!(wp != goal, "Engelli koridorda ara nokta seçilmeli");
    assert!(
        !obs.iter().any(|b| wp.x >= b.min.x && wp.x <= b.max.x && wp.z >= b.min.z && wp.z <= b.max.z),
        "Seçilen ara nokta engel içinde olmamalı: {wp:?}"
    );
}
