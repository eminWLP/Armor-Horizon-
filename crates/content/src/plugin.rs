//! Eklenti (plugin) manifest doğrulayıcısı (AUDIT Y10).
use serde::Deserialize;
use std::fmt;

const SUPPORTED_ENTRYPOINTS: [&str; 3] = ["vehicles", "ammunition", "maps"];

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PluginManifest {
    pub id: String,
    pub api_version: String,
    pub content_schema_version: String,
    pub entrypoints: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PluginError {
    MissingField(&'static str),
    InvalidVersionFormat(&'static str),
    EmptyEntrypoints,
    UiEntrypointDisabled,
    UnsupportedEntrypoint(String),
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PluginError::MissingField(field) => write!(f, "Eksik eklenti alanı: {field}"),
            PluginError::InvalidVersionFormat(field) => write!(f, "Geçersiz sürüm biçimi: {field}"),
            PluginError::EmptyEntrypoints => write!(f, "Eklenti entrypoints boş olamaz"),
            PluginError::UiEntrypointDisabled => {
                write!(f, "Korumalı yükleyici olmadan UI eklenti giriş noktası kapalıdır")
            }
            PluginError::UnsupportedEntrypoint(ep) => write!(f, "Desteklenmeyen eklenti giriş noktası: {ep}"),
        }
    }
}

impl std::error::Error for PluginError {}

fn is_major_minor(s: &str) -> bool {
    let Some((maj, min)) = s.split_once('.') else {
        return false;
    };
    !maj.is_empty()
        && !min.is_empty()
        && maj.bytes().all(|b| b.is_ascii_digit())
        && min.bytes().all(|b| b.is_ascii_digit())
}

/// Eklenti manifestini sözleşmeye göre doğrular.
pub fn validate_plugin_manifest(manifest: &PluginManifest) -> Result<(), PluginError> {
    if manifest.id.trim().is_empty() {
        return Err(PluginError::MissingField("id"));
    }
    if manifest.api_version.trim().is_empty() {
        return Err(PluginError::MissingField("apiVersion"));
    }
    if manifest.content_schema_version.trim().is_empty() {
        return Err(PluginError::MissingField("contentSchemaVersion"));
    }
    if !is_major_minor(&manifest.api_version) {
        return Err(PluginError::InvalidVersionFormat("apiVersion"));
    }
    if !is_major_minor(&manifest.content_schema_version) {
        return Err(PluginError::InvalidVersionFormat("contentSchemaVersion"));
    }
    if manifest.entrypoints.is_empty() {
        return Err(PluginError::EmptyEntrypoints);
    }
    for ep in &manifest.entrypoints {
        if ep == "ui" {
            return Err(PluginError::UiEntrypointDisabled);
        }
        if !SUPPORTED_ENTRYPOINTS.contains(&ep.as_str()) {
            return Err(PluginError::UnsupportedEntrypoint(ep.clone()));
        }
    }
    Ok(())
}

/// Veri paketi (mod) klasöründen `manifest.json` ve `Catalog` yükleyip doğrular (B-130).
pub fn load_mod_pack(mod_dir: &std::path::Path) -> Result<(PluginManifest, crate::Catalog), String> {
    let manifest_path = mod_dir.join("manifest.json");
    let raw = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let manifest: PluginManifest = serde_json::from_str(&raw)
        .map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    validate_plugin_manifest(&manifest).map_err(|e| e.to_string())?;
    let catalog = crate::Catalog::load_dir(mod_dir).map_err(|e| e.to_string())?;
    Ok((manifest, catalog))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_manifest_is_accepted() {
        let m = PluginManifest {
            id: "pack-wwii".to_string(),
            api_version: "1.0".to_string(),
            content_schema_version: "2.0".to_string(),
            entrypoints: vec!["vehicles".to_string(), "ammunition".to_string()],
        };
        assert_eq!(validate_plugin_manifest(&m), Ok(()));
    }

    #[test]
    fn ui_entrypoint_is_rejected_without_sandbox() {
        let m = PluginManifest {
            id: "bad-ui".to_string(),
            api_version: "1.0".to_string(),
            content_schema_version: "2.0".to_string(),
            entrypoints: vec!["ui".to_string()],
        };
        assert_eq!(validate_plugin_manifest(&m), Err(PluginError::UiEntrypointDisabled));
    }

    #[test]
    fn invalid_version_and_unsupported_entrypoint_are_rejected() {
        let bad_ver = PluginManifest {
            id: "bad-ver".to_string(),
            api_version: "1".to_string(),
            content_schema_version: "2.0".to_string(),
            entrypoints: vec!["maps".to_string()],
        };
        assert_eq!(
            validate_plugin_manifest(&bad_ver),
            Err(PluginError::InvalidVersionFormat("apiVersion"))
        );

        let bad_ep = PluginManifest {
            id: "bad-ep".to_string(),
            api_version: "1.0".to_string(),
            content_schema_version: "2.0".to_string(),
            entrypoints: vec!["kernel".to_string()],
        };
        assert_eq!(
            validate_plugin_manifest(&bad_ep),
            Err(PluginError::UnsupportedEntrypoint("kernel".to_string()))
        );
    }

    #[test]
    fn b130_valid_mod_pack_loads_and_validates_schema() {
        let dir = std::env::temp_dir().join("armor_horizon_b130_mod_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("vehicles")).expect("mkdir");
        std::fs::create_dir_all(dir.join("ammunition")).expect("mkdir");
        std::fs::create_dir_all(dir.join("maps")).expect("mkdir");
        std::fs::write(
            dir.join("manifest.json"),
            r#"{"id":"mod-sample","apiVersion":"1.0","contentSchemaVersion":"2.0","entrypoints":["vehicles"]}"#,
        )
        .expect("manifest");
        let (manifest, _cat) = load_mod_pack(&dir).expect("mod pack yuklenmeli");
        assert_eq!(manifest.id, "mod-sample");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
