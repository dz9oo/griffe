# Introduction

Griffe est une application de bureau pour un indépendant en SASU à l’impôt sur les sociétés : prospection, missions, devis, factures Factur-X, dépenses, relevé bancaire, obligations fiscales indicatives, clôture, prévisionnel de trésorerie et courrier. Elle est locale et chiffrée, sans serveur. Elle tourne sous Linux x86_64 et reste en alpha.

Ce guide s’adresse à la personne qui veut comprendre le code, le faire évoluer ou le maintenir, et à l’agent qui l’assiste. Il décrit ce qui existe aujourd’hui dans le dépôt, comment s’en servir en développement, et les règles métier que le code applique.

## Ce que ce guide n’est pas

| Besoin | Où le trouver |
|---|---|
| Se servir de Griffe au quotidien | l’aide de l’application (pied de page, « Aide », route `/aide`) |
| Les règles qu’un agent ne doit pas enfreindre | [`AGENTS.md`](https://github.com/dz9oo/griffe/blob/master/AGENTS.md) |
| La politique fiscale du projet (sources primaires, revue) | [`docs/legal.md`](https://github.com/dz9oo/griffe/blob/master/docs/legal.md) |
| Le livre et les déclarations, tels que l’utilisateur les voit | [`docs/livre.md`](https://github.com/dz9oo/griffe/blob/master/docs/livre.md) |
| Ce qui change d’une version à l’autre, pour l’utilisateur | [`CHANGELOG.md`](https://github.com/dz9oo/griffe/blob/master/CHANGELOG.md) |
| Les types, fonctions et modules un par un | la [documentation de l’API](api.md) |

Le guide ne redéfinit aucune règle d’`AGENTS.md`. Quand les deux semblent dire autre chose, `AGENTS.md` fait foi et le guide est à corriger.

## Comment il est construit

- **Prendre en main** : installer l’environnement, lancer les trois portes de l’application, situer chaque crate et chaque module, puis les quelques concepts sur lesquels tout repose.
- **Référence** : le vocabulaire du domaine et son nom dans le code, puis l’entrée vers la documentation de l’API.

## Conventions

- Les chemins sont relatifs à la racine du dépôt : `crates/griffe-core/src/setup.rs`.
- Un nom entre accents graves désigne un élément réel du code (type, fonction, table, commande). Un test du dépôt vérifie que les chemins cités dans ce guide existent.
- Les exemples sont fictifs : la Mairie de Valvert, Lumen Conseil, Camille Rivière. Aucune donnée réelle n’entre dans ce guide.
- Le guide est en français, comme l’interface. Les identifiants du code restent en anglais ; le [glossaire](glossaire.md) fait le lien.

## Construire ce guide

```bash
just guide   # HTML dans target/guide/
just doc     # API dans target/api/
```

`mdbook` n’est pas fourni par le shell Nix. Le chapitre [Par où commencer](par-ou-commencer.md) dit comment l’obtenir. Le HTML produit reste dans `target/`, ignoré par git.
