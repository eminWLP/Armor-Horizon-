# SEVİYE HEDEFLERİ — 17 alanda "en iyi seviye" tanımı (ücretsiz araçlarla)

Denetim: `origin/main` `6288037` · Kaynak: `docs/ARASTIRMA_TUR.md`

"En iyi seviye" tek bir sayı değildir. Bu belge her alan için şunları tanımlar: mevcut durum (kanıtlı), ölçülebilir hedef, ücretsiz araç, kabul testi ve öncelik. Hedef değerler **önerilidir**; ilk ölçümden sonra gerçek veriyle kalibre edilir ve `docs/ONAY_KAYITLARI.md` içine yazılır.

Gerçekçilik notu: War Thunder ve World of Tanks gibi ticari oyunların içerik ve sunucu ölçeği, ücretsiz bir projede ekip ve kapasiteyle birlikte kurulur. Bu projede hedef, **mekanik derinlik, teknik kalite ve sürdürülebilirlikte** en iyi açık kaynak seviyesidir. İçerik ve sunucu ölçeği topluluk katkısıyla büyür.

| # | Alan | Mevcut durum (kanıt) | Hedef (önerilen ölçü) | Ücretsiz araç veya kaynak | Kabul testi | Öncelik |
|---|---|---|---|---|---|---|
| A1 | Oynanış ve denge | Mekanik çekirdek var; mod, ilerleme ve denge panosu yok | Arkade, Gerçekçi, Simülatör ön ayarları; her araç için istatistik raporu | Rust sim, `xtask stats` | Üç ön ayar aynı senaryoda farklı ve testli çıktı üretir | P0 |
| A2 | Balistik ve hasar | Delme, sekme, şarapnel oranı var; koni ve fuze yok | Şarapnel konisi, fuze mesafesi, ventilasyon, HEAT ve HESH türleri | Rust; kamuya açık referans verileri | Altın değer testleri; NaN taraması | P1 |
| A3 | Mürettebat ve ilerleme | Roller ve hasar var; iyileşme, değişim, beceri yok | Otomatik iyileşme, mürettebat değişimi, yalnızca kazanımla beceriler | Rust sim | Deterministik testler; ücretli öğe sayısı 0 | P1 |
| A4 | Eşleştirme | BR, bilet ve squad parity var; SPG sınırı yok | Takım başına en fazla 2 SPG; kuyruk süresi ölçümü | Rust matchmaker, simülasyon | 10.000 kuyruk simülasyonunda başarısızlık oranı raporlanır | P1 |
| A5 | Bot yapay zekâsı | Taktik bot var; navigasyon ve zorluk seviyesi yok | Izgara veya navmesh yol bulma, roller, üç zorluk seviyesi, antrenman modu | Rust (A*), Hovertank fikri | Engelli haritada yol testi; zorluk testi | P1 |
| A6 | Netcode | Tam JSON snapshot; tahmin, enterpolasyon, gecikme telafisi yok | Yerel tankta görsel gecikme ≤ 16 ms; uzak tankta enterpolasyon ≤ 100 ms; istemci başına bant genişliği ölçülür ve düşürülür | Rust (WASM çekirdeği); Gambetta yöntemleri | 150 ms RTT ve %2 paket kaybı simülasyonunda uzak tank ışınlanması 0 | P0 |
| A7 | Sunucu ve işletim | Tek süreç, `127.0.0.1`; metrik ve yapılandırılmış log yok | `/metrics` (Prometheus metin biçimi), yapılandırılmış log, düzgün kapanma, Docker | `tracing` (MIT), Docker | Metrik uç testi; kapanma testi | P1 |
| A8 | Güvenlik | Origin ve CSRF çalışması yerel commit'te; `cargo-deny`, `cargo-audit` yok | Yüksek riskli bağımlılık bulgusu 0; her uç için güvenlik testi; fuzz 1 milyon iterasyon | cargo-deny, cargo-audit, cargo-fuzz | CI kapıları yeşil | P0 |
| A9 | Grafik ve sanat | Depoda ikili varlık yok; görünüm prosedürel | Araç başına LOD0 ≤ 12.000 üçgen ve ≤ 2 çizim çağrısı (Anayasa §6.1); PBR dokular; kamuflaj | Blender, Krita, GIMP; Poly Haven veya ambientCG (CC0, doğrulanmalı) | Bütçe testi: üçgen ve çizim çağrısı sayımı | P1 |
| A10 | Ses | Tek `AudioContext`; olay sesi yok | Delme, sekme, modül, şarapnel ve HE için ayrı sesler; loudness normalizasyonu; lisans kaydı | Audacity, jsfxr; Kenney Digital Audio (CC0); Freesound (CC0 filtre) | Ses olay tablosu; her olay türünün ayrı varlığı | P1 |
| A11 | Arayüz | Temel HUD; modül şeması, isabet işaretleyici, mod ayarları yok | Modül şeması, isabet işaretleyici, menzil ve öncü gösterge, kill feed, ayar menüsü | HTML/CSS/JS (mevcut), Kenney ikonları (CC0), Playwright | Uçtan uca akış testleri | P1 |
| A12 | Erişilebilirlik ve yerelleştirme | Renk körü geçişi var; `aria` yok; çeviri altyapısı yok | Web arayüzü WCAG 2.2 AA; Türkçe ve İngilizce anahtar kapsamı %100 | axe-core (MPL-2.0, doğrulanmalı), yerel JSON dosyaları | axe kritik bulgu 0; anahtar kapsam kontrolü | P1 |
| A13 | Performans | Ölçüm yok | İstemci: referans cihazda 16v16 haritada 60 kare/sn; sunucu tick ≤ 3 ms (Anayasa §8.2); WASM ≤ 2 MB | Chrome DevTools, cargo flamegraph, wasm-opt | `xtask bench` JSON taban çizgisi her sürümde | P1 |
| A14 | Test ve kalite | Birim, entegrasyon ve E2E var; kapsam ve mutasyon ölçümü yok | `sim` ve `ballistics` satır kapsamı ≥ %80; mutasyon sağkalım raporu | cargo-llvm-cov, cargo-mutants | Kapsam raporu CI'da | P1 |
| A15 | Dağıtım ve sürüm | Tek CI işi var; paket yok | Linux ve Windows paketleri, SHA256 özetleri, SemVer, sürüm notu | GitHub Actions, GitHub Releases | Etiket oluşunca artefakt ve checksum üretimi | P1 |
| A16 | Topluluk ve içerik | Veriler JSON; mod yolu tanımlı değil | Veri paketi yükleme ve şema doğrulama; harita editörü prototipi; davranış kuralları | Contributor Covenant (CC BY 4.0) | Örnek mod paketi yüklenir ve doğrulanır | P2 |
| A17 | Hukuk ve gizlilik | MIT lisans var; varlık defteri yok | Her varlık için kaynak, lisans ve atıf; bağımlılık lisans kapısı; veri toplama varsayılan olarak kapalı | cargo-deny, `ASSETS.md` | CI'da bilinmeyen lisans hata sayılır | P0 |

## Genel kalite ölçüleri (tüm alanlar)

- **Kanıt:** her "tamam" iddiası bir komut çıktısına bağlanır.
- **Gerileme yok:** test sayısı azalmaz; ölçüm değerleri kötüleşirse commit kapıda durur.
- **Ücretsizlik:** yeni araç, varlık veya servis ücretsiz ve açık lisanslı olmalıdır.
- **Geri alınabilirlik:** her karar bir bayrağın arkasındadır; tek değişiklikle geri alınır.
