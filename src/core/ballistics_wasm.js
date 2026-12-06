import { readFileSync } from "node:fs";

const wasmBytes = readFileSync(new URL("./ballistics.wasm", import.meta.url));
const wasmModule = new WebAssembly.Module(wasmBytes);
const wasmInstance = new WebAssembly.Instance(wasmModule, {});

export const {
  de_marre_penetration: wasmDeMarrePenetration,
  lanz_odermatt_penetration: wasmLanzOdermattPenetration,
  resolve_effective_armor: wasmResolveEffectiveArmor,
  simulate_flight_impact_speed: wasmSimulateFlightImpactSpeed
} = wasmInstance.exports;
