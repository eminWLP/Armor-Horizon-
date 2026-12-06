# KNOWN_GAPS.md — Bilinen açıklar

Her satır bir kod ve bir RFC içerir. `xtask verify` her RFC dosyasının varlığını denetler. Doğrulayıcı kodları (`content::validate`) bu listede ise hata değil, bilinen açık olarak raporlanır.

| Kod | RFC | Açıklama |
|---|---|---|
| VEH_BR_MISSING | RFC-2026-003 | WWII araçlarında `br` alanı yok (10 araçtan 5'inde BR var). Sim bunu sessizce doldurmaz |
| AMMO_HEAT_MISSING | RFC-2026-004 | HEAT mühimmatı veri setinde yok (PE §1, §4; ERA hedefi) |
| REPAIR_UNBOUNDED | RFC-2026-005 | Onarım tüketimsiz ve sınırsız (4 sn'de %35); tamir kiti ve bekleme kuralı yok. Ayrıca `RECOVERED_DEGRADED` çarpanları Wasm'da düzeltildi, ama oyun dengesi RFC ile onaylanmalı |
| GOVERNANCE_8_3 | RFC-2026-006 | Anayasa §8.3 ajanlara insan kapısı olmadan düzenleme yetkisi veriyor; AGENTS §7 ile çelişiyor |
