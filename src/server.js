import http from "node:http";
import { readFile } from "node:fs/promises";
import { MatchSimulation } from "./core/simulation.js";
import { loadJson, validateAmmunition, validateVehicle } from "./data/load.js";
import { validatePluginManifest } from "./plugins/manifest.js";

const [tank, spaag, apcbc, he, plugin] = await Promise.all([
  loadJson("../../data/vehicles/tank-wwii.json"),
  loadJson("../../data/vehicles/spaag-prototype.json"),
  loadJson("../../data/ammunition/apcbc-75.json"),
  loadJson("../../data/ammunition/he-75.json"),
  loadJson("../../data/plugin-example.json")
]);

validateVehicle(tank);
validateVehicle(spaag);
validateAmmunition(apcbc);
validateAmmunition(he);
validatePluginManifest(plugin);

const match = new MatchSimulation({
  vehicles: [tank, spaag],
  ammunition: [apcbc, he],
  tickRate: 30,
  seed: 2026
});

const botInputs = [
  {
    type: "fire",
    shooterId: spaag.id,
    targetId: tank.id,
    ammunitionId: apcbc.id,
    hitLocation: "hull-front",
    impactAngle: 20,
    windSpeed: 0
  },
  {
    type: "fire",
    shooterId: tank.id,
    targetId: spaag.id,
    ammunitionId: he.id,
    hitLocation: "turret-front",
    impactAngle: 45,
    windSpeed: 2
  }
];

for (let index = 0; index < 300; index += 1) {
  const input = botInputs[index % botInputs.length];
  if (match.validateInput(input)) match.advance(input);
  else console.error("Rejected invalid input");
}

const snapshot = match.snapshot();
const replayTicks = match.replay.length;
const port = Number(process.env.PORT ?? 8080);

const server = http.createServer((request, response) => {
  if (request.url === "/" || request.url === "/index.html") {
    readFile(new URL("../public/index.html", import.meta.url), "utf8")
      .then(html => {
        response.writeHead(200, { "content-type": "text/html; charset=utf-8" });
        response.end(html);
      })
      .catch(() => {
        response.writeHead(500, { "content-type": "text/plain" });
        response.end("Unable to load MVP interface");
      });
    return;
  }
  if (request.url === "/health") {
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify({ status: "ok", tick: match.tick }));
    return;
  }
  if (request.url === "/snapshot") {
    response.writeHead(200, { "content-type": "application/json" });
    response.end(JSON.stringify(snapshot));
    return;
  }
  response.writeHead(200, { "content-type": "text/plain" });
  response.end("Armor Horizon authoritative match server\n");
});

server.listen(port, "127.0.0.1", () => {
  console.log(`Armor Horizon server listening on http://127.0.0.1:${port}`);
  console.log(`Tick: ${match.tick}, replay ticks: ${replayTicks}, vehicles: ${snapshot.vehicles.length}`);
});
