//! Light from an overcast sky, stopped by the soil and by the plant itself.

use crate::Genome;
use crate::tissue::Tissue;
use glam::{Vec2, Vec3};
use rayon::prelude::*;

/// Directions light comes from: the zenith and a ring around it.
const RING: usize = 6;
/// Side of one square of the shadow maps.
const SQUARE: f32 = 2.5;
/// Depth of tissue under the top one that still counts as lit.
const VEIL: f32 = 4.0;

/// Light each skin cell gets, from 0 to 1; the cells inside get what the soil lets through.
pub fn shine(t: &mut Tissue, g: &Genome) {
    let mut sum = vec![0.0f32; t.len()];
    for k in 0..=RING {
        let toward = if k == 0 {
            Vec3::Y
        } else {
            let a = k as f32 * std::f32::consts::TAU / RING as f32;
            Vec3::new(0.7 * a.cos(), 0.714, 0.7 * a.sin())
        };
        let u = toward.any_orthonormal_vector();
        let v = toward.cross(u);
        let flat: Vec<(Vec2, f32)> = t
            .pos
            .par_iter()
            .map(|p| (Vec2::new(p.dot(u), p.dot(v)) / SQUARE, p.dot(toward)))
            .collect();
        let (low, high) = flat
            .iter()
            .fold((Vec2::MAX, Vec2::MIN), |(l, h), (q, _)| (l.min(*q), h.max(*q)));
        let wide = (high.x - low.x) as usize + 2;
        let tall = (high.y - low.y) as usize + 2;
        let at = |q: Vec2| ((q - low).x as usize) + wide * ((q - low).y as usize);
        let mut top = vec![f32::MIN; wide * tall];
        for (q, h) in &flat {
            let s = &mut top[at(*q)];
            *s = s.max(*h);
        }
        sum.par_iter_mut().zip(&flat).for_each(|(s, (q, h))| {
            *s += (1.0 - (top[at(*q)] - h - VEIL).max(0.0) / VEIL).max(0.0) / (RING + 1) as f32;
        });
    }
    let (pos, cells) = (&t.pos, &mut t.cells);
    cells.par_iter_mut().enumerate().for_each(|(i, c)| {
        let soil = (pos[i].y * g.soil_dims).min(0.0).exp();
        c.light = sum[i] * soil;
    });
}
