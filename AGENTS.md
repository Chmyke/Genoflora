# AGENTS.md, Genoflora

Simulation d'une plante qui pousse en 3D à partir de cellules portant toutes le même pseudo ADN
(gènes, hormones, auxine en tête). Délire numérique plus que recherche : ni jeu, ni fond d'écran.
La forme n'est écrite nulle part, elle émerge des règles locales des cellules (l'opposé des
L-systems et du procédural à graine).

## Méthode

Le socle est chargé par le fichier global. Lire `docs/contexte/INDEX.md`, puis le domaine
concerné, avant de proposer ou modifier ; tenue de la mémoire : `Méthode/noyau/11`.
Modules de ce projet, à lire avant d'écrire du code : `Méthode/noyau/07`, `Méthode/modules/rust.md`.
Vérification : `powershell -NoProfile -ExecutionPolicy Bypass -File check.ps1` (format, clippy sans
avertissement, tous les tests ; environ une minute une fois compilé), en fin de lot. Tout contrôle neuf s'y rattache.
`cargo` se lance depuis PowerShell.

## Structure

| Crate | Rôle | Dépendances externes |
|---|---|---|
| `geno_plant` | La plante : cellules collées, signaux, règles, équilibre du tissu, mesures | `glam`, `rayon` |
| `geno_view` | La vue : fenêtre et films sans fenêtre, dessine les cellules et le sol sur la carte | `wgpu`, `winit`, `pollster`, `bytemuck`, `glam` |

La simulation ne dépend jamais du rendu : `geno_view` lit les cellules, il ne les modifie pas.
Le modèle, ses règles et leurs causes réelles : `docs/Modèle.md`.

## Règles du code

- Une règle dit ce qu'une cellule sent et fait, jamais ce que la plante devient. Son résultat se
  vérifie par un test chiffré sur une plante poussée (`crates/geno_plant/tests/plant.rs`), jamais
  « à l'œil » seul ; mais on regarde aussi le film, et une coupe avant de régler.
- Simulation déterministe : mêmes entrées, mêmes bits, quel que soit le nombre de fils. Pas de
  `HashMap`/`HashSet` (clippy les refuse), pas d'horloge, tout aléa vient d'une graine.
- `unsafe` interdit, pas d'`unwrap` en logique (lints du workspace).
- Aucun comportement visible n'est codé (spirale des feuilles, circumnutation, tropismes) : il
  émerge des règles locales des cellules ; les tests mesurent le résultat, jamais la règle.
- La nature sert à vérifier, jamais à construire : on code des causes locales (ce qu'une cellule
  sent et fait), jamais un résultat. Aucun chiffre observé dans la nature (angle, période, rapport)
  n'entre dans une règle ni dans le génome de départ ; il sert seulement, après coup, à mesurer si
  ce qui a émergé ressemble au réel.
- Jamais de béquille (règle de Mickaël, 2026-11-25) : une règle qui fait marcher un résultat plus
  vite en donnant à un signal un rôle qu'il n'a pas dans le réel est refusée. Quand un résultat
  manque, la mesure désigne la vraie cause manquante, et c'est elle qu'on ajoute.
- Ne pas figer le modèle sur « seule la pointe vit » : des cellules anciennes peuvent grandir à leur
  rythme (épaississement du tronc).
- On ne retouche jamais après coup ce que rend le solveur (`docs/Modèle.md`, « Leçons »).
