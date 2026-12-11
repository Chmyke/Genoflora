//! The judge: single thread, every pair tested (O(N^2)), sums in index order. Slow and obvious.

use crate::bonds::{Bonds, Glue};
use crate::canopy::{Near, Sky};
use crate::cells::Cells;
use crate::cells::SUGAR;
use crate::engine::{Engine, EngineError};
use crate::params::Params;
use crate::rules::{Gathered, divide, finish, interact, sap_moves};
use crate::vessels;

pub struct Reference {
    p: Params,
    cur: Cells,
    next: Cells,
    epoch: u32,
    /// Prototype: the walls between cells, when cells keep their neighbours (see `bonds`).
    glue: Option<Bonds>,
    /// Flat faces that still cut a dividing cell and that its daughters dropped for want of a
    /// slot (a cell holds two): the cut shapes are only honest while this stays small
    /// (`checks::tests::few_flat_faces_are_dropped`).
    pub faces_dropped: usize,
}

impl Reference {
    pub fn new(p: &Params, cells: &Cells) -> Self {
        Self {
            p: *p,
            cur: cells.clone(),
            next: cells.clone(),
            epoch: 0,
            glue: None,
            faces_dropped: 0,
        }
    }

    /// Prototype: the same judge, but its cells keep their neighbours. Cells bonded by a division
    /// are held by a wall (see `bonds`); cells that merely touch no longer stick.
    pub fn glued(p: &Params, cells: &Cells, glue: Glue) -> Self {
        Self {
            p: Params { mob_adh: 0.0, ..*p },
            glue: Some(Bonds::new(cells.capacity(), glue)),
            ..Self::new(p, cells)
        }
    }

    /// The bonds, when the cells keep their neighbours.
    pub fn bonds(&self) -> Option<&Bonds> {
        self.glue.as_ref()
    }
}

impl Engine for Reference {
    fn step(&mut self) {
        let n = self.cur.count;
        // The sap first moves along the vessels, round after round (`vessels::rounds`).
        for _ in 0..vessels::rounds(&self.p) {
            let moved: Vec<f32> = (0..n)
                .map(|i| {
                    let me = self.cur.get(i);
                    (0..n)
                        .filter(|&j| j != i)
                        .map(|j| sap_moves(&me, &self.cur.get(j), &self.p))
                        .sum()
                })
                .collect();
            for (sap, m) in self.cur.sap.iter_mut().zip(moved) {
                sap[SUGAR] += m;
            }
        }
        let sky = Sky::new(&self.cur, &self.p);
        for i in 0..n {
            let me = self.cur.get(i);
            let mut g = Gathered::default();
            let mut near = Near::new(sky.lattice(), &me.pr);
            for j in 0..n {
                if j != i {
                    let other = self.cur.get(j);
                    interact(&me, &other, &self.p, &mut g);
                    near.add(sky.lattice(), &me, &other);
                }
            }
            (g.crossed, g.far) = (near.crossed, sky.far(&near));
            if let Some(bonds) = &self.glue {
                for (sum, part) in g.disp.iter_mut().zip(bonds.pull(&self.cur, i)) {
                    *sum += part;
                }
            }
            self.next.set(i, finish(&me, &g, &self.p));
        }
        self.next.count = n;
        if let Some(bonds) = &mut self.glue {
            bonds.creep(&self.cur);
        }
        std::mem::swap(&mut self.cur, &mut self.next);
    }

    fn divide(&mut self) {
        if let Some(bonds) = &mut self.glue {
            let before = self.cur.clone();
            self.faces_dropped += divide(&mut self.cur, &self.p, self.epoch);
            bonds.inherit(&before, &self.cur);
        } else {
            self.faces_dropped += divide(&mut self.cur, &self.p, self.epoch);
        }
        self.epoch += 1;
    }

    fn snapshot(&mut self) -> Result<Cells, EngineError> {
        Ok(self.cur.clone())
    }
}
