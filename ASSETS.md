# ASSETS.md — Varlık ve Dış Kaynak Lisans Defteri

Her ikili varlık (`.wasm`, `.png`, `.ogg`, `.wav`, `.glb`, `.ttf` vb.) ve dış istemci kütüphanesi bu defterde kaynak, lisans ve atıfla kayıtlı olmalıdır. Lisansı boş veya belirsiz varlık `xtask verify` kapısından geçemez.

| Yol | Kaynak | Lisans | Atıf |
|---|---|---|---|
| `public/wasm/ballistics.wasm` | Yerel çalışma alanı (`crates/ballistics`, `wasm32-unknown-unknown`) | MIT | Armor Horizon katkıcıları |
| `https://unpkg.com/three@0.170.0/build/three.module.js` | `https://github.com/mrdoob/three.js` | MIT | Three.js authors |
