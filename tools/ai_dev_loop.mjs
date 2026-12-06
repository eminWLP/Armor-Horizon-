import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, statSync } from "node:fs";
import path from "node:path";

const GATES = [
  { name: "rust_ballistics_core", cmd: "cargo", args: ["test", "--manifest-path", "rust/ballistics_core/Cargo.toml"] },
  { name: "rust_armor_server", cmd: "cargo", args: ["test", "--manifest-path", "rust/armor_server/Cargo.toml"] },
  { name: "node_syntax_check", cmd: process.platform === "win32" ? "npm.cmd" : "npm", args: ["run", "check"] },
  { name: "browser_syntax_check", cmd: "node", args: ["--check", "public/game.js"] },
  { name: "asset_los_validate", cmd: process.platform === "win32" ? "npm.cmd" : "npm", args: ["run", "validate"] },
  { name: "replay_verify", cmd: process.platform === "win32" ? "npm.cmd" : "npm", args: ["run", "replay:verify"] },
  { name: "qa_fuzz_1000_ticks", cmd: process.platform === "win32" ? "npm.cmd" : "npm", args: ["run", "qa:fuzz"] },
  { name: "node_test_suite", cmd: process.platform === "win32" ? "npm.cmd" : "npm", args: ["test"] },
  { name: "godot_main_check", cmd: "godot_console.exe", args: ["--headless", "--path", ".", "--check-only", "--script", "res://main.gd"] },
  { name: "godot_server_check", cmd: "godot_console.exe", args: ["--headless", "--path", ".", "--check-only", "--script", "res://server.gd"] },
  { name: "godot_security_tests", cmd: "godot_console.exe", args: ["--headless", "--path", ".", "--script", "res://tests/godot/test_server_security.gd"] }
];

function collectFiles(dir, exts, out = []) {
  for (const entry of readdirSync(dir)) {
    const full = path.join(dir, entry);
    const st = statSync(full);
    if (st.isDirectory()) {
      if (entry === "target" || entry === "node_modules") continue;
      collectFiles(full, exts, out);
    } else if (exts.some(e => entry.endsWith(e))) {
      out.push(full);
    }
  }
  return out;
}

function scanTodoFixme() {
  const files = [
    ...collectFiles("src", [".js"]),
    ...collectFiles("public", [".js"]),
    ...collectFiles("rust", [".rs"]),
    "main.gd",
    "server.gd"
  ];
  const hits = [];
  for (const f of files) {
    const text = readFileSync(f, "utf8");
    if (/\b(TODO|FIXME)\b/.test(text)) hits.push(f);
  }
  return hits;
}

const started = performance.now();
const results = [];
let allOk = true;

for (const g of GATES) {
  const t0 = performance.now();
  try {
    execFileSync(g.cmd, g.args, { stdio: "pipe", shell: process.platform === "win32" && g.cmd.endsWith(".cmd") });
    results.push({ gate: g.name, ok: true, ms: Math.round(performance.now() - t0) });
  } catch (err) {
    allOk = false;
    results.push({
      gate: g.name,
      ok: false,
      ms: Math.round(performance.now() - t0),
      error: String(err.stderr || err.message || err).slice(0, 300)
    });
  }
}

const todoHits = scanTodoFixme();
if (todoHits.length > 0) allOk = false;
results.push({ gate: "zero_todo_fixme", ok: todoHits.length === 0, files: todoHits });

const report = {
  timestamp: new Date().toISOString(),
  ok: allOk,
  passed: results.filter(r => r.ok).length,
  total: results.length,
  durationMs: Math.round(performance.now() - started),
  gates: results
};

console.log(JSON.stringify(report, null, 2));
if (!allOk) process.exit(1);
