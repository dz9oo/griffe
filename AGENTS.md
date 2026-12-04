# AGENTS.md — Griffe

Griffe est une application de bureau pour un indépendant en SASU à l’IS :
prospection, missions, devis, facturation Factur-X, dépenses, obligations
fiscales indicatives, prévisionnel de trésorerie. Locale, chiffrée, sans
serveur. Linux, alpha.

Ce fichier est la seule source des règles pour un agent, quel qu’il soit
(Vibe, Codex, Cursor, Copilot, Claude Code, Grok…). Les autres documents
expliquent le pourquoi et le comment ; ils ne redéfinissent pas ces règles.

Tu modifies un logiciel d’argent et de conformité. Une règle fausse coûte
plus cher qu’un test en trop. En cas de doute, arrête-toi et demande.

## Où lire

Le guide du développeur vit dans `docs/guide/src/` (`just guide` ; version
publiée : https://dz9oo.github.io/griffe/guide/). Les fichiers du dépôt font
foi.

| Sujet | Document |
|---|---|
| Entrée du guide, par où commencer | [`docs/guide/src/introduction.md`](docs/guide/src/introduction.md), [`docs/guide/src/par-ou-commencer.md`](docs/guide/src/par-ou-commencer.md) |
| Carte du dépôt : crates, modules, dossiers | [`docs/guide/src/carte.md`](docs/guide/src/carte.md) |
| Command, Query, Executor, acteurs | [`docs/guide/src/concepts.md`](docs/guide/src/concepts.md) |
| Ce que fait Griffe, écran par écran | [`docs/guide/src/fonctionnalites.md`](docs/guide/src/fonctionnalites.md) |
| Fenêtre, ligne de commande, MCP | [`docs/guide/src/interfaces.md`](docs/guide/src/interfaces.md) |
| Règles métier, avec leurs sources | [`docs/guide/src/regles/index.md`](docs/guide/src/regles/index.md) |
| Schéma du coffre | [`docs/guide/src/schema.md`](docs/guide/src/schema.md) |
| Cycle de travail, recettes `just`, lints | [`docs/guide/src/developper.md`](docs/guide/src/developper.md) |
| Ajouter une commande, une lecture, une migration | [`docs/guide/src/recettes.md`](docs/guide/src/recettes.md) |
| Publier, compatibilité des coffres | [`docs/guide/src/maintenir.md`](docs/guide/src/maintenir.md) |
| Vocabulaire | [`docs/guide/src/glossaire.md`](docs/guide/src/glossaire.md) |
| Pourquoi l’architecture est ainsi | [`docs/architecture.md`](docs/architecture.md) |
| Doctrine de test | [`docs/testing.md`](docs/testing.md) |
| Politique fiscale, sources primaires | [`docs/legal.md`](docs/legal.md) |
| Le livre et les déclarations | [`docs/livre.md`](docs/livre.md) |
| Interface Atelier, tokens | [`docs/design.md`](docs/design.md), [`docs/atelier-design.md`](docs/atelier-design.md) |
| Contribuer, dépôt, versions | [`CONTRIBUTING.md`](CONTRIBUTING.md) |
| Index des docs | [`docs/README.md`](docs/README.md) |

Le mode d’emploi est l’aide interne (`/aide`), pas un fichier Markdown.

## Architecture : une seule couche applicative

`griffe-core::app` est la seule couche applicative. `griffe-cli`,
`griffe-mcp` et `griffe-desktop` + `griffe-web` sont trois adaptateurs
strictement équivalents. Une règle métier (calcul, validation, transition
d’état) écrite dans un adaptateur est mal placée : elle va dans `griffe-core`.
Chaque mutation est une `Command` passée par `Executor::execute`, chaque
lecture une `Query` ; côté MCP, outils = commandes, ressources = requêtes.
La console de la fenêtre appelle `griffe_cli::run_capturing`, pas un
interpréteur maison.

Le pourquoi : [`docs/architecture.md`](docs/architecture.md). Les crates et
les modules : [`docs/guide/src/carte.md`](docs/guide/src/carte.md). `domain`
n’a aucune IO ; `Money` est un `i64` en centimes ; les identifiants sont des
newtypes.

## Réseau

- Aucun port TCP en écoute dans les binaires livrés : la fenêtre sert
  `griffe://` en mémoire. Seule exception, `griffe-web-dev`, binaire de
  développement jamais empaqueté : n’en fais pas un point d’entrée.
- Pas de démon ni de SSE : GUI, CLI et MCP ouvrent le même fichier
  SQLCipher (WAL).
- Sorties autorisées : la soumission SMTP (587 STARTTLS ou 465 TLS) et la
  relève IMAP du compte écrit dans Le courrier, coffre ouvert. Le cœur
  décide du moment et du texte ; seule `griffe-mail` parle au réseau.
- Pas de CDN, pas de Google Fonts, pas de ressource distante dans l’UI.

Le détail (`griffe://` en mémoire, WAL multi-process, `PRAGMA data_version`) :
[`docs/architecture.md`](docs/architecture.md).

## Invariants (ne pas casser en silence)

- **Argent sans flottant.** Toute arithmétique passe par `domain::Money`.
- **Facture émise immuable.** Ni update ni delete : un avoir. Numérotation
  `FA-{AAAA}-{NNNN}` allouée dans la même transaction `IMMEDIATE` que
  l’insertion (concurrence inter-process, pas seulement inter-thread).
- **Chaînes de hash.** Le journal d’audit et les factures émises sont
  chaînés : `griffe audit verify-chain` et `griffe invoice verify-chain`
  détectent une altération SQL.
- **`Command::apply` ne touche que `&Connection`.** Hash de justificatif,
  copie de fichier, Typst, SMTP : dans l’adaptateur, avant ou après la
  commande, jamais dedans.
- **Écriture concurrente.** Une entité modifiable porte une révision
  (`app::revision`). L’édition lit puis écrit dans la même invocation ; une
  révision n’est jamais un argument nu de la CLI.
- **Confirmation humaine.** Une action sensible demandée par un agent crée
  une `PendingAction`. Seul un humain la confirme (`griffe confirm`, ou la
  fenêtre). N’ajoute aucun outil MCP qui confirme.
- **Secrets.** Ni passphrase ni mot de passe d’envoi en clair : disque hors
  coffre, variable d’environnement, historique, `Debug`, journal d’audit.
  Coffre v3 : clé maître aléatoire, sidecar `.kdf`, Argon2id. Sources de la
  passphrase : invite TTY masquée, `--passphrase-file`,
  `--passphrase-command`, `--passphrase-stdin`. Le mot de passe SMTP :
  `--secret-file` ou invite, jamais en argument. Types `Passphrase`,
  `VaultKey`, `MailSecret` zeroizés.
- **Lints.** `unsafe_code` interdit dans tout le workspace. `griffe-core`
  refuse `clippy::pedantic` : un `expect`/`panic!` porte une section
  `# Panics`.
- **Sauvegarde automatique** après ouverture du coffre (CLI `dispatch`),
  sauf `backup restore`, qui s’exécute avant d’ouvrir le coffre cassé.

### Exception de session (la seule)

`init` / `unlock` / `lock` / `vault status` : CLI et MCP partagent le
trousseau de l’OS ; la fenêtre tient sa session en mémoire. La console
refuse `init`, `unlock`, `lock`, `passphrase change` et `backup restore`, et
exécute `run_capturing_with_vault(..., VaultAccess::Borrowed { store, db_path })`.

## Fiscal

Tu ne « corriges » pas une règle de TVA, d’IS, de liasse ou de FEC sur ta
culture générale. Source primaire (BOFIP, CGI, C. com., notice Cerfa) et
montant attendu écrit à la main dans le test, avant l’assert. Détail :
[`docs/legal.md`](docs/legal.md). Les chemins fiscaux sont listés dans
`.github/CODEOWNERS` : revue humaine obligatoire.

## Données d’exemple

Aucune donnée réelle n’entre dans le dépôt : ni personne, ni société, ni
client, ni prospect, ni commune démarchée, ni pièce, ni montant d’un
exercice réel, ni identifiant d’un outil privé. La situation d’une société
précise reste dans `notes-perso/`, ignoré par git.

- Adresses e-mail et sites : domaines réservés `.example`, `.test`
  ou `example.com` (RFC 2606).
- SIREN, SIRET, TVA : numéros valides au contrôle de Luhn mais non
  attribués, vérifiés sur l’annuaire public avant usage.
- Téléphones : racines réservées aux œuvres de fiction par le plan national
  de numérotation de l’ARCEP (`01 99 00`, `02 61 91`, `03 53 01`,
  `04 65 71`, `05 36 49`, `06 39 98`).
- IBAN : l’IBAN d’exemple déjà présent dans les tests.
- Noms : le fil de l’aide (Mairie de Valvert, Lumen Conseil, Atelier Nord,
  Camille Rivière…) plutôt qu’un nom nouveau.

`site/` est publié tel quel sur GitHub Pages : n’y place aucun fichier qui
n’est pas destiné au public.

## Interface Atelier

L’interface est en français. Pas de dashboard à tuiles, pas de sigle (CA3,
3514, 2777) dans la lettre. Couleurs et polices : les variables CSS de
`crates/griffe-web/assets/app.css`, plutôt qu’une valeur en dur. Le détail :
[`docs/design.md`](docs/design.md), [`docs/atelier-design.md`](docs/atelier-design.md).

- Pas de `hx-on--*` : la CSP de la fenêtre impose `script-src 'self'` et
  htmx ferait `new Function`. Écouteurs délégués dans `assets/app.js`.
- Succès d’une mutation : `200` à corps vide + `HX-Trigger: griffe:saved`
  (pas `204`). Le sondage d’une lettre en partance est un GET sans cet
  en-tête.

## Environnement et vérification

`direnv allow` ou `nix develop`, puis `just check` vert avant de pousser.
`nix flake check` n’est pas joué par la CI : lance-le avant de dire
« terminé », après `git add` (Nix ne voit que les fichiers suivis). Une
invocation longue de `nix develop -c …` peut être signalée « killed » alors
que le processus continue : vérifie avec `ps -p`.

Le cycle de travail, les recettes `just` et ce que joue la CI :
[`docs/guide/src/developper.md`](docs/guide/src/developper.md). Tests : pas
de mock du SGBD ; un test existe s’il protège un invariant d’argent, de
conformité ou de données ([`docs/testing.md`](docs/testing.md)).

## Tâches fréquentes

Le pas à pas est dans [`docs/guide/src/recettes.md`](docs/guide/src/recettes.md).
Ce qui ne s’oublie pas :

- Règle fiscale, Cerfa, FEC, liasse : test chiffré à la main
  ([`docs/legal.md`](docs/legal.md)).
- Migration SQL : une paire `_up.sql` / `_down.sql`, enregistrée dans
  `crates/griffe-core/src/store/migrations.rs` ; un fichier non enregistré
  n’est jamais appliqué.
- Nouveau type de fichier inclus par `include_str!` / `include_bytes!` :
  filtre `nonRustAssets` de `flake.nix`, sinon le build Nix ne le voit pas.
- Geste visible dans l’interface : la lettre d’aide de
  `crates/griffe-web/src/views/aide/` change dans la même PR.
- Sortie `--help`, `--json`, schéma MCP : snapshots `insta`,
  `cargo insta review`.
- Dépendance, advisory RustSec : `deny.toml` ; on n’ignore qu’une annonce
  « unmaintained », justifiée en commentaire.
- Version publiée : section `## X.Y.Z` de `CHANGELOG.md` ; tag réservé au
  mainteneur ([`docs/guide/src/maintenir.md`](docs/guide/src/maintenir.md)).

## Dépôt et commits

- `master` est protégée : une PR, une revue `@dz9oo`, CI `check` et
  `desktop` vertes. Un contributeur externe travaille depuis un fork.
- Message de commit : une phrase française au présent qui dit l’effet pour
  la personne qui se sert de Griffe (« Le courrier pose la formule une
  fois. »). Pas de nom de crate ni de test dans le titre.
- Une intention par PR.

## Ce que tu ne fais pas

- Committer, pousser, publier, force-push ou réécrire l’historique
  (`filter-repo`…) sans demande explicite.
- Pousser sur `master`, contourner la protection, créer ou supprimer un tag.
- Inviter un collaborateur Write ou Admin.
- Inventer une licence, un calcul fiscal ou un écran « module ».
- Réintroduire `FREEFLOW_PASSPHRASE`, un import Google Fonts, un socket.
- Écrire du métier dans `griffe-cli`, `griffe-mcp` ou `griffe-web`.
- Committer une donnée réelle, un coffre (`*.db`, `*.kdf`), une clé ou un
  jeton.
