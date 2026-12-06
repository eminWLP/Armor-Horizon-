# ONAY_KAYITLARI — İnsan onayı kayıtları

Kural: Balans, içerik veya politika kararı, bu dosyada insan onayı kaydı olmadan "KABUL" sayılmaz. Ajan bu tabloyu kendi kendine doldurmaz; yalnızca insan yanıtını işler.

| RFC | Durum | Onay kanıtı | Uygulanan değerler | Eylem |
|---|---|---|---|---|
| RFC-2026-003 | ONAY_BEKLİYOR (uygulandı, onay bekleniyor) | YOK | WWII BR değerleri: `vehicle-heavy-tank-tiger` 4.7, `vehicle-tank-destroyer-m18` 4.3, `vehicle-medium-tank-m4` 3.7, `vehicle-spg-m7-priest` 3.7, `vehicle-spaag-test` 3.3 | Kullanıcı onaylar, değiştirir veya geri alır |
| RFC-2026-004 | ONAY_BEKLİYOR (uygulandı, onay bekleniyor) | YOK | `ammo-heat-105-m456` eklendi; `vehicle-mbt-m60a1` HEAT yükü | Kullanıcı onaylar, değiştirir veya geri alır |
| RFC-2026-005 | ONAY_BEKLİYOR (uygulandı, onay bekleniyor) | YOK | `MAX_REPAIR_KITS = 3`, `REPAIR_COOLDOWN_AFTER_HIT_S = 5.0` | Kullanıcı onaylar, değiştirir veya geri alır |
| RFC-2026-006 | ONAY_BEKLİYOR (uygulandı, onay bekleniyor) | YOK (ajan Seçenek B'yi seçti) | `AGENTS.md` §7 ile uyum | Kullanıcı Seçenek A/B kararını verir |
| RFC-2026-007 | ONAY_BEKLİYOR (uygulandı, onay bekleniyor) | Godot 4.7.2.0 çıktısı `tests/godot/run_godot_gates.ps1` ile doğrulanır | `crates/godot-client` + `tests/godot/test_rust_server_match.gd` | Kullanıcı Godot kapısını ve fazı onaylar |

Onay şablonu (her satır için):
- Onaylayan: ______  Tarih: ______  Karar: onay / değişiklik / geri alma  Not: ______
