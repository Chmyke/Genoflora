//! What must stay true of the tissue whatever the plant does.

use geno_plant::{Genome, Plant, Tissue};
use glam::Vec3;

fn young(steps: u32) -> Plant {
    let mut p = Plant::seed(Genome::default());
    (0..steps).for_each(|_| p.step());
    p
}

/// Every wall is known from both sides, once.
fn check_walls(t: &Tissue) {
    for i in 0..t.len() {
        let w = &t.walls[i];
        for k in 0..w.len() {
            let (j, b) = (w.to[k] as usize, w.back[k] as usize);
            assert_ne!(i, j, "cell {i} is glued to itself");
            assert_eq!(
                t.walls[j].to[b] as usize, i,
                "wall {k} of cell {i} is not known from cell {j}"
            );
            assert_eq!(
                t.walls[j].back[b] as usize, k,
                "wall {k} of cell {i} is another one for cell {j}"
            );
            assert!(
                !w.to[..k].contains(&w.to[k]),
                "cell {i} is glued twice to cell {j}"
            );
        }
    }
}

#[test]
fn walls_are_shared_from_both_sides_as_the_plant_grows() {
    let mut p = young(0);
    check_walls(&p.tissue);
    for _ in 0..4 {
        (0..15).for_each(|_| p.step());
        check_walls(&p.tissue);
    }
}

#[test]
fn a_division_shares_the_cell_between_two_glued_daughters() {
    let mut t = young(3).tissue;
    let volume = |t: &Tissue| t.cells.iter().map(|c| f64::from(c.volume)).sum::<f64>();
    for skin in [false, true] {
        let i = (0..t.len())
            .find(|&i| t.cells[i].skin == skin && t.walls[i].len() > 8)
            .expect("such a cell");
        let (cells, before, out) = (t.len(), volume(&t), t.cells[i].out);
        // A skin cell divides within the skin.
        let axis = if skin {
            out.any_orthonormal_vector()
        } else {
            Vec3::X
        };
        t.divide(i, axis, 9);
        assert_eq!(t.len(), cells + 1);
        assert!(
            (volume(&t) - before).abs() < 1e-2,
            "a division neither makes nor loses volume"
        );
        assert!(t.joined(i, cells), "the daughters share the new wall");
        assert_eq!((t.cells[cells].skin, t.cells[cells].birth), (skin, 9));
        assert!(
            t.walls[i].len() > 3 && t.walls[cells].len() > 3,
            "both hold to the tissue"
        );
        check_walls(&t);
    }
}
