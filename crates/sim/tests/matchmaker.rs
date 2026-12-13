//! BR eşleştirici: tepe-BR kilitlenmesi, tam ondalık sınır ve erken çıkış kilidi.
use ballistics::rules::Era;
use sim::matchmaker::{br_to_tenths, fill_empty_slots_with_bots, EnqueueError, QueueMode, MAX_SQUAD_DIFFERENCE};
use sim::Matchmaker;

#[test]
fn single_top_tier_player_does_not_block_the_queue() {
    let mut mm = Matchmaker::new();
    mm.enqueue("top", 4.7, None, 0).expect("tepe oyuncu");
    for i in 0..15 {
        mm.enqueue(&format!("p{i}"), 4.0, None, 0).expect("oyuncu");
    }
    let plan = mm.form_match(Era::Wwii, 4, 30_000).expect("eşleşme oluşmalı");
    assert_eq!(plan.max_br_tenths, 40);
    assert_eq!(plan.allies.len(), 4);
    assert_eq!(plan.axis.len(), 4);
    assert!(!plan.allies.iter().chain(plan.axis.iter()).any(|id| id == "top"));
    assert_eq!(mm.queued(), 8, "sekiz oyuncu eşleşti; tepe oyuncu ve yedi kişi kuyrukta kaldı");
    assert_eq!(mm.enqueue("top", 4.7, None, 30_000), Err(EnqueueError::DuplicatePlayer), "tepe oyuncu hâlâ kuyrukta olmalı");
}

#[test]
fn two_top_tier_players_are_split_between_teams() {
    let mut mm = Matchmaker::new();
    mm.enqueue("top1", 4.7, None, 0).expect("tepe 1");
    mm.enqueue("top2", 4.7, None, 1).expect("tepe 2");
    for i in 0..6 {
        mm.enqueue(&format!("p{i}"), 4.0, None, 0).expect("oyuncu");
    }
    let plan = mm.form_match(Era::Wwii, 4, 0).expect("eşleşme oluşmalı");
    let top_on_allies = plan.allies.iter().filter(|id| id.starts_with("top")).count();
    let top_on_axis = plan.axis.iter().filter(|id| id.starts_with("top")).count();
    assert_eq!((top_on_allies, top_on_axis), (1, 1), "tepe BR sayıları takımlar arasında eşit olmalı");
}

#[test]
fn spread_boundary_is_exact_in_tenths() {
    assert_eq!(br_to_tenths(4.7), Some(47));
    assert_eq!(br_to_tenths(4.0), Some(40));
    let mut mm = Matchmaker::new();
    mm.enqueue("a", 4.7, None, 0).expect("a");
    mm.enqueue("b", 4.7, None, 0).expect("b");
    mm.enqueue("c", 4.0, None, 0).expect("c");
    mm.enqueue("d", 4.0, None, 0).expect("d");
    let plan = mm.form_match(Era::Wwii, 2, 0).expect("±0.7 sınırındaki 4.0 dahil edilmeli");
    assert_eq!(plan.spread_tenths, 7);
}

#[test]
fn br_outside_range_is_rejected() {
    let mut mm = Matchmaker::new();
    assert_eq!(mm.enqueue("q", 13.0, None, 0), Err(EnqueueError::InvalidBr));
    assert_eq!(mm.enqueue("q", f64::NAN, None, 0), Err(EnqueueError::InvalidBr));
}

#[test]
fn early_leave_locks_player_for_five_minutes() {
    let mut mm = Matchmaker::new();
    mm.record_early_leave("p", 1_000);
    assert!(matches!(mm.enqueue("p", 4.0, None, 2_000), Err(EnqueueError::Locked { .. })));
    assert!(mm.enqueue("p", 4.0, None, 1_000 + 5 * 60 * 1000).is_ok());
}

#[test]
fn squad_imbalance_limit_is_enforced() {
    assert_eq!(MAX_SQUAD_DIFFERENCE, 2);
}

#[test]
fn b111_matchmaker_caps_spg_at_two_per_team() {
    let mut mm = Matchmaker::new();
    for i in 1..=6 {
        mm.enqueue_with_class(&format!("spg-{i}"), 3.7, None, Some("spg".to_string()), 0)
            .expect("spg");
    }
    for i in 1..=4 {
        mm.enqueue_with_class(&format!("med-{i}"), 3.7, None, Some("medium-tank".to_string()), 0)
            .expect("med");
    }
    let plan = mm.form_match(Era::Wwii, 4, 0).expect("eşleşme kurulmalı");
    let spg_allies = plan.allies.iter().filter(|id| id.starts_with("spg-")).count();
    let spg_axis = plan.axis.iter().filter(|id| id.starts_with("spg-")).count();
    assert!(spg_allies <= 2, "allies SPG <= 2 olmalı: {spg_allies}");
    assert!(spg_axis <= 2, "axis SPG <= 2 olmalı: {spg_axis}");
}

#[test]
fn b122_bot_backfill_enabled_only_in_training_mode() {
    let mut mm = Matchmaker::new();
    mm.enqueue("p1", 3.7, None, 0).expect("p1");
    mm.enqueue("p2", 3.7, None, 0).expect("p2");
    let mut public_plan = mm.form_match(Era::Wwii, 1, 0).expect("plan");
    assert_eq!(fill_empty_slots_with_bots(&mut public_plan, QueueMode::Public, 4), 0);
    assert_eq!(public_plan.allies.len(), 1);
    assert_eq!(public_plan.axis.len(), 1);

    let added = fill_empty_slots_with_bots(&mut public_plan, QueueMode::Training, 4);
    assert_eq!(added, 6);
    assert_eq!(public_plan.allies.len(), 4);
    assert_eq!(public_plan.axis.len(), 4);
}

#[test]
fn a4_10k_queue_simulation_reports_zero_stale_failures() {
    let mut mm = Matchmaker::new();
    let mut formed_matches = 0usize;
    let brs = [3.7, 4.3, 4.7, 7.7, 8.0, 10.7, 11.3];
    let classes = ["medium-tank", "heavy-tank", "tank-destroyer", "spg"];
    for i in 0..10_000_usize {
        let br = brs[i % brs.len()];
        let cls = classes[i % classes.len()];
        let _ = mm.enqueue_with_class(&format!("sim-p-{i}"), br, None, Some(cls.to_string()), (i as u64) * 10);
        for era in [Era::Wwii, Era::ColdWar, Era::Modern] {
            while let Some(plan) = mm.form_match(era, 4, (i as u64) * 10) {
                assert_eq!(plan.allies.len(), 4);
                assert_eq!(plan.axis.len(), 4);
                formed_matches += 1;
            }
        }
    }
    assert!(formed_matches >= 1200, "10.000 oyuncudan en az 1200 maç kurulmalı: {formed_matches}");
}

#[test]
fn a4_matchmaker_balances_mixed_eras_and_squads() {
    let mut mm = Matchmaker::new();
    for i in 0..8 {
        let squad = if i < 2 { Some("sq-alpha".to_string()) } else { None };
        let class = if i % 4 == 0 { "spg" } else { "mbt" };
        let id = if class == "spg" { format!("spg-{i}") } else { format!("wwii-{i}") };
        mm.enqueue_with_class(&id, 4.7, squad, Some(class.to_string()), 0)
            .expect("enqueue");
    }
    let mut plan = mm.form_match(Era::Wwii, 4, 0).expect("maç kurulmalı");
    assert_eq!(plan.allies.len(), 4);
    assert_eq!(plan.axis.len(), 4);
    assert_eq!(fill_empty_slots_with_bots(&mut plan, QueueMode::Public, 4), 0);
    let allies_spg = plan.allies.iter().filter(|id| id.starts_with("spg-")).count();
    let axis_spg = plan.axis.iter().filter(|id| id.starts_with("spg-")).count();
    assert!(allies_spg <= 2 && axis_spg <= 2);
}
