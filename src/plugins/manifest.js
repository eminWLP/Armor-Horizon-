export function validatePluginManifest(manifest) {
  if (!manifest.id || !manifest.apiVersion || !manifest.contentSchemaVersion) {
    throw new Error("Invalid plugin manifest");
  }
  if (!manifest.entrypoints || !Array.isArray(manifest.entrypoints)) {
    throw new Error("Plugin entrypoints must be an array");
  }
  return manifest;
}
