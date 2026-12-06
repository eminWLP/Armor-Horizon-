//! Armor Horizon veri sözleşmesi (schemaVersion 2.0).
//! `model.rs`: alanlar (bilinmeyen alan reddedilir). `load.rs`: JSON okuma.
//! `validate.rs`: kurallar ve kod listesi.
#![deny(unsafe_code)]

pub mod i18n;
pub mod load;
pub mod model;
pub mod plugin;
pub mod validate;

pub use i18n::{translate, Locale, I18N_ENTRIES};
pub use load::{Catalog, LoadError};
pub use model::*;
pub use plugin::{validate_plugin_manifest, PluginError, PluginManifest};
