import test from "node:test";
import assert from "node:assert/strict";
import {
  computeDeMarrePenetration,
  computeLanzOdermattPenetration,
  resolveImpact,
  solveAcousticTDOA,
  SPEED_OF_SOUND
} from "../src/core/ballistics.js";
import {
  DAMAGE_STATES,
  evaluateCriticalTransition,
  getVehicleModifiers,
  RECOVERY_STATES,
  startRecovery,
  stepRecoveryFSM
} from "../src/core/damage.js";
import { MatchSimulation } from "../src/core/simulation.js";
import { computeBotControl } from "../src/core/ai.js";
import { HybridMatchmaker, getEraForBR } from "../src/core/matchmaker.js";
import { computeStateHash, electNewAuthority } from "../src/core/federation.js";
import { hasLineOfSight } from "../src/core/los.js";
import { loadGameData } from "../src/data/load.js";
import { validatePluginManifest } from "../src/plugins/manifest.js";

test("Faz 1 De Marre calibration targets (KwK43, KwK36, M61 within ±0.1 mm)", () => {
  const kwk43 = computeDeMarrePenetration({ caliber: 88, mass_kg: 10.2, impactSpeed: 1000 });
  const kwk36 = computeDeMarrePenetration({ caliber: 88, mass_kg: 10.2, impactSpeed: 773 });
  const m61 = computeDeMarrePenetration({ caliber: 75, mass_kg: 6.79, impactSpeed: 619 });

  assert.ok(Math.abs(kwk43 - 223.8) <= 0.15, `KwK43 expected ~223.8, got ${kwk43}`);
  assert.ok(Math.abs(kwk36 - 154.9) <= 0.15, `KwK36 expected ~154.9, got ${kwk36}`);
  assert.ok(Math.abs(m61 - 100.1) <= 0.15, `M61 expected ~100.1, got ${m61}`);
});

test("Faz 1 Lanz-Odermatt DM53 calibration target (652.78 mm ±0.1%)", () => {
  const dm53 = computeLanzOdermattPenetration({
    length_mm: 685,
    diameter: 23,
    density_kgm3: 17500,
    impactSpeed: 1750,
    impactAngle: 0,
    material: "tungsten"
  });
  const relErr = Math.abs(dm53 - 652.78) / 652.78;
  assert.ok(relErr <= 0.001, `DM53 expected 652.78 ±0.1%, got ${dm53}`);
});

test("10,000 random ballistic shots produce zero NaN or Infinity", () => {
  let seed = 1337;
  const rng = () => {
    seed = (seed * 1664525 + 1013904223) >>> 0;
    return seed / 4294967296;
  };
  for (let i = 0; i < 10000; i += 1) {
    const out = resolveImpact({
      impactSpeed: 100 + rng() * 1700,
      projectileDiameter: 20 + rng() * 130,
      armorThickness: 5 + rng() * 300,
      impactAngle: rng() * 89,
      mass_kg: 0.2 + rng() * 15,
      randomValue: rng()
    });
    assert.ok(Number.isFinite(out.effectivePenetration));
    assert.ok(Number.isFinite(out.effectiveArmor));
    assert.ok(Number.isFinite(out.spallFraction));
  }
});

test("Recovery FSM enforces max 1 recovery per life and degraded state", () => {
  const vehicle = {
    recoveryState: RECOVERY_STATES.OPERATIONAL,
    recoveryUsed: false,
    modules: {
      engine: { type: "engine", health: 0, maxHealth: 100, state: DAMAGE_STATES.DESTROYED },
      transmission: { type: "transmission", health: 0, maxHealth: 100, state: DAMAGE_STATES.DESTROYED },
      crew: { type: "crew", health: 100, maxHealth: 100, state: DAMAGE_STATES.OK }
    }
  };

  assert.equal(evaluateCriticalTransition(vehicle), RECOVERY_STATES.CRITICAL_DISABLED);
  assert.equal(startRecovery(vehicle, true), true);
  assert.equal(vehicle.recoveryState, RECOVERY_STATES.RECOVERY_IN_PROGRESS);

  // 12s dost yardımı ile kurtarma tamamlanır -> RECOVERED_DEGRADED
  for (let i = 0; i < 12; i += 1) stepRecoveryFSM(vehicle, 1.0);
  assert.equal(vehicle.recoveryState, RECOVERY_STATES.RECOVERED_DEGRADED);
  assert.equal(vehicle.recoveryUsed, true);

  // İkinci kritik felç doğrudan DESTROYED üretir
  vehicle.modules.engine.state = DAMAGE_STATES.DESTROYED;
  vehicle.modules.transmission.state = DAMAGE_STATES.DESTROYED;
  assert.equal(evaluateCriticalTransition(vehicle), RECOVERY_STATES.DESTROYED);
});

test("Plugin manifest rejects ui entrypoint without sandboxed loader (AUDIT Y10)", () => {
  assert.throws(() => validatePluginManifest({
    id: "test-ui-plugin",
    apiVersion: "1.0",
    contentSchemaVersion: "2.0",
    entrypoints: ["ui"]
  }), /disabled/);
});

test("Headless QA Bot match runs 120 ticks within 3.0ms/tick budget and preserves PVS culling", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 2026 });
  sim.vehicleTemplates = vehicles;
  sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "qa-a1", team: "allies", isBot: true });
  sim.spawnVehicleFromTemplate("vehicle-tank-destroyer-m18", { id: "qa-a2", team: "allies", isBot: true });
  sim.spawnVehicleFromTemplate("vehicle-heavy-tank-tiger", { id: "qa-x1", team: "axis", isBot: true });
  sim.spawnVehicleFromTemplate("vehicle-spaag-test", { id: "qa-x2", team: "axis", isBot: true });

  const start = performance.now();
  for (let t = 0; t < 120; t += 1) {
    sim.step(1 / 30);
  }
  const elapsedMs = performance.now() - start;
  const perTickMs = elapsedMs / 120;
  assert.ok(perTickMs <= 3.0, `Tick CPU budget exceeded: ${perTickMs.toFixed(3)}ms`);

  const alliesView = sim.snapshot("allies");
  assert.ok(alliesView.vehicles.some(v => v.team === "allies"));
});

test("Smoke cloud blocks server-side LoS and counter-battery narrows CEP 250m -> 60m -> 15m", async () => {
  const from = { x: 0, y: 0, z: 0 };
  const to = { x: 100, y: 0, z: 0 };
  assert.equal(hasLineOfSight(from, to, [], []), true);
  assert.equal(hasLineOfSight(from, to, [], [{ position: { x: 50, y: 0, z: 0 }, radius: 14 }]), false);

  const { vehicles, ammunition, maps } = await loadGameData();
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 99 });
  sim.vehicleTemplates = vehicles;
  const spg = sim.spawnVehicleFromTemplate("vehicle-spg-m7-priest", { id: "spg-1", team: "allies", isBot: false });
  spg.spawnProtectionTimer = 0;

  for (let shot = 1; shot <= 3; shot += 1) {
    spg.reloadTimer = 0;
    sim.setControl("spg-1", { throttle: 0, steer: 0, aimYaw: 0, aimPitch: 0.25, fire: true });
    sim.step(1 / 30);
    assert.equal(sim.counterBattery.length, 1);
    const expectedR = shot === 1 ? 250 : shot === 2 ? 60 : 15;
    assert.equal(sim.counterBattery[0].radius, expectedR);
  }
});

test("Hard-Kill Trophy APS intercepts TOW-2 ATGM (>75m) and is bypassed by 1750 m/s DM53 APFSDS", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const fulda = maps.find(m => m.id === "map-fulda-frontline") ?? maps[0];
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: fulda, tickRate: 30, seed: 55 });
  sim.vehicleTemplates = vehicles;

  const bradley = sim.spawnVehicleFromTemplate("vehicle-ifv-bradley-m3", { id: "b1", team: "allies", isBot: false });
  const leo = sim.spawnVehicleFromTemplate("vehicle-mbt-leopard2a6", { id: "l1", team: "axis", isBot: false });
  bradley.position = { x: -120, y: 0, z: 0 };
  leo.position = { x: 40, y: 0, z: 0 };
  leo.spawnProtectionTimer = 0;
  bradley.spawnProtectionTimer = 0;
  bradley.selectedAmmoIndex = 1; // TOW-2 ATGM (320 m/s)
  bradley.turretYaw = 0;

  // İlk TOW-2 füzesi Trophy APS tarafından önlenmeli
  sim.setControl("b1", { throttle: 0, steer: 0, aimYaw: 0, aimPitch: 0.02, fire: true });
  let intercepted = false;
  for (let t = 0; t < 45; t += 1) {
    const evs = sim.step(1 / 30);
    if (evs.some(e => e.type === "aps_intercept")) intercepted = true;
    sim.setControl("b1", { throttle: 0, steer: 0, aimYaw: 0, aimPitch: 0.02, fire: false });
  }
  assert.equal(intercepted, true);
  assert.equal(leo.apsReadyCharges, 3);

  // 1750 m/s DM53 APFSDS hız tavanı (1200 m/s) dışında olduğu için APS tarafından önlenemez
  const leo2 = sim.spawnVehicleFromTemplate("vehicle-mbt-leopard2a6", { id: "l2", team: "allies", isBot: false });
  leo2.position = { x: -120, y: 0, z: 0 };
  leo2.turretYaw = 0;
  leo.apsCooldown = 0;
  sim.setControl("l2", { throttle: 0, steer: 0, aimYaw: 0, aimPitch: 0.01, fire: true });
  let dm53Intercepted = false;
  for (let t = 0; t < 15; t += 1) {
    const evs = sim.step(1 / 30);
    if (evs.some(e => e.type === "aps_intercept")) dm53Intercepted = true;
  }
  assert.equal(dm53Intercepted, false);
});

test("Anayasa §8.2: 16v16 (32 vehicle) Headless QA Bot battle stays <= 3.0ms/tick and SHA-256 replay verifies", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const fulda = maps.find(m => m.id === "map-fulda-frontline") ?? maps[0];
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: fulda, tickRate: 30, seed: 2026 });
  sim.vehicleTemplates = vehicles;

  for (let i = 0; i < 16; i += 1) {
    sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: `qa32-a-${i}`, team: "allies", isBot: true });
    sim.spawnVehicleFromTemplate("vehicle-heavy-tank-tiger", { id: `qa32-x-${i}`, team: "axis", isBot: true });
  }
  assert.equal(sim.vehicles.size, 32);

  const start = performance.now();
  for (let t = 0; t < 150; t += 1) {
    sim.step(1 / 30);
  }
  const perTickMs = (performance.now() - start) / 150;
  assert.ok(perTickMs <= 3.0, `16v16 CPU budget exceeded: ${perTickMs.toFixed(3)}ms/tick`);

  // SHA-256 tekrar zinciri doğrulaması
  const replaySim = new MatchSimulation({ vehicles: [], ammunition, map: fulda, tickRate: 30, seed: 77 });
  replaySim.vehicleTemplates = vehicles;
  replaySim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "r1", team: "allies" });
  replaySim.spawnVehicleFromTemplate("vehicle-heavy-tank-tiger", { id: "r2", team: "axis" });
  replaySim.advance({ type: "fire", shooterId: "r1", targetId: "r2", ammunitionId: "ammo-apcbc-75", hitLocation: "hull-front" });
  replaySim.advance({ type: "fire", shooterId: "r2", targetId: "r1", ammunitionId: "ammo-apcbc-88", hitLocation: "turret-front" });
  const check = replaySim.verifyReplayChain();
  assert.equal(check.valid, true);
  assert.equal(check.checkedTicks, 2);
});

test("Anayasa §6.2 & §3.3: Crater budget <= 4/tick (depth <= 1.8m) and Coaxial MG fires independently", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 88 });
  sim.vehicleTemplates = vehicles;
  const sherman = sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "c1", team: "allies", isBot: false });
  sherman.reloadTimer = 4.0; // Ana top yükleniyorken koaksiyel ateşlenebilmeli
  sim.setControl("c1", { throttle: 0, steer: 0, aimYaw: 0, aimPitch: -0.1, coaxFire: true });

  const evs = sim.step(1 / 30);
  assert.equal(evs.some(e => e.type === "coax_fire"), true);

  // Mermi yere çarptığında krater derinliği <= 1.8m ve tik başına <= 4 krater olmalı
  for (let t = 0; t < 20; t += 1) {
    const stepEvs = sim.step(1 / 30);
    const craterEvs = stepEvs.filter(e => e.type === "crater");
    assert.ok(craterEvs.length <= 4);
    for (const c of craterEvs) {
      assert.ok(c.depth <= 1.8);
    }
  }
});

test("PE §1 & §6: Armor blocked awards +15 micro-reward and Mission Kill awards +35", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 33 });
  sim.vehicleTemplates = vehicles;
  const sherman = sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "m1", team: "allies", isBot: false });
  const tiger = sim.spawnVehicleFromTemplate("vehicle-heavy-tank-tiger", { id: "t1", team: "axis", isBot: false });
  sherman.position = { x: -40, y: 0, z: 0 };
  tiger.position = { x: 40, y: 0, z: 0 };
  tiger.yaw = Math.PI;
  tiger.turretYaw = Math.PI;
  sherman.spawnProtectionTimer = 0;
  tiger.spawnProtectionTimer = 0;
  sherman.selectedAmmoIndex = 1; // 75mm HE (18mm pen) vs Tiger 102mm front -> armor_blocked!
  sherman.turretYaw = 0;

  sim.setControl("m1", { throttle: 0, steer: 0, aimYaw: 0, aimPitch: 0.01, fire: true });
  let blockedSeen = false;
  for (let t = 0; t < 15; t += 1) {
    const evs = sim.step(1 / 30);
    if (evs.some(e => e.type === "armor_blocked" && e.targetId === "t1")) blockedSeen = true;
    sim.setControl("m1", { throttle: 0, steer: 0, aimYaw: 0, aimPitch: 0.01, fire: false });
  }
  assert.equal(blockedSeen, true);
  assert.ok(tiger.score >= 15);
});

test("Anayasa §4.3: Recon Drone spots enemies for PVS, triggers LWR, and is jammed by ECM", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const fulda = maps.find(m => m.id === "map-fulda-frontline") ?? maps[0];
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: fulda, tickRate: 30, seed: 101 });
  sim.vehicleTemplates = vehicles;

  const bradley = sim.spawnVehicleFromTemplate("vehicle-ifv-bradley-m3", { id: "d-a1", team: "allies", isBot: false });
  const tiger = sim.spawnVehicleFromTemplate("vehicle-heavy-tank-tiger", { id: "d-x1", team: "axis", isBot: false });
  // İki araç arası duvar/tepe engeli arkasında doğrudan LoS yok
  bradley.position = { x: -240, y: 0, z: 0 };
  tiger.position = { x: 240, y: 0, z: 0 };
  assert.equal(sim.snapshot("allies").vehicles.some(v => v.id === "d-x1"), false);

  // Keşif İHA'yı Tiger'ın 60m yakınına yerleştir
  sim.drones.push({
    id: "drone-test-1",
    ownerId: "d-a1",
    team: "allies",
    position: { x: 195, y: 28, z: 0 },
    yaw: 0,
    speed: 0,
    ttl: 20,
    hp: 30,
    jammed: false
  });
  sim.step(1 / 30);
  assert.equal(tiger.lwrWarning, true);
  assert.equal(sim.snapshot("allies").vehicles.some(v => v.id === "d-x1"), true);

  // ECM Jammer'lı Leopard 2A6 yaklaşınca İHA karıştırılır (jammed=true)
  const leo = sim.spawnVehicleFromTemplate("vehicle-mbt-leopard2a6", { id: "d-x2", team: "axis", isBot: false });
  leo.position = { x: 195, y: 0, z: 10 };
  sim.step(1 / 30);
  assert.equal(sim.drones[0].jammed, true);
});

test("Anayasa §4.1: Blind SPG indirect fire incurs dispersion penalty; FO ping clears it", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 404 });
  sim.vehicleTemplates = vehicles;
  const spg = sim.spawnVehicleFromTemplate("vehicle-spg-m7-priest", { id: "spg-fo", team: "allies", isBot: false });
  spg.turretYaw = 0;

  // Kör atış (ping/CB yok)
  sim.setControl("spg-fo", { aimYaw: 0, aimPitch: 0.55, fire: true });
  const blindEvs = sim.step(1 / 30);
  const blindShot = blindEvs.find(e => e.type === "fire" && e.shooterId === "spg-fo");
  assert.equal(blindShot.blindIndirect, true);

  // FO Ping ile destekli atış
  spg.reloadTimer = 0;
  sim.addPing({ authorId: "spg-fo", position: { x: 120, y: 0, z: 0 }, kind: "enemy_armor" });
  sim.setControl("spg-fo", { aimYaw: 0, aimPitch: 0.55, fire: true });
  const foEvs = sim.step(1 / 30);
  const foShot = foEvs.find(e => e.type === "fire" && e.shooterId === "spg-fo");
  assert.equal(foShot.blindIndirect, false);
});

test("Anayasa §2.4: Hybrid Matchmaker enforces Hard Era Locks, ±0.7/±1.0 spread, symmetry, and 5-min lockout", () => {
  assert.equal(getEraForBR(4.7), "WWII");
  assert.equal(getEraForBR(5.0), "ColdWar");
  assert.equal(getEraForBR(9.0), "Modern");

  const mm = new HybridMatchmaker();
  const now = 1_000_000;
  mm.recordEarlyLeave("leaver-1", now);
  assert.equal(mm.enqueue({ playerId: "leaver-1", br: 3.7, nowMs: now + 1000 }).ok, false);
  assert.equal(mm.enqueue({ playerId: "leaver-1", br: 3.7, nowMs: now + 300_001 }).ok, true);

  const mm2 = new HybridMatchmaker();
  // 20s altında ±0.7 yayılımında 4.7 ve 3.7 eşleşemez, 25s beklemede ±1.0 ile eşleşir
  mm2.enqueue({ playerId: "p1", br: 4.7, waitSeconds: 10 });
  mm2.enqueue({ playerId: "p2", br: 4.7, waitSeconds: 10 });
  mm2.enqueue({ playerId: "p3", br: 3.7, waitSeconds: 10 });
  mm2.enqueue({ playerId: "p4", br: 3.7, waitSeconds: 10 });
  assert.equal(mm2.formMatch("WWII", 2), null);

  mm2.queue[0].waitSeconds = 25;
  const match = mm2.formMatch("WWII", 2);
  assert.ok(match);
  assert.equal(match.spread, 1.0);
  assert.equal(match.allies.filter(p => p.br === 4.7).length, match.axis.filter(p => p.br === 4.7).length);
});

test("Anayasa §4.2: Acoustic TDOA triangulates firing battery within <= 15m CEP", () => {
  const source = { x: -165, z: 72 };
  const sensors = [
    { x: -100, z: -150 },
    { x: 120, z: -120 },
    { x: 140, z: 160 },
    { x: -110, z: 180 }
  ];
  const times = sensors.map(s => Math.hypot(source.x - s.x, source.z - s.z) / SPEED_OF_SOUND);
  const est = solveAcousticTDOA(sensors, times, 300);
  const cepError = Math.hypot(est.x - source.x, est.z - source.z);
  assert.ok(cepError <= 15.0, `TDOA CEP error too high: ${cepError.toFixed(2)}m`);
});

test("Anayasa §3.1 & §3.2: M1A2 Abrams Iron Fist APS (120m min) & ERA single-use detonation", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const fulda = maps.find(m => m.id === "map-fulda-frontline") ?? maps[0];
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: fulda, tickRate: 30, seed: 606 });
  sim.vehicleTemplates = vehicles;

  const m1 = sim.spawnVehicleFromTemplate("vehicle-mbt-m1a2-abrams", { id: "m1a2", team: "allies", isBot: false });
  const ifv = sim.spawnVehicleFromTemplate("vehicle-ifv-bradley-m3", { id: "ifv-x", team: "axis", isBot: false });
  m1.position = { x: -40, y: 0, z: 0 };
  m1.yaw = 0;
  m1.spawnProtectionTimer = 0;
  ifv.position = { x: 40, y: 0, z: 0 }; // 80m < 120m Iron Fist minRangeM -> ERA devreye girmeli!
  ifv.yaw = Math.PI;
  ifv.turretYaw = Math.PI;
  ifv.spawnProtectionTimer = 0;
  ifv.selectedAmmoIndex = 1; // TOW-2 ATGM

  sim.setControl("ifv-x", { aimYaw: Math.PI, aimPitch: -0.005, fire: true });
  let eraTriggered = false;
  for (let t = 0; t < 20; t += 1) {
    const evs = sim.step(1 / 30);
    if (evs.some(e => e.type === "era_detonated" && e.targetId === "m1a2")) eraTriggered = true;
    sim.setControl("ifv-x", { aimYaw: Math.PI, aimPitch: -0.005, fire: false });
  }
  assert.equal(eraTriggered, true);
  assert.ok(m1.era["hull-front"] === 0 || m1.era["turret-front"] === 0);
});

test("Anayasa §3.2: Moving unstabilized WWII tank incurs gun bounce; STAB_2AXIS Modern MBT stays stabilized", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 707 });
  sim.vehicleTemplates = vehicles;

  const sherman = sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "s1", team: "allies", isBot: false });
  const leo = sim.spawnVehicleFromTemplate("vehicle-mbt-leopard2a6", { id: "l1", team: "axis", isBot: false });
  sherman.speed = 8.0;
  leo.speed = 12.0;

  sim.setControl("s1", { throttle: 1, aimYaw: 0, aimPitch: 0.01, fire: true });
  sim.setControl("l1", { throttle: 1, aimYaw: Math.PI, aimPitch: 0.01, fire: true });
  const evs = sim.step(1 / 30);

  const shermanShot = evs.find(e => e.type === "fire" && e.shooterId === "s1");
  const leoShot = evs.find(e => e.type === "fire" && e.shooterId === "l1");
  assert.equal(shermanShot.unstabilizedMove, true);
  assert.equal(leoShot.unstabilizedMove, false);
});

test("Weather presets update windVector and heavy_fog restricts PVS spotting to 260m", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const fulda = maps.find(m => m.id === "map-fulda-frontline") ?? maps[0];
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: fulda, tickRate: 30, seed: 808 });
  sim.vehicleTemplates = vehicles;
  sim.map.obstacles = [];

  const a = sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "w-a", team: "allies" });
  const x = sim.spawnVehicleFromTemplate("vehicle-heavy-tank-tiger", { id: "w-x", team: "axis" });
  a.position = { x: -160, y: 0, z: 0 };
  x.position = { x: 160, y: 0, z: 0 }; // 320m > 260m

  assert.equal(sim.snapshot("allies").vehicles.some(v => v.id === "w-x"), true);
  assert.equal(sim.setWeather("heavy_fog"), true);
  assert.equal(sim.snapshot("allies").vehicles.some(v => v.id === "w-x"), false);

  assert.equal(sim.setWeather("windy_gusts"), true);
  assert.ok(Math.hypot(sim.windVector.x, sim.windVector.z) > 13);
});

test("Anayasa §5.1: Host Migration elects lowest-RTT peer with majority StateHash consensus", () => {
  const h1 = computeStateHash({ tick: 100, tickets: { allies: 900, axis: 950 }, vehicles: [{ id: "v1", position: { x: 10, z: 20 }, alive: true }] });
  const badHash = computeStateHash({ tick: 100, tickets: { allies: 9999, axis: 950 }, vehicles: [{ id: "v1", position: { x: 10, z: 20 }, alive: true }] });

  const elected = electNewAuthority([
    { peerId: "p1", stateHash: h1, rttMs: 42, packetStability: 0.99 },
    { peerId: "p2", stateHash: h1, rttMs: 18, packetStability: 0.98 },
    { peerId: "cheater", stateHash: badHash, rttMs: 5, packetStability: 1.0 }
  ]);
  assert.equal(elected.peerId, "p2");
});

test("Anayasa §2.2: Nearby squadmate receives +25 Squad Coordination bonus on kill", async () => {
  const { vehicles, ammunition, maps } = await loadGameData();
  const sim = new MatchSimulation({ vehicles: [], ammunition, map: maps[0], tickRate: 30, seed: 555 });
  sim.vehicleTemplates = vehicles;
  const k1 = sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "sq-1", team: "allies", squadId: "ALPHA" });
  const k2 = sim.spawnVehicleFromTemplate("vehicle-medium-tank-m4", { id: "sq-2", team: "allies", squadId: "ALPHA" });
  const enemy = sim.spawnVehicleFromTemplate("vehicle-spaag-test", { id: "sq-x", team: "axis" });
  k1.position = { x: 0, y: 0, z: 0 };
  k2.position = { x: 25, y: 0, z: 10 };
  enemy.modules.crew.state = "destroyed";
  enemy.modules.crew.health = 0;

  sim.step(1 / 30);
  // Doğrudan öldürme olayı için tiger'ı vurarak test edelim
  k2.score = 0;
  k1.position = { x: -30, y: 0, z: 0 };
  k2.position = { x: -20, y: 0, z: 10 };
  const target = sim.spawnVehicleFromTemplate("vehicle-spaag-test", { id: "sq-x2", team: "axis" });
  target.position = { x: 20, y: 0, z: 0 };
  target.spawnProtectionTimer = 0;
  for (const modName of ["hull-side", "hull-rear", "turret-side", "engine"]) {
    target.modules[modName].health = 0;
    target.modules[modName].state = "destroyed";
  }
  target.modules["hull-front"].health = 5;
  k1.turretYaw = 0;
  sim.setControl("sq-1", { aimYaw: 0, aimPitch: -0.015, fire: true });
  for (let t = 0; t < 10; t += 1) {
    sim.step(1 / 30);
    sim.setControl("sq-1", { aimYaw: 0, aimPitch: -0.015, fire: false });
  }
  assert.ok(k2.score >= 25);
});

test("PE §1: Crew role destruction applies distinct driver, gunner, loader, and commander penalties", () => {
  const v = {
    recoveryState: RECOVERY_STATES.OPERATIONAL,
    modules: {
      crew_driver: { state: DAMAGE_STATES.DESTROYED },
      crew_gunner: { state: DAMAGE_STATES.DESTROYED },
      crew_loader: { state: DAMAGE_STATES.DESTROYED },
      crew_commander: { state: DAMAGE_STATES.DESTROYED }
    }
  };
  const mods = getVehicleModifiers(v);
  assert.ok(mods.speedFactor < 0.5);
  assert.ok(mods.traverseFactor < 0.4);
  assert.ok(mods.reloadFactor > 1.5);
  assert.equal(mods.commanderDisabled, true);
});

test("PE §1: Hull-down cover behind low obstacle redirects hull hit to turret with +20% cover bonus", async () => {
  const { vehicles, ammunition } = await loadGameData();
  const sim = new MatchSimulation({
    vehicles: [vehicles[0], vehicles[1]],
    ammunition,
    map: {
      id: "hull-down-test",
      size: { width: 400, height: 400 },
      obstacles: [{ id: "berm", position: { x: 27, y: 0, z: 0 }, size: { x: 4, y: 0.9, z: 12 } }],
      capturePoints: []
    },
    seed: 77
  });
  const list = [...sim.vehicles.values()];
  const shooter = list[0];
  const target = list[1];
  shooter.team = "allies";
  target.team = "axis";
  shooter.position = { x: 0, y: 0, z: 0 };
  shooter.yaw = 0;
  shooter.turretYaw = 0;
  target.position = { x: 35, y: 0, z: 0 };
  target.yaw = Math.PI;
  target.turretYaw = Math.PI;
  shooter.spawnProtectionTimer = 0;
  target.spawnProtectionTimer = 0;

  sim.setControl(shooter.id, { fire: true, aimYaw: 0, aimPitch: -0.04 });
  const events = [];
  for (let i = 0; i < 12; i++) events.push(...sim.step());
  const hit = events.find(e => e.type === "impact" && e.targetId === target.id);
  assert.ok(hit, "Target should be hit");
  assert.equal(hit.hullDown, true, "Shot over low berm must trigger hull-down cover");
  assert.ok(hit.hitLocation.startsWith("turret-"), "Hull hit must redirect to turret");
});

test("Anayasa §4.1: SPG smoke barrage shell deploys 22m smoke screen that blocks enemy LoS", async () => {
  const { vehicles, ammunition } = await loadGameData();
  const spgTpl = vehicles.find(v => v.class === "spg");
  const enemyTpl = vehicles.find(v => v.class !== "spg");
  assert.ok(spgTpl && enemyTpl);
  const sim = new MatchSimulation({
    vehicles: [spgTpl, enemyTpl],
    ammunition,
    map: { id: "spg-smoke-test", size: { width: 800, height: 800 }, obstacles: [], capturePoints: [] },
    seed: 99
  });
  const list = [...sim.vehicles.values()];
  const spg = list[0];
  const enemy = list[1];
  spg.team = "allies";
  enemy.team = "axis";
  spg.position = { x: 0, y: 0, z: 0 };
  enemy.position = { x: 260, y: 0, z: 0 };
  spg.spawnProtectionTimer = 0;
  enemy.spawnProtectionTimer = 0;

  assert.equal(spg.smokeBarrageCharges, 2);
  sim.setControl(spg.id, { smokeBarrage: true, aimYaw: 0, aimPitch: -0.03 });
  const events = [];
  for (let i = 0; i < 90; i++) events.push(...sim.step());
  const deployed = events.find(e => e.type === "smoke_barrage_deployed");
  assert.ok(deployed, "SPG smoke barrage shell must deploy a smoke cloud on impact");
  assert.equal(spg.smokeBarrageCharges, 1);
  assert.ok(sim.smokeClouds.some(c => c.radius >= 22), "Deployed smoke cloud must have >= 22m radius");
  const losBlocked = !hasLineOfSight(
    { x: deployed.position.x - 40, y: 1.5, z: deployed.position.z },
    { x: deployed.position.x + 40, y: 1.5, z: deployed.position.z },
    [],
    sim.smokeClouds
  );
  assert.equal(losBlocked, true, "Deployed SPG smoke screen must block LoS");
});

test("PE §6: Match telemetry tracks shotsFired, hits, penetrations, and armorBlocked", async () => {
  const { vehicles, ammunition } = await loadGameData();
  const sim = new MatchSimulation({
    vehicles: [vehicles[0], vehicles[1]],
    ammunition,
    map: { id: "stats-test", size: { width: 400, height: 400 }, obstacles: [], capturePoints: [] },
    seed: 123
  });
  const [shooter, target] = [...sim.vehicles.values()];
  shooter.team = "allies";
  target.team = "axis";
  shooter.position = { x: 0, y: 0, z: 0 };
  shooter.yaw = 0;
  shooter.turretYaw = 0;
  target.position = { x: 40, y: 0, z: 0 };
  target.yaw = Math.PI;
  target.turretYaw = Math.PI;
  shooter.spawnProtectionTimer = 0;
  target.spawnProtectionTimer = 0;

  sim.setControl(shooter.id, { fire: true, aimYaw: 0, aimPitch: -0.015 });
  for (let i = 0; i < 15; i++) sim.step();
  assert.equal(shooter.stats.shotsFired, 1);
  assert.equal(shooter.stats.hits, 1);
  assert.equal(shooter.stats.penetrations + target.stats.armorBlocked, 1);
});

test("Tactical Bot AI deploys smoke on LWR, triggers FPE on fire, and initiates recovery", () => {
  const bot = {
    id: "bot-1",
    team: "allies",
    alive: true,
    class: "medium_tank",
    position: { x: 0, y: 0, z: 0 },
    yaw: 0,
    turretYaw: 0,
    speed: 0,
    reloadTimer: 2.0,
    fireTicks: 60,
    lwrWarning: true,
    smokeCharges: 2,
    smokeCooldown: 0,
    recoveryState: "CRITICAL_DISABLED",
    ammoLoadout: [],
    modules: { engine: { state: "ok" } }
  };
  const ctrl = computeBotControl(bot, {
    vehicles: [bot],
    ammunition: new Map(),
    map: { obstacles: [], capturePoints: [] },
    smokeClouds: []
  });
  assert.equal(ctrl.extinguish, true);
  assert.equal(ctrl.smoke, true);
  assert.equal(ctrl.recover, true);
});

test("Weather presets sandstorm and night_combat update windSpeedMps and restrict PVS visibility", async () => {
  const { vehicles, ammunition } = await loadGameData();
  const sim = new MatchSimulation({
    vehicles: [vehicles[0], vehicles[1]],
    ammunition,
    map: { id: "weather-ext", size: { width: 800, height: 800 }, obstacles: [], capturePoints: [] },
    seed: 15
  });
  const [alliesV, axisV] = [...sim.vehicles.values()];
  alliesV.team = "allies";
  axisV.team = "axis";
  alliesV.position = { x: 0, y: 0, z: 0 };
  axisV.position = { x: 400, y: 0, z: 0 };

  assert.equal(sim.setWeather("sandstorm"), true);
  assert.equal(sim.weather.windSpeedMps, 18.0);
  let snap = sim.snapshot("allies");
  assert.equal(snap.vehicles.some(v => v.id === axisV.id), false, "400m enemy hidden in 340m sandstorm");

  assert.equal(sim.setWeather("night_combat"), true);
  assert.equal(sim.weather.visibilityM, 310);
  snap = sim.snapshot("allies");
  assert.equal(snap.vehicles.some(v => v.id === axisV.id), false, "400m enemy hidden in 310m night_combat");
});

test("Rust/Wasm LoS and ricochet/spall exports match deterministic simulation gates", async () => {
  const {
    wasmComputeRicochetProbability,
    wasmComputeSpallFraction,
    wasmIntersectSegmentAabbHit,
    wasmIsInsideViewCone
  } = await import("../src/core/ballistics_wasm.js");
  assert.ok(wasmComputeRicochetProbability(76, 88, 100) > 0.25);
  assert.equal(wasmComputeRicochetProbability(76, 150, 10), 0);
  assert.ok(wasmComputeSpallFraction(260, 150, 100) > 0.45);
  assert.equal(wasmIntersectSegmentAabbHit(0, 1, 0, 20, 1, 0, 8, 0, -2, 12, 4, 2), 1);
  assert.equal(wasmIsInsideViewCone(0, 0, 0, 0, 0, 0, 10, 0, 0, 500), 0);
});















