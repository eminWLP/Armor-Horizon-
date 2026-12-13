//! Zırh deliş modeli: De Marre (Anayasa §3.1), Lanz-Odermatt (APFSDS),
//! aşırı kalibre (overmatch), eğim, sekme (ricochet) ve şarapnel (spall).
//! Rastgele sayı çağıran tarafından verilir; bu modülde varsayılan yoktur (AUDIT K3).
use crate::constants::{
    ARMOR_BREACH_K, DE_MARRE_K, MAX_ARMOR_EFFECTIVE_SCALE, RICOCHET_MAX, RICOCHET_SPAN_DEG,
    RICOCHET_START_DEG, SPALL_GAIN, SPALL_MAX, SPALL_MIN, TARGET_STEEL_DENSITY,
};

/// Penetratör malzemesi. Kod: 0 = tungsten, 1 = seyreltilmiş uranyum, 2 = çelik.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Tungsten,
    DepletedUranium,
    Steel,
}

impl Material {
    pub fn from_code(code: i32) -> Material {
        match code {
            1 => Material::DepletedUranium,
            2 => Material::Steel,
            _ => Material::Tungsten,
        }
    }
}

/// Deliş hesap modu. Kod: 0 = Lanz-Odermatt, 1 = De Marre, 2 = normalize yedek.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PenMode {
    LanzOdermatt,
    DeMarre,
    Normalized,
}

impl PenMode {
    pub fn from_code(code: i32) -> PenMode {
        match code {
            0 => PenMode::LanzOdermatt,
            1 => PenMode::DeMarre,
            _ => PenMode::Normalized,
        }
    }
}

/// Anayasa §3.1 De Marre formülü: dik zırh deliş kalınlığı (mm).
pub fn de_marre_penetration(caliber_mm: f64, mass_kg: f64, impact_speed: f64, k: f64) -> f64 {
    if !(caliber_mm > 0.0 && mass_kg > 0.0 && impact_speed > 0.0 && k > 0.0) {
        return 0.0;
    }
    let term = (impact_speed * mass_kg.sqrt()) / (k * (caliber_mm / 100.0).powf(0.75));
    if !term.is_finite() || term <= 0.0 {
        return 0.0;
    }
    100.0 * term.powf(1.0 / 0.7)
}

/// Anayasa §3.1 Lanz-Odermatt formülü (APFSDS). Girdi geçersizse 0 döner.
pub fn lanz_odermatt_penetration(
    length_mm: f64,
    diameter_mm: f64,
    density_kgm3: f64,
    impact_speed: f64,
    impact_angle_deg: f64,
    material: Material,
) -> f64 {
    if !(length_mm > 0.0 && diameter_mm > 0.0 && density_kgm3 > 0.0 && impact_speed > 0.0) {
        return 0.0;
    }
    let (b0, b1, m) = (0.283_f64, 0.0656_f64, -0.224_f64);
    let (a, b_coef) = match material {
        Material::DepletedUranium => (0.825_f64, -17660.76_f64 / density_kgm3),
        Material::Steel => (1.104_f64, -24965.2_f64 / density_kgm3),
        Material::Tungsten => (0.994_f64, -24965.2_f64 / density_kgm3),
    };
    let phi = impact_angle_deg.clamp(0.0, 89.0).to_radians();
    let cos_phi = phi.cos().max(1e-4);
    let v_km = (impact_speed / 1000.0).max(0.05);
    let aspect = length_mm / diameter_mm;
    let res = a
        * length_mm
        * (1.0 / (b0 + b1 * aspect).tanh())
        * cos_phi.powf(m)
        * (density_kgm3 / TARGET_STEEL_DENSITY).sqrt()
        * (b_coef / (v_km * v_km)).exp();
    if res.is_finite() {
        res
    } else {
        0.0
    }
}

/// Aşırı kalibre: mermi çapı zırhın K katından büyükse eğim direnci atlanır (Anayasa §3.1).
pub fn is_overmatch(armor_mm: f64, diameter_mm: f64) -> bool {
    armor_mm > 0.0 && diameter_mm >= ARMOR_BREACH_K * armor_mm
}

/// Eşdeğer zırh kalınlığı (mm): eğim ölçeği `min(1/cos α, 20)` ile sınırlıdır.
pub fn effective_armor(armor_mm: f64, diameter_mm: f64, angle_deg: f64) -> f64 {
    if !armor_mm.is_finite() || armor_mm <= 0.0 {
        return 0.0;
    }
    if is_overmatch(armor_mm, diameter_mm) {
        return armor_mm;
    }
    let cos_a = angle_deg.clamp(0.0, 89.0).to_radians().cos().max(1e-4);
    armor_mm * (1.0 / cos_a).min(MAX_ARMOR_EFFECTIVE_SCALE)
}

/// Sekme (ricochet) olasılığı. Aşırı kalibrede veya 70° altında 0 döner.
pub fn ricochet_probability(angle_deg: f64, diameter_mm: f64, armor_mm: f64) -> f64 {
    if !angle_deg.is_finite() || !diameter_mm.is_finite() || !armor_mm.is_finite() {
        return 0.0;
    }
    if is_overmatch(armor_mm, diameter_mm) || angle_deg <= RICOCHET_START_DEG {
        return 0.0;
    }
    ((angle_deg - RICOCHET_START_DEG) / RICOCHET_SPAN_DEG).clamp(0.0, RICOCHET_MAX)
}

/// Şarapnel (spall) oranı. Delme yoksa 0 döner.
pub fn spall_fraction(effective_penetration: f64, effective_armor: f64, armor_mm: f64) -> f64 {
    if !effective_penetration.is_finite() || !effective_armor.is_finite() {
        return 0.0;
    }
    if effective_penetration < effective_armor {
        return 0.0;
    }
    let excess = effective_penetration - effective_armor;
    let denom = armor_mm.max(1.0);
    ((excess / denom) * SPALL_GAIN).clamp(SPALL_MIN, SPALL_MAX)
}

/// Deliş tahmini: seçilen modla etkin delme (mm).
#[allow(clippy::too_many_arguments)]
pub fn estimate_effective_penetration(
    mode: PenMode,
    impact_speed: f64,
    diameter_mm: f64,
    normalized_pen: f64,
    effective_angle_deg: f64,
    mass_kg: f64,
    length_mm: f64,
    density_kgm3: f64,
    material: Material,
) -> f64 {
    if !(impact_speed.is_finite() && impact_speed > 0.0 && diameter_mm.is_finite() && diameter_mm > 0.0) {
        return 0.0;
    }
    let angle = effective_angle_deg.clamp(0.0, 89.0);
    let cos_a = angle.to_radians().cos();
    match mode {
        PenMode::LanzOdermatt => {
            lanz_odermatt_penetration(length_mm, diameter_mm, density_kgm3, impact_speed, angle, material)
        }
        PenMode::DeMarre => de_marre_penetration(diameter_mm, mass_kg, impact_speed, DE_MARRE_K) * cos_a,
        PenMode::Normalized => {
            let normal_speed = impact_speed * cos_a;
            let diam_factor = (diameter_mm / 75.0).max(0.1);
            normalized_pen * (normal_speed / 700.0) / diam_factor
        }
    }
}

/// Tek bir isabetin zırh girdileri. `random` ∈ [0,1): sekme kararı için dış RNG.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactInput {
    pub impact_speed: f64,
    pub diameter_mm: f64,
    pub normalized_penetration: f64,
    pub armor_mm: f64,
    pub impact_angle_deg: f64,
    pub normalization_deg: f64,
    pub mass_kg: f64,
    pub length_mm: f64,
    pub density_kgm3: f64,
    pub mode: PenMode,
    pub material: Material,
    pub random: f64,
}

/// Tek bir isabetin sonucu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImpactResult {
    pub ricochet: bool,
    pub penetrated: bool,
    pub effective_penetration: f64,
    pub effective_armor: f64,
    pub effective_angle_deg: f64,
    pub spall_fraction: f64,
}

impl ImpactResult {
    /// Sonlu olmayan girdilerde kapalı sonuç: ne sekme ne delme.
    pub const NONE: ImpactResult = ImpactResult {
        ricochet: false,
        penetrated: false,
        effective_penetration: 0.0,
        effective_armor: 0.0,
        effective_angle_deg: 0.0,
        spall_fraction: 0.0,
    };
}

/// Zırh isabet çözümü: normalizasyon, delme, sekme ve şarapnel.
pub fn resolve_impact(input: &ImpactInput) -> ImpactResult {
    let finite = input.impact_speed.is_finite()
        && input.impact_angle_deg.is_finite()
        && input.random.is_finite()
        && input.diameter_mm.is_finite()
        && input.armor_mm.is_finite();
    if !finite {
        return ImpactResult::NONE;
    }
    let angle = (input.impact_angle_deg.clamp(0.0, 89.0) - input.normalization_deg.max(0.0)).max(0.0);
    let eff_pen = estimate_effective_penetration(
        input.mode,
        input.impact_speed,
        input.diameter_mm,
        input.normalized_penetration,
        angle,
        input.mass_kg,
        input.length_mm,
        input.density_kgm3,
        input.material,
    );
    let eff_armor = effective_armor(input.armor_mm, input.diameter_mm, angle);
    let ricochet = ricochet_probability(angle, input.diameter_mm, input.armor_mm) > input.random;
    let penetrated = !ricochet && eff_pen >= eff_armor;
    let spall = if penetrated {
        spall_fraction(eff_pen, eff_armor, input.armor_mm)
    } else {
        0.0
    };
    ImpactResult {
        ricochet,
        penetrated,
        effective_penetration: eff_pen,
        effective_armor: eff_armor,
        effective_angle_deg: angle,
        spall_fraction: spall,
    }
}

/// Mühimmat türüne göre şarapnel konisi ve fuze gecikme profili (B-112).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpallConeProfile {
    pub half_angle_deg: f64,
    pub fuse_delay_m: f64,
    pub fragment_count: u8,
}

/// Mühimmat türü ve patlayıcı kütlesine göre şarapnel konisi profilini döner.
pub fn spall_cone_for_shell(shell_kind: &str, explosive_mass_kg: f64) -> SpallConeProfile {
    match shell_kind {
        "APFSDS" | "APCR" => SpallConeProfile {
            half_angle_deg: 18.0,
            fuse_delay_m: 0.0,
            fragment_count: 8,
        },
        "APHE" | "APCBC" => SpallConeProfile {
            half_angle_deg: 36.0,
            fuse_delay_m: 0.9,
            fragment_count: 14,
        },
        "AP" if explosive_mass_kg > 0.0 => SpallConeProfile {
            half_angle_deg: 34.0,
            fuse_delay_m: 0.8,
            fragment_count: 12,
        },
        "AP" => SpallConeProfile {
            half_angle_deg: 24.0,
            fuse_delay_m: 0.0,
            fragment_count: 10,
        },
        "HEAT" | "ATGM" => SpallConeProfile {
            half_angle_deg: 14.0,
            fuse_delay_m: 0.1,
            fragment_count: 6,
        },
        "HESH" => SpallConeProfile {
            half_angle_deg: 55.0,
            fuse_delay_m: 0.0,
            fragment_count: 18,
        },
        _ => SpallConeProfile {
            half_angle_deg: 75.0,
            fuse_delay_m: 0.4,
            fragment_count: 16,
        },
    }
}

/// Şarapnel konisi içindeki modülün hasar ağırlığını hesaplar (0.0 = koni dışı).
pub fn spall_cone_module_weight(cone: SpallConeProfile, depth_m: f64, lateral_offset_m: f64) -> f64 {
    if !depth_m.is_finite() || !lateral_offset_m.is_finite() || depth_m < 0.0 {
        return 0.0;
    }
    let min_depth = if cone.fuse_delay_m > 0.0 {
        cone.fuse_delay_m * 0.25
    } else {
        0.0
    };
    if depth_m < min_depth {
        return 0.0;
    }
    let eff_depth = (depth_m - min_depth * 0.5).max(0.15);
    let angle_deg = lateral_offset_m.abs().atan2(eff_depth).to_degrees();
    let half_angle = cone.half_angle_deg.clamp(1.0, 89.0);
    if angle_deg > half_angle {
        return 0.0;
    }
    let angular_falloff = 1.0 - (angle_deg / half_angle) * 0.65;
    let depth_falloff = (1.0 / (1.0 + depth_m * 0.35)).clamp(0.2, 1.0);
    (angular_falloff * depth_falloff).clamp(0.0, 1.0)
}

/// HESH (yüksek patlayıcılı ezme başlığı) iç zırh sıçraması (SEVIYE_HEDEFLERI A2).
/// Eğimden bağımsız olarak plaka kalınlığına göre `[0.0, 0.75]` arası şarapnel oranı döner.
pub fn hesh_spall_over_armor(explosive_mass_kg: f64, plate_armor_mm: f64) -> f64 {
    if !explosive_mass_kg.is_finite()
        || !plate_armor_mm.is_finite()
        || explosive_mass_kg <= 0.0
        || plate_armor_mm <= 0.0
    {
        return 0.0;
    }
    let max_scab_mm = explosive_mass_kg * 38.0;
    if plate_armor_mm > max_scab_mm {
        return 0.0;
    }
    ((1.0 - plate_armor_mm / max_scab_mm) * 0.75).clamp(0.10, 0.75)
}
