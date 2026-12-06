# AGENTS.md — `crates/ballistics`

Amaç: Anayasa §2.1, §3.1, §4.2, §4.3 balistik ve kural formülleri. Saf fonksiyonlar.

## Değişmez kurallar
- Kök crate `#![deny(unsafe_code)]` ile çalışır. `unsafe` yasaktır; tek istisna `ffi.rs` içindeki `#![allow(unsafe_code)]` (yalnızca `#[no_mangle]` için, `unsafe` bloğu olmadan).
- Kütüphane kodunda `unwrap()`, `expect(`, `panic!` yasaktır; geçersiz girdi kapalı sonuç döndürür.
- Rastgele sayı içeride üretilmez; `ImpactInput::random` dışarıdan gelir (AUDIT K3).
- Sabit değer değişikliği RFC ister. Anayasa değerleri `constants.rs` ve `rules.rs` içindedir.
- `ffi.rs` adları eski wasm köprüsünün sözleşmesidir: yeniden adlandırma yasak, yalnızca ekleme.

## Test zorunluluğu
- Her formül değişikliği `tests/physics.rs` içinde kalibrasyon ve NaN testi gerektirir.
- Anayasa kapısı sayıları (KwK43 223.8, KwK36 154.9, M61 100.1 ±0.1 mm; DM53 652.78 ±%0.1) değiştirilemez.
