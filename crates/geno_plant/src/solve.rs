//! Where a body made of cells comes to rest.
//!
//! Each cell holds its neighbours where its walls want them and turns freely to do so. Around the
//! present shape, the pull on every cell is a linear function of the moves: conjugate gradients
//! find the move that leaves no pull. Rigid blocks of cells, solved exactly at each round, carry
//! what happens at one end of the plant to the other at once.

use crate::mechanics::{CHUNK, Edges};
use crate::tissue::GRAIN;
use glam::{DMat3, DVec3, Mat3, Vec3};
use rayon::prelude::*;

/// Rounds after which the search stops, and share of the pull left when it stops earlier.
const ROUNDS: usize = 60;
const LEFT: f64 = 1e-2;
/// Fewest cells of a block, and most blocks.
const BLOCK: usize = 60;
const BLOCKS: usize = 200;

/// The body around its present shape. All vectors are in the world.
pub struct Body<'a> {
    pub edges: &'a Edges,
    /// Each wall as the cell wants it, and the same wall as the neighbour wants it.
    pub mine: Vec<Vec3>,
    pub theirs: Vec<Vec3>,
    /// What ties each cell to its place: the soil.
    pub held: &'a [Mat3],
    /// Pairs of cells pressed together, with the direction that parts them, listed from both sides.
    pub pressed: Vec<Vec<(u32, Vec3)>>,
}

/// How much a pressed pair resists, against one wall.
pub const PRESS: f32 = 1.0;

fn dot(a: &[Vec3], b: &[Vec3]) -> f64 {
    let parts: Vec<f64> = a
        .par_chunks(CHUNK)
        .zip(b.par_chunks(CHUNK))
        .map(|(a, b)| a.iter().zip(b).map(|(a, b)| f64::from(a.dot(*b))).sum())
        .collect();
    parts.iter().sum()
}

struct Turning {
    /// Sum of the walls of each cell, and how the pull on its walls turns it.
    total: Vec3,
    ease: Mat3,
}

impl Body<'_> {
    fn len(&self) -> usize {
        self.held.len()
    }

    fn turning(&self) -> Vec<Turning> {
        (0..self.len())
            .into_par_iter()
            .with_min_len(GRAIN)
            .map(|i| {
                let (mut total, mut m, mut size) = (Vec3::ZERO, Mat3::ZERO, 1e-3);
                for u in &self.mine[self.edges.range(i)] {
                    total += *u;
                    size += u.length_squared();
                    m -= Mat3::from_cols(*u * u.x, *u * u.y, *u * u.z);
                }
                // A cell held on one line would spin around it for nothing: a little friction.
                Turning {
                    total,
                    ease: (m + Mat3::from_diagonal(Vec3::splat(size * 1.02))).inverse(),
                }
            })
            .collect()
    }

    /// How each cell turns when all cells move by `x`.
    fn turns(&self, turning: &[Turning], x: &[Vec3], turns: &mut Vec<Vec3>) {
        (0..self.len())
            .into_par_iter()
            .with_min_len(GRAIN)
            .map(|i| {
                let at = self.edges.range(i);
                let pull: Vec3 = self.edges.to[at.clone()]
                    .iter()
                    .zip(&self.mine[at])
                    .map(|(&j, u)| u.cross(x[j as usize] - x[i]))
                    .sum();
                turning[i].ease * pull
            })
            .collect_into_vec(turns);
    }

    /// Pull that a move `x`, with the turns it brings, puts on every cell.
    fn pulls(&self, turning: &[Turning], x: &[Vec3], turns: &[Vec3], pulls: &mut Vec<Vec3>) {
        (0..self.len())
            .into_par_iter()
            .with_min_len(GRAIN)
            .map(|i| {
                let at = self.edges.range(i);
                let mut pull =
                    x[i] * at.len() as f32 + 0.5 * turns[i].cross(turning[i].total) + self.held[i] * x[i];
                for (&j, v) in self.edges.to[at.clone()].iter().zip(&self.theirs[at]) {
                    pull -= x[j as usize] + 0.5 * turns[j as usize].cross(*v);
                }
                for (j, n) in &self.pressed[i] {
                    pull += *n * (PRESS * n.dot(x[i] - x[*j as usize]));
                }
                pull
            })
            .collect_into_vec(pulls);
    }

    /// The move that answers `pull`, how each cell turns with it, and the rounds it took. The search starts
    /// from the move `from`: a plant goes on much as it did.
    pub fn rest(&self, pos: &[Vec3], pull: Vec<Vec3>, from: Vec<Vec3>) -> (Vec<Vec3>, Vec<Vec3>, usize) {
        let turning = self.turning();
        let blocks = Blocks::of(self.edges, self.held, pos);
        let ease: Vec<Mat3> = (0..self.len())
            .into_par_iter()
            .with_min_len(GRAIN)
            .map(|i| {
                let walls = self.edges.range(i).len() as f32 + PRESS * self.pressed[i].len() as f32;
                (Mat3::from_diagonal(Vec3::splat(walls.max(1.0))) + self.held[i]).inverse()
            })
            .collect();
        // First answer to a pull: each cell alone, and each block as a whole.
        let guess = |r: &[Vec3], z: &mut Vec<Vec3>| {
            let whole = blocks.solve(pos, r);
            r.par_iter()
                .zip(&ease)
                .enumerate()
                .with_min_len(GRAIN)
                .map(|(i, (r, e))| *e * *r + blocks.moved(&whole, pos, i))
                .collect_into_vec(z);
        };
        let mut x = from;
        let mut r = pull;
        let (mut z, mut q, mut turns) = (Vec::new(), Vec::new(), Vec::new());
        guess(&r, &mut z);
        // What is enough depends on the whole pull, not on what the start leaves of it.
        let enough = (dot(&r, &z) * LEFT * LEFT).max(1e-9);
        self.turns(&turning, &x, &mut turns);
        self.pulls(&turning, &x, &turns, &mut q);
        r.par_iter_mut()
            .zip(&q)
            .with_min_len(GRAIN)
            .for_each(|(r, q)| *r -= *q);
        guess(&r, &mut z);
        let mut p = z.clone();
        let mut rz = dot(&r, &z);
        let mut rounds = 0;
        while rounds < ROUNDS && rz > enough {
            rounds += 1;
            self.turns(&turning, &p, &mut turns);
            self.pulls(&turning, &p, &turns, &mut q);
            let along = (rz / dot(&p, &q).max(1e-30)) as f32;
            x.par_iter_mut()
                .zip(&p)
                .with_min_len(GRAIN)
                .for_each(|(x, p)| *x += *p * along);
            r.par_iter_mut()
                .zip(&q)
                .with_min_len(GRAIN)
                .for_each(|(r, q)| *r -= *q * along);
            guess(&r, &mut z);
            let next = dot(&r, &z);
            let keep = (next / rz) as f32;
            rz = next;
            p.par_iter_mut()
                .zip(&z)
                .with_min_len(GRAIN)
                .for_each(|(p, z)| *p = *z + *p * keep);
        }
        self.turns(&turning, &x, &mut turns);
        (x, turns, rounds)
    }
}

/// Six numbers per block: how far it moves, how much it turns.
type Six = [f64; 6];

/// The body cut in rigid blocks, and the solution of their moves.
struct Blocks {
    of: Vec<u32>,
    middle: Vec<Vec3>,
    /// Lower triangle of the factor, row by row, each from its first entry on.
    rows: Vec<Vec<f64>>,
    first: Vec<usize>,
}

const NONE: u32 = u32::MAX;

/// Groups neighbouring cells, block after block from one end of the plant to the other.
fn group(edges: &Edges, n: usize) -> (Vec<u32>, usize) {
    let size = BLOCK.max(n / BLOCKS);
    let mut of = vec![NONE; n];
    let mut count = 0u32;
    // Cells next to a finished block, in the order they were met: where the next block starts.
    let mut border: Vec<u32> = Vec::new();
    let (mut next, mut fresh) = (0, 0);
    let mut small: Vec<(u32, u32)> = Vec::new();
    loop {
        while next < border.len() && of[border[next] as usize] != NONE {
            next += 1;
        }
        let from = if next < border.len() {
            border[next] as usize
        } else {
            while fresh < n && of[fresh] != NONE {
                fresh += 1;
            }
            if fresh == n {
                break;
            }
            fresh
        };
        let mut cells = vec![from as u32];
        of[from] = count;
        let mut k = 0;
        while k < cells.len() {
            let i = cells[k] as usize;
            k += 1;
            for &j in &edges.to[edges.range(i)] {
                if of[j as usize] == NONE {
                    if cells.len() < size {
                        of[j as usize] = count;
                        cells.push(j);
                    } else {
                        border.push(j);
                    }
                }
            }
        }
        if cells.len() < size / 3 {
            small.push((count, from as u32));
        }
        count += 1;
    }
    // Crumbs join a block they touch; a crumb joined to a crumb follows it.
    let mut name: Vec<u32> = (0..count).collect();
    for &(b, from) in &small {
        let around = edges.to[edges.range(from as usize)]
            .iter()
            .map(|&j| of[j as usize]);
        name[b as usize] = around.filter(|&a| a != b).min().unwrap_or(b);
    }
    for b in 0..count as usize {
        for _ in 0..8 {
            name[b] = name[name[b] as usize];
        }
    }
    // Numbers without gaps, in the order the blocks were made: neighbours have close numbers.
    let mut rank = vec![0u32; count as usize];
    for &b in &name {
        rank[b as usize] = 1;
    }
    let mut kept = 0;
    for r in &mut rank {
        (*r, kept) = (kept, kept + *r);
    }
    for o in &mut of {
        *o = rank[name[*o as usize] as usize];
    }
    (of, kept as usize)
}

/// What joins two blocks: each wall between them holds them at its middle. Its weight summed over
/// the walls, with the first and second moments of the middles.
#[derive(Clone, Copy)]
struct Joint {
    to: u32,
    walls: f64,
    sum: DVec3,
    square: DMat3,
}

/// Matrix that gives the move `w` cross `d` from a turn `w`.
fn lever(d: DVec3) -> DMat3 {
    DMat3::from_cols(
        DVec3::new(0.0, -d.z, d.y),
        DVec3::new(d.z, 0.0, -d.x),
        DVec3::new(-d.y, d.x, 0.0),
    )
}

fn outer(a: DVec3, b: DVec3) -> DMat3 {
    DMat3::from_cols(a * b.x, a * b.y, a * b.z)
}

impl Blocks {
    fn of(edges: &Edges, held: &[Mat3], pos: &[Vec3]) -> Self {
        let (of, count) = group(edges, pos.len());
        let mut middle = vec![DVec3::ZERO; count];
        let mut size = vec![0.0f64; count];
        for (p, &b) in pos.iter().zip(&of) {
            middle[b as usize] += p.as_dvec3();
            size[b as usize] += 1.0;
        }
        for (m, s) in middle.iter_mut().zip(&size) {
            *m /= s.max(1.0);
        }
        // Joints of each block with the blocks numbered before it.
        let mut joints: Vec<Vec<Joint>> = vec![Vec::new(); count];
        for i in 0..pos.len() {
            let a = of[i];
            for &j in &edges.to[edges.range(i)] {
                let b = of[j as usize];
                if b < a {
                    let m = (pos[i] + pos[j as usize]).as_dvec3() * 0.5 - middle[a as usize];
                    let list = &mut joints[a as usize];
                    let k = list.iter().position(|l| l.to == b).unwrap_or_else(|| {
                        list.push(Joint {
                            to: b,
                            walls: 0.0,
                            sum: DVec3::ZERO,
                            square: DMat3::ZERO,
                        });
                        list.len() - 1
                    });
                    list[k].walls += 1.0;
                    list[k].sum += m;
                    list[k].square += outer(m, m);
                }
            }
        }
        let first: Vec<usize> = (0..count * 6)
            .map(|r| joints[r / 6].iter().map(|j| j.to as usize).min().unwrap_or(r / 6) * 6)
            .collect();
        let mut rows: Vec<Vec<f64>> = (0..count * 6).map(|r| vec![0.0; r + 1 - first[r]]).collect();
        // Adds a three by three piece whose corner sits at row `r`, column `c`.
        let mut add = |r: usize, c: usize, m: DMat3| {
            for x in 0..3 {
                for y in 0..3 {
                    if c + y <= r + x {
                        rows[r + x][c + y - first[r + x]] += m.col(y)[x];
                    }
                }
            }
        };
        for (a, list) in joints.iter().enumerate() {
            for l in list {
                let b = l.to as usize;
                let (n, whole) = (l.walls, DMat3::from_diagonal(DVec3::splat(l.walls)));
                // The middles seen from `a` (its own middle is the origin) and from `b`.
                let shift = middle[b] - middle[a];
                let (from_a, from_b) = (l.sum, l.sum - shift * n);
                // Sum over the walls of the turn-turn piece, between a point seen from p and from q.
                let turning = |p: DVec3, q: DVec3| {
                    let near = l.square.x_axis.x + l.square.y_axis.y + l.square.z_axis.z;
                    let both = near - l.sum.dot(p + q) + n * p.dot(q);
                    DMat3::from_diagonal(DVec3::splat(both))
                        - (l.square - outer(l.sum, p) - outer(q, l.sum) + outer(q, p) * n)
                };
                add(a * 6, a * 6, whole);
                add(a * 6 + 3, a * 6, lever(from_a).transpose());
                add(a * 6 + 3, a * 6 + 3, turning(DVec3::ZERO, DVec3::ZERO));
                add(b * 6, b * 6, whole);
                add(b * 6 + 3, b * 6, lever(from_b).transpose());
                add(b * 6 + 3, b * 6 + 3, turning(shift, shift));
                add(a * 6, b * 6, -whole);
                add(a * 6, b * 6 + 3, -lever(from_b));
                add(a * 6 + 3, b * 6, -lever(from_a).transpose());
                add(a * 6 + 3, b * 6 + 3, -turning(DVec3::ZERO, shift));
            }
        }
        for (i, h) in held.iter().enumerate().filter(|(_, h)| **h != Mat3::ZERO) {
            let (a, h) = (of[i] as usize * 6, h.as_dmat3());
            let l = lever(pos[i].as_dvec3() - middle[of[i] as usize]);
            add(a, a, h);
            add(a + 3, a, l.transpose() * h);
            add(a + 3, a + 3, l.transpose() * h * l);
        }
        for (r, row) in rows.iter_mut().enumerate() {
            let own = r - first[r];
            row[own] = row[own] * 1.0001 + 1e-3;
        }
        let middle = middle.iter().map(|m| m.as_vec3()).collect();
        let mut s = Self {
            of,
            middle,
            rows,
            first,
        };
        s.factor();
        s
    }

    fn factor(&mut self) {
        for r in 0..self.rows.len() {
            let (done, rest) = self.rows.split_at_mut(r);
            let (row, low) = (&mut rest[0], self.first[r]);
            for c in low..r {
                let (other, from) = (&done[c], self.first[c].max(low));
                let known: f64 = row[from - low..c - low]
                    .iter()
                    .zip(&other[from - self.first[c]..c - self.first[c]])
                    .map(|(a, b)| a * b)
                    .sum();
                row[c - low] = (row[c - low] - known) / other[c - self.first[c]];
            }
            let known: f64 = row[..r - low].iter().map(|v| v * v).sum();
            row[r - low] = (row[r - low] - known).max(1e-9).sqrt();
        }
    }

    /// Moves of the blocks under the pull `r` of their cells.
    fn solve(&self, pos: &[Vec3], r: &[Vec3]) -> Vec<Six> {
        // Each run of cells adds up its own share, then the shares are added in order: same sum, whatever
        // the number of threads.
        let shares: Vec<Vec<f64>> = pos
            .par_chunks(CHUNK)
            .zip(r.par_chunks(CHUNK))
            .zip(self.of.par_chunks(CHUNK))
            .map(|((pos, r), of)| {
                let mut y = vec![0.0f64; self.rows.len()];
                for ((p, f), &b) in pos.iter().zip(r).zip(of) {
                    let b = b as usize;
                    let turn = (*p - self.middle[b]).cross(*f);
                    for (k, v) in f.to_array().into_iter().chain(turn.to_array()).enumerate() {
                        y[b * 6 + k] += f64::from(v);
                    }
                }
                y
            })
            .collect();
        let mut y = vec![0.0f64; self.rows.len()];
        for share in &shares {
            y.iter_mut().zip(share).for_each(|(y, s)| *y += s);
        }
        for r in 0..y.len() {
            let (row, low) = (&self.rows[r], self.first[r]);
            let known: f64 = row[..r - low].iter().zip(&y[low..r]).map(|(a, b)| a * b).sum();
            y[r] = (y[r] - known) / row[r - low];
        }
        for r in (0..y.len()).rev() {
            let (row, low) = (&self.rows[r], self.first[r]);
            y[r] /= row[r - low];
            let v = y[r];
            for (a, b) in row[..r - low].iter().zip(&mut y[low..r]) {
                *b -= a * v;
            }
        }
        y.as_chunks().0.to_vec()
    }

    fn moved(&self, whole: &[Six], pos: &[Vec3], i: usize) -> Vec3 {
        let b = self.of[i] as usize;
        let m = whole[b].map(|v| v as f32);
        Vec3::new(m[0], m[1], m[2]) + Vec3::new(m[3], m[4], m[5]).cross(pos[i] - self.middle[b])
    }
}
