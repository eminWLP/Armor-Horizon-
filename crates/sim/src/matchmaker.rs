//! Hibrit BR eşleştirici (Anayasa §2.4). BR onda birlik tamsayıya çevrilir (4.7 → 47):
//! kayan nokta sınır hatası (AUDIT R5) ortadan kalkar. En yüksek BR'de takım sayıları eşit
//! olmak zorundadır: tek sayıda tepe oyuncu varsa biri kuyrukta bekler, eşleştirme kilitlenmez (AUDIT R4).
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use ballistics::rules::{era_for_br_tenths, Era};

/// Erken çıkıştan sonra yeniden kuyruğa girme kilidi (ms).
pub const EARLY_LEAVE_LOCKOUT_MS: u64 = 5 * 60 * 1000;
/// Bu süreden sonra BR penceresi genişler (ms).
pub const WIDE_SPREAD_AFTER_MS: u64 = 20_000;
/// Dar BR penceresi (onda birlik): ±0.7.
pub const NARROW_SPREAD_TENTHS: i32 = 7;
/// Geniş BR penceresi (onda birlik): ±1.0.
pub const WIDE_SPREAD_TENTHS: i32 = 10;
/// Geçerli BR alt sınırı (1.0).
pub const BR_MIN_TENTHS: i32 = 10;
/// Geçerli BR üst sınırı (12.0).
pub const BR_MAX_TENTHS: i32 = 120;
/// Takımlar arası kabul edilen en fazla squad farkı.
pub const MAX_SQUAD_DIFFERENCE: usize = 2;
/// B-111: Takım başına azami SPG (kundağı motorlu obüs) sayısı.
pub const MAX_SPG_PER_TEAM: usize = 2;

/// BR (ondalık) → onda birlik tamsayı. Aralık dışı veya sonlu olmayan değer `None`.
pub fn br_to_tenths(br: f64) -> Option<i32> {
    if !br.is_finite() {
        return None;
    }
    let tenths = (br * 10.0).round();
    if tenths < f64::from(BR_MIN_TENTHS) || tenths > f64::from(BR_MAX_TENTHS) {
        return None;
    }
    Some(tenths as i32)
}

/// Kuyruktaki tek oyuncu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueEntry {
    pub player_id: String,
    pub br_tenths: i32,
    pub squad_id: Option<String>,
    pub vehicle_class: Option<String>,
    pub enqueued_ms: u64,
    pub seq: u64,
}

/// Kuyruğa alma hataları.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EnqueueError {
    Locked { until_ms: u64 },
    InvalidBr,
    DuplicatePlayer,
}

/// Oluşturulan maç planı.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchPlan {
    pub era: Era,
    pub spread_tenths: i32,
    pub max_br_tenths: i32,
    pub allies: Vec<String>,
    pub axis: Vec<String>,
}

/// BR eşleştirici durumu.
#[derive(Clone, Debug, Default)]
pub struct Matchmaker {
    queue: Vec<QueueEntry>,
    lockouts: BTreeMap<String, u64>,
    seq: u64,
}

impl Matchmaker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    /// Erken çıkan oyuncuyu kilitler.
    pub fn record_early_leave(&mut self, player_id: &str, now_ms: u64) {
        self.lockouts
            .insert(player_id.to_string(), now_ms.saturating_add(EARLY_LEAVE_LOCKOUT_MS));
    }

    /// Oyuncuyu kuyruğa alır; çağı döndürür.
    pub fn enqueue(&mut self, player_id: &str, br: f64, squad_id: Option<String>, now_ms: u64) -> Result<Era, EnqueueError> {
        self.enqueue_with_class(player_id, br, squad_id, None, now_ms)
    }

    /// B-111: Oyuncuyu araç sınıfı bilgisiyle kuyruğa alır; çağı döndürür.
    pub fn enqueue_with_class(
        &mut self,
        player_id: &str,
        br: f64,
        squad_id: Option<String>,
        vehicle_class: Option<String>,
        now_ms: u64,
    ) -> Result<Era, EnqueueError> {
        if let Some(&until_ms) = self.lockouts.get(player_id) {
            if until_ms > now_ms {
                return Err(EnqueueError::Locked { until_ms });
            }
        }
        if self.queue.iter().any(|entry| entry.player_id == player_id) {
            return Err(EnqueueError::DuplicatePlayer);
        }
        let br_tenths = br_to_tenths(br).ok_or(EnqueueError::InvalidBr)?;
        self.seq += 1;
        self.queue.push(QueueEntry {
            player_id: player_id.to_string(),
            br_tenths,
            squad_id,
            vehicle_class,
            enqueued_ms: now_ms,
            seq: self.seq,
        });
        Ok(era_for_br_tenths(br_tenths))
    }

    /// Verilen çağda ve takım boyutunda bir maç oluşturmayı dener.
    pub fn form_match(&mut self, era: Era, team_size: usize, now_ms: u64) -> Option<MatchPlan> {
        let need = team_size.checked_mul(2)?;
        if need == 0 {
            return None;
        }
        let mut pool: Vec<usize> = (0..self.queue.len())
            .filter(|&i| era_for_br_tenths(self.queue[i].br_tenths) == era)
            .collect();
        pool.sort_by(|&a, &b| order(&self.queue[a], &self.queue[b]));
        if pool.len() < need {
            return None;
        }
        for &anchor in &pool {
            let anchor_br = self.queue[anchor].br_tenths;
            let waited = now_ms.saturating_sub(self.queue[anchor].enqueued_ms);
            let spread = if waited > WIDE_SPREAD_AFTER_MS {
                WIDE_SPREAD_TENTHS
            } else {
                NARROW_SPREAD_TENTHS
            };
            let candidates: Vec<usize> = pool
                .iter()
                .copied()
                .filter(|&i| (self.queue[i].br_tenths - anchor_br).abs() <= spread)
                .collect();
            if candidates.len() < need {
                continue;
            }
            let mut spg_seen = 0usize;
            let mut chosen: Vec<usize> = Vec::with_capacity(need);
            for &i in &candidates {
                if is_spg(&self.queue[i]) {
                    if spg_seen >= MAX_SPG_PER_TEAM * 2 {
                        continue;
                    }
                    spg_seen += 1;
                }
                chosen.push(i);
                if chosen.len() == need {
                    break;
                }
            }
            if chosen.len() < need {
                continue;
            }
            let top = self.queue[chosen[0]].br_tenths;
            let top_count = chosen.iter().filter(|&&i| self.queue[i].br_tenths == top).count();
            if top_count % 2 == 1 {
                let drop = chosen
                    .iter()
                    .copied()
                    .filter(|&i| self.queue[i].br_tenths == top)
                    .max_by_key(|&i| self.queue[i].seq);
                let replacement = candidates
                    .iter()
                    .copied()
                    .find(|&i| self.queue[i].br_tenths < top && !chosen.contains(&i));
                match (drop, replacement) {
                    (Some(d), Some(r)) => {
                        chosen.retain(|&i| i != d);
                        chosen.push(r);
                    }
                    _ => continue,
                }
            }
            chosen.sort_by(|&a, &b| order(&self.queue[a], &self.queue[b]));
            // Tepe BR, bırakma işleminden sonra değişmiş olabilir: planda yeniden hesaplanır.
            let plan_top = self.queue[chosen[0]].br_tenths;
            let mut allies: Vec<usize> = Vec::with_capacity(team_size);
            let mut axis: Vec<usize> = Vec::with_capacity(team_size);
            for (k, &i) in chosen.iter().enumerate() {
                if ((k + 1) / 2) % 2 == 0 {
                    allies.push(i);
                } else {
                    axis.push(i);
                }
            }
            let squads_allies = squad_count(&self.queue, &allies);
            let squads_axis = squad_count(&self.queue, &axis);
            if squads_allies.abs_diff(squads_axis) > MAX_SQUAD_DIFFERENCE {
                continue;
            }
            if spg_count(&self.queue, &allies) > MAX_SPG_PER_TEAM
                || spg_count(&self.queue, &axis) > MAX_SPG_PER_TEAM
            {
                continue;
            }
            let plan = MatchPlan {
                era,
                spread_tenths: spread,
                max_br_tenths: plan_top,
                allies: player_ids(&self.queue, &allies),
                axis: player_ids(&self.queue, &axis),
            };
            let taken: BTreeSet<usize> = chosen.into_iter().collect();
            let mut index = 0usize;
            self.queue.retain(|_| {
                let keep = !taken.contains(&index);
                index += 1;
                keep
            });
            return Some(plan);
        }
        None
    }
}

/// BR büyükten küçüğe, eşitlikte önce gelen önce.
fn order(a: &QueueEntry, b: &QueueEntry) -> Ordering {
    b.br_tenths.cmp(&a.br_tenths).then(a.seq.cmp(&b.seq))
}

fn squad_count(queue: &[QueueEntry], side: &[usize]) -> usize {
    side.iter().filter(|&&i| queue[i].squad_id.is_some()).count()
}

fn is_spg(entry: &QueueEntry) -> bool {
    entry
        .vehicle_class
        .as_deref()
        .map_or(false, |c| c.eq_ignore_ascii_case("spg"))
}

fn spg_count(queue: &[QueueEntry], side: &[usize]) -> usize {
    side.iter().filter(|&&i| is_spg(&queue[i])).count()
}

fn player_ids(queue: &[QueueEntry], side: &[usize]) -> Vec<String> {
    side.iter().map(|&i| queue[i].player_id.clone()).collect()
}

/// Eşleşme kuyruğu modu: halka açık modda bot doldurma kapalıdır (B-122).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueueMode {
    Public,
    Training,
}

/// Boş takım yuvalarını yalnızca `QueueMode::Training` modunda botlarla doldurur.
pub fn fill_empty_slots_with_bots(plan: &mut MatchPlan, mode: QueueMode, target_per_team: usize) -> usize {
    if mode != QueueMode::Training {
        return 0;
    }
    let mut added = 0usize;
    let mut seq = 1usize;
    while plan.allies.len() < target_per_team {
        plan.allies.push(format!("bot-allies-{seq}"));
        seq += 1;
        added += 1;
    }
    seq = 1;
    while plan.axis.len() < target_per_team {
        plan.axis.push(format!("bot-axis-{seq}"));
        seq += 1;
        added += 1;
    }
    added
}
