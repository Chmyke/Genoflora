# Embryon de la graine (design, 2026-12-13)

## Intention

Après deux semaines de lots sur l'auxine et les organes, la plante reste un cylindre trapu
(hauteur sur largeur environ 3), enfoui aux trois quarts. Une vraie plantule est un fil. Mickaël
a choisi (registre `docs/Choix du projet.md`, « La graine porte un embryon déjà organisé ») de
partir, comme une vraie graine, d'un embryon déjà formé par la mère : radicule, hypocotyle, deux
cotylédons, une pointe de tige, une pointe de racine, et un brin de vaisseau au cœur.

Succès : lancée, la plante ressemble à un timelapse de germination. La radicule descend,
l'hypocotyle file vers le haut, les cotylédons sont portés au-dessus du sol, et la pointe de tige
reste prête à faire des feuilles. Cela se juge par une mesure de silhouette chiffrée (plus bas),
jamais à l'œil seul.

## Buts, non-buts, anti-buts

- Buts : un embryon décrit par parties dans le génome ; une mesure de silhouette ; la cause
  manquante de l'allongement des cellules mûres (cellules 10 à 100 fois plus longues que larges,
  sans division), traitée dans le même chantier.
- Non-buts : l'embryogenèse (l'embryon qui pousse lui-même depuis un zygote) reste le but
  lointain de « Après les graines » ; les feuilles vraies et le choix feuille ou branche
  (prototype `bud_leaves`, non commité) attendent ; aucune espèce réelle n'est reproduite.
- Anti-buts : un crochet, une ouverture des cotylédons ou un tropisme codé comme comportement
  (ils doivent émerger ou manquer) ; des tailles d'embryon recopiées d'Arabidopsis (règle du
  projet : aucun chiffre observé n'entre dans le génome de départ, il sert seulement à mesurer
  après coup) ; une béquille d'allongement (un signal à qui l'on donne un rôle qu'il n'a pas).

## Contraintes

- Le juge (`geno_sim`) fabrique l'embryon ; le moteur GPU le reçoit déjà tout fait par
  `GpuSim::new(&p, &cells, …)`, aucun shader n'a à apprendre la pose. Les règles neuves
  d'allongement, elles, sont recopiées dans les shaders et comparées au juge
  (`tests/against_judge.rs`).
- Déterminisme : le bruit de pose vient de la graine numérique (`p.seed`, `hash`).
- La graine boule actuelle (`Cells::seed`) reste, comme témoin : les tests qui vérifient que les
  brins de vaisseau naissent d'eux-mêmes et l'ancien génome `checks::bare()` continuent de
  tourner sur elle.
- La capacité de la carte change la plante (Feuille de route, « Les ébauches ») : mesures et films
  à la même capacité (131 072).

## Approches considérées

Pour l'embryon (choix de Mickaël, 2026-12-13) :

| Approche | Retenue | Pourquoi |
|---|---|---|
| Décrit par parties, posé par le code | oui (A1) | lisible, modifiable sans toucher aux règles, dans le génome |
| Écrit cellule par cellule | non | rigide, et pousse à recopier une espèce |
| Poussé dans la graine (embryogenèse) | non, plus tard | un projet entier, même risque d'enlisement |

Pour la pose des cellules (choix de Mickaël) :

| Approche | Retenue | Pourquoi |
|---|---|---|
| Volumes simples + léger bruit + détente sans croissance | oui (A1) | tailles exactes, déterministe |
| Une cellule poussée dans un moule, identités ensuite | non | tissu naturel mais tailles mal tenues, chaotique |
| Liste de cellules préparée par un outil à part | non | un format et un outil de plus, hors du génome |

Autres décisions de Mickaël : parties « axe, cotylédons et brin » (A3) ; allongement dans le
même chantier (A1) ; description dans le génome (A1), donc ouverte à l'évolution prévue.

## Ce qui est décidé

### L'embryon dans le génome

- Des réglages `embryo_*` dans `Params`, accessibles par le setter par nom comme les autres
  (sondes, essais) : présence de l'embryon (0 : graine boule), puis pour chaque partie sa taille
  en cellules (longueur, rayon) : radicule, hypocotyle, cotylédons (longueur, largeur, épaisseur,
  angle d'écart avec l'axe), pointes ; rayon du brin.
- Les valeurs par défaut sont choisies pour la carte et pour la mécanique du modèle (place,
  nombre de cellules de départ), jamais recopiées d'une espèce.
- Un module neuf `geno_sim::embryo` (pur) : `Cells::embryo(p, capacity)` rend l'état de départ.

### Ce que chaque cellule reçoit, par région

Seuls des états qui existent déjà dans `Cell` :

| Région | Peau | Méristème | Jeunesse | Vaisseau | Sucre | Pompes, axe |
|---|---|---|---|---|---|---|
| Couche externe de toutes les parties | 1 | selon la partie | selon la partie | 0 | selon la partie | comme la partie |
| Pointe de tige, pointe de racine | selon la couche | 1 | 1 | 0 | faible | axe de l'embryon, pompes vers la racine |
| Hypocotyle, radicule (hors pointes) | selon la couche | 0 | basse (cellules déjà sorties du méristème, prêtes à s'allonger) | 0 | faible | axe de l'embryon, pompes vers la racine |
| Brin central (procambium), jusque dans les cotylédons | 0 | 0 | basse | 1 | faible | le long du brin, vers la racine |
| Cotylédons | selon la couche | 0 | basse | 0 sauf le brin | la réserve de la graine (`seed_reserve`) y loge | vers la base du cotylédon puis le brin |

Hormones de départ : celles de la graine boule (auxine de départ, rien d'autre) ; le relais et la
retenue de la pointe se font par les règles, depuis l'identité de méristème.

### La pose

Cellules posées dans des volumes simples (cylindre pour l'axe, ellipsoïdes aplatis pour les
cotylédons, calottes pour les pointes) sur un empilement régulier, chaque position décalée d'un
léger bruit tiré de la graine. Puis quelques pas de détente mécanique, sans croissance, sans
division et sans hormones (comme `bench::still_plant`), jusqu'à ce que le recouvrement le plus fort
(`checks::worst_overlap`) passe sous un seuil. L'embryon est posé selon `seed_tilt`, comme la
graine boule.

### La mesure de silhouette

`checks::silhouette` : longueur et largeur de l'hypocotyle, part de la plante au-dessus du sol,
hauteur des cotylédons au-dessus du sol, longueur et largeur de la racine, rapport longueur sur
largeur des cellules mûres (médiane et 9e décile). Sortie dans la sonde `report` et sur les
planches. Les rapports d'une vraie plantule servent à lire le résultat, jamais de cible codée.

### L'allongement, cause à chercher

Constat lu dans le code : une seule longueur, `max_half_length` (2,25 rayons), sert à la fois de
seuil où une cellule jeune se divise et de longueur au-delà de laquelle aucune cellule ne
s'allonge (`room` dans `rules.rs`). Une cellule mûre, qui ne se divise plus, est donc plafonnée
comme une cellule jeune. Dans le réel, une cellule sortie du méristème cesse de se diviser et
s'allonge par l'eau qu'elle prend, tant que sa paroi est souple, jusqu'à ce que sa paroi se
rigidifie en mûrissant.

Le lot cherche la vraie cause avec la méthode du projet : une source lue, une règle locale, trois
essais au plus puis arrêt et blocage présenté à Mickaël. Pistes à lire : paroi qui se rigidifie en
mûrissant, allongement à l'obscurité (`dark_stretch`, éteint depuis que l'auxine ne dépend plus de
la lumière), coût en sucre de l'eau prise.

### Critère et périmètre de l'allongement (Mickaël, 2026-12-13)

- Un essai réussit quand, sur quatre graines, l'hypocotyle est au moins 10 fois plus long que
  large et les cotylédons sont sortis du sol. C'est un seuil de lecture de la mesure, jamais une
  valeur dans une règle.
- Permis dans ce chantier : un état neuf dans `Cell` si la cause l'exige (par exemple une paroi
  qui durcit en mûrissant), avec son tampon sur la carte. Hors chantier : refaire la recherche des
  voisines ; si les cellules longues la cassent, arrêt et blocage présenté à Mickaël.
- La règle retenue reste éteinte par défaut jusqu'à la décision d'adoption de Mickaël, comme les
  autres.

### Choix de Claude, pour avancer (à réviser si besoin)

- Génome des lots 1 à 3 : la plantule de banc (celle des derniers lots, où l'identité de
  méristème et l'axe propre des cellules sont lus), avec et sans embryon.
- Reconnaître les parties : une étiquette d'origine (radicule, hypocotyle, cotylédon, pointe de
  tige, pointe de racine), posée par l'embryon, transmise aux filles à la division, lue par aucune
  règle, seulement par les mesures et la vue. Raison : une définition géométrique est fragile sur
  une plante tordue ou couchée, et ses seuils feraient le verdict. Sur la graine boule (pas
  d'étiquette), la silhouette se réduit à la plante entière : hauteur et largeur au-dessus et
  au-dessous du sol. Coût : un tampon de plus sur la carte.
- Position : l'embryon entièrement sous le sol, sa cellule la plus haute à `embryo_depth`
  diamètres sous la surface, quelle que soit sa pose : sinon les cotylédons partiraient déjà
  dehors et la mesure ne prouverait rien. (Prévu d'abord : la jonction sur l'origine ; incompatible
  avec un embryon enterré dès qu'il est plus long que la surface n'est haute, corrigé au lot 1.)
- Base : le chantier part de `main` dans son propre worktree, sans le prototype `bud_leaves` non
  commité, qui reste dans le dossier principal en attendant ta décision.

## Ordre des lots

1. Embryon posé : `embryo_*`, `geno_sim::embryo`, tests chiffrés (parties aux tailles demandées,
   identités par région, recouvrement sous le seuil, mêmes bits deux fois, carte contre juge sur
   horizon court depuis l'embryon), planche et GIF de ce que les règles actuelles en font.
2. Mesure de silhouette, sur la graine boule et sur l'embryon.
3. Allongement : cause manquante, trois essais au plus, jugés sur la silhouette.
4. Adoption de l'embryon dans la plantule de banc, sur décision de Mickaël.

## Laissé au constructeur

- Les valeurs par défaut des tailles, sous les contraintes ci-dessus.
- L'empilement exact et le seuil de détente.
- Où loge l'option dans le moteur de vue (`geno_view` crée aujourd'hui `Cells::seed`).
- Les noms des tests.

## Risques connus

- Des cellules 10 à 100 fois plus longues que larges : la recherche des voisines repose sur une
  grille liée à `r_div` et sur `bound(shape)` ; une cellule très longue peut manquer des voisines
  ou rendre la grille lente, sur le juge comme sur la carte. À mesurer au lot 3.
- L'équilibre des réglages actuels a été trouvé sur la graine boule : l'embryon peut le défaire
  (pointe perdue, racine qui ne part pas). Le lot 1 le dit sans corriger.
- Le brin posé enlève à la canalisation la preuve qu'elle crée le brin : la preuve reste sur la
  graine boule.
