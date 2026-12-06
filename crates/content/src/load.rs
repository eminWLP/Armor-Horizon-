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

/// Harita editöründen gelen JSON metnini şema ve temel kurallara göre doğrular (B-129).
pub fn parse_and_validate_map_json(raw: &str) -> Result<MapDef, String> {
    let map: MapDef = serde_json::from_str(raw).map_err(|e| format!("json hatasi: {e}"))?;
    if map.schema_version != "2.0" {
        return Err("schemaVersion 2.0 olmalidir".to_string());
    }
    if map.id.trim().is_empty() {
        return Err("harita id bos olamaz".to_string());
    }
    let has_allies = map.spawn_points.iter().any(|s| s.team == crate::model::Team::Allies);
    let has_axis = map.spawn_points.iter().any(|s| s.team == crate::model::Team::Axis);
    if !has_allies || !has_axis {
        return Err("her iki takim icin en az bir dogus noktasi gerekir".to_string());
    }
    if !(map.size.width > 0.0 && map.size.depth > 0.0) {
        return Err("harita boyutlari pozitif olmalidir".to_string());
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b129_custom_map_json_is_validated_by_schema() {
        let ok_json = r#"{
          "schemaVersion": "2.0",
          "id": "map-editor-proto",
          "name": "Editor Proto",
          "period": "Modern",
          "size": { "width": 800.0, "depth": 800.0 },
          "matchRules": { "maxTickets": 1000.0, "ticketBleedPerSecond": 4.0, "respawnSeconds": 5.0, "maxMatchSeconds": 600.0 },
          "capturePoints": [{ "id": "cap-a", "label": "A", "position": { "x": 0.0, "y": 0.0, "z": 0.0 }, "radius": 30.0 }],
          "spawnPoints": [
            { "id": "sa", "position": { "x": -300.0, "y": 0.0, "z": 0.0 }, "forward": { "x": 1.0, "y": 0.0, "z": 0.0 }, "team": "allies" },
            { "id": "sb", "position": { "x": 300.0, "y": 0.0, "z": 0.0 }, "forward": { "x": -1.0, "y": 0.0, "z": 0.0 }, "team": "axis" }
          ],
          "obstacles": []
        }"#;
        let map = parse_and_validate_map_json(ok_json).expect("gecerli harita kabul edilmeli");
        assert_eq!(map.id, "map-editor-proto");
        assert!(parse_and_validate_map_json(r#"{"schemaVersion":"1.0","id":"x"}"#).is_err());
    }
}
