# BACKLOG — Sonsuz geliştirme için iş listesi

Kurallar: `docs/PLAN_SONSUZ_GELISTIRME.md`. Her iş kabul kriteriyle başlar. "Karar gerekir mi" sütunu "Evet" ise iş, insan yanıtı gelene kadar RFC taslağı olarak kalır.

| ID | Öncelik | Epik | İş | Kabul kriteri | Karar gerekir mi |
|---|---|---|---|---|---|
| B-001 | P0 | E1 | HANDOFF iddialarını komut çıktısıyla eşle (parite kapısı, `test_server_security.gd`, test sayısı 78) | Her iddia çıktıya bağlı; kanıtsız olanlar "DOĞRULANAMADI" | Hayır |
| B-002 | P0 | E1 | Godot kapılarını tekrarlanabilir betiğe bağla (`tests/godot/run_*.ps1`) | Godot varsa "PASSED" satırı; yoksa "ÇALIŞTIRILMADI" | Hayır |
| B-003 | P0 | E1 | RFC-003..006 onay kayıtları | `docs/ONAY_KAYITLARI.md`'de her kabul için onay kanıtı veya durum düzeltmesi | Evet (kullanıcı) |
| B-004 | P0 | E2 | WebSocket Origin doğrulaması (S1) | Yabancı Origin 403; izinli kabul; test var | Evet (izinli liste politikası) |
| B-005 | P0 | E2 | CSRF koruması: özel başlık + Origin (S2) | Basit POST reddi testi; `public/` çağrıları güncel | Evet (başlık politikası) |
| B-006 | P1 | E2 | `/api/client-error` boyut/hız sınırı, log temizliği (S3) | Testler yeşil | Hayır |
| B-007 | P1 | E2 | `docs/SECURITY.md` tehdit modeli (S4) | Belge var; xtask varlığını denetler | Hayır |
| B-008 | P1 | E2 | HTTP ve WS ayrıştırıcı fuzz döngüsü, std-only (S5) | 100 000 rastgele girdi panik üretmez | Hayır |
| B-009 | P1 | E5 | Tick süresi ve snapshot boyutu ölçümü (`xtask bench`) | Baseline JSON; CI'da raporlanır | Hayır |
| B-010 | P1 | E5 | Snapshot delta / ikili protokol RFC taslağı | RFC açık; insan kararı bekleniyor | Evet (protokol) |
| B-011 | P1 | E3 | Anayasa maddesi ↔ test eşleme tablosu (`docs/ANAYASA_KAPSAM.md`) | Her madde: test var / bilinen açık | Hayır |
| B-012 | P1 | E1, E8 | `cargo fmt --check` ve mevcutsa `clippy` kapıya eklensin | Kapı yeşil | Hayır |
| B-013 | P2 | E4 | İçerik doğrulayıcısını genişlet (ERA–HEAT ilişkisi, modül tutarlılığı) | Sınıflandırılmış hatalar ve testler | Kural: hayır; değer: evet |
| B-014 | P2 | E6 | 1000 maçlık botlu regresyon ve replay yeniden-simülasyonu | Yeniden oynatılan maçta `state_digest` eşleşir | Hayır |
| B-015 | P2 | E8 | SemVer etiketi, CHANGELOG, sürüm kapısı | Etiket ve notlar | Evet (ilk sürüm numarası) |
| B-016 | P2 | E7 | İstemci olay sözleşmesi testleri (JS'e mantık eklemeden) | Olay şeması doğrulanır | Hayır |
| B-017 | P3 | E9 | Federasyon, NAT ve relay RFC taslağı | RFC açık; insan kararı bekleniyor | Evet |
