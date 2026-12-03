# Contribuer

Griffe est en **alpha** (Linux, SASU à l’IS). Attends-toi à des aspérités.
N’ouvre pas une issue avec un coffre, un SIREN réel, une passphrase ou un
relevé de production.

Le mode d’emploi est dans l’application, pied **Aide**. Cette page dit
ce qu’un contributeur peut proposer.

## Ce qu’on peut proposer

Un correctif, une clarté, un parcours de la SASU à l’impôt sur les
sociétés sur Linux.

Un geste visible met à jour la lettre d’aide correspondante, avec un
exemple, dans le même changement. L’exemple reste fictif. La Mairie de
Valvert et la conversation « Refonte du site » sont déjà le fil de l’aide.

Une règle de TVA, d’impôt, de liasse ou de FEC suit [`docs/legal.md`](docs/legal.md) :
source primaire, montant écrit à la main dans le test, revue `@dz9oo`.
On ne l’invente pas.

Hors sujet, sans demande explicite : EURL, micro-entreprise, impôt sur
le revenu, Windows, macOS, télédéclaration, thème sombre, second compte
de courriel, port en écoute.

Le métier reste dans `griffe-core`. L’interface est en français.

## Setup

    direnv allow    # ou : nix develop
    just check      # fmt, clippy, tests, licences

Nix fournit Rust (voir `rust-toolchain.toml`), `cargo-nextest`, `typst`,
`sqlcipher`, GTK/WebKit (Tauri).

## Critère

`just check` vert **en local** avant de pousser : la CI GitHub rejoue cette
recette en deux jobs, plus `just packaging-check` (pas de trousseau OS,
`GRIFFE_NO_OPEN=1`, `GRIFFE_TEST_KDF=1`). Le tableau complet des contrôles
est dans [`AGENTS.md`](AGENTS.md).
Un push rouge brûle des minutes Actions après 10+ min de compilation.

Pour un changement de schéma ou de crate visible par Nix :
`nix flake check` après `git add` (Nix ne voit que l’index).

## Dépôt

`master` est protégée. Une PR, une revue `@dz9oo`, CI `check` et `desktop`
vertes. Les tags `v*` aussi : création, suppression et force-push réservés
à `@dz9oo`.

Couper un tag `vX.Y.Z` exige une section `## X.Y.Z` dans `CHANGELOG.md`.
Chaque version publiée en a une. On y écrit ce qui change pour la personne
qui s'en sert, dans ses mots : ce qu'elle voit, ce qu'elle peut faire.
Pas de jargon de développement, pas de nom de crate, de test ou de commit.
Le corps de la release GitHub et le journal du paquet pacman
(`pacman -Qc griffe-bin`) reprennent cette section, via
`packaging/release-notes.sh`. Le script échoue si elle manque ou si elle
est vide.

Les contributeurs externes travaillent depuis un **fork**. Un coup de
main sur les issues se fait en rôle Triage. Write et Admin restent à
`@dz9oo`, qui merge.

Tu peux pousser autant de correctifs que besoin sur la branche de la PR.
Chaque nouveau push retire les revues déjà données : le code à jour est
relu avant le merge.

## Patch

Une intention par PR. L’UI est en français. Le métier va dans `griffe-core`,
pas dans CLI/MCP/GUI. Lire `AGENTS.md` et `docs/architecture.md`.

Règle fiscale, document Cerfa, FEC, liasse : `docs/legal.md`. Source
primaire + test chiffré à la main. CODEOWNERS demandera une revue `@dz9oo`.

## Licence

En envoyant un patch, tu le places sous la même licence que le projet
(PolyForm Shield 1.0.0, voir `LICENSE`). Pas de CLA.

## Conduite

Voir `CODE_OF_CONDUCT.md`. Vulnérabilité coffre/crypto : `SECURITY.md`,
pas une issue publique.
