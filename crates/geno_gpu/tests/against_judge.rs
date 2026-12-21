//! The GPU engine against the CPU judge, on the software adapter (always there on Windows) and
//! on the graphics card when the machine has one.

use geno_gpu::{Adapter, GpuSim};
use geno_sim::checks::{division, gap_to_judge, lattice, mass_drift, run, worst_overlap};
use geno_sim::{Engine, EngineError, Params};

/// Runs `check` on every adapter. The software adapter is mandatory; a missing graphics card
/// only skips the hardware run.
///
/// One test at a time: tests run in parallel threads, and twice (2026-11-25) a parallel run spun
/// forever on one core, outside any GPU wait (the 2-minute wait limit never fired). Creating
/// several devices at once is the likely trigger; serial runs never hung.
fn on_each_adapter(check: impl Fn(Adapter) -> Result<(), EngineError>) -> Result<(), EngineError> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _turn = ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    check(Adapter::Software)?;
    let p = Params::default();
    match GpuSim::new(&p, &lattice(1, 1, &p), Adapter::Hardware) {
        Ok(_) => check(Adapter::Hardware),
        Err(e) => {
            eprintln!("hardware adapter skipped: {e}");
            Ok(())
        }
    }
}

/// Cell-by-cell comparison only holds on a short run: cells divide as soon as they are ready, and
/// a rounding difference that tips one division moves every later cell (the tissue is chaotic).
/// The graphics card rounds square roots and divisions less finely than WARP: since the soil
/// slows growth through both, a division tipped one step apart at step 34 on the card (measured
/// 2026-11-25; equal for 60 steps without soil), never on WARP. With the reference of 2026-12-03
/// (the relay holds the auxin answer down), one division and one yielding wall tip at steps 23 to
/// 27 on the card (measured: equal to the judge for 22 steps, apart at 26).
fn exact_steps(adapter: Adapter) -> u32 {
    match adapter {
        Adapter::Software => 60,
        Adapter::Hardware => 22,
    }
}

/// Beyond that, the two tissues must agree in count, shape and hormone mass, within 3 %. It was
/// 1 % until growth answered the pressure of the neighbours (2026-11-25): a cell pressed a hair
/// more divides later, so the tissues part sooner (measured on 600 steps: 2.4 % in count, 1.7 % in
/// mass, 0.5 % in shape, the short runs staying exact).
/// The hormone mass gets 10 % since the reference genome makes ten times more cytokinin in the
/// light (2026-11-25): most of the mass is then the cytokinin of the few lit cells, so which cells
/// end on top weighs heavily (measured on the card: 6.6 % in mass for 1.3 % in count; the software
/// adapter stays exact to the bit on the same 600 steps).
fn assert_alike(adapter: Adapter, gap: &geno_sim::checks::Gap) {
    let counts = (gap.counts.0 as f64 - gap.counts.1 as f64).abs() / gap.counts.1 as f64;
    eprintln!("{adapter:?} {gap:?}");
    assert!(
        counts <= 0.03 && gap.shape <= 3e-2 && gap.mass <= 0.1,
        "{adapter:?} {gap:?}"
    );
}

fn engine(p: &Params, n: usize, capacity: usize, adapter: Adapter) -> Result<GpuSim, EngineError> {
    GpuSim::new(p, &lattice(n, capacity, p), adapter)
}

#[test]
fn matches_the_judge_cell_by_cell_on_a_short_run() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        // The test tissue straddles the soil surface: part of it in the dark, part in the light.
        // Its cells mature fast and answer cytokinin weakly (the test tissue starts full of it), so
        // that some stop dividing within the run. They make the restraint signal too, and answer
        // the relay weakly (the test tissue starts full of it as well), which lifts their brakes
        // on cytokinin.
        let p = Params {
            ck_brake: 2.0,
            restraint_made: 0.01,
            relay_half: 5.0,
            youth_rate: 0.05,
            ck_light: 0.001,
            ck_half: 20.0,
            shade: 0.5,
            ..Params::default()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        let cells = gpu.snapshot()?;
        let mature = cells.youths().iter().filter(|&&y| y <= 0.5).count();
        assert!(mature > 20, "{adapter:?} only {mature} mature cells");
        Ok(())
    })
}

// The grid only covers the ball that the capacity can form; a root grows far out of it. Cells out
// of the grid are gathered in its border cells, where the neighbour search must stay exact.
#[test]
fn matches_the_judge_cell_by_cell_far_out_of_the_grid() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        // Without soil: this is about the neighbour search, and the card tips a division within
        // thirty steps once every cell is slowed by the soil (see `exact_steps`).
        let p = Params {
            soil_grip: 0.0,
            soil_hardness: 0.0,
            ..Params::default()
        };
        let mut start = lattice(500, 4096, &p);
        for q in &mut start.pr[..500] {
            q[1] -= 60.0;
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

#[test]
fn stops_dividing_at_capacity_like_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params::default();
        let start = lattice(500, 600, &p);
        let gap = gap_to_judge(&mut GpuSim::new(&p, &start, adapter)?, &p, &start, 300)?;
        assert_eq!(gap.counts, (600, 600), "{adapter:?} {gap:?}");
        assert_alike(adapter, &gap);
        Ok(())
    })
}

#[test]
fn keeps_the_shape_of_the_judge_on_a_long_run() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params::default();
        let start = lattice(300, 4096, &p);
        let gap = gap_to_judge(&mut GpuSim::new(&p, &start, adapter)?, &p, &start, 600)?;
        assert_alike(adapter, &gap);
        Ok(())
    })
}

#[test]
fn diffusion_conserves_the_hormone() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            production: 0.0,
            light_production: 0.0,
            young_production: 0.0,
            decay: 0.0,
            burn: 0.0,
            ck_light: 0.0,
            ck_decay: 0.0,
            restraint_made: 0.0,
            restraint_decay: 0.0,
            relay_made: 0.0,
            relay_decay: 0.0,
            ..Params::default()
        };
        let drift = mass_drift(&mut engine(&p, 1000, 1000, adapter)?, 1000)?;
        assert!(drift <= 1e-5, "{adapter:?} hormone drift {drift:.2e}");
        Ok(())
    })
}

#[test]
fn division_conserves_volume_and_hormone() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params::default();
        let d = division(&mut engine(&p, 1000, 2048, adapter)?, 20)?;
        assert!(d.cells_after > d.cells_before, "{adapter:?} {d:?}");
        assert!(d.volume <= 1e-5 && d.mass <= 1e-5, "{adapter:?} {d:?}");
        Ok(())
    })
}

#[test]
fn cells_do_not_pile_up() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        // Without soil: in the soil, cells may press into each other by what it withstands.
        let p = Params {
            soil_grip: 0.0,
            soil_hardness: 0.0,
            ..Params::default()
        };
        let mut e = engine(&p, 1000, 1000, adapter)?;
        run(&mut e, 300, None);
        let overlap = worst_overlap(&e.snapshot()?);
        assert!(
            overlap <= 0.2,
            "{adapter:?} worst overlap {:.1} % of radius",
            overlap * 100.0
        );
        Ok(())
    })
}

#[test]
fn same_inputs_same_bits_on_the_same_machine() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params::default();
        let grow = || {
            let mut e = engine(&p, 1000, 4096, adapter)?;
            run(&mut e, 300, Some(p.divide_every));
            e.snapshot()
        };
        assert_eq!(grow()?, grow()?, "{adapter:?}");
        Ok(())
    })
}

#[test]
fn a_seed_germinates_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        // Light-made auxin and cytokinin stay off: WARP's exponential differs from the CPU's by a few parts in
        // a million, enough to tip a division at step 1300 (measured 2026-11-25). The light rule is
        // compared cell by cell on the short runs.
        let p = Params {
            half_sat: 10.0,
            polar: 0.1,
            light_production: 0.0,
            ck_light: 0.0,
            // The bare cell: a seed on its reserve divides far more within the run, and one
            // division tipped by rounding parts the two tissues. The later rules are compared
            // cell by cell on the short runs.
            ..geno_sim::checks::bare()
        };
        // Exact on WARP only (measured 2026-11-25: equal for 4000 steps, apart by 6000: the cube
        // root of even growth is rounded a little differently, then one division tips and the
        // tissues part ways). The graphics card rounds divisions and square roots less finely
        // still; a cell then reaches its dividing size one step apart within 2500 steps. The card
        // stays covered by the short exact runs and the long statistical ones.
        if adapter == Adapter::Hardware {
            return Ok(());
        }
        let start = geno_sim::Cells::seed(&p, 1024, 1.0);
        let gap = gap_to_judge(&mut GpuSim::new(&p, &start, adapter)?, &p, &start, 4000)?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

/// A genome whose cells stretch and turn (by the stress they feel, as in the reference), so the
/// shaders are compared on the cell shape too.
/// Light-made cytokinin stays weak, as in the other short run: the card rounds the exponential of
/// the light a little differently, and at the strength of the reference genome that tips a
/// division within thirty steps (measured 2026-11-25).
fn stretching() -> Params {
    Params {
        ck_light: 0.001,
        half_sat: 10.0,
        polar: 0.1,
        elong: 0.002,
        e_half: 0.2,
        e_block: 1.0,
        max_half_length: 2.25,
        ..Params::default()
    }
}

#[test]
fn stretching_cells_match_the_judge_cell_by_cell_on_a_short_run() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = stretching();
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        let stretched = gpu
            .snapshot()?
            .shapes()
            .iter()
            // 1.01 since the plate mitosis (2026-12-09): a division now waits for its plate, so in
            // 22 steps on the card fewer cells are freshly divided flat halves (which read as
            // stretched) and lengthening adds only a few hundredths. The control below keeps the
            // count without lengthening under the bar.
            .filter(|s| geno_sim::checks::length_over_width(s) > 1.01)
            .count();
        assert!(stretched > 20, "{adapter:?} only {stretched} stretched cells");
        Ok(())
    })
}

// The control of the test above: the same tissue with no lengthening. Daughters that round off are
// flat (half as long across their old wall as along it) and read as stretched too; on so short a
// run few cells cut, so the cells over the threshold above come from lengthening.
#[test]
fn without_lengthening_few_cells_read_as_stretched() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            elong: 0.0,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        geno_sim::checks::run(&mut gpu, exact_steps(adapter), Some(p.divide_every));
        let stretched = gpu
            .snapshot()?
            .shapes()
            .iter()
            .filter(|s| geno_sim::checks::length_over_width(s) > 1.01)
            .count();
        eprintln!("{adapter:?}: {stretched} cells read as stretched without lengthening");
        assert!(stretched <= 20, "{adapter:?} {stretched} cells read as stretched");
        Ok(())
    })
}

// The two prototypes of the pumps switched on (a skin that reads its neighbours fairly and
// senses no gravity): the shaders place the pumps as the judge does, so auxin ends in the same
// cells.
#[test]
fn skin_cells_place_their_pumps_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            pin_fair: 1.0,
            grav_skin: 5.0,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Brakes on cytokinin that the relay lifts as a switch: same relay on the card as on the judge.
#[test]
fn steep_brakes_drop_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            ck_brake: 9.0,
            relay_steep: 4.0,
            relay_frees: 0.7,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Cells that live on the seed reserve: same growth, youth and sharing on the card as on the judge.
#[test]
fn cells_live_on_the_seed_reserve_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            youth_half: 10.0,
            ..stretching()
        };
        let mut start = lattice(500, 4096, &p);
        for i in 0..start.count {
            start.sap[i][geno_sim::cells::SUGAR] = 0.01 * (i % 300) as f32;
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(
            gap.position <= 1e-3 && gap.mass <= 1e-4 && gap.sap <= 1e-5,
            "{adapter:?} {gap:?}"
        );
        Ok(())
    })
}

// The rules of the bench seedling (Feuille de route, « Décidé », 2026-12-10): sugar made by lit
// cells, young ones included, paid by growth and passed through the walls; sugar that wakes only a
// meristematic cell and calls the relay; a relay made only by young cells, and a restraint made at
// its edge; a meristem identity apart from youth, or a commitment read on youth itself; pumps that
// follow the auxin leaving the cell; vessels (since 2026-12-11). Over a tissue whose sugar, youth,
// identity and vessels spread from none to full, the card stays with the judge cell by cell, on
// both ways of reading commitment, with and without the vessels at work, and with the sap in rounds, vessels laid by the young cells only, pumps drawn to the cell's own axis,
// and sugar gating the call on the relay.
#[test]
fn the_bench_seedling_lives_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let bench = Params {
            youth_half: 10.0,
            photo: 0.004,
            growth_cost: 0.12,
            sugar_spread: 0.01,
            tor_young: 1.0,
            relay_young: 1.0,
            tor_relay: 1.0,
            commit_steep: 4.0,
            restraint_dual: 1.0,
            plastid_young: 0.2,
            identity_rate: 0.01,
            identity_self: 0.2,
            pin_leaves: 1.0,
            ..stretching()
        };
        let committed = Params {
            identity_rate: 0.0,
            identity_self: 0.0,
            ..bench
        };
        // With vessels: auxin flowing through a cell makes it one, a vessel carries more pumps,
        // and sugar passes fast between two of them.
        let veined = Params {
            vein_rate: 0.01,
            vein_half: 0.3,
            vein_pumps: 2.0,
            sugar_flow: 0.1,
            vein_loads: 3.0,
            ..bench
        };
        // And with the sap moving along them in rounds within each step.
        let rounds = Params {
            sap_rounds: 3.0,
            vein_young: 1.0,
            vein_steep: 4.0,
            made_cytoplasm: 1.0,
            pin_axis: 0.5,
            axis_rate: 0.01,
            skin_axis: 0.7,
            skin_flat: 0.8,
            pin_steep: 3.0,
            bud_leaves: 2.0,
            relay_inner: 0.6,
            ..veined
        };
        // And with sugar gating the call of cytokinin on the relay instead of adding to it.
        let gated = Params {
            tor_relay: 0.0,
            tor_gates: 1.0,
            ..bench
        };
        // And with walls that harden: mature cells stretch past the dividing length.
        let walled = Params {
            wall_hardens: 0.01,
            wall_longest: 6.0,
            ..bench
        };
        // And with sugar waking a meristematic cell only as far as it hears auxin.
        let auxin_woken = Params {
            tor_auxin: 1.0,
            tor_auxin_half: 0.5,
            ..bench
        };
        // And with darkness letting cells stretch with little auxin.
        let etiolated = Params {
            pif_stretch: 0.7,
            dark_stretch: 2.0,
            ..bench
        };
        // And with cells drawn toward the moves of their neighbours.
        // (and with the genes of an organ keeping some cells out of the meristem).
        let glued = Params {
            slide_drag: 0.6,
            organ_silences: 1.0,
            ..bench
        };
        // New organs founded where the cells answer as organs, for good.
        let founded = Params {
            bud_organ: 0.05,
            bud_rate: 0.01,
            bud_leaves: 2.0,
            organ_silences: 1.0,
            ..bench
        };
        // The meristem identity held by the cytokinin it makes.
        let looped = Params {
            identity_ck: 1.0,
            identity_auxin: 1.0,
            stm_ck: 0.05,
            ..bench
        };
        // The competence to make the relay read on the meristem identity, not on youth.
        let competent = Params {
            relay_young: 1.0,
            relay_identity: 0.7,
            ..bench
        };
        for p in [
            bench,
            committed,
            veined,
            rounds,
            gated,
            walled,
            auxin_woken,
            etiolated,
            glued,
            founded,
            looped,
            competent,
        ] {
            let mut start = lattice(500, 4096, &p);
            for i in 0..start.count {
                start.sap[i][geno_sim::cells::SUGAR] = 0.01 * (i % 300) as f32;
                start.youth[i] = (i % 11) as f32 / 10.0;
                start.meristem[i] = (i % 7) as f32 / 6.0;
                // Some cells with the genes of a new organ on, more or less.
                start.bud[i] = (i % 3) as f32 * 0.4;
                start.sap[i][geno_sim::cells::VEIN] = (i % 5) as f32 / 4.0;
                // Axes that point every way, more or less firmly held.
                let t = i as f32 * 0.7;
                start.axis[i] = [t.cos(), 0.3 * t.sin(), t.sin()].map(|v| v * (i % 4) as f32 / 3.0);
                // Lineage tags of every part, handed down through the divisions.
                start.origin[i] = (i % 6) as u32;
                // Walls from soft to rigid.
                start.wall[i] = (i % 4) as f32 / 3.0;
                // Some cells of an organ.
                start.organ[i] = (i % 2) as f32;
                start.shoot[i] = ((i / 2) % 2) as f32;
                // Last moves every way.
                start.moved[i] = [0.01 * (t * 1.3).sin(), 0.01 * t.cos(), 0.005 * (i % 3) as f32];
            }
            let mut gpu = GpuSim::new(&p, &start, adapter)?;
            let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
            eprintln!("{adapter:?} {gap:?}");
            assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
            assert_eq!(gap.origin, 0, "{adapter:?} {gap:?}");
            assert!(
                gap.position <= 1e-3
                    && gap.mass <= 1e-4
                    && gap.sap <= 1e-4
                    && gap.youth <= 1e-4
                    && gap.meristem <= 1e-4
                    && gap.wall <= 1e-4
                    && gap.pin <= 1e-3,
                "{adapter:?} {gap:?}"
            );
            // The rules are at work: some cells hold sugar, some have lost their identity.
            let cells = gpu.snapshot()?;
            assert!(
                cells.sap[..cells.count]
                    .iter()
                    .any(|s| s[geno_sim::cells::SUGAR] > 0.0)
            );
        }
        Ok(())
    })
}

// A plant that starts from the organised embryo (docs/Embryon de la graine.md) rather than the
// round seed, grown by the bench seedling: the card stays with the judge cell by cell, parts of
// the embryo included.
#[test]
fn the_embryo_lives_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            embryo: 1.0,
            ..geno_sim::checks::seedling()
        };
        let start = geno_sim::Cells::start(&p, 4096, 1.0).map_err(EngineError)?;
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        eprintln!("{adapter:?} {gap:?}");
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert_eq!(gap.origin, 0, "{adapter:?} {gap:?}");
        assert!(
            gap.position <= 1e-3
                && gap.mass <= 1e-4
                && gap.sap <= 1e-4
                && gap.youth <= 1e-4
                && gap.meristem <= 1e-4
                && gap.pin <= 1e-3,
            "{adapter:?} {gap:?}"
        );
        Ok(())
    })
}

// Cells that stretch faster in the dark: same shapes on the card as on the judge. The test tissue
// straddles the soil surface, so some of its cells are lit and others not.
#[test]
fn cells_stretch_in_the_dark_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            dark_stretch: 4.0,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Cytokinin made by the young skin alone: same making on the card as on the judge, over a tissue
// whose youths spread from mature to young.
#[test]
fn the_young_skin_makes_cytokinin_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            ck_skin: 1.0,
            ck_light: 1.0,
            ..stretching()
        };
        let mut start = lattice(500, 4096, &p);
        for i in 0..start.count {
            start.youth[i] = (i % 11) as f32 / 10.0;
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// The skin sends a repressor that keeps the relay out of the layers under it (Gruel et al.
// 2016): same repressor and same hormones on the card as on the judge, cell by cell, over a
// tissue whose skin forms as it goes. The relay is not sown: sown around the threshold of its
// steep switch, the software adapter drifts from the judge by a rounding the switch amplifies
// (measured 2026-12-13: 2e-3 at 1 to 2.8, none at 5 to 6.8).
#[test]
fn the_skin_represses_the_relay_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            skin_represses: 0.2,
            ck_skin: 1.0,
            ck_light: 1.0,
            ..stretching()
        };
        let mut start = lattice(500, 4096, &p);
        for i in 0..start.count {
            start.youth[i] = (i % 11) as f32 / 10.0;
            start.repressor[i] = (i % 5) as f32 * 0.4;
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        assert!(
            gap.repressor <= 1e-4 && gap.hormone <= 1e-4,
            "{adapter:?} {gap:?}"
        );
        // The rule did run: the repressor moved away from where it started.
        let after = gpu.snapshot()?;
        let moved = (0..start.count).any(|i| (after.repressor[i] - start.repressor[i]).abs() > 1e-3);
        assert!(moved, "{adapter:?}");
        Ok(())
    })
}

// Young cells make more auxin: same making on the card as on the judge, over a tissue whose
// youths spread from mature to young.
#[test]
fn young_cells_make_auxin_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            young_production: 0.02,
            ..stretching()
        };
        let mut start = lattice(500, 4096, &p);
        for i in 0..start.count {
            start.youth[i] = (i % 11) as f32 / 10.0;
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Pumps strong enough to send more than a cell holds: it shares what it holds, the same on the
// card as on the judge.
#[test]
fn bounded_pumping_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            polar: 0.6,
            pin_rate: 0.05,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Pumps that hold their place: same pumps on the card as on the judge.
#[test]
fn pumps_hold_their_place_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            pin_hold: 1.0,
            pin_rate: 0.01,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Heavy grains only where auxin peaks: same pumps on the card as on the judge.
// Growth directions that turn away from the strongest pull: outer cells become skin within the
// run (fast here), and every cell takes in what its neighbours do to it, shares it with them and
// turns by it (fast here too).
#[test]
fn skin_forms_and_cells_turn_across_the_pull_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            skin_rate: 0.2,
            stress_align: 20.0,
            stress_memory: 0.2,
            stress_spread: 0.03,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(
            gap.position <= 1e-3
                && gap.mass <= 1e-4
                && gap.skin <= 1e-4
                && gap.direction <= 1e-4
                && gap.felt <= 1e-5,
            "{adapter:?} {gap:?}"
        );
        // The run is about something: a skin formed, and the directions turned.
        let cells = gpu.snapshot()?;
        let skin = (0..cells.count).filter(|&i| cells.skin[i] > 0.5).count();
        let turned = (0..start.count)
            .filter(|&i| {
                let (a, b) = (
                    geno_sim::shape::dir(&start.shape[i]),
                    geno_sim::shape::dir(&cells.shape[i]),
                );
                (0..3).map(|k| a[k] * b[k]).sum::<f32>() < 0.99
            })
            .count();
        assert!(
            skin > 50 && turned > 50,
            "{adapter:?} {skin} skin cells, {turned} turned"
        );
        Ok(())
    })
}

#[test]
fn heavy_grains_follow_auxin_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            statolith_half: 0.5,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Pumps a cell carries as far as it answers auxin, and the relay that holds that answer down:
// the same on the card as on the judge (the test tissue starts with relay in every other cell).
#[test]
fn cells_carry_pumps_as_far_as_they_answer_auxin_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            pin_half: 0.5,
            relay_dulls: 1.0,
            ..stretching()
        };
        let mut start = lattice(500, 4096, &p);
        for i in (0..start.count).step_by(2) {
            start.h[i][geno_sim::cells::RELAY] = 3.0;
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Pumps the skin carries whatever it holds, walls that soften under the skin, auxin the skin
// takes up: the same on the card as on the judge (the tissue starts with cytokinin everywhere and relay in every other cell, and
// its outer cells become skin fast).
#[test]
fn pumps_and_walls_follow_the_auxin_answer_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            pin_half: 0.5,
            relay_dulls: 1.0,
            wall_soft: 2.0,
            skin_takes: 2.0,
            bud_half: 0.5,
            skin_rate: 0.2,
            ..stretching()
        };
        let mut start = lattice(500, 4096, &p);
        for i in 0..start.count {
            start.h[i][1] = 100.0;
        }
        for i in (0..start.count).step_by(2) {
            start.h[i][geno_sim::cells::RELAY] = 3.0;
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.counts.0 > start.count, "{adapter:?} no cell divided: {gap:?}");
        assert!(
            gap.position <= 1e-3 && gap.mass <= 1e-4 && gap.pin <= 1e-3,
            "{adapter:?} {gap:?}"
        );
        Ok(())
    })
}

// Auxin that lifts the brakes on cytokinin: same relay making on the card as on the judge.
#[test]
fn auxin_lifts_the_brakes_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            auxin_lifts: 2.0,
            ck_brake: 15.0,
            relay_steep: 4.0,
            relay_frees: 0.5,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// Auxin that breaks itself down where a cell is full of it: same loss on the card as on the judge.
#[test]
fn auxin_breaks_down_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            burn: 0.01,
            burn_half: 1.0,
            ..stretching()
        };
        let start = lattice(500, 4096, &p);
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

// The flank answers auxin: young skin cells switch on a new organ where their auxin peaks, the
// same on the card as on the judge (the test tissue starts full of auxin, and its outer cells
// become skin fast).
#[test]
fn skin_cells_switch_on_a_new_organ_like_on_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params {
            skin_rate: 0.2,
            bud_rate: 0.1,
            bud_half: 0.5,
            ..stretching()
        };
        // A cell answers auxin only as far as it hears cytokinin: the tissue starts with some.
        let mut start = lattice(500, 4096, &p);
        for i in 0..start.count {
            start.h[i][1] = 100.0;
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, exact_steps(adapter))?;
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(
            gap.position <= 1e-3 && gap.mass <= 1e-4 && gap.bud <= 1e-4,
            "{adapter:?} {gap:?}"
        );
        let cells = gpu.snapshot()?;
        let (on, not) = (
            (0..cells.count).filter(|&i| cells.bud[i] > 0.3).count(),
            (0..cells.count).filter(|&i| cells.bud[i] < 0.03).count(),
        );
        assert!(on > 20 && not > 20, "{adapter:?} {on} switched on, {not} not");
        Ok(())
    })
}

#[test]
fn matches_the_judge_through_a_plate_and_a_cut() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        // A few cells, ready at once: they engage, their plates cross them, they are cut, and the
        // daughters' flat faces meet.
        let p = Params::default();
        let mut start = lattice(4, 64, &p);
        for i in 0..start.count {
            start.pr[i][3] = p.r_div;
            start.shape[i] = geno_sim::shape::sphere(p.r_div, [0.0, 0.0, 1.0]);
        }
        let mut gpu = GpuSim::new(&p, &start, adapter)?;
        let gap = gap_to_judge(&mut gpu, &p, &start, 60)?;
        assert!(gap.counts.0 > 4, "{adapter:?} no cut in 60 steps: {gap:?}");
        assert_eq!(gap.counts.0, gap.counts.1, "{adapter:?} {gap:?}");
        assert!(gap.position <= 1e-3 && gap.mass <= 1e-4, "{adapter:?} {gap:?}");
        Ok(())
    })
}

/// Cells already cut twice, each with its plate one round from the rim: the next cut makes
/// daughters inherit a face and drop one. Room for `room` daughters beyond the cells.
fn about_to_cut(p: &Params, room: usize) -> geno_sim::Cells {
    use geno_sim::shape::{FACES, PLATE, PLATE_DIR, sphere};
    let mut cells = lattice(4, 4 + room, p);
    for i in 0..cells.count {
        let mut s = sphere(p.r_div, [0.0, 0.0, 1.0]);
        let tilt = 0.2 * i as f32;
        let (c, sn) = (tilt.cos(), tilt.sin());
        s[FACES[0]..FACES[0] + 4].copy_from_slice(&[c, sn, 0.0, 0.5 * p.r_div]);
        s[FACES[1]..FACES[1] + 4].copy_from_slice(&[0.0, -sn, c, 0.6 * p.r_div]);
        let dir = [0.6, 0.0, -0.8];
        s[PLATE_DIR..PLATE_DIR + 3].copy_from_slice(&dir);
        s[PLATE] = geno_sim::cut::rim(&s, &dir) - 0.5 * p.plate_speed;
        cells.pr[i][3] = geno_sim::cut::radius_cut(&s);
        cells.shape[i] = s;
    }
    cells
}

/// Largest difference between the shapes of two tissues, entry by entry (free faces skipped).
fn shape_gap(a: &geno_sim::Cells, b: &geno_sim::Cells) -> f32 {
    let mut worst = 0.0f32;
    for (x, y) in a.shapes().iter().zip(b.shapes().iter()) {
        for (u, v) in x.iter().zip(y.iter()) {
            if u.abs() < 1e29 && v.abs() < 1e29 {
                worst = worst.max((u - v).abs());
            } else if (u.abs() < 1e29) != (v.abs() < 1e29) {
                return f32::INFINITY;
            }
        }
    }
    worst
}

// A cut of a cut cell: each daughter keeps the new face and the first face of her mother that
// still cuts her, the other is dropped; with no room left, the plate waits at the rim. The shaders
// do both as the judge does, face by face.
#[test]
fn cut_cells_inherit_and_drop_faces_like_the_judge() -> Result<(), EngineError> {
    on_each_adapter(|adapter| {
        let p = Params::default();
        for room in [64, 0] {
            let start = about_to_cut(&p, room);
            let mut gpu = GpuSim::new(&p, &start, adapter)?;
            let mut judge = geno_sim::reference::Reference::new(&p, &start);
            for _ in 0..2 {
                gpu.step();
                gpu.divide();
                judge.step();
                judge.divide();
            }
            let (g, j) = (gpu.snapshot()?, judge.snapshot()?);
            assert_eq!(g.count, j.count, "{adapter:?} room {room}");
            let expected = if room > 0 { 8 } else { 4 };
            assert_eq!(j.count, expected, "{adapter:?} room {room}");
            let gap = shape_gap(&g, &j);
            assert!(gap < 1e-3, "{adapter:?} room {room}: shapes differ by {gap}");
        }
        Ok(())
    })
}
