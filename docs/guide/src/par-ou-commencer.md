# Par où commencer

Ce chapitre va de la machine nue à une fenêtre Griffe ouverte sur un coffre de développement, puis propose un ordre de lecture.

## L’environnement

Le dépôt fournit un shell Nix (`flake.nix`). Avec `direnv` installé, `direnv allow` à la racine le charge à chaque entrée dans le dossier ; sinon `nix develop`.

Le shell apporte :

- la toolchain Rust fixée par `rust-toolchain.toml`, résolue par `flake.lock` ;
- `cargo-nextest`, `cargo-insta`, `cargo-deny`, `cargo-audit`, `cargo-machete`, `just` ;
- `typst` (rendu des factures et des documents de clôture), `xmllint` (validation du XML CII), `minisign`, `sqlcipher` ;
- les bibliothèques GTK et WebKit dont la fenêtre Tauri a besoin.

Il pose aussi trois variables :

| Variable | Effet |
|---|---|
| `GRIFFE_TEST_KDF=1` | Argon2id à coût minimal pour les coffres créés en debug. Ignorée par un binaire `--release`. |
| `GRIFFE_NO_OPEN=1` | Un brouillon de relance `.eml` est écrit sans être ouvert par `xdg-open`. |
| `CARGO_INCREMENTAL=0` | Évite que `target/debug/incremental` grossisse sans borne. |

`mdbook`, qui construit ce guide, n’est pas dans le shell. Deux façons de l’obtenir sans toucher au dépôt : `cargo install mdbook --locked`, ou `nix run nixpkgs#mdbook -- build docs/guide`. `just check` n’en dépend pas.

## Vérifier que tout est vert

```bash
just check
```

La recette enchaîne `fmt-check`, `lint` (clippy `-D warnings` hors fenêtre), `unused` (`cargo machete`), `test` (`cargo nextest`), `audit` (`cargo deny` et `cargo audit`), puis `lint-desktop` (clippy de la fenêtre Tauri). La CI la rejoue en deux jobs, `check` et `desktop`, dans `.github/workflows/ci.yml`. Le détail des contrôles et de ce que la CI ne joue pas est dans [`AGENTS.md`](https://github.com/dz9oo/griffe/blob/master/AGENTS.md), section « Environnement et vérification ».

## Les trois portes, en développement

Griffe s’ouvre par la fenêtre, par la ligne de commande ou par un agent branché en MCP. Les trois ouvrent le même coffre et appellent le même cœur.

| Porte | En développement | Notes |
|---|---|---|
| Fenêtre | `cargo run -p griffe-desktop` | Tauri v2. Aucun port n’écoute : les requêtes passent par le protocole `griffe://`. |
| Ligne de commande | `cargo run -p griffe-cli -- --help` | Le binaire s’appelle `griffe`. |
| Agent (MCP) | `cargo run -p griffe-mcp` | Transport stdio. Il ne demande jamais la passphrase : il lui faut une session gardée par `griffe unlock --remember`. |
| Navigateur | `cargo run -p griffe-web --bin griffe-web-dev` | Binaire de développement, jamais empaqueté. Il écoute sur `127.0.0.1:3417`. |

Dans le paquet installé, un seul exécutable joue les trois rôles : `griffe`, `griffe desktop`, `griffe mcp`. Le pourquoi est dans [`docs/architecture.md`](https://github.com/dz9oo/griffe/blob/master/docs/architecture.md), « Un seul fichier installé ».

## Ne pas ouvrir son vrai coffre

Sans autre indication, Griffe ouvre le coffre par défaut, `vault.db` dans le dossier de données de l’utilisateur (`~/.local/share/griffe/` sous Linux, voir `Store::resolve_default_vault_path` dans `crates/griffe-core/src/store.rs`). En développement, désignez un coffre jetable :

- la ligne de commande prend `--db <chemin>`, ou lit `GRIFFE_DB` ;
- le serveur MCP et `griffe-web-dev` lisent `GRIFFE_DB` ;
- `griffe-web-dev` lit aussi `GRIFFE_TODAY=AAAA-MM-JJ` pour figer la date du jour.

Une version plus récente qui ouvre un coffre en avance le schéma, et l’ancienne version ne peut plus l’ouvrir ensuite. C’est une raison de plus pour ne jamais pointer un binaire de développement sur le coffre du quotidien.

Pour un coffre déjà rempli de données fictives (la société Lumen Conseil), `scripts/lumen/seed.sh` en sème un sous `testdata/`, dossier ignoré par git. `scripts/lumen/README.md` donne la recette.

## Un ordre de lecture

1. [`AGENTS.md`](https://github.com/dz9oo/griffe/blob/master/AGENTS.md) : les invariants. Ils sont courts et non négociables.
2. [Concepts](concepts.md) : commande, requête, exécuteur, acteur, coffre.
3. [Carte du dépôt](carte.md) : où vit chaque chose.
4. Le module que vous allez toucher : son en-tête `//!` dit presque toujours son intention et ses limites.
5. Ses tests : les montants y sont posés à la main, avant l’assertion. Le scénario `crates/griffe-cli/tests/closing_scenario.rs` est le plus complet.
