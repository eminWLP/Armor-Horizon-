//! Kazanımla ilerleme: kredi, XP ve araştırma ağacı (B-131).
//! Ücretli öğe veya hızlandırma yoktur (`paid_items_allowed = false`).
use std::collections::BTreeSet;

use ballistics::rules::Era;

/// İlerleme yapılandırması (`VARSAYILAN+BAYRAK`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressionConfig {
    pub enabled: bool,
    pub credit_per_damage: u64,
    pub xp_per_kill: u64,
    pub paid_items_allowed: bool,
}

impl Default for ProgressionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            credit_per_damage: 2,
            xp_per_kill: 250,
            paid_items_allowed: false,
        }
    }
}

/// Araştırma ağacı düğümü.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TechNode {
    pub id: &'static str,
    pub era: Era,
    pub prereq: Option<&'static str>,
    pub xp_cost: u64,
    pub credit_cost: u64,
}

/// Sabit kazanım tabanlı araştırma ağacı.
pub const TECH_TREE: &[TechNode] = &[
    TechNode {
        id: "vehicle-medium-tank-m4",
        era: Era::Wwii,
        prereq: None,
        xp_cost: 0,
        credit_cost: 0,
    },
    TechNode {
        id: "vehicle-heavy-tank-tiger",
        era: Era::Wwii,
        prereq: Some("vehicle-medium-tank-m4"),
        xp_cost: 500,
        credit_cost: 1200,
    },
    TechNode {
        id: "vehicle-mbt-m60a1",
        era: Era::ColdWar,
        prereq: Some("vehicle-heavy-tank-tiger"),
        xp_cost: 1500,
        credit_cost: 3500,
    },
    TechNode {
        id: "vehicle-mbt-m1a2-abrams",
        era: Era::Modern,
        prereq: Some("vehicle-mbt-m60a1"),
        xp_cost: 4000,
        credit_cost: 9000,
    },
];

/// Oyuncu ilerleme profili.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerProfile {
    pub credits: u64,
    pub xp: u64,
    pub unlocked: BTreeSet<String>,
}

impl Default for PlayerProfile {
    fn default() -> Self {
        let mut unlocked = BTreeSet::new();
        unlocked.insert("vehicle-medium-tank-m4".to_string());
        Self {
            credits: 0,
            xp: 0,
            unlocked,
        }
    }
}

impl PlayerProfile {
    /// Maç içi hasar ve imha kazanımını ekler.
    pub fn earn_match_rewards(&mut self, cfg: &ProgressionConfig, damage_dealt: u64, kills: u64) -> (u64, u64) {
        if !cfg.enabled {
            return (0, 0);
        }
        let earned_credits = damage_dealt.saturating_mul(cfg.credit_per_damage);
        let earned_xp = kills.saturating_mul(cfg.xp_per_kill);
        self.credits = self.credits.saturating_add(earned_credits);
        self.xp = self.xp.saturating_add(earned_xp);
        (earned_credits, earned_xp)
    }

    /// Önkoşul, XP ve kredi yeterliyse aracı açar.
    pub fn unlock_node(&mut self, node_id: &str) -> Result<(), &'static str> {
        let Some(node) = TECH_TREE.iter().find(|n| n.id == node_id) else {
            return Err("bilinmeyen arac dugumu");
        };
        if self.unlocked.contains(node.id) {
            return Ok(());
        }
        if let Some(req) = node.prereq {
            if !self.unlocked.contains(req) {
                return Err("onkosul acilmamis");
            }
        }
        if self.xp < node.xp_cost || self.credits < node.credit_cost {
            return Err("yetersiz xp veya kredi");
        }
        self.xp -= node.xp_cost;
        self.credits -= node.credit_cost;
        self.unlocked.insert(node.id.to_string());
        Ok(())
    }
}

/// Mürettebat beceri ve perk seviyeleri (0..=5) (B-132).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CrewSkills {
    pub loader_level: u8,
    pub driver_level: u8,
    pub repair_level: u8,
    pub keen_vision_level: u8,
}

impl CrewSkills {
    pub fn reload_multiplier(&self) -> f64 {
        1.0 - f64::from(self.loader_level.min(5)) * 0.03
    }

    pub fn mobility_multiplier(&self) -> f64 {
        1.0 + f64::from(self.driver_level.min(5)) * 0.025
    }

    pub fn repair_speed_multiplier(&self) -> f64 {
        1.0 + f64::from(self.repair_level.min(5)) * 0.05
    }

    pub fn spotting_multiplier(&self) -> f64 {
        1.0 + f64::from(self.keen_vision_level.min(5)) * 0.03
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b131_earn_only_progression_unlocks_tree_with_zero_paid_items() {
        let cfg = ProgressionConfig::default();
        assert!(!cfg.paid_items_allowed, "ücretli öğe sayısı 0 olmalı");
        let mut profile = PlayerProfile::default();
        assert_eq!(profile.unlock_node("vehicle-mbt-m60a1"), Err("onkosul acilmamis"));

        let (c, x) = profile.earn_match_rewards(&cfg, 700, 2);
        assert_eq!((c, x), (1400, 500));
        profile.unlock_node("vehicle-heavy-tank-tiger").expect("tiger açılmalı");
        assert!(profile.unlocked.contains("vehicle-heavy-tank-tiger"));
    }

    #[test]
    fn b132_crew_skills_apply_deterministic_multipliers() {
        let base = CrewSkills::default();
        assert_eq!(base.reload_multiplier(), 1.0);
        assert_eq!(base.mobility_multiplier(), 1.0);

        let maxed = CrewSkills {
            loader_level: 5,
            driver_level: 5,
            repair_level: 5,
            keen_vision_level: 5,
        };
        assert!((maxed.reload_multiplier() - 0.85).abs() < 1e-9);
        assert!((maxed.mobility_multiplier() - 1.125).abs() < 1e-9);
        assert!((maxed.repair_speed_multiplier() - 1.25).abs() < 1e-9);
        assert!((maxed.spotting_multiplier() - 1.15).abs() < 1e-9);
    }

    #[test]
    fn a3_crew_skills_clamp_above_max_level_and_never_exceed_cap() {
        let maxed = CrewSkills {
            loader_level: 5,
            driver_level: 5,
            repair_level: 5,
            keen_vision_level: 5,
        };
        let overflow = CrewSkills {
            loader_level: 99,
            driver_level: 99,
            repair_level: 99,
            keen_vision_level: 99,
        };
        assert_eq!(overflow.reload_multiplier(), maxed.reload_multiplier());
        assert_eq!(overflow.mobility_multiplier(), maxed.mobility_multiplier());
        assert_eq!(overflow.repair_speed_multiplier(), maxed.repair_speed_multiplier());
        assert_eq!(overflow.spotting_multiplier(), maxed.spotting_multiplier());
    }
}
