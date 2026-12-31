//! The shape the tissue takes once its cells have grown.
//!
//! Each cell holds its neighbours where its walls want them, turned as a block with the cell. The
//! tissue settles where every wall is pulled as little as possible from both sides. Cells never
//! slide past each other; organs that touch without being glued push each other away.

use crate::Genome;
use crate::boxes::Boxes;
use crate::signals::{loose, swells};
use crate::solve::{Body, PRESS};
use crate::tissue::{GRAIN, Tissue};
use glam::{Mat3, Quat, Vec3};
use rayon::prelude::*;

/// Cells added up together: the same groups whatever the threads, so that a sum keeps its last bit.
pub const CHUNK: usize = 4096;
/// Most passes of the search in one step: a pass that only goes part of the way calls for another.
const PASSES: usize = 3;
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
    let size: Vec<f32> = t
        .cells
        .par_iter()
        .with_min_len(GRAIN)
        .map(|c| 0.45 * c.volume.cbrt())
        .collect();
    let radius = |i: u32| size[i as usize];
    let skin: Vec<u32> = (0..t.len() as u32)
        .into_par_iter()
        .with_min_len(GRAIN)
        .filter(|&i| t.cells[i as usize].skin)
        .collect();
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
            boxes
                .near(p, side)
                .filter(pressing)
                .take(TOUCH)
                .map(move |j| (i, j))
                .collect::<Vec<_>>()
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
        let of_all = t.walls.par_iter().with_min_len(GRAIN);
        let to = of_all.clone().flat_map_iter(|w| w.to[..w.len()].iter().copied());
        let twin = of_all.flat_map_iter(|w| {
            let both = w.to[..w.len()].iter().zip(&w.back);
            both.map(|(&j, &b)| first[j as usize] + u32::from(b))
        });
        let (to, twin) = (to.collect(), twin.collect());
        Self { first, to, twin }
    }

    pub fn range(&self, i: usize) -> std::ops::Range<usize> {
        self.first[i] as usize..self.first[i + 1] as usize
    }
}

/// Turns each cell the way its walls and the places of its neighbours best agree.
fn face(pos: &[Vec3], turn: &mut [Quat], edges: &Edges, rest: &[Vec3]) {
    turn.par_iter_mut()
        .enumerate()
        .with_min_len(GRAIN)
        .for_each(|(i, q)| {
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
        .with_min_len(GRAIN)
        .flat_map_iter(|i| {
            let frame = Mat3::from_quat(turn[i]);
            rest[edges.range(i)].iter().map(move |r| frame * *r)
        })
        .collect()
}

/// Work stored in the walls and in the contacts: what the tissue lowers as it settles. Each cell
/// counts its own side of a wall, so two sides that disagree keep the wall loaded.
fn stored(pos: &[Vec3], mine: &[Vec3], edges: &Edges, close: &[Vec<(u32, f32)>]) -> f64 {
    let parts: Vec<f64> = (0..pos.len())
        .into_par_iter()
        .with_min_len(GRAIN)
        .fold_chunks(
            CHUNK,
            || 0.0f64,
            |sum, i| {
                let walls: f32 = edges
                    .range(i)
                    .map(|e| (pos[edges.to[e] as usize] - pos[i] - mine[e]).length_squared())
                    .sum();
                let pressed: f32 = close[i]
                    .iter()
                    .map(|&(j, keep)| PRESS * (keep - pos[i].distance(pos[j as usize])).max(0.0).powi(2))
                    .sum();
                sum + f64::from(walls + pressed)
            },
        )
        .collect();
    parts.iter().sum()
}

/// What the soil does to each cell: it resists being shoved aside, much less being pushed along,
/// and holds a grown root cell (hairs) where it is.
fn soil(t: &Tissue, edges: &Edges, g: &Genome) -> Vec<Mat3> {
    (0..t.len())
        .into_par_iter()
        .with_min_len(GRAIN)
        .map(|i| {
            let (c, walls) = (&t.cells[i], edges.range(i).len() as f32);
            let mut hold = Mat3::ZERO;
            if t.pos[i].y < 0.0 {
                let a = t.turn[i] * c.along;
                let packed = -t.pos[i].y / (g.soil_packs - t.pos[i].y);
                hold = (Mat3::from_diagonal(Vec3::splat(1.02)) - Mat3::from_cols(a * a.x, a * a.y, a * a.z))
                    * (g.soil_holds * walls * packed);
            }
            if !c.shoot && t.pos[i].y < 0.0 {
                // Its hairs grow as it ages: it takes hold little by little, not all at once.
                hold += Mat3::from_diagonal(Vec3::splat(20.0 * (2.0 * c.age - 1.0).max(0.0).powi(3)));
            }
            hold
        })
        .collect()
}

/// One pass towards rest; returns the rounds of search it took and the share of the way it went.
fn approach(t: &mut Tissue, edges: &Edges, rest: &[Vec3], held: &[Mat3], from: Vec<Vec3>) -> (usize, f32) {
    let close = touches(t);
    let pos = &t.pos;
    let mine = turned_walls(&t.turn, edges, rest);
    let before = stored(pos, &mine, edges, &close);
    let theirs: Vec<Vec3> = edges
        .twin
        .par_iter()
        .with_min_len(GRAIN)
        .map(|&e| mine[e as usize])
        .collect();
    let pressed: Vec<Vec<(u32, Vec3, f32)>> = close
        .par_iter()
        .enumerate()
        .with_min_len(GRAIN)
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
        .with_min_len(GRAIN)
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
    let pressed = pressed
        .into_iter()
        .map(|v| v.into_iter().map(|(j, n, _)| (j, n)).collect())
        .collect();
    let body = Body {
        edges,
        mine,
        theirs,
        held,
        pressed,
    };
    let (moves, turns, rounds) = body.rest(pos, pull, from);
    // That answer holds for small turns. Past them it could load the tissue instead of easing it:
    // then the tissue goes only part of the way.
    let mut share = 1.0;
    while share > 0.01 {
        let to: Vec<Vec3> = t
            .pos
            .par_iter()
            .zip(&moves)
            .with_min_len(GRAIN)
            .map(|(p, m)| *p + *m * share)
            .collect();
        let mut turn: Vec<Quat> = t
            .turn
            .par_iter()
            .zip(&turns)
            .with_min_len(GRAIN)
            .map(|(q, w)| (Quat::from_scaled_axis((*w * share).clamp_length_max(0.5)) * *q).normalize())
            .collect();
        face(&to, &mut turn, edges, rest);
        if stored(&to, &turned_walls(&turn, edges, rest), edges, &close) <= before {
            (t.pos, t.turn) = (to, turn);
            return (rounds, share);
        }
        share *= 0.4;
    }
    (rounds, 0.0)
}

/// Lets the tissue settle after its walls have grown; returns the rounds of search it took, and the
/// share of the way to rest that it went.
pub fn settle(t: &mut Tissue, g: &Genome) -> (usize, f32) {
    let edges = Edges::of(t);
    let rest: Vec<Vec3> = t
        .walls
        .par_iter()
        .with_min_len(GRAIN)
        .flat_map_iter(|w| w.rest[..w.len()].iter().copied())
        .collect();
    let held = soil(t, &edges, g);
    // The walls have grown since: each cell turns to them, then all settle together.
    face(&t.pos, &mut t.turn, &edges, &rest);
    let (mut rounds, mut left) = (0, 1.0);
    let was = t.pos.clone();
    for pass in 0..PASSES {
        let from = t
            .cells
            .iter()
            .map(|c| if pass == 0 { c.drift } else { Vec3::ZERO })
            .collect();
        let (r, share) = approach(t, &edges, &rest, &held, from);
        rounds += r;
        left *= 1.0 - share;
        if share == 1.0 || share == 0.0 {
            break;
        }
    }
    let share = 1.0 - left;
    for ((c, now), was) in t.cells.iter_mut().zip(&t.pos).zip(&was) {
        c.drift = *now - *was;
    }
    // Growing walls yield: they take part of the shape the tissue imposed on them.
    let (pos, turn) = (&t.pos, &t.turn);
    t.walls
        .par_iter_mut()
        .zip(&mut t.cells)
        .enumerate()
        .with_min_len(GRAIN)
        .for_each(|(i, (w, c))| {
            let soft = g.yielding * (1.0 - c.age) * loose(c, g) * swells(c, g);
            let back = turn[i].inverse();
            let (mut more, mut all) = (0.0, 1e-3);
            for k in 0..w.len() {
                let real = back * (pos[w.to[k] as usize] - pos[i]);
                let mut gain = (real - w.rest[k]) * soft;
                if c.organ > 0.5 {
                    // Fibres run through an organ from one face to the other: it does not thicken.
                    gain -= c.across * (gain.dot(c.across) * g.fibres);
                }
                // What stretches a skin cell across its thickness does not make it wider.
                let r = if c.skin {
                    w.rest[k].reject_from(c.out.normalize_or(Vec3::Y))
                } else {
                    w.rest[k]
                };
                more += gain.dot(r);
                all += r.length_squared();
                w.rest[k] += gain;
            }
            c.volume *= 1.0 + (more / all).clamp(-0.02, 0.02) * if c.skin { 2.0 } else { 3.0 };
        });
    (rounds, share)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tissue::Cell;

    /// A block of cells packed in rows, each glued to all those around it, walls set for good.
    fn block(x: i32, y: i32, z: i32) -> Tissue {
        let mut t = Tissue::default();
        for at in (0..x * y * z).map(|n| Vec3::new((n / (y * z)) as f32, (n / z % y) as f32, (n % z) as f32))
        {
            t.push(
                at,
                Cell {
                    shoot: true,
                    age: 1.0,
                    volume: 1.0,
                    along: Vec3::Y,
                    ..Cell::default()
                },
            );
        }
        for i in 0..t.len() {
            for j in i + 1..t.len() {
                let d = t.pos[j] - t.pos[i];
                if d.length() < 1.5 {
                    t.glue(i, j, d, -d);
                }
            }
        }
        // Above the soil.
        t.pos.iter_mut().for_each(|p| p.y += 1.0);
        t
    }

    /// Largest gap between a wall and what the cell on this side of it wants.
    fn worst(t: &Tissue) -> f32 {
        let gap = |i: usize, k: usize| {
            let w = &t.walls[i];
            (t.pos[w.to[k] as usize] - t.pos[i] - t.turn[i] * w.rest[k]).length()
        };
        (0..t.len())
            .flat_map(|i| (0..t.walls[i].len()).map(move |k| gap(i, k)))
            .fold(0.0, f32::max)
    }

    #[test]
    fn a_stretched_body_comes_back_to_rest() {
        let g = Genome::default();
        let mut t = block(5, 12, 5);
        t.pos.iter_mut().for_each(|p| *p *= Vec3::new(0.9, 1.4, 1.1));
        assert!(worst(&t) > 0.3, "the block starts out of shape");
        for _ in 0..4 {
            settle(&mut t, &g);
        }
        assert!(worst(&t) < 0.01, "a wall is still {} away from rest", worst(&t));
    }

    /// Both ends must turn a long way: what happens at one end reaches the other at once.
    #[test]
    fn a_rod_rolled_into_a_quarter_turn_straightens() {
        let g = Genome::default();
        let mut t = block(4, 40, 4);
        let straight = t.pos[0].distance(t.pos[39 * 4]);
        let radius = 40.0 / std::f32::consts::FRAC_PI_2;
        for p in &mut t.pos {
            let (a, r) = (p.y / radius, radius + p.x);
            *p = Vec3::new(r * a.cos(), r * a.sin() + 50.0, p.z);
        }
        assert!(
            t.pos[0].distance(t.pos[39 * 4]) < 0.95 * straight,
            "the rod starts bent"
        );
        for _ in 0..12 {
            settle(&mut t, &g);
        }
        let ends = t.pos[0].distance(t.pos[39 * 4]);
        assert!(
            (ends / straight - 1.0).abs() < 0.01,
            "{ends} between its ends instead of {straight}"
        );
    }

    /// WHY: until 2026-12-24 one cell torn from the rest, moved by its own rule, raised the stored
    /// work, and the whole plant stopped moving after 350 steps.
    #[test]
    fn a_cell_torn_away_does_not_stop_the_others() {
        let g = Genome::default();
        let mut t = block(5, 12, 5);
        t.pos.iter_mut().for_each(|p| p.y *= 1.2);
        // Held by one wall, twelve lengths away from where that wall wants it.
        let torn = t.push(
            Vec3::new(2.0, 30.0, 2.0),
            Cell {
                shoot: true,
                volume: 1.0,
                ..Cell::default()
            },
        );
        t.glue(torn, 0, Vec3::new(8.0, 0.0, 0.0), Vec3::new(-8.0, 0.0, 0.0));
        let (_, share) = settle(&mut t, &g);
        assert!(share > 0.5, "the tissue only went {share} of the way");
        for _ in 0..6 {
            settle(&mut t, &g);
        }
        t.unglue(torn, 0);
        assert!(worst(&t) < 0.05, "a wall is still {} away from rest", worst(&t));
    }

    #[test]
    fn settling_never_loads_the_tissue() {
        let mut t = block(6, 6, 6);
        for (i, p) in t.pos.iter_mut().enumerate() {
            let draw = |k| crate::tissue::draw(7, i as u32, k) - 0.5;
            *p += Vec3::new(draw(1), draw(2), draw(3)) * 0.8;
        }
        let edges = Edges::of(&t);
        let rest: Vec<Vec3> = t
            .walls
            .iter()
            .flat_map(|w| w.rest[..w.len()].iter().copied())
            .collect();
        let held = vec![Mat3::ZERO; t.len()];
        let none = vec![Vec::new(); t.len()];
        let load = |t: &Tissue| stored(&t.pos, &turned_walls(&t.turn, &edges, &rest), &edges, &none);
        face(&t.pos, &mut t.turn, &edges, &rest);
        let mut before = load(&t);
        for _ in 0..5 {
            let still = vec![Vec3::ZERO; t.len()];
            approach(&mut t, &edges, &rest, &held, still);
            let after = load(&t);
            assert!(
                after <= before,
                "settling took the stored work from {before} to {after}"
            );
            before = after;
        }
        assert!(before < 1e-3, "{before} is left");
    }
}
