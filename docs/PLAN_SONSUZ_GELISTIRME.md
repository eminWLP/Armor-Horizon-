# Armor Horizon — Sonsuz Geliştirme Planı (SGP)

Denetim tarihi: 2026-12-06 · Denetlenen baz: `origin/main` `6288037`.

Bu belge, bir yapay zekâ ajanının (Antigravity veya başka) projeyi süresiz geliştirmesi için çalışma sözleşmesidir. Bitiş noktası yoktur. Her döngü kanıtla kapanır ve tanımlı insan kontrol noktalarında durur. "Sonsuz" bir otonomi izni değildir; sınırsız döngüdür.

## 1. Mevcut durum (denetim kanıtıyla)

| İddia | Denetim sonucu |
|---|---|
| Rust çekirdeği, sunucu, istemci köprüsü | Doğrulandı: `cargo test --workspace --locked` → 78 geçti, 0 başarısız |
| Doğrulama kapısı | Doğrulandı: `cargo run -p xtask -- verify` → PASSED |
| Canlı sunucu (HTTP + `public/` + WS maç akışı) | Doğrulandı: `node tools/verify_live_rust_server.mjs` → PASSED |
| Parite kapısı (`tools/verify_rust_parity.mjs`) | DOĞRULANAMADI: dosya git geçmişinde hiç yok |
| Godot güvenlik testi `test_server_security.gd` (12/12) | DOĞRULANAMADI: dosya, legacy `server.gd` ile birlikte silinmiş |
| Godot 4.7 maç kapısı | DOĞRULANAMADI: denetim ortamında Godot binary'si yok; sahibinin makinesinde teyit gerekir |
| RFC-003..006 "KABUL EDİLDİ — uygulandı" | İnsan onayı kaydı yok; balans/içerik değerleri uygulanmış (bkz. `docs/ONAY_KAYITLARI.md`) |
| Legacy silme kapıları #1–#4 "tamamlandı" | Kapı #1 (parite) çalıştırılamıyor; silme onaylı kayda bağlanmadı. Legacy kodu git geçmişinde duruyor |
| Ağ güvenliği | WebSocket el sıkışmasında `Origin` kontrolü yok; `/api/reset` ve matchmaker uçlarında başlık/token kontrolü yok |
| README | 22 satır; yalnızca yapıyı listeler. "Tamamlandı" ifadesi HANDOFF'tadır |

Sonuç: çekirdek çalışır. "Tamamlandı" iddiası kanıtlanamaz. Sonsuz geliştirme, Faz 0 ve Faz 1 kapanmadan başlamaz.

## 2. Değişmez ilkeler

1. Kanıt olmadan "tamam" denmez. Her iddia bir komutun çıktısına bağlanır.
2. Her döngü yeşil kapıyla biter ya da durur. Kırmızı kapıda yeni iş alınmaz.
3. İnsan kapıları (AGENTS §7) ajanın kararı değildir.
4. Balans ve içerik değerleri için RFC + insan onayı kaydı (`docs/ONAY_KAYITLARI.md`) gerekir. Değer uydurulmaz.
5. Test silinmez, `#[ignore]` ile atlanmaz, eşik gevşetilmez. Test sayısı düşemez; düşerse gerekçe ve insan onayı yazılır.
6. Hata düzeltmesi önce kırmızı regresyon testi ister.
7. Yeni dış bağımlılık için ADR gerekir.
8. Yapılan değişiklik küçüktür: tek konu, tercihen 400 satırın altında. Büyük iş RFC/ADR ile bölünür.
9. Belge ve kod uyumu otomatik denetlenir. Belgedeki her dosya yolu ve test sayısı gerçek olmalıdır.

## 3. Faz 0 — Dürüstlük ve kapı sağlığı (ilk iki döngü, zorunlu)

- **F0.1** `HANDOFF.md`: doğrulanamayan iddiaları düzelt. Parite kapısı ve `test_server_security.gd` iddiası kaldırılır veya gerçek dosyayla değiştirilir. Test sayısı `cargo test` çıktısından alınır (şu an 78).
- **F0.2** `docs/ONAY_KAYITLARI.md`: RFC-003..006 için onay kanıtı yoksa durum "ONAY_BEKLİYOR (uygulandı, onay bekleniyor)" olarak düzeltilir. Uygulanan değerler listelenir. Geri alma kararı insana sorulur; ajan kendi başına geri almaz.
- **F0.3** Godot kapılarını tekrarlanabilir betiklere bağla (`tests/godot/run_*.ps1`). Godot yoksa çıktı "ÇALIŞTIRILMADI" olur, "geçti" yazılmaz.
- **F0.4** `xtask verify` içine doküman-kod tutarlılık denetimi eklenir: belgelerdeki dosya yolları var olmalı; test sayısı iddiası gerçek çıktıyla eşleşmeli.

## 4. Faz 1 — Güvenlik sertleştirme (Faz 0'dan sonra, sırayla)

- **S1 WebSocket Origin doğrulaması (CSWSH).** `ALLOWED_ORIGINS` ortam değişkeni. Varsayılan: bağlanılan `PORT` ile `127.0.0.1` ve `localhost`. İzinsiz Origin → 403. Test: yabancı Origin reddedilir, izinli kabul edilir.
- **S2 CSRF koruması.** `POST /api/reset` ve `/api/matchmaker/*` için zorunlu özel başlık (`X-Armor-Client`) ve Origin kontrolü. Basit (simple) istekler reddedilir. `public/` çağrıları başlığı ekler. Test.
- **S3** `/api/client-error`: boyut ve hız sınırı; satır sonu karakterleri temizlenir. Test.
- **S4** `docs/SECURITY.md`: yüzeyler, bağlama politikası, `PORT`, `0.0.0.0` için ADR gereği.
- **S5** HTTP ve WebSocket ayrıştırıcılarına std-only fuzz döngüsü (rastgele bayt, panik yok).

## 5. Sürekli geliştirme döngüsü (SGD)

Her döngü şu sırayla çalışır:

1. **Sağlık:** `cargo run -p xtask -- verify`, `cargo test --workspace --locked`, `node tools/verify_live_rust_server.mjs`. Kırmızıysa önce onu düzelt; yeni iş alma.
2. **Denetim:** tick süresi, snapshot boyutu, bağımlılık yaşı, belge uyumu. Bulgular `docs/BACKLOG.md`'ye yazılır.
3. **Seçim:** `docs/BACKLOG.md`'den en yüksek öncelikli, kabul kriterli iş alınır. Her iş şuna izlenebilir olmalı: Anayasa/PE maddesi, denetim bulgusu, insan isteği veya kapı başarısızlığı.
4. **Karar gerekiyorsa:** RFC taslağı açılır ve insan yanıtı beklenirken başka iş yapılır.
5. **Uygulama:** kırmızı test, sonra kod, sonra yeşil.
6. **Doğrulama:** kapılar yeşil; test sayısı aynı veya artmış.
7. **Kayıt:** atomik commit (`tür(kapsam): açıklama`); `HANDOFF.md` döngü raporu; `docs/BACKLOG.md` ve `CHANGELOG.md` güncellenir.

**Döngü raporu biçimi (HANDOFF'a):** tarih · commit · kapılar (komut → sonuç) · değişen dosyalar · ölçümler · riskler · onay bekleyen RFC'ler · sonraki üç iş.

## 6. Epikler ve sağlık ölçütleri

Epiklerin bitişi yoktur. Her biri bir sağlık ölçütüyle izlenir.

- **E1 Doğruluk ve kanıt.** Sağlık: belgede kanıtsız iddia sıfır.
- **E2 Güvenlik.** Sağlık: S1–S5 yeşil; her yeni uç için güvenlik testi var.
- **E3 Oyun kuralları ↔ Anayasa.** Sağlık: her Anayasa maddesi için "test var / bilinen açık" kaydı. Eksik madde backlog'a girer.
- **E4 İçerik (araç, mühimmat, harita).** Sağlık: her değişiklik RFC + onay kaydı taşır; doğrulayıcı kapsamı artar.
- **E5 Performans.** Sağlık: 16v16 botlu maçta tick ≤ 3.0 ms (Anayasa §8.2); istemci başına bant genişliği bütçesi ölçülür ve belgelenir.
- **E6 Simülasyon kalitesi.** Sağlık: uzun botlu regresyon yeşil; kaydedilen maç yeniden oynatıldığında `state_digest` aynı çıkar.
- **E7 İstemci ve erişilebilirlik.** Sağlık: olay sözleşmesi testleri yeşil; renk kodu Okabe-Ito uyumlu. Yeni oyun mantığı JS'e eklenmez.
- **E8 İşletim ve sürüm.** Sağlık: SemVer etiketi, CHANGELOG, yapılandırma ortam değişkeniyle, sağlık ucu.
- **E9 Topluluk ve federasyon (Anayasa §5.1).** Sağlık: NAT/relay kararları RFC ile onaylanmış. Ajan bu epikte yalnızca taslak yazar.

## 7. Otonomi matrisi

| İş türü | Ajan kendi başına yapar | İnsan onayı gerekir |
|---|---|---|
| Refactor (davranış aynı, testler yeşil) | Evet | — |
| Yeni test, belge düzeltmesi (kanıtlı) | Evet | — |
| Güvenlik düzeltmesi (testli) | Evet | Politika değişikliği (bağlama, TLS, kimlik modeli) |
| Performans iyileştirmesi (ölçümlü, davranış aynı) | Evet | Protokol değişikliği |
| Yeni özellik | Yalnızca Anayasa/PE maddesine bağlıysa ve RFC varsa | Her yeni özellik için RFC onayı |
| Balans, içerik, onarım değerleri | Hayır | Evet (RFC + onay kaydı) |
| Yeni bağımlılık | Hayır | Evet (ADR) |
| Protokol kırıcı değişiklik | Hayır | Evet (ADR + insan) |
| Anayasa veya PLAYER_EXPECTATIONS düzenlemesi | Hayır | Evet (RFC; ajan düzenlemez) |
| Legacy kodun geri getirilmesi veya yeniden yazılması | Hayır | Evet |

## 8. Ölçütler ve bütçeler

- Kapı yeşil oranı: commit başına %100.
- Test sayısı: monoton artan veya sabit. Azalma insan onayı gerektirir.
- Tick süresi (16v16 botlu, referans makine): ≤ 3.0 ms. Ölçüm aracı B-009 ile gelir.
- Snapshot boyutu: ilk ölçümden sonra RFC ile bütçe belirlenir. Legacy referansı: 64.6 KB/istemci/tik (JS, 32 araç). Rust sunucu için bu ölçüm henüz yapılmadı.
- Bilinen açık sayısı: hedef 0. Yeni açık = RFC.
- Belge doğruluğu: doküman-kod denetiminde ihlal sıfır.

## 9. Durdurma koşulları ve insan kontrol noktaları

Ajan şu durumlarda durur ve insana sorar:
- Aynı kapı arka arkaya iki kez kırmızı.
- Bir insan kapısı (AGENTS §7) tetiklendi.
- Güvenlik açığı bulundu ve düzeltilemiyor.
- Bir kural ile bir iş çelişiyor.
- Üç döngü üst üste ilerleme yok.

Ek olarak: her 10 döngüde bir tam döngü raporu verilir. Her sürümde (SemVer etiketi) insan incelemesi yapılır.

## 10. Hafıza dosyaları

Ajan her oturumu şu dosyaları okuyarak başlatır: `AGENTS.md`, bu plan, `HANDOFF.md`, `docs/BACKLOG.md`, `docs/ONAY_KAYITLARI.md`, `docs/KNOWN_GAPS.md`, `CHANGELOG.md`.

## 11. İlk iş paketi

Sıra: F0.1 → F0.2 → F0.4 → S1 → S2 → S3 → S4 → F0.3 (Godot ortamı varsa) → S5. Her biri `docs/BACKLOG.md`'de kabul kriteriyle kayıtlıdır.
