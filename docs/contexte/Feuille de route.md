# Feuille de route

## Décidé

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
- API GPU, choisie par Claude (2026-11-24) : wgpu (DX12 ou Vulkan) pour les essais. Raisons : Rust
  natif, n'importe quelle carte, testable sans GPU (WARP). CUDA (possible : carte NVIDIA) reste le
  recours si l'essai GPU bute sur une limite de wgpu (atomiques flottants, somme préfixe).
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
- Architecture de calcul (2026-11-25, après les trois essais) : la plante tourne à 100 % sur le
  GPU (`geno_gpu`). `geno_sim` est un juge CPU réservé à la vérification : chaque règle y naît,
  les tests comparent le moteur GPU au juge. Le juge est optionnel et n'entre pas dans le produit
  final. Détail : `docs/contexte/Parallélisme.md`.
- Principe d'émergence (2026-11-25, précisé par Mickaël) : la nature est le juge, pas le plan. Le
  point de départ est simple et en partie aléatoire ; les chiffres du réel (137,5° entre deux
  feuilles, période de circumnutation) ne sont jamais des objectifs codés ni des réglages de
  départ, seulement des mesures de vérification faites après coup.
- Ordre des jalons (2026-11-25) : la germination d'abord (une graine devient une pointe, la tige
  monte, la racine descend), les feuilles ensuite, sans angle imposé. L'ancien jalon « phyllotaxie
  à 137,5° ± 5° » est abandonné comme objectif ; l'angle reste une mesure de vérification.

- Rendu 3D (2026-11-25, tranché par Mickaël sur tableau comparatif) : wgpu nu et une fenêtre
  (winit), dans un crate séparé `geno_view`. Les cellules sont dessinées là où elles sont déjà, sur
  la carte, sans copie. Bevy écarté (grosse dépendance, copie des cellules à chaque image), la 3D
  dans une page web aussi (relecture seulement, contraire à « jamais le web »). Première version :
  la plante en direct, caméra libre, pause, mêmes couleurs que la visionneuse.

- Sortie de la boucle des feuilles (2026-12-09, tranché par Mickaël sur questions). Constat : du
  2026-11-28 au 2026-12-03, quatre sections sur les feuilles, une dizaine de règles codées, aucune
  adoptée ; chaque essai dans la plante entière révèle un effet de bord plus loin, qui devient la
  « cause suivante ». Décisions :
  - Un système neuf se met au point sur un banc réduit (dôme, colonne) avec les vraies fonctions
    du juge, avant la plante entière. Limite fixée d'avance : trois essais sans adoption, puis
    arrêt et blocage présenté à Mickaël, au lieu d'ajouter une règle.
  - Les taches de la pointe partent de Smith 2006 (peau seule, pompes vers la voisine riche, zone
    centrale), en deux paliers : dôme figé (pics espacés qui tiennent), puis dôme qui grandit (pics
    qui se renouvellent). Mécanismes repris, jamais leurs chiffres. Portage dans la plante : lot à
    part, avec sa propre limite.
  - Une règle n'est recopiée sur le GPU qu'une fois adoptée ; elle naît toujours dans le juge avec
    son test. Les règles réfutées sont supprimées (git les garde).
  - Systèmes voulus, dans l'ordre de pertinence (avis de Claude, accepté) : vaisseaux et sève
    (canalisation qui fait les vaisseaux, sève brute qui monte, sucre qui descend ; la réserve de
    graine devient le sucre de départ), chloroplastes et photosynthèse, horloge interne, tropismes
    puis circumnutation, eau et turgescence, cellules collées par leurs parois. Les réglages
    viennent après. Raison : le transport à longue distance est la cause manquante la plus en amont
    (cytokinine qui ne fait que diffuser le 2026-11-25, sucre réclamé partout par l'audit).

- Lot « vaisseaux et sève » (2026-12-09, tranché par Mickaël sur questions) :
  - Causes de ce lot (A1) : une cellule devient vaisseau à mesure du flux d'auxine qui la traverse
    (Sachs, Mitchison), et un vaisseau transporte mieux ; la réserve de graine devient du sucre,
    qui passe vite d'un vaisseau à l'autre, du plus riche au plus pauvre (Münch). La sève brute
    (eau aspirée par l'évaporation, cytokinine faite dans le sol) vient au lot suivant, sur le
    conduit posé ici.
  - Logement (A1) : un champ neuf par cellule, `sap` (quatre nombres : sucre, vaisseau, deux cases
    pour l'eau et la sève brute), qui règle la dette `shape::RESERVE`.
  - Après les trois essais (A1) : le lot suivant donne à la plante des sources d'auxine
    localisées (mesurer pourquoi la tige reste à moitié jeune, puis coder la cause manquante),
    puis on revient au banc des vaisseaux.
  - Règle générale du projet (Mickaël, 2026-12-09) : une règle tirée du réel qui ne tient pas
    encore parce qu'un autre système manque n'est pas supprimée ; elle reste éteinte et suivie.
    Seule une règle réfutée par la mesure est supprimée. Les règles des vaisseaux restent donc, à
    rejouer sur le banc dès que les sources seront localisées.
  - Après les sources d'auxine (A1, 2026-12-09) : lot « photosynthèse et sucre ». Les cellules
    éclairées font du sucre, la croissance le consomme, et le sucre réveille la pointe avec la
    lumière (TOR). Cause en amont des deux blocages (vaisseaux, sources localisées).
  - Après la photosynthèse (A1, 2026-12-09) : lot « engagement à mûrir ». Une cellule qui quitte
    le méristème s'engage et perd sa compétence pour de bon (bascule sans retour), avec les règles
    du sucre allumées (essai 3 du lot photosynthèse). Peut débloquer tige, sources et vaisseaux.
  - Après l'engagement à mûrir (A1, 2026-12-09) : lot « frontière du centre ». Ce qui fait du
    relais un domaine net au centre de la pointe plutôt qu'un dégradé (boucle WUS et CLV3), sur le
    même banc (plantule sur le juge, sucre et engagement de l'essai 1 allumés), trois essais au plus.
  - Après la frontière du centre (« fais la suite », 2026-12-10) : lot « canalisation de la
    tige », sur le banc des vaisseaux, la plantule poussée avec l'essai 3 de la frontière du
    centre ; trois essais au plus.
  - Après la canalisation de la tige (A1, 2026-12-10) : lot « fontaine de la racine », cause en
    amont de la largeur du brin (la racine sans fontaine porte un flux fort dans toutes ses
    cellules et remonte dans la tige). Avant lui (A1) : la lecture du banc est corrigée, la
    largeur se lit sur la tige au-dessus de son pied (un cinquième de la hauteur au-dessus de la
    graine, comme au bout du haut), la racine se lit avec son bout (`bench::strand`).
  - Après la fontaine de la racine (A1, 2026-12-10) : lot « cotylédons ». La racine meurt de faim
    entre la fin de la réserve et la photosynthèse, parce que seule une cellule mûre fait du sucre ;
    une plantule réelle en sort par ses cotylédons, qui verdissent dès la lumière. Même banc
    (plantule sur le juge, quatre graines), racine vivante ajoutée au critère, trois essais au plus.
  - Après les cotylédons (décision déléguée à Claude, 2026-12-10, « le plus pérenne et le plus
    réaliste ») : une identité de méristème par cellule, distincte de la jeunesse, sur le juge
    d'abord (champ `Cell::meristem`, la carte ne le porte qu'à l'adoption).
  - Après l'identité de méristème (A1, 2026-12-10) : lot « fontaine de la racine », repris sur
    une racine qui vit (plantule de l'essai 2 de l'identité, sur le juge). La racine est faite à
    86 à 100 % de vaisseaux ; mesurer d'abord sa circulation (sonde `root`), trois essais au plus.
    L'adoption dans le génome par défaut et le portage sur la carte viennent après.
  - Après la fontaine reprise (« oui, adopte », 2026-12-10) : `pin_leaves=1` entre dans la
    plantule de banc (les pompes suivent ce qui sort de la cellule), bien que la boucle reste
    haute de quatre cellules. Toujours sur le juge : le génome par défaut et la carte ne changent
    pas tant que la plantule de banc n'est pas portée en bloc.
  - Après la fontaine reprise (A1, 2026-12-10) : lot « portage de la plantule de banc sur la
    carte ». Les règles de la plantule de banc sont recopiées dans les shaders et comparées au
    juge ; elles restent éteintes dans le génome par défaut.
  - Après la racine qui s'affaiblit (A1, 2026-12-11) : `pin_leaves` sort de la plantule de banc
    (il reste dans le code, éteint : bloqué n'est pas réfuté). Il fait perdre son chemin à la
    racine d'une plante qui grandit, faute de coiffe qui la garde vers le bas.
  - Banc (« le plus réaliste », choix laissé à Claude) : une vraie plantule du juge figée à un pas
    donné (sa géométrie, ses hormones), croissance et division arrêtées, où seuls le transport, les
    pompes, les vaisseaux et le sucre tournent. Critères, quatre graines sur quatre : un brin de
    vaisseaux continu de la pointe de tige à la pointe de racine, plus étroit qu'un quart de la
    section de la tige, absent du témoin sans la règle ; le sucre parti de la réserve atteint les
    deux pointes au moins cinq fois plus tôt que par la diffusion seule. Trois essais au plus.

## Ouvert

- Forme des cellules : comment elles s'étirent. Pistes : ellipsoïdes qui s'allongent selon un
  axe ; ou rendu par cellules de Voronoï autour des centres (polyèdres jointifs, comme un vrai
  tissu, sans changer la mécanique) ; ou cellules déformables (modèle à sommets, plus cher).
- Rendu 3D multi-échelle : de la plante à la cellule, avec niveaux de détail.

## État actuel (2026-11-28, repris le 2026-12-09), à lire en premier

- 2026-12-09 : sortie de la boucle des feuilles (« Décidé »), ménage des règles réfutées, contrôle
  court (`check.ps1 -Quick`), banc de surface de la pointe (`docs/Banc de surface.md`). Palier 1
  vert sur le banc : les pompes réparties de façon exponentielle (`pin_steep` 10, réservé au juge)
  tiennent des plages d'auxine régulières, sur huit graines. Trouvé aussi : la peau de la plante
  n'est pas une feuille (2,5 voisines de peau par cellule, contre environ 6 dans un épiderme).
  La peau de la plante n'est pas une feuille, et deux causes réelles essayées ne la changent pas :
  notée en blocage ; lot suivant décidé, vaisseaux et sève (fin du journal).

Le reste de ce fichier est le journal des mesures : n'y chercher qu'une section précise.

- Référence (`Params::default`, 2026-12-03) : pointe de tige autonome (graine née sur sa réserve
  `seed_reserve`, relais en interrupteur `relay_steep`, retenue de la peau), auxine qui se
  neutralise (`burn=0.01`), cellules qui s'allongent ; auxine faite par les cellules jeunes et non
  par la lumière, auxine qui aide la cytokinine dans la tige (`auxin_lifts`), peau qui lit les
  écarts et ne sent pas la gravité : des taches d'auxine naissent sur le flanc ; graine née
  polarisée, pompes qui tiennent leur place par elles-mêmes, gravité sentie seulement là où
  l'auxine culmine (`seed_polarity`, `pin_hold`, `statolith_half`), transport borné à ce qu'une
  cellule tient ; depuis le 2026-12-03, direction d'allongement lue dans la contrainte que la
  cellule ressent et partage avec ses voisines (`stress_align=5`, `stress_memory`,
  `stress_spread`), identité de peau (`skin_rate=0.01`), embryon aux cellules déjà allongées selon
  son axe (`seed_axis=1`), et le flux d'auxine ne règle plus la direction (`align=0`) ; depuis le
  soir du 2026-12-03, le relais retient ce qu'une cellule fait en réponse à l'auxine
  (`relay_dulls=1`, avec `restraint_made=0.16`). L'ancien génome : `checks::bare()`. Audit de réalisme : `docs/Audit de réalisme.md`.
- Bilan (2026-12-03, soir), carte de 32768, pas 30000, quatre graines, droites et couchées : tige
  152 à 158 × 31 à 32, racine 65 à 75 × 21 à 24, pointe 800 à 1550 cellules, un foyer trois fois
  sur quatre, grand axe des cellules vertical à 0,79 à 0,95 dans la tige. La carte est pleine ou
  presque au pas 30000 (30700 à 32768 cellules).
- Défauts connus : tige encore large (31 à 32), pointe de tige vidée de son auxine (cause mesurée
  le soir du 2026-12-03 : chaque cellule de la pointe est une pompe pleinement orientée ; dans le
  réel le centre est riche en auxine), pointe qui
  grossit encore sur une grande carte, fenêtre de réglage étroite, une pointe perdue ne revient
  pas, cap du bout de racine très variable (11 à 96° de la verticale, comme avant). Les grains
  lourds construisent encore l'axe de la racine (sans eux, pas de racine).
- Éteints, dans le code : `dark_stretch` (attend le jour et la nuit) ; en sursis jusqu'à la fin du
  portage des taches dans la plante, puis supprimés s'ils ne sont pas adoptés : `bud_rate`,
  `pin_half`, `wall_soft`, `skin_takes`. `light_production` reste : seule source d'auxine de
  l'ancien génome `checks::bare()` et de ses tests, à revoir avec le sucre. La fontaine de la
  racine est mise de côté.
- Supprimés le 2026-12-09 (réfutés ou sans effet mesuré, git les garde) : `align`,
  `ck_production`, la tenue de la peau (`skin_hold`, `skin_reach`, `skin_firm`, `skin_yield` et
  l'état `Cell::slack`), `pin_plate`, `pin_heeds`. Avec les réglages par défaut, le juge reste au
  bit près (chacun valait zéro).
- Ombre propre (2026-12-11, fusionnée dans `main` le 2026-12-16, choix A1 de Mickaël ; les sept
  tests de tige deviennent des cibles, « Les cibles sous le ciel », fin du journal) : la lumière d'un ciel
  couvert en neuf directions traverse le tissu (`canopy`, juge et carte, `against_judge` 28/28),
  voisines au contact exactes, grille au-delà. Les flancs reçoivent environ 0,9 de lumière au lieu
  de presque rien. Pas 8000 : génome par défaut 1522 cellules (hauteur 26, largeur 14) devenu un
  dôme qui remplit la carte (16384, largeur 38) ; plantule de banc 3076 cellules (33 sur 17)
  devenue pleine aussi (largeur 38). L'ancienne version fait le même dôme dès que `shade` passe
  de 3 à 1,5 : sa tige reposait sur des flancs faussement noirs. Renforcer la nouvelle ombre (6,
  12) n'y change rien. `ck_skin=1` (porté sur la carte, comparé au juge) réduit le dôme du
  défaut (7606 cellules, largeur 25) sans rendre la tige. Cause manquante à trouver (A1 de
  Mickaël) : ce qui, dans le réel, empêche un flanc éclairé et nourri de proliférer. Mesurée le
  2026-12-13 (sonde `flank`, fin du journal) : rien ne situe le relais ; il s'entretient dans
  toute cellule jeune qui reçoit un peu de cytokinine ou de sucre. Décision de Mickaël (A1) :
  fusionner `main` et faire quitter le méristème au flanc par ses ébauches.
  Le 2026-12-16, sur l'embryon de `main` : le sucre qui appelle le relais seul (`tor_relay`)
  rajeunit aussi tout l'embryon posé ; la porte du sucre (`tor_gates`) le garde mûr, mais la
  pointe enterrée perd alors son identité (fin du journal, « Le sucre réveille l'embryon entier »).
  Avec une identité qui se tient seule (`identity_self=0.6`), la tige revient sous le ciel,
  étroite, relais au sommet ; le flanc garde son identité, retenu par le manque de sucre (fin du
  journal, « Une identité qui se tient seule »).
- Auxine de la tige mûre (2026-12-11) : `made_cytoplasm` (juge et carte, éteint par défaut) fait
  passer la pointe de 10 à 15-20 % de l'auxine, sans orienter le flux de la tige ; adopté dans la
  plantule de banc par Mickaël (2026-12-11). Plantule de banc, à ce jour : la précédente plus
  `made_cytoplasm=1`. Cause désignée du flux qui tourne : les pompes de la tige n'ont pas d'axe
  hérité vers la racine ; l'axe est ajouté (décision de Mickaël, même jour, voir le journal).
- Axe propre de la cellule (2026-12-11) : fixe (`pin_axis=1`), il fait descendre 98 % du flux de
  la tige, sans vaisseau dans la tige ; adopté dans la plantule de banc par Mickaël
  (2026-12-11). Plantule de banc, à ce jour : `photo=0.004 growth_cost=0.12 sugar_spread=0.01
  tor_young=1 relay_young=1 tor_relay=1 commit_half=0.3 commit_steep=4 restraint_dual=1
  plastid_young=0.2 identity_rate=0.01 identity_self=0.2 vein_rate=0.01 vein_half=0.3
  vein_pumps=2 sugar_flow=0.1 sap_rounds=8 made_cytoplasm=1 pin_axis=1`, sur la carte.
- Plafond de la réponse au pic (2026-12-15) : le relais fait entendre la cytokinine et retient la
  réponse du même geste (produit au plus 0,18) ; `relay_inner` (juge et carte, éteint) tue une
  graine sans dedans, il attend l'embryon organisé ; défaut trouvé : la cible de `bud`
  proportionnelle à la jeunesse fait une boucle qui fuit dans une feuille. Décision : les
  organes attendent l'embryon organisé.
- Des feuilles (2026-12-13) : `bud_leaves` (juge et carte, éteint) fait quitter le méristème à
  l'ébauche : plus de branches, mais pas de feuille, `bud` plafonné sous 0,3 ne tient pas
  l'ébauche jeune ; cause suivante : le plafond (cytokinine entendue, relais).
- Ébauches (2026-12-13) : nées 10 à 20 sous le sommet, laissées en arrière par la tige ; elles
  gardent l'identité de méristème et leur relais, et deviennent des pointes (branches) plutôt
  que des feuilles ; la capacité de la carte change la plante (mesurer à celle des films).
- Pompes raides sur la carte (2026-12-13) : `pin_steep` porté sur la carte ; à 100, pics de
  l'anneau au-dessus du seuil sur quatre graines, `bud` jusqu'à 0,4 avec la règle des organes,
  plafonné par la cytokinine entendue et le relais ; premières bosses jeunes sur les flancs, surtout
  près du sol ; rien d'adopté, décision soumise.
- Pics sur l'anneau (2026-12-13) : `skin_axis` réfuté pour la tige (au banc, une seule plage au
  sommet) ; `skin_flat` (pompes de la peau dans son plan, juge et carte, éteint) met les pics sur
  l'anneau, sous le seuil des organes. Adopté avec `skin_takes=2` dans la plantule de banc par
  Mickaël (2026-12-13, A1), qui décide aussi de porter `pin_steep` sur la carte. Plantule de
  banc, à ce jour : la précédente plus `skin_flat=1 skin_takes=2`.
- Levée adoptée (2026-12-17) : la plantule de banc reçoit les règles de la levée (pointe qui
  dort à l'obscurité, PIF, parois qui durcissent, cellules collées) avec la porte du sucre et la
  mémoire d'identité ; l'embryon sort de terre, cotylédons dehors. Ouvert : après la levée, la
  pointe et les cotylédons prolifèrent sous la lumière (« La plantule de banc adopte la levée »).
- Pics de la peau sans organe (2026-12-12) : ils se rassemblent au sommet, où le relais retient
  la réponse ; les flancs restent pauvres ; renvoi au chantier des taches de la pointe.
- Ébauches de la pointe (2026-12-12) : la plantule n'en a jamais fait (règle `bud` jamais
  adoptée) ; `skin_axis` (juge et carte, éteint) rend à la peau ses pics d'auxine, sans faire
  d'organe ; décision soumise.
- Auxine négative après une division (2026-12-11) : corrigée (le partage lit les voisines du pas
  même) ; avec elle, un défaut ancien de la carte (contact vu d'un seul côté à la limite).
- Brins posés jeunes (2026-12-11) : deux essais sur l'axe fixe, aucun adopté ; aucun brin dans
  la tige, faute de foyer d'auxine dans la pointe (aucune ébauche d'organe) ; décision soumise.
- Vaisseaux en brins (2026-12-11) : trois essais, aucun adopté ; les vaisseaux sont des
  plaques (alignement 0,58 à 0,60, comme le tissu) parce que l'auxine tourne en rond dans la tige
  (flux net vers le bas 0,05 à 0,25 du flux). `vein_young` et `vein_steep` restent éteints
  (le second fait des brins fins dans la racine, à l'image) ; `pin_inner` retiré. Défaut ancien révélé : auxine négative après une division (corrigé le même jour).
- Sous-pas de la sève (2026-12-11) : `sap_rounds` (juge et carte, éteint) ; avec les vaisseaux,
  le sucre atteint le bout de la racine, rapport racine / tige 0,43 à 0,45 (8 tours), 0,40 à
  0,48 (24) ; le transport ne limite plus, la plante entière manque de sucre. Adopté dans la
  plantule de banc par Mickaël (2026-12-11), avec 8 tours. Plantule de banc, à ce jour :
  `photo=0.004 growth_cost=0.12 sugar_spread=0.01 tor_young=1 relay_young=1 tor_relay=1
  commit_half=0.3 commit_steep=4 restraint_dual=1 plastid_young=0.2 identity_rate=0.01
  identity_self=0.2 vein_rate=0.01 vein_half=0.3 vein_pumps=2 sugar_flow=0.1 sap_rounds=8`, sur
  la carte.
- Racine courte (2026-12-11) : deux essais, aucun adopté ; les vaisseaux portés sur la carte
  allongent la racine d'un tiers (rapport à la tige 0,37 à 0,44 pour 0,5 demandé), le chargement
  du phloème (`vein_loads`) n'ajoute rien. Le sucre ne peut avancer que d'une cellule par pas :
  choix d'architecture présenté à Mickaël.
- Racine qui s'affaiblit (2026-12-11) : cause mesurée, `pin_leaves` (adopté le 2026-12-10 sur
  8000 pas) fait perdre son chemin à la racine sur deux graines sur quatre dès le pas 16000 ;
  sans lui, la racine vit au pas 24000 sur les quatre. Retiré de la plantule de banc (A1).
  Plantule de banc alors : `photo=0.004 growth_cost=0.12 sugar_spread=0.01 tor_young=1
  relay_young=1 tor_relay=1 commit_half=0.3 commit_steep=4 restraint_dual=1 plastid_young=0.2
  identity_rate=0.01 identity_self=0.2` (vaisseaux et sous-pas ajoutés depuis, voir plus haut).
- Plantule de banc sur la carte (2026-12-10) : ses règles tournent sur la carte, comparées au
  juge (`the_bench_seedling_lives_like_on_the_judge`), 7 s par graine au lieu de 4 min ; mêmes
  chiffres que le juge au pas 8000. Elle tient jusqu'à 25000 cellules (pointe vivante, tige mûre,
  120 de haut), mais la racine s'affaiblit en grandissant (bout à 0,07 à 0,34 de jeunesse). Les
  sondes de la carte n'ont plus besoin de `judge=1` pour cette plantule.
- Fontaine de la racine, reprise (2026-12-10) : deux essais sur trois ; essai 1 (`pin_leaves=1`,
  les pompes suivent ce qui sort de la cellule) : le bout de la racine tourne, l'anneau d'auxine
  du bord disparaît, la racine n'est plus faite que de 14 à 46 % de vaisseaux au-dessus de son
  bout ; la boucle reste haute de quatre cellules (critère non tenu). Adopté par Mickaël dans la
  plantule de banc (« Décidé »). Plantule de banc, à ce jour : `photo=0.004 growth_cost=0.12
  sugar_spread=0.01 tor_young=1 relay_young=1 tor_relay=1 commit_half=0.3 commit_steep=4
  restraint_dual=1 plastid_young=0.2 identity_rate=0.01 identity_self=0.2 pin_leaves=1`
  (retiré le 2026-12-11, voir plus haut).
- Identité de méristème (2026-12-10) : essai 2 (`identity_rate=0.01 identity_self=0.2`,
  `fate::identity`, champ `Cell::meristem`) : racine vivante, tige mûre, sommet et hauteur sur
  quatre graines, la pointe fait 0,28 à 0,41 de l'auxine ; brin de vaisseaux continu, sucre 2,2 à
  3,1 fois plus tôt. Adoption soumise à Mickaël.
- Cotylédons (2026-12-10) : trois essais, aucun adopté ; du sucre fait par les cellules jeunes
  (`plastid_young`) et la tenue de la cellule affamée gardent la racine sur trois graines sur
  quatre, avec la plus grande pousse aérienne du banc. Il manque une identité de méristème
  distincte de la jeunesse (champ neuf). Blocage présenté (fin du journal).
- Fontaine de la racine (2026-12-10) : trois essais, aucun adopté ; la racine de la plantule de
  référence meurt de faim entre la fin de la réserve et la photosynthèse, et l'engagement rend sa
  chute définitive (`sugar::pace`, `starve_holds`). Il manque une source de sucre précoce
  (cotylédons). Blocage présenté (fin du journal).
- Canalisation de la tige (2026-12-10) : trois essais, aucun adopté ; premier brin de vaisseaux
  continu sur quatre graines, par l'échelle (`vein_half=0.3`), la raideur ne sert pas. Largeur
  lue au pied de la tige, où remonte la racine sans fontaine ; sucre 2,3 à 2,9 fois plus tôt.
- Frontière du centre (2026-12-09) : essai 3 (`restraint_dual=1`, `centre.rs`) tient tige, sommet et
  hauteur sur quatre graines, la pointe fait 0,40 à 0,50 de l'auxine ; adoption soumise à Mickaël.
- Engagement à mûrir (2026-12-09) : trois essais, aucun adopté ; la tige mûrit enfin (`fate.rs`),
  mais la pointe reste sur son seuil, faute d'un centre net (fin du journal). Blocage présenté.
- Photosynthèse et sucre (2026-12-09) : trois essais, aucun adopté ; le sucre sauve la pointe
  (essai 3), la tige reste à mi-jeunesse parce que la jeunesse est réversible. Blocage présenté.
- Sources d'auxine localisées (2026-12-09) : trois essais, aucun adopté ; la pointe ne tient
  que par le relais, il lui manque le sucre (photosynthèse). Blocage présenté (fin du journal).
- Vaisseaux et sève (2026-12-09) : banc de la plantule figée, trois essais, aucun adopté ; le
  flux d'auxine de la tige est diffus, il manque des sources localisées. Blocage présenté (fin du
  journal).
- Dette réglée (2026-12-09) : la réserve de graine, devenue le sucre, quitte la forme pour le champ
  `Cell::sap` (`cells::SUGAR`) ; sur la carte, quatrième vec4 du bloc `Life` (pas de tampon neuf).
  Même calcul qu'avant, juge inchangé ; `checks::Gap::sap` compare la sève cellule par cellule.
- Chantier clos (2026-12-03) : la direction d'allongement par les contraintes. Détail : dernières
  sections du journal.
- Chantier en cours (2026-12-03) : la réponse du flanc (`bud_rate`, éteint). Depuis le soir du
  2026-12-03, une cellule ne répond à l'auxine qu'autant qu'elle entend la cytokinine, et le
  relais retient sa réponse : plus rien ne s'allume dans la racine ni au pied de la plantule. Mais
  la réponse reste de quelques cellules (0 à 9 près du sommet) : aucun organe ne sort encore. La
  réserve de graine n'était pas la cause. Nuit du 2026-12-03 : cinq règles neuves codées et
  éteintes (`pin_plate`, `pin_half` restreint au dedans, `pin_heeds`, `wall_soft`, `skin_takes`).
  Avec les pompes du dedans portées selon l'auxine répondue, le centre de la pointe devient quatre
  fois plus riche que son flanc, mais la peau se vide dans le dedans, ses taches disparaissent et
  une graine sur quatre perd sa pointe : rien n'est adopté. Prochaine cause à traiter : ce qui
  garde les pompes de la peau dans le plan de la peau (dernière section du journal).
- Piège d'outil : la sonde `report` se reconstruit à la main après un changement de référence
  (`cargo build --release -p geno_gpu --example report`), sinon elle mesure l'ancienne ; `check.ps1`
  prend 28 minutes (mesuré le 2026-12-09), `check.ps1 -Quick` une minute et demie (le juge sans ses
  neuf tests longs, marqués `#[ignore = "long..."]`, une course courte de la carte contre le juge,
  une image de la vue) : le court pour itérer, le complet en fin de lot. Un test GPU coûte 9 à 11 s,
  surtout la création des deux adaptateurs. Toute retouche d'un shader change les derniers bits même règle éteinte, et
  une graine seule varie alors de 12000 à 14000 cellules au pas 20000 : ne comparer que sur quatre
  graines.
- Chantier suivant (avis de Mickaël, 2026-11-28 : ajouter des mécaniques plutôt que s'acharner
  sur les réglages) : les feuilles, c'est-à-dire la sortie du flanc par l'auxine de la peau.
  2026-12-02 (soir) : les taches sont nombreuses (6 à 18) mais d'une cellule chacune, à une dose
  (1 à 7) que le flanc ne lit pas ; deux décisions attendent Mickaël (réponse du flanc à une tache,
  direction d'allongement par les contraintes). Détail : trois dernières sections du journal.
  2026-12-02 (matin) : `pin_fair` perd la pointe parce que l'auxine gardée par la peau bloque la cytokinine
  (`ck_block`) ; sur le banc, des taches d'auxine naissent sur le flanc (lecture équitable, peau sans
  gravité, pompes « vers la voisine riche », transport fort) ; sur la carte, pas encore près du
  sommet. Mesure : `checks::peaks`. Détail : dernière section du journal.
- Outils : `report` (bilan, 5 s ; bilan d'auxine de la racine `checks::budget`, cap du bout de
  racine `checks::heading`), `geno_view --capture` (image), `relay_loop` (banc figé),
  recherche au hasard de génomes par un script autour de `report` (150 génomes en 10 minutes).

## Prochaine étape

Germination, premier résultat (2026-11-25). Quatre capacités de cellule, validées par Mickaël, et
rien d'autre : sentir le bas, fabriquer l'auxine et la passer plutôt à la voisine du dessous,
grandir selon l'auxine contenue, se diviser dans une direction aléatoire.

Ce qui a émergé, mesuré (`geno_sim::checks`, images dans `docs/images/`) :

- Une colonne qui descend depuis la graine, avec l'auxine concentrée à sa pointe : une racine.
  Allongement de 2,7 à 7,3 selon le génome, 100 % des cellules sous la graine.
- La forme dépend du génome : très sensible à l'auxine, la graine reste une boule ; moins
  sensible, elle devient une colonne fine, parfois avec des départs latéraux.
- La colonne suit la gravité quelle que soit sa direction ; sans perception du bas, la graine
  reste une boule.

Ce qui n'a pas émergé : rien ne monte. Pas de tige.

Essai d'une cinquième capacité, la cytokinine (2026-11-25, validée par Mickaël) : fabriquée là où
il y a de l'auxine, elle diffuse sans direction, et fait grandir les cellules où l'auxine est
rare (rapport cytokinine/auxine, Skoog et Miller 1957, revérifié). Résultat mesuré sur sept
génomes : aucun second pôle. Faible, elle épaissit la racine ; forte, elle redonne une boule
(allongement 1,15). Dans tous les cas la plante ne dépasse pas 10 rayons au-dessus de la graine.
Raison probable : dans une vraie plante la cytokinine monte par la sève brute, aspirée par
l'évaporation des feuilles ; ici elle ne fait que diffuser et reste près de la racine. La capacité
reste dans le code, éteinte dans le génome par défaut (`ck_production = 0`).

Cellules allongées (2026-11-25, piste A1 validée par Mickaël, la piste A2 « sol et air » viendra
après, pas en même temps). Une cellule est un ellipsoïde de volume constant : elle s'étire selon
l'auxine qu'elle contient (un peu l'aide, trop la freine), son grand axe tourne vers la ligne du
flux d'auxine qui la traverse, et elle se divise plutôt en travers de sa longueur. Rien n'impose
de direction.

Mesuré (`docs/images/Cellules allongées*.png`) :

- Les cellules s'étirent (trois fois plus longues que larges) et s'alignent sur le flux : 0,90
  d'alignement avec la verticale sur trois graines, contre 0,26 à 0,55 pour un témoin dont les
  axes ne tournent pas (10 000 cellules sur GPU). Trop de rotation dégrade (0,77).
- La racine devient plus fine et plus longue (allongement 4,9 à 5,2 contre 2,7 à 3,6).
- Vus de près, des tissus de cellules longues et parallèles, comme dans une vraie tige.
- Non mesuré, à suivre : de petits foyers d'auxine apparaissent sur les flancs.

Toujours rien ne monte (0 à 5 % des cellules au-dessus de la graine). Leçon : sans sol, la graine
n'est accrochée à rien. Les cellules ne font que se pousser entre elles, donc « monter » n'a pas
de sens physique : la colonne s'étire autour de son propre centre, et seul l'endroit où les
cellules se divisent décide de quel côté de la graine elle s'étend. Le sol (piste A2) n'est donc
pas un décor : c'est ce qui donne un point d'appui pour qu'une partie puisse pousser vers le haut.
(Réfuté le 2026-11-25 par le lot « sol et air », plus bas : l'appui ne suffit pas.)

Biais corrigé en route : l'axe de la cellule graine était tiré une fois pour toutes et toutes les
cellules en héritaient. Il est maintenant tiré de la graine numérique.

Audit des mécaniques (2026-11-25, demandé par Mickaël : se rapprocher du réel sans ajouter de
capacité). Corrigé :

1. La rotation tournait à pleine vitesse au moindre flux (direction seule). Elle est maintenant
   proportionnelle à la force du flux.
2. La diffusion suivait les quantités : une grosse cellule fuyait vers une petite aussi chargée.
   Elle suit les concentrations, sous forme d'un échange qui rapproche deux cellules de leur
   équilibre (stable, la masse est conservée).
3. Une cellule s'allongeait à volume constant, comme une pâte. Une vraie cellule s'allonge en
   prenant de l'eau : l'allongement ajoute du volume, la largeur ne change pas.
4. La cellule entière pivotait. Elle ne pivote plus : seule la direction de croissance de sa
   paroi tourne, et sa forme se construit par ses croissances successives (ellipsoïde quelconque,
   `geno_sim::shape`). Une cellule se coupe en deux moitiés en travers de sa longueur. Une
   croissance égale partout la rearrondit (l'eau pousse une paroi uniforme vers la sphère) ; sans
   cela les cellules fraîchement divisées restaient des disques plats.
6. Les divisions tombaient toutes ensemble tous les 20 pas. Chaque cellule se divise maintenant
   dès qu'elle est prête (par sa taille, ou par sa longueur).

Remesuré après correction (16 000 cellules sur GPU, `docs/images/Cellules allongées*.png`) :
alignement 0,84 à 0,86 sur trois graines contre 0,32 à 0,52 pour le témoin aux axes figés ;
cellules 2,7 fois plus longues que larges ; sans allongement, cellules presque rondes (1,7) et
racine plus fine. Toujours rien ne monte.

Point 5 de l'audit, corrigé ensuite (2026-11-25, validé par Mickaël : « le plus fidèle au
réel »). Le sens du transport ne vient plus de la gravité : chaque cellule porte une polarité de
ses pompes PIN (un vecteur de longueur au plus 1, nul dans la graine), et pompe son auxine vers
les voisines qui font face à ce côté. Les pompes se déplacent lentement (la cellule s'en
souvient) vers une cible faite de trois tirages, tous à l'œuvre dans chaque cellule (Bayer et
al. 2009) :

- vers les voisines les plus riches en auxine (Jönsson et al. 2006), qui l'emporte quand la
  cellule en contient peu ;
- dans le sens du flux qui la traverse déjà (canalisation, Mitchison 1980), qui l'emporte quand
  elle en contient beaucoup ;
- vers le bas, tiré par les grains lourds de la cellule (statolithes), avec une force du génome
  (`gravisense`, 0,3 par défaut, choisi par Mickaël).

Les équations exactes de Bayer 2009 sont dans un supplément non lu : la bascule entre les deux
premiers tirages (selon l'auxine de la cellule) est la forme la plus simple de ce que dit
l'article, à revérifier. Les pompes sont représentées par un seul vecteur par cellule (pas une
quantité par paroi) : approximation au premier ordre de la répartition de Jönsson. L'ancienne
règle est le cas particulier où les pompes seraient fixées vers le bas ; elle redonne les mêmes
mesures.

Mesuré (16 000 cellules sur GPU, génome qui allonge les cellules, trois graines) :

| Force de la gravité sur les pompes | Alignement (témoin) | Allongement de la racine |
|---|---|---|
| Ancienne règle | 0,86 à 0,90 (0,28 à 0,53) | 3,6 à 4,0 |
| 1 | 0,84 à 0,90 (0,28 à 0,53) | 3,3 à 3,5 |
| 0,3 (défaut) | 0,74 à 0,80 (0,32 à 0,53) | 1,9 |
| 0,1 ou 0 (juge, 1 024 cellules) | non mesuré | boule (1,1 à 1,3) |

Constat important : sans gravité, les pompes se polarisent (0,45 à 0,89) mais rien ne
s'organise, quel que soit le poids donné au flux. Toutes les cellules fabriquent l'auxine au même
rythme et aucune ne la fait disparaître : sans source ni puits, la canalisation n'a rien à
relier. L'ancienne règle fabriquait ce puits de force en bas. Dans une vraie graine, l'axe haut-bas
existe déjà dans l'embryon (hérité de la mère) ; il ne naît pas de rien. Un test l'enregistre
(`pumps_blind_to_gravity_make_no_column_yet`) et doit casser le jour où une source et un puits
émergeront.

Vérification : la comparaison GPU contre juge couvre les pompes (exacte sur 60 pas sur WARP, 30
sur la carte depuis le sol ; germination exacte sur WARP). L'alignement ne se voit pas sur les quelques centaines de cellules du juge : il
est mesuré sur la carte (`geno_gpu/tests/emergence.rs`, sauté sans carte graphique).

Effets sur la vérification : divisions à chaque pas, donc un tissu chaotique plus tôt. La
comparaison exacte GPU contre juge tient 60 pas sur un tissu, au-delà elle est statistique
(effectif à 1 %, forme, masse) ; la germination exacte n'est comparée que sur WARP (la carte
arrondit un peu moins finement). La longueur d'une cellule est calculée par rotations de Jacobi :
la formule directe était fausse de 0,2 % pour les cellules plates, et décidait des divisions.

Limites : le juge compare toutes les paires (petits tissus seulement) ;
la grille GPU grossit avec l'étirement maximal, donc le calcul ralentit.

Sol et air (2026-11-25, piste A2, contenu validé par Mickaël : ancrage et lumière sans capacité
nouvelle, graine juste sous la surface, frottement et dureté). Tout est de l'environnement
(`geno_sim::soil`), rien n'est une capacité de cellule :

- La terre remplit tout sous une surface plane, un rayon de division au-dessus du centre de la
  graine ; elle s'amincit sur un rayon de part et d'autre de la surface (aucun saut).
- Frottement solide : dans la terre, une cellule ne bouge que de ce que sa poussée dépasse ce
  que la terre supporte (`soil_grip`). Un premier essai en frottement visqueux (la terre prend
  une part fixe du mouvement) n'ancrait rien : la croissance est si lente que les cellules
  finissent par se pousser comme à l'air libre (graine déplacée de 1,57 contre 1,67).
- Dureté : une cellule dont les parois pressent sur la terre plutôt que sur d'autres cellules
  grandit plus lentement (`soil_hardness`). « Presser sur la terre » est estimé par le
  déséquilibre de ses voisines : entourée de tous côtés, elle n'est pas exposée ; seule, ou à la
  pointe d'une colonne, elle l'est.
- Lumière : pleine dans l'air, divisée par e à chaque `light_depth` de profondeur.

Les réglages par défaut (prise 0,02, dureté 0,3, lumière 1) sont choisis par Claude, sans chiffre
du réel.

Mesuré (juge, 1 024 cellules, trois graines) : la terre tient la graine (déplacée de 1,48 contre
2,54 à l'air libre), la dureté raccourcit la racine (22 contre 26,5 de profondeur), et **rien ne
sort de terre** : sur dix-huit essais (six sols, trois graines), au plus deux cellules dépassent
la surface. La leçon d'avant est donc réfutée. La racine ne grandit qu'à sa pointe, là où
l'auxine s'accumule ; le haut de la graine, vidé de son auxine, ne grandit pas, donc rien ne
pousse contre l'appui. Ce qui manque n'est pas un appui mais un second foyer de croissance en haut.
Un test l'enregistre (`nothing_comes_out_of_the_soil_yet`) et doit casser le jour où une tige
émergera.

Vérification : sur la carte, la dureté fait entrer une racine carrée et une division dans la
croissance ; la carte les arrondit moins finement, et une division y bascule d'un pas au pas 34
(identique sur 60 pas sans sol). La comparaison exacte tient 30 pas sur la carte, 60 sur WARP.

Lumière et auxine (2026-11-25, piste choisie par Mickaël). Une capacité de cellule : elle
fabrique de l'auxine partout, et davantage à la lumière (`light_production`, par unité de volume
en pleine lumière ; la lumière nourrit les sucres dont l'auxine est faite). Allumée dans le
génome par défaut à 0,03 (décision de Mickaël, 2026-11-25) : la plante de référence sort de terre.
Les tests du mécanisme de la racine tournent sans sol ni lumière (`on_their_own`).

Mesuré, juge (1 024 cellules, trois graines, génome à cellules rondes) :

| Gravité sur les pompes | Lumière → auxine | Cellules sorties de terre | Hauteur au-dessus du sol |
|---|---|---|---|
| 0,3 | 0 à 0,01 | 0 | aucune |
| 0,3 | 0,03 | 1 à 11 | 0,1 à 2,3 |
| 0,3 | 0,1 | 52 à 121 | 5 à 7 |
| 0,1 | 0,03 à 0,3 | 333 à 492 (un tiers à la moitié) | 10 à 12 |

Sur la carte, plus grand (`docs/images/Lumière et auxine*.png`) :

- Cellules rondes, gravité 0,1, lumière 0,03 : une masse ronde qui perce la surface (2 200 de
  28 500 cellules à l'air, jusqu'à 12,5 au-dessus, aussi large que haute), comme un tubercule.
- Cellules allongées, gravité 0,3, lumière 0,03 : une seule colonne épaisse qui traverse la
  surface, la racine en bas (auxine à sa pointe), le haut à 24 au-dessus du sol (4 600 de 27 800
  cellules à l'air). La plante grandit par ses deux bouts pour la première fois, mais en un seul
  corps épais : pas de tige distincte, pas de pointe en haut (l'auxine du haut est renvoyée vers
  le bas par les pompes : 0,3 à la pointe du haut contre 35 à celle de la racine).

Ce qui manque encore pour une tige : une pointe en haut où l'auxine reste. Les pompes, qui
penchent toutes vers le bas, vident le haut. Dans une vraie tige, l'auxine descend aussi, mais la
pointe de la tige garde son propre foyer (méristème, WUS/CLV3) et ses cellules ne réagissent pas
à l'auxine comme celles de la racine.

Vérification : la règle est comparée cellule par cellule sur le tissu de test, qui chevauche la
surface. La germination exacte sur WARP reste sans lumière : l'exponentielle de WARP diffère de
celle du processeur de quelques millionièmes, assez pour faire basculer une division au pas 1 300.

Observé sans le corriger : deux essais à grande taille sur la carte se sont arrêtés (attente du
GPU dépassée, puis soumission refusée). Cause probable : la grille qui grossit avec l'étirement
des cellules (limite déjà notée). À traiter avant de viser le million de cellules.

Mûrir (2026-11-25, capacité validée par Mickaël, signal choisi par lui : l'auxine seule, « jamais
de béquille »). Chaque cellule porte une jeunesse de 0 à 1, héritée à la division. À chaque pas
elle se rapproche lentement (`youth_rate`) de ce que demande l'auxine qu'elle contient (la moitié
pour `youth_half`) : elle mûrit là où l'auxine manque, et redevient jeune si l'auxine revient
(racines latérales, épaississement plus tard). Seule une cellule jeune (au-dessus de 0,5) se
divise ; une cellule mûre grandit et s'allonge encore. Éteinte dans le génome par défaut
(`youth_rate = 0`), en attendant la décision de Mickaël.

Mesuré sur la carte (génome à cellules allongées, lumière, sol, 20 000 à 30 000 cellules ;
`docs/images/Cellules qui mûrissent.png`) :

| Vitesse | Seuil | Profondeur de la racine | Cellules à l'air | Hauteur à l'air |
|---|---|---|---|---|
| sans maturation | | 50 | 4 600 | 24 |
| 0,001 à 0,01 | 0,3 | 48 à 50 | 3 300 à 4 000 | 22 à 23 |
| 0,001 à 0,01 | 1 | 67 à 81 | 280 à 560 | 15 à 22 |
| 0,001 à 0,01 | 3 | 112 à 137 | 15 à 30 | 4 à 6 |

- Le reste se fige : les divisions se concentrent à la pointe, où l'auxine s'accumule ; le tissu
  ancien près de la graine ne s'épaissit plus (rayon 11 à 16 contre 24 à la pointe), et la
  racine devient deux à trois fois plus longue pour le même nombre de cellules. Un test sur la
  carte l'enregistre (`maturing_cells_make_the_root_grow_from_its_tip` : 109 contre 44 à 16 000
  cellules).
- Le haut mûrit et la plante ne sort plus de terre, comme annoncé : les pompes le vident de son
  auxine. Cause manquante désignée : une pointe de tige tenue par son propre système (dans le
  réel, WUS/CLV3 et la cytokinine).
- La racine n'est pas plus fine : sa pointe jeune est aussi large qu'elle, parce que le maximum
  d'auxine couvre toute la pointe. Dans une vraie racine il est étroit, grâce au retour de
  l'auxine vers le haut par l'épiderme puis vers le centre (« fontaine inversée »). Deuxième cause
  manquante désignée.

Cytokinine de lumière (2026-11-25, choix laissé à Claude par Mickaël : « fais ce qui te semble le
plus pertinent »). Correction d'abord : Claude avait dit que la lumière ne garde pas la pointe de
tige jeune dans le réel. C'est inexact : dans le noir la pointe de tige reste endormie, et la
lumière la réveille, mais par la cytokinine (Pfeiffer et al. 2016, eLife, vérifié). D'où deux
ajouts, sur la cytokinine déjà présente :

- une cellule éclairée fabrique de la cytokinine (`ck_light`, par unité de volume en pleine
  lumière) ;
- la cytokinine garde une cellule jeune là où l'auxine est rare (même réponse que pour la
  croissance : `ck_half`, `ck_block`). Les deux hormones échangent donc leurs rôles entre la
  pointe de racine (auxine) et la pointe de tige (cytokinine), comme dans le réel.

Éteinte dans le génome par défaut (`ck_light = 0`).

Mesuré sur la carte (génome à cellules allongées, maturation 0,01 / 3, 25 000 à 30 000 cellules ;
`docs/images/Cytokinine de lumière, un cal.png`) : c'est tout ou rien.

| Cytokinine de lumière | Auxine qui la bloque | Cellules à l'air | Forme |
|---|---|---|---|
| 0,001 à 0,03 | 0,1 | 3 à 45 | le haut mûrit, rien ne sort |
| 0,001 à 0,003 | 1 | 3 à 122 | idem |
| 0,01 | 0,3 | 46 | idem |
| 0,01 | 1 | 18 500 sur 30 000 | une boule (hauteur 31, aussi large que haute) |

Quand elle est assez forte, toutes les cellules éclairées restent jeunes et le haut jaillit en
boule : un cal, exactement ce que donnent les cultures de Skoog et Miller avec beaucoup de
cytokinine. Ce n'est pas une tige : rien ne réserve la jeunesse à une pointe. Cause manquante
désignée : dans une vraie pointe de tige, les cellules souches retiennent leurs voisines (elles
émettent CLV3, qui éteint WUS autour) ; le foyer reste petit et le reste mûrit en tige. Autre
écart noté : toutes les cellules à l'air reçoivent la pleine lumière, sans ombre des cellules
du dessus. Un test enregistre la boule
(`light_made_cytokinin_wakes_the_top_into_a_ball_not_a_shoot`) et doit casser le jour où une
pointe se tiendra.

Sonde : un essai qui grossit très vite dépasse la capacité entre deux relevés et la carte
abandonne (« soumission refusée ») ; des relevés plus rapprochés l'évitent. La cause exacte dans
le moteur reste à diagnostiquer.

Ombre : une tige sort de terre (2026-11-25). Avant d'ajouter un signal de retenue, l'écart
d'environnement noté plus haut a été corrigé : une cellule placée au-dessus d'une autre lui fait
de l'ombre (`shade` : la lumière est divisée par e pour chaque unité de couverture ; la couverture
additionne, sur les voisines directes, à quel point chacune est à l'aplomb). C'est de
l'environnement, pas une capacité de cellule.

Mesuré sur la carte (cellules allongées, maturation 0,01 / 3, auxine bloquant la cytokinine à 1 ;
`docs/images/Une tige sort de terre.png`) :

| Cytokinine de lumière | Ombre | Cellules à l'air | Hauteur | Écart au centre |
|---|---|---|---|---|
| 0,01 | 0,3 à 3 | 2 à 26 | rien ne sort | |
| 0,03 | 1 | 20 100 sur 28 200 | 48 | 14 (masse) |
| 0,03 | 3 | 2 700 sur 26 100 | 61 | 8 (tige) |

Avec une ombre forte, seules les cellules du dessus restent éclairées, fabriquent de la
cytokinine et restent jeunes ; celles qu'elles laissent derrière elles, à l'ombre, mûrissent. Le
sommet jeune grimpe sur ce qu'il a déposé : un col étroit sort de terre, puis une couronne qui se
divise en lobes, pendant que la racine descend (85 à 106 de profondeur). Trois graines sur trois
(à 16 000 cellules : 375 à 1 800 cellules à l'air, 24 à 52 de haut pour 6 à 10 d'écart au centre ;
test `shaded_cells_mature_and_a_stem_rises_from_the_lit_top`). Première plante avec une tige et
une racine, sans qu'aucune règle ne dise « monte ».

Le signal de retenue (WUS/CLV3) n'a donc pas été nécessaire pour obtenir une tige : l'ombre joue
le rôle de repère spatial. Il reste la bonne piste pour la suite : la couronne s'élargit et se
lobe sans contrôle, et rien ne fixe encore la taille du foyer. Non mesuré : les lobes
(ramifications ? ébauches de feuilles ?), et la tenue à plus grande taille.

Plante de référence (2026-11-25, décision de Mickaël) : maturation (0,01 / 3), cytokinine de
lumière (0,03, bloquée par l'auxine à 1) et ombre (3) sont allumées dans le génome par défaut.
Constat en les allumant : avec l'ancien génome par défaut (peu exigeant en auxine, transport
lent), rien ne sortait de terre ; le génome par défaut reprend donc aussi les deux réglages avec
lesquels tout a été mesuré depuis la germination (`half_sat = 10`, `polar = 0.1`, choix de Claude).
Mesuré sur la carte, cellules rondes, 20 000 cellules : tige de 42 de haut pour 6 d'écart au
centre (2 200 cellules à l'air), racine de 92. L'allongement des cellules reste éteint par défaut.
Les tests de la racine tournent sur le génome d'avant la maturation (`frugal`).

Visionneuse (2026-11-25, demandée par Mickaël : « visualiser un maximum de choses »). Une page HTML
autonome montre la plante cellule par cellule, colorée au choix par l'auxine, la cytokinine, la
jeunesse, la lumière reçue (donc l'ombre), le sens et la force des pompes, la taille ; en entier
ou en coupe, relevé par relevé, avec la lecture d'une cellule au survol. Deux commandes :

    cargo run --release -p geno_gpu --example germinate -- sorties/releves 21000 14 max=20000
    python tools/viewer.py sorties/releves "sorties/Plante de référence.html"

Le dossier `sorties/` n'est pas versionné. C'est une sonde, pas le rendu 3D final (toujours
ouvert) : dessin en 2D, ronds à la place des ellipsoïdes, quelques dizaines de milliers de cellules.
La lumière reçue de chaque cellule est recalculée à l'export (`checks::light_on`, toutes les paires).

Vue 3D, première version (2026-11-25, `geno_view`). La plante pousse en direct dans une fenêtre :
chaque cellule est dessinée comme son vrai ellipsoïde (un carré face à la caméra par cellule, le
calcul du rayon dans le fragment : forme exacte, sans maillage), directement depuis les tampons
de la simulation, sans copie. Le sol est une nappe translucide à la surface ; les cellules sous
terre sont teintées.

- Lancer : `cargo run --release -p geno_view` (pour un essai par l'IA : le binaire construit,
  par `ecran-de-test.ps1`).
- Touches : espace met en pause ; 1 à 8 choisissent la couleur (lumière reçue, jeunesse, auxine,
  cytokinine, sens des pompes, force des pompes) ; C coupe la plante en deux pour voir dedans ;
  flèches haut et bas changent la vitesse ; F recadre et suit la plante.
- Souris : glisser à gauche tourne, glisser à droite monte et descend, la molette zoome.
- Le titre de la fenêtre donne la couleur affichée, le nombre de cellules et le pas.
- Sans fenêtre : `geno_view --capture image.png [steps=21000] [mode=1..8] [cut] [paramètre=valeur]`
  (`docs/images/Vue 3D, jeunesse.png`).

Pour l'affichage, la lumière reçue par chaque cellule est gardée dans la quatrième case de la
polarité des pompes (aucune règle ne la lit). `GpuSim` peut se construire sur un adaptateur
choisi par l'appelant et prête ses tampons (`on_adapter`, `drawn`).

Vérifié : hors écran sur WARP, une cellule connue apparaît à la bonne taille (au pixel près), de
la bonne forme une fois allongée, de la bonne couleur, et disparaît en coupe. Essai en fenêtre
sur l'écran de droite : 968 puis 1 834 cellules en quatre secondes, environ 480 pas par seconde.
Non vérifié par l'IA : l'image de la fenêtre elle-même (pas de capture de l'écran) et le confort
de la caméra.

Limites de cette version : pas de texte ni de légende dans la fenêtre (tout est dans le titre),
échelles d'auxine et de cytokinine fixes, pas d'ombres portées ni de niveaux de détail, capacité
de 131 072 cellules, une lecture des cellules par seconde pour le compte et le cadrage.

La carte qui abandonne : diagnostic (2026-11-25). Ce n'était ni la capacité ni la grille (un tissu
entièrement hors de la grille reste exact, test `matches_the_judge_cell_by_cell_far_out_of_the_grid`).
La chaîne, mesurée relevé par relevé sur la plante de référence puis reproduite à volonté sur une
boule de cytokinine :

1. des cellules s'entassent : 40 à 55 voisines au lieu d'une douzaine, enfoncées de plus d'un
   rayon les unes dans les autres ;
2. la diffusion ferme à chaque pas une part fixe de l'écart avec chaque voisine (`ck_diffusion`
   0,05) : au-delà de vingt voisines elle dépasse l'équilibre, au-delà de quarante elle diverge.
   La cytokinine devient négative (−14, puis −2 130, puis −3·10⁸ en 300 pas) ;
3. toutes les cellules touchées deviennent « jeunes » et se divisent en chaîne (41 500 cellules
   devenues 106 600 en 1 500 pas), jusqu'à des nombres infinis ; toutes les cellules tombent alors
   dans la même case de la grille et la carte décroche (« soumission refusée »).

Deux entassements, deux causes :

- Sous terre, le sol retenait toutes les cellules, y compris celles de l'intérieur de la racine,
  qui ne touchent aucune terre. Ne pouvant faire de place à leur croissance, elles s'empilaient
  (recouvrement de 1,1 rayon sur l'axe de la racine, 0,46 au bord, 0,16 à l'air). Corrigé : le sol
  ne retient une cellule qu'à la mesure de ce qu'elle touche de terre (la même estimation que pour
  la dureté). Remesuré : douze voisines partout dans la racine, 18 au plus sur la plante entière,
  et la plante sort toujours de terre. La racine s'élargit au lieu de s'empiler.
- Dans un tissu où tout se divise (la boule), une cellule écrasée par ses voisines continuait de
  grossir. Cause manquante désignée et validée par Mickaël : la pression des voisines freine la
  croissance (lot suivant).

Effets de la correction du sol sur les mesures d'avant : le seuil de la boule de cytokinine sans
ombre passe de 0,01 à 0,03 ; la dureté du sol par défaut (0,3) ne ralentit presque plus la racine
(24,2 de profondeur contre 24,5 en sol meuble, au lieu de 22,2 contre 26,5 : une partie de l'effet
venait de l'entassement) ; il faut une dureté de 3 pour 20,8. Un contrôle garde la plante de
référence (`the_reference_plant_does_not_pile_up` : aucune hormone négative, pas plus de voisines
que la diffusion n'en supporte ; mesure `checks::packing`).

La sonde `germinate` accepte `capacity=` et `first=` (premier relevé écrit), qui ont servi à
cerner le pas où tout bascule.

La couronne, mesurée (2026-11-25, trois graines, relevés tous les 500 pas, foyers de cellules
jeunes suivis d'un relevé à l'autre ; mesure `checks::foci`). Trois sortes de foyers à l'air :

- Une pointe : un foyer reste tout en haut (à moins de 2 du sommet) et monte régulièrement
  (1,3 à 1,4 par 500 pas). Elle vit de cytokinine (1,17 contre 0,17 d'auxine), en pleine lumière.
  Mais rien ne fixe sa taille : elle enfle et se vide, de moins de 10 à plus de 130 cellules.
- Des ramifications, pas des ébauches de feuilles : des morceaux de la pointe restent sur les
  épaules éclairées de la couronne, hors de l'axe (à 10 à 20 de l'axe pour une tige de 7 à 13 de
  rayon), y vivent 2 500 à 6 500 pas et montent à leur tour, plus lentement (0,7 à 1,1 par 500
  pas). Mêmes hormones que la pointe, jamais aplatis, jamais arrêtés, sans espacement régulier :
  ce sont des pointes secondaires. De 2 à 14 en même temps selon la graine.
- Inattendu : des foyers tenus par l'auxine (3 à 3,8, à l'ombre) au bas de la tige, qui
  descendent vers le sol (0,7 à 0,9 par 500 pas) en s'écartant de l'axe. L'auxine faite en haut
  s'accumule au collet : cela ressemble à des départs de racines adventives. Non étudié.

Rien ne distingue donc une feuille dans ce modèle : pas de tissu qui s'aplatit ni qui s'arrête.
Un test enregistre la taille qui erre (`the_tip_of_the_stem_has_no_steady_size_yet`) et doit
casser le jour où la pointe tiendra sa taille.

La pression freine la croissance (2026-11-25, capacité validée par Mickaël). Une cellule sent à
quel point ses voisines s'enfoncent en elle (la somme des recouvrements) et grandit d'autant
moins ; elle cesse de grandir quand cette somme atteint `1 / squeeze_hold` de son rayon. C'est la
loi de Lockhart (1965) réduite à sa conséquence : une cellule pousse sa paroi avec sa pression
interne, et ce qui appuie en face la retient. Allumée dans le génome par défaut à 1 (choix de
Claude, sans chiffre du réel).

Mesuré sur la carte :

| Frein de pression | Plante de référence à 24 000 pas | Boule (sans ombre) à 9 000 pas |
|---|---|---|
| 0 | 16 400 cellules, 1 600 à l'air | diverge, la carte décroche |
| 0,5 | 18 300 cellules, 3 100 à l'air | 101 600 cellules, 22 voisines au plus |
| 1 (défaut) | 11 300 cellules, 3 500 à l'air | 31 600 cellules, 18 voisines au plus |
| 2 | 5 500 cellules, 3 400 à l'air | 4 500 cellules, 17 voisines au plus |
| 4 | la graine reste à 4 cellules | |

- La boule ne s'emballe plus : elle grossit au rythme où sa surface peut reculer. Le contrôle
  d'entassement couvre aussi ce cas.
- La résistance du sol émerge : le sol retient les cellules du bord de la racine, qui compriment
  celles de l'intérieur, qui grandissent moins. La racine ralentit et la tige en profite. Plante
  de référence à 36 000 pas, trois graines : 24 000 à 31 000 cellules, tige de 76 à 78 de haut
  (7 600 à 12 000 cellules à l'air), racine de 87 de profondeur. Avant, au même effectif : tige
  de 65, racine de 164. Le réglage `soil_hardness` fait maintenant en partie double emploi.
- Trop fort (4), deux cellules filles nées l'une dans l'autre ne se séparent plus dans le sol et
  la graine ne démarre pas.
- La pointe de tige erre toujours (de 3 à 147 cellules) et laisse toujours des ramifications
  (4 à 22 foyers à l'air) : le frein de pression n'y change rien.

Vérification : la règle est comparée cellule par cellule sur les tissus de test. Sur 600 pas,
l'écart statistique entre la carte et le juge passe de moins de 1 % à 2,4 % en effectif (une
cellule un rien plus pressée se divise plus tard, donc les deux tissus se séparent plus tôt) ; la
tolérance du test long est portée à 3 %. Les tests de la racine et des cellules allongées
tournent sans frein de pression (génomes d'avant).

Recherche documentaire (2026-11-25, demandée par Mickaël) : `docs/Modèles scientifiques de
plantes.md`. Elle nuance la suite : dans tous les modèles publiés, la taille de la pointe de tige
tient à un repère de surface et à un relais qui monte (WUS), pas à un signal de retenue seul ; et
le maximum étroit de la racine y est obtenu en imposant le sens des pompes par tissu.

Le signal de retenue seul, mesuré (2026-11-25). Troisième substance du modèle (après l'auxine et
la cytokinine) : une cellule assez jeune pour se diviser l'émet, elle diffuse et s'efface, et elle
atténue ce que la cytokinine réclame pour garder une cellule jeune (la moitié CLV3 de la boucle
WUS / CLV3, sans relais). Elle n'agit pas sur la jeunesse tenue par l'auxine (la racine). Règle
dans le juge, recopiée sur la carte et comparée cellule par cellule ; éteinte dans le génome par
défaut à ce stade (`restraint_made` 0), parce que seule elle ne donne pas le résultat.

Soixante réglages (force et portée), puis trois graines sur les meilleurs :

| Signal | Ce que fait la pointe |
|---|---|
| Faible | rien ne change : le plus gros foyer erre toujours de 3 à plus de 100 cellules |
| Meilleur réglage trouvé (`restraint_made` 0,05, `restraint_decay` 0,1) | 9 à 35 cellules sur une graine, 4 à 64 et 6 à 140 sur les deux autres |
| Trois fois plus fort | aucune tige ne sort (une cellule à l'air après 40 000 pas) |

La fenêtre entre « sans effet » et « plus de tige » tient dans un facteur trois, et elle ne tient
pas d'une graine à l'autre. Le signal seul ne fixe donc pas la taille de la pointe.

Pourquoi, et ce n'est pas le cas prévu (« le centre du foyer mûrit avant ses bords ») : il n'y a
ni centre ni bord. Mesuré cellule par cellule, toute la tige a une jeunesse entre 0,3 et 0,6, et
92 à 99 % des cellules éclairées sont entre 0,4 et 0,6, collées au seuil de division (0,5). La
cytokinine est à peu près aussi abondante sur tout le sommet éclairé (1,2 à 1,5 sur huit rayons
autour du foyer) et ce qu'elle réclame vaut presque exactement le seuil. Un « foyer » est donc
l'ensemble des cellules qui se trouvent un cheveu au-dessus de 0,5 : il enfle et se vide au gré de
variations de 0,02. Le signal de retenue, mesuré, vaut partout pareil (0,070 à 0,073 du centre au
bord) : il déplace tout le monde ensemble par rapport au seuil, d'où le tout ou rien.

Première forme essayée et écartée : émission proportionnelle à la jeunesse. Comme toutes les
jeunesses valent environ 0,5, les cellules mûres émettaient autant que les jeunes.

Cause manquante désignée par la mesure : rien, dans la tige, ne sépare nettement une cellule
jeune d'une cellule mûre, ni ne désigne un endroit. C'est ce que la recherche attribue au relais
de type WUS et au repère de surface (section 2 et 5 de `docs/Modèles scientifiques de plantes.md`).

Outils : la sonde `report` (décrite plus bas) a servi à ces mesures. Les sondes acceptent tous
les paramètres du génome par leur nom (`Params::set`).

Le relais et le repère de surface (2026-11-25, cause validée par Mickaël sur proposition). La
boucle WUS / CLV3 entière, écrite en causes locales, quatre substances en tout :

- La cytokinine ne garde plus une cellule jeune par elle-même. Là où elle appelle (cytokinine
  abondante, auxine rare), la cellule fabrique un relais, qui passe de cellule en cellule, et
  c'est le relais qui tient les cellules jeunes (WUS). La racine n'est pas touchée : l'auxine y
  tient la jeunesse directement.
- Le signal de retenue est émis par les cellules de la peau qui reçoivent du relais, et il
  atténue l'appel de la cytokinine, donc la fabrication du relais (CLV3). Une cellule est « de la
  peau » dans la mesure où ses voisines sont toutes du même côté : la même estimation locale que
  pour ce qu'elle touche de terre. Aucune lumière n'entre dans ce repère.
- La cytokinine s'efface dix fois plus vite (`ck_decay` 0,01, `ck_light` 0,3) : elle ne porte
  plus qu'à quelques cellules de la peau éclairée qui la fabrique, et dit donc à une cellule à
  quelle profondeur elle se trouve.

Mesuré, dans l'ordre :

| Génome | Pointe de tige |
|---|---|
| Relais seul, cytokinine d'avant (longue portée) | une boule : 12 900 cellules jeunes d'un bloc |
| Relais seul, cytokinine courte | une pointe nette sur l'axe, qui enfle sans fin (1 400 cellules et ça continue) |
| Avec signal de retenue 0,015 | 500 à 700 cellules |
| Avec signal de retenue 0,03 (génome de référence) | 200 à 450 cellules |
| Avec signal de retenue 0,06 | 40 à 130 cellules |
| Dix fois le réglage de référence | aucune tige |

Le signal règle donc la taille de façon graduée, et il la tient : sur trois graines et une
plante de 65 000 cellules, 180 à 450 cellules pendant 30 000 pas (avant : de 3 à 147, sans
plancher ni plafond). La plante de référence à 16 000 cellules, trois graines : 3 900 à 4 200
cellules à l'air, tige de 74 à 76 de haut pour 10 à 12 de large, racine de 81 à 82 de profondeur.
Elle monte bien plus vite qu'avant (76 de haut à 16 000 cellules, contre 24 à 52).

Ce qui reste vrai et n'est pas réglé :

- La pointe varie encore d'un facteur 2 à 3 : elle se dédouble quand un morceau part sur le côté,
  puis regrossit.
- Les ramifications se multiplient : 1 foyer au départ, 39 à 54 à 35 000 cellules à l'air. Rien
  ne retient un bourgeon (dans le réel : l'auxine de la tige et le sucre, section 2 de la
  recherche). La pointe principale s'écarte de l'axe (8 à 12).
- À la peau éclairée, le relais se cale juste au seuil (0,9 pour un seuil de 1) : 86 à 96 % des
  cellules éclairées restent à moins de 0,1 du seuil de division. Le contraste jeune / mûr existe
  maintenant entre la pointe et le reste de la tige, pas à l'intérieur de la peau.
- Sans ombre, c'est toujours une boule.

Tests : `the_tip_of_the_stem_holds_its_size` (remplace le constat d'errance, cassé comme prévu)
et `without_the_restraint_signal_the_tip_keeps_swelling`. Le constat « le signal seul ne tient
pas la pointe » n'a plus de test : sans relais, ce génome n'existe plus (la cytokinine n'agit que
par lui) ; il reste écrit ci-dessus.

Relevés et visionneuse : `germinate` écrit deux colonnes de plus (signal de retenue, relais,
après la cytokinine) et la visionneuse les affiche ; les relevés d'avant ne se relisent plus. La
vue 3D les montre aussi (touches 7 et 8).

Outils pour juger seul (2026-11-25, demande de Mickaël : que l'IA se donne les moyens de voir
elle-même les problèmes, le but étant une plante visuellement convaincante) :

- La planche : `cargo run --release -p geno_view -- --sheet sorties/planches/nom.png [steps=24000]
  [shots=3] [paramètre=valeur]`. Une image, sans fenêtre : la plante en coupe, une ligne par âge,
  une colonne par couleur (lumière reçue, jeunesse, auxine, cytokinine, relais, signal de
  retenue). Les échelles des substances se règlent seules (98 cellules sur 100 dessous) et sont
  imprimées. Les images ne sont pas compressées (17 Mo) : elles vont dans `sorties/`, hors du
  dépôt.
- Le bilan : `cargo run --release -p geno_gpu --example report -- <pas> <relevés> [capacity=..]
  [profile=1] [paramètre=valeur]`. Une ligne par relevé : hauteur et largeur de la tige,
  profondeur et largeur de la racine, nombre de foyers jeunes à l'air, taille du plus gros et du
  plus haut, écart du plus haut à l'axe, jeunesse moyenne des cellules jeunes et des autres ;
  puis le profil du centre au bord du foyer le plus haut (mesure `checks::profile`), la coupe
  sous le sommet et trois coupes en travers de la tige (`checks::under`, `checks::across`).
- La vue 3D et `--capture` acceptent aussi les paramètres du génome par leur nom.
- Le film (2026-12-11, demande de Mickaël : voir planches et GIF à chaque changement) :
  `geno_view --film sorties/films/nom [steps=24000] [frames=48] [modes=2,9,10] [cut] [up=130]
  [down=70] [paramètre=valeur]` écrit une image par couleur tous les `steps/frames` pas, toutes
  cadrées pareil du début à la fin, pour comparer deux plantes. `python tools/Film.py gif ...`
  les met côte à côte en GIF, `python tools/Film.py board ...` en planche. Couleurs ajoutées à
  la vue : 9 sucre (lu comme TOR, même échelle pour toutes les plantes), 0 vaisseaux.

Ce que la première planche a montré, et que les chiffres seuls cachaient (plante de référence,
8 000, 16 000 et 24 000 pas) :

- Pas de pointe visible. Le relais est fort dans toute la partie aérienne (0,8 partout), le
  signal de retenue aussi, et la jeunesse y est presque uniforme : 0,53 en moyenne pour les
  cellules « jeunes », 0,36 à 0,48 pour les autres. La boucle cale toute la tige au seuil, pas
  seulement la peau. La taille du foyer est tenue (le test le mesure), mais ce foyer est
  l'ensemble des cellules un peu au-dessus de 0,5, pas un méristème distinct d'une tige mûre. Le
  résultat « la pointe tient sa taille » est donc vrai en nombre et pas encore à l'œil.
- Une silhouette de tubercule : la tige fait 86 de haut pour 23 de large à 18 000 cellules, la
  racine 55 de profondeur pour 20 de large. Ni tige ni racine fines.
- Presque aucune cellule éclairée : quelques cellules au sommet seulement reçoivent la lumière,
  tout le reste est dans l'ombre des voisines.
- La racine n'est jeune que sur sa calotte du bas, sur toute sa largeur, et elle penche.

Mesure préparatoire pour la racine (une graine, 7 400 cellules, avant le relais) : le maximum
d'auxine est déjà étroit en hauteur (10 cellules sur 2 de haut tiennent plus de la moitié du pic,
139 contre 0,3 dix rayons plus haut), mais la racine est très épaisse (rayon d'environ 12), toute
sa largeur est jeune sur 8 de haut, et près de la pointe l'auxine est plus forte au bord que dans
l'axe (23 contre 8), l'inverse plus haut (0,1 contre 0,5).

Contraste de la pointe, mesuré (2026-11-26, priorité choisie par Mickaël). Mesure : jeunesse
moyenne des cellules jeunes à l'air contre celle des autres (colonnes `youth_young` et
`youth_other` de la sonde `report`). Référence : 0,53 contre 0,36 à 0,48.

| Essai | Jeunes / autres | Pointe |
|---|---|---|
| Cytokinine qui ne répond qu'à la pleine lumière (`ck_half` 3 ou 10) | 0,54 à 0,56 / 0,28 à 0,30 | 124 à 1 400 cellules selon le signal |
| Relais plus fort (`relay_made` 0,05 ou 0,1) | 0,54 à 0,64 / 0,29 à 0,36 | 850 à 7 200 cellules, tige de 27 de large |
| Signal de retenue plus fort (jusqu'à dix fois) | inchangé | plus petite, puis aucune tige |
| Réponse au relais en interrupteur (puissance 4, essai non gardé) | 0,66 à 0,88 / 0,17 à 0,27 | tout ou rien : une boule de 3 500 à 10 000 cellules, ou aucune tige |

Aucun réglage ne donne le contraste : les cellules jeunes restent juste au-dessus du seuil. Une
réponse en interrupteur le donne, mais elle détruit le réglage gradué de la taille (boule ou
rien, sur neuf réglages), donc elle n'est pas la cause manquante à elle seule et n'a pas été
ajoutée. Ce que ces mesures désignent : le champ de relais est un dégradé doux sur toute la
largeur de la tige, sans rien qui sépare en profondeur l'endroit où il est fabriqué (sous la
peau, dans le réel) de l'endroit où il agit (au sommet).

Profils sous le sommet et en travers de la tige, mesurés (2026-11-26). La sonde `report` imprime
maintenant, couche par couche (une couche = un rayon de division), la coupe sous la cellule la
plus haute et trois coupes en travers de la tige (à 4 et 12 sous le sommet, et à mi-hauteur), de
l'axe vers le bord : jeunesse, lumière reçue, appartenance à la peau, auxine, cytokinine, signal
de retenue, relais, et la fabrication du relais (part de son maximum), pour séparer l'endroit où
il est fait de celui où il se trouve. Mesures `checks::under` et `checks::across`.

Plante de référence à 16 500 cellules (tige de 86 de haut), sous le sommet :

| Profondeur | Cytokinine | Fabrication du relais | Relais | Signal de retenue | Jeunesse |
|---|---|---|---|---|---|
| 0 (la peau) | 3,1 | 0,61 | 0,90 | 0,135 | 0,51 |
| 4 | 1,4 | 0,47 | 0,83 | 0,080 | 0,50 |
| 10 | 0,6 | 0,29 | 0,65 | 0,052 | 0,47 |
| 23 | 0,25 | 0,15 | 0,38 | 0,035 | 0,38 |
| mi-hauteur (43) | 0,14 | 0,09 | 0,22 | 0,023 | 0,27 |

En travers, à 4 sous le sommet, la tige a déjà un rayon de 10 et tout y est plat de l'axe au
bord : relais 0,84 à 0,85, jeunesse 0,48 à 0,52.

Écart avec Gruel 2016 (relais absent de la peau, fabriqué dans une bande à profondeur fixe, dans
un petit domaine) :

- Le relais est fabriqué le plus fort dans la peau elle-même, et de moins en moins en descendant,
  sans bande ni bord : encore un quart du maximum à 23 couches de profondeur.
- Le relais n'a pas d'endroit à lui : il vaut partout à peu près ce qui est fabriqué sur place.
  Il ne monte de nulle part.
- Chaque maillon répond en courbe douce et écrase le contraste : la cytokinine tombe de 12 fois
  entre le sommet et 23 couches plus bas, la fabrication de 4 fois, le relais de 2,4 fois, la
  jeunesse de 1,3 fois.
- Le signal de retenue ne pèse presque rien : 0,135 au sommet pour un demi-effet à 1, soit 4 à
  12 % de fabrication en moins. Il règle la taille seulement parce que tout est au seuil.
- Il ne vient pas surtout de la peau : l'estimation « cellule de la peau » vaut 0,06 à 0,18 pour
  une cellule de l'intérieur (0,5 à 0,8 à la peau), et les cellules de l'intérieur sont bien plus
  nombreuses. Dans la coupe à 4 sous le sommet, elles émettent environ les deux tiers du signal.
  Et il porte plus loin que la cytokinine (il perd un facteur 2,7 en dix couches, elle 5,5), à
  l'inverse de Gruel où le répresseur est le signal court.
- Rien ne distingue le centre du flanc : pas de domaine au milieu du dôme.

Vérifié par les réglages seuls, sans règle nouvelle (quinze essais, bilan et planche) :

| Essai | Fabrication sous le sommet | Relais, jeunesse | Plante |
|---|---|---|---|
| Signal de retenue 3 à 30 fois plus fort, relais 1 à 10 fois | plate ou décroissante, jamais en bande | plats | aucune tige, ou une boule (35 de large pour 38 de haut) |
| Signal de retenue court et fort (efface dix fois plus vite, fabriqué 30 à 300 fois plus) | une bande apparaît : 0,10 à la peau, 0,18 à quatre couches, 0,10 à treize | toujours plats (relais 0,73 à 0,79 sur dix couches) | un dôme qui sort à peine (11 de haut), ou une boule |

Un signal court creuse donc bien le relais hors de la peau, comme chez Gruel, mais la bande fait
dix couches d'épaisseur sur toute la largeur de la tige, le relais s'y étale, et la plante reste
en tout ou rien. La bande ne suffit pas : il manque ce qui fait d'un champ doux un domaine à bords
nets et de taille propre.

Cause que l'écart désigne, proposée à Mickaël (pas ajoutée) : le relais entretient sa propre
fabrication. Dans le réel, WUS éteint les freins de la réponse à la cytokinine (les gènes ARR de
type A), donc une cellule qui tient du relais entend mieux la cytokinine et en fabrique davantage
(Leibfried 2005, Gordon 2009 ; section 2 de la recherche). Avec le signal de retenue qui porte
plus loin, c'est un couple activateur / inhibiteur : il donne une tache de taille propre au lieu
d'un dégradé (Fujita 2011). Notre boucle a l'inhibiteur, pas l'auto-entretien. La réponse en
interrupteur essayée plus haut durcissait la lecture d'un champ resté doux ; ici c'est le champ
lui-même qui se concentre. Défaut à corriger dans le même lot : le signal de retenue émis par
l'intérieur.

Décision de Mickaël (2026-11-26) : ajouter l'auto-entretien du relais, et corriger d'abord, seul,
le signal de retenue émis par l'intérieur.

La peau seule émet le signal de retenue (2026-11-26). « Être de la peau » a maintenant sa propre
estimation (`rules::skin`) : à quel point les directions des voisines s'accordent au-delà de ce
que donne le hasard (le cosinus moyen entre deux voisines). Elle vaut exactement zéro pour une
cellule entourée, même inégalement, 0,1 à 0,3 sur un flanc, 1 au bout d'une colonne. Ce que la
cellule touche de terre garde l'ancienne estimation (`rules::exposed`), choix de Claude : appliquée
au sol, la nouvelle ne retenait plus la graine (déplacée de 3,0 contre 2,5 à l'air libre), et un
dixième de prise à l'intérieur d'une racine ne fausse rien de mesuré.

Mesuré (une graine, 30 000 pas) : le signal règle toujours la taille de façon graduée.

| Signal de retenue | Pointe (cellules) | Tige à 30 000 pas |
|---|---|---|
| 0,03 (ancien réglage) | 500 à 1 000 | 116 de haut, 29 de large |
| 0,06 | 320 à 670 | 119 de haut, 24 de large |
| 0,1 (nouveau réglage de référence) | 140 à 310 | 98 de haut, 18 de large |
| 0,2 | aucune tige | |

Le contraste ne change pas (jeunes 0,52 à 0,53, autres 0,35), comme attendu : la correction ôte un
défaut, elle n'est pas la cause manquante. La tige est un peu plus fine (18 de large contre 20 à
24 au même âge).

Le relais entretient sa fabrication (2026-11-26, cause validée par Mickaël). Une cellule a des
freins sur sa réponse à la cytokinine, et le relais qu'elle tient les lève : sans relais, il lui
faut `1 + ck_brake` fois plus de cytokinine pour répondre à moitié ; la moitié des freins est
levée quand le relais atteint `relay_frees`. Réponse en courbe douce, sans interrupteur. Elle vaut
pour tout ce que la cytokinine fait à la cellule (relais et croissance). Règle dans le juge,
recopiée sur la carte, comparée cellule par cellule. Éteinte dans le génome par défaut
(`ck_brake` 0) en attendant la décision de Mickaël : elle donne la pointe visible, pas encore la
taille tenue.

Mesuré (une graine, freins à 10, relais fabriqué à 0,1 ; bilan et planche
`sorties/planches/Auto-entretien.png`) :

| | Sans auto-entretien | Avec (signal de retenue 0,45) |
|---|---|---|
| Jeunesse, 4 sous le sommet / à mi-hauteur | 0,52 / 0,31 | 0,63 / 0,19 |
| Relais, 4 sous le sommet / à mi-hauteur | 0,93 / 0,27 (3,5 fois) | 1,48 / 0,13 (11 fois) |
| Jeunes / autres cellules à l'air | 0,53 / 0,35 | 0,58 / 0,25 |
| Foyers jeunes à l'air | 4 à 11, des ramifications | 1 ou 2, le plus gros sur l'axe (écart 0,6) |

- La pointe se voit : à la planche, une calotte jeune au sommet et une tige mûre dessous, le
  relais rassemblé en haut, le signal de retenue en écorce sur la peau.
- Une seule pointe, sur l'axe : les ramifications ont disparu.
- La taille n'est plus tenue : la calotte occupe toute la largeur de la tige et grossit avec elle
  (460, 840, 1 430, 1 540 cellules de 15 000 à 30 000 pas). En travers, tout reste plat de l'axe
  au bord : rien ne distingue encore le centre du flanc.
- Le signal de retenue règle la taille sur une fenêtre étroite : 3 000 cellules à 0,3, 1 500 à
  0,45, 960 à 0,6, aucune tige à 0,8 (la jeune pousse, toute en peau, s'éteint avant de sortir).
  Un signal plus court (efface sept fois plus vite) ne change rien.
- La silhouette empire : la partie aérienne est un bulbe (23 de large pour 56 de haut), plus
  large que le collet.

Tests : `a_cell_that_holds_relay_hears_cytokinin_better` (juge) et
`a_relay_that_sustains_its_own_making_sets_a_young_tip_apart_from_the_stem` (carte).

Décision de Mickaël (2026-11-26) : l'auto-entretien reste éteint, la silhouette d'abord.

La silhouette, mesurée (2026-11-26). Le bilan imprime maintenant, à chaque relevé, la tige et la
racine en six tranches (largeur, part de cellules jeunes, rayon moyen des cellules, allongement,
orientation de leur grand axe), et la part de leurs voisines que les cellules mûres de la tige ont
gardée sur les 1 000 derniers pas (mesure `checks::kept_neighbours`).

Plante de référence, une graine :

- La pointe tient sa largeur : rayon 9 à 11 à quatre couches sous le sommet, de 16 000 à 36 000
  pas. Ce n'est donc pas la pointe qui épaissit la tige dans ce génome (avec l'auto-entretien, si :
  9 puis 14).
- Sous la pointe, la tige gonfle : rayon 14 à 16, une fois et demie la pointe. Les cellules qui
  mûrissent finissent de grossir en rond (rayon moyen 0,86 dans la tranche du sommet, 1,00
  dessous), ce qui élargit autant que cela allonge.
- Proportions : 118 de haut pour 32 de large à 36 000 pas, soit une quinzaine de cellules en
  travers. Ce nombre de cellules en travers n'est pas loin du réel (une jeune tige en compte une
  dizaine, chiffre de mémoire, non relu). Ce qui manque est la longueur.

Dans une vraie tige, la longueur vient des cellules qui s'allongent dans l'axe en quittant la
pointe (dix à cent fois leur largeur). Cette capacité existe ici (cellules allongées, éteinte par
défaut). Essayée sur la plante de référence, par réglages seuls :

| Cellules mûres | Allongement, orientation | Tige au même âge (≈ 5 000 cellules à l'air) |
|---|---|---|
| Rondes (référence) | 1,2 fois, sans orientation | 73 de haut, 17 à 20 de large |
| Allongées (plafond 2,25) | 2,8 fois plus longues que larges, verticales à 0,95 | 75 de haut, 22 de large |
| Très allongées (plafond 4) | 5,2 fois, verticales à 0,90 à 0,95 | 75 de haut, 28 de large |

Des cellules cinq fois plus longues que larges, bien verticales, ne font pas monter la tige : elles
l'élargissent. Le tissu se comporte comme un liquide. Mesure directe : les cellules mûres de la
tige perdent 5 à 22 % de leurs voisines en 1 000 pas (référence : 0,78, 0,89, 0,95 gardées selon
l'âge ; cellules allongées : 0,60, 0,87, 0,91). Dans une plante, c'est zéro : les cellules sont
collées par leurs parois et ne glissent jamais (section 4 de la recherche). Une adhérence plus
forte (réglage) ne tient les voisines qu'en étouffant la croissance : trois fois plus forte, la
plante fait 38 de haut avec 650 cellules à l'air et glisse encore (0,93) ; dix fois, rien ne sort
(4,7 de haut).

Cause que l'écart désigne, proposée à Mickaël (pas ajoutée) : les cellules ne sont pas collées.
Tant qu'elles glissent, la forme d'un organe ne peut pas venir de la croissance de ses cellules :
tout allongement s'écoule sur les côtés. C'est la cause numéro 5 de la recherche (« voisines
permanentes »), devenue la première. Elle touche le cœur du moteur (liste de voisines par cellule,
division, forces) : à décider avant d'écrire.

Les voisines permanentes, en prototype dans le juge (2026-11-26, décision de Mickaël : cette
cause, et d'abord dans le juge seul). `geno_sim/src/bonds.rs` : un lien naît à la division entre
les deux filles, n'est jamais refait, et quand une cellule liée se divise chaque lien va à la fille
qui touche la voisine (aux deux si les deux la touchent). Deux cellules liées se tirent dès qu'un
vide les sépare, sans limite de distance ; deux cellules qui se touchent sans lien ne collent
plus. Le moteur de la carte n'est pas touché (`Reference::glued`, éteint par défaut). Sonde :
`cargo run --release -p geno_sim --example glue -- <pas> <relevés> <force> [touch=] [paramètres]`,
une seconde par essai.

Verdict : tel quel, cela ne marche pas, et la mesure dit pourquoi.

| Partage des liens à la division | Liens par cellule | Liens entre cellules qui ne se touchent plus | Pression (la croissance s'arrête à 1) | Plante à 12 000 pas |
|---|---|---|---|---|
| Sans liens (référence) | 0 | | 0,37 | 2 048 cellules, tige 24 de haut |
| Fille qui touche (portée 1,2) | 4 | 2 à 6 % | 0,42 | pareille, glisse autant (0,79 à 0,96 gardées) |
| Fille proche (portée 1,5), liens forts | 9 à 10 | 26 % | 0,88 | 330 cellules, rien à l'air |
| Fille proche (portée 1,5), liens quatre fois plus faibles | 10 | 34 % | 0,61 | 430 cellules, tige 9 de haut |
| Par la coupe (la voisine que la nouvelle paroi traverse) | 10 à 12 | 35 à 50 % | 0,9 à 1,9 | 60 à 400 cellules, rien à l'air |

- Avec le seul contact, une cellule ne garde que 4 liens : des sphères ne remplissent pas la place
  de leur mère, un quart seulement des voisines touche les deux filles. Un tissu réel en a une
  douzaine. Quatre liens ne tiennent rien.
- Dès qu'on en donne une dizaine, le tissu s'écrase lui-même. Un tiers à la moitié des liens
  relient des cellules qui ne se touchent plus, une troisième s'étant glissée entre elles : ce ne
  sont plus des parois, ce sont des élastiques tendus à travers le tissu. Même avec peu de liens
  distendus (10 %, liens forts), la pression double.
- La direction est pourtant la bonne : dans le seul essai où le tissu lié pousse (cellules
  allongées, portée 1,5, liens faibles), la tige est plus fine à hauteur égale (16,5 de haut pour
  7,8 de large et 155 cellules à l'air, contre 17,8 pour 10,3 et 395 cellules sans liens).

Ce que l'écart désigne : un lien sans longueur propre n'est pas une paroi. Dans une plante, deux
voisines sont tenues à la distance où leur paroi commune a été posée, et cette paroi cède sous la
pression quand le tissu grandit (c'est par là que l'auxine fait pousser). Ici le lien veut toujours
ramener les deux cellules au contact : une dizaine de liens par cellule ne peuvent pas tous être
satisfaits à la fois dans un empilement de sphères, d'où une tension permanente que les
recouvrements compensent, et la croissance s'arrête. Il manque au lien sa longueur de repos, et à
cette longueur de céder. Pas ajouté : à décider avec Mickaël.

La paroi qui cède (2026-11-26, décision de Mickaël). Chaque lien retient maintenant l'écart où la
paroi a été posée (à la division, là où se tiennent les deux cellules), ne tire que si on l'étire
au-delà, et, étiré plus qu'il ne tient, s'allonge pour de bon (`bonds::Glue` : force, seuil
`hold`, vitesse `creep`). Une variante ne cède que dans le sens où les deux cellules poussent et
tient en travers (`across`, le rôle des fibres de cellulose). Les liens d'avant (sans longueur
propre) sont remplacés, leur verdict reste ci-dessus.

Génome à cellules allongées, 14 000 pas, plafond de 2 048 cellules, une dizaine de liens par
cellule (portée 1,5) :

| Parois | Cellules à l'air | Tige (haut, large) | Voisines gardées | Pression |
|---|---|---|---|---|
| Aucune (référence) | 1 050 | 38, 15 | 0,95 | 0,26 |
| Qui cèdent, souples | 1 320 à 1 360 | 35, 19 à 20 | 0,96 à 0,97 | 0,30 à 0,34 |
| Qui cèdent, raides | 1 250 à 1 400 | 27 à 33, 15 à 19 | 0,94 à 0,98 | 0,58 à 0,68 |
| Qui tiennent davantage (seuil 0,05), raides, cession rapide | 27 | 6, 6 | 1,00 | 0,82 |
| Qui ne cèdent que dans le sens de croissance, souples | 1 360 à 1 390 | 37 à 41, 18 à 19 | 0,96 à 0,98 | 0,30 |
| Qui ne cèdent que dans le sens de croissance, raides | 1 100 à 1 320 | 25 à 32, 14 à 19 | 0,92 à 0,96 | 0,61 à 0,66 |

- L'étouffement est levé : la plante atteint son plafond dans presque tous les réglages. C'était
  bien la longueur de repos qui manquait pour que le tissu lié puisse grandir.
- La silhouette ne change pas : la tige n'est pas plus fine, plutôt plus large à hauteur égale.
  Une paroi qui cède assez pour laisser grandir laisse aussi couler, et faire tenir le travers
  n'y change rien de mesurable.
- Les voisines gardées montent peu (0,96 à 0,98 contre 0,95) : la mesure ne voit que les
  contacts, et un tiers des liens relient toujours des cellules qui ne se touchent pas.

Limites de cet essai, à ne pas oublier : à 2 048 cellules la tige fait une dizaine de cellules de
large pour une vingtaine de haut, ce n'est pas encore une tige (sur la carte : 118 pour 32) ; et
les liens ne viennent que du lignage, avec des sphères qui ne remplissent pas la place de leur
mère. Trois formes de lien essayées (élastique, paroi qui cède, paroi qui cède dans un sens) :
aucune ne donne une tige plus fine. Ce prototype n'est donc pas à porter sur la carte en l'état.

Piège rencontré cinq fois ce jour, et d'abord mal attribué : les tests de
`geno_gpu/tests/emergence.rs` ne finissaient pas (plus d'une heure au lieu de 4 minutes), et
`check.ps1` finissait rouge sans dire pourquoi. La carte occupée par un autre programme (un
entraînement d'images, carte à 90 %) a été accusée ; le blocage est revenu carte libre. Vu de près :
sept tests finis, un seul fil tournant à vide sur un cœur, hors de la carte. La cause est dans le
test : plusieurs plantes poussaient en même temps dans le même programme, et la garde ne couvrait
que la création de l'accès à la carte. Corrigé : une plante à la fois (209 s à la suite contre
243 s côte à côte, donc sans coût). Vérification complète verte ensuite, tests d'émergence compris,
ce qui valide aussi le lot des parois. Une carte occupée ralentit toujours les mesures.

Prochaine étape, décidée par Mickaël (2026-11-26) : la pointe d'abord. Le prototype des parois
reste dans le juge, éteint. Reprendre la taille de la pointe avec l'auto-entretien (la calotte
aussi large que la tige, et qui grossit), puis la fontaine inversée de la racine. Ce travail se
mesure sur la carte : la relancer libre, et commencer par repasser `check.ps1` en entier.

### La pointe avec auto-entretien : mesurée, la boucle tient un niveau, pas une largeur (2026-11-26)

Sonde `report 24000 8 profile=1 ck_brake=10 relay_made=0.1 restraint_made=0.45` et planche
`geno_view --sheet` aux mêmes réglages. Constats chiffrés, aucun changement de code :

- La partie aérienne est un bulbe, pas une tige : largeur 10, 14, 17 puis 20 (pas 15000 à 24000),
  calotte jeune de 538, 722, 1152 puis 1418 cellules. La calotte, c'est tout ce qui se trouve à
  moins de dix couches du sommet, sur toute la largeur.
- En travers, tout est plat : relais 1,46 au centre contre 1,25 au bord, fabrication 0,17 partout.
  Rien ne distingue le flanc du centre.
- Le signal de retenue est une coquille : 0,9 sur la peau, 0,2 au centre, et le centre en reçoit de
  moins en moins à mesure que le bulbe s'élargit (0,34 puis 0,21). Sa portée est d'une à deux
  cellules.
- Portée allongée, essayée par les réglages seuls : `restraint_decay=0.003` donne soit le même
  gonflement (fabrication 0,05 : calotte 152 à 1768), soit plus de tige du tout (0,15). La portée
  n'est donc pas la cause. (`restraint_diffusion=0.5` fait tout exploser en boule, sans doute hors
  du domaine stable de la diffusion : essai sans valeur.)
- Avec les cellules qui s'allongent (génome étiré) : tige plus haute (66 pour 28 de large), calotte
  qui plafonne vers 1500 à 1600 cellules, mais la largeur monte encore (22, 25, 28).
- Les cellules du dôme pointent dans tous les sens (0,63, le hasard vaut 0,5), celles de la tige
  mûre sont dressées (0,95) ; l'auxine est basse et plate dans toute la partie aérienne (0,1 à 0,3).

Lecture : un relais qui s'entretient lui-même avance comme un front, jusqu'où la cytokinine
suffit, et la cytokinine vient de toute la peau éclairée, flancs compris. La boucle règle le
niveau du relais, pas l'étendue de la zone jeune. Dans le réel, la largeur du dôme n'est pas tenue
par cette boucle seule (Gruel 2016 : le domaine s'élargit avec le dôme) : les cellules du flanc
quittent la pointe, là où l'auxine s'accumule dans la peau. Ici, aucune auxine ne marque le flanc.
La cause à ajouter reste à choisir avec Mickaël.

Décision de Mickaël (2026-11-26) : la cause à ajouter est la sortie du flanc par l'auxine. Avant
toute règle, quatre essais par les réglages seuls (pas 18000, coupe à 4 sous le sommet) :

| Essai | Auxine au centre | Auxine sur la peau | Calotte | Largeur |
|---|---|---|---|---|
| Référence (auto-entretien) | 0,16 | 0,11 | 722 | 14 |
| Sans gravité des pompes (`gravisense=0`) | 1,4 | 1,4 | 4293 | 27 |
| Sans pompes (`polar=0`) | 1,7 | 1,9 | 3785 | 27 |
| Pompes vers le plus riche seulement (`pin_switch=1000 gravisense=0`) | 0,84 | 0,3 | 2085 | 19 |
| Dix fois plus d'auxine à la lumière (`light_production=0.3`) | 0,8 | 1,2 | 1504 | 21 |

Deux obstacles, mesurés :

1. La peau de la pointe ne garde pas son auxine. Elle la fabrique à la lumière, mais les pompes
   l'envoient vers l'intérieur puis vers le bas (une cellule de peau n'a de voisines que d'un côté,
   donc « vers les voisines les plus riches » pointe vers l'intérieur). Dans le réel, la peau
   retient l'auxine (transporteurs d'entrée AUX1/LAX de l'épiderme, Reinhardt 2003, Bainbridge 2008).
2. Quand l'auxine est là, elle fait l'inverse de ce qu'il faut : plus d'auxine donne une calotte
   plus grosse, parce que dans le modèle l'auxine garde jeune partout (la logique de la racine,
   `youth_half`). Dans le réel les rôles s'échangent : en pointe de tige l'auxine fait quitter
   l'état jeune (organes), et le relais (WUS) y émousse la réponse à l'auxine (Ma et al. 2019).
   Une cellule doit donc savoir si elle est de tige ou de racine, ce que rien ne porte aujourd'hui.

Aucune règle ajoutée : le second point touche à l'état d'une cellule, il se décide avec Mickaël.

Décision de Mickaël (2026-11-26) : la cellule lit l'auxine par le niveau (l'auxine ne garde jeune
qu'à la dose d'un bout de racine). Essayé d'abord sans code, par `youth_half=10` au lieu de 3
(0,09 d'appel à la dose d'une tige, 0,67 à celle d'un bout de racine) :

| Réglages (avec `youth_half=10`) | Résultat au pas 24000 |
|---|---|
| Génome par défaut | aucune tige, racine seule (183 cellules) |
| Auto-entretien, `restraint_made=0.45` | aucune tige (186 cellules) |
| Idem, `ck_brake=3` | aucune tige (296 cellules) |
| Idem, `restraint_made` de 0,2 à 0,4 | boule jeune de 4600 à 7700 cellules, carte pleine dès le pas 12000 |

Ce que cela révèle : aujourd'hui la pointe de tige naît et tient grâce à l'auxine qui garde jeune
(la logique de la racine), pas grâce à la boucle relais et retenue. Laissée seule, la boucle est en
tout ou rien : rien du tout à 0,45 de retenue, une boule qui envahit tout à 0,4. Elle ne règle
aucune taille. La fenêtre étroite déjà notée plus haut (0,3 à 0,6) était le même défaut, masqué par
l'auxine. Tant que la boucle n'a pas d'état stable intermédiaire, ni la sortie du flanc ni la
lecture par seuil ne peuvent être jugées : aucune règle n'a été ajoutée, le code est inchangé.

Piste suivante, à valider : étudier la boucle seule dans le juge, sur un bloc de cellules qui ne
pousse pas (peau éclairée d'un côté), et chercher pourquoi elle n'a pas d'état stable, en la
comparant à Gruel 2016, où le relais ne s'entretient pas lui-même et où le domaine est borné par
deux signaux de la peau de portées différentes.

### La boucle relais et retenue seule, sur un tissu figé (2026-11-26)

Sonde du juge `cargo run --release -p geno_sim --example relay_loop -- <pas> <rayon> <hauteur>
[dome=1] [start=…] [paramètre=valeur]` : une colonne de cellules tassées au hasard, en l'air,
éclairée d'en haut, qui ne pousse, ne bouge ni ne se divise, sans auxine. Dix secondes par essai,
sans carte. Elle redonne le profil de la plante (relais plat en travers, jeune sur une dizaine de
couches), donc ce profil vient de la boucle et non de la croissance. Réglages : `ck_brake=10
relay_made=0.1`, 3000 pas.

| Question | Mesure | Réponse |
|---|---|---|
| Deux états stables ? | départ à relais 0 ou 5 : résultat identique au chiffre près | non, un seul état, aucune mémoire |
| Effet de seuil ? | `restraint_made` 0, 0,45, 1,5, 5 : 650, 475, 231, 0 cellules jeunes sur 972 ; relais sous le sommet 3,6, 2,2, 1,3, 0,65 | non, le niveau glisse en douceur |
| Sent-elle la largeur ? | rayon 3, 5, 8 : 189, 475, 1257 cellules jeunes, soit la moitié du tissu à chaque fois | non, aucune |
| Le frein suit-il la taille ? | retenue sous le sommet 0,60, 0,30, 0,17 quand le rayon passe de 3 à 8 | à l'envers : plus large, moins freiné |
| Et avec un sommet arrondi ? | mêmes tendances (retenue 0,92, 0,58, 0,39) | la forme ne change rien |
| Et une retenue à longue portée ? | `restraint_decay=0.0003` : retenue uniforme mais 1,23, 0,77, 0,61 selon le rayon | toujours à l'envers |

Lecture :

- La boucle règle un niveau de relais, le même tout le long d'une peau éclairée. Le « tout ou
  rien » vu sur la plante n'est pas dans la boucle : c'est ce niveau uniforme qui passe d'un côté
  ou de l'autre du seuil de jeunesse, et la croissance fait le reste.
- La profondeur de la zone jeune est fixée par la portée de la cytokinine. La largeur n'est fixée
  par rien : dans un tissu uniforme le long de sa peau, aucune boucle de ce genre ne peut la
  sentir (c'est vrai aussi du modèle de Gruel, dont le domaine s'élargit avec le dôme).
- Défaut propre au modèle : la retenue est faite par la surface et perdue dans le volume, et la
  lecture « peau » faiblit sur une surface plate. Une pointe qui grossit est donc de moins en
  moins freinée : la boucle pousse au gonflement au lieu de le contenir.

Conséquence : la largeur de la pointe ne viendra pas de cette boucle. Elle doit venir du flanc
(décision A1 de Mickaël : les cellules du flanc sortent par l'auxine), ce qui demande ensemble :
une peau qui garde son auxine, une auxine qui ne garde jeune qu'à la dose d'un bout de racine, et
un relais qui porte seul la pointe. Le bloc figé sert de banc d'essai rapide pour ce réglage
(y remettre l'auxine : `light_production`, `production`).

### Le flanc sur le dôme figé : la peau peut garder son auxine, mais rien ne distingue le flanc (2026-11-26)

Même sonde `relay_loop`, avec `dome=1`, l'auxine remise (`production=0.001 light_production=0.03`)
et deux colonnes de plus (jeunesse, auxine), plus une ligne sur l'auxine de la peau éclairée. Le
dôme figé redonne la plante : peau à 0,07 à 0,11 d'auxine contre 0,2 à l'intérieur.

Cause trouvée de la fuite : une cellule place ses pompes « vers les voisines les plus riches » en
additionnant ce que tiennent ses voisines. Une cellule de peau n'a de voisines que d'un côté, donc
elle pompe vers l'intérieur même quand elles tiennent toutes la même chose. Prototype dans le juge,
éteint par défaut : `pin_fair` (0 à 1) fait lire seulement les écarts entre voisines (un vrai
gradient). Test : `a_skin_cell_reading_fairly_does_not_pump_toward_neighbours_that_hold_the_same`.

| Réglage (dôme de rayon 6, 6000 pas) | Auxine peau du flanc | Auxine au centre | Relais centre / flanc à 1 sous le sommet |
|---|---|---|---|
| `pin_fair=0` (actuel) | 0,06 à 0,11 | 0,2 | 2,04 / 1,82 |
| `pin_fair=1` | 0,22 à 0,25 | 0,19 | 1,99 / 1,74 |
| `pin_fair=1 gravisense=0.03` | 0,42 | 0,37 | 1,59 / 1,40 |

Verdict : la peau garde son auxine avec la lecture équitable, mais l'auxine reste plate en travers
et le relais aussi. Rien ne fait du flanc un endroit à part : la gravité des pompes domine
partout et emporte tout vers le bas. La baisse de la zone jeune vue à `gravisense=0.03` (271
cellules contre 511) est un artefact du banc : la colonne est fermée en bas, l'auxine s'y entasse
et remonte ; elle raccourcit la zone jeune, elle ne l'amincit pas.

Ce que cela désigne : dans le réel, le flanc devient un endroit à part parce que l'auxine s'y
rassemble en taches dans la peau (les pompes de la peau se tournent les unes vers les autres),
et chaque tache est le départ d'un organe. La sortie du flanc, c'est donc la naissance des
feuilles : un chantier entier, pas un réglage. Briques déjà là : le banc figé et `pin_fair`.
Limites du banc à lever avant : lui donner un puits en bas (une racine qui boit l'auxine), et
mesurer l'auxine cellule par cellule sur la peau, pas par couche.

### La racine : pas de fontaine inversée, toutes les pompes pointent vers le bas (2026-11-26)

Décision de Mickaël : la racine d'abord, les feuilles (sortie du flanc) ensuite, en chantier à
part. La sonde `report` lit maintenant la racine en travers à quatre hauteurs au-dessus de son
bout : jeunesse, auxine, et sens des pompes (vers le haut, vers l'extérieur). Génome par défaut,
pas 24000 :

| Hauteur au-dessus du bout | Auxine axe / bord | Pompes vers le haut, axe / bord | Jeunesse |
|---|---|---|---|
| 1 | 36 à 60 partout | -0,27 / -0,28 | 0,93 partout |
| 4 | 9 / 15 (plus au bord) | -0,65 / -0,43 | 0,8 partout |
| 10 | 0,8 / 0,9 | -0,66 / -0,45 | 0,2 partout |
| 25 (mi-racine) | 0,6 / 0,1 | -0,63 / -0,4 | 0,2 à 0,02 |

Constat : aucune couche ne pompe vers le haut. L'auxine descend sur toute la largeur et
s'entasse au bout : un entonnoir, pas une fontaine. Le maximum couvre toute la pointe (et il est
même plus fort au bord qu'à l'axe à 4 du bout), donc la zone jeune est aussi large que la racine.

Essais par les réglages seuls : `gravisense=0.1` (au lieu de 0,3) fait apparaître des pompes vers
le haut dans les trois couches du bord à 10 du bout (0,03, 0,13, 0,69) contre -0,5 au cœur, mais
la racine devient plus large (25) et moins profonde (40), l'auxine reste plate ; à 0,03 il n'y a
plus de racine digne de ce nom (21 de profondeur, plante en boule).

Ce que l'écart désigne : dans le modèle, toute cellule sent la gravité et tourne ses pompes vers
le bas. Dans le réel, seules les cellules à statolithes la sentent (la coiffe au bout de la
racine) ; la descente par le centre vient du flux lui-même (canalisation), et la peau, qui n'a pas
de statolithes, pompe vers le haut. La gravité imposée à toutes les cellules est ce qui interdit
le retour. Cause à choisir avec Mickaël.

Décision de Mickaël (2026-11-26) : essayer « la peau ne sent pas la gravité » (vrai dans la
nature : l'épiderme n'a pas de statolithes). Prototype dans le juge, éteint par défaut :
`grav_skin` (part du sens de la gravité qu'une cellule perd à mesure qu'elle est peau ; à 5, une
cellule peau à 0,2 ou plus n'en sent plus). Test :
`a_skin_cell_that_holds_no_heavy_grains_is_not_pulled_down`. Sonde du juge :
`cargo run --release -p geno_sim --example root -- <pas> [capacity=…] [paramètre=valeur]`
(30 s pour 3000 cellules) ; la lecture des pompes est commune au juge et à la carte
(`checks::pumps_across`). Le juge à 3000 cellules redonne l'entonnoir de la carte.

Pompes vers le haut (1 : droit vers le haut, -1 : droit vers le bas), de l'axe au bord :

| Hauteur au-dessus du bout | Référence | `grav_skin=5` |
|---|---|---|
| 1 | -0,47 … -0,19 | -0,46 à l'axe, +0,04 à +0,19 dans les trois couches du bord |
| 4 | -0,38 … -0,26 | -0,81 à l'axe, +0,18 et +0,27 au bord |
| 8 | -0,66 … -0,32 | -0,75 à l'axe, +0,18 au bord, et pompes tournées vers l'intérieur (-0,2) |

Verdict : la circulation en fontaine inversée émerge, sans rien dire d'autre aux cellules :
descente renforcée par le centre, remontée par la peau, retour vers l'intérieur plus haut. Elle
tient aussi avec `polar=0.2` et `flux_half=0.003`.

Ce qu'elle ne donne pas (encore) : le maximum d'auxine n'est pas resserré au centre, il forme un
anneau au bord (à 4 du bout : 3,4 à l'axe contre 10 au bord), et la jeunesse suit (0,58 à l'axe,
0,75 au bord). La racine du juge n'est pas plus profonde (20 contre 23 au même effectif). À noter
aussi, correction d'une lecture ancienne : dans une vraie racine la zone qui se divise occupe
toute la largeur de la pointe ; seul le maximum d'auxine (centre quiescent) est étroit. Une pointe
jeune aussi large que la racine n'est donc pas en soi un écart au réel.

Porté sur la carte (décision de Mickaël, 2026-11-27) : `pin_fair` et `grav_skin` sont recopiés
dans `step.wgsl`, éteints par défaut, et comparés au juge cellule par cellule
(`skin_cells_place_their_pumps_like_on_the_judge`). Jugé au bilan et à la planche, pas 24000 :

| | Référence | `grav_skin=5` | `grav_skin=5 pin_fair=1` (pas 18000) |
|---|---|---|---|
| Pompes à 4 du bout, axe / bord | -0,65 / -0,43 | -0,94 / +0,17 à +0,25 | -0,83 / +0,12 à +0,35 |
| Pompes à 10 du bout, axe / bord | -0,66 / -0,26 | -0,80 / +0,43 à +0,61 | -0,67 / +0,27 |
| Cellules | 12 122 | 16 384 (carte pleine) | 16 384 dès le pas 18000 |
| Tige, hauteur × largeur | 73 × 17,5 | 79 × 20,7 | 57 × 30,7 |
| Racine, profondeur × largeur | 51 × 17,2 | 50 × 21,3 | 34 × 20,5 |
| Foyers jeunes en l'air | 3 | 2 | 8 à 13 |

Verdict : la fontaine inversée émerge aussi à 16 000 cellules, nette. Mais la plante n'y gagne
pas à l'œil : elle pousse plus vite et plus large, le bout de racine s'arrondit en massue, et le
maximum d'auxine reste étalé sur toute la pointe (26 à 45 partout à 1 du bout). Avec `pin_fair`
en plus, la tige s'épaissit franchement et se couvre de foyers jeunes. Les deux réglages restent
donc éteints dans le génome par défaut : la circulation est juste, son effet sur la forme ne
l'est pas encore. Ce qui manque pour que la fontaine resserre le maximum : dans le réel le retour
par la peau rentre vers le centre juste au-dessus de la pointe et y repart vers le bas ; ici il
remonte et se perd le long de la racine (auxine du bord 3 contre 1 à l'axe à 10 du bout).
Planches : `target/planches/Racine reference.png`, `target/planches/Racine peau sans gravite.png`.

### La racine tient par la gravité sentie partout : essai du réalisme, échec instructif (2026-11-28)

Mandat de Mickaël : « fais ce qu'il y a de mieux, le plus réaliste ». Dans le réel, seules les
cellules de la coiffe portent des grains lourds, et la coiffe se forme là où l'auxine est à son
maximum (Sabatini 1999). Essayé dans le juge (3000 cellules), puis retiré du code : une cellule ne
sent la gravité qu'à proportion de son auxine (`auxine / (seuil + auxine)`).

| Seuil d'auxine pour les grains | Racine | Maximum d'auxine au bout | Pompes au bout |
|---|---|---|---|
| aucun (toute cellule, référence) | 23 de profondeur | 22 à 39 | vers le bas partout |
| 3 | 15 | 11 à 18 | vers le bas, plus faibles |
| 10 | 11 | 4 à 6 | presque sans direction |
| 30 | 8,5 | 1 | vers le haut |

Constat : plus la gravité est réservée aux cellules riches en auxine, plus le maximum fond, et
avec lui la racine. Le maximum ne s'entretient pas : il n'existe que parce que toutes les cellules
de la plante pompent vers le bas. C'est la béquille cachée du modèle, la même qui interdisait la
fontaine. Les pompes « le long du flux » ne suffisent pas à la remplacer : au bout de la racine
l'auxine n'a nulle part où aller, elle reflue par diffusion, et le flux mesuré par la cellule
s'inverse.

Ce que cela désigne, à creuser avant toute règle : dans le réel le bout de racine n'est pas un
cul-de-sac. L'auxine y est consommée (dégradée, conjuguée) et la coiffe perd ses cellules, ce qui
fait du bout un puits ; le courant descendant du centre peut alors tenir par le flux seul, et la
gravité ne sert plus qu'à orienter la coiffe. Piste suivante : mesurer le bilan d'auxine du bout
(ce qui entre, ce qui reflue, ce qui disparaît), puis essayer un bout qui consomme son auxine.
État du code : `grav_skin` et `pin_fair` dans le juge et sur la carte, éteints ; rien d'autre.

### L'auxine déclenche sa propre neutralisation : la plante s'affine enfin (2026-11-28)

Suite de la piste « un bout qui consomme son auxine ». Essai par réglage d'abord : augmenter la
perte partout (`decay=0.01`) tue la plante, elle a besoin d'auxine pour pousser. La cause réelle
est locale : l'auxine allume ce qui la neutralise (enzymes GH3, Staswick 2005), donc une cellule
en perd d'autant plus vite qu'elle en tient. Règle : `burn` (part perdue par pas dans une cellule
pleine) et `burn_half` (dose à mi-régime, 10). Née dans le juge avec son test
(`a_cell_full_of_auxin_breaks_it_down_faster`), recopiée dans `step.wgsl`, comparée cellule par
cellule (`auxin_breaks_down_like_on_the_judge`).

Dans le juge, à effectif égal (3000 cellules) :

| `burn` | Tige, hauteur × largeur | Racine, profondeur × largeur |
|---|---|---|
| 0 | 29 × 16 | 26 × 13 |
| 0,005 | 36 × 16 | 26 × 12 |
| 0,01 | 42 × 15 | 30 × 11 |
| 0,02 | aucune tige | 23 × 8 (320 cellules) |

Sur la carte :

| | Référence, 12 122 cellules | `burn=0.01`, 10 985 cellules | `burn=0.01`, 15 347 cellules |
|---|---|---|---|
| Tige | 73 × 17,5 | 109 × 17,4 | 139 × 18,2 |
| Racine | 51 × 17,2 | 58 × 14,3 | 74 × 15,2 |

C'est la première règle qui affine la silhouette : moitié plus de hauteur à largeur égale, racine
plus fine. Le maximum d'auxine du bout de racine est plafonné (22 au lieu de 39 dans le juge), la
zone jeune de la racine est plus courte. Image : `target/planches/Auxine consommee entiere.png`.

Limites et suites :

- La plante pousse plus lentement (42 000 pas pour remplir la carte, contre 27 000).
- Allumée dans le génome par défaut, la règle fait tomber cinq contrôles d'émergence : leurs
  génomes d'essai ont été équilibrés sans elle, trois n'arrivent plus à remplir la carte. Elle
  reste donc éteinte par défaut. L'allumer est un chantier de rééquilibrage à part : reprendre un
  à un ces cinq contrôles (`emergence.rs`) et ré-accorder ce qui dépendait d'un excès d'auxine.
- Elle ne supprime pas la béquille de la gravité sentie partout, elle n'a pas été essayée avec
  moins de gravité à dose faible (à `burn=0.05 gravisense=0.1` la racine tient, 17 de profondeur,
  mais maigre).
- Défaut de la planche vu au passage : sur une tige haute qui penche, la vue en coupe montre un
  amas « détaché » au sommet. La vue entière (`--capture` sans `cut`) montre une colonne continue.

Rééquilibrage demandé par Mickaël (2026-11-28), premier passage : mesuré, pas abouti. Chaque
contrôle d'émergence relancé avec la règle allumée par défaut, chiffres affichés
(`cargo test -p geno_gpu --test emergence -- --nocapture --test-threads=1`) :

| Contrôle | `burn=0.005` | `burn=0.01` |
|---|---|---|
| `stretched_cells_line_up_with_the_auxin_flow` | passe (alignement 0,83 contre 0,51) | passe |
| `maturing_cells_make_the_root_grow_from_its_tip` | passe, racine 207 contre 47 | la carte ne se remplit plus |
| `the_reference_plant_does_not_pile_up` | passe | passe |
| `without_the_restraint_signal_the_tip_keeps_swelling` | passe (300 contre 1000) | passe |
| `the_tip_of_the_stem_holds_its_size` | de justesse non : 94 à 365 cellules, plancher exigé 100 | tombe |
| `light_made_cytokinin_wakes_the_top_into_a_ball_not_a_shoot` | 0 cellule en l'air : le sommet ne s'éveille plus à `ck_light=0.03` | tombe |
| `shaded_cells_mature_and_a_stem_rises_from_the_lit_top` | 89 cellules en l'air, 15 de haut, racine 178 : presque tout part en racine | tombe |
| `a_relay_that_sustains_its_own_making…` | sans auto-entretien passe ; avec, plus de tige | tombe |

Lecture : ce ne sont pas des seuils à décaler. Tous les échecs disent la même chose : la règle
affaiblit la naissance de la tige, parce que la pointe de tige vit encore sur l'auxine (constat
du 2026-11-26, « la pointe tient par l'auxine »). Moins d'auxine partout, c'est une racine plus
fine mais aussi une tige qui démarre mal dès que le génome est moins généreux que celui de
référence. Allumer `burn` par défaut demande donc d'abord que la pointe de tige tienne par son
propre système (relais porté par la cytokinine seule), ce qui est le chantier resté ouvert.
En attendant : `burn` reste à 0 par défaut, à allumer par réglage (`burn=0.01` sur le génome de
référence donne la plante élancée). Ordre conseillé pour la suite : 1. pointe de tige autonome
(sur le banc figé `relay_loop`, puis la carte) ; 2. `burn` allumé et les contrôles remesurés ;
3. fontaine (`grav_skin`) et gravité réservée à la coiffe.

### La pointe de tige sans l'auxine : elle tenait sur le seuil, et l'auxine disait « dedans » (2026-11-28)

But : une pointe tenue par le relais et la cytokinine seuls (`youth_half=10`). Mesuré sur le banc
figé puis sur la carte, aucun changement de règle. La sonde `report` lit maintenant la cellule la
plus haute même quand elle est encore sous terre (avant la naissance de la tige).

Ce que tient la pointe de référence (pas 15000 à 21000) :

- Relais 0,88 au sommet, sous son propre seuil de jeunesse (1). La jeunesse y vaut 0,51 : 0,47
  viennent du relais, 0,04 de l'auxine. La pointe vit à cheval sur le seuil.
- En travers, à 4 sous le sommet, le relais est plat (0,85 de l'axe au bord). C'est l'auxine qui
  départage : 0,25 au cœur contre 0,04 à 0,14 au bord, donc jeunesse 0,54 au cœur et 0,48 à 0,50
  au bord. Le cœur se divise, le flanc non : la tige est une colonne grâce à cela.
- Cette auxine plus forte au cœur vient du défaut déjà mesuré (la peau pompe vers l'intérieur).
  Dans le réel c'est l'inverse : l'auxine est dans la peau, et elle fait sortir les cellules.
  L'auxine joue donc ici un rôle qu'elle n'a pas : dire à une cellule qu'elle est « dedans ».

Sans elle (`youth_half=10`), par les réglages seuls :

| Essai | Résultat |
|---|---|
| Génome par défaut, avant la naissance | sommet sous terre : lumière 0,15, relais 0,40, jeunesse 0,36, il ne se divise plus |
| `relay_made` 0,022 à 0,03 | aucune tige (racine seule, 260 à 390 cellules au pas 24000) |
| `relay_made=0.04` | boule : 1168 cellules en l'air dès le pas 6000, toutes jeunes ; 40 × 33 carte pleine |
| Cytokinine lue sans saturer (`ck_half` 3 ou 10), relais de 0,06 à 0,4, portée courte ou non (16 essais) | rien, ou calotte jeune de 2000 à 11000 cellules ; au mieux 49 × 30 |
| Cellules qui s'allongent, mêmes réglages | la tige de référence fait 103 × 22 ; tenue par le relais seul, 62 × 35 |
| Banc figé, frein à longue portée et relais à courte portée, avec auto-entretien (12 essais) | relais plat le long de la peau dans tous les cas, aucune tache |

Lecture :

- Dès que le relais suffit seul, toute la zone que la cytokinine atteint est jeune, sur 7 à 8 de
  profondeur et toute la largeur, et elle pousse dans tous les sens. C'est tout ou rien, sans
  réglage intermédiaire, parce que le relais est plat en travers : rien ne dit à une cellule si
  elle est au centre ou sur le flanc.
- Le relais porte loin : 2,9 au sommet, encore 1 à 7 plus bas, même quand sa fabrication tombe
  sept fois plus vite.
- La boucle n'a qu'un état : elle ne fait pas de tache toute seule, quelles que soient les portées.

Conclusion : rendre la pointe autonome et distinguer le centre du flanc sont un seul et même
chantier. La cause à ajouter se choisit avec Mickaël.

Décision de Mickaël (2026-11-28) : A1, le relais en interrupteur. Une cellule garde ses freins sur
la cytokinine tant qu'elle tient peu de relais, puis les lâche d'un coup (un gène répond en seuil
à ce qui s'y fixe à plusieurs). Gène `relay_steep` (exposant de la dose, 1 : comme avant), né dans
le juge avec son test (`steep_brakes_hold_until_the_cell_holds_enough_relay_then_drop`), recopié
dans `step.wgsl`, comparé cellule par cellule (`steep_brakes_drop_like_on_the_judge`). À 1 dans le
génome par défaut : rien ne change tant qu'on ne l'allume pas. Le banc `relay_loop` sait allumer un
point au sommet (`within=`) et dit jusqu'où s'étend la zone allumée ; la sonde `report` sait
partir d'une graine qui tient déjà du relais (`seed_relay=`).

Sur le banc figé (`relay_steep=4 relay_made=0.1 youth_half=10`, dôme) :

| Question | Mesure | Réponse |
|---|---|---|
| Deux états stables ? | `ck_brake=30` : départ à 0, relais 0,7 et aucune cellule jeune ; départ à 5, relais 5 et 1176 jeunes | oui, pour la première fois |
| Un point allumé au sommet tient-il ? | frein lourd (24 à 30) : il s'éteint ; frein léger (12 à 16) sans retenue : il envahit toute la peau éclairée | il existe un régime entre les deux |
| La retenue borne-t-elle la zone ? | `ck_brake=16 restraint_made=0.3` : la zone suit la largeur (13, 19, 22 de l'axe pour un tissu de 15, 21, 28), seule sa profondeur baisse | non dans ce réglage |
| Et plus forte ? | `ck_brake=12 restraint_made=0.6` : 14 de l'axe pour un tissu de 21, 13 pour un tissu de 28 | oui : première zone plus étroite que le tissu, mais fenêtre étroite (éteinte à 1, partout à 0,3) |

Sur la carte (`youth_half=10 relay_steep=4`, 42 essais, `ck_brake` 8 à 24, retenue 0,1 à 0,6, graine
éteinte ou née allumée) : aucune tige. Soit rien ne naît, soit la boule (40 × 30). Deux raisons
mesurées ou lues dans les règles :

- Un interrupteur éteint reste éteint : la graine part sans relais, sous terre, à 0,15 de lumière.
  Née allumée, elle s'éteint quand même : la jeune pousse est toute en peau, donc très retenue.
- Les freins sur la cytokinine freinent aussi la croissance (la même lecture sert aux deux) : à
  frein lourd la graine reste à 4 cellules. La naissance dépendait de cette poussée.

Lecture : l'interrupteur donne bien ce qui manquait à la boucle (deux états, et une zone bornée
sur le banc), mais la naissance de la pointe sous terre reste sans cause. Dans le réel, la pousse
monte dans le noir par allongement, sur ses réserves, pointe en sommeil, et la lumière la réveille
à la sortie. À décider avec Mickaël avant toute règle. `burn` par défaut et la fontaine attendent
toujours la pointe autonome : non commencés.

Décision de Mickaël (2026-11-28) : la pousse monte dans le noir. Règle : la lumière retient
l'allongement d'une cellule, donc dans le noir elle s'allonge plus vite (étiolement). Gène
`dark_stretch` (combien de fois plus vite dans le noir complet, moins un ; 0 : comme avant), né
dans le juge avec son test (`a_cell_stretches_faster_in_the_dark_than_in_the_light`), recopié dans
`step.wgsl`, comparé cellule par cellule (`cells_stretch_in_the_dark_like_on_the_judge`). Éteint
dans le génome par défaut, et sans effet tant que les cellules ne s'allongent pas (`elong=0`).

Mesuré sur la carte, génome étiré, `youth_half=10 relay_steep=4`, recherche au hasard de 150
génomes par passe (frein 20 à 100, relais, retenue, portées, `dark_stretch` 2 à 10), pas 24000 :

| Passe | Naissent | Dont tige | Le reste |
|---|---|---|---|
| Interrupteur et pousse dans le noir | 7 sur 150 | 0 (sept boules, calotte = toute la partie aérienne) | 143 sans tige, la plupart figés à 2 ou 4 cellules |
| Les mêmes, freins sur le relais seulement (expérience retirée du code) | 7 sur 150 | 1 | 143 sans tige |

Ce que cela dit :

- Sous freins lourds la graine ne grandit plus du tout : ses premières divisions vivaient de la
  poussée de la cytokinine, que les freins coupent avec le reste. Et une cellule éteinte n'est pas
  jeune : la graine se divise une fois, puis ses deux filles mûrissent (100 pas) avant d'avoir
  regrossi (200 pas au moins). L'allongement dans le noir n'a alors rien à soulever.
- L'unique tige (freins sur le relais seulement, `dark_stretch=10 ck_brake=20 relay_made=0.1
  relay_frees=2 restraint_made=0.1 relay_diffusion=0.005`) est d'un genre nouveau : fine à la
  sortie de terre, elle se ramifie, avec un foyer jeune de 4 à 7 cellules au bout de chaque
  branche (82 × 24 au pas 30000, 1666 cellules en l'air). Mais elle n'est pas robuste : sur 15
  voisins à un réglage près, 13 ne naissent pas (`relay_made` 0,08 ou 0,13 suffit à l'éteindre),
  sa racine est une massue (66 × 24) et ses foyers restent à un cheveu du seuil (jeunesse 0,52).
  Image : `target/planches/Pointe interrupteur essai.png` (non reproductible sans l'expérience).
- Le sort de la plante se joue dans ses toutes premières cellules, à pile ou face : un tissu de
  deux à dix cellules n'a ni dedans ni dehors, ni gradient, et la jeunesse y dépend de signaux qui
  demandent un tissu pour exister.

Lecture : la cause qui manque à la naissance n'est ni l'allongement ni la raideur de
l'interrupteur, c'est l'état de départ. Dans le réel un embryon est jeune tout entier, pour de
nombreuses divisions, sur ses réserves, et porte déjà ses deux pôles avant de germer ; la
maturation ne commence qu'ensuite. Ici la graine est une cellule seule qui mûrit en 100 pas.
À décider avec Mickaël. État du code : `relay_steep` et `dark_stretch` dans le juge et sur la
carte, éteints ; l'expérience des freins sur le relais seul est retirée. `burn` par défaut et la
fontaine : toujours non commencés, ils attendent la pointe autonome.

### La pointe de tige tient seule : graine née sur sa réserve, relais en interrupteur (2026-11-28)

Décision de Mickaël : l'embryon jeune. Règle : la graine part avec une réserve (`seed_reserve`,
une concentration) ; la réserve qu'une cellule tient nourrit sa croissance et la garde jeune, quoi
que disent ses hormones (`reserve_half` : dose à mi-effet) ; rien ne la refabrique et une division
la partage, donc chaque tour de croissance divise par deux ce qu'une cellule en tient. L'embryon
est jeune tout entier pendant quelques tours, puis ses cellules retombent sur leurs hormones.
Née dans le juge avec ses tests (`a_cell_that_holds_seed_reserve_grows_and_stays_young_without_any_hormone`,
`a_division_shares_the_seed_reserve_between_the_two_daughters`), recopiée dans `step.wgsl` et
`divide.wgsl`, comparée cellule par cellule (`cells_live_on_the_seed_reserve_like_on_the_judge`).
Éteinte dans le génome par défaut (0). La réserve voyage dans une case libre de la forme de la
cellule (`shape::RESERVE`) : logement provisoire, à lui donner sa place si la règle est gardée.

Sur la carte, génome étiré, `youth_half=10`, `seed_reserve=64` :

- Sans interrupteur : la pousse naît à tous les coups (18 à 25 de haut au pas 6000), fine
  (42 × 13), puis s'arrête : sa pointe retombe sur le seuil (jeunesse 0,50 contre 0,45).
- Avec l'interrupteur, recherche de 150 génomes : 12 pointes vivantes, et cette fois de tailles
  intermédiaires (de 15 à 4800 cellules), plus du tout ou rien.

Génome retenu (`relay_steep=4 ck_brake=15 relay_frees=2 relay_made=0.15 relay_half=2
relay_diffusion=0.005 restraint_made=0.1 restraint_decay=0.01`), bilan sur une carte de 32768 :

| Pas | Cellules | Tige, hauteur × largeur | Pointe jeune | Jeunesse des jeunes / des autres |
|---|---|---|---|---|
| 12000 | 8185 | 56 × 22 | 1176 | 0,67 / 0,16 |
| 18000 | 19400 | 92 × 28 | 1387 | 0,67 / 0,12 |
| 24000 | 32768 | 128 × 31 | 1288 | 0,67 / 0,11 |

La pointe est un lieu (relais 6 à quatre couches du sommet, 0,03 à mi-hauteur), elle ne vit plus
sur le seuil, et sa taille plafonne pendant que la plante quadruple. L'auxine n'y est pour rien
(0,12 dans la pointe, soit 0,01 d'appel). À l'image entière : une colonne droite à sommet arrondi,
sans bulbe (`target/planches/Pointe autonome essai.png`). Trois graines aléatoires donnent la
même plante. Contrôle d'émergence : `a_tip_held_by_the_relay_alone_keeps_its_size_on_a_rising_stem`.

Autour de ce génome, un réglage à la fois (pas 24000) : la taille de la pointe répond en douceur,
puis la pointe se perd.

| Réglage | Pointe | Tige |
|---|---|---|
| retenue 0,05 / 0,1 / 0,2 | 2200 / 382 à 700 / perdue | 63 × 30 (pas 12000) / 97 × 31 / 19 × 12 |
| `relay_made` 0,12 / 0,15 / 0,18 | perdue / 382 à 700 / 2708 | |
| `ck_brake` 12 / 15 / 18 | 1495 / 382 à 700 / perdue | 85 × 34 / 97 × 31 / 24 × 14 |
| `seed_reserve` 16 / 64 / 256 | 788 / 382 / 288 | 73 × 18 / 97 × 31 / 98 × 29 |
| `relay_steep` 3 / 4 / 6 | 12, sur le seuil / 382 à 700 / 3065 | |

Limites, dites nettement :

- La fenêtre reste étroite : 20 % de plus ou de moins sur la retenue, le relais ou le frein, et la
  pointe se perd ou triple. Une pointe perdue ne revient pas (l'interrupteur éteint reste éteint).
- La tige est plus large que la référence (31 contre 17,5), à élancement égal (4,1 contre 4,2).
  Avec moins de réserve (`seed_reserve=16`) elle retrouve 73 × 18 : la largeur vient pour une
  part de la taille de l'embryon.
- La largeur monte encore doucement (22, 28, 31). La racine est plus épaisse que celle de la
  référence (74 × 27 contre 51 × 17).
- `dark_stretch` n'a pas servi : la plante retenue naît sans lui. Il reste dans le code, éteint.
- Le génome par défaut n'a pas changé : la plante autonome est un génome d'essai. En faire la
  référence est une décision de Mickaël (elle remplacerait `youth_half=3`, la béquille).

Suite : `burn=0.01` et les contrôles d'émergence, à remesurer sur ce génome ; puis la fontaine.

Première mesure de la suite, sur le génome autonome (pas 30000, carte de 16384) :

| `burn` | Tige | Racine | Pointe |
|---|---|---|---|
| 0 (pas 20000) | 93 × 30 | 50 × 23 | 694 |
| 0,005 | 121 × 30 | 54 × 18 | 346 |
| 0,01 | 126 × 30 | 48 × 17 | 496 |
| 0,02 | 123 × 31 | 43 × 14 | 601 |
| 0,01 avec `grav_skin=5` | 126 × 31 | 47 × 18 | 602 |

L'auxine qui se neutralise ne tue plus la tige, même à 0,02, la dose qui ne laissait « aucune
tige » sur le génome de référence : la pointe ne vit plus sur l'auxine, ce que le diagnostic
annonçait. La racine s'affine comme avant (23 puis 17 puis 14 de large), la tige ne change pas.
Avec une petite réserve (`seed_reserve=16`) et `burn=0.01`, en revanche, la pointe se perd.
Allumer `burn` par défaut n'a de sens que si le génome autonome devient la référence : sur le
génome par défaut actuel, les cinq contrôles tomberaient toujours. À décider avec Mickaël.

### Le génome autonome devient la référence, avec l'auxine qui se neutralise (2026-11-28)

Décision de Mickaël. Le génome par défaut (`Params::default`) est maintenant celui de la pointe
autonome, avec `burn=0.01` : `youth_half=10`, `seed_reserve=64`, relais en interrupteur
(`relay_steep=4 ck_brake=15 relay_frees=2 relay_made=0.15 relay_half=2 relay_diffusion=0.005`),
`restraint_decay=0.01`, cellules qui s'allongent (`elong=0.002 e_half=0.2 e_block=1
max_half_length=2.25 align=10`). La béquille de l'auxine qui garde jeune la tige a disparu.
L'ancien génome reste disponible pour les tests sous le nom `checks::bare()` (la cellule nue).

Contrôles remesurés, aucun seuil modifié :

| Contrôle | Verdict sur la nouvelle référence |
|---|---|
| `stretched_cells_line_up_with_the_auxin_flow` | passe (alignement 0,89 contre 0,28 à 0,57) |
| `maturing_cells_make_the_root_grow_from_its_tip` | passe |
| `light_made_cytokinin_wakes_the_top_into_a_ball_not_a_shoot` | passe |
| `shaded_cells_mature_and_a_stem_rises_from_the_lit_top` | passe (119 et 133 de haut ; une graine sur trois ne donne que 21 de haut pour 334 cellules en l'air) |
| `the_reference_plant_does_not_pile_up` | passe |
| `the_tip_of_the_stem_holds_its_size` | passe (840 à 1790 cellules sur la seconde moitié, trois graines) |
| `without_the_restraint_signal_the_tip_keeps_swelling` | passe |
| `a_tip_held_by_the_relay_alone_keeps_its_size_on_a_rising_stem` | passe (jeunesse 0,74 contre 0,07 à 0,08) |
| `a_relay_that_sustains_its_own_making…` | réécrit : le témoin est la cellule nue (0,52 contre 0,33), la référence est celle qui s'entretient (0,74 contre 0,07) ; mêmes seuils |

Autres ajustements, sans seuil : dix tests de règles du juge et la comparaison de germination
carte/juge prenaient l'ancien génome comme point de départ neutre ; ils partent maintenant de
`checks::bare()`, écrit en clair. Les règles neuves gardent chacune leur comparaison cellule par
cellule.

La plante de référence au bilan (carte de 32768) : tige 41 × 16, 99 × 25 puis 161 × 31 aux pas
10000, 20000 et 30000 ; racine 68 × 17 ; pointe 488, 1383 puis 1880 cellules, jeunesse 0,67
contre 0,10. Image entière : `target/planches/Reference autonome.png`.

Ce qui reste à redire au vu de l'image et des chiffres :

- La tige s'évase vers le haut (20 à sa base, 31 sous la pointe) et la pointe grossit encore avec
  la plante sur une grande carte (1383 puis 1880) : la taille de la pointe plafonne moins bien
  qu'à 16000 cellules.
- La racine est plus fine que la tige (17 contre 31) : silhouette en massue renversée.
- Une graine aléatoire sur trois donne une tige naine dans un des génomes d'essai ombragés.

La fontaine (`grav_skin=5`) sur la nouvelle référence, pas 30000 : à 4 du bout de la racine les
pompes du bord descendent moins (-0,13 à -0,35 contre -0,9 à l'axe) mais aucune ne remonte ; la
racine est plus courte et plus large (60 × 20 contre 68 × 17), la tige inchangée (152 × 31). Avec
`pin_fair=1` en plus, la pointe de tige se perd. La circulation en fontaine n'émerge donc plus
d'elle-même depuis que l'auxine se neutralise : le bout de racine tient moins d'auxine (6 à 15
contre 26 à 45), et les pompes « le long du flux » pèsent moins. `grav_skin` et `pin_fair`
restent éteints. Piste : reprendre la fontaine par la mesure du bilan d'auxine du bout de racine
sur cette référence, avant toute règle.

### Vers les feuilles : pourquoi `pin_fair` perd la pointe, et des taches d'auxine sur le banc (2026-12-02)

Mandat de Mickaël : « fais la suite, le plus pertinent ». Aucune règle ajoutée, génome par défaut
inchangé. Outil neuf : `checks::peaks` (taches d'auxine de la peau : cellule de peau, au sens
`rules::skin` ≥ 0,35, plus riche que toutes ses voisines et que deux fois la moyenne de la peau),
avec son test. Le banc `relay_loop` et la sonde `report` (dernier relevé, 30 sous le sommet) les
listent : profondeur sous le sommet, distance à l'axe, force, tache la plus proche.

Pourquoi la lecture équitable perd la pointe (carte, référence, `pin_fair=1`) : aucun foyer dès le
pas 5000. La peau garde son auxine, et l'auxine bloque l'appel de la cytokinine (`ck_block`), donc
le relais ne se fait plus et l'interrupteur s'éteint. Vérifié : à `ck_block=10` ou `100`, la pointe
vit avec `pin_fair=1` (tige 114 × 39 au pas 20000, pointe 2446). Mais la tige est alors plus large
(39 contre 25) et la peau reste plate à l'image : aucune tache.

Sur le banc figé (dôme de rayon 6, auxine remise, 6000 pas) :

| Réglage | Taches sur le flanc (hors bas du banc) | Pic / moyenne de la peau |
|---|---|---|
| référence, `pin_fair` 0 ou 1 | aucune | 3 à 7, toutes au bas fermé du banc (artefact connu) |
| `pin_fair=1 gravisense=0 pin_switch=100 polar=0.5` | 4, de 0 à 6 sous le sommet, à 6 à 10 l'une de l'autre | 8 à 11 |
| `pin_fair=1 grav_skin=5 pin_switch=100 polar=0.3` | 3, de 14 à 19 sous le sommet | 4 à 17 |
| `pin_fair=1 grav_skin=5 pin_switch=10 polar=0.5` | 4, de 13 à 20 sous le sommet | 5 à 18 |
| les mêmes, `polar` 0,1 ou `pin_switch=1` | aucune | |

Lecture : des taches naissent quand trois conditions se rejoignent, chacune déjà dans le code et
fidèle au réel : la peau lit les écarts entre voisines (`pin_fair`), elle ne sent pas la gravité
(`grav_skin`, l'épiderme n'a pas de grains lourds), et dans la peau les pompes suivent surtout
« vers la voisine riche » plutôt que le flux (Bayer 2009 : c'est le cas de la couche externe), avec
un transport assez fort. Le relais tient sur le banc même à `ck_block=1` (486 à 506 cellules).

Sur la carte (`grav_skin=5 pin_fair=1`, 16384 cellules, pas 20000) :

| Réglage | Plante | Taches à moins de 30 du sommet |
|---|---|---|
| `polar=0.1` | pointe perdue, 308 cellules en l'air | aucune |
| `polar=0.3 pin_switch=10` | pointe qui vacille (4 à 12 cellules), 33 × 20 | 6, surtout à 19 à 27 sous le sommet |
| les mêmes, `ck_block=10` | tige 71 × 34, pointe 1748 | 9, sur les épaules de la tige (19 à 27 sous le sommet, 23 à 31 de l'axe) |
| `polar=0.5 pin_switch=100 ck_block=10` | la sonde s'arrête (probablement la divergence ci-dessous) | |

À l'image (`sorties/planches/spots.png`, non versionnée), inattendu : l'auxine dessine dans la tige
des cordons verticaux réguliers, comme des faisceaux conducteurs, et des taches jaunes au collet.
Pas de tache près du sommet. Non mesuré.

Écart vu au passage : sans lecture équitable, `polar=0.5` diverge sur le banc (auxine négative,
10⁹) : le transport explicite dépasse ce qu'une cellule tient. À borner avant tout transport fort.

Ce qui manque pour des feuilles sur la plante : que les taches naissent près du sommet de la jeune
pousse sans tuer sa pointe. Sur le banc, les taches vident le centre de son auxine, ce qui
laisse la pointe vivre ; sur la carte, la jeune pousse n'a pas encore de motif et sa peau uniforme
bloque la cytokinine. Décision à prendre avec Mickaël.

Décision de Mickaël (2026-12-02) : A1, mesurer la jeune pousse avant toute règle. Réglages des
taches (`grav_skin=5 pin_fair=1 polar=0.3 pin_switch=10`), relevés tous les 1000 pas :

- La référence et l'essai traversent la même crise au pas 4000, quand le sommet sort à peine de
  terre (lumière 0,5) : la pointe de référence tombe à 20 cellules puis repart, celle de l'essai
  tombe à 2 et ne repart pas.
- Cause, mesurée : au pas 4000 une tache d'auxine se pose sur le sommet même (1,58 contre 0,16 en
  référence, la sonde la place à 0 sous le sommet). Elle y coupe l'appel de la cytokinine :
  fabrication du relais 0,05 contre 0,26, relais 1,1 contre 2,7. Le sommet est la cellule la plus
  éclairée, donc celle qui fabrique le plus d'auxine (`light_production`), et les pompes « vers la
  voisine riche » y convergent.

Vérification de la cause, en rendant la fabrication d'auxine moins liée à la lumière (pas 20000,
aucun autre changement, `ck_block=1`) :

| Auxine faite | Plante | Taches à moins de 30 du sommet |
|---|---|---|
| lumière 0,03, partout 0,001 (référence) | pointe perdue, 34 × 20 | 6 |
| lumière 0, partout 0,003 | tige 75 × 29, pointe 2305 (pas 15000) | 12, sur le flanc (7 à 28 sous le sommet) |
| lumière 0, partout 0,01 | pointe perdue | 4 |
| lumière 0,01, partout 0,003 | tige 93 × 24, pointe 984, jeunesse 0,68 contre 0,12 | 11, de 2 à 28 sous le sommet, à 4 à 20 l'une de l'autre |

Avec la dernière, la silhouette est celle de la référence (99 × 25 au même pas) et la pointe vit
malgré la lecture équitable. À l'image (`sorties/planches/feuilles_auxine.png` et `_jeunesse.png`,
non versionnées) : sommet jeune net, colonne droite. Les taches sont des cellules isolées, pas
des plages ; une seule, une dizaine de cellules sous le sommet, porte un petit groupe de cellules
jeunes, et un départ jeune sort du flanc au collet. Rien ne pousse encore hors du flanc près de la
pointe.

Lecture : la pointe et les feuilles ne se gênent plus dès que l'auxine n'est plus surtout faite au
sommet. Dans le réel, l'auxine de la pousse vient surtout des jeunes organes, pas de la lumière
reçue par la pointe ; la règle « la lumière fait l'auxine » met donc la source au mauvais endroit
pour les feuilles. Deux décisions pour Mickaël : la part de l'auxine faite par la lumière, et la
cause suivante (une tache doit faire sortir un organe : aujourd'hui l'auxine ne garde jeune qu'à la
dose d'un bout de racine, `youth_half=10`).

Décision de Mickaël (2026-12-02) : A2, l'auxine faite par les jeunes organes, et en règle générale
toujours l'option la plus proche du réel. Biologie vérifiée : toutes les cellules peuvent faire de
l'auxine, les tissus jeunes en font le plus, et une feuille en fait environ cent fois moins une fois
grande (Ljung et al. 2001, Plant J. 28:465) ; l'ombre augmente sa fabrication au lieu de la réduire
(Tao et al. 2008, TAA1). La règle « la lumière fait l'auxine » met donc la source au mauvais endroit.

Règle : `young_production`, auxine faite en plus par unité de volume, en proportion de la jeunesse
de la cellule. Née dans le juge avec son test (`a_young_cell_makes_more_auxin_than_a_mature_one`),
recopiée dans `step.wgsl`, comparée cellule par cellule (`young_cells_make_auxin_like_on_the_judge`).
Éteinte dans le génome par défaut.

Sur la carte, `grav_skin=5 pin_fair=1 polar=0.3 pin_switch=10 light_production=0`, pas 20000 :

| `young_production` | Plante | Taches à moins de 30 du sommet |
|---|---|---|
| 0,005 | tige 92 × 31, pointe 1087 | 7, toutes basses (21 à 28 sous le sommet) |
| 0,01 | tige 90 × 23, pointe 690, jeunesse 0,67 contre 0,15 | 7, de 3 à 19 sous le sommet, à 11 à 17 de l'axe, à 3 à 14 l'une de l'autre |
| 0,02 | pointe perdue | 2 |
| 0,05 | pointe errante, plante trapue | 12, en désordre |

À 0,01, pour la première fois, les taches se placent sur le flanc juste sous la pointe, là où
naissent les feuilles, sans tuer la pointe et avec la silhouette de la référence. Non fait : image,
trois graines, contrôles d'émergence avec ce génome. Fenêtre étroite (perdue à 0,02).
Suite : 1. image et trois graines de ce génome ; 2. ce qui fait sortir un organe d'une tache ;
3. l'audit de réalisme demandé par Mickaël (en cours dans la session du 2026-12-02).

### Audit de réalisme, et une référence plus proche du réel (2026-12-02)

Audit fait : `docs/Audit de réalisme.md` (chaque décision face au réel, sources, les cinq à
corriger d'abord). Mandat de Mickaël : « fais ce qui te semble mieux par rapport à ma volonté de
faire un truc très réaliste ». Trois des cinq corrections sont faites, dans l'ordre de ce qui
bloquait les feuilles.

Trois graines du génome à taches (auxine des cellules jeunes, sans `auxin_lifts`) : deux donnent
la plante attendue (93 × 23 et 92 × 25, 7 et 12 taches), la troisième perd sa pointe à la sortie
de terre (l'auxine y coupe encore la cytokinine).

Règle neuve, `auxin_lifts` : dans une pointe de tige, l'auxine éteint les freins de la cytokinine
(ARR7 et ARR15, par MONOPTEROS, Zhao et al. 2010), comme le fait le relais. `ck_block` devient ce
qu'il est dans le réel, la coupure locale aux pics d'auxine (AHP6, Besnard et al. 2014). Née dans
le juge avec son test (`auxin_lifts_the_brakes_on_cytokinin_like_the_relay_does`), recopiée dans
`step.wgsl`, comparée cellule par cellule (`auxin_lifts_the_brakes_like_on_the_judge`).

Graine 3 et graine 1, pas 20000 :

| `auxin_lifts` / `ck_block` | Graine 3 | Graine 1 |
|---|---|---|
| 0 / 1 | pointe perdue | 93 × 23, pointe 669 |
| 0 / 3 | 76 × 30 (carte pleine au pas 15000) | 77 × 31 |
| 1 / 1 | 94 × 31, pointe 647 | 91 × 33, pointe 634 |
| 1 / 3 et 3 / 1 ou 3 | 52 à 73 × 32 à 34, pointes de 950 à 3300 | idem |

Retenu `auxin_lifts=1 ck_block=1` : quatre graines sur quatre gardent leur pointe (tiges de 91 à
110 de haut, 30 à 33 de large au pas 20000 à 24000, 5 à 6 taches sous le sommet). Prix : la tige
est plus large (31 contre 23).

Nouvelle référence (`Params::default`) : `young_production=0.01`, `light_production=0`,
`auxin_lifts=1`, `pin_fair=1`, `grav_skin=5`, `polar=0.3`, `pin_switch=10`. La cellule nue
`checks::bare()` garde les anciennes valeurs, écrites en clair. Les neuf contrôles d'émergence
passent sans changer un seuil. Seul ajustement : les tests de conservation coupent aussi la
nouvelle source d'auxine.

À l'image (`sorties/planches/cand_jeunesse.png`, `cand_auxine.png`, non versionnées) : pointe jeune
nette, tige droite, cordons d'auxine le long de la tige, et pour la première fois des excroissances
jeunes qui sortent du flanc au bas de la tige, chacune sur une tache d'auxine. Près de la pointe,
les taches restent des cellules isolées qui ne sortent pas.

Reste de l'audit, dans l'ordre : 1. la gravité sentie partout (toujours `gravisense=0.3` hors de la
peau) ; 2. la direction d'allongement donnée par le flux d'auxine plutôt que par les tensions ;
puis la réserve de graine qui rend tout l'embryon jeune, la retenue faite par la seule peau, le
rajeunissement trop facile, et la source de cytokinine (racine, sève).

### La gravité rendue aux seules cellules qui la sentent : polarité héritée de l'embryon (2026-12-02)

Même mandat. Mesure d'abord, sur la référence du matin (pas 20000) : ce que la gravité tient encore.

| `gravisense` | Tige | Racine | Foyers jeunes en l'air |
|---|---|---|---|
| 0,3 (référence) | 100 × 27 | 48 | 7 |
| 0,1 | 82 × 40 | 24 | 51 |
| 0,03 | 65 × 39 | 20 | 52 |
| 0 | 64 × 43 | 19 | 58 |

Sans gravité, la plante garde une tige et une racine, mais se couvre de pointes : la descente
d'auxine imposée par la gravité jouait aussi la dominance de la pointe. Dans le réel, ce courant
vient d'une polarité du tissu, posée dans l'embryon et gardée à chaque division.

Mesuré avec la sonde, sans gravité : une graine née polarisée seule ne suffit pas (62 foyers) ; il
faut aussi que les pompes gardent longtemps leur place (`pin_rate` 0,001 au lieu de 0,01) : tige
83 × 23, 8 foyers, mais racine de 16.

Deux gènes neufs, nés dans le juge avec leurs tests, recopiés sur la carte et comparés :

- `seed_polarity` : la graine naît avec ses pompes tournées vers son bout racine (l'embryon arrive
  polarisé), et les filles gardent la polarité de leur mère (déjà le cas). La graine est posée bout
  racine en bas (`the_seed_comes_with_its_pumps_toward_its_root_end`).
- `statolith_half` : une cellule ne porte de grains lourds qu'à la mesure de son auxine (la coiffe
  se forme au maximum d'auxine, Sabatini 1999). Essayé le 2026-11-28 sans polarité héritée : le
  maximum fondait ; avec elle, il tient
  (`only_a_cell_rich_in_auxin_holds_the_heavy_grains_that_pull_its_pumps_down`,
  `heavy_grains_follow_auxin_like_on_the_judge`).

Graine polarisée, `pin_rate=0.001`, pas 20000 :

| Grains lourds | `pin_switch` | Tige | Racine | Foyers | Taches |
|---|---|---|---|---|---|
| aucun | 1 | 83 × 24 | 16 | 8 | 7 |
| `statolith_half=3` | 1 | 96 × 24 | 27 | 1 | 8 |
| `statolith_half=10` | 1 | 96 × 22 | 23 | 1 | 9 |
| `statolith_half=3` | 10 | 61 × 29 | 33 | 20 | 10 |
| `statolith_half=3`, `gravisense=1` | 1 | 94 × 23 | 31 | 1 | 2 |

Retenu `seed_polarity=1 pin_rate=0.001 statolith_half=3 pin_switch=1`, et `polar` reste à 0,3 (à
0,1 à 0,2 la pointe faiblit et les taches disparaissent).

Écart de calcul trouvé et corrigé en route : avec un transport fort, une cellule envoyait plus
d'auxine qu'elle n'en tenait (somme sur ses voisines de `polar` fois la part de pompes face à
chacune, jusqu'à 3 ou 4) ; l'auxine passait sous zéro et la carte plantait (graine 2 du contrôle
d'alignement, violation d'accès au pas 7000). Une cellule ne peut pas envoyer plus qu'elle ne
tient : elle retient sa somme de sortie du pas précédent (`shape::OUTFLOW`, case libre de la
forme, même dette que la réserve) et ses voisines en prennent leur part
(`a_cell_never_pumps_out_more_auxin_than_it_holds`, `bounded_pumping_like_on_the_judge`). Sans effet
tant que `polar` fois cette somme reste sous 1, donc sur tous les génomes d'avant.

Nouvelle référence, quatre graines, pas 24000 : tiges de 107 à 120 de haut pour 25 à 34 de large,
une ou deux pointes en l'air, 2 à 10 taches sous le sommet, racines de 31 à 35. Les neuf contrôles
passent. Le contrôle d'alignement garde ses gènes de pompes d'origine (sur la nouvelle référence,
0,649 pour un plancher de 0,65 : sa graine penchée suppose que toutes les cellules sentent la
gravité).

Limites : la racine reste courte (31 à 35 contre 48 avec la béquille) ; la gravité tire encore les
pompes partout où l'auxine est forte, pas seulement dans la coiffe ; la graine est toujours posée
droite (une graine couchée reste à essayer : c'est là que la coiffe doit faire son travail) ; les
cellules de l'intérieur de la tige (l'endoderme, qui sent la gravité dans le réel) ne sont pas
distinguées.

### La racine courte : des pompes lentes qui s'effacent, remplacées par des pompes qui tiennent leur place (2026-12-02)

Mandat de Mickaël : mesurer le bilan d'auxine de la racine et trouver la cause réelle manquante.
Outil neuf : `checks::budget` (avec son test), le bilan d'auxine d'un organe par tranches depuis
son bout : ce que chaque tranche tient, fabrique, perd (`rules::turnover`), ce que les pompes y
font descendre et en font remonter, ce que la diffusion remonte, et l'orientation de ses pompes.
La sonde `report` l'imprime pour la racine (tranches de 4, par pas, en millièmes).

Référence du matin contre l'ancienne version à gravité sentie partout, carte de 16384, pas 24000 :

| | Référence (racine 31 × 28) | Gravité partout (racine 54 × 20) |
|---|---|---|
| Auxine qui entre dans la racine, par pas | 31 | 44 |
| Auxine nette qui arrive au bout (4 derniers rayons) | 2,5 | 24 |
| Dose au bout / dans le corps de la racine | 9 / 3 à 5 | 30 / 0,3 |
| Pompes : descendu contre remonté, mi-racine | 204 contre 178 | 28 contre 0,2 |
| Pompes polarisées / tournées vers le bas | 0,8 / 0,06 | 0,4 / 0,3 |

Lecture : la racine de référence reçoit presque autant d'auxine, mais ne la conduit plus. Ses
pompes sont bien polarisées, sans direction commune : l'auxine tourne en rond dans tout le volume,
y reste à une dose de 3 à 5 (trop pour s'allonger, pas assez pour rester jeune) et s'y fait
neutraliser avant le bout. Suivi dans le temps, le désordre part du bout et remonte tranche après
tranche entre les pas 6000 et 12000.

Réglages croisés un à un (pas 24000) : ni plus de gravité, ni des grains partout, ni `pin_switch`
ne rendent le courant ; `pin_rate=0.01` seul le rend (racine 49, dose 25 au bout). La cause est donc
la lenteur des pompes (`pin_rate=0.001`), mise le matin pour qu'elles « gardent leur place » :
c'était une approximation de la mémoire, qui ralentit aussi la réponse aux signaux forts, et dont
la polarité s'efface de toute façon dès que plus rien ne tire.

Cause réelle : les pompes tiennent leur place par elles-mêmes. La cellule les reprend et les
remet du même côté (Kleine-Vehn et al. 2011, non vérifié en ligne), l'auxine les retient à la paroi
(Paciorek et al. 2005, non vérifié en ligne), et un tronçon de tige retourné continue à conduire
vers sa propre base (déjà cité dans l'audit). Règle : `pin_hold`. À 1, rien ne s'efface quand les
signaux se taisent ; ils déplacent seulement les pompes, d'autant plus vite qu'ils sont forts. Née
dans le juge avec son test
(`pumps_that_hold_their_place_stay_when_nothing_pulls_and_move_as_fast_as_they_are_pulled`),
recopiée dans `step.wgsl`, comparée cellule par cellule (`pumps_hold_their_place_like_on_the_judge`).

`pin_hold=1 pin_rate=0.01`, carte de 32768, pas 30000, quatre graines : racines de 59 à 67 de
profondeur pour 25 à 27 de large (35 pour 31 avant), dose de 30 à 45 au bout et 0,3 à 0,5 dans le
corps, une ou deux pointes en l'air. À l'image (`sorties/planches/cmp1.jpg`, non versionnée) : un
bout de racine jaune net, une forme de racine.

Prix, mesuré : les mêmes pompes vident la pointe de tige de son auxine (0,02 contre 0,22 sous le
sommet), elle entend mieux la cytokinine et grossit (880 à 1850 cellules à 16384, contre 500 à 800),
la tige s'élargit (37 contre 25) et le contrôle `without_the_restraint_signal_the_tip_keeps_swelling`
tombait (1,94 pour un rapport exigé de 2). Retenue remontée : `restraint_made` de 0,1 à 0,12
(pointe de 640 à 930, tige 100 × 29, racine 47 × 22 à 16384 ; quatre graines sur quatre gardent
leur pointe à 32768, de même à 0,13 ; à 0,16 elle est perdue). À 0,12 et 0,13 les foyers jeunes du
flanc sont plus nombreux (4 à 14) et des organes sortent au collet.

Nouvelle référence : `pin_hold=1`, `pin_rate=0.01`, `restraint_made=0.12`.

Limites : la tige reste plus large qu'avant (29 à 37 selon l'effectif) ; une pointe de tige sans
auxine n'est pas le réel (dans une vraie pointe la peau conduit l'auxine vers le haut, vers les
ébauches ; ici toutes les cellules héritent d'une polarité vers le bas) ; les pompes du bout de
racine pointent encore en tous sens (0,24 vers le bas), la coiffe n'est pas un tissu.

### Une graine couchée : la coiffe redresse la racine, et la polarité de la graine ne compte plus (2026-12-02)

Outils neufs : `seed_tilt` (environnement : l'angle, en degrés, entre le bout racine de la graine et
la verticale) et `checks::heading` (le bout d'un organe est sa cellule la plus riche en auxine ; son
cap va du milieu des cellules situées entre 12 et 24 du bout vers le milieu de celles à moins de
12), avec leurs tests. La sonde `report` imprime à chaque relevé la profondeur du bout de racine,
son écart à la graine et son cap. Le cap lu sur 6 seulement saute trop (30 à 86° sur une graine
droite) : la cellule la plus riche change d'un relevé à l'autre dans un bout large de 20.

Référence, carte de 16384, pas 24000 :

| Graine | Bout de racine, profondeur / écart | Cap, degrés hors de la verticale |
|---|---|---|
| droite | 46 / 17 | 23 |
| couchée (90°), graines 1, 2, 3 | 44 / 4, 46 / 17, 43 / 10 | 9, 6, 12 |
| retournée (180°) | 46 / 8 | 11 |
| couchée, sans sens de la gravité (`gravisense=0`) | 2 / 23 | 100 |
| droite, sans sens de la gravité | 8 / 15 | 47 (racine 15 × 30, 11 foyers) |
| droite, graine non polarisée (`seed_polarity=0`) | 45 / 4 | 12 (racine 45 × 21, 2 foyers) |

Lecture : les cellules à grains lourds, là où l'auxine culmine, font leur travail de coiffe. La
racine descend quelle que soit la pose de la graine, et la plante est la même. Contrôle
d'émergence : `a_seed_lying_on_its_side_still_sends_its_root_down`.

Deux écarts au réel que la mesure désigne :

- La polarité de la graine ne sert plus à rien : sans elle la plante est la même, et sans gravité
  elle ne suffit pas à faire une racine (15 de profondeur, 11 foyers). Dans le réel, c'est
  l'inverse : une racine pousse dans le sens de sa polarité même sans gravité (clinostat, mutants
  sans amidon), la gravité ne fait que la courber. Ici les grains lourds construisent encore l'axe.
  Avec `statolith_half=3`, toute cellule à dose 3 porte la moitié de ses grains : c'est toute la
  pointe de racine, pas quelques cellules de coiffe.
- Dans le réel, les cellules de coiffe ne poussent pas l'auxine vers le bas : elles la renvoient
  de côté, vers le flanc inférieur, et c'est l'écart d'allongement entre les deux flancs qui courbe
  la racine. Ici le redressement se fait par déplacement du maximum, pas par courbure.

### Les taches du flanc : nombreuses, mais une cellule chacune, à une dose que le flanc ne lit pas (2026-12-02)

Aucune règle ajoutée. Outil neuf : `checks::patch` (les cellules autour d'un point : effectif,
jeunesse, auxine), avec son test ; la sonde `report` l'imprime autour de chaque tache, à 2 et à 5.

Nouvelle référence, carte de 32768, pas 30000, quatre graines : 6 à 18 taches à moins de 30 du
sommet (2 à 10 avant les pompes qui tiennent leur place), de 2 à 19 fois la peau (moyenne de la peau
0,35 à 0,5), dont plusieurs à 2 à 9 sous le sommet. Les taches ne sont donc plus rares.

Autour des taches (graines 2 et 4) :

| Où | Dose de la tache | Dose moyenne à 5 autour | Jeunesse à 2 / à 5 autour |
|---|---|---|---|
| 2 à 9 sous le sommet | 0,4 à 3,7 | 0,15 à 0,8 | 0,6 à 0,77 / 0,5 à 0,74 (la zone jeune de la pointe) |
| 12 à 29 sous le sommet | 0,6 à 7,6 | 0,2 à 1 (2,5 pour la plus forte) | 0,17 à 0,59 / 0,13 à 0,38 |

Lecture : une tache est une cellule isolée, pas une plage. Près de la pointe elle tombe dans un
tissu déjà jeune, où elle ne change rien ; plus bas elle est seule sur un tissu mûr et ne le
rajeunit qu'à peine (0,59 contre 0,34 pour la plus forte). Deux choses manquent pour qu'un organe
en sorte : que la tache soit une plage de plusieurs cellules, et qu'une cellule du flanc réponde à
la dose qu'une tache atteint (1 à 7). Aujourd'hui l'auxine ne garde jeune qu'à la dose d'un bout de
racine (`youth_half=10`, bout de racine à 30 à 60) et ne pousse la croissance qu'à la même échelle
(`half_sat=10`).

Essai sans règle neuve, pour vérifier la lecture (pas 20000 à 30000, carte de 32768) :

| Réglage | Plante | Foyers jeunes en l'air |
|---|---|---|
| référence | tige 134 à 144 × 34 à 37 | 4 à 14 |
| `youth_half=5` | tige 117 × 40, racine 61 × 31 | 24 au pas 20000 |
| `youth_half=3` | carte pleine au pas 20000 : tige 93 × 37, racine 51 × 29 | 29 |

À l'image (`sorties/planches/cmp2.jpg`, non versionnée) : avec `youth_half=3`, chaque tache du
flanc devient une plage ronde de cellules jeunes, espacée des autres, et des excroissances sortent
au bas de la tige. La réponse à la dose est donc bien ce qui manque. Mais ce réglage est celui
qu'on a quitté le 2026-11-28 (l'auxine y choisit qui se divise dans toute la tige) : la tige
s'élargit et la racine aussi. Dans le réel, la réponse est propre au flanc : le maximum d'auxine y
allume, par MONOPTEROS, les gènes AINTEGUMENTA et PLETHORA 3, 5, 7 qui font proliférer l'ébauche
(Prasad et al. 2011, Pinon et al. 2013, non vérifiés en ligne), et il ramollit la paroi (expansines,
Fleming et al. 1997, non vérifié en ligne). Décision à prendre avec Mickaël.

Vu à l'image : sur la peau, l'auxine dessine un réseau de cordons qui se rejoignent, comme des
nervures. Non mesuré.

### Reste de l'audit : l'allongement n'a plus de direction dans la tige (2026-12-02)

Mesuré sur la nouvelle référence (sonde `report`, « upright » : 1 quand le grand axe des cellules
est vertical, 0,5 quand il est tiré au hasard) :

| Génome | Tige, grand axe vertical | Racine |
|---|---|---|
| gravité sentie partout (ancienne béquille) | 0,87 à 0,95 | |
| référence du matin (pompes lentes) | 0,57 à 0,83 | |
| nouvelle référence (pompes qui tiennent leur place) | 0,49 à 0,54 | 0,49 à 0,55 |
| la même, `align` de 100 à 10 000 000 | 0,50 à 0,56 | 0,53 à 0,64 |

Les cellules s'allongent toujours (2 à 2,5 fois plus longues que larges), mais dans n'importe quel
sens : la tige gagne en largeur ce qu'elle perd en hauteur (100 × 29 contre 120 × 25 à 16384
cellules). Tourner plus fort vers le flux n'y change rien : ce n'est pas un flux trop faible, c'est
un flux sans direction commune. Avec des pompes qui tiennent leur place, l'auxine ne descend plus en
nappe droite, elle court dans un réseau de cordons (pompes polarisées à 1,0, tournées vers le bas à
0,2 à 0,5 seulement).

C'est le point 5 de l'audit, maintenant mesuré : la direction d'allongement donnée par le flux
d'auxine ne tenait que parce que la gravité, puis des pompes lentes, forçaient un flux vertical.
Dans le réel, la direction vient des contraintes mécaniques (Hamant 2008). Obstacle à lever avant
d'écrire la règle : dans un organe réel, c'est la peau tendue par la pression des tissus internes
qui porte la contrainte lue par les cellules ; la mécanique de particules d'ici n'a pas de peau
tendue (toutes les cellules collent de la même façon). Il faudra d'abord mesurer si les forces de
contact portent une direction lisible (tenseur des forces par cellule), dans le juge.

Non faits : la réserve de graine dans un organe (cotylédon), la retenue faite par toute cellule à
relais modéré (source Perales 2016 non vérifiée).

### Les forces de contact ne portent pas la direction du réel : il manque une peau tendue (2026-12-02)

Décision de Mickaël (2026-12-02, soir), aux deux questions posées (ordre des chantiers, cause à
ajouter pour les organes) : « choisis toi-même la solution la plus réaliste et la plus fidèle à la
littérature, même si c'est plus long ». Choix pris : 1. la direction d'allongement par les
contraintes mécaniques (c'est elle qui fausse la tige) ; 2. ensuite une réponse propre au flanc pour
les organes (signal de type AINTEGUMENTA/PLETHORA fait par la peau là où son auxine culmine).

Première étape, sans règle : `checks::stress` (avec son test) lit, pour une cellule, ce que ses
voisines lui font le long d'une direction et en travers (poussée si elles se chevauchent, traction
si elles se tiennent à distance). La sonde `report` l'imprime pour la tige, à trois hauteurs,
dedans et dans la peau. Pas 24000, carte de 16384, en millièmes de déplacement par pas (positif :
la cellule est comprimée) :

| Génome | Dedans, le long / en travers | Peau, le long / en travers |
|---|---|---|
| référence, graine 1 | 2,2 à 4,7 / 1,8 à 3,5 | 0,1 à 0,9 / 0,1 à 0,4 |
| référence, graine 2 | 2,2 à 3,5 / 1,3 à 2,6 | 0 à 1 / 0 à 0,3 |
| gravité partout (cellules verticales) | 5,6 à 12,6 / 0,4 à 4 | 0,1 à 1,2 / 0,2 à 0,5 |

Lecture : tout le tissu est comprimé, un peu plus le long de la tige, et nulle part tendu ; la peau
ne porte presque rien. Rien à voir avec un organe réel, où les tissus internes poussent et où la
peau, plus raide, les retient : c'est elle qui est tendue, deux fois plus en travers (en cerceau)
qu'en long, et c'est cette tension que lisent les cellules pour s'allonger en long (Hamant 2008 ;
l'épiderme retient la croissance : Savaldi-Goldstein et al. 2007, Kutschera, non vérifiés en ligne).
Écrire « la cellule s'allonge en travers de sa tension » aujourd'hui ne donnerait rien : il n'y a
pas de tension à lire.

Cause manquante, en amont : la peau comme couche qui tient (paroi externe épaisse, cuticule). Plan
du chantier, dans l'ordre :

1. Dans le juge : une cellule de peau tient ses voisines de peau plus fort et de plus loin. Il faut
   que la cellule sache au pas suivant qu'elle est peau (une case de plus par cellule ; il n'en
   reste pas de libre dans la forme, `shape::RESERVE` et `shape::OUTFLOW` occupent les deux
   dernières). Mesure attendue avec `checks::stress` : peau tendue, plus en travers qu'en long.
2. Si la mesure le montre : la direction d'allongement tourne en travers de la tension la plus
   forte, dans le plan de la peau ; `align` (le flux d'auxine) ne règle plus la direction.
3. Recopie dans `step.wgsl`, comparaison au juge, contrôle d'émergence sur le grand axe vertical des
   cellules de la tige (aujourd'hui 0,5).

### La direction d'allongement héritée de l'embryon : juste pour une graine droite, fausse pour une graine couchée (2026-12-02)

Mandat de Mickaël : « fais ce qui te semble le mieux, toujours pour reproduire les modèles
scientifiques ». Avant le chantier de la peau, une cause plus simple désignée par la mesure : la
graine naît avec une direction d'allongement tirée au hasard, alors que les cellules d'un embryon
sont déjà en files le long de son axe (Gendreau 1997), et que les filles gardent la direction de
leur mère. Gène neuf, éteint : `seed_axis` (la direction d'allongement de la graine est son axe
racine-tige), avec son test. Rien à recopier sur la carte (la graine est posée côté processeur).

Carte de 16384, pas 24000 à 30000 :

| Réglage | Plante | Grand axe vertical, tige / racine |
|---|---|---|
| référence | tige 100 × 29, racine 47 × 22 | 0,5 / 0,55 |
| `seed_axis=1` | tige 96 × 30 | 0,5 / 0,56 |
| `seed_axis=1 align=1`, `0.1`, `0.01` | tiges de 88 à 99 × 29 à 32 | 0,44, 0,36, 0,29 |
| `seed_axis=1 align=0` | pointe perdue au pas 10000 (4 cellules) | 0,95 / 0,98 |
| `seed_axis=1 align=0 restraint_made=0.1`, graines 1 à 3 | tige 116 à 118 × 30, racine 53 à 56 × 19 à 21, une pointe | 0,98 / 0,99 |
| les mêmes, carte de 32768 | tige 157 × 30, racine 75 × 20 | 0,7 à 0,98 |
| les mêmes, graine couchée (`seed_tilt=90`) | tige 68 × 32, racine 32 × 23, 17 foyers | 0,23 à 0,45 |

Lecture :

- Le moindre virage vers le flux d'auxine couche les cellules en travers (0,3, sous le hasard) : le
  flux lu par une cellule va surtout de la peau vers l'intérieur. `align` n'est donc pas seulement
  une cause différente du réel, il donne la mauvaise direction.
- Sans aucun virage, l'axe de l'embryon se transmet intact et la plante droite est la meilleure
  mesurée à ce jour (157 × 30, racine 75 × 20). Mais une graine couchée donne alors une plante
  trapue, aux cellules couchées en travers de sa tige : dans le réel, la jeune pousse se courbe et
  ses cellules relisent leur direction. L'héritage seul serait une béquille pour graine droite.
- La largeur de la tige ne vient pas de l'allongement : cellules verticales ou non, elle fait 30.
  Elle suit la taille de la pointe.

Non adopté : la référence garde `align=10` et `seed_axis=0`. La suite reste le chantier décrit plus
haut (une peau qui tient, puis la direction lue dans la tension des parois), avec une précision :
la règle devra tourner la direction héritée, pas la créer, et le contrôle à passer est une graine
couchée dont les cellules de la tige finissent verticales.

### Une peau qui tient : elle se tend, plus autour de la tige qu'en long, mais la direction ne se lit pas cellule par cellule (2026-12-03)

Chantier ouvert dans l'ordre prévu. Quatre résultats, tous mesurés.

**1. L'identité de peau.** Une case de plus par cellule (`Cell::skin`, de 0 à 1) : la cellule
devient peau là où une part de ses parois ne touche aucune cellule, lentement (`skin_rate`), en
interrupteur (`skin_half`, `skin_steep`), et ses filles en héritent (dans le réel, la couche externe
allume ses propres gènes, ATML1, et se divise dans son plan). Trouvé en chemin : la lecture
`rules::skin`, qui sert à la retenue et à la gravité, vaut zéro sur une surface plane bien rangée
(les voisines d'une cellule de surface l'entourent dans le plan de la peau) : sur une tige de 6000
cellules elle manque quatre cellules de surface sur dix. La part de paroi libre (`rules::exposed`)
sépare mieux : 0,22 à 0,72 en surface, 0,04 à 0,26 dedans. L'identité de peau lit donc `exposed` ;
`rules::skin` n'est pas touchée (la retenue et la gravité en dépendent, à revoir à part).

**2. La peau qui tient.** Deux cellules de peau se tiennent plus fort (`skin_hold`) et de plus loin
(`skin_reach`) que les autres ; au-delà de la portée d'une voisine elles ne font que se tenir (ni
hormone ni voisinage). Mesure (`checks::stress`, lue maintenant le long de la tige, autour d'elle et
à travers la peau ; sonde `report`), en millièmes, négatif : étirée.

| Plante | Dedans, long / autour / à travers | Peau, long / autour / à travers |
|---|---|---|
| référence (identité seule, sans tenue), carte 16384, pas 24000 | 3,8 / 2,5 / 2,5 | 0,8 / -0,3 / 0,5 |
| `skin_hold=3` dès la graine | 4,0 / 2,6 / 2,7 | -0,5 / -1,1 / 0,4 |
| `skin_reach=0.15` dès la graine | 3,3 / 1,8 / 2,1 | -0,2 / -1,1 / 0,2 |
| plante de 6000 cellules poursuivie 1200 pas sur le juge avec `skin_hold=3 skin_reach=0.3` | 4,3 / 3,3 / 3,4 | -0,5 à -2 / -3,1 à -3,3 / 0,2 à 1,2 |

La peau devient donc tendue, et plus autour de la tige qu'en long, comme dans un organe réel
(Hamant 2008, vérifié en ligne pour le principe ; le rapport de deux entre les deux tensions n'a pas
été retrouvé dans les sources lues). Avec `skin_reach=0.15` la tige s'affine (94 × 22 contre
106 × 28), mais la plante pousse moins vite (9800 cellules au pas 24000 contre 16384) : à comparer à
effectif égal avant de conclure. Limites mesurées :

- Tenue trop forte dès la graine (`skin_reach` de 0,3 ou plus, ou `skin_hold=1` avec 0,15) : la
  plante reste à 10 cellules ou perd sa pointe. Dans un petit embryon toutes les cellules sont en
  surface, donc peau ; elles se serrent, et la pression arrête leur croissance (`squeeze_hold`).
- La cause est dans le modèle de la tenue : une attraction, donc une peau qui se contracte d'elle-même
  comme une tension de surface. Une paroi réelle ne tire que si on l'étire au-delà de sa longueur, et
  cède en grandissant (Lockhart). Même leçon que les liens du 2026-11-26 (`bonds.rs`). La version
  fidèle demande une longueur de repos par paire de cellules, ce que le moteur de la carte ne garde
  pas aujourd'hui.
- Trop forte (10 et 0,5), l'ordre s'inverse : plus tendue en long qu'autour.

**3. La direction d'allongement lue dans les contraintes** (`stress_align`). Chaque cellule lit ce
que ses voisines lui font, direction par direction (`Gathered::press`), et sa direction d'allongement
se détourne de sa traction la plus forte ; une cellule de peau la garde dans le plan de la peau.
Règle née dans le juge avec ses tests, recopiée dans `step.wgsl`, comparée cellule par cellule
(`the_skin_holds_and_cells_turn_across_the_pull_like_on_the_judge`). Contrôle prévu (graine couchée
dont les cellules de tige finissent verticales) : **non passé**.

| Réglage (`align=0 seed_axis=1`, carte 16384, pas 24000) | Grand axe vertical, tige (graine droite / couchée) |
|---|---|
| héritage seul (rappel du 2026-12-02) | 0,98 / 0,23 à 0,45 |
| `stress_align` 1, 5 ou 25, sans tenue | 0,53 à 0,64 / 0,54 à 0,64 |
| les mêmes avec `skin_hold=3` | 0,53 à 0,64 / 0,52 à 0,64 |

La règle défait l'axe hérité sans en donner un autre. Cause, mesurée hors ligne sur des plantes
exportées (`sorties/peau/field.py`, non versionné) : lue par une cellule seule, la direction la plus
comprimée est presque au hasard (cosinus moyen avec la verticale 0,56, hasard 0,5), parce que les
contacts d'une cellule avec ses quelques voisines sont irréguliers et figés (elle garde 94 % de ses
voisines sur 1000 pas : moyenner dans le temps n'y change rien). Moyennée sur le voisinage, la même
lecture retrouve l'axe de la tige : 0,73 après deux passes, 0,87 après huit (peau, dans son plan :
0,76 sans tenue, 0,83 avec). La direction est donc dans le champ de contraintes, pas dans les
contacts d'une cellule : dans un tissu réel les parois sont continues et la contrainte est un champ
lisse à l'échelle de la cellule.

Deuxième mesure hors ligne, sur une graine couchée aux cellules couchées (héritage seul) : le champ
de compression du dedans suit les cellules (0,18), pas la tige, car une cellule allongée pousse dans
son sens. « S'allonger vers sa plus forte compression » s'entretient donc tout seul dans le dedans
et ne redresse rien ; seule la peau tendue peut porter la direction de l'organe (c'est la thèse de
la peau qui commande, Kutschera et Niklas 2007 ; pour le dedans, les sources lues disent que rien
n'est établi, Bou Daher et al. 2018).

Effet de bord trouvé : garder la direction dans le plan de la peau efface l'axe hérité de la graine,
puisque tout l'embryon est peau (grand axe 0,5 dès qu'il y a une identité de peau, même sans
`stress_align`).

**4. État du code.** Tout est éteint dans la référence (`skin_rate=0`, `skin_hold=0`,
`skin_reach=0`, `stress_align=0`), qui ne change pas. La case `skin` voyage avec la jeunesse sur la
carte (deux nombres par cellule au lieu d'un).

Suite, dans l'ordre :

1. Lire la contrainte comme un champ : chaque cellule garde une contrainte ressentie, qui se
   partage avec ses voisines de proche en proche (six nombres de plus par cellule), et c'est elle
   que lit la direction ; d'abord dans la peau seule.
   Émulé hors ligne sur la plante de référence (ressentie += mémoire × (lue - ressentie) + partage ×
   somme des écarts aux voisines, à l'équilibre) : mémoire 0,002 et partage 0,02 donnent 0,95 dedans
   et 0,86 dans la peau ; 0,005 et 0,02 : 0,90 et 0,82 ; 0,01 et 0,02 : 0,86 et 0,78. Sur la carte, la
   case `skin` et ces six nombres peuvent loger avec la jeunesse (huit nombres par cellule), sans
   tampon de plus.
2. Rendre la tenue de la peau fidèle (une paroi qui ne tire qu'étirée et qui cède), pour qu'elle
   n'écrase plus l'embryon ni la pointe.
3. La réponse propre au flanc (signal de type AINTEGUMENTA/PLETHORA), inchangée.

### La contrainte ressentie et partagée : la graine couchée donne une tige aux cellules verticales (2026-12-03)

Premier point de la suite, fait. Chaque cellule garde une contrainte ressentie (`Cell::felt`, six
nombres, rangés comme `Gathered::press`) : elle va lentement vers ce que ses voisines lui font
(`stress_memory`) et s'égalise avec celle de ses voisines (`stress_spread`), parce que les parois
d'un tissu forment une charpente continue. La direction d'allongement (`stress_align`) lit cette
contrainte ressentie, plus ce que les contacts du moment disent. Les filles héritent de la
contrainte de leur mère. Trois tests chiffrés dans le juge (la prise lente, le partage sans perte,
le champ qui devient lisse sur un tissu figé), recopie dans `step.wgsl` (la peau et les six nombres
logent avec la jeunesse : huit nombres par cellule, même tampon), comparaison cellule par cellule
au juge sur les deux adaptateurs (écart de contrainte ressentie sous 1e-5).

Contrôle prévu, **passé** : graine couchée (`seed_tilt=90 seed_axis=1 align=0 skin_rate=0.01`,
`stress_memory=0.002 stress_spread=0.02`), carte de 16384, pas 24000, grand axe vertical des
cellules de la tige (plus basse et plus haute des cinq tranches sous la pointe ; la pointe,
encore ronde, lit 0,5 à 0,65) :

| Réglage | Graine droite | Graine couchée | Plante couchée |
|---|---|---|---|
| héritage seul (rappel du 2026-12-02, sans peau) | 0,98 | 0,23 à 0,45 | tige 68 × 32 |
| `stress_align=0` (identité de peau seule) | 0,52 | 0,50 à 0,52 | tige 98 × 30 |
| `stress_align=1`, `skin_hold=3` | 0,57 à 0,81 | 0,64 à 0,84 | tige 101 × 29 |
| `stress_align=2` | | 0,68 à 0,88 | tige 105 × 26 |
| `stress_align=5`, `skin_hold=3`, graines 1 à 3 et référence | 0,64 à 0,86 | 0,61 à 0,92 | tiges 97 à 110 × 24 à 26 |
| `stress_align=5`, sans tenue (`skin_hold=0`) | | 0,75 à 0,93 | tige 111 × 26, racine 59 × 21 |
| `stress_align=5`, sans axe hérité (`seed_axis=0`) | 0,78 à 0,91 | 0,71 à 0,87 | tige 99 × 27 |
| `stress_align=10`, `skin_hold=3` | | 0,79 à 0,93 | tige 105 × 26 |
| `stress_align=25`, `skin_hold=3` | 0,82 à 0,92 | pointe perdue (3100 cellules) | |
| `stress_align=5` sans partage (`stress_memory=0.02 stress_spread=0`) | | 0,54 à 0,65 | tige 105 × 29 |
| `stress_align=5`, partage quatre fois plus lent (`stress_spread=0.005`) | | 0,50 à 0,88 | tige 101 × 30 |
| `stress_align=5`, mémoire cinq fois plus rapide (`stress_memory=0.01`) | | 0,57 à 0,84 | 7900 cellules, 5 foyers |
| `stress_align=5`, sans identité de peau (`skin_rate=0`) | | 0,76 à 0,91 | pointe perdue (4300 cellules, 8 foyers) |
| `stress_align=5`, graine penchée à 45° | | 0,78 à 0,92 | tige 110 × 28 |

Lecture :

- La direction ne vient plus de la pose de la graine : droite, penchée ou couchée, avec ou sans axe
  hérité, les cellules de la tige finissent le long de la tige. C'est le partage qui la donne :
  sans lui, la même règle rend à peu près le hasard (0,54 à 0,65).
- La tenue de la peau n'y est pour rien : sans elle le résultat est le même. Ce qui porte la
  direction ici est la compression du dedans, plus forte le long de la tige qu'en travers (8 contre
  2,5 millièmes, sonde `report`), et non la tension de la peau (0,6 millième sans tenue). L'émulation
  hors ligne du 2026-12-03 disait que le champ du dedans suit les cellules et ne redresse rien : sur
  la plante qui pousse, il redresse. Pour les tissus internes, les sources lues ne tranchent pas
  (Bou Daher 2018) : la règle codée est celle des parois (s'allonger en travers de sa plus forte
  traction, Hamant 2008), appliquée à toutes les cellules. À garder en tête : c'est fidèle pour la
  peau, plausible et non établi pour le dedans.
- L'identité de peau est nécessaire : sans elle la direction des cellules du dehors sort du plan de
  la peau et la pointe se perd.
- Trop fort (25), une graine couchée perd sa pointe.

Adopté dans la référence (mandat de Mickaël : l'option la plus fidèle, sans redemander) :
`stress_align=5`, `skin_rate=0.01`, `seed_axis=1`, `align=0` (le flux d'auxine ne règle plus la
direction : cause différente du réel, point 5 de l'audit, et direction fausse, mesuré le
2026-12-02). Comparaison à conditions égales, carte de 32768, pas 30000, quatre graines, droites
et couchées :

| | Ancienne référence | Nouvelle référence |
|---|---|---|
| Tige | 134 à 146 × 32 à 37 | 134 à 147 × 26 à 30 |
| Racine | 59 à 73 × 25 à 41 | 63 à 75 × 21 à 37 |
| Foyers jeunes de six cellules ou plus | 4 à 13 | 1 à 7 (1 dans cinq cas sur huit) |
| Grand axe vertical, tige / racine | 0,5 / 0,5 (mesure du 2026-12-02) | 0,80 à 0,95 / 0,65 à 0,94 |
| Cap du bout de racine | 7 à 87° | 11 à 96° |
| Cellules au pas 30000 | 30500 à 32768 | 17400 à 26200 |

Contrôle d'émergence ajouté (`a_seed_lying_on_its_side_grows_a_stem_whose_cells_stand_along_it`) :
0,88 sur deux graines couchées, contre 0,53 et 0,54 sans partage. Le test de la racine d'une graine
couchée a vu son seuil bouger (sans sens de la gravité, le pic d'auxine reste à 15 de profondeur au
lieu de 2 ; avec, 61 ; trois graines sans ce sens : 8 à 18, cap à 49 à 114°) : le fait mesuré
tient.

### La tenue de la peau devient une paroi qui cède : elle n'écrase plus l'embryon, sans gain sur la plante (2026-12-03)

Deuxième point de la suite. Mesure de départ sur la nouvelle référence (carte 16384, pas 24000) :
la tenue en attraction nuit (`skin_hold=3` : tige 89 × 27 contre 106 × 25 ; `skin_hold=10` : pointe
perdue) et toute portée allongée écrase la plante, même sans tenue plus forte (`skin_reach=0.3`
seul : 3300 cellules ; avec `skin_hold=3` : 10 cellules). C'est bien l'attraction qui ramène au
contact des cellules qui ne se touchent pas.

Règle neuve, née dans le juge avec son test
(`the_outer_wall_of_the_skin_pulls_only_when_stretched_and_gives_way`), recopiée dans `step.wgsl`
et comparée au juge : la paroi externe de deux cellules de peau ne tire qu'étirée au-delà de sa
longueur de repos (le contact, plus ce que la paroi de chacune a déjà cédé, `Cell::slack`, un
nombre par cellule) ; étirée au-delà de ce qu'elle tient (`skin_firm`), elle cède pour de bon
(`skin_yield`, Lockhart 1965). L'adhérence ordinaire ne change pas et garde sa portée. Sur la
carte, le tampon de la jeunesse passe à douze nombres par cellule (trois libres). Limite assumée :
la longueur de repos est tenue par cellule, pas par paire de cellules (la carte ne garde pas de
paires) ; une paroi par paire reste la version exacte.

| Réglage (`skin_firm=0.05`, carte 16384, pas 24000) | Plante | Peau, long / autour (millièmes, négatif : étirée) |
|---|---|---|
| sans tenue (référence) | 13700 cellules, tige 106 × 25 | 0,4 / -0,4 |
| `skin_hold=3`, `skin_yield=0.01` | 15400, tige 109 × 26 | 1,2 / -0,4 |
| `skin_hold=10`, `skin_yield=0.01` | carte pleine, tige 105 × 29 | -0,2 / -0,9 |
| `skin_hold=3 skin_reach=0.3`, `skin_yield=0.01` | carte pleine, tige 98 × 37 | 0,7 / -0,2 |
| les mêmes, paroi qui ne cède pas (`skin_yield=0`) | 1460 cellules, pointe perdue | -4,1 / -6,4 |
| `skin_hold=10 skin_reach=0.3`, `skin_yield=0.01` | carte pleine, tige 97 × 33 | 0,2 / -0,4 |
| `skin_hold=10`, `skin_yield=0.001` | 9150 cellules, tige 97 × 24 | -1,0 / -2,0 |
| `skin_hold=30 skin_reach=0.3` | 8 cellules | |

Carte de 32768, pas 30000, quatre graines, `skin_hold=10` : avec `skin_yield=0.001`, 4200 à 19500
cellules, 1 à 8 foyers, une pointe perdue (graine 3), tiges 23 à 36 de large ; avec 0,003, 13200 à
21300 cellules, tiges 109 à 137 × 26 à 30, pointes de 330 à 530, peau à -1 à -1,6 autour contre
0 à -1 en long.

Lecture : le but du point est atteint (la paroi qui cède n'écrase plus l'embryon, et la peau se
tend plus autour de la tige qu'en long, jusqu'au rapport de deux quand elle cède lentement). Mais
rien de mesuré ne s'améliore sur la plante : la tige n'est pas plus fine, la pousse est plus lente,
et une paroi lente perd une pointe sur quatre. La direction d'allongement n'en a pas besoin (section
précédente). **Non adopté** : `skin_hold=0` reste la référence ; `skin_firm=0.05` et
`skin_yield=0.01` sont les valeurs d'essai. La largeur de la tige suit la taille de la pointe, pas
la tenue de la peau.

### La réponse du flanc : elle existe, mais c'est la racine et le pied de la plantule qui répondent (2026-12-03)

Troisième point de la suite. Sur la nouvelle référence, les taches d'auxine de la peau à moins de
30 du sommet sont 13 à 14, à une dose de 1 à 4 (2 à 8 fois la moyenne de la peau, 0,43 à 0,49),
dont la moitié à moins de 10 du sommet dans un tissu encore jeune (0,5 à 0,75).

Règle neuve, née dans le juge avec son test
(`a_young_skin_cell_switches_on_a_new_organ_where_its_auxin_peaks`), recopiée dans `step.wgsl` et
comparée au juge : une cellule de peau allume les gènes d'un organe neuf (`Cell::bud`, de 0 à 1)
là où son auxine culmine, en interrupteur (`bud_half`, `bud_steep`), lentement (`bud_rate`), et
seulement autant qu'elle est encore jeune ; ses filles en héritent ; allumée, elle reste jeune et
croît. Rien ne passe aux voisines. La sonde `report` compte les cellules allumées (à 0,2 ou plus)
près du sommet, plus bas sur la tige et dans le sol.

Carte de 32768 :

| Réglage | Plante | Cellules allumées près du sommet / plus bas / dans le sol |
|---|---|---|
| éteint (référence), pas 20000 | 10800 cellules, tige 86 × 24, racine 38 × 25, 1 foyer | |
| `bud_rate=0.01 bud_half=3`, graine 2, pas 20000 | 30300 cellules, tige 93 × 35, racine 65 × 33, 18 foyers | 27 / 297 / 1019 |
| `bud_rate=0.01 bud_half=2`, pas 16000 | carte pleine, tige 68 × 49, racine 46 × 44, 11 foyers | 14 / 97 / 698 (au pas 12000 : 82 / 283 / 1537) |
| `bud_rate=0.01 bud_half=1`, pas 20000 | carte pleine, tige 63 × 55, grand axe des cellules 0,3 à 0,5 | |
| `bud_rate=0.001 bud_half=2`, pas 12000 | 31400 cellules, tige 54 × 41, racine 44 × 38, 20 foyers | 102 / 884 / 5075 |

Lecture :

- La réponse à la dose marche : des cellules s'allument près du sommet, à 10 à 23 de l'axe, donc
  sur le flanc, et la plante pousse deux à trois fois plus vite.
- Mais dix fois plus de cellules s'allument dans le sol : la peau de la racine est jeune et bien
  plus riche en auxine que le flanc de la tige. Le pied de la plantule s'allume aussi, dès
  l'embryon (toute sa peau est jeune, par la réserve), et le reste. La plante devient un tubercule.
- La règle « peau jeune où l'auxine culmine » ne suffit donc pas : rien, dans ce qu'une cellule
  sent aujourd'hui, ne distingue le flanc d'une pointe de tige d'une autre peau jeune. Dans le
  réel, la racine a sa propre réponse à l'auxine (les PLETHORA de la pointe, déjà là par
  `youth_half`) et ses organes latéraux naissent de l'intérieur, pas de la peau.

**Non adopté** : `bud_rate=0` reste la référence. Causes à vérifier dans la littérature avant
d'en coder une (aucune n'est choisie, pour ne pas poser de béquille) : le contexte propre à la
pointe de tige (cytokinine, signal de type STM), la lumière reçue par la peau, et la réserve de
graine qui rend tout l'embryon jeune (déjà notée comme béquille partielle dans l'audit, et qui
allume ici le pied de la plantule).

### Ce qui distingue le flanc : la cytokinine entendue, et le relais qui retient (2026-12-03, soir)

Question posée : quelle cause, dans le réel, distingue le flanc d'une pointe de tige d'une autre
peau jeune ? En commençant par la réserve de graine.

Sources lues en ligne ce jour (résumé ou texte ; « non lu » marque ce qui ne l'a pas été) :

- La réserve. Le sucre ne rajeunit rien : il réveille les deux méristèmes déjà posés dans
  l'embryon, et l'identité de leurs cellules ne dépend pas de lui
  ([Xiong 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC4140196/)). Dans la racine le sucre
  suffit ; dans la tige il faut le sucre et la lumière
  ([Li 2017](https://pmc.ncbi.nlm.nih.gov/articles/PMC5347562/),
  [Pfeiffer 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC4969040/)). L'hypocotyle s'allonge
  sans se diviser (Gendreau 1997, résumé). Les méristèmes sont posés pendant la formation de
  l'embryon ([Capron 2009](https://pmc.ncbi.nlm.nih.gov/articles/PMC3243344)).
- Le centre de la pointe tient de l'auxine et la perçoit, mais n'y répond pas : WUS y éteint les
  gènes de la réponse (MONOPTEROS, TIR1) ; WUS retiré, la réponse gagne le centre en un jour
  ([Ma 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6841675/), texte).
- L'auxine posée au centre d'une pointe donne un organe en anneau autour, jamais au centre ; la
  dose règle la taille de l'organe, pas sa place le long de la tige
  ([Reinhardt 2000](https://europepmc.org/article/MED/10760240), résumé ; Reinhardt 2003, texte).
- À l'obscurité, une pointe de tomate cesse de faire des organes ; la lumière les ramène, par la
  cytokinine ([Yoshida 2011](https://europepmc.org/article/MED/21724835), résumé ; « la
  cytokinine seule les ramène dans le noir » : non lu).
- L'identité de racine est posée dans l'embryon par les PLETHORA, qui dépendent de l'auxine
  ([Aida 2004](https://europepmc.org/article/MED/15454085), résumé). L'hypocotyle est tenu hors
  d'état de faire des feuilles par les KANADI : sans eux, il en fait
  ([Izhaki et Bowman 2007](https://europepmc.org/article/MED/17307928), résumé). Les feuilles
  naissent à la frontière entre deux domaines posés d'avance
  ([Caggiano 2017](https://europepmc.org/article/MED/28895530), résumé).

Sur la réserve, une précision propre au modèle : la graine part d'une seule cellule, donc la
réserve couvre ici la formation de l'embryon (où toutes les cellules se divisent, dans le réel
aussi), pas seulement la germination. La béquille notée dans l'audit est ailleurs : rien ne pose
les deux pôles pendant ce temps, et la réserve est tenue par chaque cellule au lieu de venir d'un
organe.

Mesure d'abord (sonde `report`, ligne neuve « young skin » : ce que tient et reçoit la peau jeune,
par endroit), référence, carte de 32768, concentrations :

| Peau jeune | Cellules | Auxine | Lumière | Cytokinine | Relais | Réserve |
|---|---|---|---|---|---|---|
| près du sommet, pas 2000 | 20 | 1,5 | 0,43 | 3,8 | 1,3 | 0,48 |
| dans le sol, pas 2000 | 50 | 2,7 | 0,01 | 1,6 | 0,7 | 0,84 |
| près du sommet, pas 6000 à 20000 | 72 à 186 | 0,3 à 0,8 | 0,31 à 0,38 | 2,3 à 2,8 | 2,7 à 4,0 | 0 |
| dans le sol, pas 6000 à 20000 | 31 à 110 | 13 à 23 | 0 | 0,01 à 0,15 | 0,01 à 0,1 | 0 |

La cytokinine sépare les deux peaux d'un facteur vingt à deux cents dès que l'embryon a vécu ; la
réserve n'est plus là depuis longtemps (0,02 au pas 4000) quand la racine s'allumait.

Règle corrigée, dans le juge avec son test
(`a_young_skin_cell_switches_on_a_new_organ_where_its_auxin_peaks`, étendu), recopiée dans
`step.wgsl`, comparée au juge sur les deux adaptateurs : la réponse d'une cellule de peau jeune à
son auxine est multipliée par ce qu'elle entend de sa cytokinine (`rules::ck_heard`, la lecture
déjà en place, freins compris) et retenue par le relais qu'elle tient (un moins `told`). Aucun
réglage neuf.

Carte de 32768, pas 20000, `bud_rate=0.01` :

| Réglage | Plante | Allumées près du sommet / plus bas / dans le sol |
|---|---|---|
| avant la correction, `bud_half=2` (rappel, pas 16000) | carte pleine, tige 68 × 49, 11 foyers | 14 / 97 / 698 |
| `bud_half=2` | 13200 cellules, tige 92 × 25, racine 44 × 21, 1 foyer | 0 à 1 / 0 / 0 |
| `bud_half=1` | 17800, tige 94 × 28, racine 46 × 22, 1 à 3 foyers | 2 à 7 / 0 à 2 / 0 |
| `bud_half=1`, graine 2 | 16000, tige 93 × 29, racine 50 × 23, 2 à 5 foyers | 0 à 6 / 1 à 6 / 0 |
| `bud_half=1`, graine couchée | 13400, tige 92 × 29, racine 46 × 25, 1 à 6 foyers | 0 à 9 / 0 à 23 / 0 |
| `bud_half=0.5` | 16200, tige 91 × 33, racine 44 × 36, 1 à 10 foyers | 0 à 4 / 4 à 15 / 0 à 1 |

Lecture :

- La racine et le pied de la plantule ne s'allument plus, et la plante reste une plante. Les
  cellules allumées sont à 3 à 21 de l'axe, sur le flanc le plus souvent. La cause manquante était là : la peau de
  la racine n'entend aucune cytokinine.
- La réserve de graine n'y était pour rien : elle n'a pas changé, et le pied ne s'allume plus.
  Elle reste une béquille partielle pour une autre raison (plus haut).
- Les deux causes ne sont pas séparées par la mesure : dans le sol c'est la cytokinine qui manque
  (0,01 à 0,15) ; la part du relais au centre de la pointe n'a pas été mesurée seule.
- Aucun organe ne sort : quelques cellules allumées, qui descendent avec la tige (« plus bas »).
  C'est le défaut déjà mesuré le 2026-12-02 : des taches d'une cellule, à faible dose. Le réel
  dit quoi regarder ensuite : la dose règle la taille de l'organe (Reinhardt), les pompes de la
  peau convergent vers la tache et la nourrissent, et la pointe du modèle est vidée de son auxine
  (défaut connu).
- Non codés, faute de signal existant pour les porter : l'identité de racine posée dans l'embryon
  (PLETHORA), la tenue de l'hypocotyle (KANADI), la frontière dessus-dessous des feuilles. À
  reprendre si une mesure les désigne.

**Non adopté** : `bud_rate=0` reste la référence, la règle corrigée attend qu'un organe sorte.

### Pourquoi aucun organe ne sort : la pointe ne retient pas son auxine (2026-12-03, soir)

Mandat de Mickaël : faire ce qui sert le mieux le réalisme, puis enchaîner.

Sources lues en ligne ce jour (résumé ou texte) :

- Le centre de la pointe n'est pas pauvre en auxine : c'est une zone d'auxine haute et permanente,
  les pompes de la peau convergent vers lui, et les taches naissent comme des doigts qui en
  sortent, puis s'en détachent ; elles voyagent dans le tissu, elles ne sont pas attachées à des
  cellules ([Galvan-Ampudia 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC7205470/), texte). Le
  centre y répond peu (même source, et [Ma 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6841675/)).
- L'auxine allume les gènes de ses propres pompes, par sa voie de réponse
  ([Vieten 2005](https://europepmc.org/article/MED/16192309), résumé). Dans les couches du dedans,
  les pompes ne montent qu'à l'endroit d'un organe naissant, d'abord sans orientation (Reinhardt
  2003, texte).
- Les pompes des voisines se tournent vers les cellules qui répondent fort à l'auxine, y compris
  d'une couche à l'autre : c'est ce recrutement qui fait une tache de plusieurs cellules
  ([Bhatia 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5154752/), texte). Les pompes de la peau
  seule suffisent à placer les organes, si la peau reprend l'auxine qui fuit (transporteurs
  d'entrée ; [Kierzkowski 2013](https://europepmc.org/article/MED/24091013),
  [Bainbridge 2008](https://europepmc.org/article/MED/18347099), résumés).
- La bosse est d'abord mécanique et vient du dedans : sous la peau, les pectines changent et la
  paroi ramollit avant que rien ne sorte, en aval de l'auxine ; cela suffit à faire une bosse, pas
  un organe ([Peaucelle 2011](https://europepmc.org/article/MED/21982593), résumé ;
  [Braybrook et Peaucelle 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC3595255/), texte). La
  prolifération l'entretient ([Yamaguchi 2013](https://europepmc.org/article/MED/23375585), résumé).
- L'auxine de la pointe est faite surtout dans les jeunes organes, après leur départ, et monte par
  la peau (Reinhardt 2003 ; [Cheng 2006](https://europepmc.org/article/MED/16818609), résumé ;
  Galvan-Ampudia 2020).

Mesures neuves dans la sonde `report` : ce que tiennent les cellules riches en auxine près du
sommet et ce qu'elles tenaient mille pas avant ; l'orientation des pompes de la pointe (peau et
dedans) ; le bilan d'auxine du haut de la tige par tranches (`checks::budget`, déjà là pour la
racine).

Constats sur la référence d'avant ce soir (carte de 32768) :

- Les cellules riches en auxine près du sommet sont rares (0 à 15) et la moitié le reste mille pas :
  les taches ne clignotent pas, elles manquent d'auxine.
- La pointe tient 0,1 (dedans) à 0,3 (peau), alors que sa fabrication seule donnerait environ 7.
  Bilan par tranches de 4 : chaque tranche fabrique 0,7 à 0,9 par pas, en perd 0,03 à 0,09 par
  usure, et le reste part vers le bas par les pompes. Une cellule renouvelle son auxine en une
  trentaine de pas.
- Toutes les cellules de la pointe sont pleinement orientées (0,93 à 0,97), vers le haut et vers
  la peau dans l'ancienne référence, vers le bas avec `relay_dulls=1 pin_half=1` : la pointe est
  un tapis roulant dans les deux cas.
- Ce n'est pas la diffusion : dix fois plus faible (`diffusion=0.002`), la pointe tient la même
  dose.

Deux règles neuves, nées dans le juge avec leurs tests
(`a_cell_carries_pumps_as_far_as_it_answers_auxin`,
`the_relay_keeps_auxin_from_switching_cytokinin_off`), recopiées dans `step.wgsl`, comparées au
juge sur les deux adaptateurs (`cells_carry_pumps_as_far_as_they_answer_auxin_like_on_the_judge`) :

- `relay_dulls` : le relais retient tout ce qu'une cellule fait en réponse à l'auxine (Ma 2019) :
  la réponse du flanc (déjà codée ce soir), la coupure de la cytokinine par l'auxine (`ck_block`,
  l'effet AHP6) et l'allumage des pompes.
- `pin_half` : une cellule porte ses pompes à proportion de l'auxine à laquelle elle répond
  (Vieten 2005).

| Réglage (carte 32768) | Plante | Pointe, auxine de sa peau |
|---|---|---|
| référence d'avant, pas 20000 | 10800 cellules, tige 86 × 24, racine 38 × 25 | 570 à 980 cellules, 0,34 |
| `pin_half=0.3`, pas 20000 | 8800, tige 87 × 24 | 250 à 530, 0,36 |
| `pin_half=1` ou `3`, pas 20000 | 1200 à 1600 cellules | pointe perdue |
| `relay_dulls=1`, pas 20000 | carte pleine, tige 105 × 36, racine 48 × 23 | 1800 à 2800, 0,25 |
| `relay_dulls=1 pin_half=1`, pas 15000 | 14100, tige 80 × 28 | 1530, 0,33 |
| `relay_dulls=1 pin_half=5`, pas 15000 | 12800, tige 76 × 28, racine 27 × 19 | 1400, 0,64 |
| `relay_dulls=1 restraint_made=0.16`, pas 20000 | 14000, tige 93 × 25, racine 47 × 18 | 1330 |
| `relay_dulls=1 restraint_made=0.2` ou `0.25` | 2000 à 3300 cellules | pointe perdue |

Lecture :

- Garder l'auxine dans la pointe sans la retenue par le relais perd la pointe : l'auxine y coupe la
  cytokinine. La pointe de l'ancienne référence ne vivait que vidée de son auxine, à l'inverse du
  réel. Avec `relay_dulls`, elle tient quelle que soit sa dose.
- `pin_half` ne remonte la dose que d'un facteur deux : tant que chaque cellule est pleinement
  orientée, elle expédie ce qu'elle tient. Laissé éteint.
- Ce qui manque est donc dans l'orientation, pas dans le nombre de pompes : dans le réel, les
  cellules du dedans de la pointe ne sont pas orientées (elles ne le deviennent que sous un organe
  naissant, Reinhardt 2003) et la peau converge vers le centre et vers les taches. Dans le modèle,
  toute cellule naît avec la polarité pleine de sa mère et la garde (`seed_polarity`, `pin_hold`).

**Adopté dans la référence** : `relay_dulls=1`, avec `restraint_made=0.16` pour garder la taille de
la pointe. Carte de 32768, pas 30000, quatre graines (1 à 3, droites et couchées) :

| | Référence d'avant | Nouvelle référence |
|---|---|---|
| Tige | 134 à 147 × 26 à 30 | 152 à 158 × 31 à 32 |
| Racine | 63 à 75 × 21 à 37 | 65 à 75 × 21 à 24 |
| Pointe | 660 à 1190 | 800 à 1550 |
| Foyers jeunes de six cellules ou plus | 1 à 7 | 1, 1, 2 et 6 |
| Grand axe vertical dans la tige | 0,80 à 0,95 | 0,79 à 0,95 (0,60 sous la pointe) |
| Cap du bout de racine | 11 à 96° | 14 à 85° |
| Cellules au pas 30000 | 17400 à 26200 | 30700 à 32768 (carte pleine) |

Prix : la tige est un peu plus large (31 à 32). À remesurer sur cette référence : la réponse du
flanc (`bud_rate`), mesurée avant l'adoption.

Suite, dans l'ordre que les sources donnent :

1. L'orientation des pompes du dedans de la pointe : ne plus hériter d'une polarité pleine là où
   rien ne la tient. Contrôle prévu : le centre de la pointe plus riche en auxine que son flanc,
   sans perdre le courant de la tige ni la racine.
2. Les pompes des voisines tournées vers la cellule qui répond (et non vers la plus riche) : des
   taches de plusieurs cellules.
3. La bosse : la paroi qui ramollit sous la peau là où l'auxine est répondue.

### Les pompes du dedans de la pointe, celles tournées vers qui répond, la bosse : cinq règles, aucune adoptée (2026-12-03, nuit)

Mandat : les trois étapes de la section précédente, dans l'ordre, puis remesurer `bud_rate`.

Sources lues en ligne cette nuit (résumé ou texte) :

- Après une division, les pompes garnissent d'abord les deux faces de la paroi neuve, puis une
  face les perd : la polarité d'une fille se refait, elle ne s'hérite pas entière
  ([Men 2008](https://europepmc.org/article/MED/18223643), résumé ; mesuré sur PIN2, dans la
  racine). L'article qui disait que toute pompe neuve arrive sans orientation (Dhonukshe 2008) est
  rétracté : il n'appuie rien ici.
- Les pompes des voisines se tournent vers les cellules où la réponse à l'auxine est forte, d'une
  couche à l'autre aussi ; le signal proposé est l'auxine elle-même, la contrainte mécanique
  restant une explication possible
  ([Bhatia 2016](https://pmc.ncbi.nlm.nih.gov/articles/PMC5154752/), texte).
- Non lus (pages bloquées) : Heisler 2005 et de Reuille 2006, sur les pompes de la peau au centre
  de la pointe. Ce qui est dit plus bas de la peau du réel repose sur Reinhardt 2003 et Bainbridge
  2008, déjà cités.

Mesures neuves dans la sonde `report` : les trois attraits qui déplacent les pompes d'une cellule
de la pointe (`checks::pulls_on` : vers la voisine riche, le long du flux, vers le bas), et l'auxine
du tiers intérieur contre le tiers extérieur des couches, 4 sous le sommet. La comparaison au juge
lit maintenant aussi la polarité des pompes, cellule par cellule (`Gap::pin`).

Constat sur la référence : au dedans de la pointe, l'attrait vers la voisine riche vaut 0,30,
celui du flux 0,14, la gravité 0,02. Les pompes n'y sont pas « tenues par rien » : elles suivent
des écarts d'auxine entre voisines qui ne sont que du bruit (des cellules à 0,06 contre 0,4), et
ne pointent nulle part en moyenne (vers le bas -0,16, vers le dehors 0,12).

Cinq règles, nées dans le juge avec leurs tests, recopiées dans `step.wgsl` et `divide.wgsl`,
comparées au juge sur les deux adaptateurs
(`pumps_and_walls_follow_the_auxin_answer_like_on_the_judge`), toutes éteintes par défaut :

- `pin_plate` : à la division, chaque fille porte cette part de ses pompes sur sa paroi neuve,
  face à sa sœur (Men 2008). Un tiers est la part de cette paroi dans la surface d'une demi-sphère.
- `pin_half`, changée : seules les cellules sous la peau portent leurs pompes à proportion de
  l'auxine répondue ; la peau les porte toutes (Reinhardt 2003). Appliquée à toutes les cellules,
  comme la veille, elle efface toutes les taches de la peau (0 pic contre 8 à 11).
- `pin_heeds` : une cellule tourne ses pompes vers les voisines qui répondent à l'auxine, et non
  vers les plus riches (Bhatia 2016) ; le relais retient cette réponse.
- `wall_soft` : sous la peau, la paroi ramollit là où l'auxine est répondue, et la cellule grandit
  plus vite pour la même poussée (Peaucelle 2011). La réponse est celle de `bud` (même seuil,
  cytokinine entendue, relais).
- `skin_takes` : la peau reprend l'auxine des parois ; ce qui fuit entre une cellule de peau et
  une cellule du dedans s'équilibre avec la peau plus riche (Bainbridge 2008).

Carte de 32768, pas 20000, quatre graines (1 à 3 droites, 1 couchée). Auxine en concentration.

| Réglage | Cellules | Pointe | Auxine peau / dedans de la pointe | Centre / flanc | Pics sur la peau |
|---|---|---|---|---|---|
| référence | 14100 à 16400 | 1250 à 1330 | 0,21 à 0,39 / 0,14 à 0,17 | 0,06 à 0,20 / 0,20 à 0,42 | 7 à 19 |
| `pin_plate=0.333` | 7200 à 14800 | 590 à 1210 | 0,30 à 0,35 / 0,15 à 0,27 | 0,11 à 0,31 / 0,19 à 0,34 | 7 à 12 |
| + `pin_half=1` | 1900 à 18700 | 6, 575, 831, 1238 | 0,05 à 0,06 / 0,29 à 0,31 | 0,33 à 0,40 / 0,07 à 0,10 | 0 à 1 |
| + `pin_heeds=1` (sans `pin_half`) | 2000 à 17900 | 38, 949, 1179, 1497 | 0,30 à 0,37 / 0,16 à 0,17 | 0,09 à 0,24 / 0,22 à 0,31 | 14 à 16 |
| + `pin_half=1 pin_heeds=1` | 1300 à 21300 | 0, 935, 1291, 1832 | 0,06 / 0,29 à 0,33 | 0,36 à 0,39 / 0,09 à 0,10 | 0 à 1 |
| + `skin_takes=2` (sans `pin_half`) | 4500 à 16600 | 18, 586, 820, 996 | 0,48 à 0,68 / 0,17 à 0,34 | 0,05 à 0,27 / 0,42 à 0,76 | 8 à 11 |
| + `pin_half=1 skin_takes=2` | 2000 à 13400 | 292 à 908 | 0,06 à 0,07 / 0,29 à 0,31 | 0,35 à 0,37 / 0,08 à 0,12 | 0 à 3 |
| + `pin_half=1 skin_takes=5` | 1500 à 13300 | 0, 0, 656, 774 | 0,06 / 0,29 à 0,30 | 0,35 à 0,37 / 0,08 à 0,10 | 0 à 1 |
| tout (`pin_half=1 pin_heeds=1 skin_takes=2 wall_soft=2`, `bud_rate=0.01 bud_half=1`) | 7500 à 12100 | 520 à 600 | 0,06 à 0,07 / 0,26 à 0,28 | 0,31 à 0,40 / 0,08 à 0,12 | 0 à 1 |

(« + » : par-dessus `pin_plate=0.333`. Les pointes perdues sont comptées, pas écartées.)

`bud_rate` remesuré (`bud_rate=0.01 bud_half=1`), mêmes cartes, cellules allumées près du sommet /
plus bas / dans le sol :

| Réglage | Plante | Allumées |
|---|---|---|
| référence | 18300 à 23300, tige 94 à 101 × 29 à 35, 3 à 12 foyers | 0 à 5 / 12 à 27 / 0 à 4 |
| + `wall_soft=2` | 12800 à 16100, tige 92 à 98 × 25 à 28, 2 à 8 foyers | 0 à 4 / 3 à 45 / 0 à 5 |
| `pin_plate=0.333` | 7400 à 22000, tige 58 à 100 × 28 à 40, 4 à 20 foyers, une pointe perdue | 0 à 8 / 6 à 39 / 0 à 3 |
| `pin_plate=0.333 pin_half=1` | 1400 à 16700, une pointe perdue | 0 / 0 à 5 / 0 à 1 |
| tout (dernière ligne du tableau d'avant) | 7500 à 12100, tige 91 à 101 × 20 à 25, 1 foyer | 0 / 0 / 0 |

Lecture :

- Étape 1, le contrôle prévu est atteint, mais pas par l'orientation. La paroi neuve des filles
  (`pin_plate`) baisse la polarité de la pointe de 0,92 à 0,82 seulement : les attraits la refont
  en moins d'un cycle de division. Ce qui garde l'auxine au centre, c'est le nombre de pompes du
  dedans (`pin_half`) : le centre passe de 0,06 à 0,20 contre un flanc à 0,20 à 0,42, à 0,33 à 0,40
  contre 0,07 à 0,10. La tige et la racine gardent leur courant (racine 42 à 46 de profondeur).
- Le prix : la peau se vide (0,06 contre 0,3). Ses pompes, toutes présentes, pointent vers ses
  voisines les plus riches, qui sont maintenant celles du dedans (vers le dehors -0,3). Les taches
  de la peau disparaissent, donc plus rien ne s'allume, et une graine sur quatre perd sa pointe.
- La reprise par la peau (`skin_takes`) n'y change rien avec `pin_half` : une fuite de 0,02 par pas
  ne rattrape pas des pompes à 0,3. Sans `pin_half` elle enrichit la peau (0,5 à 0,7) mais abîme
  la racine (30 à 33 de profondeur) et perd une pointe.
- Étape 2 (`pin_heeds`) : là où le relais est le même partout, la règle ne change rien (le poids
  commun s'annule) ; elle n'agit qu'au bord de la pointe, où elle tourne les pompes vers le dehors.
  Aucune tache de plusieurs cellules n'en sort, et une graine sur quatre perd sa pointe.
- Étape 3 (`wall_soft`) : aucune bosse. Les cellules du dedans de la pointe tiennent 0,14 à 0,3
  d'auxine en moyenne, loin du seuil de la réponse (1 ici) ; la paroi ne ramollit donc presque
  nulle part. Ce que tient le dedans juste sous une tache n'a pas été mesuré à part.
- `bud_rate` : comme avant, 0 à 8 cellules allumées près du sommet, 3 à 45 plus bas, aucun organe.
- Ce que les mesures désignent, deux causes :
  1. Le relais est à peu près le même dans toute la pointe (5 à 5,8 au centre, 3,2 à 4,7 au bord,
     donc une réponse retenue à 0,26 à 0,29 contre 0,30 à 0,38) : la pointe du modèle est tout
     entière une « zone centrale », sans flanc jeune où le relais serait bas. Dans le réel, le
     flanc reste jeune sans relais (de mémoire, non relu cette nuit : les gènes qui tiennent tout
     le méristème jeune, comme STM, ne sont pas ceux du centre, WUS). Le modèle n'a qu'un signal
     pour les deux rôles.
  2. Rien ne garde les pompes de la peau dans le plan de la peau : dès que le dedans est plus
     riche, elle s'y vide. Dans le réel la peau est la couche riche en auxine et ses pompes vont
     d'une cellule de peau à l'autre.

**Non adopté** : la référence ne change pas. Les cinq règles restent éteintes, `pin_half` gardant
son nouveau sens (dedans seulement). Le réglage « tout » est le seul à tenir quatre graines sur
quatre avec un centre riche, et sa tige est plus fine (20 à 25), mais sans tache ni organe : à
reprendre une fois la peau tenue.

Suite proposée, dans l'ordre :

1. Séparer « rester jeune » de « ne pas répondre à l'auxine » : un flanc jeune où le relais est
   bas. À lire d'abord (STM, cytokinine du flanc), avant de coder.
2. Les pompes de la peau tenues dans la peau : lire ce qui, dans le réel, les y garde.
3. Reprendre alors `pin_half`, `pin_heeds`, `wall_soft` et `bud_rate`, déjà codés.

### La mitose par plaque : la cellule ne se dédouble plus d'un coup (2026-12-09)

Demande de Mickaël : une division plus douce et plus réaliste que deux boules qui apparaissent
d'un coup. Conception : `docs/Mitose par plaque.md` ; ce qui a changé à la construction y est
consigné, avec les décisions de Claude à revoir.

Ce qui change : une cellule prête pose une plaque en son centre, perpendiculaire à son grand axe
(lu sur sa vraie forme) ; la plaque s'étend de `plate_speed` par pas et coupe la cellule quand
elle atteint le bord. Les filles sont les deux moitiés de la mère, chacune avec une face plate
contre sa sœur ; la face s'efface en une quinzaine de pas pendant que la cellule s'arrondit. La
silhouette ne bouge pas au moment de la coupe (test du rendu). Film d'une division :
`cargo run --release -p geno_view --example division -- sorties/division`, une image par pas.

Mesures (bilan, 12 000 pas, trois graines, avant puis après) :

| Graine | Cellules | Hauteur | Profondeur de la racine |
|---|---|---|---|
| 1 | 5 096 → 4 481 | 49,7 → 45,3 | 22,2 → 21,9 |
| 2 | 7 206 → 6 367 | 54,0 → 50,2 | 26,5 → 20,7 |
| 3 | 4 654 → 4 415 | 48,2 → 44,2 | 24,4 → 21,2 |

Une dizaine de pour cent de cellules en moins et une tige 8 % plus courte : chaque division
attend que sa plaque traverse la cellule (une vingtaine de pas), sans qu'aucune cellule n'attende
longtemps (compteur du bilan : 0 à chaque relevé). Deux seuils d'émergence bougent, chacun
expliqué par une mesure plaque instantanée contre plaque lente (sol dur 0,9 → 0,93, tige d'une
graine couchée 0,78 → 0,7). La planche varie du simple au double d'un tirage à l'autre (avant le
chantier déjà : 2 967 cellules au bilan, 6 161 sur la planche pour le même génome) ; elle ne sert
pas à comparer l'effectif.

Limite vue au film : une fois la face effacée, les deux filles sont des ellipsoïdes qui ne se
touchent qu'en un point, un liseré clair les sépare jusqu'à ce qu'elles se pressent. C'était déjà
le cas avant ; des cellules à facettes (une face par voisin) l'effaceraient, autre chantier.

### Banc de surface de la pointe : trois essais, aucun adopté, et un banc qui n'était pas un tissu (2026-12-09)

Détail, sources et tableaux : `docs/Banc de surface.md`. En bref :

- Smith 2006 lu en entier : son cœur (pompes réparties de façon exponentielle vers la voisine
  riche, flux qui sature dans la cellule qui reçoit, pompes montées par l'auxine, peau seule) est
  fait de causes locales ; le renouvellement des pics repose chez lui sur des béquilles (zones et
  ébauches imposées).
- Banc : une couche de peau sur un dôme figé, les vraies règles du juge, 9 s pour 6000 pas. Mesure
  neuve `checks::spots`, `spacing`, `held`, avec leur test.
- Essais : règles de la référence (taches d'une cellule, comme dans la plante), `pin_steep`
  (exponentiel, une graine sur quatre), `pin_sat` (saturation, une fois sur vingt). Aucun adopté ;
  les deux restent éteints, réservés au juge, le moteur GPU refuse un génome qui les allume.
- Trouvé en cherchant pourquoi rien ne changeait l'espacement : les taches retombaient sur les
  mêmes cellules, celles à 2 voisines d'une feuille trop clairsemée (3 voisines par cellule contre
  environ 6 dans un épiderme). Feuille corrigée : la référence fait des plages de 13 à 25 cellules
  qui voyagent, sans régularité.
- Question ouverte que cela pose sur la plante : les taches d'une cellule mesurées le 2026-12-02
  viennent-elles du même défaut, une peau dont les cellules ont trop peu de voisines dans la peau ?
  Non mesuré.

Suite, même jour, choix A1 de Mickaël (mesurer avant d'essayer), aucune règle neuve :

- La peau de la plante (sonde `report`, `checks::skin_ties`) : près du sommet, une cellule de peau
  a 2,5 voisines de peau (identité `Cell::skin`), la moitié en ont 2 ou moins ; la peau lue par la
  géométrie (`rules::skin`, celle de `checks::peaks`) ne garde que des cellules isolées (0,3
  voisine). Les taches d'une cellule du 2026-12-02 tenaient en partie à cette lecture, et la peau
  est trop peu liée pour porter un motif (le banc à 3 voisines faisait des taches d'une cellule).
- Le banc mesuré en plages (`checks::patches`) sur la feuille corrigée : la référence fait des
  plages régulières qui voyagent ; `pin_steep` de 10 ou 20 les tient en place, quatre graines sur
  quatre chacun, et sur un dôme plus grand (même espacement, deux fois plus de plages). Seuil entre
  5 et 10. Test long : `steep_pumps_hold_even_patches_of_auxin_on_a_still_skin`, avec son témoin.
- `pin_steep` n'est pas adopté dans la plante : le portage est un lot à part, et la peau de la
  plante n'offre pas encore la feuille que le banc suppose.

Suite, même jour, choix A1 de Mickaël (une peau qui fait feuille), d'abord mesurer pourquoi la peau
est peu liée (sonde `report`, `checks::exposure`, graines 1 et 2, pas 20000, à moins de 30 du
sommet) :

- L'identité de peau est juste : 92 % des cellules qui la portent ont au moins 0,3 de paroi libre
  (`exposed`), aucune n'est enfouie. Ce n'est donc pas l'identité qui fuit vers le dedans.
- Ces cellules ont 6,3 voisines en tout, mais 2,3 seulement parmi les cellules de surface (61 %
  en ont 2 ou moins) : le reste, ce sont des cellules du dedans.
- Distances (sur la somme des deux rayons, médiane) : la troisième cellule de surface la plus
  proche est à 1,29, au-delà de la portée (1,2) ; la cellule du dedans la plus proche est à 0,87
  (pressée). Les cellules de peau ne se touchent plus de côté : le dedans s'intercale entre elles,
  comme des billes sur un tas, pas comme un épiderme où les parois de côté restent collées.
- Cause réelle désignée : dans un tissu, deux cellules qui partagent une paroi ne se séparent
  jamais (elle ne se déchire pas, les cellules ne glissent pas). La tenue par attraction
  (`skin_hold`, 2026-12-03) a été réfutée parce qu'elle contracte la peau ; la version fidèle
  demande une paroi partagée avec sa longueur de repos par paire, que la carte ne garde pas. C'est
  un choix d'architecture, soumis à Mickaël.

Essai 1 (sans règle neuve) : le prototype des parois partagées du juge (`bonds.rs`, longueur de
repos qui cède), jugé cette fois sur la peau. Sonde `glue` (colonne neuve : voisines de peau d'une
cellule de peau à l'air, peau lue par `exposure`), `touch=1.5`, 12000 pas, plafond 2048 :

| Parois | Cellules | Voisines de peau | Liens entre cellules qui ne se touchent plus | Pression |
|---|---|---|---|---|
| aucune (référence du juge) | 572 / 962 / 2048 | 2,55 / 2,54 / 2,51 | | 0,19 à 0,30 |
| force 0,05 | 244 / 496 / 676 | 3,24 / 3,14 / 3,02 | 41 % | 0,66 à 0,69 |
| force 0,2 | 88 / 177 / 226 | 3,81 / 3,35 / 4,05 | 32 % | 1,0 à 1,1 |
| force 1 ou 4 | positions infinies dès le pas 4000 | | | |

Non adopté : la peau gagne une voisine au mieux (loin des 6 d'un épiderme), au prix d'une plante
étouffée. Le juge sur la carte (GPU) et le juge seul donnent la même référence (2,5) : le défaut
est dans le modèle, pas dans la copie. Trouvé en chemin : à force 1 ou plus le prototype diverge,
ce qui n'était pas le cas le 2026-11-26 (parois « raides » mesurées) ; régression non cherchée,
probablement depuis le ménage (`dfa9c20` a touché `bonds.rs`).

Ce que cela désigne : une cellule ronde posée sur un tas ne laisse pas de place de côté ; la peau
d'un vrai méristème est une couche de cellules aplaties, pressées côte à côte par la poussée du
dedans contre une paroi externe tendue. Les deux causes restantes touchent le modèle de cellule
ou le moteur (paroi externe continue qui porte la tension, ou parois partagées sur la carte) :
soumis à Mickaël avant tout autre essai.

Essai 2 (choix A1 de Mickaël, paroi externe tendue), sans règle neuve : la paroi externe qui ne
tire qu'une fois étirée puis cède (`skin_hold`, `skin_reach`, `skin_firm=0.05`, `skin_yield=0.01`,
supprimée au ménage, jugée le 2026-12-03 sur la largeur de la tige seulement), remesurée sur la
peau dans une copie de travail à `dfa9c20^`, même comptage (cellules à paroi libre à moins de 30 du
sommet), carte de 32768, pas 20000 :

| Réglage | Graine 1 | Graine 2 |
|---|---|---|
| référence | 11691 cellules, 2,21 voisines de peau | 14260, 2,38 |
| `skin_hold=10` | 1598 (étouffée), 2,97 | 10465, 2,38 |
| `skin_hold=3 skin_reach=0.3` | 13893, 2,33 | 8730, 2,13 |
| `skin_hold=10 skin_reach=0.3` | 8299, 2,14 | 6379, 2,28 |

Non adopté : rien ne bouge, sauf dans la plante étouffée. Une paroi qui tire entre cellules de peau
ne les remet pas côte à côte, parce qu'une cellule du dedans déjà glissée entre elles les tient
écartées (sphères pressées, aucune ne cède sa place). Deux essais sur trois sont faits dans ce lot ;
le troisième n'a pas de cause réelle prête qui ne touche pas au modèle de cellule (des cellules
rondes ne pavent pas une surface). Blocage présenté à Mickaël.

Décision de Mickaël (2026-12-09, A1) : la peau est notée en blocage, et le lot suivant ouvre
vaisseaux et sève. La peau reviendra avec un modèle de cellule qui pave une surface (des sphères
pressées ne le font pas). `pin_steep`, adopté sur le banc, attend cette peau pour être porté.

### Vaisseaux et sève : ouverture du lot, la réserve devient le sucre (2026-12-09)

Décisions de Mickaël : « Décidé », lot « vaisseaux et sève ». Premier pas, sans règle neuve : la
réserve de graine loge dans un champ à elle, `Cell::sap` (sucre, puis trois cases pour le vaisseau
et la sève brute), au lieu d'une case de la forme. Sur la carte, `Life` gagne un quatrième vec4
plutôt qu'un seizième tampon. Le sucre se partage à la division comme la réserve ; le juge fait le
même calcul qu'avant. Le comparateur juge contre carte lit la sève (`Gap::sap`, écart relatif
cellule par cellule) et `cells_live_on_the_seed_reserve_like_on_the_judge` l'exige sous 1e-5.

Suite, même jour : le banc et trois essais, aucun adopté.

Banc (choix de Claude, « le plus réaliste ») : la plantule pousse sur la carte avec le génome par
défaut (8000 pas, 1338 à 2286 cellules, carte de 8192, tige 20 à 30 × 15), puis elle est figée
sur le juge (`bench::still_plant` : ni croissance, ni force, ni division, jeunesse et peau
figées) et tourne avec le moteur `still::Still`. Le juge teste toutes les paires à chaque pas,
trop lent pour des milliers de cellules ; figées, elles gardent leurs voisines, donc `Still` les
liste une fois et appelle les mêmes fonctions (`interact`, `finish`). Test :
`a_still_plant_steps_as_on_the_judge_bit_for_bit`, vaisseaux allumés. Mesures (`bench`, avec
leurs tests) : `strand` (vaisseaux qui joignent le cinquième du haut au cinquième du bas ; tranche
la plus large de la tige ; médiane de la racine), `sow_sugar` (sucre remis où était la graine,
à moins de 3), `tips_sugar` et `sugar_level`. Sonde : `vessel_bench` (geno_gpu).

Deux défauts du banc corrigés en route, après l'essai 1 : le seuil d'arrivée du sucre (0,01)
était au-dessus du niveau qu'atteint toute la réserve étalée sur la plantule (0,006 à 0,011), il se
lit maintenant à la moitié de ce niveau ; la largeur se lisait en médiane sur tige et racine
mêlées, elle se lit sur la tige seule, à sa tranche la plus large, comme le critère le dit.

Règles (`vessels.rs`, juge seul, éteintes, refusées par la carte) : identité de vaisseau qui suit
le flux d'auxine (`vein_rate`, `vein_half`), un vaisseau porte plus de pompes (`vein_pumps`) et
retient l'auxine (`vein_takes`), le sucre passe par les parois (`sugar_spread`) et vite entre
deux vaisseaux (`sugar_flow`). Réglages des essais : `vein_rate=0.01 vein_half=1` (le flux mesuré
dans la plante : médiane 0,02 à 0,05, 90 % 1,6 à 2,5), `vein_pumps=2`, sucre 0,005 et 0,1 ;
6000 pas figés, quatre graines (1 à 4) :

| Essai | Brin continu | Tige, tranche la plus large | Racine | Sucre aux deux pointes, contre les parois seules |
|---|---|---|---|---|
| 1 : identité qui ne redescend pas | 3 sur 4 | 0,69 / 0,48 / 0,05 / 0,24 | 0,21 à 0,87 | 2,0 à 2,8 fois plus tôt |
| 2 : identité qui suit le flux dans les deux sens (Scarpella 2006) | 0 sur 4 | 0,05 à 0,50 | 0,03 à 0,70 | 1,6 à 1,9 |
| 3 : 2, plus `vein_takes=2` (LAX2, Péret 2012) | 0 sur 4 | 0,05 à 0,37 | 0,03 à 0,62 | 1,6 à 2,0 |

Critères : brin continu, tige sous 0,25, sucre cinq fois plus tôt. Aucun essai ne les tient.

Ce que la mesure désigne (plante nue, aucune règle de vaisseau, flux d'auxine par tranche) :
l'auxine descend bien la tige, de plus en plus vers le bas (0,2 à 6 par tranche), mais répartie sur
toute sa section : aucune cellule de la tige ne porte un flux fort (0 à 4 % au-dessus de 1), seule
la pointe de racine le concentre (racine faite à 60 à 100 % de vaisseaux, faute de la fontaine
du réel, défaut connu). Une source diffuse ne se canalise pas : dans une tige pauvre en auxine,
les pompes suivent la voisine la plus riche (Bayer 2009), donc une cellule qui draine s'appauvrit
et perd ses voisines. Couper la fabrication de fond (`production=0`) ne change rien : la source
diffuse vient probablement des cellules de la tige qui restent à moitié jeunes (jeunesse 0,25 à
0,33 dans `report`) et font de l'auxine par `young_production` sur toute la longueur ; non vérifié.
Dans le réel les sources sont localisées (pointe, jeunes feuilles) et la tige mûre en fait peu.

Blocage présenté à Mickaël : les vaisseaux attendent des sources d'auxine localisées (pointe et
jeunes feuilles qui sortent, tige qui mûrit), c'est-à-dire en amont le chantier des feuilles,
lui-même bloqué sur la peau. Décision de Mickaël : les règles restent, éteintes, à rejouer ;
lot suivant, des sources d'auxine localisées (« Décidé »).

### Sources d'auxine localisées : première mesure (2026-12-09)

Sonde `report`, graine 1, pas 8000, carte de 8192, sans règle neuve. La tige mûrit bien en bas
(part de cellules jeunes 0,01 à 0,10 du sol jusqu'aux deux tiers, 0,67 puis 1 au sommet), et la
réserve de graine est épuisée partout (0,00) : ce n'est pas elle. Mais les cellules dites mûres
gardent une jeunesse moyenne d'environ 0,3 (colonne `youth_other`, 0,25 à 0,33 sur les quatre
graines), et une cellule fait de l'auxine en proportion de sa jeunesse (`young_production`) :
chacune en fait le tiers de ce que fait une cellule de la pointe, et elles sont bien plus
nombreuses. La tige entière est donc une source faible et diffuse. Ce qui la tient à 0,3 : la
jeunesse est appelée par l'auxine qu'elle contient (`ca / (youth_half + ca)` dans `finish`), et
l'auxine est faite par la jeunesse ; une boucle qui maintient toute la tige à mi-chemin. Dans le
réel, la fabrication d'auxine (TAA1, YUCCA) est propre à la pointe et aux jeunes organes, et une
cellule de tige mûre répond à l'auxine sans en fabriquer beaucoup. Cause à traiter en premier
dans ce lot : ce qui distingue une cellule qui fabrique l'auxine d'une cellule qui n'y répond
que (à lire dans les sources avant de coder).

Suite, même jour (« il faut enchaîner », Mickaël) : mesure, sources, banc, trois essais, aucun
adopté.

Mesure (sonde neuve `sources` : par tranche, jeunesse, les quatre termes qui l'appellent dans
`finish`, part de l'auxine faite) : ce n'est pas l'auxine qui tient la tige jeune, c'est le
relais (terme 0,14 à 0,31 dans la tige, 0,68 sous le sommet ; auxine 0,01 à 0,06 ; réserve
épuisée). Les deux tranches de la pointe ne font que 12 à 21 % de l'auxine. Chaîne : toute cellule
éclairée fait la cytokinine (`ck_light`), la tige l'entend, fait du relais, reste à mi-jeunesse
et fait l'auxine.

Sources lues (agent, Europe PMC) : LOG4, qui active la cytokinine, est dans la couche externe du
méristème (Chickarmane 2012) ; la lumière n'en fait pas faire plus, elle en empêche la
destruction (CKX5 et CKX6 la détruisent à l'obscurité) et elle est perçue hors du méristème ; le
sucre, par TOR, est requis avec elle pour allumer WUS (Pfeiffer 2016) ; WUS est tenu au centre
organisateur, entre autres par le domaine du récepteur AHK4 (Gordon 2009) ; la capacité à faire
l'auxine est la plus forte dans les plus jeunes feuilles et chute avec l'âge (Ljung 2001), la
tige n'y était pas mesurée.

Banc : la plantule pousse sur le juge lui-même (`sources judge=1` : 8000 pas en 82 s, même forme
que sur la carte), quatre graines. Critère fixé d'avance : la pointe (8 sous le sommet) fait au
moins la moitié de l'auxine, la tige sous elle a une jeunesse moyenne d'au plus 0,1, le sommet
reste jeune (au moins 0,6) et la plante garde 70 % de sa hauteur.

| Réglage | Part de la pointe | Jeunesse de la tige | Sommet | Hauteur | Cellules |
|---|---|---|---|---|---|
| référence | 0,12 à 0,21 | 0,22 à 0,32 | 0,56 à 0,78 | 23 à 29 | 1037 à 2226 |
| 1 : `ck_skin=1` (cytokinine faite par la peau jeune seule) | 0,17 à 0,51 | 0 à 0,23 | 0,23 à 0,30 | 8 à 13 | 455 à 510 |
| 2 : la même, `ck_light` 1,5 ou 3 | 0,08 à 0,14 | 0,53 à 0,79 | 0,83 à 0,85 | 29 à 31 | 8192 (carte pleine) |
| 3 : `relay_young=1` (relais fait à proportion de la jeunesse, AHK4) | 0,27 à 0,44 | 0 à 0,33 | 0,26 à 0,33 | 8 à 14 | 467 à 553 |

Ce que les trois désignent : tout ce qui confine la jeunesse à la pointe la tue aussi, tout ce qui
la nourrit davantage rajeunit la tige entière. La pointe ne tient que par un seul signal (le
relais), posé sur son seuil : contraire au réel, déjà noté par l'audit. Dans le réel un second
entretien, indépendant, la tient : le sucre, par TOR, requis avec la lumière pour allumer WUS. Le
sucre existe (`Cell::sap`), mais rien ne le fabrique encore : la cause en amont est la
photosynthèse (le système suivant de la liste « Décidé »), puis le sucre qui allume la pointe.
`ck_skin` et `relay_young` restent éteints, réservés au juge, à rejouer avec ce second entretien
(règle « bloqué n'est pas réfuté »). Blocage présenté à Mickaël.

### Photosynthèse et sucre : trois essais, la pointe sauvée par le sucre, la tige toujours à mi-jeunesse (2026-12-09)

Décision de Mickaël (A1) : photosynthèse et sucre. Règles neuves (`sugar.rs`, juge seul,
éteintes, refusées par la carte, avec leurs tests) : une cellule éclairée fait du sucre à
proportion de sa lumière et de sa maturité (`photo`) ; grandir coûte du sucre par volume gagné,
sans sucre pas de croissance (`growth_cost`) ; le sucre n'entretient la jeunesse que d'une
cellule déjà jeune (`tor_young`, TOR) ; le sucre allume le relais comme la cytokinine, chacun
suffisant seul (`tor_relay`, Pfeiffer 2016). Sources lues (agent) : le sucre seul allume WUS par
TOR, même à l'obscurité, la lumière seule aussi ; le sucre ne réveille que des méristèmes (Xiong
2013) ; à la pointe, TOR demande sucre et lumière, l'auxine pouvant remplacer la lumière (Li 2017,
PNAS) ; le méristème n'a pas que des proplastes (couches L1 et L3 à thylakoïdes, L2 sans,
Charuvi 2012) : « jeune = sans chloroplaste » est une approximation.

Banc et critère : ceux du lot des sources (plantule sur le juge, quatre graines). Réglages communs :
`growth_cost=0.12` (la réserve paie environ un quart de la plantule), `sugar_spread=0.01`.

| Essai | Cellules | Hauteur | Sommet | Tige | Part de la pointe | Sucre gardé |
|---|---|---|---|---|---|---|
| référence | 1037 à 2226 | 23 à 29 | 0,56 à 0,78 | 0,22 à 0,32 | 0,12 à 0,21 | |
| 1 : `photo=0.001 tor_young=1 relay_young=1` | 283 à 315 | 7 à 14 | 0,13 à 0,26 | 0 à 0,11 | 0,28 à 0,48 | 79 à 96 |
| témoin de 1 sans `relay_young` | 764 à 886 | 18 à 20 | 0,63 à 0,71 | 0,26 à 0,37 | 0,21 à 0,29 | 2 à 5 (affamée) |
| 2 : `photo=0.004`, `relay_young` 0,5 ou 0,75 | 576 à 888 | 11 à 20 | 0,46 à 0,58 | 0,20 à 0,37 | 0,16 à 0,37 | 190 à 250 |
| 3 : 2, plus `relay_young=1 tor_relay=1` | 1501 à 1646 | 21 à 24 | 0,57 à 0,70 | 0,26 à 0,33 | 0,13 à 0,21 | 153 à 180 |

Aucun n'est adopté (la tige reste à mi-jeunesse). Mais l'essai 3 confirme la cause désignée au lot
précédent : le sucre, second entretien du relais, sauve la pointe que la compétence réservée aux
cellules jeunes tuait (sommet 0,57 à 0,70 au lieu de 0,26 à 0,33, plante de la taille de la
référence). Ce qui reste, mesuré (profil de la graine 1) : le sucre arrive partout (terme 0,05 à
0,10 dans toute la plante), et une cellule de tige à jeunesse 0,3 est compétente à 30 % : elle
refabrique un peu de relais, qui la garde à 0,3. Cause désignée : la jeunesse est un continu
réversible, alors que dans le réel quitter le méristème est un engagement (une cellule
différenciée ne reste pas méristématique à 30 %, et le sucre ne la réveille pas). Blocage
présenté à Mickaël ; règles gardées éteintes (« bloqué n'est pas réfuté »).

### Engagement à mûrir : trois essais, la tige mûrit enfin, la pointe reste sur son seuil (2026-12-09)

Décision de Mickaël (A1) : coder dans le juge la cause désignée au lot de la photosynthèse, avec
les règles du sucre allumées comme dans son essai 3 (`photo=0.004 growth_cost=0.12
sugar_spread=0.01 tor_young=1 relay_young=1 tor_relay=1`). Banc et critère : ceux du lot des
sources (sonde `sources`, `judge=1`, 8000 pas, quatre graines).

Règle (`fate.rs`, juge seule, éteinte, refusée par la carte, avec ses tests) : une cellule n'est
appelée jeune qu'autant qu'elle est encore méristématique, une fonction raide de sa jeunesse
(`fate::competence`, moitié à `commit_half`, raideur `commit_steep`) qui multiplie l'appel dans
`finish`. Choix de Claude : l'identité du méristème est un interrupteur à mémoire, pas un
cadran ; les gènes qui la font (STM, KNOX, WUS) tiennent leur propre expression, et ceux de la
cellule qui se différencie les éteignent pour de bon (AS1 et AS2 recrutent Polycomb, qui fait
taire KNOX, Lodha 2013). Lue sur la jeunesse elle-même, la règle donne deux états sous le même
appel : la cellule jeune se tient, la cellule tombée sous la moitié ne revient plus (à jeunesse
nulle, l'appel est nul : état absorbant). Aucun champ neuf.

| Essai | Cellules | Hauteur | Sommet | Tige | Part de la pointe |
|---|---|---|---|---|---|
| référence (essai 3 du lot photosynthèse, rejouée) | 1501 à 1646 | 20,8 à 24,1 | 0,57 à 0,70 | 0,26 à 0,33 | 0,13 à 0,21 |
| 1 : `commit_half=0.3 commit_steep=4` | 1119 à 1382 | 15,3 à 26,1 | 0,62 à 0,79 | 0,01 / 0,01 / 0,17 / 0,24 | 0,21 à 0,49 |
| 2 : bascule au seuil de division (`commit_half=0.5`, `YOUNG`) | 481 à 502 | 9,4 à 14,9 | 0 (pointe morte) | 0 | 0,23 à 0,44 |
| 3 : bascule plus raide entre les deux (`commit_half=0.35 commit_steep=8`) | 707 à 1447 | 14,0 à 24,1 | 0,69 / 0,62 / 0 / 0 | 0 à 0,14 | 0,23 à 0,49 |
| mesure : 1 sans fabrication de fond (`production=0`) | 1089 à 1759 | 22,6 à 23,3 | 0,27 à 0,69 | 0,03 à 0,30 | 0,38 à 0,50 |

Critère : pointe à la moitié de l'auxine, tige à 0,1 au plus, sommet à 0,6 au moins, 70 % de la
hauteur. Aucun essai ne le tient sur quatre graines ; rien n'est adopté.

Ce qui a changé : pour la première fois la tige mûrit (jeunesse 0,00 à 0,03 du sol aux deux
tiers, graines 2 et 4 de l'essai 1), sans perdre la pointe, et la pointe fait deux à trois fois
plus de sa part de l'auxine. La cause désignée était la bonne : une cellule qui a quitté le
méristème ne doit plus y revenir.

Ce qui reste, mesuré (profils, graines 1 et 3 de l'essai 1) : sous le sommet, une zone de 8 à
16 rayons garde une jeunesse de 0,4 à 0,7, appelée par le relais qui descend du sommet (terme
0,4 à 0,6) ; c'est elle qui fait l'auxine hors de la pointe, pas la fabrication de fond (sans
elle, la part ne monte qu'à 0,38 à 0,50). Et le sommet n'est appelé qu'à 0,6 à 0,8 : une
bascule assez haute ou raide pour faire mûrir la zone du dessous fait aussi tomber le sommet,
selon la graine (essais 2 et 3). Rien dans le modèle ne distingue le centre de la pointe de la
zone qu'il entretient : un seul signal, le relais, en dégradé. Dans le réel le centre est un
domaine net, tenu par la boucle WUS et CLV3 (WUS fait CLV3, qui le restreint au centre
organisateur : Schoof 2000, Brand 2000) ; la retenue du modèle (`restraint`) en tient lieu, faite
par la peau. Cause suivante désignée, non vérifiée : la frontière du centre, c'est-à-dire ce
qui rend le relais un domaine plutôt qu'un dégradé.

Banc des vaisseaux rejoué (sonde `vessel_bench`, la plantule poussée sur le juge avec l'essai 1,
réglages de vaisseaux des essais 2 et 3 du lot des vaisseaux, 6000 pas figés) :

| Réglage | Brin continu | Tige, tranche la plus large | Racine | Sucre aux deux pointes, contre les parois seules |
|---|---|---|---|---|
| témoin, sans règle de vaisseau | 0 sur 4 (aucun vaisseau) | 0 | 0 | 1 |
| essai 2 des vaisseaux | 1 sur 4 | 0,45 / 0,22 / 0,47 / 0,04 | 0 à 0,67 | 3,4 / 1,7 / 3,1 / 1,3 fois plus tôt |
| essai 3 des vaisseaux (`vein_takes=2`) | 1 sur 4 | 0,46 / 0,17 / 0,44 / 0,04 | 0 à 0,52 | 3,2 / 1,6 / 3,1 / 1,3 |

Mieux qu'avant le lot (sucre 1,6 à 2,0 fois plus tôt, aucun brin), sans tenir le critère (cinq
fois, brin continu, tige sous 0,25). Le flux d'auxine de la tige se concentre davantage (part
des cellules à flux fort 0,04 à 0,26 par tranche, contre 0 à 0,04), mais les deux graines dont
la tige a le mieux mûri (2 et 4) font le moins d'auxine en tout et le moins de vaisseaux :
`vein_half=1` était lu contre le flux de l'ancienne plantule. Règles des vaisseaux gardées
éteintes.

Outils : `vessel_bench` accepte `judge=1` (la plantule pousse sur le juge) et `grow.<nom>=valeur`
(génome de pousse) ; un `nom=valeur` simple reste au banc seul.

### Frontière du centre : trois essais, le centre devient net avec le seuil de WUS (2026-12-09)

Décision de Mickaël (A1) : ce qui fait du relais un domaine net au centre de la pointe, même banc
(sonde `sources`, `judge=1`, 8000 pas, quatre graines), sucre et engagement de l'essai 1 du lot
précédent allumés (`photo=0.004 growth_cost=0.12 sugar_spread=0.01 tor_young=1 relay_young=1
tor_relay=1 commit_half=0.3 commit_steep=4`).

Mesure d'abord (la sonde `sources` lit maintenant, par tranche, la part des cellules qui peuvent
se diviser et ce qui appelle le relais : cytokinine lue à travers la retenue, sucre par TOR). Le
relais diffuse peu (longueur de diffusion sous une cellule) : il est fait sur place. Graines 2 et
4 : centre déjà net (jeunes 0,72 puis 0,05), la pointe ne fait que 0,21 à 0,38 de l'auxine parce
qu'un millier de cellules mûres en font chacune le dixième d'une jeune (`production`). Graines 1
et 3 : zone jeune sur 12 rayons (0,95, 0,57 ; 1,00, 0,91, 0,54), la cytokinine lue y appelle
encore le relais (0,18 à 0,26, puis 0,08 à 0,10), et la retenue, faite par la peau là où le relais
est le plus riche, freine surtout le sommet.

Règle neuve (`centre.rs`, juge seul, éteinte, refusée par la carte, avec ses tests) : qui fait la
retenue (CLV3). `restraint_inner` : les cellules sous la peau la font aussi, comme les cellules
souches des trois couches ; `restraint_dual` : une dose de relais proche du plein l'éteint au lieu
de l'allumer (WUS lu comme un seuil, Perales 2016), si bien que la retenue naît au bord du domaine
du relais et non sur lui. Éteinte, la règle donne les mêmes bits (ordre des produits gardé).

| Essai | Cellules | Hauteur | Sommet | Tige | Part de la pointe |
|---|---|---|---|---|---|
| départ (engagement, essai 1) | 1119 à 1382 | 15,3 à 26,1 | 0,62 à 0,79 | 0,01 à 0,24 | 0,21 à 0,49 |
| 1 : `ck_skin=1` rejoué (cytokinine activée par la peau jeune, LOG4) | 591 à 1336 | 10,4 à 21,6 | 0 / 0,76 / 0,72 / 0 | 0 à 0,20 | 0,21 à 0,50 |
| 2 : `restraint_inner=1 restraint_dual=1` | 528 à 971 | 10,3 à 13,5 | 0 / 0 / 0 / 0,55 | 0 à 0,19 | 0,18 à 0,37 |
| 3 : `restraint_dual=1` (la peau seule, au bord du relais) | 1790 à 2427 | 27,0 à 30,7 | 0,71 à 0,73 | 0,01 à 0,04 | 0,40 / 0,44 / 0,50 / 0,45 |

Critère (pointe à la moitié de l'auxine, tige à 0,1 au plus, sommet à 0,6 au moins, 70 % de la
hauteur) : l'essai 3 tient la tige, le sommet et la hauteur sur les quatre graines, la part de la
pointe sur une seule (0,40 à 0,50). Pas adopté au sens du critère ; décision présentée à Mickaël.

Ce que les trois désignent. Essai 1 : une cytokinine faite par la seule peau jeune s'éteint avec
elle, la pointe a un état mort stable (deux graines). Essai 2 : faite aussi dans le dedans, la
retenue est bien plus abondante (`restraint_made` était réglé pour la peau seule) et tue trois
pointes ; les cellules du dedans restent à rejouer avec une retenue mesurée, pas réfutées. Essai
3 : la première plante où tout tient sur quatre graines, et la plus régulière d'une graine à
l'autre (sommet 0,71 à 0,73). Le domaine est net : jeunes 0,99 à 1,00 au sommet, 0,34 à 0,51 dans
la tranche dessous, 0 à 0,04 ensuite ; la cytokinine lue passe de 0,43 au sommet à 0,12 à 0,16
dessous. Ce qui manque à la part de la pointe est la fabrication de fond des cellules mûres
(`production`, le dixième d'une jeune, sur 1500 à 2000 cellules) : question de réglage ou du
critère, pas de cause ; dans le réel toute cellule fait un peu d'auxine (Ljung 2001), la racine
aussi.

Banc des vaisseaux rejoué sur la plantule de l'essai 3 (réglages des essais 2 et 3 du lot des
vaisseaux) : aucun brin continu, tige 0,18 à 0,61, aucun vaisseau dans la racine, sucre 1,7 à 2,0
fois plus tôt (contre 3,1 à 3,4 sur deux graines avec la plantule de l'engagement). L'auxine
descend la tige de plus en plus fort (0,2 au sommet, 2,5 à 4,5 plus bas), mais toujours répartie
sur sa section (cellules à flux fort : 0 à 8 % par tranche de tige, 64 à 98 % dans la racine).
Des sources localisées ne suffisent donc pas à canaliser : la cause suivante est dans la tige
elle-même (ce qui fait qu'une cellule qui draine gagne ses voisines au lieu de les perdre), non
mesurée ici. Règles des vaisseaux gardées éteintes.

### Canalisation de la tige : trois essais, un brin continu sur quatre graines (2026-12-10)

Décision de Mickaël (« fais la suite », 2026-12-10, sur la question d'adopter l'essai 3 de la
frontière du centre). Choix de Claude : l'essai 3 n'entre pas dans le génome par défaut (il
faudrait le porter sur la carte, et la part de la pointe ne tient pas le critère) ; il sert de
plantule de banc. Lot ouvert : la cause désignée au lot précédent, ce qui fait qu'une cellule de
tige qui draine l'auxine gagne ses voisines. Banc : `vessel_bench`, plantule poussée sur le juge
avec l'essai 3 (`judge=1`, sucre, engagement, `restraint_dual=1`), réglages de vaisseaux de
l'essai 2 du lot des vaisseaux (`vein_rate=0.01 vein_pumps=2 sugar_spread=0.005
sugar_flow=0.1`), 6000 pas figés, quatre graines.

Mesure d'abord (la sonde lit maintenant, par tranche, l'auxine, le mode des pompes et, pour le
quart des cellules au plus fort flux, si leurs voisines tournent leurs pompes vers elles :
colonne `toward`). Deux hypothèses tombent :
- « Une tige pauvre en auxine tourne ses pompes vers la voisine riche, donc loin de celle qui
  draine » : fausse. Dans toute la tige, les voisines pompent vers les cellules qui drainent
  (+0,10 à +0,35), avec ou sans vaisseaux ; seule la racine est à zéro.
- « La tige est faite de vaisseaux sur une large section » : fausse aussi. La tige haute (au-dessus de 8 rayons)
  n'a que 0 à 19 % de vaisseaux par tranche, épars, sans brin. La tranche « la plus large » du critère (0,18 à 0,61) est juste
  au-dessus de la graine, là où remonte le tissu de la racine, faite à 64 à 100 % de vaisseaux
  (défaut connu, faute de fontaine). Et la mesure `strand.root` (0 partout) est un artefact : la
  racine est si courte que la fenêtre de lecture, qui retire un cinquième de la hauteur à chaque
  bout, tombe presque à vide.

Ce que dit la théorie (recherche, sources secondaires, l'article de Mitchison non lu) : une
réponse linéaire du transport au flux ne canalise jamais, il faut une réponse plus que
proportionnelle (quadratique chez Mitchison). Règle essayée (juge seul, éteinte) : l'identité de
vaisseau appelée en Hill de raideur `vein_steep` (cascade MONOPTEROS, ATHB8 qui s'entretient,
Donner 2009).

| Essai | Brin continu | Tige haute (part de vaisseaux par tranche) | Tranche la plus large | Sucre aux deux pointes, contre les parois seules |
|---|---|---|---|---|
| départ (`vein_half=1`) | 0 sur 4 | 0 à 0,19 | 0,18 à 0,61 | 1,7 à 2,0 fois plus tôt |
| 1 : `vein_steep=2` | 0 sur 4 | 0 à 0,11 | 0,21 à 0,63 | 1,3 à 1,5 |
| 2 : `vein_steep=4` | 0 sur 4 | 0 à 0,10 | 0,19 à 0,69 | 1,2 à 1,4 |
| 3 : `vein_steep=2 vein_half=0.3` | **4 sur 4** | 0,04 à 0,34 | 0,46 à 0,77 | 1,9 à 2,3 |
| témoin de 3, sans raideur (`vein_half=0.3`) | **4 sur 4** | 0,04 à 0,32 | 0,43 à 0,77 | 2,3 à 2,9 |

Critère (brin continu, tige sous 0,25, sucre cinq fois plus tôt) : le brin est tenu pour la
première fois, sur les quatre graines ; ni la largeur ni le sucre. Ce qui fait le brin est
l'échelle : `vein_half=1` avait été lu sur le flux de l'ancienne plantule, alors que celui de
cette tige est dix fois plus faible (médiane 0,01 à 0,03, 90 % autour de 1). La raideur ne
change rien, ou ralentit le sucre : sans effet mesuré, `vein_steep` est retiré (git le garde).
Rien n'est adopté.

Ce qui reste, mesuré : la largeur est lue à la base de la tige, où le tissu de la racine remonte
plein de vaisseaux ; la cause est la racine sans fontaine (toutes ses cellules portent un flux
fort vers le bas), pas la tige. Le sucre arrive 2,3 à 2,9 fois plus tôt par le brin : la vitesse de
passage d'un vaisseau à l'autre (`sugar_flow`) n'a pas été mesurée contre le réel. Deux questions
pour Mickaël : la fenêtre de lecture du banc (largeur lue sur la tige haute, racine lue sans
retirer son bout), et le lot suivant (la fontaine de la racine, ou le sucre qui circule).

Décisions de Mickaël (A1, A1) : lot suivant, la fontaine de la racine ; la lecture du banc est
corrigée d'abord (« Décidé »). Faite le même jour, avec son test
(`a_file_of_vessels_joins_the_ends_of_a_column_and_takes_a_ninth_of_it`).

### Fontaine de la racine : la racine meurt de faim d'abord, trois essais, aucun adopté (2026-12-10)

Décision de Mickaël (A1) : la fontaine de la racine. Mesure d'abord, sonde `root` sur le juge
(8000 pas, la plantule de l'essai 3 de la frontière du centre) : la racine n'a pas de fontaine à
réparer, elle est morte. Son bout n'a plus aucune cellule jeune (jeunesse 0,00 sur trois graines
sur quatre), elle ne fait que 10 à 11 de profondeur. Ce qui la tue (deux graines, jeunesse au bout
de la racine) :

| Génome | Jeunesse au bout | Profondeur |
|---|---|---|
| par défaut | 0,39 à 0,59 | 14 à 15 |
| sucre (essai 3 du lot photosynthèse) | 0,46 à 0,75 | 14 |
| sucre et engagement | 0,00 | 10 |
| engagement sans coût de croissance | 0,43 à 0,93 | 20 (plante de 7600 cellules) |
| sucre, engagement, vaisseaux allumés pendant la pousse | 0,00 (quatre graines) | 10 à 13 |

Dans le temps (sonde `sources`, graine 1) : au pas 2000 la racine vit de la réserve (sucre 0,43,
jeunesse 1) ; au pas 4000 la réserve est épuisée et la photosynthèse commence à peine, la racine
ne tient plus de sucre (0,00 à 0,01), sa jeunesse tombe à 0,03 à 0,14 avec l'engagement (0,30 à
0,43 sans, et elle revient ensuite). La racine traverse une disette, et l'engagement rend la chute
définitive. Dans le réel, un méristème de racine dont la réserve est épuisée s'arrête sans se
différencier, et le glucose le réveille en quelques heures par TOR (Xiong 2013).

Règle (`sugar::pace`, juge seul, éteinte, refusée par la carte, avec son test) : une cellule
affamée de sucre tient sa jeunesse où elle est, autant que `starve_holds` le dit (mûrir demande de
grandir et de faire des parois, qu'elle ne peut pas payer). Éteinte, mêmes bits.

| Essai | Racine vivante | Part de la pointe | Tige | Sommet | Hauteur |
|---|---|---|---|---|---|
| départ (frontière, essai 3) | 1 sur 4 | 0,40 à 0,50 | 0,01 à 0,04 | 0,71 à 0,73 | 27 à 31 |
| 1 : `starve_holds=1` | 4 sur 4 (0,96 à 0,99) | 0,26 à 0,30 | **0,96** | 0,96 | 14 |
| 2 : `starve_holds=0.5` | 1 sur 4 | 0,33 à 0,47 | 0,02 à 0,06 | 0,74 à 0,76 | 29 à 31 |
| 3 : 2, plus les vaisseaux pendant la pousse (`vein_rate=0.01 vein_half=0.3 vein_pumps=2 sugar_flow=0.1`) | 1 à 2 sur 4 | 0,35 à 0,46 | 0,08 à 0,21 | 0,74 à 0,89 | 26 à 31 |

Aucun n'est adopté. Ce que les trois désignent. Essai 1 : la racine est sauvée, mais toute la
plante reste jeune, parce que seule une cellule mûre fait du sucre (`sugar::made`) : sans sucre
rien ne mûrit, sans cellule mûre pas de sucre. Une plantule réelle sort de cette impasse par ses
cotylédons, feuilles de l'embryon qui verdissent dès la lumière ; le modèle n'en a pas, toute sa
surface verte doit d'abord mûrir. Essais 2 et 3 : une tenue partielle garde la pousse aérienne,
mais la racine passe encore sous le seuil pendant la disette, même avec le phloème. Cause
désignée, non vérifiée : la plantule n'a pas de source de sucre entre la fin de la réserve et la
première feuille mûre (cotylédons qui font du sucre dès la germination, ou réserve gardée et
envoyée vers les deux pointes). La fontaine de la racine n'a pas été mesurée : sur une racine
morte, elle n'a pas de sens. `starve_holds` reste éteint, à rejouer avec cette source
(« bloqué n'est pas réfuté »). Blocage présenté à Mickaël.

### Cotylédons : du sucre fait par les cellules jeunes, la racine vit sur trois graines sur quatre (2026-12-10)

Décisions de Mickaël (A1, A1) : lot « cotylédons », traduit par des plastes chez les cellules
jeunes plutôt que par un organe d'embryon. Règle (`sugar::made`, juge seul, éteinte, refusée par
la carte, avec son test) : une cellule entièrement jeune fait `plastid_young` du sucre d'une
cellule mûre sous la même lumière (le méristème a des thylakoïdes en L1 et L3, Charuvi 2012).
Éteinte, mêmes bits.

Banc : plantule sur le juge (sondes `sources` et `root`, 8000 pas, quatre graines), génome de
l'essai 3 de la frontière du centre. Critère fixé d'avance : celui du lot des sources (pointe à
la moitié de l'auxine, tige à 0,1 au plus, sommet à 0,6 au moins, 70 % de la hauteur), plus une
racine vivante (jeunesse moyenne d'au moins 0,3, le seuil d'engagement, à 1 au-dessus de son
bout).

| Essai | Racine vivante (jeunesse au bout) | Part de la pointe | Tige | Sommet | Hauteur |
|---|---|---|---|---|---|
| départ | 0 sur 4 | 0,40 à 0,50 | 0,01 à 0,04 | 0,71 à 0,73 | 27 à 31 |
| 1 : `plastid_young=0.2` | 0 sur 4 (0 à 0,22) | 0,38 à 0,49 | 0,01 à 0,04 | 0,77 à 0,80 | 32 à 35 |
| 2 : 1, plus `starve_holds=0.5` | **3 sur 4** (0,18 / 0,33 / 0,58 / 0,60) | 0,36 à 0,42 | 0,03 à 0,07 | 0,78 à 0,81 | 33 à 35 |
| 3 : 2, plus les vaisseaux pendant la pousse | 2 sur 4 (0 / 0,75 / 0 / 0,41) | 0,40 à 0,45 | 0,03 à 0,09 | 0,78 à 0,79 | 33 à 34 |

Aucun n'est adopté (racine et part de la pointe). Ce qui a changé : le sucre précoce lève
l'impasse de l'essai 1 du lot précédent (plus de plante figée jeune) et donne la plus grande
pousse aérienne du projet sur ce banc, régulière d'une graine à l'autre (sommet 0,77 à 0,81,
hauteur 32 à 35) ; avec la tenue de la cellule affamée, la racine survit sur trois graines.
Ce qui reste : la survie de la racine se joue sur un seuil, graine par graine (0 ou 0,75 dans
l'essai 3), et le phloème pendant la pousse n'aide pas. Cause désignée, non vérifiée : dans le
modèle l'engagement se lit sur la jeunesse elle-même, si bien que toute baisse de jeunesse, même
d'une cellule affamée qui ne fait que s'arrêter, la rapproche du point sans retour. Dans le réel
l'identité du méristème (PLETHORA dans la racine, entretenue par le maximum d'auxine) est un état
distinct de l'activité de division : une racine arrêtée par la faim garde son identité. Coder
cette identité demande un champ neuf par cellule (format de la carte) : décision pour Mickaël.
`plastid_young` et `starve_holds` restent éteints (« bloqué n'est pas réfuté »).

### Identité de méristème : la racine vit sur quatre graines, tout tient sauf la part de la pointe (2026-12-10)

Décision déléguée par Mickaël (« fais ce qu'il y a de mieux, le plus pérenne et le plus
réaliste ») : une identité de méristème distincte de la jeunesse, sur le juge d'abord. Choix de
Claude, pour le réalisme : dans le réel l'identité (STM et KNOX dans la tige, PLETHORA dans la
racine) et l'activité de division sont deux états distincts ; une racine affamée s'arrête et
garde son identité (Xiong 2013). Pour la durée : la cause est corrigée dans le modèle au lieu
d'un seuil de plus.

Règle (`fate::identity`, juge seul, éteinte, refusée par la carte, avec son test) : champ neuf
`Cell::meristem` (1 dans la graine, transmis aux filles ; la carte ne le porte pas encore). Il
va vers une fonction raide (moitié `commit_half`, raideur `commit_steep`) de ce qui l'appelle
(auxine, relais, organe neuf ; pas le sucre) plus ce qu'il s'appelle lui-même (`identity_self`),
à `identity_rate` par pas : un interrupteur à mémoire, tenu par un appel trop faible pour
l'allumer, perdu pour de bon quand l'appel reste trop faible. Allumée, la jeunesse devient
l'activité : appelée comme avant (sucre compris), mais à proportion de l'identité, au lieu de la
compétence lue sur la jeunesse (`fate::competence`) ; le sucre ne réveille que les cellules qui
ont l'identité (`sugar::wakes`). Éteinte, mêmes bits (carte contre juge).

Banc et critère : ceux du lot des cotylédons (plantule sur le juge, sondes `sources` et `root`,
8000 pas, quatre graines), génome de son essai 1 (`plastid_young=0.2`, sans `starve_holds`),
`identity_rate=0.01` (le pas de la jeunesse).

| Essai | Racine vivante (jeunesse au bout) | Part de la pointe | Tige | Sommet | Hauteur |
|---|---|---|---|---|---|
| départ (cotylédons, essai 2) | 3 sur 4 | 0,36 à 0,42 | 0,03 à 0,07 | 0,78 à 0,81 | 33 à 35 |
| 1 : `identity_self=0.4` | **4 sur 4** (0,56 à 0,62) | 0,22 à 0,31 | 0,08 à 0,13 | 0,79 à 0,80 | 33 à 35 |
| 2 : `identity_self=0.2` | **4 sur 4** (0,53 à 0,60) | 0,28 à 0,41 | **0,04 à 0,07** | **0,78 à 0,79** | **32 à 35** |

Essai 1 : une mémoire trop indulgente garde jeune une zone de 8 à 12 rayons sous le sommet
(jeunesse 0,31 puis 0,17, appelée par un relais de 0,23 puis 0,12). Essai 2 : le centre est net
(jeunes 1,00, 0,72, puis 0,01), la racine vit sur les quatre graines (13 à 15 de profondeur, sans
la tenue de la cellule affamée), et tout le critère tient sauf la part de la pointe (0,28 à 0,41
pour 0,5). Le reste de l'auxine vient de la fabrication de fond de 3000 cellules mûres (le
dixième d'une jeune chacune), déjà désigné comme une question de critère plus que de cause (Ljung
2001 : tout tissu en fait un peu). Pas adopté au sens du critère ; décision présentée à Mickaël.
Le troisième essai n'a pas été utilisé.

Banc des vaisseaux rejoué sur la plantule de l'essai 2 (`vein_rate=0.01 vein_half=0.3
vein_pumps=2 sugar_spread=0.005 sugar_flow=0.1`, 6000 pas figés, lecture corrigée) : brin continu
sur quatre graines, tige 0,23 / 0,15 / 0,21 / 0,32 (sous le quart sur trois), sucre aux deux
pointes 2,2 / 2,5 / 3,1 / 2,6 fois plus tôt que par les parois seules (le mieux à ce jour, pour
cinq demandés). La racine, vivante, est faite à 86 à 100 % de vaisseaux : la fontaine de la
racine manque bien, et se mesure enfin sur une racine qui vit.

### Fontaine de la racine, sur une racine qui vit : le bout tourne, l'anneau du bord disparaît (2026-12-10)

Décision de Mickaël (A1) : le lot repris sur la plantule de l'essai 2 de l'identité de méristème
(juge, 8000 pas, quatre graines) ; les choix de réalisme délégués à Claude.

Mesure d'abord (sonde `root`, qui lit maintenant, couche par couche, ce qui tire les pompes :
identité de peau, force des pompes, flux et son sens, les trois appels de `rules::pulls` ; et la
fontaine en deux chiffres, pompes vers le haut de la moitié intérieure et de la peau) :

| Hauteur au-dessus du bout | Pompes vers le haut, intérieur / peau | Auxine, intérieur / peau |
|---|---|---|
| 1 | -0,15 à -0,22 / -0,02 à -0,12 | 10 à 13 / 9 à 14 |
| 4 | -0,29 à -0,51 / -0,17 à +0,01 | 2,7 à 5,1 / 5,5 à 10 |
| 8 | -0,68 à -0,80 / -0,17 à -0,32 | 0,7 à 1,6 / 1,7 à 7,1 |

Trois constats. L'axe descend et se vide, le flux y descend et les pompes le suivent. Le bord
garde l'auxine (un anneau, plus riche que l'axe) et ne la porte nulle part : la moyenne de ses
pompes est nulle. Et ce n'est pas faute de pompes : chaque cellule du bord est polarisée à plein
(longueur 0,97 à 1,00), chacune dans son sens. Le « flux » qu'une cellule lit y est surtout son
propre pompage (1 à 10 par pas, cent fois celui de la tige), ce qui explique aussi la racine
faite à 86 à 100 % de vaisseaux : un brassage lu comme un courant. Au bout, les cellules
nourries par l'axe gardent leurs pompes vers le bas, dans le cul-de-sac.

Cause désignée : dans le modèle les pompes suivent tout le flux qui traverse la cellule, entrée
comprise, si bien qu'une cellule nourrie par le haut pompe vers le bas même sans issue. Dans les
modèles publiés de la canalisation, une pompe se place sur une paroi à mesure de ce qui sort par
cette paroi (Mitchison 1980, Stoma 2008) ; ce qui entre par une paroi n'en appelle aucune en
face. Règle (`pin_leaves`, `Gathered::leaving`, juge seul, éteinte, refusée par la carte, test
`pumps_that_follow_what_leaves_turn_away_from_a_dead_end`) : les pompes suivent la part du flux
qui quitte la cellule. Éteinte, mêmes bits.

Critère fixé avant les essais, quatre graines : à 4 et à 8 du bout, pompes de l'intérieur vers le
bas (-0,3 au plus) et pompes de la peau vers le haut (+0,15 au moins) ; plus le critère de la
plantule (racine vivante, tige, sommet, hauteur).

| Essai | Peau à 1 / 4 / 8 du bout | Intérieur à 4 / 8 | Auxine de la peau à 8 | Plantule (pointe, tige, sommet, hauteur) |
|---|---|---|---|---|
| départ | -0,12 à -0,02 / -0,17 à +0,01 / -0,32 à -0,17 | -0,29 à -0,51 / -0,68 à -0,80 | 1,7 à 7,1 | 0,28 à 0,41, 0,04 à 0,07, 0,78 à 0,79, 32 à 35 |
| 1 : `pin_leaves=1` | **+0,16 à +0,50** / -0,21 à +0,25 / -0,48 à -0,21 | -0,63 à -0,87 / -0,57 à -0,78 | **0,15 à 1,3** | 0,34 à 0,42, 0,05 à 0,09, 0,79 à 0,80, 33 à 35 |
| 2 : 1, plus `skin_takes=1` | +0,23 à +0,46 / -0,30 à -0,04 / -0,45 à -0,04 | -0,74 à -0,81 / -0,31 à -0,80 | 0,24 à 1,0 | 0,32 à 0,40, 0,07 à 0,11, 0,79 à 0,80, 33 à 35 |

Essai 1 : le bout de la racine tourne ses pompes vers le côté et le haut au lieu de pousser dans
le cul-de-sac, l'axe descend plus franchement, l'anneau d'auxine du bord disparaît et le maximum
se resserre au bout (9 à 26 au bout, 0,1 à 0,3 à 8 du bout) ; la racine vit (jeunesse au bout
0,41 à 0,76), avec moins de cellules pour la même profondeur, et la plantule tient ce qu'elle tenait. À 12000 pas (carte
de 8192), même tableau : la boucle reste au bout. Le critère n'est pas tenu : à 4 et à 8 du bout
la peau, pauvre en auxine, tourne ses pompes vers la voisine riche, donc vers le bout, et ce
qu'elle reçoit rentre aussitôt vers l'axe vidé. La fontaine fait quatre cellules de haut.

Essai 2 : la peau qui retient l'auxine par ses transporteurs d'entrée (AUX1, `skin_takes`,
déjà codé ; Band 2014 : ce sont eux qui disent quels tissus gardent l'auxine) n'allonge pas la
boucle, enfle le maximum du bout (13 à 45) et laisse une graine à 0,11 de jeunesse dans la tige.
Pas adopté. Le troisième essai n'a pas été utilisé : la mesure ne désigne plus de cause locale
sûre. Dans le réel la remontée court sur tout le méristème parce que l'épiderme et le cortex
n'ont pas les mêmes pompes (PIN2 vers le haut dans l'un, vers le bas dans l'autre), ce que les
modèles imposent par tissu (Grieneisen 2007) ; ici rien ne distingue encore ces couches, et le
méristème de la racine ne fait lui-même que quatre cellules de haut.

Banc des vaisseaux rejoué sur la plantule de l'essai 1 (mêmes réglages, `pin_leaves=1` pendant la
pousse et sur le banc, 6000 pas figés) : brin continu sur quatre graines ; tige 0,26 / 0,25 /
0,20 / 0,21 (0,23 / 0,15 / 0,21 / 0,32 avant) ; sucre aux deux pointes 2,6 / 2,5 / 2,5 / 2,6 fois
plus tôt que par les parois seules (2,2 à 3,1 avant, cinq demandés). La racine n'est plus faite
de vaisseaux : 14 à 46 % par tranche au-dessus de son bout (86 à 100 % avant), seule la tranche
du bout reste pleine (78 à 100 %), là où l'auxine s'entasse. Critère du banc : le brin est tenu,
la largeur sur deux à trois graines, le sucre non.

Rien n'est adopté dans le génome par défaut. Décision présentée à Mickaël : `pin_leaves` corrige
une lecture (la règle publiée, à la place de la nôtre) et tient tout ce que tenait la plantule ;
l'adopter demande de la porter sur la carte avec le reste de la plantule de banc.

Décision de Mickaël (« oui, adopte ») : `pin_leaves=1` entre dans la plantule de banc pour le lot
suivant (« Décidé »). Le lot suivant n'est pas encore choisi.

### La plantule de banc sur la carte : mêmes chiffres que le juge, trente fois plus vite (2026-12-10)

Décision de Mickaël (A1) : porter sur la carte les règles de la plantule de banc, au lieu d'un
lot de plus sur le juge. Recopiées dans `step.wgsl`, comparées au juge cellule par cellule :
sucre fait par les cellules éclairées, jeunes comprises (`photo`, `plastid_young`), payé par la
croissance (`growth_cost`), passé par les parois (`sugar_spread`) ; sucre qui ne réveille qu'une
cellule de méristème et appelle le relais (`tor_young`, `tor_relay`) ; relais fait par les seules
cellules jeunes (`relay_young`) ; retenue faite au bord du relais (`restraint_dual`) ;
engagement lu sur la jeunesse (`commit_steep`, `commit_half`) ou identité de méristème à part
(`identity_rate`, `identity_self`) ; pompes qui suivent ce qui sort (`pin_leaves`). L'identité
loge dans une case libre du bloc `Life` (`c.x`) : pas de tampon neuf. Le bloc des paramètres
passe de 88 à 100 nombres.

Restent sur le juge seul, faute d'adoption : les vaisseaux (`vein_rate`, `vein_pumps`,
`vein_takes`, `sugar_flow` : le banc des vaisseaux tourne de toute façon sur le juge, `still`),
`starve_holds`, `restraint_inner`, `pin_steep`, `pin_sat`, `ck_skin`.

Contrôle (`the_bench_seedling_lives_like_on_the_judge`, rattaché au contrôle complet) : un tissu
de 500 cellules dont sucre, jeunesse et identité vont de rien à plein, sur les deux façons de lire
l'engagement ; écarts de 1e-7 à 1e-6 sur les deux adaptateurs (position, sucre, jeunesse,
identité, pompes). Cinq erreurs glissées exprès dans le shader, une par règle (`pin_leaves`,
identité, sucre des parois, retenue, engagement), le font toutes échouer.

La plantule sur la carte (sonde `sources`, sans `judge=1`), quatre graines, au pas 8000 :

| | Cellules | Part de la pointe | Tige | Sommet | Hauteur | Temps par graine |
|---|---|---|---|---|---|---|
| juge | 2641 à 3731 | 0,34 à 0,42 | 0,05 à 0,09 | 0,79 à 0,80 | 33 à 35 | 4 min |
| carte | 2668 à 3683 | 0,35 à 0,42 | 0,04 à 0,09 | 0,78 à 0,79 | 33,5 à 33,9 | 7 s |

Ce que la carte montre enfin (carte de 32768, quatre graines) : la plantule tient en grandissant.

| Pas | Cellules | Part de la pointe | Tige | Sommet | Hauteur | Jeunesse au bout de la racine |
|---|---|---|---|---|---|---|
| 16000 | 9200 à 10480 | 0,16 à 0,18 | 0,05 à 0,07 | 0,79 à 0,80 | 76 à 77 | 0,14 à 0,67 |
| 24000 | 20693 à 25439 | 0,06 à 0,07 | 0,07 à 0,09 | 0,80 à 0,81 | 120 à 121 | 0,07 à 0,34 |

La pointe de tige reste vivante et la tige mûre jusqu'à 25000 cellules et 120 de haut. La part
de la pointe dans l'auxine fond avec la taille (le fond fait par des milliers de cellules mûres,
déjà désigné comme une question de critère). Ce qui s'affaiblit, mesuré : la racine. Elle ne
fait que 23 à 35 de profondeur pour 120 de tige, et son bout n'a plus que 0,07 à 0,34 de
jeunesse au pas 24000, avec une auxine de 0,1 à 0,4 (dix fois moins qu'au pas 8000) : le
maximum d'auxine du bout se perd quand la plante grandit. Cause non mesurée.

### La racine qui s'affaiblit en grandissant : c'est `pin_leaves`, elle perd son chemin (2026-12-11)

Décision de Mickaël (« ok go ») : le lot proposé, la racine qui s'affaiblit quand la plantule
de banc grandit, mesurée d'abord sur la carte (carte de 32768, quatre graines).

Dans le temps (sonde `sources`, graine 1) : le bout de la racine vit au pas 8000 et 12000
(jeunesse 0,56 et 0,47), il meurt entre 12000 et 16000 (0,14). Le sucre y est le plus bas de la
plante (0,01 contre 0,04 à 0,07 dans la tige), mais il l'était déjà quand le bout vivait. Le
bilan d'auxine (sonde `report`, pas 14000) montre autre chose : l'auxine n'arrive plus au bout
(dose 1,3, puis 0,1 et 0,0 dans les deux bandes au-dessus), elle s'entasse et brûle plus haut
(dose 4,4, 12 à 16 au-dessus du bout). Et le maximum d'auxine de la racine n'est plus à son
bout : à 7 de profondeur et 12 de côté, la racine partie à l'horizontale (cap 104 à 110° de la
verticale).

Sans `pin_leaves`, la même plantule, mêmes graines (sonde `report`) :

| | Racine vivante (part jeune au bout) | Cap du bout | Maximum d'auxine | Profondeur |
|---|---|---|---|---|
| avec `pin_leaves`, pas 16000 | 2 sur 4 (0 / 0,54 / 0 / 0,42) | 94, 12, 90, 13° | sur le flanc, à 11 et 12 de profondeur, sur deux graines | 22 à 28 |
| sans, pas 16000 | 4 sur 4 (0,33 / 0,51 / 0,60 / 0,60) | 18 à 46° | au bout | 21 à 28 |
| sans, pas 24000 | 4 sur 4 (0,47 à 0,58) | 13 à 37° | au bout | 30 à 40 |

La cause mesurée est donc la règle ajoutée au lot précédent : sur une plante qui grandit, les
pompes qui suivent ce qui sort laissent le bout de la racine tourner ses pompes de côté, le
maximum d'auxine glisse sur le flanc, la racine part à l'horizontale et son bout meurt, sur deux
graines sur quatre. Sur le juge, au pas 8000 (l'essai qui l'a fait adopter), la racine était
encore trop jeune pour le montrer. Sans elle, la racine vit au pas 24000 sur les quatre graines,
mais elle reste courte (30 à 40 pour une tige de 120).

Pas de nouvelle règle dans ce lot : la mesure ne désigne pas une cause manquante, elle désigne
une règle adoptée trop tôt. Dans le réel, c'est la coiffe qui garde la racine vers le bas : ses
cellules à statolithes renvoient l'auxine vers le flanc du dessous (PIN3 et PIN7), ce que le
modèle ne fait que par la gravité sentie au pro rata de l'auxine (`statolith_half`). Décision
présentée à Mickaël : retirer `pin_leaves` de la plantule de banc, ou le garder et chercher ce
qui garde la racine vers le bas.

Décision de Mickaël (A1) : `pin_leaves` sort de la plantule de banc, éteint dans le code. Le lot
suivant n'est pas choisi ; la racine reste courte (30 à 40 pour une tige de 120).

### Racine courte : le sucre ne descend pas assez vite, deux essais (2026-12-11)

Décision de Mickaël (A1) : la racine reste courte (30 à 40 de profondeur pour une tige de 120 au
pas 24000) ; mesurer d'abord sur la carte, trois essais au plus. Critère fixé avant les essais,
pas 24000, quatre graines : profondeur de la racine d'au moins la moitié de la hauteur de la
tige, bout vivant (part jeune d'au moins 0,3 dans la dernière tranche de la sonde `report`),
sommet à 0,6 au moins, tige à 0,1 au plus.

Mesure d'abord, par diagnostics (sonde `report`, pas 24000) :

| Génome | Tige | Racine | Rapport |
|---|---|---|---|
| plantule de banc | 117 à 121 | 30 à 40 | 0,25 à 0,34 |
| même, croissance gratuite (`growth_cost=0`) | 85 à 91 (carte pleine) | 36 à 43 | 0,41 à 0,50 |
| même, sucre cinq fois plus mobile par les parois | 118 à 125 | 48 à 52 | 0,40 à 0,43 |
| génome par défaut (sans sucre) | 49 à 115 | 47 à 53 | 0,43 à 0,97 |

Le sucre freine la racine : elle en est la partie la plus pauvre (0,01 contre 0,05 à 0,06 dans la
tige), avec un gradient jusqu'à zéro à son bout. Elle n'est nourrie qu'à travers les parois.

Recopiés sur la carte pour ce lot, avec leur contrôle (`the_bench_seedling_lives_like_on_the_judge`,
troisième génome) : les vaisseaux (`vein_rate`, `vein_half`, `vein_pumps`, `sugar_flow`). Corrigé
au passage, sur le juge et la carte : à la division, les filles gardent l'identité de vaisseau au
lieu de la couper en deux (c'est une identité, pas une quantité ; test
`a_division_shares_the_seed_reserve_and_hands_down_the_vessel`). Règle neuve (`vein_loads`,
`vessels::loads`, juge et carte, éteinte, test `a_vessel_loads_sugar_and_settles_richer_than_its_neighbour`) :
une cellule de vaisseau charge le sucre et se tient plus riche que sa voisine (le transporteur
SUC2 des cellules compagnes, Gottwald 2000, Srivastava 2008).

| Essai | Tige | Racine | Rapport | Bout vivant | Sommet, tige |
|---|---|---|---|---|---|
| départ | 117 à 121 | 30 à 40 | 0,25 à 0,34 | 4 sur 4 | 0,80 à 0,81, 0,07 à 0,09 |
| 1 : vaisseaux pendant la pousse (`vein_rate=0.01 vein_half=0.3 vein_pumps=2 sugar_flow=0.1`) | 121 à 123 | 44 à 54 | 0,37 à 0,44 | 4 sur 4 | 0,79 à 0,81, 0,02 à 0,04 |
| 2 : 1, plus `vein_loads=3` | 119 à 120 | 45 à 50 | 0,37 à 0,42 | 4 sur 4 | 0,79 à 0,81, 0,04 à 0,08 |

Essai 1 : la racine gagne un tiers, la tige s'affine (largeur 26 à 30 contre 37 à 41), la tige
mûrit mieux ; le rapport reste sous la moitié. Les vaisseaux courent de la tige au bout de la
racine (16 à 37 % des cellules par tranche, 98 à 100 % au bout), mais le sucre arrive au bout à
zéro. Essai 2 : le chargement ne change rien de mesurable, le bout reste à zéro. Pas adopté. Le
troisième essai n'a pas été utilisé : les deux désignent une cause qui n'est pas une règle de
cellule.

Cause désignée (raisonnement, chiffres du réel lus après coup) : le flux de Münch est un
écoulement de masse, à environ un mètre par heure, des milliers de cellules à l'heure ; dans le
modèle, une cellule n'échange qu'avec ses voisines à chaque pas, et la part échangée doit rester
sous un sur le nombre de voisines pour que le calcul tienne. Le sucre ne peut donc pas avancer de
plus d'une cellule par pas, et le tissu qui grandit le long du chemin le prend avant qu'il
arrive. Le juge du lot « vaisseaux et sève » le montrait déjà : 2,2 à 3,1 fois plus tôt par les
vaisseaux, jamais les cinq demandées. Ce qui manque est une façon de calculer le transport dans
les vaisseaux plus vite que le pas des cellules : choix d'architecture présenté à Mickaël.

### Sous-pas de la sève : le sucre atteint le bout de la racine (2026-12-11)

Décision de Mickaël (A1) : calculer le transport dans les vaisseaux par sous-pas. Règle neuve
(`sap_rounds`, `vessels::rounds`, `rules::sap_moves`, juge et carte, éteinte) : avant chaque pas,
le sucre fait autant de tours de plus le long des vaisseaux, seulement entre deux cellules de
vaisseau, au même contact et avec le même chargement que l'échange du pas ; parois et croissance
n'agissent toujours qu'une fois par pas. Tests : `rounds_of_sap_carry_sugar_down_a_vessel_further_than_a_cell_a_step`
(sans tour, le sucre avance d'une cellule par pas ; avec trois, de quatre, sans perte) et un
quatrième génome dans `the_bench_seedling_lives_like_on_the_judge` (carte et juge à moins de 1e-4).
Sur la carte, nouvelle passe `shaders/sap.wgsl`.

Corrigé au passage sur la carte : les pas s'empilaient dans la file du GPU sans limite, et
l'attente de la lecture devait couvrir tout l'arriéré ; avec des pas plus lourds, elle dépassait
la patience de 120 s (trois graines sur quatre en échec). Le moteur attend désormais le lot
précédent avant d'en confier un nouveau : jamais plus de deux lots en vol.

Essais, même critère que le lot précédent (pas 24000, quatre graines, vaisseaux `vein_rate=0.01
vein_half=0.3 vein_pumps=2 sugar_flow=0.1`) :

| Essai | Tige | Racine | Rapport | Bout vivant (part jeune) | Sucre lu au bout de la racine | Sommet, tige |
|---|---|---|---|---|---|---|
| vaisseaux seuls (lot précédent) | 121 à 123 | 44 à 54 | 0,37 à 0,44 | 0,32 à 0,38 | 0,00 | 0,79 à 0,81, 0,02 à 0,04 |
| 1 : `sap_rounds=8` | 120 à 124 | 53 à 56 | 0,43 à 0,45 | 0,36 à 0,51 | 0,03 | 0,80 à 0,81, 0,02 à 0,03 |
| 2 : `sap_rounds=24` | 119 à 126 | 51 à 59 | 0,40 à 0,48 | 0,43 à 0,50 | 0,03 | 0,80 à 0,81, 0,01 à 0,03 |

Le sucre arrive : le bout de la racine le lit à 0,03 comme la tige à 0,04, au lieu de rien. Le
critère (0,5) n'est pas atteint, mais tripler les tours ne change presque plus rien : le
transport n'est plus ce qui limite. Ce que montrent les deux essais, c'est une plante entière
pauvre en sucre (0,03 à 0,04 lu partout, sauf au sommet), donc une racine qui pousse au rythme
de ce que la plante fabrique. Troisième essai non utilisé. Adoption dans la plantule de banc
présentée à Mickaël.

### Adoption des vaisseaux et du sous-pas, et ce que montrent les images (2026-12-11)

Décision de Mickaël : adopter `vein_rate=0.01 vein_half=0.3 vein_pumps=2 sugar_flow=0.1
sap_rounds=8` dans la plantule de banc, et voir désormais planches et GIF à chaque changement.
Outil ajouté pour ça : `geno_view --film` et `tools/Film.py` (« Outils pour juger seul »), avec
deux couleurs neuves dans la vue, sucre et vaisseaux. Images dans `sorties/films/` (hors dépôt) :
une planche par couleur (avant, après, quatre graines, pas 24000), deux GIF de la pousse.

Ce que les images montrent et que les chiffres taisaient :

- Avant : une plante en tubercule, large, avec des foyers jeunes sur les flancs ; la tige est la
  plus riche en sucre, le bout de la racine n'en a pas. Après : une colonne plus fine, un seul
  sommet jeune, plus de foyers sur les flancs, une racine plus longue qui part un peu de biais ;
  le sucre est presque égal partout, racine comprise, mais plus bas dans la tige.
- Les vaisseaux ne font pas de brins : ce sont des plaques dans la tige, et un manchon plein au
  bout de la racine. Le réel fait des files continues de cellules (le canal de l'auxine, Sachs).
  C'est le premier défaut visible à traiter, avant la plante qui manque de sucre.
- La disparition des foyers de flanc est à comprendre : le sucre plus bas dans la tige pourrait
  les éteindre (non mesuré).

### Vaisseaux en brins : l'auxine tourne en rond dans la tige, trois essais (2026-12-11)

Décision de Mickaël (« oui, ouvre-le ») : les vaisseaux font des plaques, pas des brins ; trois
essais au plus, planche et GIF à la fin. Plantule de banc adoptée, carte, pas 24000, quatre
graines.

Mesure d'abord. `bench::strand` disait « brin continu » sur les quatre graines : des plaques qui
se touchent finissent par relier le haut au bas. Ajouté : `Strand::along`, l'alignement des
contacts entre vaisseaux avec la verticale (une file de cellules : 1 ; un amas d'un réseau
cubique : un tiers), avec son test `a_file_of_vessels_lies_along_the_plant_and_a_lump_does_not`,
et sa référence dans la sonde `sources` : le même chiffre sur une cellule sur quatre prise au
hasard (le tissu lui-même, ses cellules allongées). Plantule actuelle : vaisseaux 0,58 à 0,60,
tissu 0,57. Les vaisseaux ne suivent pas l'axe plus que le tissu : des plaques. Critère fixé
avant les essais : alignement d'au moins 0,75, tranche de tige la plus large à 0,25 au plus, haut
et bas reliés, sommet et racine vivants.

Outils ajoutés en route : `Still::gathered` (ce qu'une cellule rassemble, pour les sondes) ; la
sonde `sources` lit le flux d'auxine par tranche (part de cellules à flux fort, alignement de ce
flux avec la verticale, flux net vers le bas sur flux total), les cellules à hormone négative et
les cellules non finies ; la sonde `first_nan` (geno_gpu) avance pas à pas jusqu'au premier nombre
cassé et rejoue ce pas sur le juge.

| Essai | Alignement (tissu 0,57) | Tranche la plus large | Racine (médiane) | Plante |
|---|---|---|---|---|
| actuel | 0,58 à 0,60 | 0,25 à 0,43 | 0,26 à 0,45 | tige 120 à 124, sommet 0,80 |
| 1 : vaisseaux faits par les cellules jeunes seulement (`vein_young=1`, Esau 1965, Scarpella 2006) | 0,55 à 0,59 | 0,16 à 0,19 | 1,00 | graine 1 cassée (NaN) au pas 7322 |
| 2 : réponse en bascule (`vein_steep=4`, Feugier 2005, Donner 2009) | 0,59 | 0,29 à 0,36 | 0,22 à 0,38 | inchangée |
| 3 : les cellules intérieures suivent le flux (`pin_inner=1`, Bayer 2009) | 0,54 à 0,57 | 0,19 à 0,88 | 0,92 à 0,99 | tige 70 à 110, sommet mort sur une graine |

Ce que la mesure du flux a désigné entre les essais 2 et 3 : dans la tige, les cellules à flux
fort coulent bien à la verticale (0,75 à 0,80), mais le flux net vers le bas n'y fait que 0,05 à
0,25 du flux total : l'auxine tourne en rond, des files qui montent à côté de files qui
descendent, et les plaques de vaisseaux suivent ces boucles. La tige tient 0,01 à 0,04 d'auxine
pour une bascule des pompes à 1 : ses cellules tournent leurs pompes à 98 % vers la voisine la
plus riche, ce qui fait des taches. L'essai 3 redresse le flux dans le haut de la tige (net vers
le bas 0,38 à 0,47) sans faire de brins, et abîme la plante.

Défaut ancien révélé par l'essai 1 (non corrigé) : une cellule répartit ce qu'elle envoie selon
l'orientation de ses pompes au pas précédent ; quand une division lui donne une voisine de plus
(pompes face à 6,2 voisines contre 3,7), elle envoie plus qu'elle ne tient, son auxine devient
négative, puis sa forme casse (NaN). Les vaisseaux, trois fois plus de pompes, en approchent la
limite. Le juge le reproduit au même pas (`first_nan`).

Aucun essai adopté. La planche (`sorties/films/planche_brins_vaisseaux.png`, quatre graines,
actuel et trois essais) montre ce que l'alignement moyen taisait : l'essai 2 dessine de vrais
brins fins dans la racine (deux files continues sur les graines 1 et 2) et quelques bandes dans
la tige, noyés dans le chiffre par les taches de la tige ; l'essai 1 fait de toute la racine un
vaisseau ; l'essai 3 déforme la plante (triangles, renflements). Choix de Claude (règles du
projet) : `pin_inner` (nuit à la plante) est retiré du code ; `vein_steep` et `vein_young`
restent, éteints : bloqués par les boucles de la tige, pas réfutés. Mesures et outils restent.

Ce qui reste désigné, déjà vu au premier lot des vaisseaux (2026-12-09) : la tige mûre fait
l'essentiel de l'auxine (80 %, la pointe 10 à 17 %), un peu partout ; sans source en haut et
puits en bas qui dominent, rien n'oriente la canalisation. Question présentée à Mickaël.

### La tige mûre fabrique moins d'auxine : un essai, puis l'axe des cellules (2026-12-11)

Décision de Mickaël (« oui, ouvre-le ») : que la tige mûre fabrique moins d'auxine que la
pointe, par une cause locale ; trois essais au plus, planche et GIF à la fin.

Mesure (sonde `sources`, tableau « making by slice » ajouté : volume moyen, part de l'auxine
faite, part du fond, part perdue ; plantule adoptée, graine 2, pas 24000) : le fond
(`production`, chaque cellule en proportion de son volume) fait 77 % de l'auxine ; les cellules de
la tige mûre ont deux à trois fois le volume de celles de la pointe (2,0 contre 0,7) ; le seul
puits est le bout de la racine (36 % de toute l'auxine y est détruite). Critère fixé avant :
pointe à 0,4 de l'auxine au moins, flux net vers le bas d'au moins 0,5 dans la tige, sommet et
racine vivants.

Règle neuve (`made_cytoplasm`, `rules::cytoplasm`, juge et carte, éteinte, test
`a_cell_past_dividing_size_makes_no_more_than_its_cytoplasm`, contrôle carte contre juge) : une
cellule fabrique par son cytoplasme, qui cesse de grandir passé la taille de division (la cellule
mûre grandit par sa vacuole, Esau 1965 ; Owens et Poole 1979).

| Essai | Pointe (part de l'auxine) | Fond | Flux net vers le bas, tige | Alignement des vaisseaux | Plante |
|---|---|---|---|---|---|
| actuel | 0,09 à 0,11 | 0,77 | 0,18 à 0,25 (graine 2) | 0,58 à 0,60 | tige 120 à 124, sommet 0,80 |
| 1 : `made_cytoplasm=1` | 0,15 à 0,20 | 0,65 (graine 2) | 0,18 à 0,24 | 0,59 à 0,61 | inchangée (121 à 124, 0,80 à 0,82) |

La pointe gagne la moitié de sa part, sans dommage, mais le flux de la tige ne s'oriente pas.
Mesure ajoutée (colonne « pumps down ») : les pompes de la tige ne pointent nulle part en
moyenne (−0,10 à 0,35 vers le bas, un sur un pointant toutes en bas). Dans le réel, les cellules
intérieures de la tige et de la racine portent leurs pompes du côté racine par défaut (PIN1
basal, par un axe propre à la cellule hérité de l'embryon et de la mère à chaque division,
Kleine-Vehn et al. 2008, Wisniewska et al. 2006) ; la tige transporte l'auxine vers le bas même en
apesanteur. Le modèle n'a pas cet axe : la graine naît avec ses pompes vers la racine
(`seed_polarity`), mais ce n'est que la position des pompes, qui se perd en quelques milliers de
pas. Un axe qui dure demande un état neuf pour chaque cellule (format des cellules, juge et
carte) : choix d'architecture présenté à Mickaël, les deux essais restants ne sont pas utilisés.
`made_cytoplasm` : adoption dans la plantule de banc présentée à Mickaël.

Décisions de Mickaël (2026-12-11) : `made_cytoplasm=1` adopté dans la plantule de banc ; l'axe
de cellule est ajouté (A1).

### L'axe propre de la cellule (2026-12-11)

État neuf : `Cell::axis` (xyz vers le bout racine de la cellule, longueur au plus 1), sur la
carte `Life.e` (le relevé d'une cellule passe de 64 à 80 octets, la vue suit). La graine naît
avec son axe vers sa racine ; les filles héritent l'axe de leur mère ; l'axe suit lentement le
côté où les pompes se tiennent (`axis_rate`, `rules::follow_axis`) ; les pompes d'une cellule
intérieure sont tirées vers le bout racine de son axe (`pin_axis`, multiplié par `1 - skin`,
l'identité de peau : la peau d'une pointe pompe vers la pointe, Reinhardt et al. 2003). Tests
`the_pumps_of_an_inner_cell_turn_to_the_root_end_of_its_axis_and_the_axis_follows_slowly` et
division ; carte contre juge avec axes quelconques. Sonde : colonne « axis down ».

Essais (plantule de banc avec `made_cytoplasm=1`, carte, pas 24000, quatre graines ; planches
`sorties/films/planche_axe_vaisseaux.png` et `planche_axe_auxine.png`, GIF `axe_graine2.gif`).
Critère fixé avant : flux net vers le bas d'au moins 0,5 dans la tige, vaisseaux en brins
(alignement 0,75 au moins), pointe et racine vivantes.

| Essai | Flux net vers le bas, tige | Axe vers le bas, tige | Vaisseaux | Plante |
|---|---|---|---|---|
| actuel | 0,18 à 0,24 | (sans axe) | plaques, alignement 0,59 à 0,61 | tige 121 à 124 |
| 1 : `pin_axis=1` (axe fixe) | 0,98 | 1,00 | aucun dans la tige ; brins fins dans la racine, à l'image | colonne nette, racine plus longue, auxine égale dans la tige |
| 2 : `pin_axis=1 axis_rate=0.001` | 0,45 à 0,55 | −0,16 à 0,14 : l'axe oublie | rares (tranche la plus large 0,06 à 0,16) | racine en boule sur deux graines |
| 3 : `pin_axis=0.3 axis_rate=0.0001` | 0,44 à 0,49 | 0,04 à 0,44 | quelques brins obliques dans la tige, à l'image | une graine cassée au pas 24000 (défaut de division connu) |

Lecture. L'axe est bien la cause du flux qui tourne : fixe, il fait descendre toute l'auxine de
la tige (0,98). Mais un flux égal partout ne fait aucun canal : aucune cellule de la tige n'y
voit assez de flux pour devenir vaisseau (`vein_half=0.3`). Dans le réel, les brins se posent
tôt, dans la pointe jeune, puis la tige mûre les garde (Scarpella et al. 2006) : c'est
`vein_young`, bloqué jusqu'ici parce que la pointe faisait des boucles, et que l'axe fixe rend
maintenant essayable. Un axe qui suit les pompes, même lentement, l'oublie (essais 2 et 3) : les
pompes de la tige tournent encore assez pour l'emporter. Aucun essai adopté ; `pin_axis` et
`axis_rate` restent, éteints. Choix de Mickaël présenté : adopter l'axe fixe, puis essayer les
brins posés jeunes.

Décision de Mickaël (2026-12-11, « oui, adopte ») : `pin_axis=1` (axe fixe) adopté dans la
plantule de banc ; suite, les brins posés jeunes.

### Brins posés jeunes, sur l'axe fixe (2026-12-11)

Plantule de banc avec l'axe fixe, carte, pas 24000, quatre graines ; planches
`sorties/films/planche_brins_jeunes_vaisseaux.png` et `planche_brins_jeunes_jeunesse.png`, GIF
`brins_jeunes_graine2.gif`. Critère : celui des vaisseaux en brins (alignement 0,75 au moins,
tranche la plus large 0,25 au plus, brins qui joignent).

| Essai | Vaisseaux de la tige | Racine | Pointe |
|---|---|---|---|
| axe fixe (adopté) | aucun | brins fins | 0,17 à 0,20 de l'auxine |
| 1 : `vein_young=1` | aucun | toute vaisseau (médiane 1,00) | 0,18 à 0,20 |
| 2 : plus `vein_steep=4` | 1 % de la tranche la plus large | toute vaisseau | 0,12 à 0,15 ; flancs en bosse sur deux graines, à l'image |

Mesure : même dans la pointe jeune, aucune cellule ne voit un flux fort (part des flux forts 0,00
de la pointe au collet) et la pointe ne tient presque pas d'auxine (0,00 à 0,01 par volume) ni
aucune ébauche d'organe (`organ` 0,00). Un flux égal ne se creuse en canal que s'il part d'un
point : dans le réel, les brins naissent sous les ébauches de feuilles, où l'auxine converge
(Reinhardt et al. 2003 ; Scarpella et al. 2006), et le brin rejoint celui d'en dessous. La
plantule de banc n'a plus de foyer latéral depuis l'adoption des vaisseaux (constaté à l'image le
2026-12-11, non mesuré). Troisième essai non utilisé : baisser `vein_half` ne fait pas de brin
dans un flux égal. Aucun essai adopté ; `vein_young` et `vein_steep` restent éteints. Cause
désignée : la pointe ne fait pas d'ébauches ; choix présenté à Mickaël.

### L'auxine négative après une division, corrigée (2026-12-11)

Décision de Mickaël (« vas-y, corrige le défaut »). Cause (mesurée le 2026-12-11 par
`first_nan`, voir « Vaisseaux en brins ») : une cellule partageait ce qu'elle tient entre ses
voisines d'après les voisines du pas d'avant (`shape[OUTFLOW]`) ; une division lui en apportait
une neuve, elle envoyait plus qu'elle ne tenait, devenait négative, puis sa forme cassait.

Correction : le moteur compte d'abord, à chaque pas, combien les pompes de chaque cellule font
face à ses voisines du moment (`rules::facing`, `rules::pumps_toward` ; juge, plante immobile et
carte, passe `facing.wgsl` avant la passe des pas), puis les cellules échangent. Test
`a_cell_that_meets_new_neighbours_sends_no_more_auxin_than_it_holds` : sans la passe, la cellule
finit à −2,8 ; avec, à zéro (plus ce qu'elle fabrique).

Défaut ancien de la carte révélé en chemin : deux cellules exactement à la limite du contact
pouvaient se voir l'une l'autre différemment, la portée de chacune étant arrondie d'un bit de
façon différente selon l'endroit du shader qui la calcule ; l'une prenait de l'auxine que l'autre
n'envoyait jamais (essai de conservation, pas 971 : +0,27 d'auxine, dérive 1,4e-4). Désormais la
portée et l'encombrement d'une paire sont calculés au même endroit du code des deux côtés, dans
l'ordre des indices (`pair_reach`, `pair_bound`, dans les pas, la sève et la passe neuve) ; la
carte suit ensuite le juge rejoué pas à pas sur 975 pas sans écart.

Vérifié (carte, pas 24000) : les deux graines qui cassaient (ancien génome avec `vein_young=1`,
graine 1 ; axe doux, graine 4) ne cassent plus, aucune cellule négative ; plantule de banc
inchangée aux chiffres et à l'image (`sorties/films/planche_garde_auxine.png`,
`garde_graine2.gif`).

### Pourquoi la pointe ne fait plus d'ébauches (2026-12-12)

Décision de Mickaël (« go »). Sonde `sources`, ligne neuve « shoot skin » : peau de la pointe
(identité de peau au-dessus de 0,5, huit rayons sous le sommet), auxine par volume (médiane, 9e
décile, maximum), ce que la cellule entendrait d'un appel d'organe (`ck_heard` × `answering`),
cellules de peau jeunes sous le sommet, `bud` maximal.

Mesure le long des adoptions (carte, graine 2, pas 24000) :

| Plantule | Auxine de la peau, 9e décile / max | Peau jeune sous le sommet |
|---|---|---|
| sans vaisseaux | 0,94 / 3,1 | 721 |
| avec vaisseaux | 0,53 / 1,6 | 159 |
| avec la sève en tours | 0,53 / 3,2 | 168 |
| avec le cytoplasme | 0,58 / 1,6 | 188 |
| avec l'axe (actuelle) | 0,06 / 0,26 | 258 |

Lecture. La plantule de banc n'a jamais fait d'ébauche : la règle des organes (`bud_rate`) n'a
jamais été adoptée (« attend qu'un organe sorte », voir plus haut). Les foyers de flanc vus avant
étaient des taches gardées jeunes par des pics d'auxine dans la peau ; ces pics ont fondu, avec
les vaisseaux puis surtout avec l'axe, l'intérieur de la tige emportant toute l'auxine vers la
racine. Dans le réel la peau pompe dans l'autre sens que l'intérieur : vers le sommet dans la tige
(PIN1 de la couche externe, Reinhardt et al. 2003), vers la tige dans la racine (PIN2, Müller et
al. 1998 ; Blilou et al. 2005) ; c'est elle qui ramène l'auxine à la pointe. Ici la peau n'a
aucune direction rapportée à son axe.

Règle neuve : `skin_axis` (juge et carte, éteinte) : les pompes d'une cellule de peau sont tirées
vers le bout tige de son axe, autant que la cellule est peau (`rules::polarise`, même terme que
`pin_axis`, de signe opposé). Test dans
`the_pumps_of_an_inner_cell_turn_to_the_root_end_of_its_axis_and_the_axis_follows_slowly`, carte
contre juge. Critère fixé avant : pics d'auxine de la peau revenus (maximum au-dessus de
`bud_half` = 2), foyers jeunes de flanc revenus, flux de la tige vers le bas au moins 0,5,
pointe et racine vivantes.

| Essai (plantule de banc, quatre graines) | Auxine de la peau, max | Peau jeune sous le sommet | Flux de la tige vers le bas | Hauteur |
|---|---|---|---|---|
| actuel | 0,13 à 0,28 | 246 à 271 | 0,98 | 121 à 124 |
| 1 : `skin_axis=1` | 9 à 28 | 142 à 209 | 0,86 à 0,87 | 115 à 118, racine plus courte et large, à l'image |
| 2 : `skin_axis=0.3` | 2,8 à 9 | 163 à 218 | 0,91 à 0,94 | 121 à 122 |
| 3 : `skin_axis=0.3 bud_rate=0.01` | 2,2 à 14 | 171 à 235 | 0,92 à 0,93 | 121 à 123 ; `bud` au plus 0,05 à 0,32 |

Planches `sorties/films/planche_peau_auxine.png`, `planche_peau_jeunesse.png`, GIF
`peau_graine2.gif`. La peau ramène bien l'auxine à la pointe (pics 10 à 100 fois plus hauts),
mais aucun foyer jeune ne revient sur les flancs et aucune ébauche ne sort : à l'image la
jeunesse reste au sommet seul. Aucun essai adopté ; `skin_axis` reste, éteint (bloqué, pas
réfuté). Cause restante : ce qui fait d'un pic d'auxine de la peau un organe (la règle `bud`,
jamais adoptée) ; choix présenté à Mickaël.

### Ce qui manque aux pics de la peau pour faire un organe (2026-12-12)

Suite décidée par Mickaël (« tu peux faire la suite »). Sonde `sources`, tableau neuf « richest
skin » : les huit cellules de peau de la pointe les plus riches en auxine, avec chacun des
facteurs de la cible de `bud` dans `finish` (peau × jeunesse × dose en interrupteur × entendu ×
`answering`). Génome de l'essai 3 ci-dessus (`skin_axis=0.3 bud_rate=0.01`), graines 1 et 2,
pas 24000.

- Les pics sont au sommet même (0 à 7 unités sous la cellule la plus haute), presque tous d'une
  cellule ; un seul dépasse nettement `bud_half` (13,7 sur la graine 1, 2,9 sur la graine 2).
- Leur peau et leur jeunesse sont pleines (0,8 à 1), la cytokinine y est entendue (0,5 à 0,8),
  mais le relais y retient la réponse (`answering` 0,24 à 0,48) : c'est le centre de la pointe,
  où le relais vit et où, comme dans le réel, aucun organe ne naît (Reinhardt et al. 2003). La
  cible de `bud` y plafonne à 0,3, et `bud` l'atteint (0,32).
- Sur les flancs, où le relais laisserait répondre, la peau reste pauvre (médiane 0,1).

Cause désignée : la peau ramène l'auxine au sommet, au centre muet, au lieu de la rassembler en
pics sur l'anneau autour, là où le relais laisse répondre. C'est le chantier des taches de la
pointe (« Banc de surface de la pointe », `docs/Banc de surface.md`) : rien n'est essayé ici ;
choix présenté à Mickaël.

### Pics sur l'anneau de la pointe : la peau garde ses pompes dans son plan (2026-12-13)

Décision de Mickaël (« oui, ouvre-le ») : lot « pics sur l'anneau de la pointe », au banc de
surface puis sur la plante.

1. Banc de surface (`surface_bench`, dôme 6 sur 4, 6000 pas, graines 1 et 2). Les cellules du
   banc ont désormais un axe, bout racine vers le bas (`checks::skin_dome`), sans effet tant que
   `pin_axis` et `skin_axis` sont éteints.

   | Réglage | Plages | Profondeur sous le sommet | Critère du palier 1 |
   |---|---|---|---|
   | référence | 9 à 10 | 2 à 16 | non |
   | `pin_steep=10` | 7 à 9 | 1 à 16 | oui, deux graines sur deux |
   | `pin_steep=10 skin_axis=0.3` | 1 à 2 | 0,5 (une seule grande plage) | non |
   | `pin_steep=10 skin_axis=1` | 1 à 2 | 0,4 | non |
   | `skin_axis=0.3` | 1 | 0,8 à 1 | non |

   Une peau tirée vers le sommet, même douce, ramasse toute l'auxine en une plage au sommet :
   c'est ce que la plante montrait au lot précédent. `skin_axis` est réfutée comme cause des
   pics de l'anneau. Dans le réel, la direction des pompes de la peau d'une pointe de tige naît du
   motif lui-même (Reinhardt et al. 2003, Heisler et al. 2005) ; une direction fixe vers le sommet
   ne vaut que pour la peau de la racine (PIN2). La règle reste, éteinte : elle servira à la peau
   de la racine.

2. Pourquoi la peau de la plante reste pauvre. Sonde `sources`, ligne neuve « skin pumps of the
   tip » : part des pompes de la peau tournée vers le tissu (vers le centre des cellules
   voisines), part couchée le long de la peau. Plantule de banc, graine 2 : 0,41 vers le dedans,
   0,65 le long. La peau verse son auxine dans l'intérieur, que l'axe emporte vers la racine. Dans
   le réel, les pompes de la peau d'une pointe sont sur ses parois de côté et déplacent l'auxine
   dans la peau, pas vers la couche du dessous (Reinhardt et al. 2003).

   Règle neuve : `skin_flat` (juge et carte, éteinte) : la cellule de peau retire de la cible de
   ses pompes la part qui pointe vers le dedans (à l'opposé de `around`), autant qu'elle est peau.
   Test dans `the_pumps_of_an_inner_cell_turn_to_the_root_end_of_its_axis_and_the_axis_follows_slowly` ;
   carte contre juge 28 sur 28, et une erreur glissée exprès dans le shader fait échouer
   `the_bench_seedling_lives_like_on_the_judge`.

Critère fixé avant : pics de la peau sur les flancs (sous le sommet) au-dessus de `bud_half` = 2,
foyers jeunes de flanc revenus, flux de la tige vers le bas au moins 0,5, pointe vivante.
Plantule de banc, carte, quatre graines, pas 24000 :

| Essai | Pompes de la peau vers le dedans | Auxine de la peau, médiane / max | Profondeur des plus riches | Peau jeune sous le sommet | Flux de la tige vers le bas | Hauteur |
|---|---|---|---|---|---|---|
| actuel | 0,41 | 0,02 / 0,13 à 0,28 | au sommet | 246 à 271 | 0,98 | 121 à 124 |
| 1 : `skin_takes=2` (reprise AUX1) | 0,45 | 0,02 / 0,30 à 0,42 | 1 à 8 | 194 à 263 | 0,98 | 122 à 123 |
| 2 : `skin_flat=1` | 0,03 à 0,05 | 0,04 / 0,37 à 1,7 | 4 à 8 | 209 à 253 | 0,96 à 0,98 | 120 à 123 |
| 3 : `skin_flat=1 skin_takes=2` | 0,01 à 0,06 | 0,04 / 1,0 à 2,2 | 4,5 à 7,5 | 202 à 255 | 0,97 | 123 à 124 |

Aucune cellule cassée. Planches `sorties/films/planche_anneau_auxine.png`,
`planche_anneau_jeunesse.png`, GIF `anneau_graine2.gif`.

Lecture. La cause est juste : la peau garde ses pompes dans son plan, son auxine double, et ses
pics se placent sur l'anneau, 4 à 8 sous le sommet, là où le relais laisse répondre, sans rien
coûter à la tige ni à la racine. Mais ils restent sous le seuil des organes (une graine sur quatre
au-dessus de 2, à l'essai 3), et aucun foyer jeune ne revient. Le peu d'auxine de la peau (médiane
0,04) tient à ce qu'elle a peu de voisines de peau (2,5, blocage du 2026-12-09) et à ce que les
pompes qui rassemblent (`pin_steep`, vert au banc) ne sont pas sur la carte. Aucun essai adopté ;
`skin_flat` reste, éteint ; adoption soumise à Mickaël.

### Pompes raides sur la carte : les pics de l'anneau passent le seuil (2026-12-13)

Décision de Mickaël (« oui, A1 ») : `skin_flat=1 skin_takes=2` entrent dans la plantule de banc,
et `pin_steep` (pompes qui suivent la voisine la plus riche de façon exponentielle, vert au banc
de surface) est porté sur la carte. Recopié dans `step.wgsl`, retiré de la liste des règles
réservées au juge ; `the_bench_seedling_lives_like_on_the_judge` l'allume (`pin_steep=3`), et une
erreur glissée exprès dans le shader la fait échouer.

Critère, le même qu'au lot précédent : pics de la peau sur les flancs au-dessus de `bud_half` = 2,
foyers jeunes de flanc revenus, flux de la tige vers le bas au moins 0,5, pointe vivante.
Plantule de banc (avec `skin_flat` et `skin_takes`), carte, pas 24000 :

| Essai | Auxine de la peau, médiane / 9e décile / max | Pompes de la peau vers le dedans | Flux de la tige vers le bas | Peau jeune sous le sommet | `bud` max |
|---|---|---|---|---|---|
| plantule adoptée | 0,04 / 0,10 à 0,14 / 1,0 à 2,2 | 0,01 à 0,06 | 0,97 | 202 à 255 | (règle éteinte) |
| 1 : `pin_steep=10` (graines 1 et 2, lot interrompu) | 0,03 / 0,09 / 0,7 à 1,1 | 0,22 | 0,98 | 225 à 230 | (éteinte) |
| 2 : `pin_steep=100` | 0,07 à 0,09 / 0,40 à 0,54 / 1,5 à 18 | -0,11 | 0,82 à 0,85 | 181 à 211 | (éteinte) |
| 3 : `pin_steep=100 bud_rate=0.01` | 0,07 à 0,10 / 0,43 à 0,52 / 2,0 à 10,7 | | 0,85 à 0,86 | 195 à 219 | 0,17 à 0,40 |

Aucune cellule cassée, hauteur 121 à 124 partout. Planches `sorties/films/planche_raide_auxine.png`,
`planche_raide_jeunesse.png`, GIF `raide_graine4.gif`.

Lecture.
- À 10, la valeur verte au banc, la règle ne fait rien de bon : elle lit l'écart d'auxine en
  valeur absolue, et la peau de la plante tient dix fois moins d'auxine que le banc (0,03 contre
  0,35) ; l'exposant y reste sous 1, la règle ne rassemble pas, elle ne mord que sur le dedans.
  À 100, la raideur rendue à la peau rassemble l'auxine en pics : le 9e décile quadruple, et à
  l'essai 3 les quatre graines ont un pic au-dessus de 2 sur les flancs (2 à 8 sous le sommet).
  Le prix : la règle vaut pour toutes les cellules, et le dedans de la tige suit un peu moins
  son axe (0,85 contre 0,97). La sensibilité au niveau absolu d'auxine est une faiblesse connue
  de cette forme (Smith et al. 2006 la règlent sur leur échelle) ; elle n'est pas corrigée ici.
- Les ébauches s'allument pour la première fois (`bud` 0,17 à 0,40), mais plafonnent : au pic le
  plus fort (10,7, graine 4), la dose est pleine (1,00), la peau et la jeunesse aussi, mais la
  cytokinine n'y est entendue qu'à 0,63 et le relais n'y laisse répondre qu'à 0,54 ; la cible de
  `bud` est leur produit (0,32 environ).
- À l'image (planche de jeunesse), l'essai 3 fait pourtant les premières ébauches visibles de la
  plantule : des bosses jeunes sortent des flancs sur les quatre graines, surtout bas sur la
  tige, près du sol, et quelques-unes près du sommet (graines 2 et 3). L'essai 2 (sans la règle
  des organes) en montre une sur la graine 4. La sonde ne les voyait pas : son compte de peau
  jeune sous le sommet est dominé par la frange du sommet ; une mesure des ébauches (bosses
  jeunes détachées du sommet, leur hauteur) manque.
- Critère : pics au-dessus du seuil, oui (essai 3, quatre graines sur quatre) ; foyers jeunes
  sur les flancs, oui à l'image, mais surtout loin de la pointe, là où une feuille ne naît pas ;
  flux de la tige, oui ; pointe vivante, oui. Aucun essai adopté ; `pin_steep` reste éteint
  par défaut, sur le juge et la carte. Cause suivante désignée par la mesure : ce qui retient la
  réponse d'une cellule de pic (cytokinine entendue, relais). Choix présenté à Mickaël.

### Ombre propre : ce qui tient le flanc jeune, mesuré (2026-12-13, branche `ombre-propre`)

Décision de Mickaël (A1) : trouver la vraie cause qui empêche un flanc éclairé et nourri de
proliférer, en mesurant les pistes (auxine de la pointe qui descend, perte de compétence des
cellules mûres, cytokinine de la peau jeune) plutôt qu'en les supposant.

Sonde ajoutée : `flank` (geno_gpu), qui sépare à chaque relevé le sommet (4 rayons de division
sous la cellule la plus haute), la peau du flanc et l'intérieur du flanc, et donne pour chacun :
part jeune, jeunesse, identité de méristème, lumière reçue, les quatre termes qui appellent une
cellule jeune (auxine, relais, sucre, organe), la cytokinine tenue, sa lecture (ce qui appelle le
relais) et la part de la cytokinine de la plante faite là. `seed_relay=` part d'un embryon qui
porte déjà sa pointe.

    cargo run --release -p geno_gpu --example flank -- 8000 8 <plantule de banc> [paramètre=valeur]

Avant (plantule de banc, carte, sonde `report`, pas 8000) : 16 384 cellules, carte pleine ; dès
le pas 4000, les 1749 cellules à l'air forment un seul foyer jeune ; au pas 8000, 7990.

Sonde `flank`, plantule de banc, pas 8000 (relais et auxine comme part de leur demi-dose) :

| Essai | Intérieur du flanc : jeunes / identité / lumière | Relais | Auxine | Sucre | Lecture de la cytokinine | Cellules |
|---|---|---|---|---|---|---|
| plantule | 0,54 / 0,66 / 0,02 | 0,46 | 0,02 | 0,04 | 0,30 | 16 384 |
| `ck_skin=1` | 0,41 / 0,60 / 0,01 | 0,34 | 0,02 | 0,04 | 0,15 | 16 384 |
| `ck_light=0.03` | 0,56 / 0,93 / 0,03 | 0,39 | 0,01 | 0,14 | 0,01 | 7 563 |
| `tor_relay=0` | 0,44 / 0,57 / 0,01 | 0,38 | 0,02 | 0,03 | 0,25 | 16 384 |
| `tor_relay=0 ck_light=0.03` ou `ck_skin=1` | la graine ne germe pas (5 cellules) | | | | | 5 |
| `tor_relay=0 ck_skin=1 seed_relay=10` ou `40` | 0,38 / 0,50 / 0,01 | 0,28 | 0,01 | 0,05 | 0,14 | 12 333 à 12 579 |

Lecture.
- La jeunesse du flanc est tenue par le relais, partout, jusqu'au cœur qui ne reçoit que 2 % de
  la lumière. L'auxine n'y est pour rien (0,01 à 0,06) : la piste de l'auxine de la pointe qui
  descend ne peut pas agir, il n'y en a presque pas dans le flanc. La perte de compétence ne
  commence jamais : les cellules du flanc ne mûrissent pas, le relais les en empêche, et la
  compétence à faire le relais est la jeunesse (`relay_young`) : une boucle fermée.
- Le relais a deux entrées, toutes deux sans lieu : la cytokinine, faite par toute cellule
  éclairée (le flanc en fait 60 %, le sommet 10 à 30 %), et le sucre par TOR, présent partout.
  Couper l'une laisse l'autre tenir le flanc ; couper les deux empêche la graine de germer, et
  un embryon qui porte sa pointe refait le dôme dès que la peau jeune du flanc fait la
  cytokinine (62 % de toute celle de la plante).
- À l'image (`sorties/films/planche_ombre_avant.png`, GIF `ombre_jeunesse.gif`) : une calotte
  jeune de 8 à 10 cellules d'épaisseur sur toute la surface éclairée, le relais dessous partout,
  seul le cœur ombré mûrit. C'est le schéma de Gruel et al. 2016 (cytokinine venue de la peau,
  relais à profondeur fixe sous elle), mais sous toute la surface au lieu du seul sommet :
  l'ancienne ombre tenait le rôle du repère, comme le notait `docs/Modèles scientifiques de
  plantes.md` (« l'ombre celui du repère de profondeur »).

Cause désignée : rien, dans le modèle, ne distingue la peau du sommet de celle du flanc ; le
relais s'entretient dans toute cellule jeune qui reçoit un peu de cytokinine ou de sucre. Dans le
réel, le flanc de la pointe quitte le méristème en devenant organe (une cellule d'ébauche éteint
les gènes du méristème, AS1 et AS2 sur KNOX, Byrne et al. 2000) et le relais ne se fait que dans
le centre organisateur. Les ébauches sont en chantier sur `main` (7 commits que cette branche n'a
pas, conflits dans les shaders). Aucune règle ajoutée : choix présenté à Mickaël.

Décision de Mickaël (2026-12-13, A1) : fusionner `main` dans la branche, puis qu'une cellule
d'ébauche éteigne son identité de méristème.

Fusion faite (2026-12-13) : `main` dans `ombre-propre` (ébauches, axe de cellule, pompes de la
peau). Le bloc de paramètres met les cinq champs de `main` après `made_cytoplasm`, puis le ciel ;
le tampon des faces passe en liaison 17, le pas lie 17 tampons. Carte contre juge 29/29.

Plantule de banc de `main` (la précédente plus `made_cytoplasm=1 pin_axis=1 skin_flat=1
skin_takes=2`), sous le ciel, carte, pas 8000 (sondes `flank` et `report`) :

| Essai | Cellules | Intérieur du flanc : jeunes / identité | Relais du flanc | Organe, peau du flanc | Pics de peau au-dessus de `bud_half` (2) |
|---|---|---|---|---|---|
| plantule de `main` | 16 384 | 0,53 / 0,65 | 0,46 à 0,70 | 0,00 | |
| avec `pin_steep=100 bud_rate=0.01` (l'essai 3 du lot des pompes raides) | 16 384 | 0,53 / 0,64 | 0,46 à 0,70 | 0,00 à 0,01 | aucun (peau 0,19 en moyenne, plus forts 1,4 à 1,6) |

Lecture : sous l'ancienne ombre, ces réglages faisaient des pics au-dessus du seuil sur quatre
graines ; sous le ciel, l'auxine de la peau se dilue sur une surface jeune bien plus grande, et
le relais, présent sur tout le flanc, retient la réponse à l'auxine (`answering`). L'ébauche est
en aval de la cause : elle ne peut pas vider le flanc tant que le relais le couvre. La règle
choisie (une cellule d'ébauche éteint son identité de méristème) n'est pas codée : sans ébauche,
son effet serait nul et ne se mesurerait pas. Noté en route : dans le modèle, l'ébauche appelle
l'identité de méristème (`fate::identity` lit `bud`), l'inverse du réel. Cause en amont, toujours
désignée : rien ne place le relais. Choix présenté à Mickaël.

Décision de Mickaël (2026-12-13, A1) : donner un lieu au relais par un repère venu de la peau
(Gruel et al. 2016) : la peau fait un répresseur à courte portée, la cytokinine vient de la peau
jeune (`ck_skin=1`), le relais ne se fait qu'à distance de la peau.

Règle neuve (`skin_represses`, `repress_diffusion` 0,05, `repress_decay` 0,1, `repress_half` 1 ;
juge et carte, éteinte) : un état neuf par cellule, `Cell::repressor` (case `c.z` de `Life` sur la
carte), fait par chaque cellule selon son identité de peau, partagé avec les voisines comme une
hormone, coupé en deux à la division ; une cellule qui en tient `repress_half` fait moitié moins
de relais. Test `the_skin_makes_a_repressor_that_halves_the_relay_at_repress_half` ; carte contre
juge `the_skin_represses_the_relay_like_on_the_judge`, qui échoue avec une erreur de 1 % glissée
dans le shader. La comparaison mesure désormais aussi l'écart cellule par cellule des hormones
(`Gap::hormone` ; jusque-là seule leur masse totale l'était). Noté en route : un relais semé
autour du seuil de son interrupteur raide fait dériver l'adaptateur logiciel de 2e-3 (arrondi
amplifié), pas au-dessus.

Critère fixé avant : au pas 8000, une tige et pas un dôme (carte non pleine, intérieur du flanc
à moins de 0,2 de cellules jeunes, relais sous le sommet seulement). Plantule de banc de `main`
plus `ck_skin=1`, carte, sonde `flank` :

| Essai | Cellules (à l'air) | Hauteur | Peau du flanc jeune | Intérieur du flanc jeune | Relais de l'intérieur | Lecture de la cytokinine / sucre (intérieur) |
|---|---|---|---|---|---|---|
| avant (sans `ck_skin`) | 16 384 (14 214) | 37 | 0,83 | 0,53 | 0,46 | 0,30 / 0,04 |
| 1 : `skin_represses=1` | 1 653 (141) | 8 | 0,00 | 0,20 | 0,19 | 0,01 / 0,15 |
| 2 : idem, `repress_decay=0.02` (portée longue) | 9, ne germe pas | | | | | |
| 3 : idem, `repress_decay=0.5` (la peau seule) | 9 196 (7 645) | 35 | 0,36 | 0,46 | 0,37 | 0,11 / 0,10 |

Lecture.
- Essai 1 : la pointe est petite (rayon de trois cellules environ) et le répresseur la couvre
  toute ; plus de relais nulle part, la pointe mûrit en entier dès le pas 4000. Chez Gruel, la
  bande du relais demande une pointe plus large que la portée du répresseur : une pointe de
  plantule ne l'est pas.
- Essai 3 : à l'image (`sorties/films/planche_repere_peau.png`, GIF `repere_peau_jeunesse.gif`),
  au pas 4000, le relais se rassemble au sommet en un foyer, pour la première fois sous le ciel
  (peau du flanc jeune 0,16) ; ensuite il s'élargit, et au pas 8000 la plante, plus haute que
  large, porte encore une calotte jeune. La cytokinine n'y appelle presque plus le relais (0,11) :
  c'est le sucre, par TOR (`tor_relay=1`), qui l'entretient au cœur du flanc (0,10).
- Critère non atteint ; rien d'adopté, `skin_represses` reste éteint, sur le juge et la carte.
  Cause suivante désignée par la mesure : le sucre appelle le relais seul, partout où il y en a
  (`sugar::calls`, `tor_relay=1`). Pfeiffer et al. 2016 lisent le sucre comme une énergie qui
  converge avec la lumière sur TOR, pas comme un appel à lui seul ; le couper empêche aujourd'hui
  la graine de germer (rien n'allume le relais sous terre), ce qui renvoie à l'embryon qui porte
  déjà sa pointe (`seed_relay`). Choix présenté à Mickaël.

Vérification complète (2026-12-13) : rouge, sept tests longs d'émergence (`emergence.rs` : la
tige qui sort du sommet éclairé, la pointe qui tient sa taille, la graine couchée…). Les mêmes
sept échouent au commit qui a apporté le ciel (76276f1), avant ce lot : ils mesurent la tige que
faisait l'ancienne ombre, et la branche ne se fusionne pas tant qu'ils ne repassent pas.

### Le sucre en porte du relais : la pointe meurt de faim (2026-12-13, branche `ombre-propre`)

Décision de Mickaël (A1) : que le sucre converge avec la cytokinine sur TOR au lieu d'appeler le
relais seul (Pfeiffer et al. 2016 : la lumière, par la cytokinine, et le sucre, comme énergie,
convergent sur TOR, et WUS demande les deux), avec un embryon qui porte déjà sa pointe.

Règle neuve (`tor_gates`, juge et carte, éteinte) : ce qui appelle le relais est multiplié par le
remplissage de TOR (`sugar::calls`). Test `gated_by_sugar_the_relay_needs_both_cytokinin_and_sugar` ;
carte contre juge : une cinquième plantule dans `the_bench_seedling_lives_like_on_the_judge`, qui
échoue avec une erreur glissée dans le shader. Bloc de paramètres : 172 champs.

Même critère qu'au lot précédent. Base : plantule de banc de `main`, `ck_skin=1 tor_relay=0
tor_gates=1 seed_relay=10`, carte, sonde `flank` :

| Essai | Cellules au pas 8000 | Ce qui se passe |
|---|---|---|
| 1 : la base | 191 (62 à l'air, hauteur 6) | la pousse sort (27 cellules au pas 2000), puis toute la pointe mûrit avant le pas 3000 |
| 2 : avec le repère de peau (`skin_represses=1 repress_decay=0.5`) | 7, ne germe pas | |

Pas à pas (essai 1, sommet) : TOR rempli à 0,69 au pas 1000, 0,48 au pas 2000, 0,18 au pas
2500, puis 0 ; le relais suit (0,26 à 0,35, puis 0,11, puis 0) et la pointe mûrit en entier.
Elle vit de la réserve de la graine, puis rien ne la nourrit : à ce moment, toutes ses cellules
sont jeunes et en font peu (`plastid_young`), et aucun tissu mûr éclairé ne lui en envoie.

Lecture : la porte du sucre retire bien au flanc l'appel qui l'entretenait, mais elle le retire
aussi à la pointe, qui n'a plus de quoi vivre. Le troisième essai n'est pas utilisé : la cause
suivante est désignée. Dans le réel, la plantule se nourrit, entre la réserve et ses premières
feuilles, de ses cotylédons, organes de l'embryon déjà formés, verts et mûrs, qui exportent leur
sucre vers la pointe par le phloème. Le modèle n'a pas d'organe source à la germination (`Choix
du projet`, sous-pas de la sève : « la plante entière manque de sucre »). Rien d'adopté ;
`tor_gates` reste éteint. Choix présenté à Mickaël.

### Les ébauches : nées au bord de la pointe, elles deviennent des pointes (2026-12-13)

Décision de Mickaël (A1) : mesurer les ébauches, puis chercher pourquoi elles naissent loin de la
pointe. Génome : plantule de banc plus `pin_steep=100 bud_rate=0.01` (essai 3 du lot précédent).

Mesure neuve : `checks::outgrowths` (groupes de cellules jeunes qui se touchent, au-dessus du sol,
hors du groupe qui tient la cellule la plus haute), avec son test
`outgrowths_are_the_young_groups_apart_from_the_tip` ; le regroupement de `patches` en sort
(`checks::touching_groups`), sans changer `patches`. Sonde `sources`, tableau « outgrowths » : taille,
hauteur, profondeur sous le sommet, auxine, `bud`, identité de méristème, peau, jeunesse, relais,
sucre ; et la même lecture sur la peau mûre de la tige.

Trouvé d'abord : la capacité de la carte change la plante. Même graine, même génome, pas 24000 :
18 688 cellules avec la capacité de la sonde (32 768), 22 542 avec celle de la vue (131 072),
loin du plafond dans les deux cas. C'est l'écart déjà noté entre planche et bilan (« Limite vue au
film ») : l'ordre des sommes change avec la capacité, et un tissu qui se divise est chaotique. Les
grosses bosses des films n'existaient pas dans les relevés à 32 768. Les mesures de ce lot sont
faites à 131 072, comme les films.

Graine 4, capacité 131 072 :

| Pas | Bosses | Les plus grosses (cellules, hauteur, sous le sommet) | Auxine | `bud` | Méristème | Relais | Jeunesse |
|---|---|---|---|---|---|---|---|
| 12000 | 1 | 2, à 43, 11,6 sous le sommet | 3,5 | 0,19 | 0,99 | 1,5 | 0,82 |
| 16000 | 4 | 1 à 4, de 9 à 78 sous le sommet | 2 à 15 | 0,05 à 0,20 | 0,97 à 0,99 | 0,2 à 1,0 | 0,53 à 0,83 |
| 24000 | 10 | 71 à 36 de haut (87 sous le sommet), 61 à 10 (113 sous) | 0,08 à 0,16 | 0,00 | 0,98 | 2,8 | 0,65 |

Peau mûre de la tige au pas 24000, pour comparer : méristème 0,01, relais 0,003, jeunesse 0.

Lecture.
- Les ébauches naissent au bon endroit : sur un pic d'auxine de la peau, 10 à 20 sous le sommet,
  là où le relais laisse répondre. Puis la tige s'allonge et les laisse en arrière : les bosses
  basses des planches sont d'anciennes ébauches, pas des naissances loin de la pointe. C'est aussi
  ce que fait une vraie tige, qui porte ses organes le long d'elle.
- Une fois laissées, elles perdent leur auxine et leur `bud`, mais restent jeunes : elles gardent
  l'identité de méristème (0,98) et font leur propre relais, plus que le sommet. Chacune devient
  une petite pointe de tige, avec sa calotte jeune (GIF `sorties/films/ebauches_graine4.gif`) :
  une branche, pas une feuille.
- Cause désignée : dans le réel, l'ébauche d'une feuille perd l'identité de méristème (les gènes
  KNOX, dont STM, s'éteignent là où l'auxine fait son pic, Heisler et al. 2005, Hay et al. 2006) ;
  ici rien ne l'éteint. Choisir entre feuille (l'ébauche quitte le méristème) et branche (ce qui
  se passe) touche au comportement visible : soumis à Mickaël, aucun essai fait.

### Des feuilles : l'ébauche quitte le méristème (2026-12-13)

Décision de Mickaël (A1, « des feuilles ») : l'ébauche doit devenir un organe qui finit, pas une
pointe. Ce qui en faisait une branche : `bud` appelait l'identité de méristème, et la jeunesse
d'une cellule ne venait qu'à travers cette identité.

Règle neuve : `bud_leaves` (juge et carte, éteinte). Une cellule qui répond en organe éteint son
identité de méristème : la cible de `fate::identity` est multipliée par `1 - bud_leaves × bud`
(dans le réel, MONOPTEROS allume les gènes de l'organe, et AS1 et AS2 font taire KNOX : Byrne et
al. 2000, Hay et al. 2006, Heisler et al. 2005). Sa jeunesse vient alors de `bud` lui-même et non
plus de l'identité (AINTEGUMENTA et PLETHORA font proliférer l'ébauche sans en faire un
méristème). Test `a_new_organ_leaves_the_meristem_but_stays_young_as_far_as_bud_leaves_says` (et
`identity_holds_under_weak_signals_and_falls_for_good_without_them` pour l'extinction) ; sur la
carte, le bloc des paramètres passe à 116 nombres ;
`the_bench_seedling_lives_like_on_the_judge` l'allume (`bud_leaves=2`, `bud` varié au départ),
et chacune des deux lignes portées, faussée exprès, la fait échouer.

Critère fixé avant : au moins une bosse jeune à moins de 30 sous le sommet dont l'identité tombe
sous 0,5 (feuille) ; aucune bosse jeune à plus de 30 (les anciennes ont mûri) ; pointe vivante,
flux de la tige vers le bas. Plantule de banc plus `pin_steep=100 bud_rate=0.01`, capacité des
films (131 072), pas 24000, quatre graines :

| Essai | Cellules | Bosses près de la pointe | Bosses loin (cellules en tout) | Identité de la peau mûre de la tige | `bud` max | Flux de la tige vers le bas |
|---|---|---|---|---|---|---|
| base | 19 674 à 24 582 | 1 à 4 cellules, méristème 0,97 à 0,99 | 27 à 167 | 0,03 à 0,05 | 0,25 à 0,33 | 0,84 à 0,86 |
| 1 : `bud_leaves=1` | 16 757 à 20 937 | 0 à 2 cellules, méristème 0,83 | 0 à 1 | 0,00 | 0,08 à 0,20 | 0,83 à 0,86 |
| 2 : `bud_leaves=3` | 18 601 à 20 807 | 0 à 1 cellule, méristème 0,75 à 0,85 | 0 à 5 | 0,00 | 0,14 à 0,25 | 0,85 à 0,88 |
| 3 : `bud_leaves=10` | 16 022 à 18 816 | 0 à 2 cellules | 0 | 0,00 | 0,08 à 0,09 | 0,83 à 0,88 |

Aucune cellule cassée ; hauteur 120 à 124 ; jeunesse du sommet 0,76 à 0,82. Planches
`sorties/films/planche_feuille_auxine.png`, `planche_feuille_jeunesse.png`, GIF
`feuille_graine4.gif`.

Lecture. La règle fait ce qu'elle dit : les ébauches ne deviennent plus des pointes, il ne reste
rien de jeune loin derrière, et la tige perd son reste d'identité de méristème. Mais aucune
feuille ne pousse : les ébauches restent à une ou deux cellules et s'éteignent. Leur `bud` ne
monte qu'à 0,1 à 0,25 : seul, il ne tient pas la cellule jeune (il faut plus de 0,5), et c'était
l'identité de méristème qui faisait grandir les branches. Le plafond de `bud` est celui mesuré au
lot des pompes raides : au pic, la cytokinine n'est entendue qu'à 0,6 et le relais laisse
répondre à 0,5. Critère : pas de branche, oui ; feuilles, non. Aucun essai adopté ;
`bud_leaves` reste, éteint. Cause suivante désignée : ce qui plafonne la réponse d'une cellule
de pic (cytokinine entendue, relais). Choix présenté à Mickaël.

### L'embryon posé (2026-12-13)

Décision de Mickaël : la graine porte un embryon déjà organisé (`docs/Embryon de la graine.md`,
plan `docs/Plan de l'embryon.md`). Lot 1 fait : l'embryon posé, sans règle neuve de croissance.

Ce qui existe :
- `geno_sim::embryo::lay` et `Cells::start` : radicule, hypocotyle, deux cotylédons qui portent
  la réserve, deux pointes en méristème, un brin de vaisseau de la pointe de racine aux deux
  cotylédons, peau sur les cellules que rien ne couvre au dehors ; posé sur un empilement
  compact, détendu doucement, enterré quelle que soit la pose. Réglages `embryo_*` dans le
  génome, éteint par défaut (`embryo=0` : la graine boule, au bit près). Dix tests chiffrés.
- `Cell::origin` : la partie de l'embryon d'où vient une cellule, transmise aux filles, lue par
  aucune règle, portée sur la carte (voie libre de `Life`) ; la carte suit le juge au bit près.
- `checks::seedling()` : la plantule de banc en code.
- La vue et les sondes partent de `Cells::start` : `embryo=1` en clé suffit.

Trouvé en route, corrigé : sur l'embryon, une cellule de vaisseau de l'hypocotyle aux pompes
saturées (1,08) envoyait toute son auxine en un pas, la diffusion en prenait encore, l'auxine
passait sous zéro et la cellule cassait neuf pas plus loin (`seed_reserve=8`) ; le même régime
écartait la carte du juge (pompes 1,33). Les pompes n'envoient plus qu'au plus 90 % de ce que
la cellule tient en un pas (`rules::SEND`, juge et carte) : borne du pas de temps, pas une règle
de la cellule. Essayé d'abord à 50 % : la plante de référence en change (deux longs tests
d'émergence échouent, tige couchée à 0,54 au lieu de 0,7, pointe qui ne remplit plus la carte) ;
à 90 %, seules les cellules au bord de tout envoyer sont touchées. Test
`the_embryo_never_drives_auxin_below_zero`.

Ce que les règles actuelles en font (plantule de banc, carte 131 072, quatre graines, pas 24000,
planche `sorties/films/planche_embryon_jeunesse.png`, GIF `sorties/films/embryon_graine1.gif`) :
- Au pas 1000, tout l'embryon est jeune ; au pas 24000, un bloc plus large que la plantule née
  de la graine boule, évasé vers le bas, les cotylédons fondus dans la masse.
- Mesure (juge, 500 pas) : les 638 cellules posées mûres (jeunesse 0,3) redeviennent toutes
  jeunes entre les pas 100 et 200, avec ou sans `tor_young` ; avec une réserve nulle, aucune ne
  rajeunit, mais rien ne pousse (pas de sucre pour payer la croissance).
- Cause désignée : la réserve de graine garde jeune toute cellule qui la tient (`reserve_half`),
  la béquille partielle déjà notée par l'audit de réalisme. Dans le réel, le sucre réveille les
  méristèmes déjà posés et ne rajeunit pas une cellule mûre (Xiong et al. 2013) ; la correction
  proposée par l'audit : le sucre n'active que les cellules capables de se diviser. Elle précède
  l'allongement (lot 3), qui n'a pas de sens tant que les cellules mûres se remettent à diviser.
  Choix présenté à Mickaël.

### Lever le plafond de la réponse au pic : relais et cytokinine (2026-12-15)

Décision de Mickaël (A1, « lever le plafond »). Génome : plantule de banc plus `pin_steep=100
bud_rate=0.01 bud_leaves=3`, capacité des films, pas 24000.

Mesure neuve, sonde `sources`, tableau « skin by depth » : la peau de la pointe par bandes de 2,5
sous le sommet, avec le 9e décile d'auxine, la cytokinine, le relais, ce que la cellule entend de
la cytokinine (`ck_heard`), ce que le relais laisse répondre (`answering`) et leur produit, qui
borne la cible de `bud`.

| Bande sous le sommet | Relais | Entendu | Répond | Entendu × répond |
|---|---|---|---|---|
| 0 à 2,5 | 6,2 | 0,73 | 0,24 | 0,18 |
| 5 à 7,5 | 2,6 à 3,1 | 0,31 à 0,37 | 0,41 à 0,45 | 0,13 à 0,14 |
| 10 à 12,5 | 0,4 à 0,5 | 0,07 | 0,79 à 0,84 | 0,05 à 0,06 |
| 17,5 à 20 | 0,02 | 0,03 à 0,04 | 0,99 | 0,03 à 0,04 |

(graines 1 et 4). Le produit ne dépasse 0,18 nulle part : le relais lève les freins de la
cytokinine (elle est entendue) et retient la réponse à l'auxine du même geste ; sur les flancs, où
il ne retient plus rien, plus rien ne lève les freins. Le 9e décile d'auxine des flancs (0,3 à 1,5)
reste aussi sous `bud_half` : les pics sont des cellules seules.

Trois essais, graines 1 et 4 :

| Essai | Cellules | Hauteur, jeunesse du sommet | Entendu × répond (bandes) | Aux cellules de pic | Ébauches |
|---|---|---|---|---|---|
| base | 20 052 à 23 807 | 123, 0,82 | 0,03 à 0,18 | 0,2 à 0,3 | 1 à 2 cellules |
| 1 : `auxin_lifts=20` (l'auxine des pics lève les freins de la cytokinine, MONOPTEROS et les ARR de type A, Zhao et al. 2010 ; réglage d'une règle existante) | 32 047 à 33 386 | 124, 0,80 | 0,10 à 0,19 | 0,22 à 0,28 | 1 à 3 cellules |
| 2 : 1 plus `relay_inner=1` (règle neuve, juge et carte : la peau ne fait pas de relais, WUS est fait sous les couches externes, Mayer et al. 1998, Yadav et al. 2011) | 6 à 7 | la graine ne démarre pas | | | |
| 3 : 1 plus `relay_inner=0.5` | 13 828 à 15 360 | 106 à 113, 0,70 à 0,73 | 0,05 à 0,24 | 0,30 à 0,39 | 2 cellules |

`relay_inner` : test dans `a_mature_cell_makes_no_relay_as_far_as_relay_young_says`, carte contre
juge (`relay_inner=0.6` dans `the_bench_seedling_lives_like_on_the_judge`), la ligne portée,
faussée exprès, la fait échouer. Planches `sorties/films/planche_plafond_auxine.png`,
`planche_plafond_jeunesse.png` (graines 1 et 4).

Lecture.
- Lever les freins par l'auxine élargit la zone du relais (lever les freins fait aussi faire du
  relais) : la pointe grossit et le plafond ne bouge pas. Priver la peau de relais tue la graine :
  une graine qui naît n'a que des cellules de surface, aucune ne fait de relais, rien ne démarre.
  Dans le réel l'embryon a un dedans dès ses premières divisions : c'est le chantier de l'embryon
  organisé ouvert par une autre session (`docs/Choix du projet.md`, 2026-12-13) ; `relay_inner`
  l'attend. À moitié, la règle lève un peu le plafond (0,3 à 0,39 aux pics), au prix d'une
  plante plus petite.
- Trouvé en relisant la règle : quel que soit le plafond, une feuille ne peut pas se tenir. La
  cible de `bud` est proportionnelle à la jeunesse de la cellule (« autant qu'elle est encore
  jeune ») ; avec `bud_leaves`, la jeunesse de l'ébauche vient de `bud` lui-même. La boucle donne
  `bud` vers `bud` fois un produit de facteurs tous sous 1 : elle fuit et retombe à zéro. Avant
  `bud_leaves`, l'identité de méristème tenait la jeunesse, d'où les branches. Dans le réel la
  compétence d'une cellule jeune est un interrupteur (elle l'est ou non), pas une proportion :
  cause désignée pour la suite, soumise à Mickaël.
- Aucun essai adopté ; `relay_inner` reste, éteint.

Décision de Mickaël (2026-12-15, A2) : les organes attendent l'embryon organisé
(`docs/Choix du projet.md`) ; on reprendra `relay_inner` sur l'embryon, puis la compétence de
l'ébauche en interrupteur.

### Le sucre réveille l'embryon entier : la porte du sucre le garde mûr (2026-12-16, branche `ombre-propre`)

Consigne de Mickaël : faire le plus durable. `main` fusionné (embryon organisé, ébauches qui
quittent le méristème, `relay_inner`) ; carte contre juge 31 sur 31.

Ce qui relie les deux chantiers. Au lot 1 de l'embryon, les 638 cellules posées mûres
redeviennent toutes jeunes en 100 à 200 pas, et la cause désignée était la réserve
(`reserve_half`). La sonde neuve `parts` (par partie de l'embryon : cellules, part jeune,
jeunesse, identité de méristème, relais, remplissage de TOR ; juge ou carte) montre le chemin
exact : ce n'est pas le sucre qui rajeunit les cellules (`tor_young` ne réveille que le
méristème), c'est le sucre qui appelle le relais seul (`tor_relay=1`) dans toute cellule un peu
jeune (`relay_young`, jeunesse 0,3 au départ), et le relais rajeunit tout. Le même chemin que
celui qui tient le flanc jeune sous le ciel (« Ombre propre : ce qui tient le flanc jeune »).

Critère fixé avant : avec la porte du sucre, l'hypocotyle et les cotylédons restent sous 20 %
de cellules jeunes au pas 500, la pointe de tige reste jeune. Plantule de banc, `embryo=1`,
juge :

| Essai | Mûres rajeunies (hypocotyle, cotylédons, racine) | Relais des mûres | Pointe de tige (jeunesse, identité) | Pointe de racine (jeunesse, identité) |
|---|---|---|---|---|
| base, pas 500 | 100 % | 10 | 0,99, 0,99 | 0,99, 0,99 |
| 1 : `tor_relay=0 tor_gates=1`, pas 500 | 0 % | 0 | 0,01, 0,01 | 0,44, 0,43 |
| 1 avec `seed_relay=10`, pas 500 | 0 % | 0,01 | 0,15, 0,09 | 0,45, 0,45 |
| 2 : 1 plus `ck_skin=1`, pas 1000 | 0 % | 0 | 0,00, 0,00 | 0,33, 0,32 |
| 3 : 1 plus `identity_self=0.5`, pas 1000 | 0 % | 0 | 0,31, 0,48 (0,86 au pas 200, 0,74 au pas 600) | 0,72, 0,84 |

Planche `sorties/films/planche_embryon_porte.png`, GIF `sorties/films/embryon_porte_jeunesse.gif`
(carte, 1000 pas).

Lecture.
- Cause du rajeunissement de l'embryon établie : `tor_relay`. La porte du sucre (`tor_gates`)
  la retire, et aucune cellule mûre ne rajeunit plus. La correction que proposait l'audit (« le
  sucre n'active que les cellules capables de se diviser ») est déjà dans `tor_young` ; la fuite
  passait par le relais.
- La pointe de tige s'éteint alors, avec ou sans relais de départ : enterrée, elle ne reçoit pas
  de lumière, et `ck_skin` ne fait de la cytokinine que là où la lumière arrive (essai 2, sans
  effet). Son identité retombe en 200 pas parce qu'elle ne se tient pas seule : `identity_self`
  (0,2) est sous `commit_half` (0,3). Dans le réel, la pointe d'un semis à l'obscurité est au
  repos mais reste un méristème (STM s'entretient, WUS attend la lumière et le sucre, Pfeiffer et
  al. 2016), et le sucre ne réveille que ce qui l'est resté (Xiong et al. 2013).
- Essai 3 : une mémoire de 0,5 tient la pointe de racine et ralentit la chute de celle de tige
  sans l'arrêter. Le calcul le dit : avec `commit_half=0.3` et `commit_steep=4`, la cible de
  l'identité à `identity_self × identité` n'a de point fixe haut qu'à partir d'une mémoire de
  0,55 environ (0,6 : point fixe 0,92 ; 0,7 : 0,96). Critère manqué de peu ; trois essais faits.
- Cause suivante désignée : une identité de méristème qui se tient seule une fois posée (mémoire
  au-dessus du seuil), à mesurer sur l'embryon puis sur la plantule au ciel, où le risque est
  qu'un flanc devenu méristème le reste ; c'est alors l'ébauche (`bud_leaves`) qui doit l'en
  sortir, comme dans le réel (AS1 fait taire KNOX). Rien d'adopté.

### Une identité qui se tient seule : la tige revient sous le ciel (2026-12-16, branche `ombre-propre`)

Décision de Mickaël (A1, `docs/Choix du projet.md`) : une mémoire de l'identité de méristème
au-dessus du seuil, sur l'embryon puis sur la plantule au ciel. Aucune règle neuve : réglage de
`identity_self` (0,6 ; seuil calculé 0,54). `Cells::seed_relay` met le relais de départ dans la
pointe (sondes et film, `geno_view --film ... seed_relay=10`).

Critères fixés avant. Embryon (juge, pas 1000) : identité de la pointe de tige au-dessus de 0,5,
parties mûres sous 20 % jeunes. Plantule (carte, plantule de banc plus `ck_skin=1 tor_relay=0
tor_gates=1 seed_relay=10`, pas 8000, sonde `flank`) : pointe vivante, dedans du flanc sous 30 %
jeune. Essai 3 : identité du dedans du flanc sous 0,5.

| Essai | Résultat | Critère |
|---|---|---|
| 1 : embryon, `identity_self=0.6` | pointe de tige : jeunesse 0,78, identité 0,93 ; pointe de racine 0,86, 0,95 ; mûres 0 % jeunes | tenu |
| 2 : plantule au ciel, `identity_self=0.6` | 1079 cellules (443 à l'air), hauteur 17,3 ; sommet jeune à 36 %, relais 0,13 ; dedans du flanc jeune à 4 % ; identité 0,96 partout à l'air | tenu |
| 3 : 2 plus ébauches (`pin_steep=100 bud_rate=0.01 bud_leaves=3`) | 1218 cellules, hauteur 19 ; organe 0,01 ; identité du flanc 0,94 à 0,96 | manqué |

Avant (même génome sans la porte ni la mémoire) : un dôme qui remplit la carte. Planche
`sorties/films/planche_memoire.png`, GIF `sorties/films/memoire_jeunesse.gif` (carte, 8000 pas).

Lecture.
- Pour la première fois sous le ciel, la plantule fait une tige étroite dont le relais se
  rassemble au sommet, et l'embryon ne rajeunit plus en entier. Les deux tiennent par des causes
  réelles : le sucre ne fait qu'ouvrir la porte au relais que la cytokinine appelle, et la pointe
  garde son identité au repos.
- Mais ce qui retient le flanc n'est pas encore la bonne cause : il garde l'identité de méristème
  (0,96) et c'est le sucre qui lui manque (TOR rempli à 0,36) qui le tient à moitié jeune. La
  plante pousse lentement (1079 cellules au pas 8000) ; l'identité ne s'éteint nulle part, faute
  d'ébauche : l'auxine appelle à peine la peau du flanc (terme d'auxine 0,03 en moyenne, sonde `flank`) sur une plante aussi petite.
- Cause suivante désignée : ce qui fait quitter le méristème aux cellules qui sortent de la zone
  du relais. Dans le réel, KNOX (STM) s'éteint dans les ébauches (AS1, déjà `bud_leaves`) et dans
  les cellules de la tige qui s'allongent. C'est le chantier des organes, que Mickaël a placé
  après l'embryon (`relay_inner` sur l'embryon, puis la compétence de l'ébauche en interrupteur).
  Rien d'adopté ; `identity_self` reste à 0,2 dans la plantule de banc.

### Les cibles sous le ciel : le ciel entre dans `main` (2026-12-16)

Mesure : le meilleur candidat honnête (plantule de banc plus `ck_skin=1 tor_relay=0 tor_gates=1
identity_self=0.6`, relais de départ 10), trois graines jusqu'à remplir la carte (16 384) : hauteur
à l'air 57 à 64 pour 38 à 40 de large (rapport 1,5, contre 2,5 exigé et environ 6,5 pour l'ancien
défaut sous la fausse ombre), racine 68 à 73. Mieux que le dôme, pas encore une tige : un tronc
qui s'élargit. Aucun génome ne tient les sept tests de tige d'`emergence.rs` sous le ciel.

Décision de Mickaël (A1, `docs/Choix du projet.md`) : la vraie lumière entre dans `main` tout de
suite, pour que la suite (embryon, organes, tige) se fasse sous elle et non sous une ombre fausse
qu'il faudrait remesurer. Les sept tests passent, inchangés (mêmes génomes, mêmes seuils), dans le
module `target` d'`emergence.rs`, marqués `#[ignore = "target: ..."]`. `check.ps1` (complet) les
saute dans son étape bloquante, puis lance chacun à part et l'affiche `MET` ou `NOT` sans rendre le
check rouge. Une cible atteinte revient parmi les tests ordinaires.

Les cibles, au 2026-12-16 (toutes `NOT`) :
- `shaded_cells_mature_and_a_stem_rises_from_the_lit_top` ;
- `the_tip_of_the_stem_holds_its_size`, `without_the_restraint_signal_the_tip_keeps_swelling` ;
- `a_relay_that_sustains_its_own_making_sets_a_young_tip_apart_from_the_stem` ;
- `a_tip_held_by_the_relay_alone_keeps_its_size_on_a_rising_stem` ;
- `a_seed_lying_on_its_side_still_sends_its_root_down`,
  `a_seed_lying_on_its_side_grows_a_stem_whose_cells_stand_along_it`.

Elles portent encore sur l'ancien génome par défaut ; quand la tige reviendra par des causes
réelles, ce sera sur la plantule de référence, et chaque cible sera remesurée sur elle.

### L'embryon, lots 2 et 3 : la silhouette, des parois qui durcissent (2026-12-16)

Consigne de Mickaël : enchaîner dans le bon ordre. Les organes naissent à la pointe, et la pointe
de l'embryon est enterrée : l'allongement (lot 3 du plan, `docs/Embryon de la graine.md`) vient
avant eux, et la silhouette (lot 2) avant l'allongement.

Lot 2, la silhouette. Module `geno_sim::silhouette` (et non `checks::silhouette` du design :
`checks.rs` dépasse 1300 lignes) : pour la tige (l'hypocotyle sur l'embryon, tout ce qui est à
l'air sur la graine boule) et la racine, longueur le long de leur axe propre, largeur (neuf
cellules sur dix), alignement et étirement de leurs cellules ; part de la plante à l'air ;
hauteur du bord le plus bas des cotylédons au-dessus du sol ; étirement des cellules mûres
(médiane, 9e décile). Sortie des sondes `report` et `parts`. Tests : une colonne posée et
l'embryon posé mesurent ce qu'ils sont (fautes glissées : échec).

Mesure (embryon, plantule de banc plus `tor_relay=0 tor_gates=1 identity_self=0.6`, carte
131 072, sonde `parts`, pas 24000) :

| | Hypocotyle (long x large) | Étirement des cellules mûres (médiane, 9e décile) | Cotylédons |
|---|---|---|---|
| base | 28,7 x 17,9 | 2,10, 2,78 | 9,7 sous le sol |
| `dark_stretch=4` (l'ombre étire, règle existante) | 31,6 x 18,6 | 2,64, 3,32 | 12,8 sous le sol |

Cause désignée par le design et confirmée : la longueur où une cellule jeune se divise
(`max_half_length`) plafonne aussi toute cellule mûre ; à l'obscurité l'étirement bute dessus.
Ce qui sort du sol est la pointe de tige qui prolifère (38 000 cellules), pas l'hypocotyle.

Règle neuve `wall_hardens` (juge et carte, éteinte) : une cellule mûre ne se divise plus mais
s'allonge au-delà de cette longueur, jusqu'à `wall_longest`, tant que sa paroi cède ; sa paroi
(`Cell::wall`, voie c.w de `Life`) durcit à mesure qu'elle mûrit (Cosgrove 2005 ; l'hypocotyle
s'allonge sans division, Gendreau et al. 1997). La grille des voisines et le ciel sont
dimensionnés sur `Params::longest_half` (largeur des cases) et `Params::tissue_radius` (étendue,
inchangée) : éteinte, la règle laisse tout au bit près. Test
`a_mature_cell_stretches_past_the_dividing_length_until_its_wall_hardens` ; carte contre juge :
une sixième plantule dans `the_bench_seedling_lives_like_on_the_judge`, que chacune des trois
lignes portées, faussée, fait échouer.

Critère de Mickaël, fixé avant : sur quatre graines, hypocotyle au moins 10 fois plus long que
large et cotylédons sortis du sol. Génome : la mesure plus `dark_stretch=4`, graine 1.

| Essai | Hypocotyle | Rapport | Cellules de l'hypocotyle (alignées, étirées) | Cotylédons |
|---|---|---|---|---|
| 1 : `wall_hardens=0.001 wall_longest=6`, pas 24000 | 28,8 x 18,3 | 1,6 | 0,99 ; 1,70 au pas 4000 | 6,4 sous le sol |
| 2 : `wall_hardens=0.0001 wall_longest=6`, pas 8000 | 37,9 x 19,4 (24,0, 28,3, 32,5 aux pas 2000 à 6000) | 1,95 | 0,99 ; 3,62 | 13,6 sous le sol |

Diagnostics de l'essai 1 au pas 4000 (un frein coupé à la fois, pour désigner, pas pour
adopter) : sans le sol 26,7 x 18,1 ; sans la pression des voisines 28,4 x 22,3 mais les cellules
perdent leur alignement (0,29) ; auxine saturée (`e_half=0.01`) 30,3 x 19,7 ; essai 1 seul 21,1 x
14,7. Planche `sorties/films/planche_allongement.png`, GIF `sorties/films/allongement.gif`.

Lecture.
- La règle fait ce qu'elle dit : les cellules mûres de l'hypocotyle, alignées sur son axe,
  s'étirent bien au-delà de l'ancien plafond (3,6 au pas 8000 et en hausse), et l'hypocotyle
  double de longueur. À l'essai 1 la paroi durcissait trop vite (86 % au pas 2000).
- Le critère est loin, pour deux causes nouvelles, mesurées : l'organe s'élargit aussi (11,8 à
  19,4 : ses cellules mûres grossissent encore en tous sens), et il pousse vers le bas plutôt que
  vers le haut (les cotylédons s'enfoncent), car le sol au-dessus résiste plus que la racine en
  dessous. Dans le réel, une cellule qui s'allonge ne grossit presque pas (ses microfibrilles de
  cellulose sont posées en travers, Baskin 2005), et la racine ancre la plantule (poils
  absorbants) pendant que le crochet de l'hypocotyle ouvre le sol. Troisième essai non utilisé :
  aucun réglage de la règle ne lève ces deux causes. Rien d'adopté ; `wall_hardens` reste éteint.
  Choix présenté à Mickaël.
- Vu sur la planche, et plus lourd encore : les descendantes des deux pointes (38 000 et 15 000
  cellules au pas 24000) prolifèrent et enveloppent tout l'embryon mûr ; la plante est un bloc
  dont le cœur (l'hypocotyle) s'allonge à peine plus vite que lui. Les pointes de l'embryon ne
  restent pas des pointes : leurs filles ne mûrissent pas assez tôt. C'est la question du
  méristème qui se tient sans déborder (relais, retenue, identité) posée sur l'embryon.

### Une pointe de tige qui dort à l'obscurité (2026-12-16, lot 4)

Consigne de Mickaël : choisir seul la suite la plus pérenne, l'objectif étant des résultats
réalistes. Choisi : que les pointes de l'embryon restent des pointes, car c'est ce qui faisait du
semis un bloc (planche du lot 3).

Mesure (sonde `parts`, génome de l'essai 2 du lot 3, pas 2000) : dans la lignée de la pointe de
tige, ce qui appelle la jeunesse vient presque tout du sucre (`fed` environ 0,7 ; auxine environ
0,007 ; relais environ 0,01). L'identité de méristème se tient seule (`identity_self=0.6`) et
passe à toutes les filles : toutes sont réveillées par le sucre et se divisent tant que la
réserve dure, sous le sol, sans lumière. Même chose, moins forte, pour la pointe de racine.

Cause réelle : le glucose seul allume TOR dans la pointe de racine, mais dans la pointe de tige
seulement avec l'auxine, que la lumière y fait monter (Li et al. 2017, PNAS) ; à l'obscurité la
pointe de tige reste arrêtée, avec son identité (Pfeiffer et al. 2016). Règle `tor_auxin` (juge et
carte, éteinte) : le sucre réveille une cellule de méristème à mesure qu'elle entend l'auxine,
moitié à `tor_auxin_half`. Test
`sugar_wakes_a_cell_only_as_far_as_it_holds_auxin_when_it_needs_auxin` ; carte contre juge : une
septième plantule, qu'une ligne faussée fait échouer. Logée dans les deux places libres de la
rangée des parois : le bloc des réglages ne grandit pas.

Critère fixé avant (embryon, graine 1, pas 8000) : pointe de tige immobile (moins du double de
ses 27 cellules), racine au moins aussi longue qu'à l'essai 2 du lot 3 (65,5), hypocotyle plus
long que lui (37,9).

| Pas 8000 | Pointe de tige (cellules) | Hypocotyle | Racine | Réserve (TOR) | Auxine de l'hypocotyle |
|---|---|---|---|---|---|
| Lot 3, essai 2 | 2968 | 37,9 x 19,4 | 65,5 x 36,5 | 0,24 | 0,023 |
| `tor_auxin=1 tor_auxin_half=0.3` | 27 | 28,4 x 16,2 | 55,9 x 25,5 | 0,55 | 0,006 |

Planche `sorties/films/planche_pointe_endormie.png`, GIF `sorties/films/pointe_endormie.gif`.

Lecture.
- Atteint : la pointe de tige enterrée dort, garde son identité (0,92) et ne mange plus la
  réserve ; seule la pointe de racine reste jeune ; le semis n'est plus un bloc mais une
  plantule fine (hypocotyle et racine moins larges).
- Pas atteint : l'hypocotyle et la racine s'allongent moins. Cause mesurée : l'allongement d'une
  cellule suit l'auxine qu'elle tient (`elong`, `e_half`), et l'auxine de l'hypocotyle venait des
  filles qui proliféraient (0,023, contre 0,006). Le diagnostic du lot 3 (auxine saturée :
  30,3 contre 21,1 au pas 4000) le confirmait déjà.
- Cause manquante désignée : ce qui nourrit l'allongement de l'hypocotyle à l'obscurité. Dans le
  réel, l'auxine vient des cotylédons et descend (Bhalerao et al. 2002), et l'allongement à
  l'obscurité tient aussi aux gibbérellines et brassinostéroïdes, que les PIF stabilisés à
  l'obscurité commandent. Le modèle n'a ni ces hormones ni de cotylédons qui fabriquent : c'est un
  choix de modèle, présenté à Mickaël. Rien d'adopté ; `tor_auxin` reste éteint.

### La levée : les PIF étirent à l'obscurité (2026-12-16, lot 5)

Choix de Mickaël (outil de question) : A1, les PIF à l'obscurité. Règle `pif_stretch` (juge et
carte, éteinte) : à l'obscurité, une cellule s'allonge le long de sa direction même avec peu
d'auxine, comme si elle en tenait à mesure de `pif_stretch` (les PIF, stables à l'obscurité,
allument les gènes de l'allongement ; la lumière les fait dégrader par le phytochrome, Leivar et
Quail 2011). Test `in_the_dark_a_cell_stretches_without_auxin_as_far_as_its_pifs_let_it` ;
carte contre juge : une huitième plantule, qu'une ligne faussée fait échouer. Logée dans la
dernière place libre du bloc des réglages (`pad_w3`).

Critère fixé avant (graine 1, pas 8000) : hypocotyle plus long que 37,9, pointe de tige
endormie (moins de 54 cellules). Génome : lot 4 plus `pif_stretch=0.5`.

| Pas 8000 | Hypocotyle | Rapport | Étirement des cellules | Cotylédons | Racine | Pointe de tige |
|---|---|---|---|---|---|---|
| Lot 4 (pointe endormie) | 28,4 x 16,2 | 1,8 | 2,38 | 9,7 sous le sol | 55,9 | 27 cellules |
| Graine 1 | 67,9 x 21,8 | 3,1 | 7,01 | 4,1 sous le sol | 84,6 | 269 cellules, relais 0,59 |
| Graine 2 | 67,2 x 21,7 | 3,1 | 7,00 | 6,3 sous le sol | 81,5 | 109 |
| Graine 3 | 71,5 x 21,8 | 3,3 | 7,00 | 6,1 sous le sol | 82,8 | 93 |
| Graine 4 | 75,3 x 21,9 | 3,4 | 7,00 | 4,3 sous le sol | 80,4 | 385 |

Planche `sorties/films/planche_levee.png`, GIF `sorties/films/levee.gif`.

Lecture.
- Atteint, et c'est la séquence réelle de la levée, qu'aucune règle n'écrit : la pointe dort
  sous le sol pendant que l'hypocotyle s'allonge (60 au pas 4000), la pointe perce le sol, puis
  se réveille à la lumière (graine 1 : 50 cellules au pas 4000 déjà à l'air, relais 0,17 puis
  0,59). Le critère « moins de 54 cellules » l'ignorait : la pointe grandit parce qu'elle est
  sortie, pas sous le sol.
- Critère final du chantier (10 fois plus long que large, cotylédons sortis) pas atteint : rapport
  3,1 à 3,4. Deux causes mesurées. Les cellules butent sur la borne `wall_longest` (étirement
  7,00 sur toutes les graines : borne de la recherche des voisines, pas une cible). Et l'organe
  s'élargit (11,8 à 21,8) : les cellules mûres grossissent encore en tous sens, alors que dans le
  réel les microfibrilles posées en travers les en empêchent (Baskin 2005).
- Vigilance : les PIF étirent aussi la racine, à l'obscurité dans le sol (84 contre 56). Dans le
  réel, la racine a sa propre zone d'allongement ; à mesurer quand on regardera la racine.
- Rien d'adopté ; `pif_stretch` reste éteint.

### Pourquoi l'hypocotyle s'élargit : ses cellules glissent (2026-12-17, lot 6)

Choix de Mickaël : continuer ici, sur ce qui élargit l'hypocotyle. Avant de coder les
microfibrilles, mesure de la cause.

- Biais de mesure trouvé et corrigé : la silhouette ajoutait aux bords le rayon d'une boule de
  même volume que la cellule ; une cellule 7 fois plus longue que large a un tel rayon presque
  deux fois sa demi-largeur. Les bords ajoutent maintenant la demi-longueur (le long de l'organe)
  et la demi-largeur (en travers) de la cellule elle-même. Test
  `a_column_of_long_cells_is_as_wide_as_one_cell_not_as_its_volume` (l'ancienne largeur le fait
  échouer). Graine 1 du lot 5 au pas 8000 : 76,4 x 20,1 (rapport 3,8) et non 67,9 x 21,8.
- Nouvelles colonnes : largeur moyenne des cellules en travers de leur axe ; largeur de l'organe
  tranche par tranche (`girth`, médiane de dix tranches : un organe qui se courbe n'y paraît pas
  plus large).

| Graine 1, génome du lot 5 | Hypocotyle | Largeur par tranches | Largeur des cellules | Étirement |
|---|---|---|---|---|
| Pas 0 | 18,7 x 11,8 | 11,7 | 1,70 | 1,00 |
| Pas 2000 | 48,0 x 18,0 | 18,0 | 1,71 | 4,85 |
| Pas 4000 | 68,1 x 19,3 | 19,1 | 1,73 | 6,85 |

Lecture : les cellules ne grossissent pas (1,70 à 1,73) et l'organe ne se courbe pas (largeur par
tranches égale à la largeur). Ce sont les cellules qui glissent les unes contre les autres :
418 cellules allongées 4,85 fois, laissées dans leurs files, feraient un organe d'environ 90 de
long à largeur constante ; il fait 48 sur 18, des cellules d'une même file se sont rangées côte à
côte. Les microfibrilles en travers n'y changeraient rien : une cellule végétale ne glisse pas,
collée à ses voisines par la lamelle moyenne. C'est la cause déjà désignée sur la peau
(2026-12-05 et suivants) et laissée en choix d'architecture ; l'hypocotyle, qui ne fait que
s'allonger sans se diviser, en est le cas le plus net. Soumis à Mickaël.

### Des cellules qui ne glissent pas (2026-12-17, lot 6, suite)

Choix de Mickaël (outil de question) : A1, frottement entre voisines. Règle `slide_drag` (juge et
carte, éteinte) : chaque cellule garde son dernier déplacement (`Cell::moved`, sixième rangée `f`
du tampon de vie sur la carte) ; son déplacement est tiré, à mesure de `slide_drag`, vers le
déplacement moyen de ses voisines au contact. Là où le tissu s'étire d'un seul tenant, ce
déplacement moyen est le sien et rien n'est retenu ; seul le glissement l'est (lamelle moyenne).
Test `a_glued_cell_follows_the_moves_of_its_neighbours_instead_of_sliding_past_them` ; carte
contre juge : une neuvième plantule, qu'une ligne faussée fait échouer. Le bloc des réglages
gagne une rangée (720 octets).

Piège trouvé : la vue (`geno_view/shaders/cells.wgsl`) lit le tampon de vie de la carte avec sa
propre copie de la structure ; la rangée ajoutée a décalé toutes les cellules et dessiné des
cellules jeunes dans tout l'hypocotyle. Corrigé, et test
`the_view_reads_the_cells_life_laid_out_as_the_card_writes_it` (les deux copies doivent être
identiques ; l'ancienne le fait échouer).

Critère fixé avant (graine 1, pas 8000, génome du lot 5) : largeur par tranches sous 15 (20 sans
la règle), longueur au-delà de 76,4, la plante sort toujours de terre.

| | Hypocotyle (long x large) | Largeur par tranches | Rapport | Cotylédons |
|---|---|---|---|---|
| Sans la règle, graine 1, pas 8000 | 76,4 x 20,1 | 19,9 | 3,8 | 4,1 sous le sol |
| `slide_drag=0.5`, graine 1, pas 8000 | 71,9 x 20,0 | 20,2 | 3,6 | 3,9 sous le sol |
| `slide_drag=0.9`, graine 1, pas 4000 | 75,2 x 15,9 | 16,1 | 4,7 | 6,5 au-dessus |
| `slide_drag=0.9`, graine 1, pas 8000 | 89,7 x 16,8 | 16,3 | 5,3 | 8,9 au-dessus |
| graine 2 | 85,7 x 18,0 | 17,5 | 4,8 | 13,2 sous le sol |
| graine 3 | 84,4 x 16,8 | 16,7 | 5,0 | 4,8 au-dessus |
| graine 4 | 83,8 x 23,2 | 17,1 | 3,6 | 7,8 au-dessus |

Planche `sorties/films/planche_colle.png`, GIF `sorties/films/colle.gif`.

Lecture.
- Atteint : longueur (84 à 90 sur les quatre graines) ; la plante sort de terre ; les
  cotylédons sortent du sol sur trois graines sur quatre, une première.
- Pas atteint : largeur par tranches 16,3 à 17,5 (critère 15). L'hypocotyle s'élargit encore
  (11,7 au départ), moins. À 0,5 la règle ne fait rien : une part de l'élargissement est un
  mouvement d'ensemble, que la règle laisse passer par construction ; seul un frottement fort
  (0,9) retient le reste. Une paroi partagée, qui retient l'écart et pas seulement la vitesse,
  irait plus loin (A2 de la question), à plus grand coût.
- Graine 2 : cotylédons plus bas qu'au départ ; graine 4 : 492 cellules d'hypocotyle (des
  divisions) et une largeur globale de 23,2 (organe courbé, largeur par tranches 17,1). Non
  cherché.
- Rien d'adopté ; `slide_drag` reste éteint.

### La plantule de banc adopte la levée (2026-12-17)

Décision de Mickaël : adopter les règles de la levée (voir « Choix du projet »). Plantule de
banc, à ce jour : la précédente avec `tor_relay=0 tor_gates=1 identity_self=0.6`, plus
`dark_stretch=4 wall_hardens=0.0001 wall_longest=6 tor_auxin=1 tor_auxin_half=0.3
pif_stretch=0.5 slide_drag=0.9`.

Mesure, carte, pas 8000 puis 16000 :

| | Graine ronde, ancienne plantule | Graine ronde, adoptée | Embryon, adoptée |
|---|---|---|---|
| Pas 8000 | 29 103 cellules ; tige 43 x 43 ; racine 24 | 309 cellules ; tige 20 x 11 ; racine 25 | hypocotyle 90 x 17, cotylédons sortis |
| Pas 16000 | | tige oblique et fine, sortie | pointe 3141 cellules, cotylédons 485 (identité 0,83), hypocotyle 95 x 17, racine 133 |

Planche `sorties/films/planche_plantule_adoptee.png`, GIF `sorties/films/plantule_adoptee.gif`.

Lecture.
- La graine ronde n'est plus un bloc : une cellule seule, sans auxine, n'est plus réveillée par
  le seul sucre ; elle pousse lentement en plantule fine. L'embryon devient le vrai départ.
- Après la levée, sous la lumière, la pointe de l'embryon et ses cotylédons prolifèrent en bloc
  (les cotylédons prennent l'identité de méristème, 0,83, et la tiennent par sa mémoire). C'est
  le chantier ouvert des cibles de tige (une pointe qui tient sa taille sous le ciel), désormais
  à reprendre sur l'embryon.

### L'embryon devient le départ ; les cotylédons restent des organes (2026-12-17)

Consigne de Mickaël : décider seul et enchaîner. Décidé : la plantule de banc part de l'embryon
(`embryo=1` dans `checks::seedling()`, lot 4 du plan de l'embryon) ; la graine ronde ne pousse
plus qu'en plantule lente sous les règles adoptées, et l'embryon est le départ réel.

Mesure (plantule adoptée, embryon, sonde `parts`, graine 1) : à la lumière, la pointe sortie fait
monter son relais (0,49 au pas 8000) ; les cotylédons voisins le reçoivent, prennent l'identité de
méristème (0,57 puis 0,83) et prolifèrent (62 à 485 cellules au pas 16000).

Cause réelle : les cotylédons et les feuilles sont des organes ; AS1 et AS2 y tiennent éteints les
gènes KNOX (STM), pour de bon, et les filles le gardent (Byrne et al. 2000 ; Lodha et al. 2013).
Règle `organ_silences` (juge et carte, éteinte par défaut) : un état `Cell::organ` (voie f.w du
tampon de vie), posé à 1 par l'embryon dans ses cotylédons, hérité, éteint l'identité de méristème
à mesure de `organ_silences`. Test `an_organ_never_takes_the_meristem_identity_whatever_calls_it` ;
carte contre juge (neuvième plantule), qu'une ligne faussée fait échouer.

Critère fixé avant (graine 1, pas 16000) : identité des cotylédons sous 0,1, moins du double de
leurs 62 cellules.

| Pas 16000 | Cotylédons (cellules, identité) | Cotylédons / sol | Hypocotyle | Pointe de tige |
|---|---|---|---|---|
| Sans la règle | 485, 0,83 | 28,6 sous | 95,3 x 17,0 | 3141 cellules |
| `organ_silences=1` | 62, 0,00 | 4,9 au-dessus | 114,5 x 17,9 (rapport 6,4) | 4812 cellules |

Planche `sorties/films/planche_cotyledons_organes.png`, GIF `sorties/films/cotyledons_organes.gif`.

Lecture.
- Atteint : les cotylédons restent des organes et restent dehors ; l'hypocotyle s'allonge encore.
  Adopté dans la plantule de banc (pour avancer, sur la consigne de décider seul).
- Reste, et c'est le cœur des cibles de tige : à la lumière, toutes les filles de la pointe
  gardent l'identité de méristème (0,94, mémoire à 0,6) et la lignée fait un bloc qui part de
  côté. Dans le réel, les filles quittent la pointe dans les ébauches de feuilles, qui deviennent
  à leur tour des organes : chantier des organes, à reprendre maintenant sur l'embryon, avec
  `organ` comme état d'arrivée d'une ébauche.

### Des ébauches qui deviennent organes pour de bon (2026-12-19)

Consigne de Mickaël : enchaîner sur le chantier des feuilles, ici. Sonde `parts`, lignes neuves
« lineage » (la lignée de la pointe de tige à l'air : peau, jeunes, identité de méristème
au-dessus de 0,5, `bud` au-dessus de 0,1, organes, `bud` maximal, auxine maximale de la peau) et
« outgrowths » (les bosses jeunes hors de la pointe, `checks::outgrowths`, avec leur `bud`, leur
identité et leur part d'organe).

Mesure (embryon, plantule de banc, carte 32 768, graine par défaut, pas 16000) :

| Génome | Lignée à l'air | Méristème > 0,5 | Jeunes | `bud` max | Bosses jeunes (cellules : `bud` / méristème / organe) |
|---|---|---|---|---|---|
| plantule de banc | 3360 | 3360 | 245 | 0 | 26 ; 64 : 0 / 0,99 / 0 ; 41 : 0 / 0,99 / 0 |
| plus ébauches (`pin_steep=100 bud_rate=0.01 bud_leaves=3 skin_axis=0.3`) | 4486 | 4432 | 235 | 0,46 | 55 ; 25 : 0,04 / 0,85 / 0 ; 14 : 0,14 / 0,64 / 0 |

Lecture : avec les ébauches, des cellules du flanc répondent en organe le temps du pic (`bud`
jusqu'à 0,46), perdent un peu d'identité, puis le pic passe, `bud` retombe et l'identité revient
(mémoire à 0,6) : rien ne garde la trace d'avoir été une ébauche.

Cause réelle : dans les cellules fondatrices, MONOPTEROS allume AS1, qui avec AS2 se tient
allumé et tient KNOX éteint, pour de bon (Polycomb ; Byrne et al. 2000, Lodha et al. 2013).
Règle `bud_organ` (juge et carte, éteinte par défaut) : `fate::founds`, le même interrupteur à
mémoire que l'identité de méristème (`fate::identity`, partagé par `fate::switch`), appelé par
`bud`, mène `Cell::organ` (posé jusqu'ici par l'embryon seul dans les cotylédons) ; un appel tenu
au-dessus d'environ 0,4 du seuil fonde un organe qui reste quand le pic s'en va. Test
`a_strong_organ_call_founds_an_organ_for_good_and_a_weak_one_never_does` ; carte contre juge
(dixième plantule, `founded`), voie libre du bloc des paramètres (taille inchangée).

Critère fixé avant (même génome avec ébauches, pas 16000) : au moins la moitié des cellules des
bosses jeunes sont organes (au-dessus de 0,5) et hors du méristème (sous 0,5) ; pointe vivante.

| Essai | Lignée à l'air | Méristème > 0,5 | Organes | Bosses jeunes (cellules : `bud` / méristème / organe) | Critère |
|---|---|---|---|---|---|
| 1 : `bud_organ=0.01` | 2882 | 2398 | 476 | 47 ; 34 : 0,09 / 0,73 / 0,11 ; 25 : 0,02 / 0,89 / 0 | manqué |
| 2 : `bud_organ=0.05` | 1853 | 1465 | 389 | 22 ; 34 : 0,04 / 0,87 / 0,02 ; 7 : 0,04 / 0,85 / 0,13 | manqué |

Planche `sorties/films/planche_organe_fonde.png`, GIF `sorties/films/organe_fonde.gif`
(jeunesse, ébauches sans puis avec `bud_organ=0.01`).

Lecture.
- La règle fait ce qu'elle dit : 400 à 500 cellules de la lignée deviennent organes et le
  restent ; de petites bosses nées d'un pic (2 cellules, `bud` 0,3 à 0,4) sont organes à 0,8.
  La pointe vit ; à 0,05, la lignée grandit moins (la pointe elle-même fonde des organes trop
  tôt).
- Mais les bosses jeunes qui comptent ne sont pas des ébauches : leur `bud` est presque nul
  (0,02 à 0,09) et leur identité reste haute (0,73 à 0,93). Ce sont des cellules de la lignée,
  mûres, qui ont gardé l'identité de méristème (83 % de la lignée à l'air au-dessus de 0,5) et
  qu'un pic d'auxine de la peau ou le sucre réveille (`calls` multiplié par l'identité).
- Cause suivante désignée : l'identité de méristème se tient seule dans toute cellule qui l'a eue
  (`identity_self=0.6`, une mémoire propre à la cellule), même loin de la pointe. Dans le réel,
  STM se tient par une boucle avec la cytokinine (STM fait faire de la cytokinine, qui entretient
  STM : Jasinski et al. 2005, Yanai et al. 2005) : sa mémoire ne vaut que là où la cytokinine
  est entendue, et les cellules qui sortent de la pointe la perdent. Elle touche aussi la racine
  (dont l'identité suit l'auxine, PLETHORA) : choix d'architecture du prochain lot.
- Aucun essai adopté ; `bud_organ` reste, éteint.

### La mémoire de l'identité par la cytokinine : la racine et la pointe enterrée la perdent (2026-12-19)

Décision de Mickaël (A1, `docs/Choix du projet.md`) : la mémoire de STM ne vaut que là où la
cytokinine est entendue. Sonde `parts`, ligne neuve « cytokinin » : cytokinine par volume, ce que
la cellule en entend (`rules::ck_heard`) et identité, pour le haut de la lignée de la pointe (à
moins de 10 de sa cellule la plus haute), ses cellules plus bas jeunes ou mûres, et la pointe de
racine.

Mesure d'abord (plantule de banc, pas 16000) : le haut entend 0,22, la tige mûre 0,12, les bosses
jeunes 0,28, la pointe de racine 0,00 (elle garde pourtant son identité, 0,93). Toute cellule
éclairée fait de la cytokinine (`ck_light`) : entendue seule, elle ne sépare pas la pointe de la
tige. D'où les deux moitiés de la boucle réelle, deux règles (juge et carte, éteintes par
défaut) :
- `identity_ck` : la mémoire (`identity_self`) ne compte qu'autant que la cellule entend la
  cytokinine (`fate::identity`, test
  `the_identity_holds_itself_only_where_cytokinin_is_heard_as_far_as_identity_ck_says`) ;
- `stm_ck` : une cellule de méristème fait de la cytokinine à mesure de son identité (STM allume
  IPT7, Yanai et al. 2005).
Carte contre juge : onzième plantule (`looped`) ; bloc des paramètres 184 nombres (736 octets).

Critère fixé avant (pas 16000) : identité de la tige mûre sous 0,5 ; haut de la lignée au-dessus
de 0,5 avec des cellules jeunes ; pointe de racine au-dessus de 0,5 ; pointe enterrée au-dessus
de 0,5 au pas 4000 ; plus grosse bosse jeune sous 20 cellules.

| Essai | Pointe enterrée, pas 4000 (identité) | Pointe de racine, pas 4000 / 16000 | Lignée au pas 16000 | Critère |
|---|---|---|---|---|
| plantule de banc | 0,93 | 0,94 / 0,93 | 3360 à l'air, toutes à 0,94 ; 26 bosses (64 cellules au plus) | |
| 1 : `identity_ck=1` | 0,00 (27 cellules, ne sort jamais) | 0,03 / 0,06 | 27 | manqué |
| 2 : 1 plus `stm_ck=0.1` | 0,00 | 0,21 / 0,08 | 4367 jeunes au pas 12000 (entendu 0,86 à 0,89), puis 30 111 cellules toutes mûres | manqué |

Planche `sorties/films/planche_memoire_cytokinine.png` (lignes : plantule de banc, essai 1,
essai 2), GIF `sorties/films/memoire_cytokinine.gif`. À la capacité des films (131 072), l'essai 2
ne s'emballe pas : la pointe reste éteinte comme à l'essai 1 (l'ordre des sommes change avec la
capacité, voir « Les ébauches »).

Lecture.
- Enterrée, la pointe entend 0,24 de cytokinine : sans relais, les freins la tiennent loin, et
  l'identité tombe en 200 pas, avant que sa propre cytokinine (essai 2) ne s'accumule. La pointe
  de racine n'en entend pas : sa mémoire tombe aussi.
- Essai 2 : sortie à la lumière, la boucle STM et cytokinine s'emballe (rien ne la borne), toute
  la lignée devient méristème puis mûrit d'un coup.
- Cause désignée : le modèle n'a qu'une identité de méristème pour la tige et la racine. Dans le
  réel elles sont deux, posées dès l'embryon et exclusives : STM et sa boucle avec la cytokinine
  en haut, PLETHORA tenue par l'auxine en bas (Aida et al. 2004, Galinha et al. 2007). La mémoire
  par la cytokinine ne vaut que pour la première. Choix d'architecture présenté à Mickaël.
- Aucun essai adopté ; `identity_ck` et `stm_ck` restent, éteints.

### Deux identités de méristème : trop faibles ou emballées (2026-12-21)

Décision de Mickaël (A1, `docs/Choix du projet.md`) : l'embryon pose une identité de tige et une
de racine. Code (juge et carte, éteint par défaut) : `Cell::shoot` (le pôle, posé par l'embryon :
0 pour la racine et sa pointe, 1 ailleurs, hérité à la division, test
`the_root_and_its_tip_are_the_root_pole_and_the_rest_the_shoot_pole`) ; `identity_auxin` : au pôle
racine, la mémoire ne compte qu'autant que la cellule entend l'auxine (PLETHORA) ;
`fate::memory` réunit les deux pôles (test `each_pole_holds_its_identity_by_its_own_signal`).
Carte : `Life` passe à 7 vec4 (28 nombres), `g.x` porte le pôle.

Critère, le même qu'au lot précédent, fixé avant.

| Essai | Pointe de tige, pas 4000 (cellules, identité) | Pointe de racine, pas 4000 / 16000 | Lignée à l'air | Critère |
|---|---|---|---|---|
| 1 : `identity_ck=1 identity_auxin=1` | 27, 0,00 (ne sort jamais) | 0,08 / 0,05 | 27 | manqué |
| 2 : 1 plus `stm_ck=0.1` | 27, 0,00 | 0,12 / 0,06 | 27 | manqué |
| 3 : 1 plus `stm_ck=1` | 2534, 0,98 | 0,62 / 0,07 (pas 8000) | 1784 au pas 4000, toutes méristème ; effondrée au pas 8000 | manqué |

Lecture.
- Essais 1 et 2 : chaque mémoire relit le signal de l'appel à la même échelle, et ce signal est
  faible : la pointe entend 0,25 de cytokinine, la pointe de racine lit son auxine à 0,08
  (0,9 contre `youth_half` 10). La mémoire n'ajoute presque rien : tout s'éteint.
- Essai 3 : la cytokinine faite par le méristème diffuse ; toute la tige l'entend (0,86) et garde
  l'identité. Faible, rien ne tient ; fort, tout tient.
- Cause désignée : la cytokinine du modèle est un signal de tout le tissu (`ck_light` dans toute
  cellule éclairée, longue portée), alors que dans le réel la forme active est faite à la pointe
  seulement (LOG4 dans l'épiderme du sommet, Chickarmane et al. 2012) et vit peu : elle marque la
  pointe, pas la tige. Côté racine, l'échelle de l'appel ne dit pas celle de PLETHORA.
- Aucun essai adopté ; `identity_auxin` et `Cell::shoot` restent, éteints.
- Contrôle : ce jour-là, le test carte contre juge sur WARP a bloqué 7 heures, code d'avant le lot
  compris : le processeur était pris à 100 % par des programmes d'autres projets.

### La cytokinine faite par la peau jeune ne borne pas la boucle (2026-12-21)

Décision de Mickaël (A1, `docs/Choix du projet.md`) : chercher la cause dans la cytokinine active,
faite au sommet. La règle existait (`ck_skin`, 2026-12-09, juge et carte) : mesure sans code neuf,
`ck_skin=1 identity_ck=1`, mémoire de racine laissée à elle-même (`identity_auxin=0`), même
critère.

| Essai | Pointe de tige, pas 4000 | Tige mûre, pas 4000 (cytokinine, entendu, identité) | Pointe de racine, pas 16000 | Critère |
|---|---|---|---|---|
| 1 : `stm_ck=1` | 2249 cellules, 0,98 | 87,6, 0,85, 0,98 ; toute la lignée méristème jusqu'au pas 12000 | 0,99 (pas 12000) | manqué |
| 2 : `stm_ck=0.1` | 27 cellules, 0,00 (ne sort jamais) | 0,40, 0,02, 0,00 | 0,94 | manqué |

Lecture.
- Même tout-ou-rien qu'aux deux lots d'avant : la cytokinine faite par le méristème domine celle
  de la peau ; forte, elle sature partout (87 contre `ck_half` 1, freins compris), faible, la
  pointe enterrée n'en a pas.
- Cause désignée : une boucle qui se renforce par un signal qui diffuse n'a pas de borne dans
  l'espace ; elle s'éteint ou envahit. Le réel borne le centre du méristème par une paire
  activateur et inhibiteur : WUS et CLV3, déjà dans le modèle (le relais et la retenue). STM y
  tient avec WUS (Su et al. 2020). La mémoire de STM se tiendrait par le relais que la cellule
  porte, motif déjà borné, plutôt que par la cytokinine. Question pour Mickaël.
- Aucun essai adopté, rien de neuf dans le code.

### Le relais ne fait pas de centre : la mémoire ne peut pas s'y adosser (2026-12-21)

Décision de Mickaël (A1) : tenir la mémoire de STM par le relais (WUS). Mesure d'abord, sonde
`parts`, ligne « cytokinin » complétée de `told` (ce que le relais porté dit à la cellule,
`rules::finish`), plantule de banc sans mémoire par signal.

| Pas | Sommet | Jeunes plus bas | Tige mûre | Pointe de racine |
|---|---|---|---|---|
| 4000 (pointe enterrée) | 0,03 | | 0,01 | 0,01 |
| 12000 | 0,07 | 0,18 | 0,06 | 0,00 |
| 16000 | 0,10 | 0,12 | 0,03 | 0,00 |

Lecture : le relais ne marque pas de centre au sommet (les cellules jeunes plus bas en portent
autant), et la pointe enterrée n'en a presque pas. Une mémoire tenue par lui s'éteindrait comme
celle tenue par la cytokinine : la règle n'est pas codée. C'est la cible
`a_relay_that_sustains_its_own_making_sets_a_young_tip_apart_from_the_stem`, non atteinte : le
centre WUS et CLV3 doit émerger avant qu'une mémoire s'y adosse.

### La compétence au relais lue sur l'identité : un cal, pas une plantule (2026-12-21)

Mesure d'abord (plantule de banc, sonde `parts`) : enterrée, la pointe garde son identité (0,93)
mais perd sa jeunesse (0,04 au pas 4000) ; or la compétence à faire le relais se lit sur la
jeunesse (`relay_young`, règle d'avant la mémoire d'identité). Sortie à la lumière, la pointe ne
peut plus rallumer le relais. Dans le réel, c'est l'état de méristème (STM) qui rend une cellule
capable de faire WUS, pas la division (Su et al. 2020).

Règle (juge et carte, éteinte par défaut) : `relay_identity`, la compétence se lit sur l'identité
plutôt que sur la jeunesse, de 0 à 1. Test
`a_mature_cell_makes_no_relay_as_far_as_relay_young_says` complété ; carte contre juge : douzième
plantule (`competent`), à repasser (machine saturée par d'autres projets, voir plus bas).

Critère fixé avant (pas 16000) : le relais dit au moins 0,3 au sommet et moins de 0,1 dans la tige
mûre ; la plante sort et pousse (plus de 100 cellules à l'air, des jeunes au sommet).

| Essai | À l'air, pas 4000 | À l'air, pas 16000 (jeunes) | Relais dit : sommet / tige mûre | Critère |
|---|---|---|---|---|
| plantule de banc | 27 (pas encore sortie) | 2520 (210) | 0,10 / 0,03 | |
| 1 : `relay_identity=1` | 344 | 6158 (445) | 0,34 / 0,18 | manqué (tige) |
| 2 : `relay_identity=0.5` | 93 | 5015 (359) | 0,27 / 0,15 | manqué |

Planche `sorties/films/planche_relais_identite.png`, GIF `sorties/films/relais_identite.gif`.

Lecture.
- Les chiffres semblaient dire que la plantule sort plus tôt ; l'image dit autre chose : l'essai 1
  ne fait ni tige ni racine qui descende, l'embryon prolifère en galette à fleur de sol. Les
  cellules « à l'air » sont celles de cet amas qui déborde. Toute cellule garde l'identité (0,98),
  donc toute cellule peut faire le relais : c'est un cal (WUS partout).
- Les quatre lots de ce chantier butent sur la même cause : rien ne fait perdre l'identité de
  méristème à une cellule qui quitte la pointe. Tant qu'elle est partout, toute règle lue sur elle
  vaut partout.
- Non adoptée ; la règle reste, éteinte. Leçon de méthode : la sonde compte les cellules au-dessus
  du sol, pas une tige ; un critère de sortie doit se vérifier à l'image.

### Remise en question : l'évolution avant la pointe (2026-12-21)

Après quatre lots bloqués sur la mémoire de l'identité (toute boucle à mémoire réglée à la main
s'éteint ou envahit), séance de remise en question (`docs/Choix du projet.md`, cœur, pesé,
écarté). Trois regards neufs, aveugles au projet, ont proposé six pistes. Décisions de Mickaël :
garder les règles nommées ; avancer maintenant la boucle d'évolution sous pression physique
(« Pression évolutive », 2026-12-11), qui réglera le génome au lieu des lots à la main ; puis un
canon d'expériences classiques (décapitation, plante couchée, lumière de côté, mutants) pour
juger le réalisme sans jamais sélectionner sur lui ; la pointe et les feuilles reprennent ensuite
avec ces deux outils. Prochain chantier : concevoir la boucle d'évolution (score, mutations,
budget de calcul, ce que le juge vérifie sur chaque gagnant).
