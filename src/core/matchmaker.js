import { wasmGetBrSpread, wasmGetEraCodeForBr } from "./ballistics_wasm.js";

/**
 * Anayasa §2.4: Teknoloji Çağ Duvarları, Dinamik ±0.7/±1.0 BR Yayılımı ve Takım Simetrisi.
 */

export const ERA_BR_RANGES = Object.freeze({
  WWII: { min: 1.0, max: 4.7 },
  ColdWar: { min: 5.0, max: 8.7 },
  Modern: { min: 9.0, max: 12.0 }
});

export const EARLY_LEAVE_LOCKOUT_MS = 5 * 60 * 1000;

export function getEraForBR(br) {
  const code = wasmGetEraCodeForBr(br);
  return code === 0 ? "WWII" : code === 1 ? "ColdWar" : "Modern";
}

export function getSpreadForWait(waitSeconds) {
  return wasmGetBrSpread(waitSeconds);
}

export class HybridMatchmaker {
  constructor() {
    this.queue = [];
    this.lockouts = new Map();
  }

  recordEarlyLeave(playerId, nowMs = Date.now()) {
    this.lockouts.set(playerId, nowMs + EARLY_LEAVE_LOCKOUT_MS);
  }

  isLockedOut(playerId, nowMs = Date.now()) {
    const until = this.lockouts.get(playerId) ?? 0;
    return until > nowMs;
  }

  enqueue({ playerId, br, squadId = null, waitSeconds = 0, nowMs = Date.now() }) {
    if (this.isLockedOut(playerId, nowMs)) {
      return { ok: false, reason: "early-leave-lockout" };
    }
    const era = getEraForBR(br);
    this.queue.push({ playerId, br, era, squadId, waitSeconds });
    return { ok: true, era };
  }

  formMatch(era, teamSize = 4) {
    const eraPool = this.queue
      .filter(p => p.era === era)
      .sort((a, b) => b.br - a.br);
    if (eraPool.length < teamSize * 2) return null;

    const anchor = eraPool[0];
    const spread = getSpreadForWait(anchor.waitSeconds);
    const eligible = eraPool.filter(p => Math.abs(p.br - anchor.br) <= spread);
    if (eligible.length < teamSize * 2) return null;

    const selected = eligible.slice(0, teamSize * 2);
    const allies = [];
    const axis = [];

    // En yüksek BR simetrisi (max_br_count_diff == 0) ve filo dengesi (|squadA - squadB| <= 2)
    for (let i = 0; i < selected.length; i += 1) {
      if (i % 2 === 0 && allies.length < teamSize) allies.push(selected[i]);
      else axis.push(selected[i]);
    }

    const maxBr = selected[0].br;
    const alliesMaxCount = allies.filter(p => p.br === maxBr).length;
    const axisMaxCount = axis.filter(p => p.br === maxBr).length;
    if (alliesMaxCount !== axisMaxCount) return null;

    const alliesSquads = allies.filter(p => p.squadId !== null).length;
    const axisSquads = axis.filter(p => p.squadId !== null).length;
    if (Math.abs(alliesSquads - axisSquads) > 2) return null;

    const pickedIds = new Set(selected.map(p => p.playerId));
    this.queue = this.queue.filter(p => !pickedIds.has(p.playerId));

    return { era, spread, maxBr, allies, axis };
  }
}
