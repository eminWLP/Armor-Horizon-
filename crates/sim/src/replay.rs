//! Tekrar (replay) hash zinciri (Anayasa §5.3): H_t = SHA256(H_{t-1} || girdi_t || durum_t).
//! Tampon dolduğunda en eski kaydın hash'i yeni çıpa olur; doğrulama her zaman çıpadan yürür.
//! Böylece uzun maçlarda doğrulama sessizce atlanmaz (AUDIT R2).
use std::collections::VecDeque;

use sha2::{Digest, Sha256};

/// 256-bit özet.
pub type Hash = [u8; 32];

/// Tek tikin kaydı.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayEntry {
    pub tick: u64,
    pub input: Vec<u8>,
    pub digest: Hash,
    pub hash: Hash,
}

/// Sınırlı kapasiteli zincir günlüğü.
#[derive(Clone, Debug)]
pub struct ReplayLog {
    anchor: Hash,
    entries: VecDeque<ReplayEntry>,
    capacity: usize,
}

impl ReplayLog {
    pub fn new(anchor: Hash, capacity: usize) -> Self {
        ReplayLog {
            anchor,
            entries: VecDeque::new(),
            capacity: capacity.max(1),
        }
    }

    /// Zincirin son başı (boşsa çıpa).
    pub fn head(&self) -> Hash {
        self.entries.back().map_or(self.anchor, |e| e.hash)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Yeni tik kaydı ekler; kapasite aşılırsa en eskisini çıpaya taşır.
    pub fn append(&mut self, tick: u64, input: Vec<u8>, digest: Hash) {
        let hash = chain(&self.head(), &input, &digest);
        self.entries.push_back(ReplayEntry { tick, input, digest, hash });
        while self.entries.len() > self.capacity {
            if let Some(old) = self.entries.pop_front() {
                self.anchor = old.hash;
            }
        }
    }

    /// Çıpadan tüm tutulan kayıtları yeniden hesaplar. Hata: ilk uyuşmazlığın tiki.
    pub fn verify(&self) -> Result<usize, u64> {
        let mut prev = self.anchor;
        for entry in &self.entries {
            if chain(&prev, &entry.input, &entry.digest) != entry.hash {
                return Err(entry.tick);
            }
            prev = entry.hash;
        }
        Ok(self.entries.len())
    }
}

/// SHA-256 özeti.
pub fn sha256(bytes: &[u8]) -> Hash {
    let digest = Sha256::digest(bytes);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Zincir adımı: SHA256(önceki || girdi || durum).
pub fn chain(prev: &Hash, input: &[u8], digest: &Hash) -> Hash {
    let mut buf = Vec::with_capacity(64 + input.len());
    buf.extend_from_slice(prev);
    buf.extend_from_slice(input);
    buf.extend_from_slice(digest);
    sha256(&buf)
}

/// Maç çıpası: tohum ve harita kimliğinden türetilir.
pub fn anchor_for(seed: u32, map_id: &str) -> Hash {
    sha256(format!("armor-horizon:replay:v1|{seed}|{map_id}").as_bytes())
}

/// Onaltılık gösterim.
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(n: u64, capacity: usize) -> ReplayLog {
        let mut log = ReplayLog::new(anchor_for(1, "map-x"), capacity);
        for tick in 0..n {
            log.append(tick, tick.to_le_bytes().to_vec(), sha256(&tick.to_be_bytes()));
        }
        log
    }

    #[test]
    fn untampered_chain_verifies_even_after_wrap() {
        let log = filled(50, 10);
        assert_eq!(log.verify(), Ok(10));
    }

    #[test]
    fn tampering_with_a_retained_entry_is_detected_after_wrap() {
        let mut log = filled(50, 10);
        log.entries[3].input = vec![0xFF];
        assert_eq!(log.verify(), Err(log.entries[3].tick));
    }

    #[test]
    fn tampering_is_detected_without_wrap() {
        let mut log = filled(5, 10);
        log.entries[0].digest[0] ^= 1;
        assert!(log.verify().is_err());
    }
}
