//! Probe: the first step at which a cell holds a number that is not finite, or less than no
//! hormone, and which rule made it. Grows a seed on the card to `<from>`, then steps one at a time up to `<to>`, reading the
//! cells back after each step. At the first broken step it replays that step on the judge from
//! the cells as they were just before, and prints the first broken cell as it was, what it
//! gathered from its neighbours (`rules::Gathered`), and what it became.
//! Usage: cargo run --release -p geno_gpu --example first_nan -- <from> <to> [seed=1]
//!        [capacity=8192] [any parameter of the genome, as name=value]

use geno_gpu::{Adapter, GpuSim};
use geno_sim::checks::run;
use geno_sim::rules::{Gathered, finish, interact};
use geno_sim::{Cells, Engine, Params, Reference};

fn finite(c: &geno_sim::cells::Cell) -> bool {
    c.pr.iter()
        .chain(&c.h)
        .chain(&c.sap)
        .chain(&c.pin)
        .chain(&c.felt)
        .chain(&c.shape)
        .all(|v| v.is_finite())
        && [c.youth, c.skin, c.bud, c.meristem].iter().all(|v| v.is_finite())
        && c.h.iter().all(|&v| v >= 0.0)
}

fn broken(c: &Cells) -> Vec<usize> {
    (0..c.count).filter(|&i| !finite(&c.get(i))).collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let from: u32 = args.get(1).ok_or("missing <from>")?.parse()?;
    let to: u32 = args.get(2).ok_or("missing <to>")?.parse()?;
    let mut p = Params {
        seed: 1,
        ..Params::default()
    };
    let mut capacity = 8192;
    for arg in args.iter().skip(3) {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "capacity" => capacity = value.parse()?,
            _ => p.set(key, value)?,
        }
    }
    let every = p.divide_every;
    let mut sim = GpuSim::new(&p, &Cells::start(&p, capacity, 1.0)?, Adapter::Hardware)?;
    run(&mut sim, from, Some(every));
    let mut before = sim.snapshot()?;
    if !broken(&before).is_empty() {
        return Err(format!("already broken at step {from}").into());
    }
    for s in from + 1..=to {
        sim.step();
        let divides = every > 0 && s % every == 0;
        if divides {
            sim.divide();
        }
        let now = sim.snapshot()?;
        let bad = broken(&now);
        if bad.is_empty() {
            before = now;
            continue;
        }
        println!(
            "step {s}{}: {} cells broken on the card",
            if divides { " (with a division)" } else { "" },
            bad.len()
        );
        // The same step on the judge, from the cells as they were.
        let mut judge = Reference::new(&p, &before);
        judge.step();
        let after = judge.snapshot()?;
        let on_judge = broken(&after);
        println!(
            "the judge, same step without division: {} cells broken",
            on_judge.len()
        );
        let i = *on_judge.first().or(bad.first()).ok_or("no broken cell")?;
        let me = before.get(i);
        println!("cell {i} before: {me:?}");
        let mut g = Gathered::default();
        for j in (0..before.count).filter(|&j| j != i) {
            interact(&me, &before.get(j), &p, &mut g);
        }
        println!("gathered: {g:?}");
        println!("judge's finish alone: {:?}", finish(&me, &g, &p));
        println!("card after: {:?}", now.get(i));
        return Ok(());
    }
    println!("no cell broke up to step {to}");
    Ok(())
}
