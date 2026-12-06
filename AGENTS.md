# AGENTS.md — Armor Horizon Otonom Geliştirme Protokolü (Antigravity / Codex)

Bu dosya `Armor Horizon` deposunda çalışan tüm otonom yapay zekâ ajanları (**Antigravity**, **Codex** ve diğer kodlama ajanları) için tek doğruluk kaynağıdır.

## 1. Hızlı Başlangıç ve Tek Komutla Doğrulama
Her değişiklikten önce ve sonra tüm çok dilli kapıları tek komutta doğrulamak için:
```powershell
npm run ai:audit
```
Bu komut `tools/ai_dev_loop.mjs` üzerinden **12 kapıyı** (~4 sn) çalıştırır ve JSON raporu üretir:
1. `rust_ballistics_core`: `cargo test --manifest-path rust/ballistics_core/Cargo.toml`
2. `rust_armor_server`: `cargo test --manifest-path rust/armor_server/Cargo.toml`
3. `node_syntax_check`: `npm run check`
4. `browser_syntax_check`: `node --check public/game.js`
5. `asset_los_validate`: `npm run validate` (10 araç, 10 mühimmat, 3 harita, `0` LoS ihlali)
6. `replay_verify`: `npm run replay:verify` (SHA-256 bit-birebir tekrar zinciri)
7. `qa_fuzz_1000_ticks`: `npm run qa:fuzz` (`1000` tik 16v16 stres testi, `0` NaN/Inf)
8. `node_test_suite`: `npm test` (**44 / 44** birim ve E2E testi)
9. `godot_main_check` & `godot_server_check`: `godot_console.exe --headless --path . --check-only`
10. `godot_security_tests`: `godot_console.exe --headless --path . --script res://tests/godot/test_server_security.gd` (**11 / 11**)
11. `zero_todo_fixme`: Üretim kodunda `TODO` / `FIXME` taraması (`0` bulgu)

## 2. Mimari ve Kod Haritası
Ayrıntılı veri akışı için [ARCHITECTURE.md](ARCHITECTURE.md) dosyasına bakın.
- **Rust Çekirdek & Yerel Sunucu (Öncelikli Dil):**
  - `rust/ballistics_core/src/lib.rs` → `src/core/ballistics.wasm`: De Marre, Lanz-Odermatt, overmatch/eğim zırhı, sekme/şarapnel, rüzgârlı uçuş sürüklemesi, 3B AABB/duman LoS, PVS görüş konisi, Akustik TDOA, BR/Çağ kuralları ve modül/mürettebat hasar çarpanları.
  - `rust/armor_server/src/main.rs`: Harici crate bağımlılığı olmadan `ballistics_core` kullanan yerel Rust HTTP, zırh analiz ve TDOA sunucusu (`npm run start:rust`).
- **Node.js Otoriter 30 Hz Simülasyon & Ağ:**
  - `src/core/ballistics_wasm.js`: Wasm dışa aktarım köprüsü.
  - `src/core/simulation.js`: 30 Hz otoriter maç döngüsü, PVS Fog-of-War, Gövde Siperi (Hull-Down), KMT Sis Topçusu `[B]`, İHA/LWR/ECM, APS/ERA, Manga Koordinasyonu, Maç Telemetrisi.
  - `src/core/ai.js`: Taktik Bot AI (elmas zırh açılama, LWR savunma sisi, FPE, kurtarma, eşeksenli baskı ateşi).
  - `src/core/error_handler.js`: Merkezi `GlobalErrorHandler` (`AppError`, halka tampon, `uncaughtException`/`unhandledRejection`, `/api/errors`, `/api/client-error`).
  - `src/server.js` & `src/net/ws.js`: HTTP/WebSocket sunucusu.
- **3B Web İstemcisi (Three.js):**
  - `public/index.html`, `public/styles.css`, `public/game.js`: 3B savaş alanı, dinamik hava/ışıklandırma, `A1–H8` mini-harita, canlı nişangâh deliş göstergesi, KMT balistik yay önizlemesi, AAR verimlilik kartı ve merkezi istemci hata raporlama.
- **Godot 4.7 İstemci / Sunucu:**
  - `server.gd`, `main.gd`, `tests/godot/test_server_security.gd`.

## 3. Rust-First Geliştirme Kuralı
- Yeni fizik, balistik, LoS, geometri, eşleştirme veya sunucu hesaplama mantığı **mümkün olduğunca Rust** ile `rust/ballistics_core/src/lib.rs` veya `rust/armor_server/src/main.rs` içinde yazılır.
- `ballistics_core` değiştiğinde Wasm derlenip kopyalanmalıdır:
  ```powershell
  cargo build --manifest-path rust/ballistics_core/Cargo.toml --target wasm32-unknown-unknown --release
  Copy-Item "rust/ballistics_core/target/wasm32-unknown-unknown/release/ballistics_core.wasm" "src/core/ballistics.wasm" -Force
  ```

## 4. Rol Dağılımı (Codex & Antigravity)
- **Codex (Sunucu Çekirdeği, Rust/Wasm & Ağ):** Deterministik simülasyon, Rust/Wasm balistik & LoS çekirdeği, SHA-256 replay zinciri, anti-cheat, bağlantı sınırları ve Başsız QA Bot testleri.
- **Antigravity (Godot, 3B Web İstemci, UI & Orkestrasyon):** Three.js & Godot 4.7 istemci/sunucu paritesi, HUD/AAR/mini-harita, Okabe-Ito erişilebilirlik, fiziksel ses yayılımı, çoklu çıkışlı haritalar ve çapraz doğrulama.

## 5. Zorunlu Yasaklar ve Ortam Kuralları
1. Üretim dizinlerinde (`src/`, `public/`, `*.gd`, `rust/*/src/`) `TODO`, `FIXME`, `stub`, `mock`, `pass`, sahte sabit dönüş değeri ve boş `catch {}` blokları yazılamaz.
2. Başarısız olan hiçbir test silinemez, `skip`/`ignore` edilemez ve kabul eşiği gevşetilemez; yalnızca üretim kodundaki kök neden düzeltilir.
3. `Armor Horizon Resmi Ürün ve Tasarım Anayasası.md` ve `PLAYER_EXPECTATIONS.md` doğrudan düzenlenmez; çelişki veya belirsizlik bulunduğunda `rfc/` altında resmi RFC açılır.
4. Yeni ücretli/kapalı kaynak bağımlılık eklenmez.
5. Yeni dokümantasyon ve kod yorumları Türkçe yazılır.
6. **Godot 4.7 Tip Güvenliği:** `Dictionary` indekslemesinde `:=` yerine açık tip belirtin (`var dir: Vector3 = ...`), aksi halde `--check-only` hata verir.
7. **Windows PowerShell 5.1:** Komut zincirlemede `&&` yerine `;` kullanın ve `$LASTEXITCODE` kontrol edin.
8. Her doğrulanan geliştirme parçası atomik commit ile `origin main` dalına aktarılır ve `HANDOFF.md` güncellenir.
