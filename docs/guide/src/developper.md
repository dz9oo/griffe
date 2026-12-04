# Le cycle de travail

Ce chapitre décrit comment un changement passe de l’idée à une PR prête à relire. Les invariants à ne pas casser sont dans [`AGENTS.md`](https://github.com/dz9oo/griffe/blob/master/AGENTS.md) ; ce chapitre ne les répète pas, il montre où ils se vérifient.

## Une intention par PR

`master` est protégée : une PR, une revue `@dz9oo`, les jobs `check` et `desktop` de la CI verts. Un contributeur externe travaille depuis un fork. Chaque PR porte une seule intention : un correctif et un nouvel écran font deux PR.

Le titre d’un commit est une phrase française au présent qui dit l’effet pour la personne qui se sert de Griffe. Il ne nomme ni crate ni test. Le détail est dans `CONTRIBUTING.md`.

## Avant de pousser

1. `just check` vert en local. La CI rejoue la même porte ; un push rouge coûte plus de dix minutes de compilation.
2. Pour un changement que Nix doit voir (nouvelle crate, nouveau type de fichier inclus) : `git add`, puis `nix flake check`. Nix ne voit que les fichiers suivis par git.
3. Une sortie `--help`, `--json` ou un schéma d’outil MCP a changé : `cargo insta review`, et la PR montre le snapshot mis à jour.
4. Un geste visible dans la fenêtre a changé : la lettre d’aide de `crates/griffe-web/src/views/aide/` change dans la même PR.

## Les recettes `just`

`just` sans argument liste les recettes du `justfile`.

| Recette | Ce qu’elle fait |
|---|---|
| `just check` | La porte complète : `fmt-check`, `lint`, `unused`, `test`, `audit`, puis `lint-desktop`. |
| `just fmt` | Formate tout le workspace. |
| `just fmt-check` | Vérifie le formatage sans rien modifier. |
| `just lint` | Clippy avec `-D warnings`, sans la fenêtre Tauri. |
| `just lint-desktop` | Clippy de `griffe-desktop`, à part : il demande GTK et WebKit. |
| `just unused` | `cargo machete` : dépendances déclarées mais jamais utilisées. |
| `just test` | `cargo nextest` sur tout le workspace, avec `GRIFFE_TEST_KDF=1` et `GRIFFE_NO_OPEN=1`. |
| `just audit` | `cargo deny check` (licences, sources) et `cargo audit` (annonces RustSec). |
| `just clean-incremental` | Vide `target/debug/incremental`, qui grossit sans borne. |
| `just run` | Lance la fenêtre en développement. |
| `just packaging-check` | Les scripts de preuve d’empaquetage : signatures minisign, installeurs, paquet pacman. Joué par la CI dans le job `check`. |
| `just site-check` | Les contrôles de la vitrine `site/`. Joué par `.github/workflows/pages.yml`. |

## Ce que les lints imposent

- `unsafe_code` est interdit dans tout le workspace.
- `griffe-core` active `clippy::pedantic` : un `expect` ou un `panic!` porte une section `# Panics`, une fonction qui renvoie `Result` une section `# Errors`.
- Une dépendance ajoutée passe `cargo deny` : sa licence doit figurer dans `deny.toml`. Une annonce RustSec ne s’ignore que si elle dit « unmaintained », justifiée en commentaire.

## Ce qu’un test protège

Un test existe s’il protège un invariant d’argent, de conformité ou de données. Pas de simulacre de la base : les tests ouvrent un vrai coffre SQLCipher, rapide grâce à `GRIFFE_TEST_KDF=1`. Un montant attendu s’écrit à la main dans le test, avant l’assertion, avec sa source quand il est fiscal. Le détail est dans `docs/testing.md`.
