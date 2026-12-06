import { execFileSync, spawn } from "node:child_process";
import path from "node:path";

// Faz 3 kapısı: Godot 4.7 headless istemcisinin yetkili Rust sunucuya karşı maçı tamamlaması.
execFileSync("cargo", ["build", "-p", "server", "--locked"], { stdio: "inherit" });

const port = 18093;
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
  });

  execFileSync(
    "godot_console.exe",
    ["--headless", "--path", ".", "--script", "tests/godot/test_rust_server_match.gd", "--", `--port=${port}`],
    { stdio: "inherit" }
  );
} finally {
  serverProc.kill();
}
