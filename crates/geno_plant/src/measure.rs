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
    pub cells: usize,
    /// Highest and lowest point of the plant, the soil being at 0.
    pub top: f32,
    pub bottom: f32,
    pub organs: Vec<Organ>,
    /// Cells holding the centre state, in the shoot and in the root.
    pub centre: [usize; 2],
    /// Length, width and thickness of the stem (shoot cells that belong to no organ).
    pub stalk: Vec3,
    pub most_walls: usize,
    /// Mean stretch of the walls: 0 when the tissue has found its shape.
    pub strain: f32,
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

pub fn report(p: &Plant) -> Report {
    let t = &p.tissue;
    let mut r = Report { cells: t.len(), top: f32::MIN, bottom: f32::MAX, ..Report::default() };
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
            r.organs.push(Organ { label: label as u32, cells: set.len(), size, centre });
        }
    }
    r
}
