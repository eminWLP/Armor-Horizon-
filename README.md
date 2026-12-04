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

Movement requests contain only an input sequence, movement direction, and turn intent. The server rejects stale, skipped, malformed, non-finite, or over-rate inputs; it computes position and heading itself, clamps speed and world bounds, and stops movement when inputs time out. Client-provided positions are not accepted.

Fire requests contain only an input sequence, a server-known ammunition ID, and aim intent. The server applies cooldown, request-rate, sequence, and aim-rate limits; it selects the closest vehicle intersected by its own ray calculation, checks configured map occluders, reads armor and module state from trusted server data, and computes penetration and damage. Client-supplied target IDs, hit results, penetration, and damage are ignored. Replicated snapshots include only the local player and entities currently inside server-computed range, field of view, and unobstructed line of sight.

These are early authoritative simulation rules, not a finished anti-cheat. The prototype still needs world collision/terrain occlusion, vehicle-specific physics, network replication with per-player visibility filtering, and independent security testing.

Run the authority unit tests with:

```powershell
Godot_v4.7.2-stable_win64_console.exe --headless --path . --script res://tests/server_authority_test.gd
Godot_v4.7.2-stable_win64_console.exe --headless --path . --script res://tests/combat_authority_test.gd
Godot_v4.7.2-stable_win64_console.exe --headless --path . --script res://tests/world_authority_test.gd
```

Join a running server from the 3D client with `-- --connect=SERVER_IP`. Client movement and fire requests are intents; position, visible entities, target selection, penetration, and damage are server-owned.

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
