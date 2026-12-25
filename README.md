# Genoflora

*Open-source simulator of plant growth timelapses, emerging from cells that all share one small
genome. Nothing about the plant's shape or motion is coded: it has to emerge.*

![Une graine lève](docs/images/Une%20graine%20l%C3%A8ve.gif)

Un simulateur open source de timelapse de plante. Chaque cellule porte le même petit génome
(quelques gènes et hormones) ; la plante pousse par division, échanges d'hormones, lumière et
gravité. Aucune forme ni aucun mouvement n'est écrit dans le code : ils doivent émerger des règles
locales des cellules.

On regarde, on n'agit pas : pas d'interaction, et un rendu cellulaire où l'on peut zoomer jusqu'aux
cellules.

État : une graine enfouie lève, verdit, ouvre ses cotylédons, descend sa racine et sort des feuilles
minces, étage après étage. Ce sont encore des lanières sans nervure, et la plante ne sait ni se
ramifier ni fleurir.

## Voir

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "tools/Lancer la vue.ps1"
```

## Lire

- `docs/Modèle.md` : comment la plante pousse, règle par règle, avec les causes réelles.
- `docs/contexte/Feuille de route.md` : la vision, l'état, ce qui reste faible, la suite.
- `docs/Choix du projet.md` : les choix, leurs raisons, et comment les annuler.
- `docs/Note de faisabilité.md` : l'idée de départ et l'existant.

## Vérifier

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File check.ps1
```

Licence : MIT.
