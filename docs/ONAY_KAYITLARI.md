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

Onay şablonu (her satır için):
- Onaylayan: ______  Tarih: ______  Karar: onay / değişiklik / geri alma  Not: ______
