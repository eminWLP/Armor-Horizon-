Varsayımın yanlış: Anayasa'yı tek doğruluk kaynağı sayıp kodun ona uyduğunu düşünüyorsun. [Kesin] Anayasanın giriş paragrafı depoyu okunamadan yazıldığını söylüyor. [Kesin] Git geçmişi bunu doğruluyor: kod 4 Aralık'ta yazılmış, Anayasa 5 Aralık'ta eklenmiş. [Kesin] Depoda Anayasa'nın tarif ettiği oyun yok; birbirinden habersiz iki sunucu ve bir MVP iskeleti var.

[Kesin] Bulguların büyük çoğunluğu kod okunarak ve çalıştırılarak doğrulandı (Node 22 ile PoC betikleri, Godot 4.7.2 headless). [Tahmin] yalnızca ölçülmemiş FPS değerlerinde ve kaynaksız topluluk iddialarında var. Denetlenen commit: `6d07434`.

## 1. Anayasa ve PE ile kodun karşılaştırması

Yok: kodda hiç yok. Yarım: kısmen var. Aykırı: belgeyle çelişiyor.

| Kural (kaynak) | Durum | Kanıt |
|---|---|---|
| İstemci isabet, plaka veya konum iddiası göndermez; yalnızca zaman damgalı girdi (A §5.2; CONTRIBUTING.md:17) | [Kesin] Aykırı | `validateInput` `hitLocation`'ı zorunlu kılıyor (simulation.js:96). `resolveShot` `hitLocation`, `impactAngle`, `windSpeed` değerlerini istemciden alıyor (simulation.js:54–57). Godot konum ve yönü istemciden kabul ediyor (main.gd:124–130). Zaman damgası yok. |
| Sabit tick: 30 Hz (A §8.2) veya ≥64 Hz (PE §2, §6) | [Kesin] Aykırı, iki belge birbirini tutmuyor | Node'da `tickRate` yalnızca saklanıyor ve raporlanıyor, hiçbir hesapta kullanılmıyor (simulation.js:9, 85). Godot sunucusu `_process` ile çalışıyor; headless'ta log'daki "tick" hep 0 çıktı (main.gd:138, gözlendi). |
| Kritik Kurtarma FSM (A §2.1) | [Kesin] Yok | `DAMAGE_STATES` yalnızca ok/damaged/destroyed (damage.js:1–5). Hull-front'u 0 HP'ye düşen M4, sonraki atışlarda hâlâ atıcı ve hedef olarak işlendi (gözlendi). |
| Mühimmat infilakı, yakıt yangını, mürettebat ölümü; AMMO_RACK, BREECH, OPTICS modülleri (A §6.1; PE §1) | [Kesin] Yok | M4 modülleri: hull-front, hull-side, turret-front, turret-side, engine, transmission, fuel, crew (tank-wwii.json:14–21). Mühimmat rafı, optik, namlu yok; mürettebat tek modül. SPAAG'da fuel ve transmission yok. |
| De Marre / Lanz-Odermatt penetrasyonu (A §3.1) | [Kesin] Yok | Penetrasyon lineer: `normalizedPenetration·(v/700)/(d/75)` (ballistics.js:16–19). Mermi kütlesi şemada yok; De Marre kütle ister. |
| Eğim: sec(α)^n, T/D; armorBreachK=7 ve maxArmorEffectiveScale=20 (A §3.1) | [Kesin] Yok | Sabitler kodda yok. Eğim yalnızca cos(θ) ile hız düşürme olarak uygulanıyor (ballistics.js:18). |
| Uçuş süresi ve düşüş (A §4.3) | [Kesin] Yarım, bir kısmı yanlış | Düşüş `½g(r/v0)²` ile hesaplanıyor: sürüklenme yok, muzzle hızı kullanılıyor (ballistics.js:7). |
| Rüzgâr | [Kesin] Yanlış model | `v − 0.5·w` (ballistics.js:6). Yön ve bağıl hava hızı yok. Anayasa'da rüzgâr modeli de yok. |
| LoS ve arazi gizlemesi (README MVP, A §5.2) | [Kesin] Yarım | `los.js` mesafe (2500 m) ve ±69.5° konik kontrol yapıyor (los.js:1–12). Duvar, arazi, ışın sorgusu yok. |
| PVS / Fog-of-War: gizli veri istemciye gitmez (A §5.2) | [Kesin] Yok | `snapshot()` tüm araçların zırh ve modül verisini döndürüyor (simulation.js:82–88). `/snapshot` bunu aynen yayınlıyor (gözlendi). |
| Replay hash zinciri SHA-256 (A §5.3) | [Kesin] Yok | Kodda SHA-256 zinciri yok. `replay` yalnızca girdi günlüğü ve sınırsız büyüyor (simulation.js:28–32). |
| Ağ: STUN, NAT delme, TURN-lite, host migration (A §5.1) | [Kesin] Yok | Node'da ağ katmanı yok (server.js yalnızca HTTP). Godot'ta düz ENet sunucusu (main.gd:90, server.gd:24). |
| Kimlik doğrulama ve oturum (CONTRIBUTING, PE) | [Kesin] Yok | `_peer_connected` kimlik kontrolü yapmadan "Authorized peer connected" yazıyor (main.gd:106). |
| Godot istemcisi sunucuya bağlanır | [Kesin] Yok | `create_client` yok. İstemci yalnızca statik bir sahne (main.gd:18–60). |
| Prosedürel geometri, ≤2 çizim çağrısı/araç, LOD (A §6.1; README "procedural terrain") | [Kesin] Yok, etiket yanlış | Zemin tek CSGBox3D (main.gd:19–24). Araç 3 ilkel CSG düğümü (main.gd:62–86). |
| 12 eylem yuvası ve kontroller (A §3.3) | [Kesin] Yok | `project.godot`'ta `[input]` yok, main.gd'de Input işlemi yok. Ekranda "WASD" yazıyor (main.gd:58). |
| Harita: doğma şeridi, 3+ çıkış, cephe hattı (PE §3–4) | [Kesin] Aykırı | Takım başına tek spawn. Ele geçirme noktası ittifak spawn'ıyla aynı yerde, (0,0,0), yarıçap 25 m (wwii-test-range.json:6–12). |
| Ses (gecikme, Doppler, Mach), HUD/AAA ayarları, VRAM sayacı, Okabe-Ito, Hangar, Zırh Analizörü, BR eşleştirme, puan, AFK (A §2, §6.3, §7; PE §1, §4) | [Kesin] Yok | Grep ve kod okuma: hiçbiri yok. |
| Başsız QA botları, 200 ve 1000 maçlık kapılar (A §8.2–8.3) | [Kesin] Yok | `server.js`'teki `botInputs` 300 sabit girdi; QA botu değil. |
| Faz 1 kapısı: DM53 652.78 mm, KwK43 223.8 mm, ±%0.1; 10.000 atışta NaN yok (A §8.2) | [Kesin] Test yok | `ballistics.test.js` yalnızca monotonluk ve bariz vakaları kontrol ediyor. |

[Kesin] Eksik olan formül değil, uygulama. Anayasanın kendi değerlerini yeniden ürettim: De Marre 223.8 / 154.9 / 100.1 mm, Lanz-Odermatt DM53 652.78 mm. Faz 1 kapısı hesaplanabilir, sadece yazılmamış. Formüllerin fiziksel doğruluğunu ayrıca doğrulamadım.

## 2. Node çekirdeği ile Godot arasındaki sözleşme ve senkron

Önce bir karar gerekiyor: otorite hangi çalışma zamanında olacak? Bu cevap gelmeden ağ katmanı yazılırsa iki kez yazılır.

- [Kesin] İki otorite, sıfır ortak protokol. Node sunucusu ağ açmıyor; boot'ta 300 sabit girdi işleyip HTTP'ye geçiyor (server.js:28–53). Godot sunucusu ağ açıyor ama yalnızca hareketi kabul ediyor, isabet yok. İkisi birbirini çağırmıyor.
- [Kesin] Godot'ta sunucu kodu iki yerde. main.gd headless modda kendi sunucusunu başlatıyor (main.gd:12–14, 88–98), server.gd aynı portu (27015) ayrıca açıyor (server.gd:24). Port ve maksimum oyuncu sabitleri iki dosyada da tanımlı.
- [Muhtemel] README'deki "dedicated server" komutu (`--scene res://server.tscn`) `submit_input` RPC'sini içermeyen düğümü çalıştırıyor. Godot RPC'leri düğüm yoluna göre eşleştirir; istemci `/root/Main` yolunu çağırırsa server.tscn'de karşılık olmaz. Test edilmedi.
- [Kesin] Doğrulama farkı: Node `load.js` modül ve pozitiflik kontrolü yapıyor (load.js:8–20). Godot yalnızca `id` varlığına bakıyor (server.gd:34–45). Aynı JSON iki farklı kabul kriterinden geçiyor.
- [Kesin] Harita iki kaynakta: `data/maps/wwii-test-range.json` ve elle yazılmış `.tres` (yalnızca id ve ad). İkinci bir doğruluk kaynağı.
- [Kesin] "Sürümlü şema" iddiası yanlış. Şemalarda ve veri dosyalarında sürüm alanı yok, şema doğrulayıcı yok, `npm run check` yalnızca sözdizimine bakıyor (package.json:10). Harita için şema yok.
- [Kesin] Adlandırma tutarsız. LICENSE "Project Iron Horizon contributors" diyor, şema `$id` değerleri "project-iron-horizon.local", ilk üç commit "Iron Horizon". Proje adı "Armor Horizon".
- [Kesin] `project.godot` "4.4" özellik etiketi taşıyor; README 4.7.2 kullanılmasını istiyor.
- [Muhtemel] Asıl sorun hassasiyet. Node sayıları IEEE 754 çift hassasiyetle hesaplar. Godot'un varsayılan derlemesi Vector3 için float32 kullanır; çift hassasiyet ayrı bir derleme gerektirir ve repoda böyle bir tanım yok. sin, cos, exp, tanh sonuçları da ortamlar arasında farklılaşabilir. Anayasa §5.3'ün istediği "bit-birebir" doğrulama iki çalışma zamanı arasında mümkün değil.

Katılmıyorum, çünkü bugün Node çekirdeği ile Godot sunucusu paylaşılan bir sözleşmeyle konuşan iki uygulama değil, birbirine hiç bağlanmamış iki uygulama. Ayrıca iki runtime bit düzeyinde aynı sonucu üretemez. Onun yerine şunu yapardım: tek bir otoriter runtime seçilir (önerim Godot, çünkü ağ ve istemci orada), Node çekirdeği ya Godot'a taşınır ya da yalnızca tolerans tabanlı bir referans olarak kalır. Senin yaklaşımındaki risk: iki otorite ve iki hassasiyet birlikte yaşarsa her iki tarafta sessiz sapmalar birikir ve hangi sonucun doğru olduğunu hiçbir test söyleyemez.

## 3. Güvenlik ve anti-cheat

### Kritik (Blocker)

1. [Kesin] İstemci isabeti kendisi seçiyor. Aynı atış, plakayı istemcinin seçmesine göre sonuç değiştiriyor. Etkin penetrasyon 75.1 mm: turret-front (76) reddediliyor, turret-side (51) ve hull-front (63) penetre ediliyor (PoC A). windSpeed −200 verildiğinde turret-front penetre oluyor (PoC B).
2. [Kesin] Bilinmeyen plaka zırhı 0 sayıyor (simulation.js:57, `?? 0`). 200 tohumda tek atış 56 kez 8 modülün tamamını, 144 kez hiçbirini vurdu; kısmi hasar görülmedi (PoC C). Kök neden: tek RNG değeri tüm modülleri aynı anda belirliyor (damage.js:34) ve varsayılan değer 0 (damage.js:27).
3. [Kesin] Godot hareket kontrolü NaN ile atlatılıyor (main.gd:127). Godot 4.7.2'de aynı ifadeyle test ettim: NaN konumu kabul edildi, ardından 5000 m uzaktaki konum da kabul edildi. Sıfırdan 5000 m uzaktaki konum ise reddedildi. Sonuç: iki mesajla sınırsız ışınlanma. [Muhtemel] Uzaktan gönderimde aynı sonuç çıkar; repoda istemci yok ve RPC'nin NaN'ı taşıdığını uçtan uca test etmedim.
4. [Kesin] Hız kontrolü zamansız. Mesaj başına 8 m sınır var (main.gd:127), zaman damgası ve mesaj hızı sınırı yok. Mesaj hızı çarpı 8 m, hız demek: saniyede 60 mesaj yaklaşık 480 m/s eder.
5. [Kesin] Ölü ya da mühimmatsız atıcı sınırsız ateş ediyor. Motoru ve mürettebatı destroyed olan atıcıdan 1000 atışın 1000'i çözüldü (PoC D). Cooldown, mühimmat sayacı, canlılık kontrolü yok; `tick` bir çağrı sayacı.
6. [Kesin] Node'da tekrar koruması yok. Aynı fire girdisi tekrar gönderilirse her seferinde çözülür.

### Yüksek

7. [Kesin] Bağlantıda kimlik ve bağlantı sınırı yok (MAX_PLAYERS=32, main.gd:4). [Muhtemel] Tek bir istemci 32 bağlantıyla sunucuyu doldurabilir.
8. [Muhtemel] `blocked` olayı LoS hakkında bilgi veriyor (simulation.js:43). Mühimmat sınırsız olduğu için (madde 5) bir saldırgan her hedefin görünürlüğünü sorgulayabilir. Duvar eklendiğinde bu, Fog-of-War'u delen bir kehanet kanalına dönüşür.
9. [Kesin] Etki olayı zırh kalınlığını sızdırıyor. `effectivePenetration` ve `spallFraction` birlikte, spall 0.08–0.9 aralığındayken, `zırh = pen / (1 + spall/0.45)` formülünü cebirsel olarak veriyor. Anayasa §5.2 "ekipman verisi" istemciye gitmez diyor. [Muhtemel] Olayın istemciye gidip gitmediği ağ katmanında belirlenecek, ama gönderilirse sızıntı oluşur.
10. [Kesin] Godot istemcinin forward vektörünü kabul edip saklıyor (main.gd:130). Sıfır vektör, Node'daki LoS'ta 360° görüş anlamına geliyor (los.js:9, PoC E). Godot'ta şu an LoS yok; bu alan LoS'a bağlanınca açık olur.
11. [Kesin] `/snapshot` Host başlığını kontrol etmiyor. Sunucu 127.0.0.1'de dinliyor, ama DNS yeniden bağlama ile tarayıcıdan okunabilir. [Muhtemel] Risk düşük, ama dev dashboard için bile kapalı varsayılmalı.

### Orta

12. [Kesin] Plugin manifesti "ui" girişine izin veriyor (plugin.schema.json:13). Yükleyici yok. "ui" kod yükleme anlamına gelirse sandbox olmadan uzaktan kod çalıştırma riski doğar; yükleyici yazılmadan karar verilmeli.

## 4. Performans ve ölçeklenebilirlik

- [Kesin] Hiçbir ölçüm yok: ne ≥60 FPS, ne sunucu CPU bütçesi (≤3.0 ms), ne çizim çağrısı sayacı. Profil ve benchmark altyapısı yok.
- [Muhtemel] Her M4 üç CSG düğümü ve parça başına ayrı StandardMaterial3D taşıyor (main.gd:64–85). CSG düğümleri ayrı mesh üretir; araç başına en az 3 çizim çağrısı, Anayasa'nın ≤2 sınırını aşıyor. 32 araçlı bir maçta bu en az 96 çizim çağrısı demek. CSG çalışma zamanında maliyetli.
- [Tahmin] Yönlü gölge (main.gd:29) ve filmic tonemap, Intel HD sınıfı GPU'da 60 FPS hedefini zorlayabilir. Ölçülmedi.
- [Kesin] Sunucu döngüsü sabit adımlı değil: `_process` ve frame sayacı (main.gd:133–138). Headless'ta sayaç 0'da kalıyor. `_physics_process` ve `Engine.physics_ticks_per_second` gerekli.
- [Muhtemel] Hareket girdisi `reliable` kanalda (main.gd:112). Gerçek zamanlı akışta `unreliable_ordered` doğru seçim; reliable kanal gecikme birikimi ve sıçrama üretir.
- [Kesin] `replay` her tikte büyüyor ve sınırlanmıyor (simulation.js:28–32). Uzun maçta bellek sınırsız büyür.
- [Kesin] Harita 3000×3000 tek kutu. LOD, chunk, yükseklik haritası ve krater bütçesi yok; Anayasa §6.2 hiçbir yerde uygulanmamış.
- [Muhtemel] Node'da tick döngüsü yok. "≤3.0 ms CPU" bütçesi, ölçülecek bir iş olarak henüz tanımlı değil.

## 5. Otonom ajan altyapısı

- [Kesin] AGENTS.md ve HANDOFF.md yok; git geçmişinde de hiç olmamış. Senin varsayılan standardın (AGENTS.md + HANDOFF.md) bu repoda uygulanmamış. Codex ve Antigravity için süreklilik kaynağı yok.
- [Kesin] CI yalnızca `npm run check` (sözdizimi) ve `npm test` çalıştırıyor (ci.yml:14–18). Godot parse/smoke, şema doğrulama, replay determinizmi, sahte kod taraması, QA botu yok. PR şablonundaki Godot ve replay kutuları elle işaretleniyor (PR şablonu:17–22).
- [Kesin] Testler zayıf: 10 test var (ballistics 4, simulation 3, anticheat 1, plugins 2). Hiçbiri Anayasa formüllerini veya Faz 1 kapılarını kontrol etmiyor.
- [Kesin] `anticheat.test.js` sahte bir güvence veriyor. Testin adı "client damage fields are never accepted", ama yalnızca `penetrated` alanının türünü kontrol ediyor. Kopya repoda istemcinin `penetrated: true` değerini kabul eden bir mutasyon uyguladım; test yine geçti (1/1). Aynı girdiyle sonuç: dürüst atış `false`, sahte alanlı atış `true` (PoC F). Bu test bir regresyonu yakalamaz.
- [Kesin] README'nin MVP listesinde söylenen dört şey (tick döngüsü, LoS culling, replay snapshot, headless fake-client) ya yok ya yarım. "Headless fake-client load simulation" koddaki hiçbir yerde yok; README dışında geçtiği tek yer README:51.
- [Kesin] Anayasa §8.3, otonom ajanlara dört adımlı kendini değiştirme yetkisi veriyor ve insan kapısı yok. Kapı olarak gösterilen "200 QA botu senaryosu" yok. Giriş paragrafı "hiçbir otonom ajan istisna tanımlayamaz" diyor, ama §8.3 değişikliğe izin veriyor. Pratikte şu an çalışan bir kapı yok.
- [Kesin] RFC alanları (rfc_id, reviewing_agent vb.) yalnızca Anayasa metninde. RFC şablonu ya da şema dosyası yok; PR şablonunda denetçi ajan alanı yok.
- [Tahmin] `ci.yml`'de `permissions` tanımlı değil ve action'lar etiketle (`@v4`) sabitlenmiş. Risk düşük.

Katılmıyorum, çünkü iki ajan aynı eksik bağlamla çalışıyor. Anayasa bunun kanıtı: depoyu okumadan yazılmış ve kendi kendini değiştirme yetkisi veriyor. Onun yerine şunu yapardım: çapraz denetimin hakemi model olmasın; kapılar deterministik olsun (testler, şema doğrulama, Godot headless smoke, sahte kod taraması), ajan incelemesi yalnızca insan onayına giden bir öneri üretsin. Senin yaklaşımındaki risk: iki ajan birbirini onaylayıp yanlış bir değeri Anayasa'ya işler (örneğin 30 Hz ile 64 Hz çelişkisi). Kapı yoksa hata sessizce birikir ve sonradan hiçbir test onu yakalamaz.

## 6. Öncelikli yol haritası ve ajan komutu

**Kritik (Blocker)**
- İstemci isabet verisini (hitLocation, impactAngle, windSpeed) kaldır; bilinmeyen plakayı reddet.
- Spall RNG'sini modül başına bağımsız yap; varsayılanı kaldır.
- Godot hareket kontrolünde is_finite, zaman bazlı hız sınırı ve harita sınırı ekle.
- Sunucu kodunu tek script'te topla; server.tscn üzerinde RPC'yi headless testle kanıtla.
- Bağlantı sınırı ve oturum belirteci (RFC-002).
- anticheat testini değer kontrolüyle yeniden yaz; Godot NaN testi ekle.
- Otorite ve float kararı (ADR-001, insan kararı). Anayasa çelişkileri (RFC-001, insan onayı).

**Yüksek**
- De Marre ve Lanz-Odermatt; şemalara kütle, uzunluk, malzeme ve eğim alanları.
- Rüzgâr ve uçuş süresi fiziği.
- Ateş kontrolü: mühimmat, cooldown, canlılık, modül yetenekleri.
- LoS occlusion; "blocked" yanıtını jenerikleştir; zero-forward'ı fail-closed yap.
- Recovery FSM; modül sonuçları ve eksik modüller.
- Godot fizik tick'i.
- Şema doğrulama, sürüm alanları, harita şeması.
- Agent altyapısı: AGENTS.md, HANDOFF.md, RFC şablonu, CI kapıları.

**Orta**
- Sabit değerleri veriye taşı.
- `/snapshot` varsayılan kapalı; açılırsa Host kontrolü.
- Replay sınırlama ve durum hash'i.
- `unreliable_ordered`; headless döngü hızı sınırı.
- CSG'den mesh'e geçiş; materyal paylaşımı.
- Plugin "ui" girişini kapat; sürüm uyumluluk kontrolü.
- Adlandırma (Iron/Armor), feature 4.7, README dil kararı.
- CI izinleri ve SHA sabitleme.
- main.gd'yi istemci, sunucu ve dünya olarak böl.

**Ajan komutu** (bu görev boyunca Anayasa §8.3 askıya alınır):

```text
GÖREV: Armor Horizon denetim bulgularını sırayla düzelt. Her düzeltme önce başarısız bir testle başlar.
Depo: https://github.com/eminWLP/Armor-Horizon- (denetlenen commit 6d07434)

KURALLAR (ihlal = dur):
1. Üretim kodunda TODO, FIXME, stub, mock, pass, sahte dönüş değeri ve catch {} yazılmaz.
2. Test silinmez, skip edilmez, eşik gevşetilmez. Başarısız testte kök neden düzeltilir.
3. Anayasa ve PLAYER_EXPECTATIONS.md doğrudan düzenlenmez. Bu görev boyunca §8.3 askıya alınır. Çelişki bulunursa RFC açılır ve durulur.
4. Yeni bağımlılık, ücretli varlık, kapalı kaynak araç eklenmez. Gerekirse dur ve sor.
5. Otorite kararı (Node mu Godot mu), float politikası ve Anayasa değişikliği insan onayı gerektirir. Onay gelmeden ağ köprüsü veya Node-Godot protokolü yazılmaz.
6. Her adımın sonunda HANDOFF.md güncellenir: ne değişti, hangi test kanıtladı, hangi kural kapsamında.
7. Yeni dokümantasyon ve kod yorumları Türkçe yazılır.

AŞAMA 0: İSKELE
- AGENTS.md: Codex = sunucu çekirdeği ve ağ; Antigravity = Godot istemci, UI, harita. Çapraz denetim kuralı ve yukarıdaki yasaklar.
- HANDOFF.md: mevcut durum ve açık kararlar.
- rfc/RFC-TEMPLATE.md: Anayasa §8.3 alanlarıyla birebir.
- PR şablonuna reviewing_agent alanı ekle.
- CI kapıları: (a) sahte kod taraması (src/ ve *.gd); (b) JSON şema doğrulama (additionalProperties: false, schemaVersion); (c) godot --headless --path . --check-only --script res://main.gd ve server.gd.
- RFC-001 (taslak): 30 Hz / 64 Hz, BR 4.3 / 4.7, Iron / Armor adı. Uygulama yok.

AŞAMA 1: KRİTİK
K1. fire girdisinden hitLocation, impactAngle, windSpeed kaldırılır. İstemci yalnızca nişan yönünü gönderir. Plaka ve açı sunucuda hesaplanır; geçici olarak yön-plaka eşlemesi sunucu tanımında tutulur. Rüzgâr sunucu yapılandırmasındadır.
K2. Plaka adı araç zırh ve modül anahtarlarına karşı hasOwnProperty ile doğrulanır. Bilinmeyen plaka reddedilir; armor ?? 0 kaldırılır.
K3. Spall için modül başına bağımsız RNG çağrısı. applyPenetration içindeki randomValue varsayılanı kaldırılır.
K4. Godot submit_input: position ve forward için is_finite kontrolü; sunucu zamanına dayalı hız sınırı (max_speed × geçen süre); harita sınırları; sequence reddi korunur.
K5. submit_input, peer yönetimi ve port sabitleri server.gd'de toplanır; main.gd yalnızca istemci ve dünya olur. Headless testle server.tscn üzerinde submit_input'un çalıştığı kanıtlanır.
K6. IP başına ve toplam bağlantı sınırı, oturum belirteci için RFC-002.
K7. anticheat.test.js yeniden yazılır: penetrated, damage, clientDamage ve geçersiz hitLocation gönderildiğinde sonucun değişmediği, değer üzerinden doğrulanır.
K8. tests/godot/ altında headless test: NaN konumu ve 5000 m sıçrama reddedilmeli.

AŞAMA 2: KARAR KAPISI (kod yazmadan dur)
D1. ADR-001: tek otoriter runtime, float politikası, test vektörleri için tolerans. Öneri Godot; gerekçe ADR'de.
D2. RFC-003: Anayasa §5.3 bit-birebir gereksiniminin yeniden yazımı.
Bu kararlar onaylanmadan AŞAMA 3'ün ağ/protokol kısmı yazılmaz.

AŞAMA 3: YÜKSEK (balistik iç mantık D1'den bağımsız ilerler)
Y1. De Marre ve Lanz-Odermatt, Anayasa §3.1 sabitleriyle. Kabul: KwK43 223.8, KwK36 154.9, M61 100.1 mm (±0.1); DM53 652.78 mm (±%0.1). Ammo şemasına mass_kg, length_mm, density_kgm3, penetrator_type; armor için thickness_mm, material_id, slope_deg.
Y2. Rüzgâr: windSpeed·0.5 çıkarması kalkar; yönlü bağıl hava hızı tanımlanır.
Y3. Uçuş süresi sürüklenmeyle integre edilir; düşüş muzzle hızıyla hesaplanmaz.
Y4. Ateş kontrolü: mühimmat sayacı, yeniden yükleme, sunucu tikine dayalı soğuma, canlılık ve modül yetenek kontrolü.
Y5. LoS: map verisine obstacles eklenir; ışın sorgusu yazılır; zero-forward fail-closed olur; blocked ve no-view aynı jenerik yanıtı verir.
Y6. Recovery FSM, Anayasa §2.1 geçiş tablosuyla birim testleri.
Y7. Modül sonuçları: DESTROYED araç muharebe dışı; mühimmat ve yakıt infilakı; mürettebat ölümü. Eksik modüller (AMMO_RACK, OPTICS, BREECH, mürettebat rolleri) veriye eklenir.
Y8. Godot: _physics_process ve Engine.physics_ticks_per_second = 30; log gerçek tick sayısını basar.
Y9. Şema doğrulama CI'da çalışır; harita için şema eklenir; her veri dosyasında schemaVersion bulunur.
Y10. Plugin yükleyici yoksa "ui" girişi reddedilir.

AŞAMA 4: ORTA
O1. Sabitler veriye taşınır: dragCoefficient varsayılanı, 75 ve 700 referansları, 70°/19 ricochet, 0.45/0.08/0.9 spall, seed 2026, port 8080, botInputs.
O2. /snapshot varsayılan kapalı; açıldığında Host kontrolü.
O3. Replay sınırlı tampon; periyodik durum hash'i (Node crypto, ücretsiz).
O4. Hareket girdisi unreliable_ordered; headless döngü hızı sınırlı.
O5. CSG, ArrayMesh veya MultiMesh'e geçer; materyaller paylaşılır; çizim çağrısı sayacı testi yazılır.
O6. Plugin enum ve apiVersion uyumluluk kontrolü.
O7. LICENSE ve $id adları Armor olur; project.godot özellik etiketi 4.7; README dil kararı belgelenir.
O8. CI: permissions: contents: read; action'lar SHA ile sabitlenir.

TAMAMLANMA KOŞULLARI (her aşama sonunda):
- npm run check ve npm test yeşil.
- godot --headless --path . --check-only --script res://main.gd ve server.gd hatasız.
- tests/godot NaN testi geçer.
- Denetimdeki PoC senaryoları (plaka seçimi, windSpeed, bilinmeyen plaka, ölü atıcı, sahte penetrated) regresyon testine dönüşür: düzeltmeden önce başarısız, sonra geçer.
- HANDOFF.md güncel.

DUR VE RAPORLA: Anayasa çelişkisi, otorite sorusu, yeni bağımlılık, testi geçirmek için kuralı gevşetme ihtiyacı.
```

## Doğrulama sınırları

- Uçtan uca RPC testi yapılmadı: NaN'ın ağdan geçişi ve server.tscn RPC yolu test edilmedi.
- FPS, çizim çağrısı ve bellek ölçülmedi; grafik donanımı ve sürücü testi yok.
- Anayasa ve PE'deki literatür ve topluluk iddiaları kaynağına kadar kontrol edilmedi: YAACS %88.6, Valorant PVS, UDP delme oranı, FragField donanım profili, WT/WoT/GHPC tartışmaları. PE, iki tartışma başlığını okuyamadığını kendisi yazıyor. Bunlar [Tahmin] olarak kalır.
- Formüllerin yalnızca kendi değerlerini yeniden ürettiği doğrulandı, fiziksel doğruluğu doğrulanmadı.
- Denetlenen commit `6d07434`; uzak depo bundan sonra değişmiş olabilir.
