# Banc de surface de la pointe

Décidé le 2026-12-09 (Feuille de route, « Décidé ») : les taches d'auxine de la pointe se mettent
au point sur la peau seule, avant la plante entière, en partant de Smith 2006, avec trois essais au
plus par lot.

## Ce que dit Smith 2006 (lu le 2026-12-09, texte complet)

- La peau (L1) est un conduit isolé : seule elle porte le motif, les couches du dedans ne comptent
  qu'aux ébauches.
- Cœur du modèle, en causes locales : l'auxine fait monter le nombre de pompes d'une cellule ; une
  cellule répartit ses pompes vers ses voisines selon une loi exponentielle de leur auxine (la
  partie la plus critique, selon l'analyse de sensibilité des auteurs) ; le flux d'une cellule à
  l'autre sature avec l'auxine de celle qui reçoit (forme choisie sans donnée, « pour mieux régler
  l'espacement »). Sur un anneau et sur une surface, ce cœur donne des pics à peu près également
  espacés et stables.
- Pour des pics qui se renouvellent (spirale), les auteurs n'y arrivent pas avec ce cœur seul et
  ajoutent ce que le projet refuse comme béquille : zones dessinées d'avance (pas d'auxine au
  centre), ébauche déclarée au-dessus d'un seuil, dont le rayon grandit selon une fonction fixée,
  pompes forcées vers son centre, dose plafonnée. Le palier 2 devra remplacer chacune par une cause
  locale.

## Le banc (palier 1, dôme figé)

`cargo run --release -p geno_sim --example surface_bench -- <pas> <relevé> <rayon> <hauteur>
[gap=] [réglage=valeur]` : une seule couche de cellules de peau posée sur un dôme et un court
cylindre, en l'air, sans croissance, sans force, sans division, sans gravité ni relais ; auxine
faite partout pareil, puis déplacée par les vraies règles du juge. Neuf secondes pour 6000 pas.

Mesure (`checks::spots`, `spacing`, `held`, avec leur test) : une tache est une cellule plus riche
que toutes ses voisines et que deux fois la moyenne ; sa plage, les cellules reliées qui tiennent
au moins la moitié de son auxine. La bande du bas (quatre rayons) est hors mesure : le bord ouvert
y accumule l'auxine.

Critère du palier 1 (choisi par Claude, à revoir) : sur les deux derniers relevés, au moins trois
taches, des plages de trois cellules ou plus en moyenne, un espacement régulier (écart relatif du
plus proche voisin ≤ 0,3), et 80 % des taches tenues d'un relevé à l'autre.

## Essais (2026-12-09), limite de trois atteinte

Dôme de rayon 12, cylindre de 8, 6000 pas, graines 1 à 4.

| Essai | Résultat | Verdict |
|---|---|---|
| 1. Règles de la référence, puis diffusion et pompes réglées sans règle neuve | taches d'une à deux cellules, à deux cellules l'une de l'autre, tenues ; plus de diffusion élargit les plages mais les laisse irrégulières ; au-delà de 0,1 de diffusion le calcul diverge | non adopté |
| 2. Pompes réparties de façon exponentielle (`pin_steep`) | critère atteint sur la graine 1 seulement (`pin_steep=3`), pas sur les graines 2 à 4 ni sur un dôme plus grand | non adopté |
| 3. Flux qui sature avec l'auxine de la cellule qui reçoit (`pin_sat`), seul ou avec l'essai 2 | critère atteint une fois sur vingt | non adopté |

Ce qui a été trouvé en cherchant pourquoi l'espacement ne bougeait pas : quelle que soit la règle,
les taches retombent sur les mêmes cellules (50 à 75 % aux mêmes profondeurs, contre environ 10 %
par hasard). La feuille, faite de cellules jetées avec un écart minimal de 1,8 rayon, n'avait que 3
voisines par cellule (environ 6 dans un épiderme), et les taches étaient les cellules à 2 voisines :
des culs-de-sac où l'auxine pompée s'accumule. Le banc était en défaut, pas seulement les règles.

Banc corrigé (écart de 1,3 rayon, 5,9 voisines par cellule), mêmes réglages, sans règle neuve :

| Réglage | Taches | Plage moyenne | Espacement (écart relatif) | Tenues |
|---|---|---|---|---|
| référence | 15 à 21 | 13 à 25 cellules | 4,0 à 5,3 (0,27 à 0,44) | 0,47 à 0,76 |
| `diffusion=0.1` | 9 à 16 | 56 à 140 | 4,4 à 5,7 (0,15 à 0,81) | 0,31 à 0,78 |
| `pin_steep=3` | 3 à 14 | 5 à 10 | 4,0 à 9,8 (0,33 à 0,78) | 0,60 à 0,83 |
| `pin_steep=10` | 10 à 13 | 5 à 11 | 5,0 à 5,7 (0,44 à 0,57) | 0,69 à 1,00 |
| `pin_sat=0.5` | 9 à 21 | 22 à 40 | 4,2 à 7,6 (0,38 à 0,56) | 0,27 à 0,76 |

Lecture : sur un vrai tissu, la référence ne fait plus des taches d'une cellule mais des plages de
13 à 25 cellules, qui se déplacent (dans le réel aussi les taches voyagent dans le tissu,
Galvan-Ampudia 2020) ; aucun réglage ne les rend régulières. La mesure par maxima locaux compte
plusieurs maxima dans une même plage large (espacement de 4 à 5 rayons pour des plages de 13
cellules) : elle doit compter des plages, pas des maxima, avant tout nouvel essai.

`pin_steep` et `pin_sat` restent dans le juge, éteints, réservés au juge (le moteur GPU refuse un
génome qui les allume) ; sursis d'un lot décidé par Mickaël.

## Mesurer avant d'essayer (2026-12-09, choix A1 de Mickaël)

Aucune règle neuve dans ce lot : deux mesures.

1. La peau de la plante, sonde `report` (ligne « skin neighbours », mesure `checks::skin_ties` avec
   son test), carte de 32768, pas 20000, à moins de 30 du sommet :

   | Graine | Peau lue par la géométrie (`rules::skin`) | Peau lue par l'identité (`Cell::skin` > 0,5) |
   |---|---|---|
   | 1 | 148 cellules, 0,32 voisine de peau chacune | 532 cellules, 2,46 voisines, 52 % à 2 ou moins |
   | 2 | 135, 0,36 | 594, 2,61, 47 % à 2 ou moins |
   | 3 | 146, 0,29 | non relevé |
   | 1 couchée | 143, 0,28 | non relevé |

   La peau de la plante n'est pas une feuille : 2,5 voisines de peau par cellule, contre environ 6
   dans un épiderme et 5,9 sur le banc corrigé. C'est l'ordre du banc défectueux (3 voisines), qui
   donnait des taches d'une cellule. La lecture géométrique, qui sert à `checks::peaks`, ne garde
   que des cellules isolées (0,3 voisine) : les « taches d'une cellule » du 2026-12-02 étaient en
   partie un effet de cette mesure.

2. Le banc mesuré en plages (`checks::patches`, avec son test : cellules voisines au-dessus de deux
   fois la moyenne, une plage large comptée une fois), feuille corrigée (5,9 voisines), quatre
   graines, 6000 pas :

   | Réglage | Plages | Taille moyenne | Espacement (écart relatif) | Tenues | Critère |
   |---|---|---|---|---|---|
   | référence | 5 à 10 | 9 à 21 | 7,5 à 12,2 (0,08 à 0,27) | 0,45 à 0,71 | 0 sur 4 |
   | `pin_steep=3` | 2 à 6 | 15 à 20 | 11 à 20 (0 à 0,18) | 0,50 à 1,00 | 1 sur 4 |
   | `pin_steep=5` | 4 à 8 | 9 à 17 | 8,4 à 11,9 (0,02 à 0,42) | 0,20 à 1,00 | 0 sur 4 |
   | `pin_steep=10` | 7 à 9 | 9 à 13 | 8,7 à 9,6 (0,10 à 0,20) | 0,80 à 1,00 | 4 sur 4 |
   | `pin_steep=20` | 9 à 11 | 8 à 9 | 8,1 à 9,9 (0,11 à 0,17) | 0,80 à 1,00 | 4 sur 4 |
   | `pin_sat=0.5` | 6 à 9 | 11 à 19 | 8,1 à 11,7 (0,28 à 0,41) | 0,50 à 1,00 | 1 sur 4 |
   | `pin_sat=2 pin_steep=3` | 3 à 5 | 20 à 36 | 8,3 à 14,3 (0,10 à 0,67) | 0,33 à 0,60 | 0 sur 4 |

Lecture : sur une vraie feuille, les règles de la référence font déjà des plages régulières, mais
qui ne tiennent pas en place. Les pompes réparties de façon exponentielle (`pin_steep` de 10 ou
plus, sous un seuil entre 5 et 10) les tiennent : le palier 1 est vert sur huit graines sur huit.
C'est l'élément que Smith 2006 dit critique. La saturation (`pin_sat`) n'apporte rien.

## La peau tirée vers le sommet (2026-12-13)

Les cellules du banc portent un axe, bout racine vers le bas. Avec `skin_axis` (pompes de la peau
tirées vers le sommet, 0,3 ou 1, avec ou sans `pin_steep=10`), toute l'auxine se ramasse en une
plage au sommet (1 à 2 plages au lieu de 7 à 9). Réfuté comme cause des pics de l'anneau ; détail
dans la Feuille de route, « Pics sur l'anneau de la pointe ».
