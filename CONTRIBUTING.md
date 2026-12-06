# CONTRIBUTING.md

Katkı yapmadan önce `AGENTS.md` dosyasını oku. Kurallar oradadır.

## Geliştirme ortamı
- Rust 1.75 veya üzeri (`rustup`). Yeni hedef gerekiyorsa `rustup target add ...` (ör. wasm32).
- Tek komut: `cargo run -p xtask -- verify`. Başarısızsa değişikliği birleştirme.

## Veri değişikliği (schema-first)
1. Yeni alan varsa önce `crates/content/src/model.rs` içinde modelle.
2. Veriyi `data/` altına ekle. `schemaVersion: "2.0"` zorunlu.
3. `cargo test -p content` ve `cargo run -p xtask -- verify` çalıştır.
4. Denge değeri (BR, hasar, onarım) için RFC gerekir; değer uydurma.

## Kod değişikliği
- Regresyon testi önce, düzeltme sonra.
- `unwrap`, `expect`, `panic!`, `TODO`, `stub`, `mock` üretim kodunda yasak.
- Yorumlar Türkçe.

## Commit ve PR
- Atomik commit, `tür(kapsam): açıklama` biçimi.
- PR şablonundaki kutular gerçekten çalıştırılan komutlarla işaretlenir.
- `HANDOFF.md` güncellenir.
