import assert from "node:assert/strict";
import { MatchSimulation } from "../src/core/simulation.js";
import { loadGameData } from "../src/data/load.js";

const { vehicles, ammunition, maps } = await loadGameData();
const simA = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 2026 });
const simB = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 2026 });
simA.vehicleTemplates = vehicles;
simB.vehicleTemplates = vehicles;

for (const sim of [simA, simB]) {
  sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "r1", team: "allies" });
  sim.spawnVehicleFromTemplate("vehicle-heavy-tank-tiger", { id: "r2", team: "axis" });
}

const inputs = [
  { type: "fire", shooterId: "r1", targetId: "r2", ammunitionId: "ammo-apcbc-75", hitLocation: "hull-front" },
  { type: "fire", shooterId: "r2", targetId: "r1", ammunitionId: "ammo-apcbc-88", hitLocation: "turret-front" },
  { type: "fire", shooterId: "r1", targetId: "r2", ammunitionId: "ammo-apcbc-75", hitLocation: "hull-side" }
];

for (const input of inputs) {
  simA.advance(input);
  simB.advance(input);
}

const checkA = simA.verifyReplayChain();
const checkB = simB.verifyReplayChain();

assert.equal(checkA.valid, true);
assert.equal(checkA.finalHash, checkB.finalHash);
console.log(`Bit-exact replay verification PASSED: ${checkA.checkedTicks} ticks, hash=${checkA.finalHash.slice(0, 16)}...`);
