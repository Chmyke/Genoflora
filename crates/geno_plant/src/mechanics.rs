//! The shape the tissue takes once its cells have grown.
//!
//! Each cell holds its neighbours where its walls want them, turned as a block with the cell. The
//! tissue settles where every wall is pulled as little as possible from both sides. Cells never
//! slide past each other; organs that touch without being glued push each other away.

use crate::Genome;
use crate::tissue::Tissue;
use glam::{Mat3, Quat, Vec3};
use rayon::prelude::*;

/// Cells handled by one thread at a time.
pub const CHUNK: usize = 4096;
/// Rounds of settling per step.
const ROUNDS: usize = 10;
/// Share of the last move kept from one round to the next: long stems settle much sooner.
const GLIDE: f32 = 0.7;
/// Most foreign cells one skin cell can lean on.
const TOUCH: usize = 6;

/// One step towards the turn that best maps the walls at rest onto where the neighbours are.
fn turned(q: Quat, pull: Mat3) -> Quat {
    let r = Mat3::from_quat(q);
    let twist = r.x_axis.cross(pull.x_axis) + r.y_axis.cross(pull.y_axis) + r.z_axis.cross(pull.z_axis);
    let fit = r.x_axis.dot(pull.x_axis) + r.y_axis.dot(pull.y_axis) + r.z_axis.dot(pull.z_axis);
    let w = twist / (fit.abs() + 1e-6);
    let angle = w.length();
    if angle < 1e-7 {
        return q;
    }
    (Quat::from_axis_angle(w / angle, angle.min(0.5)) * q).normalize()
}

type Touches = [(u32, f32); TOUCH];

/// Skin cells of different surfaces that face each other closely, with the distance they keep.
fn touches(t: &Tissue) -> Vec<Touches> {
    const NONE: (u32, f32) = (u32::MAX, 0.0);
    let radius = |i: usize| 0.45 * t.cells[i].volume.cbrt();
    let skin: Vec<u32> = (0..t.len() as u32).filter(|&i| t.cells[i as usize].skin).collect();
    if skin.is_empty() {
        return vec![[NONE; TOUCH]; t.len()];
    }
    let side = 2.0 * skin.iter().map(|&i| radius(i as usize)).fold(0.5, f32::max);
    let key = |p: Vec3| (p / side).floor().as_ivec3();
    // Skin cells sorted by box: a box is found by bisection, with no hash map.
    let mut boxes: Vec<([i32; 3], u32)> = skin.iter().map(|&i| (key(t.pos[i as usize]).to_array(), i)).collect();
    boxes.par_sort_unstable();
    let out: Vec<Vec3> = (0..t.len()).into_par_iter().map(|i| t.turn[i] * t.cells[i].out).collect();
    (0..t.len())
        .into_par_iter()
        .with_min_len(CHUNK)
        .map(|i| {
            let mut found = [NONE; TOUCH];
            if !t.cells[i].skin {
                return found;
            }
            let (p, n, ri, mut count) = (t.pos[i], out[i], radius(i), 0);
            let at = key(p);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let low = [at.x + dx, at.y + dy, at.z - 1];
                    let high = [at.x + dx, at.y + dy, at.z + 1];
                    let from = boxes.partition_point(|b| b.0 < low);
                    for &(k, j) in &boxes[from..] {
                        if k > high {
                            break;
                        }
                        let j = j as usize;
                        let (d, keep) = (t.pos[j] - p, ri + radius(j));
                        let facing = n.dot(out[j]) < 0.0 && d.dot(n) > 0.0 && d.dot(out[j]) < 0.0;
                        if count < TOUCH && facing && d.length_squared() < keep * keep && !t.joined(i, j) {
                            found[count] = (j as u32, keep);
                            count += 1;
                        }
                    }
                }
            }
            found
        })
        .collect()
}

/// The walls of the whole tissue side by side, as the rounds of settling read them.
pub struct Edges {
    /// Where the walls of each cell start; one more entry closes the last cell.
    pub first: Vec<u32>,
    pub to: Vec<u32>,
    /// The same wall seen from the neighbour.
    pub twin: Vec<u32>,
}

impl Edges {
    pub fn of(t: &Tissue) -> Self {
        let mut first = Vec::with_capacity(t.len() + 1);
        let mut total = 0u32;
        for w in &t.walls {
            first.push(total);
            total += w.n as u32;
        }
        first.push(total);
        let (mut to, mut twin) = (Vec::with_capacity(total as usize), Vec::with_capacity(total as usize));
        for w in &t.walls {
            for k in 0..w.len() {
                to.push(w.to[k]);
                twin.push(first[w.to[k] as usize] + w.back[k] as u32);
            }
        }
        Self { first, to, twin }
    }

    pub fn range(&self, i: usize) -> std::ops::Range<usize> {
        self.first[i] as usize..self.first[i + 1] as usize
    }
}

/// Lets the tissue settle after its walls have grown.
pub fn settle(t: &mut Tissue, g: &Genome) {
    let touches = touches(t);
    let start = t.pos.clone();
    // The plant goes on moving as it did: only what changed is left to settle.
    let mut last: Vec<Vec3> = t.drift.iter().map(|d| (*d * g.coasts).clamp_length_max(1.0)).collect();
    t.pos.par_iter_mut().zip(&last).for_each(|(p, d)| *p += *d);
    last.par_iter_mut().for_each(|d| *d = Vec3::ZERO);
    let edges = Edges::of(t);
    let mine: Vec<Vec3> = t.walls.iter().flat_map(|w| w.rest[..w.len()].iter().copied()).collect();
    let theirs: Vec<Vec3> = edges.twin.par_iter().with_min_len(CHUNK).map(|&e| mine[e as usize]).collect();
    // What the soil does to each cell: along its axis, or not at all in the air.
    let held: Vec<(Vec3, bool)> = (0..t.len())
        .map(|i| {
            let c = &t.cells[i];
            // A grown root cell is held by the soil (hairs): it stays where it is.
            (if t.pos[i].y > 0.0 { Vec3::ZERO } else { t.turn[i] * c.along }, !c.shoot && c.age > 0.6)
        })
        .collect();
    for _ in 0..ROUNDS {
        let pos = &t.pos;
        t.turn.par_iter_mut().enumerate().with_min_len(CHUNK).for_each(|(i, q)| {
            let at = edges.range(i);
            let mut pull = Mat3::ZERO;
            for (&j, &r) in edges.to[at.clone()].iter().zip(&mine[at]) {
                let d = pos[j as usize] - pos[i];
                pull += Mat3::from_cols(d * r.x, d * r.y, d * r.z);
            }
            *q = turned(*q, pull);
        });
        let turn = &t.turn;
        let frames: Vec<Mat3> = turn.par_iter().with_min_len(CHUNK).map(|q| Mat3::from_quat(*q)).collect();
        let moves: Vec<Vec3> = (0..pos.len())
            .into_par_iter()
            .with_min_len(CHUNK)
            .map(|i| {
                let at = edges.range(i);
                let mut weight = at.len() as f32;
                let (mut sum, mut own) = (Vec3::ZERO, Vec3::ZERO);
                for e in at {
                    let j = edges.to[e] as usize;
                    sum += pos[j] + 0.5 * (frames[j] * theirs[e]);
                    own += mine[e];
                }
                sum -= 0.5 * (frames[i] * own);
                for &(j, keep) in touches[i].iter().take_while(|c| c.0 != u32::MAX) {
                    let d = pos[i] - pos[j as usize];
                    let far = d.length().max(1e-4);
                    if far < keep {
                        sum += 2.0 * (pos[i] + d * (0.5 * (keep - far) / far));
                        weight += 2.0;
                    }
                }
                let (along, rooted) = held[i];
                if rooted {
                    sum += start[i] * 20.0;
                    weight += 20.0;
                }
                if weight == 0.0 {
                    return Vec3::ZERO;
                }
                let go = sum / weight - pos[i];
                if along == Vec3::ZERO {
                    return go;
                }
                // Soil lets an organ push ahead but resists being shoved aside.
                let ahead = along * along.dot(go);
                let aside = (start[i] - pos[i]).reject_from_normalized(along);
                ahead + ((go - ahead) + aside * g.soil_holds) / (1.0 + g.soil_holds)
            })
            .collect();
        t.pos
            .par_iter_mut()
            .zip(&mut last)
            .zip(&moves)
            .with_min_len(CHUNK)
            .for_each(|((p, l), m)| {
                *l = (*l * GLIDE + *m * 0.8).clamp_length_max(0.5);
                *p += *l;
            });
    }
    // Kept for the next step, evened out between neighbours: growth moves a tissue smoothly, and
    // what trembles from cell to cell must not feed itself.
    let gone: Vec<Vec3> = t.pos.iter().zip(&start).map(|(p, s)| *p - *s).collect();
    t.drift = (0..t.len())
        .into_par_iter()
        .with_min_len(CHUNK)
        .map(|i| {
            let near = &edges.to[edges.range(i)];
            near.iter().map(|&j| gone[j as usize]).sum::<Vec3>() / near.len().max(1) as f32
        })
        .collect();
    // Growing walls yield: they take part of the shape the tissue imposed on them.
    let (pos, turn) = (&t.pos, &t.turn);
    t.walls.par_iter_mut().zip(&mut t.cells).enumerate().with_min_len(CHUNK).for_each(|(i, (w, c))| {
        let soft = g.yielding * (1.0 - c.age);
        let back = turn[i].inverse();
        let (mut more, mut all) = (0.0, 1e-3);
        for k in 0..w.len() {
            let real = back * (pos[w.to[k] as usize] - pos[i]);
            let gain = (real - w.rest[k]) * soft;
            // What stretches a skin cell across its thickness does not make it wider.
            let r = if c.skin { w.rest[k].reject_from(c.out.normalize_or(Vec3::Y)) } else { w.rest[k] };
            more += gain.dot(r);
            all += r.length_squared();
            w.rest[k] += gain;
        }
        c.volume *= 1.0 + (more / all).clamp(-0.02, 0.02) * if c.skin { 2.0 } else { 3.0 };
    });
}
