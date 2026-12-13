# Armor Horizon v0.2.0 — Sürüm Notları (`A15`)

- **Çekirdek & Fizik:** De Marre, Lanz-Odermatt, aşırı kalibre, sekme, HESH iç zırh sıçraması, şarapnel konisi ve fuze gecikmesi (`crates/ballistics`).
- **Yetkili Sunucu & Ağ:** 30 Hz HTTP + WebSocket sunucusu, `SnapshotDelta` v2 (+v1 uyumu), 100 ms enterpolasyon, istemci tahmini/uzlaştırma, ≤200 ms gecikme telafisi, Origin + CSRF + hız sınırlı hata/moderasyon uçları, `/health`, `/readyz`, `/metrics`.
- **Simülasyon & İçerik:** Arcade/Realistic/Simulator ön ayarları, 2 SPG sınırı, izgara A* bot navigasyonu + 3 zorluk seviyesi, kazanım tabanlı ilerleme, TR/EN i18n, erişilebilirlik ve renk körü güvenli HUD şeması, Godot 4.7 headless kapısı.
- **Doğrulama:** `126` Rust testi, `xtask verify`, `verify_live_rust_server.mjs`, `run_godot_gates.ps1`, `.github/workflows/release.yml` (`SHA256SUMS.txt`).
