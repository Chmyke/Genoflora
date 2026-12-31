//! What the plant looks like, in numbers. Read after the fact: no rule reads these.

use crate::plant::SORT;
use crate::{Plant, Tissue};
use glam::{Vec2, Vec3};

/// Fewest cells of an organ that counts as a leaf.
pub const LEAF: usize = 300;

#[derive(Clone, Debug, Default)]
pub struct Organ {
    pub label: u32,
    pub cells: usize,
    /// Length from its foot to its far end, mean width, mean thickness. Read from its cells one by
    /// one: a leaf that curls is no thicker for it.
    pub size: Vec3,
    /// Height and width of its foot, where it holds to the stem.
    pub foot: Vec2,
    /// Heights its foot runs between, but for the few cells that stray from it.
    pub node: Vec2,
    /// Width of its narrowest fifth next to the foot, over that of its widest part beyond: a petiole is
    /// well under 1. 0 for an organ too small to tell.
    pub waist: f32,
    /// Angle from its foot to the middle of its cells, in degrees: under 0, it hangs below its foot.
    pub tilt: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub step: u32,
    pub sugar: f32,
    /// Rounds of search the last step took to bring the tissue to rest.
    pub rounds: usize,
    pub share: f32,
    pub cells: usize,
    /// Highest and lowest point of the plant, the soil being at 0.
    pub top: f32,
    pub bottom: f32,
    pub organs: Vec<Organ>,
    /// Cells holding the centre state, in the shoot and in the root.
    pub centre: [usize; 2],
    /// Separate spots they make, the ones of fewer than five cells left out.
    pub spots: [usize; 2],
    /// Length, width and thickness of the stem (shoot cells that belong to no organ), as for a box.
    pub stalk: Vec3,
    /// Share of the height of the leafy stem where no leaf holds to it.
    pub bare: f32,
    /// Middle value of the `waist` of its organs large enough to have one, cotyledons included.
    pub waist: f32,
    /// Mean `tilt` of its leaves, cotyledons included.
    pub tilt: f32,
    pub most_walls: usize,
    /// Mean stretch of the walls: 0 when the tissue has found its shape.
    pub strain: f32,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:5} cells {:6} top {:6.1} bottom {:6.1} centre {}+{} in {}+{} stalk {:.0}x{:.0}x{:.0} bare {:.2} waist {:.2} tilt {:.0} strain {:.3} in {} ({:.2}) sugar {:.0} |",
            self.step,
            self.cells,
            self.top,
            self.bottom,
            self.centre[0],
            self.centre[1],
            self.spots[0],
            self.spots[1],
            self.stalk.x,
            self.stalk.y,
            self.stalk.z,
            self.bare,
            self.waist,
            self.tilt,
            self.strain,
            self.rounds,
            self.share,
            self.sugar
        )?;
        for o in self.organs.iter().filter(|o| o.cells > 30) {
            write!(
                f,
                " {}:{}({:.0}x{:.0}x{:.1} on {:.0}x{:.0})",
                o.label, o.cells, o.size.x, o.size.y, o.size.z, o.foot.x, o.foot.y
            )?;
        }
        Ok(())
    }
}

/// Length, width and thickness of a set of points (six standard deviations over root three).
fn size(points: &[Vec3]) -> Vec3 {
    let n = points.len().max(1) as f32;
    let mean = points.iter().sum::<Vec3>() / n;
    let mut m = glam::Mat3::ZERO;
    for p in points {
        let d = *p - mean;
        m += glam::Mat3::from_cols(d * d.x, d * d.y, d * d.z) * (1.0 / n);
    }
    // Eigenvalues by deflation: enough for a report.
    let mut out = [0.0f32; 3];
    for o in &mut out {
        let mut v = Vec3::new(0.61, 0.53, 0.59);
        for _ in 0..60 {
            v = (m * v).normalize_or(Vec3::X);
        }
        let e = v.dot(m * v);
        *o = (12.0 * e.max(0.0)).sqrt();
        m -= glam::Mat3::from_cols(v * v.x, v * v.y, v * v.z) * e;
    }
    Vec3::from_array(out)
}

fn organ(t: &Tissue, label: u32, own: &[usize]) -> Organ {
    let (mut foot, mut axis) = (Vec::new(), Vec3::ZERO);
    let (mut area, mut inside) = (1.0f32, 0.0f32);
    for &i in own {
        let (c, w) = (&t.cells[i], &t.walls[i]);
        if c.skin {
            area += 0.5 * t.area(i, c.out);
        } else {
            inside += c.volume;
        }
        let stem = w.to[..w.len()]
            .iter()
            .map(|&j| j as usize)
            .filter(|&j| t.cells[j].organ <= 0.5);
        let mut held = false;
        for j in stem {
            held = true;
            axis += t.turn[j] * t.cells[j].along;
        }
        if held {
            foot.push(t.pos[i]);
        }
    }
    let axis = axis.normalize_or(Vec3::Y);
    let middle = foot.iter().sum::<Vec3>() / foot.len().max(1) as f32;
    // Nearly the farthest: a cell torn from the edge of a leaf does not lengthen it.
    let mut far: Vec<f32> = own.iter().map(|&i| t.pos[i].distance(middle)).collect();
    far.sort_unstable_by(f32::total_cmp);
    let length = far[far.len() * 98 / 100].max(1e-3);
    let heart = own.iter().map(|&i| t.pos[i]).sum::<Vec3>() / own.len().max(1) as f32;
    let up: Vec<Vec3> = foot.iter().map(|p| axis * axis.dot(*p)).collect();
    let around: Vec<Vec3> = foot.iter().map(|p| p.reject_from_normalized(axis)).collect();
    let mut heights: Vec<f32> = foot.iter().map(|p| p.y).collect();
    heights.sort_unstable_by(f32::total_cmp);
    let node = |share: usize| heights.get(heights.len() * share / 100).copied();
    Organ {
        label,
        cells: own.len(),
        // Each skin is one cell of unit thickness.
        size: Vec3::new(length, area / length, 2.0 + inside / area),
        foot: Vec2::new(size(&up).x, size(&around).x),
        node: Vec2::new(node(5).unwrap_or(f32::MAX), node(95).unwrap_or(f32::MIN)),
        waist: waist(t, own),
        tilt: (heart - middle).normalize_or_zero().y.asin().to_degrees(),
    }
}

/// Fewest cells of an organ whose outline can be read slice by slice.
const OUTLINE: usize = 1500;

/// See `Organ::waist`. Slices are cut by the number of cells to cross from the foot: they follow a leaf
/// that bends. `own` goes up.
fn waist(t: &Tissue, own: &[usize]) -> f32 {
    if own.len() < OUTLINE {
        return 0.0;
    }
    let near = |k: usize| {
        let w = &t.walls[own[k]];
        w.to[..w.len()].iter().map(|&j| j as usize)
    };
    let mut row: Vec<usize> = (0..own.len())
        .filter(|&k| near(k).any(|j| t.cells[j].organ <= 0.5))
        .collect();
    let mut far = vec![None; own.len()];
    for &k in &row {
        far[k] = Some(0usize);
    }
    let mut most = 0;
    while !row.is_empty() {
        let mut next = Vec::new();
        for &k in &row {
            for j in near(k).filter_map(|j| own.binary_search(&j).ok()) {
                if far[j].is_none() {
                    far[j] = Some(most + 1);
                    next.push(j);
                }
            }
        }
        most += usize::from(!next.is_empty());
        row = next;
    }
    let mut slices = vec![Vec::new(); 10];
    for (k, far) in far.iter().enumerate() {
        if let Some(far) = far {
            slices[far * 10 / (most + 1)].push(own[k]);
        }
    }
    let wide = |slice: &Vec<usize>| {
        let n = slice.len().max(1) as f32;
        let middle = slice.iter().map(|&i| t.pos[i]).sum::<Vec3>() / n;
        let off = |&i: &usize| {
            let c = &t.cells[i];
            let across = (t.turn[i] * c.along.cross(c.across)).normalize_or_zero();
            (t.pos[i] - middle).dot(across).abs()
        };
        4.0 * slice.iter().map(off).sum::<f32>() / n
    };
    let foot = slices[..2].iter().map(wide).fold(f32::MAX, f32::min);
    let blade = slices[2..].iter().map(wide).fold(1e-3, f32::max);
    foot / blade
}

/// Share of the height of the stem without the foot of an organ, from the lowest organ to the last
/// leaf.
fn bare(organs: &[Organ]) -> f32 {
    let low = organs.iter().map(|o| o.node.x).fold(f32::MAX, f32::min);
    let grown = organs.iter().filter(|o| o.cells > LEAF);
    let high = grown.map(|o| o.node.y).fold(f32::MIN, f32::max);
    if low >= high {
        return 1.0;
    }
    let slices = (high - low).ceil() as usize;
    let free = (0..slices).filter(|&s| {
        let y = low + s as f32 + 0.5;
        organs.iter().all(|o| y < o.node.x || y > o.node.y)
    });
    free.count() as f32 / slices as f32
}

/// Number of connected groups of at least five cells holding the centre state, shoot then root.
fn spots(t: &crate::tissue::Tissue) -> [usize; 2] {
    let mut seen: Vec<bool> = t.cells.iter().map(|c| c.centre <= 0.5).collect();
    let mut found = [0, 0];
    for i in 0..t.len() {
        if seen[i] {
            continue;
        }
        seen[i] = true;
        let mut group = vec![i];
        let mut next = 0;
        while next < group.len() {
            let w = &t.walls[group[next]];
            next += 1;
            for &j in &w.to[..w.len()] {
                if !seen[j as usize] {
                    seen[j as usize] = true;
                    group.push(j as usize);
                }
            }
        }
        if group.len() >= 5 {
            found[usize::from(!t.cells[i].shoot)] += 1;
        }
    }
    found
}

pub fn report(p: &Plant) -> Report {
    let t = &p.tissue;
    let mut r = Report {
        step: p.step,
        sugar: p.sugar,
        rounds: p.rounds,
        share: p.share,
        cells: t.len(),
        spots: spots(t),
        top: f32::MIN,
        bottom: f32::MAX,
        ..Report::default()
    };
    let labels = t.cells.iter().map(|c| c.label).max().unwrap_or(0) as usize;
    let mut sets = vec![Vec::new(); labels + 1];
    let mut stalk = Vec::new();
    let (mut strain, mut walls) = (0.0f64, 0usize);
    for i in 0..t.len() {
        let c = &t.cells[i];
        r.top = r.top.max(t.pos[i].y);
        r.bottom = r.bottom.min(t.pos[i].y);
        if c.organ > 0.5 {
            sets[c.label as usize].push(i);
        }
        if c.shoot && c.organ < 0.5 {
            stalk.push(t.pos[i]);
        }
        if c.centre > 0.5 {
            r.centre[usize::from(!c.shoot)] += 1;
        }
        let w = &t.walls[i];
        r.most_walls = r.most_walls.max(w.len());
        for k in 0..w.len() {
            let real = t.pos[w.to[k] as usize].distance(t.pos[i]);
            strain += (real / w.rest[k].length() - 1.0).abs() as f64;
            walls += 1;
        }
    }
    r.stalk = size(&stalk);
    r.strain = (strain / walls.max(1) as f64) as f32;
    let own = sets.iter().enumerate().skip(1).filter(|(_, own)| !own.is_empty());
    r.organs = own.map(|(label, own)| organ(t, label as u32, own)).collect();
    r.bare = bare(&r.organs);
    let mut waists: Vec<f32> = r.organs.iter().map(|o| o.waist).filter(|&w| w > 0.0).collect();
    waists.sort_unstable_by(f32::total_cmp);
    r.waist = waists.get(waists.len() / 2).copied().unwrap_or(0.0);
    let tilts: Vec<f32> = r
        .organs
        .iter()
        .filter(|o| o.cells > LEAF)
        .map(|o| o.tilt)
        .collect();
    r.tilt = tilts.iter().sum::<f32>() / tilts.len().max(1) as f32;
    r
}

/// How smoothly the plant moves. A real one never jumps: what a cell does in one step, it nearly does
/// in the next. Read at every step, whatever the pace of the film.
#[derive(Clone, Debug, Default)]
pub struct Motion {
    pos: Vec<Vec3>,
    moves: Vec<Vec3>,
    /// Worst jolt since the last telling, and the step it happened.
    worst: (f32, u32),
    sum: f64,
    steps: u32,
}

impl Motion {
    /// Looks at the plant after a step. The jolt of a step is how much the moves of the cells above
    /// the soil changed since the step before, cells that divided left out.
    pub fn watch(&mut self, p: &Plant) {
        let t = &p.tissue;
        if (p.step.max(1) - 1).is_multiple_of(SORT) {
            // The cells just changed places in memory: nothing to compare them with.
            (self.pos, self.moves) = (t.pos.clone(), Vec::new());
            return;
        }
        let moves: Vec<Vec3> = t
            .pos
            .iter()
            .zip(&self.pos)
            .map(|(now, was)| *now - *was)
            .collect();
        let (mut sum, mut n) = (0.0f64, 0.0f64);
        for (i, (now, was)) in moves.iter().zip(&self.moves).enumerate() {
            if t.pos[i].y > 0.0 && t.cells[i].birth + 3 < p.step {
                sum += f64::from(now.distance_squared(*was));
                n += 1.0;
            }
        }
        if n > 0.0 {
            let jolt = (sum / n).sqrt();
            self.sum += jolt;
            self.steps += 1;
            if jolt as f32 > self.worst.0 {
                self.worst = (jolt as f32, p.step);
            }
        }
        (self.pos, self.moves) = (t.pos.clone(), moves);
    }

    /// The mean and the worst jolt since the last telling, in cell diameters per step.
    pub fn told(&mut self) -> String {
        let mean = self.sum / f64::from(self.steps.max(1));
        let text = format!("jolt {mean:.3} worst {:.3} at {}", self.worst.0, self.worst.1);
        (self.worst, self.sum, self.steps) = ((0.0, 0), 0.0, 0);
        text
    }
}
