# Contributing

Project Armor Horizon is free and open source. Contributions may be authored by humans or AI agents.

## Required workflow

1. Start with an issue or specification.
2. Update or add a versioned schema before implementation if data shape changes.
3. Keep game authority on the server.
4. Add focused tests before or with the implementation.
5. Run `npm run check` and `npm test`.
6. Record generated provenance in the pull request when an AI agent authored the change.

## Design rules

- Do not embed vehicle, ammunition, armor, module, map, or progression values in source code.
- Do not trust client damage, hit locations, or projectile outcomes.
- Plugins must declare API and content schema versions.
- Preserve replay determinism; prefer fixed integer tick and seeded random inputs.
- Prefer small modules with explicit inputs and outputs.
