import test from "node:test";
import assert from "node:assert/strict";
import { MatchSimulation } from "../src/core/simulation.js";

const vehicles = [
  {
    id: "shooter",
    position: { x: 0, y: 0, z: 0 },
    forward: { x: 1, y: 0, z: 0 },
    armor: { "hull-front": 63 },
    modules: { "hull-front": { type: "hull", health: 100, maxHealth: 100, state: "ok" } }
  },
  {
    id: "target",
    position: { x: 100, y: 0, z: 0 },
    forward: { x: -1, y: 0, z: 0 },
    armor: { "hull-front": 63 },
    modules: { "hull-front": { type: "hull", health: 100, maxHealth: 100, state: "ok" } }
  }
];

test("client damage fields are never accepted", () => {
  const match = new MatchSimulation({
    vehicles,
    ammunition: [{ id: "ap", muzzleVelocity: 618, diameter: 75, normalizedPenetration: 92, dragCoefficient: 0.00016 }]
  });
  const result = match.advance({
    type: "fire",
    shooterId: "shooter",
    targetId: "target",
    ammunitionId: "ap",
    hitLocation: "hull-front",
    clientDamage: 100,
    damage: 100,
    penetrated: true
  });
  assert.equal(result[0].type, "impact");
  assert.equal(typeof result[0].penetrated, "boolean");
});
