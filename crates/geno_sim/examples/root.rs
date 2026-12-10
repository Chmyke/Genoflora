//! Probe of the root on the judge: grows one seed cell and prints the root cut across at several
//! heights above its tip, with the way the auxin pumps point in each layer. It tells whether
//! auxin goes down the middle of the root and back up its outside (the reverse fountain of a
//! real root, which keeps the auxin maximum narrow) or funnels down everywhere.
//! Usage: cargo run --release -p geno_sim --example root -- <steps> [capacity=4096]
//!        [any parameter of the genome, as name=value]

use geno_sim::checks::{pumps_across, run};
use geno_sim::rules::{Gathered, interact, pulls};
use geno_sim::{Cells, Engine, Params, Reference};

/// Heights above the root tip of the slabs read (a last one is read at mid-depth), their
/// thickness, and how far from the axis they are read.
const HEIGHTS: [f32; 3] = [1.0, 4.0, 8.0];
const THICK: f32 = 2.0;
const LAYERS: usize = 16;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let steps: u32 = args.get(1).map_or(Ok(20_000), |s| s.parse())?;
    let mut p = Params::default();
    let mut capacity = 1 << 12;
    for arg in args.iter().skip(2) {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "capacity" => capacity = value.parse()?,
            _ => p.set(key, value)?,
        }
    }
    let mut sim = Reference::new(&p, &Cells::seed(&p, capacity, 1.0));
    // Stops short of a full tissue: a full one no longer divides, which is another plant.
    let mut done = 0;
    while done < steps && sim.snapshot()?.count < capacity * 9 / 10 {
        run(&mut sim, 500, Some(p.divide_every));
        done += 500;
    }
    let cells = sim.snapshot()?;
    let in_soil = |q: &[f32; 4]| geno_sim::soil::share(&p, &q[..3]) >= 0.5;
    let soil: Vec<&[f32; 4]> = cells.alive().iter().filter(|q| in_soil(q)).collect();
    let Some(tip) = soil.iter().min_by(|a, b| a[1].total_cmp(&b[1])) else {
        println!("step {done}: {} cells, no root", cells.count);
        return Ok(());
    };
    let depth = p.surface - tip[1];
    let air: Vec<&[f32; 4]> = cells.alive().iter().filter(|q| !in_soil(q)).collect();
    let height = air.iter().map(|q| q[1]).fold(p.surface, f32::max) - p.surface;
    println!("stem: {} cells in the air, {height:.1} high", air.len());
    println!(
        "step {done}: {} cells, {} in the soil, root {depth:.1} deep",
        cells.count,
        soil.len()
    );
    for above in HEIGHTS.into_iter().chain([0.5 * depth]) {
        println!("across the root {above:.0} above its tip, from its axis outward");
        println!("  layer cells youth auxin pumps_up pumps_out");
        let cut = pumps_across(&cells, &p, [tip[0], tip[1], tip[2]], above, THICK, LAYERS);
        for (layer, f) in cut.iter().enumerate().filter(|(_, f)| f.cells > 0) {
            println!(
                "  {layer:>5} {:>5} {:>5.2} {:>6.2} {:>8.2} {:>9.2}",
                f.cells, f.youth, f.auxin, f.up, f.out
            );
        }
        println!(
            "  what moves the pumps there: layer skin pumps flow flow_up flow_out richer_up richer_out along_up grains_up"
        );
        let drawn = pulls_across(&cells, &p, [tip[0], tip[1], tip[2]], above);
        for (layer, d) in drawn.iter().enumerate().filter(|(_, d)| d.cells > 0) {
            let n = d.cells as f32;
            println!(
                "  {layer:>5} {:>4.2} {:>5.2} {:>6.3} {:>6.2} {:>6.2} {:>6.2} {:>6.2} {:>6.2} {:>6.2}",
                d.skin / n,
                d.pumps / n,
                d.flow / n,
                d.flow_up / n,
                d.flow_out / n,
                d.richer_up / n,
                d.richer_out / n,
                d.along_up / n,
                d.grains_up / n
            );
        }
        let [inner, outer] = fountain(&cells, &p, [tip[0], tip[1], tip[2]], above);
        println!(
            "  fountain: inner half, {} cells, pumps_up {:.2}, auxin {:.2}; skin, {} cells, pumps_up {:.2}, auxin {:.2}",
            inner.0, inner.1, inner.2, outer.0, outer.1, outer.2
        );
    }
    Ok(())
}

/// Skin identity (`Cell::skin`) from which a cell is read as the skin of the root.
const SKIN: f32 = 0.5;

/// The reverse fountain in two numbers, on the same slab as `checks::pumps_across`: for the cells
/// nearer its axis than half the way to the farthest one, then for its skin cells, how many they
/// are, how far their pumps point up on average (1 straight up, -1 straight down) and their mean
/// auxin. A fountain reads below zero inside and above zero in the skin.
fn fountain(c: &Cells, p: &Params, tip: [f32; 3], above: f32) -> [(usize, f32, f32); 2] {
    let up = |v: &[f32]| -> f32 { -(0..3).map(|k| v[k] * p.gravity[k]).sum::<f32>() };
    let height = |q: &[f32; 4]| up(&[q[0] - tip[0], q[1] - tip[1], q[2] - tip[2]]);
    let slab: Vec<usize> = (0..c.count)
        .filter(|&i| (height(&c.pr[i]) - above).abs() <= 0.5 * THICK)
        .collect();
    let n = slab.len().max(1) as f32;
    let centre = [0, 1, 2].map(|k| slab.iter().map(|&i| c.pr[i][k]).sum::<f32>() / n);
    let far = |i: usize| {
        let d = [0, 1, 2].map(|k| c.pr[i][k] - centre[k]);
        let along = up(&d);
        (d.iter().map(|v| v * v).sum::<f32>() - along * along)
            .max(0.0)
            .sqrt()
    };
    let widest = slab.iter().map(|&i| far(i)).fold(0.0, f32::max);
    let mean = |of: &dyn Fn(usize) -> bool| {
        let cells: Vec<usize> = slab.iter().copied().filter(|&i| of(i)).collect();
        let n = cells.len().max(1) as f32;
        let pumps = cells.iter().map(|&i| up(&c.pin[i][..3])).sum::<f32>() / n;
        let auxin = cells.iter().map(|&i| c.h[i][0] / c.pr[i][3].powi(3)).sum::<f32>() / n;
        (cells.len(), pumps, auxin)
    };
    [mean(&|i| far(i) < 0.5 * widest), mean(&|i| c.get(i).skin >= SKIN)]
}

/// What moves the pumps of the cells of one layer, summed over them: how far they are skin, how
/// polarised each is (the length of its polarity: far above the mean `pumps_up` and `pumps_out`,
/// the cells pump hard but not the same way), the
/// auxin flowing through them (a concentration per step) and its direction (up, away from the
/// axis), and the pulls on their pumps (`rules::pulls`): toward the richer neighbours (up, away
/// from the axis), along the flow (up), by the heavy grains (up, so below zero).
#[derive(Clone, Copy, Default)]
struct Drawn {
    cells: usize,
    skin: f32,
    pumps: f32,
    flow: f32,
    flow_up: f32,
    flow_out: f32,
    richer_up: f32,
    richer_out: f32,
    along_up: f32,
    grains_up: f32,
}

/// The same slab and layers as `checks::pumps_across`, read for what moves the pumps.
fn pulls_across(c: &Cells, p: &Params, tip: [f32; 3], above: f32) -> Vec<Drawn> {
    let up = |v: &[f32]| -> f32 { -(0..3).map(|k| v[k] * p.gravity[k]).sum::<f32>() };
    let height = |q: &[f32; 4]| up(&[q[0] - tip[0], q[1] - tip[1], q[2] - tip[2]]);
    let slab: Vec<usize> = (0..c.count)
        .filter(|&i| (height(&c.pr[i]) - above).abs() <= 0.5 * THICK)
        .collect();
    let n = slab.len().max(1) as f32;
    let centre = [0, 1, 2].map(|k| slab.iter().map(|&i| c.pr[i][k]).sum::<f32>() / n);
    let mut out = vec![Drawn::default(); LAYERS];
    for &i in &slab {
        let me = c.get(i);
        let d = [0, 1, 2].map(|k| me.pr[k] - centre[k]);
        let along = up(&d);
        let aside = [0, 1, 2].map(|k| d[k] + along * p.gravity[k]);
        let far = aside.iter().map(|a| a * a).sum::<f32>().sqrt();
        let Some(layer) = out.get_mut((far / p.r_div) as usize) else {
            continue;
        };
        let outward = |v: &[f32; 3]| (0..3).map(|k| v[k] * aside[k]).sum::<f32>() / far.max(1e-6);
        let mut g = Gathered::default();
        for j in (0..c.count).filter(|&j| j != i) {
            interact(&me, &c.get(j), p, &mut g);
        }
        let volume = me.pr[3].powi(3);
        let [richer, flow, grains] = pulls(&g, p, me.h[0] / volume);
        let strength = g.flux.iter().map(|f| f * f).sum::<f32>().sqrt();
        layer.cells += 1;
        layer.skin += me.skin;
        layer.pumps += me.pin[..3].iter().map(|q| q * q).sum::<f32>().sqrt();
        layer.flow += strength / volume;
        layer.flow_up += up(&g.flux) / strength.max(1e-12);
        layer.flow_out += outward(&g.flux) / strength.max(1e-12);
        layer.richer_up += up(&richer);
        layer.richer_out += outward(&richer);
        layer.along_up += up(&flow);
        layer.grains_up += up(&grains);
    }
    out
}
