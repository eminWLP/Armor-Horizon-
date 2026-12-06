//! Armor Horizon — Deterministik Rust / WebAssembly Balistik Çekirdeği (Anayasa §3.1)

pub const GRAVITY: f64 = 9.80665;
pub const ARMOR_BREACH_K: f64 = 7.0;
pub const MAX_ARMOR_EFFECTIVE_SCALE: f64 = 20.0;
pub const DE_MARRE_K: f64 = 2000.0;
pub const TARGET_STEEL_DENSITY: f64 = 7850.0;

/// İkinci Dünya Savaşı tam kalibre ve APCR mühimmatlar için Jacob De Marre formülü.
#[no_mangle]
pub extern "C" fn de_marre_penetration(caliber: f64, mass_kg: f64, impact_speed: f64, k: f64) -> f64 {
    if caliber <= 0.0 || mass_kg <= 0.0 || impact_speed <= 0.0 || k <= 0.0 {
        return 0.0;
    }
    let term = (impact_speed * mass_kg.sqrt()) / (k * (caliber / 100.0).powf(0.75));
    if !term.is_finite() || term <= 0.0 {
        return 0.0;
    }
    100.0 * term.powf(1.0 / 0.7)
}

/// Modern uzun çubuklu kinetik sabot (APFSDS) mühimmatlar için Lanz-Odermatt denklemi.
/// `material_code`: 0 = tungsten, 1 = du (seyreltilmiş uranyum), 2 = steel.
#[no_mangle]
pub extern "C" fn lanz_odermatt_penetration(
    length_mm: f64,
    diameter: f64,
    density_kgm3: f64,
    impact_speed: f64,
    impact_angle_deg: f64,
    material_code: i32,
) -> f64 {
    if length_mm <= 0.0 || diameter <= 0.0 || density_kgm3 <= 0.0 || impact_speed <= 0.0 {
        return 0.0;
    }
    let b0 = 0.283_f64;
    let b1 = 0.0656_f64;
    let m = -0.224_f64;

    let (a, b_coef) = match material_code {
        1 => (0.825_f64, -17660.76_f64 / density_kgm3),
        2 => (1.104_f64, -24965.2_f64 / density_kgm3),
        _ => (0.994_f64, -24965.2_f64 / density_kgm3),
    };

    let phi = impact_angle_deg.clamp(0.0, 89.0).to_radians();
    let cos_phi = phi.cos().max(1e-4);
    let v_km = (impact_speed / 1000.0).max(0.05);
    let aspect = length_mm / diameter;

    let res = a
        * length_mm
        * (1.0 / (b0 + b1 * aspect).tanh())
        * cos_phi.powf(m)
        * (density_kgm3 / TARGET_STEEL_DENSITY).sqrt()
        * (b_coef / (v_km * v_km)).exp();

    if res.is_finite() { res } else { 0.0 }
}

/// Anayasa §3.1 aşırı kalibre (overmatch) ve maksimum eşdeğer zırh tavanı.
#[no_mangle]
pub extern "C" fn resolve_effective_armor(
    armor_thickness: f64,
    projectile_diameter: f64,
    effective_angle_deg: f64,
) -> f64 {
    if armor_thickness <= 0.0 {
        return 0.0;
    }
    let overmatch = projectile_diameter >= ARMOR_BREACH_K * armor_thickness;
    if overmatch {
        return armor_thickness;
    }
    let cos_a = effective_angle_deg.clamp(0.0, 89.0).to_radians().cos().max(1e-4);
    let scale = (1.0 / cos_a).min(MAX_ARMOR_EFFECTIVE_SCALE);
    armor_thickness * scale
}

/// Sürükleme ve yönlü bağıl rüzgâr hızıyla uçuş sonu çarpma hızını hesaplar.
#[no_mangle]
pub extern "C" fn simulate_flight_impact_speed(
    speed: f64,
    range: f64,
    drag_coef: f64,
    wind_x: f64,
    wind_z: f64,
) -> f64 {
    if speed <= 0.0 || range <= 0.0 {
        return speed.max(0.0);
    }
    let eff_drag = drag_coef.max(0.0);
    let mut vx = speed;
    let mut vy = 0.0_f64;
    let mut vz = 0.0_f64;
    let mut x = 0.0_f64;
    let mut z = 0.0_f64;
    let dt = 0.01_f64;

    for _ in 0..2000 {
        if x.hypot(z) >= range {
            break;
        }
        let rvx = vx - wind_x;
        let rvz = vz - wind_z;
        let rel_speed = (rvx * rvx + vy * vy + rvz * rvz).sqrt();
        let drag = (-eff_drag * rel_speed * dt).exp();
        vx = wind_x + rvx * drag;
        vy = vy * drag - GRAVITY * dt;
        vz = wind_z + rvz * drag;
        x += vx * dt;
        z += vz * dt;
    }
    (vx * vx + vy * vy + vz * vz).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_de_marre_anayasa_targets() {
        let kwk43 = de_marre_penetration(88.0, 10.2, 1000.0, DE_MARRE_K);
        let kwk36 = de_marre_penetration(88.0, 10.2, 773.0, DE_MARRE_K);
        let m61 = de_marre_penetration(75.0, 6.79, 619.0, DE_MARRE_K);

        assert!((kwk43 - 223.8).abs() <= 0.15, "KwK43={kwk43}");
        assert!((kwk36 - 154.9).abs() <= 0.15, "KwK36={kwk36}");
        assert!((m61 - 100.1).abs() <= 0.15, "M61={m61}");
    }

    #[test]
    fn test_lanz_odermatt_dm53_target() {
        let dm53 = lanz_odermatt_penetration(685.0, 23.0, 17500.0, 1750.0, 0.0, 0);
        let rel_err = (dm53 - 652.78).abs() / 652.78;
        assert!(rel_err <= 0.001, "DM53={dm53}");
    }

    #[test]
    fn test_100k_random_shots_zero_nan() {
        let mut seed: u32 = 2026;
        let mut next_f64 = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as f64) / 4294967296.0
        };
        for _ in 0..100_000 {
            let v = 100.0 + next_f64() * 1800.0;
            let d = 20.0 + next_f64() * 130.0;
            let m = 0.2 + next_f64() * 15.0;
            let ang = next_f64() * 89.0;
            let p1 = de_marre_penetration(d, m, v, DE_MARRE_K);
            let p2 = lanz_odermatt_penetration(600.0, 22.0, 17500.0, v, ang, 0);
            let eff = resolve_effective_armor(100.0, d, ang);
            assert!(p1.is_finite() && p2.is_finite() && eff.is_finite());
        }
    }

    #[test]
    fn test_flight_drag_and_wind() {
        let near = simulate_flight_impact_speed(800.0, 100.0, 0.00018, 0.0, 0.0);
        let far = simulate_flight_impact_speed(800.0, 1200.0, 0.00018, 0.0, 0.0);
        let headwind = simulate_flight_impact_speed(800.0, 1200.0, 0.00018, -15.0, 0.0);
        assert!(far < near && headwind < far);
    }
}
