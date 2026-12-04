# Glossaire

Le domaine se dit en français, le code en anglais. Ce tableau fait le lien. La colonne « Dans le code » donne le type, la fonction ou la table où le mot prend corps.

## Le coffre et la session

| Mot | Sens | Dans le code |
|---|---|---|
| Coffre | Le fichier chiffré qui contient toutes les données | `Store` (`crates/griffe-core/src/store.rs`) |
| Sidecar | Le fichier `<coffre>.kdf` : sel, coût Argon2id, clé maître scellée | `Sidecar` (`crates/griffe-core/src/store/kdf.rs`) |
| Passphrase | Ce que la personne tape pour ouvrir le coffre | `Passphrase` (`crates/griffe-core/src/store/secret.rs`) |
| Session | Clé gardée dans le trousseau du système pour la CLI et le MCP | `crates/griffe-core/src/store/key.rs` |
| Migration | Une étape du schéma, appliquée à l’ouverture | `crates/griffe-core/src/store/migrations.rs` |

## La couche applicative

| Mot | Sens | Dans le code |
|---|---|---|
| Commande | Une écriture | trait `Command` |
| Requête | Une lecture, fonction libre sur `&Connection` | par exemple `society_duties` |
| Exécuteur | Le passage unique des écritures | `Executor` |
| Acteur | Qui agit : une personne, un agent, le système | `Actor` |
| Action en attente | Une commande d’agent qui attend une personne | `PendingAction`, table `pending_actions` |
| Journal d’audit | La trace chaînée des commandes | `AuditEntry`, table `audit_log` |
| Révision | Le compteur qui détecte une écriture concurrente | `crates/griffe-core/src/app/revision.rs` |

## Les trois pièces

| Mot | Sens | Dans le code |
|---|---|---|
| Le jour | La lettre du matin : mât, gestes, mois | `crates/griffe-core/src/day.rs` (`Mast`, `DayGesture`) |
| Le mât | L’en-tête du jour : banque, piste, à encaisser, signaux | `Mast`, `MastSignal` |
| Geste | Une chose à faire, proposée par le jour | `DayGesture` |
| Les affaires | Les dossiers, un par nom | `crates/griffe-core/src/people.rs` (`PeopleList`, `PersonDossier`) |
| La société | Paysage, se payer, relevé, échéances, clôture | `crates/griffe-core/src/society/mod.rs` (`SocietyHome`) |
| Se payer | Ce que la société peut verser, salaire ou dividende | `PayYourself` |

## Les affaires

| Mot | Sens | Dans le code |
|---|---|---|
| Opportunité, conversation | Une affaire en cours de prospection | `Opportunity` |
| Interaction | Un échange noté dans le journal d’une opportunité | `Interaction` |
| Estimation | Les lignes chiffrées d’une opportunité ; pas un devis rédigé | `SetEstimation`, `EstimationLineInput` |
| Devis | Une proposition versionnée, acceptée ou déclinée | `Quote` |
| Mission | Le travail signé : régie, forfait ou récurrent | `Mission` |
| Type de dossier | Une catégorie de travaux d’un dossier | `WorkKind` |
| Relance | Une lettre de suivi, dans une cadence | `crates/griffe-core/src/follow_up.rs`, `CadenceStep` |
| Document d’échange | Un fichier de dossiers à lire puis appliquer | `ExchangeDocument` |

## L’argent et la société

| Mot | Sens | Dans le code |
|---|---|---|
| Facture émise | Une facture numérotée, immuable | `EmittedInvoice`, commande `EmitInvoice` |
| Avoir | La seule façon d’annuler une facture émise | `IssueCreditNote` |
| Créance irrécouvrable | Une somme qu’on n’attend plus ; pas un avoir | `WriteOffReceivable` |
| Relevé | Les lignes de banque importées | `ImportBankTransactions`, `BankTransaction` |
| Rapprochement | Relier une ligne de banque à une facture ou une dépense | `ReconcileTransaction`, `SettleBankTransaction` |
| Dépense | Un achat professionnel, avec sa TVA déductible | `Expense`, `RecordExpense` |
| Justificatif | La pièce d’une dépense, chiffrée | `crates/griffe-core/src/receipts.rs` |
| Immobilisation | Un bien amorti sur plusieurs exercices | `FixedAsset` |
| Échéance | Une démarche d’État à une date | `Duty`, `FiscalDeadline` |
| Rattrapage | Une échéance antérieure au début du coffre : pas un retard | champ `Duty::catch_up` |
| Dépôt | Le fait, noté par la personne, qu’une démarche est faite | `DutyFiling` |
| Exercice | La période comptable, souvent décalée de l’année civile | `FiscalYear`, `FiscalYearRecord` |
| Bilan d’ouverture | Le bilan repris d’avant Griffe | `OpeningBalance` |
| Livre | Le grand livre d’un exercice | `Ledger`, `LedgerEntry` |
| Écriture conservée | Une écriture gardée en base, corrigée par extourne | `crates/griffe-core/src/journal.rs` |
| Extourne | L’écriture inverse qui corrige sans effacer | `crates/griffe-core/src/journal.rs` |
| Papiers | Les pièces gardées pour un contrôle | `Paper`, `crates/griffe-core/src/papers.rs` |

## Le projet

| Mot | Sens |
|---|---|
| Lot | Numéro d’un chantier interne, cité dans des commentaires. Sans liste ni sens aujourd’hui ; voir la [carte](carte.md#les-numéros-de-lot). |
| Atelier | Le nom de l’interface actuelle : papier, encre, trois pièces. Voir `docs/design.md`. |
| Studio | Le nom de la thèse « un cœur, trois adaptateurs ». Voir `docs/architecture.md`. |
