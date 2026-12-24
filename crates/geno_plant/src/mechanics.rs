//! The shape the tissue takes once its cells have grown.
//!
//! Each cell holds its neighbours where its walls want them, turned as a block with the cell. The
//! tissue settles where every wall is pulled as little as possible from both sides. Cells never
//! slide past each other; organs that touch without being glued push each other away.

use crate::Genome;
use crate::boxes::Boxes;
use crate::solve::{Body, PRESS};
use crate::tissue::Tissue;
use glam::{Mat3, Quat, Vec3};
use rayon::prelude::*;

/// Cells handled by one thread at a time.
pub const CHUNK: usize = 4096;
/// Farthest a cell moves in one step against its neighbours.
const LEAP: f32 = 0.3;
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

/// For each cell, the skin cells of other surfaces that press on it, with the distance they keep.
fn touches(t: &Tissue) -> Vec<Vec<(u32, f32)>> {
    let mut all = vec![Vec::new(); t.len()];
    let radius = |i: u32| 0.45 * t.cells[i as usize].volume.cbrt();
    let skin: Vec<u32> = (0..t.len() as u32).filter(|&i| t.cells[i as usize].skin).collect();
    let side = 2.0 * skin.iter().map(|&i| radius(i)).fold(0.5, f32::max);
    let boxes = Boxes::of(&t.pos, skin.iter().copied(), side);
    let out = |i: u32| t.turn[i as usize] * t.cells[i as usize].out;
    let mut pairs: Vec<(u32, u32)> = skin
        .par_iter()
        .with_min_len(CHUNK / 4)
        .flat_map_iter(|&i| {
            let (p, n) = (t.pos[i as usize], out(i));
            let pressing = move |&j: &u32| {
                let (d, keep) = (t.pos[j as usize] - p, radius(i) + radius(j));
                j > i
                    && d.length_squared() < keep * keep
                    && d.dot(n) > 0.0
                    && n.dot(out(j)) < 0.0
                    && d.dot(out(j)) < 0.0
                    && !t.joined(i as usize, j as usize)
            };
            boxes.near(p, side).filter(pressing).take(TOUCH).map(move |j| (i, j)).collect::<Vec<_>>()
        })
        .collect();
    pairs.sort_unstable();
    for (i, j) in pairs {
        let keep = radius(i) + radius(j);
        all[i as usize].push((j, keep));
        all[j as usize].push((i, keep));
    }
    all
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

/// Turns each cell the way its walls and the places of its neighbours best agree.
fn face(pos: &[Vec3], turn: &mut [Quat], edges: &Edges, rest: &[Vec3]) {
    turn.par_iter_mut().enumerate().with_min_len(CHUNK).for_each(|(i, q)| {
        let at = edges.range(i);
        let mut pull = Mat3::ZERO;
        for (&j, &r) in edges.to[at.clone()].iter().zip(&rest[at]) {
            let d = pos[j as usize] - pos[i];
            pull += Mat3::from_cols(d * r.x, d * r.y, d * r.z);
        }
        for _ in 0..3 {
            *q = turned(*q, pull);
        }
    });
}

/// The walls at rest, turned as their cells are.
fn turned_walls(turn: &[Quat], edges: &Edges, rest: &[Vec3]) -> Vec<Vec3> {
    (0..turn.len())
        .into_par_iter()
        .with_min_len(CHUNK)
        .flat_map_iter(|i| {
            let frame = Mat3::from_quat(turn[i]);
            rest[edges.range(i)].iter().map(move |r| frame * *r)
        })
        .collect()
}

/// Work stored in the walls and in the contacts: what the tissue lowers as it settles.
fn stored(pos: &[Vec3], mine: &[Vec3], edges: &Edges, close: &[Vec<(u32, f32)>]) -> f64 {
    let parts: Vec<f64> = (0..pos.len())
        .into_par_iter()
        .with_min_len(CHUNK)
        .fold_chunks(CHUNK, || 0.0f64, |sum, i| {
            let walls: f32 = edges
                .range(i)
                .map(|e| {
                    let d = pos[edges.to[e] as usize] - pos[i];
                    (d - 0.5 * (mine[e] - mine[edges.twin[e] as usize])).length_squared()
                })
                .sum();
            let pressed: f32 = close[i]
                .iter()
                .map(|&(j, keep)| PRESS * (keep - pos[i].distance(pos[j as usize])).max(0.0).powi(2))
                .sum();
            sum + f64::from(walls + pressed)
        })
        .collect();
    parts.iter().sum()
}

/// Lets the tissue settle after its walls have grown; returns the rounds of search it took.
pub fn settle(t: &mut Tissue, g: &Genome) -> usize {
    let edges = Edges::of(t);
    let close = touches(t);
    let rest: Vec<Vec3> = t.walls.iter().flat_map(|w| w.rest[..w.len()].iter().copied()).collect();
    // What the soil does to each cell: it resists being shoved aside, much less being pushed along,
    // and holds a grown root cell (hairs) where it is.
    let held: Vec<Mat3> = (0..t.len())
        .into_par_iter()
        .with_min_len(CHUNK)
        .map(|i| {
            let (c, walls) = (&t.cells[i], edges.range(i).len() as f32);
            let mut hold = Mat3::ZERO;
            if t.pos[i].y < 0.0 {
                let a = t.turn[i] * c.along;
                hold = (Mat3::from_diagonal(Vec3::splat(1.02)) - Mat3::from_cols(a * a.x, a * a.y, a * a.z))
                    * (g.soil_holds * walls);
            }
            if !c.shoot && c.age >= 1.0 {
                hold += Mat3::from_diagonal(Vec3::splat(20.0));
            }
            hold
        })
        .collect();
    // The walls have grown since: each cell turns to them, then all settle together.
    face(&t.pos, &mut t.turn, &edges, &rest);
    let pos = &t.pos;
    let mine = turned_walls(&t.turn, &edges, &rest);
    let before = stored(pos, &mine, &edges, &close);
    let theirs: Vec<Vec3> = edges.twin.par_iter().with_min_len(CHUNK).map(|&e| mine[e as usize]).collect();
    let pressed: Vec<Vec<(u32, Vec3, f32)>> = close
        .par_iter()
        .enumerate()
        .with_min_len(CHUNK)
        .map(|(i, near)| {
            near.iter()
                .filter_map(|&(j, keep)| {
                    let d = pos[i] - pos[j as usize];
                    let far = d.length().max(1e-3);
                    (far < keep).then_some((j, d / far, keep - far))
                })
                .collect()
        })
        .collect();
    let pull: Vec<Vec3> = (0..t.len())
        .into_par_iter()
        .with_min_len(CHUNK)
        .map(|i| {
            let mut pull = Vec3::ZERO;
            for e in edges.range(i) {
                pull += pos[edges.to[e] as usize] - pos[i] - 0.5 * (mine[e] - theirs[e]);
            }
            for (_, n, deep) in &pressed[i] {
                pull += *n * (PRESS * deep);
            }
            pull
        })
        .collect();
    let pressed = pressed.into_iter().map(|v| v.into_iter().map(|(j, n, _)| (j, n)).collect()).collect();
    let body = Body { edges: &edges, mine, theirs, held, pressed };
    let (moves, turns, rounds) = body.rest(pos, pull);
    // That answer holds for small turns. Past them it could load the tissue instead of easing it:
    // then the tissue goes only part of the way.
    let mut share = 1.0;
    loop {
        let to: Vec<Vec3> = (0..t.len())
            .into_par_iter()
            .with_min_len(CHUNK)
            .map(|i| {
                // A cell held by little never leaps away from its neighbours.
                let near = &edges.to[edges.range(i)];
                let with = near.iter().map(|&j| moves[j as usize]).sum::<Vec3>() / near.len().max(1) as f32;
                t.pos[i] + (with + (moves[i] - with).clamp_length_max(LEAP)) * share
            })
            .collect();
        let mut turn: Vec<Quat> = t
            .turn
            .par_iter()
            .zip(&turns)
            .with_min_len(CHUNK)
            .map(|(q, w)| (Quat::from_scaled_axis((*w * share).clamp_length_max(0.5)) * *q).normalize())
            .collect();
        face(&to, &mut turn, &edges, &rest);
        if stored(&to, &turned_walls(&turn, &edges, &rest), &edges, &close) <= before {
            (t.pos, t.turn) = (to, turn);
            break;
        }
        share *= 0.4;
        if share < 0.01 {
            break;
        }
    }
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
    rounds
}
