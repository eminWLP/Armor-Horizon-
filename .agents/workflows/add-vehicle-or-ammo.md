---
description: Yeni araç, mühimmat veya harita eklerken şema ve doğma LoS kurallarını doğrula
---
# Araç, Mühimmat veya Harita Ekleme Akışı

1. `data/vehicles/`, `data/ammunition/` veya `data/maps/` altına yeni JSON tanımını ekle.
2. Harita doğma noktaları arasında doğrudan görüş hattı (Spawn-LoS) ihlali olmadığından emin olmak için doğrulayıcıyı çalıştır:
```powershell
npm run validate
```
3. `npm test` ve `npm run qa:fuzz` çalıştırarak 16v16 simülasyon bütçesinin (`<= 3.0 ms/tick`) korunduğunu doğrula.
