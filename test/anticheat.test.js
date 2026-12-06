import test from "node:test";
import assert from "node:assert/strict";
import { MatchSimulation } from "../src/core/simulation.js";
import { isInsideView } from "../src/core/los.js";

const vehicles = [
  {
    id: "shooter",
    team: "allies",
    position: { x: 0, y: 0, z: 0 },
    forward: { x: 1, y: 0, z: 0 },
    armor: { "hull-front": 63, "turret-front": 76 },
    modules: {
      "hull-front": { type: "hull", health: 100, maxHealth: 100, state: "ok" },
      "turret-front": { type: "gun-mantlet", health: 100, maxHealth: 100, state: "ok" },
      crew: { type: "crew", health: 100, maxHealth: 100, state: "ok" }
    }
  },
  {
    id: "target",
    team: "axis",
    position: { x: 100, y: 0, z: 0 },
    forward: { x: -1, y: 0, z: 0 },
    armor: { "hull-front": 63, "turret-front": 200 },
    modules: {
      "hull-front": { type: "hull", health: 100, maxHealth: 100, state: "ok" },
      "turret-front": { type: "gun-mantlet", health: 100, maxHealth: 100, state: "ok" },
      crew: { type: "crew", health: 100, maxHealth: 100, state: "ok" }
    }
  }
];

const ammunition = [
  {
    id: "ap",
    muzzleVelocity: 618,
    diameter: 75,
    normalizedPenetration: 92,
    dragCoefficient: 0.00016
  }
];

test("client damage fields never alter authoritative outcome (value-checked)", () => {
  const cleanMatch = new MatchSimulation({ vehicles, ammunition, seed: 7 });
  const spoofedMatch = new MatchSimulation({ vehicles, ammunition, seed: 7 });

  const cleanResult = cleanMatch.advance({
    type: "fire",
    shooterId: "shooter",
    targetId: "target",
    ammunitionId: "ap",
    hitLocation: "turret-front"
  });

  const spoofedResult = spoofedMatch.advance({
    type: "fire",
    shooterId: "shooter",
    targetId: "target",
    ammunitionId: "ap",
    hitLocation: "turret-front",
    clientDamage: 9999,
    damage: 9999,
    penetrated: true,
    windSpeed: -500
  });

  assert.equal(cleanResult[0].penetrated, false);
  assert.equal(spoofedResult[0].penetrated, false);
  assert.deepEqual(spoofedResult[0], cleanResult[0]);
});

test("unknown armor hitLocation is rejected instead of defaulting to 0mm", () => {
  const match = new MatchSimulation({ vehicles, ammunition, seed: 7 });
  const res = match.advance({
    type: "fire",
    shooterId: "shooter",
    targetId: "target",
    ammunitionId: "ap",
    hitLocation: "non-existent-plate"
  });
  assert.equal(res[0].type, "rejected");
  assert.equal(res[0].reason, "invalid-armor-zone");
});

test("destroyed shooter cannot fire", () => {
  const deadVehicles = structuredClone(vehicles);
  deadVehicles[0].modules.crew.health = 0;
  deadVehicles[0].modules.crew.state = "destroyed";
  const match = new MatchSimulation({ vehicles: deadVehicles, ammunition });
  const res = match.advance({
    type: "fire",
    shooterId: "shooter",
    targetId: "target",
    ammunitionId: "ap",
    hitLocation: "hull-front"
  });
  assert.equal(res[0].type, "rejected");
  assert.equal(res[0].reason, "shooter-destroyed");
});

test("zero-length forward vector fails closed in LoS", () => {
  const observer = { position: { x: 0, y: 0, z: 0 }, forward: { x: 0, y: 0, z: 0 } };
  const target = { position: { x: 50, y: 0, z: 0 } };
  assert.equal(isInsideView(observer, target), false);
});

test("Anayasa §5.2: repeated >90deg/tick aim snaps flag session for replay audit", () => {
  const match = new MatchSimulation({ vehicles, ammunition, seed: 11 });
  match.setControl("shooter", { aimYaw: 0 });
  assert.equal(match.vehicles.get("shooter").aimAuditFlagged, false);

  match.setControl("shooter", { aimYaw: 2.2 });
  match.setControl("shooter", { aimYaw: -1.8 });
  match.setControl("shooter", { aimYaw: 1.9 });
  assert.equal(match.vehicles.get("shooter").aimAuditFlagged, true);
});

