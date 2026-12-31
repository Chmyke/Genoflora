//! The embryo the mother plant left in the seed: a state to start from, not a rule of growth.
//!
//! An axis (root tip, young root, hypocotyl, shoot tip) and two folded cotyledons.

use crate::Genome;
use crate::tissue::{Cell, Tissue, draw};
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

const RADIUS: f32 = 6.6;
/// Heights along the axis: root tip, collar, shoot tip.
const FOOT: f32 = -19.0;
const TOP: f32 = 25.0;
/// Half length, half width, half thickness of a cotyledon.
const COTYLEDON: Vec3 = Vec3::new(12.0, 8.0, 3.0);
/// Height where the fold of the stem starts, and radius of that fold.
const FOLD: f32 = -1.0;
const BEND: f32 = 1.5 * RADIUS;
/// Distance under which two cells of the packing are glued.
const REACH: f32 = 1.45;
/// Length of the axis left under a tip cut from the embryo.
const STUB: f32 = 14.0;
/// Number of the draws that say how a seed falls, apart from those of its cells.
const FALL: u32 = u32::MAX;

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Axis,
    Cotyledon(u32),
}

fn part(p: Vec3) -> Option<Part> {
    let r = (p.x * p.x + p.z * p.z).sqrt();
    // Rounded ends: the root tip is longer, the shoot tip a low dome.
    let room = if p.y < FOOT + 8.0 {
        RADIUS * (1.0 - ((FOOT + 8.0 - p.y) / 8.0).powi(2)).max(0.0).sqrt()
    } else if p.y > TOP - 3.0 {
        RADIUS * (1.0 - ((p.y - TOP + 3.0) / 4.5).powi(2)).max(0.0).sqrt()
    } else {
        RADIUS
    };
    if (FOOT..TOP + 1.5).contains(&p.y) && r <= room {
        return Some(Part::Axis);
    }
    for (k, side) in [1.0f32, -1.0].into_iter().enumerate() {
        let c = Vec3::new(side * 7.4, TOP - 1.5 + COTYLEDON.x * 0.92, 0.0);
        let d = p - c;
        let e = Vec3::new(d.y / COTYLEDON.x, d.z / COTYLEDON.y, d.x / COTYLEDON.z);
        if e.length_squared() <= 1.0 {
            return Some(Part::Cotyledon(k as u32 + 1));
        }
    }
    None
}

/// Whether two touching cells are glued: a cotyledon holds to the shoulder of the axis, not to the
/// tip nor to the other cotyledon.
fn joins(a: Part, p: Vec3, b: Part, q: Vec3) -> bool {
    match (a, b) {
        (x, y) if x == y => true,
        (Part::Cotyledon(_), Part::Cotyledon(_)) => false,
        _ => p.y.max(q.y) < TOP && p.x.abs().min(q.x.abs()) > 4.4,
    }
}

/// Where a point of the folded embryo would be were it straight, and how the tissue is turned there.
fn unfold(p: Vec3, fold: f32) -> (Vec3, Quat) {
    let from = p - Vec3::new(BEND, FOLD, 0.0);
    if from.x < 0.0 && from.y <= 0.0 {
        return (p, Quat::IDENTITY);
    }
    let round = from.y.atan2(-from.x).rem_euclid(TAU);
    let turn = Quat::from_rotation_z(-round.min(fold));
    // What lies past the fold goes on straight.
    let straight = turn.inverse() * from + Vec3::new(BEND, FOLD + BEND * round.min(fold), 0.0);
    (straight, turn)
}

/// Way straight out of the tissue, where the cell lies.
fn out_of(t: &Tissue, i: usize) -> Vec3 {
    let w = &t.walls[i];
    t.turn[i] * -w.rest[..w.len()].iter().sum::<Vec3>().normalize_or_zero()
}

/// Glues two cells where they lie.
fn glue(t: &mut Tissue, i: usize, j: usize) {
    let d = t.pos[j] - t.pos[i];
    let (from_i, from_j) = (t.turn[i].inverse() * d, t.turn[j].inverse() * -d);
    t.glue(i, j, from_i, from_j);
}

/// Cells packed in the given parts of a straight embryo, folded by that angle, glued, with their skin.
fn pack(g: &Genome, fold: f32, part: impl Fn(Vec3) -> Option<Part>) -> Tissue {
    let part = |p: Vec3| part(unfold(p, fold).0);
    let seed = g.seed as u32;
    let mut t = Tissue::default();
    // The part each cell belongs to, and its place were the embryo straight.
    let (mut parts, mut place) = (Vec::new(), Vec::new());
    // Close packing, each cell a little off its place.
    let (a, b, c) = (1.0f32, 0.866_025_4f32, 0.816_496_6f32);
    for iy in -30i32..70 {
        for iz in -24i32..=24 {
            for ix in -24i32..=48 {
                // Its own number, whatever the width searched, for the same draws.
                let n = (((iy + 30) * 49 + iz + 24) * 49 + ix + 25) as u32;
                let shift = Vec3::new(
                    (iz & 1) as f32 * 0.5 + (iy & 1) as f32 * 0.5,
                    0.0,
                    (iy & 1) as f32 * 0.288_675_1,
                );
                let noise = Vec3::new(draw(seed, n, 1), draw(seed, n, 2), draw(seed, n, 3)) - 0.5;
                let p = Vec3::new(ix as f32 * a, iy as f32 * c, iz as f32 * b) + shift + noise * 0.25;
                let Some(part) = part(p) else { continue };
                let (at, (p, turn)) = (p, unfold(p, fold));
                let mut cell = Cell {
                    shoot: p.y > -3.0,
                    volume: 1.0,
                    along: Vec3::Y,
                    ..Cell::default()
                };
                match part {
                    Part::Axis => {
                        let r = (p.x * p.x + p.z * p.z).sqrt();
                        let shoot_tip = p.y > TOP - 4.0 && r < 4.6;
                        let root_tip = p.y < FOOT + 7.0;
                        if shoot_tip || root_tip {
                            cell.stem = 0.8;
                            cell.crown = 0.5;
                        }
                        if (p.y > TOP - 2.0 && r < 2.6) || (p.y < FOOT + 5.0 && r < 2.6) {
                            cell.centre = 0.9;
                        }
                        // The mother left auxin at the end of the radicle: it is where its centre sits.
                        if root_tip {
                            cell.auxin = 1.0;
                        }
                        if !shoot_tip && !root_tip {
                            cell.age = 0.1;
                        }
                    }
                    Part::Cotyledon(k) => {
                        cell.organ = 1.0;
                        cell.label = k;
                        cell.across = Vec3::X;
                        let inner = if k == 1 { 7.4 - p.x } else { p.x + 7.4 };
                        cell.face = if inner > 0.0 { 1.0 } else { -1.0 };
                        cell.across *= if k == 1 { -1.0 } else { 1.0 };
                        cell.age = g.divide_leaf;
                    }
                }
                let i = t.push(at, cell);
                t.turn[i] = turn;
                parts.push(part);
                place.push(p);
            }
        }
    }
    for i in 0..t.len() {
        for j in i + 1..t.len() {
            let d = t.pos[j] - t.pos[i];
            let foot = joins(parts[i], place[i], parts[j], place[j]);
            if foot && d.length() < REACH {
                glue(&mut t, i, j);
            }
        }
    }
    for (i, &own) in parts.iter().enumerate() {
        // Skin: some direction leads straight out of the plant.
        let p = t.pos[i];
        t.cells[i].skin = (0..26).any(|k| {
            let k = k + usize::from(k > 12);
            let way = Vec3::new(
                (k % 3) as f32 - 1.0,
                (k / 3 % 3) as f32 - 1.0,
                (k / 9) as f32 - 1.0,
            );
            match part(p + way.normalize() * 0.95) {
                None => true,
                Some(there) => there != own && !joins(own, place[i], there, place[i]),
            }
        });
    }
    // The skin is one closed sheet: glue the skin cells no other skin cell keeps apart.
    let skin: Vec<usize> = (0..t.len()).filter(|&i| t.cells[i].skin).collect();
    for (n, &i) in skin.iter().enumerate() {
        for &j in &skin[n + 1..] {
            let d = t.pos[j] - t.pos[i];
            let middle = (t.pos[i] + t.pos[j]) * 0.5;
            let (far, facing) = (d.length(), out_of(&t, i).dot(out_of(&t, j)) > -0.3);
            if far < 2.3
                && facing
                && !t.joined(i, j)
                && joins(parts[i], place[i], parts[j], place[j])
                && !skin
                    .iter()
                    .any(|&k| k != i && k != j && t.pos[k].distance(middle) < 0.48 * far)
            {
                glue(&mut t, i, j);
            }
        }
    }
    t
}

/// The embryo as it lies in the soil.
pub fn embryo(g: &Genome) -> Tissue {
    let mut t = pack(g, g.seed_fold.to_radians(), part);
    // A seed falls as it falls: turned to any side, tipped over some way.
    let chance = |k: u32| draw(g.seed as u32, FALL, k);
    let turned = if g.lies > 0.0 { TAU * chance(1) } else { 0.7 };
    let side = Quat::from_rotation_y(TAU * chance(2)) * Vec3::X;
    let tipped = Quat::from_axis_angle(side, (g.lies * chance(3).sqrt()).to_radians());
    let lay = tipped * Quat::from_rotation_z(g.tilt.to_radians()) * Quat::from_rotation_y(turned);
    t.pos.iter_mut().for_each(|p| *p = lay * *p);
    // However it lies, the soil covers it whole.
    let highest = t.pos.iter().map(|p| p.y).fold(f32::MIN, f32::max);
    t.pos.iter_mut().for_each(|p| p.y -= highest + g.depth);
    t.turn.iter_mut().for_each(|q| *q = lay * *q);
    t
}

/// A shoot tip cut from the embryo, upright in the light: the least that makes leaves. For trials.
pub fn tip(g: &Genome) -> Tissue {
    let low = TOP - STUB;
    let mut t = pack(g, 0.0, |p| {
        let whole = p.y >= low && p.x.hypot(p.z) <= RADIUS;
        part(p).filter(|there| whole && *there == Part::Axis)
    });
    t.pos.iter_mut().for_each(|p| p.y -= low - 1.0);
    t
}
