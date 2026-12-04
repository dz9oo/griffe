# Factures

Une facture émise par Griffe ne se modifie plus. On l’annule par un avoir, on constate une perte si elle ne sera pas payée ; on ne la réécrit jamais. Cette immuabilité est tenue par la base elle-même, pas seulement par l’application.

### R-FAC-01 — Les numéros de facture se suivent sans trou, `FA-AAAA-NNNN`, et repartent à 1 chaque année

- **Énoncé** : l’émission alloue le numéro suivant dans la transaction même, par un `UPSERT` atomique sur `invoice_sequences`. Sous concurrence, SQLite sérialise les écrivains : deux émissions ne peuvent pas lire la même valeur. Le numéro a la forme `FA-2026-0001`, et la séquence repart à 1 l’année suivante.
- **Conditions et exceptions** : une facture importée d’un autre outil garde son propre numéro et n’alloue pas de `FA-`. Un agent n’émet pas de facture sans confirmation humaine. Une facture sans ligne est refusée.
- **Source** : non citée dans le code.
- **Code** : `crates/griffe-core/src/billing/row.rs` `allocate_invoice_number` ; `crates/griffe-core/src/billing/commands.rs` `EmitInvoice`, `ImportIssuedInvoice`
- **Tests** : `crates/griffe-core/src/billing.rs` `invoice_numbers_are_sequential_per_fiscal_year_starting_at_one`, `an_agent_cannot_emit_an_invoice_without_human_confirmation`, `emitting_with_no_lines_is_rejected`, `importing_a_tiime_invoice_keeps_its_number_and_does_not_allocate_fa`, `mixing_import_then_emit_is_a_documented_footgun_not_a_sql_abort` ; `crates/griffe-core/tests/invoice_numbering_multiprocess.rs` `numbering_has_no_gap_or_duplicate_across_threads_and_processes`
- **Limite connue** : l’année de la séquence est l’année civile de la date d’émission (`issued_on.year()`), même si la variable s’appelle `fiscal_year`. Pour un exercice décalé, la séquence repart au 1er janvier, pas au premier jour de l’exercice. Mélanger import et émission sur une même année est un piège documenté par un test, pas une erreur SQL.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-FAC-02 — Une facture émise ne se modifie ni ne se supprime, même en SQL direct

- **Énoncé** : des déclencheurs SQL refusent toute modification et toute suppression d’une facture et de ses lignes. La seule façon d’annuler une facture est un avoir, qui est une facture à part entière.
- **Conditions et exceptions** : aucune ; le refus vient de la base, quel que soit le chemin d’écriture.
- **Source** : choix produit, posé dans la migration.
- **Code** : `crates/griffe-core/src/store/migrations/0004_billing_up.sql` ; `crates/griffe-core/src/billing/commands.rs` `IssueCreditNote`
- **Tests** : `crates/griffe-core/src/billing.rs` `an_issued_invoice_can_never_be_updated_or_deleted`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-FAC-03 — Les factures forment une chaîne d’empreintes ; une retouche en base la casse

- **Énoncé** : chaque facture porte l’empreinte de sa forme canonique, liée à l’empreinte de la facture précédente, tous exercices confondus. La vérification relit la chaîne et signale la première rupture.
- **Conditions et exceptions** : une facture modifiée directement dans la base, en contournant les déclencheurs, casse la chaîne.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/billing/totals.rs` `compute_invoice_hash` ; `crates/griffe-core/src/billing/queries.rs` `verify_chain`
- **Tests** : `crates/griffe-core/src/billing.rs` `the_hash_chain_links_consecutive_invoices_and_verifies_intact`, `tampering_an_invoice_directly_in_the_database_breaks_the_chain`
- **Limite connue** : la chaîne prouve une altération, elle ne la répare pas.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-FAC-04 — Un avoir annule une facture entière, une seule fois

- **Énoncé** : un avoir reprend les lignes de la facture, négatées. Il annule exactement la facture, qui sort de la balance âgée.
- **Conditions et exceptions** : on ne crédite pas deux fois la même facture, on ne crédite pas un avoir, ni une facture importée, ni une facture passée en perte. Un agent n’émet pas d’avoir sans confirmation humaine.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/billing/commands.rs` `IssueCreditNote`
- **Tests** : `crates/griffe-core/src/billing.rs` `a_credit_note_exactly_cancels_the_original_invoice`, `an_invoice_cancelled_by_a_credit_note_leaves_the_aged_balance`, `cannot_credit_the_same_invoice_twice`, `cannot_credit_a_credit_note`, `issue_credit_note_on_an_imported_invoice_is_refused`, `cannot_write_off_twice_or_credit_after_write_off`
- **Limite connue** : pas d’avoir partiel.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-FAC-05 — Une créance perdue se constate par une perte, jamais par un avoir

- **Énoncé** : constater qu’un reste dû ne sera pas payé pose une perte sur créance (654), sans contre-passer le chiffre d’affaires (706). La facture sort de la balance âgée. Après un paiement partiel, seule la part restante passe en perte.
- **Conditions et exceptions** : refusée pour un avoir, une facture déjà créditée ou entièrement payée, une seconde perte, une date antérieure à l’émission, un exercice clos ou un mois de TVA déjà déclaré. Un agent ne fait que déposer une action en attente. Rétablir la créance est une contre-écriture datée, refusée si le mois de la perte est déclaré.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/billing/commands.rs` `WriteOffReceivable`, `RetractWriteOff`
- **Tests** : `crates/griffe-core/src/billing.rs` `writing_off_an_unpaid_invoice_clears_aged_balance_without_a_credit_note`, `partial_payment_writes_off_only_the_remainder`, `cannot_write_off_a_credited_or_fully_paid_invoice`, `cannot_write_off_in_a_filed_month`, `cannot_write_off_in_a_closed_fiscal_year`, `an_agent_only_deposits_a_pending_write_off`, `retracting_a_write_off_restores_aged_balance`, `cannot_retract_when_the_write_off_month_is_filed` ; `crates/griffe-core/src/ledger.rs` `write_off_posts_654_and_does_not_reverse_706`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.
