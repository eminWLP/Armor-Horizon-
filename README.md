# Project Armor Horizon

Open-source, server-authoritative combined-arms simulation MVP.

## Core principles

- The server owns player positions, projectiles, armor penetration, damage, and line of sight.
- Vehicles, ammunition, maps, and module data are loaded from versioned external JSON schemas.
- The simulation is headless-first and suitable for automated bots and replay validation.
- Plugins add content through explicit manifests and API versions, not source-code coupling.
- Core and community contributions remain free and open source.

## Run

Node.js 20 or newer is required.

```sh
npm start
npm test
npm run check
```

The server executable boots a deterministic headless match, prints state summaries, and exposes a small HTTP status endpoint on `127.0.0.1:8080`.

## Godot 3D client and dedicated server

The Godot 4.7 project is available in the repository root.

```text
main.tscn       - 3D MVP scene
main.gd         - procedural terrain, vehicles, camera and headless server mode
server.tscn     - dedicated server entrypoint
server.gd       - network authority and external data validation
```

Run the 3D client by opening `project.godot` in Godot 4.7. Run the dedicated server headlessly:

```powershell
Godot_v4.7.2-stable_win64_console.exe --headless --path . --scene res://server.tscn
```

## MVP scope

- Data-driven vehicles and ammunition
- Server-authoritative tick simulation
- Drag, gravity, impact angle, penetration, ricochet, and spall estimates
- Modular vehicle damage
- Server-side LoS culling
- Input and state validation
- Deterministic replay snapshots
- Headless fake-client load simulation

## Repository layout

- `src/core/` - simulation contracts and deterministic combat math
- `src/data/` - external content loader and JSON assets
- `src/plugins/` - plugin manifest and discovery
- `src/server.js` - match loop and HTTP status endpoint
- `test/` - Node test runner suites
- `schemas/` - versioned JSON data contracts

## Contributing

Every AI-generated or human change should include tests and update the relevant schema first. See `CONTRIBUTING.md` for contract and review rules.
