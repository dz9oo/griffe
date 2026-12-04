//! Garde des chapitres « Développer et maintenir » du guide du développeur : chaque chemin
//! cité existe, chaque recette `just` citée est dans le `justfile`, chaque test cité existe.
//!
//! Les chapitres sont lus à l'exécution, sans `include_str!` : le guide n'entre pas dans le
//! binaire.

use std::path::{Path, PathBuf};

const CHAPTERS: [&str; 3] = [
    "docs/guide/src/developper.md",
    "docs/guide/src/recettes.md",
    "docs/guide/src/maintenir.md",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(repo().join(relative))
        .unwrap_or_else(|err| panic!("{relative} illisible : {err}"))
}

/// Les segments entre accents graves d'un texte Markdown.
fn backticked(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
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

/// Les noms de recettes du `justfile` : lignes non indentées de la forme `nom:` ou `nom: …`.
fn just_recipes() -> Vec<String> {
    read("justfile")
        .lines()
        .filter(|line| !line.starts_with([' ', '\t', '#']))
        .filter_map(|line| line.split_once(':'))
        .map(|(name, _)| name.trim().to_owned())
        .filter(|name| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '-' || c == '_')
        })
        .collect()
}

/// Tous les fichiers `.rs` sous `crates/`, concaténés.
fn all_rust_sources() -> String {
    fn walk(dir: &Path, out: &mut String) {
        for entry in std::fs::read_dir(dir).expect("dossier lisible") {
            let path = entry.expect("entrée lisible").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
            }
        }
    }
    let mut out = String::new();
    walk(&repo().join("crates"), &mut out);
    out
}

#[test]
fn every_cited_path_exists() {
    let missing: Vec<String> = CHAPTERS
        .iter()
        .flat_map(|chapter| {
            backticked(&read(chapter))
                .into_iter()
                .filter_map(as_repo_path)
                .filter(|path| !repo().join(path).exists())
                .map(|path| format!("{chapter} cite `{path}`, absent du dépôt"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn every_cited_just_recipe_exists() {
    let recipes = just_recipes();
    assert!(
        recipes.contains(&"check".to_owned()),
        "justfile mal lu : {recipes:?}"
    );
    let mut cited = 0;
    let unknown: Vec<String> = CHAPTERS
        .iter()
        .flat_map(|chapter| {
            backticked(&read(chapter))
                .into_iter()
                .filter_map(|token| token.strip_prefix("just "))
                .inspect(|_| cited += 1)
                .filter(|recipe| !recipes.iter().any(|r| r == recipe))
                .map(|recipe| format!("{chapter} cite `just {recipe}`, absente du justfile"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(
        cited > 0,
        "aucune recette citée : la garde ne lit plus les chapitres"
    );
    assert!(unknown.is_empty(), "{unknown:#?}");
}

/// Un nom de test cité (minuscules et au moins quatre `_`) correspond à un `fn` du dépôt.
#[test]
fn every_cited_test_exists() {
    let sources = all_rust_sources();
    let missing: Vec<String> = CHAPTERS
        .iter()
        .flat_map(|chapter| {
            backticked(&read(chapter))
                .into_iter()
                .filter(|token| {
                    token.matches('_').count() >= 4
                        && token.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                })
                .filter(|name| !sources.contains(&format!("fn {name}(")))
                .map(|name| format!("{chapter} cite le test `{name}`, introuvable"))
                .collect::<Vec<_>>()
        })
        .collect();
    assert!(missing.is_empty(), "{missing:#?}");
}
