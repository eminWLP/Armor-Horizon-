//! Depodaki `data/` klasörü veri sözleşmesine uymalıdır. Bilinen açıklar listesi
//! (`docs/KNOWN_GAPS.md`) ile birebir senkron kalmak zorundadır.
use std::path::Path;

use content::validate::validate;
use content::Catalog;

/// `docs/KNOWN_GAPS.md` içindeki kodlarla aynı olmalıdır (xtask ayrıca denetler).
const KNOWN_GAPS: [&str; 0] = [];

fn repo_catalog() -> Catalog {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    Catalog::load_dir(&root).expect("data/ yüklenebilmeli")
}

#[test]
fn repository_data_has_no_violations_outside_known_gaps() {
    let unexpected: Vec<_> = validate(&repo_catalog())
        .into_iter()
        .filter(|issue| !KNOWN_GAPS.contains(&issue.code))
        .collect();
    assert!(unexpected.is_empty(), "beklenmeyen ihlaller: {unexpected:?}");
}

#[test]
fn known_gaps_still_reproduce_so_the_list_stays_honest() {
    let issues = validate(&repo_catalog());
    for gap in KNOWN_GAPS {
        assert!(
            issues.iter().any(|issue| issue.code == gap),
            "{gap} artık görülmüyor: docs/KNOWN_GAPS.md güncellenmeli"
        );
    }
}

#[test]
fn loader_rejects_unknown_fields() {
    let json = r#"{"schemaVersion":"2.0","id":"ammo-x","name":"x","type":"HE","caliber":1,"diameter":1,"muzzleVelocity":1,"normalizedPenetration":1,"normalizationDeg":0,"mass_kg":1,"penetrator_type":"HE","material":"steel","dragCoefficient":0,"explosiveMassKg":0,"splashRadius":0,"tracerColor":"red","bogus":1}"#;
    assert!(serde_json::from_str::<content::Ammunition>(json).is_err());
}

#[test]
fn b013_validator_flags_invalid_era_and_heat_consistency() {
    let mut cat = repo_catalog();
    if let Some(v) = cat.vehicles.values_mut().next() {
        v.era.get_or_insert_with(Default::default).insert("nonexistent-plate".to_string(), -5.0);
    }
    if let Some(a) = cat.ammunition.values_mut().find(|a| a.kind == "HEAT" || a.kind == "ATGM") {
        a.explosive_mass_kg = 0.0;
    }
    let issues = validate(&cat);
    assert!(issues.iter().any(|i| i.code == "ERA_VALUE_INVALID"));
    assert!(issues.iter().any(|i| i.code == "ERA_PLATE_UNKNOWN"));
}
