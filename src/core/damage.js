export const DAMAGE_STATES = Object.freeze({
  OK: "ok",
  DAMAGED: "damaged",
  DESTROYED: "destroyed"
});

/**
 * Anayasa §2.1 Kritik Kurtarma (Recovery) Sonlu Durum Makinesi (FSM) durumları.
 */
export const RECOVERY_STATES = Object.freeze({
  OPERATIONAL: "OPERATIONAL",
  CRITICAL_DISABLED: "CRITICAL_DISABLED",
  RECOVERY_IN_PROGRESS: "RECOVERY_IN_PROGRESS",
  RECOVERED_DEGRADED: "RECOVERED_DEGRADED",
  DESTROYED: "DESTROYED"
});

export const RECOVERY_LIMITS = Object.freeze({
  CRITICAL_WINDOW_SECONDS: 25.0,
  ALLY_ASSIST_SECONDS: 12.0,
  SOLO_RECOVERY_SECONDS: 30.0,
  DEGRADED_SPEED_CAP: 0.70,
  DEGRADED_RELOAD_PENALTY: 1.35
});

export function applyModuleDamage(vehicle, hitLocation, spallFraction) {
  if (!Object.hasOwn(vehicle.modules, hitLocation)) return null;
  const module = vehicle.modules[hitLocation];

  const damage = Math.max(0, spallFraction * module.maxHealth);
  module.health = Math.max(0, module.health - damage);
  module.state = module.health <= 0
    ? DAMAGE_STATES.DESTROYED
    : module.health < module.maxHealth
      ? DAMAGE_STATES.DAMAGED
      : DAMAGE_STATES.OK;

  return {
    module: hitLocation,
    damage,
    health: module.health,
    state: module.state
  };
}

/**
 * Modül başına bağımsız RNG çağrısı ile şarapnel hasarı uygular (AUDIT K3).
 */
export function applyPenetration(vehicle, hitLocation, spallFraction, rngFn) {
  if (typeof rngFn !== "function") {
    throw new TypeError("applyPenetration için bağımsız RNG fonksiyonu zorunludur");
  }
  const touched = [];
  const primary = applyModuleDamage(vehicle, hitLocation, spallFraction);
  if (primary) touched.push(primary);

  for (const name of Object.keys(vehicle.modules)) {
    if (name === hitLocation) continue;
    if (rngFn() < spallFraction * 0.35) {
      const secondary = applyModuleDamage(vehicle, name, spallFraction * 0.25);
      if (secondary) touched.push(secondary);
    }
  }
  return touched;
}

export function applyHighExplosiveSplash(vehicle, explosiveMassKg, distance, minArmor = 10) {
  const touched = [];
  if (!explosiveMassKg || explosiveMassKg <= 0) return touched;

  const falloff = Math.max(0, 1 - distance / Math.max(1.5, explosiveMassKg * 6));
  if (falloff <= 0) return touched;

  const armorMitigation = Math.min(1, 20 / Math.max(8, minArmor));
  const splashFraction = Math.min(0.65, explosiveMassKg * 0.45 * falloff * armorMitigation);
  if (splashFraction < 0.02) return touched;

  for (const name of Object.keys(vehicle.modules)) {
    const hit = applyModuleDamage(vehicle, name, splashFraction * 0.45);
    if (hit) touched.push(hit);
  }
  return touched;
}

export function isCriticalFailure(vehicle) {
  const m = vehicle.modules ?? {};
  const powerDisabled = m.engine?.state === DAMAGE_STATES.DESTROYED
    && m.transmission?.state === DAMAGE_STATES.DESTROYED;
  const turretLocked = m["turret-side"]?.state === DAMAGE_STATES.DESTROYED
    && (m.breech?.state === DAMAGE_STATES.DESTROYED || m["turret-front"]?.state === DAMAGE_STATES.DESTROYED);
  return powerDisabled || turretLocked;
}

export function isVehicleDestroyed(vehicle) {
  if (vehicle.recoveryState === RECOVERY_STATES.DESTROYED) return true;
  const m = vehicle.modules;
  if (!m) return false;
  if (m.crew?.state === DAMAGE_STATES.DESTROYED) return true;
  if (m.ammo?.state === DAMAGE_STATES.DESTROYED || m.ammo_rack?.state === DAMAGE_STATES.DESTROYED) return true;

  const crewRoles = ["crew_driver", "crew_gunner", "crew_commander", "crew_loader"].filter(r => Object.hasOwn(m, r));
  if (crewRoles.length > 0) {
    const aliveCrew = crewRoles.filter(r => m[r].state !== DAMAGE_STATES.DESTROYED).length;
    if (aliveCrew < 2) return true;
  }

  const destroyedCount = Object.values(m).filter(mod => mod.state === DAMAGE_STATES.DESTROYED).length;
  return destroyedCount >= 5;
}

/**
 * Kritik hasar sonrası Recovery FSM durum geçişini yürütür (Anayasa §2.1).
 */
export function evaluateCriticalTransition(vehicle) {
  if (isVehicleDestroyed(vehicle)) {
    vehicle.recoveryState = RECOVERY_STATES.DESTROYED;
    return vehicle.recoveryState;
  }

  if (!isCriticalFailure(vehicle)) {
    return vehicle.recoveryState ?? RECOVERY_STATES.OPERATIONAL;
  }

  const current = vehicle.recoveryState ?? RECOVERY_STATES.OPERATIONAL;
  if (current === RECOVERY_STATES.OPERATIONAL) {
    vehicle.recoveryState = RECOVERY_STATES.CRITICAL_DISABLED;
    vehicle.criticalWindowTimer = RECOVERY_LIMITS.CRITICAL_WINDOW_SECONDS;
  } else if (
    current === RECOVERY_STATES.RECOVERY_IN_PROGRESS
    || current === RECOVERY_STATES.RECOVERED_DEGRADED
  ) {
    // Yaşam başına 1 kurtarma sınırı: ikinci kritik vuruş doğrudan DESTROYED üretir
    vehicle.recoveryState = RECOVERY_STATES.DESTROYED;
  }
  return vehicle.recoveryState;
}

export function startRecovery(vehicle, allyAssisted = false) {
  if (vehicle.recoveryState !== RECOVERY_STATES.CRITICAL_DISABLED || vehicle.recoveryUsed) {
    return false;
  }
  vehicle.recoveryState = RECOVERY_STATES.RECOVERY_IN_PROGRESS;
  vehicle.recoveryDuration = allyAssisted
    ? RECOVERY_LIMITS.ALLY_ASSIST_SECONDS
    : RECOVERY_LIMITS.SOLO_RECOVERY_SECONDS;
  vehicle.recoveryElapsed = 0;
  vehicle.recoverySoloMode = !allyAssisted;
  return true;
}

export function stepRecoveryFSM(vehicle, dt) {
  const state = vehicle.recoveryState ?? RECOVERY_STATES.OPERATIONAL;
  if (state === RECOVERY_STATES.CRITICAL_DISABLED) {
    vehicle.criticalWindowTimer = (vehicle.criticalWindowTimer ?? RECOVERY_LIMITS.CRITICAL_WINDOW_SECONDS) - dt;
    if (vehicle.criticalWindowTimer <= 0) {
      vehicle.recoveryState = RECOVERY_STATES.DESTROYED;
      return "destroyed_timeout";
    }
  } else if (state === RECOVERY_STATES.RECOVERY_IN_PROGRESS) {
    vehicle.recoveryElapsed = (vehicle.recoveryElapsed ?? 0) + dt;
    if (vehicle.recoveryElapsed >= (vehicle.recoveryDuration ?? RECOVERY_LIMITS.SOLO_RECOVERY_SECONDS)) {
      vehicle.recoveryState = RECOVERY_STATES.RECOVERED_DEGRADED;
      vehicle.recoveryUsed = true;
      repairVehicleModules(vehicle, 0.45);
      return "recovered_degraded";
    }
  }
  return null;
}

export function getVehicleModifiers(vehicle) {
  const m = vehicle.modules ?? {};
  const state = vehicle.recoveryState ?? RECOVERY_STATES.OPERATIONAL;

  if (state === RECOVERY_STATES.CRITICAL_DISABLED || state === RECOVERY_STATES.RECOVERY_IN_PROGRESS) {
    return { speedFactor: 0, traverseFactor: 0, reloadFactor: 99, weaponsLocked: true, driveLocked: true };
  }

  let speedFactor = 1;
  let traverseFactor = 1;
  let reloadFactor = 1;

  if (m.engine?.state === DAMAGE_STATES.DESTROYED) speedFactor *= 0.15;
  else if (m.engine?.state === DAMAGE_STATES.DAMAGED) speedFactor *= 0.68;

  if (m.transmission?.state === DAMAGE_STATES.DESTROYED) speedFactor *= 0.4;
  else if (m.transmission?.state === DAMAGE_STATES.DAMAGED) speedFactor *= 0.78;

  if (m["turret-side"]?.state === DAMAGE_STATES.DESTROYED) traverseFactor *= 0.25;
  else if (m["turret-side"]?.state === DAMAGE_STATES.DAMAGED) traverseFactor *= 0.65;

  if (m["turret-front"]?.state === DAMAGE_STATES.DESTROYED || m.breech?.state === DAMAGE_STATES.DESTROYED) {
    reloadFactor *= 2.2;
  } else if (m["turret-front"]?.state === DAMAGE_STATES.DAMAGED || m.breech?.state === DAMAGE_STATES.DAMAGED) {
    reloadFactor *= 1.35;
  }

  if (m.crew?.state === DAMAGE_STATES.DAMAGED || m.crew_loader?.state === DAMAGE_STATES.DESTROYED) {
    reloadFactor *= 1.65;
  }

  if (m.crew_driver?.state === DAMAGE_STATES.DESTROYED) {
    speedFactor *= 0.45;
  }

  if (m.crew_gunner?.state === DAMAGE_STATES.DESTROYED) {
    traverseFactor *= 0.35;
  }

  const commanderDisabled = m.crew_commander?.state === DAMAGE_STATES.DESTROYED;

  if (state === RECOVERY_STATES.RECOVERED_DEGRADED) {
    speedFactor = Math.min(speedFactor, RECOVERY_LIMITS.DEGRADED_SPEED_CAP);
    reloadFactor = Math.max(reloadFactor, RECOVERY_LIMITS.DEGRADED_RELOAD_PENALTY);
  }

  return { speedFactor, traverseFactor, reloadFactor, commanderDisabled, weaponsLocked: false, driveLocked: false };
}

export function repairVehicleModules(vehicle, fraction = 0.35) {
  const repaired = [];
  for (const [name, module] of Object.entries(vehicle.modules ?? {})) {
    if (module.health < module.maxHealth) {
      module.health = Math.min(module.maxHealth, module.health + module.maxHealth * fraction);
      module.state = module.health >= module.maxHealth
        ? DAMAGE_STATES.OK
        : module.health > 0
          ? DAMAGE_STATES.DAMAGED
          : DAMAGE_STATES.DESTROYED;
      repaired.push({ module: name, health: module.health, state: module.state });
    }
  }
  return repaired;
}
