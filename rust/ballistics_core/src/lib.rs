//! Armor Horizon — Deterministik Rust / WebAssembly Balistik Çekirdeği (Anayasa §3.1)

pub const GRAVITY: f64 = 9.80665;
pub const ARMOR_BREACH_K: f64 = 7.0;
pub const MAX_ARMOR_EFFECTIVE_SCALE: f64 = 20.0;
pub const DE_MARRE_K: f64 = 2000.0;
pub const TARGET_STEEL_DENSITY: f64 = 7850.0;
pub const SPEED_OF_SOUND: f64 = 343.0;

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

/// Anayasa §3.1: Aşırı kalibre (overmatch) dikkate alınarak sekme (ricochet) olasılığı.
#[no_mangle]
pub extern "C" fn compute_ricochet_probability(
    effective_angle_deg: f64,
    projectile_diameter: f64,
    armor_thickness: f64,
) -> f64 {
    if !effective_angle_deg.is_finite() || !projectile_diameter.is_finite() || !armor_thickness.is_finite() {
        return 0.0;
    }
    let overmatch = armor_thickness > 0.0 && projectile_diameter >= ARMOR_BREACH_K * armor_thickness;
    if overmatch || effective_angle_deg <= 70.0 {
        return 0.0;
    }
    ((effective_angle_deg - 70.0) / 19.0).min(0.95).max(0.0)
}

/// Deliş sonrası şarapnel (spall) hasar oranını hesaplar.
#[no_mangle]
pub extern "C" fn compute_spall_fraction(
    effective_penetration: f64,
    effective_armor: f64,
    armor_thickness: f64,
) -> f64 {
    if !effective_penetration.is_finite() || !effective_armor.is_finite() || effective_penetration < effective_armor {
        return 0.0;
    }
    let excess = effective_penetration - effective_armor;
    let denom = armor_thickness.max(1.0);
    ((excess / denom) * 0.45).clamp(0.08, 0.9)
}

/// 3B doğru parçası - AABB (eksen hizalı kutu) kesişim testi (LoS ve engel kontrolü).
#[no_mangle]
pub extern "C" fn intersect_segment_aabb_hit(
    p0x: f64, p0y: f64, p0z: f64,
    p1x: f64, p1y: f64, p1z: f64,
    min_x: f64, min_y: f64, min_z: f64,
    max_x: f64, max_y: f64, max_z: f64,
) -> i32 {
    let mut tmin = 0.0_f64;
    let mut tmax = 1.0_f64;

    let axes = [
        (p0x, p1x - p0x, min_x, max_x),
        (p0y, p1y - p0y, min_y, max_y),
        (p0z, p1z - p0z, min_z, max_z),
    ];

    for (p0, d, bmin, bmax) in axes {
        if d.abs() < 1e-8 {
            if p0 < bmin || p0 > bmax {
                return 0;
            }
        } else {
            let inv = 1.0 / d;
            let mut t1 = (bmin - p0) * inv;
            let mut t2 = (bmax - p0) * inv;
            if t1 > t2 {
                core::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return 0;
            }
        }
    }
    1
}

/// XZ düzleminde doğru parçası - duman bulutu (daire) kesişim testi.
#[no_mangle]
pub extern "C" fn segment_intersects_sphere_xz(
    p0x: f64, p0z: f64,
    p1x: f64, p1z: f64,
    cx: f64, cz: f64,
    radius: f64,
) -> i32 {
    let dx = p1x - p0x;
    let dz = p1z - p0z;
    let len_sq = dx * dx + dz * dz;
    if len_sq < 1e-6 {
        return if (p0x - cx).hypot(p0z - cz) <= radius { 1 } else { 0 };
    }
    let t = (((cx - p0x) * dx + (cz - p0z) * dz) / len_sq).clamp(0.0, 1.0);
    let closest_x = p0x + t * dx;
    let closest_z = p0z + t * dz;
    if (closest_x - cx).hypot(closest_z - cz) <= radius { 1 } else { 0 }
}

/// PVS görüş konisi kontrolü (AUDIT Y5: sıfır ileri vektörü fail-closed).
#[no_mangle]
pub extern "C" fn is_inside_view_cone(
    ox: f64, oy: f64, oz: f64,
    fx: f64, fy: f64, fz: f64,
    tx: f64, ty: f64, tz: f64,
    max_distance: f64,
) -> i32 {
    let dx = tx - ox;
    let dy = ty - oy;
    let dz = tz - oz;
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    if !dist.is_finite() || dist > max_distance {
        return 0;
    }
    if dist < 1e-6 {
        return 1;
    }
    let f_len = (fx * fx + fy * fy + fz * fz).sqrt();
    if !f_len.is_finite() || f_len < 1e-6 {
        return 0;
    }
    let dot = (dx * fx + dy * fy + dz * fz) / (dist * f_len);
    if dot >= 0.35 { 1 } else { 0 }
}

/// Birleşik deliş çözücüsü (APFSDS Lanz-Odermatt, tam kalibre De Marre, normalleştirilmiş yedek).
/// `pen_mode`: 0 = APFSDS, 1 = De Marre, 2 = Normalized fallback.
#[no_mangle]
pub extern "C" fn estimate_effective_penetration(
    pen_mode: i32,
    impact_speed: f64,
    diameter: f64,
    normalized_pen: f64,
    effective_angle_deg: f64,
    mass_kg: f64,
    length_mm: f64,
    density_kgm3: f64,
    material_code: i32,
) -> f64 {
    if !impact_speed.is_finite() || impact_speed <= 0.0 || !diameter.is_finite() || diameter <= 0.0 {
        return 0.0;
    }
    let angle = effective_angle_deg.clamp(0.0, 89.0);
    let cos_a = angle.to_radians().cos();
    match pen_mode {
        0 => lanz_odermatt_penetration(length_mm, diameter, density_kgm3, impact_speed, angle, material_code),
        1 => de_marre_penetration(diameter, mass_kg, impact_speed, DE_MARRE_K) * cos_a,
        _ => {
            let normal_speed = impact_speed * cos_a;
            let diam_factor = (diameter / 75.0).max(0.1);
            normalized_pen * (normal_speed / 700.0) / diam_factor
        }
    }
}

/// Tek adımlı 3B mermi uçuş entegrasyonu (hız bileşenleri için sürükleme ve rüzgâr).
#[no_mangle]
pub extern "C" fn compute_drag_factor(
    vx: f64, vy: f64, vz: f64,
    wx: f64, wy: f64, wz: f64,
    drag_coef: f64,
    dt: f64,
) -> f64 {
    let rvx = vx - wx;
    let rvy = vy - wy;
    let rvz = vz - wz;
    let rel_speed = (rvx * rvx + rvy * rvy + rvz * rvz).sqrt();
    (-drag_coef.max(0.0) * rel_speed * dt.max(0.0)).exp()
}

/// Anayasa §4.2: 3 akustik dinleme istasyonu için TDOA hiperbol kesişim çözücüsü.
/// `axis_out`: 0 = X, 1 = Z, 2 = residual.
#[no_mangle]
pub extern "C" fn solve_tdoa_3(
    r0x: f64, r0z: f64, t0: f64,
    r1x: f64, r1z: f64, t1: f64,
    r2x: f64, r2z: f64, t2: f64,
    half_extent: f64,
    axis_out: i32,
) -> f64 {
    let loss_at = |x: f64, z: f64| -> f64 {
        let d0 = (x - r0x).hypot(z - r0z);
        let d1 = (x - r1x).hypot(z - r1z);
        let d2 = (x - r2x).hypot(z - r2z);
        let e1 = (d1 - d0) - SPEED_OF_SOUND * (t1 - t0);
        let e2 = (d2 - d0) - SPEED_OF_SOUND * (t2 - t0);
        e1 * e1 + e2 * e2
    };

    let mut best_x = 0.0_f64;
    let mut best_z = 0.0_f64;
    let mut best_err = f64::INFINITY;

    let mut x = -half_extent;
    while x <= half_extent {
        let mut z = -half_extent;
        while z <= half_extent {
            let e = loss_at(x, z);
            if e < best_err {
                best_err = e;
                best_x = x;
                best_z = z;
            }
            z += 20.0;
        }
        x += 20.0;
    }

    let mut stride = 8.0_f64;
    while stride >= 0.5 {
        let mut improved = true;
        while improved {
            improved = false;
            let dirs = [(stride, 0.0), (-stride, 0.0), (0.0, stride), (0.0, -stride)];
            for (dx, dz) in dirs {
                let nx = best_x + dx;
                let nz = best_z + dz;
                let e = loss_at(nx, nz);
                if e < best_err {
                    best_err = e;
                    best_x = nx;
                    best_z = nz;
                    improved = true;
                }
            }
        }
        stride *= 0.5;
    }

    match axis_out {
        0 => best_x,
        1 => best_z,
        _ => best_err.sqrt(),
    }
}

/// Anayasa §2.4: BR değerine göre çağ kodu (0 = WWII, 1 = ColdWar, 2 = Modern).
#[no_mangle]
pub extern "C" fn get_era_code_for_br(br: f64) -> i32 {
    if br <= 4.7 { 0 } else if br <= 8.7 { 1 } else { 2 }
}

/// Anayasa §2.4: Bekleme süresine göre dinamik BR yayılımı (±0.7 / ±1.0).
#[no_mangle]
pub extern "C" fn get_br_spread(wait_seconds: f64) -> f64 {
    if wait_seconds > 20.0 { 1.0 } else { 0.7 }
}

/// Modül & mürettebat hasarına göre hız çarpanı (0=ok, 1=damaged, 2=destroyed).
#[no_mangle]
pub extern "C" fn compute_speed_factor(
    engine_state: i32,
    trans_state: i32,
    driver_destroyed: i32,
    degraded: i32,
) -> f64 {
    let mut f = 1.0_f64;
    if engine_state == 2 { f *= 0.15; } else if engine_state == 1 { f *= 0.68; }
    if trans_state == 2 { f *= 0.4; } else if trans_state == 1 { f *= 0.78; }
    if driver_destroyed != 0 { f *= 0.45; }
    if degraded != 0 { f = f.min(0.6); }
    f
}

/// Modül & nişancı hasarına göre kule dönüş hızı çarpanı.
#[no_mangle]
pub extern "C" fn compute_traverse_factor(turret_side_state: i32, gunner_destroyed: i32) -> f64 {
    let mut f = 1.0_f64;
    if turret_side_state == 2 { f *= 0.25; } else if turret_side_state == 1 { f *= 0.65; }
    if gunner_destroyed != 0 { f *= 0.35; }
    f
}

/// Modül & doldurucu hasarına göre yükleme süresi çarpanı.
#[no_mangle]
pub extern "C" fn compute_reload_factor(
    breech_or_front_state: i32,
    loader_or_crew_pen: i32,
    degraded: i32,
) -> f64 {
    let mut f = 1.0_f64;
    if breech_or_front_state == 2 { f *= 2.2; } else if breech_or_front_state == 1 { f *= 1.35; }
    if loader_or_crew_pen != 0 { f *= 1.65; }
    if degraded != 0 { f = f.max(1.5); }
    f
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

    #[test]
    fn test_ricochet_spall_and_los_geometry() {
        assert!(compute_ricochet_probability(75.0, 88.0, 100.0) > 0.2);
        assert_eq!(compute_ricochet_probability(75.0, 150.0, 10.0), 0.0);
        assert!(compute_spall_fraction(250.0, 150.0, 100.0) >= 0.44);
        assert_eq!(intersect_segment_aabb_hit(0.0, 1.0, 0.0, 20.0, 1.0, 0.0, 8.0, 0.0, -2.0, 12.0, 4.0, 2.0), 1);
        assert_eq!(segment_intersects_sphere_xz(0.0, 0.0, 20.0, 0.0, 10.0, 0.0, 3.0), 1);
        assert_eq!(is_inside_view_cone(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 10.0, 0.0, 0.0, 500.0), 0);
        assert_eq!(is_inside_view_cone(0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 10.0, 0.0, 0.0, 500.0), 1);
    }

    #[test]
    fn test_unified_penetration_and_drag_factor() {
        let dm53 = estimate_effective_penetration(0, 1750.0, 23.0, 0.0, 0.0, 0.0, 685.0, 17500.0, 0);
        assert!((dm53 - 652.78).abs() / 652.78 <= 0.001);
        let kwk43 = estimate_effective_penetration(1, 1000.0, 88.0, 0.0, 0.0, 10.2, 0.0, 0.0, 0);
        assert!((kwk43 - 223.8).abs() <= 0.15);
        let df = compute_drag_factor(800.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.00018, 0.033);
        assert!(df > 0.99 && df < 1.0);
    }

    #[test]
    fn test_tdoa_matchmaker_and_damage_modifiers() {
        let sx = 120.0_f64;
        let sz = -80.0_f64;
        let t0 = (sx - -200.0).hypot(sz - -200.0) / SPEED_OF_SOUND;
        let t1 = (sx - 200.0).hypot(sz - -200.0) / SPEED_OF_SOUND;
        let t2 = (sx - 0.0).hypot(sz - 220.0) / SPEED_OF_SOUND;
        let est_x = solve_tdoa_3(-200.0, -200.0, t0, 200.0, -200.0, t1, 0.0, 220.0, t2, 300.0, 0);
        let est_z = solve_tdoa_3(-200.0, -200.0, t0, 200.0, -200.0, t1, 0.0, 220.0, t2, 300.0, 1);
        assert!((est_x - sx).hypot(est_z - sz) <= 5.0);

        assert_eq!(get_era_code_for_br(3.7), 0);
        assert_eq!(get_era_code_for_br(6.7), 1);
        assert_eq!(get_era_code_for_br(11.3), 2);
        assert_eq!(get_br_spread(5.0), 0.7);
        assert_eq!(get_br_spread(25.0), 1.0);

        assert!((compute_speed_factor(0, 0, 1, 0) - 0.45).abs() < 1e-6);
        assert!((compute_traverse_factor(0, 1) - 0.35).abs() < 1e-6);
        assert!((compute_reload_factor(0, 1, 0) - 1.65).abs() < 1e-6);
    }
}
