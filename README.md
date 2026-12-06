# Armor Horizon

Open-source, server-authoritative combined-arms armored combat simulation across **WWII (BR 1.0–4.7)**, **Cold War (BR 5.0–8.7)**, and **Modern (BR 9.0–12.0)** eras.

## Architecture & Tech Stack

Armor Horizon uses a **polyglot, zero-external-dependency** architecture where each subsystem uses the best tool for the job:

- **Rust → WebAssembly (`rust/ballistics_core/`, `src/core/ballistics.wasm`)**: Deterministic `f64` De Marre (WWII/APCR) and Lanz-Odermatt (APFSDS) armor penetration, overmatch (`7×`), and slope resistance.
- **Node.js 24 Authoritative Server (`src/server.js`, `src/core/`, `src/net/ws.js`)**: Fixed 30 Hz tick simulation, 3D OBB/AABB projectile ray-segment intersection, Recovery FSM, PVS Fog-of-War culling, Trophy Hard-Kill APS interception, Counter-Battery triangulation, and SHA-256 replay hash chains.
- **3D Web Client (`public/`)**: Three.js battlefield with Gunner Optic (`Shift`/`RMB`), FLIR Thermal (`C`), Laser Rangefinder (`V`), Commander Binoculars (`B`), Coaxial MG (`E`), Smoke (`G`), Contextual Ping (`Q`), 8-way Radio Wheel (`T`), Hangar Armor Protection Analyzer, 5-minute Poligon Training, and Okabe-Ito colorblind mode.
- **Godot 4.7 Client & Dedicated Server (`main.gd`, `server.gd`)**: Shared-material `ArrayMesh` rendering (`<= 2` draw calls/vehicle), ENet `unreliable_ordered` multiplayer sync, and server-side NaN/speed/bounds validation.

## Quick Start

```sh
npm start
```

Open `http://127.0.0.1:8080` in your browser to deploy into the 3D battlefield.

### Godot 4.7 Client & Dedicated Server

```powershell
# Dedicated server
godot_console.exe --headless --path . --scene res://server.tscn

# 3D Client
godot.exe --path .
```

## Verification & Quality Gates

```sh
cargo test --manifest-path rust/ballistics_core/Cargo.toml
npm run check
npm run validate
npm test
godot_console.exe --headless --path . --check-only --script res://main.gd
godot_console.exe --headless --path . --check-only --script res://server.gd
godot_console.exe --headless --path . --script res://tests/godot/test_server_security.gd
```

## Repository Layout

- `rust/ballistics_core/` — Rust ballistic physics crate compiled to `src/core/ballistics.wasm`
- `src/core/` — Simulation loop, Recovery FSM, AI bots, PVS LoS, and Wasm bridge
- `src/net/` — Zero-dependency RFC 6455 WebSocket server
- `public/` — Playable 3D Three.js client, HUD, Armor Lab, and AAA Settings
- `data/` & `schemas/` — Versioned JSON vehicles (`10`), ammunition (`10`), and maps (`3`)
- `tools/` — Automated schema & spawn-line-of-sight validator (`validate_assets.mjs`)
- `test/` & `tests/godot/` — Node, WebSocket E2E, 16v16 QA Bot, and Godot security tests
- `rfc/` — Architecture Decision Records (`ADR-001`) and Constitutional RFCs (`RFC-001`, `RFC-002`)

## Contributing

All gameplay values live in versioned JSON schemas under `schemas/` and `data/`. See [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md).
