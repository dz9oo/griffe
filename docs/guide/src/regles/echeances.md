# Échéances d’État

Les échéances sont la liste des démarches à faire auprès de l’administration : TVA, impôt sur les sociétés, liasse, cotisation foncière, honoraires. Griffe les date et les chiffre quand il le peut ; la personne les dépose ailleurs et note le dépôt. La lecture qui les rassemble est `society_duties`, appelée par la fenêtre, par `griffe society` et par l’outil MCP `society.duties`.

Les dates restent indicatives : elles dérivent de la clôture d’exercice déclarée au profil, et de l’année civile à défaut (en-tête de `crates/griffe-core/src/fiscal.rs`).

### R-ECH-01 — Une échéance antérieure au début du coffre est un rattrapage, pas un retard

- **Énoncé** : chaque échéance porte un drapeau `catch_up`, vrai quand sa date limite précède le jour où le coffre a commencé à servir. Une échéance de rattrapage reste dans la liste, mais elle n’est jamais « la prochaine démarche » du tableau de la société, et elle ne compte pas comme un retard.
- **Conditions et exceptions** : le début du coffre vient de `setup.created_on`, posé à la création ; à défaut, de la date du premier événement du journal d’audit ; à défaut, du jour même (coffre vierge). La migration `0026_vault_started_on` a rempli `created_on` à partir du journal pour les coffres existants. Un rattrapage se marque déposé par `MarkCatchUpFiled`.
- **Source** : choix produit. Une démarche antérieure à Griffe a pu être faite ailleurs ; Griffe ne la présente pas comme une faute.
- **Code** : `crates/griffe-core/src/setup.rs` `vault_started_on` ; `crates/griffe-core/src/society/mod.rs` `society_duties`, `society_home` ; `crates/griffe-core/src/society/filings.rs` `MarkCatchUpFiled`
- **Tests** : `crates/griffe-core/src/society/mod.rs` `duties_before_vault_start_are_catch_up_not_overdue`, `catch_up_at_due_clears_pre_vault_duties`
- **Limite connue** : pour un coffre dont `created_on` est vide, la date retenue est celle du premier geste journalisé, pas celle d’une installation antérieure sans geste.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-ECH-02 — La liste couvre douze mois en arrière et douze mois en avant

- **Énoncé** : `society_duties` retient les échéances dont la date tombe entre le plus tardif de « aujourd’hui moins douze mois » et « l’ouverture du bilan repris », et aujourd’hui plus douze mois. Une échéance déjà déposée dans cette fenêtre reste visible, avec sa date de dépôt. L’assemblée d’approbation n’en fait pas partie : elle n’a pas de démarche extérieure.
- **Conditions et exceptions** : une CA3 non déposée reste dans la liste tant qu’elle est dans la fenêtre, même vieille de plusieurs mois. La prochaine démarche affichée est la première non déposée et hors rattrapage (`R-ECH-01`).
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/society/mod.rs` `society_duties`, `duty_window_start`
- **Tests** : `crates/griffe-core/src/society/mod.rs` `an_unfiled_ca3_older_than_two_months_stays_on_the_list`, `next_duty_skips_what_is_already_filed`, `marking_a_duty_filed_is_visible_on_the_briefing_and_retractable`, `approval_meeting_has_no_external_briefing`
- **Limite connue** : une échéance plus ancienne que la fenêtre n’apparaît plus, déposée ou non.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-ECH-03 — Le jour limite de la CA3 suit la grille officielle

- **Énoncé** : le jour du mois où la CA3 doit être télédéclarée dépend de la zone du siège (Paris et départements 92, 93, 94, ou les autres), de la catégorie de redevable (entreprise individuelle selon l’initiale du nom, société hors SA, SA et SAS, autres) et, pour les sociétés de la zone parisienne, des deux premiers chiffres du SIREN. Le jour est toujours entre le 15 et le 24. La grille complète est dans l’en-tête du module.
- **Conditions et exceptions** : la zone se lit sur les deux premiers chiffres du code postal ; la forme juridique est reconnue dans un texte libre. Les SAS et SASU sont assimilées aux SA, comme le retient l’administration.
- **Source** : BOI-TVA-DECLA-20-20-10-10 ; art. 39 de l’annexe IV au CGI, qui renvoie depuis le 1er janvier 2025 à l’art. D. 161-11 du code des impositions sur les biens et services.
- **Code** : `crates/griffe-core/src/domain/vat_filing.rs` `Ca3FilingRule`, `derive`
- **Tests** : `crates/griffe-core/src/domain/vat_filing.rs` `a_sasu_in_paris_files_on_the_23rd_or_24th_by_siren_leading_pair`, `outside_paris_the_siren_does_not_matter`, `sole_traders_depend_on_the_name_initial_and_zone`, `every_cell_of_the_grid_is_between_15_and_24`
- **Limite connue** : le module ne produit que le jour du mois ; le report au jour ouvré est `R-ECH-04`.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-ECH-04 — Une date limite qui tombe un jour non ouvré passe au jour ouvré suivant

- **Énoncé** : une date limite un samedi, un dimanche ou un jour férié est reportée au premier jour ouvré qui suit. Les jours fériés sont les onze jours fériés nationaux, fêtes mobiles comprises, calculées à partir de Pâques.
- **Conditions et exceptions** : s’applique notamment aux CA3, à la CA12 et au formulaire 2777 ; le lundi de Pentecôte compte comme férié.
- **Source** : non citée dans le code.
- **Code** : `crates/griffe-core/src/domain/calendar.rs` `next_french_business_day_on_or_after`, `is_french_business_day`, `french_public_holidays`
- **Tests** : `crates/griffe-core/src/fiscal.rs` `a_ca3_falling_on_a_sunday_before_whit_monday_moves_to_the_tuesday`, `a_ca12_is_always_due_on_a_business_day_after_the_exercise_closes` ; `crates/griffe-core/src/domain/calendar.rs` `fixed_holidays_are_never_business_days`, `easter_sunday_matches_known_reference_dates`
- **Limite connue** : les jours fériés propres à l’Alsace-Moselle ne sont pas dans la liste.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-ECH-05 — Le régime simplifié de TVA s’arrête avec les exercices ouverts à partir du 1er janvier 2027

- **Énoncé** : un exercice qui s’ouvre avant le 1er janvier 2027 relève encore du régime simplifié s’il est déclaré : deux acomptes et une CA12. Un exercice ouvert à partir de cette date relève du réel normal, en CA3 trimestrielle sauf option pour le mensuel. La bascule est une constante nommée, pas un test sur l’année.
- **Conditions et exceptions** : un exercice décalé ouvert en 2026 et clos en 2027 garde le régime simplifié et dépose une CA12 E ; la première CA3 trimestrielle part du premier jour du nouvel exercice.
- **Source** : art. 38 de la loi n° 2025-127 du 14 février 2025 (loi de finances pour 2025) ; rescrit BOI-RES-TVA-000253 pour les exercices décalés.
- **Code** : `crates/griffe-core/src/fiscal.rs` `SIMPLIFIED_REGIME_REPEAL`, `simplified_regime_applies_to`, `VatFilingScheme`, `for_exercise`
- **Tests** : `crates/griffe-core/src/fiscal.rs` `the_simplified_regime_ends_with_exercises_opened_from_2027`, `an_offset_simplified_exercise_opened_in_2026_still_files_a_ca12e_and_no_ca3_yet`, `the_first_quarterly_ca3_after_a_simplified_exercise_starts_with_the_new_exercise`
- **Limite connue** : aucune autre bascule datée n’est modélisée.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-ECH-06 — Au régime simplifié, deux acomptes de TVA, sauf dispense sous 1 000 €

- **Énoncé** : un redevable au régime simplifié reçoit deux acomptes de TVA (formulaire 3514), en juillet pour 55 % et en décembre pour 40 % de la base, puis sa CA12 annuelle. Aucun acompte n’est dû si la TVA de l’exercice précédent est inférieure à 1 000 €.
- **Conditions et exceptions** : ne s’applique qu’aux exercices encore au régime simplifié (`R-ECH-05`).
- **Source** : art. 287, 3 du CGI pour la dispense. Les taux de 55 % et 40 % ne sont pas sourcés dans le code.
- **Code** : `crates/griffe-core/src/fiscal.rs` `VAT_INSTALMENT_DISPENSATION`, `VatInstalment`
- **Tests** : `crates/griffe-core/src/fiscal.rs` `vat_instalments_are_55_and_40_percent_unless_the_base_is_under_1000_euros`, `a_simplified_filer_with_little_vat_is_dispensed_from_instalments`, `a_simplified_filer_gets_its_3514_instalment_the_ca12_and_then_quarterly_ca3s`
- **Limite connue** : les montants sont indicatifs et lus sur les données saisies.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-ECH-07 — Un acompte d’impôt sur les sociétés vaut le quart de l’impôt de référence, sauf dispense sous 3 000 €

- **Énoncé** : les acomptes d’IS tombent le 15 mars, le 15 juin, le 15 septembre et le 15 décembre. Chacun vaut le quart de l’IS de l’exercice de référence. Si cet impôt est inférieur à 3 000 €, la démarche apparaît comme dispensée. Si l’impôt de référence est inconnu, le montant est inconnu, pas zéro.
- **Conditions et exceptions** : l’impôt de référence est celui de l’exercice précédent suivi dans le coffre ; s’il précède le bilan d’ouverture, c’est l’impôt repris au bilan (`griffe year opening set --prior-is`), ou rien.
- **Source** : non citée dans le code.
- **Code** : `crates/griffe-core/src/fiscal.rs` `IS_ACOMPTE_DISPENSATION`, `fiscal_calendar` ; `crates/griffe-core/src/society/mod.rs` `society_duties`
- **Tests** : `crates/griffe-core/src/society/mod.rs` `is_acompte_briefing_is_a_quarter_of_prior_is`, `is_acompte_below_three_thousand_is_a_waiver`, `is_acompte_without_prior_is_is_unknown_not_zero` ; `crates/griffe-core/src/fiscal.rs` `is_acompte_wraps_around_to_march_of_next_year`
- **Limite connue** : le montant est indicatif : il ne vaut que ce que vaut l’impôt de référence enregistré.
- **Relu** : 3 décembre 2026, sur `f946fa80`.
