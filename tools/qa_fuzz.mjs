import assert from "node:assert/strict";
import { MatchSimulation } from "../src/core/simulation.js";
import { loadGameData } from "../src/data/load.js";

const { vehicles, ammunition, maps } = await loadGameData();
const fulda = maps.find(m => m.id === "map-fulda-frontline") ?? maps[0];
const sim = new MatchSimulation({ vehicles: [], ammunition, map: fulda, tickRate: 30, seed: 9001 });
sim.vehicleTemplates = vehicles;

for (let i = 0; i < 16; i += 1) {
  sim.spawnVehicleFromTemplate("vehicle-mbt-m1a2-abrams", { id: `fuzz-a-${i}`, team: "allies", isBot: i > 0 });
  sim.spawnVehicleFromTemplate("vehicle-mbt-leopard2a6", { id: `fuzz-x-${i}`, team: "axis", isBot: true });
}

const weatherCycle = ["clear", "windy_gusts", "heavy_fog"];
const start = performance.now();

for (let t = 0; t < 1000; t += 1) {
  if (t % 250 === 0) {
    sim.setWeather(weatherCycle[(t / 250) % weatherCycle.length]);
  }
  // Kötü niyetli NaN/Inf ve rastgele girdiler enjekte et
  sim.setControl("fuzz-a-0", {
    throttle: t % 17 === 0 ? NaN : (t % 2 === 0 ? 1 : -1),
    steer: t % 23 === 0 ? Infinity : 0.4,
    aimYaw: t % 19 === 0 ? NaN : (t * 0.05),
    aimPitch: 0.02,
    fire: t % 10 === 0,
    smoke: t % 300 === 0,
    launchDrone: t % 400 === 0
  });

  sim.step(1 / 30);

  for (const v of sim.vehicles.values()) {
    assert.ok(Number.isFinite(v.position.x) && Number.isFinite(v.position.z), `NaN pos on ${v.id}`);
    assert.ok(Number.isFinite(v.yaw) && Number.isFinite(v.turretYaw), `NaN yaw on ${v.id}`);
    assert.ok(Number.isFinite(v.speed), `NaN speed on ${v.id}`);
  }
  assert.ok(Number.isFinite(sim.tickets.allies) && Number.isFinite(sim.tickets.axis));
}

const totalMs = performance.now() - start;
const avgTickMs = totalMs / 1000;
assert.ok(avgTickMs <= 3.0, `1000-tick QA fuzz CPU budget exceeded: ${avgTickMs.toFixed(3)}ms/tick`);

console.log(`1000-tick 16v16 QA Fuzz PASSED: avg=${avgTickMs.toFixed(3)}ms/tick, total=${totalMs.toFixed(1)}ms, 0 NaN/Inf.`);
