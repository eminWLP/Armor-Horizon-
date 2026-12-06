import { GRAVITY } from "./ballistics.js";
import { hasLineOfSight } from "./los.js";

function normalizeAngle(rad) {
  while (rad > Math.PI) rad -= Math.PI * 2;
  while (rad < -Math.PI) rad += Math.PI * 2;
  return rad;
}

export function computeBotControl(bot, state) {
  if (!bot.alive) {
    return { throttle: 0, steer: 0, fire: false };
  }

  const obstacles = state.map?.obstacles ?? [];
  const smokeClouds = state.smokeClouds ?? [];
  const allVehicles = state.vehicles instanceof Map ? [...state.vehicles.values()] : state.vehicles;
  const enemies = allVehicles.filter(v => v.alive && v.team !== bot.team);

  // Find closest enemy and check LoS
  let bestTarget = null;
  let bestDist = Infinity;
  let hasLoS = false;

  for (const enemy of enemies) {
    const d = Math.hypot(enemy.position.x - bot.position.x, enemy.position.z - bot.position.z);
    const visible = hasLineOfSight(bot.position, enemy.position, obstacles, smokeClouds);
    const score = visible ? d * 0.55 : d;
    if (score < bestDist) {
      bestDist = score;
      bestTarget = enemy;
      hasLoS = visible;
    }
  }

  // Pick a tactical waypoint: nearest uncaptured or enemy capture point, or flank target
  const capturePoints = state.capturePoints ?? state.map?.capturePoints ?? [];
  let goal = { x: 0, z: 0 };
  const targetTeamSign = bot.team === "allies" ? 1 : -1;

  if (capturePoints.length > 0) {
    let bestCap = capturePoints[0];
    let bestCapScore = Infinity;
    for (const cp of capturePoints) {
      const owned = cp.owner === bot.team;
      const dist = Math.hypot(cp.position.x - bot.position.x, cp.position.z - bot.position.z);
      const s = owned ? dist + 140 : dist;
      if (s < bestCapScore) {
        bestCapScore = s;
        bestCap = cp;
      }
    }
    goal = bestCap.position;
  } else if (bestTarget) {
    goal = bestTarget.position;
  }

  // If we have LoS to an enemy within good engagement range, slow down or angle hull
  const actualDist = bestTarget
    ? Math.hypot(bestTarget.position.x - bot.position.x, bestTarget.position.z - bot.position.z)
    : Infinity;

  let throttle = 0.85;
  let steer = 0;

  if (hasLoS && actualDist < 95) {
    // Elmas Zırh Açısı (~35 derece) ve yakın mesafe geri çekilme
    throttle = actualDist < 45 ? -0.35 : 0.15;
    if (bestTarget && bot.class !== "spg") {
      const targetYaw = Math.atan2(bestTarget.position.z - bot.position.z, bestTarget.position.x - bot.position.x);
      const angleDiff = normalizeAngle((targetYaw + 0.6) - bot.yaw);
      steer = Math.max(-1, Math.min(1, angleDiff * 1.5));
    }
  } else {
    const toGoalYaw = Math.atan2(goal.z - bot.position.z, goal.x - bot.position.x);
    let diff = normalizeAngle(toGoalYaw - bot.yaw);

    // Simple obstacle avoidance feeler
    for (const obs of obstacles) {
      const ox = obs.position.x - bot.position.x;
      const oz = obs.position.z - bot.position.z;
      const od = Math.hypot(ox, oz);
      const safeR = Math.max(obs.size.x, obs.size.z) * 0.65 + 7;
      if (od < safeR) {
        const awayYaw = Math.atan2(-oz, -ox);
        diff = normalizeAngle(awayYaw - bot.yaw);
        break;
      }
    }

    steer = Math.max(-1, Math.min(1, diff * 1.8));
    if (Math.abs(diff) > 1.2) throttle = 0.35;
  }

  // Aim turret & compute ballistic lead + drop
  let aimYaw = bot.yaw;
  let aimPitch = 0.01;
  let fire = false;

  if (bestTarget) {
    const ammoId = bot.ammoLoadout?.[bot.selectedAmmoIndex ?? 0]?.ammunitionId;
    const ammo = state.ammunition.get(ammoId);
    const muzzleVel = ammo?.muzzleVelocity ?? 600;
    const flightTime = actualDist / Math.max(100, muzzleVel);

    // Lead moving target
    const targetVx = Math.cos(bestTarget.yaw) * (bestTarget.speed ?? 0);
    const targetVz = Math.sin(bestTarget.yaw) * (bestTarget.speed ?? 0);
    const leadX = bestTarget.position.x + targetVx * flightTime;
    const leadZ = bestTarget.position.z + targetVz * flightTime;

    const dx = leadX - bot.position.x;
    const dz = leadZ - bot.position.z;
    const leadDist = Math.hypot(dx, dz);

    aimYaw = Math.atan2(dz, dx);
    // Ballistic elevation compensation: sin(2*theta) = g*R / v^2 => theta ≈ 0.5 * g * R / v^2
    aimPitch = Math.min(0.35, (0.5 * GRAVITY * leadDist) / (muzzleVel * muzzleVel));

    const yawError = Math.abs(normalizeAngle(aimYaw - bot.turretYaw));
    if (hasLoS && yawError < 0.09 && actualDist < 320 && bot.reloadTimer <= 0) {
      fire = true;
    }
  } else {
    aimYaw = targetTeamSign > 0 ? 0 : Math.PI;
  }

  // Yangın söndürme, sis perdesi, kritik kurtarma ve eşeksenli baskı ateşi
  const extinguish = (bot.fireTicks ?? 0) > 0;
  const repair = !hasLoS && (bot.modules?.engine?.state === "destroyed" || bot.modules?.["turret-front"]?.state === "destroyed");
  const smoke = (bot.smokeCharges ?? 0) > 0
    && (bot.smokeCooldown ?? 0) <= 0
    && (Boolean(bot.lwrWarning) || (bot.fireTicks ?? 0) > 0 || (bot.modules?.engine?.state === "destroyed" && hasLoS));
  const recover = bot.recoveryState === "CRITICAL_DISABLED";
  const coaxFire = Boolean(bestTarget && hasLoS && actualDist < 120 && (bot.reloadTimer ?? 0) > 0.5);

  return {
    throttle,
    steer,
    aimYaw,
    aimPitch,
    fire,
    coaxFire,
    smoke,
    recover,
    extinguish,
    repair
  };
}
