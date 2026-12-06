# MIGRATION.md — Legacy → Rust geçiş haritası

Durum etiketleri: **TAMAM** (Rust karşılığı test kapısından geçti), **KISMİ** (çekirdek taşındı, eksik özellikler var), **BEKLİYOR** (henüz başlanmadı), **LEGACY** (yalnızca bakım).

| Legacy | Rust karşılığı | Durum | Eksik / not |
|---|---|---|---|
| `rust/ballistics_core` | `crates/ballistics` | TAMAM | Eski C-ABI adları `ffi.rs` içinde korunur |
| `src/core/ballistics.js`, `ballistics_wasm.js` | `crates/ballistics` (typed API) | KISMİ | JS wasm köprüsü hâlâ eski `ballistics.wasm` dosyasını kullanır (bkz. "wasm yeniden üretimi") |
| `src/core/los.js` | `ballistics::geometry` | TAMAM | `isInsideView`, `hasLineOfSight`, segment kesişimleri |
| `src/core/damage.js` | `crates/sim/src/world.rs` | KISMİ | Recovery FSM ve modül hasarı taşındı. Cook-off yok (imha anında), sıçrama hasarı basitleştirildi |
| `src/core/simulation.js` | `crates/sim` | KISMİ | Taşındı: hareket, ateş, isabet, zırh, ERA, siper, bölge, bilet, görünüm, tekrar, duman PVS, hava durumu (`HeavyFog`/`Sandstorm`/`NightCombat`), yangın/FPE, ping, Hard-Kill APS, Koaksiyel MG, STAB_2AXIS salınımı. Eksik: drone, karşı-batarya, SPG FO, pişme |
| `src/core/ai.js` | `crates/sim/src/ai.rs` | TAMAM | Öngörülü nişan, elmas açı, engel kaçınma, onarım, kurtarma |
| `src/core/matchmaker.js` | `crates/sim/src/matchmaker.rs` | TAMAM | Tam sayı BR; tepe-BR kilitlenmesi ve sınır hatası giderildi. Sunucuya bağlı değil |
| `src/core/federation.js` | — | BEKLİYOR | Faz 2. `relayAvailable` sabit değeri kaldırılacak |
| `src/core/error_handler.js` | — | BEKLİYOR | Rust'ta panik politikası: kütüphane panik üretmez; süreç kapatma kararı Faz 2 |
| `src/net/ws.js` | `crates/net` (`lib.rs` + `handshake.rs`) | TAMAM | RFC 6455 çerçeve katmanı + sıfır bağımlılıklı SHA-1 el sıkışması |
| `src/server.js` | `crates/server` (Faz 2) | KISMİ | HTTP, WS, 30 Hz `MatchSim` + `Viewer` PVS yayını ve E2E testi tamam; eksik: canlı tarayıcı maçı kapısı |
| `rust/armor_server` | `crates/armor-server` | TAMAM | Taşındı; `ballistics` API'sine bağlandı |
| `src/data/load.js`, `tools/validate_assets.mjs` | `crates/content` | TAMAM | Şema, yükleyici, LoS kuralı birebir |
| `src/plugins/manifest.js` | — | BEKLİYOR | Faz 2+ |
| `tools/qa_fuzz.mjs`, `verify_replay.mjs`, `ai_dev_loop.mjs` | `xtask verify` + `crates/sim/tests` | KISMİ | 16v16 bot fuzz'u ve uzun tekrar testleri Rust'a taşınacak |
| `public/game.js`, `text_guard.js`, `index.html`, `styles.css` | — | LEGACY | Faz 4: mantık WASM'a, görüntü JS'te |
| `main.gd`, `server.gd`, `main.tscn`, `server.tscn` | — | LEGACY | Faz 3 (RFC-2026-007) |

## Wasm yeniden üretimi
Bu ortamda `wasm32-unknown-unknown` hedefi kurulu değildi. Komut (CI'da veya geliştirici makinesinde):
```
rustup target add wasm32-unknown-unknown
cargo build -p ballistics --release --target wasm32-unknown-unknown
```
Çıktı `target/wasm32-unknown-unknown/release/ballistics.wasm` olur. `src/core/ballistics.wasm` bu adımdan sonra güncellenir. Güncellenene kadar eski dosya kullanılır; bu dosya `DEGRADED` çarpanlarını (0.60 / 1.50) hâlâ taşır (bkz. RFC-2026-005 ve HANDOFF).

## Silme kapıları (legacy kodu silmeden önce hepsi geçmeli)
1. Aynı tohum, aynı girdi: Rust sim ile legacy sim'in olay dizileri, Anayasa tablosu içindeki senaryolarda eşleşir (ya da fark belgelenmiş ve RFC ile onaylıdır).
2. Protokol uyumluluğu: tarayıcı istemcisi Rust sunucuya karşı oyun içi test maçı tamamlar.
3. Sızıntı testleri (sim) ve ağ testleri (net) geçer; `xtask verify` yeşil.
4. HANDOFF'ta silme kararı insan tarafından yazılmış olur.
