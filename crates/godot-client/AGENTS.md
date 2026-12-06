# crates/godot-client — AGENTS.md

- Faz 3 (`RFC-2026-007`): Godot 4.7 istemci köprüsü.
- İstemci otorite değildir; yalnızca kontrol girdisi (`join`, `control`, `ping`, `select_respawn`) gönderir ve yetkili Rust sunucudan `Viewer::Team` tabanlı `Snapshot` alır.
- `unsafe` yasak (`#![deny(unsafe_code)]`).
