import { readFileSync } from "node:fs";

const wasmBytes = readFileSync(new URL("./ballistics.wasm", import.meta.url));
const wasmModule = new WebAssembly.Module(wasmBytes);
const wasmInstance = new WebAssembly.Instance(wasmModule, {});

export const {
  de_marre_penetration: wasmDeMarrePenetration,
  lanz_odermatt_penetration: wasmLanzOdermattPenetration,
  resolve_effective_armor: wasmResolveEffectiveArmor,
  simulate_flight_impact_speed: wasmSimulateFlightImpactSpeed,
  compute_ricochet_probability: wasmComputeRicochetProbability,
  compute_spall_fraction: wasmComputeSpallFraction,
  intersect_segment_aabb_hit: wasmIntersectSegmentAabbHit,
  segment_intersects_sphere_xz: wasmSegmentIntersectsSphereXz,
  is_inside_view_cone: wasmIsInsideViewCone,
  estimate_effective_penetration: wasmEstimateEffectivePenetration,
  compute_drag_factor: wasmComputeDragFactor,
  solve_tdoa_3: wasmSolveTdoa3,
  get_era_code_for_br: wasmGetEraCodeForBr,
  get_br_spread: wasmGetBrSpread,
  compute_speed_factor: wasmComputeSpeedFactor,
  compute_traverse_factor: wasmComputeTraverseFactor,
  compute_reload_factor: wasmComputeReloadFactor
} = wasmInstance.exports;
