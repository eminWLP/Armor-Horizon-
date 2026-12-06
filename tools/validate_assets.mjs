import { loadGameData } from "../src/data/load.js";
import { hasLineOfSight } from "../src/core/los.js";

const { vehicles, ammunition, maps } = await loadGameData();

let errors = 0;

for (const v of vehicles) {
  if (!v.schemaVersion || !/^vehicle-[a-z0-9-]+$/.test(v.id)) {
    console.error(`Geçersiz araç şeması: ${v.id}`);
    errors += 1;
  }
  for (const slot of v.ammoLoadout ?? []) {
    if (!ammunition.some(a => a.id === slot.ammunitionId)) {
      console.error(`Eksik mühimmat referansı: ${v.id} -> ${slot.ammunitionId}`);
      errors += 1;
    }
  }
}

for (const a of ammunition) {
  if (!a.schemaVersion || !/^ammo-[a-z0-9-]+$/.test(a.id)) {
    console.error(`Geçersiz mühimmat şeması: ${a.id}`);
    errors += 1;
  }
}

for (const m of maps) {
  if (!m.schemaVersion || !/^map-[a-z0-9-]+$/.test(m.id)) {
    console.error(`Geçersiz harita şeması: ${m.id}`);
    errors += 1;
  }
  const alliesSpawns = m.spawnPoints.filter(s => s.team === "allies");
  const axisSpawns = m.spawnPoints.filter(s => s.team === "axis");
  let losViolations = 0;
  for (const aSp of alliesSpawns) {
    for (const xSp of axisSpawns) {
      if (hasLineOfSight(aSp.position, xSp.position, m.obstacles ?? [])) {
        losViolations += 1;
      }
    }
  }
  if (losViolations > 0) {
    console.error(`Harita ${m.id}: Doğma noktaları arasında ${losViolations} doğrudan LoS ihlali var!`);
    errors += 1;
  }
}

if (errors > 0) {
  process.exit(1);
}

console.log(`Asset & Spawn-LoS validation PASSED: ${vehicles.length} vehicles, ${ammunition.length} ammo, ${maps.length} maps (0 LoS violations).`);
