// Armor Horizon Faz 4 — Tarayıcı WASM Balistik Köprüsü (mantık WASM'da, görüntü JS'te).

let wasmExports = null;

export async function initBallisticsWasm(url = "/wasm/ballistics.wasm") {
  if (wasmExports) return wasmExports;
  if (typeof WebAssembly === "undefined" || typeof fetch === "undefined") {
    return null;
  }
  try {
    const res = await fetch(url);
    if (!res.ok) return null;
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasmExports = instance.exports;
    return wasmExports;
  } catch {
    return null;
  }
}

export function getBallisticsWasm() {
  return wasmExports;
}

export function previewDeMarre(caliber, massKg, impactSpeed, k = 1900.0) {
  if (!wasmExports?.de_marre_penetration) return null;
  return wasmExports.de_marre_penetration(caliber, massKg, impactSpeed, k);
}

export function previewLanzOdermatt(lengthMm, diameter, densityKgm3, impactSpeed, angleDeg, materialCode = 0) {
  if (!wasmExports?.lanz_odermatt_penetration) return null;
  return wasmExports.lanz_odermatt_penetration(lengthMm, diameter, densityKgm3, impactSpeed, angleDeg, materialCode);
}
