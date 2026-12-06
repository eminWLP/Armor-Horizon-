# BACKLOG V2 — Kabul kriterli iş listesi (B-101 ve sonrası)

Mevcut `docs/BACKLOG.md` (B-001..B-017) korunur; bu liste onun devamıdır.

Karar türleri:
- **YOK:** karar gerektirmez, doğrudan uygulanır.
- **VARSAYILAN+BAYRAK:** makul bir varsayılan bir yapılandırma bayrağının arkasında uygulanır. `docs/ONAY_KAYITLARI.md` içine "VARSAYILAN UYGULANDI — İNCELEME BEKLİYOR" yazılır. İnsan sonradan değiştirir; iş beklemez.
- **BRANCH+PR:** geri alınamaz karar. Ajan bir dal ve PR taslağı açar, ana akışa birleştirmez, diğer işlere devam eder.

| ID | Öncelik | Alan | İş | Kabul kriteri | Karar türü |
|---|---|---|---|---|---|
| B-101 | P0 | A8 | Yerel commit'ler (`06d0799`, `b1fe2a1`) uzak depoya gönderilir; `xtask verify`, canlı kapı ve Godot kapısı uzak HEAD'de yeniden çalıştırılır | Kanıt çıktıları HANDOFF'a yazılır; push başarısızsa neden kaydedilir | YOK |
| B-102 | P0 | A17 | `ASSETS.md` varlık defteri (kaynak URL, lisans, atıf) ve CI kapısı | Lisansı boş varlık CI'da hata verir | YOK |
| B-103 | P0 | A8 | `deny.toml`, `cargo-deny` ve `cargo-audit` CI'da; `dependabot.yml` eklenir | Yüksek riskli bulgu 0; izinsiz lisans 0 | YOK |
| B-104 | P0 | A6 | Delta snapshot (v2), eski tam snapshot (v1) geri dönüş olarak kalır | Bant genişliği ölçümü raporlanır; v1 istemcisiyle uyum testi | VARSAYILAN+BAYRAK |
| B-105 | P0 | A6 | İstemci enterpolasyonu (100 ms tampon) Rust/WASM çekirdeğinde; JS yalnızca çizer | Gecikme simülasyonunda sıçrama testi | YOK |
| B-106 | P0 | A6 | Yerel tank için girdi sıra numarası, tahmin ve uzlaştırma (WASM çekirdeği) | 150 ms RTT simülasyonunda görsel gecikme ≤ 16 ms | YOK |
| B-107 | P0 | A6 | Gecikme telafisi: isabet kontrolünde en fazla 200 ms geri sarma | Hareketli hedefte isabet tutarlılığı testi | VARSAYILAN+BAYRAK |
| B-108 | P0 | A3 | Mürettebat otomatik iyileşmesi: 45 sn hasarsızlıktan sonra minimum işlevsel seviye | Deterministik test | VARSAYILAN+BAYRAK |
| B-109 | P0 | A11 | İsabet işaretleyici: takım için 8 sn görünür, vuruş noktasında sabit | Olay sözleşmesi testi; takım dışına sızıntı yok | VARSAYILAN+BAYRAK |
| B-110 | P0 | A1 | Arkade, Gerçekçi, Simülatör ön ayarları (fizik ve HUD parametreleri); varsayılan Gerçekçi | Üç ön ayar testi | VARSAYILAN+BAYRAK |
| B-111 | P1 | A4 | Takım başına en fazla 2 SPG | Eşleştirme testi | VARSAYILAN+BAYRAK |
| B-112 | P1 | A2 | Şarapnel konisi ve fuze mesafesi (mühimmat türüne göre) | Sim testleri; değerler belgelenir | VARSAYILAN+BAYRAK |
| B-113 | P1 | A10 | Ses olay sistemi: delme, sekme, modül, şarapnel, HE, arazi için ayrı varlıklar (CC0) | Olay tablosu; her olay ayrı varlık; `ASSETS.md` güncel | YOK |
| B-114 | P1 | A12 | i18n altyapısı; Türkçe ve İngilizce | Anahtar kapsamı %100 | YOK |
| B-115 | P1 | A12 | Erişilebilirlik temeli: `aria` etiketleri, odak sırası, azaltılmış hareket, yazı boyutu; axe-core kapısı | axe kritik bulgu 0 | YOK |
| B-116 | P1 | A1 | Replay format sürümü; eski sürümü okuyan geriye uyum; yeniden simülasyonla `state_digest` karşılaştırması | Kaydedilen maç yeniden oynatıldığında özet eşleşir | YOK |
| B-117 | P1 | A16 | Moderasyon temeli: sessize alma, rapor ucu (hız sınırlı), denetim kaydı | Testler yeşil | YOK |
| B-118 | P1 | A7 | `/metrics` uç noktası, `tracing` ile yapılandırılmış log, düzgün kapanma | Metrik ve kapanma testleri | YOK |
| B-119 | P1 | A7 | Liderlik ve istatistik için SQLite (kamu malı), yedekleme betiği | Yeniden başlatmada veri kalır; yedek geri yüklenir | VARSAYILAN+BAYRAK |
| B-120 | P1 | A15 | `Dockerfile`; sürüm iş akışı (GitHub Actions); SHA256 özetleri; kod imzalama yok | Etiket → artefakt ve özet | YOK |
| B-121 | P1 | A5 | Izgara A* yol bulma; roller (keşif, flanklama, destek) | Engelli haritada yol testi | YOK |
| B-122 | P1 | A5 | Boş slotları bot ile doldurma: yalnızca antrenman modunda açık | Mod testi; halka açık modda kapalı | VARSAYILAN+BAYRAK |
| B-123 | P1 | A14 | `cargo-llvm-cov` kapsam raporu; `sim` ve `ballistics` ≥ %80 | CI raporu; eşik altı kapı kırmızı | YOK |
| B-124 | P1 | A14 | `cargo-mutants` haftalık çalışma ve sağkalım raporu | Rapor üretilir; hedef sapması kayda geçer | YOK |
| B-125 | P1 | A8 | `cargo-fuzz` gece çalışması; HTTP ve WebSocket ayrıştırıcıları | 1 milyon iterasyon panik üretmez | YOK |
| B-126 | P1 | A13 | `xtask bench`: tick süresi, snapshot boyutu, WASM boyutu | JSON taban çizgisi | YOK |
| B-127 | P1 | A13 | İstemci kare süresi profili ve düzeltmeleri | Referans cihazda hedef FPS ölçümü | YOK |
| B-128 | P1 | A8 | Origin doğrulaması ve CSRF başlığı (yerel commit'ten uzak depoya taşınır) | Yabancı Origin 403; başlıksız POST reddi | BRANCH+PR |
| B-129 | P2 | A16 | Harita editörü prototipi (JSON, tarayıcı tabanlı) | Editörle oluşturulan harita doğrulayıcıdan geçer | VARSAYILAN+BAYRAK |
| B-130 | P2 | A16 | Veri paketi (mod) yükleme ve şema doğrulama | Örnek paket yüklenir | VARSAYILAN+BAYRAK |
| B-131 | P2 | A3 | Kazanımla ilerleme: kredi ve XP; araştırma ağacı; ücretli öğe yok | Kazanım testleri; ücretli öğe 0 | VARSAYILAN+BAYRAK |
| B-132 | P2 | A3 | Mürettebat becerileri ve perk'ler | Deterministik etki testleri | VARSAYILAN+BAYRAK |
| B-133 | P2 | A2 | Ventilasyon paneli: mühimmat yangını dışarı yönlenir | Yangın testleri | VARSAYILAN+BAYRAK |
| B-134 | P2 | A1 | Kamuflaj tespit çarpanı | Görünürlük testleri | VARSAYILAN+BAYRAK |
| B-135 | P2 | A2 | Menzil bulucu modülü (belirli araçlar) | Menzil testleri | VARSAYILAN+BAYRAK |
| B-136 | P2 | A3 | Mürettebat değişimi: yedek mürettebat belirli süre sonra | Deterministik test | VARSAYILAN+BAYRAK |
| B-137 | P2 | A11 | HUD modül şeması (renk körü güvenli) | Kare görüntü testi; axe uyumu | YOK |
| B-138 | P2 | A1 | Eğitim: poligon ve kısa öğretici (5 dakika) | Akış testi | YOK |
| B-139 | P2 | A16 | Oyuncu kılavuzu (TR ve EN); geliştirici kılavuzu; `CONTRIBUTING.md` güncel | Belge kapısı | YOK |
| B-140 | P2 | A17 | Davranış kuralları (Contributor Covenant, CC BY 4.0) | Dosya var; belge kapısı | YOK |
| B-141 | P3 | A1 | Bölge yakalama yeniden yükleme kuralı (oyuncu hareket etmeyince başlar) | Yakalama testleri | VARSAYILAN+BAYRAK |
| B-142 | P1 | A1 | Rakip ve akran taraması (her 5 döngüde bir); `ARASTIRMA_TUR.md` güncellenir | Belge güncel; yeni bulgular backlog'a girer | YOK |
