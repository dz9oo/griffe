# Documentation de l’API

Ce guide raconte ; la documentation de l’API détaille. Elle est générée par `rustdoc` à partir des commentaires `//!` et `///` du code, et se construit en local :

```bash
just doc
```

La recette lance `cargo doc --workspace --no-deps` puis copie le résultat dans `target/api/`, à côté de `target/guide/`. Les liens ci-dessous visent cet emplacement.

## Par où entrer

| Crate | Ce que la page d’accueil explique |
|---|---|
| [`griffe_core`](../api/griffe_core/index.html) | Domaine, persistance, couche applicative. Le module `app` porte `Command` et `Executor`. |
| [`griffe_cli`](../api/griffe_cli/index.html) | Le parseur de la ligne de commande et `run_capturing`. |
| [`griffe_mcp`](../api/griffe_mcp/index.html) | Le serveur MCP et `run_stdio`. |
| [`griffe_web`](../api/griffe_web/index.html) | Le routeur et l’état partagé de la fenêtre. |
| [`griffe_invoice`](../api/griffe_invoice/index.html) | XML CII et PDF Factur-X. |
| [`griffe_docs`](../api/griffe_docs/index.html) | Documents de clôture. |
| [`griffe_mail`](../api/griffe_mail/index.html) | SMTP et IMAP. |

`griffe-desktop` est un binaire : `rustdoc` en documente l’en-tête, mais aucune API publique.

## Lire un module

L’en-tête `//!` d’un module dit son intention, ses sources et ses limites. Les commentaires `///` d’une fonction disent son contrat. Quand ce guide cite une fonction, c’est vers son commentaire qu’il faut aller pour le détail ; le guide ne recopie pas les calculs.
