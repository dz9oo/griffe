# Recettes pas à pas

Chaque recette suit le même chemin : le métier dans `griffe-core`, puis les trois portes qui l’exposent, puis l’aide et les snapshots. Un exemple complet et court est le type de dossier : `CreateWorkKind` dans `crates/griffe-core/src/work_kinds.rs`, exposé par `crates/griffe-cli/src/people.rs`, `crates/griffe-mcp/src/tools/people.rs` et `crates/griffe-web/src/gens.rs`.

## Ajouter une commande

Une commande est une écriture. Elle passe toujours par l’exécuteur, qui ouvre la transaction, applique le dry-run, consigne l’audit et dépose une action en attente quand un agent demande un geste sensible.

### Dans le cœur

1. Déclarez une structure sérialisable dans le module de son domaine, sous `crates/griffe-core/src/`, et implémentez `Command` (`crates/griffe-core/src/app/command.rs`).
2. `NAME` est stable, de la forme `domaine.verbe`. Il est écrit dans le journal d’audit et dans les actions en attente : ne le renommez plus une fois publié.
3. `apply` ne reçoit que la connexion, déjà dans une transaction. Fichiers, Typst, réseau : dans l’adaptateur, avant ou après la commande.
4. `requires_confirmation` renvoie `true` si un agent ne doit jamais obtenir l’effet sans un humain (émettre, envoyer, supprimer un fait daté).
5. Une entité modifiable porte une révision : la commande la vérifie avec `require_revision` (`crates/griffe-core/src/app/revision.rs`) et une révision périmée devient `AppError::Conflict`.
6. Les tests du module exécutent la commande par `Executor::new(&mut store).execute(&cmd, &ctx)`, sur un coffre de test, et vérifient l’effet en relisant la base.

### Dans la ligne de commande

1. Ajoutez la sous-commande dans le fichier du domaine sous `crates/griffe-cli/src/`. Une famille nouvelle prend sa place dans `TopCommand`, dans `crates/griffe-cli/src/lib.rs`.
2. `--json`, `--dry-run` et l’acteur sont des options globales, déjà portées par l’`ExecutionContext` reçu.
3. Si la commande demande confirmation, ajoutez sa branche à `confirm` dans `crates/griffe-cli/src/pending.rs`. Sans cette branche, `griffe confirm` répond `UnknownConfirmableCommand` et l’action reste en attente.
4. Le snapshot de l’aide de la famille, sous `crates/griffe-cli/tests/snapshots/`, change : `cargo insta review`.

### Dans le serveur MCP

1. Ajoutez une méthode `#[tool]` dans le fichier du domaine sous `crates/griffe-mcp/src/tools/`, dans le bloc `#[tool_router]` de ce fichier. Un domaine nouveau ajoute aussi son routeur à `tool_router` dans `crates/griffe-mcp/src/server.rs`.
2. Les arguments sont une structure `JsonSchema` avec un champ `dry_run`. La méthode appelle l’exécuteur avec `self.ctx(args.dry_run)`, qui porte l’acteur Agent.
3. Les annotations (`read_only_hint`, `destructive_hint`, `idempotent_hint`, `open_world_hint`) disent la vérité sur l’effet. Le test `lists_every_domain_tool_with_correct_annotations` de `crates/griffe-mcp/tests/mcp_integration.rs` et son snapshot changent.
4. Aucun outil ne confirme une action en attente : c’est un geste humain.

### Dans la fenêtre

1. Le gestionnaire va dans le module de la pièce, sous `crates/griffe-web/src/`, et sa route dans `crates/griffe-web/src/lib.rs`.
2. Une mutation réussie répond `200` à corps vide avec l’en-tête `HX-Trigger: griffe:saved`.
3. Pas d’attribut `hx-on--*` : la politique de sécurité de la fenêtre l’interdit. Les écouteurs vont dans `crates/griffe-web/assets/app.js`.
4. Les couleurs et les polices viennent des variables de `crates/griffe-web/assets/app.css`, décrites dans `docs/design.md`.
5. Le geste visible s’explique dans la lettre d’aide, sous `crates/griffe-web/src/views/aide/`.

### Pour finir

`CHANGELOG.md` dit, à la publication, ce qui change pour la personne qui se sert de Griffe, dans ses mots.

## Ajouter une lecture

Une lecture est une fonction du cœur qui prend `&Connection` et ne passe pas par l’exécuteur. Côté MCP, un outil de lecture porte `read_only_hint = true` ; une lecture adressable par URI va plutôt dans `crates/griffe-mcp/src/resources.rs`.

## Ajouter une migration

1. Écrivez la paire `NNNN_nom_up.sql` et `NNNN_nom_down.sql` dans `crates/griffe-core/src/store/migrations/`, avec le numéro suivant.
2. Enregistrez-la à la fin de `migrations()`, dans `crates/griffe-core/src/store/migrations.rs`. Un fichier non enregistré n’est jamais appliqué, et `every_file_in_the_migrations_folder_is_a_registered_migration` le refuse.
3. Ouvrez le fichier `_up.sql` par un commentaire qui dit l’intention.
4. Le fichier `_down.sql` défait exactement le fichier `_up.sql` : `down_migration_removes_every_table_created_by_up` redescend toutes les migrations.
5. Ne modifiez jamais une migration déjà publiée : un coffre réel l’a déjà appliquée. On corrige par une migration nouvelle.

Les fichiers `.sql` sont déjà vus par le build Nix (filtre `nonRustAssets` de `flake.nix`). Un type de fichier nouveau, inclus par `include_str!` ou `include_bytes!`, doit y être ajouté.

## Ajouter une échéance ou une règle datée

Les échéances vivent dans `crates/griffe-core/src/fiscal.rs`, les démarches déposées dans `crates/griffe-core/src/society/`. Les deux sont listés dans `.github/CODEOWNERS` : la PR demandera une revue `@dz9oo`.

1. La règle a une source primaire (BOFIP, CGI, Code de commerce, notice Cerfa), citée dans le doc-comment. Sans source, elle n’entre pas. Le détail est dans `docs/legal.md`.
2. Une échéance nouvelle est une variante de `FiscalDeadlineKind`. Sa chaîne `as_str` est écrite dans la table `duty_filings` quand l’utilisateur note un dépôt : elle ne se renomme plus. `parse` accepte aussi la forme à tirets.
3. La date limite se calcule à partir de la clôture d’exercice ou de la période déclarée ; la date du jour ne sert qu’à choisir les prochaines occurrences. Le report au jour ouvré passe par `next_french_business_day_on_or_after` (`crates/griffe-core/src/domain/calendar.rs`).
4. Un taux qui change dans le temps se choisit sur la date du fait, pas sur la date du jour, et l’ancien taux reste pour les faits anciens. Modèle : `dividend_social_charges_bps(paid_on)` dans `fiscal.rs`.
5. Le compilateur signale chaque `match` à compléter. Les mots de la fenêtre sont dans `crates/griffe-web/src/views/copy.rs`, sans sigle dans la lettre du matin.
6. Le test pose la date ou le montant attendu à la main, avec sa source, avant l’assertion.
