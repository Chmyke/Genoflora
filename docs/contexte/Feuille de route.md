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

## État (2026-12-24, après la refonte)

Une graine entièrement enfouie lève, sa tige se redresse, ses cotylédons s'ouvrent et verdissent, sa
racine descend droit, et la pointe, une fois à la lumière, sort des feuilles une par une le long de la
tige. Mesuré sur quatre graines, 1000 pas, sans réglage propre à chacune :

| À 1000 pas | Graine 1 | Graine 2 | Graine 3 | Graine 4 |
|---|---|---|---|---|
| Cellules | 91 624 | 96 587 | 95 590 | 94 592 |
| Hauteur au-dessus du sol | 216 | 210 | 204 | 223 |
| Profondeur de la racine | 267 | 267 | 263 | 265 |
| Longueur et largeur de la tige | 292 sur 22 | 295 sur 22 | 282 sur 20 | 303 sur 23 |
| Feuilles de plus de 300 cellules, sans les cotylédons | 8 | 5 | 8 | 10 |
| Centres vivants, tige et racine | 1 et 1 | 2 et 1 | 1 et 1 | 1 et 1 |

Les longueurs sont en diamètres d'une cellule qui vient de naître.

Une cellule torturée ne fige plus la plante : le tissu trouve son repos à chaque pas.

Posée autrement, la graine se débrouille (`tilt=90`, `150`, `180`, regardé sur 500 pas). Couchée, elle
envoie sa racine vers le bas, sa tige vers le haut, et fait ses feuilles. Presque à l'envers, sa
racine sort de terre, fait une arche et y replonge, et sa tige perce le sol vers le pas 500.
Exactement à l'envers, rien ne la fait pencher d'un côté : au pas 500, sa racine est encore en l'air.

## Ce qui reste faible

Du plus visible au moins visible.

1. **Les feuilles sont épaisses** : des langues de 11 à 22 d'épaisseur pour les plus grandes, contre 8
   à 9 pour les cotylédons, et elles pendent. Cause mesurée le 2026-12-24, avant la règle de lumière :
   la feuille grandit moins vite que la pointe qui la porte (1 % contre 2,4 % de volume par pas), donc
   la tige qui s'allonge étire sa base au lieu de la laisser sortir. Quatre réglages essayés ce
   soir-là ne suffisent pas (`docs/Choix du projet.md`).
2. **Peu de tige nue entre les feuilles.** Même cause : la base d'une feuille s'étire avec la tige.
3. **La plante s'arrête vers 900 pas**, faute de sucre : la réserve de la graine s'épuise et les
   feuilles épaisses coûtent plus qu'elles ne rapportent.
4. **La pointe de tige peut se dédoubler** : deux bosses et deux centres au sommet de la graine 2 au
   pas 1000. Cause pas cherchée.
5. **La tige se troue en vieillissant.** Une de ses cellules internes sur onze borde un vide au pas
   200, une sur quatre au pas 600, trois sur dix au pas 1000 ; la racine reste à une sur onze
   (graine 1). Les bords des cotylédons s'effritent aussi.
6. **Rien ne bouge tout seul** : pas de jour ni de nuit, pas de poids, pas de lumière de côté.
7. **Aucune nouvelle pointe ne naît** : ni branche, ni racine latérale, ni fleur, ni graine.

## Suite proposée

Rien n'est lancé. Dans l'ordre où cela se verrait le plus :

1. Des feuilles plus rapides que leur pointe, puis fines. À mettre au point sur une pointe seule
   avant la plante entière.
2. Le jour, la nuit et le poids : la plante bouge enfin comme dans un timelapse.
3. Des vaisseaux et des nervures, donc un sucre qui circule au lieu d'un pot commun.
4. Une pointe qui peut renaître : branches, racines latérales, puis fleur et graine.

À garder à l'œil : des règles tirées du réel attendaient, éteintes, dans l'ancien moteur. Bloquées
n'est pas réfutées, elles restent à reprendre ici quand leur tour viendra : vaisseaux creusés par
l'auxine (`vein_*`), sève et sucre qui circulent (`sugar_flow`, `sap_rounds`), jeunes organes source
d'auxine, relais du signal des plastes à la pointe. Leur code et leurs mesures sont sous l'étiquette
`avant-opus-5.6`.

## Outils pour juger la plante

- `tools/Lancer la vue.ps1` ouvre la fenêtre. Espace : pause ; flèches haut et bas : vitesse ;
  1 à 7 : ce que montre la couleur ; C : coupe ; F : recadrer ; R : autre graine ; souris :
  tourner, monter, zoomer jusqu'aux cellules.
- Film sans fenêtre : `geno_view --film dossier steps=1000 frames=150 size=720x960 modes=1`, avec
  une ligne de mesures par image. `near=30` suit la pointe de près, `cut` ouvre la plante, et tout
  gène se change par `nom=valeur`.
- GIF ou planche depuis un film : `python tools/Film.py gif sortie.gif "Nom=dossier/1"`.
- Mesures seules : `cargo run --release -p geno_plant --example grow -- steps=400 every=100`.
