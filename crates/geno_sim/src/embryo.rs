//! ROLE:    the organised embryo a seed holds (`docs/Embryon de la graine.md`): radicle,
//!          hypocotyl, two cotyledons, a shoot tip and a root tip, a vessel strand at its heart.
//! SCOPE:   pure; builds the cells a plant starts from (`Cells::start`), runs no rule.
//!
//! A real seed comes from the mother plant with its embryo already made, and germination is first
//! the lengthening of what is there (Gendreau et al. 1997). The genome describes the embryo by its
//! parts (`Params::embryo_*`); this module lays cells in simple volumes, one per part, gives each
//! cell the identities of its region, then pushes overlapping cells apart. Nothing grows here:
//! what the plant does next is the rules' business.

use crate::cells::{Cell, Cells, SUGAR, VEIN, root_end};
use crate::params::Params;
use crate::shape::sphere;

/// Lineage tags (`Cell::origin`): the part of the embryo a cell comes from. 0 is none.
pub const ROOT: u32 = 1;
pub const HYPOCOTYL: u32 = 2;
pub const COTYLEDON: u32 = 3;
pub const SHOOT_TIP: u32 = 4;
pub const ROOT_TIP: u32 = 5;

/// Radius of a laid cell, in dividing radii: between a fresh daughter (`1 / cbrt(2)`) and a cell
/// about to divide (1), as in a tissue that divides.
pub const LAID: f32 = 0.85;
/// Diameter of a laid cell, in dividing radii: the unit of every embryo size in the genome.
pub const CELL: f32 = 2.0 * LAID;
/// Youth of the cells out of the tips: below `params::YOUNG`, they no longer divide, as the cells
/// of an embryo's hypocotyl that only lengthen when the seed germinates.
const SETTLED: f32 = 0.3;
/// Share of the reserve concentration held by the cells out of the cotyledons.
const ELSEWHERE: f32 = 0.1;
/// Relaxation stops once no two cells overlap by more than this share of their radius.
pub const OVERLAP: f64 = 0.05;
/// Most relaxation rounds.
const ROUNDS: usize = 400;
/// Noise of the laid positions, in laid cell diameters, along each direction.
const NOISE: f32 = 0.1;
/// Radius of the strand per unit of `embryo_strand`, in laid cell diameters. WHY 0.75: every point
/// is within 0.71 diameters of a site of the packing, so a strand of 1 never breaks.
const STRAND: f32 = 0.75;

/// The parts of the embryo in its own frame: y along the axis toward the shoot, the junction of
/// hypocotyl and radicle at y = 0, cotyledons in the xy plane, lengths in dividing radii.
struct Parts {
    radius: f32,
    bottom: f32,
    top: f32,
    tip: f32,
    /// The capsule of the axis runs between these two heights.
    low: f32,
    high: f32,
    /// Each cotyledon: centre, long direction, half sizes (length, width, thickness).
    cotyledons: Vec<Cotyledon>,
    strand: f32,
    /// Where the strand of the axis meets those of the cotyledons.
    junction: f32,
}

struct Cotyledon {
    centre: [f32; 3],
    along: [f32; 3],
    across: [f32; 3],
    half: [f32; 3],
}

fn dot(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Distance from `x` to the segment from `a` to `b`.
fn to_segment(x: &[f32; 3], a: &[f32; 3], b: &[f32; 3]) -> f32 {
    let ab = [0, 1, 2].map(|k| b[k] - a[k]);
    let ax = [0, 1, 2].map(|k| x[k] - a[k]);
    let t = (dot(&ax, &ab) / dot(&ab, &ab).max(1e-12)).clamp(0.0, 1.0);
    let d = [0, 1, 2].map(|k| ax[k] - t * ab[k]);
    dot(&d, &d).sqrt()
}

impl Parts {
    fn new(p: &Params) -> Self {
        let d = CELL * p.r_div;
        let radius = (p.embryo_radius * d).max(0.0);
        let bottom = -(p.embryo_root * d).max(0.0);
        let top = (p.embryo_hypocotyl * d).max(0.0);
        let tip = (p.embryo_tip * d).max(0.0);
        let high = (top - radius).max(0.0);
        let low = (bottom + radius).min(high);
        let junction = top - tip;
        let half = [
            0.5 * p.embryo_cotyledon * d,
            0.5 * p.embryo_cotyledon_width * d,
            0.5 * p.embryo_cotyledon_thick * d,
        ];
        let (sin, cos) = p.embryo_cotyledon_angle.to_radians().sin_cos();
        let cotyledons = if half.iter().all(|&h| h > 0.0) {
            [-1.0f32, 1.0]
                .iter()
                .map(|&side| {
                    let along = [side * sin, cos, 0.0];
                    let base = [side * 0.5 * radius, junction, 0.0];
                    Cotyledon {
                        centre: [0, 1, 2].map(|k| base[k] + half[0] * along[k]),
                        along,
                        across: cross(&along, &[0.0, 0.0, 1.0]),
                        half,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        Self {
            radius,
            bottom,
            top,
            tip,
            low,
            high,
            cotyledons,
            strand: p.embryo_strand * STRAND * d,
            junction,
        }
    }

    /// Signed distance to the surface of the axis (negative inside).
    fn axis(&self, x: &[f32; 3]) -> f32 {
        if self.radius <= 0.0 {
            return f32::MAX;
        }
        to_segment(x, &[0.0, self.low, 0.0], &[0.0, self.high, 0.0]) - self.radius
    }

    /// Signed distance to the surface of cotyledon `c`, approximated by scaling the ellipsoid.
    fn cotyledon(&self, c: &Cotyledon, x: &[f32; 3]) -> f32 {
        let q = [0, 1, 2].map(|k| x[k] - c.centre[k]);
        let local = [
            dot(&q, &c.along) / c.half[0],
            q[2] / c.half[1],
            dot(&q, &c.across) / c.half[2],
        ];
        (dot(&local, &local).sqrt() - 1.0) * c.half.iter().fold(f32::MAX, |m, &h| m.min(h))
    }

    /// Signed distance to the surface of the whole embryo, and the cotyledon the point lies in
    /// (when it lies out of the axis).
    fn surface(&self, x: &[f32; 3]) -> (f32, Option<usize>) {
        let mut best = (self.axis(x), None);
        for (n, c) in self.cotyledons.iter().enumerate() {
            let s = self.cotyledon(c, x);
            if s < best.0 {
                best = (s, Some(n));
            }
        }
        best
    }

    /// The part a point inside the embryo belongs to.
    fn part(&self, x: &[f32; 3]) -> u32 {
        if self.axis(x) > 0.0 {
            COTYLEDON
        } else if x[1] > self.top - self.tip {
            SHOOT_TIP
        } else if x[1] < self.bottom + self.tip {
            ROOT_TIP
        } else if x[1] >= 0.0 {
            HYPOCOTYL
        } else {
            ROOT
        }
    }

    /// Whether a point lies on the vessel strand: along the axis between the two tips, then along
    /// the middle of each cotyledon.
    fn strand(&self, x: &[f32; 3], part: u32) -> bool {
        if part == ROOT_TIP || self.strand <= 0.0 {
            return false;
        }
        let join = [0.0, self.junction, 0.0];
        if to_segment(x, &[0.0, self.bottom + self.tip, 0.0], &join) <= self.strand {
            return true;
        }
        self.cotyledons.iter().any(|c| {
            let end = [0, 1, 2].map(|k| c.centre[k] + 0.6 * c.half[0] * c.along[k]);
            to_segment(x, &join, &end) <= self.strand
        })
    }

    /// Bounds of the embryo along each direction of its frame: (low corner, high corner).
    fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut lo = [-self.radius, self.bottom, -self.radius];
        let mut hi = [self.radius, self.top, self.radius];
        for c in &self.cotyledons {
            let reach = c.half.iter().fold(0.0f32, |m, &h| m.max(h));
            for k in 0..3 {
                lo[k] = lo[k].min(c.centre[k] - reach);
                hi[k] = hi[k].max(c.centre[k] + reach);
            }
        }
        (lo, hi)
    }
}

/// The sites of a face-centred cubic packing whose nearest sites are `d` apart, within the box
/// (`lo`, `hi`), in a fixed order.
fn packing(lo: [f32; 3], hi: [f32; 3], d: f32) -> Vec<[f32; 3]> {
    let a = d * std::f32::consts::SQRT_2;
    let range = |k: usize| ((lo[k] / a).floor() as i32 - 1)..=((hi[k] / a).ceil() as i32 + 1);
    let offsets = [[0.0, 0.0, 0.0], [0.5, 0.5, 0.0], [0.5, 0.0, 0.5], [0.0, 0.5, 0.5]];
    let mut out = Vec::new();
    for k in range(2) {
        for j in range(1) {
            for i in range(0) {
                for o in &offsets {
                    out.push([
                        (i as f32 + o[0]) * a,
                        (j as f32 + o[1]) * a,
                        (k as f32 + o[2]) * a,
                    ]);
                }
            }
        }
    }
    out
}

/// Pushes apart every two cells of radius `r` that overlap, all pairs at once and a quarter of
/// their overlap per round, until none overlaps by more than `OVERLAP` of the radius (or `ROUNDS`
/// went by). Gentle on purpose: moving each pair fully apart in turn swells the whole tissue until
/// its cells no longer reach each other.
fn relax(at: &mut [[f32; 3]], r: f32) {
    let touch = 2.0 * r;
    for _ in 0..ROUNDS {
        let mut worst = 0.0f32;
        let mut moves = vec![[0.0f32; 3]; at.len()];
        for i in 0..at.len() {
            for j in i + 1..at.len() {
                let v = [0, 1, 2].map(|k| at[j][k] - at[i][k]);
                let d2 = dot(&v, &v);
                if d2 >= touch * touch {
                    continue;
                }
                let d = d2.sqrt().max(1e-6);
                let over = touch - d;
                worst = worst.max(over / r);
                let push = 0.25 * over / d;
                for k in 0..3 {
                    moves[i][k] -= push * v[k];
                    moves[j][k] += push * v[k];
                }
            }
        }
        if f64::from(worst) <= OVERLAP {
            return;
        }
        for (x, m) in at.iter_mut().zip(&moves) {
            for k in 0..3 {
                x[k] += m[k];
            }
        }
    }
}

/// Which laid cells (`at`, cells `d` apart) are skin: those no other cell covers on their outer
/// side, the way out of the embryo being where its surface is the nearest.
fn outer(parts: &Parts, at: &[[f32; 3]], d: f32) -> Vec<bool> {
    let e = 0.01 * d;
    at.iter()
        .enumerate()
        .map(|(i, x)| {
            let s = |k: usize, by: f32| {
                let mut y = *x;
                y[k] += by;
                parts.surface(&y).0
            };
            let n = [0, 1, 2].map(|k| s(k, e) - s(k, -e));
            let len = dot(&n, &n).sqrt().max(1e-12);
            let n = n.map(|v| v / len);
            !at.iter().enumerate().any(|(j, y)| {
                let v = [0, 1, 2].map(|k| y[k] - x[k]);
                j != i && dot(&v, &v) < (1.5 * d) * (1.5 * d) && dot(&v, &n) > 0.5 * d
            })
        })
        .collect()
}

/// The embryo of genome `p`, as the cells a plant starts from (`hormone`: the auxin each cell
/// holds, as for the round seed). Refused when the card holds fewer cells than the embryo, or
/// when the sizes leave no cell at all.
pub fn lay(p: &Params, capacity: usize, hormone: f32) -> Result<Cells, String> {
    let parts = Parts::new(p);
    let d = CELL * p.r_div;
    let r = LAID * p.r_div;
    let (lo, hi) = parts.bounds();
    // Sites inside the embryo, each moved a little by the seed of the run.
    let mut at = Vec::new();
    for (n, site) in packing(lo, hi, d).iter().enumerate() {
        let shake = |c: u32| {
            let h = crate::hash::hash(p.seed, n as u32, 0x0e3b_0000 + c);
            (crate::hash::unit(h) * 2.0 - 1.0) * NOISE * d
        };
        let x = [0, 1, 2].map(|k| site[k] + shake(k as u32));
        if parts.surface(&x).0 <= 0.0 {
            at.push(x);
        }
    }
    if at.is_empty() {
        return Err("the embryo's sizes leave no cell".to_string());
    }
    if at.len() > capacity {
        return Err(format!(
            "the embryo has {} cells, the card holds {capacity}",
            at.len()
        ));
    }
    // Identities come from where each cell was laid, before the cells settle.
    let laid = at.clone();
    relax(&mut at, r);
    // The frame of the seed in the world: its root end as the round seed's, `across` lying flat.
    let (g, flat) = root_end(p);
    let up = g.map(|v| -v);
    let across = cross(&p.gravity, &flat);
    // A right-handed frame: the embryo is not laid as its own mirror image.
    let side = cross(&up, &across);
    let world = |x: &[f32; 3]| [0, 1, 2].map(|k| x[0] * side[k] + x[1] * up[k] + x[2] * across[k]);
    let skin = outer(&parts, &laid, d);
    let mut cells = Cells::empty(capacity);
    cells.count = at.len();
    for (i, (x, settled)) in laid.iter().zip(&at).enumerate() {
        let (_, cotyledon) = parts.surface(x);
        let part = parts.part(x);
        let tip = part == SHOOT_TIP || part == ROOT_TIP;
        // A cotyledon's basal side is toward where it joins the axis.
        let base = match (part, cotyledon) {
            (COTYLEDON, Some(n)) => world(&parts.cotyledons[n].along).map(|v| -v),
            _ => g,
        };
        let reserve = if part == COTYLEDON { 1.0 } else { ELSEWHERE };
        let mut sap = [0.0; 4];
        sap[SUGAR] = p.seed_reserve * reserve * r * r * r;
        sap[VEIN] = if parts.strand(x, part) { 1.0 } else { 0.0 };
        let w = world(settled);
        cells.set(
            i,
            Cell {
                pr: [w[0], w[1], w[2], r],
                shape: sphere(r, base),
                h: [hormone, 0.0, 0.0, 0.0],
                pin: [0, 1, 2, 3].map(|k| if k < 3 { p.seed_polarity * base[k] } else { 0.0 }),
                youth: if tip { 1.0 } else { SETTLED },
                skin: if skin[i] { 1.0 } else { 0.0 },
                felt: [0.0; 6],
                bud: 0.0,
                repressor: 0.0,
                wall: 0.0,
                moved: [0.0; 3],
                // Cotyledons are organs: their genes keep the meristem's identity off.
                organ: if part == COTYLEDON { 1.0 } else { 0.0 },
                // The root and its tip are the root's pole; the rest the shoot's.
                shoot: if part == ROOT || part == ROOT_TIP {
                    0.0
                } else {
                    1.0
                },
                sap,
                meristem: if tip { 1.0 } else { 0.0 },
                axis: base,
                origin: part,
            },
        );
    }
    // Down along gravity until the highest cell lies `embryo_depth` under the surface.
    let height = |c: &[f32; 4]| -(c[0] * p.gravity[0] + c[1] * p.gravity[1] + c[2] * p.gravity[2]);
    let highest = cells.alive().iter().map(height).fold(f32::MIN, f32::max) + r;
    let drop = highest - (p.surface - p.embryo_depth * d);
    for c in &mut cells.pr[..cells.count] {
        for (v, g) in c.iter_mut().zip(p.gravity) {
            *v += drop * g;
        }
    }
    Ok(cells)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::{seedling, touching_groups, worst_overlap};

    fn embryo() -> Params {
        Params {
            embryo: 1.0,
            ..seedling()
        }
    }

    fn laid(p: &Params) -> Cells {
        lay(p, 1 << 14, 1.0).unwrap_or_else(|e| panic!("{e}"))
    }

    fn of(c: &Cells, part: u32) -> Vec<usize> {
        (0..c.count).filter(|&i| c.origin[i] == part).collect()
    }

    fn height(p: &Params, c: &Cells, i: usize) -> f32 {
        -(0..3).map(|k| c.pr[i][k] * p.gravity[k]).sum::<f32>()
    }

    #[test]
    fn the_round_seed_stays_when_the_embryo_is_off() {
        let p = Params {
            embryo: 0.0,
            ..seedling()
        };
        assert_eq!(Cells::start(&p, 64, 1.0), Ok(Cells::seed(&p, 64, 1.0)));
        assert!(Cells::start(&embryo(), 1 << 14, 1.0).is_ok_and(|c| c.count > 100));
    }

    #[test]
    fn the_embryo_has_its_five_parts_and_two_cotyledons() {
        let p = embryo();
        let c = laid(&p);
        for part in [ROOT, HYPOCOTYL, COTYLEDON, SHOOT_TIP, ROOT_TIP] {
            assert!(!of(&c, part).is_empty(), "part {part}");
        }
        assert!((0..c.count).all(|i| c.origin[i] != 0));
        assert_eq!(touching_groups(&c, &p, &of(&c, COTYLEDON)).len(), 2);
    }

    #[test]
    fn the_hypocotyl_is_as_long_and_wide_as_the_genome_says() {
        let p = embryo();
        let c = laid(&p);
        let d = CELL * p.r_div;
        let hyp = of(&c, HYPOCOTYL);
        let ys: Vec<f32> = hyp.iter().map(|&i| height(&p, &c, i)).collect();
        let long = ys.iter().fold(f32::MIN, |m, &y| m.max(y)) - ys.iter().fold(f32::MAX, |m, &y| m.min(y));
        // The hypocotyl part runs from the junction to the shoot tip.
        let want = (p.embryo_hypocotyl - p.embryo_tip) * d;
        assert!((long - want).abs() <= d, "{long} against {want}");
        let xs: Vec<f32> = hyp.iter().map(|&i| c.pr[i][0]).collect();
        let wide = xs.iter().fold(f32::MIN, |m, &x| m.max(x)) - xs.iter().fold(f32::MAX, |m, &x| m.min(x));
        let want = 2.0 * p.embryo_radius * d;
        assert!((wide - want).abs() <= d, "{wide} against {want}");
    }

    #[test]
    fn the_tips_are_meristem_and_the_rest_is_not() {
        let c = laid(&embryo());
        for i in 0..c.count {
            let tip = c.origin[i] == SHOOT_TIP || c.origin[i] == ROOT_TIP;
            assert_eq!(c.meristem[i], if tip { 1.0 } else { 0.0 });
            assert_eq!(c.youth[i] > crate::params::YOUNG, tip);
        }
        // The shoot tip sits above everything but the cotyledons, the root tip below everything.
        let p = embryo();
        let top = |part| {
            of(&c, part)
                .iter()
                .map(|&i| height(&p, &c, i))
                .fold(f32::MIN, f32::max)
        };
        let bottom = |part| {
            of(&c, part)
                .iter()
                .map(|&i| height(&p, &c, i))
                .fold(f32::MAX, f32::min)
        };
        assert!(bottom(SHOOT_TIP) > top(HYPOCOTYL) - CELL);
        assert!(top(ROOT_TIP) < bottom(ROOT) + CELL);
        assert!(bottom(ROOT_TIP) < bottom(ROOT));
    }

    #[test]
    fn the_root_and_its_tip_are_the_root_pole_and_the_rest_the_shoot_pole() {
        let c = laid(&embryo());
        for part in [ROOT, ROOT_TIP] {
            assert!(of(&c, part).iter().all(|&i| c.shoot[i] == 0.0), "part {part}");
        }
        for part in [HYPOCOTYL, COTYLEDON, SHOOT_TIP] {
            assert!(of(&c, part).iter().all(|&i| c.shoot[i] == 1.0), "part {part}");
        }
    }

    #[test]
    fn the_strand_joins_the_root_tip_to_both_cotyledons() {
        let p = embryo();
        let c = laid(&p);
        let vein: Vec<usize> = (0..c.count).filter(|&i| c.sap[i][VEIN] > 0.5).collect();
        let groups = touching_groups(&c, &p, &vein);
        assert_eq!(groups.len(), 1, "{} pieces", groups.len());
        // It reaches down to the root tip...
        let low = vein.iter().map(|&i| height(&p, &c, i)).fold(f32::MAX, f32::min);
        let tip = of(&c, ROOT_TIP)
            .iter()
            .map(|&i| height(&p, &c, i))
            .fold(f32::MIN, f32::max);
        assert!(low <= tip + CELL * p.r_div, "{low} above {tip}");
        // ...and into both cotyledons, one on each side, while it stays thin.
        let sides: Vec<f32> = vein
            .iter()
            .filter(|&&i| c.origin[i] == COTYLEDON)
            .map(|&i| c.pr[i][0])
            .collect();
        assert!(sides.iter().any(|&x| x > 0.0) && sides.iter().any(|&x| x < 0.0));
        assert!(vein.len() * 5 < c.count, "{} of {}", vein.len(), c.count);
    }

    #[test]
    fn the_skin_is_the_outer_layer() {
        let p = embryo();
        let c = laid(&p);
        let d = CELL * p.r_div;
        let radius = p.embryo_radius * d;
        // Upright, the axis of the embryo is the vertical line through the origin.
        let (mut core, mut rim, mut rim_skin) = (0, 0, 0);
        for i in (0..c.count).filter(|&i| c.origin[i] == HYPOCOTYL || c.origin[i] == ROOT) {
            let off = c.pr[i][0].hypot(c.pr[i][2]);
            if off < radius - 1.5 * d {
                core += 1;
                assert_eq!(c.skin[i], 0.0, "a cell of the core is skin");
            } else if off > radius - 0.5 * d {
                rim += 1;
                rim_skin += usize::from(c.skin[i] == 1.0);
            }
        }
        assert!(core > 0 && rim > 0);
        assert!(rim_skin * 10 >= rim * 9, "{rim_skin} of {rim}");
        let skin = (0..c.count).filter(|&i| c.skin[i] == 1.0).count();
        assert!(
            skin * 5 > c.count && skin * 5 < c.count * 4,
            "{skin} of {}",
            c.count
        );
    }

    // Measured 2026-12-13: with a smaller reserve, a vessel cell of the hypocotyl sent all its
    // auxin at step 18, went below zero and broke at step 27 (`rules::SEND`).
    #[test]
    fn the_embryo_never_drives_auxin_below_zero() {
        use crate::Engine;
        for reserve in [8.0, 64.0] {
            let p = Params {
                seed_reserve: reserve,
                ..embryo()
            };
            let mut sim = crate::Reference::new(&p, &laid(&p));
            crate::checks::run(&mut sim, 60, Some(p.divide_every));
            let c = sim.snapshot().unwrap_or_else(|e| panic!("{e}"));
            let low = (0..c.count).map(|i| c.h[i][0]).fold(f32::MAX, f32::min);
            assert!(low >= -1e-6, "reserve {reserve}: auxin {low}");
            assert!(c.pr[..c.count].iter().flatten().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn no_two_cells_overlap_much() {
        let c = laid(&embryo());
        assert!(worst_overlap(&c) <= OVERLAP + 1e-3, "{}", worst_overlap(&c));
    }

    #[test]
    fn the_embryo_lies_under_the_soil_whatever_its_pose() {
        for tilt in [0.0, 90.0, 180.0] {
            let p = Params {
                seed_tilt: tilt,
                ..embryo()
            };
            let c = laid(&p);
            let top = (0..c.count)
                .map(|i| height(&p, &c, i) + c.pr[i][3])
                .fold(f32::MIN, f32::max);
            let want = p.surface - p.embryo_depth * CELL * p.r_div;
            assert!((top - want).abs() <= 1e-3, "tilt {tilt}: {top} against {want}");
            // The root tip lies toward the root end of the pose, the cells point their pumps
            // there.
            let (g, _) = root_end(&p);
            let centre = |part| {
                let ids = of(&c, part);
                [0, 1, 2].map(|k| ids.iter().map(|&i| c.pr[i][k]).sum::<f32>() / ids.len() as f32)
            };
            let (root, shoot) = (centre(ROOT_TIP), centre(SHOOT_TIP));
            let toward: f32 = (0..3).map(|k| (root[k] - shoot[k]) * g[k]).sum();
            assert!(toward > 0.0, "tilt {tilt}");
            let i = of(&c, HYPOCOTYL)[0];
            assert!((0..3).map(|k| c.pin[i][k] * g[k]).sum::<f32>() > 0.9 * p.seed_polarity);
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_bits_and_another_moves_them() {
        let p = embryo();
        assert_eq!(laid(&p), laid(&p));
        let other = laid(&Params {
            seed: p.seed + 1,
            ..p
        });
        assert_ne!(laid(&p).pr, other.pr);
    }

    #[test]
    fn a_small_card_or_a_void_embryo_is_refused_and_odd_sizes_still_lay() {
        assert!(lay(&embryo(), 10, 1.0).is_err());
        let void = Params {
            embryo_radius: 0.0,
            embryo_cotyledon: 0.0,
            ..embryo()
        };
        assert!(lay(&void, 1 << 14, 1.0).is_err());
        let bare_axis = Params {
            embryo_cotyledon: 0.0,
            embryo_radius: 1.0,
            embryo_root: 0.5,
            ..embryo()
        };
        assert!(lay(&bare_axis, 1 << 14, 1.0).is_ok_and(|c| of(&c, COTYLEDON).is_empty()));
    }
}
