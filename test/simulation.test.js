import test from "node:test";
import assert from "node:assert/strict";
import { MatchSimulation } from "../src/core/simulation.js";

const vehicles = [
  {
    id: "shooter",
    position: { x: 0, y: 0, z: 0 },
    forward: { x: 1, y: 0, z: 0 },
    armor: { "hull-front": 63 },
    modules: {
      "hull-front": { type: "hull", health: 100, maxHealth: 100, state: "ok" },
      engine: { type: "engine", health: 100, maxHealth: 100, state: "ok" }
    }
  },
  {
    id: "target",
    position: { x: 100, y: 0, z: 0 },
    forward: { x: -1, y: 0, z: 0 },
    armor: { "hull-front": 63 },
    modules: {
      "hull-front": { type: "hull", health: 100, maxHealth: 100, state: "ok" },
      engine: { type: "engine", health: 100, maxHealth: 100, state: "ok" }
    }
  }
];

const ammunition = [{
  id: "ap",
  muzzleVelocity: 618,
  diameter: 75,
  normalizedPenetration: 92,
  dragCoefficient: 0.00016
}];

test("server rejects malformed fire input", () => {
  const match = new MatchSimulation({ vehicles, ammunition });
  assert.equal(match.validateInput({ type: "fire", shooterId: "shooter" }), false);
  assert.equal(match.validateInput({ type: "move", targetId: "target" }), true);
});

test("deterministic replay produces the same impact sequence", () => {
  const first = new MatchSimulation({ vehicles, ammunition, seed: 42 });
  const second = new MatchSimulation({ vehicles, ammunition, seed: 42 });
  const input = {
    type: "fire",
    shooterId: "shooter",
    targetId: "target",
    ammunitionId: "ap",
    hitLocation: "hull-front",
    impactAngle: 20
  };

  first.advance(input);
  second.advance(input);

  assert.deepEqual(first.replay, second.replay);
});

test("out-of-view target is blocked before projectile resolution", () => {
  const rotatedVehicles = structuredClone(vehicles);
  rotatedVehicles[1].position = { x: 0, y: 0, z: 100 };
  rotatedVehicles[0].forward = { x: 1, y: 0, z: 0 };
  const match = new MatchSimulation({ vehicles: rotatedVehicles, ammunition });
  const event = match.advance({
    type: "fire",
    shooterId: "shooter",
    targetId: "target",
    ammunitionId: "ap",
    hitLocation: "hull-front"
  });
  assert.equal(event[0].type, "blocked");
});
