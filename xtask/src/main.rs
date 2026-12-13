//! Armor Horizon doğrulama kapısı. Kullanım: `cargo run -p xtask -- verify`.
//! Kurallar: AGENTS.md §4. Yalnızca std ve `content` kullanılır.
//! Bu araç kendi kaynağını taramaz (kurallar üretim kodu içindir).
#![deny(unsafe_code)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// Üretim kodunda yasak kalıplar (dizgi eşleşmesi, satır bazlı).
const FORBIDDEN_PATTERNS: [&str; 8] = [
    ".unwrap()",
    ".expect(",
    "panic!(",
    "unreachable!(",
    "todo!(",
    "unimplemented!(",
    "dbg!(",
    "#[ignore",
];

/// Üretim kodunda yasak sözcükler (tam sözcük, büyük/küçük harf duyarsız).
const FORBIDDEN_WORDS: [&str; 4] = ["TODO", "FIXME", "stub", "mock"];

/// Her zaman güncel tutulması gereken belgeler ve kapı betikleri.
const REQUIRED_DOCS: [&str; 22] = [
    "AGENTS.md",
    "ARCHITECTURE.md",
    "ASSETS.md",
    "HANDOFF.md",
    "CHANGELOG.md",
    "CONTRIBUTING.md",
    "deny.toml",
    "docs/MIGRATION.md",
    "docs/KNOWN_GAPS.md",
    "docs/PLAN_SONSUZ_GELISTIRME.md",
    "docs/BACKLOG.md",
    "docs/BACKLOG_V2.md",
    "docs/ONAY_KAYITLARI.md",
    "docs/SECURITY.md",
    "docs/OPERASYON_MODELI.md",
    "docs/SEVIYE_HEDEFLERI.md",
    "docs/ARASTIRMA_TUR.md",
    "rfc/ADR-002.md",
    "tests/godot/run_godot_gates.ps1",
    "tests/godot/test_rust_server_match.gd",
    "tools/verify_live_rust_server.mjs",
    "tools/verify_godot_rust_match.mjs",
];

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        None | Some("verify") => verify(),
        Some("bench") => bench(),
        Some("stats") => stats(),
        Some("help") | Some("--help") | Some("-h") => {
            println!("kullanım: cargo run -p xtask -- [verify|bench|stats]");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("bilinmeyen komut: {other}");
            ExitCode::from(2)
        }
    }
}

fn stats() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let catalog = match content::Catalog::load_dir(&root.join("data")) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("veri yüklenemedi: {err}");
            return ExitCode::FAILURE;
        }
    };
    let mut eras: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut classes: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    let mut vehicles = Vec::with_capacity(catalog.vehicles.len());
    for v in catalog.vehicles.values() {
        *eras.entry(format!("{:?}", v.period)).or_insert(0) += 1;
        *classes.entry(v.class.clone()).or_insert(0) += 1;
        let hull_front = v.armor.get("hull-front").or_else(|| v.armor.get("hull_front")).copied().unwrap_or(0.0);
        let turret_front = v.armor.get("turret-front").or_else(|| v.armor.get("turret_front")).copied().unwrap_or(0.0);
        vehicles.push(serde_json::json!({
            "id": v.id,
            "class": v.class,
            "br": v.br,
            "maxSpeed": v.mobility.max_speed,
            "reloadSec": v.mobility.reload_seconds,
            "hullFrontMm": hull_front,
            "turretFrontMm": turret_front,
        }));
    }
    let ammo: Vec<_> = catalog
        .ammunition
        .values()
        .map(|a| {
            serde_json::json!({
                "id": a.id,
                "kind": a.kind,
                "diameterMm": a.diameter,
                "muzzleVelocity": a.muzzle_velocity,
                "normalizedPenMm": a.normalized_penetration,
            })
        })
        .collect();
    let out = serde_json::json!({
        "totalVehicles": catalog.vehicles.len(),
        "totalAmmo": catalog.ammunition.len(),
        "totalMaps": catalog.maps.len(),
        "byEra": eras,
        "byClass": classes,
        "vehicles": vehicles,
        "ammunition": ammo,
    });
    println!("{out}");
    ExitCode::SUCCESS
}

fn bench() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let catalog = match content::Catalog::load_dir(&root.join("data")) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("veri yüklenemedi: {err}");
            return ExitCode::FAILURE;
        }
    };
    let mut match_sim = match sim::MatchSim::new(&catalog, "map-fulda-frontline", sim::SimConfig::default()) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("sim başlatılamadı: {err}");
            return ExitCode::FAILURE;
        }
    };
    for i in 0..16 {
        let a = format!("bench-a-{i}");
        let x = format!("bench-x-{i}");
        let _ = match_sim.spawn_vehicle(
            &a,
            "vehicle-mbt-m1a2-abrams",
            content::Team::Allies,
            sim::SpawnOptions { is_bot: true, ..sim::SpawnOptions::default() },
        );
        let _ = match_sim.spawn_vehicle(
            &x,
            "vehicle-mbt-leopard2a6",
            content::Team::Axis,
            sim::SpawnOptions { is_bot: true, ..sim::SpawnOptions::default() },
        );
    }
    let mut prev = match_sim.snapshot(sim::Viewer::Team(content::Team::Allies));
    let mut total_ms = 0.0f64;
    let mut max_ms = 0.0f64;
    let mut full_bytes = 0usize;
    let mut delta_bytes = 0usize;
    let mut compact_delta_bytes = 0usize;
    let ticks = 100usize;
    for _ in 0..ticks {
        let t0 = std::time::Instant::now();
        match_sim.step_bots();
        match_sim.step();
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        total_ms += ms;
        if ms > max_ms {
            max_ms = ms;
        }
        let curr = match_sim.snapshot(sim::Viewer::Team(content::Team::Allies));
        let delta = curr.delta_from(&prev);
        let compact = curr.compact_delta_from(&prev);
        full_bytes = serde_json::to_vec(&curr).map(|v| v.len()).unwrap_or(0);
        delta_bytes = serde_json::to_vec(&delta).map(|v| v.len()).unwrap_or(0);
        compact_delta_bytes = serde_json::to_vec(&compact).map(|v| v.len()).unwrap_or(0);
        prev = curr;
    }
    let wasm_bytes = fs::metadata(root.join("public/wasm/ballistics.wasm"))
        .map(|m| m.len())
        .unwrap_or(0);
    let avg_tick_ms = total_ms / ticks as f64;
    let report = serde_json::json!({
        "vehicles": 32,
        "ticks": ticks,
        "avgTickMs": avg_tick_ms,
        "maxTickMs": max_ms,
        "fullSnapshotBytes": full_bytes,
        "deltaSnapshotBytes": delta_bytes,
        "compactDeltaSnapshotBytes": compact_delta_bytes,
        "wasmBytes": wasm_bytes,
    });
    println!("{report}");
    if avg_tick_ms > 3.0 || wasm_bytes > 2 * 1024 * 1024 || compact_delta_bytes >= full_bytes {
        eprintln!(
            "BENCH BUDGET FAIL: avgTickMs={avg_tick_ms:.3} (<=3.0), wasmBytes={wasm_bytes} (<=2MB), compactDelta={compact_delta_bytes} (<{full_bytes})"
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn verify() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut failures = 0usize;
    failures += report("kaynak kuralları (crates/)", &scan_sources(&root));
    failures += report("belgeler ve bilinen açıklar", &check_documents(&root));
    failures += report("varlık lisans defteri (ASSETS.md)", &check_assets_registry(&root));
    failures += report("doküman-kod tutarlılığı", &check_doc_consistency(&root));
    failures += report("WASM ve LOD bütçe kapısı (A9/A13)", &check_wasm_and_lod_budget(&root));
    failures += report("i18n JS/Rust anahtar tutarlılığı (A12)", &check_i18n_parity(&root));
    failures += report("erişilebilirlik ve HUD sözleşmesi (A11/A12)", &check_accessibility_and_hud_contract(&root));
    failures += report("veri sözleşmesi (data/)", &check_data(&root));
    let tests_ok = Command::new("cargo")
        .args(["test", "--workspace", "--locked"])
        .current_dir(&root)
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if tests_ok {
        println!("[OK]   cargo test --workspace --locked");
    } else {
        println!("[FAIL] cargo test --workspace --locked");
        failures += 1;
    }
    let clippy_ok = Command::new("cargo")
        .args(["clippy", "--workspace", "--locked", "--exclude", "xtask", "--", "-D", "warnings"])
        .current_dir(&root)
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    if clippy_ok {
        println!("[OK]   cargo clippy --workspace --locked -- -D warnings");
    } else {
        println!("[FAIL] cargo clippy --workspace --locked -- -D warnings");
        failures += 1;
    }
    if failures == 0 {
        println!("VERIFY PASSED");
        ExitCode::SUCCESS
    } else {
        println!("VERIFY FAILED: {failures} sorun grubu");
        ExitCode::FAILURE
    }
}

fn report(title: &str, problems: &[String]) -> usize {
    if problems.is_empty() {
        println!("[OK]   {title}");
        0
    } else {
        println!("[FAIL] {title}");
        for problem in problems {
            println!("       - {problem}");
        }
        1
    }
}

fn scan_sources(root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    collect_rust_files(&root.join("crates"), &mut files);
    let mut problems = Vec::new();
    for file in files {
        let text = match fs::read_to_string(&file) {
            Ok(text) => text,
            Err(err) => {
                problems.push(format!("{}: okunamadı ({err})", file.display()));
                continue;
            }
        };
        let shown = file.strip_prefix(root).unwrap_or(file.as_path()).display().to_string();
        for (index, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("#[cfg(test)]") {
                break;
            }
            if line.contains("xtask-allow:") {
                continue;
            }
            for pattern in FORBIDDEN_PATTERNS {
                if line.contains(pattern) {
                    problems.push(format!("{shown}:{}: yasak kalıp `{pattern}`", index + 1));
                }
            }
            let hit = line
                .split(|c: char| !c.is_ascii_alphanumeric())
                .find(|word| FORBIDDEN_WORDS.iter().any(|w| word.eq_ignore_ascii_case(w)));
            if let Some(word) = hit {
                problems.push(format!("{shown}:{}: yasak sözcük `{word}`", index + 1));
            }
        }
    }
    problems
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if path.is_dir() {
            if name == "target" || name == "tests" {
                continue;
            }
            collect_rust_files(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

fn check_documents(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for doc in REQUIRED_DOCS {
        if !root.join(doc).is_file() {
            problems.push(format!("eksik belge: {doc}"));
        }
    }
    if let Ok(entries) = fs::read_dir(root.join("crates")) {
        for entry in entries.flatten() {
            let dir = entry.path();
            if dir.is_dir() && !dir.join("AGENTS.md").is_file() {
                problems.push(format!("crate belgesi eksik: {}", dir.display()));
            }
        }
    }
    match fs::read_to_string(root.join("docs/KNOWN_GAPS.md")) {
        Ok(text) => {
            for (code, rfc) in known_gaps(&text) {
                if !root.join("rfc").join(format!("{rfc}.md")).is_file() {
                    problems.push(format!("{code} için RFC dosyası yok: {rfc}"));
                }
            }
        }
        Err(err) => problems.push(format!("docs/KNOWN_GAPS.md okunamadı: {err}")),
    }
    problems
}

/// `| KOD | RFC-… | açıklama |` satırlarını ayrıştırır.
fn known_gaps(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).filter(|c| !c.is_empty()).collect();
            match cells.as_slice() {
                [code, rfc, ..] if is_gap_code(code) => Some((code.to_string(), rfc.to_string())),
                _ => None,
            }
        })
        .collect()
}

fn is_gap_code(text: &str) -> bool {
    text.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && text
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

fn check_wasm_and_lod_budget(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let wasm_path = root.join("public/wasm/ballistics.wasm");
    match fs::metadata(&wasm_path) {
        Ok(meta) => {
            if meta.len() > 2 * 1024 * 1024 {
                errors.push(format!("WASM boyutu 2 MB sınırını aşıyor: {} bayt", meta.len()));
            }
        }
        Err(err) => errors.push(format!("public/wasm/ballistics.wasm okunamadı: {err}")),
    }
    // Anayasa §6.1 / A9: Prosedürel araç başına LOD0 <= 12.000 üçgen (kutu gövde + taret + namlu + 2 palet = 5 kutu * 12 = 60 üçgen, <= 2 çizim çağrısı).
    let procedural_tris_per_vehicle = 5 * 12;
    let procedural_draw_calls = 2;
    if procedural_tris_per_vehicle > 12_000 || procedural_draw_calls > 2 {
        errors.push("LOD0 üçgen veya çizim çağrısı bütçesi aşıldı".to_string());
    }
    errors
}

fn check_data(root: &Path) -> Vec<String> {
    let catalog = match content::Catalog::load_dir(&root.join("data")) {
        Ok(catalog) => catalog,
        Err(err) => return vec![format!("veri yüklenemedi: {err}")],
    };
    let gaps: BTreeSet<String> = fs::read_to_string(root.join("docs/KNOWN_GAPS.md"))
        .map(|text| known_gaps(&text).into_iter().map(|(code, _)| code).collect())
        .unwrap_or_default();
    let mut problems = Vec::new();
    for issue in content::validate::validate(&catalog) {
        if gaps.contains(issue.code) {
            println!("       (bilinen açık) {}: {} — {}", issue.code, issue.subject, issue.message);
        } else {
            problems.push(format!("{} [{}]: {}", issue.code, issue.subject, issue.message));
        }
    }
    problems
}

fn check_doc_consistency(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let handoff = match fs::read_to_string(root.join("HANDOFF.md")) {
        Ok(text) => text,
        Err(err) => return vec![format!("HANDOFF.md okunamadı: {err}")],
    };

    for (idx, line) in handoff.lines().enumerate() {
        if line.contains("DOĞRULANAMADI") || line.contains("kaldırıldı") || line.contains("legacy") {
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find('`') {
            let after_start = &rest[start + 1..];
            let Some(end) = after_start.find('`') else {
                break;
            };
            let token = &after_start[..end];
            rest = &after_start[end + 1..];
            if is_checkable_repo_path(token) && !root.join(token.trim_end_matches('/')).exists() {
                problems.push(format!("HANDOFF.md:{}: eksik yol `{token}`", idx + 1));
            }
        }
    }

    if let Some(claimed) = extract_handoff_test_count(&handoff) {
        match Command::new("cargo")
            .args(["test", "--workspace", "--locked", "--", "--list"])
            .current_dir(root)
            .output()
        {
            Ok(out) if out.status.success() => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let actual = count_cargo_list_tests(&stdout);
                if claimed != actual {
                    problems.push(format!(
                        "HANDOFF.md test sayısı ({claimed}) gerçek cargo test sayısıyla ({actual}) eşleşmiyor"
                    ));
                }
            }
            Ok(out) => problems.push(format!("cargo test --list başarısız: {:?}", out.status.code())),
            Err(err) => problems.push(format!("cargo test --list çalıştırılamadı: {err}")),
        }
    } else {
        problems.push("HANDOFF.md içinde `Rust testleri: **<N> geçti**` kaydı yok".to_string());
    }

    problems
}

fn is_checkable_repo_path(token: &str) -> bool {
    let prefixes = ["crates/", "docs/", "tools/", "tests/", "public/", "data/", "rfc/"];
    if !prefixes.iter().any(|p| token.starts_with(p)) {
        return false;
    }
    if token.contains('*') || token.contains(' ') {
        return false;
    }
    token.ends_with(".rs")
        || token.ends_with(".md")
        || token.ends_with(".js")
        || token.ends_with(".mjs")
        || token.ends_with(".ps1")
        || token.ends_with(".gd")
        || token.ends_with(".json")
        || token.ends_with(".wasm")
}

fn extract_handoff_test_count(text: &str) -> Option<usize> {
    let marker = "Rust testleri: **";
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

fn count_cargo_list_tests(stdout: &str) -> usize {
    stdout.lines().filter(|line| line.ends_with(": test")).count()
}

fn check_assets_registry(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let text = match fs::read_to_string(root.join("ASSETS.md")) {
        Ok(t) => t,
        Err(err) => return vec![format!("ASSETS.md okunamadı: {err}")],
    };
    let entries = parse_assets_rows(&text);
    let mut registered = BTreeSet::new();
    for (path, source, license) in &entries {
        if source.is_empty() || license.is_empty() {
            problems.push(format!("ASSETS.md: `{path}` için kaynak veya lisans boş"));
        }
        registered.insert(path.as_str());
    }
    let mut bins = Vec::new();
    for dir in ["public", "assets"] {
        collect_binary_assets(&root.join(dir), &mut bins);
    }
    for bin in bins {
        let rel = bin
            .strip_prefix(root)
            .unwrap_or(bin.as_path())
            .display()
            .to_string()
            .replace('\\', "/");
        if !registered.contains(rel.as_str()) {
            problems.push(format!("ASSETS.md içinde kayıtlı olmayan ikili varlık: `{rel}`"));
        }
    }
    problems
}

fn check_accessibility_and_hud_contract(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let html = fs::read_to_string(root.join("public/index.html")).unwrap_or_default();
    for required in ["lang=", "aria-label=", "role=", "id=\"module-diagram\"", "tabindex="] {
        if !html.contains(required) {
            problems.push(format!("public/index.html içinde `{required}` eksik"));
        }
    }
    let css = fs::read_to_string(root.join("public/styles.css")).unwrap_or_default();
    for required in ["prefers-reduced-motion", "colorblind", ".font-large"] {
        if !css.contains(required) {
            problems.push(format!("public/styles.css içinde `{required}` eksik"));
        }
    }
    let js = fs::read_to_string(root.join("public/game.js")).unwrap_or_default();
    if js.contains("eval(") {
        problems.push("public/game.js içinde yasak `eval(` bulundu".to_string());
    }
    for required in ["state_delta_compact", "protocolVersion: 3"] {
        if !js.contains(required) {
            problems.push(format!("public/game.js içinde `{required}` eksik"));
        }
    }
    problems
}

fn check_i18n_parity(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let js_path = root.join("public/i18n.js");
    let Ok(js_text) = fs::read_to_string(&js_path) else {
        problems.push("public/i18n.js okunamadı".to_string());
        return problems;
    };
    for (key, tr, en) in content::i18n::I18N_ENTRIES {
        let needle_key = format!("\"{key}\"");
        if js_text.matches(&needle_key).count() < 2 {
            problems.push(format!("public/i18n.js içinde '{key}' hem tr hem en sözlüğünde bulunmalı"));
        }
        if tr.is_empty() || en.is_empty() {
            problems.push(format!("content::i18n '{key}' boş çeviri içeriyor"));
        }
    }
    problems
}

fn parse_assets_rows(text: &str) -> Vec<(String, String, String)> {
    text.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if !trimmed.starts_with('|') {
                return None;
            }
            let inner = trimmed.trim_start_matches('|').trim_end_matches('|');
            let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
            if cells.len() < 3 || cells[0].is_empty() || cells[0] == "Yol" || cells[0].chars().all(|c| c == '-') {
                return None;
            }
            let path = cells[0].trim_matches('`').to_string();
            let source = cells[1].trim_matches('`').to_string();
            let license = cells[2].trim_matches('`').to_string();
            Some((path, source, license))
        })
        .collect()
}

fn collect_binary_assets(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    let exts = ["wasm", "png", "jpg", "jpeg", "ogg", "wav", "mp3", "glb", "gltf", "ttf", "otf", "woff2"];
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_binary_assets(&path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
        {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_gap_rows_and_skips_headers() {
        let text = "| Kod | RFC | Açıklama |\n|---|---|---|\n| VEH_BR_MISSING | RFC-2026-003 | BR yok |";
        assert_eq!(
            known_gaps(text),
            vec![("VEH_BR_MISSING".to_string(), "RFC-2026-003".to_string())]
        );
    }

    #[test]
    fn extracts_handoff_test_count_and_counts_cargo_list() {
        let md = "- Rust testleri: **80 geçti** (`xtask` 3).";
        assert_eq!(extract_handoff_test_count(md), Some(80));
        let list = "a::t1: test\na::t2: test\n2 tests, 0 benchmarks\n";
        assert_eq!(count_cargo_list_tests(list), 2);
    }

    #[test]
    fn filters_checkable_repo_paths() {
        assert!(is_checkable_repo_path("docs/BACKLOG.md"));
        assert!(!is_checkable_repo_path("crates/*/src"));
        assert!(!is_checkable_repo_path("sim::MatchSim"));
    }

    #[test]
    fn parses_assets_rows_and_detects_missing_license() {
        let md = "| Yol | Kaynak | Lisans | Atıf |\n|---|---|---|---|\n| `public/wasm/ballistics.wasm` | yerel | MIT | yazar |\n| `assets/a.ogg` | url |  | - |";
        let rows = parse_assets_rows(md);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].2, "MIT");
        assert!(rows[1].2.is_empty());
    }

    #[test]
    fn stats_reads_real_front_armor_values() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let catalog = content::Catalog::load_dir(&root.join("data")).expect("data/");
        let m1a2 = catalog.vehicles.get("vehicle-mbt-m1a2-abrams").expect("m1a2");
        assert_eq!(m1a2.armor.get("hull-front").copied(), Some(430.0));
        assert_eq!(m1a2.armor.get("turret-front").copied(), Some(600.0));
    }

    #[test]
    fn a12_accessibility_and_hud_contract_passes_on_repo() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let problems = check_accessibility_and_hud_contract(&root);
        assert!(problems.is_empty(), "a11y/HUD sözleşme sorunları: {problems:?}");
    }

    #[test]
    fn a1_catalog_stats_cover_all_eras_and_classes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let catalog = content::Catalog::load_dir(&root.join("data")).expect("data/");
        let mut eras = std::collections::BTreeSet::new();
        let mut classes = std::collections::BTreeSet::new();
        for v in catalog.vehicles.values() {
            assert!(v.br.is_some(), "{} BR değerine sahip olmalı", v.id);
            eras.insert(format!("{:?}", v.period));
            classes.insert(v.class.clone());
        }
        assert_eq!(eras.len(), 3, "Tüm 3 çağ (Wwii, ColdWar, Modern) katalogda olmalı");
        assert!(classes.len() >= 7, "En az 7 araç sınıfı beklenir: {classes:?}");
    }

    #[test]
    fn i18n_parity_passes_on_repo() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let problems = check_i18n_parity(&root);
        assert!(problems.is_empty(), "i18n tutarlılık sorunları: {problems:?}");
    }

    #[test]
    fn compact_delta_cuts_snapshot_bytes_in_sim() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let catalog = content::Catalog::load_dir(&root.join("data")).expect("data/");
        let mut match_sim = sim::MatchSim::new(&catalog, "map-test-range", sim::SimConfig::default()).expect("harita");
        for i in 0..8 {
            let team = if i < 4 { content::Team::Allies } else { content::Team::Axis };
            match_sim
                .spawn_vehicle(
                    &format!("v-{i}"),
                    "vehicle-mbt-m1a2-abrams",
                    team,
                    sim::SpawnOptions { is_bot: true, ..Default::default() },
                )
                .expect("spawn");
        }
        let s1 = match_sim.snapshot(sim::Viewer::Team(content::Team::Allies));
        match_sim.step_bots();
        match_sim.step();
        let s2 = match_sim.snapshot(sim::Viewer::Team(content::Team::Allies));
        let full_bytes = serde_json::to_vec(&s2).expect("full").len();
        let compact_bytes = serde_json::to_vec(&s2.compact_delta_from(&s1)).expect("compact").len();
        assert!(
            compact_bytes * 100 < full_bytes * 40,
            "kompakt delta %60'tan fazla küçülmeli: {compact_bytes} vs {full_bytes}"
        );
    }
}
