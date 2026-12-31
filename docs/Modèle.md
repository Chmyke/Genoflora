# Le modèle

Comment la plante pousse depuis la refonte du 2026-12-24 et le lot des feuilles du 2026-12-25. Un seul
moteur, `crates/geno_plant` ; la vue `crates/geno_view` lit les cellules et ne les modifie jamais.
Aucune règle ne décrit une forme.

## Un pas de la vie de la plante

| Ordre | Fichier | Ce qui se passe |
|---|---|---|
| 1 | `light.rs` | Un ciel couvert (sept directions) éclaire la peau ; le sol et la plante elle-même l'arrêtent. Tous les quatre pas. |
| 2 | `signals.rs` | Chaque cellule fabrique, perd et passe huit signaux à celles qu'elle touche. |
| 3 | `fate.rs` | Chaque cellule lit ce qu'elle porte et ce que ses voisines lui montrent, puis mûrit, fonde un organe, grandit ou se divise. |
| 4 | `mechanics.rs`, `solve.rs` | Les parois ont grandi : tout le tissu prend la forme où elles tirent le moins. |
| 5 | `plant.rs` | Le sucre fait par la peau éclairée, selon la surface qu'elle étale vraiment, et celui que la croissance a coûté sont comptés. |

`tissue.rs` tient les cellules et leurs divisions, `embryo.rs` pose l'embryon de la graine,
`genome.rs` donne les gènes avec leur explication (un gène se change sur la ligne de commande,
`nom=valeur`), `measure.rs` mesure la plante après coup : aucune règle ne le lit.

## Le tissu

- Une cellule est **collée** à ses voisines. Elle n'en change que par une division, jamais en
  glissant. Chaque paroi est connue des deux cellules, chacune dans son propre repère.
- La croissance allonge les parois. L'équilibre est cherché d'un coup pour toute la plante
  (gradient conjugué, aidé par des blocs rigides de cellules, à partir du mouvement du pas d'avant) : ce
  qui se passe à un bout arrive à l'autre dans le même pas. Le tissu ne va jamais vers un état plus tendu.
- Les parois jeunes **cèdent** : elles prennent une part de la forme imposée, puis se figent avec l'âge.
  Autour du pied d'un organe, celles de la tige ne cèdent presque pas : le pied reste court. Dans
  l'organe, des fibres les retiennent d'une face à l'autre.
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
| Un jeune organe retient les cellules voisines d'en fonder un autre : c'est ce qui laisse de la tige nue entre deux étages | AHP6, inhibiteur mobile | [Besnard 2014](https://pmc.ncbi.nlm.nih.gov/articles/PMC4091322), résumé lu |
| Autour du pied d'un organe, la tige grandit peu, cède peu et entend moins l'auxine | Frontière CUC et LOB, qui retient le brassinostéroïde | [Bell 2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3529045) |
| L'auxine relâche les parois de la tige et de la feuille, qui s'allongent plus vite là où elle s'amasse | Parois des ébauches assouplies par l'auxine | [Sassi 2014](https://hal.archives-ouvertes.fr/hal-01074821) |
| Deux faces par organe, réglées par le côté qui regarde la pointe, puis gardées à parts égales par un signal mobile | HD-ZIPIII et KANADI, petits ARN mobiles | [Skopelitis 2017](https://pubmed.ncbi.nlm.nih.gov/29107557), résumé lu |
| Des fibres tendues d'une face à l'autre empêchent les parois de céder dans l'épaisseur | Cellulose guidée par les microtubules, qui garde la feuille plate | [Zhao 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC7575199), résumé lu |
| La rangée de feuille collée à la tige reste courte le long de celle-ci, dont elle lit le sens chez ses voisines (`foot_tight`) | Cellules de frontière, étroites dans le sens de la tige ; le dosage est notre choix | souvenir |
| Une cellule de feuille qui ne se divise plus gonfle : sa paroi se relâche, elle grandit deux fois plus vite et cède d'autant à ce qui la tire (`leaf_swells`) ; la frontière du pied l'en retient | Passage de la division à l'expansion, d'où vient l'essentiel de la taille d'une feuille | [Zhang 2011](https://pmc.ncbi.nlm.nih.gov/articles/PMC3042916), extrait lu ; le facteur deux est notre choix |
| Le pied d'un organe garde ses cellules jeunes (`foot_holds`) et la lame étroite (`foot_half`) : la feuille s'allonge par le pied | Pétiole ; les divisions s'arrêtent à distance du pied, tenue par un signal mobile (KLU) | [Kazama 2010](https://www.pubmed.gov/20657185/), [Anastasiou 2007](https://jeti.uni-freiburg.de/papers/Anastasiou_et_al_2007.pdf), résumés lus |
| Grains lourds dans les cellules qui s'allongent : l'auxine descend, la tige se redresse ; la feuille en a moins et se relève doucement | Statolithes ; dans une vraie feuille, l'effet se voit surtout au noir | [Friml 2002](https://www.doi.org/10.1038/415806A), [Mano 2006](https://doi.org/10.1093/pcp/pci237), résumé lu |
| Dans la racine, seule la pointe sent la pesanteur et pousse l'auxine vers le bas (`pin_cap`) ; la peau la remonte vers les cellules qui s'allongent (`pin_back`), qu'elle freine | Columelle, PIN2, coiffe latérale et épiderme | [Swarup 2005](https://www.doi.org/10.1038/NCB1316), résumé lu |
| L'auxine descend par le cœur de la racine jusqu'à la pointe (`pin_down`) : sans cela, la peau vide la pointe | « Fontaine inversée », PIN1 | `docs/Modèles scientifiques de plantes.md` |
| Le centre de la racine tient là où l'auxine s'accumule (`centre_auxin`) ; le bout de la radicule en porte dès la graine | Le maximum d'auxine et PLETHORA placent la niche de la racine | `docs/Modèles scientifiques de plantes.md` (Grieneisen 2007, Mähönen 2014) |
| Plus une cellule qui s'allonge porte d'auxine, plus vite elle la détruit (`auxin_sheds`, `auxin_sheds_stem`) | L'auxine active DAO1 et GH3, qui la détruisent | [PNAS 2016](https://eprints.whiterose.ac.uk/id/eprint/105605/), extrait lu |
| Une racine ou une tige courbée se redresse : la peau du côté creux s'allonge plus (`straightens`, `straightens_stem`) | Dans la racine, redressement sans inversion de l'auxine ; que la peau en soit l'acteur, et la même voie dans la tige, sont nos choix | [PMC5826749](https://pmc.ncbi.nlm.nih.gov/articles/PMC5826749), extrait lu |
| Une cellule de feuille sent la courbure de son axe et la corrige par ses pompes | Proprioception ; montrée sur des tiges et une feuille composée | [Bastien 2013](https://hal.inrae.fr/view/index/identifiant/hal-00964714), [Rivière 2020](https://www.biorxiv.org/content/10.1101/2020.02.27.967513v1.full.pdf+html), résumés lus |
| À l'obscurité la tige s'allonge plus et mûrit moins vite | Étiolement (PIF) | [Gendreau 1997](https://pmc.ncbi.nlm.nih.gov/articles/PMC158305) |
| Sortie de la pointe, une cellule cesse tôt de se diviser, puis s'allonge vite en se gonflant d'eau, ce qui coûte peu de sucre (`divide_until`, `divide_root`, `sugar_water`) | Zone d'élongation : l'hypocotyle s'allonge sans ajouter de cellules | [Gendreau 1997](https://pmc.ncbi.nlm.nih.gov/articles/PMC158305) |
| Au noir, la tige s'allonge depuis sa base : une cellule qui sent encore la pointe attend (`tip_holds`) | L'allongement monte de la base vers le haut au noir, partout à la fois au jour | [Gendreau 1997](https://pmc.ncbi.nlm.nih.gov/articles/PMC158305), résumé lu ; l'acteur est supposé |
| La racine s'accroche à la terre peu à peu, en mûrissant | Poils absorbants, qui ne poussent qu'après la zone d'élongation | souvenir |
| La terre cède facilement en surface, de moins en moins en profondeur (`soil_packs`) | Elle se tasse sous son propre poids | souvenir |
| Une cellule écrasée ne grandit plus, une cellule plus serrée que ses voisines leur prend de la place | Lockhart | souvenir |

État de départ, pas une règle : l'embryon est posé replié (`seed_fold`), comme [un embryon mûr](https://pmc.ncbi.nlm.nih.gov/articles/PMC6941128/figure/ijms-20-06120-f001).
La graine se tourne et s'incline au hasard (`lies`), comme elle tombe.
La crosse qui sort de terre, son redressement et l'ouverture des cotylédons viennent des règles ci-dessus.

« Souvenir » : cause connue, source pas rouverte. « Non vérifié » : lien repris d'un ancien document.

## Ce que le modèle ne sait pas encore faire

- Refaire une pointe : ni branche, ni racine latérale, ni fleur, ni graine.
- Faire circuler : le sucre est un pot commun, il n'y a ni vaisseaux, ni nervures, ni eau.
- Peser : la gravité n'est qu'un signal, la plante ne plie pas sous son poids.
- Changer de lumière : ciel couvert immobile, ni jour ni nuit, ni saison.
- Mourir et muter.

## Leçons payées cher

- **Deux sens qui passent par le même signal s'annulent.** Pesanteur et courbure tournaient les mêmes pompes à
  auxine : la seconde défaisait ce que la première venait de faire, et une racine à l'envers montait tout droit.

- **Une cellule longue n'est pas une boule.** Voisinage, pompes, trous et dessin des parois se mesurent selon
  ses proportions (`Cell::squash`). Mesurés comme pour une boule, la racine paraissait hérissée et trouée.
- **Casser une règle dans une copie du code, jamais sur place.** Un fichier remis avec son ancienne date n'est
  pas recompilé : une vérification entière a tourné avec la règle encore coupée.

- **Avant d'inventer une règle pour un organe, essayer celle qu'une autre partie suit déjà.** Trois
  gènes propres aux feuilles (avance d'une face, inversion, redressement) ne les empêchaient pas de
  s'enrouler autour de la tige. Leur donner la règle de la tige l'a fait, et a rendu les trois inutiles.
- **Regarder d'au-dessus.** De côté, des feuilles enroulées passaient pour un fouillis ; vues d'en haut
  (`pitch=80`), elles partaient de travers dès leur naissance, parce qu'un côté recevait plus d'auxine
  que l'autre. La vraie feuille connaît la même inégalité
  ([Chitwood 2012](https://pubmed.ncbi.nlm.nih.gov/22722959/), résumé lu).
- **Un signal doit se perdre par chaque paroi où il se prend.** Celui du pied des feuilles recevait de la
  tige sans rien lui rendre : il a grandi sans fin et figé toute la plante au pas 370, sans un mot. Un
  test le garde.
- **Une règle ajoutée se juge en la retirant, et sur huit graines.** Les fibres semblaient amincir la
  feuille ; sans elles, elle est tout aussi mince, mais la plus grande est presque deux fois plus grosse.
  Sur une graine, le hasard suffit à faire croire l'un ou l'autre. `tools/Bench.py` fait cette mesure.

- **Une seule cellule mal tenue peut arrêter toute la plante.** L'équilibre n'accepte un pas que si
  la tension totale baisse. Un déplacement bridé à la main sur trente cellules la faisait monter, et
  43 000 autres ne bougeaient plus. On ne corrige jamais après coup le résultat du solveur.
- **Un creux dans le tissu vient des règles, pas du réglage.** Éloigner une cellule du bord d'un trou
  l'agrandit. Il a fallu que la cellule gonfle vers le vide.
- **Une feuille doit grandir plus vite que la pointe qui la porte.** Sinon la pointe l'avale et elle
  reste une crête épaisse sur la tige.
- **Vérifier l'état de départ, pas seulement l'arrivée.** Pendant une journée, les cotylédons
  dépassaient du sol dès le premier pas : la graine ne levait pas, elle était déjà levée. Un test le
  garde maintenant.
- **Regarder une coupe avant de régler.** Les chiffres d'ensemble étaient bons quand la racine était
  creuse.
