//! Maç olayları. Görünürlük filtresi `snapshot.rs` içinde uygulanır.
use ballistics::geometry::Vec3;
use content::Team;
use serde::Serialize;

/// Modül durumu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DamageState {
    Ok,
    Damaged,
    Destroyed,
}

/// Dünya konumu (istemciye giden biçim).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Pos {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl From<Vec3> for Pos {
    fn from(v: Vec3) -> Pos {
        Pos { x: v.x, y: v.y, z: v.z }
    }
}

/// Tek bir modülün isabet sonrası değişimi.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ModuleDelta {
    pub module: String,
    pub damage: f64,
    pub health: f64,
    pub state: DamageState,
}

/// Tek tikte üretilen olaylar.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Fire {
        tick: u64,
        shooter_id: String,
        projectile_id: u64,
        position: Pos,
        direction: Pos,
    },
    Impact {
        tick: u64,
        projectile_id: u64,
        shooter_id: String,
        target_id: String,
        hit_location: String,
        ricochet: bool,
        penetrated: bool,
        era_detonated: bool,
        hull_down: bool,
        impact_angle_deg: f64,
        position: Pos,
        modules: Vec<ModuleDelta>,
    },
    TerrainHit {
        tick: u64,
        projectile_id: u64,
        shooter_id: String,
        position: Pos,
    },
    Kill {
        tick: u64,
        killer_id: Option<String>,
        target_id: String,
        weapon: String,
    },
    MissionKill {
        tick: u64,
        shooter_id: String,
        target_id: String,
        module: String,
    },
    Respawn {
        tick: u64,
        vehicle_id: String,
    },
    RecoveryStarted {
        tick: u64,
        vehicle_id: String,
        ally_assisted: bool,
    },
    Recovered {
        tick: u64,
        vehicle_id: String,
    },
    CriticalDisabled {
        tick: u64,
        vehicle_id: String,
    },
    Repaired {
        tick: u64,
        vehicle_id: String,
    },
    Capture {
        tick: u64,
        capture_point_id: String,
        owner: Team,
    },
    SmokeDeployed {
        tick: u64,
        vehicle_id: String,
        position: Pos,
    },
    Extinguished {
        tick: u64,
        vehicle_id: String,
    },
    Ping {
        tick: u64,
        author_id: String,
        team: Team,
        kind: String,
        position: Pos,
    },
    ApsIntercept {
        tick: u64,
        target_id: String,
        projectile_id: u64,
        position: Pos,
    },
    CoaxFire {
        tick: u64,
        shooter_id: String,
        position: Pos,
    },
    DroneLaunched {
        tick: u64,
        vehicle_id: String,
        drone_id: String,
        position: Pos,
    },
    DroneJammed {
        tick: u64,
        drone_id: String,
        jammer_id: String,
    },
    CookOffStart {
        tick: u64,
        vehicle_id: String,
        position: Pos,
    },
    CookOffDetonate {
        tick: u64,
        vehicle_id: String,
        position: Pos,
    },
    CounterBatteryPing {
        tick: u64,
        team: Team,
        shooter_id: String,
        position: Pos,
        cep_radius_m: f64,
    },
    MatchEnd {
        tick: u64,
        winner: Option<Team>,
    },
}

/// Ses olay türü (B-113): her vuruş/olay ayrı varlık anahtarına eşlenir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundCue {
    Penetrate,
    Ricochet,
    ModuleHit,
    Spall,
    HeBlast,
    TerrainHit,
}

impl SoundCue {
    pub fn asset_key(self) -> &'static str {
        match self {
            SoundCue::Penetrate => "sfx_penetrate",
            SoundCue::Ricochet => "sfx_ricochet",
            SoundCue::ModuleHit => "sfx_module",
            SoundCue::Spall => "sfx_spall",
            SoundCue::HeBlast => "sfx_he",
            SoundCue::TerrainHit => "sfx_terrain",
        }
    }
}

/// İsabet sonuçlarına göre deterministik ses olayını döner.
pub fn sound_cue_for_impact(
    penetrated: bool,
    ricochet: bool,
    has_modules: bool,
    is_he: bool,
    is_terrain: bool,
) -> SoundCue {
    if is_terrain {
        SoundCue::TerrainHit
    } else if ricochet {
        SoundCue::Ricochet
    } else if is_he && !penetrated {
        SoundCue::HeBlast
    } else if penetrated && has_modules {
        SoundCue::ModuleHit
    } else if penetrated {
        SoundCue::Spall
    } else {
        SoundCue::Penetrate
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn b113_every_impact_type_maps_to_distinct_sound_asset_key() {
        let cues = [
            sound_cue_for_impact(true, false, false, false, false),
            sound_cue_for_impact(false, true, false, false, false),
            sound_cue_for_impact(true, false, true, false, false),
            sound_cue_for_impact(false, false, false, true, false),
            sound_cue_for_impact(false, false, false, false, true),
            sound_cue_for_impact(false, false, false, false, false),
        ];
        let keys: BTreeSet<&str> = cues.iter().map(|c| c.asset_key()).collect();
        assert_eq!(keys.len(), 6, "her ses olayı benzersiz varlık anahtarına sahip olmalı");
    }
}
