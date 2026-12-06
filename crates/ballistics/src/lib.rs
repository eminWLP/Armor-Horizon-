//! Armor Horizon deterministik balistik çekirdeği (Anayasa §2.1, §3.1, §4.2, §4.3).
//!
//! Bu crate saf fonksiyonlardan oluşur: durum tutmaz, dosya veya ağ erişimi yapmaz,
//! `unsafe` kullanmaz; tek istisna `ffi.rs` içindeki `#[no_mangle]` dışa aktarımlarıdır. Sonlu olmayan girdilerde güvenli (kapalı) sonuç döndürür.
//! Kurallar: `crates/ballistics/AGENTS.md`.
#![deny(unsafe_code)]

pub mod acoustics;
pub mod constants;
pub mod ffi;
pub mod flight;
pub mod geometry;
pub mod netcode;
pub mod penetration;
pub mod rules;

pub use constants::*;
