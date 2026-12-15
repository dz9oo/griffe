# Schéma du coffre

Le coffre est une base SQLite chiffrée par SQLCipher. Son schéma n’existe que comme une suite de migrations, dans `crates/griffe-core/src/store/migrations/`, enregistrées dans l’ordre par `crates/griffe-core/src/store/migrations.rs`. Ce chapitre en donne la vue consolidée : chaque table, la migration qui l’a créée, et les déclencheurs qui rendent certaines lignes immuables.

Le détail des colonnes reste dans les migrations, chacune avec son en-tête d’intention. Un test (`crates/griffe-core/tests/guide_schema.rs`) migre un coffre neuf et compare ses tables et ses déclencheurs à ce chapitre.

## Les tables

Les tables sont groupées par domaine. La migration indiquée est celle qui crée la table ; des migrations plus récentes ont pu lui ajouter des colonnes.

### La couche applicative

| Table | Créée par | Rôle |
|---|---|---|
| `audit_log` | `0002_app_layer` | journal d’audit, en ajout seul, chaîné par empreinte |
| `idempotency_keys` | `0002_app_layer` | résultat d’une commande déjà appliquée sous une clé |
| `pending_actions` | `0002_app_layer` | action déposée par un agent, en attente d’un humain |
| `vault_files_key` | `0060_vault_files_key` | clé des justificatifs et du miroir, gardée au passage v2 → v3, une seule ligne |
| `vault_secrets` | `0061_prospect_opt_outs` | secrets tirés au hasard et gardés dans le coffre, dont la clé d’empreinte de la liste d’opposition |

### La société

| Table | Créée par | Rôle |
|---|---|---|
| `company_profile` | `0006_company_profile` | identité légale de l’émetteur, une seule ligne |
| `setup` | `0019_setup` | état du premier lancement, une seule ligne |
| `fiscal_years` | `0010_fiscal_year` | exercices : instantané figé à la clôture et affectation décidée en AG |
| `opening_balance` | `0014_opening_balance` | bilan d’ouverture repris d’avant Griffe |
| `opening_balance_lines` | `0014_opening_balance` | lignes du bilan d’ouverture |
| `duty_filings` | `0025_duty_filings` | dépôts de démarches d’État notés par l’humain |
| `vat_carry_in` | `0028_vat_carry_in` | crédit de TVA repris de la dernière CA3 déposée |
| `vat_refunds` | `0029_vat_refunds` | demandes de remboursement de crédit de TVA |
| `vat_reversals` | `0030_vat_reversals` | TVA déduite à reverser |
| `fixed_assets` | `0022_fixed_assets` | immobilisations |
| `papers` | `0027_papers` | index des pièces du coffre documentaire |

### Les affaires

| Table | Créée par | Rôle |
|---|---|---|
| `clients` | `0001_init` | clients |
| `contacts` | `0001_init` | contacts d’un client |
| `opportunities` | `0001_init` | conversations et opportunités de prospection |
| `interactions` | `0003_prospection` | échanges notés sur une opportunité |
| `missions` | `0001_init` | missions |
| `milestones` | `0001_init` | jalons d’une mission |
| `time_entries` | `0001_init` | temps saisi sur une mission |
| `estimation_lines` | `0035_estimation_lines` | lignes d’estimation d’un dossier |
| `dossier_work_notes` | `0043_dossier_work_notes` | récit des travaux d’un dossier |
| `work_kinds` | `0044_work_kinds` | catalogue des types de dossier |
| `dossier_work_kinds` | `0044_work_kinds` | types portés par un dossier |
| `exchange_links` | `0059_exchange_links` | lien stable entre une origine externe et une fiche ou une piste |

### Devis et factures

| Table | Créée par | Rôle |
|---|---|---|
| `quotes` | `0001_init` | devis, une ligne par version |
| `quote_lines` | `0001_init` | lignes d’un devis |
| `invoices` | `0001_init` | factures et avoirs |
| `invoice_lines` | `0001_init` | lignes d’une facture |
| `invoice_sequences` | `0004_billing` | compteur de numérotation par année |
| `invoice_write_offs` | `0033_invoice_write_offs` | pertes sur créance |
| `payments` | `0001_init` | encaissements |

### Banque, dépenses et livre

| Table | Créée par | Rôle |
|---|---|---|
| `bank_transactions` | `0004_billing` | lignes de relevé importées |
| `expenses` | `0001_init` | dépenses |
| `journal_entries` | `0039_journal_entries` | écritures conservées |
| `journal_lines` | `0039_journal_entries` | lignes d’écriture |

### Relances

| Table | Créée par | Rôle |
|---|---|---|
| `follow_up_events` | `0024_follow_up` | faits de relance, en ajout seul |
| `follow_up_settings` | `0024_follow_up` | identité d’envoi des relances, une seule ligne |
| `prospect_phrases` | `0036_prospect_phrases` | phrases de prospection |
| `prospect_series` | `0037_prospect_series` | série figée d’une conversation engagée |
| `prospect_series_steps` | `0037_prospect_series` | moments d’une série figée |
| `prospect_genres` | `0038_prospect_genres` | genres de phrases |
| `prospect_genre_words` | `0038_prospect_genres` | mots propres à un genre |
| `prospect_opt_outs` | `0061_prospect_opt_outs` | liste d’opposition, empreintes d’adresse seulement |

### Courrier

| Table | Créée par | Rôle |
|---|---|---|
| `mail_account` | `0045_mail` | compte d’envoi, une seule ligne |
| `outbound_mail` | `0045_mail` | file d’envoi |
| `address_fault` | `0053_reply_hold` | adresse qui ne reçoit pas, ou confirmée |
| `mail_filing` | `0054_mail_filing` | rattachement d’un message reçu |
| `mail_kept_address` | `0056_kept_addresses` | adresses que la relève copie |

## Les déclencheurs d’immuabilité

Certaines lignes ne changent plus, et c’est la base qui le refuse, pas seulement l’application. Une facture émise s’annule par un avoir ; un devis se révise par une nouvelle version ; un exercice approuvé ne bouge plus.

| Déclencheur | Créé par | Effet |
|---|---|---|
| `trg_invoices_immutable_update` | `0004_billing` | refuse toute modification d’une facture |
| `trg_invoices_immutable_delete` | `0004_billing` | refuse toute suppression d’une facture |
| `trg_invoice_lines_immutable_update` | `0004_billing` | refuse toute modification d’une ligne de facture |
| `trg_invoice_lines_immutable_delete` | `0004_billing` | refuse toute suppression d’une ligne de facture |
| `trg_quotes_content_immutable` | `0005_quotes` | refuse de modifier le contenu d’un devis ; le statut reste modifiable |
| `trg_quotes_immutable_delete` | `0005_quotes` | refuse toute suppression d’un devis |
| `trg_quote_lines_immutable_update` | `0005_quotes` | refuse toute modification d’une ligne de devis |
| `trg_quote_lines_immutable_delete` | `0005_quotes` | refuse toute suppression d’une ligne de devis |
| `trg_fiscal_years_immutable_update` | `0011_fiscal_year_immutability` | refuse de modifier un exercice approuvé |
| `trg_fiscal_years_immutable_delete` | `0011_fiscal_year_immutability` | refuse de supprimer un exercice approuvé |

## Le miroir du courrier

Les lettres relevées ne sont pas dans le coffre. Elles vivent dans un second fichier SQLCipher, ouvert avec la même clé et seulement quand le coffre l’est. Son schéma est la constante `SCHEMA` de `crates/griffe-core/src/mailbox.rs`, versionnée par `PRAGMA user_version`, et non par les migrations du coffre. Le livre comptable n’y entre pas.

## Les migrations

- **Une migration livrée ne se modifie plus.** On en ajoute une nouvelle, avec son fichier `_up.sql`, son fichier `_down.sql` et sa ligne dans `migrations.rs`. Un test refuse tout fichier du dossier qui n’est pas une migration enregistrée : c’est pourquoi ce chapitre vit dans le guide, et pas à côté des migrations.
- **Une migration va vers l’avant pour un coffre réel.** À l’ouverture, un coffre plus ancien que le programme est d’abord copié dans `backups/pre-migrate-….db`, puis migré ; un coffre plus récent est refusé (`StoreError::SchemaTooNew`). Une version antérieure de Griffe n’ouvre donc pas un coffre déjà migré par une version plus récente.
- **Le fichier `_down.sql` sert aux tests.** `down_migration_removes_every_table_created_by_up` redescend toutes les migrations d’un coffre neuf et vérifie qu’il ne reste aucune table.
- **Pas de clé étrangère partout.** Plusieurs migrations récentes (`0038_prospect_genres`, `0043_dossier_work_notes`, `0044_work_kinds`) disent en en-tête que la commande tient la cohérence, sans clé étrangère.
