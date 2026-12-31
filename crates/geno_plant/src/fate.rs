//! What each cell does with what it senses: ageing, founding an organ, growing, dividing.

use crate::Genome;
use crate::signals::{blade, heard, loose, swells, young};
use crate::tissue::{Cell, GRAIN, Tissue, draw};
use glam::{Mat3, Vec3};
use rayon::prelude::*;

/// Turns `v` towards `to`, as unit vectors, by a share of the way.
fn lean(v: Vec3, to: Vec3, share: f32) -> Vec3 {
    let to = to.normalize_or_zero();
    (v + (to - v) * share).try_normalize().unwrap_or(v)
}

/// What the neighbours show a cell, in its own frame.
struct Around {
    stem: Vec3,
    /// Away from the foot of the organ.
    away: Vec3,
    face: Vec3,
    along: Vec3,
    across: Vec3,
    glow: f32,
    bend: Vec3,
    /// Touches an organ young enough to win cells over.
    organ: bool,
    /// Which way the stem it touches lengthens.
    body: Vec3,
}

fn around(t: &Tissue, i: usize, g: &Genome) -> Around {
    let (w, c) = (&t.walls[i], &t.cells[i]);
    let mut a = Around {
        stem: Vec3::ZERO,
        away: Vec3::ZERO,
        face: Vec3::ZERO,
        along: Vec3::ZERO,
        across: Vec3::ZERO,
        glow: 0.0,
        bend: Vec3::ZERO,
        organ: false,
        body: Vec3::ZERO,
    };
    let back = t.turn[i].inverse();
    for k in 0..w.len() {
        let j = w.to[k] as usize;
        let (n, r) = (&t.cells[j], w.rest[k]);
        a.stem += r * (n.stem - c.stem);
        a.away -= r * (if n.organ > 0.5 { n.foot } else { 1.0 } - c.foot);
        a.glow = a.glow.max(n.glow);
        let turn = back * t.turn[j];
        if (n.organ > 0.5) == (c.organ > 0.5) {
            a.along += turn * n.along;
            a.across += turn * n.across;
            a.face += r * (n.face - c.face);
        } else if n.organ <= 0.5 {
            a.body += turn * n.along;
        }
        // Skin leads: what lies deeper than the layer under it is never won over.
        a.organ |= n.organ > 0.5 && n.skin && n.age < g.organ_open;
    }
    // How the axis turns from the cells behind to the cells ahead, evened out with the neighbours.
    let (mut turning, mut length) = (Vec3::ZERO, 1e-3);
    for k in 0..w.len() {
        let n = &t.cells[w.to[k] as usize];
        if (n.organ > 0.5) == (c.organ > 0.5) {
            let turn = back * t.turn[w.to[k] as usize];
            let ahead = w.rest[k].dot(c.along);
            turning += (turn * n.along - c.along) * ahead;
            length += ahead * ahead;
            a.bend += turn * n.bend / w.len() as f32;
        }
    }
    a.bend = a.bend * 0.9 + turning / length * 0.1;
    let per = c.shape.inverse() * (1.0 / w.len().max(1) as f32);
    a.stem = per * a.stem;
    a.face = per * a.face;
    a
}

/// Outward direction of a skin cell: square to the sheet its skin neighbours make, on the side it
/// already knew. Holds in a hollow as on a bump.
pub fn outward(t: &Tissue, i: usize) -> Vec3 {
    let w = &t.walls[i];
    let rests = &w.rest[..w.len()];
    let known = t.cells[i].out;
    let mut out = if known == Vec3::ZERO {
        -rests.iter().sum::<Vec3>().normalize_or_zero()
    } else {
        known
    };
    let (mut sheet, mut under) = (Mat3::ZERO, Vec3::ZERO);
    for (r, &j) in rests.iter().zip(&w.to) {
        if t.cells[j as usize].skin {
            let r = r.normalize_or_zero();
            sheet += Mat3::from_cols(r * r.x, r * r.y, r * r.z);
        } else {
            under += r.normalize_or_zero();
        }
    }
    let all = sheet.x_axis.x + sheet.y_axis.y + sheet.z_axis.z;
    for _ in 0..4 {
        // The cells underneath settle it on a sharp edge, where the sheet folds.
        out = (out * all - sheet * out - under * 0.5).normalize_or(out);
    }
    out
}

/// A cell after one step: its growth, the room it takes from its neighbours, its shift between them.
type Life = (Cell, Mat3, Mat3, Vec3);

/// Pressure of a cell: how much more it holds than the room its walls leave, as a log of length.
fn pressure(t: &Tissue, i: usize, c: &Cell) -> f32 {
    if !c.skin {
        let room = (27.0 * c.shape.determinant().max(1e-6)).sqrt();
        return (c.volume.max(1e-3) / room).ln() / 3.0;
    }
    // A skin cell is a slab: its room is the area its skin neighbours leave.
    (c.volume.max(1e-3) / t.area(i, c.out)).ln() / 2.0
}

/// One step of the life of a cell. `fed`: share of its growth the sugar of the plant allows.
fn live(t: &Tissue, i: usize, g: &Genome, fed: f32) -> Life {
    let mut c = t.cells[i];
    let w = &t.walls[i];
    c.shape = t.moment(i);
    if c.skin {
        c.out = outward(t, i);
    }
    let a = around(t, i, g);
    c.bend = a.bend.reject_from(c.along.normalize_or(Vec3::Y));
    c.glow = (a.glow * (1.0 - g.glow_loss)).max(if c.skin { c.light } else { 0.0 });
    let lit = (c.glow * 3.0).min(1.0);
    if c.shoot {
        c.green += g.greening * ((c.light * 3.0).min(1.0) - c.green).max(0.0);
    }
    let in_tip = young(&c, g);
    let organ = c.organ > 0.5;

    // Founding: a skin cell of the flank where auxin gathers commits; then the auxin that goes on
    // flowing to the young organ wins over the cells that touch it, as far as it reaches.
    if !organ && c.shoot && in_tip {
        let call = if a.organ {
            g.organ_auxin * g.organ_join
        } else {
            // A young organ keeps others from being founded too close (AHP6).
            g.organ_auxin * (1.0 + (c.foot / g.organ_apart).powi(2))
        };
        // Around an organ the boundary answers auxin less: it takes a peak to win its cells over.
        if heard(&c, g) * loose(&c, g) > call && (c.skin || a.organ) {
            c.organ += g.organ_rate;
        } else {
            c.organ = (c.organ - g.organ_rate).max(0.0);
        }
        if c.organ > 0.5 {
            c.organ = 1.0;
            c.age = 0.0;
            c.along = if c.skin {
                a.away.reject_from(c.out).normalize_or(c.along)
            } else {
                a.away.normalize_or(c.along)
            };
            // Its upper side is the one that looks at the tip.
            c.across = a
                .stem
                .reject_from(c.along.normalize_or(Vec3::Y))
                .normalize_or(c.across);
        }
    }

    // Directions, read while the cell is young, then kept by the walls.
    if organ {
        if c.age < g.divide_leaf {
            // The organ lengthens away from its foot; a skin cell, along the surface.
            let mut call = a.away.normalize_or_zero() * 0.5 + a.along.normalize_or_zero();
            let mut thick = a.face.normalize_or_zero() * 0.3 + a.across.normalize_or_zero();
            if c.skin {
                call = call.reject_from(c.out);
                // On either face, what lies across the organ is what lies across the skin.
                thick += c.out * c.face;
            }
            c.along = lean(c.along, call, 0.1);
            c.across = lean(c.across, thick, 0.1);
            c.across = c.across.reject_from_normalized(c.along).normalize_or(c.across);
        }
    } else if c.stem > 0.3 * g.stem_leave && c.age < 0.3 {
        let sign = if c.shoot { 1.0 } else { -1.0 };
        c.along = lean(
            c.along,
            a.stem.normalize_or_zero() * sign * g.heed_tip + a.along.normalize_or_zero(),
            0.05,
        );
    }

    // Ageing, once out of the meristem.
    let dark = 1.0 - lit;
    if !in_tip {
        let rate = match (organ, c.shoot) {
            // The foot of a leaf keeps the cells it reaches young: it matures from its tip down.
            (true, _) => {
                g.age_leaf * (1.0 - g.foot_holds * c.foot.min(1.0)) * (g.age_dark + (1.0 - g.age_dark) * lit)
            }
            (_, true) => g.age_stem * (g.age_dark + (1.0 - g.age_dark) * lit),
            _ => g.age_root,
        };
        c.age = (c.age + rate * fed).min(1.0);
    }

    // Growth of each wall, along the directions the cell keeps. A crushed cell cannot swell, and one
    // nucleus only runs so much volume.
    let fed = fed * (1.0 - c.press.max(0.0) / g.crushed).max(0.0) * (1.0 - c.volume / g.nucleus).max(0.0);
    let soft = 1.0 - c.age;
    let one = |v: Vec3| Mat3::from_cols(v * v.x, v * v.y, v * v.z);
    // Auxin loosens the walls of the shoot, which lengthens, and holds the root back.
    let dose = c.auxin * g.auxin_decay / g.auxin_made;
    // A bent stem or root straightens without turning its auxin over: the skin of its hollow side lengthens
    // more, that of its bulging side less.
    let hollow = if c.skin && c.organ < 0.5 {
        c.bend.dot(c.out) * c.length()
    } else {
        0.0
    };
    let drive = if c.shoot {
        ((1.0 + (dose - 1.0) * g.bend_auxin) * (1.0 + g.straightens_stem * hollow)).clamp(0.0, 2.5)
    } else {
        // Each further dose slows the root less than the one before: it never stops it dead.
        let slows = (1.0 + g.bend_root) / (1.0 + g.bend_root * dose);
        slows * (1.0 + g.straightens * hollow).clamp(0.0, 2.0)
    };
    let mut grow = if organ {
        let wide = c.along.cross(c.across);
        // It divides first, then swells: most of the size of a leaf comes from there.
        let pace = soft * swells(&c, g);
        one(c.along) * (g.grow_leaf * pace * drive * (0.1 + 0.9 * lit))
            + one(wide) * (g.grow_blade * pace * lit * blade(&c, g))
    } else if in_tip {
        let pace = g.grow_young * (1.0 - g.grow_centre * c.centre);
        if c.shoot {
            Mat3::from_diagonal(Vec3::splat(pace * (0.1 + 0.9 * lit)))
        } else {
            // Root cells grow every way against the centre, then in files.
            let round = (c.stem / g.grow_files).powi(2);
            let wide = pace * (g.grow_wide + (1.0 - g.grow_wide) * round / (1.0 + round));
            one(c.along) * (3.0 * (pace - wide)) + Mat3::from_diagonal(Vec3::splat(wide))
        }
    } else {
        let stretch = if c.shoot { 1.0 + g.dark_stretch * dark } else { 1.0 };
        // Out of the meristem it goes on at the same pace while it divides, then lengthens fast.
        let (fast, until) = if c.shoot {
            (g.grow_stem, g.divide_until)
        } else {
            (g.grow_root, g.divide_root)
        };
        let share = (c.age / until).min(1.0);
        let mut pace = g.grow_leaving * (1.0 - share) + fast * share;
        if c.shoot && g.tip_holds > 0.0 {
            // In the dark a stem lengthens from its base up; in the light, all along. Were the short leg of its hook to lengthen too, it would drive
            // the cotyledons back down into the soil.
            pace /= 1.0 + dark * (c.stem / g.tip_holds).powi(2);
        }
        one(c.along) * (pace * soft * drive * stretch)
    } * (fed * loose(&c, g));
    if c.skin {
        // The outer wall is thick: a skin cell grows within the skin, and holds back the body, which
        // stretches it. That tension keeps the surface smooth. The skin of an organ, most of its
        // cells, grows by itself: held back, it would gather the blade into a roll.
        let flat = Mat3::IDENTITY - one(c.out);
        grow = flat * grow * flat * if organ { 1.0 } else { g.skin_free };
    }
    // The boundary holds back both sides: the row of an organ glued to the stem stays short along it.
    let tight = Mat3::IDENTITY - one(a.body.normalize_or_zero()) * g.foot_tight;
    if organ {
        grow = tight * grow * tight;
    }
    let mut room = Mat3::ZERO;
    c.volume *= 1.0 + grow.x_axis.x + grow.y_axis.y + grow.z_axis.z;
    // Pressure evens out: a cell more squeezed than its neighbours takes room from them.
    c.press = pressure(t, i, &c);
    if c.age < g.soft_until && !w.is_empty() {
        let near = w.to[..w.len()]
            .iter()
            .map(|&j| t.cells[j as usize].press)
            .sum::<f32>()
            / w.len() as f32;
        let push = (g.pressing * (c.press - near)).clamp(-0.03, 0.03);
        // The fibres of an organ hold it from one face to the other.
        let gives = if organ {
            Mat3::IDENTITY - one(c.across) * g.fibres
        } else {
            Mat3::IDENTITY
        };
        let flat = if c.skin {
            Mat3::IDENTITY - one(c.out)
        } else {
            Mat3::IDENTITY
        };
        room = flat * (gives * push) * flat;
    }
    // Pressure centres a soft cell between its neighbours; a skin cell, within the skin.
    let mut middle = (Vec3::ZERO, 1e-3f32);
    if c.age < g.soft_until {
        for k in 0..w.len() {
            if !c.skin || t.cells[w.to[k] as usize].skin {
                middle = (middle.0 + w.rest[k], middle.1 + 1.0);
            }
        }
    }
    let mut ease = middle.0 * (g.evening / middle.1);
    if !c.skin {
        // Turgid, it bulges where no neighbour holds it: a gap in the tissue closes. The skin it
        // touches keeps it in.
        let back = t.turn[i].inverse();
        let outer = w.to[..w.len()]
            .iter()
            .map(|&j| j as usize)
            .filter(|&j| t.cells[j].skin);
        let out = outer
            .map(|j| back * (t.turn[j] * t.cells[j].out))
            .sum::<Vec3>()
            .normalize_or_zero();
        let void = t.void(i);
        ease += (void - out * void.dot(out).max(0.0)) * (g.filling * soft * c.volume.cbrt());
    }
    if c.skin {
        // Never through the skin: on a dome, that would pull it into the body.
        ease = ease.reject_from(c.out);
        // The thick outer wall resists bending: what bulges more than the skin around sinks back.
        let mut around = (0.0, 0.0, 1e-3f32);
        for k in 0..w.len() {
            let n = &t.cells[w.to[k] as usize];
            if n.skin {
                around = (around.0 + w.rest[k].dot(c.out), around.1 + n.dent, around.2 + 1.0);
            }
        }
        c.dent = around.0 / around.2;
        ease += c.out * (g.stiffness * soft * (c.dent - around.1 / around.2)).clamp(-0.05, 0.05);
    }
    (c, grow, room, ease)
}

/// The longest direction of a cell (within the skin for a skin cell).
fn longest(c: &Cell) -> Vec3 {
    let flat = |v: Vec3| {
        if c.skin {
            v.reject_from_normalized(c.out)
        } else {
            v
        }
    };
    let mut v = flat(c.shape * Vec3::new(0.61, 0.53, 0.59));
    for _ in 0..12 {
        v = flat(c.shape * v.normalize_or(Vec3::X));
    }
    v.normalize_or(Vec3::X)
}

/// Whether a cell still divides; past that, it only lengthens.
fn divides(c: &Cell, g: &Genome) -> bool {
    c.age
        < match (c.organ > 0.5, c.shoot) {
            (true, _) => g.divide_leaf,
            (_, true) => g.divide_until,
            _ => g.divide_root,
        }
}

/// Every cell lives one step; returns what that growth cost, in volumes of newborn cells.
pub fn live_all(t: &mut Tissue, g: &Genome, fed: f32, step: u32) -> f32 {
    let lives: Vec<Life> = (0..t.len())
        .into_par_iter()
        .with_min_len(GRAIN)
        .map(|i| live(t, i, g, fed))
        .collect();
    let gains: Vec<(f32, bool)> = t
        .cells
        .par_iter_mut()
        .zip(&lives)
        .with_min_len(GRAIN)
        .map(|(cell, (c, grow, ..))| {
            *cell = *c;
            let made = c.volume * (grow.x_axis.x + grow.y_axis.y + grow.z_axis.z);
            let cost = made * if divides(c, g) { 1.0 } else { g.sugar_water };
            (cost, c.organ > 0.5 && c.label == 0)
        })
        .collect();
    let gained = gains.iter().map(|(cost, _)| cost).sum();
    let founders: Vec<usize> = (0..gains.len()).filter(|&i| gains[i].1).collect();
    let size: Vec<f32> = t
        .cells
        .par_iter()
        .with_min_len(GRAIN)
        .map(|c| c.volume.cbrt())
        .collect();
    // A wall belongs to the two cells it joins: it stretches by the mean of what they do.
    let turn = &t.turn;
    t.walls
        .par_iter_mut()
        .enumerate()
        .with_min_len(GRAIN)
        .for_each(|(i, w)| {
            let back = turn[i].inverse();
            let squash = lives[i].0.squash();
            for k in 0..w.len() {
                let j = w.to[k] as usize;
                let (r, q) = (w.rest[k], back * turn[j]);
                let (mine, theirs) = (lives[i].1 + lives[i].2, lives[j].1 + lives[j].2);
                let r = r + 0.5 * (mine * r + q * (theirs * (q.inverse() * r))) + q * lives[j].3 - lives[i].3;
                // Two cells never sink into each other: too close, their bodies push them apart.
                let least = g.solid * (size[i] + size[j]);
                let apart = squash.of(r).length().max(0.05);
                w.rest[k] = r * (1.0 + 0.2 * (least / apart - 1.0).clamp(0.0, 1.0));
            }
        });
    name(t, &founders);
    t.part(g.reach, &size);
    divide_ripe(t, g, step);
    t.mend(step);
    gained
}

/// Gives founders the name of the youngest organ they touch, or a new one. For the measures only.
fn name(t: &mut Tissue, founders: &[usize]) {
    for &i in founders {
        let w = &t.walls[i];
        let near = w.to[..w.len()]
            .iter()
            .map(|&j| &t.cells[j as usize])
            .filter(|n| n.organ > 0.5 && n.label > 0)
            .min_by(|a, b| a.age.total_cmp(&b.age))
            .map(|n| n.label);
        t.cells[i].label = near.unwrap_or_else(|| t.cells.iter().map(|c| c.label).max().unwrap_or(0) + 1);
    }
}

fn divide_ripe(t: &mut Tissue, g: &Genome, step: u32) {
    let ripe: Vec<(usize, Vec3)> = t
        .cells
        .par_iter()
        .enumerate()
        .with_min_len(GRAIN)
        .filter_map(|(i, c)| {
            let chance = draw(g.seed as u32, c.id, c.birth.wrapping_add(7));
            let ripe = divides(c, g) && c.volume > g.divide_at * (0.85 + 0.3 * chance);
            ripe.then(|| (i, longest(c)))
        })
        .collect();
    for (i, axis) in ripe {
        t.divide(i, axis, step);
    }
}
