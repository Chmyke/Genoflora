//! What the plant looks like, in numbers. Read after the fact: no rule reads these.

use crate::Plant;
use glam::Vec3;

#[derive(Clone, Debug, Default)]
pub struct Organ {
    pub label: u32,
    pub cells: usize,
    /// Length, width and thickness (six standard deviations over root three, as for a box).
    pub size: Vec3,
    pub centre: Vec3,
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
    /// Length, width and thickness of the stem (shoot cells that belong to no organ).
    pub stalk: Vec3,
    pub most_walls: usize,
    /// Mean stretch of the walls: 0 when the tissue has found its shape.
    pub strain: f32,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:5} cells {:6} top {:6.1} bottom {:6.1} centre {}+{} in {}+{} stalk {:.0}x{:.0}x{:.0} strain {:.3} in {} ({:.2}) sugar {:.0} |",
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
            self.strain,
            self.rounds,
            self.share,
            self.sugar
        )?;
        for o in self.organs.iter().filter(|o| o.cells > 30) {
            write!(
                f,
                " {}:{}({:.0}x{:.0}x{:.0})",
                o.label, o.cells, o.size.x, o.size.y, o.size.z
            )?;
        }
        Ok(())
    }
}

/// Length, width and thickness of a set of points.
pub fn size(points: &[Vec3]) -> (Vec3, Vec3) {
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
    (Vec3::from_array(out), mean)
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
            sets[c.label as usize].push(t.pos[i]);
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
    r.stalk = size(&stalk).0;
    r.strain = (strain / walls.max(1) as f64) as f32;
    for (label, set) in sets.iter().enumerate().skip(1) {
        if !set.is_empty() {
            let (size, centre) = size(set);
            r.organs.push(Organ {
                label: label as u32,
                cells: set.len(),
                size,
                centre,
            });
        }
    }
    r
}
