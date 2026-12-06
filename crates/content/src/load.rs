//! Veri yükleyici: `data/{vehicles,ammunition,maps}/*.json` dosyalarını okur.
//! Bozuk JSON ve yinelenen kimlik yükleme hatasıdır; sessiz üzerine yazma yoktur.
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

use crate::model::{Ammunition, MapDef, Vehicle};

/// Yükleme hatası: hangi dosya ve neden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadError {
    pub path: String,
    pub message: String,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

impl std::error::Error for LoadError {}

/// Kimlikleri benzersiz veri kataloğu.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Catalog {
    pub vehicles: BTreeMap<String, Vehicle>,
    pub ammunition: BTreeMap<String, Ammunition>,
    pub maps: BTreeMap<String, MapDef>,
}

impl Catalog {
    /// `data_root` altındaki üç klasörü okur.
    pub fn load_dir(data_root: &Path) -> Result<Catalog, LoadError> {
        let vehicles = read_json_dir::<Vehicle>(&data_root.join("vehicles"))?;
        let ammunition = read_json_dir::<Ammunition>(&data_root.join("ammunition"))?;
        let maps = read_json_dir::<MapDef>(&data_root.join("maps"))?;
        let mut catalog = Catalog::default();
        for vehicle in vehicles {
            insert_unique(&mut catalog.vehicles, vehicle.id.clone(), vehicle, "vehicles")?;
        }
        for ammo in ammunition {
            insert_unique(&mut catalog.ammunition, ammo.id.clone(), ammo, "ammunition")?;
        }
        for map in maps {
            insert_unique(&mut catalog.maps, map.id.clone(), map, "maps")?;
        }
        Ok(catalog)
    }
}

fn insert_unique<T>(map: &mut BTreeMap<String, T>, key: String, value: T, kind: &str) -> Result<(), LoadError> {
    if map.contains_key(&key) {
        return Err(LoadError {
            path: format!("{kind}/{key}"),
            message: "yinelenen kimlik".to_string(),
        });
    }
    map.insert(key, value);
    Ok(())
}

fn read_json_dir<T: DeserializeOwned>(dir: &Path) -> Result<Vec<T>, LoadError> {
    let entries = fs::read_dir(dir).map_err(|e| LoadError {
        path: dir.display().to_string(),
        message: e.to_string(),
    })?;
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
        .collect();
    paths.sort();
    let mut items = Vec::with_capacity(paths.len());
    for path in paths {
        let text = fs::read_to_string(&path).map_err(|e| LoadError {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        let item: T = serde_json::from_str(&text).map_err(|e| LoadError {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        items.push(item);
    }
    Ok(items)
}
