# HANDOFF.md — Armor Horizon Durum ve Devir Kaydı

## Mevcut Durum
- Denetim raporu (`AUDIT_REPORT.md`), Anayasa v2.0 (`Armor Horizon Resmi Ürün ve Tasarım Anayasası.md`) ve Oyuncu Beklentileri (`PLAYER_EXPECTATIONS.md`) incelendi.
- Aşama 0 (İskele): `AGENTS.md`, `HANDOFF.md`, `rfc/RFC-TEMPLATE.md`, `rfc/RFC-001.md`, `rfc/RFC-002.md`, `rfc/ADR-001.md` ve CI kapıları oluşturuldu.
- Şemalar ve veri dosyaları (`schemas/`, `data/`) `schemaVersion`, `mass_kg`, `length_mm`, `density_kgm3`, `penetrator_type`, `ammo_rack`, `breech`, `optics` ve çoklu çıkışlı harita engelleriyle genişletildi.

## Açık Mimari Kararlar (İnsan Onayı Bekleyen Taslaklar)
1. **RFC-001:** Sabit tick hızı çelişkisi (Anayasa §8.2 `30 Hz` vs `PLAYER_EXPECTATIONS.md` §2/§6 `64 Hz`), BR çağ sınırı (`4.3` vs `4.7`), proje adlandırması (`Iron Horizon` vs `Armor Horizon`).
2. **RFC-002:** IP başına bağlantı sınırı, toplam eş sınırı (`MAX_PLAYERS`) ve oturum belirteci doğrulama akışı.
3. **ADR-001:** Tek otoriter runtime seçimi ve IEEE 754 float64 (Node) / float32 (Godot) tolerans politikası.

## Doğrulama Kanıtları
- `npm run check`: Başarılı (14 JS dosyası sözdizimi doğrulandı)
- `cargo test`: 3/3 Rust balistik testi geçti (`ballistics_core` -> `src/core/ballistics.wasm` Wasm çekirdeği, 100.000 atış NaN=0).
- `npm run validate`: 9 araç, 9 mühimmat, 3 harita doğrulandı (Doğma noktaları arası LoS ihlali = 0).
- `npm test`: 24/24 test geçti (Rust Wasm çekirdeği, De Marre, Lanz-Odermatt, Recovery FSM, Anti-Cheat, Duman LoS & Karşı-Batarya CEP, Trophy Hard-Kill APS, 16v16 32-araç Başsız QA Bot <= 3.0ms/tik, Krater bütçesi <= 4/tik, Koaksiyel MG, SHA-256 tekrar zinciri ve canlı WebSocket çok oyunculu E2E testi)
- Canlı HTTP duman testi (`127.0.0.1:18080`): `/health`, `/api/catalog` (9 araç, 9 mühimmat), `/api/armor-analyze`, `/api/replay` (`replay_valid=True`) doğrulandı.
- `godot_console.exe --headless --path . --check-only --script res://main.gd` & `res://server.gd`: Hatasız geçti
- `godot_console.exe --headless --path . --script res://tests/godot/test_server_security.gd`: 4/4 güvenlik testi geçti (NaN, 5000m ışınlanma, sıfır vektör reddi)
