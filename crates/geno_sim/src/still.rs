//! ROLE:    the judge for a plant held still (benches): the very rules of the judge
//!          (`rules::interact`, `rules::finish`), with the neighbours of each cell listed once.
//! OWNER:   `Still` owns its cells.
//! INVARIANTS: on a plant held still (`checks::still_plant`), every step gives the same bits as
//!          `Reference` (`still::tests`), because a cell far from another adds nothing to it and
//!          the listed neighbours are summed in index order, as the judge does.
//! HOTPATH: `step`, no allocation.
//!
//! The judge tests every pair of cells at every step, which a seedling of a few thousand cells
//! makes too slow for a bench of thousands of steps. Held still, the cells neither move nor grow
//! nor divide, so who can touch whom is known from the start.

use crate::canopy::{self, Near, Sky};
use crate::cells::Cells;
use crate::cut::bound;
use crate::engine::{Engine, EngineError};
use crate::params::Params;
use crate::rules::{Gathered, facing, finish, interact};
use crate::shape::OUTFLOW;

/// How much further than its reach a pair is listed: room for the little a still cell still
/// shifts (its flat faces settle).
const MARGIN: f32 = 1.5;

pub struct Still {
    p: Params,
    cur: Cells,
    next: Cells,
    /// Neighbours of cell `i`: `near[starts[i]..starts[i + 1]]`, in index order.
    starts: Vec<usize>,
    near: Vec<usize>,
}

impl Still {
    /// CONTRACT: `p` holds the plant still (no growth, no force, no division); otherwise the list
    /// of neighbours goes stale and the steps no longer follow the judge.
    pub fn new(p: &Params, cells: &Cells) -> Self {
        let n = cells.count;
        let (mut starts, mut near) = (vec![0], Vec::new());
        for i in 0..n {
            let (a, si) = (cells.pr[i], &cells.shape[i]);
            for j in (0..n).filter(|&j| j != i) {
                let b = cells.pr[j];
                let d2: f32 = (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum();
                // Within reach, or near enough to stand in the way of the light (`canopy::Near`).
                let far = (MARGIN * p.reach * (bound(si) + bound(&cells.shape[j])))
                    .max(canopy::near(p) + bound(&cells.shape[j]));
                if d2 < far * far {
                    near.push(j);
                }
            }
            starts.push(near.len());
        }
        Self {
            p: *p,
            cur: cells.clone(),
            next: cells.clone(),
            starts,
            near,
        }
    }

    /// What cell `i` gathers from its listed neighbours, as the next step would (for probes that
    /// read a plant's flows without stepping it).
    pub fn gathered(&self, i: usize) -> Gathered {
        let faced = |k: usize| {
            let mut c = self.cur.get(k);
            c.shape[OUTFLOW] = self.faced(k);
            c
        };
        let me = faced(i);
        let mut g = Gathered::default();
        for &j in &self.near[self.starts[i]..self.starts[i + 1]] {
            interact(&me, &faced(j), &self.p, &mut g);
        }
        g
    }

    /// How squarely the pumps of cell `i` face its listed neighbours (`rules::facing`).
    fn faced(&self, i: usize) -> f32 {
        let me = self.cur.get(i);
        self.near[self.starts[i]..self.starts[i + 1]]
            .iter()
            .map(|&j| facing(&me, &self.cur.get(j), &self.p))
            .sum()
    }
}

impl Engine for Still {
    fn step(&mut self) {
        let n = self.cur.count;
        let sky = Sky::new(&self.cur, &self.p);
        // The facing of this step first, as the judge does (`facing` never reads it, so it can be
        // written in place).
        for i in 0..n {
            self.cur.shape[i][OUTFLOW] = self.faced(i);
        }
        for i in 0..n {
            let me = self.cur.get(i);
            let mut g = Gathered::default();
            let mut near = Near::new(sky.lattice(), &me.pr);
            for &j in &self.near[self.starts[i]..self.starts[i + 1]] {
                let other = self.cur.get(j);
                interact(&me, &other, &self.p, &mut g);
                near.add(sky.lattice(), &me, &other);
            }
            (g.crossed, g.far) = (near.crossed, sky.far(&near));
            self.next.set(i, finish(&me, &g, &self.p));
        }
        self.next.count = n;
        std::mem::swap(&mut self.cur, &mut self.next);
    }

    /// A plant held still does not divide.
    fn divide(&mut self) {}

    fn snapshot(&mut self) -> Result<Cells, EngineError> {
        Ok(self.cur.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reference;
    use crate::bench::still_plant;
    use crate::cells::{SUGAR, VEIN};
    use crate::checks::{lattice, run};

    #[test]
    fn a_still_plant_steps_as_on_the_judge_bit_for_bit() -> Result<(), EngineError> {
        // A grown tissue, cut faces and uneven hormones included, then held still with the
        // vessels on.
        let grow = Params::default();
        let mut judge = Reference::new(&grow, &lattice(60, 256, &grow));
        run(&mut judge, 300, Some(grow.divide_every));
        let mut tissue = judge.snapshot()?;
        for i in 0..tissue.count {
            tissue.sap[i][SUGAR] = 0.1 * (i % 7) as f32;
            tissue.sap[i][VEIN] = 0.2 * (i % 3) as f32;
        }
        let p = still_plant(Params {
            vein_rate: 0.05,
            vein_half: 0.01,
            vein_pumps: 2.0,
            vein_takes: 1.0,
            sugar_spread: 0.01,
            sugar_flow: 0.1,
            ..grow
        });
        let mut want = Reference::new(&p, &tissue);
        let mut got = Still::new(&p, &tissue);
        run(&mut want, 200, None);
        run(&mut got, 200, None);
        assert_eq!(want.snapshot()?, got.snapshot()?);
        Ok(())
    }
}
