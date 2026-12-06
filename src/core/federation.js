import { createHash } from "node:crypto";

/**
 * Anayasa §5.1: Topluluk Adanmış Sunucu Federasyonu ve StateHash Mutabakatlı Otorite Devri.
 */

export function buildServerManifest({
  serverId = "ah-community-local",
  name = "Armor Horizon Community Node",
  era = "WWII",
  mapId = "map-test-range",
  players = 0,
  maxPlayers = 32,
  tickRate = 30,
  natType = "open",
  relayAvailable = true
}) {
  return {
    schemaVersion: "2.0",
    serverId,
    name,
    era,
    mapId,
    players,
    maxPlayers,
    tickRate,
    natType,
    relayAvailable,
    timestamp: Date.now()
  };
}

export function computeStateHash(snapshot) {
  const canonical = {
    tick: snapshot.tick,
    tickets: snapshot.tickets,
    vehicles: (snapshot.vehicles ?? []).map(v => ({
      id: v.id,
      x: Math.round((v.position?.x ?? 0) * 100),
      z: Math.round((v.position?.z ?? 0) * 100),
      alive: Boolean(v.alive)
    }))
  };
  return createHash("sha256").update(JSON.stringify(canonical)).digest("hex");
}

export function electNewAuthority(peers) {
  if (!Array.isArray(peers) || peers.length === 0) return null;

  // Çoğunluk StateHash mutabakatı (Anayasa §5.1)
  const hashCounts = new Map();
  for (const p of peers) {
    hashCounts.set(p.stateHash, (hashCounts.get(p.stateHash) ?? 0) + 1);
  }
  let majorityHash = null;
  let bestCount = 0;
  for (const [h, count] of hashCounts.entries()) {
    if (count > bestCount) {
      bestCount = count;
      majorityHash = h;
    }
  }
  if (bestCount <= peers.length / 2) {
    return null;
  }

  const candidates = peers
    .filter(p => p.stateHash === majorityHash)
    .sort((a, b) => (a.rttMs - b.rttMs) || (b.packetStability - a.packetStability));
  return candidates[0] ?? null;
}
