# HANDOFF.md — Armor Horizon Durum ve Devir Kaydı

## Mevcut Durum
- `Armor Horizon Resmi Ürün ve Tasarım Anayasası.md`, `AUDIT_REPORT.md` ve `PLAYER_EXPECTATIONS.md` gereksinimleri doğrultusunda tüm çekirdek, ağ, 3D Web istemci, Rust/Wasm ve Godot 4.7 sistemleri tamamlandı ve `main` dalına aktarıldı.

## Açık Mimari Kararlar (İnsan Onayı Bekleyen Taslaklar)
1. **RFC-001:** Sabit tick hızı uzlaşısı (`30 Hz` varsayılan / `64 Hz` yapılandırma) ve `BR 1.0–4.7` WWII çağ sınırı.
2. **RFC-002:** IP başına bağlantı sınırı (`MAX_CONNECTIONS_PER_IP`) ve kriptografik oturum belirteci.
3. **ADR-001:** Node/Wasm (`float64`) ve Godot (`float32`) arası `<= %0.1` tolerans politikası.

## Doğrulama Kanıtları
- `cargo test`: **4 / 4** Rust testi geçti (`ballistics_core` → `src/core/ballistics.wasm`, De Marre, Lanz-Odermatt, rüzgârlı uçuş integrasyonu, 100.000 atış NaN=0).
- `npm run check`: Başarılı (`16` JS dosyası sözdizimi temiz).
- `npm run validate`: **10 araç, 10 mühimmat, 3 harita** doğrulandı (`0` doğma LoS ihlali).
- `npm run replay:verify`: Bit-birebir SHA-256 tekrar zinciri doğrulandı.
- `npm test`: **31 / 31** test geçti (Rust Wasm çekirdeği, M1A2 Abrams Iron Fist APS & ERA blokları, 3-Kademeli Hibrit BR Eşleştirici, Akustik TDOA çözücüsü, Recovery FSM, Anti-Cheat + nişan anomali denetimi, Duman LoS, Karşı-Batarya CEP, Trophy Hard-Kill APS, Keşif İHA/ECM/LWR, SPG FO dolaylı atış, Krater bütçesi, Koaksiyel MG, Zırh Duvarı & Modül Felci mikro ödülleri, 16v16 32-araç Başsız QA Bot `<= 3.0 ms/tik` ve canlı WebSocket çok oyunculu E2E testi).
- `godot_console.exe --headless`: `main.gd`, `server.gd` `--check-only` ve `tests/godot/test_server_security.gd` (**5 / 5**) hatasız geçti.
- `TODO` / `FIXME` taraması: Üretim kodunda `0` bulgu.
