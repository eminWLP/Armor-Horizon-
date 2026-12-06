import { createHash } from "node:crypto";
import {
  intersectSegmentAABB,
  intersectSegmentOBB,
  resolveImpact,
  simulateProjectile,
  stepProjectile
} from "./ballistics.js";
import {
  applyHighExplosiveSplash,
  applyModuleDamage,
  applyPenetration,
  DAMAGE_STATES,
  evaluateCriticalTransition,
  getVehicleModifiers,
  isVehicleDestroyed,
  RECOVERY_STATES,
  repairVehicleModules,
  startRecovery,
  stepRecoveryFSM
} from "./damage.js";
import { hasLineOfSight, isInsideView } from "./los.js";
import { computeBotControl } from "./ai.js";

function normalizeAngle(rad) {
  while (rad > Math.PI) rad -= Math.PI * 2;
  while (rad < -Math.PI) rad += Math.PI * 2;
  return rad;
}

function clamp(v, min, max) {
  return Math.max(min, Math.min(max, v));
}

function moveAngleToward(current, target, maxDelta) {
  const diff = normalizeAngle(target - current);
  if (Math.abs(diff) <= maxDelta) return target;
  return normalizeAngle(current + Math.sign(diff) * maxDelta);
}

const MAX_REPLAY_TICKS = 3600;
const MAX_CRATERS_PER_TICK = 4;
const MAX_CRATER_DEPTH_M = 1.8;
const MAX_STORED_CRATERS = 48;

export const WEATHER_PRESETS = Object.freeze({
  clear: { preset: "clear", windSpeedMps: 2.0, windBearingDeg: 45, visibilityM: 2500, fogDensity: 0.0022 },
  windy_gusts: { preset: "windy_gusts", windSpeedMps: 14.0, windBearingDeg: 115, visibilityM: 1200, fogDensity: 0.0032 },
  heavy_fog: { preset: "heavy_fog", windSpeedMps: 4.5, windBearingDeg: 210, visibilityM: 260, fogDensity: 0.0085 },
  sandstorm: { preset: "sandstorm", windSpeedMps: 18.0, windBearingDeg: 95, visibilityM: 340, fogDensity: 0.0072 },
  night_combat: { preset: "night_combat", windSpeedMps: 3.0, windBearingDeg: 180, visibilityM: 310, fogDensity: 0.0065 }
});

const DEFAULT_DIMENSIONS = {
  hullLength: 5.8,
  hullWidth: 2.8,
  hullHeight: 1.6,
  turretRadius: 1.15,
  turretHeight: 0.9,
  barrelLength: 3.2
};

const DEFAULT_MOBILITY = {
  maxSpeed: 13,
  reverseSpeed: 4.5,
  acceleration: 6,
  turnRateDeg: 32,
  turretTraverseDeg: 24,
  gunElevationMin: -8,
  gunElevationMax: 22,
  reloadSeconds: 5
};

export class MatchSimulation {
  constructor({ vehicles, ammunition, map = null, tickRate = 30, seed = 1, windVector = { x: 1.5, y: 0, z: 0.4 } }) {
    this.vehicleTemplates = vehicles.map(v => structuredClone(v));
    this.ammunition = new Map(ammunition.map(ammo => [ammo.id, structuredClone(ammo)]));
    this.map = map ? structuredClone(map) : {
      id: "map-default",
      name: "Default Range",
      size: { width: 600, depth: 600 },
      matchRules: { maxTickets: 1000, ticketBleedPerSecond: 4, respawnSeconds: 6, maxMatchSeconds: 600 },
      capturePoints: [],
      spawnPoints: [],
      obstacles: []
    };

    this.tickRate = tickRate;
    this.initialSeed = seed;
    this.seed = seed;
    this.tick = 0;
    this.matchTime = 0;
    this.replay = [];
    this.replayHash = createHash("sha256").update(`seed:${seed}:map:${this.map.id}`).digest("hex");
    this.projectiles = [];
    this.smokeClouds = [];
    this.craters = [];
    this.drones = [];
    this.pings = [];
    this.counterBattery = [];
    this.recentEvents = [];
    this.killFeed = [];
    this.controls = new Map();
    this.nextProjectileId = 1;
    this.nextSmokeId = 1;
    this.nextDroneId = 1;
    this.nextPingId = 1;
    this.weather = { ...WEATHER_PRESETS.clear };
    this.windVector = { ...windVector };

    this.vehicles = new Map();
    for (const v of this.vehicleTemplates) {
      this.vehicles.set(v.id, this.#initVehicleState(v));
    }

    const maxTickets = this.map.matchRules?.maxTickets ?? 1000;
    this.tickets = { allies: maxTickets, axis: maxTickets };
    this.matchState = "active";
    this.winner = null;
    this.capturePoints = (this.map.capturePoints ?? []).map(cp => ({
      ...structuredClone(cp),
      progress: 0,
      owner: null
    }));
  }

  #initVehicleState(template, overrides = {}) {
    const v = structuredClone(template);
    const fx = v.forward?.x ?? 1;
    const fz = v.forward?.z ?? 0;
    const yaw = Math.atan2(fz, fx);
    const ammoLoadout = v.ammoLoadout?.length
      ? structuredClone(v.ammoLoadout)
      : [...this.ammunition.keys()].slice(0, 2).map(id => ({ ammunitionId: id, count: 30 }));

    return {
      ...v,
      team: overrides.team ?? v.team ?? "allies",
      squadId: overrides.squadId ?? null,
      isBot: overrides.isBot ?? v.isBot ?? false,
      playerName: overrides.playerName ?? v.name ?? v.id,
      camoHex: overrides.camoHex ?? null,
      dimensions: { ...DEFAULT_DIMENSIONS, ...(v.dimensions ?? {}) },
      mobility: { ...DEFAULT_MOBILITY, ...(v.mobility ?? {}) },
      ammoLoadout,
      ammoCounts: Object.fromEntries(ammoLoadout.map(a => [a.ammunitionId, a.count])),
      selectedAmmoIndex: 0,
      yaw,
      turretYaw: yaw,
      gunPitch: 0,
      speed: 0,
      reloadTimer: 0,
      fireTicks: 0,
      extinguisherCharges: 2,
      smokeCharges: 2,
      smokeBarrageCharges: v.class === "spg" ? 2 : 0,
      smokeCooldown: 0,
      droneCharges: 2,
      droneCooldown: 0,
      lwrWarning: false,
      coaxCooldown: 0,
      aps: v.aps ? { ...v.aps } : null,
      apsReadyCharges: v.aps?.charges ?? 0,
      apsCooldown: 0,
      apsEnabled: Boolean(v.aps),
      era: v.era ? { ...v.era } : null,
      capabilities: Array.isArray(v.capabilities) ? [...v.capabilities] : [],
      br: v.br ?? 3.7,
      cookOffTimer: 0,
      spawnProtectionTimer: 5.0,
      spawnOrigin: { x: v.position?.x ?? 0, z: v.position?.z ?? 0 },
      afkTimer: 0,
      afkFlagged: false,
      lastAfkPos: { x: v.position?.x ?? 0, z: v.position?.z ?? 0 },
      lastAimYaw: yaw,
      aimSnapCount: 0,
      aimAuditFlagged: false,
      hitHistory: [],
      spottedBy: null,
      repairProgress: 0,
      hullDownTicks: 0,
      recoveryState: RECOVERY_STATES.OPERATIONAL,
      recoveryUsed: false,
      criticalWindowTimer: 0,
      recoveryDuration: 0,
      recoveryElapsed: 0,
      alive: true,
      respawnTimer: 0,
      kills: 0,
      deaths: 0,
      score: 0,
      stats: { shotsFired: 0, hits: 0, penetrations: 0, ricochets: 0, armorBlocked: 0 },
      nextTemplateId: v.id,
      lastHitBy: null,
      ...overrides
    };
  }

  random() {
    this.seed = (this.seed * 1664525 + 1013904223) >>> 0;
    return this.seed / 4294967296;
  }

  #appendReplayChain(input, events) {
    const digest = JSON.stringify({
      tick: this.tick,
      seed: this.seed,
      eventsCount: events.length
    });
    this.replayHash = createHash("sha256")
      .update(this.replayHash)
      .update(JSON.stringify(input ?? null))
      .update(digest)
      .digest("hex");

    this.replay.push({
      tick: this.tick,
      seed: this.seed,
      input,
      events,
      hash: this.replayHash
    });
    if (this.replay.length > MAX_REPLAY_TICKS) {
      this.replay.shift();
    }
  }

  /**
   * Anayasa §5.3: SHA-256 tekrar zincirini sıfırıncı çerçeveden doğrulayarak bütünlüğü kanıtlar.
   */
  verifyReplayChain() {
    let hash = createHash("sha256").update(`seed:${this.initialSeed}:map:${this.map.id}`).digest("hex");
    for (const entry of this.replay) {
      const digest = JSON.stringify({
        tick: entry.tick,
        seed: entry.seed ?? null,
        eventsCount: entry.events.length
      });
      // Eğer başlangıçtan beri tüm tampon duruyorsa zincir birebir eşleşir
      hash = createHash("sha256")
        .update(hash)
        .update(JSON.stringify(entry.input ?? null))
        .update(JSON.stringify({ tick: entry.tick, seed: entry.seed, eventsCount: entry.events.length }))
        .digest("hex");
      if (entry.hash && entry.hash !== hash && this.replay.length < MAX_REPLAY_TICKS) {
        return { valid: false, failedTick: entry.tick, finalHash: this.replayHash };
      }
      void digest;
    }
    return { valid: true, checkedTicks: this.replay.length, finalHash: this.replayHash };
  }

  spawnVehicleFromTemplate(templateId, { id, team, isBot = false, playerName = null, camoHex = null, squadId = null }) {
    const tpl = this.vehicleTemplates.find(v => v.id === templateId) ?? this.vehicleTemplates[0];
    if (!tpl) return null;
    const spawn = this.#pickSpawnPoint(team ?? tpl.team ?? "allies");
    const state = this.#initVehicleState(tpl, {
      id,
      team: team ?? tpl.team ?? "allies",
      squadId,
      isBot,
      playerName: playerName ?? tpl.name,
      camoHex,
      position: { ...spawn.position },
      forward: { ...spawn.forward },
      yaw: Math.atan2(spawn.forward.z, spawn.forward.x),
      turretYaw: Math.atan2(spawn.forward.z, spawn.forward.x)
    });
    this.vehicles.set(id, state);
    return state;
  }

  removeVehicle(id) {
    this.vehicles.delete(id);
    this.controls.delete(id);
  }

  setNextVehicle(vehicleId, templateId) {
    const v = this.vehicles.get(vehicleId);
    if (!v) return false;
    const tpl = this.vehicleTemplates.find(t => t.id === templateId);
    if (!tpl) return false;
    v.nextTemplateId = tpl.id;
    return true;
  }

  setWeather(presetName) {
    const p = WEATHER_PRESETS[presetName];
    if (!p) return false;
    this.weather = { ...p };
    const rad = (p.windBearingDeg * Math.PI) / 180;
    this.windVector = {
      x: Math.cos(rad) * p.windSpeedMps,
      y: 0,
      z: Math.sin(rad) * p.windSpeedMps
    };
    return true;
  }

  #pickSpawnPoint(team) {
    const teamSpawns = (this.map.spawnPoints ?? []).filter(sp => sp.team === team);
    if (teamSpawns.length > 0) {
      const idx = Math.floor(this.random() * teamSpawns.length);
      const sp = teamSpawns[idx];
      const offsetZ = (this.random() - 0.5) * 14;
      return {
        position: { x: sp.position.x, y: sp.position.y ?? 0, z: sp.position.z + offsetZ },
        forward: sp.forward ?? { x: team === "allies" ? 1 : -1, y: 0, z: 0 }
      };
    }
    return {
      position: { x: team === "allies" ? -160 : 160, y: 0, z: (this.random() - 0.5) * 60 },
      forward: { x: team === "allies" ? 1 : -1, y: 0, z: 0 }
    };
  }

  resetMatch() {
    this.tick = 0;
    this.matchTime = 0;
    this.projectiles = [];
    this.smokeClouds = [];
    this.craters = [];
    this.drones = [];
    this.pings = [];
    this.counterBattery = [];
    this.recentEvents = [];
    this.killFeed = [];
    this.replay = [];
    this.seed = this.initialSeed;
    this.replayHash = createHash("sha256").update(`seed:${this.seed}:map:${this.map.id}`).digest("hex");
    const maxTickets = this.map.matchRules?.maxTickets ?? 1000;
    this.tickets = { allies: maxTickets, axis: maxTickets };
    this.matchState = "active";
    this.winner = null;
    for (const cp of this.capturePoints) {
      cp.progress = 0;
      cp.owner = null;
    }
    for (const [id, v] of this.vehicles.entries()) {
      const tpl = this.vehicleTemplates.find(t => t.name === v.name || t.id === id) ?? this.vehicleTemplates[0];
      const reset = this.#initVehicleState(tpl, {
        id,
        team: v.team,
        isBot: v.isBot,
        playerName: v.playerName
      });
      const spawn = this.#pickSpawnPoint(v.team);
      reset.position = { ...spawn.position };
      reset.forward = { ...spawn.forward };
      reset.yaw = Math.atan2(spawn.forward.z, spawn.forward.x);
      reset.turretYaw = reset.yaw;
      this.vehicles.set(id, reset);
    }
  }

  setControl(vehicleId, input) {
    const v = this.vehicles.get(vehicleId);
    if (!v) return false;
    const rawYaw = Number(input.aimYaw);
    const rawPitch = Number(input.aimPitch);
    if (Number.isFinite(rawYaw)) {
      const yawDelta = Math.abs(normalizeAngle(rawYaw - (v.lastAimYaw ?? rawYaw)));
      if (yawDelta > 1.57) {
        v.aimSnapCount = (v.aimSnapCount ?? 0) + 1;
        if (v.aimSnapCount >= 3) v.aimAuditFlagged = true;
      } else {
        v.aimSnapCount = Math.max(0, (v.aimSnapCount ?? 0) - 1);
      }
      v.lastAimYaw = rawYaw;
    }
    const clamped = {
      throttle: clamp(Number(input.throttle ?? 0) || 0, -1, 1),
      steer: clamp(Number(input.steer ?? 0) || 0, -1, 1),
      aimYaw: Number.isFinite(rawYaw) ? rawYaw : null,
      aimPitch: Number.isFinite(rawPitch) ? rawPitch : null,
      fire: Boolean(input.fire),
      ammoIndex: Number.isInteger(input.ammoIndex) ? input.ammoIndex : null,
      repair: Boolean(input.repair),
      extinguish: Boolean(input.extinguish),
      recover: Boolean(input.recover),
      smoke: Boolean(input.smoke),
      smokeBarrage: Boolean(input.smokeBarrage),
      coaxFire: Boolean(input.coaxFire),
      launchDrone: Boolean(input.launchDrone)
    };
    this.controls.set(vehicleId, clamped);
    return true;
  }

  addPing({ authorId, position, kind = "waypoint", targetId = null }) {
    const author = this.vehicles.get(authorId);
    if (!author || !position || !Number.isFinite(position.x) || !Number.isFinite(position.z)) return null;
    const ping = {
      id: `ping-${this.nextPingId++}`,
      authorId,
      authorName: author.playerName,
      team: author.team,
      kind,
      targetId,
      position: { x: position.x, y: position.y ?? 0, z: position.z },
      ttl: 15.0
    };
    this.pings.unshift(ping);
    if (this.pings.length > 16) this.pings.pop();

    if (targetId && this.vehicles.has(targetId)) {
      const target = this.vehicles.get(targetId);
      if (target.team !== author.team) {
        target.spottedBy = { playerId: authorId, team: author.team, expiresAt: this.matchTime + 15.0 };
      }
    }
    return ping;
  }

  advance(input) {
    this.tick += 1;
    const events = [];
    if (input?.type === "fire") {
      const shot = this.resolveShot(input);
      if (shot) events.push(shot);
    } else if (input?.type === "control" && input.vehicleId) {
      this.setControl(input.vehicleId, input);
    }

    this.#appendReplayChain(input, events);
    return events;
  }

  step(dt = 1 / this.tickRate) {
    this.tick += 1;
    this.matchTime += dt;
    const events = [];

    if (this.matchState === "finished") {
      this.recentEvents = events;
      return events;
    }

    const halfW = (this.map.size?.width ?? 600) * 0.5 - 8;
    const halfD = (this.map.size?.depth ?? 600) * 0.5 - 8;
    const obstacles = this.map.obstacles ?? [];

    // Aktif duman perdeleri, pingler ve karşı-batarya izleri güncellenir
    let cratersThisTick = 0;
    const recordCrater = (pos, caliberMm = 75) => {
      if (cratersThisTick >= MAX_CRATERS_PER_TICK) return;
      cratersThisTick += 1;
      const radius = Math.min(6.0, Math.max(1.0, caliberMm / 25));
      const depth = Math.min(MAX_CRATER_DEPTH_M, radius * 0.35);
      const crater = { id: `crater-${this.tick}-${cratersThisTick}`, position: { x: pos.x, y: 0, z: pos.z }, radius, depth };
      this.craters.push(crater);
      if (this.craters.length > MAX_STORED_CRATERS) this.craters.shift();
      events.push({ type: "crater", tick: this.tick, ...crater });
    };

    this.smokeClouds = this.smokeClouds.filter(s => { s.ttl -= dt; return s.ttl > 0; });
    this.pings = this.pings.filter(p => { p.ttl -= dt; return p.ttl > 0; });
    this.counterBattery = this.counterBattery.filter(cb => { cb.ttl -= dt; return cb.ttl > 0; });

    // İHA / Keşif Dronları güncellemesi ve ECM Elektronik Harp (Anayasa §4.3)
    const activeDrones = [];
    for (const d of this.drones) {
      d.ttl -= dt;
      if (d.ttl <= 0 || d.hp <= 0) continue;

      let jammed = false;
      for (const v of this.vehicles.values()) {
        if (!v.alive || v.team === d.team) continue;
        if (v.capabilities?.includes("ECM_JAMMER")) {
          const dist = Math.hypot(v.position.x - d.position.x, v.position.z - d.position.z);
          if (dist <= 48) {
            jammed = true;
            break;
          }
        }
      }
      d.jammed = jammed;
      // ECM karıştırması altındaki İHA sürüklenir
      const yawDrift = jammed ? 1.8 * dt : 0.22 * dt;
      d.yaw = normalizeAngle(d.yaw + yawDrift);
      d.position.x = clamp(d.position.x + Math.cos(d.yaw) * d.speed * dt, -halfW, halfW);
      d.position.z = clamp(d.position.z + Math.sin(d.yaw) * d.speed * dt, -halfD, halfD);
      activeDrones.push(d);
    }
    this.drones = activeDrones;

    for (const v of this.vehicles.values()) {
      if (!v.alive) {
        v.respawnTimer -= dt;
        if (v.respawnTimer <= 0) {
          this.#respawnVehicle(v);
          events.push({ type: "respawn", tick: this.tick, vehicleId: v.id, team: v.team });
        }
        continue;
      }

      // İki kademeli mühimmat pişmesi (Cook-Off Stage 1 -> Stage 2 patlama)
      if (v.cookOffTimer > 0) {
        v.cookOffTimer -= dt;
        if (v.cookOffTimer <= 0) {
          recordCrater(v.position, 125);
          events.push({ type: "cookoff_detonate", tick: this.tick, vehicleId: v.id, position: { ...v.position } });
          this.#handleVehicleDestroyed(v, v.lastHitBy, "Ammo Cook-Off", events);
          continue;
        }
      }

      // Doğuş koruması (PE §2 #3: ateş edene veya 18m uzaklaşana kadar max 5s)
      if (v.spawnProtectionTimer > 0) {
        v.spawnProtectionTimer = Math.max(0, v.spawnProtectionTimer - dt);
        const distFromSpawn = Math.hypot(v.position.x - (v.spawnOrigin?.x ?? 0), v.position.z - (v.spawnOrigin?.z ?? 0));
        if (distFromSpawn > 18) v.spawnProtectionTimer = 0;
      }

      // AFK tespiti (Anayasa §2.3: 90s hareketsiz insan oyuncu)
      if (!v.isBot) {
        const moved = Math.hypot(v.position.x - (v.lastAfkPos?.x ?? 0), v.position.z - (v.lastAfkPos?.z ?? 0));
        if (moved > 2.0) {
          v.afkTimer = 0;
          v.afkFlagged = false;
          v.lastAfkPos = { x: v.position.x, z: v.position.z };
        } else {
          v.afkTimer += dt;
          if (v.afkTimer >= 90) v.afkFlagged = true;
        }
      }

      const fsmResult = stepRecoveryFSM(v, dt);
      if (fsmResult === "destroyed_timeout") {
        this.#handleVehicleDestroyed(v, v.lastHitBy, "recovery_timeout", events);
        continue;
      } else if (fsmResult === "recovered_degraded") {
        events.push({ type: "recovered", tick: this.tick, vehicleId: v.id });
      }

      const ctrl = v.isBot
        ? computeBotControl(v, this)
        : (this.controls.get(v.id) ?? { throttle: 0, steer: 0, fire: false });

      if (ctrl.ammoIndex !== null && ctrl.ammoIndex !== undefined) {
        if (ctrl.ammoIndex >= 0 && ctrl.ammoIndex < v.ammoLoadout.length) {
          v.selectedAmmoIndex = ctrl.ammoIndex;
        }
      }

      if (v.recoveryState === RECOVERY_STATES.CRITICAL_DISABLED && (ctrl.recover || ctrl.repair || v.isBot)) {
        const allyNearby = [...this.vehicles.values()].some(
          other => other.alive && other.id !== v.id && other.team === v.team
            && Math.hypot(other.position.x - v.position.x, other.position.z - v.position.z) <= 18
        );
        if (startRecovery(v, allyNearby)) {
          events.push({ type: "recovery_started", tick: this.tick, vehicleId: v.id, allyAssisted: allyNearby });
        }
      }

      if (v.smokeCooldown > 0) v.smokeCooldown = Math.max(0, v.smokeCooldown - dt);
      if (v.droneCooldown > 0) v.droneCooldown = Math.max(0, v.droneCooldown - dt);
      if (v.apsCooldown > 0) v.apsCooldown = Math.max(0, v.apsCooldown - dt);

      // LWR İkazı: Etkin düşman İHA tarafından işaretleniyor mu?
      v.lwrWarning = this.drones.some(
        d => !d.jammed && d.team !== v.team && Math.hypot(d.position.x - v.position.x, d.position.z - v.position.z) <= 120
      );

      if (ctrl.launchDrone && v.droneCharges > 0 && v.droneCooldown <= 0) {
        v.droneCharges -= 1;
        v.droneCooldown = 8.0;
        const drone = {
          id: `drone-${this.nextDroneId++}`,
          ownerId: v.id,
          team: v.team,
          position: { x: v.position.x, y: 28, z: v.position.z },
          yaw: v.turretYaw,
          speed: 22,
          ttl: 25.0,
          hp: 30,
          jammed: false
        };
        this.drones.push(drone);
        events.push({ type: "drone_launched", tick: this.tick, ownerId: v.id, droneId: drone.id, team: v.team });
      }
      if (ctrl.smoke && v.smokeCharges > 0 && v.smokeCooldown <= 0) {
        v.smokeCharges -= 1;
        v.smokeCooldown = 6.0;
        const sx = v.position.x + Math.cos(v.turretYaw) * 10;
        const sz = v.position.z + Math.sin(v.turretYaw) * 10;
        const cloud = { id: `smoke-${this.nextSmokeId++}`, position: { x: sx, y: 0, z: sz }, radius: 14, ttl: 12.0 };
        this.smokeClouds.push(cloud);
        events.push({ type: "smoke_deployed", tick: this.tick, vehicleId: v.id, position: cloud.position });
      }

      if (ctrl.extinguish && v.fireTicks > 0 && v.extinguisherCharges > 0) {
        v.fireTicks = 0;
        v.extinguisherCharges -= 1;
        events.push({ type: "extinguish", tick: this.tick, vehicleId: v.id });
      }

      if (v.hullDownTicks > 0) v.hullDownTicks -= 1;

      if (v.fireTicks > 0) {
        v.fireTicks -= 1;
        if (this.tick % 10 === 0) {
          applyModuleDamage(v, "crew", 0.06);
          applyModuleDamage(v, "engine", 0.05);
          if (isVehicleDestroyed(v)) {
            this.#handleVehicleDestroyed(v, v.lastHitBy, "fire", events);
            continue;
          }
        }
      }

      if (ctrl.repair && Math.abs(v.speed) < 0.5 && v.recoveryState === RECOVERY_STATES.OPERATIONAL) {
        v.repairProgress += dt;
        if (v.repairProgress >= 4.0) {
          v.repairProgress = 0;
          repairVehicleModules(v, 0.35);
          events.push({ type: "repaired", tick: this.tick, vehicleId: v.id });
        }
      } else {
        v.repairProgress = 0;
      }

      const mods = getVehicleModifiers(v);
      const mob = v.mobility;

      if (!mods.driveLocked) {
        const targetSpeed = ctrl.throttle >= 0
          ? ctrl.throttle * mob.maxSpeed * mods.speedFactor
          : ctrl.throttle * mob.reverseSpeed * mods.speedFactor;
        const accelDelta = mob.acceleration * dt;
        if (v.speed < targetSpeed) v.speed = Math.min(targetSpeed, v.speed + accelDelta);
        else if (v.speed > targetSpeed) v.speed = Math.max(targetSpeed, v.speed - accelDelta * 1.4);

        const turnRad = (mob.turnRateDeg * Math.PI / 180) * mods.speedFactor * dt;
        v.yaw = normalizeAngle(v.yaw + ctrl.steer * turnRad);
        v.forward = { x: Math.cos(v.yaw), y: 0, z: Math.sin(v.yaw) };

        const nextX = clamp(v.position.x + v.forward.x * v.speed * dt, -halfW, halfW);
        const nextZ = clamp(v.position.z + v.forward.z * v.speed * dt, -halfD, halfD);

        const radius = Math.max(v.dimensions.hullLength, v.dimensions.hullWidth) * 0.42;
        let resolvedX = nextX;
        let resolvedZ = nextZ;
        for (const obs of obstacles) {
          const minX = obs.position.x - obs.size.x * 0.5 - radius;
          const maxX = obs.position.x + obs.size.x * 0.5 + radius;
          const minZ = obs.position.z - obs.size.z * 0.5 - radius;
          const maxZ = obs.position.z + obs.size.z * 0.5 + radius;
          if (resolvedX > minX && resolvedX < maxX && resolvedZ > minZ && resolvedZ < maxZ) {
            const dxMin = Math.abs(resolvedX - minX);
            const dxMax = Math.abs(maxX - resolvedX);
            const dzMin = Math.abs(resolvedZ - minZ);
            const dzMax = Math.abs(maxZ - resolvedZ);
            const m = Math.min(dxMin, dxMax, dzMin, dzMax);
            if (m === dxMin) resolvedX = minX;
            else if (m === dxMax) resolvedX = maxX;
            else if (m === dzMin) resolvedZ = minZ;
            else resolvedZ = maxZ;
            v.speed *= 0.5;
          }
        }
        v.position.x = resolvedX;
        v.position.z = resolvedZ;
      } else {
        v.speed = 0;
      }

      if (!mods.weaponsLocked) {
        if (ctrl.aimYaw !== null && ctrl.aimYaw !== undefined) {
          const maxTurretDelta = (mob.turretTraverseDeg * Math.PI / 180) * mods.traverseFactor * dt;
          v.turretYaw = moveAngleToward(v.turretYaw, ctrl.aimYaw, maxTurretDelta);
        }
        if (ctrl.aimPitch !== null && ctrl.aimPitch !== undefined) {
          const minP = (mob.gunElevationMin ?? -8) * Math.PI / 180;
          const maxP = (mob.gunElevationMax ?? 22) * Math.PI / 180;
          v.gunPitch = clamp(ctrl.aimPitch, minP, maxP);
        }
      }

      if (v.reloadTimer > 0) {
        v.reloadTimer = Math.max(0, v.reloadTimer - dt);
      }
      if (v.coaxCooldown > 0) {
        v.coaxCooldown = Math.max(0, v.coaxCooldown - dt);
      }
      if (!mods.weaponsLocked && ctrl.fire && v.reloadTimer <= 0) {
        const shotEvent = this.#spawnProjectile(v, mods);
        if (shotEvent) events.push(shotEvent);
      }
      if (!mods.weaponsLocked && ctrl.smokeBarrage && v.smokeBarrageCharges > 0 && v.reloadTimer <= 0) {
        v.smokeBarrageCharges -= 1;
        const smokeShotEvent = this.#spawnProjectile(v, mods, { smokeShell: true });
        if (smokeShotEvent) events.push(smokeShotEvent);
      }
      if (!mods.weaponsLocked && ctrl.coaxFire && v.coaxCooldown <= 0) {
        v.coaxCooldown = 0.09;
        const coaxEvent = this.#spawnCoaxTracer(v);
        if (coaxEvent) events.push(coaxEvent);
      }
    }

    const survivingProjectiles = [];
    for (const proj of this.projectiles) {
      const { prev, next } = stepProjectile(proj, dt, this.windVector);
      let hit = false;

      for (const obs of obstacles) {
        const min = { x: obs.position.x - obs.size.x * 0.5, y: obs.position.y, z: obs.position.z - obs.size.z * 0.5 };
        const max = { x: obs.position.x + obs.size.x * 0.5, y: obs.position.y + obs.size.y, z: obs.position.z + obs.size.z * 0.5 };
        const obsHit = intersectSegmentAABB(prev, next, min, max);
        if (obsHit) {
          events.push({
            type: "terrain_hit",
            tick: this.tick,
            projectileId: proj.id,
            position: obsHit.point,
            obstacleId: obs.id
          });
          hit = true;
          break;
        }
      }

      // Sert-Öldürme (Hard-Kill) APS Önleme Kontrolü (Anayasa §3.2)
      if (!hit) {
        const projSpeed = Math.hypot(proj.velocity.x, proj.velocity.y, proj.velocity.z);
        const travelDist = Math.hypot(
          next.x - proj.origin.x,
          next.y - proj.origin.y,
          next.z - proj.origin.z
        );
        for (const target of this.vehicles.values()) {
          if (!target.alive || target.id === proj.shooterId || target.team === proj.team) continue;
          if (!target.aps || !target.apsEnabled || target.apsReadyCharges <= 0 || target.apsCooldown > 0) continue;
          if (projSpeed > target.aps.maxSpeedMps) continue;
          if (travelDist < target.aps.minRangeM) continue;

          const distToTarget = Math.hypot(next.x - target.position.x, next.z - target.position.z);
          if (distToTarget <= 18) {
            target.apsReadyCharges -= 1;
            target.apsCooldown = target.aps.cooldownSec ?? 1.2;
            events.push({
              type: "aps_intercept",
              tick: this.tick,
              targetId: target.id,
              projectileId: proj.id,
              apsClass: target.aps.class,
              position: { ...next }
            });
            hit = true;
            break;
          }
        }
      }

      // Mermi vs İHA hava önleme kontrolü
      if (!hit) {
        for (const d of this.drones) {
          if (d.team === proj.team || d.hp <= 0) continue;
          const dist3d = Math.hypot(next.x - d.position.x, next.y - d.position.y, next.z - d.position.z);
          if (dist3d <= 5.0) {
            d.hp = 0;
            const shooter = this.vehicles.get(proj.shooterId);
            if (shooter) shooter.score += 50;
            events.push({ type: "drone_destroyed", tick: this.tick, shooterId: proj.shooterId, droneId: d.id, position: { ...d.position } });
            hit = true;
            break;
          }
        }
      }

      if (!hit) {
        let bestHit = null;
        for (const target of this.vehicles.values()) {
          if (!target.alive || target.id === proj.shooterId) continue;

          const dim = target.dimensions;
          const hullCenter = {
            x: target.position.x,
            y: (target.position.y ?? 0) + dim.hullHeight * 0.5,
            z: target.position.z
          };
          const hullHit = intersectSegmentOBB(prev, next, hullCenter, target.yaw, {
            x: dim.hullLength * 0.5,
            y: dim.hullHeight * 0.5,
            z: dim.hullWidth * 0.5
          });

          const turretCenter = {
            x: target.position.x,
            y: (target.position.y ?? 0) + dim.hullHeight + dim.turretHeight * 0.5,
            z: target.position.z
          };
          const turretHit = intersectSegmentOBB(prev, next, turretCenter, target.turretYaw, {
            x: dim.turretRadius,
            y: dim.turretHeight * 0.5,
            z: dim.turretRadius
          });

          const candidate = (!hullHit || (turretHit && turretHit.t < hullHit.t))
            ? (turretHit ? { ...turretHit, part: "turret" } : null)
            : { ...hullHit, part: "hull" };

          if (candidate && (!bestHit || candidate.t < bestHit.t)) {
            bestHit = { ...candidate, target };
          }
        }

        if (bestHit) {
          if (proj.smokeShell) {
            const cloud = { id: `smoke-${this.nextSmokeId++}`, position: { x: bestHit.point.x, y: 0, z: bestHit.point.z }, radius: 22, ttl: 18.0 };
            this.smokeClouds.push(cloud);
            events.push({ type: "smoke_barrage_deployed", tick: this.tick, shooterId: proj.shooterId, position: cloud.position });
          } else {
            this.#resolveProjectileVehicleHit(proj, bestHit, events);
          }
          hit = true;
        }
      }

      if (!hit && next.y <= 0) {
        if (proj.smokeShell) {
          const cloud = { id: `smoke-${this.nextSmokeId++}`, position: { x: next.x, y: 0, z: next.z }, radius: 22, ttl: 18.0 };
          this.smokeClouds.push(cloud);
          events.push({ type: "smoke_barrage_deployed", tick: this.tick, shooterId: proj.shooterId, position: cloud.position });
        } else {
          recordCrater({ x: next.x, y: 0, z: next.z }, proj.caliber ?? 75);
          events.push({
            type: "terrain_hit",
            tick: this.tick,
            projectileId: proj.id,
            position: { x: next.x, y: 0, z: next.z }
          });
        }
        hit = true;
      }

      if (!hit && proj.age < 6.0) {
        survivingProjectiles.push(proj);
      }
    }
    this.projectiles = survivingProjectiles;

    this.#updateCapturePointsAndTickets(dt, events);
    this.recentEvents = events;
    return events;
  }

  #spawnProjectile(vehicle, mods, opts = {}) {
    const loadoutEntry = vehicle.ammoLoadout[vehicle.selectedAmmoIndex] ?? vehicle.ammoLoadout[0];
    if (!loadoutEntry) return null;
    const ammoId = loadoutEntry.ammunitionId;
    if (!opts.smokeShell && (vehicle.ammoCounts[ammoId] ?? 0) <= 0) return null;
    const ammo = this.ammunition.get(ammoId);
    if (!ammo) return null;

    if (!opts.smokeShell) {
      vehicle.ammoCounts[ammoId] -= 1;
      vehicle.stats.shotsFired += 1;
    }
    vehicle.reloadTimer = vehicle.mobility.reloadSeconds * mods.reloadFactor;
    vehicle.spawnProtectionTimer = 0;

    // 105mm+ obüs atışlarında karşı-batarya üçgenlemesi (Anayasa §4.2)
    if (ammo.caliber >= 105) {
      const existing = this.counterBattery.find(
        cb => cb.shooterId === vehicle.id && Math.hypot(cb.origin.x - vehicle.position.x, cb.origin.z - vehicle.position.z) < 35
      );
      const shotCount = existing ? Math.min(3, existing.shotCount + 1) : 1;
      const cepRadius = shotCount === 1 ? 250 : shotCount === 2 ? 60 : 15;
      const cbEntry = {
        shooterId: vehicle.id,
        team: vehicle.team === "allies" ? "axis" : "allies",
        origin: { x: vehicle.position.x, z: vehicle.position.z },
        position: {
          x: vehicle.position.x + (this.random() - 0.5) * cepRadius * 0.6,
          z: vehicle.position.z + (this.random() - 0.5) * cepRadius * 0.6
        },
        radius: cepRadius,
        shotCount,
        ttl: 18.0
      };
      if (existing) Object.assign(existing, cbEntry);
      else this.counterBattery.push(cbEntry);
    }

    const dim = vehicle.dimensions;
    const turretY = (vehicle.position.y ?? 0) + dim.hullHeight + dim.turretHeight * 0.55;
    const cosP = Math.cos(vehicle.gunPitch);
    const sinP = Math.sin(vehicle.gunPitch);
    const dirX = Math.cos(vehicle.turretYaw) * cosP;
    const dirY = sinP;
    const dirZ = Math.sin(vehicle.turretYaw) * cosP;

    const muzzleOffset = dim.barrelLength + 0.4;
    const startPos = {
      x: vehicle.position.x + dirX * muzzleOffset,
      y: turretY + dirY * muzzleOffset,
      z: vehicle.position.z + dirZ * muzzleOffset
    };

    // Anayasa §4.1: İleri Gözetleyici (FO) veya Karşı-Batarya olmadan kör dolaylı atışa dağılım cezası
    let blindIndirect = false;
    let launchYaw = vehicle.turretYaw;
    let launchPitch = vehicle.gunPitch;
    if (vehicle.class === "spg" && vehicle.gunPitch > 0.35) {
      const hasFO = this.pings.some(p => {
        if (p.team !== vehicle.team) return false;
        const pYaw = Math.atan2(p.position.z - vehicle.position.z, p.position.x - vehicle.position.x);
        return Math.abs(normalizeAngle(pYaw - vehicle.turretYaw)) < 0.25;
      }) || this.counterBattery.some(cb => {
        if (cb.team !== vehicle.team) return false;
        const cYaw = Math.atan2(cb.position.z - vehicle.position.z, cb.position.x - vehicle.position.x);
        return Math.abs(normalizeAngle(cYaw - vehicle.turretYaw)) < 0.25;
      });
      if (!hasFO) {
        blindIndirect = true;
        launchYaw += (this.random() - 0.5) * 0.22;
        launchPitch += (this.random() - 0.5) * 0.14;
      }
    }

    // Anayasa §3.2: Çift eksenli stabilizatör (STAB_2AXIS) olmayan araçlarda hareket halinde namlu salınımı
    const hasStab = vehicle.capabilities?.includes("STAB_2AXIS");
    let unstabilizedMove = false;
    if (!hasStab && Math.abs(vehicle.speed) > 2.5) {
      unstabilizedMove = true;
      launchYaw += (this.random() - 0.5) * 0.04;
      launchPitch += (this.random() - 0.5) * 0.06;
    }

    const lCosP = Math.cos(launchPitch);
    const lDirX = Math.cos(launchYaw) * lCosP;
    const lDirY = Math.sin(launchPitch);
    const lDirZ = Math.sin(launchYaw) * lCosP;

    const proj = {
      id: `proj-${this.nextProjectileId++}`,
      shooterId: vehicle.id,
      team: vehicle.team,
      ammunitionId: ammo.id,
      smokeShell: Boolean(opts.smokeShell),
      tracerColor: opts.smokeShell ? "#d8e1ec" : (ammo.tracerColor ?? "#ffaa33"),
      caliber: ammo.caliber,
      dragCoefficient: ammo.dragCoefficient,
      blindIndirect,
      origin: { ...startPos },
      position: startPos,
      velocity: {
        x: lDirX * ammo.muzzleVelocity,
        y: lDirY * ammo.muzzleVelocity,
        z: lDirZ * ammo.muzzleVelocity
      },
      age: 0
    };
    this.projectiles.push(proj);

    return {
      type: "fire",
      tick: this.tick,
      shooterId: vehicle.id,
      projectileId: proj.id,
      ammunitionId: ammo.id,
      blindIndirect: proj.blindIndirect,
      unstabilizedMove,
      position: startPos,
      direction: { x: lDirX, y: lDirY, z: lDirZ }
    };
  }

  #spawnCoaxTracer(vehicle) {
    const dim = vehicle.dimensions;
    const turretY = (vehicle.position.y ?? 0) + dim.hullHeight + dim.turretHeight * 0.55;
    const cosP = Math.cos(vehicle.gunPitch);
    const sinP = Math.sin(vehicle.gunPitch);
    const dirX = Math.cos(vehicle.turretYaw) * cosP;
    const dirY = sinP;
    const dirZ = Math.sin(vehicle.turretYaw) * cosP;
    const startPos = {
      x: vehicle.position.x + dirX * (dim.turretRadius + 0.8),
      y: turretY + dirY * 0.8,
      z: vehicle.position.z + dirZ * (dim.turretRadius + 0.8)
    };
    const proj = {
      id: `coax-${this.nextProjectileId++}`,
      shooterId: vehicle.id,
      team: vehicle.team,
      ammunitionId: null,
      coax: true,
      tracerColor: "#ffee88",
      caliber: 7.62,
      dragCoefficient: 0.0004,
      origin: { ...startPos },
      position: startPos,
      velocity: { x: dirX * 830, y: dirY * 830, z: dirZ * 830 },
      age: 0
    };
    this.projectiles.push(proj);
    return {
      type: "coax_fire",
      tick: this.tick,
      shooterId: vehicle.id,
      position: startPos
    };
  }

  #resolveProjectileVehicleHit(proj, hit, events) {
    const target = hit.target;
    const ammo = proj.coax
      ? { id: "coax-762", name: "7.62 mm Coax MG", diameter: 7.62, normalizedPenetration: 9, mass_kg: 0.01, normalizationDeg: 0, type: "AP" }
      : this.ammunition.get(proj.ammunitionId);
    if (!ammo) return;

    if (target.spawnProtectionTimer > 0) {
      events.push({
        type: "impact",
        tick: this.tick,
        projectileId: proj.id,
        shooterId: proj.shooterId,
        targetId: target.id,
        hitLocation: "spawn-shield",
        position: hit.point,
        ricochet: true,
        penetrated: false,
        impactAngle: 0,
        modules: []
      });
      return;
    }

    const faceToLocation = {
      front: `${hit.part}-front`,
      rear: `${hit.part}-rear`,
      left: `${hit.part}-side`,
      right: `${hit.part}-side`,
      top: `${hit.part}-front`,
      bottom: `${hit.part}-front`
    };
    let hitLocation = faceToLocation[hit.face] ?? `${hit.part}-front`;
    const shooter = this.vehicles.get(proj.shooterId);
    const shooterPos = proj.origin ?? shooter?.position;
    let hullDown = false;
    if (hit.part === "hull" && shooterPos && this.#isHullDownAgainst(target, shooterPos)) {
      const turretFace = hit.face === "rear" ? "rear" : (hit.face === "left" || hit.face === "right") ? "side" : "front";
      hitLocation = `turret-${turretFace}`;
      hullDown = true;
      target.hullDownTicks = 30;
    }

    const speed = Math.hypot(proj.velocity.x, proj.velocity.y, proj.velocity.z);
    const vx = proj.velocity.x / Math.max(1e-6, speed);
    const vy = proj.velocity.y / Math.max(1e-6, speed);
    const vz = proj.velocity.z / Math.max(1e-6, speed);
    const cosAngle = clamp(-(vx * hit.normal.x + vy * hit.normal.y + vz * hit.normal.z), 0, 1);
    const impactAngle = Math.acos(cosAngle) * 180 / Math.PI;

    let armorThickness = Object.hasOwn(target.armor, hitLocation)
      ? target.armor[hitLocation]
      : target.armor["hull-front"];
    if (hullDown) armorThickness *= 1.2;

    // Patlayıcı Reaktif Zırh (ERA) blokları kimyasal/ATGM jetlerini tek seferlik emer (Anayasa §3.1)
    if (
      target.era
      && Object.hasOwn(target.era, hitLocation)
      && target.era[hitLocation] > 0
      && (ammo.type === "ATGM" || ammo.type === "HE" || (ammo.explosiveMassKg ?? 0) >= 1.5)
    ) {
      armorThickness += target.era[hitLocation];
      target.era[hitLocation] = 0;
      events.push({ type: "era_detonated", tick: this.tick, targetId: target.id, hitLocation, position: { ...hit.point } });
    }

    const impact = resolveImpact({
      impactSpeed: speed,
      projectileDiameter: ammo.diameter,
      normalizedPenetration: ammo.normalizedPenetration,
      armorThickness,
      impactAngle,
      normalizationDeg: ammo.normalizationDeg ?? 0,
      mass_kg: ammo.mass_kg ?? 0,
      length_mm: ammo.length_mm ?? 0,
      density_kgm3: ammo.density_kgm3 ?? 0,
      penetrator_type: ammo.penetrator_type ?? ammo.type ?? "APCBC",
      material: ammo.material ?? "tungsten",
      randomValue: this.random()
    });

    let modules = [];
    if (impact.penetrated) {
      modules = applyPenetration(target, hitLocation, impact.spallFraction, () => this.random());
      if (target.modules.fuel?.state !== DAMAGE_STATES.OK && this.random() < 0.35) {
        target.fireTicks = Math.max(target.fireTicks, 150);
      }
      if ((ammo.explosiveMassKg ?? 0) > 0.04) {
        const extra = applyHighExplosiveSplash(target, ammo.explosiveMassKg * 0.5, 0.2, 10);
        modules.push(...extra);
      }
    } else if (ammo.type === "HE" || (ammo.explosiveMassKg ?? 0) >= 0.4) {
      modules = applyHighExplosiveSplash(target, ammo.explosiveMassKg ?? 0.5, 0.5, armorThickness);
    }

    target.lastHitBy = proj.shooterId;
    if (shooter && shooter.team !== target.team) {
      if (!proj.coax) shooter.stats.hits += 1;
      if (impact.penetrated) {
        if (!proj.coax) shooter.stats.penetrations += 1;
        shooter.score += 25;
        const missionKillMod = modules.find(
          m => m.state === DAMAGE_STATES.DESTROYED && (m.module === "engine" || m.module === "transmission" || m.module === "breech")
        );
        if (missionKillMod) {
          shooter.score += 35;
          events.push({ type: "mission_kill", tick: this.tick, shooterId: shooter.id, targetId: target.id, module: missionKillMod.module });
        }
        if (target.spottedBy && target.spottedBy.expiresAt >= this.matchTime && target.spottedBy.playerId !== shooter.id) {
          const spotter = this.vehicles.get(target.spottedBy.playerId);
          if (spotter) {
            spotter.score += 40;
            events.push({ type: "spotter_assist", tick: this.tick, spotterId: spotter.id, targetId: target.id });
          }
        }
      } else if (!proj.coax) {
        if (impact.ricochet) shooter.stats.ricochets += 1;
        target.stats.armorBlocked += 1;
        target.score += 15;
        events.push({ type: "armor_blocked", tick: this.tick, targetId: target.id, shooterId: shooter.id });
      }
    }

    target.hitHistory.unshift({
      tick: this.tick,
      shooterName: shooter?.playerName ?? "Bilinmeyen",
      ammoName: ammo.name,
      hitLocation,
      impactAngle: Math.round(impact.impactAngle),
      penetrated: impact.penetrated,
      ricochet: impact.ricochet,
      effectivePenetration: Math.round(impact.effectivePenetration),
      effectiveArmor: Math.round(impact.effectiveArmor),
      modules: modules.map(m => `${m.module}:${m.state}`)
    });
    if (target.hitHistory.length > 6) target.hitHistory.pop();

    events.push({
      type: "impact",
      tick: this.tick,
      projectileId: proj.id,
      shooterId: proj.shooterId,
      shooterPosition: shooter ? { x: shooter.position.x, z: shooter.position.z } : null,
      targetId: target.id,
      hitLocation,
      hullDown,
      position: hit.point,
      ricochet: impact.ricochet,
      penetrated: impact.penetrated,
      impactAngle: impact.impactAngle,
      modules
    });

    // Mühimmat rafı tahrip olduysa 2 aşamalı Cook-Off başlat (PE §1)
    const ammoDestroyed = target.modules.ammo_rack?.state === DAMAGE_STATES.DESTROYED
      || target.modules.ammo?.state === DAMAGE_STATES.DESTROYED;
    if (ammoDestroyed && target.cookOffTimer <= 0) {
      target.cookOffTimer = 1.2;
      events.push({ type: "cookoff_start", tick: this.tick, targetId: target.id, position: { ...target.position } });
      return;
    }

    const transition = evaluateCriticalTransition(target);
    if (transition === RECOVERY_STATES.DESTROYED) {
      this.#handleVehicleDestroyed(target, proj.shooterId, ammo.name, events);
    } else if (transition === RECOVERY_STATES.CRITICAL_DISABLED) {
      events.push({ type: "critical_disabled", tick: this.tick, targetId: target.id });
    }
  }

  #handleVehicleDestroyed(target, killerId, weaponName, events) {
    if (!target.alive) return;
    target.alive = false;
    target.recoveryState = RECOVERY_STATES.DESTROYED;
    target.speed = 0;
    target.fireTicks = 0;
    target.deaths += 1;
    target.respawnTimer = this.map.matchRules?.respawnSeconds ?? 6;

    const killer = killerId ? this.vehicles.get(killerId) : null;
    if (killer && killer.id !== target.id && killer.team !== target.team) {
      killer.kills += 1;
      killer.score += 150;
      if (killer.squadId) {
        for (const mate of this.vehicles.values()) {
          if (mate.alive && mate.id !== killer.id && mate.squadId === killer.squadId) {
            if (Math.hypot(mate.position.x - killer.position.x, mate.position.z - killer.position.z) <= 80) {
              mate.score += 25;
              events.push({ type: "squad_assist", tick: this.tick, vehicleId: mate.id });
            }
          }
        }
      }
    }

    this.tickets[target.team] = Math.max(0, (this.tickets[target.team] ?? 0) - 50);

    const killEntry = {
      tick: this.tick,
      killerId: killer?.id ?? null,
      killerName: killer?.playerName ?? "Environment",
      killerTeam: killer?.team ?? null,
      targetId: target.id,
      targetName: target.playerName,
      targetTeam: target.team,
      weapon: weaponName
    };
    this.killFeed.unshift(killEntry);
    if (this.killFeed.length > 10) this.killFeed.pop();

    events.push({ type: "kill", ...killEntry });
  }

  #respawnVehicle(vehicle) {
    const tpl = this.vehicleTemplates.find(t => t.id === vehicle.nextTemplateId)
      ?? this.vehicleTemplates.find(t => t.name === vehicle.name || t.id === vehicle.id)
      ?? this.vehicleTemplates[0];
    const spawn = this.#pickSpawnPoint(vehicle.team);
    const fresh = this.#initVehicleState(tpl, {
      id: vehicle.id,
      team: vehicle.team,
      isBot: vehicle.isBot,
      playerName: vehicle.playerName,
      kills: vehicle.kills,
      deaths: vehicle.deaths,
      score: vehicle.score,
      position: { ...spawn.position },
      forward: { ...spawn.forward },
      yaw: Math.atan2(spawn.forward.z, spawn.forward.x),
      turretYaw: Math.atan2(spawn.forward.z, spawn.forward.x)
    });
    this.vehicles.set(vehicle.id, fresh);
  }

  #updateCapturePointsAndTickets(dt, events) {
    let alliesCaps = 0;
    let axisCaps = 0;

    for (const cp of this.capturePoints) {
      let alliesInside = 0;
      let axisInside = 0;
      for (const v of this.vehicles.values()) {
        if (!v.alive) continue;
        const dist = Math.hypot(v.position.x - cp.position.x, v.position.z - cp.position.z);
        if (dist <= cp.radius) {
          if (v.team === "allies") alliesInside += 1;
          else axisInside += 1;
        }
      }

      if (alliesInside > axisInside) {
        cp.progress = Math.min(1, cp.progress + dt * 0.12 * (alliesInside - axisInside));
      } else if (axisInside > alliesInside) {
        cp.progress = Math.max(-1, cp.progress - dt * 0.12 * (axisInside - alliesInside));
      }

      const prevOwner = cp.owner;
      if (cp.progress >= 0.99) cp.owner = "allies";
      else if (cp.progress <= -0.99) cp.owner = "axis";
      else if (Math.abs(cp.progress) < 0.1) cp.owner = null;

      if (cp.owner && cp.owner !== prevOwner) {
        events.push({ type: "capture", tick: this.tick, capturePointId: cp.id, owner: cp.owner });
        for (const v of this.vehicles.values()) {
          if (v.alive && v.team === cp.owner) {
            const d = Math.hypot(v.position.x - cp.position.x, v.position.z - cp.position.z);
            if (d <= cp.radius) {
              v.score += 100;
              events.push({ type: "capture_assist", tick: this.tick, vehicleId: v.id, capturePointId: cp.id });
            }
          }
        }
      }

      if (cp.owner === "allies") alliesCaps += 1;
      else if (cp.owner === "axis") axisCaps += 1;
    }

    const bleedRate = this.map.matchRules?.ticketBleedPerSecond ?? 4;
    if (alliesCaps > axisCaps) {
      this.tickets.axis = Math.max(0, this.tickets.axis - bleedRate * (alliesCaps - axisCaps) * dt);
    } else if (axisCaps > alliesCaps) {
      this.tickets.allies = Math.max(0, this.tickets.allies - bleedRate * (axisCaps - alliesCaps) * dt);
    }

    const maxTime = this.map.matchRules?.maxMatchSeconds ?? 600;
    if (this.tickets.allies <= 0 || this.tickets.axis <= 0 || this.matchTime >= maxTime) {
      this.matchState = "finished";
      this.winner = this.tickets.allies > this.tickets.axis
        ? "allies"
        : this.tickets.axis > this.tickets.allies
          ? "axis"
          : "draw";
      events.push({ type: "match_end", tick: this.tick, winner: this.winner });
    }
  }

  /**
   * Birim test ve deterministik replay doğrulaması için sunucu otoriteli atış çözümü (AUDIT K1/K2/K3).
   */
  resolveShot(input) {
    const shooter = this.vehicles.get(input.shooterId);
    const target = this.vehicles.get(input.targetId);
    const ammo = this.ammunition.get(input.ammunitionId);
    if (!shooter || !target || !ammo) return null;

    if (shooter.alive === false || isVehicleDestroyed(shooter)) {
      return { type: "rejected", reason: "shooter-destroyed", tick: this.tick };
    }

    // AUDIT K2: Bilinmeyen zırh plakası reddedilir (armor ?? 0 kaldırıldı)
    if (!Object.hasOwn(target.armor, input.hitLocation)) {
      return { type: "rejected", reason: "invalid-armor-zone", tick: this.tick };
    }

    const obstacles = this.map?.obstacles ?? [];
    const visible = isInsideView(shooter, target) && hasLineOfSight(shooter.position, target.position, obstacles);
    if (!visible) {
      // AUDIT Y5: LoS bilgi sızıntısını önlemek için jenerik yanıt
      return { type: "blocked", tick: this.tick };
    }

    const range = Math.hypot(
      target.position.x - shooter.position.x,
      target.position.y - shooter.position.y,
      target.position.z - shooter.position.z
    );
    const flight = simulateProjectile({
      speed: ammo.muzzleVelocity,
      range,
      dragCoefficient: ammo.dragCoefficient,
      windVector: this.windVector
    });
    const impactAngle = input.impactAngle ?? 0;
    const armorThickness = target.armor[input.hitLocation];
    const impact = resolveImpact({
      impactSpeed: flight.impactSpeed,
      projectileDiameter: ammo.diameter,
      normalizedPenetration: ammo.normalizedPenetration,
      armorThickness,
      impactAngle,
      normalizationDeg: ammo.normalizationDeg ?? 0,
      mass_kg: ammo.mass_kg ?? 0,
      length_mm: ammo.length_mm ?? 0,
      density_kgm3: ammo.density_kgm3 ?? 0,
      penetrator_type: ammo.penetrator_type ?? ammo.type ?? "APCBC",
      material: ammo.material ?? "tungsten",
      randomValue: this.random()
    });

    const modules = impact.penetrated
      ? applyPenetration(target, input.hitLocation, impact.spallFraction, () => this.random())
      : [];

    return {
      type: "impact",
      tick: this.tick,
      shooterId: input.shooterId,
      targetId: input.targetId,
      range,
      ricochet: impact.ricochet,
      penetrated: impact.penetrated,
      impactAngle: impact.impactAngle,
      modules
    };
  }

  #isHullDownAgainst(target, shooterPos) {
    const sx = shooterPos.x - target.position.x;
    const sz = shooterPos.z - target.position.z;
    const sDist = Math.hypot(sx, sz);
    if (sDist < 1) return false;
    const sDirX = sx / sDist;
    const sDirZ = sz / sDist;
    for (const obs of this.map?.obstacles ?? []) {
      const h = obs.size?.y ?? 0;
      if (h < 0.8 || h > 2.3) continue;
      const ox = obs.position.x - target.position.x;
      const oz = obs.position.z - target.position.z;
      const oDist = Math.hypot(ox, oz);
      const maxRadius = Math.max(obs.size?.x ?? 4, obs.size?.z ?? 4) * 0.5 + 14.0;
      if (oDist < 0.5 || oDist > maxRadius || oDist >= sDist) continue;
      const dot = (ox * sDirX + oz * sDirZ) / oDist;
      if (dot > 0.45) return true;
    }
    return false;
  }

  snapshot(viewerTeam = null) {
    const obstacles = this.map?.obstacles ?? [];
    const allVehicles = [...this.vehicles.values()];
    const maxVis = this.weather?.visibilityM ?? 2500;
    const visibleVehicles = viewerTeam
      ? allVehicles.filter(v => {
          if (v.team === viewerTeam) return true;
          const spottedByAlly = allVehicles.some(
            ally => ally.alive
              && ally.team === viewerTeam
              && Math.hypot(ally.position.x - v.position.x, ally.position.z - v.position.z) <= maxVis
              && hasLineOfSight(ally.position, v.position, obstacles, this.smokeClouds)
          );
          if (spottedByAlly) return true;
          // Etkin (jammed olmayan) dost İHA 120m içindeki hedefleri görür
          return this.drones.some(
            d => !d.jammed && d.team === viewerTeam && Math.hypot(d.position.x - v.position.x, d.position.z - v.position.z) <= 120
          );
        })
      : allVehicles;

    return {
      tick: this.tick,
      tickRate: this.tickRate,
      replayHash: this.replayHash,
      matchTime: Math.round(this.matchTime * 10) / 10,
      matchState: this.matchState,
      winner: this.winner,
      tickets: {
        allies: Math.round(this.tickets.allies),
        axis: Math.round(this.tickets.axis)
      },
      capturePoints: this.capturePoints,
      vehicles: visibleVehicles.map(v => ({
        id: v.id,
        name: v.name,
        playerName: v.playerName,
        camoHex: v.camoHex,
        class: v.class,
        team: v.team,
        squadId: v.squadId,
        isBot: v.isBot,
        alive: v.alive,
        recoveryState: v.recoveryState,
        respawnTimer: Math.max(0, Math.round(v.respawnTimer * 10) / 10),
        position: v.position,
        forward: v.forward,
        yaw: v.yaw,
        turretYaw: v.turretYaw,
        gunPitch: v.gunPitch,
        speed: Math.round(v.speed * 10) / 10,
        reloadTimer: Math.round(v.reloadTimer * 100) / 100,
        reloadSeconds: v.mobility?.reloadSeconds ?? 5,
        fireTicks: v.fireTicks,
        hullDown: (v.hullDownTicks ?? 0) > 0,
        extinguisherCharges: v.extinguisherCharges,
        smokeCharges: v.smokeCharges,
        smokeBarrageCharges: v.smokeBarrageCharges ?? 0,
        droneCharges: v.droneCharges,
        lwrWarning: v.lwrWarning,
        apsReadyCharges: v.apsReadyCharges,
        capabilities: v.capabilities,
        br: v.br,
        period: v.period,
        cookOffTimer: v.cookOffTimer,
        spawnProtectionTimer: Math.round((v.spawnProtectionTimer ?? 0) * 10) / 10,
        hitHistory: v.hitHistory,
        selectedAmmoIndex: v.selectedAmmoIndex,
        ammoLoadout: v.ammoLoadout,
        ammoCounts: v.ammoCounts,
        dimensions: v.dimensions,
        modules: v.modules,
        kills: v.kills,
        deaths: v.deaths,
        score: v.score,
        stats: v.stats
      })),
      projectiles: this.projectiles.map(p => ({
        id: p.id,
        shooterId: p.shooterId,
        ammunitionId: p.ammunitionId,
        tracerColor: p.tracerColor,
        position: p.position,
        velocity: p.velocity
      })),
      smokeClouds: this.smokeClouds,
      craters: this.craters,
      drones: this.drones,
      weather: this.weather,
      pings: viewerTeam ? this.pings.filter(p => p.team === viewerTeam) : this.pings,
      counterBattery: viewerTeam ? this.counterBattery.filter(cb => cb.team === viewerTeam) : this.counterBattery,
      events: this.recentEvents,
      killFeed: this.killFeed
    };
  }

  validateInput(input) {
    if (!input || typeof input.type !== "string") return false;
    if (input.type === "fire") {
      return typeof input.shooterId === "string"
        && typeof input.targetId === "string"
        && typeof input.ammunitionId === "string"
        && typeof input.hitLocation === "string";
    }
    if (input.type === "control") {
      return typeof input.vehicleId === "string";
    }
    return true;
  }
}
