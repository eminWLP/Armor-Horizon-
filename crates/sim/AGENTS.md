# AGENTS.md — `crates/sim`

Amaç: yetkili maç simülasyonu, görünüm, tekrar zinciri, BR eşleştirici.

## Değişmez kurallar
- Rastgelelik yalnızca `Lcg` üzerinden. Sistem saati veya iş parçacığı sırası sonucu etkilemez.
- `snapshot(Viewer)` dışında veri dışa verilmez. Yeni alan görünürlük kuralıyla birlikte eklenir ve sızıntı testi yazılır.
- `set_control` girdisi temizler. Sonlu olmayan değer ve aralık dışı değer sonuçlara girmez.
- Tekrar zinciri durumu kapsar (`state_digest`). Durum değişikliği (ör. modül sağlığı) özeti değiştirmelidir; test bunu zorlar.
- Eşleştirici tam sayı BR ile çalışır. Plandaki tepe BR, bırakma işleminden sonra yeniden hesaplanır.

## Test kapıları
- `tests/determinism.rs`: aynı tohum aynı zincir; tampon sarmasında doğrulama.
- `tests/matchmaker.rs`: tepe-BR kilitlenmesi, sınır hatası, erken çıkış kilidi.
- `world.rs` içindeki birim testleri: sızıntı, dost ateşi, squad korunması, Recovery zaman aşımı, müttefik desteği.
