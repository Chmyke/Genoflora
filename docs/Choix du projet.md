# Choix du projet

Tenu par Claude (skill `remise-en-question` et règle du socle). Seul le cœur est une
contrainte ; un choix « pour avancer » se conteste librement. Séance de remise en question du
2026-12-21 : après quatre lots bloqués sur la mémoire de l'identité de méristème.

## Cœur

1. Genoflora fait pousser une plante en trois dimensions à partir de cellules qui portent toutes
   le même pseudo ADN.
2. La forme de la plante n'est écrite nulle part : elle émerge de ce que chaque cellule sent
   autour d'elle et de ce qu'elle fait en réponse.
3. Seules des causes locales réelles entrent dans les règles : on ne code jamais un résultat
   visible, aucun chiffre observé dans la nature ne sert à construire, et aucune règle ne donne
   à un signal un rôle qu'il n'a pas dans le réel pour qu'un résultat arrive plus vite.
4. Le but est le réalisme : la plante doit ressembler à une vraie, et cette ressemblance se
   mesure après coup, jamais en la visant dans une règle.
5. La vie commence par un embryon déjà organisé, enfoui dans le sol, qui doit lever comme une
   vraie graine.
6. C'est un délire numérique plus qu'une recherche : ni jeu, ni fond d'écran.

- Cellules au même pseudo ADN, forme émergente · design · Mickaël · 2026-12-21
- Causes locales réelles seulement, jamais de béquille · design · Mickaël · 2026-12-21
- Réalisme mesuré après coup · design · Mickaël · 2026-12-21
- Embryon organisé enfoui qui lève · design · Mickaël · 2026-12-21

## Pesé

- Règles écrites par molécule nommée (auxine, cytokinine, relais WUS, retenue CLV3, sucre et
  TOR, STM), gardées contre un réseau de gènes générique : lisibles cause par cause, le blocage
  vient du réglage · code · Mickaël · 2026-12-21
- Juge CPU qui vérifie la carte cellule par cellule · code · Mickaël · 2026-12-21
- Simulation déterministe · code · Mickaël · 2026-12-21
- Lumière d'un ciel diffus qui traverse le tissu, ombre propre · design · Mickaël · 2026-12-21
- Cellules ellipsoïdes libres, gardées contre les parois partagées (moteur à refaire) et les
  sphères à ressorts · code · Mickaël · 2026-12-21

## Pour avancer

- Le génome est réglé par une évolution sous pression physique (sucre mis en réserve), avancée
  maintenant, plutôt qu'à la main lot par lot : quand elle bloque, elle désigne la cause qui
  manque · code · Mickaël · 2026-12-21
- Le réalisme se juge aussi par un canon d'expériences classiques (décapitation, plante couchée,
  lumière de côté, mutants), en plus des sept cibles de silhouette ; il ne sert jamais à
  sélectionner · design · Mickaël · 2026-12-21
- Ordre : la boucle d'évolution, puis le canon d'expériences, puis la pointe et les feuilles
  reprises avec eux · design · Mickaël · 2026-12-21
- États de cellule continus à interrupteurs à mémoire · code · Mickaël · 2026-12-21

## Écarté

- Grille de voxels : ses cases impriment leurs angles dans la plante · code · Mickaël ·
  2026-12-21
- Temps réel sans horloge globale : des semaines par levée, aucune recherche de cause possible ·
  code · Mickaël · 2026-12-21

## Journal des décisions

### Pression évolutive (2026-12-11, pour avancer)

Le génome (`Params`) ne se règle plus seulement à la main : il évoluera sous des pressions
physiques, comme dans la nature, où c'est la sélection qui a donné leur forme aux plantes.

- Le score est une grandeur physique subie par la plante (sucre net mis en réserve à la fin de
  sa vie, qui tient lieu de descendance), jamais une ressemblance à une plante réelle. La
  ressemblance se mesure après coup, comme pour le reste.
- L'évolution n'explore que ce que les règles permettent : elle complète la recherche des causes
  manquantes, elle ne la remplace pas. Quand elle bloque, c'est le signe qu'une capacité de
  cellule manque.
- Chaque génome gagnant passe les contrôles chiffrés du juge (l'évolution exploite les failles
  du simulateur).
- Ordre retenu (A1) : d'abord l'ombre que la plante se fait à elle-même et le coût des
  cellules, puis la boucle d'évolution. Viendront ensuite la concurrence entre plantes voisines,
  la mécanique (poids contre rigidité), le sol, puis les accidents et les herbivores.

### Ombre propre : un ciel diffus, proche exact et grille au loin (2026-12-11, pour avancer)

La lumière vient d'un ciel couvert, échantillonné en neuf directions (le zénith et huit autour),
et traverse le tissu (Beer-Lambert). Elle remplace l'ombre des seules voisines directes. Les
cellules qui touchent la cellule éclairée sont traversées exactement (la corde du rayon dans
chacune) ; au-delà, une grille de densité de tissu compte le reste. Écarté : un rayon vertical
seul (les flancs d'une tige deviendraient noirs), les deux mécanismes côte à côte (deux physiques
pour une même cause) et la grille seule (elle éclairait l'intérieur du tissu deux à cinq fois
trop, son grain étant plus gros qu'une cellule).

Décisions prises seul, à réviser au besoin :

- Le voxel fait deux rayons de division ; la portée exacte va jusqu'à la diagonale d'un cube de
  cellules en division (2·√3·r_div), le compte lointain commence deux voxels au-dessus, avec un
  fondu d'un rayon entre les deux pour qu'aucune cellule ne compte deux fois.
- La lumière est absorbée jusqu'à la paroi de la cellule (`reach` fois son ellipsoïde), là où
  elle touche ses voisines : elle ne passe pas entre les cellules.
- `shade` garde sa valeur (3) et change de sens : l'épaisseur d'une cellule en division de tissu
  plein divise la lumière par e³, là où avant chaque voisine posée dessus la divisait par e³.
- Une cellule ne s'ombre pas elle-même.
- Le ciel suit la gravité : s'il penche, le ciel penche avec.

Mesure (2026-12-11) : avec cette lumière, la plante par défaut pousse en dôme et remplit toute sa
capacité au lieu de faire une tige. L'ancienne version fait le même dôme dès que son ombre passe
de 3 à 1,5 : sa tige ne tenait que parce qu'une cellule ayant une voisine en biais au-dessus
d'elle était presque dans le noir. Renforcer la nouvelle ombre (6, 12) n'y change rien : des
flancs éclairés suffisent à faire proliférer toute la surface. La cause manquante est donc ce
qui, dans le réel, empêche un flanc éclairé de proliférer. Travail sur la branche `ombre-propre`,
non fusionné tant que ce n'est pas tranché.

Mesure de la cause (2026-12-13, sonde `flank`) : le flanc est tenu jeune par le relais, appelé
par la cytokinine de toute cellule éclairée et par le sucre (TOR), partout ; ni l'auxine (absente
du flanc) ni la perte de compétence (jamais amorcée) n'agissent. Rien ne distingue la peau du
sommet de celle du flanc. Détail dans la Feuille de route, « Ombre propre : ce qui tient le flanc
jeune ».

Décisions de Mickaël (2026-12-13) : fusionner `main` (les ébauches ne naissent pas sous le ciel,
le relais retient la réponse du flanc), puis un repère de peau (Gruel 2016, `skin_represses`,
juge et carte, éteint). Trois essais, aucun adopté : un premier foyer de relais au sommet au pas
4000, puis le sucre (TOR) entretient le relais au cœur du flanc.

Décision de Mickaël (2026-12-13) : le sucre converge avec la cytokinine sur TOR (`tor_gates`,
juge et carte, éteint). Deux essais, aucun adopté : la pointe vit de la réserve de la graine, puis
meurt de faim ; aucun organe source ne la nourrit à la germination.

### La graine porte un embryon déjà organisé (2026-12-13)

Constat : après deux semaines de lots sur l'auxine et les organes, la plante reste un cylindre
trapu (hauteur sur largeur environ 3), enfoui aux trois quarts. Une vraie plantule est un fil.

Choix de Mickaël (A2, entre trois pistes : allongement d'abord, embryon organisé, feuille ou
branche) : la plante part d'un embryon déjà organisé, comme une vraie graine. La mère a fait
l'embryon : hypocotyle, cotylédons, radicule, pointe de tige et pointe de racine sont posés,
et la germination est d'abord un allongement de ce qui existe déjà (Gendreau 1997).

- Ce qui reste émergent : tout ce qui pousse après la graine (tige, feuilles, racines,
  tropismes). La forme de l'embryon est un état de départ, pas une règle de croissance.
- But lointain inchangé : l'embryon devra un jour émerger lui-même de cellules germinales
  (« Après les graines », Feuille de route).
- Reste à concevoir avec Mickaël : ce que l'embryon porte (positions, identités de cellules,
  polarité, réserves), à quelle taille, et la mesure de silhouette qui jugera les lots.
- Comment annuler : revenir à la graine boule (`seed_*` actuels) ; rien n'est encore codé.

### Les organes attendent l'embryon organisé (2026-12-15, pour avancer)

Choix de Mickaël (A2, entre la compétence de l'ébauche en interrupteur, attendre l'embryon, ou
mettre les organes de côté) : le chantier des organes reprend quand la graine aura un dedans.
La peau qui ne fait pas de relais (`relay_inner`, cause réelle du plafond de la réponse au pic)
tue une graine faite de seules cellules de surface ; l'embryon organisé la rendra essayable.
Restent alors, dans cet ordre : `relay_inner` sur l'embryon, puis la compétence de l'ébauche en
interrupteur (la boucle de `bud` qui fuit dans une feuille). Détail : Feuille de route, « Lever le
plafond ».

### Une identité de méristème qui se tient seule (2026-12-16, pour avancer)

Constat (Feuille de route, « Le sucre réveille l'embryon entier ») : la porte du sucre
(`tor_gates`) empêche l'embryon de rajeunir en entier, mais la pointe de tige enterrée perd
alors son identité, qui ne se tient pas sans signal (`identity_self` 0,2 sous `commit_half` 0,3).

Choix de Mickaël (A1, entre la mémoire d'identité, attendre l'allongement de l'embryon, ou
adopter la porte seule) : essayer une mémoire au-dessus du seuil (STM s'entretient seul ; au
noir, la pointe est au repos mais reste un méristème), sur l'embryon puis sur la plantule au
ciel. Risque suivi : un flanc devenu méristème qui le reste, que l'ébauche doit alors en sortir.
Comment annuler : `identity_self` revient à 0,2.

### Le ciel entre dans `main`, les tests de tige deviennent des cibles (2026-12-16)

Constat : sous la vraie lumière, aucun génome ne fait encore de tige (meilleur candidat, hauteur
sur largeur 1,5 au lieu de 2,5) ; les sept tests de tige d'`emergence.rs` ne tenaient que par la
fausse ombre. Choix de Mickaël (A1, entre fusionner avec des cibles, garder la branche à part
jusqu'au retour de la tige, ou rebaser les seuils sur le candidat) : fusionner maintenant ; les
tests restent tels quels mais deviennent des cibles (module `target`), rapportées atteintes ou
non par `check.ps1` sans le rendre rouge. Tout le travail suivant se fait sous le ciel.
Comment annuler : sortir les tests du module `target` (le check redevient rouge) ou revenir avant
la fusion.

### La plantule de banc adopte les règles de la levée (2026-12-17)

Choix de Mickaël (« ok, fais la suite », à la question d'adopter les règles de la levée) :
`checks::seedling()` reçoit `tor_relay=0 tor_gates=1 identity_self=0.6 dark_stretch=4
wall_hardens=0.0001 wall_longest=6 tor_auxin=1 tor_auxin_half=0.3 pif_stretch=0.5
slide_drag=0.9` (chaîne prête : `sorties/ombre/bench3.txt`, hors dépôt). Les trois premiers
réglages n'étaient pas nommés dans la question mais les quatre règles ont été mesurées avec eux :
pris pour avancer. L'embryon (`embryo=1`) n'est pas adopté : c'est le lot 4 du plan de
l'embryon, décision à part. Les valeurs par défaut de `Params` ne changent pas.
Comment annuler : rendre à `seedling()` ses valeurs d'avant (`tor_relay=1`, `identity_self=0.2`,
sans les autres).

### La plantule de banc part de l'embryon, ses cotylédons sont des organes (2026-12-17, pour avancer)

Consigne de Mickaël : « prends la décision qui te semble la meilleure et enchaîne ». Décidé :
`embryo=1` et `organ_silences=1` dans `checks::seedling()`. Raisons : l'embryon est le départ
réel et la graine ronde ne pousse plus bien sous les règles adoptées ; les cotylédons qui
prennent l'identité de méristème sont une erreur mesurée, corrigée par une cause réelle.
Comment annuler : retirer ces deux réglages de `seedling()`.

### La mémoire de l'identité de méristème passe par la cytokinine (2026-12-19)

Question posée à Mickaël après le lot « Des ébauches qui deviennent organes » : les bosses du
flanc sont des cellules de tige réveillées, qui gardent l'identité de méristème parce que sa
mémoire (`identity_self`) se tient seule dans chaque cellule. Choix (A1) : la mémoire de STM ne
vaut que là où la cytokinine est entendue (boucle STM et cytokinine, Jasinski et al. 2005, Yanai
et al. 2005), plutôt qu'une extinction à l'allongement (A2) ou que de lever d'abord le plafond
des ébauches (A3). Elle touche la pointe enterrée et la racine, à garder par leurs propres causes.

### Deux identités de méristème, de tige et de racine (2026-12-19)

Question posée à Mickaël après le lot « La mémoire de l'identité par la cytokinine » : la mémoire
par la cytokinine éteint la pointe enterrée et la pointe de racine, parce que le modèle n'a
qu'une identité de méristème pour les deux. Choix (A1) : l'embryon pose une identité de tige et
une de racine, exclusives et héritées ; la tige tient sa mémoire par la cytokinine, la racine par
l'auxine. Écartés : une seule identité tenue par l'une ou l'autre (A2), l'extinction à
l'allongement (A3).

### La cytokinine active est faite à la pointe (2026-12-21)

Question posée à Mickaël après le lot « Deux identités de méristème » : la mémoire relit une
cytokinine que toute cellule éclairée fait et qui porte loin ; faible, la pointe s'éteint, forte,
toute la tige reste méristème. Choix (A1) : chercher la cause dans la cytokinine elle-même, dont
la forme active est faite au sommet (LOG4 de l'épiderme) et vit peu, plutôt qu'un interrupteur
raide propre à la cellule (A2) ou que de revenir aux ébauches par un autre bout (A3).

### La mémoire de STM se tient par le relais (2026-12-21)

Question posée à Mickaël après le lot « La cytokinine faite par la peau jeune » : trois lots de
suite donnent le même tout-ou-rien, une mémoire tenue par un signal qui diffuse s'éteint ou
envahit la tige. Choix (A1) : l'identité de tige se tient là où la cellule porte le relais (WUS),
motif déjà borné par la retenue (CLV3) ; STM et WUS se tiennent ensemble (Su et al. 2020).
Écartés : la retenue qui éteindrait directement la mémoire (A2, CLV3 n'agit pas sur STM),
laisser la mémoire (A3).
