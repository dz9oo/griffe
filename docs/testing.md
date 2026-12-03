# Tests

Un test n’existe que s’il protège un invariant dont la violation coûte
de l’argent, de la conformité, ou des données.

## Doctrine

- **Pas de mock du SGBD.** Persistance = vraie base SQLCipher temporaire.
- **`proptest`** si l’espace d’entrée est grand (Money, calendrier,
  prévisionnel, parseurs CSV/OFX).
- **Concurrence réelle** (threads *et* process) sur la numérotation de facture.
- **Snapshots `insta`** = contrats externes (`--json`, `--help`, schémas MCP,
  XML CII). Une régression silencieuse y est coûteuse.
- **Montants à la main.** Le chiffre attendu est écrit dans le test *avant*
  l’assert (patron `crates/griffe-cli/tests/closing_scenario.rs`). Le test
  se plie au chiffre, jamais l’inverse.
- **Standards officiels.** XML CII validé `xmllint --schema` contre le XSD
  EN 16931 vendorisé. Limite : Schematron XPath 2.0 hors périmètre.

## Commande

`just check` (fmt, clippy `-D warnings` hors fenêtre, machete, nextest,
deny+audit, puis clippy Tauri/`griffe-desktop`).
La CI GitHub joue la même porte en deux jobs (tests sans fenêtre, puis
clippy Tauri) pour tenir sur le SSD du runner, et y ajoute
`just packaging-check`. Elle ne joue pas `nix flake check`. `just site-check`
tourne dans `pages.yml`, sur une PR qui touche `site/` et avant chaque publication.
`nix flake check` avant de considérer un chantier terminé.

Le devShell Nix (et `just test`) posent `GRIFFE_TEST_KDF=1` (Argon2id
minimal, debug seulement) et `GRIFFE_NO_OPEN=1` (pas de `xdg-open`). Un
`cargo nextest` lancé dans `nix develop` hérite de ces variables. Ne pas
les exporter dans un binaire `--release` : elles y sont ignorées pour le
KDF, et `GRIFFE_NO_OPEN` y couperait l'ouverture du client mail.

Sous `GRIFFE_TEST_KDF`, `Store::create` copie un coffre gabarit déjà
migré (partagé entre process nextest) plutôt que de rejouer les
migrations et l'`fsync` du sidecar. Les tests de `griffe-core` ouvrent
un coffre via `store::testing::test_store` (isolation pid + UUID, jamais
un mock du SGBD). La CLI de test (`unlocked`, `provision`, `capturing`)
appelle `run_capturing` dans le process ; les snapshots `--help` restent
un vrai binaire.
