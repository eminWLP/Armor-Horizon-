//! Armor Horizon yetkili maç simülasyonu. Faz 1 kapsamı: docs/MIGRATION.md.
//! Tüm rastgelelik `Lcg` üzerinden gelir; aynı tohum + aynı girdi = aynı durum.
#![deny(unsafe_code)]

pub mod ai;
pub mod event;
pub mod matchmaker;
pub mod progression;
pub mod replay;
pub mod snapshot;
pub mod world;

pub use event::{DamageState, Event, ModuleDelta, Pos};
pub use matchmaker::{EnqueueError, MatchPlan, Matchmaker, QueueEntry};
pub use snapshot::{
    CompactSnapshotDelta, HitMarkerView, SmokeCloudView, Snapshot, SnapshotDelta,
    VehicleMotionDelta, Viewer, WeatherView,
};
pub use world::{
    Control, GameModePreset, LeaderboardEntry, MatchSim, Recovery, SimConfig, SimError, SpawnOptions, VehicleState,
    WeatherPreset,
};

/// Doğrusal eşlemeli deterministik üreteç (JS sürümüyle aynı çarpan ve toplam).
#[derive(Clone, Debug)]
pub struct Lcg {
    state: u32,
}

impl Lcg {
    pub fn new(seed: u32) -> Self {
        Lcg { state: seed }
    }

    /// [0, 1) aralığında sonraki değer.
    pub fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.state) / 4_294_967_296.0
    }
}
