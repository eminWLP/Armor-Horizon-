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
    pub last_input_seq: u64,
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

/// B-109: Takım içi 8 sn görünür, vuruş noktasında sabit isabet işaretleyici.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HitMarkerView {
    pub id: u64,
    pub position: Pos,
    pub ttl: f64,
}

/// Bir takımın gördüğü anlık durum.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub tick: u64,
    pub tick_rate: u32,
    pub match_time: f64,
    pub mode_preset: String,
    pub hud_assists: bool,
    pub finished: bool,
    pub winner: Option<Team>,
    pub tickets: TicketsView,
    pub weather: WeatherView,
    pub smoke_clouds: Vec<SmokeCloudView>,
    pub counter_battery: Vec<CounterBatteryView>,
    pub drones: Vec<DroneView>,
    pub hit_markers: Vec<HitMarkerView>,
    pub capture_points: Vec<CapturePointView>,
    pub vehicles: Vec<VehicleView>,
    pub projectiles: Vec<ProjectileView>,
    pub events: Vec<Event>,
    pub replay_head: String,
}

/// B-104: İki snapshot arasındaki değişimleri taşıyan delta (v2) paketi.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotDelta {
    pub base_tick: u64,
    pub tick: u64,
    pub match_time: f64,
    pub finished: bool,
    pub winner: Option<Team>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tickets: Option<TicketsView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weather: Option<WeatherView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smoke_clouds: Option<Vec<SmokeCloudView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counter_battery: Option<Vec<CounterBatteryView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drones: Option<Vec<DroneView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit_markers: Option<Vec<HitMarkerView>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_points: Option<Vec<CapturePointView>>,
    pub updated_vehicles: Vec<VehicleView>,
    pub removed_vehicle_ids: Vec<String>,
    pub projectiles: Vec<ProjectileView>,
    pub events: Vec<Event>,
    pub replay_head: String,
}

impl Snapshot {
    /// `prev` durumuna göre yalnızca değişen alanları ve araçları üretir.
    pub fn delta_from(&self, prev: &Snapshot) -> SnapshotDelta {
        let prev_map: BTreeMap<&str, &VehicleView> =
            prev.vehicles.iter().map(|v| (v.id.as_str(), v)).collect();
        let curr_ids: BTreeSet<&str> = self.vehicles.iter().map(|v| v.id.as_str()).collect();

        let updated_vehicles: Vec<VehicleView> = self
            .vehicles
            .iter()
            .filter(|v| prev_map.get(v.id.as_str()).map_or(true, |old| *old != *v))
            .cloned()
            .collect();

        let removed_vehicle_ids: Vec<String> = prev
            .vehicles
            .iter()
            .filter(|v| !curr_ids.contains(v.id.as_str()))
            .map(|v| v.id.clone())
            .collect();

        SnapshotDelta {
            base_tick: prev.tick,
            tick: self.tick,
            match_time: self.match_time,
            finished: self.finished,
            winner: self.winner,
            tickets: (self.tickets != prev.tickets).then(|| self.tickets.clone()),
            weather: (self.weather != prev.weather).then(|| self.weather.clone()),
            smoke_clouds: (self.smoke_clouds != prev.smoke_clouds).then(|| self.smoke_clouds.clone()),
            counter_battery: (self.counter_battery != prev.counter_battery).then(|| self.counter_battery.clone()),
            drones: (self.drones != prev.drones).then(|| self.drones.clone()),
            hit_markers: (self.hit_markers != prev.hit_markers).then(|| self.hit_markers.clone()),
            capture_points: (self.capture_points != prev.capture_points).then(|| self.capture_points.clone()),
            updated_vehicles,
            removed_vehicle_ids,
            projectiles: self.projectiles.clone(),
            events: self.events.clone(),
            replay_head: self.replay_head.clone(),
        }
    }
}

use std::collections::BTreeSet;

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_vehicle(id: &str, x: f64) -> VehicleView {
        VehicleView {
            id: id.to_string(),
            name: id.to_string(),
            team: Team::Allies,
            class: "medium-tank".to_string(),
            squad_id: None,
            camo_hex: None,
            is_bot: false,
            alive: true,
            recovery: Recovery::Operational,
            position: Pos { x, y: 0.0, z: 0.0 },
            yaw: 0.0,
            turret_yaw: 0.0,
            gun_pitch: 0.0,
            speed: 0.0,
            reload_timer: 0.0,
            fire_ticks: 0,
            extinguisher_charges: 2,
            smoke_charges: 2,
            aps_ready_charges: 0,
            cook_off_timer: 0.0,
            lwr_warning: false,
            capabilities: Vec::new(),
            br_tenths: Some(37),
            modules: BTreeMap::new(),
            ammo_counts: None,
            kills: 0,
            deaths: 0,
            score: 0,
            last_input_seq: 0,
        }
    }

    fn sample_snapshot(tick: u64, vehicles: Vec<VehicleView>) -> Snapshot {
        Snapshot {
            tick,
            tick_rate: 30,
            match_time: tick as f64 / 30.0,
            mode_preset: "realistic".to_string(),
            hud_assists: true,
            finished: false,
            winner: None,
            tickets: TicketsView { allies: 1000.0, axis: 1000.0 },
            weather: WeatherView {
                preset: "clear".to_string(),
                wind_speed_mps: 2.0,
                wind_bearing_deg: 45.0,
                visibility_m: 2500.0,
                fog_density: 0.0022,
            },
            smoke_clouds: Vec::new(),
            counter_battery: Vec::new(),
            drones: Vec::new(),
            hit_markers: Vec::new(),
            capture_points: Vec::new(),
            vehicles,
            projectiles: Vec::new(),
            events: Vec::new(),
            replay_head: "0".to_string(),
        }
    }

    #[test]
    fn delta_from_omits_unchanged_vehicles_and_marks_removed() {
        let s1 = sample_snapshot(1, vec![sample_vehicle("a1", 0.0), sample_vehicle("x1", 50.0)]);
        let s2 = sample_snapshot(2, vec![sample_vehicle("a1", 1.5)]);
        let delta = s2.delta_from(&s1);
        assert_eq!(delta.base_tick, 1);
        assert_eq!(delta.updated_vehicles.len(), 1);
        assert_eq!(delta.updated_vehicles[0].id, "a1");
        assert_eq!(delta.removed_vehicle_ids, vec!["x1".to_string()]);
        assert!(delta.tickets.is_none());
        assert!(delta.weather.is_none());
        assert!(delta.updated_vehicles.len() < s2.vehicles.len() + 1);
    }
}
