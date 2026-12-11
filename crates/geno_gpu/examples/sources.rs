//! Probe: where a seedling makes its auxin, and what keeps its cells young. Grows one seed cell on
//! the card, then reads the plant in slices across gravity, from the top down: height (0 at the
//! seed), cells, mean youth, then the four terms that call a cell young in `rules::finish`
//! (auxin it holds, relay, seed reserve, new organ), each as its mean over the slice, then the
//! share of all the auxin the plant makes per step that the slice makes (`rules::turnover`), the
//! share of its cells young enough to divide, and what calls the relay there (`rules::finish`):
//! cytokinin as the cell reads it through the restraint, and sugar through TOR; last, the share
//! of its cells that are vessels (`bench::VESSEL`).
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
    let seed = Cells::seed(&p, capacity, 1.0);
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
    Ok(())
}

/// Depth of the shoot tip under the highest cell, in dividing radii.
const TIP: f32 = 8.0;
/// Depth of the summit, the very top of the tip, in dividing radii.
const SUMMIT: f32 = 2.0;
