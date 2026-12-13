//! Veri doğrulayıcı. Her sorun sabit bir `code` taşır. Bilinen açıklar
//! `docs/KNOWN_GAPS.md` ile eşleşirse xtask onları hata saymaz (RFC bağlantılı).
use std::collections::BTreeSet;

use ballistics::geometry::{line_of_sight_clear, Aabb, Vec3};

use crate::load::Catalog;
use crate::model::{Ammunition, MapDef, Point3, Team, Vehicle, SCHEMA_VERSION};

/// Zorunlu zırh plakaları.
pub const REQUIRED_PLATES: [&str; 6] = [
    "hull-front",
    "hull-side",
    "hull-rear",
    "turret-front",
    "turret-side",
    "turret-rear",
];
/// Zorunlu modüller.
pub const REQUIRED_MODULES: [&str; 3] = ["engine", "transmission", "fuel"];
/// Geçerli modül durumları.
pub const MODULE_STATES: [&str; 3] = ["ok", "damaged", "destroyed"];
/// Mürettebat anahtarlarından en az biri zorunludur.
pub const CREW_KEYS: [&str; 2] = ["crew", "crew_driver"];
/// Görüş yüksekliği (m), spawn LoS denetiminde kullanılır.
pub const EYE_HEIGHT_M: f64 = 1.4;

/// Tek bir doğrulama sorunu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Issue {
    pub code: &'static str,
    pub subject: String,
    pub message: String,
}

/// Tüm kataloğu denetler. Boş dönüş = sözleşmeye uygun.
pub fn validate(catalog: &Catalog) -> Vec<Issue> {
    let mut issues = Vec::new();
    for vehicle in catalog.vehicles.values() {
        check_vehicle(vehicle, catalog, &mut issues);
    }
    for ammo in catalog.ammunition.values() {
        check_ammo(ammo, &mut issues);
    }
    for map in catalog.maps.values() {
        check_map(map, &mut issues);
    }
    if !catalog.ammunition.values().any(|a| a.kind == "HEAT") {
        push(&mut issues, "AMMO_HEAT_MISSING", "catalog", "HEAT mühimmatı yok (PE §1, §4; ERA hedefi)");
    }
    issues
}

fn push(issues: &mut Vec<Issue>, code: &'static str, subject: &str, message: impl Into<String>) {
    issues.push(Issue {
        code,
        subject: subject.to_string(),
        message: message.into(),
    });
}

fn valid_id(id: &str, prefix: &str) -> bool {
    id.starts_with(prefix)
        && id.len() > prefix.len()
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn check_vehicle(v: &Vehicle, catalog: &Catalog, issues: &mut Vec<Issue>) {
    let s = v.id.as_str();
    if v.schema_version != SCHEMA_VERSION {
        push(issues, "SCHEMA_VERSION", s, format!("schemaVersion {} (beklenen {})", v.schema_version, SCHEMA_VERSION));
    }
    if !valid_id(&v.id, "vehicle-") {
        push(issues, "ID_FORMAT", s, "kimlik 'vehicle-' ile başlamalı");
    }
    for plate in REQUIRED_PLATES {
        match v.armor.get(plate) {
            None => push(issues, "ARMOR_PLATE_MISSING", s, format!("zırh plakası yok: {plate}")),
            Some(value) if !value.is_finite() || *value < 0.0 => {
                push(issues, "ARMOR_VALUE_INVALID", s, format!("{plate} değeri geçersiz"))
            }
            Some(_) => {}
        }
    }
    for module in REQUIRED_MODULES {
        if !v.modules.contains_key(module) {
            push(issues, "MODULE_REQUIRED_MISSING", s, format!("zorunlu modül yok: {module}"));
        }
    }
    if !CREW_KEYS.iter().any(|key| v.modules.contains_key(*key)) {
        push(issues, "CREW_MISSING", s, "mürettebat modülü yok");
    }
    for (name, module) in &v.modules {
        if !MODULE_STATES.contains(&module.state.as_str()) {
            push(issues, "MODULE_STATE_INVALID", s, format!("{name}: geçersiz durum '{}'", module.state));
        }
        if !(module.max_health > 0.0 && module.health >= 0.0 && module.health <= module.max_health) {
            push(issues, "MODULE_HEALTH_INVALID", s, format!("{name}: sağlık aralığı geçersiz"));
        }
    }
    for slot in &v.ammo_loadout {
        if !catalog.ammunition.contains_key(&slot.ammunition_id) {
            push(issues, "AMMO_REF_MISSING", s, format!("bilinmeyen mühimmat: {}", slot.ammunition_id));
        }
    }
    match v.br {
        None => push(issues, "VEH_BR_MISSING", s, "BR değeri yok (RFC-2026-003)"),
        Some(br) if !(1.0..=12.0).contains(&br) => push(issues, "BR_OUT_OF_RANGE", s, format!("BR {br} aralık dışı")),
        Some(_) => {}
    }
        if let Some(era) = &v.era {
            for (plate, val) in era {
                if !val.is_finite() || *val < 0.0 {
                    push(issues, "ERA_VALUE_INVALID", s, format!("{plate}: ERA değeri geçersiz"));
                }
                if !v.armor.contains_key(plate) {
                    push(issues, "ERA_PLATE_UNKNOWN", s, format!("{plate}: ERA plakası zırh haritasında yok"));
                }
            }
        }
    if !(v.mobility.reload_seconds > 0.0 && v.dimensions.hull_length > 0.0 && v.dimensions.hull_width > 0.0) {
        push(issues, "DIMENSION_INVALID", s, "boyut veya yeniden yükleme değeri geçersiz");
    }
}

fn check_ammo(a: &Ammunition, issues: &mut Vec<Issue>) {
    let s = a.id.as_str();
    if (a.kind == "HEAT" || a.kind == "ATGM") && a.explosive_mass_kg <= 0.0 {
        push(issues, "HEAT_EXPLOSIVE_MISSING", s, "HEAT/ATGM mühimmatı pozitif patlayıcı kütlesi gerektirir");
    }
    if a.schema_version != SCHEMA_VERSION {
        push(issues, "SCHEMA_VERSION", s, "schemaVersion uyuşmuyor");
    }
    if !valid_id(&a.id, "ammo-") {
        push(issues, "ID_FORMAT", s, "kimlik 'ammo-' ile başlamalı");
    }
    let positive = [a.caliber, a.diameter, a.muzzle_velocity, a.mass_kg];
    let non_negative = [a.normalized_penetration, a.normalization_deg, a.drag_coefficient, a.explosive_mass_kg, a.splash_radius];
    if positive.iter().any(|v| !v.is_finite() || *v <= 0.0) || non_negative.iter().any(|v| !v.is_finite() || *v < 0.0) {
        push(issues, "AMMO_NUMERIC_INVALID", s, "sayısal değer geçersiz");
    }
    if !["tungsten", "du", "steel"].contains(&a.material.as_str()) {
        push(issues, "AMMO_MATERIAL_INVALID", s, format!("bilinmeyen malzeme: {}", a.material));
    }
    if a.penetrator_type == "APFSDS" && !(a.length_mm.unwrap_or(0.0) > 0.0 && a.density_kgm3.unwrap_or(0.0) > 0.0) {
        push(issues, "AMMO_APFSDS_GEOMETRY", s, "APFSDS için length_mm ve density_kgm3 zorunlu");
    }
}

fn to_vec(p: Point3) -> Vec3 {
    Vec3::new(p.x, p.y, p.z)
}

fn check_map(m: &MapDef, issues: &mut Vec<Issue>) {
    let s = m.id.as_str();
    if m.schema_version != SCHEMA_VERSION {
        push(issues, "SCHEMA_VERSION", s, "schemaVersion uyuşmuyor");
    }
    if !valid_id(&m.id, "map-") {
        push(issues, "ID_FORMAT", s, "kimlik 'map-' ile başlamalı");
    }
    let rules = &m.match_rules;
    if !(rules.max_tickets > 0.0 && rules.respawn_seconds >= 0.0 && rules.max_match_seconds > 0.0 && rules.ticket_bleed_per_second >= 0.0) {
        push(issues, "MAP_RULES_INVALID", s, "maç kuralları geçersiz");
    }
    for cp in &m.capture_points {
        if !cp.radius.is_finite() || cp.radius <= 0.0 {
            push(issues, "MAP_CAPTURE_INVALID", s, format!("{}: yarıçap geçersiz", cp.id));
        }
    }
    for o in &m.obstacles {
        if !(o.size.x > 0.0 && o.size.y > 0.0 && o.size.z > 0.0) {
            push(issues, "MAP_OBSTACLE_INVALID", s, format!("{}: boyut geçersiz", o.id));
        }
    }
    let teams: BTreeSet<Team> = m.spawn_points.iter().map(|sp| sp.team).collect();
    if !(teams.contains(&Team::Allies) && teams.contains(&Team::Axis)) {
        push(issues, "MAP_SPAWN_TEAM_MISSING", s, "her iki takım için spawn noktası gerekli");
    }
    let boxes: Vec<Aabb> = m
        .obstacles
        .iter()
        .map(|o| Aabb::from_base_center(to_vec(o.position), to_vec(o.size)))
        .collect();
    for a in m.spawn_points.iter().filter(|p| p.team == Team::Allies) {
        for x in m.spawn_points.iter().filter(|p| p.team == Team::Axis) {
            let from = Vec3::new(a.position.x, a.position.y + EYE_HEIGHT_M, a.position.z);
            let to = Vec3::new(x.position.x, x.position.y + EYE_HEIGHT_M, x.position.z);
            // Legacy kuralla birebir (tools/validate_assets.mjs): zıt takım doğma noktaları
            // arasında AÇIK görüş hattı varsa ihlal. Engelli çiftler beklenen durumdur.
            if line_of_sight_clear(from, to, &boxes) {
                push(issues, "MAP_SPAWN_LOS", s, format!("{} ↔ {} doğrudan görüş hattında", a.id, x.id));
            }
        }
    }
}
