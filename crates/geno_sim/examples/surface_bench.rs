//! Surface bench of the shoot tip (step 1, frozen dome): do the auxin rules of the judge, alone on
//! the skin, make spots that lie apart and hold? See docs/Banc de surface.md.
//! The tissue is a single layer of skin cells laid on a dome over a short cylinder, standing in
//! the air: no growth, no force, no division, no gravity, no relay; auxin made evenly, then moved
//! by diffusion and pumps by the very rules of the judge (`rules::interact`, `rules::finish`).
//! It starts nearly even (a hair of noise from the seed) with unpolarised pumps.
//! Usage: cargo run --release -p geno_sim --example surface_bench -- <steps> <every> <radius>
//!        <height> [gap=1.3] [any parameter of the genome, as name=value]
//! `radius` and `height` are in cell diameters, `gap` in radii. Prints, every `every` steps, the
//! auxin patches of the sheet (`checks::patches`; the local maxima of `checks::spots` too), their
//! spacing and the share held since the last print, then the verdict of the criterion of step 1.

use geno_sim::checks::{EDGE, SHEET_GAP, Spot, frozen_skin, held, patches, skin_dome, spacing, spots};
use geno_sim::{Engine, Reference};

/// How far a spot may move between two prints and still count as held, in radii.
const HELD_WITHIN: f32 = 1.5;

// Criterion of step 1 (docs/Banc de surface.md), read on the last two prints.
const MIN_SPOTS: usize = 3;
const MIN_MEAN_SIZE: f32 = 3.0;
const MAX_SPREAD: f32 = 0.3;
const MIN_HELD: f32 = 0.8;

/// What one print reads: how many spots, their mean size, their spacing, the share held.
struct Reading {
    spots: usize,
    size: f32,
    gaps: Option<(f32, f32)>,
    held: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let steps: u32 = args.get(1).map_or(Ok(6000), |s| s.parse())?;
    let every: u32 = args.get(2).map_or(Ok(1000), |s| s.parse())?.max(1);
    let radius: f32 = args.get(3).map_or(Ok(6.0), |s| s.parse())?;
    let height: f32 = args.get(4).map_or(Ok(4.0), |s| s.parse())?;
    let mut p = frozen_skin(geno_sim::Params::default());
    let mut gap = SHEET_GAP;
    for arg in args.iter().skip(5) {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "gap" => gap = value.parse()?,
            _ => p.set(key, value)?,
        }
    }
    let r = 1.0_f32;
    let (big, tall) = (2.0 * r * radius, 2.0 * r * height);
    let top = p.surface + 40.0 + tall + big;
    let centre = top - big;
    let cells = skin_dome(&p, r * gap, r, big, tall, centre);
    println!(
        "{} skin cells on a dome of radius {big:.1} over a cylinder {tall:.1} high",
        cells.count
    );
    let mut sim = Reference::new(&p, &cells);
    let mut last: Vec<Spot> = Vec::new();
    let mut history: Vec<Reading> = Vec::new();
    let mut done = 0;
    while done < steps {
        for _ in 0..every.min(steps - done) {
            sim.step();
        }
        done += every.min(steps - done);
        let now = sim.snapshot()?;
        let bottom = centre - tall + EDGE * r;
        let maxima = spots(&now, &p, |i| now.pr[i][1] > bottom).1.len();
        let (mean, found) = patches(&now, &p, |i| now.pr[i][1] > bottom);
        let sizes: Vec<usize> = found.iter().map(|s| s.size).collect();
        let mean_size = sizes.iter().sum::<usize>() as f32 / sizes.len().max(1) as f32;
        let gaps = spacing(&found);
        let kept = held(&last, &found, HELD_WITHIN * r);
        let strongest = found.first().map_or(0.0, |s| s.over_mean);
        let polar = (0..now.count)
            .map(|i| {
                let q = now.pin[i];
                (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt()
            })
            .sum::<f32>()
            / now.count.max(1) as f32;
        println!(
            "step {done:>6}: mean auxin {mean:.3}, polarity {polar:.2}, {maxima} maxima, {} patches, mean size {mean_size:.1}, sizes {sizes:?}, strongest {strongest:.1} x mean, spacing {}, held {kept:.2}",
            found.len(),
            gaps.map_or("-".into(), |(g, s)| format!("{g:.1} (spread {s:.2})"))
        );
        // Whether the spots sit where the sheet is crowded: neighbours per cell, over the sheet
        // read and over the spots.
        let crowd = |i: usize| {
            let me = now.get(i);
            (0..now.count)
                .filter(|&j| {
                    let mut g = geno_sim::rules::Gathered::default();
                    j != i && {
                        geno_sim::rules::interact(&me, &now.get(j), &p, &mut g);
                        g.neighbours > 0.0
                    }
                })
                .count() as f32
        };
        let read: Vec<usize> = (0..now.count).filter(|&i| now.pr[i][1] > bottom).collect();
        let over = |of: &[usize]| of.iter().map(|&i| crowd(i)).sum::<f32>() / of.len().max(1) as f32;
        let at_spots: Vec<usize> = found.iter().map(|s| s.cell).collect();
        println!(
            "             neighbours per cell: {:.2} over the sheet, {:.2} over the spots",
            over(&read),
            over(&at_spots)
        );
        let depths: Vec<String> = found.iter().map(|s| format!("{:.1}", top - s.at[1])).collect();
        println!("             patch depths under the summit: {}", depths.join(" "));
        history.push(Reading {
            spots: found.len(),
            size: mean_size,
            gaps,
            held: kept,
        });
        last = found;
    }
    let tail = &history[history.len().saturating_sub(2)..];
    let ok = tail.len() == 2
        && tail.iter().all(|r| {
            r.spots >= MIN_SPOTS && r.size >= MIN_MEAN_SIZE && r.gaps.is_some_and(|(_, s)| s <= MAX_SPREAD)
        })
        && tail[1].held >= MIN_HELD;
    println!(
        "criterion of step 1 (>= {MIN_SPOTS} patches of >= {MIN_MEAN_SIZE} cells on average, spacing spread <= {MAX_SPREAD}, >= {MIN_HELD} held, on the last two prints): {}",
        if ok { "MET" } else { "NOT MET" }
    );
    Ok(())
}
