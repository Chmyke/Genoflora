# Mitose par plaque

Conception validée le 2026-12-09 (choix A1, échelle visible, géométrie B1). Reste à planifier.

## Intention

Aujourd'hui une cellule prête est remplacée en un pas par deux ellipsoïdes de demi-longueur posés
bout à bout (`rules::divide`, `divide.wgsl`). La silhouette passe d'un ovale à deux œufs pincés au
milieu : un « pop ». Mickaël veut une division progressive, subtile et réaliste.

Une cellule végétale ne s'étrangle pas (sa paroi est rigide). Le plan de division est marqué avant
la mitose (bande préprophasique), puis une plaque cellulaire naît au centre et grandit vers le bord
(phragmoplaste) jusqu'à toucher l'ancienne paroi. La silhouette de la mère ne bouge pas ; les deux
filles sont les deux moitiés exactes de la mère, séparées par une paroi plate.

## Buts

- Plus aucun saut de silhouette ni de volume à la division.
- La cloison se voit avancer quand on suit une cellule (zoom, coupe) et reste fondue à l'échelle de
  la plante.
- La durée de la phase émerge d'une cause locale (vitesse d'avancée de la plaque), pas d'un nombre
  de pas imposé : une cellule large met plus longtemps.

## Non-buts

- Pas de noyau, de chromosomes ni de phases de mitose avant la plaque.
- Pas encore de cellules entièrement à facettes (une face par voisin) : seulement la face née de la
  division.

## Anti-buts (échec même si ça marche)

- Un étranglement animal, ou un lissage propre à la vue : la vue montrerait autre chose que la
  simulation.
- Une durée ou une proportion tirée de la nature écrite dans une règle.
- Une forme de plante changée sans que la mesure l'explique.

## Approches considérées

| Option | Pertinence | Simplicité | Pérennité | Risque | Décision |
|---|---|---|---|---|---|
| A1 Plaque qui traverse la cellule | fidèle aux plantes | moyenne | haute | moyen | **retenue** |
| A2 Étranglement progressif | animal, faux ici | bonne | moyenne | contraire à « pas de béquille » | écartée |
| A3 Lissage au rendu seul | cache le saut | très bonne | faible | la vue ment | écartée |

Géométrie des filles au moment où la plaque touche le bord :

| Option | Pertinence | Simplicité | Pérennité | Risque | Décision |
|---|---|---|---|---|---|
| B1 Ellipsoïde + face plate, lue par la simulation et la vue | moitiés exactes, aucun saut | lourde | haute : début des facettes | touche la mécanique | **retenue** |
| B2 Filles superposées qui s'écartent | approchée | moyenne | moyenne | exception mécanique entre sœurs | écartée |
| B3 Plaque seule, filles actuelles | partielle, petit pincement final | simple | faible | pop atténué seulement | écartée |

## Conception

### 1. Engagement (bande préprophasique)

Quand une cellule remplit la condition de division actuelle (jeunesse et taille), elle ne se coupe
plus : elle s'engage. Elle fige la normale `d` de son plan, tirée comme aujourd'hui (hasard penché
vers le grand axe, `stretched` + `axis`), et sa plaque part d'un rayon nul. Une cellule engagée ne
se réengage pas. Elle continue de vivre et de grandir comme les autres.

### 2. Avancée de la plaque

À chaque pas le rayon de la plaque croît de `plate_speed` (longueur par pas, nouveau paramètre,
réglé pour que la phase soit visible). La plaque est le disque centré sur la cellule, de normale
`d`. Elle est finie quand son rayon atteint le bord de la cellule dans ce plan (l'extent le plus
grand dans le plan, ou un calcul exact de l'ellipse de coupe : au constructeur).

### 3. Coupe

Quand la plaque touche le bord, la cellule devient deux filles qui sont exactement les deux
moitiés de la mère :

- chaque fille garde l'ellipsoïde de la mère (même `N`, même centre) coupé par le plan, et porte
  la face plate de normale tournée vers sa sœur ;
- la position de chaque fille est le centre de masse de sa moitié (pas un saut de la silhouette :
  seul le point de référence bouge) ;
- volume, réserve, hormones et pompes se partagent comme aujourd'hui (moitié chacune, `pin_plate`).

### 4. Forme tronquée

Une cellule = son ellipsoïde (centre décalé par rapport à sa position) ∩ ses faces plates.
`extent(u)` devient le minimum de la sortie de l'ellipsoïde et de la sortie par chaque face, en
forme close. Tout ce qui lit la forme passe par là : contacts (juge et GPU), liens, choix du plan de
division suivant, taille qui déclenche la division (demi-longueur et volume doivent être ceux de la
forme tronquée, sinon une fille née avec l'ellipsoïde de sa mère serait aussitôt « prête »).

La croissance agit sur l'ellipsoïde comme aujourd'hui ; le rayon `pr[3]` reste celui de la sphère
de même volume que la forme tronquée.

### 5. Vie de la face

Une face est la paroi commune avec un voisin précis (son indice est stocké ; les indices ne bougent
pas sur le GPU). À la naissance, ce voisin est la sœur. La face reste plate tant que les deux cellules
se touchent, et son plan suit le plan médian entre elles. Quand elles s'écartent, la face relâche
vers la surface de l'ellipsoïde (la pression arrondit une paroi libre), sans saut. **Le volume se
conserve pendant ce relâchement** : l'ellipsoïde rétrécit d'autant (mise à l'échelle de `N` pour que
le volume tronqué égale le volume de la cellule) ; la croissance (`grow_even`, `grow_along`) reste la
seule à ajouter du volume (décision de Claude).

Quand une cellule déjà coupée se divise, chaque petite-fille garde la face de sa mère si sa moitié
touche cette face, avec le même voisin (décision de Claude). Deux emplacements de face par
cellule : la face neuve prend un emplacement, la plus ancienne relâche puis libère le sien. Le
nombre de faces encore tendues perdues faute de place se compte, comme `Bonds::dropped`.

### 5 bis. Plan suivant et plaque lente (décisions de Mickaël)

- Le plan de la division suivante se choisit sur la **vraie forme** (ellipsoïde tronqué) : le grand
  axe est celui de la forme coupée, comme le veut la règle d'Errera. `stretched` doit lire la forme
  tronquée, pas seulement `N`.
- Une cellule engagée grandit librement. Si son bord recule plus vite que la plaque n'avance, aucune
  règle neuve : on compte les cellules engagées depuis longtemps et on règle `plate_speed` pour
  que ça n'arrive pas. Si ça arrive quand même, la mesure désigne la cause.

### 6. Rendu

L'imposteur de `cells.wgsl` intersecte le rayon avec l'ellipsoïde décalé puis avec les faces
(rejet du segment hors du demi-espace, face plate dessinée là où le rayon la touche). Pendant la
phase, la plaque se voit par transparence : un rayon qui touche la cellule teste aussi le disque de
la plaque derrière la surface et assombrit la couleur s'il le traverse (une cellule végétale est
translucide au microscope). À la coupe, la plaque devient les deux faces : même image avant et
après.

### 7. GPU

Recopie dans `geno_gpu` : état d'engagement et plaque (normale + rayon), faces (deux plans +
indice de la sœur) dans un nouveau tampon par cellule ; `divide.wgsl` sépare l'engagement (au pas)
de la coupe (quand la plaque est finie). Tout reste déterministe.

## Vérification (rattachée à `check.ps1`)

Juge d'abord, chaque règle avec son test chiffré :

1. Au pas de la coupe, pour un faisceau de directions, la silhouette réunie des deux filles égale
   celle de la mère (écart < 1e-4 du rayon) ; la somme des volumes égale celui de la mère.
2. La plaque avance de `plate_speed` par pas ; une cellule deux fois plus large met deux fois plus
   de pas.
3. Une fille ne se réengage pas au pas de sa naissance (taille mesurée sur la forme tronquée).
4. La face reste plate tant que les sœurs se touchent, relâche sans saut quand elles s'écartent.
5. `extent` tronqué : cas analytiques (demi-sphère, demi-ellipsoïde).
6. `against_judge` : GPU = juge sur horizon court.
7. Hors écran (`geno_view/tests/offscreen.rs`) : sur des images successives autour d'une division,
   la variation de silhouette n'est pas plus grande qu'à un pas de croissance ordinaire.
8. Bilan (`report`) et planche (`--sheet`) avant / après : forme, effectif et masse de la plante,
   écarts expliqués dans la Feuille de route. **Aucun réglage n'est retouché pour retrouver l'ancien
   effectif** (ce serait une béquille). Un test d'émergence qui tombe doit s'expliquer par le
   retard des divisions ; sinon c'est un échec (décision de Mickaël).
9. Compteurs : cellules engagées depuis longtemps, faces tendues perdues faute de place.

## Hors du lot

Le prototype de liens du juge (`bonds.rs`) reste tel quel : il lit `extent`, il doit seulement
continuer de passer ses tests (décision de Claude).

## Laissé au constructeur

- Calcul exact de l'ellipse de coupe ou majorant pour la fin de la plaque.
- Stockage des faces (forme des tampons, alignement GPU).
- Vitesse de relâchement d'une face libre, et règle de choix de l'emplacement à libérer.
- Ordre de livraison (juge complet, puis GPU, puis rendu) et découpage en commits.
