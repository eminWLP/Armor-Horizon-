import http from "node:http";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { MatchSimulation } from "./core/simulation.js";
import { buildServerManifest, computeStateHash } from "./core/federation.js";
import { resolveImpact, simulateProjectile } from "./core/ballistics.js";
import { loadGameData, loadJson } from "./data/load.js";
import { validatePluginManifest } from "./plugins/manifest.js";
import { attachWebSocketServer } from "./net/ws.js";
import { globalErrorHandler } from "./core/error_handler.js";

globalErrorHandler.installProcessHandlers();

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const publicDir = path.resolve(__dirname, "../public");

const [{ vehicles, ammunition, maps }, plugin] = await Promise.all([
  loadGameData(),
  loadJson("../../data/plugin-example.json")
]);
validatePluginManifest(plugin);

let activeMap = maps.find(m => m.id === "map-test-range") ?? maps[0];
const tickRate = 30;

const match = new MatchSimulation({
  vehicles: [],
  ammunition,
  map: activeMap,
  tickRate,
  seed: 2026
});
match.vehicleTemplates = vehicles;

function populateBots(era = "WWII") {
  const botRoster = era === "Modern"
    ? [
        { tpl: "vehicle-mbt-m1a2-abrams", id: "bot-allies-1", team: "allies", name: "Capt. Hayes [M1A2]" },
        { tpl: "vehicle-ifv-bradley-m3", id: "bot-allies-2", team: "allies", name: "Lt. Brooks [M3A3]" },
        { tpl: "vehicle-mbt-leopard2a6", id: "bot-axis-1", team: "axis", name: "Maj. Keller [Leo 2A6]" },
        { tpl: "vehicle-mbt-leopard2a6", id: "bot-axis-2", team: "axis", name: "Hptm. Brandt [Leo 2A6]" }
      ]
    : era === "ColdWar"
      ? [
          { tpl: "vehicle-mbt-m60a1", id: "bot-allies-1", team: "allies", name: "Sgt. Barnes [M60A1]" },
          { tpl: "vehicle-mbt-m60a1", id: "bot-allies-2", team: "allies", name: "Cpl. Reed [M60A1]" },
          { tpl: "vehicle-mbt-t55a", id: "bot-axis-1", team: "axis", name: "Maj. Volkov [T-55A]" },
          { tpl: "vehicle-mbt-t55a", id: "bot-axis-2", team: "axis", name: "Lt. Orlov [T-55A]" }
        ]
      : [
          { tpl: "vehicle-medium-tank-m4", id: "bot-allies-1", team: "allies", name: "Sgt. Miller [M4A3]" },
          { tpl: "vehicle-tank-destroyer-m18", id: "bot-allies-2", team: "allies", name: "Cpl. Vance [M18]" },
          { tpl: "vehicle-heavy-tank-tiger", id: "bot-axis-1", team: "axis", name: "Hptm. Richter [Tiger]" },
          { tpl: "vehicle-spaag-test", id: "bot-axis-2", team: "axis", name: "Lt. Weber [Wirbel]" }
        ];
  for (const b of botRoster) {
    match.spawnVehicleFromTemplate(b.tpl, {
      id: b.id,
      team: b.team,
      isBot: true,
      playerName: b.name
    });
  }
}

function switchEra(era) {
  const targetMapId = era === "Modern"
    ? "map-fulda-frontline"
    : era === "ColdWar"
      ? "map-sinai-coldwar"
      : "map-test-range";
  activeMap = maps.find(m => m.id === targetMapId) ?? maps[0];
  match.map = structuredClone(activeMap);
  match.capturePoints = (activeMap.capturePoints ?? []).map(cp => ({
    ...structuredClone(cp),
    progress: 0,
    owner: null
  }));
  for (const id of [...match.vehicles.keys()]) {
    match.removeVehicle(id);
  }
  match.resetMatch();
  populateBots(era);
}

populateBots("WWII");

const MIME_TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".wasm": "application/wasm"
};

const server = http.createServer(globalErrorHandler.wrapHttpHandler(async (request, response) => {
  const urlPath = (request.url ?? "/").split("?")[0];

  if (urlPath === "/api/errors" && request.method === "GET") {
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify(globalErrorHandler.getSummary()));
    return;
  }

  if (urlPath === "/api/client-error" && request.method === "POST") {
    let raw = "";
    for await (const chunk of request) {
      raw += chunk;
      if (raw.length > 2048) break;
    }
    let parsed = {};
    try {
      parsed = JSON.parse(raw || "{}");
    } catch {
      parsed = { message: "Invalid client error payload" };
    }
    const rec = globalErrorHandler.capture(new Error(String(parsed.message ?? "Client error")), {
      source: "client",
      context: { file: String(parsed.source ?? "").slice(0, 120), line: Number(parsed.line ?? 0) || 0 }
    });
    response.writeHead(202, { "content-type": "application/json" });
    response.end(JSON.stringify({ ok: true, id: rec.id }));
    return;
  }

  if (urlPath === "/health") {
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({
      status: "ok",
      tick: match.tick,
      matchState: match.matchState,
      vehicles: match.vehicles.size,
      clients: ws.clients.size
    }));
    return;
  }

  if (urlPath === "/api/telemetry") {
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({
      tick: match.tick,
      tickCpuMs: Math.round(lastTickCpuMs * 1000) / 1000,
      vehicles: match.vehicles.size,
      projectiles: match.projectiles.length,
      drones: match.drones.length,
      craters: match.craters.length,
      smokeClouds: match.smokeClouds.length,
      matchState: match.matchState
    }));
    return;
  }

  if (urlPath === "/api/federation") {
    const snap = match.snapshot();
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({
      ...buildServerManifest({
        era: activeMap.period ?? "WWII",
        mapId: activeMap.id,
        players: ws.clients.size,
        tickRate
      }),
      stateHash: computeStateHash(snap)
    }));
    return;
  }

  if (urlPath === "/snapshot") {
    const host = (request.headers.host ?? "").split(":")[0];
    if (host !== "127.0.0.1" && host !== "localhost") {
      response.writeHead(403, { "content-type": "application/json" });
      response.end(JSON.stringify({ error: "Forbidden host" }));
      return;
    }
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify(match.snapshot()));
    return;
  }

  if (urlPath === "/api/replay") {
    const host = (request.headers.host ?? "").split(":")[0];
    if (host !== "127.0.0.1" && host !== "localhost") {
      response.writeHead(403, { "content-type": "application/json" });
      response.end(JSON.stringify({ error: "Forbidden host" }));
      return;
    }
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({
      ...match.verifyReplayChain(),
      recentTicks: match.replay.slice(-60)
    }));
    return;
  }

  if (urlPath === "/api/armor-analyze") {
    const query = new URL(request.url, "http://127.0.0.1").searchParams;
    const vehicleId = query.get("vehicleId") ?? vehicles[0].id;
    const ammoId = query.get("ammoId") ?? ammunition[0].id;
    const plate = query.get("plate") ?? "hull-front";
    const range = Math.min(4000, Math.max(10, Number(query.get("range") ?? 500) || 500));
    const angle = Math.min(89, Math.max(0, Number(query.get("angle") ?? 0) || 0));

    const v = vehicles.find(item => item.id === vehicleId) ?? vehicles[0];
    const a = ammunition.find(item => item.id === ammoId) ?? ammunition[0];
    const armorThickness = Object.hasOwn(v.armor, plate) ? v.armor[plate] : v.armor["hull-front"];
    const flight = simulateProjectile({
      speed: a.muzzleVelocity,
      range,
      dragCoefficient: a.dragCoefficient,
      windVector: match.windVector
    });
    const result = resolveImpact({
      impactSpeed: flight.impactSpeed,
      projectileDiameter: a.diameter,
      normalizedPenetration: a.normalizedPenetration,
      armorThickness,
      impactAngle: angle,
      normalizationDeg: a.normalizationDeg ?? 0,
      mass_kg: a.mass_kg ?? 0,
      length_mm: a.length_mm ?? 0,
      density_kgm3: a.density_kgm3 ?? 0,
      penetrator_type: a.penetrator_type ?? a.type ?? "APCBC",
      material: a.material ?? "tungsten",
      randomValue: 0.5
    });

    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({
      vehicleId: v.id,
      ammoId: a.id,
      plate,
      armorThickness,
      range,
      impactSpeed: Math.round(flight.impactSpeed * 10) / 10,
      timeOfFlight: Math.round((flight.timeOfFlight ?? 0) * 100) / 100,
      ...result
    }));
    return;
  }

  if (urlPath === "/api/catalog") {
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({
      vehicles,
      ammunition,
      map: activeMap
    }));
    return;
  }

  if (urlPath === "/api/reset" && request.method === "POST") {
    match.resetMatch();
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({ ok: true, tick: match.tick }));
    return;
  }

  if (urlPath === "/ballistics.wasm") {
    try {
      const wasmBytes = await readFile(path.resolve(__dirname, "core/ballistics.wasm"));
      response.writeHead(200, { "content-type": "application/wasm" });
      response.end(wasmBytes);
    } catch {
      response.writeHead(404, { "content-type": "text/plain" });
      response.end("Wasm binary not found");
    }
    return;
  }

  const relPath = urlPath === "/" ? "index.html" : urlPath.replace(/^\/+/, "");
  const resolved = path.resolve(publicDir, relPath);
  if (!resolved.startsWith(publicDir)) {
    response.writeHead(403, { "content-type": "text/plain" });
    response.end("Forbidden");
    return;
  }

  try {
    const content = await readFile(resolved);
    const ext = path.extname(resolved);
    response.writeHead(200, { "content-type": MIME_TYPES[ext] ?? "application/octet-stream" });
    response.end(content);
  } catch {
    response.writeHead(404, { "content-type": "text/plain" });
    response.end("Not found");
  }
}));

let nextPlayerNum = 1;
const MAX_TOTAL_CLIENTS = 32;
const MAX_CLIENTS_PER_IP = 4;
const ipConnections = new Map();

const ws = attachWebSocketServer(server, {
  onConnect(client, req) {
    const ip = req?.socket?.remoteAddress ?? "unknown";
    const count = ipConnections.get(ip) ?? 0;
    if (ws.clients.size > MAX_TOTAL_CLIENTS || count >= MAX_CLIENTS_PER_IP) {
      client.close();
      return;
    }
    ipConnections.set(ip, count + 1);
    client.ip = ip;
    client.playerId = null;
    client.team = null;
    client.send({
      type: "catalog",
      vehicles,
      ammunition,
      map: activeMap,
      snapshot: match.snapshot()
    });
  },
  onMessage(client, raw) {
    let msg;
    try {
      msg = JSON.parse(raw);
    } catch {
      return;
    }

    if (msg.type === "join") {
      if (msg.era === "Modern" || msg.era === "ColdWar" || msg.era === "WWII") {
        if (activeMap.period !== msg.era) {
          switchEra(msg.era);
        }
      }
      if (typeof msg.weather === "string") {
        match.setWeather(msg.weather);
      }
      if (client.playerId) {
        match.removeVehicle(client.playerId);
      }
      const id = `player-${nextPlayerNum++}`;
      const team = msg.team === "axis" ? "axis" : "allies";
      const requestedTpl = vehicles.find(v => v.id === msg.vehicleTemplateId);
      // Anayasa §2.4 Teknoloji Çağ Duvarı (Hard Era Lock)
      const eraMatch = requestedTpl && (requestedTpl.period ?? "WWII") === (activeMap.period ?? "WWII");
      const tplId = eraMatch
        ? requestedTpl.id
        : (vehicles.find(v => (v.period ?? "WWII") === (activeMap.period ?? "WWII")) ?? vehicles[0]).id;
      const playerName = typeof msg.playerName === "string" && msg.playerName.trim()
        ? msg.playerName.trim().slice(0, 24)
        : `Commander ${nextPlayerNum - 1}`;

      const camoHex = typeof msg.camoHex === "string" && /^#[0-9a-fA-F]{6}$/.test(msg.camoHex)
        ? msg.camoHex
        : null;
      const squadId = typeof msg.squadId === "string" && msg.squadId.trim()
        ? msg.squadId.trim().slice(0, 12)
        : null;

      const spawned = match.spawnVehicleFromTemplate(tplId, {
        id,
        team,
        isBot: false,
        playerName,
        camoHex,
        squadId
      });
      client.playerId = spawned.id;
      client.team = spawned.team;
      client.send({
        type: "welcome",
        playerId: spawned.id,
        map: activeMap,
        snapshot: match.snapshot(client.team)
      });
      return;
    }

    if (msg.type === "control" && client.playerId) {
      match.setControl(client.playerId, msg);
      return;
    }

    if (msg.type === "select_respawn" && client.playerId && typeof msg.vehicleTemplateId === "string") {
      const requested = vehicles.find(v => v.id === msg.vehicleTemplateId);
      if (requested && (requested.period ?? "WWII") === (activeMap.period ?? "WWII")) {
        match.setNextVehicle(client.playerId, requested.id);
      }
      return;
    }

    if (msg.type === "set_weather" && typeof msg.preset === "string") {
      match.setWeather(msg.preset);
      return;
    }

    if (msg.type === "ping" && client.playerId) {
      match.addPing({
        authorId: client.playerId,
        position: msg.position,
        kind: typeof msg.kind === "string" ? msg.kind : "waypoint",
        targetId: typeof msg.targetId === "string" ? msg.targetId : null
      });
      return;
    }

    if (msg.type === "radio" && client.playerId) {
      const sender = match.vehicles.get(client.playerId);
      if (sender && typeof msg.text === "string") {
        const payload = {
          type: "radio",
          senderName: sender.playerName,
          team: sender.team,
          text: msg.text.slice(0, 64)
        };
        for (const c of ws.clients) {
          if (c.team === sender.team) c.send(payload);
        }
      }
      return;
    }

    if (msg.type === "reset") {
      match.resetMatch();
      for (const c of ws.clients) {
        c.send({ type: "state", snapshot: match.snapshot(c.team) });
      }
    }
  },
  onClose(client) {
    if (client.ip) {
      const next = Math.max(0, (ipConnections.get(client.ip) ?? 1) - 1);
      if (next === 0) ipConnections.delete(client.ip);
      else ipConnections.set(client.ip, next);
    }
    if (client.playerId) {
      match.removeVehicle(client.playerId);
      client.playerId = null;
      client.team = null;
    }
  }
});

let lastTickCpuMs = 0;

setInterval(() => {
  try {
    const t0 = performance.now();
    match.step(1 / tickRate);
    lastTickCpuMs = performance.now() - t0;
    for (const c of ws.clients) {
      c.send({
        type: "state",
        snapshot: match.snapshot(c.team)
      });
    }
  } catch (err) {
    globalErrorHandler.capture(err, { source: "sim_tick" });
  }
}, Math.round(1000 / tickRate));

const port = Number(process.env.PORT ?? 8080);
server.listen(port, "127.0.0.1", () => {
  console.log(`Armor Horizon authoritative server listening on http://127.0.0.1:${port}`);
  console.log(`Map: ${activeMap.name} | Vehicles loaded: ${vehicles.length} | Ammo types: ${ammunition.length}`);
});
