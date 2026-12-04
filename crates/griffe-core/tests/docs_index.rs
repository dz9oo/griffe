//! Garde de l'index `docs/README.md` : il mène à chaque document de premier niveau de `docs/`,
//! et sa liste des noms hérités de l'ancien nom du produit reste celle que le code lit.
//!
//! Les fichiers sont lus à l'exécution, sans `include_str!`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    std::fs::read_to_string(repo().join(relative))
        .unwrap_or_else(|err| panic!("{relative} illisible : {err}"))
}

/// Les sources `.rs` sous `crates/*/src/`, concaténées (tests d'intégration exclus).
fn production_sources() -> String {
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
    for krate in std::fs::read_dir(repo().join("crates")).expect("crates/ lisible") {
        let src = krate.expect("entrée lisible").path().join("src");
        if src.is_dir() {
            walk(&src, &mut out);
        }
    }
    out
}

/// Le bloc entre `<!-- garde ancien-nom -->` et `<!-- fin -->`.
fn legacy_block() -> String {
    let index = read("docs/README.md");
    let start = index
        .find("<!-- garde ancien-nom -->")
        .expect("docs/README.md : marqueur <!-- garde ancien-nom --> absent");
    let rest = &index[start..];
    let end = rest
        .find("<!-- fin -->")
        .expect("docs/README.md : marqueur <!-- fin --> absent");
    rest[..end].to_owned()
}

/// Les noms entre accents graves de la première colonne du bloc.
fn listed_legacy_names() -> BTreeSet<String> {
    legacy_block()
        .lines()
        .filter_map(|line| {
            let cell = line.split('|').nth(1)?.trim();
            Some(cell.strip_prefix('`')?.strip_suffix('`')?.to_owned())
        })
        .collect()
}

/// Les littéraux `"PREFIXE…"` du code de production, jusqu'au guillemet fermant.
fn literals_starting_with(sources: &str, prefix: &str) -> BTreeSet<String> {
    sources
        .match_indices(prefix)
        .filter_map(|(at, _)| {
            let tail = &sources[at + prefix.len()..];
            let end = tail.find('"')?;
            let body = &tail[..end];
            let name = format!("{}{body}", &prefix[prefix.find('"').unwrap_or(0) + 1..]);
            Some(name.trim_end_matches("\\0").to_owned())
        })
        .collect()
}

#[test]
fn the_index_links_every_top_level_document() {
    let index = read("docs/README.md");
    let missing: Vec<String> = std::fs::read_dir(repo().join("docs"))
        .expect("docs/ lisible")
        .map(|entry| entry.expect("entrée lisible").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .filter_map(|path| path.file_name().map(|n| n.to_string_lossy().into_owned()))
        .filter(|name| name != "README.md")
        .filter(|name| !index.contains(&format!("(./{name})")))
        .collect();
    assert!(
        missing.is_empty(),
        "docs/README.md ne mène pas à ces documents : {missing:?}"
    );
}

#[test]
fn every_legacy_variable_and_label_read_by_the_code_is_listed() {
    let sources = production_sources();
    let mut in_code = literals_starting_with(&sources, "\"FREEFLOW_");
    in_code.extend(literals_starting_with(&sources, "b\"freeflow"));
    assert!(
        in_code.contains("FREEFLOW_DB"),
        "lecture des sources cassée : {in_code:?}"
    );
    let listed = listed_legacy_names();
    let unlisted: Vec<_> = in_code.difference(&listed).collect();
    assert!(
        unlisted.is_empty(),
        "docs/README.md, « L'ancien nom » : le code lit encore {unlisted:?}"
    );
}

#[test]
fn every_listed_legacy_name_is_still_in_the_code() {
    let sources = production_sources();
    let gone: Vec<String> = listed_legacy_names()
        .into_iter()
        .filter(|name| !sources.contains(name.as_str()))
        .collect();
    assert!(
        gone.is_empty(),
        "docs/README.md, « L'ancien nom » : plus aucune trace dans le code de {gone:?}"
    );
}
