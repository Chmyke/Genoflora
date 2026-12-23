//! Grows a plant and prints its report as it goes.
//! Usage: grow [steps=1000] [every=100] [gene=value ...]

use geno_plant::{Genome, Plant, measure::report};
use std::time::Instant;

fn main() -> Result<(), String> {
    let (mut g, mut steps, mut every) = (Genome::default(), 1000u32, 100u32);
    for arg in std::env::args().skip(1) {
        let (name, value) = arg.split_once('=').ok_or("expected name=value")?;
        match name {
            "steps" => steps = value.parse().map_err(|_| "steps")?,
            "every" => every = value.parse().map_err(|_| "every")?,
            _ => g.set(name, value)?,
        }
    }
    let mut p = Plant::seed(g);
    let clock = Instant::now();
    for s in 0..=steps {
        if s % every == 0 {
            let r = report(&p);
            let a = p.tissue.cells.iter().filter(|c| c.skin && c.shoot && c.organ < 0.5 && c.stem > g.stem_leave).map(|c| c.auxin).fold(0.0, f32::max);
            let f = p.tissue.cells.iter().filter(|c| c.shoot).map(|c| c.stem).fold(0.0, f32::max);
            let y = p.tissue.cells.iter().filter(|c| c.shoot && c.organ < 0.5 && c.stem > g.stem_leave).count();
            println!(
                "{s:5} {:6.1}s cells {:6} top {:6.1} bottom {:7.1} centre {:?} in {:?} walls {} strain {:.3} stalk {:.0}x{:.1}x{:.1} sugar {:.0} auxin {a:.2} stem {f:.2} young {y}",
                clock.elapsed().as_secs_f32(), r.cells, r.top, r.bottom, r.centre, r.spots, r.most_walls, r.strain, r.stalk.x, r.stalk.y, r.stalk.z, p.sugar
            );
            let list: Vec<String> = r.organs.iter().filter(|o| o.cells > 30).map(|o| format!("{}:{}({:.0}x{:.0}x{:.1})", o.label, o.cells, o.size.x, o.size.y, o.size.z)).collect();
            println!("       {}", list.join(" "));
            if r.cells > 100_000 {
                break;
            }
        }
        p.step();
    }
    Ok(())
}
