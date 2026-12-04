import test from "node:test";
import assert from "node:assert/strict";
import { resolveImpact, simulateProjectile } from "../src/core/ballistics.js";

test("projectile loses velocity and drops over range", () => {
  const near = simulateProjectile({ speed: 700, range: 100 });
  const far = simulateProjectile({ speed: 700, range: 1000 });
  assert.ok(far.impactSpeed < near.impactSpeed);
  assert.ok(far.drop > near.drop);
});

test("high armor blocks penetration", () => {
  const result = resolveImpact({
    impactSpeed: 300,
    projectileDiameter: 75,
    normalizedPenetration: 20,
    armorThickness: 100,
    impactAngle: 0,
    randomValue: 0
  });
  assert.equal(result.penetrated, false);
});

test("normal impact penetrates weaker armor", () => {
  const result = resolveImpact({
    impactSpeed: 700,
    projectileDiameter: 75,
    normalizedPenetration: 92,
    armorThickness: 60,
    impactAngle: 0,
    randomValue: 0
  });
  assert.equal(result.penetrated, true);
  assert.ok(result.spallFraction > 0);
});

test("steep impact can ricochet", () => {
  const result = resolveImpact({
    impactSpeed: 700,
    projectileDiameter: 75,
    normalizedPenetration: 92,
    armorThickness: 20,
    impactAngle: 88,
    randomValue: 0
  });
  assert.equal(result.ricochet, true);
  assert.equal(result.penetrated, false);
});
