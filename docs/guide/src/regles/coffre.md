# Coffre et couche applicative

Ces règles ne sont pas fiscales : elles disent comment une écriture entre dans le coffre. Toute mutation passe par l’exécuteur, qu’elle vienne de la fenêtre, du terminal ou d’un agent. Le détail de l’architecture est dans [`docs/architecture.md`](https://github.com/dz9oo/griffe/blob/master/docs/architecture.md).

### R-COF-01 — Toute commande passe par l’exécuteur, dans une transaction, une seule fois par clé

- **Énoncé** : l’exécuteur ouvre une transaction `IMMEDIATE`, qui sérialise les écrivains avant même de lire la clé d’idempotence. Une commande déjà appliquée sous la même clé rend le résultat enregistré, sans s’appliquer une seconde fois. Une commande appliquée laisse une entrée au journal d’audit, avec son acteur.
- **Conditions et exceptions** : en simulation (`dry_run`), l’exécuteur rend `Outcome::DryRun` sans ouvrir de transaction ni appeler la commande : rien n’est écrit, rien n’est calculé.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/app/executor.rs` `Executor`, `execute`, `ExecutionContext`
- **Tests** : `crates/griffe-core/src/app.rs` `dry_run_writes_nothing`, `applying_a_command_writes_and_logs_the_correct_actor`, `same_idempotency_key_applies_only_once`
- **Limite connue** : la simulation ne valide pas la commande ; une commande invalide ne se révèle qu’à l’application.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-COF-02 — Un agent ne fait que proposer une commande sensible ; un humain la confirme

- **Énoncé** : une commande qui demande confirmation (`requires_confirmation`), lancée par un agent, n’est pas appliquée : elle devient une action en attente, journalisée comme telle. Un humain qui lance la même commande l’applique directement. Confirmer une action en attente l’applique une fois, au nom de l’humain qui confirme.
- **Conditions et exceptions** : une action déjà traitée, absente, ou d’un autre type que la commande attendue est refusée à la confirmation.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/app/executor.rs` `execute`, `confirm`
- **Tests** : `crates/griffe-core/src/app.rs` `agent_cannot_apply_a_command_requiring_confirmation`, `human_bypasses_confirmation_for_the_same_command`, `confirming_a_pending_action_applies_it_exactly_once`
- **Limite connue** : la liste des commandes sensibles est portée par chaque commande ; aucun test ne la recense en entier.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-COF-03 — Le journal d’audit est une chaîne d’empreintes ; une retouche en base la casse

- **Énoncé** : chaque entrée du journal porte l’empreinte SHA-256 de l’empreinte précédente et de ses champs (acteur, session, commande, contenu, issue, résultat), chacun suivi d’un octet nul pour que deux découpages différents ne se confondent pas. La vérification recalcule toute la chaîne et signale la première entrée rompue.
- **Conditions et exceptions** : le journal ne s’écrit qu’en ajout, par l’exécuteur.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/app/audit.rs` `append`, `compute_hash`, `verify_chain`
- **Tests** : `crates/griffe-core/src/app.rs` `audit_chain_detects_tampering`
- **Limite connue** : l’horodatage de l’entrée n’entre pas dans l’empreinte.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-COF-04 — Une modification part de la révision lue ; une révision périmée est un conflit

- **Énoncé** : une entité modifiable porte un numéro de révision. La commande donne la révision qu’elle a lue ; si elle a changé entre-temps, l’écriture est refusée par `AppError::Conflict`. La vérification et l’écriture se font dans la même requête.
- **Conditions et exceptions** : chaque module garde un petit adaptateur typé au-dessus de la fonction commune.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/app/revision.rs` `require_revision`, `current_revision`
- **Tests** : `crates/griffe-core/src/expenses.rs` `updating_with_a_stale_revision_is_a_conflict` ; `crates/griffe-core/src/fiscal_year.rs` `amending_with_a_stale_revision_is_a_conflict`
- **Limite connue** : aucune.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-COF-05 — Un coffre plus récent que le programme est refusé ; un coffre plus ancien est sauvegardé avant migration

- **Énoncé** : à l’ouverture, si le coffre a un schéma plus récent que le programme, l’ouverture échoue (`StoreError::SchemaTooNew`) sans rien toucher. S’il est plus ancien, une copie `backups/pre-migrate-….db` est écrite avant d’appliquer les migrations ; si la copie échoue, aucune migration n’est appliquée.
- **Conditions et exceptions** : un coffre neuf, sans version, ne reçoit pas de copie. Un coffre à jour n’en reçoit pas non plus.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/store.rs` `open_with_key`
- **Tests** : `crates/griffe-core/src/store.rs` `opening_a_vault_newer_than_this_binary_returns_schema_too_new`, `opening_an_older_schema_writes_pre_migrate_backup_then_migrates`, `opening_current_schema_does_not_write_pre_migrate`, `failed_pre_migrate_backup_does_not_apply_migrations`
- **Limite connue** : une migration ne revient pas en arrière d’elle-même ; la copie est le chemin de retour.
- **Relu** : 3 décembre 2026, sur `f946fa80`.

### R-COF-06 — Trois formats de clé coexistent ; le passage au format le plus récent n’a lieu qu’au changement de phrase de passe

- **Énoncé** : le fichier `<coffre>.kdf` existe en trois formats. v1 (17 octets) : le sel seul. v2 (77 octets) : identifiant de coffre, sel, coût Argon2id et vérificateur. v3 (133 octets) : une clé maître aléatoire, scellée sous une clé dérivée de la phrase de passe. Un v1 passe en v2 au premier déverrouillage réussi, avec le même sel et les mêmes paramètres : la clé ne change pas. Un v2 ne passe en v3 qu’au changement de phrase de passe, qui rechiffre la base. Un coffre neuf naît en v3.
- **Conditions et exceptions** : en v3, changer la phrase de passe réécrit seulement le fichier `.kdf`, jamais la base. Le passage v2 vers v3 écrit d’abord un fichier en attente, ce qui permet de reprendre une migration interrompue à l’ouverture suivante. Les justificatifs et le miroir de la boîte gardent leur clé : le passage v2 vers v3 l’écrit dans la base (table `vault_files_key`) avant la bascule, sans réécrire aucun fichier hors base.
- **Source** : choix produit.
- **Code** : `crates/griffe-core/src/store/kdf.rs` `Sidecar`, `upgrade_v1_to_v2`, `stage_rekey`, `commit_staged`, `rewrap` ; `crates/griffe-core/src/store.rs` `load_files_key`, `store_files_key`
- **Tests** : `crates/griffe-core/src/store/kdf.rs` `upgrading_a_v1_sidecar_preserves_salt_and_params_so_the_key_never_changes`, `a_fresh_sidecar_is_v3_and_round_trips_the_master_key_through_the_passphrase`, `any_tampered_byte_of_a_v3_sidecar_is_rejected`, `rewrap_changes_the_envelope_but_never_the_master_key_nor_the_vault_id` ; `crates/griffe-core/src/store.rs` `changing_the_passphrase_of_a_v2_vault_migrates_it_to_v3_by_reencrypting`, `changing_the_passphrase_of_a_v3_vault_rewrites_the_sidecar_but_never_the_database`, `an_interrupted_v2_to_v3_migration_is_finished_on_the_next_open_with_the_new_passphrase` ; `crates/griffe-core/src/store/files_key_tests.rs` `a_v2_vault_keeps_its_receipts_and_mailbox_after_its_first_passphrase_change`, `an_interruption_before_the_switch_leaves_the_v2_vault_and_its_files_intact`, `an_interruption_after_the_database_switch_is_finished_with_its_files_readable`
- **Limite connue** : un coffre v2 jamais changé de phrase de passe reste en v2.
- **Relu** : 3 décembre 2026, sur `f946fa80`.
