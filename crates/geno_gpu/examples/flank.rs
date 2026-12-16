//! Probe: why a lit flank proliferates. Grows one seed cell on the card and, at every snapshot,
//! splits the cells in the air into the summit (within `SUMMIT` of the highest cell), the skin of
//! the flank below it and the inside of the flank, and prints for each: cells, share young
//! enough to divide, mean youth and meristem identity, light received, then the terms that call
//! a cell young in `rules::finish` (auxin, relay, sugar that wakes it, new organ), the cytokinin it
//! holds and how it reads it (`reading`, what calls the relay), and the share of all the
//! cytokinin the plant makes per step that the part makes.
//! Usage: cargo run --release -p geno_gpu --example flank -- <steps> <snapshots>
//!        [capacity=16384] [seed_relay=0] [judge=1] [any parameter of the genome, as name=value]
//! `judge=1` grows it on the judge instead of the card (slow: every pair at every step), for a
//! rule the card does not have yet. Then the last column also gives the repressor of the skin
//! the part holds (`Params::skin_represses`), as a concentration.
//! `seed_relay` is the relay the shoot tip holds at first (the round seed's one cell, or the cells
//! of the embryo's shoot tip with `embryo=1`).

use geno_gpu::{Adapter, GpuSim};
use geno_sim::cells::{RELAY, SUGAR};
use geno_sim::checks::run;
use geno_sim::params::YOUNG;
use geno_sim::rules::{answering, ck_heard, heard};
use geno_sim::{Cells, Engine, Params, Reference, soil, sugar};

/// Depth of the summit, in dividing radii.
const SUMMIT: f32 = 4.0;
/// Skin identity above which a cell counts as skin.
const SKIN: f32 = 0.5;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let steps: u32 = args.get(1).map_or(Ok(8000), |s| s.parse())?;
    let shots: u32 = args.get(2).map_or(Ok(4), |s| s.parse())?;
    let mut p = Params::default();
    let mut capacity = 1 << 14;
    let mut seed_relay = 0.0_f32;
    let mut on_judge = false;
    for arg in args.iter().skip(3) {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "capacity" => capacity = value.parse()?,
            "seed_relay" => seed_relay = value.parse()?,
            "judge" => on_judge = value != "0",
            _ => p.set(key, value)?,
        }
    }
    let mut seed = Cells::start(&p, capacity, 1.0)?;
    // The relay a seed starts with sits in its shoot tip: the round seed's one cell, or the cells
    // of the embryo's shoot tip (`embryo=1`).
    for i in 0..seed.count {
        if seed.count == 1 || seed.origin[i] == geno_sim::embryo::SHOOT_TIP {
            seed.h[i][RELAY] = seed_relay;
        }
    }
    let mut sim: Box<dyn Engine> = if on_judge {
        Box::new(Reference::new(&p, &seed))
    } else {
        Box::new(GpuSim::new(&p, &seed, Adapter::Hardware)?)
    };
    for shot in 1..=shots {
        run(sim.as_mut(), steps / shots, Some(p.divide_every));
        let c = sim.snapshot()?;
        let in_air = |i: usize| soil::share(&p, &c.pr[i][..3]) < 0.5;
        let air: Vec<usize> = (0..c.count).filter(|&i| in_air(i)).collect();
        let summit = air.iter().map(|&i| c.pr[i][1]).fold(p.surface, f32::max);
        let volume = |i: usize| c.pr[i][3].powi(3);
        let ca = |i: usize| c.h[i][0] / volume(i);
        let cc = |i: usize| c.h[i][1] / volume(i);
        let cw = |i: usize| c.h[i][RELAY] / volume(i);
        let fill = |i: usize| {
            let cr = c.sap[i][SUGAR] / volume(i);
            cr / (p.reserve_half + cr)
        };
        let reading = |i: usize| {
            let (a, w) = (ca(i), cw(i));
            ck_heard(&p, a, cc(i), w)
                * (p.ck_block / (p.ck_block + a * answering(&p, w)))
                * heard(&p, c.h[i][2] / volume(i))
        };
        // Cytokinin made per step, as in `rules::finish` (`pin[3]` holds the light received).
        let ck_made = |i: usize| {
            let maker = 1.0 - p.ck_skin + p.ck_skin * c.skin[i] * c.youth[i];
            p.ck_light * c.pin[i][3] * volume(i) * maker
        };
        let ck_total: f32 = (0..c.count).map(ck_made).sum();
        let on = p.identity_rate > 0.0;
        println!(
            "step {} cells {} air {} height {:.1}",
            shot * (steps / shots),
            c.count,
            air.len(),
            summit - p.surface
        );
        println!(
            "  part          cells young youth merist light | auxin relay fed  organ | ck_conc reading | ck_made"
        );
        // Which part a cell in the air belongs to: 0 summit, 1 skin of the flank, 2 inside it.
        let part_of = |i: usize| {
            if summit - c.pr[i][1] < SUMMIT * p.r_div {
                0
            } else if c.skin[i] >= SKIN {
                1
            } else {
                2
            }
        };
        for (k, name) in ["summit", "flank skin", "flank inside"].iter().enumerate() {
            let part: Vec<usize> = air.iter().copied().filter(|&i| part_of(i) == k).collect();
            let n = part.len().max(1) as f32;
            let mean = |of: &dyn Fn(usize) -> f32| part.iter().map(|&i| of(i)).sum::<f32>() / n;
            println!(
                "  {name:<13} {:5} {:.2}  {:.2}  {:.2}  {:.2}  | {:.2}  {:.2}  {:.2} {:.2}  | {:.3}   {:.2}    | {:.2}",
                part.len(),
                mean(&|i| f32::from(u8::from(c.youth[i] > YOUNG))),
                mean(&|i| c.youth[i]),
                mean(&|i| c.meristem[i]),
                mean(&|i| c.pin[i][3]),
                mean(&|i| ca(i) / (p.youth_half + ca(i))),
                mean(&|i| cw(i) / (p.relay_half + cw(i))),
                mean(&|i| sugar::wakes(&p, fill(i), if on { c.meristem[i] } else { c.youth[i] })),
                mean(&|i| c.bud[i]),
                mean(&cc),
                mean(&reading),
                part.iter().map(|&i| ck_made(i)).sum::<f32>() / ck_total.max(1e-12),
            );
        }
    }
    Ok(())
}
