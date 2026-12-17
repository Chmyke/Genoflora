//! The silhouette of a seedling, in numbers: what a timelapse of germination shows, measured
//! (`docs/Embryon de la graine.md`, « La mesure de silhouette »). A real seedling serves to read
//! the result, never as a target written in a rule.
//!
//! On the embryo (`Params::embryo`), the parts are told apart by the tag each cell inherits
//! (`Cell::origin`): the shoot is the hypocotyl, the root the radicle and its tip. On the round
//! seed, which carries no tag, the shoot is every cell in the air and the root every cell in the
//! soil.

use crate::cells::Cells;
use crate::checks::{length_over_width, long_axis};
use crate::embryo::{COTYLEDON, HYPOCOTYL, ROOT, ROOT_TIP};
use crate::params::{Params, YOUNG};
use crate::soil;

/// Size of one part of the plant.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Part {
    pub cells: usize,
    /// Reach along the part's own long axis (the main axis of its cell centres), cells included.
    pub length: f32,
    /// Twice the distance from that axis within which nine cells in ten lie, cells included.
    pub width: f32,
    /// How well the long cells of the part lie along that axis: mean of |cos| between the long
    /// axis of each cell and it, over the cells longer than wide (0.5 at random, 1 all along;
    /// 0.5 when no cell is long).
    pub aligned: f32,
    /// Median length over width of its cells (1 for round cells).
    pub stretch: f32,
    /// Mean width of its cells, across their long axis.
    pub cell_width: f32,
    /// Its width where it stands, slice by slice along its axis: median over ten slices of
    /// twice the distance from the slice's own centre within which nine cells in ten lie, cells
    /// included. Unlike `width`, a part that bends is not counted wider for it.
    pub girth: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Silhouette {
    /// The hypocotyl on the embryo; every cell in the air on the round seed.
    pub shoot: Part,
    /// The radicle and its tip on the embryo; every cell in the soil on the round seed.
    pub root: Part,
    /// Share of the plant's volume in the air.
    pub above: f32,
    /// Height above the soil surface of the lowest edge of the cotyledons (below zero while any of
    /// them is buried); `None` without cotyledons.
    pub cotyledons: Option<f32>,
    /// Length over width of the mature cells: median and ninth decile (1 for round cells).
    pub stretch: (f32, f32),
}

impl std::fmt::Display for Silhouette {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = self;
        write!(
            f,
            "shoot {:.1} long x {:.1} wide ({} cells {:.2} wide, girth {:.1}, aligned {:.2}, stretched {:.2}), root {:.1} x {:.1}, in the air {:.2}, ",
            s.shoot.length,
            s.shoot.width,
            s.shoot.cells,
            s.shoot.cell_width,
            s.shoot.girth,
            s.shoot.aligned,
            s.shoot.stretch,
            s.root.length,
            s.root.width,
            s.above
        )?;
        match s.cotyledons {
            Some(h) => write!(f, "cotyledons {h:.1} above the soil, ")?,
            None => write!(f, "no cotyledons, ")?,
        }
        write!(
            f,
            "mature cells stretched {:.2} (ninth decile {:.2})",
            s.stretch.0, s.stretch.1
        )
    }
}

/// Height of a point above the origin, against gravity.
fn height(p: &Params, at: &[f32]) -> f32 {
    -(0..3).map(|k| at[k] * p.gravity[k]).sum::<f32>()
}

/// Length and width of the cells `among`, along the main axis of their centres.
pub fn part(c: &Cells, p: &Params, among: &[usize]) -> Part {
    let n = among.len();
    if n == 0 {
        return Part::default();
    }
    let nf = n as f32;
    let centre = [0, 1, 2].map(|k| among.iter().map(|&i| c.pr[i][k]).sum::<f32>() / nf);
    let mut cov = [[0.0f32; 3]; 3];
    for &i in among {
        let d = [0, 1, 2].map(|k| c.pr[i][k] - centre[k]);
        for a in 0..3 {
            for b in 0..3 {
                cov[a][b] += d[a] * d[b] / nf;
            }
        }
    }
    // Main axis by power iteration, from the vertical: deterministic, and a column that stands
    // keeps its axis even when it is as wide as it is long.
    let mut axis = p.gravity.map(|g| -g);
    for _ in 0..64 {
        let next = [0, 1, 2].map(|a| (0..3).map(|b| cov[a][b] * axis[b]).sum::<f32>());
        let norm = next.iter().map(|v| v * v).sum::<f32>().sqrt();
        if norm < 1e-12 {
            break;
        }
        axis = next.map(|v| v / norm);
    }
    // The edges add the cells' own half-length along the part and half-width across it, not the
    // radius of a ball of the same volume: a cell seven times longer than wide has a volume
    // radius nearly twice its half-width (measured 2026-12-17: the hypocotyl seemed to widen as
    // its cells stretched).
    let half_length = among
        .iter()
        .map(|&i| crate::cut::longest(&c.shape[i]))
        .sum::<f32>()
        / nf;
    let half_width = among
        .iter()
        .map(|&i| crate::cut::longest(&c.shape[i]) / length_over_width(&c.shape[i]) as f32)
        .sum::<f32>()
        / nf;
    let mut along = Vec::with_capacity(n);
    let mut off = Vec::with_capacity(n);
    for &i in among {
        let d = [0, 1, 2].map(|k| c.pr[i][k] - centre[k]);
        let a = (0..3).map(|k| d[k] * axis[k]).sum::<f32>();
        let all = d.iter().map(|v| v * v).sum::<f32>();
        along.push(a);
        off.push((all - a * a).max(0.0).sqrt());
    }
    let lowest = along.iter().copied().fold(f32::MAX, f32::min);
    let highest = along.iter().copied().fold(f32::MIN, f32::max);
    let cosines: Vec<f32> = among
        .iter()
        .filter_map(|&i| long_axis(&c.shape[i]))
        .map(|l| (0..3).map(|k| l[k] as f32 * axis[k]).sum::<f32>().abs())
        .collect();
    let aligned = if cosines.is_empty() {
        0.5
    } else {
        cosines.iter().sum::<f32>() / cosines.len() as f32
    };
    let mut stretch: Vec<f32> = among
        .iter()
        .map(|&i| length_over_width(&c.shape[i]) as f32)
        .collect();
    stretch.sort_by(f32::total_cmp);
    let span = (highest - lowest).max(1e-6);
    let mut girths: Vec<f32> = (0..10)
        .filter_map(|slice| {
            let inside: Vec<usize> = (0..n)
                .filter(|&k| (((along[k] - lowest) / span * 10.0) as usize).min(9) == slice)
                .collect();
            if inside.len() < 3 {
                return None;
            }
            let m = inside.len() as f32;
            let mid = [0, 1, 2].map(|k| inside.iter().map(|&j| c.pr[among[j]][k]).sum::<f32>() / m);
            let mut d: Vec<f32> = inside
                .iter()
                .map(|&j| {
                    let v = [0, 1, 2].map(|k| c.pr[among[j]][k] - mid[k]);
                    let a = (0..3).map(|k| v[k] * axis[k]).sum::<f32>();
                    ((0..3).map(|k| v[k] * v[k]).sum::<f32>() - a * a).max(0.0).sqrt()
                })
                .collect();
            d.sort_by(f32::total_cmp);
            Some(2.0 * (d[(d.len() * 9 / 10).min(d.len() - 1)] + half_width))
        })
        .collect();
    girths.sort_by(f32::total_cmp);
    let girth = girths.get(girths.len() / 2).copied().unwrap_or(0.0);
    off.sort_by(f32::total_cmp);
    let ninth = off[(n * 9 / 10).min(n - 1)];
    Part {
        cells: n,
        length: highest - lowest + 2.0 * half_length,
        width: 2.0 * (ninth + half_width),
        aligned,
        stretch: stretch[n / 2],
        cell_width: 2.0 * half_width,
        girth,
    }
}

pub fn silhouette(c: &Cells, p: &Params) -> Silhouette {
    let all: Vec<usize> = (0..c.count).collect();
    let tagged = all.iter().any(|&i| c.origin[i] != 0);
    let in_air = |i: usize| soil::share(p, &c.pr[i][..3]) < 0.5;
    let (shoot, root): (Vec<usize>, Vec<usize>) = if tagged {
        (
            all.iter()
                .copied()
                .filter(|&i| c.origin[i] == HYPOCOTYL)
                .collect(),
            all.iter()
                .copied()
                .filter(|&i| c.origin[i] == ROOT || c.origin[i] == ROOT_TIP)
                .collect(),
        )
    } else {
        all.iter().copied().partition(|&i| in_air(i))
    };
    let volume = |i: usize| c.pr[i][3].powi(3);
    let total = all.iter().map(|&i| volume(i)).sum::<f32>();
    // A fold from +0: in Rust the sum of nothing is -0.
    let aerial = all
        .iter()
        .filter(|&&i| in_air(i))
        .map(|&i| volume(i))
        .fold(0.0, |a, v| a + v);
    let cotyledons = all
        .iter()
        .filter(|&&i| c.origin[i] == COTYLEDON)
        .map(|&i| height(p, &c.pr[i]) - c.pr[i][3] - p.surface)
        .reduce(f32::min);
    let mut stretch: Vec<f32> = all
        .iter()
        .filter(|&&i| c.youth[i] <= YOUNG)
        .map(|&i| length_over_width(&c.shape[i]) as f32)
        .collect();
    stretch.sort_by(f32::total_cmp);
    let at = |q: usize| stretch.get((stretch.len() * q / 10).min(stretch.len().saturating_sub(1)));
    Silhouette {
        shoot: part(c, p, &shoot),
        root: part(c, p, &root),
        above: if total > 0.0 { aerial / total } else { 0.0 },
        cotyledons,
        stretch: (at(5).copied().unwrap_or(1.0), at(9).copied().unwrap_or(1.0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::seedling;
    use crate::embryo::CELL;

    /// A column of `up` cells standing on the soil surface and `down` cells under it, one cell
    /// diameter apart, mature.
    fn column(p: &Params, up: usize, down: usize) -> Cells {
        let mut c = Cells::seed(p, up + down, 1.0);
        let one = c.get(0);
        let d = 2.0 * one.pr[3];
        for k in 0..up + down {
            let y = p.surface + (k as f32 - down as f32 + 0.5) * d;
            let mut cell = one;
            cell.pr = [0.0, y, 0.0, one.pr[3]];
            cell.youth = 0.0;
            c.set(k, cell);
        }
        c.count = up + down;
        c
    }

    #[test]
    fn a_column_on_the_round_seed_is_as_long_and_wide_as_it_is_laid() {
        let p = seedling();
        let c = column(&p, 12, 6);
        let d = 2.0 * c.pr[0][3];
        let s = silhouette(&c, &p);
        assert_eq!((s.shoot.cells, s.root.cells), (12, 6));
        assert!((s.shoot.length - 12.0 * d).abs() < 1e-3, "{:?}", s.shoot);
        assert!((s.root.length - 6.0 * d).abs() < 1e-3, "{:?}", s.root);
        assert!((s.shoot.width - d).abs() < 1e-3, "{:?}", s.shoot);
        assert!((s.above - 12.0 / 18.0).abs() < 1e-5, "{}", s.above);
        assert_eq!(s.cotyledons, None);
        // Round cells.
        assert!((s.stretch.0 - 1.0).abs() < 1e-3 && (s.stretch.1 - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_column_of_long_cells_is_as_wide_as_one_cell_not_as_its_volume() {
        let p = seedling();
        let mut c = column(&p, 12, 0);
        let r = c.pr[0][3];
        // Each cell seven times longer than wide, along the column, laid end to end.
        for k in 0..12 {
            c.shape[k] = crate::shape::grow_along(&c.shape[k], &[0.0, 1.0, 0.0], 6.0);
            c.pr[k] = [
                0.0,
                p.surface + (k as f32 + 0.5) * 14.0 * r,
                0.0,
                r * 7.0_f32.cbrt(),
            ];
        }
        let s = silhouette(&c, &p);
        assert!((s.shoot.width - 2.0 * r).abs() < 1e-2 * r, "{:?}", s.shoot);
        assert!(
            (s.shoot.length - 12.0 * 14.0 * r).abs() < 0.1 * r,
            "{:?}",
            s.shoot
        );
        assert!((s.shoot.stretch - 7.0).abs() < 1e-2, "{:?}", s.shoot);
    }

    #[test]
    fn the_laid_embryo_measures_as_the_genome_says_and_lies_buried() {
        let p = Params {
            embryo: 1.0,
            ..seedling()
        };
        let c = Cells::start(&p, 1 << 14, 1.0).unwrap_or_else(|e| panic!("{e}"));
        let d = CELL * p.r_div;
        let s = silhouette(&c, &p);
        // The hypocotyl part runs from the junction to the shoot tip; the root, radicle and tip.
        let long = (p.embryo_hypocotyl - p.embryo_tip + 1.0) * d;
        assert!((s.shoot.length - long).abs() <= d, "{:?} against {long}", s.shoot);
        let wide = 2.0 * p.embryo_radius * d;
        assert!((s.shoot.width - wide).abs() <= d, "{:?} against {wide}", s.shoot);
        let root = (p.embryo_root + 1.0) * d;
        assert!(
            (s.root.length - root).abs() <= 1.5 * d,
            "{:?} against {root}",
            s.root
        );
        assert_eq!(s.above, 0.0);
        assert!(s.cotyledons.is_some_and(|h| h < 0.0), "{:?}", s.cotyledons);
    }
}
