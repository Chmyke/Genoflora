//! Grows a plant and prints its report as it goes.
//! Usage: grow [tip] [steps=1000] [every=100] [gene=value ...]
//!        tip: a shoot tip alone, in the light, instead of a seed

use geno_plant::{
    Genome, Plant,
    measure::{Motion, report},
};

fn main() -> Result<(), String> {
    let (mut g, mut steps, mut every) = (Genome::default(), 1000u32, 100u32);
    let mut start: fn(Genome) -> Plant = Plant::seed;
    for arg in std::env::args().skip(1) {
        if arg == "tip" {
            start = Plant::tip;
            continue;
        }
        let (name, value) = arg.split_once('=').ok_or("expected name=value")?;
        match name {
            "steps" => steps = value.parse().map_err(|_| "steps")?,
            "every" => every = value.parse().map_err(|_| "every")?,
            _ => g.set(name, value)?,
        }
    }
    let mut p = start(g);
    let mut motion = Motion::default();
    for s in 0..=steps {
        if s.is_multiple_of(every.max(1)) {
            println!("{} | {}", report(&p), motion.told());
        }
        if p.is_too_big() {
            return Err(format!("stopped at step {s}: {} cells", p.tissue.len()));
        }
        p.step();
        motion.watch(&p);
    }
    // One number for the whole shape: the same number, the same plant to the last bit.
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for v in p.tissue.pos.iter().flat_map(|p| p.to_array()) {
        h = (h ^ u64::from(v.to_bits())).wrapping_mul(0x100_0000_01b3);
    }
    println!("bits {h:016x}");
    Ok(())
}
