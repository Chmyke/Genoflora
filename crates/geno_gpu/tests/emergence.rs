//! What emerges on a big tissue, measured on the graphics card. The judge is too slow for sixteen
//! thousand cells, and some effects only show at that size. Skipped on a machine without a card
//! (the software adapter would take hours).

use geno_gpu::{Adapter, GpuSim};
use geno_sim::checks::{across, foci, heading, lie, packing, run};
use geno_sim::{Cells, Engine, EngineError, Params};

/// Grows a seed until the tissue is nearly full, or `None` without a graphics card.
fn grow(p: &Params) -> Result<Option<Cells>, EngineError> {
    grow_watched(p, 2000, |_| ())
}

/// Same, showing the tissue to `watch` every `every` steps on the way.
fn grow_watched(p: &Params, every: u32, mut watch: impl FnMut(&Cells)) -> Result<Option<Cells>, EngineError> {
    const CAPACITY: usize = 16_384;
    // PITFALL: tests run in parallel threads, and several devices alive at once have left a run
    // spinning forever on one core, off the card. Guarding the creation alone was not enough
    // (seen three times on 2026-11-26, seven tests done and one thread spinning for 80 minutes),
    // so one plant grows at a time. It costs nothing: the card is the limit, and the tests take
    // 209 s in a row against 243 s side by side.
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _turn = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut sim = match GpuSim::new(p, &Cells::seed(p, CAPACITY, 1.0), Adapter::Hardware) {
        Ok(sim) => sim,
        Err(e) => {
            eprintln!("hardware adapter skipped: {e}");
            return Ok(None);
        }
    };
    for _ in 0..80_000 / every {
        run(&mut sim, every, Some(p.divide_every));
        let cells = sim.snapshot()?;
        watch(&cells);
        if cells.count >= CAPACITY * 97 / 100 {
            return Ok(Some(cells));
        }
    }
    Err(EngineError("the tissue never filled up".into()))
}

/// A genome whose cells stretch where auxin is moderate and turn toward the auxin flow, and toward
/// nothing else (no skin, no stress read, a seed whose growth direction is drawn at random). Its
/// cells stay young, make no cytokinin and cast no shadow unless a test says otherwise.
fn stretching() -> Params {
    Params {
        seed_axis: 0.0,
        skin_rate: 0.0,
        stress_align: 0.0,
        youth_rate: 0.0,
        ck_light: 0.0,
        ck_block: 0.1,
        shade: 0.0,
        squeeze_hold: 0.0,
        elong: 0.002,
        e_half: 0.2,
        e_block: 1.0,
        max_half_length: 2.25,
        align: 10.0,
        ..Params::default()
    }
}

// Nothing says "line up vertically": each cell only turns its growth direction toward the auxin
// that flows through it. The control genome is identical except that growth directions never
// turn. Several seeds and a tilted gravity show the cells follow the flow, not an axis.
#[test]
fn stretched_cells_line_up_with_the_auxin_flow() -> Result<(), EngineError> {
    let runs = [
        (1, [0.0, -1.0, 0.0]),
        (2, [0.0, -1.0, 0.0]),
        (3, [0.0, -1.0, 0.0]),
        (1, [0.6, 0.0, 0.8]),
    ];
    let (mut turning, mut control) = (0.0, 0.0);
    // The pumps of the genome the rule was measured on (`checks::bare`): every cell senses gravity
    // and the seed has no polarity of its own, so that a tilted gravity sets the flow alone. Since
    // 2026-12-02 the reference keeps a polarity from the embryo and senses gravity only where
    // auxin peaks: there, the first seed lines up at 0.649 against 0.52.
    let bare = geno_sim::checks::bare();
    for (seed, gravity) in runs {
        let p = Params {
            seed,
            gravity,
            polar: bare.polar,
            pin_rate: bare.pin_rate,
            pin_switch: bare.pin_switch,
            pin_fair: bare.pin_fair,
            grav_skin: bare.grav_skin,
            statolith_half: bare.statolith_half,
            seed_polarity: bare.seed_polarity,
            light_production: bare.light_production,
            young_production: bare.young_production,
            auxin_lifts: bare.auxin_lifts,
            ..stretching()
        };
        let (Some(a), Some(b)) = (grow(&p)?, grow(&Params { align: 0.0, ..p })?) else {
            return Ok(());
        };
        let (l, c) = (lie(&a, p.gravity), lie(&b, p.gravity));
        eprintln!(
            "seed {seed} {gravity:?}: turning {:.2}, control {:.2}, {l:?}",
            l.alignment, c.alignment
        );
        assert!(l.stretch >= 2.0 && l.alignment >= 0.65, "{l:?}");
        turning += l.alignment / runs.len() as f64;
        control += c.alignment / runs.len() as f64;
    }
    // Measured 2026-11-25 with the pumps: 0.74 to 0.80 against 0.32 to 0.53.
    assert!(
        turning >= control + 0.2,
        "turning {turning:.2}, control {control:.2}"
    );
    Ok(())
}

// Nothing says "grow at the tip": cells only stay young where auxin gathers and mature where it
// is scarce, and only young cells divide. Measured 2026-11-25: at 16000 cells the root reaches
// 109 deep against 44 without maturing; at 30000 cells the root reached
// 137 deep against 50 without maturing, and the old tissue near the seed stayed narrower than the
// tip (it stopped thickening once mature).
#[test]
fn maturing_cells_make_the_root_grow_from_its_tip() -> Result<(), EngineError> {
    let p = stretching();
    let maturing = Params {
        youth_rate: 0.01,
        youth_half: 3.0,
        ..p
    };
    let (Some(a), Some(b)) = (grow(&maturing)?, grow(&p)?) else {
        return Ok(());
    };
    let (l, c) = (lie(&a, p.gravity), lie(&b, p.gravity));
    eprintln!("root depth: {:.0} maturing, {:.0} not", l.reach.0, c.reach.0);
    assert!(l.reach.0 >= 1.8 * c.reach.0, "{l:?} against {c:?}");
    Ok(())
}

// Light-made cytokinin keeps the cells young where auxin is scarce. Measured 2026-11-25: it is all
// or nothing. Weak, the top still matures and stays buried; strong, every lit cell stays young and
// the top bursts into a ball (a callus, as in Skoog and Miller's dishes), not a shoot: nothing
// confines the young cells to a tip. This test records the ball; it is expected to break the day
// a tip holds itself (in real plants, the stem cells hold back their neighbours: WUS/CLV3).
// Remeasured 2026-11-25 once the soil only held the cells that touch it: the threshold moved from
// 0.01 to 0.03 (9700 of 16000 cells in the air, 35 high for 17 across). With the relay and the
// restraint signal, still a ball without shade: 7800 cells in the air, 37 high for 18 across.
#[test]
fn light_made_cytokinin_wakes_the_top_into_a_ball_not_a_shoot() -> Result<(), EngineError> {
    let p = Params {
        youth_rate: 0.01,
        youth_half: 3.0,
        ck_light: 0.03,
        ck_block: 1.0,
        ..stretching()
    };
    let Some(cells) = grow(&p)? else {
        return Ok(());
    };
    let (air, height, across) = aerial(&cells, &p);
    eprintln!("aerial part: {air} cells, height {height:.1}, spread across {across:.1}");
    assert!(air * 3 >= cells.count, "{air} of {} in the air", cells.count);
    // As wide as it is tall.
    assert!(height <= 3.0 * across, "height {height}, spread {across}");
    Ok(())
}

/// The part of the plant above the soil: how many cells, how high it reaches above the surface,
/// and its spread across (root mean square distance to its vertical axis).
fn aerial(cells: &Cells, p: &Params) -> (usize, f32, f32) {
    let air: Vec<_> = cells
        .alive()
        .iter()
        .filter(|q| geno_sim::soil::share(p, &q[..3]) < 0.5)
        .collect();
    let n = air.len().max(1) as f32;
    let mean = [0, 2].map(|k| air.iter().map(|q| q[k]).sum::<f32>() / n);
    let across = (air
        .iter()
        .map(|q| (q[0] - mean[0]).powi(2) + (q[2] - mean[1]).powi(2))
        .sum::<f32>()
        / n)
        .sqrt();
    let height = air.iter().map(|q| q[1]).fold(p.surface, f32::max) - p.surface;
    (air.len(), height, across)
}

// Nothing says "grow up" or "make a stem". Cells cast a shadow on those below them, so only the
// cells on top stay lit, make cytokinin and stay young; those they leave behind mature. The young
// top keeps climbing on what it has laid down: a stem, while the root goes down.
// Measured 2026-11-25 on three seeds at 16000 cells: 375 to 1800 cells in the air, 24 to 52 high
// for 6 to 10 across, root 85 to 95 deep. With the relay and the restraint signal: 3900 to 4200
// cells in the air, 74 to 76 high for 10 to 12 across, root 81 to 82 deep.
#[test]
fn shaded_cells_mature_and_a_stem_rises_from_the_lit_top() -> Result<(), EngineError> {
    for seed in 1..=3 {
        let p = Params {
            seed,
            youth_rate: 0.01,
            youth_half: 3.0,
            ck_light: 0.3,
            ck_block: 1.0,
            shade: 3.0,
            ..stretching()
        };
        let Some(cells) = grow(&p)? else {
            return Ok(());
        };
        let (air, height, across) = aerial(&cells, &p);
        let depth = lie(&cells, p.gravity).reach.0;
        eprintln!(
            "seed {seed}: {air} cells in the air, height {height:.1}, across {across:.1}, root {depth:.0}"
        );
        assert!(
            air >= 200 && height >= 2.5 * across,
            "seed {seed}: {air} cells, height {height}, across {across}"
        );
        assert!(depth >= 30.0, "seed {seed}: root only {depth} deep");
    }
    Ok(())
}

// The plant must hold together as it grows: cells that keep their place have a dozen neighbours,
// and no hormone ever goes below zero. Measured 2026-11-25, before the soil only held the cells
// that touch it: the cells inside the root, held too, piled up as they grew (40 neighbours,
// overlaps deeper than a radius); cytokinin diffusion then overshot, went negative and blew up,
// every cell turned young, and the card gave up.
#[test]
fn the_reference_plant_does_not_pile_up() -> Result<(), EngineError> {
    // The reference plant, and the same without shade: every lit cell stays young and the top
    // divides everywhere (a ball), which is where cells used to be crushed into each other.
    let reference = Params::default();
    let ball = Params {
        shade: 0.0,
        ..reference
    };
    for p in [reference, ball] {
        let Some(cells) = grow(&p)? else {
            return Ok(());
        };
        let packed = packing(&cells, &p);
        eprintln!("shade {}: {packed:?}", p.shade);
        assert!(packed.lowest >= 0.0, "{packed:?}");
        assert!(
            packed.neighbours * p.ck_diffusion.max(p.diffusion).max(p.restraint_diffusion) < 1.5,
            "{packed:?}"
        );
    }
    Ok(())
}

/// Sizes of the biggest young focus in the air, every thousand steps from the moment one reaches
/// ten cells until the tissue is full. `None` without a graphics card.
fn tip_sizes(p: &Params) -> Result<Option<Vec<usize>>, EngineError> {
    let mut sizes = Vec::new();
    let grown = grow_watched(p, 1000, |cells| {
        let aerial = foci(cells, p, |q| geno_sim::soil::share(p, &q[..3]) < 0.5);
        let biggest = aerial.first().map_or(0, |f| f.cells);
        if biggest >= 10 || !sizes.is_empty() {
            sizes.push(biggest);
        }
    })?;
    Ok(grown.map(|_| sizes))
}

// Nothing says how big the tip of the stem is. Cytokinin, made by the lit skin, fades with depth;
// where it calls, cells make a relay that passes from cell to cell and keeps them young; the skin
// cells that hold relay make a restraint signal that goes back down and dulls the call (in real
// plants: WUS and CLV3). The more young cells, the more restraint: the tip settles on a size.
// Before the relay (measured 2026-11-25), the biggest focus wandered between 3 and 147 cells and
// a restraint signal alone changed nothing: every cell of the stem sat next to the dividing
// threshold. Measured with the loop, three seeds: 180 to 450 cells over 30000 steps on a plant of
// 65000 cells. Here, once the tip is set up (second half of the run), it stays within a factor
// four (3.1 at worst: it halves when a side branch leaves it) and never empties.
// Remeasured 2026-11-28 on the reference genome whose tip owes nothing to auxin, same thresholds:
// 970 to 1500, 840 to 1790 and 1000 to 1660 cells over the second half of the run.
#[test]
fn the_tip_of_the_stem_holds_its_size() -> Result<(), EngineError> {
    for seed in 1..=3 {
        let p = Params {
            seed,
            ..Params::default()
        };
        let Some(sizes) = tip_sizes(&p)? else {
            return Ok(());
        };
        eprintln!("seed {seed}: biggest focus in the air {sizes:?}");
        assert!(
            sizes.len() >= 10,
            "seed {seed}: the stem came out too late, {sizes:?}"
        );
        let settled = &sizes[sizes.len() / 2..];
        let (low, high) = (
            settled.iter().copied().min().unwrap_or(0),
            settled.iter().copied().max().unwrap_or(0),
        );
        assert!(low >= 100 && high <= 4 * low, "seed {seed}: {settled:?}");
    }
    Ok(())
}

// The restraint signal is what holds the tip: the same plant without it has a tip that keeps
// swelling (measured 2026-11-25: 1400 cells and still growing on a plant of 65000 cells, against
// 200 to 450 with it; twice the signal, 40 to 130).
#[test]
fn without_the_restraint_signal_the_tip_keeps_swelling() -> Result<(), EngineError> {
    let held = Params::default();
    let free = Params {
        restraint_made: 0.0,
        ..held
    };
    let (Some(held), Some(free)) = (tip_sizes(&held)?, tip_sizes(&free)?) else {
        return Ok(());
    };
    eprintln!("with the signal {held:?}, without {free:?}");
    let last = |sizes: &[usize]| sizes.iter().rev().take(3).sum::<usize>() / 3;
    assert!(last(&free) >= 2 * last(&held), "{held:?} against {free:?}");
    Ok(())
}

/// Mean youth and relay of the cells of a slab across the stem, `depth` under its highest cell.
fn slab(cells: &Cells, p: &Params, depth: f32) -> (f32, f32) {
    let in_air = |q: &&[f32; 4]| geno_sim::soil::share(p, &q[..3]) < 0.5;
    let top = cells
        .alive()
        .iter()
        .filter(in_air)
        .max_by(|a, b| a[1].total_cmp(&b[1]))
        .map_or([0.0; 3], |q| [q[0], q[1], q[2]]);
    let layers = across(cells, p, top, depth, 2.0, 64);
    let n = layers.iter().map(|l| l.cells).sum::<usize>().max(1) as f32;
    let mean = |of: fn(&geno_sim::checks::Layer) -> f32| {
        layers.iter().map(|l| of(l) * l.cells as f32).sum::<f32>() / n
    };
    (mean(|l| l.youth), mean(|l| l.relay))
}

// A tip is a place: young cells at the summit, a mature stem under them. With a relay that only
// answers cytokinin, it is not one (measured 2026-11-26): every answer along the way is a gentle
// curve, cytokinin falls twelvefold from the summit to 23 layers down and youth by a factor 1.3,
// so the whole stem sits next to the dividing threshold. A cell that holds relay hears cytokinin
// better (WUS switches off the brakes on the answer to cytokinin, Leibfried et al. 2005): the
// relay then sustains its own making and gathers at the summit. Measured: four layers under the
// summit against mid-height, relay 1.40 against 0.09 and youth 0.64 against 0.18; without it,
// 0.84 against 0.24 and 0.51 against 0.32. Since 2026-11-28 the reference genome is the one that
// sustains, as a switch: relay 5.3 against 0.11 and youth 0.74 against 0.07. The control is the
// bare cell, whose relay only answers.
#[test]
fn a_relay_that_sustains_its_own_making_sets_a_young_tip_apart_from_the_stem() -> Result<(), EngineError> {
    const NEAR_THE_SUMMIT: f32 = 4.0;
    let plain = geno_sim::checks::bare();
    let sustained = Params::default();
    let contrast = |p: &Params| -> Result<Option<(f32, f32)>, EngineError> {
        let Some(cells) = grow(p)? else {
            return Ok(None);
        };
        let height = cells.alive().iter().map(|q| q[1]).fold(p.surface, f32::max) - p.surface;
        let (tip, stem) = (slab(&cells, p, NEAR_THE_SUMMIT), slab(&cells, p, 0.5 * height));
        eprintln!("height {height}: youth, relay near the summit {tip:?}, at mid-height {stem:?}");
        Ok(Some((tip.0 - stem.0, tip.1 / stem.1)))
    };
    let (Some(plain), Some(sustained)) = (contrast(&plain)?, contrast(&sustained)?) else {
        return Ok(());
    };
    assert!(plain.0 < 0.3 && plain.1 < 6.0, "{plain:?}");
    assert!(sustained.0 > 0.35 && sustained.1 > 8.0, "{sustained:?}");
    Ok(())
}

/// A genome whose shoot tip owes nothing to auxin (`youth_half` far above what a stem holds): the
/// seed is born on its reserve, the relay answers as a switch, and cells stretch.
fn autonomous() -> Params {
    Params {
        youth_half: 10.0,
        seed_reserve: 64.0,
        relay_steep: 4.0,
        ck_brake: 15.0,
        relay_frees: 2.0,
        relay_made: 0.15,
        relay_half: 2.0,
        relay_diffusion: 0.005,
        restraint_made: 0.1,
        restraint_decay: 0.01,
        // The genome of 2026-11-28: its relay does not yet hold the auxin answer down.
        relay_dulls: 0.0,
        elong: 0.002,
        e_half: 0.2,
        e_block: 1.0,
        max_half_length: 2.25,
        ..Params::default()
    }
}

// Nothing tells a cell of the stem that it sits at the tip, and auxin no longer keeps it young.
// Until 2026-11-28 the tip lived on the dividing threshold and auxin, richer in the core than on
// the flank, picked who divided. Here three local causes do the work: a seed that lives on its
// reserve for its first rounds (an embryo is young all over), a relay whose brakes drop at once
// (a cell is either on or off), and the restraint signal of the skin. Measured, three seeds: a
// tip that grows to 900 to 1500 cells then stays there (1200 to 1400 from 8000 to 32000 cells on
// a larger card), youth 0.75 four layers under the summit against 0.08 at mid-height, stem 85 to
// 98 high for 26 to 28 wide, straight-sided.
#[test]
fn a_tip_held_by_the_relay_alone_keeps_its_size_on_a_rising_stem() -> Result<(), EngineError> {
    const NEAR_THE_SUMMIT: f32 = 4.0;
    for seed in [20_261_124, 7, 12_345] {
        let p = Params { seed, ..autonomous() };
        let mut sizes = Vec::new();
        let grown = grow_watched(&p, 1000, |cells| {
            let found = foci(cells, &p, |q| geno_sim::soil::share(&p, &q[..3]) < 0.5);
            let biggest = found.first().map_or(0, |f| f.cells);
            if biggest >= 10 || !sizes.is_empty() {
                sizes.push(biggest);
            }
        })?;
        let Some(cells) = grown else {
            return Ok(());
        };
        let (_, height, spread) = aerial(&cells, &p);
        let width = 2.0 * spread;
        let (tip, stem) = (slab(&cells, &p, NEAR_THE_SUMMIT), slab(&cells, &p, 0.5 * height));
        eprintln!(
            "seed {seed}: stem {height} x {width}, tip sizes {sizes:?}, youth {} against {}",
            tip.0, stem.0
        );
        // A place: clearly young near the summit, clearly mature at mid-height.
        assert!(
            tip.0 > 0.6 && stem.0 < 0.3,
            "seed {seed}: youth {} against {}",
            tip.0,
            stem.0
        );
        // That holds its size once set up, and never empties.
        let settled = &sizes[sizes.len() / 2..];
        let (low, high) = (
            settled.iter().copied().min().unwrap_or(0),
            settled.iter().copied().max().unwrap_or(0),
        );
        assert!(low >= 100 && high <= 4 * low, "seed {seed}: {settled:?}");
        // On a stem, not a ball.
        assert!(height > 2.5 * width, "seed {seed}: {height} x {width}");
    }
    Ok(())
}

// Nothing tells the root where down is but the heavy grains of the cells where its auxin peaks
// (the cap of a real root). A seed lying on its side, its root end pointing across gravity, still
// sends its root down; the same seed whose cells sense no gravity makes no root at all, its auxin
// peak stays near the surface. Measured 2026-12-02, three seeds lying: the peak ends 43 to 46 deep
// and heads 6 to 12 degrees off the vertical; without the sense of gravity, 2 deep, heading 100.
// Measured again 2026-12-03, once cells lengthen by the stress they feel: 61 deep against 15
// (three seeds without the sense of gravity: 8 to 18 deep, heading 49 to 114 degrees).
// Measured again 2026-12-03 (evening), once the relay holds the auxin answer down: 48 to 54 deep
// on three lying seeds; without the sense of gravity the peak wanders, 7 to 12 deep heading 73 to
// 97 degrees on three seeds, 12 to 33 deep on this one (heading 31 to 44 degrees).
#[test]
fn a_seed_lying_on_its_side_still_sends_its_root_down() -> Result<(), EngineError> {
    let lying = Params {
        seed_tilt: 90.0,
        ..Params::default()
    };
    let numb = Params {
        gravisense: 0.0,
        ..lying
    };
    // How deep under the surface the auxin peak of the root lies, and how far off the vertical
    // the root heads there, in degrees.
    let tip = |p: &Params, cells: &Cells| {
        let end = heading(cells, |q| geno_sim::soil::share(p, &q[..3]) >= 0.5, 12.0);
        end.map_or((0.0, 180.0), |e| {
            let down: f32 = (0..3).map(|k| e.toward[k] * p.gravity[k]).sum();
            (p.surface - e.tip[1], down.clamp(-1.0, 1.0).acos().to_degrees())
        })
    };
    let (Some(a), Some(b)) = (grow(&lying)?, grow(&numb)?) else {
        return Ok(());
    };
    let (sensing, blind) = (tip(&lying, &a), tip(&numb, &b));
    eprintln!(
        "root tip, depth and degrees off the vertical: lying seed {sensing:?}, without the sense of gravity {blind:?}"
    );
    assert!(sensing.0 >= 40.0, "{sensing:?}");
    assert!(blind.0 <= 0.7 * sensing.0, "{blind:?} against {sensing:?}");
    Ok(())
}

/// How upright the long cells of the stem lie, between a fifth and four fifths of its height
/// (neither foot nor tip): the mean of the cosine between their long axis and the vertical. 1 when
/// they all stand along the stem, 0.5 when they lie at random.
fn upright_stem(cells: &Cells, p: &Params) -> f64 {
    let (_, height, _) = aerial(cells, p);
    let lying: Vec<f64> = (0..cells.count)
        .filter(|&i| {
            let at = (cells.pr[i][1] - p.surface) / height.max(1e-6);
            (0.2..0.8).contains(&at)
        })
        .filter_map(|i| geno_sim::checks::long_axis(&cells.shape[i]))
        .map(|a| (0..3).map(|k| a[k] * f64::from(p.gravity[k])).sum::<f64>().abs())
        .collect();
    lying.iter().sum::<f64>() / lying.len().max(1) as f64
}

// Nothing says "lengthen along the stem". Each cell takes in what its neighbours do to it, shares
// it with them, and turns its growth direction away from the way it feels stretched the most; a
// skin cell keeps it in the plane of the skin. The seed lies on its side, its cells lengthened
// along its own axis, which is across the stem to come: inherited alone that direction leaves the
// cells of the stem lying across it. Measured 2026-12-03, two seeds: 0.88 upright against 0.23 to
// 0.45 with the inherited direction alone (2026-12-02); 0.53 and 0.54 when each cell feels only
// its own contacts, which is chance. Measured 2026-12-09, once a cell waits for its plate to
// cross it: 0.86 and 0.72 (0.56 and 0.54 without sharing); on seed 3 a plate that crosses at once
// gives back 0.79: the wait, not the cut shape, costs the stem its uprightness.
#[test]
fn a_seed_lying_on_its_side_grows_a_stem_whose_cells_stand_along_it() -> Result<(), EngineError> {
    for seed in [20_261_124, 3] {
        let lying = Params {
            seed,
            seed_tilt: 90.0,
            ..Params::default()
        };
        let alone = Params {
            stress_spread: 0.0,
            ..lying
        };
        let (Some(a), Some(b)) = (grow(&lying)?, grow(&alone)?) else {
            return Ok(());
        };
        let (shared, unshared) = (upright_stem(&a, &lying), upright_stem(&b, &alone));
        eprintln!("seed {seed}: stem cells upright by {shared:.2}, {unshared:.2} without sharing");
        assert!(shared >= 0.7, "seed {seed}: {shared}");
        assert!(unshared <= 0.65, "seed {seed}: {unshared}");
    }
    Ok(())
}
