//! Garde des règles métier du guide (`docs/guide/src/regles/`).
//!
//! Chaque fiche suit le gabarit, et ce qu'elle cite existe : le fichier, la fonction ou le type,
//! le test. Chaque identifiant de règle cité dans le code a sa fiche. Les fichiers sont lus à
//! l'exécution, sans `include_str!` : le guide n'entre pas dans le binaire.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const RULES_DIR: &str = "docs/guide/src/regles";

/// Les chapitres de règles et les préfixes d'identifiant qu'ils portent.
const CHAPTERS: [(&str, &[&str]); 8] = [
    ("echeances.md", &["ECH"]),
    ("tva.md", &["TVA"]),
    ("is-cloture.md", &["IS"]),
    ("factures.md", &["FAC"]),
    ("banque-depenses.md", &["BQ", "PRV"]),
    ("relances.md", &["REL"]),
    ("coffre.md", &["COF"]),
    ("courrier.md", &["COU"]),
];

/// Les champs d'une fiche, dans l'ordre du gabarit.
const FIELDS: [&str; 7] = [
    "Énoncé",
    "Conditions et exceptions",
    "Source",
    "Code",
    "Tests",
    "Limite connue",
    "Relu",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(repo().join(relative))
        .unwrap_or_else(|err| panic!("{relative} illisible : {err}"))
}

/// Un segment entre accents graves qui désigne un fichier ou un dossier du dépôt.
fn as_repo_path(token: &str) -> Option<&str> {
    const PREFIXES: [&str; 6] = [
        "crates/",
        "docs/",
        "scripts/",
        "packaging/",
        "site/",
        ".github/",
    ];
    const ROOT: [&str; 11] = [
        "AGENTS.md",
        "README.md",
        "CONTRIBUTING.md",
        "CHANGELOG.md",
        "justfile",
        "flake.nix",
        "flake.lock",
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        "deny.toml",
    ];
    let token = token.split(':').next().unwrap_or(token);
    if token.contains([' ', '<', '>', '*', '{', '…', '#']) {
        return None;
    }
    (PREFIXES.iter().any(|p| token.starts_with(p)) || ROOT.contains(&token)).then_some(token)
}

/// Les lignes d'un texte Markdown hors blocs de code.
fn prose_lines(text: &str) -> Vec<&str> {
    let mut inside = false;
    text.lines()
        .filter(|line| {
            if line.trim_start().starts_with("```") {
                inside = !inside;
                return false;
            }
            !inside
        })
        .collect()
}

/// Les identifiants de règle (`R-` suivi d'un préfixe majuscule, d'un tiret et de deux
/// chiffres) présents dans un texte.
fn rule_ids(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut ids = Vec::new();
    let mut start = 0;
    while let Some(offset) = text[start..].find("R-") {
        let at = start + offset;
        start = at + 2;
        if at > 0 && (bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_') {
            continue;
        }
        let rest = &bytes[at + 2..];
        let letters = rest.iter().take_while(|b| b.is_ascii_uppercase()).count();
        if !(2..=3).contains(&letters) || rest.get(letters) != Some(&b'-') {
            continue;
        }
        let digits = &rest[letters + 1..];
        if digits.len() >= 2
            && digits[0].is_ascii_digit()
            && digits[1].is_ascii_digit()
            && digits.get(2).is_none_or(|b| !b.is_ascii_alphanumeric())
        {
            ids.push(text[at..at + 2 + letters + 3].to_string());
        }
    }
    ids
}

struct Fiche {
    chapter: &'static str,
    id: String,
    fields: Vec<(String, String)>,
}

fn fiches() -> Vec<Fiche> {
    let mut all = Vec::new();
    for (chapter, _) in CHAPTERS {
        let text = read(&format!("{RULES_DIR}/{chapter}"));
        for line in prose_lines(&text) {
            if let Some(heading) = line.strip_prefix("### ") {
                let id = heading
                    .split(char::is_whitespace)
                    .next()
                    .unwrap_or_default()
                    .to_string();
                all.push(Fiche {
                    chapter,
                    id,
                    fields: Vec::new(),
                });
            } else if let Some(field) = line.strip_prefix("- **") {
                let fiche = all
                    .last_mut()
                    .unwrap_or_else(|| panic!("{chapter} : un champ avant toute fiche"));
                let (name, value) = field
                    .split_once("**")
                    .unwrap_or_else(|| panic!("{chapter} : champ mal formé : {line}"));
                let value = value
                    .trim_start_matches(char::is_whitespace)
                    .strip_prefix(':')
                    .unwrap_or_else(|| panic!("{chapter} : champ sans deux-points : {line}"))
                    .trim();
                fiche.fields.push((name.to_string(), value.to_string()));
            }
        }
    }
    all
}

/// Une déclaration `fn`, `struct`, `enum`, `const`, `trait`, `type` ou `static` de ce nom.
fn declares(source: &str, name: &str) -> bool {
    ["fn", "struct", "enum", "const", "trait", "type", "static"]
        .iter()
        .any(|keyword| {
            let needle = format!("{keyword} {name}");
            source.match_indices(&needle).any(|(at, _)| {
                source[at + needle.len()..]
                    .chars()
                    .next()
                    .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
            })
        })
}

/// Les couples (fichier, éléments) d'un champ `Code` ou `Tests`, groupes séparés par `;`.
fn citations(value: &str) -> Vec<(String, Vec<String>)> {
    value
        .split(';')
        .map(|group| {
            let mut tokens = group.split('`').skip(1).step_by(2).map(str::to_string);
            let path = tokens.next().unwrap_or_default();
            (path, tokens.collect())
        })
        .collect()
}

fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name != "target") {
                rust_sources(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn every_rule_chapter_is_in_the_summary() {
    let summary = read("docs/guide/src/SUMMARY.md");
    let mut missing = Vec::new();
    for (chapter, _) in CHAPTERS {
        if !summary.contains(&format!("(regles/{chapter})")) {
            missing.push(chapter);
        }
    }
    assert!(missing.is_empty(), "absents du sommaire : {missing:?}");
    let on_disk: Vec<String> = std::fs::read_dir(repo().join(RULES_DIR))
        .expect("dossier des règles")
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name != "index.md")
        .collect();
    for name in on_disk {
        assert!(
            CHAPTERS.iter().any(|(chapter, _)| *chapter == name),
            "{RULES_DIR}/{name} n'est pas un chapitre de règles connu de cette garde"
        );
    }
}

#[test]
fn every_fiche_follows_the_template_and_has_a_unique_id() {
    let all = fiches();
    assert!(!all.is_empty(), "aucune fiche trouvée");
    let mut seen = BTreeMap::new();
    let mut faults = Vec::new();
    for fiche in &all {
        let prefixes = CHAPTERS
            .iter()
            .find(|(chapter, _)| *chapter == fiche.chapter)
            .map(|(_, prefixes)| *prefixes)
            .unwrap_or_default();
        let ids = rule_ids(&fiche.id);
        if ids.len() != 1 || ids[0] != fiche.id {
            faults.push(format!(
                "{} : titre sans identifiant `R-…` en tête",
                fiche.chapter
            ));
            continue;
        }
        let prefix = fiche.id.split('-').nth(1).unwrap_or_default();
        if !prefixes.contains(&prefix) {
            faults.push(format!(
                "{} : {} hors des préfixes {prefixes:?}",
                fiche.chapter, fiche.id
            ));
        }
        if let Some(other) = seen.insert(fiche.id.clone(), fiche.chapter) {
            faults.push(format!("{} : déjà dans {other}", fiche.id));
        }
        let names: Vec<&str> = fiche.fields.iter().map(|(name, _)| name.as_str()).collect();
        if names != FIELDS {
            faults.push(format!(
                "{} : champs {names:?}, attendus {FIELDS:?}",
                fiche.id
            ));
        }
        if fiche
            .fields
            .iter()
            .any(|(_, value)| value.trim().is_empty())
        {
            faults.push(format!("{} : un champ est vide", fiche.id));
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn what_a_fiche_cites_exists_in_the_cited_file() {
    let mut faults = Vec::new();
    for fiche in fiches() {
        for (field, value) in &fiche.fields {
            let is_test = match field.as_str() {
                "Code" => false,
                "Tests" => true,
                _ => continue,
            };
            for (path, items) in citations(value) {
                if as_repo_path(&path) != Some(path.as_str()) || !repo().join(&path).is_file() {
                    faults.push(format!(
                        "{} : `{path}` n'est pas un fichier du dépôt",
                        fiche.id
                    ));
                    continue;
                }
                if is_test && items.is_empty() {
                    faults.push(format!("{} : `{path}` sans test nommé", fiche.id));
                }
                let source = read(&path);
                for item in items {
                    let found = if is_test {
                        source.contains(&format!("fn {item}("))
                    } else {
                        declares(&source, &item)
                    };
                    if !found {
                        faults.push(format!("{} : `{item}` absent de `{path}`", fiche.id));
                    }
                }
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}

#[test]
fn every_rule_id_cited_in_the_code_has_a_fiche() {
    let known: Vec<String> = fiches().into_iter().map(|fiche| fiche.id).collect();
    let mut sources = Vec::new();
    rust_sources(&repo().join("crates"), &mut sources);
    let mut orphans = Vec::new();
    for path in sources {
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        for id in rule_ids(&text) {
            if !known.contains(&id) {
                orphans.push(format!("{} cite {id}, sans fiche", path.display()));
            }
        }
    }
    assert!(orphans.is_empty(), "{orphans:#?}");
}
