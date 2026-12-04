import { resolveImpact, simulateProjectile } from "./ballistics.js";
import { applyPenetration } from "./damage.js";
import { isInsideView } from "./los.js";

export class MatchSimulation {
  constructor({ vehicles, ammunition, tickRate = 30, seed = 1 }) {
    this.vehicles = new Map(vehicles.map(vehicle => [vehicle.id, structuredClone(vehicle)]));
    this.ammunition = new Map(ammunition.map(ammo => [ammo.id, structuredClone(ammo)]));
    this.tickRate = tickRate;
    this.tick = 0;
    this.replay = [];
    this.seed = seed;
  }

  random() {
    this.seed = (this.seed * 1664525 + 1013904223) >>> 0;
    return this.seed / 4294967296;
  }

  advance(input) {
    this.tick += 1;
    const events = [];
    if (input?.type === "fire") {
      const shot = this.resolveShot(input);
      if (shot) events.push(shot);
    }

    this.replay.push({
      tick: this.tick,
      input,
      events
    });
    return events;
  }

  resolveShot(input) {
    const shooter = this.vehicles.get(input.shooterId);
    const target = this.vehicles.get(input.targetId);
    const ammo = this.ammunition.get(input.ammunitionId);
    if (!shooter || !target || !ammo) return null;

    const visible = isInsideView(shooter, target);
    if (!visible) return { type: "blocked", reason: "line-of-sight", tick: this.tick };

    const range = Math.hypot(
      target.position.x - shooter.position.x,
      target.position.y - shooter.position.y,
      target.position.z - shooter.position.z
    );
    const flight = simulateProjectile({
      speed: ammo.muzzleVelocity,
      range,
      dragCoefficient: ammo.dragCoefficient,
      windSpeed: input.windSpeed ?? 0
    });
    const impactAngle = input.impactAngle ?? 0;
    const armorThickness = target.armor?.[input.hitLocation] ?? 0;
    const impact = resolveImpact({
      impactSpeed: flight.impactSpeed,
      projectileDiameter: ammo.diameter,
      normalizedPenetration: ammo.normalizedPenetration,
      armorThickness,
      impactAngle,
      randomValue: this.random()
    });

    const modules = impact.penetrated
      ? applyPenetration(target, input.hitLocation, impact.spallFraction, this.random())
      : [];

    return {
      type: "impact",
      tick: this.tick,
      shooterId: input.shooterId,
      targetId: input.targetId,
      range,
      ...impact,
      modules
    };
  }

  snapshot() {
    return {
      tick: this.tick,
      tickRate: this.tickRate,
      vehicles: [...this.vehicles.values()]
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
    return true;
  }
}
