# Banque, dépenses, prévisionnel

Le relevé bancaire est la source des encaissements et des paiements : Griffe l’importe tel que la banque l’exporte, puis on rapproche chaque ligne d’une facture, d’une dépense ou d’un compte de bilan. Le prévisionnel lit ces mêmes faits pour projeter la trésorerie.

### R-BQ-01 — Un relevé s’importe tel que la banque l’exporte

- **Énoncé** : l’analyse prend les octets du fichier et devine ce qui peut l’être : l’encodage (UTF-8, avec ou sans BOM, sinon Windows-1252), le format (OFX, CSV ou xlsx), le séparateur, la décimale, les séparateurs de milliers, le format de date et les colonnes par leur nom. Une ligne de données illisible est sautée et rapportée, sans faire échouer l’import.
- **Conditions et exceptions** : l’import échoue s’il ne reste aucune transaction, avec un message qui dit le format attendu. Une indication de format force la lecture quand la détection se trompe. L’analyse est pure : elle n’écrit rien ; c’est `ImportBankTransactions` qui enregistre.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/billing/import.rs` `parse_bank_statement` ; `crates/griffe-core/src/billing/commands.rs` `ImportBankTransactions`
- **Tests** : `crates/griffe-core/src/billing/import.rs` `real_bank_exports_import_without_any_option`, `a_latin1_export_with_debit_credit_columns_and_a_preamble_is_read`, `a_footer_line_is_skipped_and_reported_not_fatal`, `amounts_in_every_bank_notation_are_read`, `dates_in_every_bank_notation_are_read`, `empty_csv_after_header_is_rejected_with_the_expected_format`, `statement_parser_never_panics_on_arbitrary_bytes`
- **Limite connue** : un fichier sans en-tête reconnu retombe sur des colonnes supposées (date, libellé, montant) ; la supposition peut être fausse.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-BQ-02 — Réimporter un relevé ne duplique rien

- **Énoncé** : une transaction déjà connue est ignorée à l’import. Quand la banque donne un identifiant de transaction (le `FITID` de l’OFX, ou l’identifiant de certains CSV), c’est lui la clé ; sinon, le triplet date, montant, libellé.
- **Conditions et exceptions** : le même relevé réimporté dans un autre format ne crée pas de doublon quand l’identifiant est présent.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/billing/commands.rs` `ImportBankTransactions` ; `crates/griffe-core/src/store/migrations/0004_billing_up.sql` ; `crates/griffe-core/src/store/migrations/0018_bank_fitid_up.sql`
- **Tests** : `crates/griffe-core/src/billing.rs` `importing_the_same_csv_twice_does_not_duplicate_transactions`, `re_importing_the_same_statement_under_another_format_creates_no_duplicate_with_fitid`
- **Limite connue** : l’index unique sur le triplet date, montant, libellé reste en place : deux mouvements réels de même date, même montant et même libellé n’en font qu’un.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-BQ-03 — Rapprocher une ligne de relevé crée le fait, le défaire l’efface

- **Énoncé** : rapprocher un crédit d’une facture enregistre un encaissement ; rapprocher un débit d’une dépense du même montant lie les deux. Défaire le rapprochement libère la transaction et annule l’encaissement qu’il avait créé. Une ligne peut aussi solder un compte de bilan, sans encaissement ni dépense.
- **Conditions et exceptions** : une transaction déjà rapprochée est refusée ; un crédit, ou un montant différent, ne se rapproche pas d’une dépense ; un rapprochement dans un exercice clos est refusé. Une dépense créée depuis un débit demande un humain.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/billing/commands.rs` `ReconcileTransaction`, `UnreconcileTransaction`, `SettleBankTransaction`, `UnsettleBankTransaction` ; `crates/griffe-core/src/expenses.rs` `ReconcileExpense`
- **Tests** : `crates/griffe-core/src/billing.rs` `reconciling_a_transaction_records_a_matching_payment`, `reconciling_an_already_reconciled_transaction_is_rejected`, `unreconciling_a_pre_0013_reconciliation_frees_the_transaction_without_guessing`, `unreconciling_frees_the_transaction_and_voids_the_payment_it_created`, `a_statement_line_can_settle_a_balance_sheet_account_and_be_unsettled` ; `crates/griffe-core/src/expenses.rs` `reconciling_an_expense_with_a_debit_of_the_same_amount_links_both_ways`, `a_credit_or_a_different_amount_cannot_be_reconciled_with_an_expense`, `recording_an_expense_from_a_debit_creates_it_reconciled_and_needs_a_human`, `reconciling_into_a_closed_fiscal_year_is_refused`
- **Limite connue** : un rapprochement antérieur à la migration 0013 est libéré sans deviner l’encaissement qu’il aurait créé.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-BQ-04 — Une dépense d’un exercice clos ne change plus

- **Énoncé** : une dépense se corrige en réécrivant son état complet, sous révision : une révision périmée est un conflit. Une dépense datée dans un exercice clos ne se modifie plus, et une dépense antérieure au bilan d’ouverture est refusée.
- **Conditions et exceptions** : supprimer une dépense est définitif ; un agent ne fait que déposer une action en attente.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/expenses.rs` `RecordExpense`, `UpdateExpense`, `DeleteExpense`
- **Tests** : `crates/griffe-core/src/expenses.rs` `updating_an_expense_rewrites_its_full_state_and_bumps_the_revision`, `updating_with_a_stale_revision_is_a_conflict`, `an_expense_inside_a_closed_fiscal_year_can_no_longer_change`, `an_expense_dated_before_the_opening_balance_is_refused`, `an_agent_deleting_an_expense_only_files_a_pending_action`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-PRV-01 — Ajouter une facture impayée ne fait jamais baisser la trésorerie projetée

- **Énoncé** : le prévisionnel projette douze mois consécutifs à partir du mois courant : factures émises non payées au mois de leur échéance, missions signées non facturées, pipeline pondéré réparti sans perdre un centime, moins les charges connues. Ajouter une facture impayée ne peut faire baisser aucun mois.
- **Conditions et exceptions** : le calcul est pur ; les données viennent de la base par `build_forecast_inputs`.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/forecast.rs` `forecast_12_months`, `ForecastInputs`, `build_forecast_inputs`
- **Tests** : `crates/griffe-core/src/forecast.rs` `projects_exactly_twelve_consecutive_months_starting_from_today`, `an_unpaid_invoice_lands_in_the_month_of_its_due_date_only`, `weighted_pipeline_is_spread_across_all_twelve_months_without_losing_a_cent`, `adding_an_unpaid_invoice_never_decreases_any_months_projected_cash`
- **Limite connue** : les charges récurrentes futures sont estimées sur une moyenne de mois passés.
- **Relu** : 3 décembre 2026, sur `f946fa80`.
