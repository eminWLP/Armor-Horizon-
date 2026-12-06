# HANDOFF.md — Armor Horizon Durum ve Devir Kaydı

## Mevcut Durum (Denetlenen Baz: `d083aff` → Güncel)
- `Armor Horizon Resmi Ürün ve Tasarım Anayasası.md`, `AUDIT_REPORT.md` ve `PLAYER_EXPECTATIONS.md` doğrultusunda istemci XSS kapatma (`public/text_guard.js`, `public/game.js`), Godot sahne kök hizalaması (`server.tscn` → `Main`), Godot sızdırmaz kova hız kapısı (`move_budget_m`) ve ölü RPC / test dürüstlüğü kayıtları tamamlandı.

## Açık Mimari Kararlar ve Riskler (İnsan Onayı Bekleyenler)
1. **RFC-001:** Sabit tick hızı uzlaşısı (`30 Hz` varsayılan / `64 Hz` yapılandırma) ve `BR 1.0–4.7` WWII çağ sınırı.
2. **RFC-002:** IP başına bağlantı sınırı (`MAX_CONNECTIONS_PER_IP`) ve kriptografik oturum belirteci.
3. **ADR-001 (İstemci-Otorite Konum Açığı):** `server.gd` `validate_and_apply_input` artık `22 m/s` (`5.5 m` maksimum tampon) `move_budget_m` hız kapısı uygular; ancak konum vektörü hâlâ istemciden (`main.gd`) geldiği için tam sunucu-otoriteli fizik hareketi henüz uygulanmamıştır.
4. **Ölü RPC Yolları & Godot 4 RPC Checksum Hatası (`DOĞRULANAMADI / AÇIK RİSK`):**
   - `submit_fire`, `submit_extinguish` ve `sync_impact_event` ölü yollardır; `main.gd` tarafından çağrılmamaktadır.
   - `server.tscn` kökü `Main` olarak `main.tscn` ile hizalanmış olsa da, `tests/godot/test_rpc_path.ps1` headless koşusunda Godot 4.7 şu hatayı vermektedir:
     `ERROR: The rpc node checksum failed. Make sure to have the same methods on both nodes. Node path: /root/Main` (`submit_input_count=0`).
   - Nedeni: `server.gd`'de 5 `@rpc` metodu (`submit_input`, `submit_fire`, `submit_extinguish`, `sync_world_state`, `sync_impact_event`) bulunurken `main.gd`'de yalnızca 2 aktif `@rpc` (`submit_input`, `sync_world_state`) bulunmasıdır. Ağ protokolü / ölü RPC bağlantısı ayrı insan kararı gerektirdiğinden bu aşamada istemciye sahte stub eklenmemiştir.
5. **Sahte Enjeksiyon İçeren Test (`test_server_security.gd` #10):**
   - `server.peers[101]["fire_ticks"] = 90` satırı üretimde ulaşılamayan bir durumu enjekte ederek `validate_and_apply_extinguish` fonksiyonunu test eder; gerçek ateş/yangın akışını kanıtlamaz.

## Doğrulama Kanıtları (Ne Kanıtlar / Ne Kanıtlamaz)
1. **`npm run check`:** Başarılı (`src/` ve `test/` JS sözdizimi temiz). *Çalışma zamanı davranışını kanıtlamaz.*
2. **`npm test`:** **`45 / 45` geçti** (`duration_ms 397.019`).
   - `test/client_escape.test.js`: `escapeHtml('<img src=x onerror=alert(1)>')` çıktısının `<` içermediğini ve `&lt;img` içerdiğini kanıtlar. *Canlı tarayıcı DOM render testini kanıtlamaz.*
   - `public/game.js` `innerHTML` taraması: Kalan `innerHTML` satırları yalnızca boşaltma (`""`), sabit etiket veya katalog sayısal/kaçışlı (`escapeHtml`) şablonlarıdır; oyuncu kaynaklı tüm alanlar (`playerName`, `senderName`, `text`, `killerName`, `targetName`, `shooterName`, `ammoName`) `createElement` + `textContent` ile yazılır.
3. **`node --check public/game.js`:** Başarılı (sözdizimi temiz).
4. **`godot_console.exe --headless --path . --check-only --script res://main.gd`:** Başarılı (Godot Engine `v4.7.2.stable.official.ed1daf0bf`).
5. **`godot_console.exe --headless --path . --check-only --script res://server.gd`:** Başarılı.
6. **`godot_console.exe --headless --path . --script res://tests/godot/test_server_security.gd`:**
   - Çıktı: `Godot headless security & ballistics tests PASSED (12/12)`
   - Test #12: 60 Hz 2 saniye (`120` mesaj) hız kapısı altında toplam kabul edilen mesafenin `<= 50.0 m` (`22*2 + 5.5 + 0.5`) kaldığını kanıtlar.
   - Test #10: Yalnızca birim fonksiyon davranışını kanıtlar; üretimde canlı RPC akışını kanıtlamaz.
7. **`tests/godot/test_rpc_path.ps1`:** ÇALIŞTIRILDI — `submit_input_count=0` (`The rpc node checksum failed`, yukarıdaki #4 numaralı açık risk).
