//! Film of one division, without a window: grows the seed cell until a plate starts to cross it,
//! then saves one picture per step until the daughters are round again.
//!
//! Usage: cargo run --release -p geno_view --example division -- <folder> [mode=1..8]
//!        [after=40] [parameter=value]
//!
//! The pictures are `<folder>/frame_000.png` and on; a GIF is made from them outside.

use geno_gpu::{Adapter, GpuSim};
use geno_sim::shape::PLATE;
use geno_sim::{Cells, Engine, Params};
use geno_view::{Camera, Look, Mode, Renderer, STILL, png, still};

type Failure = Box<dyn std::error::Error>;

/// Most steps to wait for the first plate.
const PATIENCE: u32 = 50_000;

fn main() -> Result<(), Failure> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let folder = args.first().ok_or("missing output folder")?;
    let (mut mode, mut after) = (Mode::Youth, 40u32);
    let mut p = Params::default();
    for arg in &args[1..] {
        match arg.split_once('=') {
            Some(("mode", v)) => {
                let n: usize = v.parse()?;
                mode = *Mode::ALL.get(n.wrapping_sub(1)).ok_or("mode goes from 1 to 8")?;
            }
            Some(("after", v)) => after = v.parse()?,
            Some((name, v)) => p.set(name, v)?,
            None => return Err(format!("unknown argument {arg}").into()),
        }
    }
    std::fs::create_dir_all(folder)?;
    let mut sim = GpuSim::new(&p, &Cells::seed(&p, 64, 1.0), Adapter::Hardware)?;
    let engaged = |sim: &mut GpuSim| -> Result<bool, Failure> {
        Ok(sim.snapshot()?.shapes().iter().any(|s| s[PLATE] >= 0.0))
    };
    let mut waited = 0;
    while !engaged(&mut sim)? {
        sim.step();
        sim.divide();
        waited += 1;
        if waited >= PATIENCE {
            return Err("no plate in sight".into());
        }
    }
    let renderer = Renderer::new(sim.device(), STILL);
    // Close up on the seed cell: the framing of a plant keeps a margin a cell would drown in.
    let mut camera = Camera::framing(1.5, 1.5);
    camera.distance *= 0.3;
    // Seen from the side of the plate, so the two daughters stand side by side.
    camera.yaw += std::f32::consts::FRAC_PI_2;
    camera.pitch = 0.0;
    let look = Look {
        mode,
        ..Look::new(camera)
    };
    let (width, height) = (480, 480);
    let mut frame = 0;
    let mut cut_at = None;
    while cut_at.is_none_or(|at| frame < at + after) {
        let rgba = still(&mut sim, &renderer, &p, &look, width, height)?;
        std::fs::write(
            format!("{folder}/frame_{frame:03}.png"),
            png::encode(width, height, &rgba),
        )?;
        sim.step();
        sim.divide();
        frame += 1;
        if cut_at.is_none() && sim.snapshot()?.count > 1 {
            cut_at = Some(frame);
        }
        if frame > 2000 {
            return Err("the plate never reached the rim".into());
        }
    }
    println!(
        "{folder}: plate seen after {waited} steps, cut at frame {}, {frame} frames",
        cut_at.unwrap_or(0)
    );
    Ok(())
}
