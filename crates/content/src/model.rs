//! Veri modelleri: her alan `data/` JSON sözleşmesiyle birebir eşleşir.
//! `deny_unknown_fields`: yeni alan önce bu dosyada modellenmeden kabul edilmez.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Desteklenen tek veri sürümü.
pub const SCHEMA_VERSION: &str = "2.0";

/// Takım. JSON değerleri: "allies", "axis".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Team {
    Allies,
    Axis,
}

/// Dönem. JSON değerleri: "WWII", "ColdWar", "Modern".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Period {
    #[serde(rename = "WWII")]
    Wwii,
    #[serde(rename = "ColdWar")]
    ColdWar,
    #[serde(rename = "Modern")]
    Modern,
}

/// 3B nokta. `y` isteğe bağlıdır (spawn noktaları için).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point3 {
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Dimensions {
    pub hull_length: f64,
    pub hull_width: f64,
    pub hull_height: f64,
    pub turret_radius: f64,
    pub turret_height: f64,
    pub barrel_length: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Mobility {
    pub max_speed: f64,
    pub reverse_speed: f64,
    pub acceleration: f64,
    pub turn_rate_deg: f64,
    pub turret_traverse_deg: f64,
    pub gun_elevation_min: f64,
    pub gun_elevation_max: f64,
    pub reload_seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AmmoSlot {
    pub ammunition_id: String,
    pub count: u32,
}

/// Araç modülü (zırh plakaları dahil). `type` anahtar sözcüğü olduğu için yeniden adlandırılır.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Module {
    #[serde(rename = "type")]
    pub kind: String,
    pub health: f64,
    pub max_health: f64,
    pub state: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Aps {
    pub charges: u32,
    pub class: String,
    pub cooldown_sec: f64,
    pub max_speed_mps: f64,
    pub min_range_m: f64,
    pub reaction_sec: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Vehicle {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    pub period: Period,
    pub class: String,
    pub team: Team,
    pub position: Point3,
    pub forward: Point3,
    pub dimensions: Dimensions,
    pub mobility: Mobility,
    pub ammo_loadout: Vec<AmmoSlot>,
    pub armor: BTreeMap<String, f64>,
    pub modules: BTreeMap<String, Module>,
    #[serde(default)]
    pub br: Option<f64>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub aps: Option<Aps>,
    #[serde(default)]
    pub era: Option<BTreeMap<String, f64>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Ammunition {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub caliber: f64,
    pub diameter: f64,
    pub muzzle_velocity: f64,
    pub normalized_penetration: f64,
    pub normalization_deg: f64,
    #[serde(rename = "mass_kg")]
    pub mass_kg: f64,
    #[serde(rename = "length_mm", default)]
    pub length_mm: Option<f64>,
    #[serde(rename = "density_kgm3", default)]
    pub density_kgm3: Option<f64>,
    #[serde(rename = "penetrator_type")]
    pub penetrator_type: String,
    pub material: String,
    pub drag_coefficient: f64,
    pub explosive_mass_kg: f64,
    pub splash_radius: f64,
    pub tracer_color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MapSize {
    pub width: f64,
    pub depth: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MatchRules {
    pub max_tickets: f64,
    pub ticket_bleed_per_second: f64,
    pub respawn_seconds: f64,
    pub max_match_seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CapturePoint {
    pub id: String,
    pub label: String,
    pub position: Point3,
    pub radius: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SpawnPoint {
    pub id: String,
    pub team: Team,
    pub position: Point3,
    pub forward: Point3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Obstacle {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub position: Point3,
    pub size: Point3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MapDef {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    pub period: Period,
    pub size: MapSize,
    pub match_rules: MatchRules,
    pub capture_points: Vec<CapturePoint>,
    pub spawn_points: Vec<SpawnPoint>,
    pub obstacles: Vec<Obstacle>,
}
