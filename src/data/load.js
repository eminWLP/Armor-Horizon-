import { readdir, readFile } from "node:fs/promises";

export async function loadJson(relativePath) {
  const url = new URL(relativePath, import.meta.url);
  return JSON.parse(await readFile(url, "utf8"));
}

export async function loadJsonDir(relativeDir) {
  const dirUrl = new URL(relativeDir, import.meta.url);
  const entries = await readdir(dirUrl, { withFileTypes: true });
  const files = entries
    .filter(entry => entry.isFile() && entry.name.endsWith(".json"))
    .sort((a, b) => a.name.localeCompare(b.name));

  const items = [];
  for (const file of files) {
    const fileUrl = new URL(file.name, dirUrl);
    items.push(JSON.parse(await readFile(fileUrl, "utf8")));
  }
  return items;
}

export function validateVehicle(vehicle) {
  if (!vehicle || typeof vehicle.id !== "string" || !vehicle.position || !vehicle.modules || !vehicle.armor) {
    throw new Error("Invalid vehicle data");
  }
  return vehicle;
}

export function validateAmmunition(ammunition) {
  if (!ammunition || typeof ammunition.id !== "string" || ammunition.muzzleVelocity <= 0 || ammunition.normalizedPenetration < 0) {
    throw new Error("Invalid ammunition data");
  }
  return ammunition;
}

export function validateMap(map) {
  if (!map || typeof map.id !== "string" || !map.size || !Array.isArray(map.capturePoints) || !Array.isArray(map.spawnPoints)) {
    throw new Error("Invalid map data");
  }
  return map;
}

export async function loadGameData() {
  const [vehicles, ammunition, maps] = await Promise.all([
    loadJsonDir("../../data/vehicles/"),
    loadJsonDir("../../data/ammunition/"),
    loadJsonDir("../../data/maps/")
  ]);

  vehicles.forEach(validateVehicle);
  ammunition.forEach(validateAmmunition);
  maps.forEach(validateMap);

  return { vehicles, ammunition, maps };
}
