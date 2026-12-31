//! Cells glued to their neighbours, and their divisions.
//!
//! Each cell keeps, in its own frame, where each neighbour should be: that is the wall they share.
//! Two cells become neighbours only by the division of a neighbour, never by sliding.

use glam::{Mat3, Quat, Vec3};
use rayon::prelude::*;

/// Fewest cells worth handing to a thread. It never changes a result, only how fast it comes.
pub const GRAIN: usize = 512;

/// Most neighbours one cell can hold.
pub const MOST: usize = 28;

/// Fewest neighbours a cell inside the tissue holds to, and number past which it seeks no more.
const FEW: usize = 5;
const CROWD: usize = 16;
/// Neighbours it takes to surround a cell.
const ROUND: usize = 8;

/// Steps between two looks of a cell for a gap beside it.
const LOOKS: u32 = 4;
/// Walls between a cell and the farthest one it looks for across a gap.
const HOPS: usize = 3;
/// Unevenness of the neighbours around a cell past which there is a gap on one side.
const GAP: f32 = 0.15;

/// Farthest two cells can sit and still touch, against the sum of their sizes: elongated cells
/// touch end to end.
const NEAR: f32 = 1.2;

/// The walls of one cell.
#[derive(Clone, Copy, Debug)]
pub struct Walls {
    pub n: u8,
    /// Neighbour across each wall.
    pub to: [u32; MOST],
    /// Which wall of the neighbour is this same wall.
    pub back: [u8; MOST],
    /// Where the neighbour sits at rest, in this cell's frame.
    pub rest: [Vec3; MOST],
}

impl Default for Walls {
    fn default() -> Self {
        Self {
            n: 0,
            to: [0; MOST],
            back: [0; MOST],
            rest: [Vec3::ZERO; MOST],
        }
    }
}

impl Walls {
    pub fn len(&self) -> usize {
        self.n as usize
    }
    pub fn is_empty(&self) -> bool {
        self.n == 0
    }
}

/// What one cell holds. Directions are in the cell's own frame: they turn with it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cell {
    /// Shoot (1) or root (0) pole, set by the embryo, inherited.
    pub shoot: bool,
    /// Outermost layer, inherited: a skin cell divides within the skin.
    pub skin: bool,
    /// Centre of a tip (WUS) and its restraint (CLV3).
    pub centre: f32,
    pub restraint: f32,
    /// Signal of the young skin (cytokinin, made active in the outer layer): richest where the skin
    /// closes around the tissue, at the summit of a dome.
    pub crown: f32,
    /// Stem factor seeping out of the centre: its dose keeps the cell in the meristem.
    pub stem: f32,
    pub auxin: f32,
    /// Commitment to being part of an organ, 0 to 1.
    pub organ: f32,
    /// Upper (above 0) or lower (under 0) face of an organ, and the mobile signal balancing it.
    pub face: f32,
    pub balance: f32,
    /// Signal of the organ's foot.
    pub foot: f32,
    /// 0: just out of the meristem; 1: walls set.
    pub age: f32,
    pub light: f32,
    /// Light that reaches the cell through the tissue: what it senses.
    pub glow: f32,
    /// Curvature of the organ around the cell: turn of its axis per length travelled along it.
    pub bend: Vec3,
    /// Chlorophyll, made in the light by everything but the root.
    pub green: f32,
    /// Direction of lengthening, and direction across the two faces of an organ.
    pub along: Vec3,
    pub across: Vec3,
    /// Outward direction of a skin cell, zero elsewhere.
    pub out: Vec3,
    /// Volume, in newborn cells: what growth adds up to, halved by divisions.
    pub volume: f32,
    /// Pressure: how much more the cell holds than the room its walls leave it (log of a length).
    pub press: f32,
    /// How far the skin around a skin cell sits above it (under 0 on a bump).
    pub dent: f32,
    /// Second moment of the walls: the cell's proportions.
    pub shape: Mat3,
    /// Which organ the cell belongs to (0: none). Read by the measures only, never by a rule.
    pub label: u32,
    pub birth: u32,
    /// Its number, kept for life: its own draws go by it, wherever memory holds the cell.
    pub id: u32,
    /// How far the last step took the cell, in the world: where the search for rest starts from.
    pub drift: Vec3,
}

/// How much longer than wide a cell must be before its length counts.
const SLIM: f32 = 1.3;

/// Distances as a long cell feels them: squeezed along its length and widened across it, so that the
/// neighbours of a cell of any proportions sit about as far as those of a round cell of its volume.
#[derive(Clone, Copy, Debug)]
pub struct Squash {
    axis: Vec3,
    along: f32,
    across: f32,
}

impl Squash {
    /// The vector `d`, in the frame of the cell, as the cell feels it.
    pub fn of(&self, d: Vec3) -> Vec3 {
        let ahead = self.axis * self.axis.dot(d);
        (d - ahead) * self.across + ahead * self.along
    }

    /// Which way the wall towards `d` faces.
    pub fn facing(&self, d: Vec3) -> Vec3 {
        self.of(self.of(d)).normalize_or_zero()
    }
}

impl Cell {
    /// Length over width, 1 for a cell that is not markedly long.
    pub fn slender(&self) -> f32 {
        let axis = self.along.normalize_or(Vec3::Y);
        let long = axis.dot(self.shape * axis);
        let wide = 0.5 * (self.shape.x_axis.x + self.shape.y_axis.y + self.shape.z_axis.z - long);
        ((long / wide.max(1e-3)).max(0.0).sqrt() / SLIM).max(1.0)
    }

    /// From one end to the other.
    pub fn length(&self) -> f32 {
        let axis = self.along.normalize_or(Vec3::Y);
        (3.0 * axis.dot(self.shape * axis)).max(0.0).sqrt()
    }

    pub fn squash(&self) -> Squash {
        let across = self.slender().cbrt();
        Squash {
            axis: self.along.normalize_or(Vec3::Y),
            along: 1.0 / (across * across),
            across,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Tissue {
    pub pos: Vec<Vec3>,
    pub turn: Vec<Quat>,
    pub walls: Vec<Walls>,
    pub cells: Vec<Cell>,
}

/// A reproducible draw between 0 and 1.
pub fn draw(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

impl Tissue {
    pub fn len(&self) -> usize {
        self.pos.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pos.is_empty()
    }

    pub fn push(&mut self, pos: Vec3, mut cell: Cell) -> usize {
        cell.id = self.len() as u32;
        self.pos.push(pos);
        self.turn.push(Quat::IDENTITY);
        self.walls.push(Walls::default());
        self.cells.push(cell);
        self.len() - 1
    }

    /// Puts the cells back side by side in memory as they are in the tissue: a daughter is born at the end
    /// of the list, far from its neighbours, and reading them then takes most of the time. From the lowest
    /// cell on, each one follows a neighbour already placed. No cell feels it.
    pub fn sort(&mut self) {
        let lowest = |a: &usize, b: &usize| self.pos[*a].y.total_cmp(&self.pos[*b].y);
        let Some(first) = (0..self.len()).min_by(lowest) else {
            return;
        };
        const NOWHERE: u32 = u32::MAX;
        let mut place = vec![NOWHERE; self.len()];
        let mut order: Vec<usize> = Vec::with_capacity(self.len());
        for start in std::iter::once(first).chain(0..self.len()) {
            if place[start] != NOWHERE {
                continue;
            }
            let mut next = order.len();
            place[start] = next as u32;
            order.push(start);
            while next < order.len() {
                let w = &self.walls[order[next]];
                next += 1;
                for &j in &w.to[..w.len()] {
                    if place[j as usize] == NOWHERE {
                        place[j as usize] = order.len() as u32;
                        order.push(j as usize);
                    }
                }
            }
        }
        self.pos = order.iter().map(|&i| self.pos[i]).collect();
        self.turn = order.iter().map(|&i| self.turn[i]).collect();
        self.cells = order.iter().map(|&i| self.cells[i]).collect();
        self.walls = order.iter().map(|&i| self.walls[i]).collect();
        for w in &mut self.walls {
            for j in &mut w.to[..w.n as usize] {
                *j = place[*j as usize];
            }
        }
    }

    pub fn joined(&self, i: usize, j: usize) -> bool {
        let w = &self.walls[i];
        w.to[..w.len()].contains(&(j as u32))
    }

    /// Glues two cells; `ij` is where `j` sits in the frame of `i`, `ji` the reverse.
    pub fn glue(&mut self, i: usize, j: usize, ij: Vec3, ji: Vec3) -> bool {
        let (a, b) = (self.walls[i].len(), self.walls[j].len());
        if i == j || a >= MOST || b >= MOST || self.joined(i, j) {
            return false;
        }
        let w = &mut self.walls[i];
        (w.to[a], w.back[a], w.rest[a], w.n) = (j as u32, b as u8, ij, a as u8 + 1);
        let w = &mut self.walls[j];
        (w.to[b], w.back[b], w.rest[b], w.n) = (i as u32, a as u8, ji, b as u8 + 1);
        true
    }

    /// Takes wall `k` out of cell `i` only, keeping the back links right.
    fn drop_half(&mut self, i: usize, k: usize) {
        let last = self.walls[i].len() - 1;
        if k != last {
            let w = &mut self.walls[i];
            (w.to[k], w.back[k], w.rest[k]) = (w.to[last], w.back[last], w.rest[last]);
            let (j, b) = (w.to[k] as usize, w.back[k] as usize);
            self.walls[j].back[b] = k as u8;
        }
        self.walls[i].n = last as u8;
    }

    pub fn unglue(&mut self, i: usize, k: usize) {
        let (j, b) = (self.walls[i].to[k] as usize, self.walls[i].back[k] as usize);
        self.drop_half(i, k);
        self.drop_half(j, b);
    }

    /// Second moment of the walls of a cell: a cell whose neighbours all sit one diameter away
    /// has a third of the identity. A cell with few neighbours is round where it touches nothing.
    pub fn moment(&self, i: usize) -> Mat3 {
        let w = &self.walls[i];
        let bare = ROUND.saturating_sub(w.len()) as f32;
        let mut m = Mat3::from_diagonal(Vec3::splat(
            1e-3 + bare * self.cells[i].volume.powf(2.0 / 3.0) / 3.0,
        ));
        for r in &w.rest[..w.len()] {
            m += Mat3::from_cols(*r * r.x, *r * r.y, *r * r.z);
        }
        m * (1.0 / (w.len() as f32 + bare))
    }

    /// Area skin cell `i` covers, as its skin neighbours leave it; `out` is its outward direction.
    pub fn area(&self, i: usize, out: Vec3) -> f32 {
        let w = &self.walls[i];
        let u = out.any_orthonormal_vector();
        let v = out.cross(u);
        let (mut a, mut b, mut ab, mut n) = (1e-3f32, 1e-3f32, 0.0f32, 1e-3f32);
        for (r, &j) in w.rest[..w.len()].iter().zip(&w.to) {
            if self.cells[j as usize].skin {
                let (x, y) = (r.dot(u), r.dot(v));
                (a, b, ab, n) = (a + x * x, b + y * y, ab + x * y, n + 1.0);
            }
        }
        2.0 * (a * b - ab * ab).max(1e-6).sqrt() / n
    }

    /// Which way cell `i` has no neighbour, in its frame: zero when they surround it, half a unit when
    /// they all sit on one side.
    pub fn void(&self, i: usize) -> Vec3 {
        let w = &self.walls[i];
        let squash = self.cells[i].squash();
        let away = -w.rest[..w.len()]
            .iter()
            .map(|r| squash.of(*r).normalize_or_zero())
            .sum::<Vec3>()
            / w.len().max(1) as f32;
        let open = away.length();
        away * ((open - GAP) / open.max(1e-3)).max(0.0)
    }

    /// Cuts cell `i` in two across `axis` (its frame, unit). The new cell takes the far half.
    pub fn divide(&mut self, i: usize, axis: Vec3, step: u32) {
        let shape = self.cells[i].shape;
        let length = (3.0 * axis.dot(shape * axis)).sqrt();
        let half = axis * (0.25 * length);
        let old = self.walls[i];
        let mut cell = self.cells[i];
        cell.birth = step;
        cell.volume *= 0.5;
        // Halving a body along one axis divides its second moment along it by four.
        let along = Mat3::from_cols(axis * axis.x, axis * axis.y, axis * axis.z);
        cell.shape = shape - along * (0.75 * axis.dot(shape * axis));
        self.cells[i] = cell;
        let (pos, turn) = (self.pos[i], self.turn[i]);
        let new = self.push(pos + turn * half, cell);
        self.turn[new] = turn;
        self.pos[i] = pos - turn * half;
        // Where the mother sits for each neighbour, in the neighbour's frame.
        let far: Vec<Vec3> = (0..old.len())
            .map(|k| self.walls[old.to[k] as usize].rest[old.back[k] as usize])
            .collect();
        while !self.walls[i].is_empty() {
            self.unglue(i, 0);
        }
        self.glue(i, new, half * 2.0, half * -2.0);
        // The skin is one sheet: the new wall of a skin cell ends on two skin neighbours, one at each
        // end, which touch both daughters. That keeps the sheet closed.
        let along = cell.out.cross(axis).normalize_or(axis);
        // Angle of a skin neighbour around the cell, from the direction of the new wall.
        let angle = |k: usize| old.rest[k].dot(axis).atan2(old.rest[k].dot(along));
        let ends = cell.skin.then(|| {
            let best = |mark: fn(f32) -> f32| {
                let outer = (0..old.len()).filter(|&k| self.cells[old.to[k] as usize].skin);
                outer.min_by(|&a, &b| mark(angle(a)).total_cmp(&mark(angle(b))))
            };
            [best(f32::abs), best(|a| std::f32::consts::PI - a.abs())]
        });
        // Inside, a neighbour beside the new wall touches both daughters, the others keep one; the
        // strip beside the wall widens until neither daughter hangs by a thread.
        let mut sides: Vec<f32> = (0..old.len())
            .filter(|&k| ends.is_none() || !self.cells[old.to[k] as usize].skin)
            .map(|k| old.rest[k].dot(axis))
            .collect();
        sides.sort_unstable_by(f32::total_cmp);
        let least = if cell.skin { 2 } else { FEW }.min(sides.len());
        let strip = match least {
            0 => 0.0,
            n => (0.22 * length).max(sides[n - 1]).max(-sides[sides.len() - n]),
        };
        for (k, &far) in far.iter().enumerate() {
            let j = old.to[k] as usize;
            let rest = old.rest[k];
            let mut side = rest.dot(axis);
            let shared = match ends {
                Some([Some(a), Some(b)]) if self.cells[j].skin => {
                    // Around the cell, the neighbours between the two ends go to the same daughter.
                    let (low, high) = (angle(a), angle(b).rem_euclid(std::f32::consts::TAU));
                    let from = (angle(k) - low).rem_euclid(std::f32::consts::TAU);
                    side = if from < high - low { 1.0 } else { -1.0 };
                    k == a || k == b
                }
                _ => side.abs() <= strip,
            };
            // The other end of the wall, in the neighbour's frame, moves with the daughter.
            let back = self.turn[j].inverse() * (turn * half);
            if side >= 0.0 || shared {
                self.glue(new, j, rest - half, far + back);
            }
            if side < 0.0 || shared {
                self.glue(i, j, rest + half, far - back);
            }
        }
        for k in [i, new] {
            self.trim(k);
            self.knit(k);
        }
        // The cells beside the cut may now touch across it.
        for &j in &old.to[..old.len()] {
            self.knit(j as usize);
        }
    }

    /// Glues cell `i` to the neighbours of its neighbours that it touches, so that divisions leave
    /// no gap inside the tissue.
    fn knit(&mut self, i: usize) {
        if self.walls[i].len() <= CROWD {
            let w = &self.walls[i];
            let next = w.to[..w.len()].iter().map(|&j| &self.walls[j as usize]);
            let mut near: Vec<u32> = next.flat_map(|n| &n.to[..n.len()]).copied().collect();
            // Two neighbours share most of theirs: each cell is looked at once.
            near.sort_unstable();
            near.dedup();
            self.glue_nearest(i, near.into_iter());
        }
    }

    /// Square of the distance between two cells that touch without being glued, if they do: nothing
    /// sits between them. The skin, a closed sheet, needs no new wall between its own cells.
    fn meets(&self, i: usize, k: usize) -> Option<f32> {
        let (c, n, w) = (&self.cells[i], &self.cells[k], &self.walls[i]);
        // What costs least to know comes first: most cells looked at stop here.
        if k == i || (c.skin && n.skin) || w.len() > CROWD || self.walls[k].len() > CROWD || self.joined(i, k)
        {
            return None;
        }
        let (p, there) = (self.pos[i], self.pos[k]);
        let d2 = there.distance_squared(p);
        let felt = |c: &Cell, turn: Quat| c.squash().of(turn.inverse() * (there - p)).length_squared();
        let near = NEAR * (c.volume.cbrt() + n.volume.cbrt());
        let hidden = || {
            w.to[..w.len()].iter().any(|&m| {
                let q = self.pos[m as usize];
                q.distance_squared(p) + q.distance_squared(there) < 1.25 * d2
            })
        };
        let free = d2 < (near * 4.0).powi(2)
            && !hidden()
            && felt(c, self.turn[i]).min(felt(n, self.turn[k])) < near * near;
        free.then_some(d2)
    }

    /// Glues cell `i` to those of the given cells that it touches, nearest first: each one hides
    /// what lies behind it.
    fn glue_nearest(&mut self, i: usize, some: impl Iterator<Item = u32>) {
        let mut near: Vec<(f32, usize)> = some
            .filter_map(|k| self.meets(i, k as usize).map(|d2| (d2, k as usize)))
            .collect();
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.dedup_by_key(|n| n.1);
        for (_, k) in near {
            if self.meets(i, k).is_some() {
                let d = self.pos[k] - self.pos[i];
                let (back_i, back_k) = (self.turn[i].inverse(), self.turn[k].inverse());
                self.glue(i, k, back_i * d, back_k * -d);
            }
        }
    }

    /// The cells reached from cell `i` through that many walls, never across the skin: organs that
    /// only touch are not one tissue.
    fn within(&self, i: usize, hops: usize) -> Vec<u32> {
        // Kept in order, so that looking a cell up stays quick.
        let (mut found, mut edge) = (vec![i as u32], vec![i as u32]);
        for _ in 0..hops {
            let mut next = Vec::new();
            for &j in &edge {
                if j as usize == i || !self.cells[j as usize].skin {
                    let w = &self.walls[j as usize];
                    next.extend_from_slice(&w.to[..w.len()]);
                }
            }
            next.sort_unstable();
            next.dedup();
            next.retain(|k| found.binary_search(k).is_err());
            found.extend_from_slice(&next);
            found.sort_unstable();
            edge = next;
        }
        found
    }

    /// Glues the inner cells left with too few walls, or beside a gap, to the cells of the same tissue
    /// that they touch. A gap opens slowly: each cell looks around it one step in `LOOKS`.
    pub fn mend(&mut self, step: u32) {
        let loose: Vec<usize> = (0..self.len())
            .into_par_iter()
            .with_min_len(GRAIN)
            .filter(|&i| self.cells[i].id.wrapping_add(step).is_multiple_of(LOOKS))
            .filter(|&i| !self.cells[i].skin && (self.walls[i].len() < ROUND || self.void(i) != Vec3::ZERO))
            .collect();
        let found: Vec<(usize, Vec<u32>)> = loose
            .into_par_iter()
            .with_min_len(16)
            .map(|i| {
                (
                    i,
                    self.within(i, HOPS)
                        .into_iter()
                        .filter(|&k| self.meets(i, k as usize).is_some())
                        .collect(),
                )
            })
            .filter(|(_, some): &(usize, Vec<u32>)| !some.is_empty())
            .collect();
        for (i, some) in found {
            self.glue_nearest(i, some.into_iter());
        }
    }

    /// Whether a cell glued to both ends of wall `k` of cell `i` has come between them.
    fn between(&self, i: usize, k: usize, slack: f32) -> bool {
        let w = &self.walls[i];
        let (j, r) = (w.to[k] as usize, w.rest[k]);
        (0..w.len()).any(|m| {
            let s = w.rest[m];
            m != k
                && s.length_squared() + (r - s).length_squared() < slack * r.length_squared()
                && self.joined(j, w.to[m] as usize)
        })
    }

    /// Parts the cells that sit too far from each other to still touch, farther than `reach` times
    /// their sizes: another cell came between them, or a gap opened.
    pub fn part(&mut self, reach: f32, size: &[f32]) {
        let squash: Vec<Squash> = self
            .cells
            .par_iter()
            .with_min_len(GRAIN)
            .map(Cell::squash)
            .collect();
        let far = |t: &Self, i: usize, k: usize| {
            let (j, d2) = (
                t.walls[i].to[k] as usize,
                squash[i].of(t.walls[i].rest[k]).length_squared(),
            );
            j > i && !(t.cells[i].skin && t.cells[j].skin) && d2 > (reach * (size[i] + size[j])).powi(2)
        };
        let some: Vec<usize> = (0..self.len())
            .into_par_iter()
            .with_min_len(1024)
            .filter(|&i| (0..self.walls[i].len()).any(|k| far(self, i, k)))
            .collect();
        for i in some {
            let mut k = 0;
            while k < self.walls[i].len() {
                let held = self.walls[i]
                    .len()
                    .min(self.walls[self.walls[i].to[k] as usize].len());
                if far(self, i, k) && (held > FEW || self.between(i, k, 1.0)) {
                    self.unglue(i, k);
                } else {
                    k += 1;
                }
            }
        }
    }

    /// Drops walls hidden behind a common neighbour, so that a cell keeps the neighbours it can
    /// really touch.
    pub fn trim(&mut self, i: usize) {
        let mut k = 0;
        while k < self.walls[i].len() {
            let w = &self.walls[i];
            let j = w.to[k] as usize;
            let crowded = w.len() > 9 && self.walls[j].len() > 9;
            let outer = self.cells[i].skin && self.cells[j].skin;
            if crowded && !outer && self.between(i, k, 0.9) {
                self.unglue(i, k);
            } else {
                k += 1;
            }
        }
    }
}
