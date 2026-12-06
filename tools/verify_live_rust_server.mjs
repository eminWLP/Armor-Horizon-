import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import path from "node:path";

// Silme Kapısı #2: Canlı Rust sunucusu + public/ istemci protokol akışı E2E doğrulaması.
execFileSync("cargo", ["build", "-p", "server", "--locked"], { stdio: "inherit" });

const port = 18092;
const bin = path.resolve("target/debug", process.platform === "win32" ? "server.exe" : "server");
const serverProc = spawn(bin, [], {
  env: { ...process.env, PORT: String(port) },
  stdio: ["ignore", "pipe", "pipe"]
});

try {
  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("Rust server boot timeout")), 8000);
    serverProc.stdout.on("data", chunk => {
      if (chunk.toString().includes(`127.0.0.1:${port}`)) {
        clearTimeout(timer);
        resolve();
      }
    });
    serverProc.stderr.on("data", chunk => {
      const msg = chunk.toString();
      if (msg.trim()) process.stderr.write(msg);
    });
  });

  // 1. Statik dosyalar ve HTTP API doğrulaması
  const base = `http://127.0.0.1:${port}`;
  const closeHdr = { headers: { connection: "close" } };
  const health = await fetch(`${base}/health`, closeHdr).then(r => r.json());
  assert.equal(health.status, "ok");
  assert.equal(health.engine, "rust-server");

  const indexHtml = await fetch(`${base}/`, closeHdr).then(r => r.text());
  assert.ok(indexHtml.includes("Armor Horizon"), "index.html yüklenmeli");

  const gameJs = await fetch(`${base}/game.js`, closeHdr).then(r => r.text());
  assert.ok(gameJs.includes("select_respawn"), "public/game.js sunulmalı");

  const wasmRes = await fetch(`${base}/wasm/ballistics.wasm`, closeHdr);
  assert.equal(wasmRes.status, 200);
  assert.ok(wasmRes.headers.get("content-type")?.includes("application/wasm"));
  const wasmBytes = await wasmRes.arrayBuffer();
  assert.ok(wasmBytes.byteLength > 1000);

  const clientErrRes = await fetch(`${base}/api/client-error`, {
    method: "POST",
    headers: { "content-type": "application/json", connection: "close" },
    body: JSON.stringify({ message: "live-gate-probe", source: "verify_live_rust_server" })
  });
  assert.equal(clientErrRes.status, 200);
  await clientErrRes.text();

  const catalog = await fetch(`${base}/api/catalog`, closeHdr).then(r => r.json());
  assert.ok(Array.isArray(catalog.vehicles) && catalog.vehicles.length >= 9);

  const federation = await fetch(`${base}/api/federation`, closeHdr).then(r => r.json());
  assert.equal(federation.mode, "authoritative-rust-shard");

  // 2. WebSocket canlı maç protokolü: join -> welcome -> state -> control -> ping -> select_respawn -> radio -> set_weather -> reset
  const ws = new WebSocket(`ws://127.0.0.1:${port}/`);
  let welcomed = false;
  let sawState = false;
  let sawRadio = false;
  let sawWeather = false;

  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("Live Rust WS timeout")), 6000);

    ws.addEventListener("open", () => {
      ws.send(JSON.stringify({
        type: "join",
        vehicleId: "vehicle-medium-tank-m4",
        team: "allies",
        playerName: "LiveGateTester"
      }));
    });

    ws.addEventListener("message", ev => {
      const msg = JSON.parse(ev.data);
      if (msg.type === "welcome") {
        welcomed = true;
        assert.equal(msg.team, "allies");
        assert.equal(msg.tickRate, 30);
        ws.send(JSON.stringify({
          type: "control",
          throttle: 0.8,
          steer: 0.1,
          aimYaw: 0.0,
          aimPitch: 0.02,
          fire: true,
          smoke: true
        }));
        ws.send(JSON.stringify({
          type: "ping",
          position: { x: 15, y: 0, z: -10 },
          kind: "enemy",
          targetId: "bot-axis-1"
        }));
        ws.send(JSON.stringify({
          type: "select_respawn",
          vehicleTemplateId: "vehicle-heavy-tank-tiger"
        }));
        ws.send(JSON.stringify({ type: "radio", text: "Hedefe ilerle" }));
        ws.send(JSON.stringify({ type: "set_weather", preset: "heavy_fog" }));
      } else if (msg.type === "radio") {
        sawRadio = true;
        assert.equal(msg.text, "Hedefe ilerle");
      } else if (msg.type === "state") {
        sawState = true;
        if (msg.snapshot?.weather?.preset === "heavy_fog") {
          sawWeather = true;
        }
        if (welcomed && sawState && sawRadio && sawWeather) {
          ws.send(JSON.stringify({ type: "reset" }));
          clearTimeout(timer);
          resolve();
        }
      }
    });

    ws.addEventListener("error", err => {
      clearTimeout(timer);
      reject(err);
    });
  });

  ws.close();
  console.log("LIVE RUST SERVER GATE PASSED: HTTP + public/ + WS full match flow verified.");
} finally {
  serverProc.kill();
}
