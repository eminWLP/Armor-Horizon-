//! Anayasa kapıları ve fiziksel tutarlılık testleri (balistik çekirdeği).
use ballistics::acoustics::solve_tdoa;
use ballistics::constants::{DE_MARRE_K, SPEED_OF_SOUND};
use ballistics::flight::simulate_flight;
use ballistics::geometry::{is_inside_view_cone, line_of_sight_clear, segment_aabb, segment_obb, Aabb, Face, Vec3};
use ballistics::penetration::{
    de_marre_penetration, effective_armor, lanz_odermatt_penetration, resolve_impact, ricochet_probability,
    spall_fraction, ImpactInput, Material, PenMode,
};
use ballistics::rules::{
    era_for_br, era_for_br_tenths, reload_factor, speed_factor, traverse_factor, Era, ModuleLevel,
    DEGRADED_RELOAD_PENALTY, DEGRADED_SPEED_CAP,
};

#[test]
fn de_marre_matches_constitution_targets_within_0_1_mm() {
    let kwk43 = de_marre_penetration(88.0, 10.2, 1000.0, DE_MARRE_K);
    let kwk36 = de_marre_penetration(88.0, 10.2, 773.0, DE_MARRE_K);
    let m61 = de_marre_penetration(75.0, 6.79, 619.0, DE_MARRE_K);
    assert!((kwk43 - 223.8).abs() <= 0.1, "KwK43 = {kwk43}");
    assert!((kwk36 - 154.9).abs() <= 0.1, "KwK36 = {kwk36}");
    assert!((m61 - 100.1).abs() <= 0.1, "M61 = {m61}");
}

#[test]
fn lanz_odermatt_dm53_within_0_1_percent() {
    let dm53 = lanz_odermatt_penetration(685.0, 23.0, 17500.0, 1750.0, 0.0, Material::Tungsten);
    assert!(((dm53 - 652.78) / 652.78).abs() <= 0.001, "DM53 = {dm53}");
}

#[test]
fn ten_thousand_random_shots_have_no_nan_or_infinity() {
    let mut seed: u32 = 2026;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(seed) / 4294967296.0
    };
    for _ in 0..10_000 {
        let speed = 100.0 + next() * 1800.0;
        let diameter = 20.0 + next() * 130.0;
        let mass = 0.2 + next() * 15.0;
        let angle = next() * 89.0;
        let input = ImpactInput {
            impact_speed: speed,
            diameter_mm: diameter,
            normalized_penetration: 100.0,
            armor_mm: 100.0,
            impact_angle_deg: angle,
            normalization_deg: 0.0,
            mass_kg: mass,
            length_mm: 600.0,
            density_kgm3: 17500.0,
            mode: PenMode::LanzOdermatt,
            material: Material::Tungsten,
            random: next(),
        };
        let result = resolve_impact(&input);
        assert!(result.effective_penetration.is_finite());
        assert!(result.effective_armor.is_finite());
        assert!(de_marre_penetration(diameter, mass, speed, DE_MARRE_K).is_finite());
    }
}

#[test]
fn non_finite_impact_fails_closed() {
    let input = ImpactInput {
        impact_speed: f64::NAN,
        diameter_mm: 88.0,
        normalized_penetration: 100.0,
        armor_mm: 50.0,
        impact_angle_deg: 0.0,
        normalization_deg: 0.0,
        mass_kg: 10.0,
        length_mm: 0.0,
        density_kgm3: 0.0,
        mode: PenMode::DeMarre,
        material: Material::Steel,
        random: 0.5,
    };
    let result = resolve_impact(&input);
    assert!(!result.penetrated && !result.ricochet);
}

#[test]
fn overmatch_neutralizes_armor_and_ricochet_needs_steep_angle() {
    assert_eq!(effective_armor(10.0, 80.0, 0.0), 10.0);
    assert_eq!(ricochet_probability(60.0, 88.0, 100.0), 0.0);
    assert!(ricochet_probability(76.0, 88.0, 100.0) > 0.25);
    assert_eq!(ricochet_probability(75.0, 150.0, 10.0), 0.0);
}

#[test]
fn spall_fraction_is_clamped_and_zero_without_penetration() {
    assert!(spall_fraction(250.0, 150.0, 100.0) >= 0.44);
    assert_eq!(spall_fraction(100.0, 150.0, 100.0), 0.0);
    assert!(spall_fraction(1.0e6, 1.0, 1.0) <= 0.9);
}

#[test]
fn flight_loses_energy_with_range_and_headwind_slows_it() {
    let wind_none = Vec3::ZERO;
    let forward = Vec3::new(1.0, 0.0, 0.0);
    let near = simulate_flight(800.0, 100.0, 0.00018, wind_none, forward);
    let far = simulate_flight(800.0, 1200.0, 0.00018, wind_none, forward);
    let headwind = simulate_flight(800.0, 1200.0, 0.00018, Vec3::new(-15.0, 0.0, 0.0), forward);
    assert!(far.impact_speed < near.impact_speed);
    assert!(headwind.impact_speed < far.impact_speed);
    assert!(far.drop_m > 0.0 && far.time_of_flight > 0.0);
}

#[test]
fn aabb_and_obb_hits_report_expected_faces() {
    let boxed = Aabb { min: Vec3::new(-1.0, 0.0, -1.0), max: Vec3::new(1.0, 2.0, 1.0) };
    let hit = segment_aabb(Vec3::new(-5.0, 0.5, 0.0), Vec3::new(5.0, 0.5, 0.0), boxed).expect("AABB isabeti beklenir");
    assert!((hit.t - 0.4).abs() < 1e-9);

    let obb = segment_obb(
        Vec3::new(10.0, 0.5, 0.0),
        Vec3::new(-10.0, 0.5, 0.0),
        Vec3::ZERO,
        0.0,
        Vec3::new(2.0, 1.0, 1.0),
    )
    .expect("OBB isabeti beklenir");
    assert_eq!(obb.face, Face::Front);
    assert!(obb.normal.x > 0.99);
}

#[test]
fn view_cone_fails_closed_on_zero_forward_and_respects_angle() {
    assert!(!is_inside_view_cone(Vec3::ZERO, Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), 500.0));
    assert!(is_inside_view_cone(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), Vec3::new(10.0, 0.0, 0.0), 500.0));
    assert!(!is_inside_view_cone(Vec3::ZERO, Vec3::new(1.0, 0.0, 0.0), Vec3::new(-10.0, 0.0, 0.0), 500.0));
    let wall = Aabb { min: Vec3::new(-1.0, 0.0, -50.0), max: Vec3::new(1.0, 5.0, 50.0) };
    assert!(!line_of_sight_clear(Vec3::new(-10.0, 1.4, 0.0), Vec3::new(10.0, 1.4, 0.0), &[wall]));
}

#[test]
fn tdoa_recovers_firing_position_within_five_meters() {
    let receivers = [(-200.0, -200.0), (200.0, -200.0), (0.0, 220.0)];
    let (sx, sz) = (120.0_f64, -80.0_f64);
    let times: Vec<f64> = receivers
        .iter()
        .map(|(rx, rz)| (sx - rx).hypot(sz - rz) / SPEED_OF_SOUND)
        .collect();
    let solution = solve_tdoa(&receivers, &times, 300.0).expect("TDOA çözümü beklenir");
    assert!((solution.x - sx).hypot(solution.z - sz) <= 5.0, "çözüm = {solution:?}");
}

#[test]
fn era_boundaries_follow_constitution() {
    assert_eq!(era_for_br(4.7), Era::Wwii);
    assert_eq!(era_for_br(5.0), Era::ColdWar);
    assert_eq!(era_for_br(9.0), Era::Modern);
    assert_eq!(era_for_br_tenths(47), Era::Wwii);
    assert_eq!(era_for_br_tenths(50), Era::ColdWar);
}

#[test]
fn a2_hesh_spall_scales_with_explosive_mass_and_ignores_slope() {
    use ballistics::penetration::{hesh_spall_over_armor, spall_cone_for_shell};
    let cone = spall_cone_for_shell("HESH", 4.0);
    assert_eq!(cone.half_angle_deg, 55.0);
    // 4.0 kg HESH ~152 mm RHA plakada iç sıçrama oluşturur, 200 mm'de oluşturmaz.
    let spall_100 = hesh_spall_over_armor(4.0, 100.0);
    let spall_200 = hesh_spall_over_armor(4.0, 200.0);
    assert!(spall_100 > 0.2 && spall_100 <= 0.75);
    assert_eq!(spall_200, 0.0);
}

#[test]
fn degraded_recovery_uses_constitution_values() {
    assert_eq!(DEGRADED_SPEED_CAP, 0.70);
    assert_eq!(DEGRADED_RELOAD_PENALTY, 1.35);
    assert!((speed_factor(ModuleLevel::Ok, ModuleLevel::Ok, false, true) - 0.70).abs() < 1e-12);
    assert!((reload_factor(ModuleLevel::Ok, false, true) - 1.35).abs() < 1e-12);
    assert!((traverse_factor(ModuleLevel::Destroyed, true) - 0.0875).abs() < 1e-12);
}

#[test]
fn a2_spall_cone_and_hesh_10k_nan_scan() {
    use ballistics::penetration::{hesh_spall_over_armor, spall_cone_for_shell, spall_cone_module_weight};
    let kinds = ["APFSDS", "APHE", "AP", "HEAT", "HESH", "HE"];
    let mut state = 0x1234_5678_u64;
    for i in 0..10_000_usize {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = ((state >> 32) as f64) / (u32::MAX as f64);
        let depth = if i % 97 == 0 { f64::NAN } else if i % 89 == 0 { f64::INFINITY } else { a * 4.0 - 0.5 };
        let lat = if i % 83 == 0 { f64::NEG_INFINITY } else { (a - 0.5) * 3.0 };
        let cone = spall_cone_for_shell(kinds[i % kinds.len()], a * 5.0);
        let w = spall_cone_module_weight(cone, depth, lat);
        let h = hesh_spall_over_armor(depth, (lat * 100.0).abs());
        assert!(w.is_finite() && (0.0..=1.0).contains(&w));
        assert!(h.is_finite() && (0.0..=0.75).contains(&h));
    }
}

#[test]
fn a2_spall_cones_and_de_marre_monotonicity_across_calibers() {
    use ballistics::penetration::{de_marre_penetration, spall_cone_for_shell, spall_cone_module_weight};

    let apfsds = spall_cone_for_shell("APFSDS", 0.0);
    let aphe = spall_cone_for_shell("APHE", 0.25);
    let heat = spall_cone_for_shell("HEAT", 1.8);
    let hesh = spall_cone_for_shell("HESH", 4.0);
    assert!(
        heat.half_angle_deg < apfsds.half_angle_deg
            && apfsds.half_angle_deg < aphe.half_angle_deg
            && aphe.half_angle_deg < hesh.half_angle_deg,
        "Şarapnel konisi açısı HEAT < APFSDS < APHE < HESH sırasını izlemeli"
    );
    assert!(
        hesh.fragment_count > aphe.fragment_count
            && aphe.fragment_count > apfsds.fragment_count
            && apfsds.fragment_count > heat.fragment_count,
        "Parçacık sayısı HESH > APHE > APFSDS > HEAT olmalı"
    );
    assert!(spall_cone_module_weight(apfsds, 1.5, 0.0) > spall_cone_module_weight(apfsds, 1.5, 1.0));

    let p75 = de_marre_penetration(75.0, 6.8, 619.0, DE_MARRE_K);
    let p88 = de_marre_penetration(88.0, 10.2, 773.0, DE_MARRE_K);
    assert!(p88 > p75 && p75 > 0.0 && p88.is_finite());
}

#[test]
fn a2_ffi_exports_match_rust_core_and_fail_closed_on_nan() {
    let rust_val = de_marre_penetration(88.0, 10.2, 1000.0, DE_MARRE_K);
    let ffi_val = ballistics::ffi::de_marre_penetration(88.0, 10.2, 1000.0, DE_MARRE_K);
    assert!((rust_val - ffi_val).abs() < 1e-12);
    assert_eq!(ballistics::ffi::de_marre_penetration(f64::NAN, 10.2, 1000.0, DE_MARRE_K), 0.0);
    assert_eq!(ballistics::ffi::resolve_effective_armor(f64::INFINITY, 120.0, 30.0), 0.0);
}
