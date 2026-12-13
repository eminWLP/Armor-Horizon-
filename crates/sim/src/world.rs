//! Maç simülasyonu (Faz 1 çekirdeği): hareket, ateşleme, isabet ve hasar, Recovery FSM,
//! bölge ele geçirme ve bilet. Kapsam dışı öğeler (drone, duman, APS, karşı-batarya,
//! bot yapay zekâsı, hava durumu, mühimmat pişmesi) docs/MIGRATION.md'de listelenmiştir.
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};
use std::fmt;

use ballistics::flight::integrate_step;
use ballistics::geometry::{self, Aabb, Face, Vec3};
use ballistics::penetration::{self, ImpactInput, Material, PenMode};
use ballistics::rules::{self, ModuleLevel};
use content::{AmmoSlot, Ammunition, Catalog, Dimensions, MapDef, Mobility, Point3, Team, Vehicle};
use serde::Serialize;

use crate::event::{DamageState, Event, ModuleDelta};
use crate::matchmaker::br_to_tenths;
use crate::replay::{self, Hash, ReplayLog};
use crate::snapshot::{
    CapturePointView, CounterBatteryView, DroneView, HitMarkerView, ModuleStatus, ProjectileView, SmokeCloudView,
    Snapshot, TicketsView, VehicleView, Viewer, WeatherView,
};
use crate::Lcg;

/// Harita sınırından içeride tutulan hull payı (m).
pub const HULL_BOUNDS_MARGIN_M: f64 = 8.0;
/// Doğuş koruması süresi (s).
pub const SPAWN_PROTECTION_S: f64 = 5.0;
/// Koruma, araç bu mesafeden uzaklaşınca biter (m).
pub const SPAWN_PROTECTION_LEAVE_M: f64 = 18.0;
/// AFK işaretleme süresi (s).
pub const AFK_FLAG_SECONDS: f64 = 90.0;
/// AFK sayımı için hareket eşiği (m).
pub const AFK_MOVE_EPSILON_M: f64 = 2.0;
/// Dost destekli kurtarma yakınlığı (m).
pub const ALLY_ASSIST_RADIUS_M: f64 = 18.0;
/// Manga koordinasyon yakınlığı (m).
pub const SQUAD_ASSIST_RADIUS_M: f64 = 80.0;
/// Mermi ömrü üst sınırı (s).
pub const PROJECTILE_MAX_AGE_S: f64 = 6.0;
/// Siper (hull-down) zırh çarpanı.
pub const HULL_DOWN_ARMOR_MULTIPLIER: f64 = 1.2;
/// Siper durumunun tik ömrü.
pub const HULL_DOWN_TICKS: u32 = 30;
/// Onarım aralığı (s). Tüketim (tamir kiti) ve isabet sonrası bekleme uygulanır (RFC-2026-005).
pub const REPAIR_INTERVAL_S: f64 = 4.0;
/// İsabet aldıktan sonra onarımın kilitlenme süresi (s).
pub const REPAIR_COOLDOWN_AFTER_HIT_S: f64 = 5.0;
/// Araç doğuşu başına azami tamir kiti sayısı.
pub const MAX_REPAIR_KITS: u32 = 3;
/// B-108: Mürettebat otomatik iyileşme bekleme süresi (s).
pub const CREW_HEAL_DELAY_S: f64 = 45.0;
/// B-136: Yedek mürettebat değişim süresi (s).
pub const CREW_REPLACEMENT_DELAY_S: f64 = 20.0;
/// B-109: Takım isabet işaretleyici görünürlük süresi (s).
pub const HIT_MARKER_TTL_S: f64 = 8.0;
/// Her onarım aralığında modül başına onarılan oran.
pub const REPAIR_FRACTION: f64 = 0.35;
/// Kurtarma tamamlanınca modüllere uygulanan onarım oranı.
pub const RECOVERY_REPAIR_FRACTION: f64 = 0.45;
/// Bölge ele geçirme hızı.
pub const CAPTURE_RATE: f64 = 0.12;
/// Her ölüm için takım biletinden düşülen miktar.
pub const TICKETS_PER_DEATH: f64 = 50.0;
/// Açık havada görüş mesafesi (m). Hava durumu bu sürümde yoktur.
pub const DEFAULT_VISIBILITY_M: f64 = 2500.0;
/// Göz yüksekliği (m).
pub const EYE_HEIGHT_M: f64 = 1.4;
/// Öldürme puanı.
pub const KILL_SCORE: i64 = 150;
/// Delme puanı.
pub const PENETRATION_SCORE: i64 = 25;
/// Zırh engelleme puanı (savunan).
pub const ARMOR_BLOCK_SCORE: i64 = 15;
/// Görev öldürme puanı.
pub const MISSION_KILL_SCORE: i64 = 35;
/// Manga asist puanı.
pub const SQUAD_ASSIST_SCORE: i64 = 25;
/// Geçmiş kayıt kapasitesi (araç başına).
pub const HISTORY_CAPACITY: usize = 6;

/// Kurtarma durum makinesi (Anayasa §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Recovery {
    Operational,
    CriticalDisabled,
    RecoveryInProgress,
    RecoveredDegraded,
    Destroyed,
}

/// B-110: Oyun modu ön ayarları.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GameModePreset {
    Arcade,
    Realistic,
    Simulator,
}

impl GameModePreset {
    pub fn speed_multiplier(self) -> f64 {
        match self {
            GameModePreset::Arcade => 1.25,
            GameModePreset::Realistic | GameModePreset::Simulator => 1.0,
        }
    }

    pub fn reload_multiplier(self) -> f64 {
        match self {
            GameModePreset::Arcade => 0.85,
            GameModePreset::Realistic | GameModePreset::Simulator => 1.0,
        }
    }

    pub fn hud_assists(self) -> bool {
        !matches!(self, GameModePreset::Simulator)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            GameModePreset::Arcade => "arcade",
            GameModePreset::Realistic => "realistic",
            GameModePreset::Simulator => "simulator",
        }
    }
}

/// Maç kurucu ayarları.
#[derive(Clone, Debug, PartialEq)]
pub struct SimConfig {
    pub seed: u32,
    pub tick_rate: u32,
    pub replay_capacity: usize,
    pub wind: Vec3,
    pub lag_comp_enabled: bool,
    pub lag_comp_max_ms: f64,
    pub crew_heal_enabled: bool,
    pub hit_markers_enabled: bool,
    pub mode_preset: GameModePreset,
    pub spall_cone_enabled: bool,
    pub fuse_delay_m_override: Option<f64>,
    pub blowout_panels_enabled: bool,
    pub camo_detection_enabled: bool,
    pub camo_visibility_multiplier: f64,
    pub rangefinder_enabled: bool,
    pub crew_replacement_enabled: bool,
    pub capture_resupply_enabled: bool,
}

impl Default for SimConfig {
    fn default() -> Self {
        SimConfig {
            seed: 1,
            tick_rate: 30,
            replay_capacity: 3600,
            wind: Vec3::new(1.5, 0.0, 0.4),
            lag_comp_enabled: true,
            lag_comp_max_ms: 200.0,
            crew_heal_enabled: true,
            hit_markers_enabled: true,
            mode_preset: GameModePreset::Realistic,
            spall_cone_enabled: true,
            fuse_delay_m_override: None,
            blowout_panels_enabled: true,
            camo_detection_enabled: true,
            camo_visibility_multiplier: 0.80,
            rangefinder_enabled: true,
            crew_replacement_enabled: true,
            capture_resupply_enabled: true,
        }
    }
}

impl SimConfig {
    /// B-138: Poligon ve 5 dakikalık kısa öğretici ön ayarı.
    pub fn training_range_preset() -> Self {
        SimConfig {
            mode_preset: GameModePreset::Arcade,
            hit_markers_enabled: true,
            spall_cone_enabled: true,
            ..SimConfig::default()
        }
    }
}

/// Sim hataları.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimError {
    UnknownMap(String),
    UnknownTemplate(String),
    UnknownVehicle(String),
    DuplicateVehicle(String),
    NoSpawnPoint(Team),
    InvalidConfig(&'static str),
}

impl fmt::Display for SimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SimError {}

/// Araç oluşturma seçenekleri.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpawnOptions {
    pub squad_id: Option<String>,
    pub camo_hex: Option<String>,
    pub player_name: Option<String>,
    pub is_bot: bool,
}

/// İstemciden gelen kontrol girdisi. Sonlu olmayan değerler `set_control` içinde temizlenir.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Control {
    pub throttle: f64,
    pub steer: f64,
    pub aim_yaw: Option<f64>,
    pub aim_pitch: Option<f64>,
    pub fire: bool,
    pub ammo_index: Option<usize>,
    pub repair: bool,
    pub recover: bool,
    pub smoke: bool,
    pub extinguish: bool,
    pub coax_fire: bool,
    pub launch_drone: bool,
    pub input_seq: Option<u64>,
}

impl Control {
    fn sanitized(&self) -> Control {
        Control {
            throttle: finite_or_zero(self.throttle).clamp(-1.0, 1.0),
            steer: finite_or_zero(self.steer).clamp(-1.0, 1.0),
            aim_yaw: self.aim_yaw.filter(|v| v.is_finite()),
            aim_pitch: self.aim_pitch.filter(|v| v.is_finite()),
            fire: self.fire,
            ammo_index: self.ammo_index,
            repair: self.repair,
            recover: self.recover,
            smoke: self.smoke,
            extinguish: self.extinguish,
            coax_fire: self.coax_fire,
            launch_drone: self.launch_drone,
            input_seq: self.input_seq,
        }
    }
}

fn finite_or_zero(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

/// Çalışma zamanı modülü.
#[derive(Clone, Debug, PartialEq)]
pub struct Module {
    pub max_health: f64,
    pub health: f64,
    pub state: DamageState,
}

impl Module {
    fn refresh(&mut self) {
        self.state = if self.health <= 0.0 {
            DamageState::Destroyed
        } else if self.health < self.max_health {
            DamageState::Damaged
        } else {
            DamageState::Ok
        };
    }

    fn damage(&mut self, name: &str, amount: f64) -> ModuleDelta {
        let damage = if amount.is_finite() { amount.max(0.0) } else { 0.0 };
        self.health = (self.health - damage).max(0.0);
        self.refresh();
        ModuleDelta {
            module: name.to_string(),
            damage,
            health: self.health,
            state: self.state,
        }
    }

    fn repair(&mut self, fraction: f64) {
        self.health = (self.health + self.max_health * fraction).min(self.max_health);
        self.refresh();
    }
}

/// Atış istatistikleri.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub shots_fired: u32,
    pub hits: u32,
    pub penetrations: u32,
    pub ricochets: u32,
    pub armor_blocked: u32,
}

/// Geçmiş isabet kaydı (kısa).
#[derive(Clone, Debug, PartialEq)]
pub struct HitRecord {
    pub tick: u64,
    pub shooter_id: String,
    pub hit_location: String,
    pub penetrated: bool,
    pub ricochet: bool,
}

/// Liderlik tablosu satırı (sunucu `/api/leaderboard` için).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeaderboardEntry {
    pub id: String,
    pub name: String,
    pub team: Team,
    pub is_bot: bool,
    pub score: i64,
    pub kills: u32,
    pub deaths: u32,
    pub armor_blocked: u32,
    pub shots_fired: u32,
    pub hits: u32,
    pub penetrations: u32,
    pub flagged_for_audit: bool,
}

/// Çalışma zamanı araç durumu.
#[derive(Clone, Debug)]
pub struct VehicleState {
    pub id: String,
    pub template_id: String,
    pub display_name: String,
    pub class: String,
    pub team: Team,
    pub squad_id: Option<String>,
    pub camo_hex: Option<String>,
    pub is_bot: bool,
    /// Veride BR yoksa `None`. Sessiz varsayılan yoktur (AUDIT R6).
    pub br_tenths: Option<i32>,
    pub dimensions: Dimensions,
    pub mobility: Mobility,
    pub armor: BTreeMap<String, f64>,
    pub era: BTreeMap<String, f64>,
    pub modules: BTreeMap<String, Module>,
    pub ammo_loadout: Vec<AmmoSlot>,
    pub ammo_counts: BTreeMap<String, u32>,
    pub selected_ammo: usize,
    pub position: Vec3,
    pub yaw: f64,
    pub turret_yaw: f64,
    pub gun_pitch: f64,
    pub speed: f64,
    pub reload_timer: f64,
    pub alive: bool,
    pub respawn_timer: f64,
    pub recovery: Recovery,
    pub recovery_used: bool,
    pub critical_timer: f64,
    pub recovery_duration: f64,
    pub recovery_elapsed: f64,
    pub spawn_protection: f64,
    pub spawn_origin: Vec3,
    pub afk_timer: f64,
    pub afk_flagged: bool,
    pub afk_anchor: Vec3,
    pub hull_down_ticks: u32,
    pub repair_progress: f64,
    pub repair_kits: u32,
    pub repair_cooldown_timer: f64,
    pub smoke_charges: u32,
    pub smoke_cooldown: f64,
    pub fire_ticks: u32,
    pub extinguisher_charges: u32,
    pub capabilities: Vec<String>,
    pub aps_charges: u32,
    pub aps_cooldown: f64,
    pub aps_cooldown_sec: f64,
    pub aps_max_speed_mps: f64,
    pub aps_min_range_m: f64,
    pub coax_cooldown: f64,
    pub cook_off_timer: f64,
    pub drone_charges: u32,
    pub drone_cooldown: f64,
    pub lwr_warning: bool,
    pub crew_replacement_charges: u32,
    pub crew_replacement_timer: f64,
    pub last_aim_yaw: Option<f64>,
    pub aim_snap_count: u32,
    pub flagged_for_audit: bool,
    pub kills: u32,
    pub deaths: u32,
    pub score: i64,
    pub stats: Stats,
    pub hit_history: Vec<HitRecord>,
    pub pending_respawn_template: Option<String>,
    pub last_input_seq: u64,
    pub pose_history: Vec<(u64, Vec3, f64)>,
    pub no_damage_elapsed: f64,
}

impl VehicleState {
    fn from_template(id: &str, template: &Vehicle, team: Team, options: &SpawnOptions, position: Vec3, yaw: f64) -> VehicleState {
        let modules: BTreeMap<String, Module> = template
            .modules
            .iter()
            .map(|(name, m)| {
                let mut module = Module {
                    max_health: m.max_health,
                    health: m.health,
                    state: DamageState::Ok,
                };
                module.refresh();
                (name.clone(), module)
            })
            .collect();
        let ammo_counts: BTreeMap<String, u32> = template
            .ammo_loadout
            .iter()
            .map(|slot| (slot.ammunition_id.clone(), slot.count))
            .collect();
        VehicleState {
            id: id.to_string(),
            template_id: template.id.clone(),
            display_name: options.player_name.clone().unwrap_or_else(|| template.name.clone()),
            class: template.class.clone(),
            team,
            squad_id: options.squad_id.clone(),
            camo_hex: options.camo_hex.clone(),
            is_bot: options.is_bot,
            br_tenths: template.br.and_then(br_to_tenths),
            dimensions: template.dimensions.clone(),
            mobility: template.mobility.clone(),
            armor: template.armor.clone(),
            era: template.era.clone().unwrap_or_default(),
            modules,
            ammo_loadout: template.ammo_loadout.clone(),
            ammo_counts,
            selected_ammo: 0,
            position,
            yaw,
            turret_yaw: yaw,
            gun_pitch: 0.0,
            speed: 0.0,
            reload_timer: 0.0,
            alive: true,
            respawn_timer: 0.0,
            recovery: Recovery::Operational,
            recovery_used: false,
            critical_timer: 0.0,
            recovery_duration: 0.0,
            recovery_elapsed: 0.0,
            spawn_protection: SPAWN_PROTECTION_S,
            spawn_origin: position,
            afk_timer: 0.0,
            afk_flagged: false,
            afk_anchor: position,
            hull_down_ticks: 0,
            repair_progress: 0.0,
            repair_kits: MAX_REPAIR_KITS,
            repair_cooldown_timer: 0.0,
            smoke_charges: 2,
            smoke_cooldown: 0.0,
            fire_ticks: 0,
            extinguisher_charges: 2,
            capabilities: template.capabilities.clone(),
            aps_charges: template.aps.as_ref().map_or(0, |a| a.charges),
            aps_cooldown: 0.0,
            aps_cooldown_sec: template.aps.as_ref().map_or(4.0, |a| a.cooldown_sec),
            aps_max_speed_mps: template.aps.as_ref().map_or(0.0, |a| a.max_speed_mps),
            aps_min_range_m: template.aps.as_ref().map_or(0.0, |a| a.min_range_m),
            coax_cooldown: 0.0,
            cook_off_timer: 0.0,
            drone_charges: if template.capabilities.iter().any(|c| c == "RECON_DRONE" || c == "OPTICS_THERMAL")
                || template.class == "light"
            {
                2
            } else {
                1
            },
            drone_cooldown: 0.0,
            lwr_warning: false,
            crew_replacement_charges: 1,
            crew_replacement_timer: 0.0,
            last_aim_yaw: None,
            aim_snap_count: 0,
            flagged_for_audit: false,
            kills: 0,
            deaths: 0,
            score: 0,
            stats: Stats::default(),
            hit_history: Vec::new(),
            pending_respawn_template: None,
            last_input_seq: 0,
            pose_history: Vec::new(),
            no_damage_elapsed: 0.0,
        }
    }
}

/// Uçan mermi.
#[derive(Clone, Debug)]
pub struct Projectile {
    pub id: u64,
    pub shooter_id: String,
    pub team: Team,
    pub ammo_id: String,
    pub coax: bool,
    pub origin: Vec3,
    pub position: Vec3,
    pub velocity: Vec3,
    pub drag: f64,
    pub age: f64,
}

/// Bölge çalışma zamanı durumu.
#[derive(Clone, Debug)]
pub struct CaptureState {
    pub id: String,
    pub label: String,
    pub position: Vec3,
    pub radius: f64,
    pub progress: f64,
    pub owner: Option<Team>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Active,
    Finished { winner: Option<Team> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Hull,
    Turret,
}

#[derive(Clone, Debug)]
struct VehicleHit {
    target_id: String,
    part: Part,
    face: Face,
    point: Vec3,
    normal: Vec3,
    t: f64,
}

#[derive(Clone, Copy, Debug)]
struct Modifiers {
    speed_factor: f64,
    traverse_factor: f64,
    reload_factor: f64,
    weapons_locked: bool,
    drive_locked: bool,
}

/// Karşı-batarya üçgenleme kaydı (Anayasa §4.2).
#[derive(Clone, Debug)]
pub struct CounterBatteryEntry {
    pub shooter_id: String,
    pub team: Team,
    pub origin: Vec3,
    pub position: Vec3,
    pub radius: f64,
    pub shot_count: u32,
    pub ttl: f64,
}

/// İleri gözetleyici (FO) ping noktası (SPG dolaylı ateş desteği için).
#[derive(Clone, Debug)]
struct FoPing {
    team: Team,
    position: Vec3,
    ttl: f64,
}

/// Duman perdesi çalışma zamanı durumu.
#[derive(Clone, Debug)]
pub struct SmokeCloud {
    pub id: String,
    pub position: Vec3,
    pub radius: f64,
    pub ttl: f64,
}

/// Keşif İHA çalışma zamanı durumu (120 m PVS görüş ve LWR uyarısı).
#[derive(Clone, Debug)]
pub struct DroneState {
    pub id: String,
    pub owner_id: String,
    pub team: Team,
    pub position: Vec3,
    pub velocity: Vec3,
    pub ttl: f64,
    pub jammed: bool,
}

/// Dinamik hava durumu ön ayarları.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeatherPreset {
    Clear,
    WindyGusts,
    HeavyFog,
    Sandstorm,
    NightCombat,
}

#[derive(Clone, Debug)]
struct WeatherState {
    preset: &'static str,
    wind_speed_mps: f64,
    wind_bearing_deg: f64,
    visibility_m: f64,
    fog_density: f64,
}

impl WeatherState {
    fn from_preset(p: WeatherPreset) -> Self {
        match p {
            WeatherPreset::Clear => WeatherState {
                preset: "clear",
                wind_speed_mps: 2.0,
                wind_bearing_deg: 45.0,
                visibility_m: DEFAULT_VISIBILITY_M,
                fog_density: 0.0022,
            },
            WeatherPreset::WindyGusts => WeatherState {
                preset: "windy_gusts",
                wind_speed_mps: 14.0,
                wind_bearing_deg: 115.0,
                visibility_m: 1200.0,
                fog_density: 0.0032,
            },
            WeatherPreset::HeavyFog => WeatherState {
                preset: "heavy_fog",
                wind_speed_mps: 4.5,
                wind_bearing_deg: 210.0,
                visibility_m: 260.0,
                fog_density: 0.0085,
            },
            WeatherPreset::Sandstorm => WeatherState {
                preset: "sandstorm",
                wind_speed_mps: 18.0,
                wind_bearing_deg: 95.0,
                visibility_m: 340.0,
                fog_density: 0.0072,
            },
            WeatherPreset::NightCombat => WeatherState {
                preset: "night_combat",
                wind_speed_mps: 3.0,
                wind_bearing_deg: 180.0,
                visibility_m: 310.0,
                fog_density: 0.0065,
            },
        }
    }

    fn wind_vec(&self) -> Vec3 {
        let rad = self.wind_bearing_deg.to_radians();
        Vec3::new(rad.cos() * self.wind_speed_mps, 0.0, rad.sin() * self.wind_speed_mps)
    }
}

#[derive(Clone, Debug)]
struct HitMarker {
    id: u64,
    team: Team,
    position: Vec3,
    ttl: f64,
}

/// Yetkili maç durumu.
#[derive(Debug)]
pub struct MatchSim {
    tick_rate: u32,
    seed: u32,
    replay_capacity: usize,
    lag_comp_enabled: bool,
    lag_comp_max_ms: f64,
    crew_heal_enabled: bool,
    hit_markers_enabled: bool,
    mode_preset: GameModePreset,
    spall_cone_enabled: bool,
    fuse_delay_m_override: Option<f64>,
    blowout_panels_enabled: bool,
    camo_detection_enabled: bool,
    camo_visibility_multiplier: f64,
    rangefinder_enabled: bool,
    crew_replacement_enabled: bool,
    capture_resupply_enabled: bool,
    tick: u64,
    match_time: f64,
    rng: Lcg,
    wind: Vec3,
    weather: WeatherState,
    smoke_clouds: Vec<SmokeCloud>,
    next_smoke_id: u64,
    drones: Vec<DroneState>,
    next_drone_id: u64,
    hit_markers: Vec<HitMarker>,
    next_hit_marker_id: u64,
    counter_battery: Vec<CounterBatteryEntry>,
    fo_pings: Vec<FoPing>,
    map: MapDef,
    templates: BTreeMap<String, Vehicle>,
    ammo: BTreeMap<String, Ammunition>,
    vehicles: BTreeMap<String, VehicleState>,
    controls: BTreeMap<String, Control>,
    projectiles: Vec<Projectile>,
    next_projectile_id: u64,
    captures: Vec<CaptureState>,
    tickets: BTreeMap<Team, f64>,
    outcome: Outcome,
    recent_events: Vec<Event>,
    replay: ReplayLog,
}

impl MatchSim {
    /// Haritayı ve veri kataloğunu bağlar; araç yoktur.
    pub fn new(catalog: &Catalog, map_id: &str, config: SimConfig) -> Result<MatchSim, SimError> {
        if config.tick_rate == 0 {
            return Err(SimError::InvalidConfig("tick_rate sıfır olamaz"));
        }
        if config.replay_capacity == 0 {
            return Err(SimError::InvalidConfig("replay_capacity sıfır olamaz"));
        }
        let map = catalog
            .maps
            .get(map_id)
            .cloned()
            .ok_or_else(|| SimError::UnknownMap(map_id.to_string()))?;
        let captures = map
            .capture_points
            .iter()
            .map(|cp| CaptureState {
                id: cp.id.clone(),
                label: cp.label.clone(),
                position: to_vec(cp.position),
                radius: cp.radius,
                progress: 0.0,
                owner: None,
            })
            .collect();
        let max_tickets = map.match_rules.max_tickets;
        let mut tickets = BTreeMap::new();
        tickets.insert(Team::Allies, max_tickets);
        tickets.insert(Team::Axis, max_tickets);
        let anchor = replay::anchor_for(config.seed, &map.id);
        Ok(MatchSim {
            tick_rate: config.tick_rate,
            seed: config.seed,
            replay_capacity: config.replay_capacity,
            lag_comp_enabled: config.lag_comp_enabled,
            lag_comp_max_ms: config.lag_comp_max_ms,
            crew_heal_enabled: config.crew_heal_enabled,
            hit_markers_enabled: config.hit_markers_enabled,
            mode_preset: config.mode_preset,
            spall_cone_enabled: config.spall_cone_enabled,
            fuse_delay_m_override: config.fuse_delay_m_override,
            blowout_panels_enabled: config.blowout_panels_enabled,
            camo_detection_enabled: config.camo_detection_enabled,
            camo_visibility_multiplier: config.camo_visibility_multiplier.clamp(0.2, 1.0),
            rangefinder_enabled: config.rangefinder_enabled,
            crew_replacement_enabled: config.crew_replacement_enabled,
            capture_resupply_enabled: config.capture_resupply_enabled,
            tick: 0,
            match_time: 0.0,
            rng: Lcg::new(config.seed),
            wind: config.wind,
            weather: WeatherState::from_preset(WeatherPreset::Clear),
            smoke_clouds: Vec::new(),
            next_smoke_id: 1,
            drones: Vec::new(),
            next_drone_id: 1,
            hit_markers: Vec::new(),
            next_hit_marker_id: 1,
            counter_battery: Vec::new(),
            fo_pings: Vec::new(),
            map,
            templates: catalog.vehicles.clone(),
            ammo: catalog.ammunition.clone(),
            vehicles: BTreeMap::new(),
            controls: BTreeMap::new(),
            projectiles: Vec::new(),
            next_projectile_id: 1,
            captures,
            tickets,
            outcome: Outcome::Active,
            recent_events: Vec::new(),
            replay: ReplayLog::new(anchor, config.replay_capacity),
        })
    }

    /// Şablondan araç oluşturur ve doğuş noktası seçer.
    pub fn spawn_vehicle(&mut self, vehicle_id: &str, template_id: &str, team: Team, options: SpawnOptions) -> Result<(), SimError> {
        if self.vehicles.contains_key(vehicle_id) {
            return Err(SimError::DuplicateVehicle(vehicle_id.to_string()));
        }
        let template = self
            .templates
            .get(template_id)
            .cloned()
            .ok_or_else(|| SimError::UnknownTemplate(template_id.to_string()))?;
        let (position, yaw) = self.pick_spawn(team).ok_or(SimError::NoSpawnPoint(team))?;
        let state = VehicleState::from_template(vehicle_id, &template, team, &options, position, yaw);
        self.vehicles.insert(vehicle_id.to_string(), state);
        Ok(())
    }

    /// Kontrol girdisini kaydeder. Sonlu olmayan değerler temizlenir.
    pub fn set_control(&mut self, vehicle_id: &str, control: Control) -> Result<(), SimError> {
        let vehicle = self
            .vehicles
            .get_mut(vehicle_id)
            .ok_or_else(|| SimError::UnknownVehicle(vehicle_id.to_string()))?;
        if let Some(seq) = control.input_seq {
            if seq > vehicle.last_input_seq {
                vehicle.last_input_seq = seq;
            }
        }
        self.controls.insert(vehicle_id.to_string(), control.sanitized());
        Ok(())
    }

    /// Bir sonraki yeniden doğma için araç şablonunu ayarlar.
    pub fn set_respawn_template(&mut self, vehicle_id: &str, template_id: &str) -> Result<(), SimError> {
        if !self.templates.contains_key(template_id) {
            return Err(SimError::UnknownTemplate(template_id.to_string()));
        }
        let vehicle = self
            .vehicles
            .get_mut(vehicle_id)
            .ok_or_else(|| SimError::UnknownVehicle(vehicle_id.to_string()))?;
        vehicle.pending_respawn_template = Some(template_id.to_string());
        Ok(())
    }

    /// Bir tik ilerler; olayları döndürür ve tekrar zincirine kaydeder.
    pub fn step(&mut self) -> Vec<Event> {
        let dt = 1.0 / f64::from(self.tick_rate);
        self.tick += 1;
        self.match_time += dt;
        let mut events = Vec::new();
        if !self.is_finished() {
            self.advance_world(dt, &mut events);
        }
        self.record_replay();
        self.recent_events = events.clone();
        events
    }

    /// Takım bazlı, sızıntısız anlık görünüm.
    pub fn snapshot(&self, viewer: Viewer) -> Snapshot {
        let visible = match viewer {
            Viewer::Spectator => BTreeSet::new(),
            Viewer::Team(team) => self.visible_set(team),
        };
        let vehicles: Vec<VehicleView> = self
            .vehicles
            .values()
            .filter(|v| visible.contains(&v.id))
            .map(|v| self.vehicle_view(v, viewer))
            .collect();
        let projectiles: Vec<ProjectileView> = self
            .projectiles
            .iter()
            .filter(|p| match viewer {
                Viewer::Spectator => false,
                Viewer::Team(team) => p.team == team || visible.contains(&p.shooter_id),
            })
            .map(|p| ProjectileView {
                id: p.id,
                shooter_id: p.shooter_id.clone(),
                team: p.team,
                position: p.position.into(),
                velocity: p.velocity.into(),
            })
            .collect();
        let events: Vec<Event> = self
            .recent_events
            .iter()
            .filter(|e| event_visible(e, viewer, &visible))
            .cloned()
            .collect();
        let capture_points = self
            .captures
            .iter()
            .map(|c| CapturePointView {
                id: c.id.clone(),
                label: c.label.clone(),
                position: c.position.into(),
                radius: c.radius,
                progress: c.progress,
                owner: c.owner,
            })
            .collect();
        let winner = match self.outcome {
            Outcome::Finished { winner } => winner,
            Outcome::Active => None,
        };
        Snapshot {
            tick: self.tick,
            tick_rate: self.tick_rate,
            match_time: self.match_time,
            mode_preset: self.mode_preset.as_str().to_string(),
            hud_assists: self.mode_preset.hud_assists(),
            finished: self.is_finished(),
            winner,
            tickets: TicketsView {
                allies: self.tickets_of(Team::Allies),
                axis: self.tickets_of(Team::Axis),
            },
            weather: WeatherView {
                preset: self.weather.preset.to_string(),
                wind_speed_mps: self.weather.wind_speed_mps,
                wind_bearing_deg: self.weather.wind_bearing_deg,
                visibility_m: self.weather.visibility_m,
                fog_density: self.weather.fog_density,
            },
            smoke_clouds: self
                .smoke_clouds
                .iter()
                .map(|s| SmokeCloudView {
                    id: s.id.clone(),
                    position: s.position.into(),
                    radius: s.radius,
                    ttl: s.ttl,
                })
                .collect(),
            counter_battery: self
                .counter_battery
                .iter()
                .filter(|cb| matches!(viewer, Viewer::Team(t) if t == cb.team))
                .map(|cb| CounterBatteryView {
                    team: cb.team,
                    position: cb.position.into(),
                    radius: cb.radius,
                    ttl: cb.ttl,
                })
                .collect(),
            drones: self
                .drones
                .iter()
                .filter(|d| matches!(viewer, Viewer::Team(t) if t == d.team))
                .map(|d| DroneView {
                    id: d.id.clone(),
                    owner_id: d.owner_id.clone(),
                    team: d.team,
                    position: d.position.into(),
                    ttl: d.ttl,
                    jammed: d.jammed,
                })
                .collect(),
            hit_markers: self
                .hit_markers
                .iter()
                .filter(|hm| matches!(viewer, Viewer::Team(t) if t == hm.team))
                .map(|hm| HitMarkerView {
                    id: hm.id,
                    position: hm.position.into(),
                    ttl: hm.ttl,
                })
                .collect(),
            capture_points,
            vehicles,
            projectiles,
            events,
            replay_head: replay::hex(&self.replay.head()),
        }
    }

    /// Maçı başa sarar: araç kimliği, takım, manga ve kamuflaj korunur (AUDIT R9).
    pub fn reset_match(&mut self) {
        self.tick = 0;
        self.match_time = 0.0;
        self.rng = Lcg::new(self.seed);
        self.projectiles.clear();
        self.smoke_clouds.clear();
        self.drones.clear();
        self.counter_battery.clear();
        self.fo_pings.clear();
        self.controls.clear();
        self.recent_events.clear();
        self.outcome = Outcome::Active;
        for capture in &mut self.captures {
            capture.progress = 0.0;
            capture.owner = None;
        }
        let max_tickets = self.map.match_rules.max_tickets;
        self.tickets.insert(Team::Allies, max_tickets);
        self.tickets.insert(Team::Axis, max_tickets);
        let ids: Vec<String> = self.vehicles.keys().cloned().collect();
        for id in ids {
            let Some(old) = self.vehicles.get(&id).cloned() else { continue };
            let Some(template) = self.templates.get(&old.template_id).cloned() else { continue };
            let Some((position, yaw)) = self.pick_spawn(old.team) else { continue };
            let options = SpawnOptions {
                squad_id: old.squad_id.clone(),
                camo_hex: old.camo_hex.clone(),
                player_name: Some(old.display_name.clone()),
                is_bot: old.is_bot,
            };
            let fresh = VehicleState::from_template(&id, &template, old.team, &options, position, yaw);
            self.vehicles.insert(id, fresh);
        }
        self.replay = ReplayLog::new(replay::anchor_for(self.seed, &self.map.id), self.replay_capacity);
    }

    /// Durum parmak izi: tüm simülasyon durumunun SHA-256 özeti.
    pub fn state_digest(&self) -> Hash {
        let mut b: Vec<u8> = Vec::with_capacity(4096);
        push_u64(&mut b, self.tick);
        push_f64(&mut b, self.match_time);
        for (team, value) in &self.tickets {
            b.push(team_code(*team));
            push_f64(&mut b, *value);
        }
        for capture in &self.captures {
            push_str(&mut b, &capture.id);
            push_f64(&mut b, capture.progress);
            b.push(owner_code(capture.owner));
        }
        for (id, v) in &self.vehicles {
            push_str(&mut b, id);
            for value in [
                v.position.x,
                v.position.y,
                v.position.z,
                v.yaw,
                v.turret_yaw,
                v.gun_pitch,
                v.speed,
                v.reload_timer,
                v.spawn_protection,
            ] {
                push_f64(&mut b, value);
            }
            b.push(u8::from(v.alive));
            b.push(recovery_code(v.recovery));
            for (name, module) in &v.modules {
                push_str(&mut b, name);
                push_f64(&mut b, module.health);
            }
            for (ammo, count) in &v.ammo_counts {
                push_str(&mut b, ammo);
                push_u32(&mut b, *count);
            }
            for (plate, era) in &v.era {
                push_str(&mut b, plate);
                push_f64(&mut b, *era);
            }
            push_u32(&mut b, v.kills);
            push_u32(&mut b, v.deaths);
            push_i64(&mut b, v.score);
        }
        for p in &self.projectiles {
            push_u64(&mut b, p.id);
            for value in [p.position.x, p.position.y, p.position.z, p.velocity.x, p.velocity.y, p.velocity.z] {
                push_f64(&mut b, value);
            }
        }
        replay::sha256(&b)
    }

    /// Zincir başı (son kaydın hash'i).
    pub fn replay_head(&self) -> Hash {
        self.replay.head()
    }

    /// Tutulan tekrar kayıtlarını çıpadan doğrular.
    pub fn verify_replay(&self) -> Result<usize, u64> {
        self.replay.verify()
    }

    /// Tekrar günlüğünü sürümlü arşiv olarak dışa aktarır (B-116).
    pub fn export_replay_archive(&self) -> crate::replay::ReplayArchive {
        self.replay.export_archive(self.seed, &self.map.id, self.state_digest())
    }

    /// Menzil bulucu modülü ile hedef mesafesini ölçer (B-135).
    pub fn measure_range_m(&self, shooter_id: &str, target_pos: Vec3) -> Option<f64> {
        let shooter = self.vehicles.get(shooter_id)?;
        let dist = shooter.position.horizontal_distance(target_pos);
        if !dist.is_finite() {
            return None;
        }
        let has_lrf = self.rangefinder_enabled
            && shooter
                .capabilities
                .iter()
                .any(|c| c == "LRF" || c == "RANGEFINDER");
        let max_range = if has_lrf { 3000.0 } else { 800.0 };
        if dist <= max_range {
            Some(dist)
        } else {
            None
        }
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.outcome, Outcome::Finished { .. })
    }

    pub fn tickets_of(&self, team: Team) -> f64 {
        self.tickets.get(&team).copied().unwrap_or(0.0)
    }

    pub fn set_weather(&mut self, preset: WeatherPreset) {
        self.weather = WeatherState::from_preset(preset);
        self.wind = self.weather.wind_vec();
    }

    /// Takım içi bağlamsal ping olayı ekler.
    pub fn add_ping(&mut self, author_id: &str, kind: &str, position: Vec3) -> bool {
        let Some(author) = self.vehicles.get(author_id) else { return false };
        if !author.alive || !position.is_finite() {
            return false;
        }
        let author_team = author.team;
        let author_key = author.id.clone();
        self.fo_pings.push(FoPing {
            team: author_team,
            position,
            ttl: 15.0,
        });
        self.recent_events.push(Event::Ping {
            tick: self.tick,
            author_id: author_key,
            team: author_team,
            kind: kind.chars().take(32).collect(),
            position: position.into(),
        });
        true
    }

    pub fn vehicle(&self, id: &str) -> Option<&VehicleState> {
        self.vehicles.get(id)
    }

    /// B-107: Gecikme telafisi için hedefin en fazla `lag_comp_max_ms` (<= 200 ms) önceki konumunu döndürür.
    pub fn rewind_vehicle_pose(&self, id: &str, rewind_ms: f64) -> Option<(Vec3, f64)> {
        let v = self.vehicles.get(id)?;
        if !self.lag_comp_enabled || !rewind_ms.is_finite() || rewind_ms <= 0.0 || v.pose_history.is_empty() {
            return Some((v.position, v.yaw));
        }
        let max_ms = self.lag_comp_max_ms.clamp(0.0, 200.0);
        let clamped_ms = rewind_ms.min(max_ms);
        let tick_ms = 1000.0 / f64::from(self.tick_rate.max(1));
        let ticks_back = (clamped_ms / tick_ms).round() as u64;
        let target_tick = self.tick.saturating_sub(ticks_back);
        let mut best = v.pose_history[0];
        for &entry in &v.pose_history {
            if entry.0 <= target_tick {
                best = entry;
            }
        }
        Some((best.1, best.2))
    }

    pub fn vehicle_count(&self) -> usize {
        self.vehicles.len()
    }

    /// Anayasa §5.2 aim-snap denetimi için işaretlenen araç sayısı.
    pub fn flagged_vehicle_count(&self) -> usize {
        self.vehicles.values().filter(|v| v.flagged_for_audit).count()
    }

    /// Genel liderlik tablosu özeti (skora göre azalan sırada).
    pub fn leaderboard(&self) -> Vec<LeaderboardEntry> {
        let mut entries: Vec<LeaderboardEntry> = self
            .vehicles
            .values()
            .map(|v| LeaderboardEntry {
                id: v.id.clone(),
                name: v.display_name.clone(),
                team: v.team,
                is_bot: v.is_bot,
                score: v.score,
                kills: v.kills,
                deaths: v.deaths,
                armor_blocked: v.stats.armor_blocked,
                shots_fired: v.stats.shots_fired,
                hits: v.stats.hits,
                penetrations: v.stats.penetrations,
                flagged_for_audit: v.flagged_for_audit,
            })
            .collect();
        entries.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
        entries
    }

    pub fn projectiles_len(&self) -> usize {
        self.projectiles.len()
    }

    pub fn remove_vehicle(&mut self, vehicle_id: &str) -> bool {
        self.controls.remove(vehicle_id);
        self.vehicles.remove(vehicle_id).is_some()
    }

    /// Tüm canlı botlar için deterministik AI kontrol girdisini günceller.
    pub fn step_bots(&mut self) {
        let bot_ids: Vec<String> = self
            .vehicles
            .values()
            .filter(|v| v.is_bot && v.alive)
            .map(|v| v.id.clone())
            .collect();
        let all_refs: Vec<&VehicleState> = self.vehicles.values().collect();
        let mut updates = Vec::with_capacity(bot_ids.len());
        for bot_id in bot_ids {
            let Some(bot) = self.vehicles.get(&bot_id) else { continue };
            let muzzle_vel = bot
                .ammo_loadout
                .get(bot.selected_ammo)
                .or_else(|| bot.ammo_loadout.first())
                .and_then(|s| self.ammo.get(&s.ammunition_id))
                .map_or(600.0, |a| a.muzzle_velocity);
            let ctrl = crate::ai::compute_bot_control(
                bot,
                &all_refs,
                &self.captures,
                &self.map.obstacles,
                muzzle_vel,
            );
            updates.push((bot_id, ctrl));
        }
        for (bot_id, ctrl) in updates {
            self.controls.insert(bot_id, ctrl.sanitized());
        }
    }

    fn advance_world(&mut self, dt: f64, events: &mut Vec<Event>) {
        for cloud in &mut self.smoke_clouds {
            cloud.ttl -= dt;
        }
        self.smoke_clouds.retain(|c| c.ttl > 0.0);
        for hm in &mut self.hit_markers {
            hm.ttl -= dt;
        }
        self.hit_markers.retain(|hm| hm.ttl > 0.0);
        for cb in &mut self.counter_battery {
            cb.ttl -= dt;
        }
        self.counter_battery.retain(|c| c.ttl > 0.0);
        for fp in &mut self.fo_pings {
            fp.ttl -= dt;
        }
        self.fo_pings.retain(|f| f.ttl > 0.0);
        for d in &mut self.drones {
            d.position = d.position + d.velocity * dt;
            d.ttl -= dt;
        }
        self.drones.retain(|d| d.ttl > 0.0);
        let jammers: Vec<(String, Team, Vec3)> = self
            .vehicles
            .values()
            .filter(|v| {
                v.alive
                    && v.capabilities
                        .iter()
                        .any(|c| c == "ECM" || c == "ECM_JAMMER" || c == "APS_HARDKILL")
            })
            .map(|v| (v.id.clone(), v.team, v.position))
            .collect();
        for d in &mut self.drones {
            if !d.jammed {
                if let Some((jid, _, _)) = jammers
                    .iter()
                    .find(|(_, jteam, jpos)| *jteam != d.team && jpos.horizontal_distance(d.position) <= 90.0)
                {
                    d.jammed = true;
                    events.push(Event::DroneJammed {
                        tick: self.tick,
                        drone_id: d.id.clone(),
                        jammer_id: jid.clone(),
                    });
                }
            }
        }
        for v in self.vehicles.values_mut() {
            v.lwr_warning = v.alive
                && self
                    .drones
                    .iter()
                    .any(|d| !d.jammed && d.team != v.team && v.position.horizontal_distance(d.position) <= 120.0);
        }

        let ids: Vec<String> = self.vehicles.keys().cloned().collect();
        let allies: Vec<(String, Team, Vec3)> = self
            .vehicles
            .values()
            .filter(|v| v.alive)
            .map(|v| (v.id.clone(), v.team, v.position))
            .collect();
        for id in ids {
            let respawn_due = match self.vehicles.get_mut(&id) {
                Some(v) if !v.alive => {
                    v.respawn_timer -= dt;
                    v.respawn_timer <= 0.0
                }
                _ => false,
            };
            if respawn_due {
                self.respawn(&id, events);
                continue;
            }
            if !self.vehicles.get(&id).is_some_and(|v| v.alive) {
                continue;
            }
            if self.tick_vehicle(&id, dt, &allies, events) {
                self.destroy_vehicle(&id, None, "recovery_timeout", events);
            }
        }
        self.update_projectiles(dt, events);
        self.update_captures(dt, events);
        self.check_match_end(events);
    }

    /// Canlı bir aracın tik güncellemesi. `true`: kurtarma süresi doldu, araç imha edilmeli.
    fn tick_vehicle(&mut self, id: &str, dt: f64, allies: &[(String, Team, Vec3)], events: &mut Vec<Event>) -> bool {
        let ctrl = self.controls.get(id).cloned().unwrap_or_default();
        let tick = self.tick;
        let half_w = self.map.size.width * 0.5 - HULL_BOUNDS_MARGIN_M;
        let half_d = self.map.size.depth * 0.5 - HULL_BOUNDS_MARGIN_M;
        let obstacles = &self.map.obstacles;
        let ammo = &self.ammo;
        let crew_heal_enabled = self.crew_heal_enabled;
        let crew_replacement_enabled = self.crew_replacement_enabled;
        let mode_speed_mult = self.mode_preset.speed_multiplier();
        let mode_reload_mult = self.mode_preset.reload_multiplier();
        let Some(v) = self.vehicles.get_mut(id) else { return false };

        if v.spawn_protection > 0.0 {
            v.spawn_protection = (v.spawn_protection - dt).max(0.0);
            if v.position.horizontal_distance(v.spawn_origin) > SPAWN_PROTECTION_LEAVE_M {
                v.spawn_protection = 0.0;
            }
        }
        if !v.is_bot {
            if v.position.horizontal_distance(v.afk_anchor) > AFK_MOVE_EPSILON_M {
                v.afk_anchor = v.position;
                v.afk_timer = 0.0;
                v.afk_flagged = false;
            } else {
                v.afk_timer += dt;
                if v.afk_timer >= AFK_FLAG_SECONDS {
                    v.afk_flagged = true;
                }
            }
        }
        match v.recovery {
            Recovery::CriticalDisabled => {
                v.critical_timer -= dt;
                if v.critical_timer <= 0.0 {
                    return true;
                }
            }
            Recovery::RecoveryInProgress => {
                v.recovery_elapsed += dt;
                if v.recovery_elapsed >= v.recovery_duration {
                    v.recovery = Recovery::RecoveredDegraded;
                    v.recovery_used = true;
                    for module in v.modules.values_mut() {
                        module.repair(RECOVERY_REPAIR_FRACTION);
                    }
                    events.push(Event::Recovered { tick, vehicle_id: id.to_string() });
                }
            }
            _ => {}
        }

        if ctrl.recover && v.recovery == Recovery::CriticalDisabled && !v.recovery_used {
            let ally_near = allies.iter().any(|(aid, team, pos)| {
                aid != id && *team == v.team && pos.horizontal_distance(v.position) <= ALLY_ASSIST_RADIUS_M
            });
            v.recovery = Recovery::RecoveryInProgress;
            v.recovery_elapsed = 0.0;
            v.recovery_duration = if ally_near {
                rules::ALLY_ASSIST_SECONDS
            } else {
                rules::SOLO_RECOVERY_SECONDS
            };
            events.push(Event::RecoveryStarted {
                tick,
                vehicle_id: id.to_string(),
                ally_assisted: ally_near,
            });
        }

        if v.repair_cooldown_timer > 0.0 {
            v.repair_cooldown_timer = (v.repair_cooldown_timer - dt).max(0.0);
        }
        v.no_damage_elapsed += dt;
        if crew_heal_enabled && v.no_damage_elapsed >= CREW_HEAL_DELAY_S {
            for role in ["crew", "driver", "gunner", "loader", "commander"] {
                if let Some(m) = v.modules.get_mut(role) {
                    if m.state == DamageState::Destroyed {
                        m.health = (m.max_health * 0.35).max(1.0);
                        m.refresh();
                    }
                }
            }
        }
        if crew_replacement_enabled && v.crew_replacement_charges > 0 && v.speed.abs() < 0.5 {
            let needs_replace = ["crew", "driver", "gunner"].iter().any(|role| {
                v.modules
                    .get(*role)
                    .is_some_and(|m| m.state == DamageState::Destroyed)
            });
            if needs_replace {
                v.crew_replacement_timer += dt;
                if v.crew_replacement_timer >= CREW_REPLACEMENT_DELAY_S {
                    for role in ["crew", "driver", "gunner"] {
                        if let Some(m) = v.modules.get_mut(role) {
                            if m.state == DamageState::Destroyed {
                                m.health = (m.max_health * 0.50).max(1.0);
                                m.refresh();
                                break;
                            }
                        }
                    }
                    v.crew_replacement_charges -= 1;
                    v.crew_replacement_timer = 0.0;
                }
            } else {
                v.crew_replacement_timer = 0.0;
            }
        }
        if ctrl.repair
            && v.speed.abs() < 0.5
            && v.recovery == Recovery::Operational
            && v.repair_kits > 0
            && v.repair_cooldown_timer <= 0.0
        {
            v.repair_progress += dt;
            if v.repair_progress >= REPAIR_INTERVAL_S {
                v.repair_progress = 0.0;
                v.repair_kits -= 1;
                for module in v.modules.values_mut() {
                    module.repair(REPAIR_FRACTION);
                }
                events.push(Event::Repaired { tick, vehicle_id: id.to_string() });
            }
        } else {
            v.repair_progress = 0.0;
        }

        v.pose_history.push((tick, v.position, v.yaw));
        if v.pose_history.len() > 10 {
            v.pose_history.remove(0);
        }

        if v.cook_off_timer > 0.0 {
            v.cook_off_timer -= dt;
            if v.cook_off_timer <= 0.0 {
                v.cook_off_timer = 0.0;
                events.push(Event::CookOffDetonate {
                    tick,
                    vehicle_id: id.to_string(),
                    position: v.position.into(),
                });
                let has_blowout = self.blowout_panels_enabled
                    && v.capabilities.iter().any(|c| {
                        c == "BLOWOUT_PANELS"
                            || c == "FLIR_THERMAL"
                            || c == "OPTICS_THERMAL"
                            || c == "APS_HARD"
                            || c == "APS_HARDKILL"
                    });
                if has_blowout {
                    v.reload_timer = v.reload_timer.max(8.0);
                } else {
                    return true;
                }
            }
        }

        if v.smoke_cooldown > 0.0 {
            v.smoke_cooldown = (v.smoke_cooldown - dt).max(0.0);
        }
        if v.drone_cooldown > 0.0 {
            v.drone_cooldown = (v.drone_cooldown - dt).max(0.0);
        }
        let mut deployed_smoke: Option<Vec3> = None;
        if ctrl.smoke && v.smoke_charges > 0 && v.smoke_cooldown <= 0.0 {
            v.smoke_charges -= 1;
            v.smoke_cooldown = 15.0;
            let sx = v.position.x + v.turret_yaw.cos() * 10.0;
            let sz = v.position.z + v.turret_yaw.sin() * 10.0;
            deployed_smoke = Some(Vec3::new(sx, 0.0, sz));
        }
        let mut launched_drone: Option<(Team, Vec3, Vec3)> = None;
        if ctrl.launch_drone && v.drone_charges > 0 && v.drone_cooldown <= 0.0 {
            v.drone_charges -= 1;
            v.drone_cooldown = 20.0;
            let dx = v.turret_yaw.cos();
            let dz = v.turret_yaw.sin();
            let pos = Vec3::new(v.position.x + dx * 8.0, 18.0, v.position.z + dz * 8.0);
            let vel = Vec3::new(dx * 28.0, 0.0, dz * 28.0);
            launched_drone = Some((v.team, pos, vel));
        }

        if ctrl.extinguish && v.fire_ticks > 0 && v.extinguisher_charges > 0 {
            v.fire_ticks = 0;
            v.extinguisher_charges -= 1;
            events.push(Event::Extinguished {
                tick,
                vehicle_id: id.to_string(),
            });
        }

        if v.fire_ticks > 0 {
            v.fire_ticks -= 1;
            if tick % 10 == 0 {
                if let Some(crew) = v.modules.get_mut("crew") {
                    let dmg = crew.max_health * 0.06;
                    crew.damage("crew", dmg);
                }
                if let Some(engine) = v.modules.get_mut("engine") {
                    let dmg = engine.max_health * 0.05;
                    engine.damage("engine", dmg);
                }
                if is_vehicle_destroyed(v) {
                    return true;
                }
            }
        }

        let mods = modifiers(v);
        if mods.drive_locked {
            v.speed = 0.0;
        } else {
            let mobility = v.mobility.clone();
            let target_speed = if ctrl.throttle >= 0.0 {
                ctrl.throttle * mobility.max_speed * mods.speed_factor * mode_speed_mult
            } else {
                ctrl.throttle * mobility.reverse_speed * mods.speed_factor * mode_speed_mult
            };
            let accel = mobility.acceleration * dt;
            if v.speed < target_speed {
                v.speed = (v.speed + accel).min(target_speed);
            } else if v.speed > target_speed {
                v.speed = (v.speed - accel * 1.4).max(target_speed);
            }
            v.yaw = normalize_angle(v.yaw + ctrl.steer * mobility.turn_rate_deg.to_radians() * mods.speed_factor * dt);
            let forward = Vec3::new(v.yaw.cos(), 0.0, v.yaw.sin());
            let mut x = (v.position.x + forward.x * v.speed * dt).max(-half_w).min(half_w);
            let mut z = (v.position.z + forward.z * v.speed * dt).max(-half_d).min(half_d);
            let radius = v.dimensions.hull_length.max(v.dimensions.hull_width) * 0.42;
            for obstacle in obstacles.iter() {
                let center = to_vec(obstacle.position);
                let size = to_vec(obstacle.size);
                let (min_x, max_x) = (center.x - size.x * 0.5 - radius, center.x + size.x * 0.5 + radius);
                let (min_z, max_z) = (center.z - size.z * 0.5 - radius, center.z + size.z * 0.5 + radius);
                if x > min_x && x < max_x && z > min_z && z < max_z {
                    let d_min_x = (x - min_x).abs();
                    let d_max_x = (max_x - x).abs();
                    let d_min_z = (z - min_z).abs();
                    let d_max_z = (max_z - z).abs();
                    let nearest = d_min_x.min(d_max_x).min(d_min_z).min(d_max_z);
                    if nearest == d_min_x {
                        x = min_x;
                    } else if nearest == d_max_x {
                        x = max_x;
                    } else if nearest == d_min_z {
                        z = min_z;
                    } else {
                        z = max_z;
                    }
                    v.speed *= 0.5;
                }
            }
            v.position.x = x;
            v.position.z = z;
        }

        if !mods.weapons_locked {
            if let Some(yaw) = ctrl.aim_yaw {
                if let Some(prev) = v.last_aim_yaw {
                    let delta = normalize_angle(yaw - prev).abs();
                    if delta > PI * 0.5 {
                        v.aim_snap_count += 1;
                        if v.aim_snap_count >= 5 {
                            v.flagged_for_audit = true;
                        }
                    }
                }
                v.last_aim_yaw = Some(yaw);
                let max_delta = v.mobility.turret_traverse_deg.to_radians() * mods.traverse_factor * dt;
                v.turret_yaw = move_angle_toward(v.turret_yaw, yaw, max_delta);
            }
            if let Some(pitch) = ctrl.aim_pitch {
                let min_p = v.mobility.gun_elevation_min.to_radians();
                let max_p = v.mobility.gun_elevation_max.to_radians();
                v.gun_pitch = pitch.max(min_p).min(max_p);
            }
        }
        if let Some(smoke_pos) = deployed_smoke {
            let sid = format!("smoke-{}", self.next_smoke_id);
            self.next_smoke_id += 1;
            self.smoke_clouds.push(SmokeCloud {
                id: sid,
                position: smoke_pos,
                radius: 14.0,
                ttl: 12.0,
            });
            events.push(Event::SmokeDeployed {
                tick,
                vehicle_id: id.to_string(),
                position: smoke_pos.into(),
            });
        }
        if let Some((d_team, d_pos, d_vel)) = launched_drone {
            let did = format!("drone-{}", self.next_drone_id);
            self.next_drone_id += 1;
            self.drones.push(DroneState {
                id: did.clone(),
                owner_id: id.to_string(),
                team: d_team,
                position: d_pos,
                velocity: d_vel,
                ttl: 24.0,
                jammed: false,
            });
            events.push(Event::DroneLaunched {
                tick,
                vehicle_id: id.to_string(),
                drone_id: did,
                position: d_pos.into(),
            });
        }
        if v.reload_timer > 0.0 {
            v.reload_timer = (v.reload_timer - dt).max(0.0);
        }
        if v.coax_cooldown > 0.0 {
            v.coax_cooldown = (v.coax_cooldown - dt).max(0.0);
        }
        if v.aps_cooldown > 0.0 {
            v.aps_cooldown = (v.aps_cooldown - dt).max(0.0);
        }
        if let Some(index) = ctrl.ammo_index {
            if index < v.ammo_loadout.len() {
                v.selected_ammo = index;
            }
        }
        let has_fo_spot = v.class == "spg"
            && self
                .fo_pings
                .iter()
                .any(|fp| fp.team == v.team && fp.position.is_finite() && v.position.horizontal_distance(fp.position) <= 1500.0);
        let fired_caliber = if !mods.weapons_locked && ctrl.fire && v.reload_timer <= 0.0 {
            let v_pos = v.position;
            let v_team = v.team;
            let v_class = v.class.clone();
            if let Some((projectile, event, caliber)) = fire_projectile(
                v,
                ammo,
                &mut self.next_projectile_id,
                mods.reload_factor * mode_reload_mult,
                tick,
                &mut self.rng,
                v_class == "spg" && !has_fo_spot,
            ) {
                self.projectiles.push(projectile);
                events.push(event);
                Some((v_pos, v_team, caliber))
            } else {
                None
            }
        } else {
            None
        };
        if !mods.weapons_locked && ctrl.coax_fire && v.coax_cooldown <= 0.0 {
            v.coax_cooldown = 0.09;
            let (sin_p, cos_p) = v.gun_pitch.sin_cos();
            let dir = Vec3::new(v.turret_yaw.cos() * cos_p, sin_p, v.turret_yaw.sin() * cos_p);
            let turret_y = v.position.y + v.dimensions.hull_height + v.dimensions.turret_height * 0.55;
            let origin = Vec3::new(
                v.position.x + dir.x * (v.dimensions.turret_radius + 0.8),
                turret_y + dir.y * 0.8,
                v.position.z + dir.z * (v.dimensions.turret_radius + 0.8),
            );
            let pid = self.next_projectile_id;
            self.next_projectile_id += 1;
            self.projectiles.push(Projectile {
                id: pid,
                shooter_id: v.id.clone(),
                team: v.team,
                ammo_id: "coax-762".to_string(),
                coax: true,
                origin,
                position: origin,
                velocity: dir * 830.0,
                drag: 0.0004,
                age: 0.0,
            });
            events.push(Event::CoaxFire {
                tick,
                shooter_id: v.id.clone(),
                position: origin.into(),
            });
        }
        if let Some((shooter_pos, shooter_team, caliber)) = fired_caliber {
            if caliber >= 105.0 {
                self.record_counter_battery(id, shooter_team, shooter_pos, events);
            }
        }
        false
    }

    fn respawn(&mut self, id: &str, events: &mut Vec<Event>) {
        let Some(old) = self.vehicles.get(id).cloned() else { return };
        let next_tpl = old.pending_respawn_template.as_deref().unwrap_or(&old.template_id);
        let Some(template) = self.templates.get(next_tpl).cloned() else { return };
        let Some((position, yaw)) = self.pick_spawn(old.team) else { return };
        let options = SpawnOptions {
            squad_id: old.squad_id.clone(),
            camo_hex: old.camo_hex.clone(),
            player_name: Some(old.display_name.clone()),
            is_bot: old.is_bot,
        };
        let mut fresh = VehicleState::from_template(id, &template, old.team, &options, position, yaw);
        fresh.kills = old.kills;
        fresh.deaths = old.deaths;
        fresh.score = old.score;
        self.vehicles.insert(id.to_string(), fresh);
        events.push(Event::Respawn {
            tick: self.tick,
            vehicle_id: id.to_string(),
        });
    }

    fn pick_spawn(&mut self, team: Team) -> Option<(Vec3, f64)> {
        let spawns: Vec<&content::SpawnPoint> = self.map.spawn_points.iter().filter(|s| s.team == team).collect();
        if spawns.is_empty() {
            return None;
        }
        let pick = ((self.rng.next_f64() * spawns.len() as f64).floor() as usize).min(spawns.len() - 1);
        let spawn = spawns[pick];
        let jitter = (self.rng.next_f64() - 0.5) * 14.0;
        let position = Vec3::new(spawn.position.x, spawn.position.y, spawn.position.z + jitter);
        let yaw = spawn.forward.z.atan2(spawn.forward.x);
        Some((position, yaw))
    }

    fn update_projectiles(&mut self, dt: f64, events: &mut Vec<Event>) {
        let flying = std::mem::take(&mut self.projectiles);
        let mut kept = Vec::with_capacity(flying.len());
        for mut p in flying {
            let previous = p.position;
            let (next_position, next_velocity) = integrate_step(p.position, p.velocity, self.wind, p.drag, dt);
            p.position = next_position;
            p.velocity = next_velocity;
            p.age += dt;
            if self.obstacle_hit(previous, next_position) {
                events.push(Event::TerrainHit {
                    tick: self.tick,
                    projectile_id: p.id,
                    shooter_id: p.shooter_id.clone(),
                    position: next_position.into(),
                });
                continue;
            }
            if let Some(hit) = self.first_vehicle_hit(&p, previous, next_position) {
                if !p.coax && self.try_aps_intercept(&p, &hit, events) {
                    continue;
                }
                if !p.coax {
                    self.resolve_hit(&p, &hit, events);
                }
                continue;
            }
            if next_position.y <= 0.0 {
                events.push(Event::TerrainHit {
                    tick: self.tick,
                    projectile_id: p.id,
                    shooter_id: p.shooter_id.clone(),
                    position: next_position.into(),
                });
                continue;
            }
            if p.age < PROJECTILE_MAX_AGE_S {
                kept.push(p);
            }
        }
        self.projectiles = kept;
    }

    fn record_counter_battery(&mut self, shooter_id: &str, shooter_team: Team, pos: Vec3, events: &mut Vec<Event>) {
        let enemy_team = match shooter_team {
            Team::Allies => Team::Axis,
            Team::Axis => Team::Allies,
        };
        let existing_idx = self
            .counter_battery
            .iter()
            .position(|cb| cb.shooter_id == shooter_id && cb.origin.horizontal_distance(pos) < 35.0);
        let shot_count = if let Some(idx) = existing_idx {
            self.counter_battery[idx].shot_count.saturating_add(1).min(3)
        } else {
            1
        };
        let cep_radius = match shot_count {
            1 => 250.0,
            2 => 60.0,
            _ => 15.0,
        };
        let angle = self.rng.next_f64() * TAU;
        let offset = self.rng.next_f64() * cep_radius * 0.5;
        let est_pos = Vec3::new(pos.x + angle.cos() * offset, 0.0, pos.z + angle.sin() * offset);
        if let Some(idx) = existing_idx {
            self.counter_battery[idx].shot_count = shot_count;
            self.counter_battery[idx].radius = cep_radius;
            self.counter_battery[idx].position = est_pos;
            self.counter_battery[idx].ttl = 18.0;
        } else {
            self.counter_battery.push(CounterBatteryEntry {
                shooter_id: shooter_id.to_string(),
                team: enemy_team,
                origin: pos,
                position: est_pos,
                radius: cep_radius,
                shot_count,
                ttl: 18.0,
            });
        }
        events.push(Event::CounterBatteryPing {
            tick: self.tick,
            team: enemy_team,
            shooter_id: shooter_id.to_string(),
            position: est_pos.into(),
            cep_radius_m: cep_radius,
        });
    }

    fn try_aps_intercept(&mut self, p: &Projectile, hit: &VehicleHit, events: &mut Vec<Event>) -> bool {
        let Some(target) = self.vehicles.get_mut(&hit.target_id) else {
            return false;
        };
        if target.aps_charges == 0 || target.aps_cooldown > 0.0 {
            return false;
        }
        let speed = p.velocity.length();
        let range_m = p.origin.horizontal_distance(target.position);
        if speed > target.aps_max_speed_mps || range_m < target.aps_min_range_m {
            return false;
        }
        target.aps_charges -= 1;
        target.aps_cooldown = target.aps_cooldown_sec;
        events.push(Event::ApsIntercept {
            tick: self.tick,
            target_id: target.id.clone(),
            projectile_id: p.id,
            position: hit.point.into(),
        });
        true
    }

    fn obstacle_hit(&self, from: Vec3, to: Vec3) -> bool {
        self.obstacle_boxes()
            .iter()
            .any(|bounds| geometry::segment_aabb(from, to, *bounds).is_some())
    }

    fn first_vehicle_hit(&self, p: &Projectile, from: Vec3, to: Vec3) -> Option<VehicleHit> {
        let mut best: Option<VehicleHit> = None;
        for target in self.vehicles.values() {
            if !target.alive || target.id == p.shooter_id || target.team == p.team {
                continue;
            }
            let d = &target.dimensions;
            let hull_center = Vec3::new(target.position.x, target.position.y + d.hull_height * 0.5, target.position.z);
            let hull_half = Vec3::new(d.hull_length * 0.5, d.hull_height * 0.5, d.hull_width * 0.5);
            let turret_center = Vec3::new(
                target.position.x,
                target.position.y + d.hull_height + d.turret_height * 0.5,
                target.position.z,
            );
            let turret_half = Vec3::new(d.turret_radius, d.turret_height * 0.5, d.turret_radius);
            let hull = geometry::segment_obb(from, to, hull_center, target.yaw, hull_half);
            let turret = geometry::segment_obb(from, to, turret_center, target.turret_yaw, turret_half);
            let picked = match (hull, turret) {
                (None, None) => None,
                (Some(h), None) => Some((Part::Hull, h)),
                (None, Some(t)) => Some((Part::Turret, t)),
                (Some(h), Some(t)) => {
                    if t.t < h.t {
                        Some((Part::Turret, t))
                    } else {
                        Some((Part::Hull, h))
                    }
                }
            };
            if let Some((part, hit)) = picked {
                let candidate = VehicleHit {
                    target_id: target.id.clone(),
                    part,
                    face: hit.face,
                    point: hit.point,
                    normal: hit.normal,
                    t: hit.t,
                };
                if best.as_ref().map_or(true, |b| candidate.t < b.t) {
                    best = Some(candidate);
                }
            }
        }
        best
    }

    fn resolve_hit(&mut self, p: &Projectile, hit: &VehicleHit, events: &mut Vec<Event>) {
        let Some(shell) = self.ammo.get(&p.ammo_id).cloned() else { return };
        let Some(target_pos) = self.vehicles.get(&hit.target_id).map(|t| t.position) else { return };
        let shooter_pos = self.vehicles.get(&p.shooter_id).map_or(p.origin, |s| s.position);
        let hull_down = hit.part == Part::Hull && self.is_hull_down(target_pos, shooter_pos);
        let location = plate_name(hit.part, hit.face, hull_down);
        let speed = p.velocity.length().max(1e-9);
        let direction = p.velocity * (1.0 / speed);
        let impact_angle = (-direction.dot(hit.normal)).clamp(0.0, 1.0).acos().to_degrees();
        let tick = self.tick;

        let mut cook_off_started = false;
        let (result, modules, era_detonated, transition) = {
            let Some(target) = self.vehicles.get_mut(&hit.target_id) else { return };
            if target.spawn_protection > 0.0 {
                events.push(Event::Impact {
                    tick,
                    projectile_id: p.id,
                    shooter_id: p.shooter_id.clone(),
                    target_id: hit.target_id.clone(),
                    hit_location: location.clone(),
                    ricochet: true,
                    penetrated: false,
                    era_detonated: false,
                    hull_down: false,
                    impact_angle_deg: impact_angle,
                    position: hit.point.into(),
                    modules: Vec::new(),
                });
                return;
            }
            if hull_down {
                target.hull_down_ticks = HULL_DOWN_TICKS;
            }
            let Some(base) = target.armor.get(&location).copied() else { return };
            let mut thickness = if hull_down { base * HULL_DOWN_ARMOR_MULTIPLIER } else { base };
            let mut era_detonated = false;
            if let Some(era) = target.era.get(&location).copied() {
                if era > 0.0 && (shell.kind == "ATGM" || shell.kind == "HE" || shell.explosive_mass_kg >= 1.5) {
                    thickness += era;
                    target.era.insert(location.clone(), 0.0);
                    era_detonated = true;
                }
            }
            let result = penetration::resolve_impact(&ImpactInput {
                impact_speed: speed,
                diameter_mm: shell.diameter,
                normalized_penetration: shell.normalized_penetration,
                armor_mm: thickness,
                impact_angle_deg: impact_angle,
                normalization_deg: shell.normalization_deg,
                mass_kg: shell.mass_kg,
                length_mm: shell.length_mm.unwrap_or(0.0),
                density_kgm3: shell.density_kgm3.unwrap_or(0.0),
                mode: pen_mode(&shell),
                material: material_of(&shell),
                random: self.rng.next_f64(),
            });
            let mut modules = Vec::new();
            if result.penetrated {
                if self.spall_cone_enabled {
                    let mut cone = penetration::spall_cone_for_shell(&shell.kind, shell.explosive_mass_kg);
                    if let Some(delay) = self.fuse_delay_m_override {
                        cone.fuse_delay_m = delay.max(0.0);
                    }
                    modules = apply_penetration_with_cone(
                        &mut target.modules,
                        &location,
                        result.spall_fraction,
                        cone,
                        &mut self.rng,
                    );
                } else {
                    modules = apply_penetration(&mut target.modules, &location, result.spall_fraction, &mut self.rng);
                }
                if shell.explosive_mass_kg > 0.0 {
                    modules.extend(apply_he_splash(&mut target.modules, shell.explosive_mass_kg * 0.5, 0.2, 10.0));
                }
            } else if shell.kind == "HE" || shell.explosive_mass_kg >= 0.4 {
                modules = apply_he_splash(&mut target.modules, shell.explosive_mass_kg, 0.5, thickness);
            }
            target.repair_cooldown_timer = REPAIR_COOLDOWN_AFTER_HIT_S;
            target.repair_progress = 0.0;
            target.no_damage_elapsed = 0.0;
            target.hit_history.insert(
                0,
                HitRecord {
                    tick,
                    shooter_id: p.shooter_id.clone(),
                    hit_location: location.clone(),
                    penetrated: result.penetrated,
                    ricochet: result.ricochet,
                },
            );
            target.hit_history.truncate(HISTORY_CAPACITY);
            if !result.penetrated && !result.ricochet {
                target.stats.armor_blocked += 1;
                target.score += ARMOR_BLOCK_SCORE;
            }
            let ammo_destroyed = target
                .modules
                .get("ammo_rack")
                .or_else(|| target.modules.get("ammo"))
                .is_some_and(|m| m.state == DamageState::Destroyed);
            if ammo_destroyed && target.cook_off_timer <= 0.0 {
                target.cook_off_timer = 1.2;
                cook_off_started = true;
            }
            let transition = evaluate_recovery(target);
            (result, modules, era_detonated, transition)
        };
        if cook_off_started {
            events.push(Event::CookOffStart {
                tick,
                vehicle_id: hit.target_id.clone(),
                position: hit.point.into(),
            });
        }

        let mission_module = modules
            .iter()
            .find(|d| d.state == DamageState::Destroyed && matches!(d.module.as_str(), "engine" | "transmission" | "breech"))
            .map(|d| d.module.clone());
        if self.hit_markers_enabled {
            let marker_id = self.next_hit_marker_id;
            self.next_hit_marker_id += 1;
            self.hit_markers.push(HitMarker {
                id: marker_id,
                team: p.team,
                position: hit.point,
                ttl: HIT_MARKER_TTL_S,
            });
        }
        if let Some(shooter) = self.vehicles.get_mut(&p.shooter_id) {
            shooter.stats.hits += 1;
            if result.penetrated {
                shooter.stats.penetrations += 1;
                shooter.score += PENETRATION_SCORE;
            }
            if mission_module.is_some() {
                shooter.score += MISSION_KILL_SCORE;
            }
        }
        events.push(Event::Impact {
            tick,
            projectile_id: p.id,
            shooter_id: p.shooter_id.clone(),
            target_id: hit.target_id.clone(),
            hit_location: location,
            ricochet: result.ricochet,
            penetrated: result.penetrated,
            era_detonated,
            hull_down,
            impact_angle_deg: impact_angle,
            position: hit.point.into(),
            modules,
        });
        if let Some(module) = mission_module {
            events.push(Event::MissionKill {
                tick,
                shooter_id: p.shooter_id.clone(),
                target_id: hit.target_id.clone(),
                module,
            });
        }
        match transition {
            Some(Recovery::Destroyed) => self.destroy_vehicle(&hit.target_id, Some(&p.shooter_id), &shell.name, events),
            Some(Recovery::CriticalDisabled) => events.push(Event::CriticalDisabled {
                tick,
                vehicle_id: hit.target_id.clone(),
            }),
            _ => {}
        }
    }

    fn destroy_vehicle(&mut self, target_id: &str, killer_id: Option<&str>, weapon: &str, events: &mut Vec<Event>) {
        let respawn_seconds = self.map.match_rules.respawn_seconds;
        let target_team = {
            let Some(target) = self.vehicles.get_mut(target_id) else { return };
            if !target.alive {
                return;
            }
            target.alive = false;
            target.recovery = Recovery::Destroyed;
            target.speed = 0.0;
            target.deaths += 1;
            target.respawn_timer = respawn_seconds;
            target.team
        };
        *self.tickets.entry(target_team).or_insert(0.0) -= TICKETS_PER_DEATH;
        let killer = killer_id
            .and_then(|k| self.vehicles.get(k))
            .map(|k| (k.id.clone(), k.team, k.position, k.squad_id.clone()));
        if let Some((kid, kteam, kpos, ksquad)) = killer {
            if kteam != target_team {
                if let Some(k) = self.vehicles.get_mut(&kid) {
                    k.kills += 1;
                    k.score += KILL_SCORE;
                }
                if let Some(squad) = ksquad {
                    let mates: Vec<String> = self
                        .vehicles
                        .values()
                        .filter(|m| {
                            m.alive
                                && m.id != kid
                                && m.team == kteam
                                && m.squad_id.as_deref() == Some(squad.as_str())
                                && m.position.horizontal_distance(kpos) <= SQUAD_ASSIST_RADIUS_M
                        })
                        .map(|m| m.id.clone())
                        .collect();
                    for mate in mates {
                        if let Some(m) = self.vehicles.get_mut(&mate) {
                            m.score += SQUAD_ASSIST_SCORE;
                        }
                    }
                }
            }
        }
        events.push(Event::Kill {
            tick: self.tick,
            killer_id: killer_id.map(str::to_string),
            target_id: target_id.to_string(),
            weapon: weapon.to_string(),
        });
    }

    fn is_hull_down(&self, target_pos: Vec3, shooter_pos: Vec3) -> bool {
        let shooter_dist = target_pos.horizontal_distance(shooter_pos);
        self.map.obstacles.iter().any(|o| {
            let center = to_vec(o.position);
            let size = to_vec(o.size);
            if size.y < 0.8 || size.y > 2.3 {
                return false;
            }
            let radius = size.x.max(size.z) * 0.5 + 14.0;
            let to_obstacle = Vec3::new(center.x - target_pos.x, 0.0, center.z - target_pos.z);
            let o_dist = to_obstacle.length();
            if o_dist > radius || o_dist < 0.5 || o_dist >= shooter_dist {
                return false;
            }
            let to_shooter = Vec3::new(shooter_pos.x - target_pos.x, 0.0, shooter_pos.z - target_pos.z);
            let shooter_len = to_shooter.length().max(1e-6);
            let dot = (to_obstacle.x * to_shooter.x + to_obstacle.z * to_shooter.z) / (o_dist * shooter_len);
            dot >= 0.45
        })
    }

    fn update_captures(&mut self, dt: f64, events: &mut Vec<Event>) {
        let presence: Vec<(Team, Vec3)> = self
            .vehicles
            .values()
            .filter(|v| v.alive)
            .map(|v| (v.team, v.position))
            .collect();
        let tick = self.tick;
        if self.capture_resupply_enabled {
            let zone_owners: Vec<(Vec3, f64, Team)> = self
                .captures
                .iter()
                .filter_map(|c| c.owner.map(|o| (c.position, c.radius, o)))
                .collect();
            for v in self.vehicles.values_mut() {
                if !v.alive || v.speed.abs() >= 0.5 {
                    continue;
                }
                let in_friendly_cap = zone_owners
                    .iter()
                    .any(|(pos, rad, owner)| *owner == v.team && v.position.horizontal_distance(*pos) <= *rad);
                if in_friendly_cap {
                    if v.reload_timer > 0.0 {
                        v.reload_timer = (v.reload_timer - dt * 0.5).max(0.0);
                    }
                    if v.repair_kits < MAX_REPAIR_KITS && tick % (u64::from(self.tick_rate) * 10).max(1) == 0 {
                        v.repair_kits += 1;
                    }
                }
            }
        }
        let mut allies_points = 0_u32;
        let mut axis_points = 0_u32;
        for capture in self.captures.iter_mut() {
            let allies_in = presence
                .iter()
                .filter(|(team, pos)| *team == Team::Allies && pos.horizontal_distance(capture.position) <= capture.radius)
                .count();
            let axis_in = presence
                .iter()
                .filter(|(team, pos)| *team == Team::Axis && pos.horizontal_distance(capture.position) <= capture.radius)
                .count();
            let diff = allies_in as f64 - axis_in as f64;
            capture.progress = (capture.progress + diff * CAPTURE_RATE * dt).clamp(-1.0, 1.0);
            let previous = capture.owner;
            capture.owner = if capture.progress >= 0.99 {
                Some(Team::Allies)
            } else if capture.progress <= -0.99 {
                Some(Team::Axis)
            } else if capture.progress.abs() < 0.1 {
                None
            } else {
                capture.owner
            };
            if let Some(owner) = capture.owner {
                if capture.owner != previous {
                    events.push(Event::Capture {
                        tick,
                        capture_point_id: capture.id.clone(),
                        owner,
                    });
                }
            }
            match capture.owner {
                Some(Team::Allies) => allies_points += 1,
                Some(Team::Axis) => axis_points += 1,
                None => {}
            }
        }
        let bleed = self.map.match_rules.ticket_bleed_per_second * dt;
        let diff = f64::from(allies_points) - f64::from(axis_points);
        if diff > 0.0 {
            *self.tickets.entry(Team::Axis).or_insert(0.0) -= bleed * diff;
        } else if diff < 0.0 {
            *self.tickets.entry(Team::Allies).or_insert(0.0) += bleed * diff;
        }
    }

    fn check_match_end(&mut self, events: &mut Vec<Event>) {
        let allies = self.tickets_of(Team::Allies);
        let axis = self.tickets_of(Team::Axis);
        let timed_out = self.match_time >= self.map.match_rules.max_match_seconds;
        if allies <= 0.0 || axis <= 0.0 || timed_out {
            let winner = if allies > axis {
                Some(Team::Allies)
            } else if axis > allies {
                Some(Team::Axis)
            } else {
                None
            };
            self.outcome = Outcome::Finished { winner };
            events.push(Event::MatchEnd { tick: self.tick, winner });
        }
    }

    /// Takım görüşü: kendi araçları ve açık görüş hattında bir dost tarafından görülen düşmanlar.
    fn visible_set(&self, viewer: Team) -> BTreeSet<String> {
        let boxes = self.obstacle_boxes();
        let spotters: Vec<Vec3> = self
            .vehicles
            .values()
            .filter(|v| v.alive && v.team == viewer)
            .map(|v| v.position)
            .collect();
        let mut set = BTreeSet::new();
        for target in self.vehicles.values() {
            if target.team == viewer {
                set.insert(target.id.clone());
                continue;
            }
            let target_eye = eye(target.position);
            let eff_vis = if self.camo_detection_enabled && target.camo_hex.is_some() {
                self.weather.visibility_m * self.camo_visibility_multiplier
            } else {
                self.weather.visibility_m
            };
            let spotted_by_vehicle = spotters.iter().any(|s| {
                let s_eye = eye(*s);
                s.horizontal_distance(target.position) <= eff_vis
                    && geometry::line_of_sight_clear(s_eye, target_eye, &boxes)
                    && !self
                        .smoke_clouds
                        .iter()
                        .any(|sc| geometry::segment_hits_circle_xz(s_eye, target_eye, sc.position, sc.radius))
            });
            let spotted_by_drone = self.drones.iter().any(|d| {
                !d.jammed
                    && d.team == viewer
                    && d.position.horizontal_distance(target.position) <= 120.0
                    && !self
                        .smoke_clouds
                        .iter()
                        .any(|sc| geometry::segment_hits_circle_xz(d.position, target_eye, sc.position, sc.radius))
            });
            if spotted_by_vehicle || spotted_by_drone {
                set.insert(target.id.clone());
            }
        }
        set
    }

    fn obstacle_boxes(&self) -> Vec<Aabb> {
        self.map
            .obstacles
            .iter()
            .map(|o| Aabb::from_base_center(to_vec(o.position), to_vec(o.size)))
            .collect()
    }

    fn vehicle_view(&self, v: &VehicleState, viewer: Viewer) -> VehicleView {
        let own = matches!(viewer, Viewer::Team(team) if team == v.team);
        VehicleView {
            id: v.id.clone(),
            name: v.display_name.clone(),
            team: v.team,
            class: v.class.clone(),
            squad_id: v.squad_id.clone(),
            camo_hex: v.camo_hex.clone(),
            is_bot: v.is_bot,
            alive: v.alive,
            recovery: v.recovery,
            position: v.position.into(),
            yaw: v.yaw,
            turret_yaw: v.turret_yaw,
            gun_pitch: v.gun_pitch,
            speed: v.speed,
            reload_timer: v.reload_timer,
            fire_ticks: v.fire_ticks,
            extinguisher_charges: v.extinguisher_charges,
            smoke_charges: v.smoke_charges,
            aps_ready_charges: v.aps_charges,
            cook_off_timer: v.cook_off_timer,
            lwr_warning: if own { v.lwr_warning } else { false },
            capabilities: v.capabilities.clone(),
            br_tenths: v.br_tenths,
            modules: v
                .modules
                .iter()
                .map(|(name, m)| {
                    (
                        name.clone(),
                        ModuleStatus {
                            health: m.health,
                            max_health: m.max_health,
                            state: m.state,
                        },
                    )
                })
                .collect(),
            ammo_counts: if own { Some(v.ammo_counts.clone()) } else { None },
            kills: v.kills,
            deaths: v.deaths,
            score: v.score,
            last_input_seq: if own { v.last_input_seq } else { 0 },
        }
    }

    fn input_bytes(&self) -> Vec<u8> {
        let mut b = Vec::new();
        for (id, c) in &self.controls {
            push_str(&mut b, id);
            push_f64(&mut b, c.throttle);
            push_f64(&mut b, c.steer);
            push_opt_f64(&mut b, c.aim_yaw);
            push_opt_f64(&mut b, c.aim_pitch);
            b.push(u8::from(c.fire));
            b.push(u8::from(c.repair));
            b.push(u8::from(c.recover));
            b.push(u8::from(c.launch_drone));
            push_opt_u64(&mut b, c.ammo_index.map(|i| i as u64));
        }
        b
    }

    fn record_replay(&mut self) {
        let input = self.input_bytes();
        let digest = self.state_digest();
        self.replay.append(self.tick, input, digest);
    }
}

fn to_vec(p: Point3) -> Vec3 {
    Vec3::new(p.x, p.y, p.z)
}

fn eye(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.y + EYE_HEIGHT_M, p.z)
}

fn module_is_destroyed(v: &VehicleState, name: &str) -> bool {
    v.modules.get(name).is_some_and(|m| m.state == DamageState::Destroyed)
}

fn module_level(module: Option<&Module>) -> ModuleLevel {
    match module.map(|m| m.state) {
        Some(DamageState::Damaged) => ModuleLevel::Damaged,
        Some(DamageState::Destroyed) => ModuleLevel::Destroyed,
        _ => ModuleLevel::Ok,
    }
}

fn modifiers(v: &VehicleState) -> Modifiers {
    if matches!(v.recovery, Recovery::CriticalDisabled | Recovery::RecoveryInProgress) {
        return Modifiers {
            speed_factor: 0.0,
            traverse_factor: 0.0,
            reload_factor: 1.0,
            weapons_locked: true,
            drive_locked: true,
        };
    }
    let degraded = v.recovery == Recovery::RecoveredDegraded;
    let loader_penalty = module_level(v.modules.get("crew")) == ModuleLevel::Damaged || module_is_destroyed(v, "crew_loader");
    let breech_or_front = module_level(v.modules.get("breech")).worst(module_level(v.modules.get("turret-front")));
    Modifiers {
        speed_factor: rules::speed_factor(
            module_level(v.modules.get("engine")),
            module_level(v.modules.get("transmission")),
            module_is_destroyed(v, "crew_driver"),
            degraded,
        ),
        traverse_factor: rules::traverse_factor(module_level(v.modules.get("turret-side")), module_is_destroyed(v, "crew_gunner")),
        reload_factor: rules::reload_factor(breech_or_front, loader_penalty, degraded),
        weapons_locked: false,
        drive_locked: false,
    }
}

fn is_critical_failure(v: &VehicleState) -> bool {
    let power = module_is_destroyed(v, "engine") && module_is_destroyed(v, "transmission");
    let turret = module_is_destroyed(v, "turret-side")
        && (module_is_destroyed(v, "breech") || module_is_destroyed(v, "turret-front"));
    power || turret
}

fn is_vehicle_destroyed(v: &VehicleState) -> bool {
    if v.recovery == Recovery::Destroyed {
        return true;
    }
    if module_is_destroyed(v, "crew") || module_is_destroyed(v, "ammo") || module_is_destroyed(v, "ammo_rack") {
        return true;
    }
    const ROLES: [&str; 4] = ["crew_driver", "crew_gunner", "crew_commander", "crew_loader"];
    let present: Vec<&str> = ROLES.iter().copied().filter(|r| v.modules.contains_key(*r)).collect();
    if !present.is_empty() {
        let mut alive = 0usize;
        for role in &present {
            if !module_is_destroyed(v, role) {
                alive += 1;
            }
        }
        if alive < 2 {
            return true;
        }
    }
    v.modules.values().filter(|m| m.state == DamageState::Destroyed).count() >= 5
}

/// Anayasa §2.1 geçişleri. Geçiş olduysa yeni durumu döndürür.
fn evaluate_recovery(v: &mut VehicleState) -> Option<Recovery> {
    let before = v.recovery;
    if is_vehicle_destroyed(v) {
        v.recovery = Recovery::Destroyed;
    } else if is_critical_failure(v) {
        match v.recovery {
            Recovery::Operational => {
                v.recovery = Recovery::CriticalDisabled;
                v.critical_timer = rules::CRITICAL_WINDOW_SECONDS;
            }
            Recovery::RecoveryInProgress | Recovery::RecoveredDegraded => v.recovery = Recovery::Destroyed,
            Recovery::CriticalDisabled | Recovery::Destroyed => {}
        }
    }
    (v.recovery != before).then_some(v.recovery)
}

fn fire_projectile(
    v: &mut VehicleState,
    ammo: &BTreeMap<String, Ammunition>,
    next_id: &mut u64,
    reload_factor: f64,
    tick: u64,
    rng: &mut Lcg,
    blind_indirect: bool,
) -> Option<(Projectile, Event, f64)> {
    let ammo_id = v.ammo_loadout.get(v.selected_ammo)?.ammunition_id.clone();
    let remaining = v.ammo_counts.get(&ammo_id).copied().unwrap_or(0);
    if remaining == 0 {
        return None;
    }
    let shell = ammo.get(&ammo_id)?;
    v.ammo_counts.insert(ammo_id.clone(), remaining - 1);
    v.stats.shots_fired += 1;
    v.reload_timer = v.mobility.reload_seconds * reload_factor;
    v.spawn_protection = 0.0;
    let dims = v.dimensions.clone();
    let has_stab = v.capabilities.iter().any(|c| c == "STAB_2AXIS");
    let mut launch_yaw = v.turret_yaw;
    let mut launch_pitch = v.gun_pitch;
    if !has_stab && v.speed.abs() > 2.5 {
        launch_yaw += (rng.next_f64() - 0.5) * 0.04;
        launch_pitch += (rng.next_f64() - 0.5) * 0.06;
    }
    if blind_indirect {
        launch_yaw += (rng.next_f64() - 0.5) * 0.14;
        launch_pitch += (rng.next_f64() - 0.5) * 0.08;
    }
    let (sin_p, cos_p) = launch_pitch.sin_cos();
    let direction = Vec3::new(launch_yaw.cos() * cos_p, sin_p, launch_yaw.sin() * cos_p);
    let muzzle = dims.barrel_length + 0.4;
    let turret_y = v.position.y + dims.hull_height + dims.turret_height * 0.55;
    let origin = Vec3::new(
        v.position.x + direction.x * muzzle,
        turret_y + direction.y * muzzle,
        v.position.z + direction.z * muzzle,
    );
    let velocity = direction * shell.muzzle_velocity;
    let id = *next_id;
    *next_id += 1;
    let caliber = shell.caliber;
    let projectile = Projectile {
        id,
        shooter_id: v.id.clone(),
        team: v.team,
        ammo_id,
        coax: false,
        origin,
        position: origin,
        velocity,
        drag: shell.drag_coefficient,
        age: 0.0,
    };
    let event = Event::Fire {
        tick,
        shooter_id: v.id.clone(),
        projectile_id: id,
        position: origin.into(),
        direction: direction.into(),
    };
    Some((projectile, event, caliber))
}

fn apply_penetration(modules: &mut BTreeMap<String, Module>, location: &str, spall: f64, rng: &mut Lcg) -> Vec<ModuleDelta> {
    let names: Vec<String> = modules.keys().cloned().collect();
    let mut deltas = Vec::new();
    for name in names {
        let max_health = modules.get(&name).map_or(0.0, |m| m.max_health);
        let amount = if name == location {
            spall * max_health
        } else if rng.next_f64() < spall * 0.35 {
            spall * 0.25 * max_health
        } else {
            continue;
        };
        if amount <= 0.0 {
            continue;
        }
        if let Some(module) = modules.get_mut(&name) {
            deltas.push(module.damage(&name, amount));
        }
    }
    deltas
}

/// İç modül konumu: (derinlik_m, yanal_sapma_m).
fn module_cone_coords(name: &str) -> (f64, f64) {
    match name {
        "driver" => (0.4, 0.25),
        "gunner" | "breech" | "turret_ring" => (1.1, 0.2),
        "loader" | "commander" => (1.25, 0.45),
        "ammo_rack" | "ammo" => (1.4, 0.35),
        "fuel" | "engine" => (2.1, 0.3),
        "transmission" => (0.5, 0.4),
        "tracks" | "track_left" | "track_right" => (0.3, 1.3),
        _ => (1.0, 0.5),
    }
}

fn apply_penetration_with_cone(
    modules: &mut BTreeMap<String, Module>,
    location: &str,
    spall: f64,
    cone: penetration::SpallConeProfile,
    rng: &mut Lcg,
) -> Vec<ModuleDelta> {
    let names: Vec<String> = modules.keys().cloned().collect();
    let mut deltas = Vec::new();
    for name in names {
        let max_health = modules.get(&name).map_or(0.0, |m| m.max_health);
        let amount = if name == location {
            spall * max_health
        } else {
            let (depth_m, lateral_m) = module_cone_coords(&name);
            let weight = penetration::spall_cone_module_weight(cone, depth_m, lateral_m);
            if weight > 0.0 && rng.next_f64() < (spall * 0.55 * weight).clamp(0.05, 0.95) {
                spall * 0.45 * weight * max_health
            } else {
                continue;
            }
        };
        if amount <= 0.0 {
            continue;
        }
        if let Some(module) = modules.get_mut(&name) {
            deltas.push(module.damage(&name, amount));
        }
    }
    deltas
}

/// Basitleştirilmiş yüksek patlayıcı sıçraması (JS sürümüyle birebir değildir; bkz. KNOWN_GAPS).
fn apply_he_splash(modules: &mut BTreeMap<String, Module>, explosive_kg: f64, distance: f64, min_armor: f64) -> Vec<ModuleDelta> {
    if !explosive_kg.is_finite() || explosive_kg <= 0.0 {
        return Vec::new();
    }
    let falloff = (1.0 - distance / 1.5_f64.max(explosive_kg * 6.0)).max(0.0);
    if falloff <= 0.0 {
        return Vec::new();
    }
    let mitigation = (20.0 / 8.0_f64.max(min_armor)).min(1.0);
    let fraction = (explosive_kg * 0.45 * falloff * mitigation).min(0.65);
    if fraction < 0.02 {
        return Vec::new();
    }
    let names: Vec<String> = modules.keys().cloned().collect();
    let mut deltas = Vec::new();
    for name in names {
        if let Some(module) = modules.get_mut(&name) {
            let amount = module.max_health * fraction * 0.45;
            if amount > 0.0 {
                deltas.push(module.damage(&name, amount));
            }
        }
    }
    deltas
}

fn pen_mode(shell: &Ammunition) -> PenMode {
    if shell.penetrator_type == "APFSDS" && shell.length_mm.unwrap_or(0.0) > 0.0 && shell.density_kgm3.unwrap_or(0.0) > 0.0 {
        PenMode::LanzOdermatt
    } else if shell.mass_kg > 0.0 {
        PenMode::DeMarre
    } else {
        PenMode::Normalized
    }
}

fn material_of(shell: &Ammunition) -> Material {
    match shell.material.as_str() {
        "du" => Material::DepletedUranium,
        "steel" => Material::Steel,
        _ => Material::Tungsten,
    }
}

fn plate_name(part: Part, face: Face, hull_down: bool) -> String {
    if hull_down {
        let suffix = match face {
            Face::Rear => "rear",
            Face::Left | Face::Right => "side",
            _ => "front",
        };
        return format!("turret-{suffix}");
    }
    let base = match part {
        Part::Hull => "hull",
        Part::Turret => "turret",
    };
    let suffix = match face {
        Face::Front | Face::Top | Face::Bottom => "front",
        Face::Rear => "rear",
        Face::Left | Face::Right => "side",
    };
    format!("{base}-{suffix}")
}

fn normalize_angle(angle: f64) -> f64 {
    let wrapped = angle.rem_euclid(TAU);
    if wrapped > PI {
        wrapped - TAU
    } else {
        wrapped
    }
}

fn move_angle_toward(current: f64, target: f64, max_delta: f64) -> f64 {
    let diff = normalize_angle(target - current);
    if diff.abs() <= max_delta {
        normalize_angle(target)
    } else {
        normalize_angle(current + max_delta * diff.signum())
    }
}

fn event_visible(event: &Event, viewer: Viewer, visible: &BTreeSet<String>) -> bool {
    let is_team = matches!(viewer, Viewer::Team(_));
    match event {
        Event::Fire { shooter_id, .. } => is_team && visible.contains(shooter_id),
        Event::Impact { shooter_id, target_id, .. } => is_team && (visible.contains(shooter_id) || visible.contains(target_id)),
        Event::TerrainHit { shooter_id, .. } => is_team && visible.contains(shooter_id),
        Event::RecoveryStarted { vehicle_id, .. }
        | Event::Recovered { vehicle_id, .. }
        | Event::CriticalDisabled { vehicle_id, .. }
        | Event::Repaired { vehicle_id, .. }
        | Event::SmokeDeployed { vehicle_id, .. }
        | Event::Extinguished { vehicle_id, .. }
        | Event::DroneLaunched { vehicle_id, .. }
        | Event::Respawn { vehicle_id, .. } => is_team && visible.contains(vehicle_id),
        Event::DroneJammed { jammer_id, .. } => is_team && visible.contains(jammer_id),
        Event::ApsIntercept { target_id, .. } => is_team && visible.contains(target_id),
        Event::CoaxFire { shooter_id, .. } => is_team && visible.contains(shooter_id),
        Event::CookOffStart { vehicle_id, .. } | Event::CookOffDetonate { vehicle_id, .. } => {
            is_team && visible.contains(vehicle_id)
        }
        Event::CounterBatteryPing { team, .. } => matches!(viewer, Viewer::Team(t) if t == *team),
        Event::Ping { team, .. } => matches!(viewer, Viewer::Team(t) if t == *team),
        Event::Kill { .. } | Event::MissionKill { .. } | Event::Capture { .. } | Event::MatchEnd { .. } => true,
    }
}

fn team_code(team: Team) -> u8 {
    match team {
        Team::Allies => 1,
        Team::Axis => 2,
    }
}

fn owner_code(owner: Option<Team>) -> u8 {
    owner.map_or(0, team_code)
}

fn recovery_code(state: Recovery) -> u8 {
    match state {
        Recovery::Operational => 0,
        Recovery::CriticalDisabled => 1,
        Recovery::RecoveryInProgress => 2,
        Recovery::RecoveredDegraded => 3,
        Recovery::Destroyed => 4,
    }
}

fn push_u64(b: &mut Vec<u8>, v: u64) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn push_u32(b: &mut Vec<u8>, v: u32) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn push_i64(b: &mut Vec<u8>, v: i64) {
    b.extend_from_slice(&v.to_le_bytes());
}

fn push_f64(b: &mut Vec<u8>, v: f64) {
    b.extend_from_slice(&v.to_bits().to_le_bytes());
}

fn push_str(b: &mut Vec<u8>, s: &str) {
    push_u64(b, s.len() as u64);
    b.extend_from_slice(s.as_bytes());
}

fn push_opt_f64(b: &mut Vec<u8>, v: Option<f64>) {
    match v {
        Some(x) => {
            b.push(1);
            push_f64(b, x);
        }
        None => b.push(0),
    }
}

fn push_opt_u64(b: &mut Vec<u8>, v: Option<u64>) {
    match v {
        Some(x) => {
            b.push(1);
            push_u64(b, x);
        }
        None => b.push(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use content::{Obstacle, Point3};

    fn catalog() -> Catalog {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        Catalog::load_dir(&root).expect("data/ yüklenebilmeli")
    }

    /// Engelsiz, ele geçirme noktasız test haritası.
    fn flat_catalog() -> Catalog {
        let mut c = catalog();
        let mut map = c.maps["map-test-range"].clone();
        map.obstacles.clear();
        map.capture_points.clear();
        c.maps.insert("map-flat".to_string(), map);
        c
    }

    fn new_sim(c: &Catalog, map: &str) -> MatchSim {
        MatchSim::new(c, map, SimConfig::default()).expect("sim kurulabilmeli")
    }

    fn place(sim: &mut MatchSim, id: &str, x: f64, z: f64) {
        let v = sim.vehicles.get_mut(id).expect("araç var");
        v.position = Vec3::new(x, 0.0, z);
        v.yaw = 0.0;
        v.turret_yaw = 0.0;
        v.gun_pitch = 0.0;
        v.spawn_protection = 0.0;
        v.spawn_origin = v.position;
        v.afk_anchor = v.position;
    }

    #[test]
    fn spectator_snapshot_contains_no_vehicles() {
        let mut sim = new_sim(&flat_catalog(), "map-flat");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.spawn_vehicle("x1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default()).expect("x1");
        sim.step();
        let snap = sim.snapshot(Viewer::Spectator);
        assert!(snap.vehicles.is_empty());
        assert!(snap.projectiles.is_empty());
    }

    #[test]
    fn hidden_enemy_fire_is_not_leaked_to_allies() {
        let mut c = flat_catalog();
        let mut map = c.maps["map-flat"].clone();
        map.obstacles.push(Obstacle {
            id: "wall".into(),
            kind: "wall".into(),
            position: Point3 { x: 0.0, y: 0.0, z: 0.0 },
            size: Point3 { x: 4.0, y: 6.0, z: 400.0 },
        });
        c.maps.insert("map-walled".to_string(), map);
        let mut sim = new_sim(&c, "map-walled");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.spawn_vehicle("x1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default()).expect("x1");
        place(&mut sim, "a1", -100.0, 0.0);
        place(&mut sim, "x1", 100.0, 0.0);
        sim.vehicles.get_mut("x1").expect("x1").turret_yaw = PI;
        sim.set_control("x1", Control { fire: true, ..Control::default() }).expect("kontrol");
        let events = sim.step();
        assert!(events.iter().any(|e| matches!(e, Event::Fire { shooter_id, .. } if shooter_id == "x1")));
        let view = sim.snapshot(Viewer::Team(Team::Allies));
        assert!(!view.vehicles.iter().any(|v| v.id == "x1"), "gizli düşman araç listesinde olmamalı");
        assert!(!view.projectiles.iter().any(|p| p.shooter_id == "x1"), "gizli düşman mermisi sızmamalı");
        assert!(!view.events.iter().any(|e| matches!(e, Event::Fire { shooter_id, .. } if shooter_id == "x1")), "ateş olayı sızmamalı");
    }

    #[test]
    fn friendly_projectiles_pass_through_allies() {
        let mut sim = new_sim(&flat_catalog(), "map-flat");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.spawn_vehicle("a2", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a2");
        place(&mut sim, "a1", -100.0, 0.0);
        place(&mut sim, "a2", -60.0, 0.0);
        sim.set_control("a1", Control { fire: true, aim_yaw: Some(0.0), aim_pitch: Some(0.0), ..Control::default() }).expect("kontrol");
        let mut events = Vec::new();
        for _ in 0..10 {
            events.extend(sim.step());
        }
        assert!(events.iter().any(|e| matches!(e, Event::Fire { .. })), "ateş olayı bekleniyor");
        assert!(!events.iter().any(|e| matches!(e, Event::Impact { .. })), "dost araca isabet olmamalı");
        assert_eq!(sim.vehicle("a2").expect("a2").stats.hits, 0);
    }

    #[test]
    fn state_digest_commits_to_module_health() {
        let c = flat_catalog();
        let mut a = new_sim(&c, "map-flat");
        let mut b = new_sim(&c, "map-flat");
        for sim in [&mut a, &mut b] {
            sim.spawn_vehicle("x1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default()).expect("x1");
        }
        assert_eq!(a.state_digest(), b.state_digest(), "aynı başlangıç aynı özet üretmeli");
        b.vehicles.get_mut("x1").expect("x1").modules.get_mut("engine").expect("motor").health = 10.0;
        assert_ne!(a.state_digest(), b.state_digest(), "modül sağlığı özete girmeli");
    }

    #[test]
    fn squad_and_camo_survive_match_reset() {
        let mut sim = new_sim(&flat_catalog(), "map-flat");
        let options = SpawnOptions {
            squad_id: Some("ALPHA".into()),
            camo_hex: Some("#336699".into()),
            player_name: Some("Komutan".into()),
            is_bot: false,
        };
        sim.spawn_vehicle("p1", "vehicle-medium-tank-m4", Team::Allies, options).expect("p1");
        sim.reset_match();
        let v = sim.vehicle("p1").expect("p1");
        assert_eq!(v.squad_id.as_deref(), Some("ALPHA"));
        assert_eq!(v.camo_hex.as_deref(), Some("#336699"));
        assert_eq!(v.display_name, "Komutan");
    }

    #[test]
    fn critical_failure_expires_into_destruction() {
        let mut sim = new_sim(&flat_catalog(), "map-flat");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        {
            let v = sim.vehicles.get_mut("a1").expect("a1");
            for name in ["engine", "transmission"] {
                let m = v.modules.get_mut(name).expect("modül");
                m.health = 0.0;
                m.refresh();
            }
            assert_eq!(evaluate_recovery(v), Some(Recovery::CriticalDisabled));
        }
        let mut events = Vec::new();
        for _ in 0..(26 * 30) {
            events.extend(sim.step());
        }
        assert!(!sim.vehicle("a1").expect("a1").alive, "25 s sonunda araç imha edilmeli");
        assert!(events.iter().any(|e| matches!(e, Event::Kill { .. })));
    }

    #[test]
    fn ally_assist_shortens_recovery_and_caps_speed() {
        let mut sim = new_sim(&flat_catalog(), "map-flat");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.spawn_vehicle("a2", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a2");
        place(&mut sim, "a1", -100.0, 0.0);
        place(&mut sim, "a2", -95.0, 0.0);
        {
            let v = sim.vehicles.get_mut("a1").expect("a1");
            for name in ["engine", "transmission"] {
                let m = v.modules.get_mut(name).expect("modül");
                m.health = 0.0;
                m.refresh();
            }
            evaluate_recovery(v);
        }
        sim.set_control("a1", Control { recover: true, ..Control::default() }).expect("kontrol");
        let mut events = sim.step();
        assert!(events.iter().any(|e| matches!(e, Event::RecoveryStarted { ally_assisted: true, .. })));
        for _ in 0..(13 * 30) {
            events.extend(sim.step());
        }
        let v = sim.vehicle("a1").expect("a1");
        assert_eq!(v.recovery, Recovery::RecoveredDegraded);
        assert!(modifiers(v).speed_factor <= rules::DEGRADED_SPEED_CAP + 1e-12);
    }

    #[test]
    fn controls_are_sanitized() {
        let mut sim = new_sim(&flat_catalog(), "map-flat");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.set_control(
            "a1",
            Control {
                throttle: f64::NAN,
                steer: 5.0,
                aim_yaw: Some(f64::INFINITY),
                ..Control::default()
            },
        )
        .expect("kontrol");
        let c = sim.controls.get("a1").expect("kontrol kaydı");
        assert_eq!(c.throttle, 0.0);
        assert_eq!(c.steer, 1.0);
        assert_eq!(c.aim_yaw, None);
    }

    #[test]
    fn vehicle_without_br_exposes_none_instead_of_a_silent_default() {
        let mut sim_catalog = catalog();
        if let Some(m4) = sim_catalog.vehicles.get_mut("vehicle-medium-tank-m4") {
            m4.br = None;
        }
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        assert_eq!(sim.vehicle("a1").expect("a1").br_tenths, None);
    }

    #[test]
    fn repair_requires_kit_and_waits_for_hit_cooldown() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        {
            let v = sim.vehicles.get_mut("a1").expect("a1");
            v.repair_cooldown_timer = 2.0;
            v.repair_kits = 1;
            if let Some(m) = v.modules.get_mut("engine") {
                m.health = m.max_health * 0.5;
                m.refresh();
            }
        }
        sim.set_control("a1", Control { repair: true, ..Control::default() }).expect("kontrol");
        for _ in 0..30 {
            sim.step();
        }
        // Cooldown bitmeden onarım ilerlememeli ve kit tüketilmemeli.
        let mid = sim.vehicle("a1").expect("a1");
        assert_eq!(mid.repair_kits, 1);
        assert_eq!(mid.repair_progress, 0.0);

        // Cooldown bittikten sonra 4 saniyede 1 kit tüketip onarmalı.
        for _ in 0..160 {
            sim.step();
        }
        let after = sim.vehicle("a1").expect("a1");
        assert_eq!(after.repair_kits, 0);
        assert!(after.modules.get("engine").expect("engine").health > after.modules.get("engine").expect("engine").max_health * 0.5);
    }

    #[test]
    fn select_respawn_template_updates_vehicle_on_respawn() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        assert_eq!(
            sim.set_respawn_template("a1", "no-such-vehicle"),
            Err(SimError::UnknownTemplate("no-such-vehicle".to_string()))
        );
        assert_eq!(
            sim.set_respawn_template("no-such-player", "vehicle-heavy-tank-tiger"),
            Err(SimError::UnknownVehicle("no-such-player".to_string()))
        );
        sim.set_respawn_template("a1", "vehicle-heavy-tank-tiger")
            .expect("geçerli şablon atanmalı");
        {
            let v = sim.vehicles.get_mut("a1").expect("a1");
            v.alive = false;
            v.respawn_timer = 0.01;
        }
        let events = sim.step();
        assert!(events.iter().any(|e| matches!(e, Event::Respawn { vehicle_id, .. } if vehicle_id == "a1")));
        let respawned = sim.vehicle("a1").expect("a1");
        assert!(respawned.alive);
        assert_eq!(respawned.template_id, "vehicle-heavy-tank-tiger");
        assert_eq!(respawned.pending_respawn_template, None);
    }

    #[test]
    fn b106_input_seq_is_monotonic_and_hidden_from_enemies() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.spawn_vehicle("x1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default()).expect("x1");
        sim.set_control("a1", Control { input_seq: Some(5), ..Control::default() }).expect("seq 5");
        sim.set_control("a1", Control { input_seq: Some(3), ..Control::default() }).expect("eski seq 3");
        let own_snap = sim.snapshot(Viewer::Team(Team::Allies));
        let enemy_snap = sim.snapshot(Viewer::Team(Team::Axis));
        let own_v = own_snap.vehicles.iter().find(|v| v.id == "a1").expect("a1");
        assert_eq!(own_v.last_input_seq, 5);
        if let Some(leaked) = enemy_snap.vehicles.iter().find(|v| v.id == "a1") {
            assert_eq!(leaked.last_input_seq, 0);
        }
    }

    #[test]
    fn b107_lag_comp_rewinds_pose_within_200ms_cap() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.set_control("a1", Control { throttle: 1.0, ..Control::default() }).expect("ileri");
        for _ in 0..8 {
            sim.step();
        }
        let now_pos = sim.vehicle("a1").expect("a1").position;
        let (rewound_100, _) = sim.rewind_vehicle_pose("a1", 100.0).expect("100ms");
        let (rewound_999, _) = sim.rewind_vehicle_pose("a1", 999.0).expect("200ms cap");
        let (rewound_200, _) = sim.rewind_vehicle_pose("a1", 200.0).expect("200ms");
        assert!(rewound_100.x <= now_pos.x || rewound_100.z != now_pos.z);
        assert_eq!(rewound_999, rewound_200, "200 ms üstü geri sarma sınırlandırılmalı");
    }

    #[test]
    fn b108_crew_auto_heals_after_45s_without_damage() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        {
            let v = sim.vehicles.get_mut("a1").expect("a1");
            if let Some(crew) = v.modules.get_mut("crew") {
                crew.health = 0.0;
                crew.refresh();
                assert_eq!(crew.state, DamageState::Destroyed);
            }
        }
        for _ in 0..(46 * 30) {
            sim.step();
        }
        let crew = sim.vehicle("a1").expect("a1").modules.get("crew").expect("crew");
        assert_ne!(crew.state, DamageState::Destroyed);
        assert!(crew.health > 0.0);
    }

    #[test]
    fn b109_hit_marker_visible_to_team_only_for_8s() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.spawn_vehicle("x1", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default()).expect("x1");
        place(&mut sim, "a1", -20.0, 0.0);
        place(&mut sim, "x1", 20.0, 0.0);
        {
            let v = sim.vehicles.get_mut("x1").expect("x1");
            v.spawn_protection = 0.0;
        }
        sim.set_control("a1", Control { aim_yaw: Some(0.0), aim_pitch: Some(0.0), fire: true, ..Control::default() }).expect("fire");
        for _ in 0..10 {
            sim.step();
        }
        let allies_snap = sim.snapshot(Viewer::Team(Team::Allies));
        let axis_snap = sim.snapshot(Viewer::Team(Team::Axis));
        assert!(!allies_snap.hit_markers.is_empty(), "ateş eden takım isabet işaretçisini görmeli");
        assert!(axis_snap.hit_markers.is_empty(), "düşman takıma isabet işaretçisi sızmamalı");

        sim.set_control("a1", Control::default()).expect("stop fire");
        for _ in 0..(9 * 30) {
            sim.step();
        }
        let after = sim.snapshot(Viewer::Team(Team::Allies));
        assert!(after.hit_markers.is_empty(), "8 saniye sonra işaretçi silinmeli");
    }

    #[test]
    fn a2_leopard2a6_dm53_penetrates_tiger_and_emits_team_hit_marker() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("leo", "vehicle-mbt-leopard2a6", Team::Allies, SpawnOptions::default()).expect("leo");
        sim.spawn_vehicle("tiger", "vehicle-heavy-tank-tiger", Team::Axis, SpawnOptions::default()).expect("tiger");
        place(&mut sim, "leo", -25.0, 0.0);
        place(&mut sim, "tiger", 25.0, 0.0);
        if let Some(v) = sim.vehicles.get_mut("tiger") {
            v.spawn_protection = 0.0;
        }
        sim.set_control("leo", Control { aim_yaw: Some(0.0), aim_pitch: Some(0.0), fire: true, ..Control::default() }).expect("fire");
        let mut penetrated = false;
        for _ in 0..15 {
            let evs = sim.step();
            if evs.iter().any(|e| matches!(e, Event::Impact { penetrated: true, .. })) {
                penetrated = true;
                break;
            }
        }
        assert!(penetrated, "DM53 atışı Tiger gövdesini delmeli");
        let allies_snap = sim.snapshot(Viewer::Team(Team::Allies));
        let axis_snap = sim.snapshot(Viewer::Team(Team::Axis));
        assert!(!allies_snap.hit_markers.is_empty(), "Müttefik takım isabet işaretçisini görmeli");
        assert!(axis_snap.hit_markers.is_empty(), "Düşman takıma işaretçi sızmamalı");
    }

    #[test]
    fn b110_game_mode_presets_apply_distinct_speed_reload_and_hud_flags() {
        assert_eq!(GameModePreset::Arcade.speed_multiplier(), 1.25);
        assert_eq!(GameModePreset::Arcade.reload_multiplier(), 0.85);
        assert!(GameModePreset::Realistic.hud_assists());
        assert!(!GameModePreset::Simulator.hud_assists());

        let sim_catalog = catalog();
        let cfg = SimConfig { mode_preset: GameModePreset::Simulator, ..SimConfig::default() };
        let sim = MatchSim::new(&sim_catalog, "map-test-range", cfg).expect("sim");
        let snap = sim.snapshot(Viewer::Spectator);
        assert_eq!(snap.mode_preset, "simulator");
        assert!(!snap.hud_assists);
    }

    #[test]
    fn b112_spall_cone_and_fuse_delay_vary_by_ammo_kind() {
        let apfsds = penetration::spall_cone_for_shell("APFSDS", 0.0);
        let aphe = penetration::spall_cone_for_shell("APHE", 0.15);
        assert!(aphe.half_angle_deg > apfsds.half_angle_deg);
        assert!(aphe.fuse_delay_m > apfsds.fuse_delay_m);
        // Sığ modül APHE fuze mesafesi öncesinde düşük/sıfır ağırlık alırken iç modül etkilenir.
        assert_eq!(penetration::spall_cone_module_weight(aphe, 0.1, 0.1), 0.0);
        assert!(penetration::spall_cone_module_weight(aphe, 1.1, 0.2) > 0.0);
        // Geniş açı dışı modül (paletler) APFSDS konisi dışında kalır.
        assert_eq!(penetration::spall_cone_module_weight(apfsds, 0.3, 1.3), 0.0);
    }

    #[test]
    fn b112_spall_cone_flag_can_be_disabled() {
        let sim_catalog = catalog();
        let cfg = SimConfig {
            spall_cone_enabled: false,
            ..SimConfig::default()
        };
        let mut sim = MatchSim::new(&sim_catalog, "map-test-range", cfg).expect("sim");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim.step();
        assert_eq!(sim.verify_replay(), Ok(1));
    }

    #[test]
    fn b116_replay_v1_v2_roundtrip_and_resim_state_digest_matches() {
        let sim_catalog = catalog();
        let cfg = SimConfig {
            seed: 4242,
            ..SimConfig::default()
        };
        let mut sim1 = MatchSim::new(&sim_catalog, "map-test-range", cfg.clone()).expect("sim1");
        sim1.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim1.spawn_vehicle("b1", "vehicle-medium-tank-m4", Team::Axis, SpawnOptions::default()).expect("b1");

        let mut inputs = Vec::new();
        for t in 0..20 {
            let ctrl = Control {
                throttle: if t < 10 { 1.0 } else { 0.5 },
                steer: if t % 2 == 0 { 0.2 } else { -0.1 },
                input_seq: Some((t + 1) as u64),
                ..Control::default()
            };
            sim1.set_control("a1", ctrl.clone()).expect("ctrl");
            inputs.push(ctrl);
            sim1.step();
        }
        let archive = sim1.export_replay_archive();
        assert_eq!(archive.version, crate::replay::REPLAY_FORMAT_VERSION);
        let encoded = archive.encode_text();
        let decoded = crate::replay::ReplayArchive::decode_text(&encoded).expect("decode v2");
        assert_eq!(decoded.version, 2);
        assert_eq!(decoded.final_digest, sim1.state_digest());
        assert!(crate::replay::ReplayLog::from_archive(&decoded, 3600).is_ok());

        // Geriye dönük v1 (version= satırı olmayan) arşiv de okunabilmeli.
        let v1_text: String = encoded
            .lines()
            .filter(|l| !l.starts_with("version="))
            .collect::<Vec<_>>()
            .join("\n");
        let decoded_v1 = crate::replay::ReplayArchive::decode_text(&v1_text).expect("decode v1");
        assert_eq!(decoded_v1.version, crate::replay::LEGACY_REPLAY_FORMAT_VERSION);
        assert_eq!(decoded_v1.entries.len(), archive.entries.len());

        // Aynı tohum ve girdilerle yeniden simülasyon state_digest eşleşmesini doğrular.
        let mut sim2 = MatchSim::new(&sim_catalog, "map-test-range", cfg).expect("sim2");
        sim2.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        sim2.spawn_vehicle("b1", "vehicle-medium-tank-m4", Team::Axis, SpawnOptions::default()).expect("b1");
        for ctrl in inputs {
            sim2.set_control("a1", ctrl).expect("ctrl2");
            sim2.step();
        }
        assert_eq!(sim1.state_digest(), sim2.state_digest());
        assert_eq!(sim1.replay_head(), sim2.replay_head());
    }

    #[test]
    fn b133_blowout_panels_vent_cookoff_and_keep_vehicle_alive() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("mbt1", "vehicle-mbt-m1a2-abrams", Team::Allies, SpawnOptions::default()).expect("mbt1");
        {
            let v = sim.vehicles.get_mut("mbt1").expect("mbt1");
            v.cook_off_timer = 0.01;
        }
        let events = sim.step();
        assert!(events.iter().any(|e| matches!(e, Event::CookOffDetonate { vehicle_id, .. } if vehicle_id == "mbt1")));
        let v = sim.vehicle("mbt1").expect("mbt1");
        assert!(v.alive, "ventilasyon paneli olan MBT mühimmat yangınından sağ çıkmalı");
        assert!(v.reload_timer >= 7.5);
    }

    #[test]
    fn b134_camo_reduces_detection_range_when_enabled() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.set_weather(WeatherPreset::HeavyFog);
        sim.spawn_vehicle("spotter", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("spotter");
        sim.spawn_vehicle(
            "camo-enemy",
            "vehicle-medium-tank-m4",
            Team::Axis,
            SpawnOptions { camo_hex: Some("#2f4f2f".into()), ..SpawnOptions::default() },
        )
        .expect("enemy");
        {
            // HeavyFog görünürlük 260 m; %80 kamuflaj çarpanı = 208 m. 230 m mesafede gizli kalmalı.
            sim.vehicles.get_mut("spotter").expect("s").position = Vec3::new(0.0, 0.0, -180.0);
            sim.vehicles.get_mut("camo-enemy").expect("e").position = Vec3::new(230.0, 0.0, -180.0);
        }
        let snap_hidden = sim.snapshot(Viewer::Team(Team::Allies));
        assert!(snap_hidden.vehicles.iter().all(|v| v.id != "camo-enemy"), "230m'deki kamuflajlı düşman gizli kalmalı");

        sim.vehicles.get_mut("camo-enemy").expect("e").position = Vec3::new(180.0, 0.0, -180.0);
        let snap_seen = sim.snapshot(Viewer::Team(Team::Allies));
        assert!(snap_seen.vehicles.iter().any(|v| v.id == "camo-enemy"), "180m'deki düşman görünmeli");
    }

    #[test]
    fn b135_rangefinder_module_extends_measurement_range_for_lrf_vehicles() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("mbt", "vehicle-mbt-m1a2-abrams", Team::Allies, SpawnOptions::default()).expect("mbt");
        sim.spawn_vehicle("wwii", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("wwii");
        sim.vehicles.get_mut("mbt").expect("mbt").position = Vec3::new(0.0, 0.0, 0.0);
        sim.vehicles.get_mut("wwii").expect("wwii").position = Vec3::new(0.0, 0.0, 0.0);

        let far_target = Vec3::new(1500.0, 0.0, 0.0);
        assert!(sim.measure_range_m("mbt", far_target).is_some(), "LRF 1500m ölçebilmeli");
        assert!(sim.measure_range_m("wwii", far_target).is_none(), "optik menzil bulucu 800m üzerini ölçememeli");
    }

    #[test]
    fn b136_crew_replacement_restores_critical_crew_after_delay() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        {
            let v = sim.vehicles.get_mut("a1").expect("a1");
            if let Some(d) = v.modules.get_mut("crew") {
                d.damage("crew", d.max_health + 50.0);
            }
            assert_eq!(v.modules.get("crew").map(|m| m.state), Some(DamageState::Destroyed));
        }
        for _ in 0..(21 * 30) {
            sim.step();
        }
        let v = sim.vehicle("a1").expect("a1");
        assert_ne!(v.modules.get("crew").map(|m| m.state), Some(DamageState::Destroyed));
        assert_eq!(v.crew_replacement_charges, 0);
    }

    #[test]
    fn b141_stationary_vehicle_in_friendly_cap_zone_resupplies_and_reloads_faster() {
        let sim_catalog = catalog();
        let mut sim = new_sim(&sim_catalog, "map-test-range");
        sim.spawn_vehicle("a1", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("a1");
        let cap_pos = sim.captures[0].position;
        sim.captures[0].progress = 1.0;
        sim.captures[0].owner = Some(Team::Allies);
        {
            let v = sim.vehicles.get_mut("a1").expect("a1");
            v.position = cap_pos;
            v.speed = 0.0;
            v.reload_timer = 3.0;
            v.repair_kits = 1;
        }
        // 1 saniye (30 tik): normalde 1.0 sn azalır, dost bölgede dururken 1.5 sn azalır -> <= 1.55
        for _ in 0..30 {
            sim.step();
        }
        let v = sim.vehicle("a1").expect("a1");
        assert!(v.reload_timer <= 1.55, "dost bölgede dururken yükleme hızlanmalı: {}", v.reload_timer);
        for _ in 0..(9 * 30) {
            sim.step();
        }
        let v_after = sim.vehicle("a1").expect("a1");
        assert!(v_after.repair_kits >= 2, "dost bölgede dururken tamir kiti yenilenmeli");
    }

    #[test]
    fn b138_training_range_tutorial_flow_completes() {
        let sim_catalog = catalog();
        let cfg = SimConfig::training_range_preset();
        let mut sim = MatchSim::new(&sim_catalog, "map-test-range", cfg).expect("poligon");
        sim.spawn_vehicle("cadet", "vehicle-medium-tank-m4", Team::Allies, SpawnOptions::default()).expect("cadet");
        sim.spawn_vehicle("target", "vehicle-medium-tank-m4", Team::Axis, SpawnOptions::default()).expect("target");
        sim.vehicles.get_mut("cadet").expect("c").position = Vec3::new(0.0, 0.0, -180.0);
        sim.vehicles.get_mut("target").expect("t").position = Vec3::new(60.0, 0.0, -180.0);
        sim.vehicles.get_mut("target").expect("t").spawn_protection = 0.0;

        sim.set_control("cadet", Control { throttle: 0.5, aim_yaw: Some(0.0), aim_pitch: Some(0.0), fire: true, ..Control::default() }).expect("fire");
        for _ in 0..12 {
            sim.step();
        }
        let snap = sim.snapshot(Viewer::Team(Team::Allies));
        assert!(!snap.hit_markers.is_empty(), "öğretici atışında isabet işaretçisi oluşmalı");
        assert!(sim.verify_replay().is_ok());
    }
}
