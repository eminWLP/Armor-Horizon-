export const GRAVITY = 9.80665;

export function simulateProjectile({ speed, range, dragCoefficient = 0.00018, windSpeed = 0 }) {
  const effectiveDrag = Math.max(0, dragCoefficient);
  const retained = Math.exp(-effectiveDrag * range);
  const impactSpeed = Math.max(0, (speed - windSpeed * 0.5) * retained);
  const drop = 0.5 * GRAVITY * Math.pow(range / Math.max(speed, 1), 2);
  return {
    impactSpeed,
    drop,
    retainedVelocityRatio: impactSpeed / Math.max(speed, 1)
  };
}

export function estimatePenetration({ impactSpeed, projectileDiameter, normalizedPenetration, impactAngle = 0 }) {
  const diameterFactor = Math.max(0.1, projectileDiameter / 75);
  const angle = Math.min(89, Math.max(0, impactAngle));
  const normalSpeed = impactSpeed * Math.cos(angle * Math.PI / 180);
  const effectivePenetration = normalizedPenetration * (normalSpeed / 700) / diameterFactor;
  return {
    effectivePenetration,
    normalSpeed,
    willPenetrate: effectivePenetration > 0
  };
}

export function resolveImpact({ impactSpeed, projectileDiameter, normalizedPenetration, armorThickness, impactAngle = 0, randomValue = 0.5 }) {
  const penetration = estimatePenetration({
    impactSpeed,
    projectileDiameter,
    normalizedPenetration,
    impactAngle
  });
  const angle = Math.min(89, Math.max(0, impactAngle));
  const ricochetChance = angle > 70 ? Math.min(0.95, (angle - 70) / 19) : 0;
  const ricochet = ricochetChance > randomValue;
  const penetrated = !ricochet && penetration.effectivePenetration >= armorThickness;
  const overmatch = penetrated ? penetration.effectivePenetration - armorThickness : 0;
  const spallFraction = penetrated
    ? Math.min(0.9, Math.max(0.08, overmatch / Math.max(armorThickness, 1) * 0.45))
    : 0;

  return {
    ricochet,
    penetrated,
    effectivePenetration: penetration.effectivePenetration,
    spallFraction
  };
}
