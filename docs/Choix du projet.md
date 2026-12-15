# Choix du projet

## Pression évolutive (2026-12-11, pour avancer)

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

## La graine porte un embryon déjà organisé (2026-12-13)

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

## Les organes attendent l'embryon organisé (2026-12-15, pour avancer)

Choix de Mickaël (A2, entre la compétence de l'ébauche en interrupteur, attendre l'embryon, ou
mettre les organes de côté) : le chantier des organes reprend quand la graine aura un dedans.
La peau qui ne fait pas de relais (`relay_inner`, cause réelle du plafond de la réponse au pic)
tue une graine faite de seules cellules de surface ; l'embryon organisé la rendra essayable.
Restent alors, dans cet ordre : `relay_inner` sur l'embryon, puis la compétence de l'ébauche en
interrupteur (la boucle de `bud` qui fuit dans une feuille). Détail : Feuille de route, « Lever le
plafond ».
