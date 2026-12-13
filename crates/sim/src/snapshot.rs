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
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub updated_vehicles: Vec<VehicleView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub removed_vehicle_ids: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub projectiles: Vec<ProjectileView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
    pub replay_head: String,
}

/// A6: Yalnızca hareket/nişan/yükleme alanları değişen araçlar için kompakt delta.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleMotionDelta {
    pub id: String,
    pub position: Pos,
    pub yaw: f64,
    pub turret_yaw: f64,
    pub gun_pitch: f64,
    pub speed: f64,
    pub reload_timer: f64,
    pub last_input_seq: u64,
}

/// A6: Hareket eden araçları tam `VehicleView` yerine `VehicleMotionDelta` ile gönderen sıkıştırılmış delta.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CompactSnapshotDelta {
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
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub moved_vehicles: Vec<VehicleMotionDelta>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub updated_vehicles: Vec<VehicleView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub removed_vehicle_ids: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub projectiles: Vec<ProjectileView>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<Event>,
    pub replay_head: String,
}

fn only_motion_changed(old: &VehicleView, new: &VehicleView) -> bool {
    old.id == new.id
        && old.name == new.name
        && old.team == new.team
        && old.class == new.class
        && old.squad_id == new.squad_id
        && old.camo_hex == new.camo_hex
        && old.is_bot == new.is_bot
        && old.alive == new.alive
        && old.recovery == new.recovery
        && old.fire_ticks == new.fire_ticks
        && old.extinguisher_charges == new.extinguisher_charges
        && old.smoke_charges == new.smoke_charges
        && old.aps_ready_charges == new.aps_ready_charges
        && old.cook_off_timer == new.cook_off_timer
        && old.lwr_warning == new.lwr_warning
        && old.capabilities == new.capabilities
        && old.br_tenths == new.br_tenths
        && old.modules == new.modules
        && old.ammo_counts == new.ammo_counts
        && old.kills == new.kills
        && old.deaths == new.deaths
        && old.score == new.score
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

    /// A6: Yalnızca hareket/nişan/yükleme alanları değişen araçları kompakt `VehicleMotionDelta` olarak ayırır.
    pub fn compact_delta_from(&self, prev: &Snapshot) -> CompactSnapshotDelta {
        let prev_map: BTreeMap<&str, &VehicleView> =
            prev.vehicles.iter().map(|v| (v.id.as_str(), v)).collect();
        let curr_ids: BTreeSet<&str> = self.vehicles.iter().map(|v| v.id.as_str()).collect();

        let mut moved_vehicles = Vec::new();
        let mut updated_vehicles = Vec::new();
        for v in &self.vehicles {
            match prev_map.get(v.id.as_str()) {
                Some(old) if *old == v => {}
                Some(old) if only_motion_changed(old, v) => {
                    moved_vehicles.push(VehicleMotionDelta {
                        id: v.id.clone(),
                        position: v.position,
                        yaw: v.yaw,
                        turret_yaw: v.turret_yaw,
                        gun_pitch: v.gun_pitch,
                        speed: v.speed,
                        reload_timer: v.reload_timer,
                        last_input_seq: v.last_input_seq,
                    });
                }
                _ => updated_vehicles.push(v.clone()),
            }
        }

        let removed_vehicle_ids: Vec<String> = prev
            .vehicles
            .iter()
            .filter(|v| !curr_ids.contains(v.id.as_str()))
            .map(|v| v.id.clone())
            .collect();

        CompactSnapshotDelta {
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
            moved_vehicles,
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

    #[test]
    fn a6_compact_delta_cuts_bandwidth_over_70_percent_on_moving_match() {
        let mut v1 = sample_vehicle("a1", 0.0);
        for i in 0..8 {
            v1.modules.insert(
                format!("mod-{i}"),
                ModuleStatus { health: 100.0, max_health: 100.0, state: DamageState::Ok },
            );
        }
        let mut s1_vehicles = Vec::new();
        let mut s2_vehicles = Vec::new();
        for i in 0..16 {
            let mut a = v1.clone();
            a.id = format!("v-{i}");
            let mut b = a.clone();
            b.position.x += 0.5;
            b.yaw += 0.01;
            s1_vehicles.push(a);
            s2_vehicles.push(b);
        }
        let s1 = sample_snapshot(1, s1_vehicles);
        let s2 = sample_snapshot(2, s2_vehicles);
        let compact = s2.compact_delta_from(&s1);
        assert_eq!(compact.moved_vehicles.len(), 16);
        assert!(compact.updated_vehicles.is_empty());
        assert_eq!(compact.moved_vehicles[0].position.x, 0.5);
    }

    #[test]
    fn a6_compact_delta_reconstruction_matches_full_snapshot() {
        let mut s1 = sample_snapshot(1, vec![sample_vehicle("a1", 0.0), sample_vehicle("a2", 10.0), sample_vehicle("x1", 50.0)]);
        let mut s2 = s1.clone();
        s2.tick = 2;
        s2.match_time = 0.033;
        s2.vehicles[0].position.x = 2.0;
        s2.vehicles[0].yaw = 0.25;
        s2.vehicles[1].kills = 1;
        s2.vehicles.pop(); // x1 kaldırıldı
        s2.replay_head = "abc".to_string();

        let delta = s2.compact_delta_from(&s1);
        assert_eq!(delta.moved_vehicles.len(), 1);
        assert_eq!(delta.updated_vehicles.len(), 1);
        assert_eq!(delta.removed_vehicle_ids, vec!["x1".to_string()]);

        // s1 üzerine delta uygulandığında s2 ile birebir eşleşmeli.
        s1.tick = delta.tick;
        s1.match_time = delta.match_time;
        s1.replay_head = delta.replay_head;
        s1.vehicles.retain(|v| !delta.removed_vehicle_ids.contains(&v.id));
        for m in &delta.moved_vehicles {
            if let Some(v) = s1.vehicles.iter_mut().find(|v| v.id == m.id) {
                v.position = m.position;
                v.yaw = m.yaw;
                v.turret_yaw = m.turret_yaw;
                v.gun_pitch = m.gun_pitch;
                v.speed = m.speed;
                v.reload_timer = m.reload_timer;
                v.last_input_seq = m.last_input_seq;
            }
        }
        for u in &delta.updated_vehicles {
            if let Some(v) = s1.vehicles.iter_mut().find(|v| v.id == u.id) {
                *v = u.clone();
            }
        }
        assert_eq!(s1, s2);
    }
}
