const SUPPORTED_ENTRYPOINTS = new Set(["vehicles", "ammunition", "maps"]);
const VERSION_PATTERN = /^[0-9]+\.[0-9]+$/;

export function validatePluginManifest(manifest) {
  if (!manifest || !manifest.id || !manifest.apiVersion || !manifest.contentSchemaVersion) {
    throw new Error("Invalid plugin manifest");
  }
  if (!VERSION_PATTERN.test(manifest.apiVersion) || !VERSION_PATTERN.test(manifest.contentSchemaVersion)) {
    throw new Error("Invalid plugin version format");
  }
  if (!manifest.entrypoints || !Array.isArray(manifest.entrypoints) || manifest.entrypoints.length === 0) {
    throw new Error("Plugin entrypoints must be a non-empty array");
  }
  for (const ep of manifest.entrypoints) {
    if (ep === "ui") {
      throw new Error("UI plugin entrypoint is disabled without a sandboxed loader");
    }
    if (!SUPPORTED_ENTRYPOINTS.has(ep)) {
      throw new Error(`Unsupported plugin entrypoint: ${ep}`);
    }
  }
  return manifest;
}
