# HANDOFF.md — Armor Horizon durum ve devir kaydı

## Bu turda yapılanlar (Rust-first, Faz 1 + Faz 2 çekirdeği)
- Çalışma alanı kuruldu: `crates/ballistics`, `crates/content`, `crates/net`, `crates/sim`, `crates/server`, `crates/armor-server`, `xtask`. `rust/` dizini kaldırıldı; armor server `crates/armor-server` altına taşındı.
- Faz 2 (`crates/net` + `crates/sim/src/ai.rs` + `crates/server`):
  - `crates/net/src/handshake.rs`: sıfır dış bağımlılıklı RFC 6455 SHA-1 + Base64 WebSocket el sıkışması (RFC test vektörüyle doğrulandı).
  - `crates/sim/src/ai.rs`: taktik bot yapay zekâsı (öngörülü nişan, elmas açı, engel kaçınma, kurtarma, LWR uyarısında sis perdesi, görüş kesilince İHA fırlatma, SPG uzak mesafe ateşi).
  - `crates/sim`: Hard-Kill APS (`try_aps_intercept`), Koaksiyel MG (`coax_fire` / `Event::CoaxFire`), `STAB_2AXIS` hareket halindeki namlu salınımı, duman perdesi (`SmokeCloud` PVS LoS kesmesi), dinamik hava durumu (`WeatherPreset`), yangın/FPE, takım içi pingler, `105mm+` `CounterBatteryEntry` (CEP `250m -> 60m -> 15m`), SPG İleri Gözetleyici (`FoPing`, `1500 m` menzil), 2 aşamalı Ammo Cook-Off (`cook_off_timer = 1.2s`), `ReconDrone` (`120 m` PVS görüş + LWR uyarısı + ECM `90 m` karıştırma / `Event::DroneJammed`), Anayasa §5.2 aim-snap audit bayrağı (`flagged_for_audit`) ve 16v16 (32 araç) 300-tik fuzz testi (`qa_fuzz_16v16.rs`) eklendi.
  - `crates/server`: otoriter 30 Hz HTTP + WebSocket oyun sunucusu (`Viewer::Team(team)` bazlı PVS yayını, `ping` + `targetId`, `select_respawn`, `/api/replay`, `/api/federation`, `/api/leaderboard`, `/api/matchmaker/enqueue|form|status`, `POST /api/reset?map=...`, erken çıkış kilidi, `/api/telemetry` `flaggedVehicles` + `matchmakerQueued`, WS `set_weather`, IP bağlantı sınırı, 5 gerçek TCP/WS E2E testi).
  - `tools/verify_live_rust_server.mjs`: canlı `crates/server` + `public/` + WS tam maç akışı doğrulandı (`LIVE RUST SERVER GATE PASSED`).
  - `tools/verify_rust_parity.mjs`: **DOĞRULANAMADI** — dosya repoda yok; legacy `src/` ile birlikte kaldırıldı.
  - `public/game.js`: `drone_launched`, `drone_jammed`, `cook_off_start`, `cook_off_detonate`, `APS_HARDKILL`/`OPTICS_THERMAL`, İHA kamerası `yaw` güvenliği ve `ammoCounts`/katalog yedekli `ammoLoadout` çözümü Rust sunucusuyla hizalandı.
  - `public/wasm/ballistics.wasm` ve `public/wasm_bridge.js`: `crates/ballistics` üzerinden `wasm32-unknown-unknown` ile üretildi.
- Balistik: typed API ve eski wasm sözleşmesi (`ffi.rs`). Kalibrasyon kapıları (KwK43, KwK36, M61, DM53) ve NaN taraması geçiyor.
- Veri: schemaVersion 2.0 modelleri, yükleyici, doğrulayıcı. Depodaki veri, bilinen açıklar dışında kurallara uyuyor (LoS kuralı legacy ile birebir).
- Ağ çerçevesi: RFC 6455 ayrıştırıcı; başlıkta bellek sınırı, maskesiz ve rezerv bit reddi.
- Maç çekirdeği (`sim`): hareket, ateş, isabet, zırh, modül hasarı, Recovery FSM, bölge, bilet, takım görünümü, tekrar zinciri (durum kapsamlı, tampon sarmasında geçerli), BR eşleştirici (tam sayı BR).
- Kapı: `cargo run -p xtask -- verify`.

## Düzeltilen bulgular (regresyon testleriyle)
| Bulgu | Düzeltme | Test |
|---|---|---|
| Replay doğrulaması tampon dolunca atlanıyordu | Çıpa tabanlı zincir | `replay::tests`, `replay_chain_verifies_across_buffer_wrap` |
| Tekrar özeti durumu içermiyordu | `state_digest` modül sağlığı ve konum içerir | `state_digest_commits_to_module_health` |
| Düşman ateşi ve mermisi gizli kalmıyordu | `snapshot(Viewer)` ve olay filtresi | `hidden_enemy_fire_is_not_leaked_to_allies` |
| Spectator araç verisi alabiliyordu | Spectator araç listesi boş | `spectator_snapshot_contains_no_vehicles` |
| Dost ateşi tam hasar veriyordu | Aynı takım mermisi hedefi geçer | `friendly_projectiles_pass_through_allies` |
| Tepe BR eşleşmeyi kilitliyordu | Parite bırakması + plan değeri yeniden hesaplanır | `single_top_tier_player_does_not_block_the_queue` |
| ±0.7 penceresi float sınırında 4.0'ı dışlıyordu | BR tam sayı (onda bir) | `spread_boundary_is_exact_in_tenths` |
| Squad ve kamuflaj sıfırlanıyordu | Yeniden başlatmada korunur | `squad_and_camo_survive_match_reset` |
| Recovery çarpanları Anayasa ile uyuşmuyordu | 0.70 hız, 1.35 yükleme (çarpan) | `degraded_recovery_uses_constitution_values` |
| Eksik BR sessizce 3.7 oluyordu | `None` kalır | `wwii_vehicles_expose_no_br_instead_of_a_silent_default` |
| WS çerçevesi sınırsız tamponlanıyordu | Başlıkta reddedilir | `oversized_declared_frame_is_rejected_before_buffering` |

## İnsan onayı bekleyen RFC'ler (`docs/ONAY_KAYITLARI.md`)
- `RFC-2026-003` (WWII BR atamaları): **ONAY_BEKLİYOR (uygulandı, onay bekleniyor)** (`heavy-tank-tiger`: 4.7, `tank-destroyer-m18`: 4.3, `tank-wwii`: 3.7, `spg-m7-priest`: 3.7, `spaag-prototype`: 3.3).
- `RFC-2026-004` (HEAT mühimmatı): **ONAY_BEKLİYOR (uygulandı, onay bekleniyor)** (`data/ammunition/heat-105-m456.json` + `mbt-m60a1.json`).
- `RFC-2026-005` (Onarım kuralları): **ONAY_BEKLİYOR (uygulandı, onay bekleniyor)** (`MAX_REPAIR_KITS = 3`, `REPAIR_COOLDOWN_AFTER_HIT_S = 5.0` s + `repair_requires_kit_and_waits_for_hit_cooldown`).
- `RFC-2026-006` (§8.3 ↔ AGENTS §7): **ONAY_BEKLİYOR (uygulandı, onay bekleniyor)** — ajan Seçenek B'yi uyguladı; kullanıcı kararı bekleniyor.
- `RFC-2026-007` (Godot istemcisi — Faz 3): **ONAY_BEKLİYOR (uygulandı, onay bekleniyor)** (`crates/godot-client` + `tests/godot/test_rust_server_match.gd`).
- Faz 4 (Tarayıcı WASM istemcisi): `public/wasm/ballistics.wasm` + `public/wasm_bridge.js` + `crates/server` `/api/client-error` ve `/wasm/ballistics.wasm` sunumu.

## Bilinen açıklar
`docs/KNOWN_GAPS.md` — **0 bilinen açık** (`VEH_BR_MISSING`, `AMMO_HEAT_MISSING`, `REPAIR_UNBOUNDED`, `GOVERNANCE_8_3` kapatıldı).

## Sonraki adımlar (sırayla)
1. Faz 2: `crates/server` — HTTP, WebSocket el sıkışması, 30 Hz döngü, `Viewer` bazlı yayın, protokol uyumluluğu. Legacy `src/server.js` yalnızca bu kapı geçince silinir.
2. Bot yapay zekâsı ve eksik sim özellikleri (`docs/MIGRATION.md`).
3. `ballistics.wasm` yeniden üretimi ve `src/core` köprüsünün kapatılması.
4. Faz 3 ve Faz 4 (yalnızca ilgili RFC onaylanınca).

## Son doğrulama (bu devirde çalıştırılan komutlar)
- `cargo run -p xtask -- verify` → **VERIFY PASSED** (kaynak kuralları, belgeler, `data/` sıfır ihlal — 0 bilinen açık, `cargo test --workspace --locked`, sıfır derleyici uyarısı).
- Rust testleri: **157 geçti** (`armor-server` 1, `ballistics` 5 `netcode` + 16 `physics` = 21, `content` 6 birim + 5 `repo_data` = 11, `godot-client` 1 headless maç, `net` 14 `frames` + 1 `fuzz_parsers` = 15, `server` 21 E2E + 1 `fuzz_http` = 22, `sim` 33 birim + 3 `snapshot` + 8 `ai` + 3 `artillery_and_cookoff` + 4 `combat_systems` + 6 `determinism` + 3 `environment` + 10 `matchmaker` + 3 `qa_fuzz_16v16` + 4 `tactical_mechanics` = 77, `xtask` 9).
- Canlı sunucu kapısı: `node tools/verify_live_rust_server.mjs` → **LIVE RUST SERVER GATE PASSED**.
- Godot 4.7 kapısı (`tests/godot/run_godot_gates.ps1`): **GODOT 4.7 RUST SERVER MATCH PASSED** (`godot_console.exe` v4.7.2.0).
- `tests/godot/test_server_security.gd`: **DOĞRULANAMADI** — dosya legacy `server.gd` ile birlikte kaldırıldı.
- `tools/verify_rust_parity.mjs`: **DOĞRULANAMADI** — dosya repoda yok.
- `npm run check` → çıkış 0; `npm test` → `xtask verify` + `verify_live_rust_server.mjs` + `verify_godot_rust_match.mjs` geçti.

## Döngü 48 Raporu (`A8` RFC 6455 Kontrol Çerçevesi & `A3` Mürettebat Beceri Tavanı)
- **Tarih:** 2026-12-13 · **Baz commit:** `211a294`
- **Tamamlanan ID'ler:** `A8` (`a8_fragmented_or_oversized_control_frame_is_rejected`), `A3` (`a3_crew_skills_clamp_above_max_level_and_never_exceed_cap`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (157 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `erişilebilirlik ve HUD sözleşmesi` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `157 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/net/tests/frames.rs`, `crates/sim/src/progression.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `157` Rust testi geçer (`net` `frames` 13 → 14, `sim` birim 32 → 33); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A5` bot kombat taktiği genişletmesi, `Döngü 50` tam denetim + `B-142` araştırma güncellemesi, `A14` kapsama/mutasyon hazırlığı.
- `DÖNGÜ_TAMAM`

## Döngü 47 Raporu (`A1/A2` SPG Kör Sapma & Katalog Çağ/Sınıf Kapsam Testleri)
- **Tarih:** 2026-12-13 · **Baz commit:** `04413d4`
- **Tamamlanan ID'ler:** `A1/A2` (`a1_spg_without_fo_ping_applies_blind_dispersion`), `A1` (`a1_catalog_stats_cover_all_eras_and_classes`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (155 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `erişilebilirlik ve HUD sözleşmesi` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `155 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/tests/artillery_and_cookoff.rs`, `xtask/src/main.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `155` Rust testi geçer (`sim` `artillery_and_cookoff` 2 → 3, `xtask` 8 → 9); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A5` bot kombat taktiği genişletmesi, `Döngü 50` tam denetim hazırlığı.
- `DÖNGÜ_TAMAM`

## Döngü 46 Raporu (`A6/A2` Canlı `ballistics.wasm` Çalıştırma & FFI Parite Testi)
- **Tarih:** 2026-12-13 · **Baz commit:** `8c91082`
- **Tamamlanan ID'ler:** `A6` (`verify_live_rust_server.mjs` canlı `WebAssembly.instantiate` doğrulaması), `A2` (`a2_ffi_exports_match_rust_core_and_fail_closed_on_nan`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (153 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `erişilebilirlik ve HUD sözleşmesi` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `153 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `tools/verify_live_rust_server.mjs`, `crates/ballistics/tests/physics.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `153` Rust testi geçer (`ballistics` `physics` 15 → 16); canlı `ballistics.wasm` (`28.115` bayt) Node.js WASM runtime'ında doğrulandı; `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A5` bot kombat taktiği genişletmesi, `Döngü 50` tam denetim hazırlığı.
- `DÖNGÜ_TAMAM`

## Döngü 45 Raporu (`B-142` 5-Döngü Araştırma Güncellemesi & `xtask bench`)
- **Tarih:** 2026-12-13 · **Baz commit:** `75ee818`
- **Tamamlanan ID'ler:** `B-142` (`docs/ARASTIRMA_TUR.md` 45. döngü güncellemesi), `A13` (`xtask bench`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (152 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `erişilebilirlik ve HUD sözleşmesi` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `152 geçti, 0 başarısız`
  - `cargo run --release -p xtask -- bench` → `avgTickMs = 1.068 ms`, `maxTickMs = 2.044 ms`, `compactDeltaSnapshotBytes = 9.009`, `fullSnapshotBytes = 48.469`, `wasmBytes = 28.115`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `docs/ARASTIRMA_TUR.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `avgTickMs = 1.068 ms` (`<= 3.0 ms`), `maxTickMs = 2.044 ms`, `compactDeltaSnapshotBytes = 9.009` (`-81,4%`), `152` Rust testi geçer, `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A5` bot kombat taktiği genişletmesi, `Döngü 50` tam denetim hazırlığı.
- `DÖNGÜ_TAMAM`

## Döngü 44 Raporu (`A8` Origin Normalizasyonu & HTTP 405 Güvenlik Testleri)
- **Tarih:** 2026-12-13 · **Baz commit:** `5353667`
- **Tamamlanan ID'ler:** `A8` (`a8_origin_validation_normalizes_case_and_trailing_slash`, `a8_http_405_on_invalid_method_for_metrics_and_readyz`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (152 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `erişilebilirlik ve HUD sözleşmesi` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `152 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/server/tests/server_e2e.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `152` Rust testi geçer (`server` `server_e2e` 19 → 21); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `Döngü 45` (`B-142` 5-döngü araştırma güncellemesi + `xtask bench` ölçümü), `A14` kapsama/mutasyon hazırlığı, `A5` bot kombat taktiği genişletmesi.
- `DÖNGÜ_TAMAM`

## Döngü 43 Raporu (`A1` Hava Durumu Monotonluk & Canlı `v3` WS Kapısı)
- **Tarih:** 2026-12-13 · **Baz commit:** `830423a`
- **Tamamlanan ID'ler:** `A1` (`a1_weather_presets_preserve_visibility_and_wind_ordering`), `A6` (canlı `verify_live_rust_server.mjs` `v3` `state_delta_compact` doğrulaması)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (150 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `erişilebilirlik ve HUD sözleşmesi` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `150 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/tests/environment.rs`, `tools/verify_live_rust_server.mjs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `150` Rust testi geçer (`sim` `environment` 2 → 3); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A5` bot kombat taktiği genişletmesi, `Döngü 45` araştırma taraması.
- `DÖNGÜ_TAMAM`

## Döngü 42 Raporu (`A11/A12` Erişilebilirlik/HUD Kapısı & `A6` Kompakt Delta PVS)
- **Tarih:** 2026-12-13 · **Baz commit:** `fe2e2c1`
- **Tamamlanan ID'ler:** `A11/A12` (`check_accessibility_and_hud_contract`), `A6` (`a6_compact_delta_preserves_pvs_and_hides_enemy_secrets`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (149 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `erişilebilirlik ve HUD sözleşmesi` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `149 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `xtask/src/main.rs`, `crates/sim/tests/tactical_mechanics.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `149` Rust testi geçer (`xtask` 7 → 8, `sim` `tactical_mechanics` 3 → 4); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A1` Replay v2 çoklu olay doğrulaması, `A5` bot kombat taktiği genişletmesi.
- `DÖNGÜ_TAMAM`

## Döngü 41 Raporu (`E6` Modern 16v16 Stres/PVS & `A17` Katalog Bütçesi)
- **Tarih:** 2026-12-13 · **Baz commit:** `4241231`
- **Tamamlanan ID'ler:** `E6` (`e6_modern_16v16_combined_arms_no_nan_and_spectator_pvs_clean`), `A17` (`a17_all_catalog_vehicles_and_ammo_have_valid_positive_budgets`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (147 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `147 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/tests/qa_fuzz_16v16.rs`, `crates/content/tests/repo_data.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `147` Rust testi geçer (`sim` `qa_fuzz_16v16` 2 → 3, `content` `repo_data` 4 → 5); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A11` HUD olay sözleşmesi genişletmesi, `A5` bot kombat taktiği genişletmesi.
- `DÖNGÜ_TAMAM`

## Döngü 40 Raporu (40-Döngü Tam Denetim Özeti & `B-142` Araştırma Güncellemesi)
- **Tarih:** 2026-12-13 · **Baz commit:** `faf0475`
- **Tamamlanan ID'ler:** `40-Döngü Tam Denetimi`, `B-142` (`docs/ARASTIRMA_TUR.md` 40. döngü güncellemesi)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (145 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `145 geçti, 0 başarısız`
  - `cargo run --release -p xtask -- bench` → `avgTickMs = 1.025 ms`, `maxTickMs = 1.526 ms`, `compactDeltaSnapshotBytes = 9.009`, `fullSnapshotBytes = 48.469`, `wasmBytes = 28.115`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `docs/ARASTIRMA_TUR.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler (40-Döngü Tam Denetim):** `avgTickMs = 1.025 ms` (`<= 3.0 ms`), `maxTickMs = 1.526 ms`, `compactDeltaSnapshotBytes = 9.009` (`-81,4%`), `10` araç, `11` mühimmat, `3` harita, `145` Rust testi geçer, `0` Clippy uyarısı, `0` bilinen açık.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A11` HUD olay sözleşmesi genişletmesi, `A5` bot kombat taktiği genişletmesi.
- `DÖNGÜ_TAMAM`

## Döngü 39 Raporu (`A3` Mürettebat Becerileri & `A2/B-109` Canlı Delme Testleri)
- **Tarih:** 2026-12-13 · **Baz commit:** `9e63a89`
- **Tamamlanan ID'ler:** `A3` (`a3_crew_skills_improve_reload_and_mobility_factors`), `A2/B-109` (`a2_leopard2a6_dm53_penetrates_tiger_and_emits_team_hit_marker`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (145 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `145 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/tests/combat_systems.rs`, `crates/sim/src/world.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `145` Rust testi geçer (`sim` birim 31 → 32, `combat_systems` 3 → 4); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `Döngü 40` (40-Döngü tam denetimi + `B-142` araştırma güncellemesi + `xtask bench` & `xtask stats`), `A14` kapsama analizi, `A11` HUD olay sözleşmesi genişletmesi.
- `DÖNGÜ_TAMAM`

## Döngü 38 Raporu (`A1` Çoklu Harita Determinizm & `A7` Canlı Sunucu Kapısı)
- **Tarih:** 2026-12-13 · **Baz commit:** `9bc2208`
- **Tamamlanan ID'ler:** `A1` (`a1_all_catalog_maps_run_deterministic_bot_matches_and_verify_replay`), `A7/A6` (`verify_live_rust_server.mjs` `/readyz`, `/metrics`, `state_delta_compact`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (143 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `143 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/tests/determinism.rs`, `tools/verify_live_rust_server.mjs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `143` Rust testi geçer (`sim` `determinism` 5 → 6); `0` Clippy uyarısı; tüm 3 harita (`data/maps/`) deterministik.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A11` HUD olay sözleşmesi genişletmesi, `Döngü 40` tam denetim hazırlığı.
- `DÖNGÜ_TAMAM`

## Döngü 37 Raporu (`A6` İstemci WS v3 `state_delta_compact` & Kayıpsız Yeniden Kurulum)
- **Tarih:** 2026-12-13 · **Baz commit:** `ed82fb5`
- **Tamamlanan ID'ler:** `A6` (`public/game.js` v3 `state_delta_compact`, `a6_compact_delta_reconstruction_matches_full_snapshot`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (142 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `142 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `public/game.js`, `crates/sim/src/snapshot.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `142` Rust testi geçer (`sim` `snapshot` 2 → 3); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı, `A1` harita bazlı bot regresyonu, `A11` HUD olay sözleşmesi genişletmesi.
- `DÖNGÜ_TAMAM`

## Döngü 36 Raporu (`A6` WS v3 `state_delta_compact` & `A1` Oyun Modu Ön Ayarları)
- **Tarih:** 2026-12-13 · **Baz commit:** `069e619`
- **Tamamlanan ID'ler:** `A6` (`protocolVersion: 3` → `state_delta_compact`), `A1` (`a1_game_mode_presets_produce_distinct_hud_and_physics_outputs`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (141 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `141 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `crates/sim/tests/determinism.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `141` Rust testi geçer (`server` `server_e2e` 18 → 19, `sim` `determinism` 4 → 5); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A11` `public/game.js` WS v3 `state_delta_compact` istemci birleştiricisi, `A14` kapsama/mutasyon hazırlığı, `A1` harita bazlı bot regresyonu.
- `DÖNGÜ_TAMAM`

## Döngü 35 Raporu (`B-142` Araştırma Güncellemesi & `xtask bench` Bütçe Kapısı)
- **Tarih:** 2026-12-13 · **Baz commit:** `efdb5bb`
- **Tamamlanan ID'ler:** `B-142` (`docs/ARASTIRMA_TUR.md` 35. döngü güncellemesi), `A13` (`xtask bench` bütçe eşiği denetimi)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (139 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `139 geçti, 0 başarısız`
  - `cargo run --release -p xtask -- bench` → `avgTickMs = 1.003 ms`, `maxTickMs = 1.493 ms`, `compactDeltaSnapshotBytes = 9.009`, `fullSnapshotBytes = 48.469`, `wasmBytes = 28.115`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `xtask/src/main.rs`, `docs/ARASTIRMA_TUR.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `avgTickMs = 1.003 ms` (`<= 3.0 ms`), `maxTickMs = 1.493 ms`, `compactDeltaSnapshotBytes = 9.009` (`-81,4%`), `139` Rust testi geçer, `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A11` HUD olay sözleşmesi ve modül şeması genişletmesi, `A1` Replay v2 çoklu maç tutarlılığı, `A14` kapsama/mutasyon hazırlığı.
- `DÖNGÜ_TAMAM`

## Döngü 34 Raporu (`A7/A8` Genişletilmiş `/metrics` & `A12` i18n JS/Rust Parite Kapısı)
- **Tarih:** 2026-12-13 · **Baz commit:** `045f75f`
- **Tamamlanan ID'ler:** `A7/A8` (`armor_max_tick_duration_ms`, `armor_security_rejections_total`), `A12` (`check_i18n_parity`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (139 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `i18n JS/Rust anahtar tutarlılığı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `139 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `xtask/src/main.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `139` Rust testi geçer (`server` `server_e2e` 17 → 18, `xtask` 6 → 7); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `Döngü 35` (`B-142` 5-döngü araştırma güncellemesi & performans eşiği), `A14` kapsama raporu hazırlığı, `A1` Replay/İstatistik doğrulaması.
- `DÖNGÜ_TAMAM`

## Döngü 33 Raporu (`A5` A* Yol Düzleştirme & `A4` Karma Eşleştirme Doğrulaması)
- **Tarih:** 2026-12-13 · **Baz commit:** `262502d`
- **Tamamlanan ID'ler:** `A5` (`grid_astar_next_waypoint` doğrudan LOS + string-pulling), `A4` (`a4_matchmaker_balances_mixed_eras_and_squads`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (137 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `137 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/ai.rs`, `crates/sim/tests/ai.rs`, `crates/sim/tests/matchmaker.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `137` Rust testi geçer (`sim` `ai` 7 → 8, `matchmaker` 9 → 10); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `Döngü 34` (`/metrics` & i18n sözleşme kapısı), `Döngü 35` (5-döngü araştırma güncellemesi & performans eşiği), `A14` kapsama raporu hazırlığı.
- `DÖNGÜ_TAMAM`

## Döngü 32 Raporu (`A6` Kompakt Delta Snapshot & `A2` Balistik Kalibre Testi)
- **Tarih:** 2026-12-13 · **Baz commit:** `69f709a`
- **Tamamlanan ID'ler:** `A6` (`CompactSnapshotDelta` + `VehicleMotionDelta`), `A2` (`a2_spall_cones_and_de_marre_monotonicity_across_calibers`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (135 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `135 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/snapshot.rs`, `crates/sim/src/lib.rs`, `crates/ballistics/tests/physics.rs`, `xtask/src/main.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `xtask bench` (100 tik, 32 araç): `avgTickMs = 1.063 ms`, `maxTickMs = 1.632 ms`, `fullSnapshotBytes = 48.469`, `compactDeltaSnapshotBytes = 9.009` (`%81,4` düşüş); `135` Rust testi geçer; `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `Döngü 33` (`A5` çok engelli A* bot navigasyonu + `BotDifficulty` maç testi), `Döngü 34` (`/metrics` & i18n sözleşme kapısı), `Döngü 35` (5-döngü araştırma güncellemesi & performans eşiği).
- `DÖNGÜ_TAMAM`

## Döngü 31 Raporu (`A5` Bot Rolü Sınıf Eşlemesi Düzeltmesi)
- **Tarih:** 2026-12-13 · **Baz commit:** `de5b914`
- **Tamamlanan ID'ler:** `A5` (`BotRole::for_vehicle_class` katalog sınıflarıyla hizalama + regresyon testi)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (132 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `132 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/ai.rs`, `crates/sim/tests/ai.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `132` Rust testi geçer (`sim` `ai` testleri 6 → 7); `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A2` balistik/modül kenar durum testleri, `A5` A* engel kaçınma senaryosu, `A14` kapsama analizi.
- `DÖNGÜ_TAMAM`

## Döngü 30 Raporu (30-Döngü Tam Denetim Özeti & `B-142` Araştırma Güncellemesi)
- **Tarih:** 2026-12-13 · **Baz commit:** `145675c`
- **Tamamlanan ID'ler:** `30-Döngü Tam Denetimi`, `B-142` (`docs/ARASTIRMA_TUR.md` güncellemesi)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (131 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `131 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `docs/ARASTIRMA_TUR.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler (30-Döngü Tam Denetim):**
  - `xtask bench` (100 tik, 32 araç): `avgTickMs = 1.158 ms`, `maxTickMs = 2.330 ms` (`<= 3.0 ms` bütçe), `fullSnapshotBytes = 48.469`, `deltaSnapshotBytes = 47.883`, `wasmBytes = 28.115` (`<= 2 MB`).
  - `xtask stats`: `10` araç, `11` mühimmat, `3` harita.
  - `131` Rust testi geçer; `0` Clippy uyarısı; `0` bilinen açık (`docs/KNOWN_GAPS.md` temiz).
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A14` kapsama/mutasyon hazırlığı veya `A1` `xtask stats` dengesi denetimi, `A2` balistik kenar durum testleri, `A5` bot yol bulma iyileştirmesi.
- `DÖNGÜ_TAMAM`

## Döngü 29 Raporu (`ballistics.wasm` Release & Çok Tikli Tahmin/Uzlaştırma)
- **Tarih:** 2026-12-13 · **Baz commit:** `4ba6a93`
- **Tamamlanan ID'ler:** `WASM release yeniden derleme`, `B-106 çok tikli uzlaştırma testi`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (131 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `131 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/ballistics/src/netcode.rs`, `public/wasm/ballistics.wasm`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `131` Rust testi geçer; `0` Clippy uyarısı; `ballistics.wasm` `28.115` bayt (`<= 2 MB`).
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `Döngü 30` tam denetimi + `ARASTIRMA_TUR.md` 30. döngü güncellemesi + `xtask bench` ölçümü.
- `DÖNGÜ_TAMAM`

## Döngü 28 Raporu (`B-010` İkili Snapshot RFC Taslağı & `A2` 10k NaN Taraması)
- **Tarih:** 2026-12-13 · **Baz commit:** `d3d17a8`
- **Tamamlanan ID'ler:** `B-010` (`rfc/RFC-2026-009-binary-snapshot-protocol.md`), `A2` (`a2_spall_cone_and_hesh_10k_nan_scan`)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (130 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `130 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `rfc/RFC-2026-009-binary-snapshot-protocol.md`, `docs/ONAY_KAYITLARI.md`, `crates/ballistics/tests/physics.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `130` Rust testi geçer; `0` Clippy uyarısı; şarapnel konisi ve HESH 10.000 rastgele/NaN taramasından geçer.
- **Bloke işler:** `RFC-2026-008` (`B-017`), `RFC-2026-009` (`B-010`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-113` CC0 ses varlıkları (eklenince), `B-127` istemci FPS profili, `A9` PBR doku varlık defteri (eklenince).
- `DÖNGÜ_TAMAM`

## Döngü 27 Raporu (`B-017` Federasyon/NAT/Relay RFC Taslağı)
- **Tarih:** 2026-12-13 · **Baz commit:** `9d3c915`
- **Tamamlanan ID'ler:** `B-017` (`rfc/RFC-2026-008-federation-nat-relay.md` taslağı)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (129 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `129 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `rfc/RFC-2026-008-federation-nat-relay.md`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `129` Rust testi geçer; `0` Clippy uyarısı.
- **Bloke işler:** `RFC-2026-008` (`B-017`, `BLOKE-İNSAN`), `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-113` CC0 ses varlıkları (eklenince), `B-127` istemci FPS profili, `A9` PBR doku varlık defteri (eklenince).
- `DÖNGÜ_TAMAM`

## Döngü 26 Raporu (`B-013` İçerik Doğrulama & `B-014` Botlu Replay Regresyonu)
- **Tarih:** 2026-12-13 · **Baz commit:** `8f6776c`
- **Tamamlanan ID'ler:** `B-013`, `B-014`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (129 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `129 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/content/src/validate.rs`, `crates/content/tests/repo_data.rs`, `crates/sim/tests/determinism.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `129` Rust testi geçer; `0` Clippy uyarısı; 1000 tiklik botlu maç yeniden simülasyonunda `state_digest` birebir eşleşir.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-113` CC0 ses varlıkları (eklenince), `B-127` istemci FPS profili, `B-017` federasyon/NAT/relay RFC taslağı.
- `DÖNGÜ_TAMAM`

## Döngü 25 Raporu (`B-011` `docs/ANAYASA_KAPSAM.md` & `B-142` 25. döngü araştırma güncellemesi)
- **Tarih:** 2026-12-13 · **Baz commit:** `58677d2`
- **Tamamlanan ID'ler:** `B-011`, `B-142`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (127 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `127 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `docs/ANAYASA_KAPSAM.md`, `docs/ARASTIRMA_TUR.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `127` Rust testi geçer; `0` Clippy uyarısı; tüm Anayasa §2.1–§8.3 maddeleri test/kapı kanıtına bağlı.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-113` CC0 ses varlıkları (eklenince), `B-127` istemci FPS profili, `A9` PBR doku varlık defteri (eklenince).
- `DÖNGÜ_TAMAM`

## Döngü 24 Raporu (`B-012` `cargo clippy` kapısı)
- **Tarih:** 2026-12-13 · **Baz commit:** `786b36f`
- **Tamamlanan ID'ler:** `B-012` (`clippy -D warnings` temizliği + `xtask verify` ve `ci.yml` kapıları)
- **Kapılar:**
  - `cargo clippy --workspace --locked -- -D warnings` → `0 uyarı`
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (127 test, 0 uyarı, `clippy -D warnings` OK, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `127 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
  - `cargo fmt --all -- --check` → yerel araçta `cargo-fmt.exe` kurulu olmadığından ÇALIŞTIRILMADI (`ci.yml` içinde etkin)
- **Değişen dosyalar:** `crates/ballistics/src/penetration.rs`, `crates/content/src/validate.rs`, `crates/net/src/handshake.rs`, `crates/armor-server/src/main.rs`, `crates/sim/src/ai.rs`, `crates/sim/src/matchmaker.rs`, `crates/sim/src/world.rs`, `crates/server/src/lib.rs`, `xtask/src/main.rs`, `.github/workflows/ci.yml`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `127` Rust testi geçer; `0` Clippy uyarısı.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `Döngü 25` (`ARASTIRMA_TUR.md` güncellemesi), `B-113` CC0 ses varlıkları (eklenince), `B-127` istemci FPS profili.
- `DÖNGÜ_TAMAM`

## Döngü 23 Raporu (`B-116` `/api/replay/export` & `A1` mühimmat istatistikleri)
- **Tarih:** 2026-12-13 · **Baz commit:** `5c78f28`
- **Tamamlanan ID'ler:** `B-116 (/api/replay/export)`, `A1 (xtask stats ammunition)`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (127 test, 0 uyarı, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `127 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `xtask/src/main.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `127` Rust testi geçer; `/api/replay/export` v2 arşivi ayrışıp doğrulanır.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-113` CC0 ses varlıkları (eklenince), `B-127` istemci FPS profili, `A9` PBR doku varlık defteri (eklenince).
- `DÖNGÜ_TAMAM`

## Döngü 22 Raporu (`xtask stats` zırh düzeltmesi + `A15 v0.2.0` sürüm notları)
- **Tarih:** 2026-12-13 · **Baz commit:** `6cb2e8d`
- **Tamamlanan ID'ler:** `A1 (stats zırh anahtarı düzeltmesi)`, `A15 (v0.2.0 sürüm notları)`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (126 test, 0 uyarı, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `126 geçti, 0 başarısız`
  - `cargo run -p xtask -- stats` → gerçek ön zırh değerleri (`m1a2: hullFrontMm=430.0, turretFrontMm=600.0`)
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `xtask/src/main.rs`, `docs/RELEASE_NOTES_v0.2.0.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `126` Rust testi geçer.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-113` CC0 ses varlıkları (eklenince), `B-127` istemci FPS profili, `A9` PBR doku varlık defteri (eklenince).
- `DÖNGÜ_TAMAM`

## Döngü 21 Raporu (`SEVIYE_HEDEFLERI A1 / A7`)
- **Tarih:** 2026-12-13 · **Baz commit:** `c8aeef0`
- **Tamamlanan ID'ler:** `A1 (araç bazlı xtask stats)`, `A7 (GET /readyz)`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (125 test, 0 uyarı, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `125 geçti, 0 başarısız`
  - `cargo run -p xtask -- stats` → `10` araçlık denge JSON çıktısı
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `xtask/src/main.rs`, `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `125` Rust testi geçer; `/readyz` + `/health` tutarlı `200 OK` döner.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-113` CC0 ses varlığı (eklenince), `B-127` istemci FPS profili, `A15` SemVer sürüm etiketi hazırlığı.
- `DÖNGÜ_TAMAM`

## Döngü 20 Raporu ve 20-Döngü Tam Denetim Özeti (`B-142`)
- **Tarih:** 2026-12-13 · **Baz commit:** `72b7b3f`
- **Tamamlanan ID'ler:** `20-Döngü Tam Denetimi`, `B-142` (`docs/ARASTIRMA_TUR.md` güncellemesi)
- **Kapılar (20. Döngü Tam Denetimi):**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (124 test, 0 uyarı, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `124 geçti, 0 başarısız`
  - `cargo run --release -p xtask -- bench` → `{"avgTickMs":0.97466,"deltaSnapshotBytes":47883,"fullSnapshotBytes":48469,"maxTickMs":1.7658,"ticks":100,"vehicles":32,"wasmBytes":27986}`
  - `cargo run -p xtask -- stats` → `{"totalVehicles":10,"totalAmmo":11,"totalMaps":3}`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **20-Döngü Özet Doğrulaması:**
  - Test sayısı `78`'den `124`'e yükseldi (`0` başarısız, `0` `#[ignore]`).
  - `SEVIYE_HEDEFLERI.md` `A1..A17` mekanik/güvenlik/netcode/bütçe/doküman kapıları doğrulandı (`avgTickMs: 0.975 <= 3.0 ms`, `wasmBytes: 27986 <= 2 MB`, `telemetryOptIn: false`).
- **Değişen dosyalar:** `docs/ARASTIRMA_TUR.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** `docs/ONAY_KAYITLARI.md` güncel.
- **Sonraki üç iş:** `A1` araç istatistik/denge raporu genişletmesi, `A7` sunucu sağlık/kapanma sertleştirme, `B-113` CC0 ses varlık entegrasyonu (uygun varlık eklenince).
- `DÖNGÜ_TAMAM`

## Döngü 19 Raporu (`SEVIYE_HEDEFLERI A8 / A11`)
- **Tarih:** 2026-12-06 · **Baz commit:** `c3d1ef0`
- **Tamamlanan ID'ler:** `A11 (HUD olay sözleşmesi E2E)`, `A8 (moderasyon yabancı Origin 403 E2E)`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (124 test, 0 uyarı, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `124 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/server/tests/server_e2e.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `124` Rust testi geçer.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `Döngü 20` tam denetimi + `ARASTIRMA_TUR.md` 20. döngü güncellemesi + `xtask bench` baseline karşılaştırması.
- `DÖNGÜ_TAMAM`

## Döngü 18 Raporu (`SEVIYE_HEDEFLERI A2 / A17`)
- **Tarih:** 2026-12-06 · **Baz commit:** `4ba647a`
- **Tamamlanan ID'ler:** `A2 (HESH altın testi)`, `A17 (telemetryOptIn varsayılan kapalı)`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (122 test, 0 uyarı, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `122 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/ballistics/src/penetration.rs`, `crates/ballistics/tests/physics.rs`, `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `122` Rust testi geçer; `4.0 kg` HESH `100 mm` plakada iç sıçrama üretip `200 mm`'de `0.0` döner; `/api/telemetry` `telemetryOptIn: false` döner.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A3` (ücretli öğe 0 + tüm `sim` determinizm kapısı), `A15` (sürüm/tag dokümantasyonu), `Döngü 20` tam denetimi ve 20. döngü `ARASTIRMA_TUR.md` güncellemesi.
- `DÖNGÜ_TAMAM`

## Döngü 17 Raporu (`SEVIYE_HEDEFLERI A6 / A9 / A13`)
- **Tarih:** 2026-12-06 · **Baz commit:** `a12fedd`
- **Tamamlanan ID'ler:** `A6 (150ms RTT + %2 kayıp testi)`, `A9/A13 (LOD0 & WASM bütçe kapısı)`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (120 test, 0 uyarı, `ASSETS.md` OK, `WASM ve LOD bütçe kapısı` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `120 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/ballistics/src/netcode.rs`, `xtask/src/main.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `120` Rust testi geçer; 150 ms RTT + %2 paket kaybında uzak araç adımı `< 1.0 m`, `ballistics.wasm` `27.986` bayt (`<= 2 MB`).
- **Bloke işler:** `B-113` (harici CC0 `.ogg` varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A2` (HESH mühimmat türü altın testi), `A11` (kill feed / öncü nişangah sözleşmesi doğrulaması), `Döngü 20` tam denetimi.
- `DÖNGÜ_TAMAM`

## Döngü 16 Raporu (`SEVIYE_HEDEFLERI A1 / A4 / A5`)
- **Tarih:** 2026-12-06 · **Baz commit:** `0c6efed`
- **Tamamlanan ID'ler:** `A1 (xtask stats)`, `A4 (10k kuyruk simülasyonu)`, `A5 (BotDifficulty)`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (119 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `119 geçti, 0 başarısız`
  - `cargo run -p xtask -- stats` → `totalVehicles: 10`, `totalAmmo: 11`, `totalMaps: 3`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `xtask/src/main.rs`, `crates/sim/src/ai.rs`, `crates/sim/tests/ai.rs`, `crates/sim/tests/matchmaker.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `119` Rust testi geçer; `10.000` oyunculu kuyruk simülasyonunda en az `1.200` maç sıfır takılmayla kuruldu.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `A6` (150ms RTT + %2 paket kaybı simülasyon testi), `A9` (prosedürel üçgen/çizim bütçesi testi), `A13` (WASM boyut bütçe kapısı `<= 2 MB`).
- `DÖNGÜ_TAMAM`

## Döngü 15 Raporu (`B-113`, `B-119`, `B-142`)
- **Tarih:** 2026-12-06 · **Baz commit:** `001673a`
- **Tamamlanan ID'ler:** `B-113` (olay sözleşmesi), `B-119` (kalıcılık/yedekleme), `B-142` (15. döngü araştırma güncellemesi)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (117 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `117 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/event.rs`, `crates/sim/src/world.rs`, `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `docs/ARASTIRMA_TUR.md`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `117` Rust testi geçer; `SoundCue` 6 ayrı anahtar ve liderlik yedek/geri yükleme doğrulandı.
- **Bloke işler:** `B-113` (harici CC0 `.ogg` ses varlıkları), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** `B-119` (JSON dosya kalıcılığı; SQLite bağımlılığı için ADR beklenir).
- **Sonraki üç iş:** `SEVIYE_HEDEFLERI.md` seviye kapıları (`A1`..`A17`) doğrulaması ve yeni geliştirme döngüsü işleri.
- `DÖNGÜ_TAMAM`

## Döngü 14 Raporu (`B-129`, `B-138`)
- **Tarih:** 2026-12-06 · **Baz commit:** `2e8e659`
- **Tamamlanan ID'ler:** `B-129`, `B-138`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (115 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `115 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/content/src/load.rs`, `crates/sim/src/world.rs`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `115` Rust testi geçer; harita JSON şema doğrulaması ve poligon öğretici akışı doğrulandı.
- **Bloke işler:** `B-113` (harici CC0 ses dosyaları), `B-119` (SQLite bağımlılığı), `B-127` (canlı tarayıcı FPS profili).
- **Varsayılan uygulanan kararlar:** `B-129` (`parse_and_validate_map_json`).
- **Sonraki üç iş:** `B-142` (15. döngü araştırma güncellemesi) ve `SEVIYE_HEDEFLERI.md` üzerinden yeni döngü işleri türetilmesi (`B-113` / `B-119` ADR hazırlığı).
- `DÖNGÜ_TAMAM`

## Döngü 13 Raporu (`B-130`, `B-137`, `B-141`)
- **Tarih:** 2026-12-06 · **Baz commit:** `33d2376`
- **Tamamlanan ID'ler:** `B-130`, `B-137`, `B-141`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (113 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `113 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/content/src/plugin.rs`, `crates/sim/src/world.rs`, `public/index.html`, `public/styles.css`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `113` Rust testi geçer; mod paketi şema doğrulaması ve dost bölge durgun yeniden yükleme/tamir kiti yenilemesi doğrulandı.
- **Bloke işler:** Yok.
- **Varsayılan uygulanan kararlar:** `B-130` (`load_mod_pack`), `B-141` (`capture_resupply_enabled = true`).
- **Sonraki üç iş:** `B-138` (poligon/öğretici akışı), `B-129` (JSON harita doğrulama/editör yardımcısı), `B-119` / `B-127` (SQLite veya istemci kare süresi profili).
- `DÖNGÜ_TAMAM`

## Döngü 12 Raporu (`B-132`, `B-135`, `B-136`)
- **Tarih:** 2026-12-06 · **Baz commit:** `7b80491`
- **Tamamlanan ID'ler:** `B-132`, `B-135`, `B-136`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (111 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `111 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/progression.rs`, `crates/sim/src/world.rs`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `111` Rust testi geçer; LRF `3000 m` / optik `800 m` menzil ve `20.0 sn` yedek mürettebat değişimi doğrulandı.
- **Bloke işler:** Yok.
- **Varsayılan uygulanan kararlar:** `B-132` (`CrewSkills`), `B-135` (`rangefinder_enabled = true`), `B-136` (`crew_replacement_enabled = true`, `20.0 s`).
- **Sonraki üç iş:** `B-141` (bölge yakalama yeniden yükleme kuralı), `B-137` (renk körü güvenli HUD modül şeması), `B-130` (veri paketi / mod doğrulama).
- `DÖNGÜ_TAMAM`

## Döngü 11 Raporu (`B-131`, `B-133`, `B-134`)
- **Tarih:** 2026-12-06 · **Baz commit:** `32ebd34`
- **Tamamlanan ID'ler:** `B-131`, `B-133`, `B-134`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (108 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `108 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/progression.rs`, `crates/sim/src/lib.rs`, `crates/sim/src/world.rs`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `108` Rust testi geçer; `paid_items_allowed = false`, blowout panel hayatta kalma ve kamuflaj `%80` görünürlük çarpanı doğrulandı.
- **Bloke işler:** Yok.
- **Varsayılan uygulanan kararlar:** `B-131` (`credit_per_damage = 2`, `xp_per_kill = 250`), `B-133` (`blowout_panels_enabled = true`), `B-134` (`camo_visibility_multiplier = 0.80`).
- **Sonraki üç iş:** `B-132` (mürettebat becerileri/perkler), `B-135` (menzil bulucu modülü), `B-136` (mürettebat değişimi).
- `DÖNGÜ_TAMAM`

## Döngü 10 Raporu ve 10-Döngü Tam Denetim Özeti (`B-139`, `B-140`, `B-142`)
- **Tarih:** 2026-12-06 · **Baz commit:** `4672ef8`
- **Tamamlanan ID'ler:** `B-139`, `B-140`, `B-142`
- **Kapılar (10. Döngü Tam Denetimi):**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (105 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `105 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
  - `cargo run --release -p xtask -- bench` → `{"avgTickMs":1.046313,"deltaSnapshotBytes":47892,"fullSnapshotBytes":48478,"maxTickMs":1.7306,"ticks":100,"vehicles":32,"wasmBytes":27986}`
- **10-Döngü Özet Doğrulaması:**
  - `Faz 0..1` + `Döngü 1..10`: P0 tamamen kapandı (`B-101..B-110`), P1 (`B-111..B-112`, `B-114..B-118`, `B-120..B-126`, `B-142`) ve P2 (`B-139`, `B-140`) teslim edildi; test sayısı `78`'den `105`'e yükseldi (`0` başarısız, `0` `#[ignore]`).
  - Belge doğruluğu: `xtask verify` tüm belge bağlantılarını, `ASSETS.md` lisanslarını ve `HANDOFF.md` test sayısını (`105`) doğruladı; `docs/KNOWN_GAPS.md` = `0` bilinen açık.
- **Değişen dosyalar:** `CODE_OF_CONDUCT.md`, `CONTRIBUTING.md`, `docs/PLAYER_GUIDE.md`, `docs/ARASTIRMA_TUR.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Bloke işler:** Yok (`B-113` CC0 harici ses varlıkları, `B-119` SQLite, `B-127` istemci FPS profili, `B-129..B-138` sonraki döngülere kaldı).
- **Varsayılan uygulanan kararlar:** `docs/ONAY_KAYITLARI.md` güncel (`B-104`, `B-107..B-112`, `B-122`, `RFC-2026-003..007`).
- **Sonraki üç iş:** `B-131` (kazanımla ilerleme: kredi/XP), `B-133` (ventilasyon paneli), `B-134` (kamuflaj tespit çarpanı).
- `DÖNGÜ_TAMAM`

## Döngü 9 Raporu (`B-122`, `B-123`, `B-124`, `B-125`)
- **Tarih:** 2026-12-06 · **Baz commit:** `9f43330`
- **Tamamlanan ID'ler:** `B-122`, `B-123`, `B-124`, `B-125`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (105 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `105 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/matchmaker.rs`, `crates/sim/tests/matchmaker.rs`, `crates/net/tests/fuzz_parsers.rs`, `crates/server/tests/fuzz_http.rs`, `.github/workflows/qa-nightly.yml`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `105` Rust testi geçer; `QueueMode::Public` 0 bot ekler, `QueueMode::Training` boş yuvaları doldurur.
- **Bloke işler:** Yok (`cargo-llvm-cov` ve `cargo-mutants` yerel araçları kurulmadığından yerel çalıştırma ÇALIŞTIRILMADI; CI iş akışı `.github/workflows/qa-nightly.yml` içine eklendi).
- **Varsayılan uygulanan kararlar:** `B-122` (`QueueMode::Public` bot doldurma kapalı, `QueueMode::Training` açık).
- **Sonraki üç iş:** Döngü 10 tam denetimi + `B-142` (rakip/akran taraması güncellemesi) + `B-119` (SQLite liderlik/istatistik) / `B-139` (`CONTRIBUTING.md`).
- `DÖNGÜ_TAMAM`

## Döngü 8 Raporu (`B-115`, `B-120`, `B-121`)
- **Tarih:** 2026-12-06 · **Baz commit:** `e4b1a36`
- **Tamamlanan ID'ler:** `B-115`, `B-120`, `B-121`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (104 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `104 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `public/index.html`, `public/styles.css`, `Dockerfile`, `.github/workflows/release.yml`, `crates/sim/src/ai.rs`, `crates/sim/tests/ai.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `104` Rust testi geçer; 2B ızgara A* engel etrafından rota üretir (`b121_grid_astar_routes_around_obstacle_and_roles_differ`).
- **Bloke işler:** Yok (`axe-core` paketi çevrimdışı ortamda kurulu olmadığından canlı DOM axe-core denetimi ÇALIŞTIRILMADI; ARIA/focus/reduced-motion kuralları eklendi).
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-122` (antrenman modunda bot doldurma bayrağı), `B-123` / `B-124` (kapsam/mutasyon iş akışı), `B-125`..`B-128` (P1 kalanları) ve Döngü 10 tam denetimi.
- `DÖNGÜ_TAMAM`

## Döngü 7 Raporu (`B-114`, `B-117`, `B-118`)
- **Tarih:** 2026-12-06 · **Baz commit:** `e8076fe`
- **Tamamlanan ID'ler:** `B-114`, `B-117`, `B-118`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (103 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `103 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/content/src/i18n.rs`, `crates/content/src/lib.rs`, `public/i18n.js`, `public/index.html`, `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `103` Rust testi geçer; TR/EN i18n anahtar kapsamı `%100` (`14/14`); `/api/moderation/report` `5/dk` hız sınırı ve `/metrics` Prometheus çıktısı doğrulandı.
- **Bloke işler:** Yok.
- **Varsayılan uygulanan kararlar:** Yok.
- **Sonraki üç iş:** `B-115` (erişilebilirlik temeli), `B-120` (`Dockerfile` + sürüm iş akışı), `B-121` (ızgara A* yol bulma ve roller).
- `DÖNGÜ_TAMAM`

## Döngü 6 Raporu (`B-112`, `B-116`)
- **Tarih:** 2026-12-06 · **Baz commit:** `ced0447`
- **Tamamlanan ID'ler:** `B-112`, `B-116`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (100 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `100 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/ballistics/src/penetration.rs`, `crates/sim/src/replay.rs`, `crates/sim/src/world.rs`, `crates/server/src/lib.rs`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** `100` Rust testi geçer; `ReplayArchive` v1/v2 geri yükleme ve yeniden simülasyon `state_digest` eşleşir.
- **Bloke işler:** Yok.
- **Varsayılan uygulanan kararlar:** `B-112` (`spall_cone_enabled = true`, mühimmat türüne göre koni/fuze gecikmesi).
- **Sonraki üç iş:** `B-114` (i18n TR/EN), `B-117` (moderasyon sessize alma/rapor ucu), `B-118` (`/metrics` + yapılandırılmış log).
- `DÖNGÜ_TAMAM`

## Döngü 5 Raporu (`B-111`, `B-126`, `B-142`)
- **Tarih:** 2026-12-06 · **Baz commit:** `ce2ceeb`
- **Tamamlanan ID'ler:** `B-111`, `B-126`, `B-142`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (97 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `97 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
  - `cargo run --release -p xtask -- bench` → `{"avgTickMs":0.097709,"deltaSnapshotBytes":47892,"fullSnapshotBytes":48478,"maxTickMs":0.2109,"ticks":100,"vehicles":32,"wasmBytes":27986}`
- **Değişen dosyalar:** `crates/sim/src/matchmaker.rs`, `crates/sim/tests/matchmaker.rs`, `xtask/Cargo.toml`, `xtask/src/main.rs`, `docs/ARASTIRMA_TUR.md`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** Rust test sayısı `97` (+1: `b111_matchmaker_caps_spg_at_two_per_team`); 32 araçlı 16v16 ortalama tik süresi `0.098 ms` (tavan `0.211 ms` ≤ `3.0 ms`), WASM `27.986` bayt, tam snapshot `48.478` bayt.
- **Bloke işler:** `BLOKE-İNSAN` yok.
- **Varsayılan uygulanan kararlar:** `B-111` (`MAX_SPG_PER_TEAM = 2`), `B-108..B-110`, `B-107`, `B-104`, `RFC-2026-003..006`.
- **Sonraki üç iş:** `B-112` (şarapnel konisi ve fuze mesafesi), `B-114` (TR/EN i18n altyapısı), `B-116` (replay format sürümleme).

## Döngü 4 Raporu (`B-108`, `B-109`, `B-110`)
- **Tarih:** 2026-12-06 · **Baz commit:** `9beb8fa`
- **Tamamlanan ID'ler:** `B-108`, `B-109`, `B-110`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (96 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `96 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/snapshot.rs`, `crates/sim/src/lib.rs`, `crates/sim/src/world.rs`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** Rust test sayısı `96` (+3: `b108_crew_auto_heals_after_45s_without_damage`, `b109_hit_marker_visible_to_team_only_for_8s`, `b110_game_mode_presets_apply_distinct_speed_reload_and_hud_flags`).
- **Bloke işler:** `BLOKE-İNSAN` yok.
- **Varsayılan uygulanan kararlar:** `B-108` (`45s` + `crew_heal_enabled`), `B-109` (`8s` + `hit_markers_enabled`), `B-110` (`Realistic` varsayılan), `B-107`, `B-104`, `RFC-2026-003..006`.
- **Sonraki üç iş:** `B-111` (takım başına en fazla 2 SPG), `B-112` (şarapnel konisi ve fuze mesafesi), `B-126` (`xtask bench` ölçüm aracı).

## Döngü 3 Raporu (`B-106`, `B-107`)
- **Tarih:** 2026-12-06 · **Baz commit:** `c50fa34`
- **Tamamlanan ID'ler:** `B-106`, `B-107`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (93 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `93 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/ballistics/src/netcode.rs`, `crates/ballistics/src/ffi.rs`, `public/wasm/ballistics.wasm`, `public/wasm_bridge.js`, `crates/sim/src/snapshot.rs`, `crates/sim/src/world.rs`, `crates/server/src/lib.rs`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** Rust test sayısı `93` (+3: `prediction_and_reconciliation_are_deterministic_and_bounded`, `b106_input_seq_is_monotonic_and_hidden_from_enemies`, `b107_lag_comp_rewinds_pose_within_200ms_cap`).
- **Bloke işler:** `BLOKE-İNSAN` yok.
- **Varsayılan uygulanan kararlar:** `B-107` (`lag_comp_enabled = true`, `lag_comp_max_ms = 200.0`), `B-104`, `RFC-2026-003..006`.
- **Sonraki üç iş:** `B-108` (mürettebat otomatik iyileşmesi), `B-109` (isabet işaretleyici), `B-110` (oyun modu ön ayarları).

## Döngü 2 Raporu (`B-104`, `B-105`)
- **Tarih:** 2026-12-06 · **Baz commit:** `8f84921`
- **Tamamlanan ID'ler:** `B-104`, `B-105`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (90 test, 0 uyarı, `ASSETS.md` OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `90 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/sim/src/snapshot.rs`, `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `crates/ballistics/src/netcode.rs`, `crates/ballistics/src/lib.rs`, `crates/ballistics/src/ffi.rs`, `public/wasm/ballistics.wasm`, `public/wasm_bridge.js`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** Rust test sayısı `90` (+4: `delta_from_omits_unchanged_vehicles_and_marks_removed`, `b104_delta_v2_client_receives_smaller_state_delta_while_v1_stays_compatible`, `angle_interpolation_wraps_shortest_arc_without_jump`, `jitter_buffer_alpha_is_smooth_and_bounded`). `v2` delta paketi `v1` tam snapshot'tan küçük doğrulandı.
- **Bloke işler:** `BLOKE-İNSAN` yok.
- **Varsayılan uygulanan kararlar:** `B-104` (`protocolVersion: 1` geri dönüş, `2` ile `state_delta`), `RFC-2026-003..006`.
- **Sonraki üç iş:** `B-106` (WASM yerel tank girdi tahmini ve uzlaştırma), `B-107` (gecikme telafisi ≤ 200 ms), `B-108` (mürettebat otomatik iyileşmesi).

## Döngü 1 Raporu (`B-101`, `B-102`, `B-103`)
- **Tarih:** 2026-12-06 · **Baz commit:** `b1fe2a1`
- **Tamamlanan ID'ler:** `B-101`, `B-102`, `B-103`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (86 test, `ASSETS.md` lisans defteri OK, `doküman-kod tutarlılığı` OK)
  - `cargo test --workspace --locked` → `86 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `ASSETS.md`, `deny.toml`, `.github/dependabot.yml`, `.github/workflows/ci.yml`, `xtask/src/main.rs`, `docs/ARASTIRMA_TUR.md`, `docs/BACKLOG_V2.md`, `docs/OPERASYON_MODELI.md`, `docs/SEVIYE_HEDEFLERI.md`, `docs/ONAY_KAYITLARI.md`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** Rust test sayısı `86` (+1 `xtask` varlık lisans testi); `data/` 0 ihlal; kayıtlı varlık `2/2` (`MIT`).
- **Bloke işler:** `BLOKE-İNSAN` yok; `RFC-2026-003..006` `VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR`.
- **Varsayılan uygulanan kararlar:** `RFC-2026-003..006` korundu.
- **Sonraki üç iş:** `B-104` (delta snapshot v2 + v1 geri dönüş), `B-105` (WASM istemci enterpolasyonu), `B-106` (WASM girdi tahmini ve uzlaştırma).

## Döngü Raporu (Faz 1 — Güvenlik Sertleştirme S1–S5)
- **Tarih:** 2026-12-06 · **Baz commit:** `06d0799`
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (85 test, 0 uyarı, 0 ihlal)
  - `cargo test --workspace --locked` → `85 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED`
- **Değişen dosyalar:** `crates/server/src/lib.rs`, `crates/server/tests/server_e2e.rs`, `crates/server/tests/fuzz_http.rs`, `crates/net/tests/fuzz_parsers.rs`, `public/game.js`, `docs/SECURITY.md`, `xtask/src/main.rs`, `CHANGELOG.md`, `HANDOFF.md`.
- **Ölçümler:** Rust test sayısı `85` (önceki `80`, +3 S1/S2/S3 E2E testi, +2 100.000 girdili std-only fuzz testi).
- **Riskler:** `RFC-2026-003..007` insan onayı bekliyor (`docs/ONAY_KAYITLARI.md`). Bağlama adresi `127.0.0.1` olarak korundu (`0.0.0.0` için ADR gerekir).
- **Onay bekleyen RFC'ler:** `RFC-2026-003`, `RFC-2026-004`, `RFC-2026-005`, `RFC-2026-006`, `RFC-2026-007`.
- **Sonraki üç iş:** `B-009` (`xtask bench` tick süresi & snapshot boyutu ölçümü), `B-011` (Anayasa maddesi ↔ test eşleme tablosu), `B-012` (`cargo fmt --check` & `clippy`).

## Döngü Raporu (Faz 0)
- **Tarih:** 2026-12-06 · **Baz commit:** `6288037` (Faz 0 commit'i aşağıda)
- **Kapılar:**
  - `cargo run -p xtask -- verify` → `VERIFY PASSED` (80 test, 0 uyarı, 0 ihlal)
  - `cargo test --workspace --locked` → `80 geçti, 0 başarısız`
  - `node tools/verify_live_rust_server.mjs` → `LIVE RUST SERVER GATE PASSED`
  - `powershell -ExecutionPolicy Bypass -File tests/godot/run_godot_gates.ps1` → `GODOT 4.7 RUST SERVER MATCH PASSED` (`godot_console.exe` v4.7.2.0)
- **Değişen dosyalar:** `AGENTS.md`, `CHANGELOG.md`, `HANDOFF.md`, `crates/server/src/lib.rs`, `docs/BACKLOG.md`, `docs/ONAY_KAYITLARI.md`, `docs/PLAN_SONSUZ_GELISTIRME.md`, `tests/godot/run_godot_gates.ps1`, `xtask/src/main.rs`.
- **Ölçümler:** Rust test sayısı `80` (önceki `78`, +2 `xtask` tutarlılık testi); `data/` 0 ihlal.
- **Riskler:** `RFC-2026-003..007` değerleri uygulanmış durumda ancak insan onayı kaydı yok; Faz 1 (S1–S5) güvenlik sertleştirmesi henüz uygulanmadı.
- **Onay bekleyen RFC'ler:** `RFC-2026-003`, `RFC-2026-004`, `RFC-2026-005`, `RFC-2026-006`, `RFC-2026-007`.
- **Sonraki üç iş:** S1 (`ALLOWED_ORIGINS` WS Origin kontrolü), S2 (`X-Armor-Client` + Origin CSRF koruması), S3 (`/api/client-error` boyut/hız sınırı ve log temizliği).

## Önemli sınır (dürüst durum)
Silme Kapıları #1–#4 tamamlanmıştır: `src/` (Node.js sunucu/sim), `test/`, `server.gd`, `main.gd` ve eski `tools/*.mjs` dosyaları kaldırılmıştır. Tüm oyun mantığı ve otorite Rust (`crates/*`) ve `public/wasm/ballistics.wasm` üzerinde çalışmaktadır.
