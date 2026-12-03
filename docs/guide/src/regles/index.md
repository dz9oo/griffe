# Lire une règle

Une règle métier dit ce que Griffe fait d’un fait : quand une échéance est un retard, comment une TVA s’arrondit, pourquoi une facture ne se modifie plus. Le code l’applique, les tests la prouvent. Ces chapitres la disent en français, avec sa source et l’endroit où elle vit, pour qu’on n’ait pas à la retrouver en lisant le code.

Ils ne recopient pas les calculs : le détail reste dans le commentaire du code et dans le test, comme le veut [`docs/legal.md`](https://github.com/dz9oo/griffe/blob/master/docs/legal.md). Ils ne remplacent pas un avis fiscal. Griffe calcule et rappelle ; rien n’est télétransmis.

## Le gabarit

Chaque règle est une fiche, toujours dans le même ordre :

```text
### R-XXX-NN — L’énoncé, en une phrase

- Énoncé : ce que fait Griffe.
- Conditions et exceptions : quand la règle s’applique, et quand elle ne s’applique pas.
- Source : l’article ou la doctrine citée dans le code, ou « choix produit ».
- Code : un fichier, puis les fonctions, types ou constantes qui appliquent la règle.
- Tests : un fichier, puis les tests qui la prouvent.
- Limite connue : ce que la règle ne couvre pas.
- Relu : la date et le commit de la dernière relecture.
```

- **L’identifiant** `R-XXX-NN` ne change pas quand la fiche est réécrite. Le préfixe dit le chapitre : `ECH` échéances, `TVA`, `IS` impôt et clôture, `FAC` factures, `BQ` banque et dépenses, `PRV` prévisionnel, `REL` relances, `COF` coffre et couche applicative, `COU` courrier.
- **Le code renvoie à la fiche.** Une fonction pivot porte l’identifiant dans son commentaire `///`. Depuis le code, on retrouve la fiche ; depuis la fiche, on retrouve le code.
- **« Choix produit »** veut dire que la règle n’applique pas un texte : c’est une décision de Griffe. **« Non citée dans le code »** veut dire qu’un texte existe probablement, mais que le code ne le nomme pas : la fiche ne l’invente pas.
- Un test du dépôt vérifie que chaque fichier, fonction et test cité existe, et que chaque identifiant cité dans le code a sa fiche.

## Changer une règle

Une règle fiscale ne se change pas sur la culture générale. La source primaire, le montant attendu écrit à la main dans le test, la revue `@dz9oo` : la procédure est dans `docs/legal.md`. La fiche change dans la même PR que le code, et sa ligne « Relu » aussi.

## Les fiches

| Chapitre | Fiches |
|---|---|
| [Échéances d’État](echeances.md) | `R-ECH-01` à `R-ECH-07` |
| [TVA](tva.md) | `R-TVA-01` à `R-TVA-07` |
| [Impôt sur les sociétés et clôture](is-cloture.md) | `R-IS-01` à `R-IS-06` |
| [Factures](factures.md) | `R-FAC-01` à `R-FAC-05` |
| [Banque, dépenses, prévisionnel](banque-depenses.md) | `R-BQ-01` à `R-BQ-04`, `R-PRV-01` |
| [Relances](relances.md) | `R-REL-01` à `R-REL-03` |
| [Coffre et couche applicative](coffre.md) | `R-COF-01` à `R-COF-06` |
| [Courrier](courrier.md) | `R-COU-01` à `R-COU-03` |
