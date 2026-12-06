# AGENTS.md — `crates/armor-server`

Amaç (Faz 1): yerel HTTP. Zırh analizörü, TDOA demosu ve `public/` dosyaları. Tam oyun sunucusu Faz 2'dedir (`crates/server`).

## Kurallar
- Üretim kodunda `unwrap`, `expect`, `panic!` yoktur. Başlatma hataları `unwrap_or_else` ile mesaj yazıp çıkar.
- Analizör uçları veri dosyası kullanmaz (bilinen sınırlama). Yeni uç veri kaynağına bağlanmalıdır.
- Bağlantı başına zaman aşımı ve eşzamanlı bağlantı sınırı korunur.
