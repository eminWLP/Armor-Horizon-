# ONAY_KAYITLARI — İnsan onayı kayıtları

Kural: Balans, içerik veya politika kararı, bu dosyada insan onayı kaydı olmadan "KABUL" sayılmaz. Ajan bu tabloyu kendi kendine doldurmaz; yalnızca insan yanıtını işler.

| RFC | Durum | Onay kanıtı | Uygulanan değerler | Eylem |
|---|---|---|---|---|
| RFC-2026-003 | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | YOK | WWII BR değerleri: `vehicle-heavy-tank-tiger` 4.7, `vehicle-tank-destroyer-m18` 4.3, `vehicle-medium-tank-m4` 3.7, `vehicle-spg-m7-priest` 3.7, `vehicle-spaag-test` 3.3 | Kullanıcı isterse değiştirir; döngü devam eder |
| RFC-2026-004 | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | YOK | `ammo-heat-105-m456` eklendi; `vehicle-mbt-m60a1` HEAT yükü | Kullanıcı isterse değiştirir; döngü devam eder |
| RFC-2026-005 | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | YOK | `MAX_REPAIR_KITS = 3`, `REPAIR_COOLDOWN_AFTER_HIT_S = 5.0` | Kullanıcı isterse değiştirir; döngü devam eder |
| RFC-2026-006 | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | YOK (ajan Seçenek B'yi seçti) | `AGENTS.md` §7 ile uyum | Kullanıcı Seçenek A/B kararını isterse değiştirir |
| RFC-2026-007 | ONAY_BEKLİYOR (uygulandı, onay bekleniyor) | Godot 4.7.2.0 çıktısı `tests/godot/run_godot_gates.ps1` ile doğrulanır | `crates/godot-client` + `tests/godot/test_rust_server_match.gd` | Kullanıcı Godot kapısını ve fazı onaylar |
| B-104 (Delta v2) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `protocolVersion: 1` varsayılan geri dönüş; `protocolVersion: 2` `state_delta` açar | `SnapshotDelta` + `v1` tam snapshot uyumu | Kullanıcı isterse varsayılanı değiştirir |
| B-107 (Lag Comp) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `SimConfig::lag_comp_enabled = true`, `lag_comp_max_ms = 200.0` | `pose_history` + `rewind_vehicle_pose` (`<= 200 ms`) | Kullanıcı isterse bayrağı/sınırı değiştirir |
| B-108 (Crew Heal) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `crew_heal_enabled = true`, `CREW_HEAL_DELAY_S = 45.0` | 45 sn hasarsızlık sonrası %35 işlevsel seviye | Kullanıcı isterse bayrağı/süreyi değiştirir |
| B-109 (Hit Marker) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `hit_markers_enabled = true`, `HIT_MARKER_TTL_S = 8.0` | Takım içi 8 sn sabit vuruş işaretçisi | Kullanıcı isterse bayrağı/süreyi değiştirir |
| B-110 (Game Modes) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `mode_preset = Realistic` (Arcade/Realistic/Simulator) | Hız/yükleme çarpanı ve `hud_assists` bayrağı | Kullanıcı isterse varsayılan modu değiştirir |
| B-111 (Max 2 SPG) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `MAX_SPG_PER_TEAM = 2` | `Matchmaker::enqueue_with_class` + `form_match` SPG sınırı | Kullanıcı isterse sınırı değiştirir |
| B-112 (Spall Cone & Fuse) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `spall_cone_enabled = true`, `fuse_delay_m_override = None` | APFSDS/APCR 18°/0m, APHE/APCBC 36°/0.9m, AP 24°/0m, HEAT/ATGM 14°/0.1m, HE 75°/0.4m | Kullanıcı isterse bayrağı/açıları değiştirir |
| B-122 (Bot Backfill) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `QueueMode::Public` kapalı, `QueueMode::Training` açık | `fill_empty_slots_with_bots` | Kullanıcı isterse modu değiştirir |
| B-131 (Earn-Only Progression) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `credit_per_damage = 2`, `xp_per_kill = 250`, `paid_items_allowed = false` | `PlayerProfile` + `TECH_TREE` | Kullanıcı isterse oranları değiştirir |
| B-133 (Blowout Panels) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `blowout_panels_enabled = true` | Cook-off dışa yönlendirme + `8.0s` yükleme cezası | Kullanıcı isterse bayrağı değiştirir |
| B-134 (Camo Detection) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `camo_detection_enabled = true`, `camo_visibility_multiplier = 0.80` | `camo_hex` olan araçta tespit menzili `%80` | Kullanıcı isterse çarpanı değiştirir |
| B-132 (Crew Skills) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `CrewSkills` (0..=5), +%3/-%3 kademeli | `reload/mobility/repair/spotting` çarpanları | Kullanıcı isterse oranları değiştirir |
| B-135 (Rangefinder) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `rangefinder_enabled = true` | LRF `3000 m`, optik `800 m` menzil | Kullanıcı isterse sınırları değiştirir |
| B-136 (Crew Replacement) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `crew_replacement_enabled = true`, `CREW_REPLACEMENT_DELAY_S = 20.0` | Yedek mürettebat 20 sn sonra `%50` can | Kullanıcı isterse süreyi değiştirir |
| B-130 (Mod Pack Loader) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `load_mod_pack` (`manifest.json` + `Catalog`) | Şema doğrulamalı mod yükleme | Kullanıcı isterse giriş noktalarını değiştirir |
| B-141 (Capture Resupply) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `capture_resupply_enabled = true` | Dost bölgede duran araç 1.5x yükler ve kit yeniler | Kullanıcı isterse bayrağı değiştirir |
| B-129 (Map Editor Schema) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `parse_and_validate_map_json` | `schemaVersion = 2.0` + doğuş + sınır denetimi | Kullanıcı isterse kuralları genişletir |
| B-119 (Leaderboard Persistence) | VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR | `save/load/backup_leaderboard_snapshot` | JSON dosya kalıcılığı (SQLite için ADR beklenir) | Kullanıcı SQLite ADR onaylarsa taşınır |
| RFC-2026-008 (`B-017` Federasyon/NAT/Relay) | BLOKE-İNSAN (TASLAK AÇILDI) | `rfc/RFC-2026-008-federation-nat-relay.md` | Kod uygulanmadı; yalnızca RFC taslağı yazıldı | Kullanıcı Seçenek A/B ve anahtar modelini seçer |
| RFC-2026-009 (`B-010` İkili Snapshot v3) | BLOKE-İNSAN (TASLAK AÇILDI) | `rfc/RFC-2026-009-binary-snapshot-protocol.md` | `v1`/`v2` JSON aktif; `v3` binary RFC taslağı yazıldı | Kullanıcı ikili protokol ve hassasiyeti onaylar |

Onay şablonu (her satır için):
- Onaylayan: ______  Tarih: ______  Karar: onay / değişiklik / geri alma  Not: ______
