//! Probe: grows one seed cell on the GPU and prints, at every snapshot, the numbers that tell
//! whether it looks like a plant: how slender the stem and the root are, how many young foci the
//! air holds and how big, how much younger the young cells are than the others (a tip that only
//! stands a hair above the dividing threshold is no tip), and for the highest focus how youth and
//! hormones change from its centre to its edge; then the same, layer by layer, going down under
//! the highest cell and across the stem at three depths (where the relay is made, where it is
//! found, where the cells are young: a tip is a place, a stem held at the threshold is not).
//! Under each line: the silhouette of the stem and of the root in slices, and whether the mature
//! cells of the stem kept their neighbours (cells of a plant never slide past each other), and how
//! many cells are crossing a plate, waiting long for it, or still show a flat face.
//! Last, the root across at four heights above its tip: youth, auxin and which way the auxin
//! pumps point (in a real root auxin goes down the middle and back up the outside).
//! Columns: step, cells, cells in the air, stem height, stem width (twice the root mean square
//! distance to its axis), root depth, root width, foci of six cells or more, biggest focus, top
//! focus (size, height, distance to the axis), mean youth of the young and of the other cells
//! in the air.
//! Usage: cargo run --release -p geno_gpu --example report -- <steps> <snapshots>
//!        [capacity=16384] [profile=0] [seed_relay=0] [any parameter of the genome, as name=value]
//! `profile=1` prints the centre-to-edge profile at every snapshot, not only at the last.
//! `seed_relay` is the relay the seed cell holds at first (an embryo already carries its tip).
use geno_gpu::{Adapter, GpuSim};
use geno_sim::checks::{
    Layer, across, budget, exposure, foci, heading, kept_neighbours, length_over_width, long_axis, patch,
    peaks, profile, pulls_on, pumps_across, reads_as_skin, run, skin_ties, stress, under,
};
use geno_sim::shape::PLATE;
use geno_sim::{Cells, Engine, Params};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let steps: u32 = args.get(1).map_or(Ok(30_000), |s| s.parse())?;
    let shots: u32 = args.get(2).map_or(Ok(30), |s| s.parse())?;
    let mut p = Params::default();
    let mut capacity = 1 << 14;
    let mut every_profile = false;
    let mut seed_relay = 0.0_f32;
    for arg in args.iter().skip(3) {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "capacity" => capacity = value.parse()?,
            "profile" => every_profile = value != "0",
            "seed_relay" => seed_relay = value.parse()?,
            _ => p.set(key, value)?,
        }
    }
    let mut seed = Cells::start(&p, capacity, 1.0)?;
    // The relay a seed starts with sits in its shoot tip: the round seed's one cell, or the cells
    // of the embryo's shoot tip.
    for i in 0..seed.count {
        if seed.count == 1 || seed.origin[i] == geno_sim::embryo::SHOOT_TIP {
            seed.h[i][geno_sim::cells::RELAY] = seed_relay;
        }
    }
    let mut sim = GpuSim::new(&p, &seed, Adapter::Hardware)?;
    println!(
        "step cells air height width root_depth root_width foci biggest top_size top_height top_off_axis youth_young youth_other"
    );
    for shot in 1..=shots {
        // Do the mature cells of the stem slide past each other? Their neighbours a little before
        // the snapshot, against their neighbours at the snapshot.
        let watched = SLIDE_STEPS.min(steps / shots);
        run(&mut sim, steps / shots - watched, Some(p.divide_every));
        let earlier = sim.snapshot()?;
        run(&mut sim, watched, Some(p.divide_every));
        let cells = sim.snapshot()?;
        let mature_stem = |c: &Cells, i: usize| {
            geno_sim::soil::share(&p, &c.pr[i][..3]) < 0.5 && c.youth[i] <= geno_sim::params::YOUNG
        };
        let kept = kept_neighbours(&earlier, &cells, &p, mature_stem);
        let in_air = |q: &[f32; 4]| geno_sim::soil::share(&p, &q[..3]) < 0.5;
        let air: Vec<&[f32; 4]> = cells.alive().iter().filter(|q| in_air(q)).collect();
        let height = air.iter().map(|q| q[1]).fold(p.surface, f32::max) - p.surface;
        let n = air.len().max(1) as f32;
        let axis = [0, 2].map(|k| air.iter().map(|q| q[k]).sum::<f32>() / n);
        let found = foci(&cells, &p, in_air);
        let top = found
            .iter()
            .filter(|f| f.cells >= 3)
            .max_by(|a, b| a.centre[1].total_cmp(&b.centre[1]));
        let (size, at, off) = top.map_or((0, 0.0, 0.0), |f| {
            (
                f.cells,
                f.centre[1] - p.surface,
                (f.centre[0] - axis[0]).hypot(f.centre[2] - axis[1]),
            )
        });
        // Twice the root mean square distance of some cells to their own vertical axis.
        let width = |part: &[&[f32; 4]]| {
            let n = part.len().max(1) as f32;
            let mid = [0, 2].map(|k| part.iter().map(|q| q[k]).sum::<f32>() / n);
            let sum: f32 = part
                .iter()
                .map(|q| (q[0] - mid[0]).powi(2) + (q[2] - mid[1]).powi(2))
                .sum();
            2.0 * (sum / n).sqrt()
        };
        let soil: Vec<&[f32; 4]> = cells.alive().iter().filter(|q| !in_air(q)).collect();
        let depth = p.surface - soil.iter().map(|q| q[1]).fold(p.surface, f32::min);
        let mean_youth = |young: bool| {
            let kept: Vec<f32> = (0..cells.count)
                .filter(|&i| in_air(&cells.pr[i]) && (cells.youth[i] > geno_sim::params::YOUNG) == young)
                .map(|i| cells.youth[i])
                .collect();
            kept.iter().sum::<f32>() / kept.len().max(1) as f32
        };
        println!(
            "{:>6} {:>6} {:>5} {height:>5.1} {:>5.1} {depth:>5.1} {:>5.1} {:>3} {:>4} {size:>4} {at:>5.1} {off:>5.1} {:>4.2} {:>4.2}",
            shot * (steps / shots),
            cells.count,
            air.len(),
            width(&air),
            width(&soil),
            found.iter().filter(|f| f.cells >= 6).count(),
            found.first().map_or(0, |f| f.cells),
            mean_youth(true),
            mean_youth(false),
        );
        // The cells that have switched on a new organ: how many near the summit, lower on the
        // stem and in the soil, and how far the first lie from the axis of the stem on average.
        let budding: Vec<&[f32; 4]> = (0..cells.count)
            .filter(|&i| cells.bud[i] >= BUD_ON)
            .map(|i| &cells.pr[i])
            .collect();
        if !budding.is_empty() {
            let summit = p.surface + height;
            let near: Vec<&&[f32; 4]> = budding
                .iter()
                .filter(|q| in_air(q) && summit - q[1] < PEAK_REACH)
                .collect();
            let off = near
                .iter()
                .map(|q| (q[0] - axis[0]).hypot(q[2] - axis[1]))
                .sum::<f32>();
            println!(
                "  new organ switched on: {} cells within {PEAK_REACH:.0} of the summit ({:.1} from the axis on average), {} lower on the stem, {} in the soil",
                near.len(),
                off / near.len().max(1) as f32,
                budding.iter().filter(|q| in_air(q)).count() - near.len(),
                budding.iter().filter(|q| !in_air(q)).count(),
            );
        }
        // What a young skin cell senses, by place: whatever tells the flank of the shoot tip from
        // another young skin has to show here.
        let summit = p.surface + height;
        println!("  young skin, cells/auxin/light/cytokinin/relay/restraint/reserve (as concentrations):");
        print_young_skin(&cells, "near the summit", |q| {
            in_air(q) && summit - q[1] < PEAK_REACH
        });
        print_young_skin(&cells, "lower on the stem", |q| {
            in_air(q) && summit - q[1] >= PEAK_REACH
        });
        print_young_skin(&cells, "in the soil", |q| !in_air(q));
        let dose = |c: &Cells, i: usize| c.h[i][0] / c.pr[i][3].powi(3);
        // Which way the pumps of the tip point: how polarised its cells are, how far down their
        // pumps point and how far away from the axis of the stem, in its skin and inside.
        for (name, want_skin) in [("skin", true), ("inside", false)] {
            let part: Vec<usize> = (0..cells.count)
                .filter(|&i| {
                    let q = &cells.pr[i];
                    in_air(q) && summit - q[1] < TIP_REACH && (cells.skin[i] >= SKIN_IDENTITY) == want_skin
                })
                .collect();
            let n = part.len().max(1) as f32;
            let mean = |of: &dyn Fn(usize) -> f32| part.iter().map(|&i| of(i)).sum::<f32>() / n;
            let outward = |i: usize| {
                let (x, z) = (cells.pr[i][0] - axis[0], cells.pr[i][2] - axis[1]);
                let r = x.hypot(z).max(1e-6);
                (cells.pin[i][0] * x + cells.pin[i][2] * z) / r
            };
            println!(
                "  pumps of the tip, {name}: {} cells, polarised {:.2}, pointing down {:.2}, outward {:.2}, auxin {:.2}",
                part.len(),
                mean(&|i| (0..3).map(|k| cells.pin[i][k].powi(2)).sum::<f32>().sqrt()),
                mean(&|i| (0..3).map(|k| cells.pin[i][k] * p.gravity[k]).sum::<f32>()),
                mean(&outward),
                mean(&|i| dose(&cells, i)),
            );
            // What moves those pumps: one cell in a few is read (every pair is tested).
            if every_profile || shot == shots {
                let read: Vec<[f32; 4]> = part
                    .iter()
                    .step_by(PULLS_EVERY)
                    .map(|&i| pulls_on(&cells, &p, i))
                    .collect();
                let n = read.len().max(1) as f32;
                let pull = |k: usize| read.iter().map(|r| r[k]).sum::<f32>() / n;
                println!(
                    "    pulls on them, toward richer neighbours/along the flow/down/all together: {:.3}/{:.3}/{:.3}/{:.3}",
                    pull(0),
                    pull(1),
                    pull(2),
                    pull(3)
                );
            }
        }
        // Does an auxin peak last? The cells near the summit that are rich in auxin now, and what
        // the same cells held a little before (a cell keeps its index; its daughter gets a new one).
        let rich: Vec<usize> = (0..earlier.count)
            .filter(|&i| {
                let q = &cells.pr[i];
                in_air(q) && summit - q[1] < PEAK_REACH && dose(&cells, i) >= AUXIN_RICH
            })
            .collect();
        println!(
            "  cells rich in auxin near the summit: {}, of which {} already were {watched} steps before (they held {:.2} then, {:.2} now)",
            rich.len(),
            rich.iter().filter(|&&i| dose(&earlier, i) >= AUXIN_RICH).count(),
            rich.iter().map(|&i| dose(&earlier, i)).sum::<f32>() / rich.len().max(1) as f32,
            rich.iter().map(|&i| dose(&cells, i)).sum::<f32>() / rich.len().max(1) as f32,
        );
        // Where the root ends (its auxin peak) and which way that end heads: a root that senses
        // gravity turns down, however the seed lay.
        if let Some(end) = heading(&cells, |q| !in_air(q), HEADING_REACH) {
            let down: f32 = (0..3).map(|k| end.toward[k] * p.gravity[k]).sum();
            println!(
                "  root tip {:.1} deep, {:.1} aside of the seed, heading {:.0} degrees off the vertical",
                p.surface - end.tip[1],
                end.tip[0].hypot(end.tip[2]),
                down.clamp(-1.0, 1.0).acos().to_degrees()
            );
        }
        // The silhouette, in equal slices of the stem (from the soil up) and of the root (from the
        // soil down): width, share of young cells, mean cell radius, how much longer than wide
        // the cells are and how upright their long axis lies (1: along gravity).
        let slices = |from: f32, span: f32| {
            let mut out = String::new();
            for k in 0..SLICES {
                // How far along the organ a cell lies, from 0 at the soil surface to 1 at its end.
                let inside = |q: &[f32; 4]| {
                    let along = (q[1] - from) / span * SLICES as f32;
                    along >= k as f32 && along < (k + 1) as f32
                };
                let part: Vec<&[f32; 4]> = cells.alive().iter().filter(|q| inside(q)).collect();
                let members: Vec<usize> = (0..cells.count).filter(|&i| inside(&cells.pr[i])).collect();
                let n = members.len().max(1) as f32;
                let mean = |of: &dyn Fn(usize) -> f32| members.iter().map(|&i| of(i)).sum::<f32>() / n;
                let upright = |i: usize| {
                    long_axis(&cells.shape[i]).map_or(0.0, |a| {
                        (0..3).map(|k| a[k] as f32 * p.gravity[k]).sum::<f32>().abs()
                    })
                };
                out += &format!(
                    " {:>4.1}/{:<4.2}/{:<4.2}/{:<3.1}/{:<4.2}",
                    width(&part),
                    mean(&|i| f32::from(u8::from(cells.youth[i] > geno_sim::params::YOUNG))),
                    mean(&|i| cells.pr[i][3]),
                    mean(&|i| length_over_width(&cells.shape[i]) as f32),
                    mean(&upright),
                );
            }
            out
        };
        println!(
            "  stem from the soil up, width/young/radius/length over width/upright:{}",
            slices(p.surface, height + 0.01)
        );
        println!(
            "  root from the soil down, width/young/radius/length over width/upright:{}",
            slices(p.surface, -(depth + 0.01))
        );
        println!("  mature cells of the stem kept {kept:.2} of their neighbours over {watched} steps");
        // Plate mitosis: how many cells are crossing a plate, how many wait long for it (twice
        // the time a plate takes to cross a dividing cell), how many still show a flat face.
        let shapes = cells.shapes();
        let plates: Vec<f32> = shapes.iter().map(|s| s[PLATE]).filter(|&r| r >= 0.0).collect();
        let waiting = plates.iter().filter(|&&r| r > 2.0 * p.r_div).count();
        let faced = shapes.iter().filter(|s| geno_sim::cut::is_cut(s)).count();
        println!(
            "  plates: {} cells crossing one, {waiting} for long; {faced} cells with a flat face",
            plates.len()
        );
        // How the cells of the stem are pressed or pulled along the stem, around it and through
        // its skin, inside and in the skin: what a cell reads to know which way to lengthen.
        if every_profile || shot == shots {
            print_stress(&cells, &p, height);
        }
        let full = cells.count >= capacity * 97 / 100;
        if let Some(f) = top.filter(|_| every_profile || shot == shots || full) {
            println!(
                "  ring lit young auxin cytokinin restraint relay (rings one radius wide around the top focus)"
            );
            for (ring, r) in profile(&cells, f.centre, 8).iter().enumerate() {
                println!(
                    "  {ring:>4} {:>3} {:>5.2} {:>5.2} {:>9.2} {:>9.3} {:>5.2}",
                    r.cells, r.young, r.auxin, r.cytokinin, r.restraint, r.relay
                );
            }
        }
        // The highest cell, still under the soil before the stem is born: what the top of the
        // seedling holds then tells why a stem rises or not.
        let summit = cells.alive().iter().max_by(|a, b| a[1].total_cmp(&b[1]));
        if let Some(q) = summit.filter(|_| every_profile || shot == shots || full) {
            let top = [q[0], q[1], q[2]];
            println!("  under the summit, going down (cells within {UNDER_REACH} of its vertical)");
            print_layers(&under(&cells, &p, top, UNDER_REACH, UNDER_LAYERS));
            for depth in [ACROSS_NEAR, ACROSS_FAR, 0.5 * height] {
                println!("  across the stem {depth:.0} under the summit, from its axis outward");
                let layers = across(&cells, &p, top, depth, ACROSS_THICK, ACROSS_LAYERS);
                print_layers(&layers);
                // In a real shoot tip the centre holds more auxin than the flank around it.
                if depth == ACROSS_NEAR {
                    let filled: Vec<&Layer> = layers.iter().filter(|l| l.cells > 0).collect();
                    let third = filled.len() / 3;
                    let dose = |part: &[&Layer]| {
                        let n: usize = part.iter().map(|l| l.cells).sum();
                        part.iter().map(|l| l.auxin * l.cells as f32).sum::<f32>() / n.max(1) as f32
                    };
                    println!(
                        "  auxin of the tip {depth:.0} under the summit, inner third of its layers against outer third: {:.2} / {:.2}",
                        dose(&filled[..third]),
                        dose(&filled[filled.len() - third..])
                    );
                }
            }
            // Where auxin gathers on the skin near the summit: in a real shoot, each peak starts
            // an organ (a leaf), apart from the others.
            let near = |q: &[f32; 4]| in_air(q) && top[1] - q[1] < PEAK_REACH;
            let (mean, found) = peaks(&cells, &p, near);
            println!(
                "  auxin peaks on the skin within {PEAK_REACH:.0} of the summit (skin mean {mean:.3}): {}",
                found.len()
            );
            // Whether the skin holds together as a sheet: a skin cell with few skin neighbours is
            // a dead end where pumped auxin piles up (measured 2026-12-09 on the surface bench).
            let ties = skin_ties(&cells, &p, near, |j| reads_as_skin(&cells, &p, j));
            let mean_ties = |of: &[usize]| of.iter().sum::<usize>() as f32 / of.len().max(1) as f32;
            let all: Vec<usize> = ties.iter().map(|t| t.1).collect();
            let at_peaks: Vec<usize> = ties
                .iter()
                .filter(|t| {
                    let q = cells.pr[t.0];
                    found.iter().any(|k| k.at == [q[0], q[1], q[2]])
                })
                .map(|t| t.1)
                .collect();
            println!(
                "  skin neighbours per skin cell there: {:.2} over {} cells ({:.0} % with 2 or fewer), {:.2} over the peaks",
                mean_ties(&all),
                all.len(),
                100.0 * all.iter().filter(|&&n| n <= 2).count() as f32 / all.len().max(1) as f32,
                mean_ties(&at_peaks)
            );
            // The same, skin read as the identity cells carry (`Cell::skin`), not from where
            // their neighbours lie.
            let carried: Vec<usize> = skin_ties(&cells, &p, near, |j| cells.skin[j] > 0.5)
                .iter()
                .map(|t| t.1)
                .collect();
            println!(
                "  same, skin as the identity cells carry (above one half): {:.2} over {} cells ({:.0} % with 2 or fewer)",
                mean_ties(&carried),
                carried.len(),
                100.0 * carried.iter().filter(|&&n| n <= 2).count() as f32 / carried.len().max(1) as f32
            );
            // Why: whether the cells that carry the skin identity lie at the surface (their
            // neighbours on one side), how many neighbours they have in all, and how many of the
            // cells at the surface carry the identity.
            let carrying: Vec<usize> = (0..cells.count)
                .filter(|&j| near(&cells.pr[j]) && cells.skin[j] > 0.5)
                .collect();
            let surface: Vec<usize> = (0..cells.count)
                .filter(|&j| near(&cells.pr[j]) && reads_as_skin(&cells, &p, j))
                .collect();
            let all_ties = skin_ties(&cells, &p, near, |_| true);
            let total = |of: &[usize]| {
                of.iter()
                    .map(|j| all_ties.iter().find(|t| t.0 == *j).map_or(0, |t| t.1))
                    .sum::<usize>() as f32
                    / of.len().max(1) as f32
            };
            println!(
                "  skin identity: {} cells carry it, {:.0} % of them at the surface, {:.1} neighbours each in all; {:.0} % of the {} surface cells carry it",
                carrying.len(),
                100.0 * carrying.iter().filter(|&&j| reads_as_skin(&cells, &p, j)).count() as f32
                    / carrying.len().max(1) as f32,
                total(&carrying),
                100.0 * surface.iter().filter(|&&j| cells.skin[j] > 0.5).count() as f32
                    / surface.len().max(1) as f32,
                surface.len()
            );
            // The same read from the walls that face nothing (`rules::exposed`, what makes a
            // cell become skin from `skin_half` on): how the carriers split, and the ties of the
            // open cells among themselves.
            let open = |j: usize| exposure(&cells, &p, j) >= p.skin_half;
            let bands = [0.0, 0.1, 0.2, 0.3, 0.5, 2.0];
            let split: Vec<String> = bands
                .windows(2)
                .map(|w| {
                    let n = carrying
                        .iter()
                        .filter(|&&j| (w[0]..w[1]).contains(&exposure(&cells, &p, j)))
                        .count();
                    format!("{:.1}-{:.1}: {n}", w[0], w[1])
                })
                .collect();
            let open_ties: Vec<usize> = skin_ties(&cells, &p, near, open).iter().map(|t| t.1).collect();
            println!(
                "  carriers by open walls [{}]; open cells (>= {:.2}): {}, {:.2} open neighbours each ({:.0} % with 2 or fewer)",
                split.join(", "),
                p.skin_half,
                open_ties.len(),
                mean_ties(&open_ties),
                100.0 * open_ties.iter().filter(|&&n| n <= 2).count() as f32 / open_ties.len().max(1) as f32
            );
            // How far apart open cells lie: for each, the gaps to its three nearest open cells
            // and to its nearest inner cell, over the sum of the two radii (neighbours from
            // `reach` down). A skin of cells pressed side by side reads about 1 to its fellows.
            let close: Vec<(usize, bool)> = (0..cells.count)
                .filter(|&j| near(&cells.pr[j]))
                .map(|j| (j, open(j)))
                .collect();
            let opens: Vec<usize> = close.iter().filter(|c| c.1).map(|c| c.0).collect();
            let gap = |a: usize, b: usize| {
                let (x, y) = (cells.pr[a], cells.pr[b]);
                (0..3).map(|d| (x[d] - y[d]).powi(2)).sum::<f32>().sqrt() / (x[3] + y[3])
            };
            let mut third = Vec::new();
            let mut inner = Vec::new();
            for &a in &opens {
                let mut g: Vec<f32> = opens.iter().filter(|&&b| b != a).map(|&b| gap(a, b)).collect();
                g.sort_by(f32::total_cmp);
                if g.len() >= 3 {
                    third.push(g[2]);
                }
                let nearest_inner = close
                    .iter()
                    .filter(|c| !c.1)
                    .map(|c| gap(a, c.0))
                    .fold(f32::INFINITY, f32::min);
                inner.push(nearest_inner);
            }
            let median = |v: &mut Vec<f32>| {
                v.sort_by(f32::total_cmp);
                v.get(v.len() / 2).copied().unwrap_or(0.0)
            };
            println!(
                "  gap over radii, median: third nearest open cell {:.2}, nearest inner cell {:.2} (reach {:.2})",
                median(&mut third),
                median(&mut inner),
                p.reach
            );
            for (n, k) in found.iter().enumerate() {
                let nearest = found
                    .iter()
                    .enumerate()
                    .filter(|&(m, _)| m != n)
                    .map(|(_, o)| (0..3).map(|d| (o.at[d] - k.at[d]).powi(2)).sum::<f32>().sqrt())
                    .fold(f32::INFINITY, f32::min);
                // What lies around the peak: a peak that starts an organ sits in a patch of
                // young cells that hold auxin, not in one lone cell on mature tissue.
                let patch: Vec<String> = PEAK_PATCHES
                    .iter()
                    .map(|&reach| {
                        let around = patch(&cells, k.at, reach);
                        format!("{}/{:.2}/{:.2}", around.cells, around.youth, around.auxin)
                    })
                    .collect();
                println!(
                    "  {:>6.1} under the summit, {:>5.1} from its vertical, {:>6.1} times the skin, nearest peak {:>5.1}, cells/youth/auxin within 2 and 5: {}",
                    top[1] - k.at[1],
                    (k.at[0] - top[0]).hypot(k.at[2] - top[2]),
                    k.over_skin,
                    nearest,
                    patch.join(" ")
                );
            }
        }
        let tip = soil.iter().min_by(|a, b| a[1].total_cmp(&b[1]));
        if let Some(q) = tip.filter(|_| every_profile || shot == shots || full) {
            for above in [ROOT_NEAR, ROOT_MID, ROOT_FAR, 0.5 * depth] {
                println!("  across the root {above:.0} above its tip, from its axis outward");
                print_root_cut(&cells, &p, [q[0], q[1], q[2]], above);
            }
            print_budget(&cells, &p, "the root, from its tip", [q[0], q[1], q[2]], depth);
            // The same for the top of the stem: band 0 holds everything under it, the last
            // band the summit.
            let reach = SHOOT_BUDGET.min(height);
            let from = [axis[0], p.surface + height - reach, axis[1]];
            print_budget(
                &cells,
                &p,
                "the top of the stem (band 0: all that lies under)",
                from,
                reach + 0.01,
            );
        }
        if full {
            break;
        }
    }
    Ok(())
}

/// Prints what the young skin cells of one place hold and sense on average, all of them and then
/// those rich in auxin (`AUXIN_RICH` or more): the cells a new organ could start from.
fn print_young_skin(cells: &Cells, place: &str, inside: impl Fn(&[f32; 4]) -> bool) {
    let young_skin: Vec<usize> = (0..cells.count)
        .filter(|&i| {
            inside(&cells.pr[i]) && cells.skin[i] >= SKIN_IDENTITY && cells.youth[i] > geno_sim::params::YOUNG
        })
        .collect();
    let volume = |i: usize| cells.pr[i][3].powi(3);
    let auxin = |i: usize| cells.h[i][0] / volume(i);
    let rich: Vec<usize> = young_skin
        .iter()
        .copied()
        .filter(|&i| auxin(i) >= AUXIN_RICH)
        .collect();
    for (name, part) in [("all", &young_skin), ("rich in auxin", &rich)] {
        let n = part.len().max(1) as f32;
        let mean = |of: &dyn Fn(usize) -> f32| part.iter().map(|&i| of(i)).sum::<f32>() / n;
        println!(
            "    {place}, {name}: {} / {:.2} / {:.2} / {:.2} / {:.3} / {:.3} / {:.2}",
            part.len(),
            mean(&auxin),
            mean(&|i| cells.pin[i][3]),
            mean(&|i| cells.h[i][1] / volume(i)),
            mean(&|i| cells.h[i][3] / volume(i)),
            mean(&|i| cells.h[i][2] / volume(i)),
            mean(&|i| cells.sap[i][geno_sim::cells::SUGAR] / volume(i)),
        );
    }
}

/// One cell of the tip in this many is read for the pulls on its pumps.
const PULLS_EVERY: usize = 4;
/// Height of the top of the stem whose auxin budget is read.
const SHOOT_BUDGET: f32 = 30.0;
/// How far under the summit a cell still counts as part of the tip for its pumps.
const TIP_REACH: f32 = 10.0;
/// A young skin cell counts as rich in auxin from this concentration on.
const AUXIN_RICH: f32 = 2.0;
/// A cell counts as having switched on a new organ once it has by this much.
const BUD_ON: f32 = 0.2;
/// Share of the height of the stem read for its stress, from the soil up: neither foot nor tip.
const STRESS_BAND: (f32, f32) = (0.2, 0.85);
/// Half-thickness of the slice of stem whose middle gives the axis next to a cell.
const STRESS_SLICE: f32 = 3.0;
/// A cell closer than this to the axis of the stem has no side to speak of.
const STRESS_OFF_AXIS: f32 = 2.0;
/// A cell counts as skin once it is skin by this much.
const SKIN_IDENTITY: f32 = 0.5;

/// Prints how the cells of the stem are pressed (above zero) or pulled (below) along the stem,
/// around it and through its skin (`checks::stress`), for its inner cells and for its skin cells:
/// those that have become skin when the genome has a skin (`skin_rate`), those that lie outside
/// otherwise. In a real stem the skin is stretched, more around the stem than along it.
fn print_stress(cells: &Cells, p: &Params, height: f32) {
    let up = p.gravity.map(|g| -g);
    let air: Vec<usize> = (0..cells.count)
        .filter(|&i| geno_sim::soil::share(p, &cells.pr[i][..3]) < 0.5)
        .collect();
    // Count, stress along, around and through, how far the cells are skin.
    let mut sums = [[0.0_f32; 5]; 2];
    for &i in air.iter().step_by(STRESS_EVERY) {
        let q = cells.pr[i];
        let at = (q[1] - p.surface) / height.max(1e-6);
        if at < STRESS_BAND.0 || at >= STRESS_BAND.1 {
            continue;
        }
        let near: Vec<&[f32; 4]> = air
            .iter()
            .map(|&j| &cells.pr[j])
            .filter(|o| (o[1] - q[1]).abs() < STRESS_SLICE)
            .collect();
        let n = near.len().max(1) as f32;
        let mid = [0, 2].map(|k| near.iter().map(|o| o[k]).sum::<f32>() / n);
        let out = [q[0] - mid[0], 0.0, q[2] - mid[1]];
        let off = out[0].hypot(out[2]);
        if off < STRESS_OFF_AXIS {
            continue;
        }
        let out = out.map(|v| v / off);
        let round = [
            up[1] * out[2] - up[2] * out[1],
            up[2] * out[0] - up[0] * out[2],
            up[0] * out[1] - up[1] * out[0],
        ];
        let along = stress(cells, p, i, up);
        let is_skin = if p.skin_rate > 0.0 {
            cells.skin[i] >= SKIN_IDENTITY
        } else {
            along.skin >= geno_sim::checks::SKIN
        };
        let values = [
            1.0,
            along.along,
            stress(cells, p, i, round).along,
            stress(cells, p, i, out).along,
            cells.skin[i],
        ];
        for (sum, v) in sums[usize::from(is_skin)].iter_mut().zip(values) {
            *sum += v;
        }
    }
    for (s, place) in sums.iter().zip(["inside", "in the skin"]) {
        let n = s[0].max(1.0);
        println!(
            "  stress {place}, along/around/through (x1000, above zero: squeezed): {:.2}/{:.2}/{:.2} ({:.0} cells, skin by {:.2})",
            1000.0 * s[1] / n,
            1000.0 * s[2] / n,
            1000.0 * s[3] / n,
            s[0],
            s[4] / n
        );
    }
}

/// Heights above the root tip of the slabs read there (a fourth is read at mid-depth).
const ROOT_NEAR: f32 = 1.0;
const ROOT_MID: f32 = 4.0;
const ROOT_FAR: f32 = 10.0;

/// Prints the root across, `above` its tip: see `checks::pumps_across`.
fn print_root_cut(cells: &Cells, p: &Params, tip: [f32; 3], above: f32) {
    println!("  layer cells youth auxin pumps_up pumps_out");
    let cut = pumps_across(cells, p, tip, above, ACROSS_THICK, ACROSS_LAYERS);
    for (layer, f) in cut.iter().enumerate().filter(|(_, f)| f.cells > 0) {
        println!(
            "  {layer:>5} {:>5} {:>5.2} {:>5.2} {:>8.2} {:>9.2}",
            f.cells, f.youth, f.auxin, f.up, f.out
        );
    }
}

/// How far from the root tip its heading is read.
const HEADING_REACH: f32 = 12.0;
/// Thickness of the bands of the auxin budget of the root.
const BUDGET_THICK: f32 = 4.0;

/// Prints the auxin budget of the root, band by band from its tip up to the soil surface, in
/// thousandths of a unit of auxin per step: see `checks::budget`. `gain` is what is left once
/// everything is counted: above zero, the band fills up.
fn print_budget(cells: &Cells, p: &Params, what: &str, tip: [f32; 3], depth: f32) {
    println!("  auxin budget of {what}, bands {BUDGET_THICK:.0} thick going up (per step, x1000)");
    println!(
        "  band cells dose held made decayed burnt in_pumped out_pumped out_diffused gain polarised pumps_down"
    );
    let bands = budget(
        cells,
        p,
        tip,
        BUDGET_THICK,
        (depth / BUDGET_THICK).ceil() as usize,
    );
    let mut below = [0.0_f32; 3];
    for (k, b) in bands.iter().enumerate() {
        // What crosses the lower boundary of the band is what crossed the upper one of the band
        // under it, the other way round.
        let through = b.pumped_down - b.pumped_up - b.diffused_up - (below[0] - below[1] - below[2]);
        let gain = b.made - b.decayed - b.burnt + through;
        below = [b.pumped_down, b.pumped_up, b.diffused_up];
        println!(
            "  {k:>4} {:>5} {:>4.1} {:>6.0} {:>5.1} {:>7.1} {:>5.1} {:>9.1} {:>10.1} {:>12.1} {:>5.1} {:>5.2} {:>5.2}",
            b.cells,
            b.held / b.volume.max(1e-12),
            b.held,
            1000.0 * b.made,
            1000.0 * b.decayed,
            1000.0 * b.burnt,
            1000.0 * b.pumped_down,
            1000.0 * b.pumped_up,
            1000.0 * b.diffused_up,
            1000.0 * gain,
            b.polarised,
            b.pumps_down,
        );
    }
}

/// Steps over which the neighbours of the mature cells are followed before every snapshot.
const SLIDE_STEPS: u32 = 1000;
/// Slices of the stem and of the root whose width is printed.
const SLICES: usize = 6;
/// Half-width of the column read under the summit, and how deep it is read.
const UNDER_REACH: f32 = 2.0;
const UNDER_LAYERS: usize = 24;
/// Depths under the summit of the two slabs read near the tip (a third is read at mid-height),
/// their thickness, and how far from the axis they are read.
const ACROSS_NEAR: f32 = 4.0;
const ACROSS_FAR: f32 = 12.0;
const ACROSS_THICK: f32 = 2.0;
const ACROSS_LAYERS: usize = 20;
/// One cell in this many is read for the stress in the stem.
const STRESS_EVERY: usize = 4;
/// How far around each auxin peak of the skin its patch is read.
const PEAK_PATCHES: [f32; 2] = [2.0, 5.0];
/// How far under the summit the auxin peaks of the skin are looked for.
const PEAK_REACH: f32 = 30.0;

fn print_layers(layers: &[Layer]) {
    println!("  layer cells youth light skin auxin cytokinin restraint relay making");
    for (k, l) in layers.iter().enumerate().filter(|(_, l)| l.cells > 0) {
        println!(
            "  {k:>5} {:>5} {:>5.2} {:>5.2} {:>4.2} {:>5.2} {:>9.3} {:>9.3} {:>5.2} {:>6.3}",
            l.cells, l.youth, l.light, l.skin, l.auxin, l.cytokinin, l.restraint, l.relay, l.making
        );
    }
}
