# AGENTS.md — Griffe

Griffe est une application de bureau pour un indépendant en SASU à l’IS :
prospection, missions, devis, facturation Factur-X, dépenses, obligations
fiscales indicatives, prévisionnel de trésorerie. Locale, chiffrée, sans
serveur. Linux, alpha.

Ce fichier est la seule source des règles pour un agent, quel qu’il soit
(Vibe, Codex, Cursor, Copilot, Claude Code, Grok…). Les autres documents
expliquent le pourquoi ; ils ne redéfinissent pas ces règles.

Tu modifies un logiciel d’argent et de conformité. Une règle fausse coûte
plus cher qu’un test en trop. En cas de doute, arrête-toi et demande.

## Où lire

| Sujet | Document |
|---|---|
| Pourquoi l’architecture est ainsi | [`docs/architecture.md`](docs/architecture.md) |
| Doctrine de test | [`docs/testing.md`](docs/testing.md) |
| Politique fiscale, sources primaires | [`docs/legal.md`](docs/legal.md) |
| Le livre et les déclarations | [`docs/livre.md`](docs/livre.md) |
| Interface Atelier, tokens | [`docs/design.md`](docs/design.md), [`docs/atelier-design.md`](docs/atelier-design.md) |
| Contribuer, dépôt, versions | [`CONTRIBUTING.md`](CONTRIBUTING.md) |
| Index des docs | [`docs/README.md`](docs/README.md) |

Le mode d’emploi est l’aide interne (`/aide`), pas un fichier Markdown.

## Architecture : une seule couche applicative

`griffe-core::app` est la seule couche applicative. `griffe-cli`,
`griffe-mcp` et `griffe-desktop` + `griffe-web` sont trois adaptateurs
strictement équivalents. Une règle métier (calcul, validation, transition
d’état) écrite dans un adaptateur est mal placée : elle va dans `griffe-core`.

- Chaque mutation est un `griffe_core::app::Command` exécuté par
  `Executor::execute` : dry-run, idempotence, confirmation humaine si
  `requires_confirmation()` et acteur `Agent`, journal d’audit chaîné par hash.
- Chaque lecture est une `Query` : fonction libre sur `&Connection`, hors
  Executor, sans audit. Côté MCP, outils = commandes, ressources = requêtes.
- La console de la fenêtre appelle `griffe_cli::run_capturing` /
  `run_capturing_with_vault`. Pas d’interpréteur maison.

## Crates

```
crates/
  griffe-core/      domaine + persistance + app — le cœur
    src/domain/     types sans IO (Money, VatRate, Siren, …)
    src/store/      SQLCipher, migrations, sauvegarde
    src/app/        Command/Query, Executor, audit, PendingAction, révision
    src/*.rs        modules métier (Command + Query + tests sur vraie base)
  griffe-mail/      SMTP (`lettre`) et relève IMAP — seule crate réseau du courrier
  griffe-cli/       clap → core, exposé en bibliothèque
  griffe-mcp/       rmcp stdio → core
  griffe-web/       axum + Maud + htmx ; pas de framework JS
  griffe-desktop/   Tauri v2 ; griffe:// → Router. L’ELF installé démarre
                    aussi la CLI et le MCP avant la fenêtre.
  griffe-invoice/   Typst → PDF/A-3b + XML CII EN 16931
  griffe-docs/      Typst : PV, affectation, synthèse, 2033-A, liasse JSON
```

`domain` : aucune IO. `Money` = `i64` en centimes. Les identifiants sont des
newtypes.

## Réseau

- Aucun port TCP en écoute dans les binaires livrés. Tauri enregistre
  `griffe://` ; le handler exécute l’`axum::Router` en mémoire
  (`tower::Service::oneshot`).
- Seule exception : `griffe-web-dev` (binaire de développement de
  `griffe-web`), qui écoute sur `127.0.0.1:3417` par défaut. Il n’est pas
  empaqueté. N’en fais pas un point d’entrée.
- GUI, CLI et MCP ouvrent le même fichier SQLCipher (WAL). Le rail d’audit
  de la GUI interroge `PRAGMA data_version` ; pas de SSE.
- Sorties autorisées : la soumission SMTP (587 STARTTLS ou 465 TLS) et la
  relève IMAP du compte écrit dans Le courrier, coffre ouvert. Le cœur
  décide du moment et du texte ; seule `griffe-mail` parle au réseau.
- Pas de CDN, pas de Google Fonts, pas de ressource distante dans l’UI.

## Invariants (ne pas casser en silence)

- **Argent sans flottant.** Toute arithmétique passe par `domain::Money`.
- **Facture émise immuable.** Ni update ni delete : un avoir. Numérotation
  `FA-{AAAA}-{NNNN}` allouée dans la même transaction `IMMEDIATE` que
  l’insertion (concurrence inter-process, pas seulement inter-thread).
- **Chaînes de hash.** Le journal d’audit et les factures émises sont
  chaînés : `griffe audit verify-chain` et `griffe invoice verify-chain`
  détectent une altération SQL.
- **`Command::apply` ne touche que `&Connection`.** Hash de justificatif,
  copie de fichier, Typst, SMTP : dans l’adaptateur, avant ou après la
  commande, jamais dedans.
- **Écriture concurrente.** Une entité modifiable porte une révision
  (`app::revision`). L’édition lit puis écrit dans la même invocation ; une
  révision n’est jamais un argument nu de la CLI.
- **Confirmation humaine.** Une action sensible demandée par un agent crée
  une `PendingAction`. Seul un humain la confirme (`griffe confirm`, ou la
  fenêtre). N’ajoute aucun outil MCP qui confirme.
- **Secrets.** Ni passphrase ni mot de passe d’envoi en clair : disque hors
  coffre, variable d’environnement, historique, `Debug`, journal d’audit.
  Coffre v3 : clé maître aléatoire, sidecar `.kdf`, Argon2id. Sources de la
  passphrase : invite TTY masquée, `--passphrase-file`,
  `--passphrase-command`, `--passphrase-stdin`. Le mot de passe SMTP :
  `--secret-file` ou invite, jamais en argument. Types `Passphrase`,
  `VaultKey`, `MailSecret` zeroizés.
- **Lints.** `unsafe_code` interdit dans tout le workspace. `griffe-core`
  refuse `clippy::pedantic` : un `expect`/`panic!` porte une section
  `# Panics`.
- **Sauvegarde automatique** après ouverture du coffre (CLI `dispatch`),
  sauf `backup restore`, qui s’exécute avant d’ouvrir le coffre cassé.

### Exception de session (la seule)

`init` / `unlock` / `lock` / `vault status` : CLI et MCP partagent le
trousseau de l’OS ; la fenêtre tient sa session en mémoire. La console
refuse `init`, `unlock`, `lock`, `passphrase change` et `backup restore`, et
exécute `run_capturing_with_vault(..., VaultAccess::Borrowed { store, db_path })`.

## Fiscal

Tu ne « corriges » pas une règle de TVA, d’IS, de liasse ou de FEC sur ta
culture générale. Source primaire (BOFIP, CGI, C. com., notice Cerfa) et
montant attendu écrit à la main dans le test, avant l’assert. Détail :
[`docs/legal.md`](docs/legal.md). Les chemins fiscaux sont listés dans
`.github/CODEOWNERS` : revue humaine obligatoire.

## Données d’exemple

Aucune donnée réelle n’entre dans le dépôt : ni personne, ni société, ni
client, ni prospect, ni commune démarchée, ni pièce, ni montant d’un
exercice réel, ni identifiant d’un outil privé. La situation d’une société
précise reste dans `notes-perso/`, ignoré par git.

- Adresses e-mail et sites : domaines réservés `.example`, `.test`
  ou `example.com` (RFC 2606).
- SIREN, SIRET, TVA : numéros valides au contrôle de Luhn mais non
  attribués, vérifiés sur l’annuaire public avant usage.
- Téléphones : racines réservées aux œuvres de fiction par le plan national
  de numérotation de l’ARCEP (`01 99 00`, `02 61 91`, `03 53 01`,
  `04 65 71`, `05 36 49`, `06 39 98`).
- IBAN : l’IBAN d’exemple déjà présent dans les tests.
- Noms : le fil de l’aide (Mairie de Valvert, Lumen Conseil, Atelier Nord,
  Camille Rivière…) plutôt qu’un nom nouveau.

`site/` est publié tel quel sur GitHub Pages : n’y place aucun fichier qui
n’est pas destiné au public.

## Interface Atelier

Lettre du matin, trois pièces : Le jour, Les affaires, La société. Pas de
dashboard à tuiles, pas de sigle (CA3, 3514, 2777) dans la lettre.
L’interface est en français. Couleurs et polices : les variables CSS
(`--paper`, `--ink`, `--seal`…) de `crates/griffe-web/assets/app.css`,
décrites dans [`docs/design.md`](docs/design.md), plutôt qu’une valeur en dur.

- Pas de `hx-on--*` : la CSP de la fenêtre impose `script-src 'self'` et
  htmx ferait `new Function`. Écouteurs délégués dans `assets/app.js`.
- Succès d’une mutation : `200` à corps vide + `HX-Trigger: griffe:saved`
  (pas `204`). Le sondage d’une lettre en partance est un GET sans cet
  en-tête.

## Environnement et vérification

`direnv allow` ou `nix develop`. Le shell fournit la toolchain Rust
(`rust-toolchain.toml`, résolue par `flake.lock`), `cargo-nextest`,
`cargo-insta`, `cargo-deny`, `cargo-audit`, `cargo-machete`, `typst`,
`xmllint`, et pose `GRIFFE_TEST_KDF=1`, `GRIFFE_NO_OPEN=1`,
`CARGO_INCREMENTAL=0`.

| Commande | Ce qu’elle vérifie | Jouée par la CI |
|---|---|---|
| `just check` | fmt, clippy `-D warnings` hors fenêtre, machete, nextest, deny + audit, puis clippy Tauri | oui, en deux jobs (`check`, `desktop`) |
| `just packaging-check` | signatures minisign, installeurs, paquet pacman | oui (job `check`) |
| `just site-check` | vitrine `site/` | oui, par `pages.yml` : sur une PR qui touche `site/`, et avant chaque publication |
| `nix flake check` | build Nix, clippy, fmt | non : à lancer avant de dire « terminé » |

Nix ne voit que les fichiers suivis : `git add` avant `nix flake check`. Une
invocation longue de `nix develop -c …` peut être signalée « killed » alors
que le processus continue : vérifie avec `ps -p`.

Tests : pas de mock du SGBD ; un test existe s’il protège un invariant
d’argent, de conformité ou de données. Détail : [`docs/testing.md`](docs/testing.md).

## Tâches fréquentes → où lire

| Tâche | Où lire, quoi toucher |
|---|---|
| Règle fiscale, Cerfa, FEC, liasse | [`docs/legal.md`](docs/legal.md) ; test chiffré à la main |
| Nouvelle migration SQL | paire `NNNN_nom_up.sql` / `_down.sql` dans `crates/griffe-core/src/store/migrations/`, enregistrée dans `store/migrations.rs` (un fichier non enregistré n’est jamais appliqué) |
| Nouveau type de fichier inclus par `include_str!` / `include_bytes!` | filtre `nonRustAssets` de `flake.nix`, sinon le build Nix ne le voit pas |
| Geste visible dans l’interface | la lettre d’aide de `crates/griffe-web/src/views/aide/`, même changement ([`CONTRIBUTING.md`](CONTRIBUTING.md)) |
| Sortie `--help`, `--json`, schéma MCP | snapshots `insta` : `cargo insta review` |
| Écran Atelier | [`docs/design.md`](docs/design.md), [`docs/atelier-design.md`](docs/atelier-design.md) |
| Vitrine `site/` | `just site-check` |
| Dépendance, advisory RustSec | `deny.toml` ; on n’ignore qu’une annonce « unmaintained », justifiée en commentaire |
| Version publiée | section `## X.Y.Z` de `CHANGELOG.md` ([`CONTRIBUTING.md`](CONTRIBUTING.md)) ; tag réservé au mainteneur |

## Dépôt et commits

- `master` est protégée : une PR, une revue `@dz9oo`, CI `check` et
  `desktop` vertes. Un contributeur externe travaille depuis un fork.
- Message de commit : une phrase française au présent qui dit l’effet pour
  la personne qui se sert de Griffe (« Le courrier pose la formule une
  fois. »). Pas de nom de crate ni de test dans le titre.
- Une intention par PR.

## Ce que tu ne fais pas

- Committer, pousser, publier, force-push ou réécrire l’historique
  (`filter-repo`…) sans demande explicite.
- Pousser sur `master`, contourner la protection, créer ou supprimer un tag.
- Inviter un collaborateur Write ou Admin.
- Inventer une licence, un calcul fiscal ou un écran « module ».
- Réintroduire `FREEFLOW_PASSPHRASE`, un import Google Fonts, un socket.
- Écrire du métier dans `griffe-cli`, `griffe-mcp` ou `griffe-web`.
- Committer une donnée réelle, un coffre (`*.db`, `*.kdf`), une clé ou un
  jeton.
