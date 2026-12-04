# Carte du dépôt

## Les crates

Le workspace Cargo compte huit crates, sous `crates/`. Une seule porte le métier.

| Crate | Rôle | Point d’entrée |
|---|---|---|
| `griffe-core` | Domaine, persistance chiffrée, couche applicative. Tout calcul, toute validation, toute transition d’état. | `crates/griffe-core/src/lib.rs` |
| `griffe-cli` | Ligne de commande `clap`, exposée aussi en bibliothèque pour la console de la fenêtre. | `crates/griffe-cli/src/lib.rs` |
| `griffe-mcp` | Serveur MCP en stdio : outils pour les commandes, ressources `griffe://` pour les lectures. | `crates/griffe-mcp/src/lib.rs` |
| `griffe-web` | Routeur `axum`, gabarits Maud, htmx. Sert la fenêtre en mémoire et `griffe-web-dev` en local. | `crates/griffe-web/src/lib.rs` |
| `griffe-desktop` | Coque Tauri v2. Enregistre `griffe://` et exécute le routeur sans socket. Démarre aussi la CLI et le MCP selon son nom ou son premier argument. | `crates/griffe-desktop/src/main.rs` |
| `griffe-invoice` | Rendu de facture : XML CII EN 16931 et PDF/A-3b Factur-X par Typst. | `crates/griffe-invoice/src/lib.rs` |
| `griffe-docs` | Documents de clôture par Typst (PV, affectation, synthèse, 2033-A) et données de liasse en JSON. | `crates/griffe-docs/src/lib.rs` |
| `griffe-mail` | Soumission SMTP et relève IMAP. Seule crate qui parle au réseau. | `crates/griffe-mail/src/lib.rs` |

Les dépendances vont dans un seul sens : les adaptateurs (`griffe-cli`, `griffe-mcp`, `griffe-web`, `griffe-desktop`) et les crates de rendu dépendent de `griffe-core`, jamais l’inverse.

## Les modules de `griffe-core`

Chaque fichier commence par un en-tête `//!` qui dit son intention ; c’est la première chose à lire avant d’y toucher. Les modules sont regroupés ici par sujet.

### Socle

| Module | Ce qu’il porte |
|---|---|
| `crates/griffe-core/src/domain/` | Types purs, sans IO : `Money` (centimes en `i64`), `VatRate`, `Siren`, périodes, identifiants, entités. |
| `crates/griffe-core/src/app/` | `Command`, `Executor`, `Actor`, journal d’audit, actions en attente, révisions. Voir [Concepts](concepts.md). |
| `crates/griffe-core/src/store.rs`, `crates/griffe-core/src/store/` | Coffre SQLCipher : ouverture, migrations, sauvegarde, sidecar `.kdf`, trousseau, secrets. |
| `crates/griffe-core/src/vault.rs` | Trace d’audit des opérations sur le coffre lui-même (changement de passphrase). |
| `crates/griffe-core/src/clock.rs` | La date du jour, lue par les adaptateurs seulement. Le cœur la reçoit en argument. |
| `crates/griffe-core/src/reference.rs` | Résout une référence humaine (UUID, préfixe d’UUID, nom) vers un identifiant. |
| `crates/griffe-core/src/setup.rs` | Où en est la configuration du coffre, et le prochain geste. |

### Les affaires

| Module | Ce qu’il porte |
|---|---|
| `crates/griffe-core/src/clients.rs` | Clients et contacts. |
| `crates/griffe-core/src/prospection.rs`, `prospection/` | Opportunités, journal d’interactions, pipeline pondéré, estimation par lignes. |
| `crates/griffe-core/src/quotes.rs`, `quotes/` | Devis : versions immuables, remise répartie sans perte de centime, acceptation qui crée la mission. |
| `crates/griffe-core/src/missions.rs`, `missions/` | Missions en régie, au forfait ou récurrentes, temps passé, échéancier de facturation. |
| `crates/griffe-core/src/people.rs` | Lecture « Les affaires » : une liste, un dossier par nom. Aucune commande. |
| `crates/griffe-core/src/dossier_work.rs`, `work_kinds.rs` | Récit des travaux d’un dossier ; types de dossier. |
| `crates/griffe-core/src/follow_up.rs`, `follow_up/` | Relances : journal de faits, file dérivée, brouillons `.eml`. |
| `crates/griffe-core/src/exchange/` | Document d’échange v1 : lire puis appliquer un fichier de dossiers. |

### L’argent

| Module | Ce qu’il porte |
|---|---|
| `crates/griffe-core/src/billing.rs`, `billing/` | Factures, avoirs, encaissements, numérotation sans trou, import et rapprochement du relevé bancaire. |
| `crates/griffe-core/src/expenses.rs`, `receipts.rs` | Dépenses, TVA déductible, justificatifs chiffrés. |
| `crates/griffe-core/src/fixed_assets.rs` | Immobilisations ; les dotations sont dérivées à la lecture. |
| `crates/griffe-core/src/forecast.rs` | Prévisionnel de trésorerie sur douze mois. |
| `crates/griffe-core/src/day.rs` | Lecture « Le jour » : mât, gestes, mois. Aucune commande. |

### La société, le livre, la clôture

| Module | Ce qu’il porte |
|---|---|
| `crates/griffe-core/src/company.rs` | Identité légale de l’émetteur, une seule ligne. |
| `crates/griffe-core/src/society/` | Lecture « La société », échéances d’État, journal des dépôts, TVA du mois, crédit de TVA, paie saisie. |
| `crates/griffe-core/src/fiscal.rs` | Calendrier fiscal et social indicatif, seuils et dates de bascule nommés. |
| `crates/griffe-core/src/journal.rs` | Écritures conservées. |
| `crates/griffe-core/src/ledger.rs` | Grand livre dérivé d’un exercice. |
| `crates/griffe-core/src/accounting.rs` | Résultat comptable et impôt sur les sociétés, déficits. |
| `crates/griffe-core/src/fiscal_year.rs`, `closing.rs` | Exercices, clôture, affectation ; parcours de clôture guidé. |
| `crates/griffe-core/src/opening_balance.rs`, `opening_balance/` | Bilan d’ouverture repris d’un cabinet. |
| `crates/griffe-core/src/fec/` | Export du Fichier des écritures comptables et son contrôle. |
| `crates/griffe-core/src/papers.rs` | Coffre documentaire : pièces, archivage, liste de contrôle. |

### Le courrier

| Module | Ce qu’il porte |
|---|---|
| `crates/griffe-core/src/mail/` | Compte, retenue, envoi, relève, rattachement des lettres. Le cœur décide ; `griffe-mail` transporte. |
| `crates/griffe-core/src/mailbox.rs` | Miroir de la boîte : second fichier SQLCipher, même clé que le coffre. |

## Le reste du dépôt

| Chemin | Contenu |
|---|---|
| `crates/griffe-core/src/store/migrations/` | Le schéma, en paires `NNNN_nom_up.sql` / `NNNN_nom_down.sql`, enregistrées dans `crates/griffe-core/src/store/migrations.rs`. |
| `crates/griffe-web/src/views/aide/` | L’aide de l’application, écrite en Rust. Elle s’adresse à l’utilisateur. |
| `crates/griffe-cli/tests/snapshots/` | Contrats figés de la CLI (`--help`, `--json`), relus avec `cargo insta review`. |
| `docs/` | Pourquoi l’architecture est ainsi, doctrine de test, politique fiscale, livre, design, archives. Index : `docs/README.md`. |
| `docs/guide/` | Ce guide. |
| `packaging/` | Signatures minisign, AppImage, paquet pacman, notes de version. |
| `scripts/` | Installeurs, coffre de démonstration Lumen, tests des scripts d’empaquetage. |
| `site/` | La vitrine publiée sur GitHub Pages, telle quelle. Rien d’autre n’y entre. |
| `.github/workflows/` | `ci.yml` (contrôles), `pages.yml` (vitrine), `bundle.yml` (paquets). |
| `justfile` | Les recettes : `just --list`. |

## Les numéros de lot

Beaucoup de commentaires disent « (lot 18) » ou « depuis le lot 38 ». C’est le numéro d’un chantier interne, dans l’ordre où le projet s’est construit. Aucune liste de ces lots n’existe dans le dépôt et le numéro n’a pas de sens aujourd’hui : ce qui compte est la phrase qui l’accompagne. Pour savoir ce qu’une version a changé, lisez `CHANGELOG.md`.
