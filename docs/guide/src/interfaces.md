# Interfaces

Griffe se pilote par quatre portes : le terminal (`griffe`), le serveur MCP (`griffe-mcp`), la fenêtre (`griffe-desktop`, qui sert `griffe-web` sans écouter de port) et, en développement, `griffe-web-dev`. Les quatre appellent la même couche applicative du cœur : une commande y a le même effet, avec les mêmes refus, quelle que soit la porte.

Les listes de ce chapitre sont relevées dans le code, pas recopiées à la main : un test (`crates/griffe-core/tests/guide_interfaces.rs`) les compare au code et échoue quand elles divergent.

## Qui agit

Chaque commande porte un acteur, inscrit au journal d’audit :

| Porte | Acteur |
|---|---|
| Terminal | `human` par défaut ; `--actor agent:<session>` ou `--actor system` le changent |
| MCP | toujours `Agent`, session `mcp-<pid>` |
| Fenêtre | toujours `Human` |

Une commande qui demande confirmation, lancée par un agent, ne s’applique pas : elle devient une action en attente, qu’un humain confirme (`griffe pending`, `griffe confirm`). Une simulation (`--dry-run` au terminal, `dry_run: true` en MCP) n’écrit rien et ne calcule rien.

## Le terminal

Les sous-commandes de premier niveau, dans l’ordre de `griffe --help`. L’aide complète de chacune est figée par les instantanés de `crates/griffe-cli/tests/snapshots/`, qui en font un contrat.

<!-- garde cli -->
```text
init unlock lock vault passphrase client company day people society follow-up courrier boite prospect echange mission quote invoice payment bank pending audit setup confirm expense asset fiscal forecast year papers fec backup
```

Dans l’application installée, `griffe desktop` ouvre la fenêtre et `griffe mcp` démarre le serveur MCP.

### La sortie `--json`

Avec `--json`, une commande imprime du JSON plutôt que du texte : c’est le contrat que lit un agent. Une écriture rend un objet dont `status` dit l’issue :

| `status` | Sens | Autres champs |
|---|---|---|
| `applied` | la commande s’est appliquée | `result` |
| `already_applied` | la même clé d’idempotence avait déjà servi | `result`, celui de la première fois |
| `pending_confirmation` | un agent a déposé une action en attente | `pending_action_id` |
| `dry_run` | simulation, rien n’est écrit | — |

La forme de quelques sorties est figée par des instantanés (`client_create_json_output_matches_the_documented_shape`, `empty_pipeline_json_output_matches_the_documented_shape`). Le code est dans `crates/griffe-cli/src/output.rs`.

### Les codes de sortie

Un code par famille d’erreur, pour qu’un script réagisse sans lire le message (`crates/griffe-cli/src/error.rs`) :

<!-- garde codes -->
| Code | Erreur | Sens |
|---|---|---|
| 0 | — | succès, y compris une action mise en attente ou une simulation |
| 1 | `Unexpected` | erreur inattendue |
| 2 | `Locked` | coffre verrouillé |
| 3 | `Store` | erreur de coffre |
| 4 | `Domain` | refus métier |
| 5 | `PendingAction` | action en attente introuvable ou déjà résolue |
| 6 | `UnknownConfirmableCommand`, `InvalidLinesJson` | confirmation d’un type inconnu, ou JSON invalide pour `--lines` |
| 7 | `NoVault` | aucun coffre à ce chemin |
| 8 | `VaultBusy` | coffre occupé par un autre processus |
| 9 | `Conflict` | révision périmée |

Une erreur d’analyse des arguments est rendue par `clap`, avec son propre code : 2 pour un usage invalide, le même code que le coffre verrouillé.

## Le serveur MCP

Le serveur expose 181 outils, regroupés par fichier dans `crates/griffe-mcp/src/tools/`. Un outil qui écrit accepte `dry_run`. La liste annotée (lecture seule ou non) est figée par l’instantané `crates/griffe-mcp/tests/snapshots/mcp_integration__lists_every_domain_tool_with_correct_annotations.snap`.

<!-- garde outils-mcp -->
```text
invoice.emit invoice.import invoice.credit_note invoice.write_off invoice.retract_write_off invoice.render invoice.verify_chain invoice.aged_balance payment.record bank.import bank.delete bank.reconcile payment.list payment.void bank.list bank.settle bank.unsettle bank.unreconcile
boite.list boite.relever boite.classer boite.adresse boite.relance boite.repondre
clients.create clients.show clients.list clients.references clients.update clients.archive clients.unarchive clients.delete clients.contacts.create clients.contacts.list clients.contacts.update clients.contacts.delete
company.show company.set_profile
day.mast day.gestures day.month
expense.record expense.list expense.show expense.reconcile expense.update expense.attach_receipt expense.delete
fec.export fec.check
fiscal.opening_balance fiscal.set_opening_balance fiscal.import_opening_balance fiscal.delete_opening_balance fiscal.calendar fiscal.years fiscal.close_year fiscal.deadlines fiscal.year_show fiscal.amend_year fiscal.approve_year fiscal.delete_year fiscal.checklist fiscal.balance_sheet fiscal.render_year fiscal.assets fiscal.add_asset fiscal.delete_asset
follow_up.queue follow_up.board follow_up.phrases follow_up.add_moment follow_up.drop_moment follow_up.move_moment follow_up.set_gap follow_up.rewrite_phrase follow_up.genres follow_up.add_genre follow_up.drop_genre follow_up.rewrite_genre follow_up.set_genre follow_up.keep_words follow_up.show follow_up.set_sender follow_up.prepare follow_up.mark_sent follow_up.skip follow_up.snooze follow_up.schedule follow_up.retract
forecast.show
mail.show mail.arm mail.save_letterface mail.save_signature mail.trial mail.images mail.rythme mail.adresses mail.automatic
mission.create mission.show mission.list mission.references mission.schedule mission.update mission.close mission.reopen mission.archive mission.unarchive mission.delete mission.log_time mission.time.list mission.time.update mission.time.delete mission.rate mission.capacity
papers.list papers.show papers.add papers.purge papers.checklist papers.export
pending.list audit.verify_chain
people.list people.show people.save_work people.work_kinds people.work_kind_dossiers people.create_work_kind people.rename_work_kind people.delete_work_kind people.set_work_kinds
prospect.create prospect.show prospect.list prospect.references prospect.update prospect.archive prospect.unarchive prospect.delete prospect.advance prospect.win prospect.reopen prospect.lose prospect.log_interaction prospect.interactions.list prospect.interactions.update prospect.interactions.delete prospect.late prospect.orphans prospect.pipeline
quote.create quote.list quote.show quote.revise quote.send quote.decline quote.accept
setup.status setup.declare_new_company
society.show society.pay society.current_account society.duty society.duties society.closing society.statement society.identity society.mark_duty_filed society.retract_duty_filed society.vat_credit society.set_vat_credit society.delete_vat_credit society.request_vat_refund society.retract_vat_refund society.record_vat_reversal society.retract_vat_reversal society.liquidate_ca3 society.record_payroll
```

### Les ressources

Une ressource est une lecture : elle coûte moins qu’un outil de liste et ne laisse pas de trace au journal d’audit (`crates/griffe-mcp/src/resources.rs`). Les adresses fixes, puis les gabarits :

<!-- garde ressources -->
```text
griffe://clients
griffe://opportunities
griffe://missions
griffe://quotes
griffe://expenses
griffe://fiscal-years
griffe://company
griffe://opening-balance
griffe://closing-glossary
griffe://assets
griffe://follow-ups
griffe://day
griffe://people
griffe://society
griffe://society/current-account
griffe://vat-carry-in
griffe://papers
griffe://clients/{reference}
griffe://opportunities/{reference}
griffe://missions/{reference}
griffe://quotes/{reference}
griffe://expenses/{reference}
griffe://balance-sheet/{period}
griffe://closing-checklist/{period}
griffe://day/month/{month}
griffe://people/{reference}
griffe://society/duties/{kind}
griffe://papers/{period}
griffe://people/{reference}/travaux
```

## La fenêtre

La fenêtre sert les pages de `griffe-web` à la vue intégrée, sans port. Le routeur est `router` dans `crates/griffe-web/src/lib.rs`. Les familles de routes, par premier segment :

<!-- garde routes -->
```text
/ /affaires /aide /assets /audit /banque /boite /clients /cloture /console /contacts /depenses /devis /dossiers /facturation /gens /interactions /jour /lexique /lock /missions /payments /premiers-pas /prospection /relances /session /setup /societe /time-entries /unlock /view
```

`/affaires`, `/dossiers` et `/gens` montent les mêmes routes. `/assets` sert les fichiers statiques de l’interface (feuilles de style, scripts, polices), pas les immobilisations, qui vivent sous `/depenses`. `/view/…` rend les vues que la page charge par htmx.
