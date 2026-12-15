//! Coffre `SQLCipher` temporaire pour les tests. Toujours [`Store::create`], jamais un mock
//! du SGBD : chaque appel isole un répertoire (pid + UUID), y compris pour un même `label`.

use std::path::PathBuf;

use super::{Passphrase, Store, kdf};

/// Passphrase des coffres de test (convention du dépôt, gabarit inclus).
pub const PASSPHRASE: &str = "s3cret";

/// Crée un coffre `SQLCipher` neuf, isolé, déjà migré.
///
/// # Panics
///
/// Si `Store::create` échoue (disque plein, permissions).
#[must_use]
pub fn test_store(label: &str) -> Store {
    Store::create(&temp_db_path(label), &Passphrase::from(PASSPHRASE))
        .unwrap_or_else(|e| panic!("impossible de créer le coffre de test `{label}`: {e}"))
}

/// Crée un coffre au format v1 des toutes premières versions (sidecar de 17 octets, clé dérivée
/// de la phrase de passe), déjà migré, et rend son chemin. Pour les tests qui suivent un coffre à
/// travers ses montées de format : la prochaine ouverture par phrase de passe le passe en v2.
///
/// # Panics
///
/// Si le disque refuse l'écriture du sidecar ou si l'ouverture échoue.
#[must_use]
pub fn legacy_v1_vault(label: &str, passphrase: &str) -> PathBuf {
    let db_path = temp_db_path(label);
    let mut sidecar = vec![1u8];
    sidecar.extend_from_slice(&[5u8; kdf::SALT_LEN]);
    std::fs::create_dir_all(db_path.parent().expect("dossier du coffre"))
        .expect("dossier du coffre de test");
    std::fs::write(kdf::sidecar_path(&db_path), &sidecar).expect("sidecar v1");
    let v1 = kdf::read(&db_path)
        .expect("sidecar v1 lisible")
        .expect("sidecar v1 présent");
    let key = kdf::derive_key(&Passphrase::from(passphrase), v1.salt(), v1.cost())
        .expect("clé v1 dérivée");
    drop(Store::open_with_key(&db_path, key, v1.vault_id.clone()).expect("coffre v1 créé"));
    db_path
}

fn temp_db_path(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "griffe-test-{label}-{}-{}",
        std::process::id(),
        uuid::Uuid::now_v7()
    ));
    dir.join("vault.db")
}

#[cfg(test)]
mod tests {
    use super::{PASSPHRASE, test_store};
    use crate::store::{Passphrase, Store};

    #[test]
    fn two_test_stores_with_the_same_label_do_not_share_data() {
        // Ce qui ferait échouer : un helper qui réutilise le chemin pour un `label`
        // donné, ou un `fs::copy` du `.db` SQLCipher (données et clé HKDF partagées).
        let a = test_store("shared-label");
        a.connection()
            .execute(
                "INSERT INTO clients (id, name, created_at) VALUES ('aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa', 'Seul', '2026-01-01T00:00:00Z')",
                [],
            )
            .unwrap();
        let b = test_store("shared-label");
        let count: i64 = b
            .connection()
            .query_row("SELECT count(*) FROM clients", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0, "chaque appel doit produire un coffre isolé");
        assert_ne!(a.db_path(), b.db_path());
    }

    #[test]
    fn a_test_store_reopens_with_the_shared_test_passphrase() {
        let store = test_store("reopen");
        let path = store.db_path().to_path_buf();
        drop(store);
        Store::open_with_passphrase(&path, &Passphrase::from(PASSPHRASE)).unwrap();
    }
}
