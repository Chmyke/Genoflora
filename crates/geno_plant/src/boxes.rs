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
        let mut boxes = Self {
            side,
            cells: Vec::new(),
        };
        boxes.cells = which.map(|i| (boxes.key(pos[i as usize]), i)).collect();
        boxes.cells.par_sort_unstable();
        boxes
    }

    fn key(&self, p: Vec3) -> [i32; 3] {
        (p / self.side).floor().as_ivec3().to_array()
    }

    /// The cells of the boxes that hold a point nearer to `p` than `far`: all those nearer, and some
    /// a little farther.
    pub fn near(&self, p: Vec3, far: f32) -> impl Iterator<Item = u32> + '_ {
        let (a, b) = (self.key(p - far), self.key(p + far));
        let columns = (a[0]..=b[0]).flat_map(move |x| (a[1]..=b[1]).map(move |y| (x, y)));
        columns.flat_map(move |(x, y)| {
            let (low, high) = ([x, y, a[2]], [x, y, b[2]]);
            let from = self.cells.partition_point(|c| c.0 < low);
            self.cells[from..]
                .iter()
                .take_while(move |c| c.0 <= high)
                .map(|c| c.1)
        })
    }
}
