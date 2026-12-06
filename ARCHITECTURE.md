# ARCHITECTURE.md — Armor Horizon (Rust çalışma alanı)

## 1. Bileşenler
| Crate | Sorumluluk | Bağımlılıklar |
|---|---|---|
| `crates/ballistics` | Saf fizik: De Marre, Lanz-Odermatt, aşırı kalibre, sekme, şarapnel, uçuş, TDOA, BR/çağ, modül çarpanları, Recovery sabitleri. `ffi.rs` eski wasm sözleşmesini korur | — |
| `crates/content` | Veri modelleri (schemaVersion 2.0), yükleyici, doğrulayıcı (kod listesi) | ballistics |
| `crates/net` | RFC 6455 çerçeve ayrıştırıcı ve kodlayıcı; bellek sınırlı | — |
| `crates/sim` | Yetkili maç: hareket, ateş, isabet, modül hasarı, Recovery FSM, bölge, bilet, görünüm (`Viewer`), tekrar zinciri, BR eşleştirici | ballistics, content |
| `crates/armor-server` | Yerel HTTP: zırh analizörü, TDOA demosu, `public/` statik dosyaları | ballistics |
| `xtask` | Doğrulama kapısı (`cargo run -p xtask -- verify`) | content |

## 2. Veri akışı
`data/*.json` → `content::Catalog::load_dir` → `content::validate::validate` → `sim::MatchSim::new` → `sim::MatchSim::step` (olaylar) → `sim::MatchSim::snapshot(Viewer)` → (Faz 2) WebSocket → istemci.

## 3. Otorite ve görünürlük
- Sunucu tek otoritedir. `sim::Control` girdisi temizlenir (`set_control`): sonlu olmayan değerler sıfırlanır, aralık kırpılır.
- Görünüm takım bazlıdır: kendi araçların tamamı; düşmanlar yalnızca dost araç tarafından açık görüş hattında görülüyorsa. Mermi ve olaylar görünür araçlara bağlıysa iletilir. Spectator hiçbir araç verisi görmez.
- Tekrar zinciri: `H_t = SHA256(H_{t-1} || girdi_t || durum_t)`. `durum_t` tüm modül sağlığını, konumu, bilet ve mermileri içerir. Tampon dolunca en eski kaydın hash'i çıpa olur.

## 4. Kapsam sınırları (Faz 1)
Bu sürümde yok: drone, duman, APS, karşı-batarya, SPG ileri gözetleyici, hava durumu, stabilizatör saçılımı, mühimmat pişmesi, AI botları, sunucu ağ katmanı, Godot ve tarayıcı entegrasyonu. Liste `docs/MIGRATION.md` içindedir.

## 5. Hedef durum
- Faz 2: `crates/server` (HTTP + WebSocket + 30 Hz döngü), protokol uyumluluğu, legacy `src/server.js` kapatma kapısı.
- Faz 3: Godot istemcisi gdext ile (RFC-2026-007), yalnızca insan onayıyla.
- Faz 4: Tarayıcı istemcisi: mantık WASM'da, görüntü JS'te (dış kütüphane istisnası).
