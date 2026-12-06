import test from "node:test";
import assert from "node:assert/strict";
import { AppError, GlobalErrorHandler } from "../src/core/error_handler.js";

test("GlobalErrorHandler captures AppError and unknown errors with bounded ring buffer", () => {
  const logs = [];
  const handler = new GlobalErrorHandler({ maxEntries: 3, logger: msg => logs.push(msg) });

  const r1 = handler.capture(new AppError("Geçersiz araç kimliği", { code: "ERR_VALIDATION", statusCode: 400 }), { source: "http" });
  handler.capture(new Error("Beklenmeyen ağ kesintisi"), { source: "ws" });
  handler.capture("string-failure", { source: "sim_tick" });
  handler.capture(new Error("Dördüncü hata"), { source: "sim_tick" });

  assert.equal(r1.code, "ERR_VALIDATION");
  assert.equal(r1.statusCode, 400);
  const summary = handler.getSummary();
  assert.equal(summary.totalErrors, 4);
  assert.equal(summary.bySource.sim_tick, 2);
  assert.equal(summary.recent.length, 3);
  assert.equal(logs.length, 4);
});

test("GlobalErrorHandler.toHttpPayload hides 500 internal details and wrapHttpHandler catches async throws", async () => {
  const handler = new GlobalErrorHandler({ logger: () => {} });
  const wrapped = handler.wrapHttpHandler(async () => {
    throw new Error("DB connection secret=12345");
  });

  let status = 0;
  let bodyText = "";
  const mockRes = {
    headersSent: false,
    writableEnded: false,
    writeHead(code) { status = code; },
    end(txt) { bodyText = txt; this.writableEnded = true; }
  };

  await wrapped({}, mockRes);
  assert.equal(status, 500);
  const parsed = JSON.parse(bodyText);
  assert.equal(parsed.ok, false);
  assert.equal(parsed.error.code, "ERR_INTERNAL");
  assert.ok(!parsed.error.message.includes("secret=12345"), "500 response must not leak internal error details");
});
