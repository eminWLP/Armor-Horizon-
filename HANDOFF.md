# HANDOFF.md — Armor Horizon durum ve devir kaydı

## Bu turda yapılanlar (Rust-first, Faz 1 + Faz 2 çekirdeği)
- Çalışma alanı kuruldu: `crates/ballistics`, `crates/content`, `crates/net`, `crates/sim`, `crates/server`, `crates/armor-server`, `xtask`. `rust/` dizini kaldırıldı; armor server `crates/armor-server` altına taşındı.
- Faz 2 (`crates/net` + `crates/sim/src/ai.rs` + `crates/server`):
  - `crates/net/src/handshake.rs`: sıfır dış bağımlılıklı RFC 6455 SHA-1 + Base64 WebSocket el sıkışması (RFC test vektörüyle doğrulandı).
  - `crates/sim/src/ai.rs`: taktik bot yapay zekâsı (öngörülü nişan, elmas açı, engel kaçınma, kurtarma, LWR uyarısında sis perdesi, görüş kesilince İHA fırlatma, SPG uzak mesafe ateşi).
  - `crates/sim`: Hard-Kill APS (`try_aps_intercept`), Koaksiyel MG (`coax_fire` / `Event::CoaxFire`), `STAB_2AXIS` hareket halindeki namlu salınımı, duman perdesi (`SmokeCloud` PVS LoS kesmesi), dinamik hava durumu (`WeatherPreset`), yangın/FPE, takım içi pingler, `105mm+` `CounterBatteryEntry` (CEP `250m -> 60m -> 15m`), SPG İleri Gözetleyici (`FoPing`, `1500 m` menzil), 2 aşamalı Ammo Cook-Off (`cook_off_timer = 1.2s`), `ReconDrone` (`120 m` PVS görüş + LWR uyarısı + ECM `90 m` karıştırma / `Event::DroneJammed`), Anayasa §5.2 aim-snap audit bayrağı (`flagged_for_audit`) ve 16v16 (32 araç) 300-tik fuzz testi (`qa_fuzz_16v16.rs`) eklendi.
  - `crates/server`: otoriter 30 Hz HTTP + WebSocket oyun sunucusu (`Viewer::Team(team)` bazlı PVS yayını, `ping`, `/api/replay`, `/api/federation`, `/api/leaderboard`, `/api/matchmaker/enqueue|form|status`, `POST /api/reset?map=...`, erken çıkış kilidi, `/api/telemetry` `flaggedVehicles` + `matchmakerQueued`, WS `set_weather`, IP bağlantı sınırı, 4 gerçek TCP/WS E2E testi).
  - `public/game.js`: `drone_launched`, `drone_jammed`, `cook_off_start`, `cook_off_detonate`, `APS_HARDKILL`/`OPTICS_THERMAL`, İHA kamerası `yaw` güvenliği ve `ammoCounts`/katalog yedekli `ammoLoadout` çözümü Rust sunucusuyla hizalandı.
  - `src/core/ballistics.wasm`: `crates/ballistics` üzerinden `wasm32-unknown-unknown` ile yeniden üretildi.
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

## Açık kararlar (insan)
- RFC-2026-003: WWII BR atamaları.
- RFC-2026-004: HEAT mühimmatı.
- RFC-2026-005: Onarım kuralları ve oyun dengesi.
- RFC-2026-006: Anayasa §8.3 ile AGENTS §7 çelişkisi.
- RFC-2026-007: Godot gdext istemcisi (Faz 3).

## Bilinen açıklar
`docs/KNOWN_GAPS.md`. Ek olarak `src/core/ballistics.wasm` bu turda `crates/ballistics` üzerinden yeniden üretilmedi (eski ikili kullanılıyor).

## Sonraki adımlar (sırayla)
1. Faz 2: `crates/server` — HTTP, WebSocket el sıkışması, 30 Hz döngü, `Viewer` bazlı yayın, protokol uyumluluğu. Legacy `src/server.js` yalnızca bu kapı geçince silinir.
2. Bot yapay zekâsı ve eksik sim özellikleri (`docs/MIGRATION.md`).
3. `ballistics.wasm` yeniden üretimi ve `src/core` köprüsünün kapatılması.
4. Faz 3 ve Faz 4 (yalnızca ilgili RFC onaylanınca).

## Son doğrulama (bu devirde çalıştırılan komutlar)
- `cargo run -p xtask -- verify` → **VERIFY PASSED** (kaynak kuralları, belgeler, veri: 6 bilinen açık satırı hariç hata yok, `cargo test --workspace --locked`, sıfır derleyici uyarısı).
- Rust testleri: **71 geçti** (`armor-server` 1, `ballistics` 12, `content` 3, `net` 13, `server` 4 E2E, `sim` 12 birim + 4 ai + 2 artillery_and_cookoff + 3 combat_systems + 3 deterministik + 2 çevre/duman + 6 eşleştirici + 2 qa_fuzz_16v16 + 3 tactical_mechanics, `xtask` 1).
- Wasm: `cargo build -p ballistics --release --target wasm32-unknown-unknown` ile `src/core/ballistics.wasm` güncellendi.
- Legacy Node: `npm run check` çıkış 0; `npm test` **45/45**.
- Godot 4.7 (`godot_console.exe --headless`): `tests/godot/test_server_security.gd` **`PASSED (12/12)`**.

## Önemli sınır (dürüst durum)
Yukarıdaki "düzeltilen bulgular" Rust karşılığında düzeltilmiş ve testle korunuyor. **Legacy JS sunucusu (`src/`) ve Godot kodu bu düzeltmeleri henüz taşımıyor**; oyun hâlâ eski sunucuyla çalışır. Yeni sunucu (Faz 2) protokol uyumluluğu kapısını geçene kadar bu bulgular üretimde açıktır.
