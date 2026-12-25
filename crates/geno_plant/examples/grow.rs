//! Grows a plant and prints its report as it goes.
//! Usage: grow [steps=1000] [every=100] [gene=value ...]

use geno_plant::{Genome, Plant, measure::report};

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
    for s in 0..=steps {
        if s.is_multiple_of(every.max(1)) {
            println!("{}", report(&p));
        }
        if p.is_too_big() {
            return Err(format!("stopped at step {s}: {} cells", p.tissue.len()));
        }
        p.step();
    }
    Ok(())
}
