---
description: Tüm çok dilli doğrulama kapılarını (Rust, Node, Wasm, QA Fuzz, Godot) tek komutta çalıştır
---
# Tam Çok Dilli Doğrulama (AI Audit)

1. Kök dizinde otonom doğrulama hattını çalıştır:
```powershell
npm run ai:audit
```
2. JSON çıktısında `"ok": true` ve `"passed": 12, "total": 12` olduğunu doğrula.
3. Eğer bir kapı başarısız olursa, ilgili alt komutu doğrudan çalıştırarak kök nedeni çöz (testi silme veya gevşetme).
4. Değişiklikleri `HANDOFF.md` dosyasına işleyip `git commit` ve `git push origin main` yap.
