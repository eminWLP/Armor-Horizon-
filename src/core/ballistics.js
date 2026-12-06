import {
  wasmComputeDragFactor,
  wasmComputeRicochetProbability,
  wasmComputeSpallFraction,
  wasmDeMarrePenetration,
  wasmEstimateEffectivePenetration,
  wasmLanzOdermattPenetration,
  wasmSolveTdoa3
} from "./ballistics_wasm.js";

export const GRAVITY = 9.80665;
export const ARMOR_BREACH_K = 7.0;
export const MAX_ARMOR_EFFECTIVE_SCALE = 20.0;
export const DE_MARRE_K = 2000;
export const TARGET_STEEL_DENSITY = 7850;

/**
 * İkinci Dünya Savaşı tam kalibre ve APCR mermiler için Jacob De Marre deliş formülü (Anayasa §3.1).
 */
export function computeDeMarrePenetration({
  caliber,
  mass_kg,
  impactSpeed,
  K = DE_MARRE_K
}) {
  return wasmDeMarrePenetration(caliber, mass_kg, impactSpeed, K);
}

/**
 * Modern uzun çubuklu kinetik sabot (APFSDS) mühimmatlar için Lanz-Odermatt denklemi (Anayasa §3.1).
 */
export function computeLanzOdermattPenetration({
  length_mm,
  diameter,
  density_kgm3,
  impactSpeed,
  impactAngle = 0,
  material = "tungsten"
}) {
  const matCode = material === "du" ? 1 : material === "steel" ? 2 : 0;
  return wasmLanzOdermattPenetration(length_mm, diameter, density_kgm3, impactSpeed, impactAngle, matCode);
}

/**
 * Sürükleme ve yönlü bağıl rüzgâr hızı ile entegre edilmiş mermi uçuş simülasyonu (AUDIT Y2/Y3).
 */
export function simulateProjectile({
  speed,
  range,
  dragCoefficient = 0.00018,
  windVector = { x: 0, y: 0, z: 0 },
  direction = { x: 1, y: 0, z: 0 }
}) {
  const effectiveDrag = Math.max(0, dragCoefficient);
  const dirLen = Math.hypot(direction.x, direction.y, direction.z) || 1;
  const dx = direction.x / dirLen;
  const dy = direction.y / dirLen;
  const dz = direction.z / dirLen;

  let vx = dx * speed;
  let vy = dy * speed;
  let vz = dz * speed;
  let x = 0;
  let y = 0;
  let z = 0;
  let timeOfFlight = 0;

  const dt = 0.01;
  const maxSteps = 2000;
  for (let i = 0; i < maxSteps; i += 1) {
    const dist = Math.hypot(x, z);
    if (dist >= range) break;

    const relVx = vx - (windVector.x ?? 0);
    const relVy = vy - (windVector.y ?? 0);
    const relVz = vz - (windVector.z ?? 0);
    const relSpeed = Math.hypot(relVx, relVy, relVz);
    const dragFactor = Math.exp(-effectiveDrag * relSpeed * dt);

    vx = (windVector.x ?? 0) + relVx * dragFactor;
    vy = (windVector.y ?? 0) + relVy * dragFactor - GRAVITY * dt;
    vz = (windVector.z ?? 0) + relVz * dragFactor;

    x += vx * dt;
    y += vy * dt;
    z += vz * dt;
    timeOfFlight += dt;
  }

  const impactSpeed = Math.hypot(vx, vy, vz);
  const drop = Math.max(0, -y);
  return {
    impactSpeed,
    drop,
    timeOfFlight,
    retainedVelocityRatio: impactSpeed / Math.max(speed, 1)
  };
}

export function estimatePenetration({
  impactSpeed,
  projectileDiameter,
  normalizedPenetration = 0,
  impactAngle = 0,
  normalizationDeg = 0,
  mass_kg = 0,
  length_mm = 0,
  density_kgm3 = 0,
  penetrator_type = "APCBC",
  material = "tungsten"
}) {
  const rawAngle = Math.min(89, Math.max(0, impactAngle));
  const angle = Math.max(0, rawAngle - Math.max(0, normalizationDeg));
  const normalSpeed = impactSpeed * Math.cos(angle * Math.PI / 180);

  const penMode = (penetrator_type === "APFSDS" && length_mm > 0 && density_kgm3 > 0) ? 0 : mass_kg > 0 ? 1 : 2;
  const matCode = material === "du" ? 1 : material === "steel" ? 2 : 0;
  const effectivePenetration = wasmEstimateEffectivePenetration(
    penMode,
    impactSpeed,
    projectileDiameter,
    normalizedPenetration,
    angle,
    mass_kg,
    length_mm,
    density_kgm3,
    matCode
  );

  return {
    effectivePenetration,
    normalSpeed,
    effectiveAngle: angle,
    willPenetrate: effectivePenetration > 0
  };
}

export function resolveImpact({
  impactSpeed,
  projectileDiameter,
  normalizedPenetration = 0,
  armorThickness,
  impactAngle = 0,
  normalizationDeg = 0,
  mass_kg = 0,
  length_mm = 0,
  density_kgm3 = 0,
  penetrator_type = "APCBC",
  material = "tungsten",
  randomValue = 0.5
}) {
  const penetration = estimatePenetration({
    impactSpeed,
    projectileDiameter,
    normalizedPenetration,
    impactAngle,
    normalizationDeg,
    mass_kg,
    length_mm,
    density_kgm3,
    penetrator_type,
    material
  });

  const angle = penetration.effectiveAngle;
  // Anayasa §3.1: armorBreachK = 7.0 kuralı ile aşırı kalibre (overmatch)
  const overmatch = armorThickness > 0 && projectileDiameter >= ARMOR_BREACH_K * armorThickness;
  const effectiveScale = overmatch
    ? 1
    : Math.min(MAX_ARMOR_EFFECTIVE_SCALE, 1 / Math.max(1e-4, Math.cos(angle * Math.PI / 180)));
  const effectiveArmor = armorThickness * effectiveScale;

  const ricochetChance = wasmComputeRicochetProbability(angle, projectileDiameter, armorThickness);
  const ricochet = ricochetChance > randomValue;
  const penetrated = !ricochet && penetration.effectivePenetration >= effectiveArmor;
  const spallFraction = penetrated
    ? wasmComputeSpallFraction(penetration.effectivePenetration, effectiveArmor, armorThickness)
    : 0;

  return {
    ricochet,
    penetrated,
    effectivePenetration: penetration.effectivePenetration,
    effectiveArmor,
    impactAngle: angle,
    spallFraction
  };
}

export function stepProjectile(projectile, dt, windVector = { x: 0, y: 0, z: 0 }) {
  const prev = { ...projectile.position };
  const relVx = projectile.velocity.x - (windVector.x ?? 0);
  const relVy = projectile.velocity.y - (windVector.y ?? 0);
  const relVz = projectile.velocity.z - (windVector.z ?? 0);
  const dragFactor = wasmComputeDragFactor(
    projectile.velocity.x,
    projectile.velocity.y,
    projectile.velocity.z,
    windVector.x ?? 0,
    windVector.y ?? 0,
    windVector.z ?? 0,
    projectile.dragCoefficient ?? 0.00018,
    dt
  );

  projectile.velocity.x = (windVector.x ?? 0) + relVx * dragFactor;
  projectile.velocity.z = (windVector.z ?? 0) + relVz * dragFactor;
  projectile.velocity.y = (windVector.y ?? 0) + relVy * dragFactor - GRAVITY * dt;

  projectile.position.x += projectile.velocity.x * dt;
  projectile.position.y += projectile.velocity.y * dt;
  projectile.position.z += projectile.velocity.z * dt;
  projectile.age = (projectile.age ?? 0) + dt;

  return { prev, next: { ...projectile.position } };
}

export function intersectSegmentAABB(p0, p1, min, max) {
  const dx = p1.x - p0.x;
  const dy = p1.y - p0.y;
  const dz = p1.z - p0.z;

  let tMin = 0;
  let tMax = 1;
  let hitNormal = { x: 0, y: 1, z: 0 };

  const axes = [
    ["x", dx, min.x, max.x],
    ["y", dy, min.y, max.y],
    ["z", dz, min.z, max.z]
  ];

  for (const [axis, d, bMin, bMax] of axes) {
    if (Math.abs(d) < 1e-8) {
      if (p0[axis] < bMin || p0[axis] > bMax) return null;
    } else {
      const invD = 1 / d;
      let t1 = (bMin - p0[axis]) * invD;
      let t2 = (bMax - p0[axis]) * invD;
      let nSign = -1;
      if (t1 > t2) {
        [t1, t2] = [t2, t1];
        nSign = 1;
      }
      if (t1 > tMin) {
        tMin = t1;
        hitNormal = { x: 0, y: 0, z: 0, [axis]: nSign };
      }
      if (t2 < tMax) tMax = t2;
      if (tMin > tMax) return null;
    }
  }

  return {
    t: tMin,
    point: {
      x: p0.x + dx * tMin,
      y: p0.y + dy * tMin,
      z: p0.z + dz * tMin
    },
    normal: hitNormal
  };
}

export function intersectSegmentOBB(p0, p1, center, yawRad, halfExtents) {
  const cosY = Math.cos(-yawRad);
  const sinY = Math.sin(-yawRad);

  const toLocal = (p) => {
    const rx = p.x - center.x;
    const ry = p.y - center.y;
    const rz = p.z - center.z;
    return {
      x: rx * cosY - rz * sinY,
      y: ry,
      z: rx * sinY + rz * cosY
    };
  };

  const lp0 = toLocal(p0);
  const lp1 = toLocal(p1);
  const hit = intersectSegmentAABB(
    lp0,
    lp1,
    { x: -halfExtents.x, y: -halfExtents.y, z: -halfExtents.z },
    { x: halfExtents.x, y: halfExtents.y, z: halfExtents.z }
  );
  if (!hit) return null;

  let face = "front";
  if (hit.normal.x > 0.5) face = "front";
  else if (hit.normal.x < -0.5) face = "rear";
  else if (Math.abs(hit.normal.z) > 0.5) face = hit.normal.z > 0 ? "right" : "left";
  else if (hit.normal.y > 0.5) face = "top";
  else face = "bottom";

  const cosW = Math.cos(yawRad);
  const sinW = Math.sin(yawRad);
  const worldNormal = {
    x: hit.normal.x * cosW - hit.normal.z * sinW,
    y: hit.normal.y,
    z: hit.normal.x * sinW + hit.normal.z * cosW
  };
  const worldPoint = {
    x: center.x + hit.point.x * cosW - hit.point.z * sinW,
    y: center.y + hit.point.y,
    z: center.z + hit.point.x * sinW + hit.point.z * cosW
  };

  return {
    t: hit.t,
    point: worldPoint,
    normal: worldNormal,
    face
  };
}

export const SPEED_OF_SOUND = 343.0;

/**
 * Anayasa §4.2: En az 3 akustik dinleme istasyonu ile Varış Zamanı Farkı (TDOA) hiperbol kesişim çözücüsü.
 */
export function solveAcousticTDOA(receivers, arrivalTimes, halfExtent = 300) {
  if (!Array.isArray(receivers) || receivers.length < 3 || arrivalTimes.length !== receivers.length) {
    return null;
  }

  if (receivers.length === 3) {
    const [r0, r1, r2] = receivers;
    const [t0, t1, t2] = arrivalTimes;
    return {
      x: wasmSolveTdoa3(r0.x, r0.z, t0, r1.x, r1.z, t1, r2.x, r2.z, t2, halfExtent, 0),
      z: wasmSolveTdoa3(r0.x, r0.z, t0, r1.x, r1.z, t1, r2.x, r2.z, t2, halfExtent, 1),
      residual: wasmSolveTdoa3(r0.x, r0.z, t0, r1.x, r1.z, t1, r2.x, r2.z, t2, halfExtent, 2)
    };
  }

  const r0 = receivers[0];
  const t0 = arrivalTimes[0];

  const lossAt = (x, z) => {
    const d0 = Math.hypot(x - r0.x, z - r0.z);
    let err = 0;
    for (let i = 1; i < receivers.length; i += 1) {
      const di = Math.hypot(x - receivers[i].x, z - receivers[i].z);
      const expectedDiff = SPEED_OF_SOUND * (arrivalTimes[i] - t0);
      const diff = (di - d0) - expectedDiff;
      err += diff * diff;
    }
    return err;
  };

  let bestX = 0;
  let bestZ = 0;
  let bestErr = Infinity;

  // Kaba ızgara taraması
  const step = 20;
  for (let x = -halfExtent; x <= halfExtent; x += step) {
    for (let z = -halfExtent; z <= halfExtent; z += step) {
      const e = lossAt(x, z);
      if (e < bestErr) {
        bestErr = e;
        bestX = x;
        bestZ = z;
      }
    }
  }

  // İnce adım iyileştirmesi (1m hassasiyet)
  for (let stride = 8; stride >= 0.5; stride *= 0.5) {
    let improved = true;
    while (improved) {
      improved = false;
      for (const [dx, dz] of [[stride, 0], [-stride, 0], [0, stride], [0, -stride]]) {
        const nx = bestX + dx;
        const nz = bestZ + dz;
        const e = lossAt(nx, nz);
        if (e < bestErr) {
          bestErr = e;
          bestX = nx;
          bestZ = nz;
          improved = true;
        }
      }
    }
  }

  return { x: bestX, z: bestZ, residual: Math.sqrt(bestErr) };
}
