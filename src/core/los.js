import {
  wasmIntersectSegmentAabbHit,
  wasmIsInsideViewCone,
  wasmSegmentIntersectsSphereXz
} from "./ballistics_wasm.js";

export function isInsideView(observer, target, maxDistance = 2500) {
  return wasmIsInsideViewCone(
    observer.position.x,
    observer.position.y ?? 0,
    observer.position.z,
    observer.forward.x,
    observer.forward.y ?? 0,
    observer.forward.z,
    target.position.x,
    target.position.y ?? 0,
    target.position.z,
    maxDistance
  ) === 1;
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
    if (wasmIntersectSegmentAabbHit(
      p0.x, p0.y, p0.z,
      p1.x, p1.y, p1.z,
      obs.position.x - halfX, obs.position.y, obs.position.z - halfZ,
      obs.position.x + halfX, obs.position.y + obs.size.y, obs.position.z + halfZ
    ) === 1) {
      return false;
    }
  }

  // Aktif duman perdeleri sunucu otoriteli LoS'u keser (Anayasa §5.2)
  for (const smoke of smokeClouds) {
    if (wasmSegmentIntersectsSphereXz(p0.x, p0.z, p1.x, p1.z, smoke.position.x, smoke.position.z, smoke.radius) === 1) {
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
