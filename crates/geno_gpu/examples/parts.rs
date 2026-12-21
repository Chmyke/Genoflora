//! Probe: what each part of the embryo becomes. Lays the embryo (`embryo=1` is switched on here)
//! and, at every snapshot, prints for each part it was laid as (`Cell::origin`, handed down to
//! the daughters): cells, share young enough to divide, mean youth and meristem identity, mean
//! relay and the share of TOR its sugar fills (`reserve_half`), as concentrations.
//! Usage: cargo run --release -p geno_gpu --example parts -- <steps> <snapshots>
//!        [capacity=16384] [seed_relay=0] [judge=1] [any parameter of the genome, as name=value]
//! `seed_relay` is the relay the cells of the shoot tip hold at first. `judge=1` grows it on the
//! judge instead of the card.

use geno_gpu::{Adapter, GpuSim};
use geno_sim::cells::{RELAY, SUGAR};
use geno_sim::checks::run;
use geno_sim::embryo::{COTYLEDON, HYPOCOTYL, ROOT, ROOT_TIP, SHOOT_TIP};
use geno_sim::params::YOUNG;
use geno_sim::{Cells, Engine, Params, Reference};

const PARTS: [(u32, &str); 5] = [
    (SHOOT_TIP, "shoot_tip"),
    (COTYLEDON, "cotyledon"),
    (HYPOCOTYL, "hypocotyl"),
    (ROOT, "root"),
    (ROOT_TIP, "root_tip"),
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let steps: u32 = args.get(1).map_or(Ok(500), |s| s.parse())?;
    let shots: u32 = args.get(2).map_or(Ok(5), |s| s.parse())?;
    let mut p = Params {
        embryo: 1.0,
        ..Params::default()
    };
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
    seed.seed_relay(seed_relay);
    let mut sim: Box<dyn Engine> = if on_judge {
        Box::new(Reference::new(&p, &seed))
    } else {
        Box::new(GpuSim::new(&p, &seed, Adapter::Hardware)?)
    };
    println!("step part cells young youth meristem relay fill auxin");
    print(&p, &sim.snapshot()?, 0);
    for shot in 1..=shots {
        run(sim.as_mut(), steps / shots, Some(p.divide_every));
        print(&p, &sim.snapshot()?, shot * (steps / shots));
    }
    Ok(())
}

fn print(p: &Params, c: &Cells, step: u32) {
    for (part, name) in PARTS {
        let cells: Vec<usize> = (0..c.count).filter(|&i| c.origin[i] == part).collect();
        let n = cells.len().max(1) as f32;
        let mean = |f: &dyn Fn(usize) -> f32| cells.iter().map(|&i| f(i)).sum::<f32>() / n;
        let volume = |i: usize| c.pr[i][3].powi(3);
        let young = cells.iter().filter(|&&i| c.youth[i] > YOUNG).count() as f32 / n;
        let fill = |i: usize| {
            let cr = c.sap[i][SUGAR] / volume(i);
            cr / (p.reserve_half + cr)
        };
        println!(
            "{step} {name} {} {young:.2} {:.2} {:.2} {:.3} {:.2} {:.3}",
            cells.len(),
            mean(&|i| c.youth[i]),
            mean(&|i| c.meristem[i]),
            mean(&|i| c.h[i][RELAY] / volume(i)),
            mean(&fill),
            mean(&|i| c.h[i][0] / volume(i)),
        );
    }
    println!("silhouette: {}", geno_sim::silhouette::silhouette(c, p));
    lineage(p, c, step);
}

/// Where the daughters of the shoot tip go: of its lineage above the soil, how many are skin,
/// young, still meristematic, answering as a new organ (`bud`), organs (`Cell::organ`); the
/// richest auxin of its skin; then the young outgrowths apart from the tip (`checks::outgrowths`),
/// each as cells, mean `bud`, meristem identity and organ.
fn lineage(p: &Params, c: &Cells, step: u32) {
    let tip: Vec<usize> = (0..c.count)
        .filter(|&i| c.origin[i] == SHOOT_TIP && c.pr[i][1] > p.surface)
        .collect();
    let count = |f: &dyn Fn(usize) -> bool| tip.iter().filter(|&&i| f(i)).count();
    let skin_auxin = tip
        .iter()
        .filter(|&&i| c.skin[i] > 0.5)
        .map(|&i| c.h[i][0] / c.pr[i][3].powi(3))
        .fold(0.0_f32, f32::max);
    let bud_max = tip.iter().map(|&i| c.bud[i]).fold(0.0_f32, f32::max);
    println!(
        "{step} lineage aired {} skin {} young {} meristem {} bud>0.1 {} organ {} bud_max {bud_max:.2} skin_auxin_max {skin_auxin:.2}",
        tip.len(),
        count(&|i| c.skin[i] > 0.5),
        count(&|i| c.youth[i] > YOUNG),
        count(&|i| c.meristem[i] > 0.5),
        count(&|i| c.bud[i] > 0.1),
        count(&|i| c.organ[i] > 0.5),
    );
    // What each group hears of cytokinin (`rules::ck_heard`): the top of the lineage (within
    // 10 of its highest cell), the rest of it, still young or mature, and the root tip.
    let heard = |i: usize| {
        let v = c.pr[i][3].powi(3);
        geno_sim::rules::ck_heard(p, c.h[i][0] / v, c.h[i][1] / v, c.h[i][RELAY] / v)
    };
    let ck = |i: usize| c.h[i][1] / c.pr[i][3].powi(3);
    // And how far the relay it holds tells it (`told` in `rules::finish`).
    let told = |i: usize| {
        let r = c.h[i][RELAY] / c.pr[i][3].powi(3);
        r / (p.relay_half + r)
    };
    let top = tip.iter().map(|&i| c.pr[i][1]).fold(f32::MIN, f32::max);
    let groups_ck: [(&str, Vec<usize>); 4] = [
        (
            "top",
            tip.iter().copied().filter(|&i| c.pr[i][1] > top - 10.0).collect(),
        ),
        (
            "young_below",
            tip.iter()
                .copied()
                .filter(|&i| c.pr[i][1] <= top - 10.0 && c.youth[i] > YOUNG)
                .collect(),
        ),
        (
            "mature_below",
            tip.iter()
                .copied()
                .filter(|&i| c.pr[i][1] <= top - 10.0 && c.youth[i] <= YOUNG)
                .collect(),
        ),
        (
            "root_tip",
            (0..c.count).filter(|&i| c.origin[i] == ROOT_TIP).collect(),
        ),
    ];
    let read: Vec<String> = groups_ck
        .iter()
        .map(|(name, g)| {
            let n = g.len().max(1) as f32;
            let mean = |f: &dyn Fn(usize) -> f32| g.iter().map(|&i| f(i)).sum::<f32>() / n;
            format!(
                "{name} {} ck {:.3} heard {:.2} told {:.2} meristem {:.2}",
                g.len(),
                mean(&ck),
                mean(&heard),
                mean(&told),
                mean(&|i| c.meristem[i])
            )
        })
        .collect();
    println!("{step} cytokinin {}", read.join(" | "));
    let groups = geno_sim::checks::outgrowths(c, p);
    let shown: Vec<String> = groups
        .iter()
        .take(6)
        .map(|g| {
            let n = g.len() as f32;
            let mean = |f: &dyn Fn(usize) -> f32| g.iter().map(|&i| f(i)).sum::<f32>() / n;
            format!(
                "{}:{:.2}/{:.2}/{:.2}",
                g.len(),
                mean(&|i| c.bud[i]),
                mean(&|i| c.meristem[i]),
                mean(&|i| c.organ[i])
            )
        })
        .collect();
    println!(
        "{step} outgrowths {} (cells:bud/meristem/organ) {}",
        groups.len(),
        shown.join(" ")
    );
}
