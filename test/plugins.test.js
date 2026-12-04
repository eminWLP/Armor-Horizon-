import test from "node:test";
import assert from "node:assert/strict";
import { validatePluginManifest } from "../src/plugins/manifest.js";

test("plugin manifest requires API and content versions", () => {
  assert.throws(() => validatePluginManifest({ id: "broken" }), /Invalid plugin manifest/);
});

test("plugin manifest accepts versioned entrypoints", () => {
  const manifest = validatePluginManifest({
    id: "open-vehicle-pack",
    apiVersion: "1.0",
    contentSchemaVersion: "1.0",
    entrypoints: ["vehicles", "ammunition"]
  });
  assert.equal(manifest.entrypoints.length, 2);
});
