# MIGRATION.md — Legacy → Rust geçiş haritası

Durum etiketleri: **TAMAM** (Rust karşılığı test kapısından geçti), **KISMİ** (çekirdek taşındı, eksik özellikler var), **BEKLİYOR** (henüz başlanmadı), **LEGACY** (yalnızca bakım).

| Legacy | Rust karşılığı | Durum | Eksik / not |
|---|---|---|---|
| `rust/ballistics_core` | `crates/ballistics` | TAMAM | Eski C-ABI adları `ffi.rs` içinde korunur |
| `src/core/ballistics.js`, `ballistics_wasm.js` | `crates/ballistics` (typed API) | TAMAM | `src/core/ballistics.wasm` yeniden `crates/ballistics` üzerinden derlendi |
| `src/core/los.js` | `ballistics::geometry` | TAMAM | `isInsideView`, `hasLineOfSight`, segment kesişimleri |
| `src/core/damage.js` | `crates/sim/src/world.rs` | TAMAM | Recovery FSM, modül hasarı ve 2 aşamalı Ammo Cook-Off (`cook_off_timer`) taşındı |
| `src/core/simulation.js` | `crates/sim` | TAMAM | Hareket, ateş, isabet, zırh, ERA, siper, bölge, bilet, görünüm, tekrar, duman PVS, hava durumu, yangın/FPE, ping, Hard-Kill APS, Koaksiyel MG, `STAB_2AXIS`, `CounterBatteryEntry` CEP, SPG FO ping (`1500 m`), Ammo Cook-Off, `ReconDrone` + LWR + ECM karıştırma, aim-snap audit |
| `src/core/ai.js` | `crates/sim/src/ai.rs` | TAMAM | Öngörülü nişan, elmas açı, engel kaçınma, onarım, kurtarma, LWR sis, İHA fırlatma, SPG uzak mesafe |
| `src/core/matchmaker.js` | `crates/sim/src/matchmaker.rs` | TAMAM | Tam sayı BR; tepe-BR kilitlenmesi ve sınır hatası giderildi. `crates/server` (`/api/matchmaker/*` + erken çıkış kilidi) içine bağlandı |
| `src/core/federation.js` | — | BEKLİYOR | Faz 2. `relayAvailable` sabit değeri kaldırılacak |
| `src/core/error_handler.js` | — | BEKLİYOR | Rust'ta panik politikası: kütüphane panik üretmez; süreç kapatma kararı Faz 2 |
| `src/net/ws.js` | `crates/net` (`lib.rs` + `handshake.rs`) | TAMAM | RFC 6455 çerçeve katmanı + sıfır bağımlılıklı SHA-1 el sıkışması |
| `src/server.js` | `crates/server` (Faz 2) | KISMİ | HTTP (`/health`, `/api/telemetry`, `/api/replay`, `/api/catalog`, `/api/federation`, `/api/leaderboard`, `/api/matchmaker/*`, `POST /api/reset?map=...`), WS (`set_weather`, `launch_drone`, 30 Hz `MatchSim` + `Viewer` PVS) ve 4 E2E testi tamam; eksik: canlı tarayıcı maçı kapısı |
| `rust/armor_server` | `crates/armor-server` | TAMAM | Taşındı; `ballistics` API'sine bağlandı |
| `src/data/load.js`, `tools/validate_assets.mjs` | `crates/content` | TAMAM | Şema, yükleyici, LoS kuralı birebir |
| `src/plugins/manifest.js` | — | BEKLİYOR | Faz 2+ |
| `tools/qa_fuzz.mjs`, `verify_replay.mjs`, `ai_dev_loop.mjs` | `xtask verify` + `crates/sim/tests` | TAMAM | 16v16 (32 araç) 300-tik bot/fuzz ve tekrar doğrulaması `crates/sim/tests/qa_fuzz_16v16.rs` ile Rust'a taşındı |
| `public/game.js`, `text_guard.js`, `index.html`, `styles.css` | — | LEGACY | Faz 4: mantık WASM'a, görüntü JS'te |
| `main.gd`, `server.gd`, `main.tscn`, `server.tscn` | — | LEGACY | Faz 3 (RFC-2026-007) |

## Wasm yeniden üretimi
`wasm32-unknown-unknown` hedefiyle `src/core/ballistics.wasm` yeniden derlenip güncellendi:
```
cargo build -p ballistics --release --target wasm32-unknown-unknown
```
Çıktı `target/wasm32-unknown-unknown/release/ballistics.wasm` üzerinden `src/core/ballistics.wasm` konumuna kopyalandı ve `npm test` ile doğrulandı.

## Silme kapıları (legacy kodu silmeden önce hepsi geçmeli)
1. Aynı tohum, aynı girdi: Rust sim ile legacy sim'in olay dizileri, Anayasa tablosu içindeki senaryolarda eşleşir (ya da fark belgelenmiş ve RFC ile onaylıdır).
2. Protokol uyumluluğu: tarayıcı istemcisi Rust sunucuya karşı oyun içi test maçı tamamlar.
3. Sızıntı testleri (sim) ve ağ testleri (net) geçer; `xtask verify` yeşil.
4. HANDOFF'ta silme kararı insan tarafından yazılmış olur.
