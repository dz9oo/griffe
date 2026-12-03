//! Garde du chapitre « Interfaces » du guide (`docs/guide/src/interfaces.md`).
//!
//! Les listes du chapitre (commandes du terminal, outils et ressources MCP, familles de routes,
//! codes de sortie) sont comparées au code. Les fichiers sont lus à l'exécution, sans
//! `include_str!` : le guide n'entre pas dans le binaire.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const CHAPTER: &str = "docs/guide/src/interfaces.md";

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

/// Le bloc de code qui suit le marqueur `<!-- garde NOM -->`, ou le tableau qui le suit.
fn guarded(text: &str, name: &str) -> Vec<String> {
    let marker = format!("<!-- garde {name} -->");
    let after = text
        .split_once(&marker)
        .unwrap_or_else(|| panic!("{CHAPTER} : marqueur {marker} absent"))
        .1;
    let mut lines = after.lines().skip_while(|line| line.trim().is_empty());
    let first = lines.next().unwrap_or_default();
    if first.starts_with("```") {
        lines
            .take_while(|line| !line.starts_with("```"))
            .map(str::to_string)
            .collect()
    } else {
        std::iter::once(first)
            .chain(lines.take_while(|line| line.starts_with('|')))
            .map(str::to_string)
            .collect()
    }
}

fn words(lines: &[String]) -> BTreeSet<String> {
    lines
        .iter()
        .flat_map(|line| line.split_whitespace())
        .map(str::to_string)
        .collect()
}

/// Les chaînes littérales qui suivent `needle`, espaces et sauts de ligne sautés.
fn literals_after<'a>(source: &'a str, needle: &str) -> Vec<&'a str> {
    source
        .match_indices(needle)
        .filter_map(|(at, _)| {
            let rest = source[at + needle.len()..].trim_start();
            let rest = rest.strip_prefix('"')?;
            rest.split_once('"').map(|(literal, _)| literal)
        })
        .collect()
}

#[test]
fn the_chapter_cites_only_existing_paths() {
    let missing = missing_paths(CHAPTER);
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn the_cli_block_lists_every_top_level_command_of_the_help() {
    let snapshot = read(
        "crates/griffe-cli/tests/snapshots/cli_integration__top_level_help_is_a_stable_interface_contract.snap",
    );
    let expected: Vec<String> = snapshot
        .lines()
        .skip_while(|line| !line.starts_with("Commands:"))
        .skip(1)
        .take_while(|line| !line.trim().is_empty())
        .filter_map(|line| line.split_whitespace().next())
        .filter(|command| *command != "help")
        .map(str::to_string)
        .collect();
    assert!(
        !expected.is_empty(),
        "aucune commande lue dans l'instantané"
    );
    let documented: Vec<String> = guarded(&read(CHAPTER), "cli")
        .iter()
        .flat_map(|line| line.split_whitespace().map(str::to_string))
        .collect();
    assert_eq!(
        documented, expected,
        "le bloc du terminal suit `griffe --help`"
    );
}

#[test]
fn the_mcp_block_lists_every_tool_and_nothing_else() {
    let mut expected = BTreeSet::new();
    let dir = repo().join("crates/griffe-mcp/src/tools");
    for entry in std::fs::read_dir(&dir).expect("outils MCP").flatten() {
        let source = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for (at, _) in source.match_indices("#[tool(") {
            let names = literals_after(&source[at..], "name =");
            if let Some(name) = names.first() {
                expected.insert((*name).to_string());
            }
        }
    }
    assert!(
        expected.len() > 100,
        "trop peu d'outils lus : {}",
        expected.len()
    );
    let documented = words(&guarded(&read(CHAPTER), "outils-mcp"));
    let missing: Vec<_> = expected.difference(&documented).collect();
    let extra: Vec<_> = documented.difference(&expected).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "absents du guide : {missing:?} ; inconnus du code : {extra:?}"
    );
    let count = format!("expose {} outils", expected.len());
    assert!(
        read(CHAPTER).contains(&count),
        "le chapitre doit dire « {count} »"
    );
}

#[test]
fn the_resource_block_matches_the_resource_addresses() {
    let source = read("crates/griffe-mcp/src/resources.rs");
    let expected: BTreeSet<String> = literals_after(&source, ": &str =")
        .into_iter()
        .filter(|uri| uri.starts_with("griffe://"))
        .map(str::to_string)
        .collect();
    let documented: BTreeSet<String> = guarded(&read(CHAPTER), "ressources")
        .iter()
        .map(|line| {
            line.split('{')
                .next()
                .unwrap_or_default()
                .trim()
                .to_string()
        })
        .filter(|uri| !uri.is_empty())
        .collect();
    assert_eq!(
        documented, expected,
        "les ressources du guide suivent `resources.rs`"
    );
}

#[test]
fn the_route_block_lists_every_first_segment_of_the_router() {
    let source = read("crates/griffe-web/src/lib.rs");
    let router = source
        .split_once("pub fn router(")
        .expect("`router` dans griffe-web")
        .1;
    let mut expected = BTreeSet::new();
    for needle in [".route(", ".nest("] {
        for path in literals_after(router, needle) {
            let first = path.split('/').nth(1).unwrap_or_default();
            expected.insert(format!("/{first}"));
        }
    }
    let documented = words(&guarded(&read(CHAPTER), "routes"));
    assert_eq!(
        documented, expected,
        "les familles de routes suivent `router`"
    );
}

#[test]
fn the_exit_code_table_matches_the_cli_errors() {
    let source = read("crates/griffe-cli/src/error.rs");
    let mapping = source
        .split_once("fn exit_code")
        .expect("`exit_code` dans error.rs")
        .1;
    let mut faults = Vec::new();
    for row in guarded(&read(CHAPTER), "codes").iter().skip(2) {
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let (code, variants) = (cells[1], cells[2]);
        for variant in variants.split('`').skip(1).step_by(2) {
            let line = mapping
                .lines()
                .find(|line| line.contains(&format!("Self::{variant}")))
                .unwrap_or_default();
            if !line.trim_end().ends_with(&format!("=> {code},")) {
                faults.push(format!(
                    "{variant} : le guide dit {code}, le code dit « {} »",
                    line.trim()
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
