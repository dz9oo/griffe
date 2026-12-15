//! LOT-17 : le premier changement de phrase de passe d'un coffre v1/v2 le fait passer en v3 sous
//! une clé maître neuve. Les justificatifs (`<coffre>.receipts/`) et le miroir de la boîte vivent
//! hors de la base : ils doivent rester lisibles, dans la même session, après réouverture, après
//! une interruption et depuis les sauvegardes. Données fictives uniquement.

use std::fs;
use std::path::{Path, PathBuf};

use super::{Passphrase, Store, StoreError, kdf, rekeyed_path};
use crate::receipts;

const PIECE: &str = "facture-fictive.pdf";
const CONTENT: &[u8] = b"%PDF-1.7 piece fictive, Atelier Nord";
const GENERATION: i64 = 7;

fn temp_db_path(label: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!(
            "griffe-files-key-{label}-{}-{}",
            std::process::id(),
            uuid::Uuid::now_v7()
        ))
        .join("vault.db")
}

fn backups_dir(db_path: &Path) -> PathBuf {
    db_path.parent().unwrap().join("backups")
}

fn open(db_path: &Path, passphrase: &str) -> Result<Store, StoreError> {
    Store::open_with_passphrase(db_path, &Passphrase::from(passphrase))
}

/// Un coffre v2 authentique : sidecar v1 écrit à la main, base créée sous sa clé dérivée, puis la
/// montée v1 → v2 d'une ouverture normale (même fabrique que les tests de `store`).
fn create_v2(db_path: &Path, passphrase: &str) -> Store {
    let mut bytes = vec![1u8];
    bytes.extend_from_slice(&[9u8; kdf::SALT_LEN]);
    fs::create_dir_all(db_path.parent().unwrap()).unwrap();
    fs::write(kdf::sidecar_path(db_path), &bytes).unwrap();
    let v1 = kdf::read(db_path).unwrap().unwrap();
    let key = kdf::derive_key(&Passphrase::from(passphrase), v1.salt(), v1.cost()).unwrap();
    drop(Store::open_with_key(db_path, key, v1.vault_id.clone()).unwrap());
    let store = open(db_path, passphrase).unwrap();
    assert_eq!(kdf::read(db_path).unwrap().unwrap().version(), 2);
    store
}

/// Pose un justificatif et un miroir de boîte fictifs ; renvoie le nom du fichier archivé.
fn fill(store: &Store) -> String {
    let archived = receipts::archive(store, PIECE, CONTENT).unwrap();
    store
        .open_mailbox()
        .unwrap()
        .set_applied_generation(GENERATION)
        .unwrap();
    archived.filename
}

fn assert_files_readable(store: &Store, filename: &str, moment: &str) {
    assert_eq!(
        receipts::read(store, filename)
            .unwrap_or_else(|e| panic!("{moment} : justificatif illisible : {e}")),
        CONTENT,
        "{moment} : le justificatif se relit à l'identique"
    );
    let mailbox = store
        .open_mailbox()
        .unwrap_or_else(|e| panic!("{moment} : miroir illisible : {e}"));
    assert_eq!(
        mailbox.applied_generation().unwrap(),
        GENERATION,
        "{moment} : le miroir garde son contenu"
    );
}

fn change(store: &mut Store, current: &str, new: &str) -> super::PassphraseChangeReport {
    let backups = backups_dir(store.db_path());
    store
        .change_passphrase(&Passphrase::from(current), &Passphrase::from(new), &backups)
        .unwrap()
}

#[test]
fn a_v2_vault_keeps_its_receipts_and_mailbox_after_its_first_passphrase_change() {
    let db_path = temp_db_path("v2-rekey");
    let mut store = create_v2(&db_path, "old-fictive");
    let filename = fill(&store);

    let report = change(&mut store, "old-fictive", "new-fictive");
    assert!(report.reencrypted, "le passage v2 -> v3 ré-chiffre la base");
    assert_eq!(kdf::read(&db_path).unwrap().unwrap().version(), 3);
    assert_files_readable(&store, &filename, "même session");

    drop(store);
    let reopened = open(&db_path, "new-fictive").unwrap();
    assert_files_readable(&reopened, &filename, "après réouverture");
}

#[test]
fn the_mandatory_backup_of_a_v2_vault_reads_its_receipts_and_mailbox_with_the_old_passphrase() {
    let db_path = temp_db_path("v2-backup");
    let mut store = create_v2(&db_path, "old-fictive");
    let filename = fill(&store);

    let report = change(&mut store, "old-fictive", "new-fictive");
    let restored = Store::restore_from(
        &report.backup_path,
        &temp_db_path("v2-backup-restored"),
        &Passphrase::from("old-fictive"),
    )
    .unwrap();
    assert_eq!(kdf::read(restored.db_path()).unwrap().unwrap().version(), 2);
    assert_files_readable(&restored, &filename, "sauvegarde d'avant le changement");
}

#[test]
fn later_passphrase_changes_of_a_migrated_vault_keep_receipts_and_mailbox() {
    let db_path = temp_db_path("v2-then-v3");
    let mut store = create_v2(&db_path, "old-fictive");
    let filename = fill(&store);
    change(&mut store, "old-fictive", "new-fictive");

    let report = change(&mut store, "new-fictive", "newer-fictive");
    assert!(!report.reencrypted, "en v3, seule l'enveloppe change");
    assert_files_readable(&store, &filename, "second changement");

    drop(store);
    let mut reopened = open(&db_path, "newer-fictive").unwrap();
    assert_files_readable(&reopened, &filename, "second changement, réouverture");

    // Une pièce archivée après la migration suit la même clé que les anciennes.
    let later = receipts::archive(&reopened, "piece-suivante.pdf", b"autre piece fictive").unwrap();
    change(&mut reopened, "newer-fictive", "newest-fictive");
    drop(reopened);
    let last = open(&db_path, "newest-fictive").unwrap();
    assert_files_readable(&last, &filename, "troisième changement");
    assert_eq!(
        receipts::read(&last, &later.filename).unwrap(),
        b"autre piece fictive"
    );
}

#[test]
fn a_vault_born_v3_keeps_receipts_and_mailbox_after_a_passphrase_change() {
    let db_path = temp_db_path("v3-born");
    let mut store = Store::create(&db_path, &Passphrase::from("old-fictive")).unwrap();
    let receipts_key_before = store.receipts_key();
    let filename = fill(&store);

    let report = change(&mut store, "old-fictive", "new-fictive");
    assert!(!report.reencrypted);
    assert_eq!(
        store.receipts_key().as_bytes(),
        receipts_key_before.as_bytes(),
        "un coffre né en v3 garde la clé de ses pièces"
    );
    assert_files_readable(&store, &filename, "v3, même session");
    drop(store);
    let reopened = open(&db_path, "new-fictive").unwrap();
    assert_files_readable(&reopened, &filename, "v3, réouverture");
}

#[test]
fn an_interruption_before_the_switch_leaves_the_v2_vault_and_its_files_intact() {
    let db_path = temp_db_path("v2-interrupted-copy");
    let mut store = create_v2(&db_path, "old-fictive");
    let filename = fill(&store);
    store
        .connection()
        .execute(
            "INSERT INTO clients (id, name, created_at) VALUES ('c1', 'Atelier Nord', '2026-08-29T00:00:00Z')",
            [],
        )
        .unwrap();
    let sidecar_before = fs::read(kdf::sidecar_path(&db_path)).unwrap();

    // Un répertoire à la place de la copie ré-chiffrée : la copie échoue avant toute bascule.
    let blocker = rekeyed_path(&db_path);
    fs::create_dir_all(&blocker).unwrap();
    let backups = backups_dir(&db_path);
    let result = store.change_passphrase(
        &Passphrase::from("old-fictive"),
        &Passphrase::from("new-fictive"),
        &backups,
    );
    assert!(result.is_err(), "la copie ré-chiffrée ne peut pas s'écrire");
    drop(store);
    fs::remove_dir(&blocker).unwrap();

    assert_eq!(
        fs::read(kdf::sidecar_path(&db_path)).unwrap(),
        sidecar_before,
        "sidecar intact"
    );
    assert!(kdf::read_staged(&db_path).unwrap().is_none());
    assert!(open(&db_path, "new-fictive").is_err());
    let reopened = open(&db_path, "old-fictive").unwrap();
    assert_eq!(kdf::read(&db_path).unwrap().unwrap().version(), 2);
    let name: String = reopened
        .connection()
        .query_row("SELECT name FROM clients WHERE id = 'c1'", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(name, "Atelier Nord", "base intacte");
    assert_files_readable(&reopened, &filename, "après l'interruption");
}

#[test]
fn an_interruption_after_the_database_switch_is_finished_with_its_files_readable() {
    let db_path = temp_db_path("v2-interrupted-f4");
    let mut store = create_v2(&db_path, "old-fictive");
    let filename = fill(&store);
    let report = change(&mut store, "old-fictive", "new-fictive");
    drop(store);

    // État F4 : base neuve en place, sidecar committé encore l'ancien, le neuf en attente.
    fs::copy(
        kdf::sidecar_path(&db_path),
        kdf::staged_sidecar_path(&db_path),
    )
    .unwrap();
    fs::copy(
        kdf::sidecar_path(&report.backup_path),
        kdf::sidecar_path(&db_path),
    )
    .unwrap();

    let reopened = open(&db_path, "new-fictive").unwrap();
    assert_eq!(kdf::read(&db_path).unwrap().unwrap().version(), 3);
    assert_files_readable(&reopened, &filename, "reprise de la bascule");
}

#[test]
fn a_backup_of_a_migrated_vault_restores_with_readable_files() {
    let db_path = temp_db_path("v2-migrated-backup");
    let mut store = create_v2(&db_path, "old-fictive");
    let filename = fill(&store);
    change(&mut store, "old-fictive", "new-fictive");

    let copy = temp_db_path("v2-migrated-copy");
    store.backup_to(&copy).unwrap();
    let restored = Store::restore_from(
        &copy,
        &temp_db_path("v2-migrated-restored"),
        &Passphrase::from("new-fictive"),
    )
    .unwrap();
    assert_files_readable(&restored, &filename, "sauvegarde puis restauration");
}

fn opt_out_key(store: &Store) -> Vec<u8> {
    store
        .connection()
        .query_row(
            "SELECT secret FROM vault_secrets WHERE name = 'prospect_opt_out/v1'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

/// LOT-02 : la clé d'empreinte de la liste d'opposition vit dans la base, donc la copie de
/// `rekey_in_place` l'emporte avec elle. Une opposition posée sur un coffre v2 reste reconnue
/// après le passage en v3, après réouverture, dans la sauvegarde d'avant le changement et dans
/// une sauvegarde puis restauration du coffre migré. Adresses fictives uniquement.
#[test]
fn the_opposition_key_follows_a_v2_vault_through_its_v3_migration_and_every_copy() {
    use crate::app::{Actor, ExecutionContext, Executor, Outcome};
    use crate::prospection::{OptOutSource, RecordOptOut, is_opted_out, opt_out_tag};

    let db_path = temp_db_path("v2-opt-out");
    let mut store = create_v2(&db_path, "old-fictive");
    let key = opt_out_key(&store);
    let command = RecordOptOut::for_address(
        store.connection(),
        "Camille.Riviere@example.com",
        OptOutSource::Human,
    )
    .unwrap();
    let human = ExecutionContext::new(Actor::Human, false);
    assert!(matches!(
        Executor::new(&mut store).execute(&command, &human).unwrap(),
        Outcome::Applied(true)
    ));
    let tag = opt_out_tag(store.connection(), "camille.riviere@example.com").unwrap();

    let report = change(&mut store, "old-fictive", "new-fictive");
    assert!(report.reencrypted);
    assert_eq!(kdf::read(&db_path).unwrap().unwrap().version(), 3);
    assert_eq!(opt_out_key(&store), key, "même session");
    assert!(is_opted_out(store.connection(), "<CAMILLE.RIVIERE@example.com>").unwrap());

    drop(store);
    let reopened = open(&db_path, "new-fictive").unwrap();
    assert_eq!(opt_out_key(&reopened), key, "après réouverture");
    assert_eq!(
        opt_out_tag(reopened.connection(), "camille.riviere@example.com").unwrap(),
        tag
    );

    let before = Store::restore_from(
        &report.backup_path,
        &temp_db_path("v2-opt-out-before"),
        &Passphrase::from("old-fictive"),
    )
    .unwrap();
    assert_eq!(
        opt_out_key(&before),
        key,
        "sauvegarde d'avant le changement"
    );
    assert!(is_opted_out(before.connection(), "camille.riviere@example.com").unwrap());

    let copy = temp_db_path("v2-opt-out-copy");
    reopened.backup_to(&copy).unwrap();
    let restored = Store::restore_from(
        &copy,
        &temp_db_path("v2-opt-out-restored"),
        &Passphrase::from("new-fictive"),
    )
    .unwrap();
    assert_eq!(opt_out_key(&restored), key, "sauvegarde puis restauration");
    assert!(is_opted_out(restored.connection(), "camille.riviere@example.com").unwrap());
}
