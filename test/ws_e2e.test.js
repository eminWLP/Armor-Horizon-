import test from "node:test";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";

test("WebSocket multiplayer E2E: catalog -> join(Modern) -> welcome -> control/ping/radio -> state", async () => {
  const port = 18091;
  const serverProc = spawn(process.execPath, ["src/server.js"], {
    env: { ...process.env, PORT: String(port) },
    stdio: ["ignore", "pipe", "pipe"]
  });

  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("Server boot timeout")), 4000);
    serverProc.stdout.on("data", chunk => {
      if (chunk.toString().includes(`127.0.0.1:${port}`)) {
        clearTimeout(timer);
        resolve();
      }
    });
  });

  try {
    const ws = new WebSocket(`ws://127.0.0.1:${port}/`);
    const messages = [];
    let playerId = null;

    await new Promise((resolve, reject) => {
      const timeout = setTimeout(() => reject(new Error("WS E2E timeout")), 4000);
      ws.addEventListener("message", ev => {
        const msg = JSON.parse(ev.data);
        messages.push(msg);

        if (msg.type === "catalog") {
          assert.ok(msg.vehicles.length >= 9);
          ws.send(JSON.stringify({
            type: "join",
            era: "Modern",
            vehicleTemplateId: "vehicle-mbt-leopard2a6",
            team: "axis",
            playerName: "E2E-Tester"
          }));
        } else if (msg.type === "welcome") {
          playerId = msg.playerId;
          assert.ok(playerId.startsWith("player-"));
          assert.equal(msg.map.id, "map-fulda-frontline");
          ws.send(JSON.stringify({
            type: "control",
            throttle: 1,
            steer: 0,
            aimYaw: 0,
            aimPitch: 0.01,
            fire: true
          }));
          ws.send(JSON.stringify({ type: "ping", position: { x: 10, y: 0, z: 10 }, kind: "waypoint" }));
          ws.send(JSON.stringify({ type: "radio", text: "Saldırın!" }));
        } else if (msg.type === "state" && playerId && messages.some(m => m.type === "radio")) {
          const me = msg.snapshot.vehicles.find(v => v.id === playerId);
          assert.ok(me);
          assert.equal(me.name, "Leopard 2A6");
          clearTimeout(timeout);
          resolve();
        }
      });
      ws.addEventListener("error", err => reject(err));
    });

    ws.close();
  } finally {
    serverProc.kill("SIGTERM");
  }
});
