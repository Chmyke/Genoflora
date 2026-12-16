//! Probe: the vessel bench (Feuille de route, lot « vaisseaux et sève »). Grows a seedling from
//! one seed cell on the card with the default genome, then holds it still on the judge
//! (`geno_sim::still`, `bench::still_plant`) with the vessel rules given on the command line, and
//! reads:
//! 1. the auxin flowing through its cells at the start (quantiles of `|flux| / volume`), the
//!    scale `vein_half` is read against;
//! 2. every `every` steps, the vessels (`bench::strand`): how many, whether they join the two ends
//!    of the plant, their largest share of a slice across the stem, their median share of a
//!    slice across the root;
//!    By slice, before and after the bench (`flow_profile`): the flow down, the share of cells
//!    with a strong flow, the mean auxin, how far the pumps follow the flow rather than the
//!    richer neighbour, and whether the neighbours of the cells that drain most pump toward them
//!    (`toward`);
//! 3. then sugar put back where the seed was (`bench::sow_sugar`), and the step at which both tips
//!    hold some (`bench::tips_sugar`), with the vessels and, as the witness, through the walls
//!    alone (`sugar_flow` 0), from the same vessels.
//!
//! Usage: cargo run --release -p geno_gpu --example vessel_bench -- <grow> <still> <every>
//!        <horizon> [seeds=1,2,3,4] [capacity=4096] [judge=1] [grow.<name>=value]
//!        [any parameter of the genome, as name=value]
//! A plain `name=value` applies to the bench only. The seedling grows with the default genome,
//! changed by every `grow.<name>=value`; `judge=1` grows it on the judge instead of the card
//! (slow), for a rule the card does not have yet.

use geno_gpu::{Adapter, GpuSim};
use geno_sim::bench::{Strand, VESSEL, sow_sugar, still_plant, strand, sugar_level, tips_sugar};
use geno_sim::cells::{SUGAR, VEIN};
use geno_sim::checks::run;
use geno_sim::rules::{Gathered, interact};
use geno_sim::still::Still;
use geno_sim::{Cells, Engine, Params, Reference};

/// Sugar is sown in the cells within this many dividing radii of the origin, where the seed was.
const SEED_REACH: f32 = 3.0;
/// Depth of a tip below the highest cell (above the lowest), in dividing radii.
const TIP_DEPTH: f32 = 3.0;
/// Share of the levelled concentration (`bench::sugar_level`) at which a tip counts as reached.
const ARRIVED: f32 = 0.5;
/// Steps between two readings of the tips while sugar travels.
const SUGAR_EVERY: u32 = 50;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let grow: u32 = args.get(1).map_or(Ok(10_000), |s| s.parse())?;
    let still: u32 = args.get(2).map_or(Ok(6000), |s| s.parse())?;
    let every: u32 = args.get(3).map_or(Ok(1000), |s| s.parse())?.max(1);
    let horizon: u32 = args.get(4).map_or(Ok(6000), |s| s.parse())?;
    let mut seeds = vec![1u32, 2, 3, 4];
    let mut capacity = 4096;
    let mut bench = Params::default();
    let mut grown = Params::default();
    let mut on_judge = false;
    for arg in args.iter().skip(5) {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "seeds" => seeds = value.split(',').map(str::parse).collect::<Result<_, _>>()?,
            "capacity" => capacity = value.parse()?,
            "judge" => on_judge = value != "0",
            _ => match key.strip_prefix("grow.") {
                Some(name) => grown.set(name, value)?,
                None => bench.set(key, value)?,
            },
        }
    }
    for seed in seeds {
        let p = Params { seed, ..grown };
        let start = Cells::start(&p, capacity, 1.0)?;
        let mut sim: Box<dyn Engine> = if on_judge {
            Box::new(Reference::new(&p, &start))
        } else {
            Box::new(GpuSim::new(&p, &start, Adapter::Hardware)?)
        };
        run(sim.as_mut(), grow, Some(p.divide_every));
        let plant = sim.snapshot()?;
        let held = still_plant(Params { seed, ..bench });
        println!("seed {seed}: {} cells after {grow} steps", plant.count);
        let flows = flows(&plant, &held);
        println!("  auxin flow, quantiles 10/50/90/99 %: {:?}", quantiles(&flows));
        flow_profile(&plant, &held, &flows);
        let mut sim = Still::new(&held, &plant);
        for s in (every..=still).step_by(every as usize) {
            run(&mut sim, every, None);
            let Strand {
                vessels,
                joins,
                stem,
                root,
                along,
            } = strand(&sim.snapshot()?, &held);
            println!(
                "  step {s}: {vessels} vessels, joins {joins}, stem {stem:.3}, root {root:.3}, along {along:.2}"
            );
        }
        let veined = sim.snapshot()?;
        println!("  held still {still} steps:");
        flow_profile(&veined, &held, &crate::flows(&veined, &held));
        let (fast, after) = arrival(&veined, &held, horizon)?;
        profile(&after, &held);
        let (walls, _) = arrival(
            &veined,
            &Params {
                sugar_flow: 0.0,
                ..held
            },
            horizon,
        )?;
        println!("  sugar at both tips: with vessels {fast:?}, through the walls alone {walls:?}");
    }
    Ok(())
}

/// The auxin flowing through each cell, as a concentration per step, and its direction.
fn flows(c: &Cells, p: &Params) -> Vec<(f32, [f32; 3])> {
    (0..c.count)
        .map(|i| {
            let me = c.get(i);
            let mut g = Gathered::default();
            for j in (0..c.count).filter(|&j| j != i) {
                interact(&me, &c.get(j), p, &mut g);
            }
            let f = g.flux;
            let v = me.pr[3].powi(3);
            (
                (f[0] * f[0] + f[1] * f[1] + f[2] * f[2]).sqrt() / v,
                f.map(|x| x / v),
            )
        })
        .collect()
}

/// Quantiles 10, 50, 90 and 99 % of the auxin flowing through the cells.
fn quantiles(of: &[(f32, [f32; 3])]) -> [f32; 4] {
    let mut flows: Vec<f32> = of.iter().map(|f| f.0).collect();
    flows.sort_unstable_by(f32::total_cmp);
    let at = |q: f32| flows[((flows.len() - 1) as f32 * q) as usize];
    [at(0.1), at(0.5), at(0.9), at(0.99)]
}

/// Step at which both tips hold `ARRIVED` sugar, once it is sown where the seed was, if within
/// `horizon` steps.
fn arrival(plant: &Cells, p: &Params, horizon: u32) -> Result<(Option<u32>, Cells), geno_sim::EngineError> {
    let mut sown = plant.clone();
    sow_sugar(&mut sown, SEED_REACH * p.r_div);
    let enough = ARRIVED * sugar_level(&sown);
    let mut sim = Still::new(p, &sown);
    for s in (SUGAR_EVERY..=horizon).step_by(SUGAR_EVERY as usize) {
        run(&mut sim, SUGAR_EVERY, None);
        let (top, bottom) = tips_sugar(&sim.snapshot()?, p, TIP_DEPTH * p.r_div);
        if top >= enough && bottom >= enough {
            return Ok((Some(s), sim.snapshot()?));
        }
    }
    Ok((None, sim.snapshot()?))
}

/// The auxin flow in slices across gravity, from the top down: height (0 at the seed), cells,
/// total flow down through the slice (the sum over its cells of the flow along gravity, over the
/// slice thickness), and the share of its cells that carry a flow above 1.
fn flow_profile(c: &Cells, p: &Params, flows: &[(f32, [f32; 3])]) {
    let height = |i: usize| -(0..3).map(|k| c.pr[i][k] * p.gravity[k]).sum::<f32>();
    let (lo, hi) = (0..c.count)
        .map(height)
        .fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
    println!("  auxin flow by slice from the top, height cells down strong auxin follow toward:");
    let slice = PROFILE_SLICE * p.r_div;
    let mut top = hi;
    while top > lo {
        let inside: Vec<usize> = (0..c.count)
            .filter(|&i| height(i) <= top && height(i) > top - slice)
            .collect();
        let n = inside.len().max(1) as f32;
        let down: f32 = inside
            .iter()
            .map(|&i| (0..3).map(|k| flows[i].1[k] * p.gravity[k]).sum::<f32>() * c.pr[i][3].powi(3))
            .sum::<f32>()
            / slice;
        let strong = inside.iter().filter(|&&i| flows[i].0 > 1.0).count() as f32 / n;
        let auxin = inside
            .iter()
            .map(|&i| c.h[i][0] / c.pr[i][3].powi(3))
            .sum::<f32>()
            / n;
        let follow = inside
            .iter()
            .map(|&i| {
                let a = c.h[i][0] / c.pr[i][3].powi(3);
                a / (p.pin_switch + a)
            })
            .sum::<f32>()
            / n;
        println!(
            "    {:6.1} {:5} {:8.3} {:.2} {:.4} {:.3} {:+.3}",
            top - 0.5 * slice,
            inside.len(),
            down,
            strong,
            auxin,
            follow,
            toward(c, p, &inside, flows)
        );
        top -= slice;
    }
}

/// How the neighbours of the cells that carry the most flow in a slice (its top quarter) turn
/// their pumps across gravity: the mean, over each such cell and each neighbour touching it, of
/// the neighbour's polarity across gravity along the way to the cell. Above zero, the neighbours
/// pump toward the cells that drain (canalisation feeds them); below, away from them.
fn toward(c: &Cells, p: &Params, inside: &[usize], flows: &[(f32, [f32; 3])]) -> f32 {
    let mut ranked: Vec<usize> = inside.to_vec();
    ranked.sort_unstable_by(|&a, &b| flows[b].0.total_cmp(&flows[a].0));
    let across = |v: [f32; 3]| {
        let along: f32 = (0..3).map(|k| v[k] * p.gravity[k]).sum();
        [0, 1, 2].map(|k| v[k] - along * p.gravity[k])
    };
    let (mut sum, mut count) = (0.0, 0u32);
    for &i in &ranked[..ranked.len().div_ceil(4)] {
        for j in (0..c.count).filter(|&j| j != i) {
            let d = [0, 1, 2].map(|k| c.pr[i][k] - c.pr[j][k]);
            let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if dist >= c.pr[i][3] + c.pr[j][3] || dist == 0.0 {
                continue;
            }
            let way = across(d);
            let len = (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt();
            if len < 1e-6 {
                continue;
            }
            let q = across([c.pin[j][0], c.pin[j][1], c.pin[j][2]]);
            sum += (0..3).map(|k| q[k] * way[k]).sum::<f32>() / len;
            count += 1;
        }
    }
    sum / count.max(1) as f32
}

/// Thickness of a slice of the profile, in dividing radii.
const PROFILE_SLICE: f32 = 4.0;

/// The plant in slices across gravity, from the top down: height of the slice (0 at the seed),
/// cells, share of vessels, mean sugar concentration, and how many vessels lie within
/// `SEED_REACH` of where the seed was.
fn profile(c: &Cells, p: &Params) {
    let height = |i: usize| -(0..3).map(|k| c.pr[i][k] * p.gravity[k]).sum::<f32>();
    let vessel = |i: usize| c.sap[i][VEIN] >= VESSEL;
    let (lo, hi) = (0..c.count)
        .map(height)
        .fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)));
    let at_seed = (0..c.count)
        .filter(|&i| {
            vessel(i) && c.pr[i][..3].iter().map(|v| v * v).sum::<f32>() < (SEED_REACH * p.r_div).powi(2)
        })
        .count();
    println!("  vessels where the seed was: {at_seed}; slices from the top, height cells vessels sugar:");
    let slice = PROFILE_SLICE * p.r_div;
    let mut top = hi;
    while top > lo {
        let inside: Vec<usize> = (0..c.count)
            .filter(|&i| height(i) <= top && height(i) > top - slice)
            .collect();
        let n = inside.len().max(1) as f32;
        let veins = inside.iter().filter(|&&i| vessel(i)).count() as f32 / n;
        let sugar = inside
            .iter()
            .map(|&i| c.sap[i][SUGAR] / c.pr[i][3].powi(3))
            .sum::<f32>()
            / n;
        println!(
            "    {:6.1} {:5} {:.2} {:.4}",
            top - 0.5 * slice,
            inside.len(),
            veins,
            sugar
        );
        top -= slice;
    }
}
