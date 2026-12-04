# Docs

Le mode d’emploi est dans l’application : le pied, Aide. Ces pages ne le
recopient pas. Un agent LLM lit d’abord [`AGENTS.md`](../AGENTS.md).

Pour comprendre le code, le lancer et le faire évoluer : le guide du
développeur, [`guide/`](./guide/src/introduction.md) (`just guide`).

| Fichier | Pour qui | Sujet |
|---|---|---|
| [livre.md](./livre.md) | Utilisateur et contributeur | Le livre et les déclarations. Les sigles y sont nommés, parce qu’on les recopie. |
| [architecture.md](./architecture.md) | Contributeur | Thèse Studio, Command/Query, aucun port en écoute |
| [design.md](./design.md) | Contributeur | Atelier — tokens, français de la lettre, interdits |
| [atelier-design.md](./atelier-design.md) | Contributeur | Note d’écran, avant de coder |
| [testing.md](./testing.md) | Contributeur | Doctrine de test |
| [legal.md](./legal.md) | Contributeur | Politique fiscale |
| [relances-design.md](./relances-design.md) | Contributeur | Relances : la spec tenue |
| [relances-brief.md](./relances-brief.md) | Archive | Brief du 5 septembre 2026, gardé tel quel |

Source d’orientation Atelier : [`atelier-design.md`](./atelier-design.md).
Maquette : [`mockups/atelier-app.html`](./mockups/atelier-app.html).
Captures de l’app : [`mockups/shots/`](./mockups/shots/) (coffre mock Lumen).
Vitrine : [`site/shots/`](../site/shots/).

Audits de mise en service : [`audits/`](./audits/)
(brief, rapports bruts, synthèse). Relances :
[`relances-design.md`](./relances-design.md).

## L’ancien nom

Griffe s’est appelé FreeFlow. Le nom reste à quelques endroits, à dessein : pour lire ce qu’une version antérieure a écrit, ou parce qu’un changement casserait les coffres existants. Ces noms ne se « nettoient » pas.

<!-- garde ancien-nom -->
| Nom | Où | Pourquoi il reste |
|---|---|---|
| `FREEFLOW_DB` | ligne de commande, MCP, fenêtre, `griffe-web-dev` | Lu quand `GRIFFE_DB` est absent. |
| `FREEFLOW_WEB_ADDR` | `griffe-web-dev` | Seule variable pour l’adresse d’écoute du serveur de développement ; pas d’équivalent `GRIFFE_`. |
| `freeflow/` | dossier de données | Un ancien coffre y est repris et déplacé vers `griffe/` (`Store::resolve_default_vault_path`). |
| `dev.freeflow.vault` | trousseau du système | Ancien nom de service, lu en secours pour une session déjà gardée. |
| `freeflow.kdf.v2.verifier` | fichier `.kdf` | Étiquette du vérificateur de passphrase : la changer, et un coffre v2 ne s’ouvrirait plus. |
| `freeflow.kdf.v3.key-id` | fichier `.kdf` | Étiquette de l’empreinte de la clé maître : la changer, et les empreintes déjà écrites ne correspondraient plus. |
| `freeflow/receipts/v1` | pièces jointes chiffrées | Étiquette de dérivation de la clé des pièces : la changer, et les pièces déjà chiffrées ne se déchiffreraient plus. |
| `FreeflowServer` | `crates/griffe-mcp/src/server.rs` | Nom interne du serveur MCP, jamais montré. |
<!-- fin -->

`FREEFLOW_PASSPHRASE` n’existe plus et ne doit pas revenir : un test vérifie qu’elle est ignorée.
