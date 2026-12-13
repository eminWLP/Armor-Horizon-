# ARAŞTIRMA — Kombine silah / tank oyunları: sistemler, akranlar, ücretsiz araçlar

Tarih: 2026-12-13 (Döngü 45 güncellemesi) · Baz: `main` (`75ee818`+)
Yöntem: genre araştırması (War Thunder, World of Tanks), netcode kaynakları (Gambetta serisi), açık kaynak akranlar, ücretsiz varlık kaynakları, `SEVIYE_HEDEFLERI.md` (`A1..A17`), `docs/ANAYASA_KAPSAM.md` ve depo taraması.

Kural: "Var / Kısmi / Yok" durumu yalnızca kanıtla yazılır (kod araması, dosya varlığı, commit mesajı). Kanıtlanmamış iddia yoktur.

## 1. Sistem kataloğu

| # | Sistem | Genre'de ne var | Armor Horizon durumu (kanıt) | Öncelik |
|---|---|---|---|---|
| 1 | Zırh–deliş–şarapnel zinciri | Zırh delinince içerideki modüller sırayla kontrol edilir; delme gücü tükenince durur (WT) | Var: De Marre, Lanz-Odermatt, sekme, şarapnel oranı (`crates/ballistics`) | Bakım |
| 2 | Şarapnel konisi | Kinetik mermiler koni içinde mürettebat ve modülü hasarlar (WT: 76 mm örneği) | Var: `B-112` (`SpallConeProfile`, `spall_cone_for_shell`, `spall_cone_module_weight`) | Bakım |
| 3 | Fuze mesafesi ve HE küre hasarı | Fuze 0,5–1,5 m; küre içindeki modül ve mürettebat hasar alır (WT) | Var: `B-112` (`fuse_delay_m`, `fuse_delay_m_override`) + HE sıçraması | Bakım |
| 4 | Modül hasarı | Motor, şanzıman, namlu, mühimmat rafı; mühimmat rafı imhası ciddi sonuç (WT) | Var: modül sistemi, cook-off (`d2cd6a5`) | Bakım |
| 5 | Bireysel mürettebat | Her mürettebat ayrı birim (WT) | Var: sürücü, nişancı, yükleyici, komutan | Bakım |
| 6 | Mürettebat otomatik iyileşmesi | Hasarsız süre sonunda minimum işlevsel seviyeye dönüş (WT yol haritası) | Var: `B-108` (`CREW_HEAL_DELAY_S = 45.0`, `crew_heal_enabled`) | Bakım |
| 7 | Mürettebat değişimi ve geçici cezalar | Sürücü ölümü aracı bir süre durdurabilir; mürettebat değişimi planı (WT) | Var: `B-136` (`CREW_REPLACEMENT_DELAY_S = 20.0`, `crew_replacement_enabled`) | Bakım |
| 8 | Yangın ve ventilasyon paneli | Ventilasyon panelleri mühimmat bölmesi yangınını dışarı yönlendirir (WT) | Var: `B-133` (`blowout_panels_enabled`) + yangın (`b764c70`) | Bakım |
| 9 | Sekme, aşırı kalibre, eğim | Eğim ve kalibre ile etkin zırh değişir (WT, WoT) | Var | Bakım |
| 10 | ERA, APS, ECM, duman, drone | Genre standardı | Var (`b05eab8`, `834ab79`, `b764c70`, `21f9f86`) | Bakım |
| 11 | Karşı-batarya ve ileri gözetleyici | Genre standardı | Var (`d2cd6a5`) | Bakım |
| 12 | Kurtarma (felç) durumu | Proje tasarımı (Anayasa §2.1) | Var: Recovery FSM | Bakım |
| 13 | Oyun modları (Arkade / Gerçekçi / Simülatör) | AB'de yardım ve basit fizik; SB'de HUD yardımı yok (WT) | Var: `B-110` (`GameModePreset::Arcade \| Realistic \| Simulator`) | Bakım |
| 14 | Eşleştirme | Skill tabanlı bileşen yok, tier ve sınıf dengesi (WoT); takım başına en fazla 2 SPG (WoT) | Var: `B-111` (`MAX_SPG_PER_TEAM = 2`, BR, bilet, squad parity) | Bakım |
| 15 | Kamuflaj | Kamuflaj tespiti etkiler (WoT) | Var: `B-134` (`camo_detection_enabled`, `camo_visibility_multiplier = 0.80`) | Bakım |
| 16 | Menzil bulucu modülü | Belirli araçlara menzil bulucu (WT) | Var: `B-135` (`measure_range_m`, LRF `3000 m` / optik `800 m`) | Bakım |
| 17 | İsabet işaretleyici (takım görünür) | Vurulan noktada, düşman hareket etse de duran işaret (WT) | Var: `B-109` (`HitMarkerView`, 8 sn, PVS korumalı) | Bakım |
| 18 | Bölge yakalama | Yeniden yükleme, oyuncu hareket etmeyince başlar (WT) | Var: `B-141` (`capture_resupply_enabled`, dost bölgede durgun 1.5x yükleme) | Bakım |
| 19 | Mürettebat becerileri ve eğitim | Beceri ve perk; mürettebat araçlar arası taşınabilir (WoT) | Var: `B-132` (`CrewSkills` 0..=5 seviyeleri ve çarpanlar) | Bakım |
| 20 | Yalnızca kazanımla ilerleme | Ücretli hızlandırma genre'de yaygın (WoT); biz ücretsiz kalacağız | Var: `B-131` (`PlayerProfile`, `TECH_TREE`, `paid_items_allowed = false`) | Bakım |
| 21 | Replay ve sürümleme | Format değişince eski replay'ler oynatılamaz (WoT 7.2) | Var: `B-116` (`REPLAY_FORMAT_VERSION = 2`, v1/v2 `ReplayArchive`, yeniden simülasyon `state_digest`) | Bakım |
| 22 | Liderlik ve istatistik | Genre standardı | Var: `B-119` (`save/load/backup_leaderboard_snapshot`) + `GET /api/leaderboard` | Bakım |
| 23 | Harita editörü | Açık kaynak ToF2 yerleşik editör sunar | Var: `B-129` (`parse_and_validate_map_json`) | Bakım |
| 24 | Bot yapay zekâsı | Antrenman ve dolgu | Var: `B-122` (`QueueMode::Training` dolgu, `Public` kapalı) + taktik bot (`crates/sim/src/ai.rs`) | Bakım |
| 25 | Bot navigasyonu | Açık kaynak Hovertank '22 GodotDetour kullanır | Var: `B-121` (`grid_astar_next_waypoint` + doğrudan LOS kısayolu + string-pulling, `BotRole::Recon \| Flank \| Support`) | Bakım |
| 26 | İstemci tahmini ve uzlaştırma | Gambetta, Bölüm II | Var: `B-106` (`input_seq`, WASM `predict_step_axis` / `reconcile_distance_m`, `ballistics.wasm` `28.115` bayt) | Bakım |
| 27 | Enterpolasyon | Gambetta, Bölüm III | Var: `B-105` (WASM `100 ms` tampon) | Bakım |
| 28 | Gecikme telafisi | Gambetta, Bölüm IV | Var: `B-107` (`<= 200 ms` `rewind_vehicle_pose`) | Bakım |
| 29 | Delta veya sıkıştırılmış snapshot | Bant genişliği yönetimi | Var: `B-104` / `A6` (`SnapshotDelta` v2 + `CompactSnapshotDelta` WS v3 `state_delta_compact`, `-81,4%` bant genişliği) | Bakım |
| 30 | Görünürlük ve bilgi sızıntısı | Anayasa §5.2 | Var: `Viewer` filtresi ve sızıntı testleri (`crates/sim`) | Bakım |
| 31 | Ses | Genre standardı | Kısmi: `B-113` (`SoundCue` 6 olay sözleşmesi tamam; harici CC0 `.ogg` varlıkları bekleniyor) | P1 |
| 32 | HUD | Genre standardı | Var: `B-137` (renk körü güvenli `#module-diagram` + Okabe-Ito paleti) | Bakım |
| 33 | Erişilebilirlik | Anayasa §7 | Var: `B-115` (`aria-label`, `role`, `tabindex`, `prefers-reduced-motion`, `.font-large` + `xtask verify` sözleşme kapısı) | Bakım |
| 34 | Yerelleştirme | Genre standardı | Var: `B-114` (`crates/content/src/i18n.rs`, `public/i18n.js`, TR/EN %100 kapsam + `xtask verify` parite kapısı) | Bakım |
| 35 | Moderasyon | Topluluk gereği | Var: `B-117` (`/api/moderation/mute`, `/api/moderation/report`, `/api/moderation/audit`) | Bakım |
| 36 | Kalite kapıları | Güvenlik ve sürdürülebilirlik | Var: `B-103` (`ci.yml`, `deny.toml`, `dependabot.yml`, `xtask verify/bench`) | Bakım |
| 37 | Varlık lisans defteri | Hukuk | Var: `B-102` (`ASSETS.md` + `xtask` kapısı) | Bakım |

## 2. Netcode dersleri (Gambetta serisi)

- **İstemci tahmini ve uzlaştırma:** istemci her girdiye sıra numarası koyar, yerelde uygular ve saklar. Sunucu, işlediği son girdi numarasıyla durum gönderir; istemci onaylanmamış girdileri yeniden uygular. Bu, yerel oyuncunun hareketini gecikmesiz gösterir.
- **Enterpolasyon:** uzak varlıklar bilinçli olarak birkaç yüz milisaniye geriden çizilir; tahmin yapılmaz, yalnızca sunucu verisi kullanılır. Tanklar yavaş olduğu için 100 ms tampon başlangıç değeri olabilir; ölçümle kalibre edilir.
- **Gecikme telafisi:** sunucu, atıcının o anda gördüğü geçmiş duruma göre isabet kontrolü yapar. Mermilerimiz balistik olduğu için kısa bir geçmiş penceresi (önerilen ≤ 200 ms) yeterli olabilir. Bu bir tasarım kararıdır; `BACKLOG_V2` B-107.
- **Dikkat:** tahmin yalnızca yerel oyuncu için yapılır; diğer oyuncular enterpolasyonla gösterilir. Tahmin ile sunucu durumu uyuşmazsa istemci yeniden hesaplar.

## 3. Açık kaynak akranlar

| Proje | Lisans | Öğretiği | Bizim için kullanım |
|---|---|---|---|
| OwnWar | AGPLv3 | Blok tabanlı araç yapımı, Godot + Rapier fiziği | Araç editörü fikri. AGPL kodu MIT projeye kopyalanamaz |
| Tanks of Freedom II | Açık kaynak (lisans kontrol edilmeli) | Godot 4.2+, yerleşik harita editörü, müzik için CC BY ve CC BY-SA atfı | Harita editörü fikri; atıf defteri |
| Godot 3D Multiplayer Template | Lisans depo sayfasında doğrulanmalı | Sunucu yetkili saldırı penceresi, mesafe ve çift isabet kontrolü, headless sunucu betiği | Sunucu kontrolleri ve dağıtım betiği fikri |
| JamminLobby | MIT | Godot 4 lobi eklentisi | Lobi akışı; MIT kodu atıfla kullanılabilir |
| Hovertank '22 | Kod MIT (varlıklar ayrı) | Godot 3.5, GodotDetour ile yol bulma | Navigasyon fikri |

## 4. Ücretsiz araçlar ve varlık kaynakları

Lisanslar kaynak sayfadan tek tek doğrulanmalıdır; "doğrula" işaretli olanlar kullanılmadan önce kontrol edilir.

| Alan | Araç veya kaynak | Lisans / not |
|---|---|---|
| İstemci motoru | Godot 4.x | MIT (proje zaten kullanıyor) |
| Dil ve çalışma zamanı | Rust, serde, sha2 | MIT veya Apache-2.0 |
| Güvenlik ve kalite | cargo-deny, cargo-audit, cargo-fuzz, cargo-llvm-cov, cargo-mutants | MIT veya Apache-2.0 (doğrula) |
| E2E ve erişilebilirlik | Playwright; axe-core | Apache-2.0; MPL-2.0 (doğrula) |
| 3B modelleme | Blender | GPL (ürün verisi değil, araç; çıktı lisansı ayrıdır) |
| Doku ve çizim | Krita, GIMP, Inkscape | GPL |
| Doku varlıkları | Poly Haven, ambientCG | CC0 (doğrula) |
| Ses üretimi | Audacity; jsfxr, sfxr | GPL; üretici lisansı doğrula |
| Ses varlıkları | Kenney Digital Audio; Freesound (yalnızca CC0 filtresi) | Kenney: CC0. Freesound'da her ses ayrı lisanslıdır |
| İkon ve arayüz | Kenney Game Icons, Kenney Fonts | Kenney: CC0 (fontlar için doğrula) |
| Açık yazı tipleri | Noto, Inter, Open Sans | SIL OFL (doğrula); Türkçe karakter kapsamı kontrol edilmeli |
| Yerelleştirme | Weblate | Açık kaynak için ücretsiz koşullar doğrulanmalı |
| Dağıtım ve CI | GitHub Actions, GitHub Pages | Açık depolar için ücretsiz katman (koşullar doğrulanmalı) |
| TLS | Let's Encrypt | Ücretsiz |
| Profil | Chrome DevTools; cargo flamegraph | Ücretsiz; lisans doğrula |

Not: 3B araç modeli için CC0 kaynak bu araştırmada bulunamadı. Kenney paketlerinin çoğu 2B. Her 3B paket tek tek lisanslanır; lisansı belirsiz paket kullanılmaz.

## 5. Ücretli olanlar ve ücretsiz karşılıkları

| Ücretli öğe | Karşılığı |
|---|---|
| Apple Developer Program (yıllık) | macOS ilk sürümde yok; kaynaktan derleme belgelenir |
| Windows kod imzalama sertifikası | İmzasız paket; SmartScreen uyarısı belgelenir |
| Steam Direct kaydı | Zorunlu değil; bağımsız dağıtım (GitHub Releases) |
| Alan adı | Ücretsiz alt alan (GitHub Pages) veya doğrudan IP |
| Sunucu barındırma | Topluluk sunucuları; yerel barındırma; ücretsiz katman koşulları değişebilir |
| Mixamo | Adobe hesabı gerektirir; lisans koşulları ayrı. Kullanılmaz |
| Sketchfab | Lisanslar karışık. Yalnızca CC0 veya CC-BY ve kayıtlı atıfla |

## 6. Öncelik özeti

- **P0:** netcode (tahmin, enterpolasyon, delta snapshot, gecikme telafisi); kalite ve lisans kapıları (cargo-deny, cargo-audit, varlık defteri); ilk ses ve doku varlıkları.
- **P1:** mürettebat otomatik iyileşmesi, isabet işaretleyici, oyun modları, SPG sınırı, şarapnel konisi ve fuze mesafesi, ses olay sistemi, TR/EN yerelleştirme, erişilebilirlik temeli, replay sürümleme, moderasyon, bot navigasyonu, metrik ve log.
- **P2:** harita editörü, kazanımla ilerleme, mürettebat becerileri, kamuflaj tespiti, menzil bulucu, ventilasyon paneli, mürettebat değişimi, dağıtım paketleri.
- **P3:** bölge yakalama yeniden yükleme kuralı ve ayrıntılar.

## 7. Kaynaklar

- War Thunder geliştirici günlükleri (Ground Forces Damage Model, bölüm 1 ve 2) ve yol haritası: warthunder.com/en/news (384, 387, 8851 numaralı yazılar)
- War Thunder wiki, zırh modülleri ve hasar mekaniği: wiki.warthunder.com/mechanics/4775-ground-vehicle-modules, warthunder.com/en/news/4338
- War Thunder 1.53 değişiklik günlüğü: warthunder.com/en/game/changelog/current/499
- World of Tanks genel bakış ve kılavuzlar: en.wikipedia.org/wiki/World_of_Tanks; worldoftanks.com (survival guide, release notes, update 7.2)
- Gabriel Gambetta, "Fast-Paced Multiplayer" Bölüm I–IV: gabrielgambetta.com
- Kenney varlık lisansları: kenney.nl/assets/tanks, kenney.nl/assets/tiny-battle
- Açık kaynak akranlar: github.com/Demindiro/OwnWar, github.com/P1X-in/tanks-of-freedom-ii, github.com/devmoreir4/godot-3d-multiplayer-template, github.com/jamonholmgren/jammin_lobby, github.com/EamonnMR/hovertank-22
