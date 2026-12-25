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
        let low = flat.iter().fold(Vec2::MAX, |l, (q, _)| l.min(*q));
        let at = |q: Vec2| (q - low).as_ivec2().to_array();
        // The highest cell of each square. Only the squares that hold a cell are kept: a map of all the
        // space between two cells takes gigabytes as soon as one is thrown far away.
        let mut top: Vec<([i32; 2], f32)> = flat.par_iter().map(|(q, h)| (at(*q), *h)).collect();
        top.par_sort_unstable_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)));
        top.dedup_by_key(|s| s.0);
        sum.par_iter_mut().zip(&flat).for_each(|(s, (q, h))| {
            let square = at(*q);
            let roof = top[top.partition_point(|s| s.0 < square)].1;
            *s += (1.0 - (roof - h - VEIL).max(0.0) / VEIL).max(0.0) / (RING + 1) as f32;
        });
    }
    let (pos, cells) = (&t.pos, &mut t.cells);
    cells.par_iter_mut().enumerate().for_each(|(i, c)| {
        let soil = (pos[i].y * g.soil_dims).min(0.0).exp();
        c.light = sum[i] * soil * g.sky;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Plant;

    /// WHY: a run took 27 GB. The shadow map covered all the space up to one cell thrown far away.
    #[test]
    fn a_cell_thrown_far_away_does_not_widen_the_shadow_map() {
        let g = Genome {
            soil_dims: 0.0,
            ..Genome::default()
        };
        let mut t = Plant::seed(g).tissue;
        shine(&mut t, &g);
        let before: Vec<f32> = t.cells.iter().map(|c| c.light).collect();
        // A map of the whole space would take 64 terabytes: no computer grants it.
        t.pos[0] = Vec3::splat(1.0e7);
        shine(&mut t, &g);
        let change = |(c, b): (&crate::Cell, &f32)| (c.light - b).abs();
        let mean = t.cells.iter().zip(&before).skip(1).map(change).sum::<f32>() / t.len() as f32;
        // So far from it, the squares of the others are only known to half a square.
        assert!(mean < 0.1, "the light of the others changed by {mean}");
        assert!(t.cells[0].light > 0.99, "nothing shades the cell thrown away");
    }
}
