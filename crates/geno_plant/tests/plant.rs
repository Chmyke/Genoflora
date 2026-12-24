//! A seedling grown once from its seed, then looked at: each test reads a result that no rule
//! describes. Bounds are wide on purpose: they say what a plant is, not which one it must be.

use geno_plant::measure::{Report, report};
use geno_plant::{Genome, Plant, Tissue};
use glam::Vec3;
use std::sync::LazyLock;

struct Grown {
    plant: Plant,
    report: Report,
    /// Least share of the way to rest that the tissue went in one step.
    share: f32,
}

fn grow(genome: Genome, steps: u32) -> Grown {
    let mut plant = Plant::seed(genome);
    let mut share = 1.0f32;
    for _ in 0..steps {
        plant.step();
        share = share.min(plant.share);
    }
    Grown {
        report: report(&plant),
        plant,
        share,
    }
}

static SEEDLING: LazyLock<Grown> = LazyLock::new(|| grow(Genome::default(), 400));

fn mean(points: impl Iterator<Item = Vec3>) -> Vec3 {
    let (sum, n) = points.fold((Vec3::ZERO, 0.0f32), |(s, n), p| (s + p, n + 1.0));
    sum / n.max(1.0)
}

/// Angle from the vertical, in degrees, of the line between the mean of the cells at two depths.
fn lean(t: &Tissue, shoot: bool, from: f32, to: f32) -> f32 {
    let at = |y: f32| {
        let own = t
            .cells
            .iter()
            .zip(&t.pos)
            .filter(move |(c, p)| c.shoot == shoot && c.organ < 0.5 && (p.y - y).abs() < 3.0);
        mean(own.map(|(_, p)| *p))
    };
    (at(to) - at(from))
        .angle_between(Vec3::Y * (to - from).signum())
        .to_degrees()
}

/// WHY: for a day the cotyledons stuck out of the soil from the first step, and nobody saw it.
#[test]
fn the_seed_starts_wholly_buried_however_it_lies() {
    for tilt in [0.0, 12.0, 90.0, 180.0] {
        let top = report(&Plant::seed(Genome {
            tilt,
            ..Genome::default()
        }))
        .top;
        assert!(top < -2.0, "tilted by {tilt}, it reaches {top}");
    }
}

/// WHY: a tip that founds its leaves under the soil founds them all at once, in one clump.
#[test]
fn no_leaf_is_founded_before_the_tip_sees_light() {
    let plant = grow(
        Genome {
            depth: 40.0,
            ..Genome::default()
        },
        60,
    )
    .plant;
    let t = &plant.tissue;
    assert!(
        t.pos.iter().all(|p| p.y < 0.0),
        "too long a wait: the plant is out"
    );
    assert!(
        t.cells.iter().all(|c| c.label <= 2),
        "a leaf was founded in the dark"
    );
}

#[test]
fn it_comes_up_and_turns_green() {
    let (r, t) = (&SEEDLING.report, &SEEDLING.plant.tissue);
    assert!(r.top > 60.0, "it only reaches {} above the soil", r.top);
    let lit: Vec<f32> = t
        .cells
        .iter()
        .zip(&t.pos)
        .filter(|(c, p)| c.skin && p.y > 10.0 && c.age > 0.3)
        .map(|(c, _)| c.green)
        .collect();
    let green = lit.iter().sum::<f32>() / lit.len().max(1) as f32;
    assert!(green > 0.7, "the skin above the soil is only {green} green");
    let pale = t
        .cells
        .iter()
        .filter(|c| !c.shoot)
        .map(|c| c.green)
        .fold(0.0, f32::max);
    assert_eq!(pale, 0.0, "the root stays pale");
}

#[test]
fn its_stem_is_thin_and_stands_up() {
    let r = &SEEDLING.report;
    assert!(
        r.stalk.x > 5.0 * r.stalk.y,
        "the stem is {} long and {} wide",
        r.stalk.x,
        r.stalk.y
    );
    let lean = lean(&SEEDLING.plant.tissue, true, 5.0, 0.6 * r.top);
    assert!(lean < 25.0, "the stem leans by {lean} degrees");
}

#[test]
fn each_tip_keeps_one_living_centre() {
    let r = &SEEDLING.report;
    assert_eq!(r.spots, [1, 1], "one centre in the shoot, one in the root");
    assert!(
        r.centre.iter().all(|&n| (30..600).contains(&n)),
        "centres of {:?} cells",
        r.centre
    );
}

#[test]
fn it_opens_two_flat_cotyledons_then_makes_leaves_by_itself() {
    let r = &SEEDLING.report;
    for o in &r.organs[..2] {
        assert!(
            o.size.y > 3.0 * o.size.z,
            "a cotyledon is {} wide and {} thick",
            o.size.y,
            o.size.z
        );
    }
    let leaves = r.organs[2..].iter().filter(|o| o.cells > 300).count();
    assert!((3..20).contains(&leaves), "{leaves} leaves");
}

/// Most, not all: a leaf now and then keeps only its lower face (one out of 21 over three seeds).
#[test]
fn its_leaves_have_an_upper_and_a_lower_face() {
    let (r, t) = (&SEEDLING.report, &SEEDLING.plant.tissue);
    let up = |label: u32| {
        let skin = t
            .cells
            .iter()
            .filter(|c| c.organ > 0.5 && c.label == label && c.skin);
        let (up, all) = skin.fold((0.0f32, 0.0f32), |(up, all), c| {
            (up + f32::from(c.face > 0.0), all + 1.0)
        });
        up / all
    };
    let shares: Vec<f32> = r
        .organs
        .iter()
        .filter(|o| o.cells > 300)
        .map(|o| up(o.label))
        .collect();
    let both = shares.iter().filter(|up| (0.15..0.85).contains(*up)).count();
    assert!(
        both * 5 >= shares.len() * 4,
        "share of upper face, leaf by leaf: {shares:?}"
    );
}

#[test]
fn its_root_goes_straight_down() {
    let r = &SEEDLING.report;
    assert!(r.bottom < -90.0, "the root only reaches {}", r.bottom);
    let lean = lean(&SEEDLING.plant.tissue, false, r.bottom + 40.0, r.bottom + 8.0);
    assert!(lean < 20.0, "the root tip heads {lean} degrees away from down");
}

#[test]
fn its_tissue_is_whole_and_its_root_full() {
    let t = &SEEDLING.plant.tissue;
    assert!(t.pos.iter().all(|p| p.is_finite()));
    let mut seen = vec![false; t.len()];
    let mut group = vec![0usize];
    seen[0] = true;
    while let Some(i) = group.pop() {
        let w = &t.walls[i];
        for &j in &w.to[..w.len()] {
            if !std::mem::replace(&mut seen[j as usize], true) {
                group.push(j as usize);
            }
        }
    }
    assert!(seen.iter().all(|s| *s), "a cell came loose");
    // WHY: a root whose cells do not swell into the gaps goes hollow. 9 % of its inner cells then sit
    // beside a gap with that rule, 14 % without.
    let inner: Vec<usize> = (0..t.len())
        .filter(|&i| !t.cells[i].skin && !t.cells[i].shoot)
        .collect();
    let bare = inner.iter().filter(|&&i| t.void(i) != Vec3::ZERO).count() as f32 / inner.len() as f32;
    assert!(
        bare < 0.12,
        "{bare} of the inner cells of the root sit beside a gap"
    );
    assert!(
        SEEDLING.report.strain < 0.05,
        "walls are {} away from rest",
        SEEDLING.report.strain
    );
}

/// WHY: a seedling once stopped moving at step 350 while its cells went on growing.
#[test]
fn its_tissue_never_freezes() {
    assert!(
        SEEDLING.share > 0.2,
        "in one step the tissue only went {} of the way",
        SEEDLING.share
    );
}

/// No rule says up or down to the plant: starch falls in each cell, and the organs turn.
#[test]
fn a_seed_lying_flat_still_sends_its_stem_up_and_its_root_down() {
    let flat = Genome {
        tilt: 90.0,
        ..Genome::default()
    };
    let (before, after) = (report(&Plant::seed(flat)), grow(flat, 260).report);
    assert!(after.top > 15.0, "the stem only reaches {}", after.top);
    let down = before.bottom - after.bottom;
    assert!(down > 40.0, "the root only went down by {down}");
}

#[test]
fn the_same_seed_gives_the_same_plant_whatever_the_threads() {
    let on = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("threads");
        pool.install(|| grow(Genome::default(), 40).plant)
    };
    let (one, many) = (on(1), on(7));
    assert_eq!(one.tissue.len(), many.tissue.len());
    let bits = |p: &Plant| {
        p.tissue
            .pos
            .iter()
            .map(|p| p.to_array().map(f32::to_bits))
            .collect::<Vec<_>>()
    };
    assert!(bits(&one) == bits(&many), "not the same to the last bit");
    assert_eq!(one.sugar.to_bits(), many.sugar.to_bits());
}

#[test]
fn another_seed_gives_another_plant() {
    let of = |seed: f32| {
        grow(
            Genome {
                seed,
                ..Genome::default()
            },
            40,
        )
        .plant
        .tissue
    };
    let (a, b) = (of(1.0), of(2.0));
    assert!(a.len() != b.len() || a.pos != b.pos);
}
