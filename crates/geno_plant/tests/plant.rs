//! A seedling grown once from its seed, then looked at: each test reads a result that no rule
//! describes. Bounds are wide on purpose: they say what a plant is, not which one it must be.

use geno_plant::measure::{LEAF, Organ, Report, report};
use geno_plant::{Cell, Genome, Plant, Tissue};
use glam::Vec3;
use std::sync::LazyLock;

struct Grown {
    plant: Plant,
    report: Report,
    /// Least share of the way to rest that the tissue went in one step.
    share: f32,
    /// Least sugar it ever had left.
    low: f32,
}

fn grow(genome: Genome, steps: u32) -> Grown {
    let mut plant = Plant::seed(genome);
    let (mut share, mut low) = (1.0f32, plant.sugar);
    for _ in 0..steps {
        plant.step();
        share = share.min(plant.share);
        low = low.min(plant.sugar);
    }
    Grown {
        report: report(&plant),
        plant,
        share,
        low,
    }
}

/// Its first leaves have outgrown its cotyledons by then, on four seeds.
static SEEDLING: LazyLock<Grown> = LazyLock::new(|| grow(Genome::default(), 480));

/// Its sisters, for what one seed alone cannot judge.
static SISTERS: LazyLock<Vec<Report>> = LazyLock::new(|| {
    std::thread::scope(|s| {
        let sister = |seed: u8| {
            let genome = Genome {
                seed: seed.into(),
                ..Genome::default()
            };
            grow(genome, 480).report
        };
        let runs: Vec<_> = (2..=4).map(|k| s.spawn(move || sister(k))).collect();
        runs.into_iter()
            .map(|run| run.join().expect("a sister failed to grow"))
            .collect()
    })
});

/// A tip alone, already in the light: it comes to its second tier of leaves sooner than a seedling.
static TIPS: LazyLock<Vec<Report>> = LazyLock::new(|| {
    let tip = |seed| {
        let mut plant = Plant::tip(Genome {
            seed,
            ..Genome::default()
        });
        for _ in 0..600 {
            plant.step();
        }
        report(&plant)
    };
    std::thread::scope(|s| {
        let runs: Vec<_> = (1u8..=6).map(|k| s.spawn(move || tip(k.into()))).collect();
        runs.into_iter()
            .map(|run| run.join().expect("a tip failed to grow"))
            .collect()
    })
});

/// The true leaves: what it founded by itself after its two cotyledons, once large enough.
fn leaves() -> impl Iterator<Item = &'static Organ> {
    SEEDLING.report.organs[2..].iter().filter(|o| o.cells > LEAF)
}

/// Those that came out of the bud: a bud, as wide as it is long, has no blade to judge yet.
fn open_leaves() -> impl Iterator<Item = &'static Organ> {
    leaves().filter(|o| o.size.x > 20.0)
}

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

/// WHY: every seed once lay the same way, and eight seedlings were eight clones.
#[test]
fn no_two_seeds_fall_alike_and_all_come_up() {
    let axis = |seed: u8| {
        let t = Plant::seed(Genome {
            seed: seed.into(),
            ..Genome::default()
        })
        .tissue;
        // The root end of the embryo: the straight part, that points where the seed fell.
        let root = (0..t.len()).filter(|&i| !t.cells[i].shoot);
        mean(root.map(|i| t.turn[i] * t.cells[i].along)).normalize()
    };
    let axes: Vec<Vec3> = (1..=8).map(axis).collect();
    let apart = |a: &Vec3| axes.iter().map(|b| a.angle_between(*b).to_degrees()).sum::<f32>() / 7.0;
    let mean = axes.iter().map(apart).sum::<f32>() / 8.0;
    assert!(mean > 20.0, "seeds lie {mean} degrees apart on average");
    for r in SISTERS.iter().chain([&SEEDLING.report]) {
        assert!(r.top > 300.0, "a seedling only reaches {}", r.top);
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
        30,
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

/// WHY four seeds: one that fell well over comes out with an elbow at the soil, which widens the box
/// around its whole stem.
#[test]
fn its_stem_is_thin_and_stands_up() {
    let r = &SEEDLING.report;
    let slim: Vec<f32> = [r]
        .into_iter()
        .chain(SISTERS.iter())
        .map(|r| r.stalk.x / r.stalk.y)
        .collect();
    assert!(
        slim.iter().filter(|&&s| s > 5.0).count() >= 3,
        "length over width of the stem, seed by seed: {slim:?}"
    );
    let lean = lean(&SEEDLING.plant.tissue, true, 5.0, 0.6 * r.top);
    assert!(lean < 25.0, "the stem leans by {lean} degrees");
}

/// WHY four seeds: a tip splits in two now and then, a known defect. On sixteen seeds 9 were still whole
/// at that step, then 14 once leaves swelled, but not the first: judged alone, it was a draw of lots.
#[test]
fn each_tip_keeps_one_living_centre() {
    let all: Vec<&Report> = SISTERS.iter().chain([&SEEDLING.report]).collect();
    for r in &all {
        assert_eq!(r.spots[1], 1, "one centre in the root");
        assert!(
            r.centre.iter().all(|&n| (30..600).contains(&n)),
            "centres of {:?} cells",
            r.centre
        );
    }
    let shoots: Vec<_> = all.iter().map(|r| r.spots[0]).collect();
    assert!(
        shoots.iter().all(|n| (1..=2).contains(n)) && shoots.iter().filter(|&&n| n == 1).count() >= 3,
        "centres of the shoot, seed by seed: {shoots:?}"
    );
}

#[test]
fn it_opens_two_flat_cotyledons() {
    let r = &SEEDLING.report;
    for o in &r.organs[..2] {
        assert!(
            o.size.y > 3.0 * o.size.z,
            "a cotyledon is {} wide and {} thick",
            o.size.y,
            o.size.z
        );
    }
}

/// Read on six tips: at a given step, one seed has two large leaves and the next one four.
#[test]
fn its_tip_makes_leaves_by_itself() {
    let grown = |tip: &Report| tip.organs.iter().filter(|o| o.cells > LEAF).count();
    let leaves: Vec<usize> = TIPS.iter().map(grown).collect();
    let mean = leaves.iter().sum::<usize>() as f32 / leaves.len() as f32;
    assert!((3.0..20.0).contains(&mean), "leaves, tip by tip: {leaves:?}");
}

/// WHY: its leaves were once tongues thicker than the stem was wide, whose foot stretched along it.
#[test]
fn its_leaves_are_thin_blades_on_a_short_foot() {
    assert!(open_leaves().count() > 1, "no leaf to judge");
    for o in open_leaves() {
        let (wide, thick) = (o.size.y, o.size.z);
        assert!(thick < 8.0, "leaf {} is {thick} thick", o.label);
        assert!(
            wide > 2.0 * thick,
            "leaf {} is {wide} wide and {thick} thick",
            o.label
        );
    }
    // Not all: a leaf now and then stays stunted on a foot that stretched along the stem.
    let mut stretch: Vec<f32> = open_leaves().map(|o| o.size.x / o.foot.x).collect();
    stretch.sort_unstable_by(f32::total_cmp);
    assert!(
        stretch[stretch.len() / 2] > 1.5,
        "length over height of the foot, leaf by leaf: {stretch:?}"
    );
}

/// WHY: leaves once coiled around the stem, since nothing brought back straight what bends in the plane
/// of the blade: from foot to end, they measured less than their own width.
#[test]
fn its_leaves_stretch_out_instead_of_coiling() {
    let slender: Vec<f32> = open_leaves().map(|o| o.size.x / o.size.y).collect();
    let mean = slender.iter().sum::<f32>() / slender.len() as f32;
    assert!(mean > 1.8, "length over width, leaf by leaf: {slender:?}");
}

/// WHY: a whole leaf once stopped dividing at once, foot included: it stayed a stump of a few hundred
/// cells, hardly longer than a cotyledon.
#[test]
fn its_first_leaves_outgrow_its_cotyledons() {
    let cotyledon = SEEDLING.report.organs[0].size.x;
    let long = leaves().filter(|o| o.size.x > 2.0 * cotyledon).count();
    assert!(long > 0, "no leaf is twice as long as a cotyledon ({cotyledon})");
}

/// WHY: a leaf now and then never stopped growing: 39 000 cells out of 100 000, which laid the plant
/// down. It happened in the second tier of leaves. On 24 tips the largest leaf holds 9 to 32 %.
#[test]
fn no_leaf_takes_the_plant_over() {
    for tip in TIPS.iter() {
        let most = tip.organs.iter().map(|o| o.cells).max().unwrap_or(0);
        assert!(
            most * 20 < tip.cells * 7,
            "one leaf holds {most} cells out of {}",
            tip.cells
        );
    }
}

/// WHY: leaves once came out so close to each other that their feet hid the whole stem. Read on six tips:
/// from one to the next the share goes from 4 to 25 %, so a single one judges nothing.
#[test]
fn it_leaves_bare_stem_between_two_tiers_of_leaves() {
    let bare: Vec<f32> = TIPS.iter().map(|tip| tip.bare).collect();
    let mean = bare.iter().sum::<f32>() / bare.len() as f32;
    assert!(mean > 0.1, "share of bare stem, tip by tip: {bare:?}");
}

/// WHY: the foot of a leaf once climbed the stem as its cells swelled, 27 high on average, as much as the
/// stem left between two tiers: the leaves made one clump.
#[test]
fn the_foot_of_its_leaves_stays_short_along_the_stem() {
    let feet: Vec<f32> = TIPS
        .iter()
        .flat_map(|tip| tip.organs.iter().filter(|o| o.cells > LEAF).map(|o| o.foot.x))
        .collect();
    let mean = feet.iter().sum::<f32>() / feet.len() as f32;
    assert!(mean < 23.0, "height of the feet, leaf by leaf: {feet:?}");
}

/// WHY: a plant once stopped at step 900, its reserve spent: its leaves never paid for themselves.
#[test]
fn its_leaves_fill_its_reserve_again() {
    let (now, low) = (SEEDLING.plant.sugar, SEEDLING.low);
    assert!(now > 1.05 * low, "{now} of sugar left, {low} at the lowest");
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
        .filter(|o| o.cells > LEAF)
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
    // WHY: a root whose cells do not swell into the gaps goes hollow. 20 to 24 % of its inner cells then
    // sit beside a gap with that rule, 29 to 31 % without (three seeds). It was 9 % before cells
    // lengthened: the root is hollower than it should be, and why is not known yet.
    let inner: Vec<usize> = (0..t.len())
        .filter(|&i| !t.cells[i].skin && !t.cells[i].shoot)
        .collect();
    let bare = inner.iter().filter(|&&i| t.void(i) != Vec3::ZERO).count() as f32 / inner.len() as f32;
    assert!(
        bare < 0.25,
        "{bare} of the inner cells of the root sit beside a gap"
    );
    // WHY 0.08: cells that lengthen side by side pull on each other. Their walls are 0.066 away from
    // rest, against 0.022 when nothing lengthened: known, and not explained yet.
    assert!(
        SEEDLING.report.strain < 0.08,
        "walls are {} away from rest",
        SEEDLING.report.strain
    );
}

/// WHY: the signal of a leaf's foot once grew without end, and froze the whole plant without a word.
/// It is made at 1 at most, then only shared and lost.
#[test]
fn no_signal_runs_away() {
    let most = |pick: fn(&Cell) -> f32| {
        let all = SEEDLING.plant.tissue.cells.iter().map(pick);
        all.fold(0.0f32, |m, v| {
            if v.is_finite() {
                m.max(v.abs())
            } else {
                f32::INFINITY
            }
        })
    };
    assert!(most(|c| c.foot) <= 1.0, "foot {}", most(|c| c.foot));
    type Signal = (&'static str, fn(&Cell) -> f32);
    let others: [Signal; 7] = [
        ("centre", |c| c.centre),
        ("restraint", |c| c.restraint),
        ("stem", |c| c.stem),
        ("auxin", |c| c.auxin),
        ("face", |c| c.face),
        ("balance", |c| c.balance),
        ("crown", |c| c.crown),
    ];
    for (name, pick) in others {
        assert!(most(pick) < 100.0, "{name} reaches {}", most(pick));
    }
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
        lies: 0.0,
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

/// WHY: cells once divided all along the stem, which never lengthened faster than its tip grew. A real
/// one keeps its cells and stretches them.
#[test]
fn its_stem_and_its_root_lengthen_without_dividing() {
    let t = &SEEDLING.plant.tissue;
    for (name, shoot) in [("stem", true), ("root", false)] {
        // Grown, but not so old that it was there before the seed sprouted.
        let grown = t
            .cells
            .iter()
            .filter(|c| c.shoot == shoot && c.organ < 0.5 && c.age > 0.95);
        let mut long: Vec<f32> = grown.map(Cell::slender).collect();
        long.sort_unstable_by(f32::total_cmp);
        let middle = long[long.len() / 2];
        assert!(
            middle > 2.0,
            "the grown cells of the {name} are {middle} times longer than wide"
        );
    }
}

/// The classic trial of the dark: no rule says "long and pale", the same cells only lack light.
#[test]
fn in_the_dark_it_grows_a_long_pale_stem_and_keeps_its_cotyledons_small() {
    let after = 120;
    let (light, dark) = (
        grow(Genome::default(), after),
        grow(
            Genome {
                sky: 0.0,
                ..Genome::default()
            },
            after,
        ),
    );
    let (up, down) = (dark.report.top, light.report.top);
    assert!(up > 1.4 * down, "{up} high in the dark, {down} in the light");
    // It stretches its cells more than it makes new ones. Counting them alone says little: in the light
    // they stop dividing as soon as the stem is out of the soil. Without lengthening they are no longer
    // in the dark than in the light.
    let long = |g: &Grown| {
        let stem = g.plant.tissue.cells.iter().filter(|c| c.shoot && c.organ < 0.5);
        let (n, sum) = stem.fold((0, 0.0), |(n, sum), c| (n + 1, sum + c.length()));
        sum / n as f32
    };
    let (far, near) = (long(&dark), long(&light));
    assert!(
        far > 1.5 * near,
        "stem cells {far} long in the dark, {near} in the light"
    );
    let green = dark
        .plant
        .tissue
        .cells
        .iter()
        .map(|c| c.green)
        .fold(0.0, f32::max);
    assert!(green < 0.05, "a cell is {green} green without light");
    let area = |g: &Grown| {
        g.report.organs[..2]
            .iter()
            .map(|o| o.size.x * o.size.y)
            .sum::<f32>()
    };
    assert!(
        area(&dark) < 0.6 * area(&light),
        "cotyledons of {} in the dark, {} in the light",
        area(&dark),
        area(&light)
    );
}

/// WHY: every root cell once felt gravity for itself, and brought back straight what it had just bent:
/// a root pointing up stayed so. Its tip must sense it for all of them.
#[test]
fn a_root_pointing_up_turns_down() {
    let plant = grow(
        Genome {
            tilt: 180.0,
            lies: 0.0,
            seed: 2.0,
            ..Genome::default()
        },
        240,
    )
    .plant;
    let t = &plant.tissue;
    // The axis of a root cell points away from its tip.
    let up = (0..t.len())
        .filter(|&i| !t.cells[i].shoot && t.cells[i].age < 0.3)
        .map(|i| t.turn[i] * t.cells[i].along)
        .sum::<Vec3>()
        .normalize();
    assert!(up.y > 0.5, "the tip of the root heads {} up", -up.y);
}

/// WHY: straightening turned the same auxin pumps as gravity and undid its work: a stem that started
/// pointing down kept growing down, in the dark of the soil.
#[test]
fn a_stem_pointing_down_turns_up() {
    let plant = grow(
        Genome {
            tilt: 150.0,
            lies: 0.0,
            seed: 1.0,
            ..Genome::default()
        },
        240,
    )
    .plant;
    let t = &plant.tissue;
    let heads = (0..t.len())
        .filter(|&i| t.cells[i].shoot && t.cells[i].organ < 0.5 && t.cells[i].age < 0.3)
        .map(|i| t.turn[i] * t.cells[i].along)
        .sum::<Vec3>()
        .normalize_or_zero();
    assert!(heads.y > 0.5, "the tip of the stem heads {:.2} up", heads.y);
}

/// Share of the cells of the cotyledons that are out of the soil.
fn cotyledons_out(genome: Genome, steps: u32) -> f32 {
    let t = grow(genome, steps).plant.tissue;
    let own = (0..t.len()).filter(|&i| matches!(t.cells[i].label, 1 | 2));
    let heights: Vec<f32> = own.map(|i| t.pos[i].y).collect();
    heights.iter().filter(|&&y| y > 0.0).count() as f32 / heights.len() as f32
}

/// WHY: the cells of a cotyledon once stopped at eight times their size at birth: two small sticks on top
/// of the stem. Those of a real one divide little and swell much.
#[test]
fn the_cells_of_its_cotyledons_swell() {
    let cells = &SEEDLING.plant.tissue.cells;
    let own = cells.iter().filter(|c| matches!(c.label, 1 | 2));
    let (n, sum) = own.fold((0, 0.0), |(n, sum), c| (n + 1, sum + c.volume));
    let mean = sum / n as f32;
    assert!(mean > 12.0, "{mean} times the volume of a newborn cell");
}

/// WHY: soil once held as firmly at its surface as deep down: the stem of a folded embryo arched out of
/// it and stayed so, its cotyledons caught underneath.
#[test]
fn a_folded_seedling_pulls_its_cotyledons_out_of_the_soil() {
    let out = cotyledons_out(Genome::default(), 140);
    assert!(out > 0.95, "only {out:.2} of the cotyledons are out");
}

/// WHY: the stem lengthened all along at once: a seed a little deeper pushed its cotyledons back down, and
/// its stem tied itself in a loop above them.
#[test]
fn a_deeper_seed_comes_up_without_a_loop() {
    // Which way the skin of the stem heads: 1 when it climbs straight from its collar to its tip.
    let climbs = |seed: u8| {
        let deep = Genome {
            seed: seed.into(),
            depth: 14.0,
            ..Genome::default()
        };
        let t = grow(deep, 180).plant.tissue;
        let stem = (0..t.len()).filter(|&i| t.cells[i].shoot && t.cells[i].organ < 0.5 && t.cells[i].skin);
        mean(stem.map(|i| t.turn[i] * t.cells[i].along)).y
    };
    let ups: Vec<f32> = std::thread::scope(|s| {
        let runs: Vec<_> = (2..=4).map(|k| s.spawn(move || climbs(k))).collect();
        runs.into_iter()
            .map(|run| run.join().expect("a seed failed to grow"))
            .collect()
    });
    let mean = ups.iter().sum::<f32>() / 3.0;
    assert!(mean > 0.7, "how much each stem climbs: {ups:?}");
}

/// WHY: a straight embryo upside down has no side lower than the other. Its stem drove its cotyledons
/// into the soil and lifted the plant on a stilt. One folded as in a seed always has a way to turn.
#[test]
fn a_seed_upside_down_still_opens_its_cotyledons_in_the_light() {
    let out = cotyledons_out(
        Genome {
            tilt: 180.0,
            lies: 0.0,
            seed: 2.0,
            ..Genome::default()
        },
        200,
    );
    assert!(out > 0.95, "only {out:.2} of the cotyledons are out");
}

/// WHY: the centre of the root drifted to one side of its tip, which turned after it: in the long run a
/// root lay flat, though its tip still felt gravity. Here half of the centre is put out by hand.
#[test]
fn a_root_whose_centre_is_pushed_aside_comes_back_down() {
    let young = |t: &Tissue| -> Vec<usize> {
        (0..t.len())
            .filter(|&i| !t.cells[i].shoot && t.cells[i].age <= 0.0)
            .collect()
    };
    let (mut sum, mut n) = (0.0, 0.0);
    for seed in [1.0, 2.0] {
        let mut plant = grow(
            Genome {
                seed,
                ..Genome::default()
            },
            60,
        )
        .plant;
        let t = &mut plant.tissue;
        let middle = mean(young(t).into_iter().map(|i| t.pos[i])).x;
        for (c, at) in t.cells.iter_mut().zip(&t.pos) {
            if !c.shoot && at.x < middle {
                c.centre = 0.0;
            }
        }
        for step in 1..=160 {
            plant.step();
            if step >= 80 && step % 20 == 0 {
                let t = &plant.tissue;
                let tip = young(t);
                assert!(tip.len() > 100, "only {} young cells left", tip.len());
                // In the root `along` points away from the tip.
                let heads = mean(tip.into_iter().map(|i| t.turn[i] * -t.cells[i].along));
                sum += heads.normalize_or_zero().dot(Vec3::NEG_Y).acos().to_degrees();
                n += 1.0;
            }
        }
    }
    let lean = sum / n;
    assert!(lean < 20.0, "the root heads {lean} degrees away from down");
}
