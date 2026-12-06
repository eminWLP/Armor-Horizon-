---
description: Rust/Wasm balistik ve geometri çekirdeğini güncelle, derle ve Node/Tarayıcı paritesini doğrula
---
# Rust / Wasm Çekirdek Derleme ve Parite Akışı

1. `rust/ballistics_core/src/lib.rs` içinde yeni `#[no_mangle] pub extern "C" fn ...` fonksiyonlarını ve Rust `#[test]` birim testlerini ekle.
2. Rust birim testlerini çalıştır:
```powershell
cargo test --manifest-path rust/ballistics_core/Cargo.toml
```
3. Wasm ikilisini optimize derleyip `src/core/ballistics.wasm` konumuna kopyala:
```powershell
cargo build --manifest-path rust/ballistics_core/Cargo.toml --target wasm32-unknown-unknown --release
Copy-Item "rust/ballistics_core/target/wasm32-unknown-unknown/release/ballistics_core.wasm" "src/core/ballistics.wasm" -Force
```
4. Yeni fonksiyonları `src/core/ballistics_wasm.js` üzerinden dışa aktar ve `src/core/*.js` içinde kullan.
5. `npm run ai:audit` ile 12/12 kapının geçtiğini doğrula.
