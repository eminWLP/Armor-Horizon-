import { readFile } from "node:fs/promises";

export async function loadJson(relativePath) {
  const url = new URL(relativePath, import.meta.url);
  return JSON.parse(await readFile(url, "utf8"));
}

export function validateVehicle(vehicle) {
  if (!vehicle.id || !vehicle.position || !vehicle.modules) {
    throw new Error("Invalid vehicle data");
  }
  return vehicle;
}

export function validateAmmunition(ammunition) {
  if (!ammunition.id || ammunition.muzzleVelocity <= 0 || ammunition.normalizedPenetration <= 0) {
    throw new Error("Invalid ammunition data");
  }
  return ammunition;
}
