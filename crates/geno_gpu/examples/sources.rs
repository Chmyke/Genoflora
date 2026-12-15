//! Probe: where a seedling makes its auxin, and what keeps its cells young. Grows one seed cell on
//! the card, then reads the plant in slices across gravity, from the top down: height (0 at the
//! seed), cells, mean youth, then the four terms that call a cell young in `rules::finish`
//! (auxin it holds, relay, seed reserve, new organ), each as its mean over the slice, then the
//! share of all the auxin the plant makes per step that the slice makes (`rules::turnover`), the
//! share of its cells young enough to divide, and what calls the relay there (`rules::finish`):
//! cytokinin as the cell reads it through the restraint, and sugar through TOR; last, the share
//! of its cells that are vessels (`bench::VESSEL`); then whether they make one strand.
//! Usage: cargo run --release -p geno_gpu --example sources -- <steps> [seed=1] [capacity=8192]
//!        [judge=1] [any parameter of the genome, as name=value]
//! `judge=1` grows the seedling on the judge instead of the card (slow: every pair at every
//! step), for a rule the card does not have yet.

use geno_gpu::{Adapter, GpuSim};
use geno_sim::cells::RELAY;
use geno_sim::checks::run;
use geno_sim::params::YOUNG;
use geno_sim::rules::{answering, ck_heard, heard, turnover};
use geno_sim::{Cells, Engine, Params, Reference, soil};

/// Thickness of a slice, in dividing radii.
const SLICE: f32 = 4.0;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let steps: u32 = args.get(1).map_or(Ok(8000), |s| s.parse())?;
    let mut p = Params {
        seed: 1,
        ..Params::default()
    };
    let mut capacity = 8192;
    let mut on_judge = false;
    for arg in args.iter().skip(2) {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "capacity" => capacity = value.parse()?,
            "judge" => on_judge = value != "0",
            _ => p.set(key, value)?,
        }
    }
    let seed = Cells::start(&p, capacity, 1.0)?;
    let mut sim: Box<dyn Engine> = if on_judge {
        Box::new(Reference::new(&p, &seed))
    } else {
        Box::new(GpuSim::new(&p, &seed, Adapter::Hardware)?)
    };
    run(sim.as_mut(), steps, Some(p.divide_every));
    let c = sim.snapshot()?;
    let height = |i: usize| -(0..3).map(|k| c.pr[i][k] * p.gravity[k]).sum::<f32>();
    let made: Vec<f32> = (0..c.count)
        .map(|i| {
            let me = c.get(i);
            let lit = soil::light(&p, &me.pr);
            turnover(&me, lit, &p)[0]
        })
        .collect();
    let total: f32 = made.iter().sum();
    let (lo, hi) = (0..c.count)
        .map(height)
        .fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
    println!(
        "{} cells after {steps} steps; auxin made per step {total:.3}",
        c.count
    );
    println!(
        "height cells youth | auxin relay reserve organ | auxin made | young | cytokinin sugar | vessels"
    );
    let slice = SLICE * p.r_div;
    let mut top = hi;
    while top > lo {
        let inside: Vec<usize> = (0..c.count)
            .filter(|&i| height(i) <= top && height(i) > top - slice)
            .collect();
        let mean = |of: &dyn Fn(usize) -> f32| {
            inside.iter().map(|&i| of(i)).sum::<f32>() / inside.len().max(1) as f32
        };
        let volume = |i: usize| c.pr[i][3].powi(3);
        let ca = |i: usize| c.h[i][0] / volume(i);
        let cw = |i: usize| c.h[i][RELAY] / volume(i);
        let cr = |i: usize| c.sap[i][geno_sim::cells::SUGAR] / volume(i);
        // What calls the relay, as in `rules::finish`.
        let reading = |i: usize| {
            let (a, w) = (ca(i), cw(i));
            let push = ck_heard(&p, a, c.h[i][1] / volume(i), w)
                * (p.ck_block / (p.ck_block + a * answering(&p, w)));
            push * heard(&p, c.h[i][2] / volume(i))
        };
        println!(
            "{:6.1} {:5} {:.2} | {:.2} {:.2} {:.2} {:.2} | {:.3} | {:.2} | {:.2} {:.2} | {:.2}",
            top - 0.5 * slice,
            inside.len(),
            mean(&|i| c.youth[i]),
            mean(&|i| ca(i) / (p.youth_half + ca(i))),
            mean(&|i| cw(i) / (p.relay_half + cw(i))),
            mean(&|i| cr(i) / (p.reserve_half + cr(i))),
            mean(&|i| c.bud[i]),
            inside.iter().map(|&i| made[i]).sum::<f32>() / total,
            mean(&|i| f32::from(u8::from(c.youth[i] > YOUNG))),
            mean(&reading),
            mean(&|i| p.tor_relay * cr(i) / (p.reserve_half + cr(i))),
            mean(&|i| f32::from(u8::from(
                c.sap[i][geno_sim::cells::VEIN] >= geno_sim::bench::VESSEL
            ))),
        );
        top -= slice;
    }
    // Sugar: what the plant makes per step, what it holds, and where it is made.
    let sugar_made: Vec<f32> = (0..c.count)
        .map(|i| {
            geno_sim::sugar::made(
                &p,
                soil::shaded(&p, soil::light(&p, &c.pr[i]), 0.0),
                c.youth[i],
                c.pr[i][3].powi(3),
            )
        })
        .collect();
    println!(
        "sugar: held {:.1}, made per step at most {:.3} (unshaded)",
        (0..c.count)
            .map(|i| c.sap[i][geno_sim::cells::SUGAR])
            .sum::<f32>(),
        sugar_made.iter().sum::<f32>(),
    );
    // Cells holding a number that is not finite: a rule that blew up somewhere.
    let broken: Vec<usize> = (0..c.count)
        .filter(|&i| {
            let cell = c.get(i);
            !(cell
                .pr
                .iter()
                .chain(&cell.h)
                .chain(&cell.sap)
                .chain(&cell.pin)
                .all(|v| v.is_finite())
                && cell.youth.is_finite()
                && cell.meristem.is_finite())
        })
        .collect();
    if let Some(&i) = broken.first() {
        println!("broken: {} cells not finite, first {:?}", broken.len(), c.get(i));
    }
    // Who makes the auxin, slice by slice: mean cell volume, share of the plant's auxin made
    // there, share of that made by the background (`production`, every cell), and share of the
    // plant's auxin lost there (decay and breakdown, `rules::turnover`).
    let lost: Vec<f32> = (0..c.count)
        .map(|i| {
            let t = turnover(&c.get(i), soil::light(&p, &c.pr[i]), &p);
            t[1] + t[2]
        })
        .collect();
    let lost_total: f32 = lost.iter().sum();
    let background = |i: usize| p.production * geno_sim::rules::cytoplasm(&p, c.pr[i][3].powi(3));
    println!("making by slice: height cells | volume | made | of it background | lost");
    let mut top = hi;
    while top > lo {
        let inside: Vec<usize> = (0..c.count)
            .filter(|&i| height(i) <= top && height(i) > top - slice)
            .collect();
        let here: f32 = inside.iter().map(|&i| made[i]).sum();
        println!(
            "{:6.1} {:5} | {:.2} | {:.3} | {:.2} | {:.3}",
            top - 0.5 * slice,
            inside.len(),
            inside.iter().map(|&i| c.pr[i][3].powi(3)).sum::<f32>() / inside.len().max(1) as f32,
            here / total,
            inside.iter().map(|&i| background(i)).sum::<f32>() / here.max(1e-12),
            inside.iter().map(|&i| lost[i]).sum::<f32>() / lost_total.max(1e-12),
        );
        top -= slice;
    }
    println!(
        "made by the background: {:.2} of all; lost: {:.3} per step against {:.3} made",
        (0..c.count).map(background).sum::<f32>() / total,
        lost_total,
        total
    );
    // How auxin flows through the cells, slice by slice (`rules::Gathered::flux` over the
    // volume, as `vessels::becomes` reads it): share of cells with a strong flow (above
    // `vein_half`), how squarely those flow along the plant (unsigned cosine with gravity; a
    // tissue flowing every which way reads one half), and the net flow down over all the flow
    // (one: all of it goes down; zero: it churns).
    let still = geno_sim::still::Still::new(&p, &c);
    let flows: Vec<[f32; 3]> = (0..c.count)
        .map(|i| still.gathered(i).flux.map(|v| v / c.pr[i][3].powi(3)))
        .collect();
    println!("flow by slice: height cells | strong | along | net down | pumps down | axis down");
    let mut top = hi;
    while top > lo {
        let inside: Vec<usize> = (0..c.count)
            .filter(|&i| height(i) <= top && height(i) > top - slice)
            .collect();
        let size = |f: &[f32; 3]| (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt();
        let down = |f: &[f32; 3]| f[0] * p.gravity[0] + f[1] * p.gravity[1] + f[2] * p.gravity[2];
        let strong: Vec<usize> = inside
            .iter()
            .copied()
            .filter(|&i| size(&flows[i]) > p.vein_half)
            .collect();
        let total: f32 = inside.iter().map(|&i| size(&flows[i])).sum();
        println!(
            "{:6.1} {:5} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2}",
            top - 0.5 * slice,
            inside.len(),
            strong.len() as f32 / inside.len().max(1) as f32,
            strong
                .iter()
                .map(|&i| (down(&flows[i]) / size(&flows[i])).abs())
                .sum::<f32>()
                / strong.len().max(1) as f32,
            inside.iter().map(|&i| down(&flows[i])).sum::<f32>() / total.max(1e-12),
            // Mean of the pumps along gravity (one: all pumps of all cells point down).
            inside
                .iter()
                .map(|&i| {
                    let q = c.pin[i];
                    q[0] * p.gravity[0] + q[1] * p.gravity[1] + q[2] * p.gravity[2]
                })
                .sum::<f32>()
                / inside.len().max(1) as f32,
            // Mean of the cells' own axes along gravity (`Cell::axis`).
            inside
                .iter()
                .map(|&i| {
                    let a = c.axis[i];
                    a[0] * p.gravity[0] + a[1] * p.gravity[1] + a[2] * p.gravity[2]
                })
                .sum::<f32>()
                / inside.len().max(1) as f32,
        );
        top -= slice;
    }
    // Cells holding less than no hormone: more sent than held.
    let negative: Vec<usize> = (0..c.count)
        .filter(|&i| c.h[i].iter().any(|&v| v < 0.0))
        .collect();
    println!(
        "negative: {} cells hold less than no hormone, lowest auxin {:.3}, of which {} vessels",
        negative.len(),
        negative.iter().map(|&i| c.h[i][0]).fold(0.0f32, f32::min),
        negative
            .iter()
            .filter(|&&i| c.sap[i][geno_sim::cells::VEIN] >= geno_sim::bench::VESSEL)
            .count()
    );
    // The vessels as one strand or as patches (`bench::strand`).
    let strand = geno_sim::bench::strand(&c, &p);
    println!(
        "vessels: {} cells, joins top to bottom {}, widest stem slice {:.2}, root median {:.2}, along {:.2}",
        strand.vessels, strand.joins, strand.stem, strand.root, strand.along
    );
    // The same reading on one cell in four taken blind: how the tissue itself lies.
    let mut blind = c.clone();
    for (i, sap) in blind.sap.iter_mut().enumerate() {
        sap[geno_sim::cells::VEIN] = if i % 4 == 0 { 1.0 } else { 0.0 };
    }
    println!(
        "tissue: one cell in four, along {:.2}",
        geno_sim::bench::strand(&blind, &p).along
    );
    // The criterion of the lot (Feuille de route): the tip makes most of the auxin, the stem
    // below it has matured, the tip lives.
    let tip = TIP * p.r_div;
    let in_tip = |i: &usize| height(*i) > hi - tip;
    let stem: Vec<usize> = (0..c.count)
        .filter(|&i| height(i) <= hi - tip && soil::share(&p, &c.pr[i]) == 0.0)
        .collect();
    let tip_cells: Vec<usize> = (0..c.count).filter(in_tip).collect();
    let summit: Vec<usize> = (0..c.count)
        .filter(|&i| height(i) > hi - SUMMIT * p.r_div)
        .collect();
    let mean_youth = |of: &[usize]| of.iter().map(|&i| c.youth[i]).sum::<f32>() / of.len().max(1) as f32;
    println!(
        "criterion: tip makes {:.2} of the auxin, stem youth {:.2}, summit youth {:.2}, height {:.1}",
        tip_cells.iter().map(|&i| made[i]).sum::<f32>() / total,
        mean_youth(&stem),
        mean_youth(&summit),
        hi - p.surface,
    );
    // The skin of the shoot, where organs would start: how much auxin its cells hold (per
    // volume), how many lie young away from the summit (flank foci), and how far they could
    // answer auxin as a shoot does (`ck_heard` times `answering`, the gate of `bud` in finish).
    let mut skin: Vec<usize> = (0..c.count)
        .filter(|&i| c.skin[i] > 0.5 && soil::share(&p, &c.pr[i]) == 0.0 && height(i) > hi - tip)
        .collect();
    let conc = |i: usize| c.h[i][0] / c.pr[i][3].powi(3);
    skin.sort_by(|&a, &b| conc(a).total_cmp(&conc(b)));
    let at = |q: f32| {
        skin.get(((skin.len().max(1) - 1) as f32 * q) as usize)
            .map_or(0.0, |&i| conc(i))
    };
    let flank: Vec<usize> = (0..c.count)
        .filter(|&i| {
            c.skin[i] > 0.5 && soil::share(&p, &c.pr[i]) == 0.0 && height(i) <= hi - SUMMIT * p.r_div
        })
        .collect();
    let answers = |i: usize| {
        let v = c.pr[i][3].powi(3);
        let (ca, cc, cw) = (c.h[i][0] / v, c.h[i][1] / v, c.h[i][3] / v);
        geno_sim::rules::ck_heard(&p, ca, cc, cw) * geno_sim::rules::answering(&p, cw)
    };
    println!(
        "shoot skin: {} cells in the tip, auxin p50 {:.4} p90 {:.4} max {:.4} (bud_half {}), answers {:.2}; flank: {} skin cells, {} young (> 0.5), bud max {:.2}",
        skin.len(),
        at(0.5),
        at(0.9),
        at(1.0),
        p.bud_half,
        skin.iter().map(|&i| answers(i)).sum::<f32>() / skin.len().max(1) as f32,
        flank.len(),
        flank.iter().filter(|&&i| c.youth[i] > 0.5).count(),
        flank.iter().map(|&i| c.bud[i]).fold(0.0, f32::max),
    );
    // What the richest skin cells of the tip lack to start an organ: the target of `bud` in
    // finish is skin x youth x switched (the auxin dose, as a switch) x answers.
    println!("richest skin: depth under the top | auxin | skin youth | switched heard answering | bud");
    for &i in skin.iter().rev().take(8) {
        let v = c.pr[i][3].powi(3);
        let (ca, cc, cw) = (c.h[i][0] / v, c.h[i][1] / v, c.h[i][3] / v);
        let peak = ca.max(0.0).powf(p.bud_steep);
        println!(
            "{:6.1} | {:.3} | {:.2} {:.2} | {:.2} {:.2} {:.2} | {:.3}",
            hi - height(i),
            ca,
            c.skin[i],
            c.youth[i],
            peak / (p.bud_half.powf(p.bud_steep) + peak),
            geno_sim::rules::ck_heard(&p, ca, cc, cw),
            geno_sim::rules::answering(&p, cw),
            c.bud[i],
        );
    }
    // Which way the pumps of the tip's skin face: into the tissue (toward the centre of the cells
    // around them) or along the skin. In a shoot tip the pumps of the skin sit on its side walls
    // and send auxin along the skin, not into the cells under it (Reinhardt et al. 2003).
    let (mut inward, mut along, mut n) = (0.0_f32, 0.0_f32, 0);
    for &i in &skin {
        let me = c.pr[i];
        let mut sum = [0.0_f32; 3];
        let mut k = 0;
        for j in 0..c.count {
            let d = [0, 1, 2].map(|a| c.pr[j][a] - me[a]);
            let reach = 1.2 * (me[3] + c.pr[j][3]);
            if j != i && d.iter().map(|x| x * x).sum::<f32>() < reach * reach {
                (0..3).for_each(|a| sum[a] += d[a]);
                k += 1;
            }
        }
        let len = sum.iter().map(|x| x * x).sum::<f32>().sqrt();
        if k == 0 || len < 1e-6 {
            continue;
        }
        let q = c.pin[i];
        let into = (0..3).map(|a| q[a] * sum[a] / len).sum::<f32>();
        let total = (0..3).map(|a| q[a] * q[a]).sum::<f32>().sqrt();
        inward += into;
        along += (total * total - into * into).max(0.0).sqrt();
        n += 1;
    }
    // The skin of the tip, band by band under the summit: what caps the answer of a cell to its
    // auxin as a new organ (`bud` in finish): the cytokinin it hears (`ck_heard`, which the relay
    // helps) times what the relay lets through (`answering`).
    println!(
        "skin by depth: band | cells | auxin p90 | cytokinin | relay | heard | answering | heard x answering"
    );
    for band in 0..8 {
        let (lo, up) = (2.5 * band as f32, 2.5 * (band + 1) as f32);
        let mut in_band: Vec<usize> = (0..c.count)
            .filter(|&i| {
                let d = hi - height(i);
                c.skin[i] > 0.5 && d >= lo && d < up && soil::share(&p, &c.pr[i]) == 0.0
            })
            .collect();
        if in_band.is_empty() {
            continue;
        }
        in_band.sort_by(|&a, &b| conc(a).total_cmp(&conc(b)));
        let n = in_band.len() as f32;
        let ck = |i: usize| c.h[i][1] / c.pr[i][3].powi(3);
        let relay = |i: usize| c.h[i][3] / c.pr[i][3].powi(3);
        let mean = |f: &dyn Fn(usize) -> f32| in_band.iter().map(|&i| f(i)).sum::<f32>() / n;
        let heard = |i: usize| geno_sim::rules::ck_heard(&p, conc(i), ck(i), relay(i));
        let lets = |i: usize| geno_sim::rules::answering(&p, relay(i));
        println!(
            "  {lo:4.1}-{up:4.1} | {:4} | {:.3} | {:.3} | {:.3} | {:.2} | {:.2} | {:.2}",
            in_band.len(),
            conc(in_band[((n - 1.0) * 0.9) as usize]),
            mean(&ck),
            mean(&relay),
            mean(&heard),
            mean(&lets),
            mean(&|i| heard(i) * lets(i)),
        );
    }
    // The young outgrowths away from the tip (`checks::outgrowths`): where they sit and what
    // keeps them young, a bud (`bud`) or auxin alone, meristem identity, skin.
    let grown = geno_sim::checks::outgrowths(&c, &p);
    println!(
        "outgrowths: {} (size | height above soil | depth under the top | auxin | bud | meristem | skin | youth | relay | sugar)",
        grown.len()
    );
    for g in grown.iter().take(8) {
        let mean = |f: &dyn Fn(usize) -> f32| g.iter().map(|&i| f(i)).sum::<f32>() / g.len() as f32;
        let y = mean(&|i| height(i));
        println!(
            "  {:4} | {:6.1} | {:6.1} | {:.3} | {:.2} | {:.2} | {:.2} | {:.2} | {:.3} | {:.3}",
            g.len(),
            y - p.surface,
            hi - y,
            mean(&|i| conc(i)),
            mean(&|i| c.bud[i]),
            mean(&|i| c.meristem[i]),
            mean(&|i| c.skin[i]),
            mean(&|i| c.youth[i]),
            mean(&|i| c.h[i][3] / c.pr[i][3].powi(3)),
            mean(&|i| c.sap[i][geno_sim::cells::SUGAR] / c.pr[i][3].powi(3)),
        );
    }
    // The same reading over the stem's young-free skin, to compare.
    {
        let stem_skin: Vec<usize> = (0..c.count)
            .filter(|&i| {
                c.skin[i] > 0.5 && c.youth[i] < 0.5 && height(i) > p.surface + 5.0 && height(i) < hi - 30.0
            })
            .collect();
        let mean = |f: &dyn Fn(usize) -> f32| {
            stem_skin.iter().map(|&i| f(i)).sum::<f32>() / stem_skin.len().max(1) as f32
        };
        println!(
            "  mature stem skin ({}): auxin {:.3}, meristem {:.2}, youth {:.2}, relay {:.3}, sugar {:.3}",
            stem_skin.len(),
            mean(&|i| conc(i)),
            mean(&|i| c.meristem[i]),
            mean(&|i| c.youth[i]),
            mean(&|i| c.h[i][3] / c.pr[i][3].powi(3)),
            mean(&|i| c.sap[i][geno_sim::cells::SUGAR] / c.pr[i][3].powi(3)),
        );
    }
    println!(
        "skin pumps of the tip: into the tissue {:.3}, along the skin {:.3} (mean over {n} cells)",
        inward / n.max(1) as f32,
        along / n.max(1) as f32
    );
    Ok(())
}

/// Depth of the shoot tip under the highest cell, in dividing radii.
const TIP: f32 = 8.0;
/// Depth of the summit, the very top of the tip, in dividing radii.
const SUMMIT: f32 = 2.0;
