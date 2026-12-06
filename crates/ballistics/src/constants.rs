//! Anayasa'dan türetilen sabitler. Değer değişikliği RFC gerektirir (bkz. AGENTS.md).

/// Yerçekimi ivmesi (m/s²).
pub const GRAVITY: f64 = 9.80665;
/// Aşırı kalibre eşiği: D ≥ K · t ise zırh etkisiz sayılır (Anayasa §3.1).
pub const ARMOR_BREACH_K: f64 = 7.0;
/// Eğim ölçeği tavanı (Anayasa §3.1).
pub const MAX_ARMOR_EFFECTIVE_SCALE: f64 = 20.0;
/// De Marre kalibrasyon sabiti K (Anayasa §3.1).
pub const DE_MARRE_K: f64 = 2000.0;
/// Hedef çelik yoğunluğu (kg/m³).
pub const TARGET_STEEL_DENSITY: f64 = 7850.0;
/// Standart ortamda ses hızı (m/s, 20 °C).
pub const SPEED_OF_SOUND: f64 = 343.0;
/// Sekme olasılığının başladığı açı (derece).
pub const RICOCHET_START_DEG: f64 = 70.0;
/// Sekme olasılığının 0'dan üst sınıra çıktığı açı aralığı (derece).
pub const RICOCHET_SPAN_DEG: f64 = 19.0;
/// Sekme olasılığı üst sınırı.
pub const RICOCHET_MAX: f64 = 0.95;
/// Şarapnel oranı alt sınırı.
pub const SPALL_MIN: f64 = 0.08;
/// Şarapnel oranı üst sınırı.
pub const SPALL_MAX: f64 = 0.9;
/// Şarapnel kazanç katsayısı.
pub const SPALL_GAIN: f64 = 0.45;
/// Uçuş entegrasyonu zaman adımı (s).
pub const FLIGHT_DT: f64 = 0.01;
/// Uçuş entegrasyonu üst adım sayısı (20 s).
pub const FLIGHT_MAX_STEPS: usize = 2000;
/// Görüş konisi kosinüs eşiği (±69.5°).
pub const VIEW_CONE_COS: f64 = 0.35;
