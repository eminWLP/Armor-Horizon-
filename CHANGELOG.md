# CHANGELOG

## [Döngü 48 — `A8` RFC 6455 Kontrol Çerçevesi Sınırı & `A3` Mürettebat Beceri Tavanı Testleri] — 2026-12-13
- `A8`: `a8_fragmented_or_oversized_control_frame_is_rejected` ile parçalı ve >125 bayt kontrol çerçevelerinin reddedildiği doğrulandı.
- `A3`: `a3_crew_skills_clamp_above_max_level_and_never_exceed_cap` ile beceri seviyelerinin 5. seviyede sabitlendiği doğrulandı.

## [Döngü 47 — `A1/A2` SPG Kör Sapma & Katalog Çağ/Sınıf Kapsam Testleri] — 2026-12-13
- `A1/A2`: `a1_spg_without_fo_ping_applies_blind_dispersion` ile FO pingi olmadan dolaylı SPG ateşinin kör sapma uyguladığı doğrulandı.
- `A1`: `a1_catalog_stats_cover_all_eras_and_classes` ile `data/vehicles/` içinde 3 çağ ve 7+ sınıf kapsamı doğrulandı.

## [Döngü 46 — `A6/A2` Canlı `ballistics.wasm` Çalıştırma Kapısı & FFI Parite Testi] — 2026-12-13
- `A6`: `tools/verify_live_rust_server.mjs` içine canlı sunucudan indirilen `ballistics.wasm` ikilisini `WebAssembly.instantiate` ile çalıştıran De Marre + `predict_step_axis` + `reconcile_distance_m` doğrulaması eklendi.
- `A2`: `a2_ffi_exports_match_rust_core_and_fail_closed_on_nan` ile FFI dışa aktarımlarının çekirdek eşliği ve NaN kapalı-başarısızlığı doğrulandı.

## [Döngü 45 — `B-142` 5-Döngü Araştırma Güncellemesi & `xtask bench` Ölçümü] — 2026-12-13
- `B-142`: `docs/ARASTIRMA_TUR.md` 45. döngü kanıtlarıyla güncellendi (`A11/A12` sözleşme kapısı, modern 16v16 stres, `Origin`/405 güvenlik testleri, `152` test).
- `A13`: `xtask bench` doğrulandı (`avgTickMs = 1.068 ms`, `maxTickMs = 2.044 ms`, `compactDeltaSnapshotBytes = 9.009`).

## [Döngü 44 — `A8` Origin Normalizasyonu & HTTP 405 Güvenlik Testleri] — 2026-12-13
- `A8`: `a8_origin_validation_normalizes_case_and_trailing_slash` ve `a8_http_405_on_invalid_method_for_metrics_and_readyz` E2E testleri eklendi.

## [Döngü 43 — `A1` Hava Durumu Monotonluk Testi & Canlı `v3` WS Kapısı] — 2026-12-13
- `A1`: `a1_weather_presets_preserve_visibility_and_wind_ordering` ile `Clear`, `WindyGusts`, `HeavyFog`, `Sandstorm` ve `NightCombat` görüş/rüzgar/sis sıralaması doğrulandı.
- `A6`: `tools/verify_live_rust_server.mjs` içine canlı sunucu üzerinde `protocolVersion: 3` (`state_delta_compact`) WS doğrulaması eklendi.

## [Döngü 42 — `A11/A12` Erişilebilirlik/HUD Sözleşme Kapısı & `A6` Kompakt Delta PVS İzolasyonu] — 2026-12-13
- `A11/A12`: `xtask verify` içine `check_accessibility_and_hud_contract` kapısı ve birim testi eklendi (`public/index.html`, `public/styles.css`, `public/game.js`).
- `A6/Anayasa §5.2`: `a6_compact_delta_preserves_pvs_and_hides_enemy_secrets` ile kompakt deltanın İzleyici ve düşman takım gizlilik sınırını koruduğu doğrulandı.

## [Döngü 41 — `E6` Modern 16v16 Stres/PVS & `A17` Katalog Bütçe Doğrulaması] — 2026-12-13
- `E6`: `e6_modern_16v16_combined_arms_no_nan_and_spectator_pvs_clean` ile `map-fulda-frontline` üzerinde modern 16v16 (32 araç) kombine silah stres, replay ve Spectator PVS izolasyonu doğrulandı.
- `A17`: `a17_all_catalog_vehicles_and_ammo_have_valid_positive_budgets` ile tüm katalog araç ve mühimmatlarının pozitif sonlu fizik bütçeleri doğrulandı.

## [Döngü 40 — 40-Döngü Tam Denetim & `B-142` Araştırma Güncellemesi] — 2026-12-13
- 40. döngü tam denetimi çalıştırıldı (`xtask verify`, `xtask bench`, `xtask stats`, canlı sunucu kapısı, Godot 4.7 kapısı).
- `B-142`: `docs/ARASTIRMA_TUR.md` 40. döngü kanıtlarıyla (`protocolVersion: 3` `state_delta_compact`, `145` test) güncellendi.

## [Döngü 39 — `A3` Mürettebat Becerileri & `A2/B-109` Canlı Delme-İsabet İşaretleyici Testleri] — 2026-12-13
- `A3`: `a3_crew_skills_improve_reload_and_mobility_factors` testi eklendi.
- `A2/B-109`: `a2_leopard2a6_dm53_penetrates_tiger_and_emits_team_hit_marker` ile tam balistik atış, `Event::Impact` (`penetrated: true`) ve takım içi PVS isabet işaretleyici izolasyonu doğrulandı.

## [Döngü 38 — `A1` Çoklu Harita Determinizm & `A7` Canlı Sunucu `/readyz`/`/metrics` Kapısı] — 2026-12-13
- `A1`: `a1_all_catalog_maps_run_deterministic_bot_matches_and_verify_replay` ile `data/maps/` altındaki tüm 3 haritada botlu maç determinizmi ve replay doğrulaması kanıtlandı.
- `A7/A6`: `tools/verify_live_rust_server.mjs` içine `/readyz`, `/metrics` (`armor_max_tick_duration_ms`) ve `public/game.js` `state_delta_compact` kontrolleri eklendi.

## [Döngü 37 — `A6` İstemci WS v3 `state_delta_compact` Alıcısı & Kayıpsız Yeniden Kurulum Testi] — 2026-12-13
- `A6`: `public/game.js` `protocolVersion: 3` ve `state_delta_compact` / `state_delta` alıcısıyla güncellendi (oyun mantığı eklenmeden saf taşıma birleştirmesi).
- `crates/sim/src/snapshot.rs`: `a6_compact_delta_reconstruction_matches_full_snapshot` ile kompakt deltanın kayıpsız geri kurulumu doğrulandı.

## [Döngü 36 — `A6` WS v3 `state_delta_compact` & `A1` Oyun Modu Ön Ayarları Doğrulaması] — 2026-12-13
- `A6`: Sunucu WebSocket el sıkışmasında `protocolVersion: 3` desteği ve `state_delta_compact` yayını eklendi (`v1`/`v2` geri uyumlu); `a6_protocol_v3_client_receives_compact_state_delta` E2E testi eklendi.
- `A1`: `a1_game_mode_presets_produce_distinct_hud_and_physics_outputs` ile `Arcade`, `Realistic` ve `Simulator` ön ayarlarının ayrışması doğrulandı.

## [Döngü 35 — `B-142` Araştırma Güncellemesi & `xtask bench` Bütçe Kapısı] — 2026-12-13
- `A13`: `xtask bench` içine otomatik bütçe denetimi (`avgTickMs <= 3.0`, `wasmBytes <= 2 MB`, `compactDeltaSnapshotBytes < fullSnapshotBytes`) eklendi.
- `B-142`: `docs/ARASTIRMA_TUR.md` 35. döngü kanıtlarıyla güncellendi (`CompactSnapshotDelta`, A* string-pulling, i18n parite kapısı).

## [Döngü 34 — `A7/A8` Genişletilmiş `/metrics` & `A12` i18n JS/Rust Parite Kapısı] — 2026-12-13
- `A7/A8`: `/metrics` çıktısına `armor_max_tick_duration_ms` ve `armor_security_rejections_total` eklendi; E2E testi (`a7_metrics_tracks_max_tick_and_security_rejections`) eklendi.
- `A12`: `xtask verify` içine `public/i18n.js` ve `content::i18n::I18N_ENTRIES` anahtar eşleşmesi denetimi eklendi.

## [Döngü 33 — `A5` A* Yol Düzleştirme & `A4` Karma Eşleştirme Doğrulaması] — 2026-12-13
- `A5`: `grid_astar_next_waypoint` doğrudan görüş hattı kısayolu ve string-pulling yol düzleştirmesi ile güncellendi; çok engelli koridor testi eklendi.
- `A4`: Karma sınıf/squad/SPG sınırı doğrulaması (`a4_matchmaker_balances_mixed_eras_and_squads`) eklendi.

## [Döngü 32 — `A6` Kompakt Delta Snapshot & `A2` Balistik Kalibre Monotonluk Testi] — 2026-12-13
- `A6`: `VehicleMotionDelta` ve `CompactSnapshotDelta` (`Snapshot::compact_delta_from`) eklendi; 32 araçlık canlı maç kıyaslamasında snapshot boyutu `48.469` bayttan `9.009` bayta (`%81,4` azalma) düştü.
- `xtask bench` çıktısına `compactDeltaSnapshotBytes` eklendi.
- `A2`: `a2_spall_cones_and_de_marre_monotonicity_across_calibers` testi eklendi.

## [Döngü 31 — `A5` Bot Rolü Sınıf Eşlemesi Düzeltmesi] — 2026-12-13
- `BotRole::for_vehicle_class` katalog sınıflarıyla (`ifv` → `Recon`, `medium-tank` / `tank-destroyer` → `Flank`) hizalandı.
- Kırmızı regresyon testi `a5_bot_role_for_vehicle_class_matches_catalog_classes` eklendi ve yeşile döndürüldü.

## [Döngü 30 — 30-Döngü Tam Denetim & `B-142` Araştırma Güncellemesi] — 2026-12-13
- 30. döngü tam denetimi çalıştırıldı (`xtask verify`, `xtask bench`, `xtask stats`, canlı sunucu kapısı, Godot 4.7 kapısı).
- `B-142`: `docs/ARASTIRMA_TUR.md` 30. döngü kanıtlarıyla güncellendi.

## [Döngü 29 — `ballistics.wasm` Yeniden Derleme & Çok Tikli Tahmin/Uzlaştırma] — 2026-12-13
- `public/wasm/ballistics.wasm` `wasm32-unknown-unknown --release` ile yeniden derlendi (`28.115` bayt).
- `b106_multi_tick_prediction_reconciliation_converges_without_jitter` ile 150 ms RTT altında çok tikli tahmin/uzlaştırma yakınsaması doğrulandı.

## [Döngü 28 — `B-010` İkili Protokol RFC Taslağı & `A2` 10k NaN Taraması] — 2026-12-13
- B-010: `rfc/RFC-2026-009-binary-snapshot-protocol.md` taslağı açıldı ve `docs/ONAY_KAYITLARI.md` içinde `BLOKE-İNSAN` olarak işaretlendi.
- A2: `a2_spall_cone_and_hesh_10k_nan_scan` ile şarapnel konisi ve HESH fonksiyonlarının 10.000 rastgele/NaN/Sonsuz girdide sonlu kaldığı doğrulandı.

## [Döngü 27 — `B-017` Federasyon, NAT ve Relay RFC Taslağı] — 2026-12-13
- B-017: `rfc/RFC-2026-008-federation-nat-relay.md` taslağı açıldı ve `docs/ONAY_KAYITLARI.md` içinde `BLOKE-İNSAN` olarak işaretlendi (kod değişikliği yok).

## [Döngü 26 — `B-013` İçerik Doğrulama & `B-014` 1000-Tik Botlu Replay Regresyonu] — 2026-12-13
- B-013: `crates/content/src/validate.rs` içine ERA plaka/değer (`ERA_VALUE_INVALID`, `ERA_PLATE_UNKNOWN`) ve HEAT/ATGM patlayıcı kütlesi (`HEAT_EXPLOSIVE_MISSING`) kontrolleri eklendi.
- B-014: `b014_bot_match_replay_resimulation_matches_state_digest` ile 1000 tiklik botlu maçın v2 arşiv yeniden simülasyonunda `state_digest` ve `replay_head` eşleşmesi doğrulandı.

## [Döngü 25 — `B-011` Anayasa Kapsamı & `B-142` Araştırma Güncellemesi] — 2026-12-13
- B-011: `docs/ANAYASA_KAPSAM.md` ile Anayasa maddelerinin (§2.1..§8.3) test ve kapı eşlemeleri belgelendi.
- B-142: 25. döngü araştırma taraması (`docs/ARASTIRMA_TUR.md`) güncellendi.

## [Döngü 24 — B-012 `cargo clippy` ve `fmt` kapısı] — 2026-12-13
- B-012: Çalışma alanındaki tüm Clippy uyarıları temizlendi (`cargo clippy --workspace --locked -- -D warnings` 0 uyarı), `xtask verify` ve `.github/workflows/ci.yml` içine Clippy + `cargo fmt --check` kapısı eklendi.

## [Döngü 23 — B-116 `/api/replay/export` & `xtask stats` mühimmat özeti] — 2026-12-13
- B-116: `GET /api/replay/export` ile v2 metin `ReplayArchive` dışa aktarımı ve E2E doğrulaması eklendi.
- A1: `xtask stats` çıktısına mühimmat kataloğu özeti (`ammunition`) eklendi.

## [0.2.0] — Döngü 22 — 2026-12-13
- `xtask stats` zırh anahtarları (`hull-front`, `turret-front`) düzeltildi ve `stats_reads_real_front_armor_values` birim testi eklendi.
- `A15`: `docs/RELEASE_NOTES_v0.2.0.md` sürüm notları hazırlandı.

## [Döngü 21 — SEVIYE_HEDEFLERI A1/A7] — 2026-12-13
- A1: `cargo run -p xtask -- stats` her araç için (`id`, `class`, `br`, `maxSpeed`, `reloadSec`, zırh özeti) denge raporu üretecek şekilde genişletildi.
- A7: `crates/server/src/lib.rs` içine `GET /readyz` hazırlık ucu ve `a7_readyz_and_health_probes_report_consistent_state` E2E testi eklendi.

## [Döngü 20 — Tam Denetim ve Araştırma Güncellemesi (B-142)] — 2026-12-13
- 20. döngü tam denetimi: `xtask verify`, `cargo test --workspace --locked` (`124` test), `xtask bench` (`avgTickMs: 0.975`, `maxTickMs: 1.766`, `wasmBytes: 27986`), `xtask stats` (`10` araç, `11` mühimmat, `3` harita), `verify_live_rust_server.mjs` ve `run_godot_gates.ps1` doğrulandı.
- `docs/ARASTIRMA_TUR.md` 20. döngü kanıtlarıyla güncellendi.

## [Döngü 19 — SEVIYE_HEDEFLERI A8/A11] — 2026-12-06
- A11: `a11_hud_event_contract_and_mode_fields_in_ws_snapshot` ile WS snapshot içinde `modePreset`, `hudAssists` ve `hitMarkers` HUD olay sözleşmesi doğrulandı.
- A8: `a8_moderation_endpoints_reject_foreign_origin` ile `/api/moderation/mute` ve `/api/moderation/report` uçlarının yabancı Origin'i `403` ile reddettiği doğrulandı.

## [Döngü 18 — SEVIYE_HEDEFLERI A2/A17] — 2026-12-06
- A2: `crates/ballistics/src/penetration.rs` içine `HESH` şarapnel konisi profili ve eğimden bağımsız `hesh_spall_over_armor` altın değer testi eklendi.
- A17: `ServerState::telemetry_opt_in = false` ve `/api/telemetry` içinde `"telemetryOptIn": false` varsayılan gizlilik kapısı doğrulandı.

## [Döngü 17 — SEVIYE_HEDEFLERI A6/A9/A13] — 2026-12-06
- A6: `a6_150ms_rtt_and_2pct_loss_has_zero_remote_teleports` ile 150 ms RTT + %2 paket kaybında uzak araç enterpolasyonunun ışınlanma üretmediği doğrulandı.
- A9/A13: `xtask verify` içine `check_wasm_and_lod_budget` (`ballistics.wasm <= 2 MB`, araç başına LOD0 `<= 12.000` üçgen ve `<= 2` çizim çağrısı) kapısı eklendi.

## [Döngü 16 — SEVIYE_HEDEFLERI A1/A4/A5] — 2026-12-06
- A1 (`xtask stats`): `cargo run -p xtask -- stats` ile katalog araç/mühimmat/harita istatistik özeti eklendi.
- A4 (10k kuyruk): `a4_10k_queue_simulation_reports_zero_stale_failures` ile 10.000 oyunculu eşleştirme simülasyonu eklendi.
- A5 (`BotDifficulty`): `Recruit`, `Regular`, `Veteran` bot zorluk seviyeleri ve `compute_bot_control_with_difficulty` eklendi.

## [Döngü 15 — B-113, B-119, B-142] — 2026-12-06
- B-113: `crates/sim/src/event.rs` içine `SoundCue` (6 olay: `Penetrate`, `Ricochet`, `ModuleHit`, `Spall`, `HeBlast`, `TerrainHit`) ve `sound_cue_for_impact` eklendi.
- B-119: `crates/server/src/lib.rs` içine `save/load/backup_leaderboard_snapshot` kalıcılık ve yedekten geri yükleme desteği eklendi.
- B-142: 15. döngü araştırma taraması (`docs/ARASTIRMA_TUR.md`) güncellendi.

## [Döngü 14 — B-129, B-138] — 2026-12-06
- B-129: `crates/content/src/load.rs` içine `parse_and_validate_map_json` harita şema doğrulayıcısı eklendi.
- B-138: `SimConfig::training_range_preset` (poligon/öğretici ön ayarı) ve uçtan uca poligon atış akışı testi eklendi.

## [Döngü 13 — B-130, B-137, B-141] — 2026-12-06
- B-130: `crates/content/src/plugin.rs` içine şema doğrulamalı `load_mod_pack` veri paketi yükleyici eklendi.
- B-137: `public/index.html` ve `public/styles.css` içine renk körü güvenli (`Okabe-Ito` + kenarlık deseni) HUD modül şeması (`#module-diagram`) eklendi.
- B-141: `SimConfig::capture_resupply_enabled` ile dost bölgede duran araçların 1.5x yükleme hızı ve tamir kiti yenilemesi eklendi.

## [Döngü 12 — B-132, B-135, B-136] — 2026-12-06
- B-132: `CrewSkills` (`loader`, `driver`, `repair`, `keen_vision` 0..=5 seviyeleri ve deterministik çarpanlar) eklendi.
- B-135: `MatchSim::measure_range_m` ve `SimConfig::rangefinder_enabled` (LRF `3000 m`, optik `800 m`) eklendi.
- B-136: `SimConfig::crew_replacement_enabled` ve `CREW_REPLACEMENT_DELAY_S = 20.0` ile duran araçta yedek mürettebat değişimi eklendi.

## [Döngü 11 — B-131, B-133, B-134] — 2026-12-06
- B-131: `crates/sim/src/progression.rs` (`ProgressionConfig`, `TECH_TREE`, `PlayerProfile`, `paid_items_allowed = false`) eklendi.
- B-133: `SimConfig::blowout_panels_enabled` ile ventilasyon panelli araçlarda mühimmat yangını dışa yönlendirilip araç hayatta tutulur (`8.0s` yükleme cezası).
- B-134: `SimConfig::camo_detection_enabled` ve `camo_visibility_multiplier = 0.80` ile kamuflajlı araçların tespit menzili ölçeklenir.

## [Döngü 10 — B-139, B-140, B-142 + Tam Denetim] — 2026-12-06
- B-139: `CONTRIBUTING.md` ve `docs/PLAYER_GUIDE.md` (TR/EN oyuncu kılavuzu) eklendi.
- B-140: `CODE_OF_CONDUCT.md` (Contributor Covenant v2.1, CC BY 4.0) eklendi.
- B-142: `docs/ARASTIRMA_TUR.md` 10. döngü kanıtlarıyla güncellendi; 10 döngü tam denetimi tamamlandı.

## [Döngü 9 — B-122, B-123, B-124, B-125] — 2026-12-06
- B-122: `QueueMode` (`Public`/`Training`) ve `fill_empty_slots_with_bots` (yalnızca antrenman modunda açık) eklendi.
- B-123, B-124, B-125: `.github/workflows/qa-nightly.yml` (`cargo-llvm-cov` `sim`/`ballistics` ≥ %80, `cargo-mutants` haftalık rapor, `ARMOR_FUZZ_ITERS=1000000` HTTP/WS fuzz) eklendi.

## [Döngü 8 — B-115, B-120, B-121] — 2026-12-06
- B-115: `public/index.html` ve `public/styles.css` içine `aria-label`, `role`, `tabindex`, `:focus-visible`, `prefers-reduced-motion`, `.reduced-motion` ve `.font-large` erişilebilirlik temeli eklendi.
- B-120: Çok aşamalı `Dockerfile` ve etiket tetiklemeli `.github/workflows/release.yml` (`SHA256SUMS.txt` özetli, kod imzasız) eklendi.
- B-121: `crates/sim/src/ai.rs` içine `BotRole` (`Recon`, `Flank`, `Support`), `role_goal_offset` ve `grid_astar_next_waypoint` ızgara A* yol bulucu eklendi.

## [Döngü 7 — B-114, B-117, B-118] — 2026-12-06
- B-114: `crates/content/src/i18n.rs` (%100 TR/EN anahtar kapsamı testi) ve `public/i18n.js` + `public/index.html` `data-i18n` bağlamaları eklendi.
- B-117: `POST /api/moderation/mute`, hız sınırlı (`5/dk`) `POST /api/moderation/report`, `GET /api/moderation/audit` ve susturulmuş oyuncu telsiz engellemesi eklendi.
- B-118: Prometheus uyumlu `GET /metrics` uç noktası, yapılandırılmış JSON log (`log_structured`) ve düzgün kapanma E2E testi eklendi.

## [Döngü 6 — B-112, B-116] — 2026-12-06
- B-112: `SpallConeProfile`, `spall_cone_for_shell`, `spall_cone_module_weight` ve `SimConfig::spall_cone_enabled` / `fuse_delay_m_override` bayrakları eklendi.
- B-116: `REPLAY_FORMAT_VERSION = 2`, `ReplayArchive` metin serileştirme (v1 geriye uyumlu) ve yeniden simülasyon `state_digest` doğrulaması + `/api/replay` `formatVersion` alanı eklendi.

## [Döngü 5 — B-111, B-126, B-142] — 2026-12-06
- B-111: `Matchmaker::enqueue_with_class` ve `MAX_SPG_PER_TEAM = 2` ile takım başına en fazla 2 SPG sınırı eklendi.
- B-126: `cargo run --release -p xtask -- bench` eklendi (32 araç ortalama `0.098 ms`/tik, WASM `27.986` bayt).
- B-142: 5. döngü araştırma taraması (`docs/ARASTIRMA_TUR.md`) güncellendi.

## [Döngü 4 — B-108, B-109, B-110] — 2026-12-06
- B-108: Mürettebat otomatik iyileşmesi (`CREW_HEAL_DELAY_S = 45.0`, `crew_heal_enabled = true`) eklendi.
- B-109: Takım içi 8 sn sabit isabet işaretleyici (`HitMarkerView`, `HIT_MARKER_TTL_S = 8.0`, PVS sızıntısız) eklendi.
- B-110: `GameModePreset` (`Arcade`, `Realistic`, `Simulator`) hız/yükleme çarpanları ve `hud_assists` bayrağı eklendi.

## [Döngü 3 — B-106, B-107] — 2026-12-06
- B-106: `Control::input_seq` (`seq`), `VehicleView::last_input_seq` (PVS gizli) ve WASM `predict_step_axis` / `reconcile_distance_m` eklendi.
- B-107: `SimConfig::lag_comp_enabled` (`true`), `lag_comp_max_ms` (`200.0`), `pose_history` ve `MatchSim::rewind_vehicle_pose` eklendi.

## [Döngü 2 — B-104, B-105] — 2026-12-06
- B-104: `SnapshotDelta` (`v2`) ve `protocolVersion: 1` geri dönüş desteği `crates/sim` + `crates/server` içine eklendi; `b104_delta_v2_client_receives_smaller_state_delta_while_v1_stays_compatible` testiyle doğrulandı.
- B-105: `100 ms` enterpolasyon tamponu (`crates/ballistics/src/netcode.rs`), WASM FFI (`interp_alpha`, `interp_lerp_f64`, `interp_angle_rad`) ve `public/wasm_bridge.js` eklendi.

## [Döngü 1 — B-101, B-102, B-103] — 2026-12-06
- B-101: Yerel commit'ler (`06d0799`, `b1fe2a1`) + Döngü 1 değişiklikleri uzak depoya (`origin/main`) gönderilip tüm kapılar doğrulandı.
- B-102: `ASSETS.md` varlık lisans defteri ve `xtask verify` ikili varlık lisans kapısı (`check_assets_registry`) eklendi.
- B-103: `deny.toml`, `.github/dependabot.yml` ve `.github/workflows/ci.yml` (`cargo-deny` + `cargo-audit` + Rust/live kapıları) eklendi.

## [Faz 1 — Güvenlik Sertleştirme] — 2026-12-06
- S1: WebSocket el sıkışmasında `Origin` doğrulaması (`ALLOWED_ORIGINS` veya bağlanılan portla `127.0.0.1`/`localhost`; izinsiz Origin → `403`).
- S2: `POST /api/reset` ve `/api/matchmaker/*` için `X-Armor-Client` + `Origin` CSRF koruması (`403`); `public/game.js` başlık eklendi.
- S3: `/api/client-error` için `1024` bayt boyut sınırı (`400`), IP başına `10/dk` hız sınırı (`429`) ve `\r`/`\n`/kontrol karakteri temizliği.
- S4: `docs/SECURITY.md` oluşturuldu ve `xtask verify` zorunlu belge listesine eklendi.
- S5: HTTP ve WebSocket ayrıştırıcıları için `100.000` rastgele girdili std-only fuzz testleri (`fuzz_parsers.rs`, `fuzz_http.rs`) eklendi.

## [Faz 0 — Dürüstlük ve Kapı Sağlığı] — 2026-12-06
- F0.1: `HANDOFF.md` içindeki kanıtlanamayan iddialar (`tools/verify_rust_parity.mjs`, `tests/godot/test_server_security.gd`) `DOĞRULANAMADI` olarak düzeltildi; Rust test sayısı gerçek çıktıyla (`80`) eşlendi.
- F0.2: `docs/ONAY_KAYITLARI.md` oluşturuldu; `RFC-2026-003..007` için durum `ONAY_BEKLİYOR (uygulandı, onay bekleniyor)` olarak işaretlendi.
- F0.3: `tests/godot/run_godot_gates.ps1` eklendi ve `godot_console.exe` v4.7.2.0 ile doğrulandı (`GODOT 4.7 RUST SERVER MATCH PASSED`).
- F0.4: `xtask verify` içine doküman-kod tutarlılık denetimi (`check_doc_consistency`) eklendi.
- `crates/server/src/lib.rs`: HTTP yanıtı sonrası `stream.flush()` ve `Shutdown::Write` eklendi.

## [Denetim notu] — 2026-12-06
- Denetim: `origin/main` `6288037` üzerinde Rust çalışma alanı (78 test), doğrulama kapısı ve canlı sunucu kapısı çalıştırıldı ve geçti.
- Denetimde bulunan düzeltilmesi gereken iddialar `docs/PLAN_SONSUZ_GELISTIRME.md` §1 ve `docs/BACKLOG.md` (B-001, B-003) içinde.
- Güvenlik bulgusu: WebSocket Origin kontrolü ve CSRF başlığı yok (B-004, B-005).
