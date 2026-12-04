export function isInsideView(observer, target, maxDistance = 2500) {
  const dx = target.position.x - observer.position.x;
  const dy = target.position.y - observer.position.y;
  const dz = target.position.z - observer.position.z;
  const distance = Math.sqrt(dx * dx + dy * dy + dz * dz);
  if (distance > maxDistance) return false;

  const forwardLength = Math.hypot(observer.forward.x, observer.forward.y, observer.forward.z);
  if (forwardLength === 0) return true;

  const dot = (dx * observer.forward.x + dy * observer.forward.y + dz * observer.forward.z) / (distance * forwardLength);
  return dot >= 0.35;
}
