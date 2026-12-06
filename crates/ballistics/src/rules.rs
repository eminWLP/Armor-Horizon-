//! Oyun kuralları (Anayasa §2.1, §2.4): BR çağları, modül hasar çarpanları ve
//! Recovery sabitleri. Değerler veriye taşınana kadar burada sabittir; değişiklik RFC ister.

/// Kritik felç penceresi (s).
pub const CRITICAL_WINDOW_SECONDS: f64 = 25.0;
/// Dost destekli kurtarma süresi (s).
pub const ALLY_ASSIST_SECONDS: f64 = 12.0;
/// Tekil (solo) kurtarma süresi (s).
pub const SOLO_RECOVERY_SECONDS: f64 = 30.0;
/// RECOVERED_DEGRADED hız tavanı (Anayasa §2.1: %70).
pub const DEGRADED_SPEED_CAP: f64 = 0.70;
/// RECOVERED_DEGRADED yükleme çarpanı (Anayasa §2.1: +%35).
pub const DEGRADED_RELOAD_PENALTY: f64 = 1.35;

/// Teknoloji çağı (Anayasa §2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Era {
    Wwii,
    ColdWar,
    Modern,
}

/// BR (ondalık) değerinden çağ. WWII ≤ 4.7, Soğuk Savaş ≤ 8.7, geri kalanı Modern.
pub fn era_for_br(br: f64) -> Era {
    if br <= 4.7 {
        Era::Wwii
    } else if br <= 8.7 {
        Era::ColdWar
    } else {
        Era::Modern
    }
}

/// Onda birlik BR tamsayısından çağ (4.7 → 47).
pub fn era_for_br_tenths(br_tenths: i32) -> Era {
    if br_tenths <= 47 {
        Era::Wwii
    } else if br_tenths <= 87 {
        Era::ColdWar
    } else {
        Era::Modern
    }
}

/// Bekleme süresine göre BR yayılımı (±0.7 ilk 20 s, sonra ±1.0).
pub fn br_spread(waited_seconds: f64) -> f64 {
    if waited_seconds > 20.0 {
        1.0
    } else {
        0.7
    }
}

/// Modül seviyesi.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModuleLevel {
    Ok,
    Damaged,
    Destroyed,
}

impl ModuleLevel {
    /// Kod: 0 = ok, 1 = damaged, 2 = destroyed. Bilinmeyen kod `Ok` kabul edilir.
    pub fn from_code(code: i32) -> ModuleLevel {
        match code {
            1 => ModuleLevel::Damaged,
            2 => ModuleLevel::Destroyed,
            _ => ModuleLevel::Ok,
        }
    }

    /// Daha kötü olan seviye.
    pub fn worst(self, other: ModuleLevel) -> ModuleLevel {
        fn rank(level: ModuleLevel) -> u8 {
            match level {
                ModuleLevel::Ok => 0,
                ModuleLevel::Damaged => 1,
                ModuleLevel::Destroyed => 2,
            }
        }
        if rank(self) >= rank(other) {
            self
        } else {
            other
        }
    }
}

/// Motor/şanzıman/sürücü hasarına göre hız çarpanı.
pub fn speed_factor(engine: ModuleLevel, transmission: ModuleLevel, driver_destroyed: bool, degraded: bool) -> f64 {
    let mut factor = 1.0_f64;
    factor *= match engine {
        ModuleLevel::Destroyed => 0.15,
        ModuleLevel::Damaged => 0.68,
        ModuleLevel::Ok => 1.0,
    };
    factor *= match transmission {
        ModuleLevel::Destroyed => 0.4,
        ModuleLevel::Damaged => 0.78,
        ModuleLevel::Ok => 1.0,
    };
    if driver_destroyed {
        factor *= 0.45;
    }
    if degraded {
        factor = factor.min(DEGRADED_SPEED_CAP);
    }
    factor
}

/// Kule dönüş hızı çarpanı.
pub fn traverse_factor(turret_side: ModuleLevel, gunner_destroyed: bool) -> f64 {
    let mut factor = 1.0_f64;
    factor *= match turret_side {
        ModuleLevel::Destroyed => 0.25,
        ModuleLevel::Damaged => 0.65,
        ModuleLevel::Ok => 1.0,
    };
    if gunner_destroyed {
        factor *= 0.35;
    }
    factor
}

/// Yükleme süresi çarpanı. RECOVERED_DEGRADED durumunda +%35 uygulanır.
pub fn reload_factor(breech_or_front: ModuleLevel, loader_penalty: bool, degraded: bool) -> f64 {
    let mut factor = 1.0_f64;
    factor *= match breech_or_front {
        ModuleLevel::Destroyed => 2.2,
        ModuleLevel::Damaged => 1.35,
        ModuleLevel::Ok => 1.0,
    };
    if loader_penalty {
        factor *= 1.65;
    }
    if degraded {
        factor *= DEGRADED_RELOAD_PENALTY;
    }
    factor
}
