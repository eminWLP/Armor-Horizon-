# AGENTS.md — Armor Horizon Otonom Geliştirme Protokolü

Bu dosya `Armor Horizon` deposundaki otonom ajanların (`Codex` ve `Antigravity`) sorumluluk sınırlarını, çapraz denetim kurallarını ve yasaklarını tanımlar.

## 1. Rol Dağılımı
- **Codex (Sunucu Çekirdeği & Ağ):** Deterministik sabit zaman adımlı simülasyon, De Marre / Lanz-Odermatt balistiği, zırh açısı matematiği, Recovery FSM, PVS Fog-of-War, SHA-256 replay zinciri, bağlantı sınırları ve Başsız QA Bot testleri.
- **Antigravity (Godot & Web İstemci, UI, Harita):** Godot 4.7 istemci/sunucu ayrımı, ArrayMesh/MultiMesh prosedürel geometri (`<= 2` draw call/araç), 3D Web istemci, Zırh Koruma Analizörü, Okabe-Ito erişilebilirlik paleti, fiziksel ses yayılımı ve çoklu çıkışlı cephe hattı haritaları.

## 2. Zorunlu Çapraz Denetim ve Yasaklar
1. Üretim dizinlerinde (`src/`, `public/`, `*.gd`) `TODO`, `FIXME`, `stub`, `mock`, `pass`, sahte sabit dönüş değeri ve sessiz `catch {}` blokları yazılamaz.
2. Başarısız olan hiçbir test silinemez, `skip`/`ignore` edilemez ve kabul eşiği gevşetilemez; yalnızca üretim kodundaki kök neden düzeltilir.
3. `Armor Horizon Resmi Ürün ve Tasarım Anayasası.md` ve `PLAYER_EXPECTATIONS.md` doğrudan düzenlenmez; çelişki veya belirsizlik bulunduğunda `rfc/` altında resmi RFC açılır.
4. Yeni ücretli/kapalı kaynak bağımlılık eklenmez.
5. Yeni dokümantasyon ve kod yorumları Türkçe yazılır.
6. Her adım sonunda `HANDOFF.md` güncellenir.
