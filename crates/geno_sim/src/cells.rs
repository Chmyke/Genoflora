//! Cell storage, as a struct of arrays (the layout the GPU engine uses too).

/// Index of auxin in a cell's hormones.
pub const AUXIN: usize = 0;
/// Index of cytokinin in a cell's hormones.
pub const CYTOKININ: usize = 1;
/// Index of the restraint signal in a cell's hormones.
pub const RESTRAINT: usize = 2;
/// Index of the relay in a cell's hormones.
pub const RELAY: usize = 3;
/// Index of sugar in a cell's sap: an amount, the seed reserve the cell body still holds until
/// anything else makes or moves sugar.
pub const SUGAR: usize = 0;
/// Index of the vessel identity in a cell's sap: how far the cell has become part of a vessel,
/// from 0 to 1 (`vessels::becomes`).
pub const VEIN: usize = 1;

use crate::shape::{Shape, sphere};

/// The root end of the seed: straight down, turned by `seed_tilt` toward a direction that lies
/// flat (across gravity). Gives that direction and the flat one (both unit length).
pub fn root_end(p: &crate::Params) -> ([f32; 3], [f32; 3]) {
    let down = p.gravity;
    let flat = if down[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let along: f32 = (0..3).map(|k| flat[k] * down[k]).sum();
    let flat = [0, 1, 2].map(|k| flat[k] - along * down[k]);
    let len = flat.iter().map(|v| v * v).sum::<f32>().sqrt();
    let (sin, cos) = p.seed_tilt.to_radians().sin_cos();
    // WHY this order: the round seed keeps the same bits as before the embryo existed.
    let g = [0, 1, 2].map(|k| cos * down[k] + sin * flat[k] / len);
    (g, flat.map(|v| v / len))
}

/// One cell, as the rules see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    /// Position xyz + radius `r` of the sphere of the same volume.
    pub pr: [f32; 4],
    /// Ellipsoid and growth direction, see `shape`.
    pub shape: Shape,
    /// Hormone amounts (auxin, cytokinin, restraint signal, relay).
    pub h: [f32; 4],
    /// Polarity of the auxin pumps (PIN): xyz is the side of the cell where they sit, its length
    /// (at most 1) how strongly they gather there. The fourth slot is not about the pumps: it
    /// keeps the light the cell received at its last step, for display only (no rule reads it).
    pub pin: [f32; 4],
    /// How young the cell is, from 1 (it can divide) to 0 (mature: it only grows).
    pub youth: f32,
    /// How far the cell has become skin, from 0 to 1: an identity it takes on where it lies on the
    /// outside, keeps for a while and hands to its daughters (`rules::finish`).
    pub skin: f32,
    /// The stress the cell feels in its walls, direction by direction, laid out as
    /// `rules::Gathered::press`: what its neighbours do to it, taken in slowly and shared with
    /// them (`rules::finish`).
    pub felt: [f32; 6],
    /// How far the cell has switched on the genes of a new organ, from 0 to 1: a skin cell does
    /// where its auxin peaks, and its daughters keep them on for a while (`rules::finish`).
    pub bud: f32,
    /// What the cell holds for the transport system: sugar (`SUGAR`, an amount), how far it is
    /// a vessel (`VEIN`), then two slots left for the raw sap (zero until a rule writes them).
    pub sap: [f32; 4],
    /// How far the cell is meristematic, from 0 to 1: an identity, apart from how active
    /// (`youth`) it is, that it keeps and hands to its daughters (`fate::identity`). Read only
    /// when `Params::identity_rate` is above zero.
    pub meristem: f32,
    /// The cell's own root-to-shoot axis: xyz points to its root end (its lower, basal side),
    /// its length (at most 1) how firmly the cell holds it. A memory apart from where its pumps
    /// sit: it comes from the embryo, the daughters of a cell inherit it, and it follows only
    /// slowly where the pumps keep sitting (`rules::polarise`). Read only when `Params::pin_axis`
    /// is above zero.
    pub axis: [f32; 3],
    /// Amount of the repressor the skin makes (`Params::skin_represses`), which keeps the relay
    /// out of the layers under the skin. Zero while that rule is off.
    pub repressor: f32,
    /// Stiffness of the wall (`Params::wall_hardens`): 0 soft, 1 rigid. Zero while that rule is
    /// off.
    pub wall: f32,
    /// How far the cell moved at its last step (`Params::slide_drag`): zero while that rule is
    /// off, and at the start.
    pub moved: [f32; 3],
    /// How far the cell holds the genes of a lateral organ that keep the meristem's identity off
    /// for good (AS1 and AS2 against KNOX, `Params::organ_silences`), from 0 to 1. The embryo lays
    /// it in its cotyledons; daughters inherit it.
    pub organ: f32,
    /// Which pole of the plant the cell belongs to, from 0 (the root's) to 1 (the shoot's): the
    /// embryo sets its two poles apart from its first divisions, with genes that exclude each
    /// other (HD-ZIP III and STM toward the shoot, PLETHORA toward the root: Aida et al. 2004,
    /// Smith and Long 2010), and the daughters keep it. The embryo lays it; read by
    /// `fate::memory`.
    pub shoot: f32,
    /// Which part of the embryo the cell comes from (`embryo::ROOT` and the others; 0: none, the
    /// round seed). A lineage tag handed to both daughters, read by no rule: only measures and
    /// views read it, to tell a hypocotyl from a cotyledon once the plant has grown.
    pub origin: u32,
}

/// A cell's index is its stable identifier (cells never die yet). Vectors are `capacity` long;
/// only the first `count` entries are alive.
#[derive(Clone, Debug, PartialEq)]
pub struct Cells {
    pub count: usize,
    pub pr: Vec<[f32; 4]>,
    pub shape: Vec<Shape>,
    pub h: Vec<[f32; 4]>,
    pub pin: Vec<[f32; 4]>,
    pub youth: Vec<f32>,
    pub skin: Vec<f32>,
    pub felt: Vec<[f32; 6]>,
    pub bud: Vec<f32>,
    pub sap: Vec<[f32; 4]>,
    pub meristem: Vec<f32>,
    pub axis: Vec<[f32; 3]>,
    pub repressor: Vec<f32>,
    pub wall: Vec<f32>,
    pub moved: Vec<[f32; 3]>,
    pub organ: Vec<f32>,
    pub shoot: Vec<f32>,
    pub origin: Vec<u32>,
}

impl Cells {
    /// Room for `capacity` cells, none alive.
    pub fn empty(capacity: usize) -> Self {
        Self {
            count: 0,
            pr: vec![[0.0; 4]; capacity],
            shape: vec![sphere(1.0, [1.0, 0.0, 0.0]); capacity],
            h: vec![[0.0; 4]; capacity],
            pin: vec![[0.0; 4]; capacity],
            youth: vec![1.0; capacity],
            skin: vec![0.0; capacity],
            felt: vec![[0.0; 6]; capacity],
            bud: vec![0.0; capacity],
            sap: vec![[0.0; 4]; capacity],
            meristem: vec![1.0; capacity],
            axis: vec![[0.0; 3]; capacity],
            repressor: vec![0.0; capacity],
            wall: vec![0.0; capacity],
            moved: vec![[0.0; 3]; capacity],
            organ: vec![0.0; capacity],
            shoot: vec![0.0; capacity],
            origin: vec![0; capacity],
        }
    }

    /// A single round cell of radius `p.r_div` at the origin: the starting point of a plant.
    /// Its growth direction is drawn from the run's seed, so it is aligned with nothing in
    /// particular, and it is young. It holds the reserve of the genome (`seed_reserve`). Its auxin
    /// pumps point toward its root end as much as `seed_polarity` says (an embryo comes polarised
    /// from the mother plant), and its own axis points there whatever its pumps do; the seed lies
    /// root end down, or tilted by `seed_tilt`.
    pub fn seed(p: &crate::Params, capacity: usize, hormone: f32) -> Self {
        let mut cells = Self::empty(capacity.max(1));
        cells.count = 1;
        let g = root_end(p).0;
        // Its growth direction: drawn from the seed of the run, or its own root-to-shoot axis as
        // far as the embryo comes with its cells already lengthened along it.
        let drawn = crate::hash::axis(p.seed, 0, u32::MAX);
        let a = [0, 1, 2].map(|k| (1.0 - p.seed_axis) * drawn[k] + p.seed_axis * g[k]);
        let len = a.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-12);
        let shape = sphere(p.r_div, a.map(|v| v / len));
        let mut sap = [0.0; 4];
        sap[SUGAR] = p.seed_reserve * p.r_div * p.r_div * p.r_div;
        cells.set(
            0,
            Cell {
                pr: [0.0, 0.0, 0.0, p.r_div],
                shape,
                h: [hormone, 0.0, 0.0, 0.0],
                pin: [
                    p.seed_polarity * g[0],
                    p.seed_polarity * g[1],
                    p.seed_polarity * g[2],
                    0.0,
                ],
                youth: 1.0,
                skin: 0.0,
                felt: [0.0; 6],
                bud: 0.0,
                sap,
                meristem: 1.0,
                axis: g,
                repressor: 0.0,
                wall: 0.0,
                moved: [0.0; 3],
                organ: 0.0,
                shoot: 0.0,
                origin: 0,
            },
        );
        cells
    }

    /// The state a plant starts from: the organised embryo when the genome has one
    /// (`Params::embryo` above 0, `embryo::lay`), the round seed otherwise.
    pub fn start(p: &crate::Params, capacity: usize, hormone: f32) -> Result<Self, String> {
        if p.embryo > 0.0 {
            crate::embryo::lay(p, capacity, hormone)
        } else {
            Ok(Self::seed(p, capacity, hormone))
        }
    }

    /// Puts `relay` in the shoot tip the seed starts with: the round seed's one cell, or the cells
    /// of the embryo's shoot tip (`embryo::SHOOT_TIP`). An embryo already carries its tip.
    pub fn seed_relay(&mut self, relay: f32) {
        for i in 0..self.count {
            if self.count == 1 || self.origin[i] == crate::embryo::SHOOT_TIP {
                self.h[i][RELAY] = relay;
            }
        }
    }

    pub fn capacity(&self) -> usize {
        self.pr.len()
    }

    pub fn get(&self, i: usize) -> Cell {
        Cell {
            pr: self.pr[i],
            shape: self.shape[i],
            h: self.h[i],
            pin: self.pin[i],
            youth: self.youth[i],
            skin: self.skin[i],
            felt: self.felt[i],
            bud: self.bud[i],
            sap: self.sap[i],
            meristem: self.meristem[i],
            axis: self.axis[i],
            repressor: self.repressor[i],
            wall: self.wall[i],
            moved: self.moved[i],
            organ: self.organ[i],
            shoot: self.shoot[i],
            origin: self.origin[i],
        }
    }

    pub fn set(&mut self, i: usize, cell: Cell) {
        self.pr[i] = cell.pr;
        self.shape[i] = cell.shape;
        self.h[i] = cell.h;
        self.pin[i] = cell.pin;
        self.youth[i] = cell.youth;
        self.skin[i] = cell.skin;
        self.felt[i] = cell.felt;
        self.bud[i] = cell.bud;
        self.sap[i] = cell.sap;
        self.meristem[i] = cell.meristem;
        self.axis[i] = cell.axis;
        self.repressor[i] = cell.repressor;
        self.wall[i] = cell.wall;
        self.moved[i] = cell.moved;
        self.organ[i] = cell.organ;
        self.shoot[i] = cell.shoot;
        self.origin[i] = cell.origin;
    }

    /// The living cells: positions with radius.
    pub fn alive(&self) -> &[[f32; 4]] {
        &self.pr[..self.count]
    }

    /// Shapes of the living cells.
    pub fn shapes(&self) -> &[Shape] {
        &self.shape[..self.count]
    }

    /// Hormone amounts of the living cells.
    pub fn hormone(&self) -> &[[f32; 4]] {
        &self.h[..self.count]
    }

    /// Youth of the living cells.
    pub fn youths(&self) -> &[f32] {
        &self.youth[..self.count]
    }

    /// Pump polarities of the living cells.
    pub fn polarity(&self) -> &[[f32; 4]] {
        &self.pin[..self.count]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seed_comes_with_its_pumps_toward_its_root_end() {
        let p = crate::Params {
            seed_polarity: 0.8,
            seed_axis: 0.0,
            ..crate::Params::default()
        };
        let seed = Cells::seed(&p, 4, 0.0);
        assert_eq!(seed.pin[0], [0.0, -0.8, 0.0, 0.0]);
        let flat = crate::Params {
            seed_polarity: 0.0,
            ..p
        };
        assert_eq!(Cells::seed(&flat, 4, 0.0).pin[0], [0.0; 4]);
        // An embryo whose cells already lengthen along its axis: the growth direction of the seed
        // is its root end, not a direction drawn at random.
        let files = crate::Params { seed_axis: 1.0, ..p };
        let d = crate::shape::dir(&Cells::seed(&files, 4, 0.0).shape[0]);
        assert!(
            d[0].abs() < 1e-6 && (d[1] + 1.0).abs() < 1e-6 && d[2].abs() < 1e-6,
            "{d:?}"
        );
        assert_ne!(crate::shape::dir(&seed.shape[0]), d);
        // A seed lying on its side: its root end points across gravity, as polarised as before.
        let lying = crate::Params { seed_tilt: 90.0, ..p };
        let q = Cells::seed(&lying, 4, 0.0).pin[0];
        assert!(
            (q[0] - 0.8).abs() < 1e-6 && q[1].abs() < 1e-6 && q[2] == 0.0,
            "{q:?}"
        );
    }
}
