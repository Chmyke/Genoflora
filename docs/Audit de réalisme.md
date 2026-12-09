# Audit de réalisme (2026-12-02)

Demandé par Mickaël : chaque décision du modèle était-elle la plus proche du réel, et quels
raccourcis faussent la plante ? Fait par lecture de `rules.rs`, `params.rs` et de la Feuille de
route, sources vérifiées en ligne quand elles ont un lien ; « non vérifié » marque une source citée
de mémoire. État du code : avant l'allumage de `young_production` (éteint par défaut).

## Décisions du modèle face au réel

| Décision du modèle | Ce que fait le réel (source) | Verdict | Correction la plus fidèle proposée |
|---|---|---|---|
| Toutes les cellules sentent la gravité (`gravisense` 0,3, `grav_skin` 0) : les pompes de toute la plante tirent vers le bas. | Seules quelques cellules portent les grains lourds : la columelle de la coiffe ([Friml 2002](https://www.doi.org/10.1038/415806A)) et l'endoderme de la tige ([Fukaki/Kato 1998](https://www.scilit.net/publications/fe10cc0f0823028ead82877972326470)). Le transport vers le bas est une polarité propre au tissu : il continue dans un fragment de tige retourné ([coléoptiles](https://pmc.ncbi.nlm.nih.gov/articles/PMC396294)). | béquille (déjà dite le 2026-11-28) | Polarité de base posée dans l'embryon et transmise aux filles à chaque division. Gravité réservée aux cellules à grains. Bout de racine qui consomme son auxine, puis fontaine. |
| L'auxine est faite en proportion de la lumière reçue (`light_production`). | Les tissus jeunes en font le plus ([Ljung 2001](https://pub.epsilon.slu.se/227/)), la racine aussi. L'ombre en fait faire plus, par TAA1 ([Tao 2008](https://pmc.ncbi.nlm.nih.gov/articles/PMC2442466)). Les sucres l'augmentent ([Sairanen 2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3556965)), mais ils circulent : ce n'est pas la lumière reçue par la cellule. | contraire au réel | Fabrication liée à la jeunesse (`young_production`, en essai), puis sucre à l'échelle de la plante et ombre. |
| L'auxine coupe l'effet de la cytokinine partout (`ck_block`). | Dans la pointe de tige, l'auxine éteint ARR7 et ARR15 et renforce la réponse à la cytokinine ([Zhao 2010](https://www.nature.com/articles/nature09126)). L'opposition vaut dans la racine. Dans les jeunes organes, le frein est local : AHP6, déclenché par l'auxine ([Besnard 2014](https://ideas.repec.org/a/nat/nature/v505y2014i7483d10.1038_nature12791.html)). | contraire au réel dans la tige | Dans la tige, l'auxine lève les freins ; un inhibiteur mobile de type AHP6, fait là où l'auxine culmine, coupe localement. |
| La lecture « vers la voisine la plus riche » additionne les voisines (`pin_fair` 0) : la peau pompe vers l'intérieur. | Dans l'épiderme, PIN1 pointe vers des pics situés dans l'épiderme ([Jönsson 2006](https://www.pnas.org/doi/10.1073/pnas.0510457103), non vérifié). | contraire au réel (effet du calcul) | `pin_fair` à 1. |
| Canalisation : les pompes suivent le flux quand la cellule est riche. | Mitchison 1980 ; Bayer 2009 (non vérifié ici). | fidèle | Aucune. |
| La cytokinine est faite par les cellules éclairées (`ck_light`). | LOG4 dans l'épiderme L1 ([Chickarmane 2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3309735)) ; la lumière réveille WUS par la cytokinine ([Pfeiffer 2016](https://elifesciences.org/articles/17023)). L'apport principal vient de la racine par la sève. | approximation acceptable | Peau jeune, augmentée par la lumière perçue ; plus tard une source racinaire. |
| Cytokinine → relais (WUS) → lève les freins ; le relais passe de cellule en cellule. | [Leibfried 2005](https://www.doi.org/10.1038/nature04270), [Gordon 2009](https://ui.adsabs.harvard.edu/abs/2009PNAS..10616529G), [Yadav 2011](https://pmc.ncbi.nlm.nih.gov/articles/PMC3197201). | fidèle | Aucune. |
| Relais en interrupteur (`relay_steep` 4). | Effet de seuil de WUS (Perales 2016, non vérifié). | approximation acceptable | Garder. |
| La retenue (CLV3) n'est faite que par la peau qui tient du relais. | CLV3 est exprimé dans les cellules souches de la zone centrale, L1 et L2 surtout ([synthèse](https://pmc.ncbi.nlm.nih.gov/articles/PMC161677)), activé par WUS ([Yadav 2011](https://pmc.ncbi.nlm.nih.gov/articles/PMC3197201)). | approximation discutable | Fabrication par toute cellule à relais modéré, éteinte où il est fort (Perales 2016, non vérifié). |
| La retenue diffuse. | Peptide sécrété, mobile. | fidèle | Aucune. |
| Le relais garde les cellules jeunes. | WUS ne tient que les cellules souches ; le reste du dôme reste jeune par STM (non vérifié). | approximation | Plus tard, un signal de type STM. |
| Une forte dose d'auxine garde jeune (racine). | Gradients PLT (non vérifié ici). | fidèle | Aucune. |
| La jeunesse revient si les hormones reviennent. | Une cellule mûre se dédifférencie rarement (cal, blessure). | approximation douteuse | Mûrir vite, rajeunir très lentement, sauf tissus restés compétents. |
| Seuil de jeunesse pour se diviser. | La capacité de division se perd à la différenciation. | approximation acceptable | Aucune. |
| Division en travers du grand axe, avec hasard. | Règle d'Errera aléatoire (Besson et Dumais 2011, non vérifié). | fidèle | Aucune. |
| La réserve de graine garde jeune tout l'embryon. | Les sucres activent les méristèmes par TOR ([Xiong 2013](https://www.scilit.net/publications/efe71d344b8db1842931466db7bc3726)) ; l'embryon arrive polarisé, et la germination est d'abord un allongement sans division ([Gendreau 1997](https://pmc.ncbi.nlm.nih.gov/articles/PMC158305)). | béquille partielle | Réserve dans un organe (cotylédon) qui livre du sucre ; le sucre active seulement les cellules capables de se diviser. |
| Allongement : direction donnée par le flux d'auxine. | La direction suit les microfibrilles et les microtubules, alignés sur les contraintes mécaniques ([Hamant 2008](https://resolver.caltech.edu/CaltechAUTHORS:HAMsci08)). | cause différente | Direction alignée sur la tension subie ; l'auxine règle l'intensité. |
| Mécanique de particules : les cellules glissent et changent de voisines. | Les cellules végétales sont collées par leurs parois. | contraire au réel, assumé | À long terme, voisines fixes (modèle à sommets) ; en attendant, adhésion plus forte. |
| La pression freine la croissance (Lockhart). | Retour mécanique réel ([Hamant 2008](https://resolver.caltech.edu/CaltechAUTHORS:HAMsci08)). | approximation acceptable | Aucune. |
| Sol : frottement et dureté. | [Bengough 2011](https://discovery.dundee.ac.uk/en/publications/root-elongation-water-stress-and-mechanical-impedance-a-review-of/). | fidèle | Aucune. |
| Lumière atténuée dans le sol et par les cellules du dessus. | Beer-Lambert. | fidèle | Aucune. |
| L'auxine déclenche sa neutralisation (`burn`, GH3). | [Staswick 2005](https://pmc.ncbi.nlm.nih.gov/articles/PMC548830). | fidèle | Aucune. |
| Éteint : allongement dans le noir (`dark_stretch`). | Étiolement réel ([Gendreau 1997](https://pmc.ncbi.nlm.nih.gov/articles/PMC158305)). | fidèle, éteint | À rallumer quand l'auxine ne dépendra plus de la lumière. |
| Éteint : cytokinine faite selon l'auxine (`ck_production`). | Dans la tige, l'auxine freine plutôt sa fabrication (Nordström 2004, non vérifié). | contraire, éteint à raison | Aucune. |
| Éteint : la peau ne sent pas la gravité (`grav_skin`). | Plus proche du réel que le réglage actuel. | fidèle, éteint | Avec la première correction. |

## Suivi

- 2026-12-02 : corrigés dans la référence, les points 2 (`young_production`, `light_production`
  à 0), 3 (`auxin_lifts`, `ck_block` devenu l'effet AHP6) et 4 (`pin_fair=1`). La peau ne sent
  plus la gravité (`grav_skin=5`), première moitié du point 1. Détail : Feuille de route.
- 2026-12-02, point 1 en grande partie : graine née polarisée et polarité gardée
  (`seed_polarity`, `pin_rate=0.001`), grains lourds seulement là où l'auxine culmine
  (`statolith_half=3`). Reste : la racine plus courte qu'avec la béquille, l'endoderme de la tige
  non distingué, une graine couchée à essayer.

- 2026-12-02, racine : la lenteur des pompes (`pin_rate=0.001`) tenait lieu de mémoire et cassait
  le courant de la racine. Remplacée par des pompes qui tiennent leur place par elles-mêmes
  (`pin_hold=1`, `pin_rate=0.01`) : racine de 59 à 67 au lieu de 35. Mesure : `checks::budget`.

- 2026-12-02, graine couchée : la racine descend quelle que soit la pose de la graine (cap à 6 à 12°
  de la verticale). Reste du point 1 : les grains lourds construisent encore l'axe (sans eux, pas de
  racine, même avec la graine polarisée), et la coiffe pousse l'auxine vers le bas au lieu de la
  renvoyer de côté.

- 2026-12-02, point 5 mesuré : avec des pompes qui tiennent leur place, le flux d'auxine n'a plus de
  direction commune et les cellules de la tige s'allongent au hasard (grand axe vertical 0,5 contre
  0,8). La direction par le flux ne tenait que par un flux forcé à la verticale. À faire : mesurer
  dans le juge si les forces de contact portent une direction lisible.

- 2026-12-03, point 5, suite : une peau qui tient (`skin_hold`, `skin_reach`, éteints) devient
  tendue, plus autour de la tige qu'en long, comme dans le réel. La direction lue dans les contraintes
  (`stress_align`, éteint) ne passe pas le contrôle de la graine couchée : la contrainte lue par une
  cellule seule est du bruit de contact, il faut la lire comme un champ partagé entre voisines. La
  tenue de la peau est une attraction, donc une peau qui se contracte : trop forte, elle écrase
  l'embryon ; la version fidèle est une paroi qui ne tire qu'étirée et qui cède. Trouvé aussi :
  `rules::skin` manque quatre cellules de surface sur dix (elle sert à la retenue et à la gravité).
  Sources vérifiées en ligne ce jour : [Hamant 2008](https://resolver.caltech.edu/CaltechAUTHORS:HAMsci08)
  (les microtubules suivent la traction la plus forte ; le rapport de deux entre les tensions autour
  et en long n'a pas été retrouvé), Kutschera et Niklas 2007 (peau tendue qui retient la croissance,
  [résumé](https://agris.fao.org/search/en/records/65dfe86e4c5aef494fe69656)), Robinson et Kuhlemeier 2018
  ([résumé](https://boris.unibe.ch/116955)) ; pour les tissus internes, rien d'établi
  ([Bou Daher 2018](https://elifesciences.org/articles/38161.pdf)).

- 2026-12-03, point 5 corrigé dans la référence : chaque cellule garde une contrainte ressentie,
  partagée avec ses voisines (`stress_memory`, `stress_spread`), et sa direction d'allongement se
  détourne de sa plus forte traction (`stress_align=5`) ; le flux d'auxine ne règle plus la direction
  (`align=0`). Une graine couchée donne une tige aux cellules verticales (0,80 à 0,95). Réserve : la
  direction vient surtout de la compression du dedans, que la littérature lue n'établit pas ; la
  tenue de la peau n'y change rien. Détail : Feuille de route.

- 2026-12-03, tenue de la peau : devenue une paroi qui ne tire qu'étirée et qui cède (`skin_firm`,
  `skin_yield`). Elle n'écrase plus l'embryon et se tend plus autour de la tige qu'en long, mais ne
  rend pas la plante meilleure : laissée éteinte (`skin_hold=0`).

- 2026-12-03, organes : la réponse propre au flanc existe (`bud_rate`, éteinte) ; mesurée, elle
  s'allume surtout dans la peau de la racine et au pied de la plantule. Il manque la cause qui
  distingue le flanc d'une pointe de tige ; la réserve de graine qui rend tout l'embryon jeune y
  contribue.

- 2026-12-03 (soir), organes : sources lues, la peau ne répond à l'auxine que si elle entend la
  cytokinine ([Yoshida 2011](https://europepmc.org/article/MED/21724835)) et le relais retient la
  réponse au centre ([Ma 2019](https://pmc.ncbi.nlm.nih.gov/articles/PMC6841675/)). Codé dans
  `bud` (toujours éteint) : plus rien ne s'allume dans la racine ni au pied. La réserve n'était pas
  la cause ; elle couvre ici la formation de l'embryon, où tout se divise dans le réel aussi
  ([Xiong 2013](https://pmc.ncbi.nlm.nih.gov/articles/PMC4140196/) : le sucre réveille des
  méristèmes déjà posés, il ne rajeunit rien). Reste : aucun organe ne sort (taches trop petites).

- 2026-12-03 (soir), pointe de tige : dans le réel son centre est riche en auxine et y répond peu
  ([Galvan-Ampudia 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC7205470/)) ; dans le modèle elle
  ne vivait que vidée de son auxine. Corrigé dans la référence : le relais retient la réponse à
  l'auxine (`relay_dulls=1`, coupure de la cytokinine comprise). Codé, éteint : les pompes portées
  à proportion de l'auxine répondue (`pin_half`, [Vieten 2005](https://europepmc.org/article/MED/16192309)).
  Contraire au réel, restant : toute cellule de la pointe est pleinement orientée et expédie son
  auxine, donc la pointe reste vide (0,1 à 0,7) ; dans le réel le dedans de la pointe n'est pas
  orienté.

- 2026-12-03 (nuit), pointe de tige, suite : codées et éteintes, cinq règles tirées du réel. Les
  filles portent une part de leurs pompes sur leur paroi neuve (`pin_plate`,
  [Men 2008](https://europepmc.org/article/MED/18223643)) ; seul le dedans porte ses pompes selon
  l'auxine répondue, la peau les porte toutes (`pin_half`, Reinhardt 2003) ; les pompes se tournent
  vers les voisines qui répondent (`pin_heeds`, Bhatia 2016) ; la paroi ramollit sous la peau
  (`wall_soft`, Peaucelle 2011) ; la peau reprend l'auxine des parois (`skin_takes`, Bainbridge
  2008). Mesuré sur quatre graines : le centre de la pointe devient quatre fois plus riche que son
  flanc, comme dans le réel, mais la peau se vide dans le dedans, à l'inverse du réel, et une
  graine sur quatre perd sa pointe. Rien d'adopté. Contraires au réel, restants : un seul signal
  (le relais) tient la pointe jeune et retient sa réponse à l'auxine, donc la pointe n'a pas de
  flanc jeune qui réponde ; rien ne garde les pompes de la peau dans la peau.

- 2026-12-09, ménage : supprimées du code les règles réfutées ou sans effet mesuré (direction par le
  flux `align`, cytokinine faite selon l'auxine `ck_production`, tenue de la peau, `pin_plate`,
  `pin_heeds`). Méthode changée pour sortir de la boucle des organes : un système neuf se met au
  point sur un banc réduit avant la plante entière, avec une limite de trois essais ; les taches de
  la pointe partent de Smith 2006 (peau seule), ce qui suppose d'emblée ce que le réel fait et que
  le modèle n'avait pas : les pompes de la peau restent dans la peau. Prochain système, la cause
  manquante la plus en amont : vaisseaux et sève (cytokinine montée de la racine, sucre). Détail :
  Feuille de route, « Décidé ».

## Les cinq à corriger d'abord (par effet probable sur la plante)

1. La gravité sentie partout : elle crée tout l'axe tige-racine, alors que le réel s'appuie sur une
   polarité transmise et sur quelques cellules spécialisées.
2. L'auxine faite selon la lumière reçue : sens inversé (l'ombre en fait faire plus) et sources au
   mauvais endroit. Correction en essai : `young_production` (journal du 2026-12-02).
3. `ck_block` dans la tige : le réel fait l'inverse, et c'est cette règle qui perd la pointe quand
   `pin_fair` est allumé.
4. La peau qui pompe vers l'intérieur (`pin_fair` 0) : effet du calcul, il empêche les taches du
   flanc, donc les feuilles.
5. La direction d'allongement donnée par le flux d'auxine : dans le réel, les contraintes
   mécaniques la fixent ; cause possible de la tige qui s'évase (non mesuré).

Ensuite : la réserve de graine qui rend tout l'embryon jeune sans structure de départ.

Les corrections 1 et 2 risquent de défaire l'équilibre actuel des réglages, déjà étroit ; la 3 et
la 4 peuvent s'essayer ensemble sur le banc.
