# HANDOFF.md — Armor Horizon Durum ve Devir Kaydı

## Mevcut Durum
- `Armor Horizon Resmi Ürün ve Tasarım Anayasası.md`, `AUDIT_REPORT.md` ve `PLAYER_EXPECTATIONS.md` gereksinimleri doğrultusunda tüm çekirdek, ağ, 3D Web istemci, Rust/Wasm, QA Fuzz ve Godot 4.7 sistemleri tamamlandı ve `main` dalına aktarıldı.

## Açık Mimari Kararlar (İnsan Onayı Bekleyen Taslaklar)
1. **RFC-001:** Sabit tick hızı uzlaşısı (`30 Hz` varsayılan / `64 Hz` yapılandırma) ve `BR 1.0–4.7` WWII çağ sınırı.
2. **RFC-002:** IP başına bağlantı sınırı (`MAX_CONNECTIONS_PER_IP`) ve kriptografik oturum belirteci.
3. **ADR-001:** Node/Wasm (`float64`) ve Godot (`float32`) arası `<= %0.1` tolerans politikası.

## Doğrulama Kanıtları
- `cargo test`: **7 / 7** Rust testi (`ballistics_core` → `src/core/ballistics.wasm`: De Marre, Lanz-Odermatt, TDOA üçgenleme, BR/Çağ eşleştirici, modül/mürettebat hasar çarpanları, sekme/şarapnel/AABB/PVS LoS geometrisi, 100.000 atış NaN=0) + **1 / 1** `rust/armor_server` yerel Rust HTTP/balistik sunucu testi geçti.
- `npm run ai:audit`: Otonom yapay zekâ doğrulama hattı (`tools/ai_dev_loop.mjs`) ile **12 / 12** çok dilli kapı tek komutta doğrulandı.
- `npm run check` + `node --check public/game.js`: Başarılı (tüm Node çekirdek/test/araç dosyaları ve `public/game.js` sözdizimi temiz).
- `npm run validate`: **10 araç, 10 mühimmat, 3 harita** doğrulandı (`0` doğma LoS ihlali).
- `npm run replay:verify`: Bit-birebir SHA-256 tekrar zinciri doğrulandı (`b42c4558dc39ba90...`).
- `npm run qa:fuzz`: **1.000 tik 16v16 (32 araç)** NaN/Inf/exploit stres testi **`0.381 ms/tik`** (Rust/Wasm LoS & PVS hızlandırmasıyla) ile geçti (`0` NaN/Inf).
- `npm test`: **44 / 44** test geçti (Rust/Wasm LoS & deliş paritesi, Taktik Bot AI elmas açı/LWR sis/kurtarma, Kum Fırtınası & Gece Muharebesi dinamik 3B hava durumu, Merkezi Hata Yönetimi `GlobalErrorHandler` & `/api/client-error`, Gövde Siperi / Hull-Down & Canlı Nişangâh Deliş Göstergesi, KMT Sis Topçusu `[B]` & 3B Balistik Yay, Maç Telemetrisi & AAR Verimlilik Kartı, Manga Koordinasyonu `+25` & `squadId`, Mürettebat Rol Cezaları, Host Migration, Stabilizatör salınımı, M1A2 Abrams Iron Fist APS & ERA, 3-Kademeli Hibrit BR Eşleştirici, Akustik TDOA çözücüsü, Recovery FSM, Anti-Cheat, Duman LoS, Karşı-Batarya CEP, Trophy Hard-Kill APS, Keşif İHA/ECM/LWR, SPG FO dolaylı atış, Krater bütçesi, Koaksiyel MG, Zırh Duvarı & Modül Felci, 16v16 Başsız QA Bot ve canlı WebSocket çok oyunculu E2E testi).
- `godot_console.exe --headless`: `main.gd`, `server.gd` `--check-only` ve `tests/godot/test_server_security.gd` (**11 / 11** — `submit_fire`, `submit_extinguish`, sekme/overmatch paritesi, harita sınırı & `NaN` yön reddi dahil) hatasız geçti.
- `TODO` / `FIXME` taraması: Üretim kodunda `0` bulgu.
