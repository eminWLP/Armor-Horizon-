# HANDOFF.md — Armor Horizon Durum ve Devir Kaydı

## Mevcut Durum
- `Armor Horizon Resmi Ürün ve Tasarım Anayasası.md`, `AUDIT_REPORT.md` ve `PLAYER_EXPECTATIONS.md` gereksinimleri doğrultusunda tüm çekirdek, ağ, 3D Web istemci, Rust/Wasm, QA Fuzz ve Godot 4.7 sistemleri tamamlandı ve `main` dalına aktarıldı.

## Açık Mimari Kararlar (İnsan Onayı Bekleyen Taslaklar)
1. **RFC-001:** Sabit tick hızı uzlaşısı (`30 Hz` varsayılan / `64 Hz` yapılandırma) ve `BR 1.0–4.7` WWII çağ sınırı.
2. **RFC-002:** IP başına bağlantı sınırı (`MAX_CONNECTIONS_PER_IP`) ve kriptografik oturum belirteci.
3. **ADR-001:** Node/Wasm (`float64`) ve Godot (`float32`) arası `<= %0.1` tolerans politikası.

## Doğrulama Kanıtları
- `cargo test`: **4 / 4** Rust testi geçti (`ballistics_core` → `src/core/ballistics.wasm`, De Marre, Lanz-Odermatt, rüzgârlı uçuş integrasyonu, 100.000 atış NaN=0).
- `npm run check` + `node --check public/game.js`: Başarılı (tüm Node çekirdek/test/araç dosyaları ve `public/game.js` sözdizimi temiz).
- `npm run validate`: **10 araç, 10 mühimmat, 3 harita** doğrulandı (`0` doğma LoS ihlali).
- `npm run replay:verify`: Bit-birebir SHA-256 tekrar zinciri doğrulandı (`b42c4558dc39ba90...`).
- `npm run qa:fuzz`: **1.000 tik 16v16 (32 araç)** NaN/Inf/exploit stres testi `1.007 ms/tik` ile geçti (`0` NaN/Inf).
- `npm test`: **41 / 41** test geçti (Rust Wasm çekirdeği, Merkezi Hata Yönetimi `GlobalErrorHandler` & `/api/client-error`, Gövde Siperi / Hull-Down & Canlı Nişangâh Deliş Göstergesi, KMT Sis Topçusu `[B]` & 3B Balistik Yay, Maç Telemetrisi & AAR Verimlilik Kartı, Manga Koordinasyonu `+25` & `squadId`, Mürettebat Rol Cezaları `crew_driver`/`crew_gunner`/`crew_loader`/`crew_commander`, Host Migration, Dinamik Hava/Sis PVS, Stabilizatör salınımı, M1A2 Abrams Iron Fist APS & ERA, 3-Kademeli Hibrit BR Eşleştirici, Akustik TDOA çözücüsü, Recovery FSM, Anti-Cheat, Duman LoS, Karşı-Batarya CEP, Trophy Hard-Kill APS, Keşif İHA/ECM/LWR, SPG FO dolaylı atış, Krater bütçesi, Koaksiyel MG, Zırh Duvarı & Modül Felci, 16v16 Başsız QA Bot ve canlı WebSocket çok oyunculu E2E testi).
- `godot_console.exe --headless`: `main.gd`, `server.gd` `--check-only` ve `tests/godot/test_server_security.gd` (**10 / 10** — `submit_fire` 5s atış hızı sınırı, `submit_extinguish` FPE hak kontrolü, harita sınırı dışı konum & `NaN` yön reddi dahil) hatasız geçti.
- `TODO` / `FIXME` taraması: Üretim kodunda `0` bulgu.
