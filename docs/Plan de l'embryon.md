# Plan de l'embryon, lot 1 : l'embryon posé

Design : `docs/Embryon de la graine.md`. Branche `embryon`, worktree `Genoflora-embryon`, partie
de `main`. Exécution par Claude dans la session (pas de sous-agent par tâche), relecture neuve de
la branche à la fin.

But : la plante peut partir d'un embryon décrit par parties dans le génome ; on voit ce que les
règles actuelles (plantule de banc) en font, sur planche et GIF.

## Contraintes globales

- Juge d'abord, chiffres d'abord ; déterministe (aléa tiré de `p.seed` par `hash`), pas de
  `HashMap`, pas d'`unwrap` en logique, pas d'`unsafe`.
- Aucun chiffre d'une espèce dans les valeurs par défaut ; tailles choisies pour la carte.
- Graine boule inchangée quand `embryo = 0` (défaut) : tous les tests actuels restent au bit près.
- Code et commentaires en anglais, doc en français, pas de tiret long.
- `check.ps1 -Quick` vert à chaque tâche, `check.ps1` complet en fin de lot.

## Points à surveiller (non couverts par un test de tâche, relus à la fin)

1. Embryon couché (`seed_tilt` 90) : tout reste enterré, l'axe et les pompes suivent la pose.
2. Réglages extrêmes (cotylédons nuls, axe d'une cellule de rayon) : pas de panique, embryon réduit.
3. Capacité trop petite pour l'embryon : erreur claire, pas de troncature silencieuse.
4. Étiquette d'origine après des milliers de divisions sur la carte : toujours un entier exact.
5. Vue et sondes : `embryo=1` passé en clé change bien l'état de départ partout.

## Tâche 1 : l'étiquette d'origine

Fichiers : `geno_sim/src/cells.rs`, `rules.rs` (`finish`, `divide`, aide de test `cell`),
`bonds.rs` (aide de test `ball`), `checks.rs` (`Gap`, `gap_to_judge`), `geno_gpu/src/lib.rs`
(`write_cells`, `read_cells`), `geno_gpu/shaders/common.wgsl` (doc de `Life`), `step.wgsl`
(écriture de `life_out`), `geno_gpu/tests/against_judge.rs`.

- `Cell::origin: u32` et `Cells::origin: Vec<u32>` (défaut 0, « aucune partie »), dernier champ.
  Lu par aucune règle ; `finish` le recopie, `divide` le donne aux deux filles.
- Sur la carte : flottant exact dans la voie libre `Life.e.w` ; `step.wgsl` le recopie
  (`mine.e.w`) au lieu d'écrire 0 ; `divide.wgsl` copie déjà tout `Life`.
- Tests : `a_division_gives_both_daughters_the_origin_of_their_mother` (juge) ; dans
  `the_bench_seedling_lives_like_on_the_judge`, `start.origin[i] = (i % 6) as u32` et
  `Gap::origin` (nombre de cellules dont l'origine diffère) égal à 0.

## Tâche 2 : la plantule de banc en code

Fichier : `geno_sim/src/checks.rs`.

- `pub fn seedling() -> Params` : `Params::default()` plus la plantule de banc de la Feuille de
  route à ce jour (`photo=0.004 growth_cost=0.12 sugar_spread=0.01 tor_young=1 relay_young=1
  tor_relay=1 commit_half=0.3 commit_steep=4 restraint_dual=1 plastid_young=0.2
  identity_rate=0.01 identity_self=0.2 vein_rate=0.01 vein_half=0.3 vein_pumps=2 sugar_flow=0.1
  sap_rounds=8 made_cytoplasm=1 pin_axis=1 skin_flat=1 skin_takes=2`).
- Test : `the_seedling_is_the_default_genome_plus_the_bench_keys` (quelques champs lus).

## Tâche 3 : l'embryon posé dans le juge

Fichiers : `geno_sim/src/embryo.rs` (neuf), `params.rs`, `cells.rs`, `lib.rs`.

- Réglages (f32, setter par nom, unités : diamètres de cellule de pose) : `embryo` (0 : graine
  boule), `embryo_root` 6, `embryo_hypocotyl` 12, `embryo_radius` 3, `embryo_tip` 2,
  `embryo_cotyledon` 6, `embryo_cotyledon_width` 4, `embryo_cotyledon_thick` 2,
  `embryo_cotyledon_angle` 30 (degrés depuis l'axe), `embryo_strand` 1, `embryo_depth` 1.
- Étiquettes : constantes `ROOT 1, HYPOCOTYL 2, COTYLEDON 3, SHOOT_TIP 4, ROOT_TIP 5` dans
  `embryo`.
- `pub fn lay(p: &Params, capacity: usize, hormone: f32) -> Result<Cells, String>` : cellules de
  rayon 0,85 `r_div` sur un empilement compact, chaque position décalée d'un bruit tiré de
  `p.seed`, dans l'union des volumes (radicule et hypocotyle en cylindre, pointes en bouts du
  cylindre, cotylédons en ellipsoïdes aplatis partant du sommet de l'hypocotyle de part et
  d'autre de la pointe de tige). Identités selon le tableau du design : peau 1 sur la couche
  externe (distance au bord de l'union sous un diamètre), méristème 1 et jeunesse 1 dans les
  pointes, jeunesse 0,3 ailleurs (sous `YOUNG`), vaisseau 1 à moins de `embryo_strand` de l'axe
  et de la nervure des cotylédons, réserve `seed_reserve` dans les cotylédons (concentration), un
  dixième ailleurs, pompes `seed_polarity` vers la racine (vers la base dans les cotylédons), axe
  propre vers la racine, direction de croissance le long de la partie. Puis détente mécanique pure
  (répulsion des paires qui se recouvrent, ordre fixe) jusqu'à `worst_overlap <= 0.05`. Enfin
  pose selon `seed_tilt` et translation le long de la gravité pour que la cellule la plus haute
  soit à `surface - embryo_depth`. Erreur si la capacité ne suffit pas.
- `pub fn start(p, capacity, hormone) -> Result<Cells, String>` sur `Cells` : `lay` si
  `embryo > 0`, sinon `Cells::seed`.
- Tests (`embryo.rs`) : `the_round_seed_stays_when_the_embryo_is_off` ;
  `the_embryo_has_its_five_parts_and_two_cotyledons` (`touching_groups` des cotylédons = 2) ;
  `the_hypocotyl_is_as_long_and_wide_as_the_genome_says` (à une cellule près) ;
  `the_tips_are_meristem_and_the_rest_is_not` ; `the_strand_joins_the_root_tip_to_both_cotyledons`
  (cellules vaisseau en un seul groupe qui touche la pointe de racine et les deux cotylédons) ;
  `the_skin_is_the_outer_layer` ; `no_two_cells_overlap_much` ; `the_embryo_lies_under_the_soil`
  (droit et couché) ; `the_same_seed_gives_the_same_bits_and_another_moves_them` ;
  `a_small_card_is_refused`.

## Tâche 4 : l'embryon sur la carte, contre le juge

Fichier : `geno_gpu/tests/against_judge.rs`.

- `the_embryo_lives_like_on_the_judge` : `seedling()` avec `embryo=1`, départ `Cells::start`,
  même écart toléré que la plantule de banc sur `exact_steps`, origine exacte.

## Tâche 5 : vue et sondes

Fichiers : `geno_view/src/main.rs` (quatre appels), `geno_gpu/examples/report.rs`, `sources.rs`,
`vessel_bench.rs`, `germinate.rs`, `first_nan.rs` : `Cells::seed(&p, …)` devient
`Cells::start(&p, …)?`. Une couleur « origine » dans la vue n'est pas faite (non demandée).

## Tâche 6 : ce que les règles en font

- Films à capacité 131 072, quatre graines, pas 24000 : graine boule contre embryon, génome
  `seedling()`, couleurs jeunesse et auxine ; planche et GIF dans `sorties/films/`.
- Relevé `report` sur l'embryon : hauteur, part hors du sol, pointe vivante, cellules cassées.
- Section « L'embryon posé » à la fin de la Feuille de route, ligne dans `INDEX.md`, choix de
  position corrigé dans le design si la mesure l'exige.
- `check.ps1` complet ; fusion dans `main`, poussée.
