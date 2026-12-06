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

/// Her zaman güncel tutulması gereken belgeler.
const REQUIRED_DOCS: [&str; 7] = [
    "AGENTS.md",
    "ARCHITECTURE.md",
    "HANDOFF.md",
    "CONTRIBUTING.md",
    "docs/MIGRATION.md",
    "docs/KNOWN_GAPS.md",
    "rfc/ADR-002.md",
];

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        None | Some("verify") => verify(),
        Some("help") | Some("--help") | Some("-h") => {
            println!("kullanım: cargo run -p xtask -- verify");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("bilinmeyen komut: {other}");
            ExitCode::from(2)
        }
    }
}

fn verify() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut failures = 0usize;
    failures += report("kaynak kuralları (crates/)", &scan_sources(&root));
    failures += report("belgeler ve bilinen açıklar", &check_documents(&root));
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
    text.chars().next().map_or(false, |c| c.is_ascii_uppercase())
        && text
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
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
}
