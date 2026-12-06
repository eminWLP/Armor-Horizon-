//! Takım bazlı görünüm (PVS, Anayasa §5.2). Viewer'a görünmeyen veri istemciye gitmez.
use std::collections::BTreeMap;

use content::Team;
use serde::Serialize;

use crate::event::{DamageState, Event, Pos};
use crate::world::Recovery;

/// Görüntüleyen taraf. `Spectator` yalnızca kamuya açık olayları ve hiçbir araç verisini görür.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Viewer {
    Spectator,
    Team(Team),
}

/// Görünür aracın modül durumu.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ModuleStatus {
    pub health: f64,
    pub max_health: f64,
    pub state: DamageState,
}

/// Görünür araç.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleView {
    pub id: String,
    pub name: String,
    pub team: Team,
    pub class: String,
    pub squad_id: Option<String>,
    pub camo_hex: Option<String>,
    pub is_bot: bool,
    pub alive: bool,
    pub recovery: Recovery,
    pub position: Pos,
    pub yaw: f64,
    pub turret_yaw: f64,
    pub gun_pitch: f64,
    pub speed: f64,
    pub reload_timer: f64,
    pub fire_ticks: u32,
    pub extinguisher_charges: u32,
    pub smoke_charges: u32,
    pub aps_ready_charges: u32,
    pub cook_off_timer: f64,
    pub lwr_warning: bool,
    pub capabilities: Vec<String>,
    pub br_tenths: Option<i32>,
    pub modules: BTreeMap<String, ModuleStatus>,
    /// Yalnızca kendi takımında dolu; düşman mühimmat sayısı gizlidir.
    pub ammo_counts: Option<BTreeMap<String, u32>>,
    pub kills: u32,
    pub deaths: u32,
    pub score: i64,
}

/// Görünür mermi.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectileView {
    pub id: u64,
    pub shooter_id: String,
    pub team: Team,
    pub position: Pos,
    pub velocity: Pos,
}

/// Bölge görünümü.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapturePointView {
    pub id: String,
    pub label: String,
    pub position: Pos,
    pub radius: f64,
    pub progress: f64,
    pub owner: Option<Team>,
}

/// Duman perdesi görünümü.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SmokeCloudView {
    pub id: String,
    pub position: Pos,
    pub radius: f64,
    pub ttl: f64,
}

/// Hava durumu görünümü.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherView {
    pub preset: String,
    pub wind_speed_mps: f64,
    pub wind_bearing_deg: f64,
    pub visibility_m: f64,
    pub fog_density: f64,
}

/// Karşı-batarya radar/akustik işaretleme görünümü.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CounterBatteryView {
    pub team: Team,
    pub position: Pos,
    pub radius: f64,
    pub ttl: f64,
}

/// Bilet durumu.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TicketsView {
    pub allies: f64,
    pub axis: f64,
}

/// Keşif İHA görünümü.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DroneView {
    pub id: String,
    pub owner_id: String,
    pub team: Team,
    pub position: Pos,
    pub ttl: f64,
    pub jammed: bool,
}

/// Bir takımın gördüğü anlık durum.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub tick: u64,
    pub tick_rate: u32,
    pub match_time: f64,
    pub finished: bool,
    pub winner: Option<Team>,
    pub tickets: TicketsView,
    pub weather: WeatherView,
    pub smoke_clouds: Vec<SmokeCloudView>,
    pub counter_battery: Vec<CounterBatteryView>,
    pub drones: Vec<DroneView>,
    pub capture_points: Vec<CapturePointView>,
    pub vehicles: Vec<VehicleView>,
    pub projectiles: Vec<ProjectileView>,
    pub events: Vec<Event>,
    pub replay_head: String,
}
