//! Measured checks that any engine must pass. They return numbers; the tests hold the thresholds.
//! The same functions run on the CPU judge (below) and on the GPU engine (`geno_gpu` tests).

use crate::cells::Cells;
use crate::engine::{Engine, EngineError};
use crate::hash::{hash, unit};
use crate::params::Params;
use crate::reference::Reference;

/// The cell before the later rules, as the fixture of the tests that watch one rule alone: round
/// cells, a relay that answers cytokinin in proportion, auxin that keeps young at the dose of a
/// stem, no auxin breakdown, no seed reserve, auxin made by light, every cell sensing gravity and
/// reading its neighbours by their sum, no skin identity, a growth direction drawn at random that
/// nothing turns. It was the reference genome until 2026-11-28.
pub fn bare() -> Params {
    Params {
        burn: 0.0,
        ck_brake: 0.0,
        relay_frees: 1.0,
        relay_steep: 1.0,
        relay_made: 0.02,
        relay_diffusion: 0.02,
        relay_half: 1.0,
        restraint_decay: 0.03,
        elong: 0.0,
        e_half: 1.0,
        e_block: 1.0e6,
        youth_half: 3.0,
        seed_reserve: 0.0,
        max_half_length: 1.0,
        polar: 0.1,
        pin_switch: 1.0,
        pin_fair: 0.0,
        grav_skin: 0.0,
        light_production: 0.03,
        young_production: 0.0,
        auxin_lifts: 0.0,
        pin_rate: 0.01,
        pin_hold: 0.0,
        statolith_half: 0.0,
        seed_polarity: 0.0,
        seed_axis: 0.0,
        skin_rate: 0.0,
        stress_align: 0.0,
        ..Params::default()
    }
}

/// The bench seedling: the default genome plus what Mickael adopted for it, lot by lot (Feuille
/// de route, « État actuel », last updated 2026-12-17 with the rules of emergence: sugar gates the
/// relay instead of calling it, identity memory, a buried shoot tip that sleeps, dark stretch,
/// walls that harden, glued cells), starting from the organised embryo (`Cells::start`), whose
/// cotyledons are organs that never turn into a meristem (`organ_silences`).
/// Probes and films grow it on the card; it is the genome the embryo is judged with.
pub fn seedling() -> Params {
    Params {
        photo: 0.004,
        growth_cost: 0.12,
        sugar_spread: 0.01,
        tor_young: 1.0,
        relay_young: 1.0,
        tor_relay: 0.0,
        tor_gates: 1.0,
        commit_half: 0.3,
        commit_steep: 4.0,
        restraint_dual: 1.0,
        plastid_young: 0.2,
        identity_rate: 0.01,
        identity_self: 0.6,
        vein_rate: 0.01,
        vein_half: 0.3,
        vein_pumps: 2.0,
        sugar_flow: 0.1,
        sap_rounds: 8.0,
        made_cytoplasm: 1.0,
        pin_axis: 1.0,
        skin_flat: 1.0,
        skin_takes: 2.0,
        dark_stretch: 4.0,
        wall_hardens: 0.0001,
        wall_longest: 6.0,
        tor_auxin: 1.0,
        tor_auxin_half: 0.3,
        pif_stretch: 0.5,
        slide_drag: 0.9,
        embryo: 1.0,
        organ_silences: 1.0,
        ..Params::default()
    }
}

/// Test tissue: `n` cells on a noisy cubic lattice, the lattice points closest to the origin.
pub fn lattice(n: usize, capacity: usize, p: &Params) -> Cells {
    const SPACING: f32 = 1.9;
    const NOISE: f32 = 0.1;
    let mut m = 1i32;
    while ((2 * m + 1) as usize).pow(3) < n * 22 / 10 + 27 {
        m += 1;
    }
    let mut pts: Vec<(i32, [i32; 3])> = Vec::with_capacity(((2 * m + 1) as usize).pow(3));
    for z in -m..=m {
        for y in -m..=m {
            for x in -m..=m {
                pts.push((x * x + y * y + z * z, [x, y, z]));
            }
        }
    }
    pts.sort_unstable_by_key(|&(d2, [x, y, z])| (d2, z, y, x));
    let mut cells = Cells::empty(capacity.max(n));
    cells.count = n;
    for (i, &(_, q)) in pts.iter().take(n).enumerate() {
        let id = i as u32;
        let jitter = |c: u32| (unit(hash(p.seed, id, c)) * 2.0 - 1.0) * NOISE;
        let a = crate::hash::axis(p.seed, id, 7);
        cells.pr[i] = [
            q[0] as f32 * SPACING + jitter(0),
            q[1] as f32 * SPACING + jitter(1),
            q[2] as f32 * SPACING + jitter(2),
            p.r_div * (0.8 + 0.2 * unit(hash(p.seed, id, 3))),
        ];
        cells.shape[i] = crate::shape::sphere(cells.pr[i][3], a);
        cells.h[i] = [4, 5, 6, 8].map(|salt| unit(hash(p.seed, id, salt)));
    }
    cells
}

/// Runs `steps` steps, with a division round every `divide_every` steps when given.
pub fn run(e: &mut dyn Engine, steps: u32, divide_every: Option<u32>) {
    for s in 1..=steps {
        e.step();
        if divide_every.is_some_and(|k| k > 0 && s % k == 0) {
            e.divide();
        }
    }
}

/// What cell `i` gathers from all the others. Every pair is tested, like the judge.
fn gathered(c: &Cells, p: &Params, i: usize) -> crate::rules::Gathered {
    let me = c.get(i);
    let mut g = crate::rules::Gathered::default();
    for j in (0..c.count).filter(|&j| j != i) {
        crate::rules::interact(&me, &c.get(j), p, &mut g);
    }
    g
}

/// How hard each pull moves the pumps of cell `i`: the lengths of the pull toward its richer
/// neighbours, of the pull along the auxin flowing through it, of the pull down, and of their sum
/// (`rules::pulls`). A cell whose pumps hold their place gets polarised as fast as that sum.
pub fn pulls_on(c: &Cells, p: &Params, i: usize) -> [f32; 4] {
    let auxin = c.h[i][crate::cells::AUXIN] / c.pr[i][3].powi(3);
    let parts = crate::rules::pulls(&gathered(c, p, i), p, auxin);
    let len = |v: [f32; 3]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    let sum = [0, 1, 2].map(|k| parts[0][k] + parts[1][k] + parts[2][k]);
    [len(parts[0]), len(parts[1]), len(parts[2]), len(sum)]
}

/// Light each cell receives: what the soil lets through, of what the plant leaves of the sky.
pub fn light_on(c: &Cells, p: &Params) -> Vec<f32> {
    let open = crate::canopy::open_sky(c, p);
    c.alive()
        .iter()
        .zip(open)
        .map(|(q, sky)| crate::soil::light(p, q) * sky)
        .collect()
}

/// How packed a tissue is, and whether its hormones are still sound.
#[derive(Clone, Copy, Debug)]
pub struct Packing {
    /// Most neighbours any cell has. Cells that hold their place have a dozen; many more means
    /// they are piled into each other.
    pub neighbours: f32,
    /// Lowest hormone amount of any cell. Below zero, the diffusion has overshot: it closes
    /// `diffusion` of the gap with each neighbour, so it needs `diffusion * neighbours` under one.
    pub lowest: f32,
}

/// Measures the packing of the tissue.
pub fn packing(c: &Cells, p: &Params) -> Packing {
    Packing {
        neighbours: (0..c.count)
            .map(|i| gathered(c, p, i).neighbours)
            .fold(0.0, f32::max),
        lowest: c
            .hormone()
            .iter()
            .flatten()
            .copied()
            .fold(f32::INFINITY, f32::min),
    }
}

/// A group of young cells in contact: a place where the tissue still divides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Focus {
    pub cells: usize,
    /// Mean position of its cells.
    pub centre: [f32; 3],
}

/// The foci of the tissue among the cells that `keep` retains, the biggest first. Two young cells
/// belong to the same focus when they are neighbours, or linked by a chain of young neighbours.
pub fn foci(c: &Cells, p: &Params, keep: impl Fn(&[f32; 4]) -> bool) -> Vec<Focus> {
    let young: Vec<usize> = (0..c.count)
        .filter(|&i| c.youth[i] > crate::params::YOUNG && keep(&c.pr[i]))
        .collect();
    // Union-find over the young cells: `group[a]` leads to the representative of `a`.
    let mut group: Vec<usize> = (0..young.len()).collect();
    fn find(group: &mut [usize], mut a: usize) -> usize {
        while group[a] != a {
            group[a] = group[group[a]];
            a = group[a];
        }
        a
    }
    for (a, &first) in young.iter().enumerate() {
        let me = c.get(first);
        for (b, &second) in young.iter().enumerate().skip(a + 1) {
            let mut g = crate::rules::Gathered::default();
            crate::rules::interact(&me, &c.get(second), p, &mut g);
            if g.neighbours > 0.0 {
                let (ra, rb) = (find(&mut group, a), find(&mut group, b));
                group[ra] = rb;
            }
        }
    }
    let mut sums = vec![(0usize, [0.0f64; 3]); young.len()];
    for (a, &cell) in young.iter().enumerate() {
        let root = find(&mut group, a);
        sums[root].0 += 1;
        for k in 0..3 {
            sums[root].1[k] += f64::from(c.pr[cell][k]);
        }
    }
    let mut out: Vec<Focus> = sums
        .iter()
        .filter(|s| s.0 > 0)
        .map(|s| Focus {
            cells: s.0,
            centre: s.1.map(|v| (v / s.0 as f64) as f32),
        })
        .collect();
    out.sort_by(|a, b| b.cells.cmp(&a.cells).then(a.centre[0].total_cmp(&b.centre[0])));
    out
}

/// A place of the skin where auxin gathers: in a real shoot each one starts an organ (Reinhardt
/// et al. 2003).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Peak {
    pub at: [f32; 3],
    /// Concentration in the cell, over the mean of the skin.
    pub over_skin: f32,
}

/// Whether a cell counts as skin for `peaks`: what `rules::skin` reads on a flat side, about one
/// half, against below a fifth inside a tissue.
pub const SKIN: f32 = 0.35;
/// How far above the mean of the skin a cell must be to make a peak.
pub const PEAK_OVER_SKIN: f32 = 2.0;

/// The auxin peaks of the skin among the cells that `keep` retains: skin cells that hold more
/// auxin than every neighbour, and more than `PEAK_OVER_SKIN` times the mean of those skin cells.
/// An even skin has none; a skin where the pumps gather auxin has a few, apart. Returns the mean
/// of the skin and the peaks, the strongest first.
pub fn peaks(c: &Cells, p: &Params, keep: impl Fn(&[f32; 4]) -> bool) -> (f32, Vec<Peak>) {
    let auxin = |i: usize| {
        let r = c.pr[i][3];
        c.h[i][crate::cells::AUXIN] / (r * r * r)
    };
    let skin: Vec<usize> = (0..c.count)
        .filter(|&i| keep(&c.pr[i]) && crate::rules::skin(&gathered(c, p, i)) >= SKIN)
        .collect();
    let mean = skin.iter().map(|&i| auxin(i)).sum::<f32>() / skin.len().max(1) as f32;
    let mut out: Vec<Peak> = skin
        .iter()
        .copied()
        .filter(|&i| auxin(i) > PEAK_OVER_SKIN * mean)
        .filter(|&i| {
            let me = c.get(i);
            (0..c.count).filter(|&j| j != i).all(|j| {
                let mut g = crate::rules::Gathered::default();
                crate::rules::interact(&me, &c.get(j), p, &mut g);
                g.neighbours == 0.0 || auxin(j) < auxin(i)
            })
        })
        .map(|i| Peak {
            at: [c.pr[i][0], c.pr[i][1], c.pr[i][2]],
            over_skin: auxin(i) / mean.max(1e-12),
        })
        .collect();
    out.sort_by(|a, b| b.over_skin.total_cmp(&a.over_skin));
    (mean, out)
}

/// Share of the walls of cell `i` that face no other cell (`rules::exposed`): what makes a cell
/// become skin (`skin_half` and over).
pub fn exposure(c: &Cells, p: &Params, i: usize) -> f32 {
    crate::rules::exposed(&gathered(c, p, i))
}

/// Whether cell `i` reads as skin the way `peaks` reads it: `rules::skin` at least `SKIN`.
pub fn reads_as_skin(c: &Cells, p: &Params, i: usize) -> bool {
    crate::rules::skin(&gathered(c, p, i)) >= SKIN
}

/// The skin cells among those `keep` retains, each with how many of its neighbours are skin too:
/// how well the skin holds together as a sheet. In an epidermis a cell has about six neighbours in
/// its own layer; a skin cell with one or two is a dead end where auxin pumped along the skin
/// piles up. Which cells are skin is `is_skin`'s answer (`reads_as_skin` on a plant).
pub fn skin_ties(
    c: &Cells,
    p: &Params,
    keep: impl Fn(&[f32; 4]) -> bool,
    is_skin: impl Fn(usize) -> bool,
) -> Vec<(usize, usize)> {
    let skin: Vec<usize> = (0..c.count).filter(|&i| keep(&c.pr[i]) && is_skin(i)).collect();
    skin.iter()
        .map(|&i| {
            let me = c.get(i);
            let ties = (0..c.count)
                .filter(|&j| {
                    let mut g = crate::rules::Gathered::default();
                    j != i && {
                        crate::rules::interact(&me, &c.get(j), p, &mut g);
                        g.neighbours > 0.0
                    }
                })
                .filter(|&j| is_skin(j))
                .count();
            (i, ties)
        })
        .collect()
}

/// The genome `p` held still for the surface bench of the shoot tip (docs/Banc de surface.md): no
/// growth, no force, no division (cells are mature), no gravity, no relay, no light-made hormone,
/// no seed reserve, skin that stays as it is. Only auxin moves, by the rules of the judge.
pub fn frozen_skin(p: Params) -> Params {
    Params {
        growth: 0.0,
        elong: 0.0,
        mob_rep: 0.0,
        mob_adh: 0.0,
        gravisense: 0.0,
        light_production: 0.0,
        young_production: 0.0,
        youth_rate: 0.0,
        skin_rate: 0.0,
        ck_light: 0.0,
        relay_made: 0.0,
        restraint_made: 0.0,
        seed_reserve: 0.0,
        ..p
    }
}

/// Closest two cells of a `skin_dome` may lie, in radii: they overlap a little, as cells pressed in
/// a tissue (the bench has no force). Measured 2026-12-09: at 1.8 the darts leave holes, the sheet
/// has 3 neighbours per cell against about 6 in a skin, and auxin gathers in the cells that have
/// only 2 whatever the rules; at 1.3, 5.9 neighbours.
pub const SHEET_GAP: f32 = 1.3;
/// Band of the open lower edge of a `skin_dome` to leave out of a reading, in radii: cells there
/// miss the neighbours below them, and auxin piles up against the edge (an artefact of the bench).
pub const EDGE: f32 = 4.0;
/// Darts thrown in a row without finding room before a `skin_dome` counts as full.
const DART_MISSES: u32 = 4000;

/// A single layer of skin cells of radius `r`, darts thrown evenly over the dome (a half sphere of
/// radius `big` centred at height `centre`) and the cylinder under it (`tall` high), kept when no
/// other cell lies closer than `gap`. Nearly even auxin, a hair of noise drawn from the seed; each
/// cell's own axis points down, to the root end.
pub fn skin_dome(p: &Params, gap: f32, r: f32, big: f32, tall: f32, centre: f32) -> Cells {
    let dome = 2.0 * std::f32::consts::PI * big * big;
    let side = 2.0 * std::f32::consts::PI * big * tall;
    let mut at: Vec<[f32; 3]> = Vec::new();
    let (mut misses, mut dart) = (0, 0u32);
    while misses < DART_MISSES {
        let draw = |salt: u32| unit(hash(p.seed, dart, salt));
        let around = 2.0 * std::f32::consts::PI * draw(1);
        let spot = if draw(0) * (dome + side) < dome {
            // Even over the half sphere: the height is even over the radius (Archimedes).
            let up = big * draw(2);
            let ring = (big * big - up * up).max(0.0).sqrt();
            [ring * around.cos(), centre + up, ring * around.sin()]
        } else {
            [big * around.cos(), centre - tall * draw(2), big * around.sin()]
        };
        dart += 1;
        let room = at
            .iter()
            .all(|o| (0..3).map(|k| (o[k] - spot[k]).powi(2)).sum::<f32>() >= gap * gap);
        if room {
            at.push(spot);
            misses = 0;
        } else {
            misses += 1;
        }
    }
    let mut cells = Cells::empty(at.len());
    cells.count = at.len();
    let volume = r * r * r;
    for (i, a) in at.iter().enumerate() {
        cells.pr[i] = [a[0], a[1], a[2], r];
        cells.skin[i] = 1.0;
        cells.youth[i] = 0.0;
        // The root end of a shoot tip lies straight down.
        cells.axis[i] = [0.0, -1.0, 0.0];
        let noise = 1.0 + 0.01 * (2.0 * unit(hash(p.seed, i as u32, 7)) - 1.0);
        cells.h[i][crate::cells::AUXIN] = noise * volume;
    }
    cells
}

/// An auxin spot on a sheet of cells (`spots`): a cell richer than all its neighbours and than
/// `PEAK_OVER_SKIN` times the mean of the sheet, with the patch around it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub cell: usize,
    pub at: [f32; 3],
    /// Concentration in the cell, over the mean of the sheet.
    pub over_mean: f32,
    /// How many cells the patch holds: the cells joined to the peak through neighbours that each
    /// hold at least half of what the peak holds. One: a lone cell, not a patch.
    pub size: usize,
}

/// The auxin spots of the sheet made of the cells `keep` retains (neighbours as `rules::interact`
/// sees them, within the sheet only), the strongest first, and the mean of the sheet.
pub fn spots(c: &Cells, p: &Params, keep: impl Fn(usize) -> bool) -> (f32, Vec<Spot>) {
    let sheet: Vec<usize> = (0..c.count).filter(|&i| keep(i)).collect();
    let auxin = |i: usize| {
        let r = c.pr[i][3];
        c.h[i][crate::cells::AUXIN] / (r * r * r)
    };
    let neighbours: Vec<Vec<usize>> = sheet
        .iter()
        .map(|&i| {
            let me = c.get(i);
            sheet
                .iter()
                .copied()
                .filter(|&j| {
                    let mut g = crate::rules::Gathered::default();
                    j != i && {
                        crate::rules::interact(&me, &c.get(j), p, &mut g);
                        g.neighbours > 0.0
                    }
                })
                .collect()
        })
        .collect();
    let place = |i: usize| sheet.binary_search(&i).unwrap_or(0);
    let mean = sheet.iter().map(|&i| auxin(i)).sum::<f32>() / sheet.len().max(1) as f32;
    let mut out: Vec<Spot> = sheet
        .iter()
        .enumerate()
        .filter(|&(n, &i)| {
            auxin(i) > PEAK_OVER_SKIN * mean && neighbours[n].iter().all(|&j| auxin(j) < auxin(i))
        })
        .map(|(n, &i)| {
            let floor = 0.5 * auxin(i);
            let mut patch = vec![n];
            let mut seen = vec![false; sheet.len()];
            seen[n] = true;
            let mut k = 0;
            while k < patch.len() {
                for &j in &neighbours[patch[k]] {
                    let m = place(j);
                    if !seen[m] && auxin(j) >= floor {
                        seen[m] = true;
                        patch.push(m);
                    }
                }
                k += 1;
            }
            Spot {
                cell: i,
                at: [c.pr[i][0], c.pr[i][1], c.pr[i][2]],
                over_mean: auxin(i) / mean.max(1e-12),
                size: patch.len(),
            }
        })
        .collect();
    out.sort_by(|a, b| b.over_mean.total_cmp(&a.over_mean));
    (mean, out)
}

/// The cells of `among` gathered in groups of cells that touch (`rules::interact` finds them
/// neighbours), each group in the order of `among`, the groups in the order of their first cell.
pub fn touching_groups(c: &Cells, p: &Params, among: &[usize]) -> Vec<Vec<usize>> {
    let touching = |a: usize, b: usize| {
        let mut g = crate::rules::Gathered::default();
        crate::rules::interact(&c.get(a), &c.get(b), p, &mut g);
        g.neighbours > 0.0
    };
    let mut taken = vec![false; among.len()];
    let mut out = Vec::new();
    for start in 0..among.len() {
        if taken[start] {
            continue;
        }
        taken[start] = true;
        let mut members = vec![start];
        let mut k = 0;
        while k < members.len() {
            let a = among[members[k]];
            for (m, &b) in among.iter().enumerate() {
                if !taken[m] && touching(a, b) {
                    taken[m] = true;
                    members.push(m);
                }
            }
            k += 1;
        }
        members.sort_unstable();
        out.push(members.iter().map(|&m| among[m]).collect());
    }
    out
}

/// The young outgrowths of a plant, buds or not: groups of touching cells younger than `YOUNG`
/// (youth above it)
/// above the soil, apart from the group that holds the highest cell (the shoot tip). Each is read
/// as its cells; the biggest first.
pub fn outgrowths(c: &Cells, p: &Params) -> Vec<Vec<usize>> {
    let above = |i: usize| c.pr[i][1] > p.surface;
    let top = (0..c.count)
        .filter(|&i| above(i))
        .max_by(|&a, &b| c.pr[a][1].total_cmp(&c.pr[b][1]));
    let young: Vec<usize> = (0..c.count)
        .filter(|&i| above(i) && c.youth[i] > crate::params::YOUNG)
        .collect();
    let mut out: Vec<Vec<usize>> = touching_groups(c, p, &young)
        .into_iter()
        .filter(|g| top.is_none_or(|t| !g.contains(&t)))
        .collect();
    out.sort_by_key(|a| std::cmp::Reverse(a.len()));
    out
}

/// The auxin patches of the sheet made of the cells `keep` retains: groups of neighbouring cells
/// that each hold more than `PEAK_OVER_SKIN` times the mean of the sheet, the biggest first. Each
/// is read as a `Spot`: its richest cell, its centre (the mean of its cells weighted by their
/// auxin), that cell over the mean, and how many cells it holds. Unlike `spots`, a broad patch with
/// several maxima counts once.
pub fn patches(c: &Cells, p: &Params, keep: impl Fn(usize) -> bool) -> (f32, Vec<Spot>) {
    let sheet: Vec<usize> = (0..c.count).filter(|&i| keep(i)).collect();
    let auxin = |i: usize| {
        let r = c.pr[i][3];
        c.h[i][crate::cells::AUXIN] / (r * r * r)
    };
    let mean = sheet.iter().map(|&i| auxin(i)).sum::<f32>() / sheet.len().max(1) as f32;
    let rich: Vec<usize> = sheet
        .iter()
        .copied()
        .filter(|&i| auxin(i) > PEAK_OVER_SKIN * mean)
        .collect();
    let mut out = Vec::new();
    for cells in touching_groups(c, p, &rich) {
        let total: f32 = cells.iter().map(|&i| auxin(i)).sum();
        let richest = cells
            .iter()
            .copied()
            .max_by(|&a, &b| auxin(a).total_cmp(&auxin(b)))
            .unwrap_or(cells[0]);
        out.push(Spot {
            cell: richest,
            at: [0, 1, 2].map(|d| cells.iter().map(|&i| c.pr[i][d] * auxin(i)).sum::<f32>() / total),
            over_mean: auxin(richest) / mean.max(1e-12),
            size: cells.len(),
        });
    }
    out.sort_by(|a, b| b.size.cmp(&a.size).then(b.over_mean.total_cmp(&a.over_mean)));
    (mean, out)
}

/// How evenly spots lie: the mean distance from each spot to its nearest other one, and the spread
/// of those distances over their mean (0: a perfect lattice). None under two spots.
pub fn spacing(spots: &[Spot]) -> Option<(f32, f32)> {
    if spots.len() < 2 {
        return None;
    }
    let nearest: Vec<f32> = spots
        .iter()
        .enumerate()
        .map(|(n, a)| {
            spots
                .iter()
                .enumerate()
                .filter(|&(m, _)| m != n)
                .map(|(_, b)| (0..3).map(|k| (a.at[k] - b.at[k]).powi(2)).sum::<f32>().sqrt())
                .fold(f32::INFINITY, f32::min)
        })
        .collect();
    let mean = nearest.iter().sum::<f32>() / nearest.len() as f32;
    let var = nearest.iter().map(|d| (d - mean).powi(2)).sum::<f32>() / nearest.len() as f32;
    Some((mean, var.sqrt() / mean.max(1e-12)))
}

/// Share of the spots of `before` that still have a spot of `after` within `within` of where they
/// were: 1, every spot held; 0, all moved or vanished. 1 when `before` has none.
pub fn held(before: &[Spot], after: &[Spot], within: f32) -> f32 {
    if before.is_empty() {
        return 1.0;
    }
    let kept = before
        .iter()
        .filter(|a| {
            after
                .iter()
                .any(|b| (0..3).map(|k| (a.at[k] - b.at[k]).powi(2)).sum::<f32>() < within * within)
        })
        .count();
    kept as f32 / before.len() as f32
}

/// How the neighbours of a cell press on it or pull on it, along and across a direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stress {
    /// Along the direction: above zero the cell is squeezed that way, below it is stretched.
    pub along: f32,
    /// Across it (mean of the two other directions).
    pub across: f32,
    /// How much the cell is skin (`rules::skin`).
    pub skin: f32,
}

/// The contact forces on cell `i`, read along the unit vector `axis` and across it: each
/// neighbour adds its push (overlap) or its pull (gap, adhesion), as the move it gives the cell
/// in one step, along the line that joins them (what the cell itself reads, `Gathered::press`). In a real organ the walls of a cell line up with
/// the direction it is stretched in, and the cell grows across it (Hamant et al. 2008).
pub fn stress(c: &Cells, p: &Params, i: usize, axis: [f32; 3]) -> Stress {
    let g = gathered(c, p, i);
    let along = crate::rules::pressed_along(&g.press, &axis);
    Stress {
        along,
        across: 0.5 * (g.press[0] + g.press[1] + g.press[2] - along),
        skin: crate::rules::skin(&g),
    }
}

/// The cells around a point: how many, how young, how rich in auxin.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Patch {
    pub cells: usize,
    /// Mean youth, and mean auxin concentration.
    pub youth: f32,
    pub auxin: f32,
}

/// The cells whose centre lies within `reach` of `at`. Around an auxin peak of the skin it tells
/// whether the peak is a lone cell on mature tissue or sits in a patch of young cells that hold
/// auxin: only the second can grow out into an organ.
pub fn patch(c: &Cells, at: [f32; 3], reach: f32) -> Patch {
    let mut out = Patch::default();
    for i in 0..c.count {
        let q = c.pr[i];
        let d2: f32 = (0..3).map(|k| (q[k] - at[k]).powi(2)).sum();
        if d2 <= reach * reach {
            out.cells += 1;
            out.youth += c.youth[i];
            out.auxin += c.h[i][crate::cells::AUXIN] / (q[3] * q[3] * q[3]);
        }
    }
    let n = out.cells.max(1) as f32;
    out.youth /= n;
    out.auxin /= n;
    out
}

/// The lit cells at one distance from a point (the centre of a focus, usually).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ring {
    pub cells: usize,
    /// Share of them that are young.
    pub young: f32,
    /// Mean concentrations.
    pub auxin: f32,
    pub cytokinin: f32,
    pub restraint: f32,
    pub relay: f32,
}

/// The lit cells around `centre`, in `rings` rings one dividing radius wide. Only the cells that
/// received at least half of the full light count: the skin of the tissue, where a tip lives.
pub fn profile(c: &Cells, centre: [f32; 3], rings: usize) -> Vec<Ring> {
    let mut out = vec![Ring::default(); rings];
    for i in (0..c.count).filter(|&i| c.pin[i][3] >= 0.5) {
        let q = c.pr[i];
        let d2: f32 = (0..3).map(|k| (q[k] - centre[k]).powi(2)).sum();
        let Some(ring) = out.get_mut(d2.sqrt() as usize) else {
            continue;
        };
        let volume = q[3] * q[3] * q[3];
        ring.cells += 1;
        ring.young += f32::from(u8::from(c.youth[i] > crate::params::YOUNG));
        ring.auxin += c.h[i][0] / volume;
        ring.cytokinin += c.h[i][1] / volume;
        ring.restraint += c.h[i][2] / volume;
        ring.relay += c.h[i][3] / volume;
    }
    for ring in &mut out {
        let n = ring.cells.max(1) as f32;
        ring.young /= n;
        ring.auxin /= n;
        ring.cytokinin /= n;
        ring.restraint /= n;
        ring.relay /= n;
    }
    out
}

/// The cells of one layer of a cut through the tissue: means over them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Layer {
    pub cells: usize,
    pub youth: f32,
    /// Light received at the last step.
    pub light: f32,
    /// How much they belong to the skin (`rules::skin`).
    pub skin: f32,
    /// Concentrations.
    pub auxin: f32,
    pub cytokinin: f32,
    pub restraint: f32,
    pub relay: f32,
    /// Share of the fullest relay making they are at: where the relay is made, as opposed to
    /// where it is found.
    pub making: f32,
}

/// Means over the cells that `layer_of` places in one of `layers` layers.
fn cut(c: &Cells, p: &Params, layers: usize, layer_of: impl Fn(&[f32; 4]) -> Option<usize>) -> Vec<Layer> {
    let mut out = vec![Layer::default(); layers];
    for i in 0..c.count {
        let q = c.pr[i];
        let Some(layer) = layer_of(&q).and_then(|k| out.get_mut(k)) else {
            continue;
        };
        let volume = q[3] * q[3] * q[3];
        let [auxin, cytokinin, restraint, relay] = c.h[i].map(|h| h / volume);
        layer.cells += 1;
        layer.youth += c.youth[i];
        layer.light += c.pin[i][3];
        layer.skin += crate::rules::skin(&gathered(c, p, i));
        layer.auxin += auxin;
        layer.cytokinin += cytokinin;
        layer.restraint += restraint;
        layer.relay += relay;
        layer.making += crate::rules::ck_call(p, auxin, cytokinin, relay) * crate::rules::heard(p, restraint);
    }
    for layer in &mut out {
        let n = layer.cells.max(1) as f32;
        for sum in [
            &mut layer.youth,
            &mut layer.light,
            &mut layer.skin,
            &mut layer.auxin,
            &mut layer.cytokinin,
            &mut layer.restraint,
            &mut layer.relay,
            &mut layer.making,
        ] {
            *sum /= n;
        }
    }
    out
}

/// The tissue straight under `top`, layer by layer going down (along gravity), one dividing
/// radius per layer: the cells within `reach` of the vertical line through `top`.
pub fn under(c: &Cells, p: &Params, top: [f32; 3], reach: f32, layers: usize) -> Vec<Layer> {
    cut(c, p, layers, |q| {
        let d = [q[0] - top[0], q[1] - top[1], q[2] - top[2]];
        let depth: f32 = (0..3).map(|k| d[k] * p.gravity[k]).sum();
        let aside2: f32 = (0..3).map(|k| (d[k] - depth * p.gravity[k]).powi(2)).sum();
        (depth >= 0.0 && aside2 <= reach * reach).then_some((depth / p.r_div) as usize)
    })
}

/// The tissue across the plant at `depth` under `top`, from its own axis outward, one dividing
/// radius per layer: the cells of a slab `thick` thick, sorted by their distance to the centre of
/// the slab. The outermost filled layer is the skin of the flank.
pub fn across(c: &Cells, p: &Params, top: [f32; 3], depth: f32, thick: f32, layers: usize) -> Vec<Layer> {
    let below = |q: &[f32; 4]| -> f32 { (0..3).map(|k| (q[k] - top[k]) * p.gravity[k]).sum() };
    let in_slab = |q: &[f32; 4]| (below(q) - depth).abs() <= 0.5 * thick;
    let slab: Vec<&[f32; 4]> = c.alive().iter().filter(|q| in_slab(q)).collect();
    let n = slab.len().max(1) as f32;
    let centre = [0, 1, 2].map(|k| slab.iter().map(|q| q[k]).sum::<f32>() / n);
    cut(c, p, layers, |q| {
        let d = [q[0] - centre[0], q[1] - centre[1], q[2] - centre[2]];
        let along: f32 = (0..3).map(|k| d[k] * p.gravity[k]).sum();
        let aside2: f32 = (0..3).map(|k| (d[k] - along * p.gravity[k]).powi(2)).sum();
        in_slab(q).then_some((aside2.sqrt() / p.r_div) as usize)
    })
}

/// One layer of an organ cut across: how young its cells are, how much auxin they hold, and
/// which way their auxin pumps point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flow {
    pub cells: usize,
    pub youth: f32,
    /// Concentration.
    pub auxin: f32,
    /// Pumps against gravity: 1 straight up, -1 straight down.
    pub up: f32,
    /// Pumps away from the axis of the organ: -1 straight toward it.
    pub out: f32,
}

/// The pumps across an organ, `above` its lower end `tip` (against gravity), from its axis
/// outward, one dividing radius per layer: the cells of a slab `thick` thick. A reverse fountain
/// (Grieneisen et al. 2007) shows as pumps pointing down at the axis and up in the outer layers.
pub fn pumps_across(
    c: &Cells,
    p: &Params,
    tip: [f32; 3],
    above: f32,
    thick: f32,
    layers: usize,
) -> Vec<Flow> {
    let height = |q: &[f32; 4]| -> f32 { -(0..3).map(|k| (q[k] - tip[k]) * p.gravity[k]).sum::<f32>() };
    let slab: Vec<usize> = (0..c.count)
        .filter(|&i| (height(&c.pr[i]) - above).abs() <= 0.5 * thick)
        .collect();
    let n = slab.len().max(1) as f32;
    let centre = [0, 1, 2].map(|k| slab.iter().map(|&i| c.pr[i][k]).sum::<f32>() / n);
    let mut out = vec![Flow::default(); layers];
    for &i in &slab {
        let q = &c.pr[i];
        let d = [q[0] - centre[0], q[1] - centre[1], q[2] - centre[2]];
        let along: f32 = (0..3).map(|k| d[k] * p.gravity[k]).sum();
        let aside = [0, 1, 2].map(|k| d[k] - along * p.gravity[k]);
        let far = aside.iter().map(|a| a * a).sum::<f32>().sqrt();
        let Some(layer) = out.get_mut((far / p.r_div) as usize) else {
            continue;
        };
        let pin = &c.pin[i];
        layer.cells += 1;
        layer.youth += c.youth[i];
        layer.auxin += c.h[i][crate::cells::AUXIN] / (q[3] * q[3] * q[3]);
        layer.up -= (0..3).map(|k| pin[k] * p.gravity[k]).sum::<f32>();
        layer.out += (0..3).map(|k| pin[k] * aside[k]).sum::<f32>() / far.max(1e-6);
    }
    for layer in &mut out {
        let n = layer.cells.max(1) as f32;
        layer.youth /= n;
        layer.auxin /= n;
        layer.up /= n;
        layer.out /= n;
    }
    out
}

/// The auxin budget of one band of an organ over one step, as amounts: what it holds, makes and
/// loses, and what crosses its upper boundary each way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Band {
    pub cells: usize,
    /// Auxin held, and the volume holding it.
    pub held: f32,
    pub volume: f32,
    /// Made, lost by plain decay, broken down by what auxin switches on.
    pub made: f32,
    pub decayed: f32,
    pub burnt: f32,
    /// Across the upper boundary of the band: pumped down into it, pumped back up out of it, and
    /// what diffusion carries up out of it on balance.
    pub pumped_down: f32,
    pub pumped_up: f32,
    pub diffused_up: f32,
    /// How polarised its pumps are (mean length of the polarity, 1: all on one side of the cell)
    /// and how far they point down on average (1: all straight along gravity).
    pub polarised: f32,
    pub pumps_down: f32,
}

/// The auxin budget of an organ in bands `thick` thick, counted from its lower end `tip` going up
/// (against gravity): band 0 holds the tip. Cells higher than the last band are left out of the
/// bands but still exchange with them. Whatever enters a band and neither leaves nor is lost
/// there piles up in it: the budget tells whether a tip is fed, leaks or burns what it gets.
pub fn budget(c: &Cells, p: &Params, tip: [f32; 3], thick: f32, bands: usize) -> Vec<Band> {
    let band_of = |q: &[f32; 4]| -> usize {
        let height = -(0..3).map(|k| (q[k] - tip[k]) * p.gravity[k]).sum::<f32>();
        ((height / thick).max(0.0) as usize).min(bands)
    };
    let place: Vec<usize> = c.alive().iter().map(band_of).collect();
    let open = crate::canopy::open_sky(c, p);
    // One more band than asked, for the cells above: it is dropped at the end.
    let mut out = vec![Band::default(); bands + 1];
    for i in (0..c.count).filter(|&i| place[i] < bands) {
        let me = c.get(i);
        let volume = me.pr[3] * me.pr[3] * me.pr[3];
        for j in (0..c.count).filter(|&j| j != i) {
            let other = c.get(j);
            let mut g = crate::rules::Gathered::default();
            crate::rules::interact(&me, &other, p, &mut g);
            if g.neighbours == 0.0 {
                continue;
            }
            // Each pair is read once, from its lower cell: what that cell sends up and receives.
            if place[j] <= place[i] {
                continue;
            }
            let sent = p.polar * me.h[0] * g.facing / crate::rules::shared(&me, p);
            let received = p.polar * g.pumped + sent;
            for band in &mut out[place[i]..place[j]] {
                band.pumped_up += sent;
                band.pumped_down += received;
                band.diffused_up -= p.diffusion * g.spread[0];
            }
        }
        let lit = crate::soil::light(p, &me.pr) * open[i];
        let [made, decayed, burnt] = crate::rules::turnover(&me, lit, p);
        let band = &mut out[place[i]];
        band.cells += 1;
        band.held += me.h[0];
        band.volume += volume;
        band.made += made;
        band.decayed += decayed;
        band.burnt += burnt;
        band.polarised += me.pin[..3].iter().map(|q| q * q).sum::<f32>().sqrt();
        band.pumps_down += (0..3).map(|k| me.pin[k] * p.gravity[k]).sum::<f32>();
    }
    out.truncate(bands);
    for band in &mut out {
        let n = band.cells.max(1) as f32;
        band.polarised /= n;
        band.pumps_down /= n;
    }
    out
}

/// Where an organ ends, and which way its end heads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heading {
    /// The cell richest in auxin: the end of a root is its auxin peak.
    pub tip: [f32; 3],
    /// Unit vector along which the end of the organ points.
    pub toward: [f32; 3],
}

/// The end of the organ made of the cells `keep` retains: its tip is the cell that holds the
/// highest dose of auxin, and it heads from the middle of the cells lying between `reach` and
/// twice `reach` from that tip toward the middle of those within `reach`. `None` when either
/// group is empty. A root that senses gravity ends heading down, however it started.
pub fn heading(c: &Cells, keep: impl Fn(&[f32; 4]) -> bool, reach: f32) -> Option<Heading> {
    let dose = |i: usize| c.h[i][crate::cells::AUXIN] / c.pr[i][3].powi(3);
    let kept: Vec<usize> = (0..c.count).filter(|&i| keep(&c.pr[i])).collect();
    let tip = *kept.iter().max_by(|&&a, &&b| dose(a).total_cmp(&dose(b)))?;
    let tip = [c.pr[tip][0], c.pr[tip][1], c.pr[tip][2]];
    // Middle of the kept cells whose distance to the tip lies in a range.
    let middle = |from: f32, to: f32| {
        let (mut sum, mut n) = ([0.0_f32; 3], 0.0_f32);
        for &i in &kept {
            let d2: f32 = (0..3).map(|k| (c.pr[i][k] - tip[k]).powi(2)).sum();
            if d2 >= from * from && d2 < to * to {
                for (s, q) in sum.iter_mut().zip(&c.pr[i]) {
                    *s += q;
                }
                n += 1.0;
            }
        }
        (n > 0.0).then(|| sum.map(|s| s / n))
    };
    let (near, far) = (middle(0.0, reach)?, middle(reach, 2.0 * reach)?);
    let v = [0, 1, 2].map(|k| near[k] - far[k]);
    let len = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-12);
    Some(Heading {
        tip,
        toward: v.map(|x| x / len),
    })
}

/// Share of the pairs of neighbours of `before` that are still neighbours in `after`, among the
/// cells that `keep` retains in both (a cell keeps its index for life). The cells of a plant are
/// glued by their walls and never change neighbours: 1. Cells that slide past each other like a
/// liquid lose them.
pub fn kept_neighbours(
    before: &Cells,
    after: &Cells,
    p: &Params,
    keep: impl Fn(&Cells, usize) -> bool,
) -> f32 {
    let touching = |c: &Cells, i: usize, j: usize| {
        let mut g = crate::rules::Gathered::default();
        crate::rules::interact(&c.get(i), &c.get(j), p, &mut g);
        g.neighbours > 0.0
    };
    let kept: Vec<usize> = (0..before.count.min(after.count))
        .filter(|&i| keep(before, i) && keep(after, i))
        .collect();
    let (mut pairs, mut still) = (0usize, 0usize);
    for (a, &i) in kept.iter().enumerate() {
        for &j in &kept[a + 1..] {
            if touching(before, i, j) {
                pairs += 1;
                still += usize::from(touching(after, i, j));
            }
        }
    }
    still as f32 / pairs.max(1) as f32
}

/// Total hormone, all kinds together.
pub fn mass(c: &Cells) -> f64 {
    c.hormone().iter().flatten().map(|&h| f64::from(h)).sum()
}

/// Total cell volume, up to the constant 4/3 pi.
pub fn volume(c: &Cells) -> f64 {
    c.alive().iter().map(|q| f64::from(q[3]).powi(3)).sum()
}

fn mean_radius(c: &Cells) -> f64 {
    c.alive().iter().map(|q| f64::from(q[3])).sum::<f64>() / c.count.max(1) as f64
}

/// Radius of gyration of the tissue: a shape measure that does not depend on which cell is where.
pub fn gyration(c: &Cells) -> f64 {
    let n = c.count.max(1) as f64;
    let centre = [0, 1, 2].map(|k| c.alive().iter().map(|q| f64::from(q[k])).sum::<f64>() / n);
    let sum: f64 = c
        .alive()
        .iter()
        .map(|q| (0..3).map(|k| (f64::from(q[k]) - centre[k]).powi(2)).sum::<f64>())
        .sum();
    (sum / n).sqrt()
}

/// Largest overlap between two cells, as a fraction of the smaller radius.
pub fn worst_overlap(c: &Cells) -> f64 {
    let mut worst = 0.0f64;
    for (i, a) in c.alive().iter().enumerate() {
        for b in &c.alive()[i + 1..] {
            let d2: f32 = (0..3).map(|k| (a[k] - b[k]).powi(2)).sum();
            let overlap = (a[3] + b[3] - d2.sqrt()) / a[3].min(b[3]);
            worst = worst.max(f64::from(overlap));
        }
    }
    worst
}

/// How far an engine ends from the judge after the same run.
#[derive(Clone, Copy, Debug)]
pub struct Gap {
    /// Cell counts: (engine, judge).
    pub counts: (usize, usize),
    /// Largest cell-to-cell position gap, in mean radii. Only meaningful on a short horizon:
    /// a dividing tissue amplifies rounding differences exponentially.
    pub position: f64,
    /// Relative gap of the radius of gyration (shape), valid on any horizon.
    pub shape: f64,
    /// Relative gap of the total hormone.
    pub mass: f64,
    /// Largest cell-to-cell gap in how far a cell is skin (short horizon only).
    pub skin: f64,
    /// Largest cell-to-cell gap between growth directions, as one minus their cosine (short
    /// horizon only).
    pub direction: f64,
    /// Largest cell-to-cell gap in any entry of the stress a cell feels (short horizon only).
    pub felt: f64,
    /// Largest cell-to-cell gap in how far a cell has switched on a new organ (short horizon
    /// only).
    pub bud: f64,
    /// Largest cell-to-cell gap in any entry of the pump polarity or of the cell's own axis
    /// (short horizon only).
    pub pin: f64,
    /// Largest cell-to-cell gap in youth (short horizon only).
    pub youth: f64,
    /// Largest cell-to-cell gap in meristem identity (short horizon only).
    pub meristem: f64,
    /// Largest cell-to-cell gap in any entry of the sap, relative to the largest amount the judge
    /// holds in that entry (short horizon only).
    pub sap: f64,
    /// Largest cell-to-cell gap in the repressor of the skin, relative to the largest amount the
    /// judge holds (short horizon only).
    pub repressor: f64,
    /// Largest cell-to-cell gap in the stiffness of the wall (short horizon only).
    pub wall: f64,
    /// Largest cell-to-cell gap in any hormone, relative to the largest amount the judge holds of
    /// that hormone (short horizon only).
    pub hormone: f64,
    /// How many cells carry another lineage tag than on the judge (short horizon only).
    pub origin: usize,
}

/// Same run (with divisions) on the judge and on `engine`, both started from `start`.
pub fn gap_to_judge(
    engine: &mut dyn Engine,
    p: &Params,
    start: &Cells,
    steps: u32,
) -> Result<Gap, EngineError> {
    let mut judge = Reference::new(p, start);
    run(&mut judge, steps, Some(p.divide_every));
    let want = judge.snapshot()?;
    run(engine, steps, Some(p.divide_every));
    let got = engine.snapshot()?;
    let mut position = 0.0f64;
    for (a, b) in want.alive().iter().zip(got.alive()) {
        let d2: f64 = (0..3).map(|k| f64::from(a[k] - b[k]).powi(2)).sum();
        position = position.max(d2.sqrt());
    }
    let both = want.count.min(got.count);
    let skin = (0..both)
        .map(|i| f64::from((want.skin[i] - got.skin[i]).abs()))
        .fold(0.0, f64::max);
    let direction = (0..both)
        .map(|i| {
            let (a, b) = (
                crate::shape::dir(&want.shape[i]),
                crate::shape::dir(&got.shape[i]),
            );
            1.0 - (0..3).map(|k| f64::from(a[k]) * f64::from(b[k])).sum::<f64>()
        })
        .fold(0.0, f64::max);
    let felt = (0..both)
        .flat_map(|i| (0..6).map(move |k| (i, k)))
        .map(|(i, k)| f64::from((want.felt[i][k] - got.felt[i][k]).abs()))
        .fold(0.0, f64::max);
    let bud = (0..both)
        .map(|i| f64::from((want.bud[i] - got.bud[i]).abs()))
        .fold(0.0, f64::max);
    let pin = (0..both)
        .flat_map(|i| (0..3).map(move |k| (i, k)))
        .map(|(i, k)| {
            let pumps = (want.pin[i][k] - got.pin[i][k]).abs();
            f64::from(pumps.max((want.axis[i][k] - got.axis[i][k]).abs()))
        })
        .fold(0.0, f64::max);
    let youth = (0..both)
        .map(|i| f64::from((want.youth[i] - got.youth[i]).abs()))
        .fold(0.0, f64::max);
    let wall = (0..both)
        .map(|i| f64::from((want.wall[i] - got.wall[i]).abs()))
        .fold(0.0, f64::max);
    let meristem = (0..both)
        .map(|i| f64::from((want.meristem[i] - got.meristem[i]).abs()))
        .fold(0.0, f64::max);
    let sap = (0..4)
        .map(|k| {
            let top = (0..both)
                .map(|i| f64::from(want.sap[i][k].abs()))
                .fold(0.0, f64::max);
            (0..both)
                .map(|i| f64::from((want.sap[i][k] - got.sap[i][k]).abs()))
                .fold(0.0, f64::max)
                / top.max(f64::MIN_POSITIVE)
        })
        .fold(0.0, f64::max);
    let repressor = {
        let top = (0..both)
            .map(|i| f64::from(want.repressor[i].abs()))
            .fold(0.0, f64::max);
        (0..both)
            .map(|i| f64::from((want.repressor[i] - got.repressor[i]).abs()))
            .fold(0.0, f64::max)
            / top.max(f64::MIN_POSITIVE)
    };
    let hormone = (0..4)
        .map(|k| {
            let top = (0..both)
                .map(|i| f64::from(want.h[i][k].abs()))
                .fold(0.0, f64::max);
            (0..both)
                .map(|i| f64::from((want.h[i][k] - got.h[i][k]).abs()))
                .fold(0.0, f64::max)
                / top.max(f64::MIN_POSITIVE)
        })
        .fold(0.0, f64::max);
    let origin = (0..both).filter(|&i| want.origin[i] != got.origin[i]).count();
    Ok(Gap {
        origin,
        pin,
        youth,
        meristem,
        sap,
        repressor,
        wall,
        hormone,
        skin,
        direction,
        felt,
        bud,
        counts: (got.count, want.count),
        position: position / mean_radius(&want),
        shape: ((gyration(&want) - gyration(&got)) / gyration(&want)).abs(),
        mass: ((mass(&want) - mass(&got)) / mass(&want)).abs(),
    })
}

/// Relative hormone drift over `steps` steps without division. With no production and no decay,
/// diffusion alone must conserve the hormone.
pub fn mass_drift(engine: &mut dyn Engine, steps: u32) -> Result<f64, EngineError> {
    let before = mass(&engine.snapshot()?);
    run(engine, steps, None);
    Ok(((mass(&engine.snapshot()?) - before) / before).abs())
}

/// What one division round changes.
#[derive(Clone, Copy, Debug)]
pub struct Division {
    pub cells_before: usize,
    pub cells_after: usize,
    /// Relative volume gap across the round.
    pub volume: f64,
    /// Relative hormone gap across the round.
    pub mass: f64,
}

/// Grows the cells for `steps` steps, then measures the division rounds up to the first cut.
pub fn division(engine: &mut dyn Engine, steps: u32) -> Result<Division, EngineError> {
    run(engine, steps, None);
    let before = engine.snapshot()?;
    // A cell engages, then its plate crosses it: division rounds, with no step between them, until
    // the first cut (or 1000 rounds).
    let mut after = before.clone();
    for _ in 0..1000 {
        engine.divide();
        after = engine.snapshot()?;
        if after.count != before.count {
            break;
        }
    }
    Ok(Division {
        cells_before: before.count,
        cells_after: after.count,
        volume: ((volume(&after) - volume(&before)) / volume(&before)).abs(),
        mass: ((mass(&after) - mass(&before)) / mass(&before)).abs(),
    })
}

/// How a tissue lies along a direction (a unit vector, usually gravity).
#[derive(Clone, Copy, Debug)]
pub struct Lie {
    /// Spread of the cells along the direction divided by their spread across it:
    /// 1 for a ball, more for a column.
    pub elongation: f64,
    /// Mean auxin concentration of the tenth of the cells furthest along the direction...
    pub front: f64,
    /// ...and of the tenth furthest against it.
    pub back: f64,
    /// Same two means for cytokinin: (front, back).
    pub cytokinin: (f64, f64),
    /// Mean of |long axis . direction| over the cells: 0.5 for random axes, 1 if all line up.
    /// Round cells (length below 1.05 times the width) count as random.
    pub alignment: f64,
    /// Mean length over width of the cells (1 for spheres).
    pub stretch: f64,
    /// Furthest reach of the tissue along the direction and against it, from the origin
    /// (where a seed starts).
    pub reach: (f64, f64),
}

/// Length over width of a cell.
pub fn length_over_width(s: &crate::shape::Shape) -> f64 {
    let (low, high) = crate::shape::eigen_extremes(s);
    (f64::from(high) / f64::from(low).max(1e-12)).sqrt()
}

/// Unit long axis of a cell, or `None` for a round cell.
pub fn long_axis(s: &crate::shape::Shape) -> Option<[f64; 3]> {
    if length_over_width(s) < 1.05 {
        return None;
    }
    let low = f64::from(crate::shape::eigen_extremes(s).0);
    let m = [
        [f64::from(s[0]) - low, f64::from(s[3]), f64::from(s[4])],
        [f64::from(s[3]), f64::from(s[1]) - low, f64::from(s[5])],
        [f64::from(s[4]), f64::from(s[5]), f64::from(s[2]) - low],
    ];
    // The eigenvector is orthogonal to every row of N - low I: take the best cross product.
    let cross = |a: &[f64; 3], b: &[f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let v = [cross(&m[0], &m[1]), cross(&m[0], &m[2]), cross(&m[1], &m[2])]
        .into_iter()
        .max_by(|a, b| {
            a.iter()
                .map(|x| x * x)
                .sum::<f64>()
                .total_cmp(&b.iter().map(|x| x * x).sum::<f64>())
        })?;
    let len = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    (len > 0.0).then(|| v.map(|x| x / len))
}

/// Measures the shape and the hormone of the tissue along `axis`. Needs at least ten cells.
pub fn lie(c: &Cells, axis: [f32; 3]) -> Lie {
    let n = c.count.max(1) as f64;
    let axis = axis.map(f64::from);
    let centre = [0, 1, 2].map(|k| c.alive().iter().map(|q| f64::from(q[k])).sum::<f64>() / n);
    let (mut along2, mut all2) = (0.0f64, 0.0f64);
    let mut heights: Vec<(f64, f64, f64)> = Vec::with_capacity(c.count);
    for (q, h) in c.alive().iter().zip(c.hormone()) {
        let d = [0, 1, 2].map(|k| f64::from(q[k]) - centre[k]);
        let a = d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2];
        along2 += a * a;
        all2 += d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let from_origin = (0..3).map(|k| f64::from(q[k]) * axis[k]).sum::<f64>();
        let volume = f64::from(q[3]).powi(3);
        heights.push((from_origin, f64::from(h[0]) / volume, f64::from(h[1]) / volume));
    }
    heights.sort_by(|a, b| a.0.total_cmp(&b.0));
    let tenth = (c.count / 10).max(1).min(heights.len());
    let mean = |part: &[(f64, f64, f64)], ck: bool| {
        part.iter().map(|v| if ck { v.2 } else { v.1 }).sum::<f64>() / part.len().max(1) as f64
    };
    let (front, back) = (&heights[heights.len() - tenth..], &heights[..tenth]);
    Lie {
        elongation: (along2 / ((all2 - along2) / 2.0).max(1e-12)).sqrt(),
        front: mean(front, false),
        back: mean(back, false),
        cytokinin: (mean(front, true), mean(back, true)),
        alignment: c
            .shapes()
            .iter()
            .map(|s| match long_axis(s) {
                Some(l) => (0..3).map(|k| l[k] * axis[k]).sum::<f64>().abs(),
                None => 0.5,
            })
            .sum::<f64>()
            / n,
        stretch: c.shapes().iter().map(length_over_width).sum::<f64>() / n,
        reach: (
            heights.last().map_or(0.0, |v| v.0),
            -heights.first().map_or(0.0, |v| v.0),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn judge(p: &Params, n: usize, capacity: usize) -> Reference {
        Reference::new(p, &lattice(n, capacity, p))
    }

    /// Patches of the surface bench (docs/Banc de surface.md) at two readings, 3000 steps apart,
    /// on a dome of radius 12 over a cylinder 8 high, the lower edge left out.
    fn bench_patches(p: &Params) -> Result<(Vec<Spot>, Vec<Spot>), EngineError> {
        let (big, tall) = (12.0, 8.0);
        let centre = p.surface + 40.0 + tall;
        let mut sim = Reference::new(p, &skin_dome(p, SHEET_GAP, 1.0, big, tall, centre));
        let mut read = || -> Result<Vec<Spot>, EngineError> {
            for _ in 0..3000 {
                sim.step();
            }
            let now = sim.snapshot()?;
            Ok(patches(&now, p, |i| now.pr[i][1] > centre - tall + EDGE).1)
        };
        Ok((read()?, read()?))
    }

    // Step 1 of the surface bench: on a still skin, pumps that follow their richest neighbour
    // steeply hold auxin in patches of several cells, evenly apart, that stay where they are.
    // Measured 2026-12-09, four seeds: 7 to 9 patches of 9 to 13 cells, spacing spread 0.10 to
    // 0.20, 80 to 100 % held; the reference rules make patches that wander (45 to 71 % held).
    #[test]
    #[ignore = "long: surface bench, run by the full check"]
    fn steep_pumps_hold_even_patches_of_auxin_on_a_still_skin() -> Result<(), EngineError> {
        let p = frozen_skin(Params {
            pin_steep: 10.0,
            ..Params::default()
        });
        let (before, after) = bench_patches(&p)?;
        for found in [&before, &after] {
            let size = found.iter().map(|s| s.size).sum::<usize>() as f32 / found.len().max(1) as f32;
            let (_, spread) = spacing(found).unwrap_or((0.0, 1.0));
            assert!(found.len() >= 3 && size >= 3.0 && spread <= 0.3, "{found:?}");
        }
        let kept = held(&before, &after, 1.5);
        assert!(kept >= 0.8, "{kept}");
        // The control: the reference rules, the same skin.
        let (before, after) = bench_patches(&frozen_skin(Params::default()))?;
        let wander = held(&before, &after, 1.5);
        assert!(wander < 0.8, "{wander}");
        Ok(())
    }

    #[test]
    fn outgrowths_are_the_young_groups_apart_from_the_tip() {
        let p = Params::default();
        let h = p.surface + 30.0;
        // A column of five cells 1.9 apart, the top two young (the tip); a young pair beside the
        // middle, touching each other but not the column; one young cell under the soil; one
        // young cell alone, high up the side.
        let at: [([f32; 3], f32); 10] = [
            ([0.0, h, 0.0], 0.0),
            ([0.0, h + 1.9, 0.0], 0.0),
            ([0.0, h + 3.8, 0.0], 0.0),
            ([0.0, h + 5.7, 0.0], 1.0),
            ([0.0, h + 7.6, 0.0], 1.0),
            ([6.0, h + 1.9, 0.0], 1.0),
            ([7.9, h + 1.9, 0.0], 1.0),
            ([0.0, p.surface - 5.0, 0.0], 1.0),
            ([-6.0, h + 5.7, 0.0], 1.0),
            ([0.0, h - 1.9, 0.0], 0.0),
        ];
        let mut cells = Cells::empty(at.len());
        cells.count = at.len();
        for (i, (x, youth)) in at.iter().enumerate() {
            cells.pr[i] = [x[0], x[1], x[2], 1.0];
            cells.youth[i] = *youth;
        }
        assert_eq!(outgrowths(&cells, &p), vec![vec![5, 6], vec![8]]);
        // Mature, the pair is no outgrowth.
        cells.youth[5] = 0.4;
        cells.youth[6] = 0.4;
        assert_eq!(outgrowths(&cells, &p), vec![vec![8]]);
    }

    #[test]
    fn skin_ties_count_the_skin_neighbours_of_each_skin_cell() {
        let p = Params::default();
        // A sheet of three by three cells 1.9 apart, said to be skin, over a cell under its middle
        // that is not.
        let mut cells = Cells::empty(10);
        cells.count = 10;
        let h = p.surface + 30.0;
        for n in 0..9 {
            let (x, z) = ((n % 3) as f32 - 1.0, (n / 3) as f32 - 1.0);
            cells.pr[n] = [1.9 * x, h, 1.9 * z, 1.0];
        }
        cells.pr[9] = [0.0, h - 1.9, 0.0, 1.0];
        let sheet = |i: usize| i < 9;
        let ties = skin_ties(&cells, &p, |_| true, sheet);
        let of = |i: usize| ties.iter().find(|t| t.0 == i).map(|t| t.1);
        // A corner touches two skin cells (the diagonal is out of reach); the middle one touches
        // four, the cell under it not counted; the cell under is no skin, so not listed.
        assert_eq!((of(0), of(4), of(9)), (Some(2), Some(4), None), "{ties:?}");
        // Keeping only the left column lists three cells, their ties read in the whole tissue.
        let left = skin_ties(&cells, &p, |q| q[0] < -1.0, sheet);
        assert_eq!(left.iter().map(|t| t.1).collect::<Vec<_>>(), [2, 3, 2]);
        // On a plant, skin is read from where the neighbours lie: the lone cell under the sheet
        // has its only neighbour on one side.
        assert!(reads_as_skin(&cells, &p, 9) && !reads_as_skin(&cells, &p, 4));
        // Its walls: the middle of the sheet has neighbours on all sides but one (the cell
        // under it), the corner on one side; the lone cell under has one neighbour.
        let (corner, middle, under) = (
            exposure(&cells, &p, 0),
            exposure(&cells, &p, 4),
            exposure(&cells, &p, 9),
        );
        assert!(
            middle < corner && corner < under && (under - 1.0).abs() < 1e-5,
            "{corner} {middle} {under}"
        );
    }

    #[test]
    fn a_spot_is_a_rich_cell_with_its_patch_and_spots_are_read_for_spacing_and_hold() {
        let p = Params::default();
        // A row of twelve cells 1.9 apart: each touches only the next one. A patch of three
        // around the fourth cell, a lone rich cell at the tenth.
        let row = [1.0, 1.0, 5.0, 8.0, 5.0, 1.0, 1.0, 1.0, 1.0, 6.0, 1.0, 1.0];
        let mut cells = Cells::empty(row.len());
        cells.count = row.len();
        for (n, a) in row.iter().enumerate() {
            cells.pr[n] = [1.9 * n as f32, 50.0, 0.0, 1.0];
            cells.h[n][crate::cells::AUXIN] = *a;
        }
        let (mean, found) = spots(&cells, &p, |_| true);
        assert!((mean - 32.0 / 12.0).abs() < 1e-6, "{mean}");
        assert_eq!(
            found.iter().map(|s| (s.cell, s.size)).collect::<Vec<_>>(),
            [(3, 3), (9, 1)]
        );
        assert!((found[0].over_mean - 8.0 / mean).abs() < 1e-5, "{found:?}");
        let (gap, spread) = spacing(&found).unwrap_or_default();
        assert!(
            (gap - 6.0 * 1.9).abs() < 1e-4 && spread.abs() < 1e-6,
            "{gap} {spread}"
        );
        assert_eq!(spacing(&found[..1]), None);
        // Only the patch is still there later: half the spots held.
        assert_eq!(held(&found, &found[..1], 1.0), 0.5);
        assert_eq!(held(&[], &found, 1.0), 1.0);
        // Read as patches above twice the mean (5.33): the patch counts its one cell above (8),
        // the lone cell its own; a broad patch with two maxima counts once.
        let (_, groups) = patches(&cells, &p, |_| true);
        assert_eq!(
            groups.iter().map(|s| (s.cell, s.size)).collect::<Vec<_>>(),
            [(3, 1), (9, 1)]
        );
        let mut broad = cells.clone();
        for (n, a) in [(2, 9.5), (3, 8.0), (4, 9.0), (9, 7.0)] {
            broad.h[n][crate::cells::AUXIN] = a;
        }
        let (bmean, groups) = patches(&broad, &p, |_| true);
        assert_eq!(
            groups.iter().map(|s| (s.cell, s.size)).collect::<Vec<_>>(),
            [(2, 3), (9, 1)],
            "{bmean}"
        );
        let centre = 1.9 * (2.0 * 9.5 + 3.0 * 8.0 + 4.0 * 9.0) / 26.5;
        assert!((groups[0].at[0] - centre).abs() < 1e-4, "{groups:?}");
        assert_eq!(spots(&broad, &p, |_| true).1.len(), 3);
        // Leaving the patch out of the sheet leaves only the lone cell, against a lower mean.
        let (_, rest) = spots(&cells, &p, |i| !(2..5).contains(&i));
        assert_eq!(rest.iter().map(|s| s.cell).collect::<Vec<_>>(), [9]);
    }

    #[test]
    fn light_on_a_tissue_is_full_on_top_and_dim_underneath() {
        let p = bare();
        // A slab of tissue two cells thick, and one cell under its middle: the slab is wide
        // enough to stand in every direction of the sky the cell looks at.
        let mut cells = Cells::empty(1024);
        let h = p.surface + 5.0;
        let mut n = 0;
        for (x, y, z) in (-3..=3).flat_map(|x| (0..2).flat_map(move |y| (-3..=3).map(move |z| (x, y, z)))) {
            cells.pr[n] = [x as f32 * 1.9, h + 4.0 + y as f32 * 1.9, z as f32 * 1.9, 1.0];
            n += 1;
        }
        cells.pr[n] = [0.0, h, 0.0, 1.0];
        cells.count = n + 1;
        let light = light_on(&cells, &p);
        let top = light[(0..n).find(|&i| cells.pr[i][1] > h + 5.0).unwrap_or(0)];
        assert!(top > 0.95, "top {top}");
        assert!(light[n] < 0.7 * top, "under {}, top {top}", light[n]);
    }

    /// A column of five cells going down from `h`, the n-th holding `n` of relay and a youth of
    /// `n / 10`, and one more cell far aside at the height of the third.
    fn column(h: f32) -> Cells {
        let mut cells = Cells::empty(6);
        cells.count = 6;
        for n in 0..5 {
            cells.pr[n] = [0.0, h - 1.5 * n as f32, 0.0, 1.0];
            cells.h[n][crate::cells::RELAY] = n as f32;
            cells.youth[n] = n as f32 / 10.0;
        }
        cells.pr[5] = [4.5, h - 3.0, 0.0, 1.0];
        cells.h[5][crate::cells::RELAY] = 9.0;
        cells
    }

    #[test]
    fn the_cut_under_a_top_reads_each_depth_and_leaves_out_what_lies_aside() {
        let p = bare();
        let cells = column(p.surface + 20.0);
        let layers = under(&cells, &p, [0.0, p.surface + 20.0, 0.0], 2.0, 8);
        // Cells every 1.5 down: depths 0, 1.5, 3, 4.5, 6 fall in layers 0, 1, 3, 4, 6.
        let found: Vec<usize> = layers.iter().map(|l| l.cells).collect();
        assert_eq!(found, [1, 1, 0, 1, 1, 0, 1, 0]);
        assert_eq!(layers[3].relay, 2.0);
        assert!((layers[4].youth - 0.3).abs() < 1e-6);
        // The top of the column has a neighbour on one side only: all skin. The middle has two
        // opposite ones: inside.
        assert_eq!(layers[0].skin, 1.0);
        assert!(layers[3].skin < 1e-6, "{}", layers[3].skin);
    }

    /// Three pairs of touching cells, far apart: a cell of a pair has its one neighbour on one
    /// side, so every cell is skin. The given auxin concentrations, two per pair.
    fn pairs(h: f32, auxin: [f32; 6]) -> Cells {
        let mut cells = Cells::empty(6);
        cells.count = 6;
        for (i, a) in auxin.iter().enumerate() {
            cells.pr[i] = [10.0 * (i / 2) as f32, h + 1.5 * (i % 2) as f32, 0.0, 1.0];
            cells.h[i][crate::cells::AUXIN] = *a;
        }
        cells
    }

    #[test]
    fn a_skin_cell_richer_than_its_neighbours_and_than_the_skin_is_a_peak() {
        let p = bare();
        let all = |_: &[f32; 4]| true;
        let (mean, even) = peaks(&pairs(p.surface + 20.0, [1.0; 6]), &p, all);
        assert_eq!(mean, 1.0);
        assert!(even.is_empty(), "{even:?}");
        // Mean 3: the cell at 10 is a peak; the one at 4.5 is richer than its neighbour but not
        // twice the mean.
        let (mean, found) = peaks(&pairs(p.surface + 20.0, [10.0, 1.0, 4.5, 0.5, 1.0, 1.0]), &p, all);
        assert_eq!(mean, 3.0);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].at[0], 0.0);
        assert!((found[0].over_skin - 10.0 / 3.0).abs() < 1e-5);
    }

    #[test]
    fn the_auxin_budget_reads_what_crosses_each_band_and_what_is_lost_there() {
        let p = Params {
            burn: 0.01,
            burn_half: 10.0,
            ..bare()
        };
        // Deep in the soil (no light), a cell holding 2 sits on one holding 1; a third lies above.
        // The upper two pump straight down, the lowest straight up.
        let mut cells = column(p.surface - 30.0);
        cells.count = 3;
        for (i, (auxin, pumps)) in [(0.5, -1.0), (2.0, -1.0), (1.0, 1.0)].into_iter().enumerate() {
            cells.h[i][crate::cells::AUXIN] = auxin;
            cells.pin[i] = [0.0, pumps, 0.0, 0.0];
        }
        let tip = [0.0, cells.pr[2][1], 0.0];
        let bands = budget(&cells, &p, tip, 1.0, 2);
        let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
        // Band 0 holds the lowest cell, band 1 the one above (1.5 higher); the third is left out.
        assert_eq!((bands.len(), bands[0].cells, bands[1].cells), (2, 1, 1));
        assert_eq!((bands[0].held, bands[1].held), (1.0, 2.0));
        // Into band 0 from above: the pumps of the cell holding 2. Back up: those of the lowest.
        assert!(near(bands[0].pumped_down, p.polar * 2.0), "{bands:?}");
        assert!(near(bands[0].pumped_up, p.polar * 1.0), "{bands:?}");
        // Diffusion goes from the richer to the poorer: down into band 0, so less than nothing up.
        assert!(near(bands[0].diffused_up, -p.diffusion * 1.0), "{bands:?}");
        // Across the top of band 1: the third cell pumps down into it, nothing is pumped back.
        assert!(near(bands[1].pumped_down, p.polar * 0.5) && bands[1].pumped_up == 0.0);
        assert!(near(bands[1].diffused_up, p.diffusion * 1.5), "{bands:?}");
        // Made by volume, lost by what is held, broken down the faster the more is held.
        assert!(near(bands[0].made, p.production) && near(bands[1].decayed, p.decay * 2.0));
        assert!(near(bands[1].burnt, p.burn * 2.0 * 2.0 / 12.0), "{bands:?}");
        // Pumps all on one side in both, pointing up in the lowest cell and down in the other.
        assert_eq!((bands[0].polarised, bands[1].polarised), (1.0, 1.0));
        assert_eq!((bands[0].pumps_down, bands[1].pumps_down), (-1.0, 1.0));
    }

    #[test]
    fn the_heading_of_an_organ_is_read_at_its_auxin_peak() {
        // A file of cells going sideways, then turning down: the auxin peak sits at its lower end.
        let mut cells = Cells::empty(12);
        cells.count = 12;
        for n in 0..12_usize {
            let (along, down) = (n.min(6) as f32, n.saturating_sub(6) as f32);
            cells.pr[n] = [1.5 * along, -1.5 * down, 0.0, 1.0];
            cells.h[n][crate::cells::AUXIN] = n as f32;
        }
        let all = |_: &[f32; 4]| true;
        let Some(end) = heading(&cells, all, 4.0) else {
            panic!("no heading");
        };
        assert_eq!(end.tip, [9.0, -7.5, 0.0]);
        // The last cells go straight down; further back the file still went sideways.
        assert!(end.toward[1] < -0.9, "{end:?}");
        // Read on the first half alone, the peak is the bend and the file heads sideways.
        let Some(start) = heading(&cells, |q| q[1] > -1.0, 4.0) else {
            panic!("no heading");
        };
        assert!(start.toward[0] > 0.99, "{start:?}");
        // One cell alone heads nowhere.
        assert_eq!(heading(&cells, |q| q[0] < 1.0, 4.0), None);
    }

    #[test]
    fn the_patch_around_a_point_reads_the_cells_within_reach_only() {
        let p = bare();
        // Cells every 1.5 down a column, the n-th of youth n / 10; auxin 2 in the second.
        let mut cells = column(p.surface + 20.0);
        cells.h[1][crate::cells::AUXIN] = 2.0;
        let top = [0.0, p.surface + 20.0, 0.0];
        let near = patch(&cells, top, 2.0);
        assert_eq!((near.cells, near.auxin), (2, 1.0));
        assert!((near.youth - 0.05).abs() < 1e-6);
        // Nothing within reach: an empty patch.
        assert_eq!(patch(&cells, [50.0, 0.0, 0.0], 2.0), Patch::default());
    }

    #[test]
    fn the_stress_on_a_cell_tells_a_squeeze_from_a_stretch_and_along_from_across() {
        let p = bare();
        // A cell squeezed from above and below (overlap 0.4 each side), nothing on its sides.
        let mut cells = Cells::empty(3);
        cells.count = 3;
        cells.pr[0] = [0.0, 0.0, 0.0, 1.0];
        cells.pr[1] = [0.0, 1.6, 0.0, 1.0];
        cells.pr[2] = [0.0, -1.6, 0.0, 1.0];
        let up = [0.0, 1.0, 0.0];
        let squeezed = stress(&cells, &p, 0, up);
        assert!(
            (squeezed.along - 2.0 * p.mob_rep * 0.4).abs() < 1e-6,
            "{squeezed:?}"
        );
        assert!(
            squeezed.across.abs() < 1e-6 && squeezed.skin < 1e-6,
            "{squeezed:?}"
        );
        // Read along a side direction, the same squeeze lies across.
        let aside = stress(&cells, &p, 0, [1.0, 0.0, 0.0]);
        assert!(aside.along.abs() < 1e-6 && (aside.across - 0.5 * squeezed.along).abs() < 1e-6);
        // The neighbours a little apart (gap 0.2 each side) pull: the cell is stretched.
        cells.pr[1][1] = 2.2;
        cells.pr[2][1] = -2.2;
        let stretched = stress(&cells, &p, 0, up);
        assert!(
            (stretched.along + 2.0 * p.mob_adh * 0.2).abs() < 1e-6,
            "{stretched:?}"
        );
        // The top cell has its one neighbour on one side: all skin.
        assert_eq!(stress(&cells, &p, 1, up).skin, 1.0);
    }

    #[test]
    fn neighbours_that_slide_apart_are_counted_as_lost() {
        let p = bare();
        let before = column(p.surface + 20.0);
        let all = |_: &Cells, _: usize| true;
        assert_eq!(kept_neighbours(&before, &before, &p, all), 1.0);
        // The column has four pairs of neighbours; its second cell slides far aside and loses
        // both of its own.
        let mut after = before.clone();
        after.pr[1][0] += 10.0;
        assert_eq!(kept_neighbours(&before, &after, &p, all), 0.5);
        // Leaving that cell out, the two pairs left are whole.
        assert_eq!(kept_neighbours(&before, &after, &p, |_, i| i != 1), 1.0);
    }

    #[test]
    fn the_cut_across_sorts_a_slab_from_its_centre_outward() {
        let p = bare();
        let cells = column(p.surface + 20.0);
        let top = [0.0, p.surface + 20.0, 0.0];
        // The slab at depth 3 holds the third cell of the column and the one aside, 4.5 apart:
        // each lies 2.25 from their centre.
        let layers = across(&cells, &p, top, 3.0, 1.0, 4);
        let found: Vec<usize> = layers.iter().map(|l| l.cells).collect();
        assert_eq!(found, [0, 0, 2, 0]);
        assert_eq!(layers[2].relay, 5.5);
    }

    #[test]
    fn the_making_of_relay_is_read_from_the_rules() {
        let p = bare();
        let mut cells = column(p.surface + 20.0);
        cells.h[0][crate::cells::CYTOKININ] = p.ck_half;
        cells.h[0][crate::cells::RESTRAINT] = p.restraint_half;
        let top = [0.0, p.surface + 20.0, 0.0];
        let layers = under(&cells, &p, top, 2.0, 2);
        // Half the cytokinin call, half heard through the restraint signal, no auxin.
        assert_eq!(layers[0].making, 0.25);
        assert_eq!(layers[1].making, 0.0);
    }

    #[test]
    fn diffusion_conserves_the_hormone() -> Result<(), EngineError> {
        let p = Params {
            production: 0.0,
            light_production: 0.0,
            young_production: 0.0,
            decay: 0.0,
            burn: 0.0,
            ck_light: 0.0,
            ck_decay: 0.0,
            restraint_made: 0.0,
            restraint_decay: 0.0,
            relay_made: 0.0,
            relay_decay: 0.0,
            ..bare()
        };
        let drift = mass_drift(&mut judge(&p, 300, 300), 500)?;
        assert!(drift <= 1e-5, "hormone drift {drift:.2e}");
        Ok(())
    }

    #[test]
    fn division_conserves_volume_and_hormone() -> Result<(), EngineError> {
        let p = bare();
        let d = division(&mut judge(&p, 300, 1024), 20)?;
        assert!(d.cells_after > d.cells_before, "{d:?}");
        assert!(d.volume <= 1e-5 && d.mass <= 1e-5, "{d:?}");
        Ok(())
    }

    // In the open air: in the soil, cells may press into each other by up to what the soil
    // withstands (`soil_grip / mob_rep` of a radius).
    #[test]
    fn cells_do_not_pile_up() -> Result<(), EngineError> {
        let p = on_their_own(bare());
        let mut e = judge(&p, 300, 300);
        run(&mut e, 300, None);
        let overlap = worst_overlap(&e.snapshot()?);
        assert!(overlap <= 0.2, "worst overlap {:.1} % of radius", overlap * 100.0);
        Ok(())
    }

    #[test]
    fn same_inputs_same_bits() -> Result<(), EngineError> {
        let p = bare();
        let grow = || {
            let mut e = judge(&p, 200, 1024);
            run(&mut e, 200, Some(p.divide_every));
            e.snapshot()
        };
        assert_eq!(grow()?, grow()?);
        Ok(())
    }

    /// The default genome before it could mature: cells stay young, make no cytokinin and cast
    /// no shadow. What the root does is measured on it.
    fn frugal() -> Params {
        Params {
            youth_rate: 0.0,
            ck_light: 0.0,
            ck_block: 0.1,
            shade: 0.0,
            squeeze_hold: 0.0,
            ..bare()
        }
    }

    /// The same genome with no soil to hold it and no light to feed it: what the cells do on
    /// their own.
    fn on_their_own(p: Params) -> Params {
        Params {
            soil_grip: 0.0,
            soil_hardness: 0.0,
            light_production: 0.0,
            ..p
        }
    }

    // A cell holds two flat faces: a daughter born of a cell already cut twice drops one. Faces
    // round off within some fifteen steps and a cell takes far longer to divide again, so few
    // are ever dropped.
    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn few_flat_faces_are_dropped() -> Result<(), EngineError> {
        let p = on_their_own(frugal());
        let mut e = Reference::new(&p, &Cells::seed(&p, 1024, 1.0));
        run(&mut e, 24_000, Some(p.divide_every));
        let divisions = e.snapshot()?.count - 1;
        eprintln!("flat faces dropped: {} in {divisions} divisions", e.faces_dropped);
        assert!(divisions > 100, "{divisions}");
        assert!(
            e.faces_dropped * 20 <= divisions,
            "{} in {divisions}",
            e.faces_dropped
        );
        Ok(())
    }

    fn germinate(p: &Params) -> Result<Cells, EngineError> {
        grow_seed(p, 1024, 24_000)
    }

    fn grow_seed(p: &Params, capacity: usize, steps: u32) -> Result<Cells, EngineError> {
        let mut e = Reference::new(p, &Cells::seed(p, capacity, 1.0));
        run(&mut e, steps, Some(p.divide_every));
        e.snapshot()
    }

    // Nothing below says "grow down" or "make a tip": each cell pumps auxin toward the side its
    // pumps sit on, moves them toward richer neighbours, along the flow and a little down, and
    // grows when it holds enough auxin. The tests measure what comes out.
    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn a_seed_grows_a_column_that_goes_down_with_the_hormone_at_its_tip() -> Result<(), EngineError> {
        let p = on_their_own(frugal());
        let cells = germinate(&p)?;
        let l = lie(&cells, p.gravity);
        assert!(cells.count >= 100, "only {} cells", cells.count);
        assert!(l.elongation >= 2.0, "{l:?}");
        assert!(l.front >= 5.0 * l.back, "{l:?}");
        assert!(l.reach.0 >= 5.0 * l.reach.1, "{l:?}");
        Ok(())
    }

    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn the_column_follows_gravity_wherever_it_points() -> Result<(), EngineError> {
        let p = on_their_own(Params {
            gravity: [0.6, 0.0, 0.8],
            ..frugal()
        });
        let cells = germinate(&p)?;
        let l = lie(&cells, p.gravity);
        assert!(l.elongation >= 2.0 && l.reach.0 >= 5.0 * l.reach.1, "{l:?}");
        Ok(())
    }

    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn without_pumps_the_seed_stays_a_ball() -> Result<(), EngineError> {
        let p = Params {
            polar: 0.0,
            half_sat: 1.0,
            ..bare()
        };
        let mut e = Reference::new(&p, &Cells::seed(&p, 1024, 1.0));
        run(&mut e, 4000, Some(p.divide_every));
        let l = lie(&e.snapshot()?, p.gravity);
        assert!((0.7..=1.4).contains(&l.elongation), "{l:?}");
        Ok(())
    }

    // Measured 2026-11-25: pumps that do not sense gravity still gather on one side of each cell
    // (polarity 0.45 to 0.89), but no column comes out, whatever the weight of the flow. Every
    // cell makes auxin at the same pace and none takes it away: there is no source and no sink
    // for a channel to run between. This test records that; it is expected to break the day a
    // source and a sink emerge.
    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn pumps_blind_to_gravity_make_no_column_yet() -> Result<(), EngineError> {
        let p = on_their_own(Params {
            gravisense: 0.0,
            ..frugal()
        });
        let l = lie(&germinate(&p)?, p.gravity);
        assert!(l.elongation <= 1.4 && l.reach.0 <= 2.0 * l.reach.1, "{l:?}");
        Ok(())
    }

    // The soil holds the cells: the seed cell (it keeps index 0 through its divisions) is pushed
    // aside by the growing tissue far less than in the open air.
    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn the_soil_holds_the_seed_in_place() -> Result<(), EngineError> {
        let drift = |p: Params| -> Result<f32, EngineError> {
            let q = grow_seed(&p, 1024, 24_000)?.pr[0];
            Ok((q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt())
        };
        // Unlit, so that the soil is the only difference.
        let soft = Params {
            soil_hardness: 0.0,
            light_production: 0.0,
            ..frugal()
        };
        let (held, free) = (drift(soft)?, drift(on_their_own(soft))?);
        // Measured 2026-11-25: 1.48 against 2.54.
        eprintln!("seed cell drift: {held:.2} in the soil, {free:.2} in the open air");
        assert!(held <= 0.7 * free, "{held} against {free}");
        Ok(())
    }

    // A hard soil pushes back on the tip of the root, which then reaches less deep.
    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn a_hard_soil_slows_the_root() -> Result<(), EngineError> {
        let depth = |hardness: f32| -> Result<f64, EngineError> {
            let p = Params {
                soil_hardness: hardness,
                ..frugal()
            };
            Ok(lie(&germinate(&p)?, p.gravity).reach.0)
        };
        let (hard, soft) = (depth(3.0)?, depth(0.0)?);
        // Measured 2026-11-25 at a hardness of 3: 20.8 against 24.5. At the default hardness (0.3)
        // the root is barely slowed (24.2): only the cells of its surface press on the soil.
        // Measured 2026-12-09, once a cell waits at full size for its plate to cross it: 23.1
        // against 25.4. With a plate that crosses at once, 22.8 against 26.9 as before: the wait,
        // the same in both soils, weighs on the pace of the tip as much as the soil does.
        eprintln!("root depth: {hard:.1} in a hard soil, {soft:.1} in a soft one");
        assert!(hard <= 0.93 * soft, "{hard} against {soft}");
        Ok(())
    }

    // Light-made auxin: the top of the seed, just under the surface, gets some light and makes
    // more auxin, so it grows too, against the root anchored below. Measured 2026-11-25 on three
    // seeds: a third to a half of the cells end above the surface (none without light). What
    // comes out is a mass, not a shoot: see docs/contexte/Feuille de route.md.
    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn light_made_auxin_lifts_part_of_the_plant_out_of_the_soil() -> Result<(), EngineError> {
        let p = Params {
            gravisense: 0.1,
            ..frugal()
        };
        let cells = germinate(&p)?;
        let out = cells
            .alive()
            .iter()
            .filter(|q| crate::soil::share(&p, &q[..3]) < 0.5)
            .count();
        assert!(
            out * 5 >= cells.count,
            "{out} of {} cells above the surface",
            cells.count
        );
        Ok(())
    }

    // Measured 2026-11-25 on three seeds and six soils: at most two cells ever break the surface.
    // The root only grows at its tip, where the auxin gathers; the top of the seed, drained of
    // auxin, does not grow, so nothing pushes up against the hold of the soil. This test records
    // that; it is expected to break the day a shoot emerges (light-made auxin off).
    #[test]
    #[ignore = "long: whole plant, run by the full check"]
    fn nothing_comes_out_of_the_soil_yet() -> Result<(), EngineError> {
        let p = Params {
            light_production: 0.0,
            ..frugal()
        };
        let cells = germinate(&p)?;
        let out = cells
            .alive()
            .iter()
            .filter(|q| crate::soil::share(&p, &q[..3]) < 0.5)
            .count();
        assert!(
            out * 100 <= cells.count,
            "{out} of {} cells above the surface",
            cells.count
        );
        Ok(())
    }

    /// A genome whose cells stretch where auxin is moderate.
    fn stretching() -> Params {
        Params {
            elong: 0.002,
            e_half: 0.2,
            e_block: 1.0,
            max_half_length: 2.25,
            ..frugal()
        }
    }

    // A cheap guard on the judge: the stretching genome does stretch its cells.
    #[test]
    fn the_stretching_genome_stretches_its_cells() -> Result<(), EngineError> {
        let p = on_their_own(stretching());
        let l = lie(&grow_seed(&p, 1024, 12_000)?, p.gravity);
        assert!(l.stretch >= 2.0, "{l:?}");
        Ok(())
    }
}
