# Relances

Une relance est une lettre préparée par Griffe, à une date que la série calcule. Le journal des relances ne garde que des faits (préparée, envoyée, reportée, sautée) ; la file du jour s’en dérive. Le brouillon est un fichier `.eml` non envoyé ; l’envoi passe par le courrier, ou reste un fait marqué par l’humain.

### R-REL-01 — Une prospection suit J0, puis 3, 7 et 14 jours ouvrés après le dernier geste

- **Énoncé** : la série de prospection a quatre moments : un premier message à la date déjà posée, puis un rappel 3, 7 et 14 jours ouvrés après le dernier geste. Les jours ouvrés vont du lundi au vendredi. Après quatre envois, la série est épuisée.
- **Conditions et exceptions** : sauter un moment avance comme un envoi ; reporter ne fait pas avancer la série. Retirer le dernier envoi rend le moment précédent. Un dossier engagé finit sa série. Un agent ne marque pas un envoi sans confirmation humaine.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/domain/follow_up.rs` `PROSPECT_CADENCE`, `CadenceStep` ; `crates/griffe-core/src/domain/calendar.rs` `add_weekdays` ; `crates/griffe-core/src/follow_up/commands.rs` `MarkFollowUpSent`, `SkipFollowUpStep`, `RetractLastFollowUp`
- **Tests** : `crates/griffe-core/src/domain/follow_up.rs` `marking_sent_advances_a_prospect_by_the_next_gap`, `a_friday_send_waits_three_weekdays`, `a_wednesday_send_skips_the_weekend`, `skip_advances_like_a_send`, `retracting_a_send_restores_the_previous_step`, `four_sends_exhaust_the_prospect_cadence` ; `crates/griffe-core/src/follow_up.rs` `an_agent_cannot_mark_sent_without_confirmation`, `an_engaged_dossier_finishes_its_series_and_stays_on_the_day`
- **Limite connue** : un jour férié en semaine compte comme jour ouvré dans ce calcul (`a_weekday_holiday_still_counts`), à la différence des échéances fiscales (`R-ECH-04`).
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-REL-02 — Une facture impayée se relance à l’échéance, puis à J+7, J+15 et J+30

- **Énoncé** : la série d’impayé compte en jours de calendrier depuis la date d’échéance de la facture : J+0, J+7, J+15, J+30. Une facture impayée due aujourd’hui entre dans la file.
- **Conditions et exceptions** : ces écarts sont propres aux factures ; changer la série des prospections ne les touche pas.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/domain/follow_up.rs` `INVOICE_CADENCE`
- **Tests** : `crates/griffe-core/src/domain/follow_up.rs` `invoice_due_is_absolute_from_the_invoice_due_date` ; `crates/griffe-core/src/follow_up.rs` `an_unpaid_invoice_due_today_joins_the_queue`, `invoice_reminders_keep_their_own_gaps`
- **Limite connue** : les jours de calendrier ne sont pas reportés au jour ouvré.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-REL-03 — Un report va d’un à 366 jours et ne fait pas avancer la série

- **Énoncé** : reporter une relance garde le moment de la série et déplace sa date, qui remplace la date calculée. Un report en nombre de jours compte depuis aujourd’hui et doit être compris entre 1 et 366 ; « lundi prochain » est strictement après aujourd’hui.
- **Conditions et exceptions** : aucune.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/domain/follow_up.rs` `snooze_in_days`, `snooze_date` ; `crates/griffe-core/src/follow_up/commands.rs` `SnoozeFollowUp`
- **Tests** : `crates/griffe-core/src/domain/follow_up.rs` `snooze_in_days_counts_from_today_and_refuses_outside_one_to_366`, `snooze_next_monday_is_strictly_after_today`, `snoozing_does_not_advance_and_overrides_the_due_date` ; `crates/griffe-core/src/follow_up.rs` `snooze_keeps_the_step_and_moves_the_date`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-REL-04 — Une opposition à la prospection se garde en empreinte, jamais en clair

- **Énoncé** : une personne qui s’oppose à la prospection entre dans la liste d’opposition et y reste, même si sa fiche est effacée. La liste ne garde que l’empreinte HMAC-SHA256 de l’adresse normalisée, la source (à la main ou tirée d’une réponse) et la date. La clé d’empreinte est un secret de 32 octets tiré une fois par coffre et gardé dans la base chiffrée : elle reste la même après une montée de format, un changement de phrase de passe, une sauvegarde et une restauration.
- **Conditions et exceptions** : l’adresse est normalisée avant l’empreinte : espaces aux bouts, préfixe `mailto:` et chevrons retirés, puis tout en minuscules. Une adresse sans un seul @, sans domaine pointé ou avec un espace est refusée. Inscrire une opposition ne demande pas de confirmation ; un agent ne la retire jamais sans validation humaine. Les commandes portent l’empreinte, pas l’adresse, pour que le journal d’audit ne la contienne pas.
- **Source** : RGPD, article 21, paragraphes 2 et 3 ; ADR-0007 du plan Griffe.
- **Code** : `crates/griffe-core/src/prospection/opt_out.rs` `normalize_opt_out_address`, `opt_out_tag`, `ensure_opt_out_key`, `RecordOptOut`, `WithdrawOptOut`
- **Tests** : `crates/griffe-core/src/prospection/opt_out.rs` `equivalent_writings_of_an_address_normalize_to_the_same_text`, `equivalent_addresses_share_one_tag_and_distinct_ones_do_not`, `an_opposition_is_recorded_once_and_matches_every_writing`, `an_agent_cannot_withdraw_an_opposition_without_a_human`, `no_table_of_the_vault_keeps_the_address_in_clear`, `the_tag_key_survives_format_upgrades_reopening_and_restore`, `two_vaults_give_different_tags_to_the_same_address` ; `crates/griffe-core/src/store/files_key_tests.rs` `the_opposition_key_follows_a_v2_vault_through_its_v3_migration_and_every_copy`
- **Limite connue** : l’alias + d’une partie locale, les points d’une adresse Gmail et le punycode d’un domaine internationalisé ne sont pas ramenés à une seule écriture : deux écritures donnent deux empreintes. La liste n’est encore consultée par aucun envoi ni exposée dans une interface.
- **Relu** : 15 décembre 2026, sur `7088eeed`.
