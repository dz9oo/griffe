# Fonctionnalités

Ce chapitre dit ce que Griffe fait aujourd’hui, domaine par domaine, et par où chaque domaine se pilote : la commande du terminal, le préfixe des outils MCP, la page de la fenêtre et le module du cœur. Le détail de chaque interface est au chapitre [Interfaces](interfaces.md). Ce qui a changé, et quand, est dans [`CHANGELOG.md`](https://github.com/dz9oo/griffe/blob/master/CHANGELOG.md), écrit pour qui se sert de Griffe.

La fenêtre a trois pièces : Le jour, Les affaires, La société. Le courriel se lit dans la barre. Le mode d’emploi est dans l’application, sous Aide (`crates/griffe-web/src/views/aide/`).

## Par domaine

| Domaine | Ce qui existe | Terminal | MCP | Fenêtre | Cœur |
|---|---|---|---|---|---|
| Coffre | Création, déverrouillage, verrou, changement de phrase de passe, sauvegardes | `init`, `unlock`, `lock`, `vault`, `passphrase`, `backup` | — | `/unlock`, `/lock` | `store`, `vault` |
| Premier lancement | Ce qui reste à configurer et le prochain geste | `setup` | `setup.*` | `/setup`, `/premiers-pas` | `setup` |
| Identité de la société | Mentions légales de l’émetteur | `company` | `company.*` | `/societe` | `company` |
| Le jour | Mât, gestes, mois : trois lectures, aucune commande | `day` | `day.*` | `/`, `/jour` | `day` |
| Les affaires | Conversations, dossiers, travaux, types de dossier | `people` | `people.*` | `/affaires`, `/dossiers`, `/gens` | `people`, `dossier_work`, `work_kinds` |
| Clients et contacts | Fiches, contacts, références | `client` | `clients.*` | `/clients`, `/contacts` | `clients`, `reference` |
| Prospection | Opportunités, pipeline pondéré, interactions | `prospect` | `prospect.*` | `/prospection`, `/interactions` | `prospection` |
| Missions | Création, saisie de temps, TJM effectif, capacité | `mission` | `mission.*` | `/missions`, `/time-entries` | `missions` |
| Devis | Création, révision, envoi, acceptation | `quote` | `quote.*` | `/devis` | `quotes` |
| Factures et encaissements | Émission, import, avoir, perte sur créance, chaîne d’empreintes, balance âgée | `invoice`, `payment` | `invoice.*`, `payment.*` | `/facturation`, `/payments` | `billing`, `ledger`, `journal` |
| Banque | Import de relevé, rapprochement, règlement d’un compte de bilan | `bank` | `bank.*` | `/banque` | `billing` |
| Dépenses | Dépenses, TVA déductible, justificatifs chiffrés | `expense` | `expense.*` | `/depenses` | `expenses`, `receipts` |
| Immobilisations | Immobilisations et amortissements | `asset` | `fiscal.assets`, `fiscal.add_asset`, `fiscal.delete_asset` | `/depenses` | `fixed_assets` |
| Relances | File du jour, séries, brouillon `.eml` | `follow-up` | `follow_up.*` | `/relances` | `follow_up` |
| Courrier | Compte d’envoi, essai, lettres à poster | `courrier` | `mail.*` | `/societe/courrier` | `mail` |
| Courriel | Lettres reçues, rattachement, relances retenues | `boite` | `boite.*` | `/boite` | `mail`, `mailbox` |
| La société | Paysage, se payer, échéances, TVA, relevé, identité | `society`, `fiscal` | `society.*`, `fiscal.calendar`, `fiscal.deadlines` | `/societe` | `society`, `fiscal`, `accounting` |
| Clôture | Bilan d’ouverture, résultat, affectation, approbation, documents | `year` | `fiscal.*` | `/cloture` | `fiscal_year`, `closing`, `opening_balance` |
| FEC | Fichier des écritures comptables d’un exercice | `fec` | `fec.*` | `/cloture/fec` | `fec` |
| Papiers | Originaux et copies de travail, classés par nature et durée | `papers` | `papers.*` | `/societe/papiers` | `papers` |
| Prévisionnel | Trésorerie sur douze mois | `forecast` | `forecast.show` | — | `forecast` |
| Document d’échange | Vérifier un fichier, l’appliquer, écrire les séries | `echange` | — | — | `exchange` |
| Confirmation et audit | Actions en attente, confirmation, journal chaîné | `pending`, `confirm`, `audit` | `pending.list`, `audit.verify_chain` | `/audit` | `app` |

Les règles métier de ces domaines ont leur propre partie dans ce guide, avec une fiche par règle.

## Ce que Griffe ne fait pas

- Pas d’avis fiscal, pas de télétransmission, pas de plateforme agréée : Griffe calcule et rappelle, la déclaration se dépose ailleurs.
- Un seul régime : la SASU à l’impôt sur les sociétés, sous Linux x86_64. L’EURL, la micro-entreprise, l’impôt sur le revenu, plusieurs associés, le stock et l’étranger sont hors périmètre, comme Windows et macOS.
- Pas de serveur : la fenêtre n’écoute aucun port, le coffre reste sur la machine. Le serveur web de développement (`griffe-web-dev`) écoute sur `127.0.0.1` et ne sert qu’au développement.

Ces limites sont celles du [`README.md`](https://github.com/dz9oo/griffe/blob/master/README.md), qui fait foi.
