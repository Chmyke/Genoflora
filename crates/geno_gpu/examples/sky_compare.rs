//! Probe: grows a plant on the GPU, then lights the same cells two ways and compares them band by
//! band down from the top: the sky through the whole plant (`canopy`, what the engine uses) and
//! the shade of the direct neighbours only (the model it replaced: each neighbour adds how
//! squarely it sits above, the light is divided by e^shade per unit of that).
//! Columns: band (cell diameters under the top), cells, mean light and share of cells lit above
//! one half by the sky, the same by the neighbours, then the same for the skin of the band only.
//! Usage: cargo run --release -p geno_gpu --example sky_compare -- <steps> [capacity=16384]
//!        [any parameter of the genome, as name=value]
use geno_gpu::{Adapter, GpuSim};
use geno_sim::checks::{light_on, run};
use geno_sim::rules::{Gathered, interact, skin};
use geno_sim::{Cells, Engine, Params, soil};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let steps: u32 = args.get(1).map_or(Ok(8000), |s| s.parse())?;
    let mut p = Params::default();
    let mut capacity = 1 << 14;
    for arg in args.iter().skip(2) {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "capacity" => capacity = value.parse()?,
            _ => p.set(key, value)?,
        }
    }
    let mut sim = GpuSim::new(&p, &Cells::seed(&p, capacity, 1.0), Adapter::Hardware)?;
    run(&mut sim, steps, Some(p.divide_every));
    let c = sim.snapshot()?;
    let sky = light_on(&c, &p);
    let n = c.count;
    let mut old = vec![0.0f32; n];
    let mut skins = vec![0.0f32; n];
    for i in 0..n {
        let me = c.get(i);
        let mut all = Gathered::default();
        let mut cover = 0.0f32;
        for j in (0..n).filter(|&j| j != i) {
            let other = c.get(j);
            let mut g = Gathered::default();
            interact(&me, &other, &p, &mut g);
            if g.neighbours == 0.0 {
                continue;
            }
            interact(&me, &other, &p, &mut all);
            let dv: Vec<f32> = (0..3).map(|k| me.pr[k] - other.pr[k]).collect();
            let d = dv.iter().map(|v| v * v).sum::<f32>().sqrt();
            cover += ((0..3).map(|k| dv[k] / d * p.gravity[k]).sum::<f32>()).max(0.0);
        }
        old[i] = soil::light(&p, &me.pr) * (-p.shade * cover).exp();
        skins[i] = skin(&all);
    }
    let height = |i: usize| -(0..3).map(|k| c.pr[i][k] * p.gravity[k]).sum::<f32>();
    let top = (0..n).map(height).fold(f32::MIN, f32::max);
    let band = |i: usize| ((top - height(i)) / (2.0 * p.r_div)) as usize;
    println!("cells {n}, top {top:.1}");
    println!("band cells sky_mean sky_lit old_mean old_lit | skin: cells sky_mean old_mean");
    for b in 0..16 {
        let ids: Vec<usize> = (0..n).filter(|&i| band(i) == b).collect();
        if ids.is_empty() {
            continue;
        }
        let stat = |l: &[f32], ids: &[usize]| {
            let m = ids.iter().map(|&i| l[i]).sum::<f32>() / ids.len().max(1) as f32;
            let lit = ids.iter().filter(|&&i| l[i] > 0.5).count() as f32 / ids.len().max(1) as f32;
            (m, lit)
        };
        let (sm, sl) = stat(&sky, &ids);
        let (om, ol) = stat(&old, &ids);
        let skin_ids: Vec<usize> = ids.iter().copied().filter(|&i| skins[i] > 0.4).collect();
        let (ssm, _) = stat(&sky, &skin_ids);
        let (osm, _) = stat(&old, &skin_ids);
        println!(
            "{b:4} {:5} {sm:.3} {sl:.2} {om:.3} {ol:.2} | {:5} {ssm:.3} {osm:.3}",
            ids.len(),
            skin_ids.len()
        );
    }
    Ok(())
}
