import { intersectSegmentAABB } from "./ballistics.js";

export function isInsideView(observer, target, maxDistance = 2500) {
  const dx = target.position.x - observer.position.x;
  const dy = target.position.y - observer.position.y;
  const dz = target.position.z - observer.position.z;
  const distance = Math.sqrt(dx * dx + dy * dy + dz * dz);
  if (!Number.isFinite(distance) || distance > maxDistance) return false;
  if (distance < 1e-6) return true;

  const forwardLength = Math.hypot(observer.forward.x, observer.forward.y, observer.forward.z);
  // AUDIT Y5: Sıfır ileri vektörü fail-closed olarak kapatılır (360° görüş açığı engellenir)
  if (!Number.isFinite(forwardLength) || forwardLength < 1e-6) return false;

  const dot = (dx * observer.forward.x + dy * observer.forward.y + dz * observer.forward.z) / (distance * forwardLength);
  return dot >= 0.35;
}

function segmentIntersectsSphereXZ(p0, p1, center, radius) {
  const dx = p1.x - p0.x;
  const dz = p1.z - p0.z;
  const lenSq = dx * dx + dz * dz;
  if (lenSq < 1e-6) {
    return Math.hypot(p0.x - center.x, p0.z - center.z) <= radius;
  }
  const t = Math.max(0, Math.min(1, ((center.x - p0.x) * dx + (center.z - p0.z) * dz) / lenSq));
  const closestX = p0.x + t * dx;
  const closestZ = p0.z + t * dz;
  return Math.hypot(closestX - center.x, closestZ - center.z) <= radius;
}

export function hasLineOfSight(fromPos, toPos, obstacles = [], smokeClouds = []) {
  const p0 = { x: fromPos.x, y: (fromPos.y ?? 0) + 1.4, z: fromPos.z };
  const p1 = { x: toPos.x, y: (toPos.y ?? 0) + 1.4, z: toPos.z };

  for (const obs of obstacles) {
    const halfX = obs.size.x * 0.5;
    const halfZ = obs.size.z * 0.5;
    const min = { x: obs.position.x - halfX, y: obs.position.y, z: obs.position.z - halfZ };
    const max = { x: obs.position.x + halfX, y: obs.position.y + obs.size.y, z: obs.position.z + halfZ };
    if (intersectSegmentAABB(p0, p1, min, max)) {
      return false;
    }
  }

  // Aktif duman perdeleri sunucu otoriteli LoS'u keser (Anayasa §5.2)
  for (const smoke of smokeClouds) {
    if (segmentIntersectsSphereXZ(p0, p1, smoke.position, smoke.radius)) {
      return false;
    }
  }

  return true;
}

export function isVehicleVisibleTo(observer, target, obstacles = [], maxDistance = 2500, smokeClouds = []) {
  if (!observer || !target) return false;
  if (observer.team && target.team && observer.team === target.team) return true;
  if (!isInsideView(observer, target, maxDistance)) return false;
  return hasLineOfSight(observer.position, target.position, obstacles, smokeClouds);
}
