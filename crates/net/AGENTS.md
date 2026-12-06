# AGENTS.md — `crates/net`

Amaç: RFC 6455 çerçeve katmanı. El sıkışma ve bağlantı yönetimi bu crate'te değildir.

## Kurallar
- Bellek sınırı başlıkta uygulanır. Yeni dal bu sınırı aşmamalı; `buffered_bytes` testi bunu korur.
- İstemci çerçevesi maskesiz kabul edilmez (`Unmasked`). Rezerve bitler reddedilir.
- Yeni protokol kuralı için hem kodlayıcı hem ayrıştırıcı testi yazılır.
