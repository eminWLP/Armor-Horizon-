//! Tekrar (replay) hash zinciri (Anayasa §5.3): H_t = SHA256(H_{t-1} || girdi_t || durum_t).
//! Tampon dolduğunda en eski kaydın hash'i yeni çıpa olur; doğrulama her zaman çıpadan yürür.
//! Böylece uzun maçlarda doğrulama sessizce atlanmaz (AUDIT R2).
use std::collections::VecDeque;

use sha2::{Digest, Sha256};

/// 256-bit özet.
pub type Hash = [u8; 32];

/// Güncel tekrar arşiv format sürümü (B-116).
pub const REPLAY_FORMAT_VERSION: u32 = 2;
/// Eski (başlıksız) tekrar arşiv sürümü.
pub const LEGACY_REPLAY_FORMAT_VERSION: u32 = 1;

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

/// Onaltılık dizgeyi 32 baytlık özete çevirir.
pub fn parse_hash_hex(raw: &str) -> Result<Hash, &'static str> {
    let trimmed = raw.trim();
    if trimmed.len() != 64 {
        return Err("hash uzunlugu 64 olmalidir");
    }
    let mut out = [0u8; 32];
    for (i, chunk) in trimmed.as_bytes().chunks_exact(2).enumerate() {
        let pair = std::str::from_utf8(chunk).map_err(|_| "gecersiz utf8")?;
        out[i] = u8::from_str_radix(pair, 16).map_err(|_| "gecersiz onaltilik")?;
    }
    Ok(out)
}

fn encode_hex_bytes(bytes: &[u8]) -> String {
    hex(bytes)
}

fn decode_hex_bytes(raw: &str) -> Result<Vec<u8>, &'static str> {
    let trimmed = raw.trim();
    if trimmed.len() % 2 != 0 {
        return Err("tek sayida hex karakteri");
    }
    let mut out = Vec::with_capacity(trimmed.len() / 2);
    for chunk in trimmed.as_bytes().chunks_exact(2) {
        let pair = std::str::from_utf8(chunk).map_err(|_| "gecersiz utf8")?;
        out.push(u8::from_str_radix(pair, 16).map_err(|_| "gecersiz onaltilik")?);
    }
    Ok(out)
}

/// Sürümlü tekrar arşivi (B-116). v1 (başlıksız) ve v2 (`version=2`) ile uyumludur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayArchive {
    pub version: u32,
    pub seed: u32,
    pub map_id: String,
    pub anchor: Hash,
    pub final_digest: Hash,
    pub entries: Vec<ReplayEntry>,
}

impl ReplayLog {
    /// Mevcut günlüğü sürümlü arşiv olarak dışa aktarır.
    pub fn export_archive(&self, seed: u32, map_id: &str, final_digest: Hash) -> ReplayArchive {
        ReplayArchive {
            version: REPLAY_FORMAT_VERSION,
            seed,
            map_id: map_id.to_string(),
            anchor: self.anchor,
            final_digest,
            entries: self.entries.iter().cloned().collect(),
        }
    }

    /// Arşivden günlüğü geri yükler ve zinciri doğrular.
    pub fn from_archive(archive: &ReplayArchive, capacity: usize) -> Result<Self, u64> {
        let mut entries = VecDeque::new();
        for entry in &archive.entries {
            entries.push_back(entry.clone());
        }
        let log = ReplayLog {
            anchor: archive.anchor,
            entries,
            capacity: capacity.max(1).max(archive.entries.len()),
        };
        log.verify()?;
        Ok(log)
    }
}

impl ReplayArchive {
    /// Sürüm 2 metin formatına serileştirir.
    pub fn encode_text(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "version={}\nseed={}\nmap={}\nanchor={}\ndigest={}\n",
            self.version,
            self.seed,
            self.map_id,
            hex(&self.anchor),
            hex(&self.final_digest)
        ));
        for e in &self.entries {
            out.push_str(&format!(
                "{}|{}|{}|{}\n",
                e.tick,
                encode_hex_bytes(&e.input),
                hex(&e.digest),
                hex(&e.hash)
            ));
        }
        out
    }

    /// Hem v1 (version satırı olmayan eski format) hem v2 metin formatını ayrıştırır.
    pub fn decode_text(raw: &str) -> Result<Self, &'static str> {
        let mut version = LEGACY_REPLAY_FORMAT_VERSION;
        let mut seed: Option<u32> = None;
        let mut map_id: Option<String> = None;
        let mut anchor: Option<Hash> = None;
        let mut final_digest: Option<Hash> = None;
        let mut entries = Vec::new();

        for line in raw.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(val) = line.strip_prefix("version=") {
                version = val.parse::<u32>().map_err(|_| "gecersiz version")?;
            } else if let Some(val) = line.strip_prefix("seed=") {
                seed = Some(val.parse::<u32>().map_err(|_| "gecersiz seed")?);
            } else if let Some(val) = line.strip_prefix("map=") {
                map_id = Some(val.to_string());
            } else if let Some(val) = line.strip_prefix("anchor=") {
                anchor = Some(parse_hash_hex(val)?);
            } else if let Some(val) = line.strip_prefix("digest=") {
                final_digest = Some(parse_hash_hex(val)?);
            } else {
                let parts: Vec<&str> = line.split('|').collect();
                if parts.len() != 4 {
                    return Err("gecersiz kayit satiri");
                }
                let tick = parts[0].parse::<u64>().map_err(|_| "gecersiz tick")?;
                let input = decode_hex_bytes(parts[1])?;
                let digest = parse_hash_hex(parts[2])?;
                let hash = parse_hash_hex(parts[3])?;
                entries.push(ReplayEntry { tick, input, digest, hash });
            }
        }

        if version == 0 || version > REPLAY_FORMAT_VERSION {
            return Err("desteklenmeyen replay surumu");
        }
        let seed = seed.ok_or("seed eksik")?;
        let map_id = map_id.ok_or("map eksik")?;
        let anchor = anchor.unwrap_or_else(|| anchor_for(seed, &map_id));
        let final_digest = final_digest.unwrap_or([0u8; 32]);
        Ok(ReplayArchive {
            version,
            seed,
            map_id,
            anchor,
            final_digest,
            entries,
        })
    }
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
