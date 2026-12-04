export const DAMAGE_STATES = Object.freeze({
  OK: "ok",
  DAMAGED: "damaged",
  DESTROYED: "destroyed"
});

export function applyModuleDamage(vehicle, hitLocation, spallFraction) {
  const module = vehicle.modules[hitLocation];
  if (!module) return null;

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

export function applyPenetration(vehicle, hitLocation, spallFraction, randomValue = 0) {
  const touched = [];
  const primary = applyModuleDamage(vehicle, hitLocation, spallFraction);
  if (primary) touched.push(primary);

  for (const [name, module] of Object.entries(vehicle.modules)) {
    if (name === hitLocation) continue;
    if (randomValue < spallFraction * 0.35) {
      const secondary = applyModuleDamage(vehicle, name, spallFraction * 0.25);
      if (secondary) touched.push(secondary);
    }
  }
  return touched;
}
