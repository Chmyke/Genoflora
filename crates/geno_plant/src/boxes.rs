//! Cells sorted by the box of space they sit in: finds what lies near a point, always in the same
//! order, with no hash map.

use glam::Vec3;
use rayon::prelude::*;

pub struct Boxes {
    side: f32,
    /// Box and cell, sorted.
    cells: Vec<([i32; 3], u32)>,
}

impl Boxes {
    /// Sorts the given cells in boxes of this side.
    pub fn of(pos: &[Vec3], which: impl Iterator<Item = u32>, side: f32) -> Self {
        let mut boxes = Self { side, cells: Vec::new() };
        boxes.cells = which.map(|i| (boxes.key(pos[i as usize]), i)).collect();
        boxes.cells.par_sort_unstable();
        boxes
    }

    fn key(&self, p: Vec3) -> [i32; 3] {
        (p / self.side).floor().as_ivec3().to_array()
    }

    /// The cells of the box of `p` and of the boxes around: all those nearer than one side.
    pub fn near(&self, p: Vec3) -> impl Iterator<Item = u32> + '_ {
        let at = self.key(p);
        let columns = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)));
        columns.flat_map(move |(dx, dy)| {
            let (low, high) = ([at[0] + dx, at[1] + dy, at[2] - 1], [at[0] + dx, at[1] + dy, at[2] + 1]);
            let from = self.cells.partition_point(|b| b.0 < low);
            self.cells[from..].iter().take_while(move |b| b.0 <= high).map(|b| b.1)
        })
    }
}
