# Feuille de route

## Décidé

La vision de Mickaël, gardée mot pour mot par la refonte. Les choix de moyens (moteur, cellules
collées, échelle du moment) sont dans `docs/Choix du projet.md`.

- Langage : Rust, confirmé le 2026-11-24 après comparaison avec C, C++ et assembleur (le langage pèse ≈ ×1 sur la performance ; Rust interdit les erreurs de concurrence). Pas de variante SIMD dans les essais.
- Dépôt GitHub public `Genoflora`, open source (MIT), à vocation scientifique (2026-11-24).
- Finalité (2026-11-24, précisée) : un simulateur de timelapse de plante crédible. La croissance doit
  bouger comme dans les timelapses réels (racines qui explorent, bourgeons qui se forment, tige qui
  tourne, cycle de vie complet), sans reproduire une espèce réelle. Génome simplifié : quelques
  modules inspirés du réel suffisent. La science sert la crédibilité du mouvement, pas l'exactitude.
- Temps (2026-11-24, précisé) : toujours en accéléré, comme un timelapse (une seconde affichée =
  des minutes à des heures de plante). Le temps réel n'a pas d'intérêt. Conséquence : il faut
  plusieurs pas de simulation par image, donc le débit (pas par seconde) compte encore plus ; le
  précalcul puis replay reste un repli naturel.
- Plateforme (2026-11-24) : PC Windows seul, jamais le web. Machine de référence : Ryzen 9 7950X3D
  (16 cœurs), RTX 4080 SUPER.
- Génome (2026-11-24) : un programme qui mute, inspiré de vrais réseaux de gènes. Pas le génome
  entier (Arabidopsis : environ 27 000 gènes) mais ses modules connus : WUS/CLV3 (pointe),
  PIN/auxine (forme, gravitropisme), phytochromes (lumière), gibbérellines/DELLA (allongement),
  CONSTANS/FT (floraison selon la durée du jour).
- Environnement (2026-11-24) : une plante seule, le plus réel possible : lumière, gravité, eau et
  hygrométrie, photosynthèse, cycle jour-nuit, saisons, vent.
- Temps multi-échelle (conséquence) : une division cellulaire prend des heures, une saison des
  mois. Le direct montre les heures ; jours et saisons passent en accéléré, ce qui impose le modèle
  hybride de la note (cellules fines aux pointes, tissu ancien mis à jour plus rarement).
- Interaction (2026-11-24) : aucune. On regarde la plante pousser, on n'agit pas (couper, tailler,
  c'est le domaine d'un autre projet, le jeu de bonsaï).
- Rendu (2026-11-24) : cellulaire, jamais une surface lisse posée par-dessus. On zoome de la
  plante entière jusqu'à la cellule, et l'on voit la vie interne : ressources qui circulent,
  photosynthèse, stomates qui s'ouvrent, eau aspirée, cellules qui meurent. Les cellules ne sont
  pas des boules : elles s'étirent et prennent des formes.
- Conséquence sur le modèle hybride : le tissu « figé » garde ses cellules (on doit pouvoir y
  zoomer) ; il est seulement mis à jour moins souvent, pas remplacé par de la géométrie.
- Type de plante (2026-11-24) : aucun n'est fixé, le génome décide (herbe, buisson ou arbre).
- Échelle (2026-11-24) : vraies tailles de cellules, donc une petite plante (quelques centimètres
  pour environ un million de cellules). Le zoom montre de vraies cellules. Conséquence : un génome
  d'arbre ne montrera qu'un très jeune plant, jamais un arbre adulte.
- Départ (2026-11-24) : la graine, germination comprise ; la plante va jusqu'à produire ses
  graines. Porte ouverte vers les générations et les mutations.
- Après les graines (2026-11-24) : au choix, on continue avec la même plante ou l'on repart d'une
  de ses graines. But lointain, design pas encore mûr : la graine doit elle-même émerger des
  cellules (piste : un programme de floraison fait apparaître des cellules germinales qui copient
  le génome avec mutation, s'entourent d'un tégument, cessent de se diviser et se détachent ; la
  « graine » est un état atteint par des cellules, pas un objet codé).
- Sol (2026-11-24) : semi-transparent, en volume. On voit les racines en 3D à travers la terre,
  pas dans une simple coupe.
- Reproductibilité (2026-11-24) : graine numérique + fichier génome = exactement la même plante sur
  la même machine ; à de petits écarts près entre machines (le GPU ne garantit pas les mêmes bits).
  Mesures exportables.
- Principe d'émergence (2026-11-25, précisé par Mickaël) : la nature est le juge, pas le plan. Le
  point de départ est simple et en partie aléatoire ; les chiffres du réel (137,5° entre deux
  feuilles, période de circumnutation) ne sont jamais des objectifs codés ni des réglages de
  départ, seulement des mesures de vérification faites après coup.
- Ordre des jalons (2026-11-25) : la germination d'abord (une graine devient une pointe, la tige
  monte, la racine descend), les feuilles ensuite, sans angle imposé. L'ancien jalon « phyllotaxie
  à 137,5° ± 5° » est abandonné comme objectif ; l'angle reste une mesure de vérification.

## État (2026-12-31, après la tige qui lève depuis sa base)

Une graine entièrement enfouie, son embryon replié, lève en crosse sur une tige fine qui se redresse ; ses cotylédons s'ouvrent
et verdissent, sa racine descend. La pointe sort ensuite des feuilles minces. Mesuré sur quatre graines, 1000
pas, sans réglage propre à chacune :

| À 1000 pas | Graine 1 | Graine 2 | Graine 3 | Graine 4 |
|---|---|---|---|---|
| Cellules | 77 277 | 68 627 | 70 488 | 83 669 |
| Hauteur au-dessus du sol, feuilles comprises | 486 | 596 | 548 | 546 |
| Profondeur de la racine | 786 | 817 | 795 | 792 |
| Longueur et largeur de la tige | 593 sur 101 | 632 sur 63 | 577 sur 36 | 571 sur 53 |
| Feuilles de plus de 300 cellules, sans les cotylédons | 14 | 10 | 12 | 14 |
| Longueur de la plus grande | 382 | 358 | 310 | 359 |
| Épaisseur de ces feuilles | 3,0 à 5,2 | 3,7 à 6,7 | 2,8 à 6,5 | 2,8 à 6,6 |
| Part de tige nue entre la première et la dernière feuille | 9 % | 22 % | 23 % | 10 % |
| Sucre en réserve (150 000 au départ) | 3 475 000 | 3 337 000 | 2 929 000 | 3 771 000 |
| Centres vivants, tige et racine | 3 et 1 | 1 et 1 | 3 et 1 | 4 et 1 |

Le moteur : 700 pas en 56 à 74 s sur un PC occupé (graines 1 et 2, 14 fils) ; 65 % du temps va à l'équilibre du tissu.

La largeur de tige compte aussi ses ondulations.

Les longueurs sont en diamètres d'une cellule qui vient de naître.

Une cellule torturée ne fige plus la plante : le tissu trouve son repos à chaque pas.

Au noir (`sky=0`), elle fait une longue tige pâle aux cotylédons fermés, près de six fois plus haute au pas 300. Elle y serpente, et depuis la
levée en crosse sa base fait une boucle.

Penchée à 150 degrés, presque à l'envers, elle lève : sa tige fait demi-tour, sort de terre et verdit vers le pas 600
(graine 1 filmée). Couchée, elle se redresse aussi ; sa racine dépasse d'abord la verticale, puis revient. Exactement à l'envers (`tilt=180`),
sa tige et ses cotylédons sortent et verdissent ; sa racine jaillit en l'air, fait une arche et redescend. Au pas 1000, sur quatre graines, elle
est rentrée en terre sur deux, effleure sur une, pend encore sur la dernière ; toutes font leurs feuilles.

Sur huit graines, la racine reste entre 5 et 12 degrés de la verticale en moyenne, du pas 320 au pas 1000, 25 au pire.

## Ce qui reste faible

Du plus visible au moins visible.

- **Les feuilles naissent par groupes de trois, à la même hauteur**, d'où des étages encore serrés.
- **Les feuilles sont pointues, sans pétiole ni nervure**, aux bords déchiquetés.
- **Enfouie plus bas ou couchée au hasard, elle lève moins bien** : sous 14 cellules de terre, une graine sur deux garde une tige tordue ; tombée à
  plus de 35 degrés, sa tige court un moment au sol avant de se redresser.
- **La racine est 25 à 100 fois trop lente** passé le départ : 0,6 longueur par pas (0,003 mm/h), contre 0,08 à 0,32 mm/h en vrai
  (graines 1 à 3, pas 300 à 700). Piste, pas vérifiée : sa pointe a peu de cellules qui se divisent.
  Trois façons d'accélérer essayées au tour 15 et jetées : le centre de la racine fond ou elle dépasse la verticale (`docs/Choix du projet.md`).
- **La pointe de tige est sur le fil** : elle s'éteint (vu avant ce lot sur la graine 5) ou se dédouble (sept graines sur huit
  au pas 1000, de deux à cinq centres). Son frein porte à environ 8 cellules et plafonne. Quatre règles
  essayées au tour 4 et jetées (« Choix du projet ») : chacune échange le dédoublement contre l'extinction. À chercher : ce
  qui fixe la taille du dôme.
- **La racine est creuse** : 20 à 24 % de ses cellules internes bordent un vide au pas 400. Cause pas trouvée.
- **Les cotylédons restent étroits**, même s'ils gonflent maintenant jusqu'à une centaine de long (64 avant).
- **La peau garde quelques marches et de petits trous sombres** entre cellules, en bien moins grand nombre depuis le tour 16 (`docs/Choix du projet.md`).
  Piste : la direction « dehors » que chaque cellule porte penche de 9 degrés, et elle sert aussi à sa croissance.
- **Une plante serrée tremble par moments** en fin de vie : jusqu'à 0,43 en moyenne sur la graine 1.
- **Au noir, passé le pas 250, des cellules du collet s'étirent sans fin** (jusqu'à 2 000 de long au pas 500) et font un paquet blanc au ras du sol. La réserve
  est vide depuis longtemps, mais leurs parois s'allongent encore. Vu au tour 14, déjà là avant.
- **Des à-coups restent** : 0,03 à 0,05 en moyenne (0,02 à 0,04 avant les grandes feuilles), 0,58 au pire, relevés une image sur quatre pas.
- **Les parois tirent trois fois plus** : 8 à 9 % de leur repos au pas 1000. Cause pas trouvée.

Les défauts qui suivent datent du lot des feuilles ; leurs chiffres n'ont pas été remesurés.

1. **Les feuilles restent étroites** : le pied est maintenant plus fin que la lame, mais ni vrai pétiole, ni nervure, ni bord découpé. Trois
   sur dix pendent (plus de 20 degrés sous l'horizontale au pas 1000).
2. **Une feuille peut encore devenir géante** : sur le banc, une pointe sur huit (graine 5) met 43 % de ses
   cellules dans une seule feuille. Rien ne dit à une feuille qu'elle a fini. Piste, pas vérifiée : un pied
   plus large garde plus de cellules jeunes, qui l'élargissent encore.
3. **Les feuilles naissent par vagues** : trois à cinq presque ensemble, puis une attente d'environ 200
   pas. Une vraie pointe les sort une par une.
4. **Quelques pieds s'étirent encore** le long de la tige, jusqu'à 42 de haut (graine 2), et ces
   étages-là se touchent.
5. (Pointe dédoublée : voir plus haut.)
6. **La tige se troue en vieillissant.** Une de ses cellules internes sur douze borde un vide au pas
   200, une sur cinq au pas 600, un peu plus au pas 1000 ; la racine reste à une sur dix (les quatre
   graines). Les bords des cotylédons s'effritent aussi.
7. **Rien ne bouge tout seul** : pas de jour ni de nuit, pas de poids, pas de lumière de côté.
8. **Aucune nouvelle pointe ne naît** : ni branche, ni racine latérale, ni fleur, ni graine.

## Suite proposée

Rien n'est lancé. Dans l'ordre où cela se verrait le plus :

1. Le jour, la nuit et le poids : la plante bouge enfin comme dans un timelapse.
2. Des vaisseaux et des nervures, donc un sucre qui circule au lieu d'un pot commun, et une feuille qui
   peut porter une vraie lame.
3. Une pointe qui peut renaître : branches, racines latérales, puis fleur et graine.

À garder à l'œil : des règles tirées du réel attendaient, éteintes, dans l'ancien moteur. Bloquées
n'est pas réfutées, elles restent à reprendre ici quand leur tour viendra : vaisseaux creusés par
l'auxine (`vein_*`), sève et sucre qui circulent (`sugar_flow`, `sap_rounds`), jeunes organes source
d'auxine, relais du signal des plastes à la pointe. Leur code et leurs mesures sont sous l'étiquette
`avant-opus-5.6`.

## Outils pour juger la plante

- `tools/Lancer la vue.ps1` ouvre la fenêtre. Espace : pause ; flèches haut et bas : vitesse ;
  1 à 7 : ce que montre la couleur ; C : coupe ; F : recadrer ; R : autre graine ; souris :
  tourner, monter, zoomer jusqu'aux cellules.
- Film sans fenêtre : `geno_view --film dossier views=side,top,tip,cut steps=1000`. Une seule pousse, une
  vidéo par vue, quelques images arrêtées, et dans `measures.txt` une ligne de mesures par image. Vues :
  `side`, `top`, `cut` (ouverte), `tip` et `root` (de près, `near=30`), `tipcut`, `rootcut` ; `side:4`
  montre une autre couleur ; tout gène se change par `nom=valeur`.
- Quatre graines d'un coup : `python tools/Film.py seeds dossier steps=1000`.
- Les à-coups (`jolt`, dans les mesures) : de combien le mouvement des cellules hors de terre change d'un pas
  au suivant, en diamètres de cellule. Une vraie plante ne saute pas.
- `tip` (film et mesures) fait pousser une pointe seule, déjà à la lumière : le banc pour essayer une
  règle de feuille en une trentaine de secondes. Toujours finir par la plante entière.
- Ce qu'une règle apporte : `python tools/Bench.py "avec" "sans fibres" fibres=0` fait pousser huit pointes
  avec et sans elle et donne les mesures côte à côte (une minute par jeu de gènes). `--whole` : huit plantes entières.
- La forme d'une feuille (`waist`, rapport et banc) : largeur du pied sur celle de la lame, au plus étroit et au
  plus large. Une lanière est près de 1, une feuille à pétiole bien en dessous. Aujourd'hui : 0,6 à 0,7 sur les graines 2 à 4 (0,90 avant que les feuilles gonflent).
- Depuis un film : `python tools/Film.py gif sortie.gif "Nom=dossier/side.mp4"`, `strip` pour des images qui se
  suivent, `board` pour une planche.
- Le réel, pour comparer : `docs/Vraie plante.md` (timelapses, chiffres publiés, échelle du modèle).
- Mesures seules : `cargo run --release -p geno_plant --example grow -- steps=400 every=100`.
  La dernière ligne (`bits`) est l'empreinte de la plante : la même, et c'est la même plante au bit près.
