# Publier et rester compatible

## Publier une version

Ce chapitre décrit le chemin ; il ne remplace pas la décision du mainteneur. Créer un tag `v*` est réservé à `@dz9oo`, comme le merge sur `master`.

### Le numéro

La version apparaît à plusieurs endroits, qui avancent ensemble :

- `version` de `[workspace.package]` dans `Cargo.toml`, et `Cargo.lock` ;
- les dépendances entre crates, qui portent la version dans chaque `Cargo.toml` de `crates/` ;
- `version` de `crates/griffe-desktop/tauri.conf.json`, qui nomme les archives publiées ;
- `pkgver` de `packaging/arch/griffe-bin/PKGBUILD`.

`scripts/test-griffe-bin-packaging.sh`, joué par `just packaging-check`, refuse un `pkgver` différent de la version de `tauri.conf.json`.

### Les notes

`CHANGELOG.md` porte une section `## X.Y.Z` par version publiée, écrite pour la personne qui se sert de Griffe : ce qu’elle voit, ce qu’elle peut faire, sans nom de crate ni de test. `packaging/release-notes.sh` en extrait le corps de la release et le journal du paquet pacman ; il échoue si la section manque ou est vide.

### Ce que fait le tag

Un tag `v*` poussé déclenche `.github/workflows/bundle.yml` :

1. l’AppImage et l’archive native `griffe-X.Y.Z-x86_64-linux.tar.xz`, avec leurs empreintes `.sha256` ;
2. le paquet pacman, construit et contrôlé (`makepkg`, `namcap`), et les sources du paquet AUR (`PKGBUILD`, `.SRCINFO`, journal) en artefact ;
3. la signature minisign des fichiers par `packaging/sign-release.sh`, avec la clé secrète tenue dans le secret `MINISIGN_SECRET_KEY` du dépôt ; la clé publique est `packaging/minisign.pub` ;
4. la release GitHub, dont le corps vient de `packaging/release-notes.sh`.

La publication sur l’AUR n’est jamais automatique : elle demande un lancement manuel du workflow avec l’option `publish_aur`. La vérification des signatures par l’utilisateur est décrite dans `packaging/SIGNATURES.md`.

## La compatibilité des coffres

### SQLCipher est dans le binaire

`rusqlite` est compilé avec `bundled-sqlcipher` : chaque binaire embarque sa version de SQLCipher. Le coffre ne dépend pas d’une bibliothèque du système.

### Les formats du fichier `.kdf`

À côté de chaque coffre, le fichier `.kdf` dit comment obtenir la clé. Le code lit trois formats :

| Format | Clé du coffre | Ce que Griffe en fait |
|---|---|---|
| v1 | dérivée de la passphrase, sans vérificateur | passé en v2 après une ouverture réussie, même clé |
| v2 | dérivée de la passphrase, avec vérificateur | ouvert tel quel |
| v3 | clé maître aléatoire, scellée par la clé qu’Argon2id dérive de la passphrase | format de tout coffre neuf |

Un coffre v1 ou v2 passe en v3 au changement de passphrase : la base est alors rechiffrée entière sous une clé maître neuve. Sur un coffre v3, changer la passphrase ne réécrit que le fichier `.kdf`. Le détail est dans les en-têtes de `crates/griffe-core/src/store.rs` et `crates/griffe-core/src/store/kdf.rs`.

### Le schéma va dans un seul sens

À l’ouverture, un coffre plus ancien que le programme est copié dans `backups/pre-migrate-….db`, puis migré. Un coffre plus récent que le programme est refusé (`StoreError::SchemaTooNew`). Une version antérieure de Griffe n’ouvre donc plus un coffre qu’une version plus récente a migré ; la sauvegarde `pre-migrate` garde l’état d’avant. `CHANGELOG.md` le dit à l’utilisateur quand une version avance le schéma.

### L’ancien dossier

Le dossier de données s’appelait `freeflow/` avant le nom Griffe. `Store::resolve_default_vault_path` déplace un ancien coffre vers `griffe/` quand le nouveau n’existe pas encore.
