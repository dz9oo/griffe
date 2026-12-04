//! Garde du guide du développeur (`docs/guide/`) : sa structure, et la carte du dépôt.
//!
//! Le guide décrit le code ; ces tests échouent quand l'un et l'autre divergent. Ils lisent les
//! fichiers à l'exécution, sans `include_str!` : le guide n'entre pas dans le binaire.

use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(repo().join(relative))
        .unwrap_or_else(|err| panic!("{relative} illisible : {err}"))
}

/// Les segments entre accents graves d'un texte Markdown, blocs de code compris.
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

fn missing_paths(relative: &str) -> Vec<String> {
    backticked(&read(relative))
        .into_iter()
        .filter_map(as_repo_path)
        .filter(|path| !repo().join(path).exists())
        .map(|path| format!("{relative} cite `{path}`, absent du dépôt"))
        .collect()
}

/// Les fichiers Markdown de `docs/guide/src/`, en chemins relatifs à ce dossier.
fn guide_chapters() -> Vec<String> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("dossier du guide lisible") {
            let path = entry.expect("entrée lisible").path();
            if path.is_dir() {
                walk(&path, base, out);
            } else if path.extension().is_some_and(|ext| ext == "md") {
                let relative = path.strip_prefix(base).expect("sous le guide");
                out.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let base = repo().join("docs/guide/src");
    let mut out = Vec::new();
    walk(&base, &base, &mut out);
    out.sort();
    out
}

/// Les cibles des liens `](…)` de `SUMMARY.md`.
fn summary_targets() -> Vec<String> {
    read("docs/guide/src/SUMMARY.md")
        .split("](")
        .skip(1)
        .filter_map(|rest| rest.split(')').next())
        .map(str::to_string)
        .collect()
}

#[test]
fn the_guide_builds_into_target_and_never_invents_a_missing_chapter() {
    let book = read("docs/guide/book.toml");
    assert!(book.contains("create-missing = false"), "{book}");
    let build_dir: Vec<&str> = book
        .lines()
        .filter(|line| line.starts_with("build-dir"))
        .collect();
    assert_eq!(
        build_dir,
        ["build-dir = \"../../target/guide\""],
        "le HTML du guide va dans target/, jamais dans site/ ni dans le dépôt"
    );
}

#[test]
fn every_chapter_is_in_the_summary_and_every_summary_link_exists() {
    let targets = summary_targets();
    for target in &targets {
        assert!(
            repo().join("docs/guide/src").join(target).is_file(),
            "SUMMARY.md renvoie à {target}, absent"
        );
    }
    for chapter in guide_chapters() {
        if chapter == "SUMMARY.md" {
            continue;
        }
        assert!(
            targets.contains(&chapter),
            "{chapter} n'est pas dans SUMMARY.md : mdBook ne le publierait pas"
        );
    }
}

#[test]
fn the_paths_cited_by_the_opening_chapters_exist() {
    let mut missing = Vec::new();
    for chapter in [
        "introduction.md",
        "par-ou-commencer.md",
        "carte.md",
        "concepts.md",
        "glossaire.md",
        "api.md",
    ] {
        missing.extend(missing_paths(&format!("docs/guide/src/{chapter}")));
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn the_map_names_every_crate_and_every_core_module() {
    let map = read("docs/guide/src/carte.md");
    let tokens = backticked(&map);
    for entry in std::fs::read_dir(repo().join("crates")).expect("crates/ lisible") {
        let name = entry.expect("entrée lisible").file_name();
        let name = name.to_string_lossy();
        assert!(
            tokens.contains(&name.as_ref()),
            "la carte ne nomme pas la crate {name}"
        );
    }
    let lib = read("crates/griffe-core/src/lib.rs");
    for module in lib
        .lines()
        .filter_map(|line| line.strip_prefix("pub mod "))
        .map(|rest| rest.trim_end_matches(';'))
    {
        let file = format!("{module}.rs");
        let dir = format!("{module}/");
        let named = tokens.iter().any(|token| {
            token.ends_with(&format!("/src/{file}"))
                || token.ends_with(&format!("/src/{dir}"))
                || *token == file
                || *token == dir
        });
        assert!(
            named,
            "la carte ne situe pas le module griffe_core::{module}"
        );
    }
}
