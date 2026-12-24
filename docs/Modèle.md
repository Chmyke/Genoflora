# Le modèle

Comment la plante pousse depuis la refonte du 2026-12-24. Un seul moteur, `crates/geno_plant` ; la
vue `crates/geno_view` lit les cellules et ne les modifie jamais. Aucune règle ne décrit une forme.

## Un pas de la vie de la plante

| Ordre | Fichier | Ce qui se passe |
|---|---|---|
| 1 | `light.rs` | Un ciel couvert (sept directions) éclaire la peau ; le sol et la plante elle-même l'arrêtent. Tous les quatre pas. |
| 2 | `signals.rs` | Chaque cellule fabrique, perd et passe huit signaux à celles qu'elle touche. |
| 3 | `fate.rs` | Chaque cellule lit ce qu'elle porte et ce que ses voisines lui montrent, puis mûrit, fonde un organe, grandit ou se divise. |
| 4 | `mechanics.rs`, `solve.rs` | Les parois ont grandi : tout le tissu prend la forme où elles tirent le moins. |
| 5 | `plant.rs` | Le sucre fait par la peau éclairée et celui que la croissance a coûté sont comptés. |

`tissue.rs` tient les cellules et leurs divisions, `embryo.rs` pose l'embryon de la graine,
`genome.rs` donne les gènes avec leur explication (un gène se change sur la ligne de commande,
`nom=valeur`), `measure.rs` mesure la plante après coup : aucune règle ne le lit.

## Le tissu

- Une cellule est **collée** à ses voisines. Elle n'en change que par une division, jamais en
  glissant. Chaque paroi est connue des deux cellules, chacune dans son propre repère.
- La croissance allonge les parois. L'équilibre est cherché d'un coup pour toute la plante
  (gradient conjugué, aidé par des blocs rigides de cellules) : ce qui se passe à un bout arrive à
  l'autre dans le même pas. Le tissu ne va jamais vers un état plus tendu.
- Les parois jeunes **cèdent** : elles prennent une part de la forme imposée, puis se figent avec l'âge.
- La peau est une feuille close, tendue, qui se divise dans son plan et résiste à la courbure.
- Une cellule gonfle là où aucune voisine ne la tient : sans cela, la racine se creuse.

## Ce que sentent et font les cellules

| Dans le modèle | Cause réelle | Source |
|---|---|---|
| `centre` se tient lui-même et appelle `restraint`, qui le retient et voyage plus loin | WUS et CLV3 | [Yadav 2011](https://pmc.ncbi.nlm.nih.gov/articles/PMC3197201) |
| `crown`, fait par la peau jeune, soulage le centre : il reste au sommet | Cytokinine activée dans l'épiderme (LOG4) | [Chickarmane 2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3309735) |
| `stem` sort du centre et garde jeunes les cellules qu'il atteint | WUS mobile (tige), PLETHORA (racine) | idem, et souvenir |
| La peau pompe l'auxine vers la voisine qui y répond le plus | PIN1 | [Jönsson 2006](https://www.pnas.org/doi/10.1073/pnas.0510457103), non vérifié |
| Dans le noir, ces pompes s'arrêtent : sous terre, la pointe ne fonde aucune feuille | PIN1 quitte la membrane à l'obscurité, la pointe cesse de faire des feuilles | [Yoshida 2011](https://pmc.ncbi.nlm.nih.gov/articles/PMC3134086), résumé lu |
| Le centre est sourd à l'auxine, seul un anneau mince l'entend | MONOPTEROS muet au centre | souvenir |
| Là où l'auxine culmine, la peau fonde un organe, qui la draine ensuite vers l'intérieur | Ébauche de feuille et sa première nervure | souvenir |
| Deux faces par organe, réglées par le côté qui regarde la pointe | HD-ZIPIII et KANADI | souvenir |
| Le pied d'un organe garde ses cellules jeunes et la lame étroite | Pétiole, maturation de la pointe vers la base | souvenir |
| Grains lourds dans les cellules qui s'allongent : l'auxine descend, la tige se redresse, la racine plonge | Statolithes | [Friml 2002](https://www.doi.org/10.1038/415806A) |
| Une cellule sent la courbure de son axe et la corrige | Proprioception des tiges | souvenir |
| À l'obscurité la tige s'allonge plus et mûrit moins vite | Étiolement (PIF) | [Gendreau 1997](https://pmc.ncbi.nlm.nih.gov/articles/PMC158305) |
| Une cellule écrasée ne grandit plus, une cellule sous pression étire ses parois | Lockhart | souvenir |

« Souvenir » : cause connue, source pas rouverte. « Non vérifié » : lien repris d'un ancien document.

## Ce que le modèle ne sait pas encore faire

- Refaire une pointe : ni branche, ni racine latérale, ni fleur, ni graine.
- Faire circuler : le sucre est un pot commun, il n'y a ni vaisseaux, ni nervures, ni eau.
- Peser : la gravité n'est qu'un signal, la plante ne plie pas sous son poids.
- Changer de lumière : ciel couvert immobile, ni jour ni nuit, ni saison.
- Mourir et muter.

## Leçons payées cher

- **Une seule cellule mal tenue peut arrêter toute la plante.** L'équilibre n'accepte un pas que si
  la tension totale baisse. Un déplacement bridé à la main sur trente cellules la faisait monter, et
  43 000 autres ne bougeaient plus. On ne corrige jamais après coup le résultat du solveur.
- **Un creux dans le tissu vient des règles, pas du réglage.** Éloigner une cellule du bord d'un trou
  l'agrandit. Il a fallu que la cellule gonfle vers le vide.
- **Une feuille doit grandir plus vite que la pointe qui la porte.** Sinon la pointe l'avale et elle
  reste une crête sur la tige. C'est la cause mesurée des feuilles épaisses.
- **Vérifier l'état de départ, pas seulement l'arrivée.** Pendant une journée, les cotylédons
  dépassaient du sol dès le premier pas : la graine ne levait pas, elle était déjà levée. Un test le
  garde maintenant.
- **Regarder une coupe avant de régler.** Les chiffres d'ensemble étaient bons quand la racine était
  creuse.
