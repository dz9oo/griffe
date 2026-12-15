//! Schéma versionné, appliqué automatiquement à l'ouverture d'un coffre.

use rusqlite_migration::{M, Migrations};

#[must_use]
#[allow(clippy::too_many_lines)] // le registre grandit d'une paire par migration
pub fn migrations() -> Migrations<'static> {
    Migrations::new(vec![
        M::up(include_str!("migrations/0001_init_up.sql"))
            .down(include_str!("migrations/0001_init_down.sql")),
        M::up(include_str!("migrations/0002_app_layer_up.sql"))
            .down(include_str!("migrations/0002_app_layer_down.sql")),
        M::up(include_str!("migrations/0003_prospection_up.sql"))
            .down(include_str!("migrations/0003_prospection_down.sql")),
        M::up(include_str!("migrations/0004_billing_up.sql"))
            .down(include_str!("migrations/0004_billing_down.sql")),
        M::up(include_str!("migrations/0005_quotes_up.sql"))
            .down(include_str!("migrations/0005_quotes_down.sql")),
        M::up(include_str!("migrations/0006_company_profile_up.sql"))
            .down(include_str!("migrations/0006_company_profile_down.sql")),
        M::up(include_str!("migrations/0007_expenses_up.sql"))
            .down(include_str!("migrations/0007_expenses_down.sql")),
        M::up(include_str!("migrations/0008_mutability_up.sql"))
            .down(include_str!("migrations/0008_mutability_down.sql")),
        M::up(include_str!(
            "migrations/0009_prospection_mutability_up.sql"
        ))
        .down(include_str!(
            "migrations/0009_prospection_mutability_down.sql"
        )),
        M::up(include_str!("migrations/0010_fiscal_year_up.sql"))
            .down(include_str!("migrations/0010_fiscal_year_down.sql")),
        M::up(include_str!(
            "migrations/0011_fiscal_year_immutability_up.sql"
        ))
        .down(include_str!(
            "migrations/0011_fiscal_year_immutability_down.sql"
        )),
        M::up(include_str!("migrations/0012_mission_lineage_up.sql"))
            .down(include_str!("migrations/0012_mission_lineage_down.sql")),
        M::up(include_str!("migrations/0013_payment_corrections_up.sql"))
            .down(include_str!("migrations/0013_payment_corrections_down.sql")),
        M::up(include_str!("migrations/0014_opening_balance_up.sql"))
            .down(include_str!("migrations/0014_opening_balance_down.sql")),
        M::up(include_str!("migrations/0015_tax_losses_up.sql"))
            .down(include_str!("migrations/0015_tax_losses_down.sql")),
        M::up(include_str!(
            "migrations/0016_expense_reconciliation_up.sql"
        ))
        .down(include_str!(
            "migrations/0016_expense_reconciliation_down.sql"
        )),
        M::up(include_str!("migrations/0017_bank_settlements_up.sql"))
            .down(include_str!("migrations/0017_bank_settlements_down.sql")),
        M::up(include_str!("migrations/0018_bank_fitid_up.sql"))
            .down(include_str!("migrations/0018_bank_fitid_down.sql")),
        M::up(include_str!("migrations/0019_setup_up.sql"))
            .down(include_str!("migrations/0019_setup_down.sql")),
        M::up(include_str!("migrations/0020_opening_references_up.sql"))
            .down(include_str!("migrations/0020_opening_references_down.sql")),
        M::up(include_str!("migrations/0021_compliance_up.sql"))
            .down(include_str!("migrations/0021_compliance_down.sql")),
        M::up(include_str!("migrations/0022_fixed_assets_up.sql"))
            .down(include_str!("migrations/0022_fixed_assets_down.sql")),
        M::up(include_str!("migrations/0023_prospect_party_up.sql"))
            .down(include_str!("migrations/0023_prospect_party_down.sql")),
        M::up(include_str!("migrations/0024_follow_up_up.sql"))
            .down(include_str!("migrations/0024_follow_up_down.sql")),
        M::up(include_str!("migrations/0025_duty_filings_up.sql"))
            .down(include_str!("migrations/0025_duty_filings_down.sql")),
        M::up(include_str!("migrations/0026_vault_started_on_up.sql"))
            .down(include_str!("migrations/0026_vault_started_on_down.sql")),
        M::up(include_str!("migrations/0027_papers_up.sql"))
            .down(include_str!("migrations/0027_papers_down.sql")),
        M::up(include_str!("migrations/0028_vat_carry_in_up.sql"))
            .down(include_str!("migrations/0028_vat_carry_in_down.sql")),
        M::up(include_str!("migrations/0029_vat_refunds_up.sql"))
            .down(include_str!("migrations/0029_vat_refunds_down.sql")),
        M::up(include_str!("migrations/0030_vat_reversals_up.sql"))
            .down(include_str!("migrations/0030_vat_reversals_down.sql")),
        M::up(include_str!("migrations/0031_expense_paid_by_up.sql"))
            .down(include_str!("migrations/0031_expense_paid_by_down.sql")),
        M::up(include_str!("migrations/0032_invoice_origin_up.sql"))
            .down(include_str!("migrations/0032_invoice_origin_down.sql")),
        M::up(include_str!("migrations/0033_invoice_write_offs_up.sql"))
            .down(include_str!("migrations/0033_invoice_write_offs_down.sql")),
        M::up(include_str!("migrations/0034_follow_up_cycle_up.sql"))
            .down(include_str!("migrations/0034_follow_up_cycle_down.sql")),
        M::up(include_str!("migrations/0035_estimation_lines_up.sql"))
            .down(include_str!("migrations/0035_estimation_lines_down.sql")),
        M::up(include_str!("migrations/0036_prospect_phrases_up.sql"))
            .down(include_str!("migrations/0036_prospect_phrases_down.sql")),
        M::up(include_str!("migrations/0037_prospect_series_up.sql"))
            .down(include_str!("migrations/0037_prospect_series_down.sql")),
        M::up(include_str!("migrations/0038_prospect_genres_up.sql"))
            .down(include_str!("migrations/0038_prospect_genres_down.sql")),
        M::up(include_str!("migrations/0039_journal_entries_up.sql"))
            .down(include_str!("migrations/0039_journal_entries_down.sql")),
        M::up(include_str!("migrations/0040_journal_line_aux_up.sql"))
            .down(include_str!("migrations/0040_journal_line_aux_down.sql")),
        M::up(include_str!("migrations/0041_journal_line_label_up.sql"))
            .down(include_str!("migrations/0041_journal_line_label_down.sql")),
        M::up(include_str!("migrations/0042_reverse_charge_up.sql"))
            .down(include_str!("migrations/0042_reverse_charge_down.sql")),
        M::up(include_str!("migrations/0043_dossier_work_notes_up.sql"))
            .down(include_str!("migrations/0043_dossier_work_notes_down.sql")),
        M::up(include_str!("migrations/0044_work_kinds_up.sql"))
            .down(include_str!("migrations/0044_work_kinds_down.sql")),
        M::up(include_str!("migrations/0045_mail_up.sql"))
            .down(include_str!("migrations/0045_mail_down.sql")),
        M::up(include_str!("migrations/0046_mail_signature_up.sql"))
            .down(include_str!("migrations/0046_mail_signature_down.sql")),
        M::up(include_str!("migrations/0047_mail_probe_up.sql"))
            .down(include_str!("migrations/0047_mail_probe_down.sql")),
        M::up(include_str!("migrations/0048_sent_copy_up.sql"))
            .down(include_str!("migrations/0048_sent_copy_down.sql")),
        M::up(include_str!("migrations/0049_letterface_up.sql"))
            .down(include_str!("migrations/0049_letterface_down.sql")),
        M::up(include_str!("migrations/0050_work_kind_wash_up.sql"))
            .down(include_str!("migrations/0050_work_kind_wash_down.sql")),
        M::up(include_str!("migrations/0051_fiche_channels_up.sql"))
            .down(include_str!("migrations/0051_fiche_channels_down.sql")),
        M::up(include_str!("migrations/0052_type_phrases_up.sql"))
            .down(include_str!("migrations/0052_type_phrases_down.sql")),
        M::up(include_str!("migrations/0053_reply_hold_up.sql"))
            .down(include_str!("migrations/0053_reply_hold_down.sql")),
        M::up(include_str!("migrations/0054_mail_filing_up.sql"))
            .down(include_str!("migrations/0054_mail_filing_down.sql")),
        M::up(include_str!("migrations/0055_releve_interval_up.sql"))
            .down(include_str!("migrations/0055_releve_interval_down.sql")),
        M::up(include_str!("migrations/0056_kept_addresses_up.sql"))
            .down(include_str!("migrations/0056_kept_addresses_down.sql")),
        M::up(include_str!("migrations/0057_kept_scope_up.sql"))
            .down(include_str!("migrations/0057_kept_scope_down.sql")),
        M::up(include_str!("migrations/0058_block_remote_up.sql"))
            .down(include_str!("migrations/0058_block_remote_down.sql")),
        M::up(include_str!("migrations/0059_exchange_links_up.sql"))
            .down(include_str!("migrations/0059_exchange_links_down.sql")),
        M::up(include_str!("migrations/0060_vault_files_key_up.sql"))
            .down(include_str!("migrations/0060_vault_files_key_down.sql")),
        M::up(include_str!("migrations/0061_prospect_opt_outs_up.sql"))
            .down(include_str!("migrations/0061_prospect_opt_outs_down.sql")),
    ])
}

#[cfg(test)]
mod registry_tests {
    //! Le registre et le dossier `migrations/` disent la même chose. Convention explicite :
    //! tout fichier du dossier est `NNNN_nom_up.sql` ou `NNNN_nom_down.sql`, chaque paire est
    //! enregistrée dans `migrations()`, dans l'ordre des numéros. Un fichier oublié du registre
    //! ne serait jamais appliqué ; un fichier étranger n'a rien à faire là. L'erreur le nomme.

    use std::collections::BTreeSet;
    use std::path::Path;

    /// Le code du registre seul : tout ce qui précède ce module de test.
    fn registry_source() -> &'static str {
        let source = include_str!("migrations.rs");
        source
            .split("#[cfg(test)]")
            .next()
            .expect("migrations.rs a un registre")
    }

    /// `migrations/NNNN_nom_up.sql`, dans l'ordre où `migrations()` les inclut.
    fn registered_in_order() -> Vec<String> {
        registry_source()
            .split("\"migrations/")
            .skip(1)
            .filter_map(|tail| tail.split('"').next())
            .map(str::to_owned)
            .collect()
    }

    /// `(numéro, sens)` si `name` suit la convention, sinon `None`.
    fn parse_migration_name(name: &str) -> Option<(u32, &str)> {
        let stem = name.strip_suffix(".sql")?;
        let (rest, direction) = stem
            .strip_suffix("_up")
            .map(|rest| (rest, "up"))
            .or_else(|| stem.strip_suffix("_down").map(|rest| (rest, "down")))?;
        let number = rest.get(..4)?;
        let label = rest.get(4..)?.strip_prefix('_')?;
        let well_formed = number.bytes().all(|b| b.is_ascii_digit())
            && !label.is_empty()
            && label
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        well_formed.then(|| (number.parse().expect("quatre chiffres"), direction))
    }

    #[test]
    fn every_file_in_the_migrations_folder_is_a_registered_migration() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/store/migrations");
        let on_disk: BTreeSet<String> = std::fs::read_dir(&dir)
            .expect("dossier des migrations lisible")
            .map(|entry| {
                entry
                    .expect("entrée lisible")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        let registered: BTreeSet<String> = registered_in_order().into_iter().collect();

        let foreign: Vec<_> = on_disk
            .iter()
            .filter(|name| parse_migration_name(name).is_none())
            .collect();
        assert!(
            foreign.is_empty(),
            "fichiers qui ne sont pas des migrations dans {} : {foreign:?} \
             (attendu NNNN_nom_up.sql / NNNN_nom_down.sql ; la documentation va ailleurs)",
            dir.display()
        );
        let orphans: Vec<_> = on_disk.difference(&registered).collect();
        assert!(
            orphans.is_empty(),
            "migrations présentes dans {} mais absentes de migrations() : {orphans:?}",
            dir.display()
        );
        let missing: Vec<_> = registered.difference(&on_disk).collect();
        assert!(
            missing.is_empty(),
            "migrations enregistrées mais absentes de {} : {missing:?}",
            dir.display()
        );
    }

    #[test]
    fn the_registry_lists_each_pair_once_in_numbering_order() {
        let registered = registered_in_order();
        assert!(!registered.is_empty(), "registre vide");
        for (index, pair) in registered.chunks(2).enumerate() {
            let expected = u32::try_from(index + 1).expect("moins de 2^32 migrations");
            let [up, down] = pair else {
                panic!("migration sans son down : {pair:?}");
            };
            assert_eq!(
                parse_migration_name(up),
                Some((expected, "up")),
                "position {expected} du registre : attendu {expected:04}_…_up.sql, trouvé {up}"
            );
            assert_eq!(
                parse_migration_name(down),
                Some((expected, "down")),
                "position {expected} du registre : attendu {expected:04}_…_down.sql, trouvé {down}"
            );
            assert_eq!(
                up.strip_suffix("_up.sql"),
                down.strip_suffix("_down.sql"),
                "le down de {up} doit porter le même nom : {down}"
            );
        }
    }
}
