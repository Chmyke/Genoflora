//! ROLE:    the vessel bench (Feuille de route, lot « vaisseaux et sève »): a real seedling held
//!          still, and what it measures: the strand its vessels make, and how soon sugar from the
//!          seed reaches its two tips.
//! SCOPE:   pure; the engine that runs it is `still::Still`.
//!
//! The seedling is grown first by the full rules, then only its shape stops: auxin is still made
//! where the plant makes it, pumped and read by the rules of the judge, so the vessels form where
//! the auxin of the plant flows, not where the bench puts a source.

use crate::cells::{Cells, SUGAR, VEIN};
use crate::params::Params;

/// The genome `p` held still: no growth, no force, no division, youth, skin and organs as they
/// are, flat faces that no longer round off. Auxin, the other hormones, the pumps, the vessels
/// and sugar move by the rules of the judge.
pub fn still_plant(p: Params) -> Params {
    Params {
        growth: 0.0,
        elong: 0.0,
        mob_rep: 0.0,
        mob_adh: 0.0,
        youth_rate: 0.0,
        skin_rate: 0.0,
        bud_rate: 0.0,
        face_relax: 0.0,
        plate_speed: 0.0,
        ..p
    }
}

/// A cell at least this far a vessel counts as one.
pub const VESSEL: f32 = 0.5;
/// Share of the height of the plant, from each end, where a strand must reach to join the two
/// ends.
const END_SHARE: f32 = 0.2;
/// Thickness of a slice across the plant, in dividing radii.
const SLICE: f32 = 2.0;
/// A slice with fewer cells is not read (the very ends of the plant).
const SLICE_CELLS: usize = 8;

/// The vessels of a plant, as `strand` reads them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strand {
    /// Cells at least `VESSEL` a vessel.
    pub vessels: usize,
    /// Whether vessels that touch one another join the upper fifth of the plant to its lower
    /// fifth (heights against gravity).
    pub joins: bool,
    /// Largest share of vessels among the cells of a slice across the stem, between its two ends:
    /// how wide the strand is where it is widest (0 when no slice is read). The stem is read from
    /// `END_SHARE` of the height of the plant above where the seed was, so that the foot of the
    /// stem, where the tissue of the root rises, is left out as the upper end is.
    pub stem: f32,
    /// Median share of vessels in a slice across the root (below where the seed was), its tip
    /// included: a short root would otherwise be left without a slice to read.
    pub root: f32,
    /// How squarely two vessels that touch sit one above the other: the mean, over every pair of
    /// touching vessels, of the cosine between the line joining them and gravity, unsigned. A
    /// file of cells along the plant reads 1; a lump of a lattice reads about a third, sideways
    /// contacts outnumbering those along the plant (0 when no two vessels touch). Patches and
    /// strands can both join the ends of a plant; this tells them apart (measured 2026-12-11:
    /// the patches of the bench seedling join its ends on four seeds of four).
    pub along: f32,
}

fn height(p: &Params, at: &[f32; 4]) -> f32 {
    -(at[0] * p.gravity[0] + at[1] * p.gravity[1] + at[2] * p.gravity[2])
}

/// Heights of the lowest and the highest cell.
fn span(c: &Cells, p: &Params) -> (f32, f32) {
    c.alive()
        .iter()
        .map(|a| height(p, a))
        .fold((f32::MAX, f32::MIN), |(lo, hi), h| (lo.min(h), hi.max(h)))
}

fn touching(c: &Cells, p: &Params, i: usize, j: usize) -> bool {
    let mut g = crate::rules::Gathered::default();
    crate::rules::interact(&c.get(i), &c.get(j), p, &mut g);
    g.neighbours > 0.0
}

/// Reads the vessels of a plant (`Strand`).
pub fn strand(c: &Cells, p: &Params) -> Strand {
    let (lo, hi) = span(c, p);
    let end = END_SHARE * (hi - lo);
    let vessels: Vec<usize> = (0..c.count).filter(|&i| c.sap[i][VEIN] >= VESSEL).collect();
    // Walk the vessels that touch, from those in the upper end.
    let mut reached: Vec<bool> = vessels.iter().map(|&i| height(p, &c.pr[i]) >= hi - end).collect();
    let mut front: Vec<usize> = (0..vessels.len()).filter(|&a| reached[a]).collect();
    while let Some(a) = front.pop() {
        for b in 0..vessels.len() {
            if !reached[b] && touching(c, p, vessels[a], vessels[b]) {
                reached[b] = true;
                front.push(b);
            }
        }
    }
    let (mut sum, mut pairs) = (0.0f32, 0usize);
    for (a, &i) in vessels.iter().enumerate() {
        for &j in &vessels[a + 1..] {
            if touching(c, p, i, j) {
                let d = [0, 1, 2].map(|k| c.pr[i][k] - c.pr[j][k]);
                let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                let g = d[0] * p.gravity[0] + d[1] * p.gravity[1] + d[2] * p.gravity[2];
                sum += (g / n.max(f32::MIN_POSITIVE)).abs();
                pairs += 1;
            }
        }
    }
    let joins = vessels
        .iter()
        .zip(&reached)
        .any(|(&i, &r)| r && height(p, &c.pr[i]) <= lo + end);
    let shares = |from: f32, to: f32| -> Vec<f32> {
        let slices = (((to - from) / (SLICE * p.r_div)).floor().max(0.0)) as usize;
        let mut out: Vec<f32> = (0..slices)
            .filter_map(|s| {
                let bottom = from + s as f32 * SLICE * p.r_div;
                let inside = |i: &usize| {
                    let h = height(p, &c.pr[*i]);
                    h >= bottom && h < bottom + SLICE * p.r_div
                };
                let cells = (0..c.count).filter(inside).count();
                let veins = vessels.iter().filter(|i| inside(i)).count();
                (cells >= SLICE_CELLS).then(|| veins as f32 / cells as f32)
            })
            .collect();
        out.sort_unstable_by(f32::total_cmp);
        out
    };
    let stem = shares((lo + end).max(end), hi - end);
    let root = shares(lo, (hi - end).min(0.0));
    Strand {
        vessels: vessels.len(),
        joins,
        stem: stem.last().copied().unwrap_or(0.0),
        root: root.get(root.len() / 2).copied().unwrap_or(0.0),
        along: if pairs == 0 { 0.0 } else { sum / pairs as f32 },
    }
}

/// Puts the sugar of the seed back where the seed was: every cell within `reach` of the origin
/// holds sugar at concentration 1, every other cell none. Gives how many cells hold it.
pub fn sow_sugar(c: &mut Cells, reach: f32) -> usize {
    let mut sown = 0;
    for i in 0..c.count {
        let a = c.pr[i];
        let near = a[0] * a[0] + a[1] * a[1] + a[2] * a[2] < reach * reach;
        c.sap[i][SUGAR] = if near { a[3] * a[3] * a[3] } else { 0.0 };
        sown += usize::from(near);
    }
    sown
}

/// Sugar concentration the plant would hold everywhere once levelled: all its sugar over all its
/// volume. The two tips are read against it (all the sugar of a seed, spread over a seedling,
/// is little).
pub fn sugar_level(c: &Cells) -> f32 {
    let (sugar, volume) = (0..c.count).fold((0.0, 0.0), |(s, v), i| {
        (s + c.sap[i][SUGAR], v + c.pr[i][3].powi(3))
    });
    sugar / f32::max(volume, f32::MIN_POSITIVE)
}

/// Mean sugar concentration of the cells within `depth` of the highest cell, and of those within
/// `depth` of the lowest: what reaches the shoot tip and the root tip.
pub fn tips_sugar(c: &Cells, p: &Params, depth: f32) -> (f32, f32) {
    let (lo, hi) = span(c, p);
    let mean = |keep: &dyn Fn(f32) -> bool| {
        let (sum, n) = (0..c.count)
            .filter(|&i| keep(height(p, &c.pr[i])))
            .map(|i| c.sap[i][SUGAR] / c.pr[i][3].powi(3))
            .fold((0.0, 0usize), |(s, n), v| (s + v, n + 1));
        sum / n.max(1) as f32
    };
    (mean(&|h| h >= hi - depth), mean(&|h| h <= lo + depth))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A column of 3 x 3 x `tall` touching cells along gravity, the middle file made vessels
    /// except at the heights in `gaps`.
    fn column(tall: usize, gaps: &[usize]) -> (Cells, Params) {
        let p = Params::default();
        let mut c = Cells::empty(9 * tall);
        c.count = 9 * tall;
        for z in 0..tall {
            for k in 0..9 {
                let i = 9 * z + k;
                let (x, y) = ((k % 3) as f32 - 1.0, (k / 3) as f32 - 1.0);
                c.pr[i] = [2.0 * x, 2.0 * z as f32, 2.0 * y, 1.0];
                c.shape[i] = crate::shape::sphere(1.0, [1.0, 0.0, 0.0]);
                if k == 4 && !gaps.contains(&z) {
                    c.sap[i][VEIN] = 1.0;
                }
            }
        }
        (c, p)
    }

    #[test]
    fn a_file_of_vessels_joins_the_ends_of_a_column_and_takes_a_ninth_of_it() {
        let (c, p) = column(30, &[]);
        let s = strand(&c, &p);
        assert!(s.joins, "{s:?}");
        assert_eq!(s.vessels, 30);
        assert!((s.stem - 1.0 / 9.0).abs() < 1e-6, "{s:?}");
        assert_eq!(s.root, 0.0);
        // The same column sunk under where the seed was: a root, read apart; one slice of the
        // stem made all vessel sets the width of the stem.
        let (mut sunk, p) = column(30, &[]);
        sunk.pr.iter_mut().for_each(|a| a[1] -= 60.0);
        let s = strand(&sunk, &p);
        assert!((s.root - 1.0 / 9.0).abs() < 1e-6 && s.stem == 0.0, "{s:?}");
        let (mut wide, p) = column(30, &[]);
        (0..9).for_each(|k| wide.sap[9 * 15 + k][VEIN] = 1.0);
        assert_eq!(strand(&wide, &p).stem, 1.0);
        // A stem standing on a root, all vessels at the foot of the stem, just above where the
        // seed was: the foot is left out of the width, as the upper end is.
        let (mut foot, p) = column(30, &[]);
        foot.pr.iter_mut().for_each(|a| a[1] -= 20.0);
        (0..9).for_each(|k| foot.sap[9 * 12 + k][VEIN] = 1.0);
        let s = strand(&foot, &p);
        assert!((s.stem - 1.0 / 9.0).abs() < 1e-6, "{s:?}");
        assert!((s.root - 1.0 / 9.0).abs() < 1e-6, "{s:?}");
        // One cell missing in the middle: the file no longer joins the ends.
        let (cut, p) = column(30, &[15]);
        assert!(!strand(&cut, &p).joins);
        // No vessel at all.
        let (mut bare, p) = column(30, &[]);
        bare.sap.iter_mut().for_each(|s| s[VEIN] = 0.0);
        assert_eq!(
            strand(&bare, &p),
            Strand {
                vessels: 0,
                joins: false,
                stem: 0.0,
                root: 0.0,
                along: 0.0
            }
        );
    }

    #[test]
    fn a_file_of_vessels_lies_along_the_plant_and_a_lump_does_not() {
        let (c, p) = column(30, &[]);
        assert!((strand(&c, &p).along - 1.0).abs() < 1e-6);
        // A lump of 3 x 3 x 3 vessels in the middle of the column: as many contacts sideways
        // as twice those along the plant.
        let (mut lump, p) = column(30, &[]);
        lump.sap.iter_mut().for_each(|s| s[VEIN] = 0.0);
        (9 * 14..9 * 17).for_each(|i| lump.sap[i][VEIN] = 1.0);
        let along = strand(&lump, &p).along;
        assert!((along - 1.0 / 3.0).abs() < 1e-6, "{along}");
    }

    #[test]
    fn sugar_is_sown_where_the_seed_was_and_read_at_the_two_tips() {
        let (mut c, p) = column(30, &[]);
        for a in c.pr.iter_mut() {
            a[1] -= 30.0;
        }
        // Only the cell at the origin lies within 1.5 of it; within 2.5, its four side
        // neighbours and the two above and below it too.
        assert_eq!(sow_sugar(&mut c, 2.5), 7);
        assert_eq!(sow_sugar(&mut c, 1.5), 1);
        assert_eq!(tips_sugar(&c, &p, 3.0), (0.0, 0.0));
        let top = c.count - 1;
        c.sap[top][SUGAR] = 9.0;
        assert_eq!(tips_sugar(&c, &p, 1.0), (1.0, 0.0));
        assert!((sugar_level(&c) - 10.0 / 270.0).abs() < 1e-6);
    }
}
