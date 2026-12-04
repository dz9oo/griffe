# Concepts

Quelques idées portent tout le code. Ce chapitre les décrit telles qu’elles sont écrites ; le pourquoi est dans [`docs/architecture.md`](https://github.com/dz9oo/griffe/blob/master/docs/architecture.md).

## Un cœur, trois adaptateurs

Tout le métier vit dans `griffe-core`. La CLI, le serveur MCP et la fenêtre sont trois adaptateurs : ils lisent des arguments, appellent le cœur et mettent la réponse en forme. Ils ne calculent rien. Une règle qu’on s’apprête à écrire dans `griffe-cli`, `griffe-mcp` ou `griffe-web` est mal placée.

La console de la fenêtre ne réimplémente pas la ligne de commande : elle appelle `griffe_cli::run_capturing` ou `griffe_cli::run_capturing_with_vault`, le même parseur `clap` que le terminal.

## Commande et requête

Une **commande** modifie le coffre. C’est un type qui implémente le trait `Command` (`crates/griffe-core/src/app/command.rs`) :

- `NAME` : un nom stable, par exemple `"prospect.win"`, repris par le journal d’audit et les actions en attente ;
- `idempotency_key()` : une clé facultative ; deux exécutions qui portent la même clé n’ont qu’un effet ;
- `requires_confirmation()` : vrai pour un effet qu’un agent ne doit jamais déclencher seul (émettre une facture, envoyer une lettre) ;
- `apply(&Connection)` : l’écriture elle-même, dans une transaction ouverte par l’exécuteur. `apply` ne touche que la connexion : pas de fichier, pas de Typst, pas de réseau. Ces effets se font dans l’adaptateur, avant ou après la commande.

Une **requête** lit le coffre. Ce n’est pas un trait : c’est une fonction libre qui prend `&Connection` et renvoie des faits typés, par exemple `society_duties` ou `vault_started_on`. Une requête ne passe pas par l’exécuteur, n’écrit pas dans le journal et ne demande aucune confirmation. Côté MCP, les commandes deviennent des outils et les requêtes des ressources `griffe://`.

## L’exécuteur

`Executor::execute` (`crates/griffe-core/src/app/executor.rs`) est le passage unique de toute écriture. Dans l’ordre :

1. **Simulation.** Si le contexte demande un dry-run, il rend `Outcome::DryRun` sans ouvrir de transaction ni écrire quoi que ce soit.
2. **Transaction `IMMEDIATE`.** Elle sérialise les écrivains dès l’ouverture, entre threads comme entre processus.
3. **Idempotence.** Si la clé est déjà dans la table `idempotency_keys`, il rend le résultat mémorisé (`Outcome::AlreadyApplied`) sans nouvel effet.
4. **Confirmation.** Si la commande exige une confirmation et que l’acteur est un agent, il dépose une `PendingAction` dans `pending_actions`, l’inscrit au journal et rend `Outcome::PendingConfirmation`. Rien d’autre n’est écrit.
5. **Application.** Sinon il appelle `apply`, mémorise la clé d’idempotence, ajoute une entrée au journal d’audit et valide la transaction (`Outcome::Applied`).

Une action en attente ne s’applique que par `Executor::confirm`, appelé par un humain : `griffe confirm`, ou la fenêtre. Aucun outil MCP ne confirme.

## L’acteur

`Actor` (`crates/griffe-core/src/app/actor.rs`) dit qui agit :

| Acteur | Sens | Confirmation |
|---|---|---|
| `Human` | une personne, à la ligne de commande ou dans la fenêtre | agir est déjà confirmer |
| `Agent { session }` | un agent, identifié par sa session | une commande sensible attend une personne |
| `System` | une action automatique du système | agir est déjà confirmer |

En ligne de commande, `--actor` vaut `human` par défaut ; un agent passe `agent:<session>`.

## Le journal d’audit

Chaque commande appliquée, et chaque action déposée en attente, ajoute une ligne à `audit_log` (`crates/griffe-core/src/app/audit.rs`). Le hash de chaque ligne couvre le hash de la précédente et les champs de la ligne, séparés par un octet nul. `verify_chain` recalcule toute la chaîne et signale la première ligne altérée ; `griffe audit verify-chain` l’expose. Les factures émises ont leur propre chaîne, vérifiée par `griffe invoice verify-chain`. Une lecture n’entre jamais dans le journal.

## La révision

Une entité modifiable (client, opportunité, mission…) porte une colonne `revision`. Une édition lit la révision, puis écrit en exigeant qu’elle n’ait pas bougé, dans la même invocation ; sinon l’écriture échoue en conflit. Le garde-fou commun est dans `crates/griffe-core/src/app/revision.rs`. Une révision n’est jamais un argument nu de la ligne de commande.

## La date du jour

Le cœur ne lit jamais l’horloge. Toute requête ou commande qui dépend de la date reçoit `today` en argument. Les adaptateurs l’obtiennent de la même façon, en heure locale, par `crates/griffe-core/src/clock.rs`. Un test peut ainsi rejouer n’importe quelle date.

## L’argent

Un montant est un `Money` (`crates/griffe-core/src/domain/money.rs`) : des centimes dans un `i64`. Il n’y a pas de flottant dans un calcul d’argent. Les taux s’écrivent en dix-millièmes (`_BPS`) : `2_500` vaut 25 %.

## Le coffre

Le coffre est un fichier SQLite chiffré par SQLCipher, accompagné d’un sidecar `<coffre>.kdf`. La passphrase ne chiffre pas la base : elle dérive par Argon2id une clé qui scelle une clé maître aléatoire. Le format du sidecar et ses versions sont décrits en tête de `crates/griffe-core/src/store/kdf.rs`.

Ouvrir un coffre applique les migrations en attente (`crates/griffe-core/src/store/migrations.rs`). Avant de migrer un coffre plus ancien, Griffe écrit une sauvegarde `pre-migrate-…` ; si cette sauvegarde échoue, rien n’est migré.

La fenêtre, la CLI et le MCP ouvrent chacun le même fichier, en WAL. Il n’y a pas de démon. La seule différence entre adaptateurs est la session : la CLI et le MCP partagent celle que garde le trousseau du système ; la fenêtre tient la sienne en mémoire.

## Le réseau

Aucun binaire livré n’écoute un port. La fenêtre exécute le routeur `axum` en mémoire, derrière le protocole `griffe://`. Les seules sorties sont la soumission SMTP et la relève IMAP du compte réglé dans Le courrier, coffre ouvert, et elles passent toutes par `griffe-mail`.
