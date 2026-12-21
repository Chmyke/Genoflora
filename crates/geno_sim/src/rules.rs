//! The local rules of a cell. Every rule is written here first, then mirrored in the GPU shaders.

use crate::canopy;
use crate::cells::{Cell, Cells, SUGAR, VEIN};
use crate::centre;
use crate::cut::{self, bound, reach};
use crate::fate;
use crate::hash::axis;
use crate::params::{LENGTH_MARGIN, Params, YOUNG};
use crate::shape::{
    CENTRE, FACES, FREE, NO_PLATE, OUTFLOW, PLATE, PLATE_DIR, Shape, dir, grow_along, grow_even, with_dir,
};
use crate::soil;
use crate::sugar;
use crate::vessels;

/// What a cell gathers from its neighbours during one step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gathered {
    /// Displacement from pushes and pulls (those of skin cells that hold each other from beyond
    /// the reach of a neighbour included).
    pub disp: [f32; 3],
    /// Sum of how far each neighbour within reach moved at its last step (`Params::slide_drag`).
    pub slid: [f32; 3],
    /// Sum over the neighbours of the hormone each would send by passive diffusion, per unit of
    /// diffusion rate.
    pub spread: [f32; 4],
    /// Auxin pumped in by the neighbours minus auxin pumped out to them (PIN transport).
    pub pumped: f32,
    /// Sum over the neighbours of how squarely the pumps of the cell face each: what it would
    /// send out at full pace, per unit of what it holds and of `polar`.
    pub facing: f32,
    /// Net auxin flow through the cell, as a vector (sum of what each neighbour sends, along the
    /// line from that neighbour to the cell).
    pub flux: [f32; 3],
    /// The part of that flow that leaves the cell: the sum, over the neighbours that take more
    /// auxin from the cell than they send it, of what each takes on balance, along the line from
    /// the cell to that neighbour.
    pub leaving: [f32; 3],
    /// Sum over the neighbours of their auxin concentration times the unit vector from the cell
    /// to them...
    pub richer: [f32; 3],
    /// ...and the sum of those concentrations.
    pub richness: f32,
    /// Sum of the unit vectors from the neighbours to the cell...
    pub around: [f32; 3],
    /// ...and how many neighbours there are.
    pub neighbours: f32,
    /// How much of each ray toward the sky runs inside the neighbours near the cell, and the
    /// optical depth each meets further, in the rest of the plant (`canopy`): set by the engine.
    pub crossed: [f32; canopy::DIRECTIONS],
    pub far: [f32; canopy::DIRECTIONS],
    /// How hard the neighbours press on the cell: the sum of how deep each one overlaps it.
    pub squeeze: f32,
    /// What the neighbours do to the cell, direction by direction: each adds the move it gives
    /// the cell (above zero a push, below a pull) along the line that joins them, as the
    /// symmetric matrix `[xx, yy, zz, xy, xz, yz]`. Read along a unit vector `v` (`v^T M v`), it
    /// tells how squeezed or stretched the cell is that way.
    pub press: [f32; 6],
    /// Sum over the neighbours of how the stress each one feels differs from what the cell feels
    /// (`Cell::felt`), entry by entry: what would pass between them if they evened it out.
    pub shared: [f32; 6],
    /// For each flat face of the cell, the gap to the face of a neighbour that answers it (the
    /// opposite normal), the nearest one: below zero the two walls are pressed together...
    pub face_gap: [f32; 2],
    /// ...and whether such a face was found (1) or not (0).
    pub face_met: [f32; 2],
    /// Sugar that passes in from the neighbours, minus what passes out to them, as an amount.
    pub sugar: f32,
    /// Same as `spread`, for the repressor of the skin (`Cell::repressor`).
    pub repressed: f32,
}

/// `v^T M v` for a symmetric matrix laid out as `Gathered::press`.
#[inline]
pub fn pressed_along(m: &[f32; 6], v: &[f32; 3]) -> f32 {
    dot(&apply(m, v), v)
}

/// `M v` for a symmetric matrix laid out as `Gathered::press`.
#[inline]
fn apply(m: &[f32; 6], v: &[f32; 3]) -> [f32; 3] {
    [
        m[0] * v[0] + m[3] * v[1] + m[4] * v[2],
        m[3] * v[0] + m[1] * v[1] + m[5] * v[2],
        m[4] * v[0] + m[5] * v[1] + m[2] * v[2],
    ]
}

/// Where each entry of a symmetric matrix laid out as `Gathered::press` sits.
const PAIRS: [(usize, usize); 6] = [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)];

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The flat faces of `me` that `other` answers with a face of opposite normal: the wall they
/// share, laid twice (each cell keeps its own copy of the plane). Keeps the nearest.
fn meet_faces(me: &Cell, other: &Cell, g: &mut Gathered) {
    for k in 0..2 {
        let Some((n, w)) = cut::face(&me.shape, k) else {
            continue;
        };
        for l in 0..2 {
            let Some((m, v)) = cut::face(&other.shape, l) else {
                continue;
            };
            if dot(&n, &m) >= -0.99 {
                continue;
            }
            let mine = n[0] * me.pr[0] + n[1] * me.pr[1] + n[2] * me.pr[2] + w;
            let theirs = n[0] * other.pr[0] + n[1] * other.pr[1] + n[2] * other.pr[2] - v;
            let gap = theirs - mine;
            // Only a wall that faces it, near and not off to the side: a face of the same
            // direction further along a file of cells is not the same wall.
            let dv = [0, 1, 2].map(|c| other.pr[c] - me.pr[c]);
            let ahead = dot(&dv, &n);
            let aside = dot(&dv, &dv) - ahead * ahead;
            let wide = me.pr[3] + other.pr[3];
            if gap.abs() > 0.25 * me.pr[3] || aside > wide * wide {
                continue;
            }
            if g.face_met[k] == 0.0 || gap.abs() < g.face_gap[k].abs() {
                g.face_gap[k] = gap;
                g.face_met[k] = 1.0;
            }
        }
    }
}

/// Contribution of neighbour `other` to cell `me` (gather form: each cell only writes itself).
#[inline]
/// Sugar `me` gains from `other` in one round of the sap (`vessels::rounds`): only what flows
/// between two cells of a vessel (`vessels::sap_passes`), between cells that touch as `interact`
/// says, levelling concentrations as there (`vessels::loads` included).
pub fn sap_moves(me: &Cell, other: &Cell, p: &Params) -> f32 {
    let passes = vessels::sap_passes(p, me.sap[VEIN], other.sap[VEIN]);
    if passes <= 0.0 {
        return 0.0;
    }
    let (pi, pj) = (&me.pr, &other.pr);
    let dv = [pi[0] - pj[0], pi[1] - pj[1], pi[2] - pj[2]];
    let d2 = dot(&dv, &dv);
    let far = p.reach * (bound(&me.shape) + bound(&other.shape));
    if d2 >= far * far || d2 <= 1e-12 {
        return 0.0;
    }
    let d = d2.sqrt();
    let u = dv.map(|v| v / d);
    let toward = u.map(|v| -v);
    if d >= p.reach * (reach(&me.shape, &toward) + reach(&other.shape, &u)) {
        return 0.0;
    }
    let (vi, vj) = (pi[3] * pi[3] * pi[3], pj[3] * pj[3] * pj[3]);
    let level = 2.0 * vi * vj / (vi + vj);
    let (si, sj) = (
        me.sap[SUGAR] / vessels::loads(p, me.sap[VEIN]),
        other.sap[SUGAR] / vessels::loads(p, other.sap[VEIN]),
    );
    passes * (sj / vj - si / vi) * level
}

pub fn interact(me: &Cell, other: &Cell, p: &Params, g: &mut Gathered) {
    let (pi, pj) = (&me.pr, &other.pr);
    let dv = [pi[0] - pj[0], pi[1] - pj[1], pi[2] - pj[2]];
    let d2 = dot(&dv, &dv);
    // Cheap bound first: no cell reaches further than its half-length.
    let far = p.reach * (bound(&me.shape) + bound(&other.shape));
    if d2 >= far * far || d2 <= 1e-12 {
        return;
    }
    let d = d2.sqrt();
    let u = dv.map(|v| v / d);
    if cut::is_cut(&me.shape) && cut::is_cut(&other.shape) {
        meet_faces(me, other, g);
    }
    // Each cell reaches toward the other: `u` points from `other` to `me`.
    let toward = u.map(|v| -v);
    let (mine, theirs) = (reach(&me.shape, &toward), reach(&other.shape, &u));
    let rs = mine + theirs;
    let near = p.reach * rs;
    if d >= near {
        return;
    }
    // Overlap: linear repulsion. Gap: adhesion shaped as a tent that returns to zero where the
    // reach ends, so the force has no jump (a jump would amplify rounding differences).
    let s = rs - d;
    let sticking = (-s).min(near - d);
    let coef = (if s > 0.0 {
        p.mob_rep * s
    } else {
        -p.mob_adh * sticking
    }) / d;
    g.disp[0] += coef * dv[0];
    g.disp[1] += coef * dv[1];
    g.disp[2] += coef * dv[2];
    let push = coef * d;
    for (sum, (i, j)) in g.press.iter_mut().zip(PAIRS) {
        *sum += push * u[i] * u[j];
    }
    g.around[0] += u[0];
    g.around[1] += u[1];
    g.around[2] += u[2];
    g.neighbours += 1.0;
    g.squeeze += s.max(0.0);
    for (sum, theirs) in g.slid.iter_mut().zip(other.moved) {
        *sum += theirs;
    }
    for ((sum, theirs), mine) in g.shared.iter_mut().zip(other.felt).zip(me.felt) {
        *sum += theirs - mine;
    }
    // Diffusion follows concentrations: a big cell does not leak into a small one as rich as it.
    // Moving (cj - ci) vi vj / (vi + vj) would level the pair exactly; `diffusion` is the share of
    // that move made per step (twice it, so that equal cells swap diffusion * amount difference).
    let (hi, hj) = (me.h, other.h);
    let (vi, vj) = (pi[3] * pi[3] * pi[3], pj[3] * pj[3] * pj[3]);
    let level = 2.0 * vi * vj / (vi + vj);
    let mut gap = [0, 1, 2, 3].map(|k| (hj[k] / vj - hi[k] / vi) * level);
    // The skin takes auxin up from the walls (`skin_takes`): what leaks between two cells settles
    // with the skin cell holding that many times more.
    // A cell of a vessel does too, as far as `vein_takes` says (`vessels::takes`).
    if p.skin_takes > 0.0 || p.vein_takes > 0.0 {
        let (ti, tj) = (
            (1.0 + p.skin_takes * me.skin) * vessels::takes(p, me.sap[VEIN]),
            (1.0 + p.skin_takes * other.skin) * vessels::takes(p, other.sap[VEIN]),
        );
        gap[0] = (hj[0] / vj / tj - hi[0] / vi / ti) * level;
    }
    for (sum, part) in g.spread.iter_mut().zip(gap) {
        *sum += part;
    }
    g.repressed += (other.repressor / vj - me.repressor / vi) * level;
    // A cell of a vessel loads sugar (`vessels::loads`): it settles that many times richer.
    let (si, sj) = (
        me.sap[SUGAR] / vessels::loads(p, me.sap[VEIN]),
        other.sap[SUGAR] / vessels::loads(p, other.sap[VEIN]),
    );
    g.sugar += vessels::sugar_passes(p, me.sap[VEIN], other.sap[VEIN]) * (sj / vj - si / vi) * level;
    // Active transport: each cell pumps auxin out on the side its pumps sit, in proportion to how
    // squarely the neighbour faces that side. `u` points from `other` to `me`. Both cells compute
    // exact opposites, so what one pumps out is exactly what the other receives. A cell cannot send
    // more than it holds: when its pumps face its neighbours so squarely that it would send more,
    // it shares what it holds between them (`shared`, from the facing of this step, `facing`).
    let mine = pumps_toward(me, &toward, p);
    let theirs = pumps_toward(other, &u, p);
    // What a cell takes in saturates with what it already holds (`takes_in`).
    let moved = hj[0] * theirs / shared(other, p) * takes_in(p, hi[0] / vi)
        - hi[0] * mine / shared(me, p) * takes_in(p, hj[0] / vj);
    g.facing += mine;
    g.pumped += moved;
    // How hard the neighbour draws the pumps: what it holds, or, as steeply as `pin_steep` says,
    // how far it holds more than the cell (`steep_pull`).
    let cj = if p.pin_steep > 0.0 {
        steep_pull(p, hj[0] / vj - hi[0] / vi)
    } else {
        hj[0] / vj
    };
    g.richer[0] -= cj * u[0];
    g.richer[1] -= cj * u[1];
    g.richer[2] -= cj * u[2];
    g.richness += cj;
    let sent = p.diffusion * gap[0] + p.polar * moved;
    g.flux[0] += sent * u[0];
    g.flux[1] += sent * u[1];
    g.flux[2] += sent * u[2];
    let left = sent.min(0.0);
    g.leaving[0] += left * u[0];
    g.leaving[1] += left * u[1];
    g.leaving[2] += left * u[2];
}

/// How hard a neighbour that holds `ahead` more auxin than the cell (a concentration, below zero
/// when it holds less) draws its pumps, when they follow neighbours steeply (`pin_steep` above 0):
/// exponentially, so that the richest neighbour takes nearly all of them. PIN1 of the skin
/// gathers toward the neighbour with the most auxin, and the exponential form of that pull is the
/// most critical part of the model that makes spots of auxin apart on a shoot tip (Smith et al.
/// 2006). Only the shares between neighbours count (the pull is normalised), so the exponent is
/// read against the cell itself and kept below what a float holds.
/// PROTOTYPE (2026-12-09), judge and card, off in the default genome.
#[inline]
pub fn steep_pull(p: &Params, ahead: f32) -> f32 {
    (p.pin_steep * ahead).min(STEEPEST).exp()
}

/// Largest exponent `steep_pull` takes: e to it stays far from the largest float.
const STEEPEST: f32 = 30.0;

/// Share of what a cell does in answer to auxin that the relay it holds lets through, from 0 to
/// 1: the centre of a shoot tip holds auxin and senses it, yet WUS switches off the genes of its
/// auxin response there (Ma et al. 2019).
#[inline]
pub fn answering(p: &Params, relay: f32) -> f32 {
    1.0 - p.relay_dulls * relay / (p.relay_half + relay)
}

/// Share of its full set of auxin pumps a cell carries, from how far it is skin and from the
/// auxin it answers to. The skin of a shoot carries its pumps everywhere; in the layers under it
/// they come up only where an organ starts (Reinhardt et al. 2003), because auxin switches on
/// the genes of its own pumps, through its response genes (Vieten et al. 2005): an inner cell
/// that holds little, or that the relay keeps from answering, pumps little of it away. All of
/// them whatever it is and holds when `pin_half` is zero.
#[inline]
pub fn carries(p: &Params, skin: f32, auxin: f32) -> f32 {
    if p.pin_half > 0.0 {
        skin + (1.0 - skin) * auxin.max(0.0) / (p.pin_half + auxin.max(0.0))
    } else {
        1.0
    }
}

/// Share of what is pumped toward a cell holding `auxin` (a concentration) that it takes in: 1 at
/// none, less the more it holds, as 1 / (1 + `pin_sat` auxin^2). In the model that makes spots of
/// auxin apart on a shoot tip, the flux from one cell to the next saturates with the auxin of the
/// cell that receives, and that saturation sets how far apart the spots lie (Smith et al. 2006,
/// who chose its form without data). 0: a cell takes in all that comes, however much it holds.
/// PROTOTYPE (2026-12-09), judge only until adopted, off in the default genome.
#[inline]
pub fn takes_in(p: &Params, auxin: f32) -> f32 {
    1.0 / (1.0 + p.pin_sat * auxin * auxin)
}

/// Most of what a cell holds that its pumps send in one step. WHY not all: in the same step the
/// cell also loses auxin to diffusion and breakdown; measured 2026-12-13 (embryo, bench
/// seedling, `seed_reserve=8`): a hypocotyl cell of a vessel whose pumps faced its neighbours
/// past saturation (1.08) sent all it held, diffusion took a little more, its auxin went below
/// zero and its shape broke nine steps later. A bound of the time step, not a rule of the cell.
pub const SEND: f32 = 0.9;

/// By how much a cell divides what its pumps send to each neighbour, so that it never sends more
/// than `SEND` of what it holds: one, unless its pumps face its neighbours so squarely that it
/// would. Reads the facing of this step, which the engine writes before the cells exchange
/// anything (`facing`).
#[inline]
pub fn shared(c: &Cell, p: &Params) -> f32 {
    (p.polar * c.shape[OUTFLOW] / SEND).max(1.0)
}

/// How much of its pumps `me` turns toward a neighbour lying along `toward` (a unit vector from
/// `me` to it): as squarely as the pumps face it, as far as the cell carries pumps under the
/// skin (`carries`), and more for a cell of a vessel (`vessels::pumps`).
#[inline]
pub fn pumps_toward(me: &Cell, toward: &[f32; 3], p: &Params) -> f32 {
    let (h, v) = (me.h, me.pr[3] * me.pr[3] * me.pr[3]);
    dot(&me.pin, toward).max(0.0)
        * carries(p, me.skin, h[0] / v * answering(p, h[3] / v))
        * vessels::pumps(p, me.sap[VEIN])
}

/// How much of its pumps `me` turns toward `other` if they touch as `interact` says, else zero:
/// what `interact` adds to `Gathered::facing`. The engine sums it over the neighbours of a cell
/// before the cells exchange anything, so that a cell shares what it holds between the
/// neighbours it has now. WHY: measured 2026-12-11 (`first_nan`, bench seedling, seed 1, step
/// 7315): read from the step before, the facing missed a neighbour a division had just brought;
/// the cell sent more auxin than it held, went negative, and its shape broke a few steps later.
pub fn facing(me: &Cell, other: &Cell, p: &Params) -> f32 {
    let (pi, pj) = (&me.pr, &other.pr);
    let dv = [pi[0] - pj[0], pi[1] - pj[1], pi[2] - pj[2]];
    let d2 = dot(&dv, &dv);
    let far = p.reach * (bound(&me.shape) + bound(&other.shape));
    if d2 >= far * far || d2 <= 1e-12 {
        return 0.0;
    }
    let d = d2.sqrt();
    let u = dv.map(|v| v / d);
    let toward = u.map(|v| -v);
    if d >= p.reach * (reach(&me.shape, &toward) + reach(&other.shape, &u)) {
        return 0.0;
    }
    pumps_toward(me, &toward, p)
}

/// The part of a cell of volume `volume` that makes things: all of it, or, as far as
/// `made_cytoplasm` says, no more than a cell of dividing size holds. A cell makes auxin with
/// the enzymes of its cytoplasm (TAA1, YUCCA, Zhao 2010); a cell past dividing size grows by
/// its vacuole, which fills most of a mature cell, while its cytoplasm stays a thin layer along
/// the wall (Owens and Poole 1979; Esau 1965). Measured 2026-12-11 on the card (bench seedling,
/// 24000 steps): the cells of the mature stem are two to three times the volume of those of the
/// tip, every cell makes a little auxin in proportion to its volume, and that background makes
/// 77 % of the plant's auxin; the tip, 10 to 17 %.
/// PROTOTYPE (2026-12-11), judge and card, off in the default genome.
#[inline]
pub fn cytoplasm(p: &Params, volume: f32) -> f32 {
    volume - p.made_cytoplasm * (volume - p.r_div * p.r_div * p.r_div).max(0.0)
}

/// Auxin a cell makes and loses in one step, as amounts: made, lost by plain decay, broken down
/// by what auxin itself switches on. `lit` is the light it receives.
#[inline]
pub fn turnover(me: &Cell, lit: f32, p: &Params) -> [f32; 3] {
    let volume = me.pr[3] * me.pr[3] * me.pr[3];
    let held = me.h[0];
    // Auxin is made everywhere, more where light reaches the cell, and more in a young cell, by
    // its cytoplasm (`cytoplasm`).
    let made =
        (p.production + p.light_production * lit + p.young_production * me.youth) * cytoplasm(p, volume);
    // Auxin switches on its own breakdown: a cell full of it loses it faster.
    let dose = held / volume;
    [made, p.decay * held, p.burn * held * dose / (p.burn_half + dose)]
}

/// How strongly cytokinin calls in a cell, from 0 to 1: it holds cytokinin while auxin is scarce.
/// A cell has brakes on its answer to cytokinin, and the relay it holds lifts them (WUS switches
/// off the type-A ARR genes, Leibfried et al. 2005): a cell that holds relay hears cytokinin
/// better, so the relay sustains its own making. Auxin lifts the same brakes in its own way
/// (through MONOPTEROS, Zhao et al. 2010): in a shoot tip it helps cytokinin, it does not oppose
/// it. Where auxin peaks, a cell switches cytokinin off on its own (AHP6, Besnard et al. 2014):
/// that is `ck_block`.
#[inline]
pub fn ck_call(p: &Params, auxin: f32, cytokinin: f32, relay: f32) -> f32 {
    ck_heard(p, auxin, cytokinin, relay) * (p.ck_block / (p.ck_block + auxin))
}

/// How well a cell hears the cytokinin it holds, from 0 to 1, through its brakes: the part of
/// `ck_call` that comes before auxin switches cytokinin off.
#[inline]
pub fn ck_heard(p: &Params, auxin: f32, cytokinin: f32, relay: f32) -> f32 {
    // As a switch: the dose counts at the power `relay_steep` (1: in proportion).
    let (frees, held) = (
        p.relay_frees.powf(p.relay_steep),
        relay.max(0.0).powf(p.relay_steep),
    );
    let brakes = frees / (frees + held) / (1.0 + p.auxin_lifts * auxin.max(0.0));
    let half = p.ck_half * (1.0 + p.ck_brake * brakes);
    cytokinin / (half + cytokinin)
}

/// Share of the cytokinin call a cell still hears through the restraint signal it holds.
#[inline]
pub fn heard(p: &Params, restraint: f32) -> f32 {
    p.restraint_half / (p.restraint_half + restraint)
}

/// Share of the walls of a cell that face no other cell, from 0 to 1: how far its neighbours lie
/// on one side of it. It is what the cell touches of the soil around it. A cell surrounded evenly
/// reads little (0.06 to 0.18 measured inside a stem), a flat side one half, a lone cell one.
#[inline]
pub fn exposed(g: &Gathered) -> f32 {
    if g.neighbours > 0.0 {
        dot(&g.around, &g.around).sqrt() / g.neighbours
    } else {
        1.0
    }
}

/// Whether a cell belongs to the skin, from 0 to 1: how much the directions of its neighbours
/// agree beyond what chance gives. It is the mean cosine between two of them (1 when all lie the
/// same way, 0 when they lie at random, below 0 when they are spread evenly), as a length.
///
/// WHY: not `exposed`. Being skin is an identity, not a share: measured 2026-11-26, the little
/// that `exposed` reads inside, times the many inner cells, made two thirds of the restraint
/// signal the skin alone was meant to make.
#[inline]
pub fn skin(g: &Gathered) -> f32 {
    let n = g.neighbours;
    if n < 2.0 {
        return 1.0;
    }
    ((dot(&g.around, &g.around) - n) / (n * n - n)).max(0.0).sqrt()
}

/// New state of a cell once every neighbour has been gathered.
#[inline]
pub fn finish(me: &Cell, g: &Gathered, p: &Params) -> Cell {
    let (pi, s, hi) = (&me.pr, &me.shape, &me.h);
    let volume = pi[3] * pi[3] * pi[3];
    let lit = soil::light(p, pi) * canopy::open(p, &g.crossed, &g.far);
    let [made, decayed, burnt] = turnover(me, lit, p);
    let auxin = hi[0] + p.diffusion * g.spread[0] + p.polar * g.pumped + made - decayed - burnt;
    // Cytokinin is made where light reaches the cell, as far as `ck_skin` says only by young skin,
    // then wanders with no preferred direction.
    let maker = 1.0 - p.ck_skin + p.ck_skin * me.skin * me.youth;
    // A meristematic cell makes its own, too (`stm_ck`).
    let cytokinin = hi[1] + p.ck_diffusion * g.spread[1] + p.ck_light * lit * volume * maker
        - p.ck_decay * hi[1]
        + p.stm_ck * me.meristem * volume;
    // Even growth, up to the dividing size: holding a lot of auxin, or holding cytokinin while
    // auxin is scarce.
    let (ca, cc, cw) = (hi[0] / volume, hi[1] / volume, hi[3] / volume);
    let hears = ck_heard(p, ca, cc, cw);
    // The relay holds down what a cell does in answer to auxin (`answering`). Switching cytokinin
    // off where auxin peaks (AHP6) is such an answer.
    let told = cw / (p.relay_half + cw);
    let answering = answering(p, cw);
    let ck_push = hears * (p.ck_block / (p.ck_block + ca * answering));
    // The seed reserve a cell still holds feeds its growth and keeps it young, whatever its
    // hormones say: an embryo lives on its food before any signal can tell its cells apart.
    let cr = me.sap[SUGAR] / volume;
    let fill = cr / (p.reserve_half + cr);
    // Sugar wakes only a meristematic cell: its identity when it has one apart from youth.
    let on = p.identity_rate > 0.0;
    // In a shoot tip, only with auxin (`sugar::with_auxin`).
    let fed = sugar::wakes(p, fill, if on { me.meristem } else { me.youth }) * sugar::with_auxin(p, ca);
    // A cell that has switched on the genes of a new organ grows and stays young by them (below).
    let drive = ca / (p.half_sat + ca) + ck_push + fed + me.bud;
    // The soil holds the cell and pushes back on it, but only through the walls that press on soil
    // rather than on other cells: a cell surrounded evenly touches no soil, a lone cell or the tip
    // of a column does. Held everywhere, the cells inside a root could not make room for their
    // growth and piled up (measured 2026-11-25: 40 neighbours, overlaps deeper than a radius).
    let soil = soil::share(p, pi);
    let exposed = exposed(g);
    // Cytokinin does not keep a cell young by itself: where it calls, the cell makes a relay that
    // passes from cell to cell, and the relay does. The restraint signal dulls that call.
    let reading = ck_push * heard(p, hi[2] / volume);
    // Only a cell of the meristem switches the relay on, as far as `relay_young` says: a cell
    // that has matured has lost that competence (WUS is held to the organising centre, where the
    // cytokinin receptor AHK4 is, Gordon et al. 2009).
    // Nor the skin, as far as `relay_inner` says: WUS is made under the outer layers.
    // That competence is the cell's youth, or its meristem identity as far as `relay_identity`
    // says.
    let state = me.youth + p.relay_identity * (me.meristem - me.youth);
    let competent = (1.0 - p.relay_young + p.relay_young * state) * (1.0 - p.relay_inner * me.skin);
    // Sugar switches the relay on too, through TOR, even with no cytokinin heard (`sugar::calls`).
    let induced = sugar::calls(p, reading, cr / (p.reserve_half + cr));
    // Under the skin, the repressor it sends keeps the relay from being made (`skin_represses`).
    let kept = if p.skin_represses > 0.0 {
        let cq = me.repressor / volume;
        p.repress_half / (p.repress_half + cq)
    } else {
        1.0
    };
    let relay = hi[3] + p.relay_diffusion * g.spread[3] + p.relay_made * induced * competent * volume * kept
        - p.relay_decay * hi[3];
    // The wall stiffens as the cell matures (`wall_hardens`).
    let wall = me.wall + p.wall_hardens * ((1.0 - me.youth) - me.wall);
    // The skin makes that repressor as far as it is skin; it wanders a short way.
    let repressor = me.repressor + p.repress_diffusion * g.repressed + p.skin_represses * me.skin * volume
        - p.repress_decay * me.repressor;
    // A cell of the skin that holds relay makes the restraint signal, which goes back to where
    // the relay is made (`centre::makes_restraint`: which cells, at which dose).
    let restraint =
        hi[2] + p.restraint_diffusion * g.spread[2] + centre::makes_restraint(p, told, skin(g)) * volume
            - p.restraint_decay * hi[2];
    let push = dot(&g.disp, &g.disp).sqrt();
    let held = (1.0 - p.soil_grip * soil * exposed / push.max(1e-12)).max(0.0);
    // A cell grows by pushing its wall out with its own pressure: what presses back on the wall
    // holds the growth, and stops it once it matches that pressure (Lockhart 1965).
    let free = (1.0 - p.squeeze_hold * g.squeeze / pi[3]).max(0.0);
    let slowed = free / (1.0 + p.soil_hardness * soil * exposed);
    // How far the cell answers auxin the way a shoot does (see `bud` below): as a switch on the
    // dose, only as far as it hears cytokinin and as the relay lets it.
    let peak = ca.max(0.0).powf(p.bud_steep);
    let switched = peak / (p.bud_half.powf(p.bud_steep) + peak);
    let answers = hears * answering;
    // Where auxin is answered, the walls under the skin soften before anything grows out
    // (Peaucelle et al. 2011): a softer wall yields more to the same pressure.
    let soft = 1.0 + p.wall_soft * (1.0 - me.skin) * switched * answers;
    let mut even = (pi[3] + p.growth * drive.min(1.0) * slowed * soft)
        .min(p.r_div)
        .max(pi[3]);
    // The growth direction (how the wall lets the cell grow) turns away from the way the cell is stretched the most, too: the fibres of a wall line
    // up with the strongest pull on it and hold against it, so the cell grows across that pull
    // (Hamant et al. 2008), which is toward where it is the least stretched or the most squeezed.
    // WHY: the stress it feels, not `g.press`. Measured 2026-12-03: what one cell reads from its
    // few contacts is noise (the most squeezed direction lies at random, and stays so for a
    // thousand steps); the direction of the organ is in the field its walls share.
    // The cell itself never turns.
    let old = dir(s);
    let eased = apply(&me.felt, &old);
    let a = [0, 1, 2].map(|k| old[k] + p.stress_align * eased[k]);
    // The wall that bears the pull on a skin cell is its outer one: as far as the cell is skin,
    // its growth direction stays in the plane of the skin.
    let out = g.around.map(|v| v / dot(&g.around, &g.around).sqrt().max(1e-12));
    let through = me.skin * dot(&a, &out);
    let a = [0, 1, 2].map(|k| a[k] - through * out[k]);
    let len = dot(&a, &a).sqrt();
    // A direction that nothing is left of (it pointed straight through the skin) is kept.
    let a = if len > 1e-6 { a.map(|v| v / len) } else { old };
    // Growth along that direction adds volume, like water taken up: some auxin helps, too much
    // holds it back, and it fades as the cell nears its longest.
    // With walls that harden (`wall_hardens`), only a young cell stops at the length where it
    // divides; one that has matured goes on as far as `wall_longest`, as its wall still yields.
    let walls = p.wall_hardens > 0.0;
    let limit = if walls {
        p.max_half_length + (p.wall_longest - p.max_half_length).max(0.0) * (1.0 - me.youth)
    } else {
        p.max_half_length
    };
    let room = (1.0 - crate::cut::longest(s) / (p.r_div * limit)).max(0.0);
    // A stiffer wall yields less to the same pressure.
    let yields = if walls { 1.0 - me.wall } else { 1.0 };
    // Light holds that growth back: in the dark a cell stretches faster.
    let dark = 1.0 + p.dark_stretch * (1.0 - lit);
    // In the dark, the PIFs a cell keeps let it stretch even with little auxin (`pif_stretch`).
    let heard = ca / (p.e_half + ca);
    let heard = heard + p.pif_stretch * (1.0 - lit) * (1.0 - heard);
    let mut eps = p.elong * heard * (p.e_block / (p.e_block + ca)) * room * slowed * dark * soft * yields;
    // Growth is paid in sugar: a cell grows only as far as it can pay (`sugar::afford`).
    if p.growth_cost > 0.0 {
        let wanted = even.powi(3) * (1.0 + eps) - volume;
        let paid = sugar::afford(p, me.sap[SUGAR], wanted);
        even = pi[3] + (even - pi[3]) * paid;
        eps *= paid;
    }
    let mut shape = with_dir(&grow_along(&grow_even(s, even / pi[3]), &a, eps), a);
    shape[OUTFLOW] = g.facing;
    let mut pin = polarise(me, g, p, ca);
    pin[3] = lit;
    // A cell stays young where auxin gathers (root tip), or where cytokinin gathers while auxin
    // is scarce (shoot tip); it matures elsewhere, and turns young again if they come back.
    // Only as far as it is still meristematic, though: a cell that has left the meristem is
    // committed and no call brings it back (`fate::competence`).
    // With an identity apart from youth (`fate::identity`), youth is how active the cell is: it is
    // called as before, sugar included, but only as far as the cell is meristematic, and the
    // identity is called by the signals of the meristem alone, not by sugar, which only wakes it.
    // A new organ that leaves the meristem (`bud_leaves`) is kept young by its own genes, not
    // through the meristem's identity.
    let calls = if on && p.bud_leaves > 0.0 {
        ((ca / (p.youth_half + ca) + told + fed).min(1.0) * me.meristem + me.bud).min(1.0)
    } else if on {
        (ca / (p.youth_half + ca) + told + fed + me.bud).min(1.0) * me.meristem
    } else {
        (ca / (p.youth_half + ca) + told + fed + me.bud).min(1.0) * fate::competence(p, me.youth)
    };
    let meristem = fate::identity(
        p,
        me.meristem,
        (ca / (p.youth_half + ca) + told + me.bud).min(1.0),
        // A new organ leaving the meristem (`bud_leaves`), or an organ that already is one
        // (`organ_silences`), keeps the identity off.
        (p.bud_leaves * me.bud + p.organ_silences * me.organ).min(1.0),
        // It holds itself by what keeps it at the cell's pole (`fate::memory`).
        fate::memory(p, me.shoot, hears, ca / (p.youth_half + ca)),
    );
    // The flank of a shoot answers auxin in its own way: where the auxin of the skin peaks, its
    // cells switch on genes that make them proliferate (AINTEGUMENTA and PLETHORA, through
    // MONOPTEROS: Prasad et al. 2011, Pinon et al. 2013), as a switch, and only as far as they
    // are still young (a cell that has matured no longer answers). The daughters of a cell keep
    // them on, and a cell that leaves the skin or loses its auxin lets them go, slowly.
    // Auxin alone does not do it. The cell answers only as far as it hears cytokinin: a shoot
    // tip in the dark stops making organs, and cytokinin brings them back (Yoshida et al. 2011).
    // And the relay holds that answer down, like any answer to auxin (above): the centre of a tip
    // makes no organ. So the answer lives in a ring around the centre of a tip, wherever the auxin is put
    // (Reinhardt et al. 2003), and nowhere in a root, which holds neither light nor cytokinin.
    let bud = me.bud + p.bud_rate * (me.skin * me.youth * switched * answers - me.bud);
    // A cell starved of sugar holds its youth where it is (`sugar::pace`).
    let youth = me.youth + p.youth_rate * sugar::pace(p, fill) * (calls - me.youth);
    // A cell becomes skin where part of its walls faces no other cell, and stops being so once
    // buried: slowly, so that it is an identity it keeps, not a reading that changes with every
    // neighbour.
    // WHY: not `skin(g)`. Measured 2026-12-03 on a stem of 6000 cells: on a flat, well packed
    // side the neighbours of a cell spread all around it in the plane of the skin and `skin`
    // reads zero for four cells of the surface in ten; `exposed` reads 0.22 to 0.72 on the
    // surface and 0.04 to 0.26 inside.
    let outside = exposed.powf(p.skin_steep);
    let becoming = outside / (p.skin_half.powf(p.skin_steep) + outside);
    let skin = me.skin + p.skin_rate * (becoming - me.skin);
    // The walls of a tissue are one continuous frame: the stress in the walls of a cell follows
    // what its neighbours do to it, and evens out with the stress in the walls next to it.
    let mut felt = me.felt;
    for (k, f) in felt.iter_mut().enumerate() {
        *f += p.stress_memory * (g.press[k] - *f) + p.stress_spread * g.shared[k];
    }
    // Sugar levels out with the neighbours; the cell becomes a vessel where auxin flows through it.
    // A lit cell makes sugar, growth spends it.
    let r = even * (1.0 + eps).powf(1.0 / 3.0);
    let mut sap = me.sap;
    sap[SUGAR] += g.sugar + sugar::made(p, lit, me.youth, volume);
    if p.growth_cost > 0.0 {
        sap[SUGAR] = (sap[SUGAR] - p.growth_cost * (r.powi(3) - volume)).max(0.0);
    }
    sap[VEIN] = vessels::becomes(p, me.sap[VEIN], dot(&g.flux, &g.flux).sqrt() / volume, me.youth);
    let mut step = g.disp.map(|v| held * v);
    // A cell glued among its neighbours does not slide past them: its move is drawn toward the
    // mean move of the neighbours it touches (`slide_drag`). Where the tissue stretches evenly,
    // that mean is the cell's own move, and nothing changes.
    if p.slide_drag > 0.0 && g.neighbours > 0.0 {
        for (v, slid) in step.iter_mut().zip(g.slid) {
            *v += p.slide_drag * (slid / g.neighbours - *v);
        }
    }
    let mut at = [0, 1, 2].map(|k| pi[k] + step[k]);
    if cut::is_cut(&shape) {
        let (round, shift) = settle_faces(&shape, g, p, r);
        shape = round;
        for k in 0..3 {
            at[k] += shift[k];
        }
    }
    let moved = if p.slide_drag > 0.0 {
        [0, 1, 2].map(|k| at[k] - pi[k])
    } else {
        [0.0; 3]
    };
    Cell {
        pr: [at[0], at[1], at[2], r],
        shape,
        h: [auxin, cytokinin, restraint, relay],
        pin,
        youth,
        skin,
        felt,
        bud,
        sap,
        meristem,
        axis: follow_axis(me, p),
        repressor,
        wall,
        moved,
        // Where it answers as a new organ, the cell may become an organ for good (`bud_organ`).
        organ: if p.bud_organ > 0.0 {
            fate::founds(p, me.organ, me.bud)
        } else {
            me.organ
        },
        shoot: me.shoot,
        origin: me.origin,
    }
}

/// The axis of a cell after one step: it moves toward where its pumps sit, as fast as
/// `axis_rate` says, so that it keeps the side they have kept for long and forgets a side they
/// visit for a while. A cell inherits the polarity of its tissue and keeps it through its
/// divisions: the pumps of a daughter go back to the side of its mother (Kleine-Vehn and Friml
/// 2008), and the inner cells of a stem pump auxin toward the root whatever the gravity (stems
/// transport toward their base in orbit and upside down, Went and Thimann 1937). Pumps that sit
/// long on another side (where a flow has carved a new path, Sauer et al. 2006) end by turning
/// the axis.
pub fn follow_axis(me: &Cell, p: &Params) -> [f32; 3] {
    [0, 1, 2].map(|k| me.axis[k] + p.axis_rate * (me.pin[k] - me.axis[k]))
}

/// The flat faces of a cut cell after one step, for a cell of radius `r` (the radius of the
/// sphere of its volume). A face that meets the face answering it meets it halfway (the two copies
/// of the shared wall stay one plane); behind it, the cell rounds off (`cut::round_off`), so the
/// face shrinks and is gone once the cell is round. The
/// ellipsoid then gives back or takes the volume the faces moved, and a cell left with no face is
/// centred on its ellipsoid again. Gives the shape and how far the position moves.
fn settle_faces(s: &Shape, g: &Gathered, p: &Params, r: f32) -> (Shape, [f32; 3]) {
    let mut out = *s;
    for k in 0..2 {
        let Some((_, w)) = cut::face(s, k) else {
            continue;
        };
        if g.face_met[k] > 0.0 {
            // A wall never passes the position of its cell.
            out[FACES[k] + 3] = (w + 0.5 * g.face_gap[k]).max(0.05 * r);
        }
        // Pressed or not, the cell rounds off behind its face: an ellipsoid stands for a cell,
        // and one kept from the mother would outlive the wall that cut it (measured 2026-12-09:
        // faces held for good left cells as slivers of their grandmother's ellipsoid).
        out = cut::round_off(&out, k, p.face_relax);
    }
    let out = cut::conserve(&out, 4.0 / 3.0 * std::f32::consts::PI * r * r * r);
    cut::recentre(&out)
}

/// The pumps move toward a target made of two ways of placing them, both at work in every cell
/// (Bayer et al. 2009), plus the pull of gravity:
/// - toward the neighbours that hold the most auxin (up the gradient, Jönsson et al. 2006),
///   which wins while the cell holds little auxin;
/// - along the auxin already flowing through the cell (with the flux, canalisation, Mitchison
///   1980), which wins once it holds a lot: the more auxin flows one way, the more is pumped
///   that way; as far as `pin_leaves` says, along the auxin that leaves the cell only (a pump
///   sits on the wall auxin goes out through, and auxin coming in through a wall puts none on
///   the wall across);
/// - toward the lower side, where the heavy grains of the cell settle (statoliths);
/// - toward the root end of the cell's own axis (`Cell::axis`), as far as `pin_axis` says and
///   as far as the cell lies inside the plant: the inner cells of a stem carry their pumps on
///   their lower side, toward the root (Benková et al. 2003);
/// - toward the shoot end of that axis, as far as `skin_axis` says and as far as the cell is
///   skin: the skin carries auxin the other way, toward the tip, in the shoot (PIN1 of the outer
///   layer points to the summit, Reinhardt et al. 2003) as in the root (PIN2 of the root skin
///   points to the shoot, Müller et al. 1998; Blilou et al. 2005).
///
/// Pumps hold their place by themselves: a cell keeps taking them in and putting them back on
/// the same side (Kleine-Vehn et al. 2011), and auxin itself holds them at the wall (Paciorek et
/// al. 2005). As far as a cell holds them so (`pin_hold`), nothing fades when the pulls fade: the
/// pulls only move the pumps, as fast as they are strong.
///
/// The polarity never gets longer than one (all the pumps on one side).
fn polarise(me: &Cell, g: &Gathered, p: &Params, auxin: f32) -> [f32; 4] {
    let [uphill, along, down] = pulls(g, p, auxin);
    let q = &me.pin;
    let basal = p.pin_axis * (1.0 - me.skin) - p.skin_axis * me.skin;
    let mut t = [0, 1, 2].map(|k| uphill[k] + along[k] + down[k] + basal * me.axis[k]);
    // The skin keeps its pumps off its inner wall (`skin_flat`): the part of the target that
    // points into the tissue (against `around`, the way out) leaves it.
    if p.skin_flat > 0.0 {
        let out = g.around.map(|v| v / dot(&g.around, &g.around).sqrt().max(1e-12));
        let into = dot(&t, &out).min(0.0) * p.skin_flat * me.skin;
        t = [0, 1, 2].map(|k| t[k] - into * out[k]);
    }
    // Share of its pumps the cell takes off the side they sit on: all of them when nothing holds
    // them there, only as many as the pulls move when they hold their place.
    let leaving = 1.0 - p.pin_hold + p.pin_hold * dot(&t, &t).sqrt();
    let n = [0, 1, 2].map(|k| q[k] + p.pin_rate * (t[k] - leaving * q[k]));
    let len = dot(&n, &n).sqrt();
    let keep = if len > 1.0 { 1.0 / len } else { 1.0 };
    [n[0] * keep, n[1] * keep, n[2] * keep, 0.0]
}

/// The three pulls on the pumps of a cell that holds `auxin` (a concentration), as vectors:
/// toward its richer neighbours, along the auxin flowing through it, down (`polarise`).
pub fn pulls(g: &Gathered, p: &Params, auxin: f32) -> [[f32; 3]; 3] {
    let follow = auxin / (p.pin_switch + auxin);
    let uphill = (1.0 - follow) / g.richness.max(1e-12);
    // The flow the pumps follow: all that passes through the cell, or only what leaves it.
    let flow = if p.pin_leaves > 0.0 {
        [0, 1, 2].map(|k| g.flux[k] + p.pin_leaves * (g.leaving[k] - g.flux[k]))
    } else {
        g.flux
    };
    let strength = dot(&flow, &flow).sqrt();
    let along = follow / (p.flux_half + strength);
    // What the neighbours hold on average, taken out of the sum as far as the cell reads fairly:
    // what is left is how they differ, which even neighbours do not.
    let even = p.pin_fair * g.richness / g.neighbours.max(1.0);
    // The skin holds no heavy grains: as far as a cell is skin, it senses gravity less.
    // Heavy grains form where auxin peaks (the cap of a root forms at its auxin maximum,
    // Sabatini et al. 1999): a cell holds them as far as it holds auxin.
    let grains = if p.statolith_half > 0.0 {
        auxin / (p.statolith_half + auxin)
    } else {
        1.0
    };
    let down = p.gravisense * grains * (1.0 - p.grav_skin * skin(g)).max(0.0);
    [
        [0, 1, 2].map(|k| uphill * (g.richer[k] + even * g.around[k])),
        [0, 1, 2].map(|k| along * flow[k]),
        [0, 1, 2].map(|k| down * p.gravity[k]),
    ]
}

/// One division round, in index order. A young cell that reaches the dividing size or its
/// longest half-length engages: it settles the plane it will divide along (a random direction
/// leaning toward its long axis, as much as the cell is long), and a plate starts at its centre
/// (the preprophase band, then the phragmoplast). At every round the plate grows by
/// `plate_speed`; once it reaches the wall the cell is cut in two halves, which share volume and
/// hormones. Each daughter keeps the ellipsoid of its mother and a flat face where the plate was
/// (`cut`), so the outline does not change at the cut.
/// The daughter of the n-th cell cut in a round gets index `count + n`; nothing is cut beyond the
/// capacity (the plate waits at the wall). Returns how many flat faces still pressed by a
/// neighbour were lost for want of a slot.
pub fn divide(cells: &mut Cells, p: &Params, epoch: u32) -> usize {
    let count = cells.count;
    let capacity = cells.capacity();
    let longest = p.r_div * p.max_half_length * LENGTH_MARGIN;
    let mut rank = 0;
    let mut dropped = 0;
    for i in 0..count {
        let (m, s) = (cells.pr[i], cells.shape[i]);
        if s[PLATE] < 0.0 {
            if cells.youth[i] > YOUNG && (m[3] >= p.r_div || cut::longest(&s) >= longest) {
                let v = cut::long_axis(&s, &axis(p.seed, i as u32, epoch));
                let inv = 1.0 / dot(&v, &v).max(1e-24).sqrt();
                let shape = &mut cells.shape[i];
                shape[PLATE] = 0.0;
                shape[PLATE_DIR..PLATE_DIR + 3].copy_from_slice(&v.map(|c| c * inv));
            }
            continue;
        }
        let d = [s[PLATE_DIR], s[PLATE_DIR + 1], s[PLATE_DIR + 2]];
        let plate = s[PLATE] + p.plate_speed;
        if plate < cut::rim(&s, &d) {
            cells.shape[i][PLATE] = plate;
            continue;
        }
        let j = count + rank;
        rank += 1;
        if j >= capacity {
            cells.shape[i][PLATE] = plate;
            continue;
        }
        let h = cells.h[i].map(|v| v * 0.5);
        let pin = cells.pin[i];
        let youth = cells.youth[i];
        let skin = cells.skin[i];
        let felt = cells.felt[i];
        let bud = cells.bud[i];
        // What the cell holds is shared; what it is (a vessel) is not.
        let mut sap = cells.sap[i].map(|v| v * 0.5);
        sap[VEIN] = cells.sap[i][VEIN];
        let meristem = cells.meristem[i];
        let axis = cells.axis[i];
        let repressor = cells.repressor[i] * 0.5;
        let wall = cells.wall[i];
        let moved = cells.moved[i];
        let organ = cells.organ[i];
        let shoot = cells.shoot[i];
        let origin = cells.origin[i];
        for (k, side) in [(i, -1.0), (j, 1.0)] {
            let (pr, shape, lost) = half(&m, &s, &d, side);
            dropped += lost;
            cells.set(
                k,
                Cell {
                    pr,
                    shape,
                    h,
                    pin,
                    youth,
                    skin,
                    felt,
                    bud,
                    sap,
                    meristem,
                    axis,
                    repressor,
                    wall,
                    moved,
                    organ,
                    shoot,
                    origin,
                },
            );
        }
    }
    cells.count = (count + rank).min(capacity);
    dropped
}

/// The half of cell (`m`, `s`) on the `side` (-1 or 1) of its plate of normal `d`, which passes
/// through its position: its position (halfway from the plate to its far end), its shape (the
/// ellipsoid of its mother, with the plate as a new flat face facing its sister, and the faces of
/// its mother it still touches), and how many pressed faces it lost for want of a slot.
fn half(m: &[f32; 4], s: &Shape, d: &[f32; 3], side: f32) -> ([f32; 4], Shape, usize) {
    let toward = d.map(|v| side * v);
    let far = 0.5 * cut::reach(s, &toward);
    let delta = toward.map(|v| v * far);
    let mut out = *s;
    out[PLATE] = NO_PLATE;
    for k in 0..3 {
        out[CENTRE + k] -= delta[k];
    }
    // The faces of the mother, seen from the daughter, kept while they still cut its ellipsoid.
    let mut faces = [None; 3];
    faces[0] = Some((d.map(|v| -side * v), far));
    let mut n_kept = 1;
    for k in 0..2 {
        if let Some((n, w)) = cut::face(s, k) {
            let w = w - dot(&n, &delta);
            if w < cut::reach_round(&out, &n) {
                faces[n_kept] = Some((n, w));
                n_kept += 1;
            }
        }
    }
    for (k, f) in FACES.iter().enumerate() {
        let (n, w) = faces[k].unwrap_or(([0.0; 3], FREE));
        out[*f..*f + 4].copy_from_slice(&[n[0], n[1], n[2], w]);
    }
    let lost = usize::from(faces[2].is_some());
    let r = cut::radius_cut(&out);
    ([m[0] + delta[0], m[1] + delta[1], m[2] + delta[2], r], out, lost)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::bare;
    use crate::params::INV_CBRT2;
    use crate::shape::{extent, radius, sphere};

    /// Division rounds until the plant has more cells (or 1000 rounds went by): a cell engages,
    /// then its plate crosses it.
    fn divide_now(cells: &mut Cells, p: &Params, epoch: u32) {
        let before = cells.count;
        for k in 0..1000 {
            divide(cells, p, epoch + k);
            if cells.count != before {
                return;
            }
        }
    }

    fn plate_dir(s: &Shape) -> [f32; 3] {
        [s[PLATE_DIR], s[PLATE_DIR + 1], s[PLATE_DIR + 2]]
    }

    /// Whether the point `x` lies in the cell at `pr` with shape `s` (`tol` of slack).
    fn holds(pr: &[f32; 4], s: &Shape, x: &[f32; 3], tol: f32) -> bool {
        let q = [0, 1, 2].map(|k| x[k] - pr[k] - s[CENTRE + k]);
        let nq = [
            s[0] * q[0] + s[3] * q[1] + s[4] * q[2],
            s[3] * q[0] + s[1] * q[1] + s[5] * q[2],
            s[4] * q[0] + s[5] * q[1] + s[2] * q[2],
        ];
        let inside = dot(&q, &nq) <= 1.0 + tol;
        let rel = [0, 1, 2].map(|k| x[k] - pr[k]);
        inside && (0..2).all(|k| cut::face(s, k).is_none_or(|(n, w)| dot(&n, &rel) <= w + tol))
    }

    /// The half of a unit ball on the `side` of x, at `x`, seen from its centre of mass.
    fn half_ball(x: f32, side: f32) -> Cell {
        let mut c = Cells::seed(&bare(), 1, 0.0).get(0);
        c.pr = [x, 0.0, 0.0, INV_CBRT2];
        c.shape = sphere(1.0, [0.0, 0.0, 1.0]);
        c.shape[CENTRE] = 0.375 * side;
        let f = FACES[0];
        c.shape[f..f + 4].copy_from_slice(&[side, 0.0, 0.0, 0.375]);
        c.youth = 0.0;
        c
    }

    fn still() -> Params {
        Params {
            growth: 0.0,
            elong: 0.0,
            ..bare()
        }
    }

    #[test]
    fn sister_faces_stay_one_plane_until_they_round_off() {
        use crate::Engine;
        let p = still();
        let mut cells = Cells::seed(&p, 2, 0.0);
        cells.count = 2;
        // Pressed: their faces overlap by 0.05.
        cells.set(0, half_ball(0.0, 1.0));
        cells.set(1, half_ball(0.7, -1.0));
        let mut e = crate::reference::Reference::new(&p, &cells);
        let mut steps = 0;
        loop {
            e.step();
            steps += 1;
            let c = e.snapshot().unwrap_or_else(|_| cells.clone());
            let (a, b) = (c.get(0), c.get(1));
            let (Some((na, wa)), Some((_, wb))) = (cut::face(&a.shape, 0), cut::face(&b.shape, 0)) else {
                break;
            };
            let at = |x: &Cell| [x.pr[0], x.pr[1], x.pr[2]];
            let gap = (dot(&na, &at(&b)) - wb) - (dot(&na, &at(&a)) + wa);
            // The two copies of the wall meet at every step, then the cells move: they stay
            // within what a cell moves in one step.
            assert!(gap.abs() < 2e-2, "{gap}");
            assert!(steps < 200, "the faces never rounded off");
        }
        // Gone after some steps, not at once.
        assert!(steps > 5, "{steps}");
    }

    #[test]
    fn a_free_face_rounds_off_without_a_jump_and_keeps_the_volume() {
        let p = still();
        let mut c = half_ball(0.0, 1.0);
        let start = c.pr[3];
        let mut last = cut::reach(&c.shape, &[1.0, 0.0, 0.0]);
        let mut steps = 0;
        while cut::is_cut(&c.shape) && steps < 2000 {
            c = finish(&c, &Gathered::default(), &p);
            steps += 1;
            assert!((c.pr[3] - start).abs() < 1e-4, "radius moved to {}", c.pr[3]);
            if cut::is_cut(&c.shape) {
                assert!((cut::radius_cut(&c.shape) - c.pr[3]).abs() < 1e-4);
                let now = cut::reach(&c.shape, &[1.0, 0.0, 0.0]);
                assert!((now - last).abs() <= p.face_relax * 1.0 + 1e-6, "{last} -> {now}");
                last = now;
            }
        }
        assert!(!cut::is_cut(&c.shape), "still cut after {steps} steps");
        // Round again: centred on its ellipsoid.
        assert_eq!(c.shape[CENTRE..CENTRE + 3], [0.0; 3]);
        assert!((radius(&c.shape) - start).abs() < 1e-3);
    }

    #[test]
    fn a_ready_cell_engages_before_it_cuts() {
        let p = bare();
        let mut cells = Cells::seed(&p, 2, 1.0);
        divide(&mut cells, &p, 0);
        assert_eq!((cells.count, cells.shape[0][PLATE]), (1, 0.0));
        let d = plate_dir(&cells.shape[0]);
        assert!((dot(&d, &d) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn the_plate_crosses_the_cell_at_its_own_speed() {
        let p = Params {
            plate_speed: 0.125,
            ..bare()
        };
        // Rounds from the engagement to the cut, for a round cell of radius `r`.
        let rounds = |r: f32| {
            let mut cells = Cells::seed(&p, 2, 1.0);
            cells.shape[0] = sphere(r, [1.0, 0.0, 0.0]);
            // Ready by its size, whatever its width.
            cells.pr[0][3] = r.max(p.r_div);
            divide(&mut cells, &p, 0);
            assert_eq!(cells.shape[0][PLATE], 0.0);
            let mut n = 0;
            while cells.count == 1 && n < 100 {
                n += 1;
                divide(&mut cells, &p, n);
            }
            n
        };
        // Away from the exact multiples, where the rounding of the rim would decide.
        assert_eq!(rounds(0.95), 8);
        assert_eq!(rounds(1.95), 16);
    }

    #[test]
    fn a_cut_keeps_the_silhouette_and_the_volume() {
        let p = Params {
            max_half_length: 1.8,
            ..bare()
        };
        let mut cells = Cells::seed(&p, 2, 1.0);
        cells.shape[0] = grow_along(&sphere(0.7, [0.0, 0.6, 0.8]), &[0.0, 0.6, 0.8], 1.6);
        cells.pr[0][3] = radius(&cells.shape[0]);
        let (m, s) = (cells.pr[0], cells.shape[0]);
        divide_now(&mut cells, &p, 0);
        assert_eq!(cells.count, 2);
        for u in &cut::DIRS {
            let edge = cut::reach(&s, u);
            let at = |f: f32| [0, 1, 2].map(|k| m[k] + f * edge * u[k]);
            let held = |x: &[f32; 3]| (0..2).any(|i| holds(&cells.pr[i], &cells.shape[i], x, 1e-4));
            assert!(held(&at(0.999)), "inside lost along {u:?}");
            assert!(!held(&at(1.001)), "outside gained along {u:?}");
        }
        let total = cut::volume(&cells.shape[0]) + cut::volume(&cells.shape[1]);
        let whole = cut::volume(&s);
        assert!((total - whole).abs() < 1e-5 * whole, "{total} {whole}");
    }

    #[test]
    fn a_daughter_is_not_ready_when_born() {
        let p = bare();
        let mut cells = Cells::seed(&p, 2, 1.0);
        divide_now(&mut cells, &p, 0);
        assert_eq!(cells.count, 2);
        divide(&mut cells, &p, 100);
        assert!(cells.shape[..2].iter().all(|s| s[PLATE] < 0.0));
    }

    fn cell(at: [f32; 3], r: f32, h: [f32; 2]) -> Cell {
        Cell {
            pr: [at[0], at[1], at[2], r],
            shape: sphere(r, [1.0, 0.0, 0.0]),
            h: [h[0], h[1], 0.0, 0.0],
            pin: [0.0; 4],
            youth: 1.0,
            skin: 0.0,
            felt: [0.0; 6],
            bud: 0.0,
            meristem: 1.0,
            sap: [0.0; 4],
            axis: [0.0; 3],
            repressor: 0.0,
            wall: 0.0,
            moved: [0.0; 3],
            organ: 0.0,
            shoot: 0.0,
            origin: 0,
        }
    }

    #[test]
    fn two_halves_touch_along_their_faces() {
        // Two halves of a unit ball, flat faces against each other, each seen from its centre of
        // mass: the ellipsoids overlap deeply, the cells only touch.
        let p = bare();
        let half = |x: f32, side: f32| {
            let mut c = cell([x, 0.0, 0.0], 1.0, [0.0; 2]);
            c.shape[crate::shape::CENTRE] = 0.375 * side;
            let f = crate::shape::FACES[0];
            c.shape[f..f + 4].copy_from_slice(&[side, 0.0, 0.0, 0.375]);
            c
        };
        let push = |gap: f32| {
            let mut g = Gathered::default();
            interact(&half(0.0, 1.0), &half(0.75 - gap, -1.0), &p, &mut g);
            g.disp
        };
        assert!(push(0.0).iter().all(|v| v.abs() < 1e-6), "{:?}", push(0.0));
        let pressed = push(0.05);
        assert!(pressed[0] < 0.0 && pressed[1].abs() < 1e-6, "{pressed:?}");
    }

    #[test]
    fn force_is_continuous_at_contact_and_at_the_reach() {
        let p = bare();
        let pull = |d: f32| {
            let mut g = Gathered::default();
            interact(
                &cell([d, 0.0, 0.0], 1.0, [0.0; 2]),
                &cell([0.0; 3], 1.0, [0.0; 2]),
                &p,
                &mut g,
            );
            g.disp[0]
        };
        // Contact is at d = 2, the reach at d = 2.4: no jump on either side.
        assert!((pull(2.0 - 1e-4) - pull(2.0 + 1e-4)).abs() < 1e-4);
        assert!(pull(2.4 - 1e-4).abs() < 1e-4);
        assert_eq!(pull(2.4 + 1e-4), 0.0);
        assert!(pull(1.5) > 0.0 && pull(2.2) < 0.0);
    }

    #[test]
    fn a_cell_on_the_outside_becomes_skin_slowly_and_hands_it_to_its_daughters() {
        let p = Params {
            skin_rate: 0.01,
            skin_half: 0.3,
            skin_steep: 4.0,
            ..bare()
        };
        // Four neighbours on one side: as much free wall as a cell has. Six evenly around: none.
        let outside = Gathered {
            around: [4.0, 0.0, 0.0],
            neighbours: 4.0,
            ..Gathered::default()
        };
        let inside = Gathered {
            neighbours: 6.0,
            ..Gathered::default()
        };
        let after = |p: &Params, from: f32, g: &Gathered, steps: u32| {
            let mut c = cell([0.0; 3], 1.0, [0.0; 2]);
            c.skin = from;
            for _ in 0..steps {
                c.skin = finish(&c, g, p).skin;
            }
            c.skin
        };
        // Fully outside, it ends as skin as the switch allows, and not at once.
        let full = 1.0 / (1.0 + 0.3_f32.powi(4));
        assert!((after(&p, 0.0, &outside, 2000) - full).abs() < 1e-4);
        let soon = after(&p, 0.0, &outside, 10);
        assert!(soon > 0.05 && soon < 0.1, "{soon}");
        // Buried, it stops being skin, as slowly.
        assert!(after(&p, 1.0, &inside, 2000) < 1e-4);
        assert!(after(&p, 1.0, &inside, 10) > 0.9);
        // A switch: with half as much free wall as `skin_half`, a cell is skin by one part in 17.
        let slightly = Gathered {
            around: [0.9, 0.0, 0.0],
            neighbours: 6.0,
            ..Gathered::default()
        };
        assert!((after(&p, 0.0, &slightly, 2000) - 1.0 / 17.0).abs() < 1e-4);
        // Off, no cell ever becomes skin.
        let off = Params { skin_rate: 0.0, ..p };
        assert_eq!(after(&off, 0.0, &outside, 100), 0.0);
        // Daughters are what their mother was.
        let mut cells = Cells::seed(&p, 2, 1.0);
        cells.skin[0] = 0.7;
        divide_now(&mut cells, &p, 0);
        assert_eq!((cells.count, cells.skin[0], cells.skin[1]), (2, 0.7, 0.7));
    }

    #[test]
    fn a_young_skin_cell_switches_on_a_new_organ_where_its_auxin_peaks() {
        let p = Params {
            bud_rate: 0.01,
            bud_half: 2.0,
            bud_steep: 4.0,
            ..bare()
        };
        // How far a cell of volume one has switched on after `steps` steps, from how much it is
        // skin, how young it is and the auxin it holds (all three held as they are), with
        // `others` as the cytokinin and the relay it holds.
        let soaked =
            |p: &Params, others: [f32; 2], skin: f32, youth: f32, auxin: f32, from: f32, steps: u32| {
                let mut c = cell([0.0; 3], 1.0, [auxin, others[0]]);
                c.h[crate::cells::RELAY] = others[1];
                (c.skin, c.youth, c.bud) = (skin, youth, from);
                for _ in 0..steps {
                    c.bud = finish(&c, &Gathered::default(), p).bud;
                }
                c.bud
            };
        // Soaked in cytokinin and free of relay, the cell answers auxin in full.
        let after = |p: &Params, skin: f32, youth: f32, auxin: f32, from: f32, steps: u32| {
            soaked(p, [1.0e7, 0.0], skin, youth, auxin, from, steps)
        };
        // Without cytokinin it does not answer at all, however much auxin it holds (a root); it
        // answers by as much as it hears the cytokinin it holds, and the relay holds its answer
        // down (the centre of a shoot tip): by half at `relay_half`.
        assert_eq!(soaked(&p, [0.0, 0.0], 1.0, 1.0, 40.0, 0.0, 100), 0.0);
        let hears = ck_heard(&p, 40.0, 1.0, 0.0);
        assert!(hears > 0.05 && hears < 0.95, "{hears}");
        assert!((soaked(&p, [1.0, 0.0], 1.0, 1.0, 40.0, 0.0, 3000) - hears).abs() < 1e-4);
        let held = soaked(&p, [1.0e7, p.relay_half], 1.0, 1.0, 40.0, 0.0, 3000);
        assert!((held - 0.5).abs() < 1e-4, "{held}");
        // A switch on the dose: half on at `bud_half`, one part in 17 at half of it, 16 in 17 at
        // twice. Slowly: one part in a hundred of the way at the first step.
        assert!((after(&p, 1.0, 1.0, 2.0, 0.0, 3000) - 0.5).abs() < 1e-4);
        assert!((after(&p, 1.0, 1.0, 1.0, 0.0, 3000) - 1.0 / 17.0).abs() < 1e-4);
        assert!((after(&p, 1.0, 1.0, 4.0, 0.0, 3000) - 16.0 / 17.0).abs() < 1e-4);
        assert!((after(&p, 1.0, 1.0, 2.0, 0.0, 1) - 0.005).abs() < 1e-6);
        // Only the skin, and only as far as the cell is still young.
        assert_eq!(after(&p, 0.0, 1.0, 4.0, 0.0, 100), 0.0);
        assert_eq!(after(&p, 1.0, 0.0, 4.0, 0.0, 100), 0.0);
        assert!((after(&p, 1.0, 0.5, 4.0, 0.0, 3000) - 8.0 / 17.0).abs() < 1e-4);
        // A cell that leaves the skin lets go of it as slowly; off, nothing ever switches.
        assert!(after(&p, 0.0, 1.0, 4.0, 1.0, 10) > 0.9);
        assert!(after(&p, 0.0, 1.0, 4.0, 1.0, 3000) < 1e-4);
        let off = Params { bud_rate: 0.0, ..p };
        assert_eq!(after(&off, 1.0, 1.0, 4.0, 0.0, 100), 0.0);
        // Switched on, a mature cell without any hormone turns young again and grows.
        let mut c = cell([0.0, p.surface - 20.0, 0.0], 0.8, [0.0; 2]);
        (c.youth, c.bud) = (0.2, 1.0);
        let next = finish(&c, &Gathered::default(), &p);
        assert!(
            (next.youth - 0.2 - p.youth_rate * 0.8).abs() < 1e-6,
            "{}",
            next.youth
        );
        assert!(next.pr[3] > 0.8);
        c.bud = 0.0;
        let plain = finish(&c, &Gathered::default(), &p);
        assert!(plain.youth < 0.2 && plain.pr[3] == 0.8);
        // Daughters keep what their mother switched on.
        let mut cells = Cells::seed(&p, 2, 1.0);
        cells.bud[0] = 0.6;
        divide_now(&mut cells, &p, 0);
        assert_eq!((cells.count, cells.bud[0], cells.bud[1]), (2, 0.6, 0.6));
    }

    #[test]
    fn a_new_organ_leaves_the_meristem_but_stays_young_as_far_as_bud_leaves_says() {
        let p = Params {
            identity_rate: 0.05,
            identity_self: 0.2,
            commit_half: 0.3,
            commit_steep: 4.0,
            ..bare()
        };
        // A meristematic cell, young, with no hormone, whose organ genes are held on at 0.8:
        // where its identity and its youth settle.
        let settle = |p: &Params| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0; 2]);
            (c.meristem, c.youth, c.bud) = (1.0, 0.8, 0.8);
            for _ in 0..3000 {
                let next = finish(&c, &Gathered::default(), p);
                (c.meristem, c.youth) = (next.meristem, next.youth);
            }
            (c.meristem, c.youth)
        };
        // Off, the organ keeps the cell meristematic (a branch).
        let (m, y) = settle(&p);
        assert!(m > 0.9 && y > 0.75, "{m} {y}");
        // On, it leaves the meristem and its own genes keep it as young.
        let (m, y) = settle(&Params { bud_leaves: 1.0, ..p });
        assert!(m < 0.25 && (y - 0.8).abs() < 0.01, "{m} {y}");
    }

    #[test]
    fn an_organ_never_takes_the_meristem_identity_whatever_calls_it() {
        let p = Params {
            identity_rate: 0.05,
            identity_self: 0.6,
            commit_half: 0.3,
            commit_steep: 4.0,
            ..bare()
        };
        // A cell of a cotyledon, not meristematic, soaked in relay (the tip's call).
        let settle = |p: &Params| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0; 2]);
            (c.meristem, c.organ) = (0.0, 1.0);
            c.h[3] = 1.0e4;
            for _ in 0..3000 {
                c.meristem = finish(&c, &Gathered::default(), p).meristem;
            }
            c.meristem
        };
        // Off, the call makes it meristematic.
        assert!(settle(&p) > 0.9);
        // On, its organ genes keep it out; and they pass to its daughters with nothing else.
        let on = Params {
            organ_silences: 1.0,
            ..p
        };
        assert!(settle(&on) < 1e-6);
        let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0; 2]);
        c.organ = 1.0;
        assert_eq!(finish(&c, &Gathered::default(), &on).organ, 1.0);
    }

    #[test]
    fn the_walls_under_the_skin_soften_where_auxin_is_answered() {
        let p = Params {
            wall_soft: 2.0,
            bud_half: 2.0,
            bud_steep: 4.0,
            relay_dulls: 1.0,
            ..bare()
        };
        // Radius gained in one step by a cell in the open air, from how much it is skin and from
        // the auxin, the cytokinin and the relay it holds (as concentrations).
        let gained = |p: &Params, skin: f32, auxin: f32, cytokinin: f32, relay: f32| {
            let volume = 0.8_f32.powi(3);
            let mut c = cell(
                [0.0, p.surface + 20.0, 0.0],
                0.8,
                [auxin * volume, cytokinin * volume],
            );
            c.h[crate::cells::RELAY] = relay * volume;
            c.skin = skin;
            finish(&c, &Gathered::default(), p).pr[3] - 0.8
        };
        let hard = Params { wall_soft: 0.0, ..p };
        // Soaked in cytokinin the cell grows at full pace; under the skin, with auxin at twice
        // `bud_half`, its wall is softened by 16 parts in 17 and it grows that much faster.
        let plain = gained(&hard, 0.0, 4.0, 1.0e7, 0.0);
        assert!(plain > 0.0);
        let ratio = |p: &Params, skin: f32, auxin: f32, cytokinin: f32, relay: f32| {
            gained(p, skin, auxin, cytokinin, relay) / gained(&hard, skin, auxin, cytokinin, relay)
        };
        assert!((ratio(&p, 0.0, 4.0, 1.0e7, 0.0) - (1.0 + 2.0 * 16.0 / 17.0)).abs() < 1e-3);
        // A switch on the dose: at `bud_half` the wall is half softened, with little auxin not.
        assert!((ratio(&p, 0.0, 2.0, 1.0e7, 0.0) - 2.0).abs() < 1e-3);
        assert!(ratio(&p, 0.0, 0.5, 1.0e7, 0.0) < 1.01);
        // Not in the skin, and by half in a cell that is half skin.
        assert!((ratio(&p, 1.0, 4.0, 1.0e7, 0.0) - 1.0).abs() < 1e-3);
        assert!((ratio(&p, 0.5, 4.0, 1.0e7, 0.0) - (1.0 + 16.0 / 17.0)).abs() < 1e-3);
        // The relay holds that answer down like any answer to auxin: by half at `relay_half`.
        assert!((ratio(&p, 0.0, 4.0, 1.0e7, p.relay_half) - (1.0 + 16.0 / 17.0)).abs() < 1e-3);
        // And a cell that hears no cytokinin does not answer: the wall of a root stays as it is.
        assert_eq!(gained(&p, 0.0, 4.0, 0.0, 0.0), gained(&hard, 0.0, 4.0, 0.0, 0.0));
    }

    #[test]
    fn the_skin_takes_up_the_auxin_that_leaks_between_cells() {
        let p = Params {
            skin_takes: 3.0,
            ..bare()
        };
        // What leaks into an inner cell from a skin cell next to it in one step, per unit of
        // diffusion rate, from the auxin and the cytokinin each holds (same for both hormones).
        let leak = |p: &Params, inner: f32, outer: f32, skin: f32| {
            let me = cell([0.0; 3], 1.0, [inner, inner]);
            let mut other = cell([2.0, 0.0, 0.0], 1.0, [outer, outer]);
            other.skin = skin;
            let (mut a, mut b) = (Gathered::default(), Gathered::default());
            interact(&me, &other, p, &mut a);
            interact(&other, &me, p, &mut b);
            // Nothing is lost: what one gets, the other gives.
            assert_eq!(a.spread[0], -b.spread[0]);
            (a.spread[0], a.spread[1])
        };
        // Holding as much as the skin cell, the inner cell loses auxin to it; they settle once
        // the skin cell holds four times more. Cytokinin leaks as before.
        let (auxin, cytokinin) = leak(&p, 2.0, 2.0, 1.0);
        assert!(
            (auxin + 1.5).abs() < 1e-6 && cytokinin == 0.0,
            "{auxin} {cytokinin}"
        );
        assert!(leak(&p, 1.0, 4.0, 1.0).0.abs() < 1e-6);
        assert!(leak(&p, 1.0, 5.0, 1.0).0 > 0.0);
        // A cell that is half skin takes up half as hard; between two inner cells, or with the
        // rule off, auxin settles even.
        assert!(leak(&p, 2.0, 5.0, 0.5).0.abs() < 1e-6);
        assert_eq!(leak(&p, 2.0, 2.0, 0.0).0, 0.0);
        assert_eq!(leak(&bare(), 2.0, 2.0, 1.0).0, 0.0);
    }

    #[test]
    fn a_cell_carries_pumps_as_far_as_it_answers_auxin() {
        let p = Params {
            diffusion: 0.0,
            pin_half: 2.0,
            relay_dulls: 1.0,
            ..bare()
        };
        // Under the skin: half of them at `pin_half`, all of them whatever it holds when the rule
        // is off. The skin carries them all whatever it holds, and a cell that is half skin
        // carries half of them for that alone.
        assert_eq!(carries(&p, 0.0, 2.0), 0.5);
        assert_eq!(carries(&p, 0.0, 0.0), 0.0);
        assert_eq!(carries(&Params { pin_half: 0.0, ..p }, 0.0, 0.0), 1.0);
        assert_eq!(carries(&p, 1.0, 0.0), 1.0);
        assert_eq!(carries(&p, 0.5, 0.0), 0.5);
        assert_eq!(carries(&p, 0.5, 2.0), 0.75);
        // The relay lets half of the answer through at `relay_half`, all of it when it dulls nothing.
        assert_eq!(answering(&p, p.relay_half), 0.5);
        assert_eq!(
            answering(
                &Params {
                    relay_dulls: 0.0,
                    ..p
                },
                p.relay_half
            ),
            1.0
        );
        // What the top cell hands down, with its pumps all on its lower side: from the auxin and
        // the relay it holds.
        let handed = |p: &Params, auxin: f32, relay: f32| {
            let mut top = cell([0.0, 1.0, 0.0], 1.0, [auxin, 0.0]);
            top.pin = [0.0, -1.0, 0.0, 0.0];
            top.h[crate::cells::RELAY] = relay;
            let mut g = Gathered::default();
            interact(&cell([0.0, -1.0, 0.0], 1.0, [0.0; 2]), &top, p, &mut g);
            g.pumped / auxin
        };
        let all = handed(&Params { pin_half: 0.0, ..p }, 2.0, 0.0);
        assert!(all > 0.0);
        // At `pin_half` it hands down half of what a full set of pumps would; holding relay at
        // `relay_half` too, it answers half as much auxin, so a third; and nothing is lost: the
        // cell under it receives exactly what it sends.
        assert!((handed(&p, 2.0, 0.0) - 0.5 * all).abs() < 1e-6);
        assert!((handed(&p, 2.0, p.relay_half) - all / 3.0).abs() < 1e-6);
        let mut top = cell([0.0, 1.0, 0.0], 1.0, [2.0, 0.0]);
        top.pin = [0.0, -1.0, 0.0, 0.0];
        let bottom = cell([0.0, -1.0, 0.0], 1.0, [0.0; 2]);
        let (mut a, mut b) = (Gathered::default(), Gathered::default());
        interact(&top, &bottom, &p, &mut a);
        interact(&bottom, &top, &p, &mut b);
        assert_eq!(a.pumped, -b.pumped);
    }

    #[test]
    fn the_relay_keeps_auxin_from_switching_cytokinin_off() {
        let p = Params {
            ck_block: 1.0,
            relay_dulls: 1.0,
            ..bare()
        };
        // The relay a cell makes in one step tells how strongly cytokinin calls in it.
        let made = |p: &Params, auxin: f32, relay: f32| {
            let mut c = cell([0.0; 3], 1.0, [auxin, 1.0e7]);
            c.h[crate::cells::RELAY] = relay;
            let next = finish(&c, &Gathered::default(), p);
            next.h[crate::cells::RELAY] - relay * (1.0 - p.relay_decay)
        };
        // Without relay, auxin at `ck_block` halves the call; holding relay at `relay_half`, the
        // cell answers half of that auxin and the call loses a third only.
        let (free, blocked) = (made(&p, 0.0, 0.0), made(&p, 1.0, 0.0));
        assert!(
            free > 0.0 && (blocked - 0.5 * free).abs() < 1e-4 * free,
            "{free} {blocked}"
        );
        let (free, shielded) = (made(&p, 0.0, p.relay_half), made(&p, 1.0, p.relay_half));
        assert!((shielded - free / 1.5).abs() < 1e-4 * free, "{free} {shielded}");
        // When the relay dulls nothing, it shields nothing.
        let plain = Params {
            relay_dulls: 0.0,
            ..p
        };
        let (free, blocked) = (made(&plain, 0.0, p.relay_half), made(&plain, 1.0, p.relay_half));
        assert!((blocked - 0.5 * free).abs() < 1e-4 * free, "{free} {blocked}");
    }

    #[test]
    fn pumps_hand_auxin_to_the_side_they_sit_on_and_none_is_lost() {
        let p = Params {
            diffusion: 0.0,
            production: 0.0,
            light_production: 0.0,
            decay: 0.0,
            burn: 0.0,
            ..bare()
        };
        // Both cells pump down: the top one hands auxin to the bottom one, which faces no one.
        let down = |c: Cell| Cell {
            pin: [0.0, -1.0, 0.0, 0.0],
            ..c
        };
        let (top, bottom) = (
            down(cell([0.0, 1.0, 0.0], 1.0, [1.0, 0.0])),
            down(cell([0.0, -1.0, 0.0], 1.0, [1.0, 0.0])),
        );
        let (mut a, mut b) = (Gathered::default(), Gathered::default());
        interact(&top, &bottom, &p, &mut a);
        interact(&bottom, &top, &p, &mut b);
        let (ha, hb) = (finish(&top, &a, &p).h[0], finish(&bottom, &b, &p).h[0]);
        assert!(ha < 1.0 && hb > 1.0, "top {ha}, bottom {hb}");
        assert!((ha + hb - 2.0).abs() < 1e-6);
        // The flow through both cells points down.
        assert!(a.flux[1] < 0.0 && b.flux[1] < 0.0, "{a:?} {b:?}");
    }

    #[test]
    fn cells_without_polarity_pump_nothing() {
        let p = Params {
            diffusion: 0.0,
            ..bare()
        };
        let mut g = Gathered::default();
        interact(
            &cell([0.0, 1.0, 0.0], 1.0, [1.0, 0.0]),
            &cell([0.0, -1.0, 0.0], 1.0, [5.0, 0.0]),
            &p,
            &mut g,
        );
        assert_eq!(g.pumped, 0.0);
    }

    /// Where the pumps of a lone cell head after `steps` steps, given what it gathered.
    fn pumps_after(p: &Params, auxin: f32, g: &Gathered, steps: u32) -> [f32; 4] {
        let mut c = cell([0.0; 3], 1.0, [auxin, 0.0]);
        for _ in 0..steps {
            c.pin = finish(&c, g, p).pin;
        }
        c.pin
    }

    #[test]
    fn a_rich_cell_takes_in_less_of_what_is_pumped_toward_it_and_none_is_lost() {
        let p = Params {
            pin_sat: 0.25,
            ..bare()
        };
        // The first cell pumps all its way toward the second (on +x), which holds `held`.
        let pair = |p: &Params, held: f32| {
            let mut a = cell([0.0; 3], 1.0, [1.0, 0.0]);
            a.pin = [1.0, 0.0, 0.0, 0.0];
            let b = cell([1.9, 0.0, 0.0], 1.0, [held, 0.0]);
            let (mut ga, mut gb) = (Gathered::default(), Gathered::default());
            interact(&a, &b, p, &mut ga);
            interact(&b, &a, p, &mut gb);
            (ga.pumped, gb.pumped)
        };
        let off = pair(&Params { pin_sat: 0.0, ..p }, 2.0);
        // Holding 2, the receiver takes in 1 / (1 + 0.25 * 4) = half; what one loses the other gains.
        let on = pair(&p, 2.0);
        assert!(
            (on.1 - 0.5 * off.1).abs() < 1e-6 && on.0 == -on.1,
            "{on:?} {off:?}"
        );
        // An empty receiver takes in all.
        assert_eq!(pair(&p, 0.0), pair(&Params { pin_sat: 0.0, ..p }, 0.0));
    }

    #[test]
    fn steep_pumps_give_nearly_all_the_pull_to_the_richest_neighbour() {
        let p = Params {
            pin_steep: 5.0,
            ..bare()
        };
        // A neighbour holding 2 on +x, one holding 1 on -x, the cell holding 1.
        let gather = |p: &Params| {
            let me = cell([0.0; 3], 1.0, [1.0, 0.0]);
            let mut g = Gathered::default();
            interact(&me, &cell([1.9, 0.0, 0.0], 1.0, [2.0, 0.0]), p, &mut g);
            interact(&me, &cell([-1.9, 0.0, 0.0], 1.0, [1.0, 0.0]), p, &mut g);
            g.richer[0] / g.richness
        };
        // Read in proportion, the richer side draws one third more than the even pull: (2 - 1) / 3.
        assert!((gather(&Params { pin_steep: 0.0, ..p }) - 1.0 / 3.0).abs() < 1e-6);
        // Read steeply: (e^5 - 1) / (e^5 + 1).
        let steep = gather(&p);
        assert!(
            (steep - (5.0f32.exp() - 1.0) / (5.0f32.exp() + 1.0)).abs() < 1e-5,
            "{steep}"
        );
        // The pull of a neighbour far richer stays finite.
        assert!(steep_pull(&p, 1e6).is_finite());
    }

    #[test]
    fn a_cell_poor_in_auxin_turns_its_pumps_toward_its_richest_neighbours() {
        let p = Params {
            gravisense: 0.0,
            ..bare()
        };
        // A rich neighbour on +x, a poor one on -x, flow along +z.
        let g = Gathered {
            richer: [3.0 - 1.0, 0.0, 0.0],
            richness: 4.0,
            flux: [0.0, 0.0, 1.0],
            ..Gathered::default()
        };
        let q = pumps_after(&p, 0.01, &g, 2000);
        assert!(q[0] > 0.4 && q[0] > 10.0 * q[2].abs(), "{q:?}");
        // Rich in auxin, the same cell follows the flow instead.
        let q = pumps_after(&p, 100.0, &g, 2000);
        assert!(q[2] > 0.9 && q[2] > 10.0 * q[0].abs(), "{q:?}");
    }

    #[test]
    fn pumps_that_follow_what_leaves_turn_away_from_a_dead_end() {
        // A cell at the lower end of a file: the cell above (+y) pumps auxin down into it, a
        // poorer cell lies beside it (+x), nothing lies below.
        let gather = |p: &Params| {
            let me = cell([0.0; 3], 1.0, [4.0, 0.0]);
            let mut above = cell([0.0, 1.9, 0.0], 1.0, [4.0, 0.0]);
            above.pin = [0.0, -1.0, 0.0, 0.0];
            let beside = cell([1.9, 0.0, 0.0], 1.0, [1.0, 0.0]);
            let mut g = Gathered::default();
            interact(&me, &above, p, &mut g);
            interact(&me, &beside, p, &mut g);
            g
        };
        let p = Params {
            gravisense: 0.0,
            ..bare()
        };
        let g = gather(&p);
        // What comes in from above is no part of what leaves; what leaks to the side is all of it.
        assert!(g.flux[1] < 0.0 && g.leaving[1] == 0.0, "{g:?}");
        assert!(g.leaving[0] > 0.0 && g.leaving[0] == g.flux[0], "{g:?}");
        // Following all that flows through it, the cell pumps mostly down, into the dead end.
        let q = pumps_after(&p, 4.0, &g, 2000);
        assert!(q[1] < -0.5 && q[1] < -3.0 * q[0].abs(), "{q:?}");
        // Following what leaves it, it pumps toward the only way out, and no longer down.
        let q = pumps_after(&Params { pin_leaves: 1.0, ..p }, 4.0, &g, 2000);
        assert!(q[0] > 0.5 && q[1] >= 0.0, "{q:?}");
    }

    #[test]
    fn a_skin_cell_reading_fairly_does_not_pump_toward_neighbours_that_hold_the_same() {
        // Three neighbours on the -x side only, each holding 2: nothing to tell them apart.
        let g = Gathered {
            richer: [-6.0, 0.0, 0.0],
            richness: 6.0,
            around: [3.0, 0.0, 0.0],
            neighbours: 3.0,
            ..Gathered::default()
        };
        let p = Params {
            gravisense: 0.0,
            ..bare()
        };
        let q = pumps_after(&p, 0.01, &g, 2000);
        assert!(q[0] < -0.9, "adding up, the pumps go inward: {q:?}");
        let fair = Params { pin_fair: 1.0, ..p };
        let q = pumps_after(&fair, 0.01, &g, 2000);
        assert!(q[0].abs() < 1e-4, "reading fairly, they go nowhere: {q:?}");
        // A richer neighbour still pulls them: one of the three holds 4 instead of 2.
        let uneven = Gathered {
            richer: [-6.0, 2.0, 0.0],
            richness: 8.0,
            ..g
        };
        let q = pumps_after(&fair, 0.01, &uneven, 2000);
        assert!(q[1] > 0.1, "{q:?}");
    }

    #[test]
    fn a_skin_cell_that_holds_no_heavy_grains_is_not_pulled_down() {
        // Four neighbours on one side: fully skin. Reading them fairly, they pull the pumps nowhere.
        let skin_cell = Gathered {
            around: [4.0, 0.0, 0.0],
            neighbours: 4.0,
            ..Gathered::default()
        };
        assert!((skin(&skin_cell) - 1.0).abs() < 1e-6);
        let p = Params {
            pin_fair: 1.0,
            ..bare()
        };
        let q = pumps_after(&p, 1.0, &skin_cell, 1000);
        assert!(
            (q[1] + p.gravisense).abs() < 0.01,
            "every cell senses gravity: {q:?}"
        );
        let numb = Params { grav_skin: 5.0, ..p };
        let q = pumps_after(&numb, 1.0, &skin_cell, 1000);
        assert!(q[1].abs() < 1e-6, "the skin does not: {q:?}");
        // An inner cell, with neighbours all around it, still does.
        let inner = Gathered {
            neighbours: 6.0,
            ..Gathered::default()
        };
        let q = pumps_after(&numb, 1.0, &inner, 1000);
        assert!((q[1] + p.gravisense).abs() < 0.01, "{q:?}");
    }

    #[test]
    fn only_a_cell_rich_in_auxin_holds_the_heavy_grains_that_pull_its_pumps_down() {
        // An inner cell, nothing richer around it and no flow: only gravity places its pumps.
        let inner = Gathered {
            neighbours: 6.0,
            ..Gathered::default()
        };
        let p = Params {
            statolith_half: 3.0,
            ..bare()
        };
        let down = |auxin: f32| -pumps_after(&p, auxin, &inner, 2000)[1];
        // Half the grains at `statolith_half`, a tenth of them at a ninth of it.
        assert!((down(3.0) - 0.5 * p.gravisense).abs() < 0.005, "{}", down(3.0));
        assert!(
            (down(1.0 / 3.0) - 0.1 * p.gravisense).abs() < 0.005,
            "{}",
            down(1.0 / 3.0)
        );
        // Off, every cell holds them all.
        let all = Params {
            statolith_half: 0.0,
            ..p
        };
        assert!((-pumps_after(&all, 1.0 / 3.0, &inner, 2000)[1] - p.gravisense).abs() < 0.005);
    }

    #[test]
    fn pumps_that_hold_their_place_stay_when_nothing_pulls_and_move_as_fast_as_they_are_pulled() {
        let holding = Params {
            pin_hold: 1.0,
            gravisense: 0.0,
            ..bare()
        };
        let fading = Params {
            pin_hold: 0.0,
            ..holding
        };
        // A cell born with its pumps on one side, and nothing pulling them: no flow, no richer
        // neighbour, no gravity.
        let after = |p: &Params, g: &Gathered, steps: u32| {
            let mut c = cell([0.0; 3], 1.0, [1.0, 0.0]);
            c.pin = [0.0, -0.8, 0.0, 0.0];
            for _ in 0..steps {
                c.pin = finish(&c, g, p).pin;
            }
            c.pin
        };
        let still = Gathered::default();
        assert_eq!(after(&holding, &still, 2000)[..3], [0.0, -0.8, 0.0]);
        assert!(after(&fading, &still, 2000)[1].abs() < 1e-6);
        // A flow across pulls them: they end all on the side it goes to, whatever its strength,
        // and a weak flow moves them more slowly than a strong one.
        let flow = |strength: f32| Gathered {
            flux: [strength, 0.0, 0.0],
            ..Gathered::default()
        };
        let (weak, strong) = (flow(0.1 * holding.flux_half), flow(10.0 * holding.flux_half));
        for g in [&weak, &strong] {
            let q = after(&holding, g, 200_000);
            assert!(q[0] > 0.999 && q[1].abs() < 1e-3, "{q:?}");
        }
        assert!(after(&holding, &weak, 100)[0] < 0.2 * after(&holding, &strong, 100)[0]);
        // Without the hold, a weak flow leaves them mostly nowhere.
        assert!(after(&fading, &weak, 200_000)[0] < 0.1);
    }

    #[test]
    fn a_cell_never_pumps_out_more_auxin_than_it_holds() {
        use crate::Engine;
        // A tissue frozen in place, every pump turned fully the same way, no other move of auxin.
        let still = Params {
            growth: 0.0,
            elong: 0.0,
            mob_rep: 0.0,
            mob_adh: 0.0,
            diffusion: 0.0,
            production: 0.0,
            light_production: 0.0,
            decay: 0.0,
            burn: 0.0,
            pin_rate: 0.0,
            youth_rate: 0.0,
            ..bare()
        };
        let mut start = crate::checks::lattice(200, 200, &still);
        for i in 0..start.count {
            start.pin[i] = [1.0, 0.0, 0.0, 0.0];
            start.youth[i] = 0.0;
        }
        // One step to let each cell read how squarely its pumps face its neighbours...
        let mut first = crate::Reference::new(&Params { polar: 0.0, ..still }, &start);
        first.step();
        let read = first.snapshot().unwrap_or(start);
        // ...then pumps strong enough to send several times what a cell holds.
        let strong = Params { polar: 5.0, ..still };
        let lowest = |p: &Params| {
            let mut sim = crate::Reference::new(p, &read);
            for _ in 0..20 {
                sim.step();
            }
            let c = sim.snapshot().unwrap_or_else(|_| read.clone());
            (0..c.count).map(|i| c.h[i][0]).fold(f32::INFINITY, f32::min)
        };
        // A cell may send all it holds, down to the last rounding digit (amounts are below one).
        assert!(lowest(&strong) >= -1e-6, "{}", lowest(&strong));
        // In one step a cell keeps at least what its pumps may not send (`SEND`), and the bound
        // bites: some cell sends just that much.
        let mut sim = crate::Reference::new(&strong, &read);
        sim.step();
        let c = sim.snapshot().unwrap_or_else(|_| read.clone());
        let kept: Vec<f32> = (0..c.count)
            .filter(|&i| read.h[i][0] > 0.0)
            .map(|i| c.h[i][0] / read.h[i][0])
            .collect();
        assert!(kept.iter().all(|&k| k >= 1.0 - SEND - 1e-5), "{kept:?}");
        assert!(kept.iter().any(|&k| k <= 1.0 - SEND + 1e-3), "{kept:?}");
    }

    #[test]
    fn a_cell_full_of_auxin_breaks_it_down_faster() {
        let p = Params {
            burn: 0.01,
            burn_half: 10.0,
            ..bare()
        };
        let plain = Params { burn: 0.0, ..p };
        // What the breakdown takes in one step from a cell of volume one holding `auxin`.
        let burnt = |auxin: f32| {
            let c = cell([0.0; 3], 1.0, [auxin, 0.0]);
            let g = Gathered::default();
            finish(&c, &g, &plain).h[0] - finish(&c, &g, &p).h[0]
        };
        // Half the full pace at `burn_half`, next to nothing in a cell that holds little.
        assert!((burnt(10.0) - 0.5 * 0.01 * 10.0).abs() < 1e-5, "{}", burnt(10.0));
        assert!(burnt(0.1) < 0.02 * 0.01 * 0.1, "{}", burnt(0.1));
        assert!(burnt(1000.0) > 0.98 * 0.01 * 1000.0, "{}", burnt(1000.0));
    }

    #[test]
    fn auxin_lifts_the_brakes_on_cytokinin_like_the_relay_does() {
        let p = Params {
            ck_brake: 15.0,
            relay_frees: 2.0,
            relay_steep: 4.0,
            ck_block: 1.0e6,
            ..bare()
        };
        let lifting = Params {
            auxin_lifts: 1.0,
            ..p
        };
        // A cell without relay keeps its brakes: cytokinin calls little. Auxin at the dose that
        // lifts half of them makes it call more, and more auxin more still.
        let (none, half, much) = (
            ck_call(&lifting, 0.0, 1.0, 0.0),
            ck_call(&lifting, 1.0, 1.0, 0.0),
            ck_call(&lifting, 10.0, 1.0, 0.0),
        );
        assert_eq!(none, ck_call(&p, 0.0, 1.0, 0.0));
        // Brakes 1, half 1 + 15 = 16: 1/17. Brakes 1/2: half 8.5, 1/9.5. Brakes 1/11: 1/(2 + 15/11).
        // Within what the far-off AHP6 switch (`ck_block` a million) still takes: 10 in a million.
        let near = |a: f32, b: f32| (a - b).abs() < 2e-5 * b;
        assert!(near(none, 1.0 / 17.0), "{none}");
        assert!(near(half, 1.0 / 9.5), "{half}");
        assert!(near(much, 1.0 / (2.0 + 15.0 / 11.0)), "{much}");
        // Off, auxin changes nothing.
        assert!(near(ck_call(&p, 10.0, 1.0, 0.0), none));
    }

    #[test]
    fn a_young_cell_makes_more_auxin_than_a_mature_one() {
        let p = Params {
            young_production: 0.02,
            ..bare()
        };
        // Auxin made in one step by a cell of volume eight under the soil (no light), from its
        // youth: what it makes on top of a mature cell grows with its youth, by volume.
        let made = |youth: f32| {
            let mut c = cell([0.0, p.surface - 20.0, 0.0], 2.0, [0.0, 0.0]);
            c.youth = youth;
            finish(&c, &Gathered::default(), &p).h[0]
        };
        assert!(
            (made(1.0) - made(0.0) - 0.02 * 8.0).abs() < 1e-5,
            "{}",
            made(1.0) - made(0.0)
        );
        assert!((made(0.5) - made(0.0) - 0.01 * 8.0).abs() < 1e-5);
        // Off, youth changes nothing.
        let off = Params {
            young_production: 0.0,
            ..p
        };
        let mut c = cell([0.0, p.surface - 20.0, 0.0], 2.0, [0.0, 0.0]);
        let mature = finish(&c, &Gathered::default(), &off).h[0];
        c.youth = 1.0;
        assert_eq!(finish(&c, &Gathered::default(), &off).h[0], mature);
    }

    #[test]
    fn a_cell_that_holds_seed_reserve_grows_and_stays_young_without_any_hormone() {
        let p = Params {
            youth_half: 10.0,
            ..bare()
        };
        let with = |reserve: f32| {
            let mut c = cell([0.0, p.surface - 20.0, 0.0], 0.8, [0.0, 0.0]);
            c.sap[SUGAR] = reserve * 0.8_f32.powi(3);
            c.youth = 0.5;
            finish(&c, &Gathered::default(), &p)
        };
        // No reserve, no hormone, in the dark: the cell neither grows nor stays young.
        let (bare, fed) = (with(0.0), with(p.reserve_half));
        assert_eq!(bare.pr[3], 0.8);
        assert!(bare.youth < 0.5);
        // At `reserve_half` it is called half young and grows; packed with reserve, fully.
        assert_eq!(fed.youth, 0.5);
        assert!(fed.pr[3] > 0.8);
        assert!(with(1000.0).youth > 0.5 && with(1000.0).pr[3] > fed.pr[3]);
        // Growth neither makes nor uses up the reserve: only division shares it.
        assert_eq!(fed.sap[SUGAR], p.reserve_half * 0.8_f32.powi(3));
    }

    #[test]
    fn sugar_wakes_a_cell_only_as_far_as_it_holds_auxin_when_it_needs_auxin() {
        let p = Params {
            youth_half: 1.0e6,
            half_sat: 1.0e6,
            ..bare()
        };
        let next = |p: &Params, auxin: f32| {
            let mut c = cell([0.0, p.surface - 20.0, 0.0], 0.8, [0.0, 0.0]);
            c.sap[SUGAR] = 1000.0 * 0.8_f32.powi(3);
            c.h[0] = auxin * 0.8_f32.powi(3);
            c.youth = 0.5;
            finish(&c, &Gathered::default(), p)
        };
        // Off, a cell packed with reserve is called young whatever its auxin.
        assert!(next(&p, 0.0).youth > 0.5);
        let needs = Params {
            tor_auxin: 1.0,
            tor_auxin_half: 1.0,
            ..p
        };
        // Needing auxin, the same cell holding none matures and does not grow; holding plenty, it
        // is called young and grows again.
        let (none, plenty) = (next(&needs, 0.0), next(&needs, 1000.0));
        assert!(none.youth < 0.5 && none.pr[3] == 0.8);
        assert!(plenty.youth > 0.5 && plenty.pr[3] > 0.8);
    }

    #[test]
    fn a_vessel_loads_sugar_and_settles_richer_than_its_neighbour() {
        let p = Params {
            sugar_spread: 0.05,
            vein_loads: 3.0,
            ..bare()
        };
        let mut a = cell([0.0; 3], 1.0, [0.0, 0.0]);
        let mut b = cell([1.9, 0.0, 0.0], 1.0, [0.0, 0.0]);
        a.sap[VEIN] = 1.0;
        (a.sap[SUGAR], b.sap[SUGAR]) = (1.0, 1.0);
        for _ in 0..2000 {
            let (mut ga, mut gb) = (Gathered::default(), Gathered::default());
            interact(&a, &b, &p, &mut ga);
            interact(&b, &a, &p, &mut gb);
            // What one gains the other loses.
            assert!((ga.sugar + gb.sugar).abs() < 1e-6);
            a.sap[SUGAR] += ga.sugar;
            b.sap[SUGAR] += gb.sugar;
        }
        // The vessel settles four times richer: 1.6 against 0.4.
        assert!((a.sap[SUGAR] - 1.6).abs() < 1e-3, "{:?} {:?}", a.sap, b.sap);
        assert!((b.sap[SUGAR] - 0.4).abs() < 1e-3, "{:?} {:?}", a.sap, b.sap);
    }

    #[test]
    fn a_cell_past_dividing_size_makes_no_more_than_its_cytoplasm() {
        let p = Params {
            made_cytoplasm: 1.0,
            ..bare()
        };
        // r_div is 1: a cell of volume 1 makes as before, a smaller one too, a larger one no more.
        assert_eq!(cytoplasm(&p, 0.5), 0.5);
        assert_eq!(cytoplasm(&p, 1.0), 1.0);
        assert_eq!(cytoplasm(&p, 3.0), 1.0);
        let half = Params {
            made_cytoplasm: 0.5,
            ..p
        };
        assert_eq!(cytoplasm(&half, 3.0), 2.0);
        assert_eq!(cytoplasm(&bare(), 3.0), 3.0);
        // So a big mature cell makes what a cell of dividing size makes.
        let big = cell([0.0; 3], 3.0f32.cbrt(), [0.0; 2]);
        let small = cell([0.0; 3], 1.0, [0.0; 2]);
        let made = |c: &Cell| turnover(c, 0.0, &p)[0];
        assert!((made(&big) - made(&small)).abs() < 1e-6);
    }

    #[test]
    fn rounds_of_sap_carry_sugar_down_a_vessel_further_than_a_cell_a_step() {
        use crate::engine::Engine;
        // A vessel of six cells in a row, sugar in the first; one step.
        let after = |sap_rounds: f32| -> Vec<f32> {
            let p = Params {
                sugar_flow: 0.1,
                sap_rounds,
                ..bare()
            };
            let mut cells = Cells::seed(&p, 8, 0.0);
            for k in 0..6 {
                let mut c = cell([1.9 * k as f32, 0.0, 0.0], 1.0, [0.0, 0.0]);
                c.sap[VEIN] = 1.0;
                c.sap[SUGAR] = if k == 0 { 1.0 } else { 0.0 };
                cells.set(k, c);
            }
            cells.count = 6;
            let mut judge = crate::reference::Reference::new(&p, &cells);
            judge.step();
            match judge.snapshot() {
                Ok(c) => c.sap[..6].iter().map(|s| s[SUGAR]).collect(),
                Err(e) => panic!("{e:?}"),
            }
        };
        // Without rounds, sugar moves one cell a step.
        let plain = after(0.0);
        assert!(plain[1] > 0.0 && plain[2] == 0.0, "{plain:?}");
        // With three rounds, four trades: it reaches the fifth cell, and none is lost.
        let fast = after(3.0);
        assert!(fast[4] > 0.0 && fast[5] == 0.0, "{fast:?}");
        assert!((fast.iter().sum::<f32>() - 1.0).abs() < 1e-5, "{fast:?}");
        // A cell that is not a vessel takes no part in the rounds.
        assert_eq!(
            sap_moves(
                &cell([0.0; 3], 1.0, [0.0; 2]),
                &cell([1.9, 0.0, 0.0], 1.0, [0.0; 2]),
                &bare()
            ),
            0.0
        );
    }

    #[test]
    fn a_division_shares_the_seed_reserve_and_hands_down_the_vessel() {
        let p = Params {
            seed_reserve: 8.0,
            ..bare()
        };
        let mut cells = Cells::seed(&p, 4, 1.0);
        cells.sap[0][VEIN] = 0.75;
        assert_eq!(cells.sap[0][SUGAR], 8.0);
        divide_now(&mut cells, &p, 0);
        assert_eq!(cells.count, 2);
        // Sugar is held, so it is shared; being a vessel is an identity, so both keep it.
        assert_eq!((cells.sap[0][SUGAR], cells.sap[1][SUGAR]), (4.0, 4.0));
        assert_eq!((cells.sap[0][VEIN], cells.sap[1][VEIN]), (0.75, 0.75));
        // Its axis too: the seed's points to its root end, down.
        assert_eq!(cells.axis[0], p.gravity);
        assert_eq!(cells.axis[1], p.gravity);
    }

    #[test]
    fn a_division_gives_both_daughters_the_origin_of_their_mother() {
        let p = bare();
        let mut cells = Cells::seed(&p, 4, 1.0);
        cells.origin[0] = 3;
        divide_now(&mut cells, &p, 0);
        assert_eq!(cells.count, 2);
        assert_eq!((cells.origin[0], cells.origin[1]), (3, 3));
        // A step keeps it too: no rule reads or changes it.
        let mut sim = crate::Reference::new(&p, &cells);
        crate::checks::run(&mut sim, 3, None);
        let after = crate::Engine::snapshot(&mut sim).map_or(vec![], |c| c.origin[..2].to_vec());
        assert_eq!(after, vec![3, 3]);
    }

    #[test]
    fn the_pumps_of_an_inner_cell_turn_to_the_root_end_of_its_axis_and_the_axis_follows_slowly() {
        // A lone cell (nothing around: no gradient, no flow) whose axis points along x and whose
        // pumps start nowhere.
        let p = Params {
            pin_axis: 1.0,
            pin_rate: 0.1,
            gravisense: 0.0,
            ..bare()
        };
        let me = Cell {
            axis: [1.0, 0.0, 0.0],
            ..cell([0.0; 3], 1.0, [0.0; 2])
        };
        let g = Gathered::default();
        let pumps = |c: &Cell, p: &Params| polarise(c, &g, p, 0.0);
        assert!(pumps(&me, &p)[0] > 0.09, "{:?}", pumps(&me, &p));
        // The skin keeps its pumps where they are, unless it is drawn to the shoot end.
        let skin = Cell { skin: 1.0, ..me };
        assert_eq!(pumps(&skin, &p)[0], 0.0);
        let up = Params { skin_axis: 1.0, ..p };
        assert!(pumps(&skin, &up)[0] < -0.09, "{:?}", pumps(&skin, &up));
        assert_eq!(pumps(&me, &up), pumps(&me, &p));
        // A skin cell whose way out is +y, its richer neighbour inside and to the side: with
        // skin_flat its pumps turn only along the skin; an inner cell is not changed.
        let skin_g = Gathered {
            around: [0.0, 3.0, 0.0],
            richer: [1.0, -1.0, 0.0],
            richness: 1.0,
            neighbours: 3.0,
            ..Gathered::default()
        };
        let flat = Params {
            skin_flat: 1.0,
            pin_axis: 0.0,
            ..p
        };
        let bare_axis = Params { pin_axis: 0.0, ..p };
        let seen = |c: &Cell, p: &Params| polarise(c, &skin_g, p, 0.0);
        let was = seen(&skin, &bare_axis);
        assert!(was[1] < -0.01, "{was:?}");
        let now = seen(&skin, &flat);
        assert!(now[1].abs() < 1e-7 && (now[0] - was[0]).abs() < 1e-7, "{now:?}");
        let inner = Cell { skin: 0.0, ..skin };
        assert_eq!(seen(&inner, &flat), seen(&inner, &bare_axis));
        // Off, the axis draws nothing.
        let off = Params { pin_axis: 0.0, ..p };
        assert_eq!(pumps(&me, &off)[0], 0.0);
        // The axis follows the pumps as fast as axis_rate says, and not at all at zero.
        let turned = Cell {
            pin: [0.0, 1.0, 0.0, 0.0],
            ..me
        };
        assert_eq!(follow_axis(&turned, &p), [1.0, 0.0, 0.0]);
        let slow = Params { axis_rate: 0.01, ..p };
        let a = follow_axis(&turned, &slow);
        assert!((a[0] - 0.99).abs() < 1e-6 && (a[1] - 0.01).abs() < 1e-6, "{a:?}");
    }

    #[test]
    fn a_mature_cell_makes_no_relay_as_far_as_relay_young_says() {
        let p = Params {
            relay_decay: 0.0,
            ..bare()
        };
        let made = |relay_young: f32, youth: f32| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0, 3.0]);
            c.youth = youth;
            finish(&c, &Gathered::default(), &Params { relay_young, ..p }).h[3]
        };
        assert!(made(0.0, 0.0) > 0.0);
        assert_eq!(made(0.0, 0.0), made(0.0, 1.0));
        assert_eq!(made(1.0, 0.0), 0.0);
        assert_eq!(made(1.0, 1.0), made(0.0, 1.0));
        // The skin makes none as far as relay_inner says; an inner cell is not changed.
        let in_skin = |relay_inner: f32, skin: f32| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0, 3.0]);
            (c.youth, c.skin) = (1.0, skin);
            finish(&c, &Gathered::default(), &Params { relay_inner, ..p }).h[3]
        };
        assert!(in_skin(0.0, 1.0) > 0.0);
        assert_eq!(in_skin(1.0, 1.0), 0.0);
        assert!((in_skin(0.5, 1.0) - 0.5 * in_skin(0.0, 1.0)).abs() < 1e-7);
        assert_eq!(in_skin(1.0, 0.0), in_skin(0.0, 0.0));
        // Read on the identity (`relay_identity`): an old cell of the meristem makes it as a
        // young one would, a young cell out of the meristem makes none.
        let read_on = |relay_identity: f32, youth: f32, meristem: f32| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0, 3.0]);
            (c.youth, c.meristem) = (youth, meristem);
            let q = Params {
                relay_young: 1.0,
                relay_identity,
                ..p
            };
            finish(&c, &Gathered::default(), &q).h[3]
        };
        assert_eq!(read_on(1.0, 0.0, 1.0), made(0.0, 1.0));
        assert_eq!(read_on(1.0, 1.0, 0.0), 0.0);
        assert_eq!(read_on(0.0, 0.0, 1.0), 0.0);
        assert!((read_on(0.5, 0.0, 1.0) - 0.5 * made(0.0, 1.0)).abs() < 1e-7);
    }

    /// Gruel et al. 2016: the skin sends a repressor that keeps the relay out of the layers under
    /// it. A cell that holds it at `repress_half` makes half the relay; the skin makes it, an inner
    /// cell does not; off, a cell holding some makes the relay as before.
    #[test]
    fn the_skin_makes_a_repressor_that_halves_the_relay_at_repress_half() {
        let p = Params {
            relay_decay: 0.0,
            repress_decay: 0.0,
            ..bare()
        };
        let on = Params {
            skin_represses: 0.1,
            ..p
        };
        let run = |p: &Params, skin: f32, repressor: f32| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0, 3.0]);
            (c.skin, c.repressor) = (skin, repressor);
            finish(&c, &Gathered::default(), p)
        };
        let free = run(&on, 0.0, 0.0).h[3];
        assert!(free > 0.0);
        // A unit cell holding the half dose makes half the relay.
        let half = run(&on, 0.0, on.repress_half).h[3];
        assert!((half / free - 0.5).abs() < 1e-5, "{half} {free}");
        // The skin makes the repressor in proportion to how far it is skin; inside, none.
        assert!((run(&on, 1.0, 0.0).repressor - 0.1).abs() < 1e-6);
        assert!((run(&on, 0.5, 0.0).repressor - 0.05).abs() < 1e-6);
        assert_eq!(run(&on, 0.0, 0.0).repressor, 0.0);
        // Off: nothing is made, and what a cell holds does not hold its relay back.
        assert_eq!(run(&p, 1.0, 0.0).repressor, 0.0);
        assert_eq!(run(&p, 0.0, 5.0).h[3], run(&p, 0.0, 0.0).h[3]);
    }

    #[test]
    fn a_committed_cell_is_not_called_young_again_as_far_as_commit_steep_says() {
        let p = bare();
        let next = |commit_steep: f32, youth: f32| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0, 0.0]);
            (c.youth, c.h[3]) = (youth, 1.0e3);
            finish(&c, &Gathered::default(), &Params { commit_steep, ..p }).youth
        };
        assert!(next(0.0, 0.05) > 0.05);
        assert!(next(4.0, 0.05) < 0.05);
        assert!(next(4.0, 0.9) > 0.9 - 1e-3);
    }

    #[test]
    fn only_young_skin_makes_cytokinin_as_far_as_ck_skin_says() {
        let p = Params {
            ck_light: 0.01,
            ck_decay: 0.0,
            ..bare()
        };
        let made = |ck_skin: f32, skin: f32, youth: f32| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 1.0, [0.0, 0.0]);
            (c.skin, c.youth) = (skin, youth);
            finish(&c, &Gathered::default(), &Params { ck_skin, ..p }).h[1]
        };
        // Off: any lit cell makes it, skin or not.
        assert_eq!(made(0.0, 0.0, 0.0), made(0.0, 1.0, 1.0));
        assert!(made(0.0, 0.0, 0.0) > 0.0);
        // On: a mature inner cell makes none, young skin all of it, in proportion to both.
        assert_eq!(made(1.0, 0.0, 0.0), 0.0);
        assert_eq!(made(1.0, 1.0, 1.0), made(0.0, 0.0, 0.0));
        assert!((made(1.0, 0.5, 0.5) - 0.25 * made(0.0, 0.0, 0.0)).abs() < 1e-9);
    }

    #[test]
    fn a_cell_stretches_faster_in_the_dark_than_in_the_light() {
        let p = Params {
            elong: 0.002,
            e_half: 0.2,
            max_half_length: 2.25,
            dark_stretch: 4.0,
            // Only the growth along the direction is watched.
            growth: 0.0,
            soil_hardness: 0.0,
            ..bare()
        };
        // Volume gained in one step by a cell holding some auxin, at a height above the origin.
        let gained = |p: &Params, height: f32| {
            let c = cell([0.0, height, 0.0], 0.8, [0.5, 0.0]);
            finish(&c, &Gathered::default(), p).pr[3].powi(3) - 0.8_f32.powi(3)
        };
        let (deep, open) = (p.surface - 20.0, p.surface + 20.0);
        // Five times faster deep in the soil than in the open air, where light changes nothing.
        let ratio = gained(&p, deep) / gained(&p, open);
        assert!((ratio - 5.0).abs() < 0.05, "{ratio}");
        let plain = Params {
            dark_stretch: 0.0,
            ..p
        };
        assert_eq!(gained(&p, open), gained(&plain, open));
        assert!((gained(&plain, deep) / gained(&plain, open) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_glued_cell_follows_the_moves_of_its_neighbours_instead_of_sliding_past_them() {
        let p = Params {
            growth: 0.0,
            elong: 0.0,
            ..bare()
        };
        let c = cell([0.0, p.surface + 20.0, 0.0], 0.8, [0.0, 0.0]);
        // Two neighbours that both moved 0.1 along x; the cell itself is pushed 0.1 along z.
        let g = Gathered {
            disp: [0.0, 0.0, 0.1],
            slid: [0.2, 0.0, 0.0],
            neighbours: 2.0,
            ..Gathered::default()
        };
        let moved = |p: &Params| {
            let next = finish(&c, &g, p);
            [0, 1, 2].map(|k| next.pr[k] - c.pr[k])
        };
        // Off, it slides past them, and keeps no move.
        let free = moved(&p);
        assert!(free[0].abs() < 1e-6 && (free[2] - 0.1).abs() < 1e-6, "{free:?}");
        assert_eq!(finish(&c, &g, &p).moved, [0.0; 3]);
        // Glued, its move is drawn halfway toward theirs, and it keeps that move.
        let glued = Params { slide_drag: 0.5, ..p };
        let held = moved(&glued);
        assert!(
            (held[0] - 0.05).abs() < 1e-6 && (held[2] - 0.05).abs() < 1e-6,
            "{held:?}"
        );
        assert_eq!(finish(&c, &g, &glued).moved, held);
        // Moving like them, it is not held back.
        let along = Gathered {
            disp: [0.1, 0.0, 0.0],
            ..g
        };
        let next = finish(&c, &along, &glued);
        assert!((next.pr[0] - c.pr[0] - 0.1).abs() < 1e-6);
    }

    #[test]
    fn in_the_dark_a_cell_stretches_without_auxin_as_far_as_its_pifs_let_it() {
        let p = Params {
            elong: 0.002,
            e_half: 0.2,
            max_half_length: 2.25,
            growth: 0.0,
            soil_hardness: 0.0,
            ..bare()
        };
        // Volume gained in one step by a cell holding no auxin, at a height above the origin.
        let gained = |p: &Params, height: f32| {
            let c = cell([0.0, height, 0.0], 0.8, [0.0, 0.0]);
            finish(&c, &Gathered::default(), p).pr[3].powi(3) - 0.8_f32.powi(3)
        };
        let (deep, open) = (p.surface - 20.0, p.surface + 20.0);
        // Off, a cell without auxin does not stretch, in the dark or not.
        assert_eq!(gained(&p, deep), 0.0);
        let pif = Params {
            pif_stretch: 0.5,
            ..p
        };
        // On, it stretches in the dark, half as fast as one full of auxin, and not in the light.
        assert!(gained(&pif, deep) > 0.0);
        assert_eq!(gained(&pif, open), 0.0);
        let full = |p: &Params| {
            let c = cell([0.0, p.surface - 20.0, 0.0], 0.8, [1.0e6, 0.0]);
            finish(
                &c,
                &Gathered::default(),
                &Params {
                    e_block: 1.0e12,
                    ..*p
                },
            )
            .pr[3]
                .powi(3)
                - 0.8_f32.powi(3)
        };
        let half = gained(&pif, deep) / full(&pif);
        assert!((half - 0.5).abs() < 0.02, "{half}");
    }

    /// Cosgrove 2005: a cell that has matured stops dividing but stretches on, past the length
    /// where a young cell divides, as long as its wall yields; the wall stiffens as it matures.
    #[test]
    fn a_mature_cell_stretches_past_the_dividing_length_until_its_wall_hardens() {
        let p = Params {
            elong: 0.01,
            e_half: 0.2,
            max_half_length: 2.25,
            // Only the growth along the direction is watched, on a cell that stays as mature.
            growth: 0.0,
            soil_hardness: 0.0,
            youth_rate: 0.0,
            ..bare()
        };
        // Longest half-length, in r_div, a mature cell reaches in `steps`, from a wall as stiff as
        // `wall`.
        let reach = |p: &Params, wall: f32, steps: usize| {
            let mut c = cell([0.0, p.surface + 20.0, 0.0], 0.8, [0.5, 0.0]);
            (c.youth, c.wall) = (0.0, wall);
            for _ in 0..steps {
                c = finish(&c, &Gathered::default(), p);
            }
            (crate::cut::longest(&c.shape) / p.r_div, c.wall)
        };
        // Off: it stops where a young cell divides.
        let (off, wall) = reach(&p, 0.0, 4000);
        assert!(off <= 2.25 + 1e-3 && off > 2.0, "{off}");
        assert_eq!(wall, 0.0);
        // On, with a wall that hardens slowly: it goes past, up to `wall_longest` at most.
        let on = Params {
            wall_hardens: 0.0005,
            wall_longest: 6.0,
            ..p
        };
        let (long, wall) = reach(&on, 0.0, 4000);
        assert!(long > 3.0 && long <= 6.0 + 1e-3, "{long}");
        // Its wall has moved toward rigid: 1 - (1 - 0.0005)^4000.
        assert!((wall - (1.0 - 0.9995_f32.powi(4000))).abs() < 1e-3, "{wall}");
        // A wall that hardens fast stops it sooner; a rigid one at once.
        let fast = Params {
            wall_hardens: 0.01,
            ..on
        };
        assert!(reach(&fast, 0.0, 4000).0 < long);
        let (start, _) = reach(&on, 0.0, 0);
        assert!((reach(&on, 1.0, 1).0 - start).abs() < 1e-6);
    }

    #[test]
    fn gravity_only_pulls_the_pumps_of_a_cell_that_senses_it() {
        let g = Gathered::default();
        let numb = Params {
            gravisense: 0.0,
            ..bare()
        };
        assert_eq!(pumps_after(&numb, 1.0, &g, 500)[..3], [0.0; 3]);
        let p = bare();
        let q = pumps_after(&p, 1.0, &g, 1000);
        assert!((q[1] + p.gravisense).abs() < 0.01, "{q:?}");
        // The pumps move over time, not at once: the cell remembers where they were.
        let q = pumps_after(&p, 1.0, &g, 10);
        assert!(q[1] < -0.01 * p.gravisense && q[1] > -0.5 * p.gravisense, "{q:?}");
    }

    #[test]
    fn the_polarity_never_gets_longer_than_one() {
        let p = Params {
            gravisense: 5.0,
            ..bare()
        };
        let g = Gathered {
            flux: [1.0, 0.0, 0.0],
            ..Gathered::default()
        };
        let q = pumps_after(&p, 100.0, &g, 5000);
        assert!(dot(&q, &q) <= 1.0 + 1e-6, "{q:?}");
    }

    #[test]
    fn equally_rich_cells_exchange_nothing_whatever_their_size() {
        let p = Params { polar: 0.0, ..bare() };
        // Same concentration (amount over r^3), different sizes.
        let (big, small) = (
            cell([0.0; 3], 1.0, [1.0, 0.0]),
            cell([1.6, 0.0, 0.0], 0.6, [0.216, 0.0]),
        );
        let mut g = Gathered::default();
        interact(&big, &small, &p, &mut g);
        assert!(g.spread[0].abs() < 1e-6, "{g:?}");
    }

    #[test]
    fn a_lit_cell_makes_more_auxin_than_one_in_the_dark() {
        let p = Params {
            light_production: 0.01,
            ..bare()
        };
        let made =
            |height: f32| finish(&cell([0.0, height, 0.0], 1.0, [0.0; 2]), &Gathered::default(), &p).h[0];
        let (lit, dark) = (made(p.surface + 3.0), made(p.surface - 10.0));
        assert!((lit - p.production - p.light_production).abs() < 1e-6, "{lit}");
        assert!((dark - p.production).abs() < 1e-5, "{dark}");
    }

    #[test]
    fn a_cell_matures_without_auxin_and_turns_young_again_with_it() {
        let p = Params {
            youth_rate: 0.01,
            youth_half: 1.0,
            ck_block: 0.1,
            relay_made: 0.1,
            ..bare()
        };
        let after = |youth: f32, auxin: f32, steps: u32| {
            let mut c = Cell {
                youth,
                ..cell([0.0; 3], 1.0, [auxin, 0.0])
            };
            for _ in 0..steps {
                c.youth = finish(&c, &Gathered::default(), &p).youth;
            }
            c.youth
        };
        assert!(after(1.0, 0.0, 1000) < 0.01);
        // Cytokinin keeps a cell young too, through the relay it makes.
        let mut c = Cell {
            youth: 0.0,
            ..cell([0.0; 3], 1.0, [0.0, 50.0])
        };
        for _ in 0..2000 {
            let next = finish(&c, &Gathered::default(), &p);
            (c.youth, c.h[3]) = (next.youth, next.h[3]);
        }
        assert!(c.youth > 0.85, "{}", c.youth);
        assert!(after(0.0, 50.0, 1000) > 0.9);
        // Slowly: the cell remembers what it was.
        assert!(after(1.0, 0.0, 10) > 0.85);
    }

    #[test]
    fn cytokinin_makes_the_relay_and_the_restraint_signal_holds_it_back() {
        let p = Params {
            relay_made: 0.01,
            restraint_half: 1.0,
            ..bare()
        };
        // Relay made in one step by a cell holding these hormones (auxin, cytokinin, restraint).
        let made = |h: [f32; 3]| {
            let c = Cell {
                h: [h[0], h[1], h[2], 0.0],
                ..cell([0.0; 3], 1.0, [0.0; 2])
            };
            finish(&c, &Gathered::default(), &p).h[3]
        };
        assert_eq!(made([0.0, 0.0, 0.0]), 0.0);
        assert!(made([0.0, 50.0, 0.0]) > 0.009);
        // Auxin opposes cytokinin, and the restraint signal halves the call at `restraint_half`.
        assert!(made([5.0, 50.0, 0.0]) < 0.3 * made([0.0, 50.0, 0.0]));
        assert!((made([0.0, 50.0, 1.0]) - 0.5 * made([0.0, 50.0, 0.0])).abs() < 1e-6);
    }

    #[test]
    fn steep_brakes_hold_until_the_cell_holds_enough_relay_then_drop() {
        let p = Params {
            ck_brake: 9.0,
            relay_steep: 4.0,
            ..bare()
        };
        let gentle = Params {
            relay_steep: 1.0,
            ..p
        };
        let (deaf, free) = (1.0 / 11.0, 0.5);
        let call = |p: &Params, relay: f32| ck_call(p, 0.0, p.ck_half, relay * p.relay_frees);
        // A third of the dose: the gentle brakes are a quarter lifted, the steep ones not at all.
        assert!(call(&p, 1.0 / 3.0) < deaf * 1.02, "{}", call(&p, 1.0 / 3.0));
        assert!(call(&gentle, 1.0 / 3.0) > deaf * 1.2);
        // Three times the dose: the steep brakes are gone, the gentle ones still hold.
        assert!(call(&p, 3.0) > free * 0.9, "{}", call(&p, 3.0));
        assert!(call(&gentle, 3.0) < free * 0.65);
        // At the dose itself both are half lifted, and with no relay both are full on.
        assert!((call(&p, 1.0) - call(&gentle, 1.0)).abs() < 1e-6);
        assert!((call(&p, 0.0) - deaf).abs() < 1e-6);
    }

    #[test]
    fn a_cell_that_holds_relay_hears_cytokinin_better() {
        let p = Params {
            ck_brake: 9.0,
            ..bare()
        };
        // Brakes full on: the half-answer is ten times further. Half lifted at `relay_frees`.
        let deaf = ck_call(&p, 0.0, p.ck_half, 0.0);
        let freed = ck_call(&p, 0.0, p.ck_half, p.relay_frees);
        assert!((deaf - 1.0 / 11.0).abs() < 1e-6, "{deaf}");
        assert!((freed - 1.0 / 6.5).abs() < 1e-6, "{freed}");
        assert!(ck_call(&p, 0.0, p.ck_half, 1.0e6) > 0.499);
        // Without brakes the relay changes nothing.
        let q = bare();
        assert_eq!(ck_call(&q, 0.0, 2.0, 0.0), ck_call(&q, 0.0, 2.0, 5.0));
        // And so the relay is made faster by a cell that already holds some.
        let made = |relay: f32| {
            let c = Cell {
                h: [0.0, p.ck_half, 0.0, relay],
                ..cell([0.0; 3], 1.0, [0.0; 2])
            };
            finish(&c, &Gathered::default(), &p).h[3] - (1.0 - p.relay_decay) * relay
        };
        assert!(made(1.0) > 1.5 * made(0.0), "{} {}", made(1.0), made(0.0));
    }

    #[test]
    fn the_relay_keeps_a_cell_young_and_fades() {
        let p = bare();
        let with = |relay: f32| Cell {
            h: [0.0, 0.0, 0.0, relay],
            youth: 0.0,
            ..cell([0.0; 3], 1.0, [0.0; 2])
        };
        let next = |relay: f32| finish(&with(relay), &Gathered::default(), &p);
        assert_eq!(next(0.0).youth, 0.0);
        assert!(next(9.0).youth > next(1.0).youth && next(1.0).youth > 0.0);
        assert!((next(1.0).youth - 0.5 * p.youth_rate).abs() < 1e-6);
        assert!((next(1.0).h[3] - (1.0 - p.relay_decay)).abs() < 1e-6);
    }

    #[test]
    fn only_a_skin_cell_holding_relay_makes_the_restraint_signal() {
        let p = Params {
            restraint_made: 0.01,
            ..bare()
        };
        let me = |relay: f32| Cell {
            h: [0.0, 0.0, 0.0, relay],
            ..cell([0.0; 3], 1.0, [0.0; 2])
        };
        // Neighbours on one side only (skin), or on both sides (inside the tissue).
        let made = |relay: f32, sides: &[f32]| {
            let mut g = Gathered::default();
            for &x in sides {
                interact(&me(relay), &cell([x, 0.0, 0.0], 1.0, [0.0; 2]), &p, &mut g);
            }
            finish(&me(relay), &g, &p).h[2]
        };
        assert!((made(1.0, &[2.0]) - 0.005).abs() < 1e-6);
        assert!(made(9.0, &[2.0]) > made(1.0, &[2.0]));
        assert_eq!(made(0.0, &[2.0]), 0.0);
        assert!(made(9.0, &[2.0, -2.0]) < 1e-9);
    }

    #[test]
    fn a_cell_is_skin_only_as_far_as_its_neighbours_lie_on_one_side() {
        let read = |dirs: &[[f32; 3]]| {
            let mut g = Gathered::default();
            for d in dirs {
                let len = dot(d, d).sqrt();
                for (sum, part) in g.around.iter_mut().zip(d) {
                    *sum += part / len;
                }
                g.neighbours += 1.0;
            }
            (skin(&g), exposed(&g))
        };
        let six = [
            [1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        assert_eq!(read(&[]), (1.0, 1.0));
        assert_eq!(read(&six[..1]), (1.0, 1.0));
        // Surrounded unevenly (one neighbour pushed aside): it touches a little of what lies
        // around, yet it is no skin at all.
        let mut uneven = six;
        uneven[0] = [1.0, 0.6, 0.0];
        let (inside, touching) = read(&uneven);
        assert_eq!(inside, 0.0);
        assert!(touching > 0.05 && touching < 0.15, "{touching}");
        // Neighbours filling one half of the space: skin. All of them close to one direction
        // (the tip of a column): more so.
        let half = [
            [-1.0, 0.0, 0.0],
            [-1.0, 1.0, 0.0],
            [-1.0, -1.0, 0.0],
            [-1.0, 0.0, 1.0],
            [-1.0, 0.0, -1.0],
            [0.0, 1.0, 0.0],
            [0.0, -1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        let (flat, _) = read(&half);
        let (tip, _) = read(&half[..5]);
        assert!(flat > 0.2 && tip > 2.0 * flat && tip < 1.0, "{flat} {tip}");
    }

    #[test]
    fn a_mature_cell_does_not_divide_and_daughters_inherit_youth() {
        let p = bare();
        let mut cells = Cells::seed(&p, 2, 1.0);
        cells.youth[0] = 0.2;
        cells.pr[0][3] = p.r_div;
        divide_now(&mut cells, &p, 0);
        assert_eq!(cells.count, 1);
        cells.youth[0] = 0.8;
        divide_now(&mut cells, &p, 1);
        assert_eq!(cells.count, 2);
        assert_eq!(cells.youth[1], 0.8);
    }

    #[test]
    fn a_cell_in_the_shadow_of_the_plant_gets_less_light() {
        let p = Params {
            ck_light: 0.01,
            diffusion: 0.0,
            ck_diffusion: 0.0,
            ..bare()
        };
        let me = cell([0.0, p.surface + 5.0, 0.0], 1.0, [0.0; 2]);
        // Every ray of the sky meets the same optical depth: the light is divided by its e power.
        let made = |depth: f32| {
            let g = Gathered {
                far: [depth; canopy::DIRECTIONS],
                ..Gathered::default()
            };
            finish(&me, &g, &p).h[1]
        };
        assert!((made(0.0) - 0.01).abs() < 1e-6);
        assert!((made(1.0) - 0.01 * (-1.0f32).exp()).abs() < 1e-6);
    }

    #[test]
    fn a_lit_cell_makes_cytokinin() {
        let p = Params {
            ck_light: 0.01,
            ..bare()
        };
        let made =
            |height: f32| finish(&cell([0.0, height, 0.0], 1.0, [0.0; 2]), &Gathered::default(), &p).h[1];
        assert!((made(p.surface + 3.0) - 0.01).abs() < 1e-6);
        assert!(made(p.surface - 10.0) < 1e-6);
    }

    #[test]
    fn a_cell_without_hormone_does_not_grow() {
        let p = bare();
        let grown = |h: [f32; 2]| finish(&cell([0.0; 3], 0.9, h), &Gathered::default(), &p).pr[3];
        assert_eq!(grown([0.0, 0.0]), 0.9);
        assert!(grown([1.0, 0.0]) > 0.9);
    }

    #[test]
    fn cytokinin_makes_a_cell_grow_only_where_auxin_is_scarce() {
        let p = Params {
            ck_block: 0.1,
            ..bare()
        };
        let grown = |h: [f32; 2]| finish(&cell([0.0; 3], 0.9, h), &Gathered::default(), &p).pr[3] - 0.9;
        assert!(grown([0.0, 1.0]) > 0.0);
        // With plenty of auxin, the same cytokinin adds almost nothing.
        assert!(grown([5.0, 1.0]) - grown([5.0, 0.0]) < 0.1 * grown([0.0, 1.0]));
    }

    #[test]
    fn some_auxin_lengthens_a_cell_and_too_much_holds_it_back() {
        let p = Params {
            growth: 0.0,
            elong: 0.01,
            e_half: 0.5,
            e_block: 0.5,
            max_half_length: 3.0,
            ..bare()
        };
        let after = |auxin: f32| {
            finish(
                &cell([0.0; 3], 0.8, [auxin * 0.512, 0.0]),
                &Gathered::default(),
                &p,
            )
        };
        let length = |c: Cell| extent(&c.shape, &[1.0, 0.0, 0.0]);
        assert_eq!(length(after(0.0)), 0.8);
        assert!(length(after(0.5)) > length(after(0.05)) && length(after(0.5)) > length(after(50.0)));
        // Lengthening is growth: the volume goes up, the width does not change.
        let c = after(0.5);
        assert!(
            c.pr[3] > 0.8 && (c.pr[3] - radius(&c.shape)).abs() < 1e-5,
            "{c:?}"
        );
        assert!((extent(&c.shape, &[0.0, 1.0, 0.0]) - 0.8).abs() < 1e-5);
    }

    #[test]
    fn the_growth_direction_turns_across_the_strongest_pull_and_stays_in_the_skin() {
        let p = Params {
            stress_align: 1.0,
            ..bare()
        };
        // Where the growth direction of a cell ends, from the stress it feels (given here as
        // `g.press`, and felt for good: nothing changes it within the test).
        let p = Params {
            stress_memory: 0.0,
            stress_spread: 0.0,
            ..p
        };
        let turned = |p: &Params, skin: f32, g: &Gathered| {
            let mut c = Cell {
                shape: sphere(1.0, [0.6, 0.48, 0.64]),
                skin,
                felt: g.press,
                ..cell([0.0; 3], 1.0, [0.0; 2])
            };
            for _ in 0..4000 {
                c.shape = finish(&c, g, p).shape;
            }
            dir(&c.shape)
        };
        // An inner cell stretched along x: it ends across x. Squeezed along x: along x.
        let stretched = Gathered {
            press: [-0.01, 0.0, 0.0, 0.0, 0.0, 0.0],
            neighbours: 6.0,
            ..Gathered::default()
        };
        let d = turned(&p, 0.0, &stretched);
        assert!(d[0].abs() < 1e-3, "{d:?}");
        let squeezed = Gathered {
            press: [0.01, 0.0, 0.0, 0.0, 0.0, 0.0],
            ..stretched
        };
        assert!(turned(&p, 0.0, &squeezed)[0].abs() > 0.999);
        // A cell of the skin (its neighbours lie under it, toward -z), stretched twice as much
        // along x as along y and pushed from below. An inner cell would end along z, where it is
        // squeezed; the skin cell stays in its skin, across its strongest pull.
        let hoop = Gathered {
            press: [-0.02, -0.01, 0.01, 0.0, 0.0, 0.0],
            around: [0.0, 0.0, 3.0],
            neighbours: 3.0,
            ..Gathered::default()
        };
        assert!(turned(&p, 0.0, &hoop)[2].abs() > 0.999);
        let d = turned(&p, 1.0, &hoop);
        assert!(d[1].abs() > 0.999 && d[2].abs() < 1e-6, "{d:?}");
        // Off, the direction is inherited as it is.
        let off = Params {
            stress_align: 0.0,
            ..p
        };
        assert_eq!(turned(&off, 0.0, &stretched), [0.6, 0.48, 0.64]);
        // What the neighbours do at the moment turns nothing: only what the cell feels does.
        let mut unfelt = cell([0.0; 3], 1.0, [0.0; 2]);
        unfelt.shape = sphere(1.0, [0.6, 0.48, 0.64]);
        assert_eq!(dir(&finish(&unfelt, &stretched, &p).shape), [0.6, 0.48, 0.64]);
    }

    #[test]
    fn a_cell_takes_in_slowly_the_stress_its_neighbours_put_on_it() {
        let p = Params {
            stress_memory: 0.01,
            stress_spread: 0.0,
            ..bare()
        };
        // Stretched along x, squeezed along z, sheared in xy, the same at every step.
        let load = [-0.02, 0.0, 0.01, 0.004, 0.0, 0.0];
        let g = Gathered {
            press: load,
            neighbours: 6.0,
            ..Gathered::default()
        };
        let after = |p: &Params, steps: i32| {
            let mut c = cell([0.0; 3], 1.0, [0.0; 2]);
            for _ in 0..steps {
                c.felt = finish(&c, &g, p).felt;
            }
            c.felt
        };
        // One part in a hundred at the first step, 1 - 0.99^n after n, all of it in the end.
        for (steps, share) in [(1, 0.01), (100, 1.0 - 0.99_f32.powi(100)), (5000, 1.0)] {
            let felt = after(&p, steps);
            for k in 0..6 {
                assert!((felt[k] - share * load[k]).abs() < 1e-6, "{steps}: {felt:?}");
            }
        }
        // Off, a cell feels nothing of what is done to it.
        let numb = Params {
            stress_memory: 0.0,
            ..p
        };
        assert_eq!(after(&numb, 100), [0.0; 6]);
    }

    #[test]
    fn neighbours_even_out_the_stress_they_feel_and_none_is_lost() {
        let p = Params {
            stress_memory: 0.0,
            stress_spread: 0.1,
            ..bare()
        };
        // Two cells `d` apart, the first feeling a stress and the second none: what each feels
        // after one step.
        let felt = [-0.02, 0.01, 0.0, 0.004, 0.0, -0.006];
        let pair = |p: &Params, d: f32, skins: f32| {
            let (mut a, mut b) = (cell([d, 0.0, 0.0], 1.0, [0.0; 2]), cell([0.0; 3], 1.0, [0.0; 2]));
            (a.felt, a.skin, b.skin) = (felt, skins, skins);
            let (mut ga, mut gb) = (Gathered::default(), Gathered::default());
            interact(&a, &b, p, &mut ga);
            interact(&b, &a, p, &mut gb);
            (finish(&a, &ga, p).felt, finish(&b, &gb, p).felt)
        };
        // Touching: a tenth of the gap passes, entry by entry, and what one loses the other gains.
        let (a, b) = pair(&p, 2.0, 0.0);
        for k in 0..6 {
            assert!((b[k] - 0.1 * felt[k]).abs() < 1e-7, "{b:?}");
            assert!((a[k] + b[k] - felt[k]).abs() < 1e-7, "{a:?} {b:?}");
        }
        // Out of reach, nothing passes.
        assert_eq!(pair(&p, 2.5, 0.0), (felt, [0.0; 6]));
        // Off, each cell feels alone.
        let alone = Params {
            stress_spread: 0.0,
            ..p
        };
        assert_eq!(pair(&alone, 2.0, 0.0), (felt, [0.0; 6]));
        // Daughters feel what their mother felt.
        let mut cells = Cells::seed(&p, 2, 1.0);
        cells.felt[0] = felt;
        divide_now(&mut cells, &p, 0);
        assert_eq!((cells.count, cells.felt[0], cells.felt[1]), (2, felt, felt));
    }

    #[test]
    fn shared_from_cell_to_cell_the_stress_felt_becomes_a_smooth_field() {
        use crate::Engine;
        // A tissue frozen in place where nothing pushes nor pulls, each cell feeling at first a
        // stress of its own, drawn at random around a common one.
        let p = Params {
            growth: 0.0,
            elong: 0.0,
            mob_rep: 0.0,
            mob_adh: 0.0,
            youth_rate: 0.0,
            stress_memory: 0.0,
            stress_spread: 0.02,
            ..bare()
        };
        let mut start = crate::checks::lattice(200, 200, &p);
        let common = [-0.02, 0.01, 0.0, 0.0, 0.003, 0.0];
        for i in 0..start.count {
            start.youth[i] = 0.0;
            let noise = axis(p.seed, i as u32, 99);
            for k in 0..6 {
                start.felt[i][k] = common[k] + 0.03 * noise[k % 3];
            }
        }
        // Mean of one entry over the tissue, and how far the cells stand from it.
        let read = |c: &Cells, k: usize| {
            let n = c.count as f32;
            let mean = c.felt[..c.count].iter().map(|f| f[k]).sum::<f32>() / n;
            let spread = c.felt[..c.count]
                .iter()
                .map(|f| (f[k] - mean).powi(2))
                .sum::<f32>()
                / n;
            (mean, spread.sqrt())
        };
        let mut sim = crate::Reference::new(&p, &start);
        for _ in 0..300 {
            sim.step();
        }
        let end = sim.snapshot().unwrap_or_else(|_| start.clone());
        for k in 0..6 {
            let ((mean, rough), (kept, smooth)) = (read(&start, k), read(&end, k));
            assert!((mean - kept).abs() < 1e-5, "entry {k}: {mean} became {kept}");
            assert!(
                rough > 0.01 && smooth < 0.2 * rough,
                "entry {k}: {rough} became {smooth}"
            );
        }
    }

    #[test]
    fn a_cell_reads_which_way_its_neighbours_squeeze_it_or_stretch_it() {
        let p = bare();
        let read = |d: f32| {
            let mut g = Gathered::default();
            interact(
                &cell([0.0; 3], 1.0, [0.0; 2]),
                &cell([0.0, d, 0.0], 1.0, [0.0; 2]),
                &p,
                &mut g,
            );
            g.press
        };
        // Overlapping by 0.4 along y: squeezed that way, and no other. A gap of 0.2: stretched.
        let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
        let (pushed, pulled) = (read(1.6), read(2.2));
        assert!(near(pushed[1], p.mob_rep * 0.4), "{pushed:?}");
        assert!(near(pulled[1], -p.mob_adh * 0.2), "{pulled:?}");
        assert!(pushed.iter().enumerate().all(|(k, v)| k == 1 || *v == 0.0));
        assert!(near(pressed_along(&pushed, &[0.0, 1.0, 0.0]), pushed[1]));
        assert!(near(pressed_along(&pushed, &[0.6, 0.8, 0.0]), 0.64 * pushed[1]));
    }

    #[test]
    fn a_long_cell_divides_across_its_length() {
        let p = Params {
            max_half_length: 1.8,
            ..bare()
        };
        let mut cells = Cells::seed(&p, 2, 1.0);
        cells.shape[0] = grow_along(&sphere(0.7, [0.0, 0.0, 1.0]), &[0.0, 0.0, 1.0], 1.6);
        cells.pr[0][3] = radius(&cells.shape[0]);
        divide_now(&mut cells, &p, 0);
        assert_eq!(cells.count, 2);
        let gap = [0, 1, 2].map(|c| cells.pr[1][c] - cells.pr[0][c]);
        assert!(
            gap[2].abs() / dot(&gap, &gap).sqrt() > 0.9,
            "daughters along {gap:?}"
        );
        assert!((cells.pr[0][3] - cut::radius_cut(&cells.shape[0])).abs() < 1e-5);
        // Each daughter is half its mother: half as long as her, 1.82 for 0.91.
        assert!(
            (cut::longest(&cells.shape[0]) - 0.91).abs() < 0.1,
            "{}",
            cut::longest(&cells.shape[0])
        );
    }

    #[test]
    fn a_squeezed_cell_grows_less_and_stops_when_pressed_hard_enough() {
        let p = Params {
            squeeze_hold: 2.0,
            ..bare()
        };
        // A neighbour pressing in from the side, `depth` deep.
        let grown = |depth: f32| {
            let me = cell([0.0; 3], 0.9, [50.0, 0.0]);
            let mut g = Gathered::default();
            interact(&me, &cell([1.8 - depth, 0.0, 0.0], 0.9, [50.0, 0.0]), &p, &mut g);
            finish(&me, &g, &p).pr[3] - 0.9
        };
        // A neighbour that only touches, or pulls from a gap, holds nothing back.
        assert_eq!(grown(0.0), grown(-0.1));
        assert!(grown(0.0) > 0.0);
        assert!(grown(0.2) < grown(0.0) && grown(0.2) > 0.0);
        // Growth stops once the overlap reaches 1 / squeeze_hold of the radius.
        assert_eq!(grown(0.45), 0.0);
        assert_eq!(grown(0.6), 0.0);
        // A cell that does not sense the pressure grows whatever presses on it.
        let numb = Params {
            squeeze_hold: 0.0,
            ..bare()
        };
        let me = cell([0.0; 3], 0.9, [50.0, 0.0]);
        let mut g = Gathered::default();
        interact(&me, &cell([1.2, 0.0, 0.0], 0.9, [50.0, 0.0]), &numb, &mut g);
        assert!(finish(&me, &g, &numb).pr[3] > 0.9);
    }

    #[test]
    fn a_full_plant_keeps_its_plates() {
        let p = bare();
        let mut cells = Cells::seed(&p, 2, 1.0);
        divide_now(&mut cells, &p, 0);
        assert_eq!(cells.count, 2);
        cells.pr[0][3] = p.r_div;
        for epoch in 1..200 {
            divide(&mut cells, &p, epoch);
        }
        // The plate reached the wall and waits there: no cut, nothing broken.
        assert_eq!(cells.count, 2);
        assert!(cells.shape[0][PLATE] >= cut::rim(&cells.shape[0], &plate_dir(&cells.shape[0])));
        assert!(cells.pr.iter().flatten().all(|v| v.is_finite()));
        assert!(cells.shape.iter().flatten().all(|v| v.is_finite()));
    }
}
