# Armor Horizon

Açık kaynaklı, 3B kombine silah savaş oyunu. Rust-first: otorite sunucudadır, istemci yalnızca girdi gönderir.

## Hızlı başlangıç
```
cargo run -p xtask -- verify     # kaynak kuralları, belgeler, veri, testler
cargo test --workspace            # yalnızca testler
cargo run -p armor-server         # yerel analizör ve statik dosyalar (127.0.0.1:8081)
```

## Yapı
- `crates/ballistics` — balistik fizik ve kurallar
- `crates/content` — veri sözleşmesi, yükleyici, doğrulayıcı
- `crates/net` — WebSocket çerçeve katmanı
- `crates/sim` — yetkili maç simülasyonu ve eşleştirici
- `crates/server` — yetkili 30 Hz HTTP + WebSocket oyun sunucusu (`127.0.0.1:8080`)
- `crates/godot-client` — Godot 4.7 istemci köprüsü (`RFC-2026-007`)
- `crates/armor-server` — yerel HTTP analizör
- `xtask` — doğrulama kapısı

Ayrıntılar: `ARCHITECTURE.md`, `docs/MIGRATION.md`, `docs/KNOWN_GAPS.md`, `AGENTS.md`.
