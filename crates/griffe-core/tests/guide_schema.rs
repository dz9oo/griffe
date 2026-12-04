//! Garde du chapitre « Schéma du coffre » du guide du développeur
//! (`docs/guide/src/schema.md`) : un coffre neuf, migré jusqu'au bout, a
//! exactement les tables et les déclencheurs que le chapitre liste, et chaque
//! migration citée crée bien l'objet qu'on lui attribue.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use griffe_core::store::{Passphrase, Store};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Lignes du chapitre dont les deux premières cellules sont un objet et une migration numérotée.
fn documented() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(repo().join("docs/guide/src/schema.md"))
        .expect("chapitre du schéma lisible");
    text.lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let name = cells.get(1)?.strip_prefix('`')?.strip_suffix('`')?;
            let migration = cells.get(2)?.strip_prefix('`')?.strip_suffix('`')?;
            let numbered = migration.len() > 5
                && migration[..4].bytes().all(|b| b.is_ascii_digit())
                && migration.as_bytes()[4] == b'_';
            numbered.then(|| (name.to_owned(), migration.to_owned()))
        })
        .collect()
}

fn migrated_objects(kind: &str) -> BTreeSet<String> {
    let dir =
        std::env::temp_dir().join(format!("griffe-guide-schema-{kind}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dossier temporaire");
    let path = dir.join("coffre.db");
    let _ = std::fs::remove_file(&path);
    let store = Store::create(&path, &Passphrase::from("s3cret")).expect("coffre neuf");
    let mut stmt = store
        .connection()
        .prepare("SELECT name FROM sqlite_master WHERE type = ?1 AND name NOT LIKE 'sqlite_%'")
        .expect("requête");
    let names = stmt
        .query_map([kind], |row| row.get::<_, String>(0))
        .expect("lecture")
        .collect::<Result<BTreeSet<_>, _>>()
        .expect("noms");
    drop(stmt);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
    names
}

fn documented_of(kind: &str) -> BTreeSet<String> {
    documented()
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| name.starts_with("trg_") == (kind == "trigger"))
        .collect()
}

#[test]
fn the_chapter_lists_exactly_the_tables_of_a_migrated_vault() {
    let actual = migrated_objects("table");
    let listed = documented_of("table");
    let undocumented: Vec<_> = actual.difference(&listed).collect();
    let stale: Vec<_> = listed.difference(&actual).collect();
    assert!(
        undocumented.is_empty() && stale.is_empty(),
        "docs/guide/src/schema.md : tables absentes du chapitre {undocumented:?}, \
         tables listées mais inexistantes {stale:?}"
    );
}

#[test]
fn the_chapter_lists_exactly_the_triggers_of_a_migrated_vault() {
    let actual = migrated_objects("trigger");
    let listed = documented_of("trigger");
    assert_eq!(
        listed, actual,
        "docs/guide/src/schema.md : les déclencheurs listés diffèrent de ceux du coffre migré"
    );
}

#[test]
fn each_object_is_created_by_the_migration_the_chapter_names() {
    let dir = repo().join("crates/griffe-core/src/store/migrations");
    let wrong: Vec<String> = documented()
        .into_iter()
        .filter(|(name, migration)| {
            let sql = std::fs::read_to_string(dir.join(format!("{migration}_up.sql")))
                .unwrap_or_default();
            let flat = sql.split_whitespace().collect::<Vec<_>>().join(" ");
            ![
                format!("CREATE TABLE {name} "),
                format!("CREATE TABLE {name}("),
                format!("CREATE TABLE IF NOT EXISTS {name} "),
                format!("CREATE TRIGGER {name} "),
            ]
            .iter()
            .any(|needle| flat.contains(needle.as_str()))
        })
        .map(|(name, migration)| format!("{name} ← {migration}"))
        .collect();
    assert!(
        wrong.is_empty(),
        "docs/guide/src/schema.md attribue ces objets à une migration qui ne les crée pas : {wrong:?}"
    );
}
