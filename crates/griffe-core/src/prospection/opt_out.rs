//! Liste d'opposition à la prospection (LOT-02, ADR-0007, règle métier `R-REL-04`).
//!
//! Une personne qui demande à ne plus être sollicitée entre dans cette liste et y reste, même
//! quand sa fiche est effacée. La liste ne garde jamais l'adresse en clair : seulement une
//! empreinte à clé (HMAC-SHA256) de l'adresse normalisée, la source de l'opposition et sa date.
//!
//! La clé d'empreinte est un secret aléatoire de 32 octets, tiré une seule fois à l'ouverture
//! du coffre et rangé dans la table chiffrée `vault_secrets`. Elle ne dérive pas de la clé
//! du coffre : celle-ci change au passage v2 → v3 et à chaque changement de phrase de passe,
//! alors que le secret voyage avec les pages de la base et garde donc les mêmes empreintes après
//! une montée de format, une réouverture, une sauvegarde puis une restauration.
//!
//! Les commandes portent l'empreinte et non l'adresse, pour que ni le journal d'audit ni une
//! action en attente ne contiennent l'adresse en clair. L'appelant calcule l'empreinte avec
//! [`opt_out_tag`] ou passe par [`RecordOptOut::for_address`].

use std::fmt;

use rand::Rng;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;
use zeroize::Zeroizing;

use super::ProspectionError;
use crate::app::{AppError, Command};

/// Nom de la ligne de `vault_secrets` qui porte la clé d'empreinte. Le suffixe de version
/// permet un jour une seconde clé sans toucher aux empreintes déjà posées.
const KEY_NAME: &str = "prospect_opt_out/v1";

/// Longueur de la clé d'empreinte et de l'empreinte elle-même.
const TAG_LEN: usize = 32;

/// Normalise une adresse avant le calcul de son empreinte.
///
/// Règles appliquées, dans l'ordre :
///
/// 1. espaces retirés aux deux bouts ;
/// 2. un préfixe `mailto:` (toute casse) puis une paire de chevrons `<…>` retirés, comme
///    quand l'adresse est copiée d'un en-tête de réponse ;
/// 3. l'adresse doit avoir exactement un `@`, une partie locale et un domaine non vides, un point
///    dans le domaine qui n'est ni au début ni à la fin, et aucun espace ni caractère de contrôle ;
/// 4. toute l'adresse passe en minuscules (Unicode).
///
/// Volontairement non traité : l'alias `+…` de la partie locale, les points d'une adresse
/// Gmail et la forme punycode d'un domaine internationalisé. Deux écritures qui diffèrent sur
/// ces points donnent deux empreintes : c'est noté comme limite connue de `R-REL-04`.
///
/// # Errors
///
/// [`ProspectionError::OptOutAddressInvalid`] si l'adresse ne passe pas la règle 3. Le message
/// ne recopie pas l'adresse.
pub fn normalize_opt_out_address(raw: &str) -> Result<String, ProspectionError> {
    let mut address = raw.trim();
    if address
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("mailto:"))
    {
        address = address[7..].trim();
    }
    if let Some(inner) = address
        .strip_prefix('<')
        .and_then(|rest| rest.strip_suffix('>'))
    {
        address = inner.trim();
    }
    let invalid = || ProspectionError::OptOutAddressInvalid;
    if address.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(invalid());
    }
    let (local, domain) = address.split_once('@').ok_or_else(invalid)?;
    if local.is_empty()
        || domain.contains('@')
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
    {
        return Err(invalid());
    }
    Ok(address.to_lowercase())
}

/// Empreinte à clé d'une adresse normalisée, telle que la stocke `prospect_opt_outs`.
///
/// Elle se lit et s'écrit en hexadécimal dans le JSON des commandes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct AddressTag([u8; TAG_LEN]);

impl AddressTag {
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; TAG_LEN] {
        &self.0
    }

    fn from_slice(bytes: &[u8]) -> Option<Self> {
        <[u8; TAG_LEN]>::try_from(bytes).ok().map(Self)
    }
}

impl fmt::Debug for AddressTag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AddressTag({})", hex::encode(self.0))
    }
}

impl Serialize for AddressTag {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&hex::encode(self.0))
    }
}

impl<'de> Deserialize<'de> for AddressTag {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let bytes = hex::decode(&text).map_err(serde::de::Error::custom)?;
        Self::from_slice(&bytes)
            .ok_or_else(|| serde::de::Error::custom("une empreinte d'adresse fait 32 octets"))
    }
}

/// Tire la clé d'empreinte si le coffre n'en a pas encore. Appelée à chaque ouverture, après les
/// migrations ; une clé déjà présente n'est jamais remplacée (`INSERT OR IGNORE`).
pub(crate) fn ensure_opt_out_key(conn: &Connection) -> Result<(), rusqlite::Error> {
    let present: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM vault_secrets WHERE name = ?1)",
        params![KEY_NAME],
        |row| row.get(0),
    )?;
    if present {
        return Ok(());
    }
    let mut secret = Zeroizing::new([0u8; TAG_LEN]);
    rand::rng().fill_bytes(secret.as_mut_slice());
    conn.execute(
        "INSERT OR IGNORE INTO vault_secrets (name, secret, created_at)
         VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))",
        params![KEY_NAME, secret.as_slice()],
    )?;
    Ok(())
}

fn opt_out_key(conn: &Connection) -> Result<Zeroizing<Vec<u8>>, AppError> {
    let secret: Option<Vec<u8>> = conn
        .query_row(
            "SELECT secret FROM vault_secrets WHERE name = ?1",
            params![KEY_NAME],
            |row| row.get(0),
        )
        .optional()?;
    let secret = Zeroizing::new(secret.ok_or(ProspectionError::OptOutKeyMissing)?);
    if secret.len() != TAG_LEN {
        return Err(ProspectionError::OptOutKeyMissing.into());
    }
    Ok(secret)
}

/// Empreinte d'une adresse dans ce coffre : normalisation ([`normalize_opt_out_address`]) puis
/// HMAC-SHA256 sous la clé d'empreinte du coffre.
///
/// # Errors
///
/// Adresse illisible, ou coffre sans clé d'empreinte.
pub fn opt_out_tag(conn: &Connection, raw: &str) -> Result<AddressTag, AppError> {
    let normalized = Zeroizing::new(normalize_opt_out_address(raw)?);
    let key = opt_out_key(conn)?;
    Ok(AddressTag(crate::store::hmac_sha256(
        key.as_slice(),
        normalized.as_bytes(),
    )))
}

/// Vrai si l'adresse, une fois normalisée, est dans la liste d'opposition.
///
/// # Errors
///
/// Voir [`opt_out_tag`].
pub fn is_opted_out(conn: &Connection, raw: &str) -> Result<bool, AppError> {
    let tag = opt_out_tag(conn, raw)?;
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM prospect_opt_outs WHERE address_tag = ?1)",
        params![tag.as_bytes().as_slice()],
        |row| row.get(0),
    )?)
}

/// Origine d'une opposition.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OptOutSource {
    /// Saisie à la main par l'utilisateur.
    #[default]
    Human,
    /// Tirée d'une réponse reçue qui demande l'arrêt.
    Reply,
}

impl OptOutSource {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Reply => "reply",
        }
    }
}

/// Inscrit une empreinte dans la liste d'opposition. Sans confirmation : protéger une personne
/// ne doit jamais attendre. Renvoie `false` si l'empreinte y était déjà.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordOptOut {
    pub address_tag: AddressTag,
    #[serde(default)]
    pub source: OptOutSource,
}

impl RecordOptOut {
    /// Prépare l'inscription d'une adresse, réduite à son empreinte avant d'entrer dans la
    /// commande.
    ///
    /// # Errors
    ///
    /// Voir [`opt_out_tag`].
    pub fn for_address(
        conn: &Connection,
        raw: &str,
        source: OptOutSource,
    ) -> Result<Self, AppError> {
        Ok(Self {
            address_tag: opt_out_tag(conn, raw)?,
            source,
        })
    }
}

impl Command for RecordOptOut {
    type Output = bool;
    const NAME: &'static str = "prospection.record_opt_out";

    fn apply(&self, conn: &Connection) -> Result<Self::Output, AppError> {
        let recorded_at = OffsetDateTime::now_utc().format(&Rfc3339)?;
        let inserted = conn.execute(
            "INSERT OR IGNORE INTO prospect_opt_outs (address_tag, source, recorded_at)
             VALUES (?1, ?2, ?3)",
            params![
                self.address_tag.as_bytes().as_slice(),
                self.source.as_str(),
                recorded_at
            ],
        )?;
        Ok(inserted == 1)
    }
}

/// Retire une empreinte de la liste d'opposition, quand la personne revient sur sa demande.
/// Un agent ne le fait jamais seul : la commande passe par une action en attente. Renvoie
/// `false` si l'empreinte n'y était pas.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithdrawOptOut {
    pub address_tag: AddressTag,
}

impl WithdrawOptOut {
    /// # Errors
    ///
    /// Voir [`opt_out_tag`].
    pub fn for_address(conn: &Connection, raw: &str) -> Result<Self, AppError> {
        Ok(Self {
            address_tag: opt_out_tag(conn, raw)?,
        })
    }
}

impl Command for WithdrawOptOut {
    type Output = bool;
    const NAME: &'static str = "prospection.withdraw_opt_out";

    fn requires_confirmation(&self) -> bool {
        true
    }

    fn apply(&self, conn: &Connection) -> Result<Self::Output, AppError> {
        let removed = conn.execute(
            "DELETE FROM prospect_opt_outs WHERE address_tag = ?1",
            params![self.address_tag.as_bytes().as_slice()],
        )?;
        Ok(removed == 1)
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::{
        OptOutSource, RecordOptOut, WithdrawOptOut, is_opted_out, normalize_opt_out_address,
        opt_out_tag,
    };
    use crate::app::{Actor, ExecutionContext, Executor, Outcome};
    use crate::store::testing::{PASSPHRASE, legacy_v1_vault, test_store};
    use crate::store::{Passphrase, Store};

    const CAMILLE: &str = "camille.riviere@example.com";

    fn human() -> ExecutionContext {
        ExecutionContext::new(Actor::Human, false)
    }

    fn agent() -> ExecutionContext {
        ExecutionContext::new(
            Actor::Agent {
                session: "mcp-test".into(),
            },
            false,
        )
    }

    fn key_of(store: &Store) -> Vec<u8> {
        store
            .connection()
            .query_row(
                "SELECT secret FROM vault_secrets WHERE name = 'prospect_opt_out/v1'",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }

    fn record(store: &mut Store, raw: &str) -> bool {
        let command =
            RecordOptOut::for_address(store.connection(), raw, OptOutSource::Human).unwrap();
        match Executor::new(store).execute(&command, &human()).unwrap() {
            Outcome::Applied(inserted) => inserted,
            other => panic!("inscription {other:?}"),
        }
    }

    fn open(path: &Path, passphrase: &str) -> Store {
        Store::open_with_passphrase(path, &Passphrase::from(passphrase)).unwrap()
    }

    #[test]
    fn equivalent_writings_of_an_address_normalize_to_the_same_text() {
        for raw in [
            CAMILLE,
            "  Camille.Riviere@Example.COM ",
            "<camille.riviere@example.com>",
            "mailto:CAMILLE.RIVIERE@EXAMPLE.COM",
            "MailTo: <Camille.Riviere@example.com>",
        ] {
            assert_eq!(normalize_opt_out_address(raw).unwrap(), CAMILLE, "{raw:?}");
        }
    }

    #[test]
    fn an_unreadable_address_is_refused_without_being_echoed() {
        for raw in [
            "",
            "   ",
            "camille",
            "@example.com",
            "camille@",
            "camille@example",
            "camille@.example.com",
            "camille@example.com.",
            "cam ille@example.com",
            "camille@riviere@example.com",
            "camille@exa\tmple.com",
        ] {
            let err = normalize_opt_out_address(raw).unwrap_err();
            let message = err.to_string();
            assert!(
                raw.trim().is_empty() || !message.contains(raw.trim()),
                "le message recopie l'adresse : {message}"
            );
        }
    }

    #[test]
    fn equivalent_addresses_share_one_tag_and_distinct_ones_do_not() {
        let store = test_store("opt-out-tags");
        let conn = store.connection();
        let tag = opt_out_tag(conn, CAMILLE).unwrap();
        assert_eq!(
            opt_out_tag(conn, " <Camille.Riviere@EXAMPLE.com> ").unwrap(),
            tag
        );
        assert_ne!(
            opt_out_tag(conn, "camille.riviere+lettres@example.com").unwrap(),
            tag,
            "l'alias reste une autre adresse"
        );
        assert_ne!(opt_out_tag(conn, "jules.martin@example.com").unwrap(), tag);
    }

    #[test]
    fn two_vaults_give_different_tags_to_the_same_address() {
        let a = test_store("opt-out-vault-a");
        let b = test_store("opt-out-vault-b");
        assert_ne!(key_of(&a), key_of(&b));
        assert_ne!(
            opt_out_tag(a.connection(), CAMILLE).unwrap(),
            opt_out_tag(b.connection(), CAMILLE).unwrap()
        );
    }

    #[test]
    fn an_opposition_is_recorded_once_and_matches_every_writing() {
        let mut store = test_store("opt-out-record");
        assert!(!is_opted_out(store.connection(), CAMILLE).unwrap());
        assert!(record(&mut store, "Camille.Riviere@Example.com"));
        assert!(!record(&mut store, CAMILLE), "aucun doublon");
        assert!(is_opted_out(store.connection(), "<CAMILLE.RIVIERE@example.com>").unwrap());
        assert!(!is_opted_out(store.connection(), "jules.martin@example.com").unwrap());
        let rows: i64 = store
            .connection()
            .query_row("SELECT count(*) FROM prospect_opt_outs", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(rows, 1);
    }

    #[test]
    fn an_agent_cannot_withdraw_an_opposition_without_a_human() {
        let mut store = test_store("opt-out-withdraw");
        record(&mut store, CAMILLE);
        let withdraw = WithdrawOptOut::for_address(store.connection(), CAMILLE).unwrap();

        let outcome = Executor::new(&mut store)
            .execute(&withdraw, &agent())
            .unwrap();
        assert!(
            matches!(outcome, Outcome::PendingConfirmation(_)),
            "{outcome:?}"
        );
        assert!(is_opted_out(store.connection(), CAMILLE).unwrap());

        let Outcome::Applied(removed) = Executor::new(&mut store)
            .execute(&withdraw, &human())
            .unwrap()
        else {
            panic!("retrait");
        };
        assert!(removed);
        assert!(!is_opted_out(store.connection(), CAMILLE).unwrap());

        let Outcome::Applied(removed) = Executor::new(&mut store)
            .execute(&withdraw, &human())
            .unwrap()
        else {
            panic!("second retrait");
        };
        assert!(!removed, "rien à retirer");
        assert!(
            record(&mut store, CAMILLE),
            "une nouvelle opposition reste possible"
        );
    }

    #[test]
    fn no_table_of_the_vault_keeps_the_address_in_clear() {
        let mut store = test_store("opt-out-no-clear");
        record(&mut store, "Camille.Riviere@Example.com");
        let withdraw = WithdrawOptOut::for_address(store.connection(), CAMILLE).unwrap();
        Executor::new(&mut store)
            .execute(&withdraw, &agent())
            .unwrap();

        let conn = store.connection();
        let tables: Vec<String> = conn
            .prepare(
                "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
            )
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        for table in tables {
            let columns: Vec<String> = conn
                .prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
                .unwrap()
                .query_map([], |row| row.get(0))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap();
            for column in columns {
                let hits: i64 = conn
                    .query_row(
                        &format!(
                            "SELECT count(*) FROM \"{table}\" WHERE lower(CAST(\"{column}\" AS TEXT)) LIKE '%camille.riviere%'"
                        ),
                        [],
                        |row| row.get(0),
                    )
                    .unwrap();
                assert_eq!(hits, 0, "adresse en clair dans {table}.{column}");
            }
        }
        let logged: i64 = conn
            .query_row(
                "SELECT count(*) FROM audit_log WHERE command_name LIKE 'prospection.%opt_out'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(logged >= 1, "l'opposition passe bien par le journal");
    }

    /// Le secret et une opposition posée sur le coffre v1 survivent à chaque étape : montée v1 →
    /// v2 à l'ouverture, changement de phrase de passe (v2 → v3, nouvelle clé de coffre),
    /// réouverture, sauvegarde puis restauration vers un nouveau chemin.
    #[test]
    fn the_tag_key_survives_format_upgrades_reopening_and_restore() {
        let path = legacy_v1_vault("opt-out-stability", PASSPHRASE);
        let mut store = open(&path, PASSPHRASE); // v1 -> v2
        let key = key_of(&store);
        let tag = opt_out_tag(store.connection(), CAMILLE).unwrap();
        assert!(record(&mut store, CAMILLE));

        let backups = path.parent().unwrap().join("backups");
        store
            .change_passphrase(
                &Passphrase::from(PASSPHRASE),
                &Passphrase::from("n0uvelle-phrase"),
                &backups,
            )
            .unwrap(); // v2 -> v3
        assert_eq!(key_of(&store), key);
        drop(store);

        let store = open(&path, "n0uvelle-phrase");
        assert_eq!(key_of(&store), key);
        assert_eq!(opt_out_tag(store.connection(), CAMILLE).unwrap(), tag);
        assert!(is_opted_out(store.connection(), CAMILLE).unwrap());

        let backup: PathBuf = path.parent().unwrap().join("copie").join("vault.db");
        std::fs::create_dir_all(backup.parent().unwrap()).unwrap();
        store.backup_to(&backup).unwrap();
        drop(store);
        let restored_path = path.parent().unwrap().join("restauré").join("vault.db");
        let restored = Store::restore_from(
            &backup,
            &restored_path,
            &Passphrase::from("n0uvelle-phrase"),
        )
        .unwrap();
        assert_eq!(key_of(&restored), key);
        assert_eq!(opt_out_tag(restored.connection(), CAMILLE).unwrap(), tag);
        assert!(is_opted_out(restored.connection(), "Camille.Riviere@example.com").unwrap());
    }

    #[test]
    fn a_new_vault_keeps_its_key_across_a_passphrase_change() {
        let mut store = test_store("opt-out-v3");
        let path = store.db_path().to_path_buf();
        let key = key_of(&store);
        let backups = path.parent().unwrap().join("backups");
        store
            .change_passphrase(
                &Passphrase::from(PASSPHRASE),
                &Passphrase::from("autre-s3cret"),
                &backups,
            )
            .unwrap();
        drop(store);
        assert_eq!(key_of(&open(&path, "autre-s3cret")), key);
    }
}
