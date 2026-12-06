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
}
