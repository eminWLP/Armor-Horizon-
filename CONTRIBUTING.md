# Armor Horizon — Geliştirici Katkı Kılavuzu (`CONTRIBUTING.md`)

## 1. Temel Kurallar
1. **Rust-first:** Tüm oyun mantığı, balistik ve yetkili sunucu kodu `crates/` altında yazılır. `public/` yalnızca görselleştirme ve arayüz katmanıdır.
2. **Üretim Kalitesi:** `crates/*/src` içinde `unwrap`, `expect`, `panic!`, `todo!`, `unimplemented!`, `TODO`, `stub` veya `mock` yasaktır (`#[cfg(test)]` hariç).
3. **Varlık Lisansları:** `public/` veya `assets/` altına eklenen her ikili varlık `ASSETS.md` içinde kaynak, lisans ve atıf ile kayıtlı olmalıdır.
4. **İnsan Kapıları:** Balans, içerik, bağlama (`0.0.0.0`), yeni bağımlılık ve Anayasa değişiklikleri için `docs/ONAY_KAYITLARI.md` kaydı gerekir.

## 2. Zorunlu Doğrulama Kapıları
Her değişiklikten sonra aşağıdaki kapıların tamamı yeşil olmalıdır:
```powershell
cargo run -p xtask -- verify
cargo test --workspace --locked
node tools/verify_live_rust_server.mjs
powershell -ExecutionPolicy Bypass -File tests\godot\run_godot_gates.ps1
```

## 3. Performans Ölçümü
```powershell
cargo run --release -p xtask -- bench
```

## 4. Davranış Kuralları
Katılımcılar [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md) kurallarına uymakla yükümlüdür.
