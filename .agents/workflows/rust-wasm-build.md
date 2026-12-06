# Wasm yeniden üretimi (ballistics)

Amaç: `src/core/ballistics.wasm` dosyasını Rust çekirdeğinden yeniden üretmek (legacy JS köprüsü için).
Durum: bu ortamda `wasm32-unknown-unknown` hedefi kurulu değildi; komutlar burada çalıştırılmadı.

```
rustup target add wasm32-unknown-unknown
cargo build -p ballistics --release --target wasm32-unknown-unknown
```
PowerShell 5.1 kopyalama:
```
Copy-Item "target/wasm32-unknown-unknown/release/ballistics.wasm" "src/core/ballistics.wasm" -Force
```
Sonrası zorunlu: `npm test` (legacy) ve `cargo run -p xtask -- verify`.
