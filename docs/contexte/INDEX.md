# Contexte de Genoflora

| Sujet | Où |
|---|---|
| Idée, existant, modèle proposé, jalons, risques, références | `docs/Note de faisabilité.md` |
| Comment la recherche modélise une plante cellule par cellule (sources, causes manquantes) | `docs/Modèles scientifiques de plantes.md` |
| État et prochaine étape | `docs/contexte/Feuille de route.md` |
| Threads, GPU, déterminisme, forme des données | `docs/contexte/Parallélisme.md` |
| Les trois essais : scénario, protocoles, grille de choix | `docs/Plan des essais.md` |
| Les trois essais : mesures et recommandation | `docs/Verdict des essais.md` |
| GPU seul ou GPU + juge CPU, en graphique | `docs/Comparatif des architectures.svg` |
| Images de ce qui a émergé | `docs/images/` |
| Voir la plante pousser en 3D (fenêtre, captures) | `crates/geno_view`, mode d'emploi dans la Feuille de route |
| Juger la plante sans fenêtre : planche d'images (`geno_view --sheet`) et bilan chiffré (sonde `report`) | mode d'emploi dans la Feuille de route, « Outils pour juger seul » |
| Voir une plante cellule par cellule (visionneuse) | `tools/viewer.py`, mode d'emploi dans la Feuille de route |
| Banc de surface de la pointe : Smith 2006 lu, banc, critère, essais | `docs/Banc de surface.md` |
| Où la plante fait son auxine, ce qui tient ses cellules jeunes (sonde `sources`, plantule sur le juge avec `judge=1`) | Feuille de route, « Sources d'auxine localisées » (fin du journal) |
| Banc des vaisseaux : plantule figée (`geno_sim::bench`, `still`), sonde `vessel_bench`, essais | Feuille de route, « Vaisseaux et sève » (fin du journal) |
| Engagement à mûrir : une cellule sortie du méristème n'y revient plus (`geno_sim::fate`), essais | Feuille de route, « Engagement à mûrir » (fin du journal) |
| Frontière du centre : qui fait la retenue (CLV3), seuil de WUS (`geno_sim::centre`), essais | Feuille de route, « Frontière du centre » (fin du journal) |
| Canalisation de la tige : où drainent les cellules, ce qui fait le brin (sonde `vessel_bench`, colonne `toward`), essais | Feuille de route, « Canalisation de la tige » (fin du journal) |
| Fontaine de la racine : la racine meurt de faim pendant la disette (`sugar::pace`, sonde `root` sur le juge), essais | Feuille de route, « Fontaine de la racine » (fin du journal) |
| Cotylédons : du sucre fait par les cellules jeunes (`sugar::made`, `plastid_young`), la racine qui survit, essais | Feuille de route, « Cotylédons » (fin du journal) |
| Plafond de la réponse au pic : relais, cytokinine, `relay_inner`, boucle de `bud` qui fuit | Feuille de route, « Lever le plafond » (fin du journal) |
| Des feuilles : l'ébauche quitte le méristème (`bud_leaves`), plus de branches, pas encore de feuille | Feuille de route, « Des feuilles » (fin du journal) |
| Ébauches nées au bord de la pointe, devenues des pointes (`checks::outgrowths`) | Feuille de route, « Les ébauches » (fin du journal) |
| Pompes raides (`pin_steep`) sur la carte : pics de l'anneau au-dessus du seuil, ébauches plafonnées | Feuille de route, « Pompes raides sur la carte » (fin du journal) |
| Pics sur l'anneau : pompes de la peau dans son plan (`skin_flat`), `skin_axis` réfuté pour la tige | Feuille de route, « Pics sur l'anneau de la pointe » (fin du journal) |
| Pics de la peau sans organe : au sommet, sous le relais | Feuille de route, « Ce qui manque aux pics de la peau » (fin du journal) |
| Ébauches de la pointe : peau qui pompe vers le sommet (`skin_axis`), pics revenus sans organe | Feuille de route, « Pourquoi la pointe ne fait plus d'ébauches » (fin du journal) |
| Auxine négative après une division : passe de face avant les échanges ; contact symétrique sur la carte (`pair_reach`) | Feuille de route, « L'auxine négative après une division, corrigée » (fin du journal) |
| Brins posés jeunes sur l'axe fixe : aucun brin, la pointe ne fait pas d'ébauche | Feuille de route, « Brins posés jeunes, sur l'axe fixe » (fin du journal) |
| Axe propre de la cellule (`Cell::axis`, `pin_axis`, `axis_rate`) : fixe, il fait descendre l'auxine de la tige sans faire de brins | Feuille de route, « L'axe propre de la cellule » (fin du journal) |
| Auxine de la tige mûre : fabrication par le cytoplasme (`made_cytoplasm`), pompes de la tige sans axe | Feuille de route, « La tige mûre fabrique moins d'auxine » (fin du journal) |
| Vaisseaux en brins : plaques, auxine qui tourne en rond, `Strand::along`, sonde `first_nan`, auxine négative après division | Feuille de route, « Vaisseaux en brins » (fin du journal) |
| Vaisseaux et sous-pas adoptés ; films et GIF (`geno_view --film`, `tools/Film.py`), ce que montrent les images | Feuille de route, « Adoption des vaisseaux et du sous-pas » (fin du journal) |
| Sous-pas de la sève (`sap_rounds`), file du GPU bornée, essais | Feuille de route, « Sous-pas de la sève » (fin du journal) |
| Racine courte : le sucre ne descend pas assez vite, vaisseaux portés sur la carte, chargement du phloème (`vein_loads`), essais | Feuille de route, « Racine courte » (fin du journal) |
| Racine qui s'affaiblit en grandissant : `pin_leaves` lui fait perdre son chemin (sondes `sources`, `report` sur la carte) | Feuille de route, « La racine qui s'affaiblit en grandissant » (fin du journal) |
| Plantule de banc portée sur la carte : règles recopiées, test carte contre juge, la plantule à 25000 cellules | Feuille de route, « La plantule de banc sur la carte » (fin du journal) |
| Fontaine reprise sur une racine qui vit : ce qui tire les pompes couche par couche (sonde `root`), pompes qui suivent ce qui sort (`pin_leaves`, `Gathered::leaving`), essais | Feuille de route, « Fontaine de la racine, sur une racine qui vit » (fin du journal) |
| Identité de méristème distincte de la jeunesse (`geno_sim::fate::identity`, `Cell::meristem`), essais | Feuille de route, « Identité de méristème » (fin du journal) |
| Audit de réalisme : chaque décision du modèle face au réel, les cinq à corriger d'abord | `docs/Audit de réalisme.md` |
| Ombre propre : ce qui tient le flanc jeune (sonde `flank`), diagnostic, repère de peau (`skin_represses`), essais | Feuille de route, « Ombre propre : ce qui tient le flanc jeune » (fin du journal) |
| Le sucre en porte du relais (`tor_gates`) : la pointe meurt quand la réserve s'épuise, essais | Feuille de route, « Le sucre en porte du relais » (fin du journal) |
| Le sucre réveille l'embryon entier par le relais (`tor_relay`), sonde `parts` par partie de l'embryon, porte du sucre et mémoire de l'identité, essais | Feuille de route, « Le sucre réveille l'embryon entier » (fin du journal) |
| Une identité de méristème qui se tient seule (`identity_self` au-dessus du seuil) : la tige revient sous le ciel, essais | Feuille de route, « Une identité qui se tient seule » (fin du journal) |
| Les cibles sous le ciel : tests de tige devenus cibles (module `target`, `check.ps1`), mesure du meilleur candidat | Feuille de route, « Les cibles sous le ciel » (fin du journal) |
| Silhouette (`geno_sim::silhouette`), parois qui durcissent (`wall_hardens`, `Cell::wall`), allongement de l'hypocotyle, essais | Feuille de route, « L'embryon, lots 2 et 3 » (fin du journal) |
| Pointe de tige qui dort à l'obscurité (`tor_auxin`, sucre et auxine, Li 2017), ce qui nourrit l'allongement | Feuille de route, « Une pointe de tige qui dort à l'obscurité » |
| Levée : PIF qui étirent à l'obscurité (`pif_stretch`), pointe qui se réveille à l'air | Feuille de route, « La levée » |
| Hypocotyle qui s'élargit : cellules qui glissent, mesure de largeur corrigée (`girth`, largeur des cellules) | Feuille de route, « Pourquoi l'hypocotyle s'élargit » |
| Cellules qui ne glissent pas (`slide_drag`, `Cell::moved`), cotylédons hors du sol ; copie de la structure de vie dans la vue | Feuille de route, « Des cellules qui ne glissent pas » |
| Plantule de banc avec la levée adoptée, ce qui reste ouvert après la levée | Feuille de route, « La plantule de banc adopte la levée » ; Choix du projet |
| Plantule de banc partant de l'embryon ; cotylédons organes (`organ_silences`, `Cell::organ`) | Feuille de route, « L'embryon devient le départ » |
| Ébauches qui deviennent organes pour de bon (`bud_organ`, `fate::founds`) ; identité qui se tient loin de la pointe | Feuille de route, « Des ébauches qui deviennent organes » |
| Mémoire de l'identité par la cytokinine (`identity_ck`, `stm_ck`) ; une seule identité pour tige et racine | Feuille de route, « La mémoire de l'identité par la cytokinine » |
| Deux identités de méristème (`Cell::shoot`, `identity_auxin`, `fate::memory`) ; mémoire trop faible ou emballée | Feuille de route, « Deux identités de méristème » |
| Cytokinine faite par la peau jeune (`ck_skin`) contre la boucle du méristème ; tout-ou-rien | Feuille de route, « La cytokinine faite par la peau jeune » |
| Le relais ne fait pas de centre au sommet (sonde `parts`, `told`) | Feuille de route, « Le relais ne fait pas de centre » |
| Compétence au relais lue sur l'identité (`relay_identity`) ; un cal | Feuille de route, « La compétence au relais lue sur l'identité » |
| Remise en question 2026-12-21 : évolution avancée, canon d'expériences, ordre des chantiers | `docs/Choix du projet.md` ; Feuille de route, « Remise en question » |
| Embryon de la graine : design, plan, lot 1 (`geno_sim::embryo`, `Cells::start`, `Cell::origin`, `rules::SEND`) ; la réserve rajeunit l'embryon | `docs/Embryon de la graine.md`, `docs/Plan de l'embryon.md`, Feuille de route, « L'embryon posé » |
