//! The plant: its tissue, its sugar, and one step of its life.

use crate::tissue::Tissue;
use crate::{Genome, embryo, fate, light, mechanics, signals};
use rayon::prelude::*;

/// Steps between two looks at the sky.
const LOOK: u32 = 4;
/// Steps between two sortings of the cells in memory.
pub(crate) const SORT: u32 = 50;
/// Most cells a program lets a plant grow to, ten times a plant of today.
const MOST_CELLS: usize = 1_000_000;

pub struct Plant {
    pub genome: Genome,
    pub tissue: Tissue,
    pub step: u32,
    /// Sugar the whole plant shares: sap evens it out much faster than tissue grows.
    pub sugar: f32,
    /// Rounds of search the last step took to bring the tissue to rest.
    pub rounds: usize,
    /// Share of the way to rest that the tissue went in the last step.
    pub share: f32,
}

impl Plant {
    pub fn seed(genome: Genome) -> Self {
        Self::of(genome, embryo::embryo(&genome))
    }

    /// A shoot tip alone, in the light from the start: shows how leaves form in a few seconds.
    pub fn tip(genome: Genome) -> Self {
        Self::of(genome, embryo::tip(&genome))
    }

    fn of(genome: Genome, mut tissue: Tissue) -> Self {
        for i in 0..tissue.len() {
            tissue.cells[i].shape = tissue.moment(i);
        }
        Self {
            genome,
            tissue,
            step: 0,
            sugar: genome.reserve,
            rounds: 0,
            share: 1.0,
        }
    }

    /// More cells than this computer should hold: the programs stop there. No rule reads it. Genes
    /// typed by hand can lift every brake, and memory follows the number of cells.
    pub fn is_too_big(&self) -> bool {
        self.tissue.len() > MOST_CELLS
    }

    /// Share of its growth the sugar left allows.
    pub fn fed(&self) -> f32 {
        let s = (self.sugar / self.genome.reserve.max(1.0)).max(0.0);
        s / (s + self.genome.sugar_half)
    }

    pub fn step(&mut self) {
        let g = &self.genome;
        if self.step.is_multiple_of(SORT) {
            self.tissue.sort();
        }
        if self.step.is_multiple_of(LOOK) {
            light::shine(&mut self.tissue, g);
        }
        signals::exchange(&mut self.tissue, g);
        let fed = self.fed();
        let gained = fate::live_all(&mut self.tissue, g, fed, self.step);
        (self.rounds, self.share) = mechanics::settle(&mut self.tissue, g);
        let made: f64 = self
            .tissue
            .cells
            .par_chunks(mechanics::CHUNK)
            .map(|cells| {
                cells
                    .iter()
                    .filter(|c| c.skin && c.shoot)
                    // A skin cell is a slab one length thick: it spreads as much face as it has volume.
                    .map(|c| (c.light * c.volume.max(0.0)) as f64)
                    .sum::<f64>()
            })
            .collect::<Vec<_>>()
            .iter()
            .sum();
        self.sugar +=
            made as f32 * g.sugar_made - gained * g.sugar_cost - self.tissue.len() as f32 * g.sugar_upkeep;
        self.sugar = self.sugar.max(0.0);
        self.step += 1;
    }
}
