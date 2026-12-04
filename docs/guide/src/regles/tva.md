# TVA

Griffe tient la TVA d’une société de prestations de services : collectée à l’encaissement, déductible au paiement, liquidée par mois écoulé. Il prépare les cases de la CA3 ; la déclaration se dépose ailleurs. Les échéances de dépôt sont au chapitre [Échéances d’État](echeances.md).

### R-TVA-01 — La TVA d’une facture s’arrondit une fois par taux, jamais ligne par ligne

- **Énoncé** : les totaux d’une facture se calculent par taux : la TVA est arrondie sur le total hors taxe de chaque taux. Une facture de cinquante lignes au même taux ne dérive pas de plusieurs centimes. Le TTC est toujours la somme du HT et de la TVA.
- **Conditions et exceptions** : plusieurs taux sur une facture donnent autant de calculs indépendants.
- **Source** : non citée dans le code ; la règle est posée comme invariante dans l’en-tête du module.
- **Code** : `crates/griffe-core/src/billing/totals.rs` `compute_totals`
- **Tests** : `crates/griffe-core/src/billing/totals.rs` `rounding_happens_once_per_rate_not_once_per_line`, `multiple_rates_are_broken_down_independently`, `total_ttc_always_equals_ht_plus_vat`, `vat_rate_table_matches_expected_amounts`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-TVA-02 — La TVA d’une prestation devient exigible à l’encaissement

- **Énoncé** : une facture de prestation s’écrit à sa date : 411 au TTC, 706 au HT, 445881 pour la TVA en attente. À chaque encaissement, la part de TVA correspondante passe de 445881 à 445710, au prorata ; l’encaissement qui solde la facture prend le reste, pour que la somme des parts égale la TVA de la facture. La TVA collectée d’un mois est donc celle des encaissements du mois.
- **Conditions et exceptions** : un avoir sur une facture non encaissée reprend la TVA en attente ; annuler un encaissement rend la TVA déplacée à l’attente. Une vente ou un encaissement daté dans un exercice clos est refusé.
- **Source** : CGI art. 269, 2, c (option pour les encaissements des prestations de services).
- **Code** : `crates/griffe-core/src/ledger.rs` `service_sale_entry`, `vat_transferred_on_receipt` ; `crates/griffe-core/src/journal.rs` `sync_sale`, `sync_collection`
- **Tests** : `crates/griffe-core/src/billing.rs` `an_unpaid_service_invoice_keeps_vat_pending_until_collection`, `a_partial_receipt_then_the_balance_moves_the_hand_set_vat_cents`, `a_credit_note_on_an_uncollected_invoice_reverses_pending_vat`, `voiding_a_receipt_returns_the_moved_vat_to_pending`, `a_sale_or_receipt_dated_in_a_closed_exercise_is_refused` ; `crates/griffe-core/src/society/mod.rs` `collected_vat_enters_box_08_on_the_month_of_the_receipt`
- **Limite connue** : un seul sous-compte, 445881, libellé pour le taux normal ; les autres taux y sont portés ensemble. Pas d’autoliquidation intracommunautaire côté ventes.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-TVA-03 — La TVA déductible d’une dépense compte le jour où la banque paie

- **Énoncé** : une dépense entre au livre le jour de son paiement, et sa TVA déductible entre en case 20 de la CA3 du mois de ce paiement. Une dépense non payée n’entre pas. La TVA déductible saisie ne peut pas dépasser le montant de la dépense, ni ce que le taux permet.
- **Conditions et exceptions** : une dépense avancée par l’associé est portée au compte courant (455), pas en banque. Une dépense autoliquidée garde son montant entier en charge. Corriger la TVA déductible pose une nouvelle écriture, sans réécrire l’ancienne.
- **Source** : pour la constatation de la charge au paiement, CGI art. 302 septies A ter A, 1 bis, cité dans l’en-tête de `journal.rs`. Pour la TVA déductible au paiement, non citée dans le code.
- **Code** : `crates/griffe-core/src/expenses.rs` `RecordExpense` ; `crates/griffe-core/src/journal.rs` `sync_expense_payment`
- **Tests** : `crates/griffe-core/src/society/mod.rs` `deductible_vat_enters_box_20_when_the_bank_pays` ; `crates/griffe-core/src/expenses.rs` `deductible_vat_greater_than_the_total_amount_is_rejected`, `deductible_vat_is_bounded_by_the_rate`, `an_unpaid_expense_is_absent_and_the_bank_payment_is_reread_after_reopen`, `correcting_the_deductible_vat_posts_a_new_entry`, `a_reverse_charged_bank_payment_keeps_the_full_amount_as_the_charge`
- **Limite connue** : le livre n’ouvre pas de compte fournisseur 401 pour une charge non payée.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-TVA-04 — La liquidation d’un mois de TVA est une écriture posée une fois, sur confirmation humaine

- **Énoncé** : `LiquidateCa3` pose l’opération diverse d’un mois écoulé, pièce `CA3-AAAA-MM`, datée du dernier jour. Elle solde le livre tel qu’il est. La TVA déductible est arrondie à l’euro, 0,50 € compté pour 1 ; quand la ligne arrondie dépasse le livre, l’écart va au 758. Un agent ne liquide pas seul.
- **Conditions et exceptions** : refusée pour un mois non terminé, un mois déjà déclaré, un exercice clos, une déductible du livre supérieure à la ligne arrondie, ou un 445670 créditeur. Une déductible changée avant le dépôt extourne puis repose l’écriture.
- **Source** : art. 1657 du CGI pour l’arrondi à l’euro.
- **Code** : `crates/griffe-core/src/society/vat_liquidation.rs` `LiquidateCa3` ; `crates/griffe-core/src/accounting.rs` `round_to_euro`
- **Tests** : `crates/griffe-core/src/society/vat_liquidation.rs` `october_2024_posts_the_five_lines_once_and_keeps_the_opening_credit`, `an_unfinished_month_is_refused`, `a_filed_month_is_refused`, `a_closed_exercise_is_refused`, `a_deductible_above_the_rounded_euro_is_refused`, `a_changed_deductible_before_filing_reverses_and_reposts`, `a_creditor_vat_credit_is_refused`
- **Limite connue** : la liquidation ne relit pas les factures à leur date d’émission : elle part du livre.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-TVA-05 — Un remboursement de crédit de TVA demande 760 € en cours d’année, 150 € en fin d’année civile

- **Énoncé** : une demande de remboursement porte sur le crédit d’une période. En cours d’année (CA3 de janvier à novembre, ou trimestres 1 à 3), elle doit atteindre au moins 760 € ; sur la dernière déclaration de l’année civile (décembre, quatrième trimestre, ou CA12), au moins 150 €.
- **Conditions et exceptions** : la demande ne dépasse pas le crédit de la période ; une demande nulle, une seconde demande sur la même période, une période antérieure au bilan d’ouverture sont refusées. Une déclaration déposée fige la demande ; retirer le dépôt ne l’efface pas. Un agent ne fait que déposer une action en attente.
- **Source** : CGI annexe II art. 242-0 C pour le seuil de 760 €. Le seuil de 150 € n’est pas sourcé dans le code.
- **Code** : `crates/griffe-core/src/society/vat_refund.rs` `RequestVatRefund`, `refund_min` ; `crates/griffe-core/src/fiscal.rs` `VAT_REFUND_IN_YEAR_THRESHOLD`, `CA12_REFUND_THRESHOLD`
- **Tests** : `crates/griffe-core/src/society/vat_refund.rs` `a_credit_under_the_in_year_refund_threshold`, `the_same_credit_can_be_requested_on_december`, `a_partial_refund_must_meet_the_760_floor_in_march`, `a_refund_cannot_exceed_the_period_credit`, `a_second_request_on_the_same_period_is_refused`, `a_filed_declaration_locks_the_refund`, `an_agent_only_deposits_a_pending_action`
- **Limite connue** : le récit de clôture (`crates/griffe-core/src/closing.rs`) annonce un crédit « remboursable au-delà de 150 € » avec une comparaison stricte, alors que la demande accepte 150 € tout rond. À 150,00 € exactement, le récit ne mentionne pas le remboursement.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-TVA-06 — Le crédit de TVA repris d’avant Griffe se saisit une fois, puis se fige

- **Énoncé** : le crédit à reporter de la dernière CA3 déposée avant Griffe (case 27) est un fait administratif, pas un solde de bilan. Il ancre la case 22 de la période suivante ; la suite se dérive des factures et des dépenses du coffre.
- **Conditions et exceptions** : saisi une seule fois ; une seconde saisie est refusée ; une fois figé, recoller le stock reviendrait à réécrire une CA3 déposée. Un agent propose, un humain confirme.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/society/vat_carry.rs` `RecordVatCarryIn`, `vat_carry_in`
- **Tests** : `crates/griffe-core/src/society/vat_carry.rs` `recording_then_reading_back_preserves_the_period_and_credit`, `a_second_record_is_refused`, `a_recorded_credit_is_frozen`, `an_agent_only_deposits_a_pending_action` ; `crates/griffe-core/src/society/mod.rs` `a_vat_carry_in_seeds_the_next_ca3_credit_box`, `a_vat_carry_in_chains_into_the_following_period`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-TVA-07 — Une CA3 déposée garde ses cases, même nulles

- **Énoncé** : une CA3 à zéro reste due et doit être déposée. Une fois le mois marqué déposé, ses cases restent celles du dépôt, même si une facture du mois est réécrite ensuite. Une perte sur créance ne peut plus être constatée dans un mois déposé.
- **Conditions et exceptions** : une CA3 antérieure au bilan d’ouverture a des cases, sans montants. Marquer une CA3 mensuelle ne marque pas une autre CA3 en retard.
- **Source** : choix produit pour le gel ; l’obligation de déposer une déclaration à zéro n’est pas sourcée dans le code.
- **Code** : `crates/griffe-core/src/society/filings.rs` `MarkDutyFiled`, `RetractDutyFiled`, `filing_for`
- **Tests** : `crates/griffe-core/src/society/mod.rs` `ca3_at_zero_is_still_due_and_must_be_filed`, `a_filed_month_keeps_its_boxes_when_the_invoice_is_rewritten`, `ca3_before_opening_balance_has_boxes_without_amounts`, `a_monthly_ca3_filing_does_not_mark_the_overdue_one` ; `crates/griffe-core/src/billing.rs` `cannot_write_off_in_a_filed_month`
- **Limite connue** : le dépôt est déclaratif : Griffe ne vérifie pas qu’il a eu lieu.
- **Relu** : 3 décembre 2026, sur `f946fa80`.
