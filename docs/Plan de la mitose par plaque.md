# Plan de construction : mitose par plaque

> **Pour les agents :** compétence requise, superpowers:subagent-driven-development (recommandée)
> ou superpowers:executing-plans, tâche par tâche. Les étapes se cochent (`- [ ]`).

**But :** une cellule prête s'engage, une plaque traverse la cellule depuis son centre, puis les
deux filles naissent comme les deux moitiés exactes de la mère, chacune avec une face plate.

**Architecture :** la forme d'une cellule (`Shape`) devient « ellipsoïde décalé ∩ deux faces
plates », plus l'état de la plaque. Une seule fonction, `cut::reach`, dit où est le bord dans une
direction : contacts, liens, division et rendu passent par elle. Juge d'abord, puis GPU, puis vue.

**Outils :** Rust (workspace), WGSL (wgpu), `check.ps1`.

**Conception :** `docs/Mitose par plaque.md` (à lire avec ce plan).

## Contraintes globales

- Règles du projet (`CLAUDE.md`) : déterministe, pas de `HashMap`, pas d'`unwrap` en logique, pas
  d'`unsafe`, une règle naît dans `geno_sim` avec son test chiffré puis est recopiée en WGSL.
- **Une cellule sans face tendue (`!cut::is_cut`) se comporte au bit près comme aujourd'hui** :
  chaque fonction de `cut` a un chemin direct qui rend exactement l'ancien calcul (`extent`,
  `shape::radius`, `stretched`, `s[HALF]`). C'est ce qui garde les mesures d'avant comparables.
- Aucun réglage existant n'est retouché pour retrouver l'ancien effectif (décision de Mickaël).
- `divide_every` vaut 1 : `divide` tourne à chaque pas, la plaque avance donc d'un cran par pas.
- Doc en français, code et commentaires en anglais, pas de tiret long dans le texte visible.
- Vérification unique : `powershell -NoProfile -ExecutionPolicy Bypass -File check.ps1`, à lancer à
  la fin de chaque tâche, verdict vert avant le commit. Seule exception : entre les tâches 4 et 6,
  les tests GPU contre le juge sont rouges (le juge a changé, le GPU pas encore).
- Tout se fait sur la branche `mitose-par-plaque` ; fusion dans `main` après la tâche 8 et un
  `check.ps1` vert sur `main`.

## Disposition de `Shape` (décidée ici, utilisée partout)

`Shape` passe de `[f32; 12]` à `[f32; 28]` (sept `vec4` côté GPU : `a b c d e f g`). Les douze
premiers flottants ne changent pas. Nouvelles constantes dans `shape.rs` :

| Indices | Constante | Contenu |
|---|---|---|
| 12..15 | `CENTRE` | décalage du centre de l'ellipsoïde par rapport à `pr` (xyz) |
| 15 | `PLATE` | rayon de la plaque ; `NO_PLATE = -1.0` si la cellule n'est pas engagée |
| 16..19 | `PLATE_DIR` | normale unitaire de la plaque |
| 19 | | libre (0) |
| 20..24, 24..28 | `FACES = [20, 24]` | face : normale unitaire sortante xyz, `w` = distance de `pr` au plan ; `FREE = 1.0e30` si l'emplacement est libre |

Une face appartient au voisin d'en face sans indice stocké : deux faces se répondent quand leurs
normales sont opposées (`dot < -0.99`). Les cellules ne tournent jamais, donc les normales restent
fixes.

## Points de vigilance (non couverts par les tests de tâche, à surveiller en revue)

1. Deux faces dont les calottes se recouvrent : `cut::volume` néglige le recouvrement. Test ajouté
   en tâche 2 (`overlapping_caps_stay_within_two_percent`).
2. Une cellule qui grandit plus vite que sa plaque n'avance : jamais coupée. Compteur en tâche 8.
3. Le décalage `CENTRE` d'une cellule redevenue entière doit revenir à zéro, sinon le chemin
   « au bit près » ne s'applique plus jamais. Test en tâche 5 (`a_free_cell_is_recentred`).
4. Une division à capacité pleine pendant l'engagement : la cellule reste engagée, ne se coupe pas,
   et ne casse rien. Test en tâche 4 (`a_full_plant_keeps_its_plates`).
5. Une face orpheline (voisin parti) doit relâcher sans saut. Test en tâche 5.

---

### Tâche 1 : élargir `Shape` sans rien changer au comportement

**Fichiers :**
- Modifier : `crates/geno_sim/src/shape.rs` (type, constantes, `sphere`)
- Modifier : `crates/geno_gpu/shaders/common.wgsl`, `step.wgsl`, `divide.wgsl` (struct `Shape`)
- Modifier : `crates/geno_view/shaders/cells.wgsl` (struct `Shape`)
- Modifier : `crates/geno_gpu/src/lib.rs` (taille des tampons, lecture et écriture des cellules)

**Interfaces produites :** `Shape = [f32; 28]`, `CENTRE`, `PLATE`, `NO_PLATE`, `PLATE_DIR`,
`FACES`, `FREE` ; `sphere()` rend `PLATE = NO_PLATE`, faces `FREE`, centre nul.

- [ ] **Étape 0 : bilan de départ.** Lancer la sonde `report` et la planche (`geno_view --sheet`)
  comme le dit la Feuille de route (« Outils pour juger seul ») ; garder les sorties dans le
  bloc-notes de la session, elles servent en tâche 8.
- [ ] **Étape 1 : test.** Dans `shape.rs`, `a_fresh_sphere_has_no_plate_and_no_face` : `sphere(1.0,
  [1.0, 0.0, 0.0])` a `s[PLATE] == NO_PLATE`, `s[FACES[0] + 3] == FREE`, `s[FACES[1] + 3] == FREE`,
  `s[CENTRE..CENTRE + 3] == [0.0; 3]`.
- [ ] **Étape 2 :** le lancer, il échoue (constantes absentes).
- [ ] **Étape 3 :** élargir le type et toutes les copies (Rust et WGSL), mêmes octets des deux
  côtés.
- [ ] **Étape 4 :** `check.ps1` vert, dont `against_judge` et `same_inputs_same_bits_on_the_same_machine`
  sans changement de seuil.
- [ ] **Étape 5 : commit** « Shape makes room for a plate and two flat faces ».

### Tâche 2 : géométrie tronquée, module `cut`

**Fichiers :**
- Créer : `crates/geno_sim/src/cut.rs` (déclaré dans `lib.rs`)

**Interfaces produites** (toutes pures, `s: &Shape`, distances depuis `pr`) :
- `pub const DIRS: [[f32; 3]; 26]` : les 26 directions du cube (faces, arêtes, coins), normées.
- `pub fn is_cut(s) -> bool` : au moins une face non `FREE`.
- `pub fn reach(s, u: &[f32; 3]) -> f32` : sortie du rayon issu de `pr` : racine positive de
  `(t u - c)^T N (t u - c) = 1` (`c` = `CENTRE`), puis minimum avec `w / dot(u, n)` pour chaque
  face où `dot(u, n) > 0`. Non coupée et `c` nul : rend `extent(s, u)` tel quel.
- `pub fn bound(s) -> f32` : majorant de `reach` : `|c| + s[HALF]`.
- `pub fn volume(s) -> f32` : volume de l'ellipsoïde moins une calotte par face. Calotte : pour le
  plan à la distance `h = (w - dot(n, c)) / sqrt(n^T N^-1 n)` (en unités de la sphère image),
  `V_ell * (1 - h)^2 (2 + h) / 4` si `h < 1`.
- `pub fn radius_cut(s) -> f32` : rayon de la sphère de même volume ; `shape::radius(s)` si non
  coupée.
- `pub fn longest(s) -> f32` : `max reach` sur `DIRS` ; `s[HALF]` si non coupée.
- `pub fn long_axis(s, x: &[f32; 3]) -> [f32; 3]` : `M x` avec `M = Σ reach(u)^5 u u^T` sur `DIRS`
  (moment d'ordre deux d'un corps étoilé) ; `stretched(s, x)` si non coupée.
- `pub fn rim(s, d: &[f32; 3]) -> f32` : `max reach` sur 8 directions régulières du plan de normale
  `d` (base tirée de `d` de façon fixe).
- `pub fn conserve(s, volume: f32) -> Shape` : met `N` à l'échelle autour du centre de l'ellipsoïde
  (plans et `c` inchangés) d'un facteur `(volume / volume(s))^(1/3)` ; inchangée si non coupée.
- `pub fn recentre(s) -> (Shape, [f32; 3])` : si non coupée, centre ramené à zéro, et le
  déplacement à ajouter à `pr`.

- [ ] **Étape 1 : tests** (dans `cut.rs`) :
  - `reach_matches_extent_bit_for_bit_on_a_whole_cell` : ellipsoïde quelconque, 26 directions,
    `reach == extent` (égalité exacte).
  - `a_half_sphere_reaches_its_face_and_its_dome` : sphère r = 1 coupée par une face de normale x à
    `w = 0` après décalage `c = [-0.375, 0, 0]` vu depuis le centre de masse : `reach` vers +x vaut
    0,375, vers -x vaut 0,625 (à 1e-5).
  - `half_an_ellipsoid_holds_half_the_volume` : ellipsoïde 2 × 1 × 1 coupé par son centre, `volume`
    = moitié à 1e-5 près, et `radius_cut` = `shape::radius * INV_CBRT2` à 1e-5.
  - `overlapping_caps_stay_within_two_percent` : sphère coupée par deux plans à 0,3 du centre,
    perpendiculaires ; `volume` à moins de 2 % de la valeur exacte (calculée dans le test par
    intégration fine).
  - `the_long_axis_of_a_half_disc_lies_in_its_face` : sphère coupée par son centre (normale x) :
    `long_axis` d'un `x` quelconque a une composante x inférieure à 0,1 de sa norme après
    normalisation.
  - `conserving_restores_the_volume` : face qui recule de 0,1 ; après `conserve`, `volume` revient
    à 1e-4 près.
- [ ] **Étape 2 :** les lancer, échec.
- [ ] **Étape 3 :** écrire `cut.rs`.
- [ ] **Étape 4 :** `check.ps1` vert.
- [ ] **Étape 5 : commit** « The shape of a cut cell: an ellipsoid with flat faces ».

### Tâche 3 : les contacts lisent la forme tronquée

**Fichiers :**
- Modifier : `crates/geno_sim/src/rules.rs` (`interact` : `extent` → `cut::reach`, borne
  `s[HALF]` → `cut::bound`)
- Modifier : `crates/geno_sim/src/bonds.rs:208` (`gap` : même remplacement)

- [ ] **Étape 1 : test** `two_halves_touch_along_their_faces` (dans `rules.rs`) : deux demi-sphères
  face à face, faces à `w = 0,375` de leur `pr`, `pr` distants de 0,75 : `interact` ne repousse
  pas (déplacement nul à 1e-6) ; rapprochés de 0,05 : repoussés selon x.
- [ ] **Étape 2 :** échec (les ellipsoïdes entiers se chevauchent).
- [ ] **Étape 3 :** remplacer.
- [ ] **Étape 4 :** `check.ps1` vert, aucune mesure existante ne bouge (aucune cellule n'est encore
  coupée).
- [ ] **Étape 5 : commit** « Contacts read the cut shape ».

### Tâche 4 : engagement, plaque et coupe dans le juge

**Fichiers :**
- Modifier : `crates/geno_sim/src/rules.rs` (`divide`), `crates/geno_sim/src/params.rs`
  (`plate_speed`, nom dans la table des réglages), `crates/geno_sim/src/reference.rs`
  (`pub faces_dropped: usize`)

**Interfaces :**
- Consomme : `cut::{longest, long_axis, rim, reach, radius_cut, is_cut}`.
- Produit : `pub fn divide(cells: &mut Cells, p: &Params, epoch: u32) -> usize` (faces tendues
  perdues faute d'emplacement) ; `Params::plate_speed: f32`, défaut `0.05` (en `r_div` par pas,
  à revoir en tâche 8 sur mesure).

Règle, par cellule, dans l'ordre des indices :
1. Non engagée, jeune, et `pr[3] >= r_div || longest >= r_div * max_half_length * LENGTH_MARGIN` :
   s'engage. `PLATE_DIR` = `long_axis(s, axis(seed, i, epoch))` normé, `PLATE = 0`. Pas de coupe
   ce pas.
2. Engagée : `PLATE += plate_speed`. Si `PLATE >= rim(s, PLATE_DIR)` et qu'il reste de la place :
   coupe. Sinon rien (à capacité pleine la plaque reste au bord).
3. Coupe, `d = PLATE_DIR` : la fille `i` prend le côté `-d`, la fille `j = count + rang` le côté
   `+d`. Pour chaque fille, `δ = ∓ 0,5 reach(s, ∓d) d` (le milieu vers son bout ; pour une mère
   entière c'est exactement l'ancien `o`), `pr += δ`, `CENTRE -= δ`, chaque face héritée
   `w -= dot(n, δ)`. Face neuve : normale `±d` (vers la sœur), `w = 0,5 reach(s, ∓d)`. Une face
   héritée est gardée si `w` reste plus petit que la portée de l'ellipsoïde seul dans sa direction,
   sinon libérée. Emplacements : la face neuve prend un emplacement libre, sinon remplace la plus
   ancienne (emplacement 1 ; l'emplacement 0 glisse en 1) ; si la face remplacée était tendue, elle
   compte dans le retour. `PLATE = NO_PLATE`, `pr[3] = radius_cut`. Réserve, hormones, pompes,
   jeunesse : comme aujourd'hui.

- [ ] **Étape 1 : tests** (dans `rules.rs`) :
  - `a_ready_cell_engages_before_it_cuts` : une cellule prête, un `divide` : effectif inchangé,
    `PLATE == 0`.
  - `the_plate_crosses_the_cell_at_its_own_speed` : croissance coupée (réglages de croissance à
    zéro), cellule ronde r = 1, `plate_speed = 0,125` (exact en binaire) : coupée au 8e `divide`
    après l'engagement, pas avant ; r = 2 (en relevant `r_div`) : au 16e.
  - `a_cut_keeps_the_silhouette_and_the_volume` : juste avant et juste après la coupe d'une cellule
    allongée, pour les 26 `DIRS` depuis l'ancien `pr`, le bord le plus lointain des deux filles
    égale `reach` de la mère à 1e-4 près ; somme des `volume` = volume de la mère à 1e-5 près.
  - `a_daughter_is_not_ready_when_born` : juste après la coupe, aucune fille ne s'engage au
    `divide` suivant.
  - `a_full_plant_keeps_its_plates` : à capacité pleine, une cellule engagée atteint le bord, reste
    engagée, effectif inchangé, aucune valeur non finie.
  - Adapter `a_long_cell_divides_across_its_length`, `a_full_cell_stops_dividing_at_capacity`,
    `a_division_shares_the_seed_reserve_between_the_two_daughters`,
    `a_mature_cell_does_not_divide_and_daughters_inherit_youth` : appeler `divide` jusqu'à la
    coupe ; mêmes assertions sur les filles.
- [ ] **Étape 2 :** échec.
- [ ] **Étape 3 :** écrire la règle.
- [ ] **Étape 4 :** `cargo test -p geno_sim` vert. Les tests GPU (`against_judge`) échouent tant
  que la tâche 6 n'est pas faite : c'est attendu, le dire dans le message de commit.
- [ ] **Étape 5 : commit** « A cell engages, a plate crosses it, it splits into two halves (judge) ».

### Tâche 5 : vie des faces dans le juge

**Fichiers :**
- Modifier : `crates/geno_sim/src/rules.rs` (`Gathered::face_gap: [f32; 2]`, défaut `FREE` ;
  `interact` ; `finish`), `crates/geno_sim/src/params.rs` (`face_relax`, défaut `0.05` par pas)

Règle :
- `interact` : pour chaque face tendue `k` de `me` et chaque face tendue `l` de `other` avec
  `dot(n_k, n_l) < -0,99`, `gap = (dot(n, p_j) - w_l) - (dot(n, p_i) + w_k)` ; garder dans
  `face_gap[k]` celui de plus petite valeur absolue.
- `finish`, après la croissance : volume visé `V* = volume(ancienne forme) × (radius(N croissant) /
  radius(N ancien))^3`. Pour chaque face tendue : `gap <= 0` → `w += 0,5 gap` (les deux copies se
  rejoignent au milieu) ; sinon `w += min(face_relax × (e - w), 0,5 gap)` avec `e` la portée de
  l'ellipsoïde seul selon `n` (sans partenaire, `gap = FREE`) ; si `w >= 0,999 e`, la face devient
  `FREE`. Puis `conserve(s, V*)`, puis `recentre` (ajouté à `pr`), puis `pr[3] = radius_cut`.
- Non coupée : rien de tout cela ne s'exécute (chemin au bit près).

- [ ] **Étape 1 : tests :**
  - `sister_faces_stay_flat_while_pressed` : deux sœurs pressées l'une contre l'autre pendant 50 pas :
    leurs plans restent confondus à 1e-5 près, les faces restent tendues.
  - `a_free_face_rounds_off_without_a_jump` : sœurs écartées de force : `w` croît de façon monotone,
    aucun pas ne change un `reach` de plus de `face_relax × r` ; la face finit `FREE`.
  - `a_relaxing_face_keeps_the_volume` : pendant le relâchement sans croissance, `volume` constant
    à 1e-4 près.
  - `a_free_cell_is_recentred` : quand la dernière face est libérée, `CENTRE` vaut zéro et la
    silhouette (26 `DIRS` en absolu) ne bouge pas à 1e-5 près.
  - `pr_radius_follows_the_cut_volume` (remplace l'invariant `pr[3] == radius(shape)` de
    `rules.rs:1809` et `:2077` par `radius_cut`).
- [ ] **Étape 2 :** échec.
- [ ] **Étape 3 :** écrire la règle.
- [ ] **Étape 4 :** `cargo test -p geno_sim` vert.
- [ ] **Étape 5 : commit** « The wall between two sisters stays flat while they press on it ».

### Tâche 6 : recopie GPU

**Fichiers :**
- Modifier : `crates/geno_gpu/shaders/common.wgsl` (`reach`, `bound`, `volume`, `radius_cut`,
  `longest`, `long_axis`, `rim`, `conserve`, `recentre`, `DIRS`), `step.wgsl` (contacts par `reach`,
  `face_gap`, vie des faces), `divide.wgsl` (`flag` = cellules qui **coupent** ce pas ; nouvelle
  passe `engage` avant `flag` : engagement et avancée de la plaque ; `apply` = coupe de la tâche 4)
- Modifier : `crates/geno_gpu/src/lib.rs` (pipeline `engage`, `plate_speed`, `face_relax` dans
  `params_bytes`)

Le GPU ne compte pas les faces perdues (mesure du juge seul).

- [ ] **Étape 1 :** `against_judge` déjà rouge depuis la tâche 4 ; ajouter
  `matches_the_judge_through_a_plate_and_a_cut` : 4 cellules dont une prête, 40 pas, cellule par
  cellule (même tolérance que `matches_the_judge_cell_by_cell_on_a_short_run`), avec au moins une
  coupe dans l'intervalle (assertion sur l'effectif).
- [ ] **Étape 2 :** écrire les shaders.
- [ ] **Étape 3 :** `check.ps1` entièrement vert, dont `same_inputs_same_bits_on_the_same_machine`
  et `division_conserves_volume_and_hormone`.
- [ ] **Étape 4 : commit** « The GPU engages, crosses and splits like the judge ».

### Tâche 7 : rendu de la forme tronquée et de la plaque

**Fichiers :**
- Modifier : `crates/geno_view/shaders/cells.wgsl`
- Test : `crates/geno_view/tests/offscreen.rs`

Rendu : rayon contre l'ellipsoïde décalé (intervalle `[t0, t1]`), chaque face tendue rogne
l'intervalle ; vide → `discard` ; entrée par une face → normale de la face. Plaque engagée : si le
rayon traverse le disque (plan `PLATE_DIR` par `pr`, rayon `PLATE`) dans l'intervalle, couleur ×
0,6 (cellule translucide). Quad dimensionné par `bound`.

- [ ] **Étape 1 : tests :**
  - `a_division_does_not_change_the_silhouette` : une cellule allongée rendue au pas avant la coupe
    et au pas après : masques (pixels non-air) différents sur moins de 0,5 % des pixels.
  - `a_plate_shows_through_the_cell` : cellule engagée, plaque à mi-rayon, vue de face : le pixel
    central est plus sombre que la même cellule sans plaque (au moins 25 %).
  - `a_half_cell_shows_its_flat_face` : demi-sphère vue de profil : la largeur couverte vaut la
    moitié de celle de la sphère entière, à 2,5 pixels près.
- [ ] **Étape 2 :** échec.
- [ ] **Étape 3 :** écrire le rendu.
- [ ] **Étape 4 :** `check.ps1` vert ; un GIF d'une cellule qui se divise (captures successives
  `geno_view --capture`) pour montrer la plaque à Mickaël (`noyau/09`).
- [ ] **Étape 5 : commit** « The view draws flat faces and the plate crossing a cell ».

### Tâche 8 : la plante, mesurée avant et après

**Fichiers :**
- Modifier : `crates/geno_gpu/examples/report.rs` (compteurs : cellules engagées depuis plus de
  `2 × r_div / plate_speed` pas, d'après `PLATE / plate_speed` ; faces perdues par le juge sur une
  graine courte)
- Modifier : `docs/contexte/Feuille de route.md` (entrée datée : ce qui a changé, mesures avant /
  après, écarts expliqués), `docs/Mitose par plaque.md` (état : construit)

- [ ] **Étape 1 :** relancer `report` et `--sheet`, comparer au bilan de l'étape 0 de la tâche 1.
- [ ] **Étape 2 :** si des cellules restent engagées trop longtemps, relever `plate_speed` (seul
  réglage autorisé à bouger) et le noter ; aucun autre réglage ne bouge.
- [ ] **Étape 3 :** `cargo test` des tests d'émergence : chaque test qui tombe est expliqué par le
  retard des divisions dans la Feuille de route, sinon c'est un échec à remonter à Mickaël.
- [ ] **Étape 4 :** `check.ps1` vert.
- [ ] **Étape 5 : commit** « Plate mitosis measured on the whole plant ».
