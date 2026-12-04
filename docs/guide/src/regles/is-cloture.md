# Impôt sur les sociétés et clôture

L’impôt sur les sociétés se calcule sur le résultat de l’exercice, après imputation des déficits antérieurs. La clôture fige ce calcul : le résultat d’un exercice clos n’est jamais recalculé après coup. Les acomptes d’IS sont au chapitre [Échéances d’État](echeances.md) (`R-ECH-07`).

### R-IS-01 — L’IS vaut 15 % jusqu’à 42 500 € de bénéfice, 25 % au-delà, arrondi à l’euro

- **Énoncé** : le bénéfice est arrondi à l’euro, 0,50 € compté pour 1 ; l’impôt vaut 15 % jusqu’à 42 500 € et 25 % au-delà, puis il est arrondi à l’euro à son tour. Un résultat nul ou déficitaire ne produit aucun impôt.
- **Conditions et exceptions** : le taux réduit suppose une PME éligible (chiffre d’affaires inférieur à 10 M€, capital entièrement libéré et détenu à 75 % au moins par des personnes physiques). Griffe pose cette hypothèse sans la vérifier.
- **Source** : art. 1657 du CGI pour l’arrondi. Le barème et les conditions du taux réduit ne sont pas sourcés dans le code.
- **Code** : `crates/griffe-core/src/accounting.rs` `corporate_income_tax`, `round_to_euro`
- **Tests** : `crates/griffe-core/src/accounting.rs` `is_is_zero_on_a_loss_or_break_even`, `is_applies_the_reduced_rate_up_to_the_ceiling`, `is_applies_the_normal_rate_above_the_ceiling`, `corporate_income_tax_is_rounded_to_the_euro_like_the_2065`, `the_rounded_tax_is_a_whole_number_of_euros_within_half_a_euro_of_the_exact_one`, `is_is_monotone_and_bounded_by_the_normal_rate`
- **Limite connue** : les conditions d’éligibilité au taux réduit ne sont pas contrôlées.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-IS-02 — Les déficits antérieurs s’imputent dans la limite de 1 M€, plus 50 % de l’excédent

- **Énoncé** : le stock de déficits fiscaux reportables s’impute sur le bénéfice de l’exercice, dans la limite de 1 000 000 €, majorée de la moitié du bénéfice qui dépasse ce montant. Un exercice nul ou déficitaire n’impute rien : son déficit s’ajoute au stock.
- **Conditions et exceptions** : le stock part du bilan d’ouverture (déficits repris d’avant Griffe) ; il n’est pas stocké, il se dérive des exercices clos.
- **Source** : art. 209 I al. 3 du CGI ; BOI-IS-DEF-10-30 § 140 et § 160.
- **Code** : `crates/griffe-core/src/accounting.rs` `LOSS_CARRY_FORWARD_CAP`, `loss_carry_forward_ceiling`, `impute_prior_losses`
- **Tests** : `crates/griffe-core/src/accounting.rs` `carry_forward_is_capped_at_one_million_plus_half_the_excess`, `a_loss_year_imputes_nothing_and_keeps_the_stock_whole`, `carry_forward_never_exceeds_stock_ceiling_or_profit` ; `crates/griffe-core/src/fiscal_year.rs` `a_prior_deficit_is_imputed_on_the_next_profit_and_lowers_the_is`, `the_opening_balance_carries_prior_tax_losses_into_the_first_close`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-IS-03 — Un déficit peut se reporter en arrière sur le bénéfice de l’exercice précédent

- **Énoncé** : à la clôture d’un exercice déficitaire, on peut choisir de reporter le déficit sur le bénéfice fiscal de l’exercice précédent clos dans Griffe, distributions exclues, dans la limite de 1 000 000 €. L’imputation se fait d’abord sur la fraction taxée au taux normal, puis sur celle au taux réduit. La créance d’IS qui en naît entre dans le résultat net.
- **Conditions et exceptions** : il faut un déficit, un exercice précédent clos ici et un bénéfice imputable. La ventilation des distributions entre les deux fractions, que le formulaire 2039-SD laisse à l’entreprise, se fait au prorata.
- **Source** : art. 220 quinquies du CGI ; BOI-IS-DEF-20-10 § 100, § 120, § 200 et § 210 ; notice 2039-SD.
- **Code** : `crates/griffe-core/src/accounting.rs` `carry_back`, `LOSS_CARRY_BACK_CAP` ; `crates/griffe-core/src/fiscal_year.rs` `CloseFiscalYear`
- **Tests** : `crates/griffe-core/src/accounting.rs` `carry_back_imputes_the_normal_rate_fraction_first`, `carry_back_excludes_distributed_profit_and_needs_a_deficit_and_a_profit`, `carry_back_credit_never_exceeds_the_tax_paid` ; `crates/griffe-core/src/fiscal_year.rs` `carrying_a_deficit_back_creates_an_is_credit_in_the_net_result`, `carry_back_is_refused_without_a_deficit_a_previous_year_or_an_imputable_profit`
- **Limite connue** : seul l’exercice précédent suivi dans Griffe peut recevoir le report.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-IS-04 — La clôture fige le résultat calculé ; un exercice approuvé ne change plus, même en SQL

- **Énoncé** : clore un exercice enregistre un instantané du résultat et de l’impôt, jamais recalculé ensuite. Un exercice approuvé est immuable : des déclencheurs SQL refusent sa modification et sa suppression. Un projet non approuvé reste modifiable et supprimable, sous révision ; un exercice suivi d’un exercice plus récent ne l’est plus.
- **Conditions et exceptions** : la clôture demande un profil de société, refuse un exercice qui en chevauche un autre ou qui dure plus de 24 mois, et n’est possible qu’à partir du lendemain de la fin de période. L’approbation ne peut être ni antérieure à la fin de période, ni future. Un agent ne clôt pas sans confirmation humaine.
- **Source** : choix produit pour le gel ; la durée maximale de 24 mois couvre un premier exercice ou un changement de date de clôture ; elle n’est pas sourcée dans le code.
- **Code** : `crates/griffe-core/src/fiscal_year.rs` `CloseFiscalYear`, `ApproveFiscalYear`, `UpdateFiscalYearAppropriation`, `DeleteFiscalYear` ; `crates/griffe-core/src/store/migrations/0011_fiscal_year_immutability_up.sql`
- **Tests** : `crates/griffe-core/src/fiscal_year.rs` `closing_a_year_freezes_the_computed_result_and_chains_retained_earnings`, `an_approved_year_is_immutable_even_by_direct_sql`, `a_year_with_a_successor_is_neither_editable_nor_deletable`, `amending_with_a_stale_revision_is_a_conflict`, `closing_an_overlapping_period_is_refused`, `a_period_longer_than_twenty_four_months_is_refused`, `closing_before_the_period_has_ended_is_refused_until_the_day_after`, `closing_as_an_agent_requires_human_confirmation`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-IS-05 — L’affectation du résultat respecte la réserve légale et le bénéfice distribuable

- **Énoncé** : le cumul de la réserve légale ne peut pas dépasser le dixième du capital social, et les dividendes ne peuvent pas dépasser le bénéfice distribuable : la clôture refuse au-delà. La dotation minimale, un vingtième du bénéfice diminué des pertes antérieures tant que la réserve n’atteint pas le dixième du capital, n’est pas imposée : le parcours de clôture la propose et signale une dotation insuffisante. Un exercice en perte porte un report à nouveau négatif et n’admet aucune affectation.
- **Conditions et exceptions** : le premier exercice clos hérite des capitaux propres du bilan d’ouverture.
- **Source** : art. L232-10 du Code de commerce pour la réserve légale.
- **Code** : `crates/griffe-core/src/fiscal_year.rs` `CloseFiscalYear`, `UpdateFiscalYearAppropriation`, `minimum_legal_reserve`
- **Tests** : `crates/griffe-core/src/fiscal_year.rs` `legal_reserve_beyond_ten_percent_of_capital_is_refused`, `dividends_beyond_the_distributable_are_refused`, `a_loss_year_carries_a_negative_retained_earnings_and_allows_no_appropriation`, `the_first_closed_year_inherits_the_opening_balance_equity`
- **Limite connue** : une dotation inférieure au minimum n’est pas bloquée ; elle est seulement signalée.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-IS-06 — Des dividendes approuvés ouvrent un formulaire 2777, au prélèvement forfaitaire

- **Énoncé** : des dividendes mis en paiement ouvrent une échéance 2777 le 15 du mois suivant, reportée au jour ouvré. Elle est chiffrée à 12,8 % de prélèvement forfaitaire non libératoire, plus les prélèvements sociaux : 17,2 % jusqu’en 2025, 18,6 % pour les revenus perçus à compter du 1er janvier 2026.
- **Conditions et exceptions** : le taux social se choisit sur l’année de mise en paiement.
- **Source** : loi de financement de la sécurité sociale pour 2026 pour le taux de 18,6 %. Le taux de 12,8 % n’est pas sourcé dans le code.
- **Code** : `crates/griffe-core/src/fiscal.rs` `DIVIDEND_INCOME_TAX_BPS`, `dividend_social_charges_bps`, `dividends_2777_due_on`
- **Tests** : `crates/griffe-core/src/fiscal.rs` `approved_dividends_open_a_2777_deadline_priced_at_the_flat_tax`, `the_2777_is_due_on_the_15th_of_the_month_after_payment_moved_to_a_business_day`
- **Limite connue** : la dispense de prélèvement forfaitaire sur demande du bénéficiaire n’apparaît pas dans le calcul : le montant est celui du prélèvement plein.
- **Relu** : 3 décembre 2026, sur `f946fa80`.
