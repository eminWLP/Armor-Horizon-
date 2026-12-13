import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import http from "node:http";
import path from "node:path";

function httpRequest(url, { method = "GET", headers = {}, body = null } = {}) {
  return new Promise((resolve, reject) => {
    const req = http.request(url, { method, headers, agent: false }, res => {
      const chunks = [];
      res.on("data", c => chunks.push(c));
      res.on("end", () => {
        resolve({
          status: res.statusCode ?? 0,
          headers: res.headers,
          buffer: Buffer.concat(chunks),
          text() {
            return this.buffer.toString("utf8");
          },
          json() {
            return JSON.parse(this.text());
          }
        });
      });
    });
    req.on("error", reject);
    if (body !== null) req.write(body);
    req.end();
  });
}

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
  const health = (await httpRequest(`${base}/health`)).json();
  assert.equal(health.status, "ok");
  assert.equal(health.engine, "rust-server");

  const indexHtml = (await httpRequest(`${base}/`)).text();
  assert.ok(indexHtml.includes("Armor Horizon"), "index.html yüklenmeli");

  const gameJs = (await httpRequest(`${base}/game.js`)).text();
  assert.ok(gameJs.includes("select_respawn"), "public/game.js sunulmalı");
  assert.ok(gameJs.includes("state_delta_compact"), "public/game.js v3 delta alıcısını içermeli");

  const readyz = (await httpRequest(`${base}/readyz`)).json();
  assert.equal(readyz.ready, true);
  const metricsText = (await httpRequest(`${base}/metrics`)).text();
  assert.ok(metricsText.includes("armor_max_tick_duration_ms"), "/metrics max_tick içermeli");

  const wasmRes = await httpRequest(`${base}/wasm/ballistics.wasm`);
  assert.equal(wasmRes.status, 200);
  assert.ok(String(wasmRes.headers["content-type"]).includes("application/wasm"));
  assert.ok(wasmRes.buffer.byteLength > 1000);
  const { instance: wasmInst } = await WebAssembly.instantiate(wasmRes.buffer, {});
  const kwk43 = wasmInst.exports.de_marre_penetration(88, 10.2, 1000, 2000);
  assert.ok(Math.abs(kwk43 - 223.8) <= 0.2, `WASM KwK43 beklenen ~223.8, gelen=${kwk43}`);
  assert.equal(wasmInst.exports.predict_step_axis(0, 10, 1.0, 10.0, 0.1), 1.0);
  assert.equal(wasmInst.exports.reconcile_distance_m(10.0, 0.0, 10.5, 0.0), 0.5);

  const clientErrRes = await httpRequest(`${base}/api/client-error`, {
    method: "POST",
    headers: { "content-type": "application/json", "X-Armor-Client": "live-gate" },
    body: JSON.stringify({ message: "live-gate-probe", source: "verify_live_rust_server" })
  });
  assert.equal(clientErrRes.status, 200);

  const catalog = (await httpRequest(`${base}/api/catalog`)).json();
  assert.ok(Array.isArray(catalog.vehicles) && catalog.vehicles.length >= 9);

  const federation = (await httpRequest(`${base}/api/federation`)).json();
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
      reject(new Error(`WS error: ${err?.message ?? err?.error?.message ?? "unknown"}`));
    });
  });

  ws.close();

  // 3. v3 kompakt delta WebSocket doğrulaması
  const wsV3 = new WebSocket(`ws://127.0.0.1:${port}/`);
  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("Live Rust WS v3 timeout")), 5000);
    let sawV3State = false;
    wsV3.addEventListener("open", () => {
      wsV3.send(JSON.stringify({
        type: "join",
        vehicleId: "vehicle-medium-tank-m4",
        team: "axis",
        playerName: "LiveGateV3",
        protocolVersion: 3
      }));
    });
    wsV3.addEventListener("message", ev => {
      const msg = JSON.parse(ev.data);
      if (msg.type === "state") {
        sawV3State = true;
      } else if (msg.type === "state_delta_compact" && sawV3State) {
        clearTimeout(timer);
        resolve();
      }
    });
    wsV3.addEventListener("error", err => {
      clearTimeout(timer);
      reject(new Error(`WS v3 error: ${err?.message ?? "unknown"}`));
    });
  });
  wsV3.close();

  console.log("LIVE RUST SERVER GATE PASSED: HTTP + public/ + WS full match flow verified.");
} finally {
  serverProc.kill();
}
