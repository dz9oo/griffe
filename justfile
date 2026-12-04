default:
    @just --list

# Formate tout le workspace.
fmt:
    cargo fmt --all

# Vérifie le formatage sans le modifier (utilisé en CI).
fmt-check:
    cargo fmt --all -- --check

# Clippy `-D warnings` du workspace, sans la fenêtre Tauri (`griffe-desktop`).
lint:
    cargo clippy --workspace --all-targets --all-features --exclude griffe-desktop -- -D warnings

# Clippy Tauri/WebKit, recette séparée pour une CI froide.
lint-desktop:
    cargo clippy -p griffe-desktop --all-targets --all-features -- -D warnings

# Dépendances déclarées mais jamais utilisées.
unused:
    cargo machete

# Suite de tests complète (unitaires, intégration, snapshots).
# --no-tests=warn : un workspace sans encore aucun test (lot 0) n'est pas un échec.
# GRIFFE_NO_OPEN / GRIFFE_TEST_KDF : aussi posés par le devShell Nix ; répétés ici
# pour qu'un `just test` hors direnv ne rouvre pas xdg-open ni ne paie Argon2 de prod.
test:
    GRIFFE_NO_OPEN=1 GRIFFE_TEST_KDF=1 CARGO_INCREMENTAL=0 cargo nextest run --workspace --no-tests=warn

# Cache incrémental rustc (debug). Sans ça il grossit sans borne (dizaines de Gio).
clean-incremental:
    rm -rf target/debug/incremental

# Revue des licences et des CVE connues sur les dépendances.
audit:
    cargo deny check
    cargo audit

# Lance l'application desktop en mode développement.
run:
    cargo run -p griffe-desktop

# Porte complète : clippy Tauri en dernier (WebKit seulement si le reste est vert).
check: fmt-check lint unused test audit lint-desktop

# Preuves d'empaquetage : signatures minisign, installeurs, gabarit pacman.
packaging-check:
    scripts/test-sign-install.sh
    scripts/test-install-griffe.sh
    scripts/test-install-griffe-native.sh
    scripts/test-griffe-bin-packaging.sh

# Landing `site/` : présence des assets, copy Griffe, aucun CDN / sigle fiscal / CLI.
site-check:
    test -f site/index.html
    test -f site/minisign.pub
    cmp -s site/minisign.pub packaging/minisign.pub
    test -f site/lockup.svg
    test -f site/fonts/newsreader-latin-400-italic.woff2
    test -f site/og.png
    test -f site/robots.txt
    test -f site/sitemap.xml
    test -f site/404.html
    test -f site/.nojekyll
    ! grep -E 'googleapis|fonts.gstatic|CA3|3514|2777' site/index.html site/histoire.html site/fonctionnalites.html site/app.css site/fonctionnalites.css site/404.html
    ! grep -F 'freeflow ' site/index.html site/histoire.html site/fonctionnalites.html
    ! grep -E 'dz9oo/freeflow|github.io/freeflow' site/index.html site/histoire.html site/fonctionnalites.html README.md site/robots.txt site/sitemap.xml site/404.html
    ! grep -E 'licence MIT|license MIT' site/index.html site/histoire.html site/fonctionnalites.html
    ! grep -F "c'est déjà là" site/index.html site/histoire.html site/fonctionnalites.html
    ! grep -E 'open source|Open Source|OSI' site/index.html site/histoire.html site/fonctionnalites.html README.md
    grep -q 'Griffe' site/index.html
    grep -q 'La lettre du matin' site/index.html
    grep -q 'Tout le tour de ta SASU' site/index.html
    grep -q 'Le jour' site/index.html
    grep -q 'Les affaires' site/index.html
    grep -q 'La société' site/index.html
    grep -q 'Prospecter' site/index.html
    grep -q 'Ranger' site/index.html
    grep -q 'Signer' site/index.html
    grep -q 'Tiime' site/index.html
    grep -q '1 000' site/index.html
    grep -q 'Le code est ouvert' site/index.html
    grep -q 'PolyForm Shield' site/index.html
    grep -q 'Alpha · Linux · AppImage' site/index.html
    grep -q 'github.com/dz9oo/griffe' site/index.html
    grep -q 'github.io/griffe' site/index.html
    grep -q 'releases/latest' site/index.html
    grep -q 'rel="canonical"' site/index.html
    grep -q 'og:image' site/index.html
    grep -q 'application/ld+json' site/index.html
    grep -q 'body:has(#tour:target)' site/app.css
    test -f site/histoire.html
    test -f site/shots/jour.png
    test -f site/shots/jour-etroit.png
    test -f site/shots/ecrire.png
    test -f site/shots/ecrire-etroit.png
    test -f site/shots/releve.png
    test -f site/shots/releve-etroit.png
    test -f site/shots/payer.png
    test -f site/shots/payer-etroit.png
    test -f site/shots/impots.png
    test -f site/shots/impots-etroit.png
    test -f site/fonctionnalites.html
    test -f site/fonctionnalites.css
    test -f site/lettre.js
    test -f site/sommaire.js
    grep -q 'fonctionnalites.html' site/index.html
    grep -q 'href="#sceau"' site/index.html
    grep -q 'src="./lettre.js"' site/index.html
    grep -q 'src="./sommaire.js"' site/fonctionnalites.html
    grep -q 'n’émet pas' site/fonctionnalites.html
    grep -q 'La matinée est dans la lettre.' site/histoire.html
    ! grep -F 'Factur-X' site/index.html site/fonctionnalites.html site/histoire.html site/404.html
    ! grep -F 'lettre.html' site/index.html site/fonctionnalites.html
    ! grep -F '../../../site/' site/index.html site/fonctionnalites.html site/app.css site/fonctionnalites.css
    grep -q 'href="./app.css"' site/histoire.html
    grep -q '#f1ebe0' site/app.css
    grep -q 'object-fit: contain' site/app.css
    ! grep -F 'object-fit: cover' site/app.css
    ! grep -F 'softwareVersion' site/index.html site/histoire.html site/fonctionnalites.html
    grep -q 'histoire.html' site/sitemap.xml
    grep -q 'fonctionnalites.html' site/sitemap.xml
    grep -q 'body.is-open' site/app.css
    grep -q 'github.io/griffe' site/robots.txt
    grep -q 'github.io/griffe' site/sitemap.xml

# Guide du développeur (mdBook) : sources dans docs/guide/, HTML dans target/guide/.
# mdbook n'est pas dans le devShell : `cargo install mdbook --locked`, ou
# `nix run nixpkgs#mdbook -- build docs/guide`. Hors de `just check`.
guide:
    mdbook build docs/guide

# Documentation de l'API (rustdoc), copiée dans target/api/ à côté du guide.
doc:
    cargo doc --workspace --no-deps
    rm -rf target/api
    mkdir -p target
    cp -r "${CARGO_TARGET_DIR:-target}/doc" target/api
