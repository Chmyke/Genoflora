//! ROLE:       the light the sky gives a cell through the whole plant: the environment, never what
//!             a cell does.
//! SCOPE:      pure; the GPU (`shaders/sky.wgsl`, `shaders/step.wgsl`) computes the same light the
//!             same way.
//! INVARIANTS: the far tissue is summed in integers, so it is the same on the judge and on the GPU
//!             whatever the order cells are added in. Nothing jumps when a cell moves: the near
//!             tissue is measured exactly, and the far one is spread over the eight nearest voxels
//!             and read back the same way.
//!
//! The sky is overcast: as bright in every direction it is sampled in, the zenith and eight
//! directions around it, one lattice step sideways per step up (45 and 35 degrees from the
//! zenith). Light coming from one direction is dimmed by the tissue it crosses on its way down
//! (Beer-Lambert): a cell lying under a leaf, deep in a crown or under the skin gets less of it; a
//! cell on the flank of a stem still gets the light from the side.
//!
//! One law, measured at two ranges. The neighbours that touch a cell (`near`) are measured exactly: the length of each ray inside their
//! ellipsoid, less what lies beyond their flat faces. That is what tells the skin from the cell
//! under it. Every other cell is counted in voxels one dividing diameter wide, along lines of
//! voxels that run toward the sky, from two voxels above the cell on: a voxel spreads a cell over
//! its neighbours, so tissue lying level with the cell would otherwise be counted above it. The
//! near neighbours are taken back out of those lines, so that each cell is counted once, either
//! way; a neighbour fades from one count into the other over its own reach, so that nothing jumps
//! when it moves. A cell does not shade itself: what it holds back of the light is what it
//! receives.

use crate::cells::{Cell, Cells};
use crate::cut;
use crate::params::Params;
use crate::shape::CENTRE;

/// Tissue density units per volume of a cube one dividing radius wide.
const UNITS: f32 = 256.0;
/// Volume of a sphere of radius one.
pub const FOUR_THIRDS_PI: f32 = 4.188_790_3;
/// Length of one lattice step along a sky direction, by how many of its sideways steps are not
/// zero (zenith, edge, corner).
pub const STEP_LENGTH: [f32; 3] = [1.0, std::f32::consts::SQRT_2, 1.732_050_8];
/// How many directions the sky is sampled in.
pub const DIRECTIONS: usize = 9;

/// Sideways steps `(dx, dz)` of sky direction `k`, per step up: the zenith is `k = 4`.
pub fn direction(k: usize) -> (i32, i32) {
    ((k % 3) as i32 - 1, (k / 3) as i32 - 1)
}

/// How far from a cell its neighbours are measured one by one: as far as the farthest cell that
/// touches it in a packed tissue of dividing cells (across the diagonal of a cube of them).
pub fn near(p: &Params) -> f32 {
    2.0 * STEP_LENGTH[2] * p.r_div
}

/// The voxels the far tissue is counted in: a cube of `g1` voxels per side, centred on the seed
/// and turned so that its second axis points up, against gravity; and the directions of the sky.
#[derive(Clone, Copy, Debug)]
pub struct Lattice {
    /// Voxels per side (even, so the seed sits on a voxel corner whatever the capacity).
    pub g1: u32,
    pub inv_width: f32,
    /// Across, up, across: unit vectors.
    pub frame: [[f32; 3]; 3],
    /// Unit vectors toward the sky, in the order of `direction`.
    pub rays: [[f32; 3]; DIRECTIONS],
    /// Tissue density units per unit of volume.
    pub units: f32,
    /// Optical depth per unit of length inside a cell.
    pub near_depth: f32,
    /// Optical depth per density unit summed along a sky direction, per unit of `STEP_LENGTH`.
    pub far_depth: f32,
    /// See `near`.
    pub near: f32,
    /// Where the wall of a cell lies, as a multiple of its ellipsoid: where it meets its
    /// neighbours (`Params::reach`). The ellipsoids of a tissue leave gaps between them; the walls
    /// do not, and the light does not pass between cells.
    pub wall: f32,
}

fn cross(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: &[f32], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|c| c / len)
}

impl Lattice {
    /// Covers the ball that `capacity` cells can form, like the neighbour grid of the GPU.
    pub fn new(capacity: usize, p: &Params) -> Self {
        let longest = p.r_div * p.max_half_length.max(1.0);
        let width = 2.0 * p.r_div;
        let radius = 1.6 * (capacity as f32).cbrt() * longest;
        let g1 = 2 * (radius / width).ceil() as u32 + 2;
        let g = p.gravity;
        let up = if dot(&g, &g) > 1e-12 {
            unit(g.map(|c| -c))
        } else {
            [0.0, 1.0, 0.0]
        };
        let aside = if up[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let across = unit(cross(&up, &aside));
        let other = cross(&across, &up);
        let rays = std::array::from_fn(|k| {
            let (dx, dz) = direction(k);
            let (dx, dz) = (dx as f32, dz as f32);
            unit([0, 1, 2].map(|a| dx * across[a] + up[a] + dz * other[a]))
        });
        let units = UNITS / (p.r_div * p.r_div * p.r_div);
        // `shade` is the optical depth of a dividing cell's diameter of solid tissue.
        let near_depth = p.shade / (2.0 * p.r_div);
        Self {
            g1,
            inv_width: 1.0 / width,
            frame: [across, up, other],
            rays,
            units,
            near_depth,
            far_depth: near_depth / (units * width * width),
            near: near(p),
            wall: p.reach,
        }
    }

    pub fn voxels(&self) -> usize {
        (self.g1 as usize).pow(3)
    }

    /// Where a point lies along each axis, in voxels from the corner of the lattice, voxel
    /// centres on whole numbers.
    fn coords(&self, at: &[f32]) -> [f32; 3] {
        let mid = (self.g1 / 2) as f32;
        self.frame.map(|axis| dot(at, &axis) * self.inv_width + mid - 0.5)
    }

    /// The eight voxels around a point (bit `a` of the slot set for the upper voxel along axis
    /// `a`) and how much of the point each takes.
    pub fn corners(&self, at: &[f32]) -> [([i32; 3], f32); 8] {
        let top = self.g1 as i32 - 1;
        let c = self.coords(at);
        let floor = c.map(f32::floor);
        std::array::from_fn(|k| {
            let pick = |a: usize| (k >> a) & 1 == 1;
            let v = [0, 1, 2].map(|a| (floor[a] as i32 + i32::from(pick(a))).clamp(0, top));
            let w = [0, 1, 2]
                .map(|a| {
                    let frac = c[a] - floor[a];
                    if pick(a) { frac } else { 1.0 - frac }
                })
                .iter()
                .product();
            (v, w)
        })
    }
}

/// Density units a cell of radius `r` leaves in a voxel that takes `weight` of it.
pub fn deposit(lattice: &Lattice, r: f32, weight: f32) -> u32 {
    (FOUR_THIRDS_PI * r * r * r * weight * lattice.units + 0.5).floor() as u32
}

/// Length of the ray from `at` along the unit `ray` that lies inside `other`, ahead of `at`: its
/// ellipsoid less what lies beyond its flat faces (mirrors `chord` in `shaders/step.wgsl`).
pub fn chord(at: &[f32], other: &Cell, ray: &[f32; 3], wall: f32) -> f32 {
    let s = &other.shape;
    let q = &other.pr;
    let rel = [at[0] - q[0], at[1] - q[1], at[2] - q[2]];
    let o = [rel[0] - s[CENTRE], rel[1] - s[CENTRE + 1], rel[2] - s[CENTRE + 2]];
    let nu = cut::times_n(s, ray);
    let a = dot(ray, &nu);
    let b = dot(&o, &nu);
    let cc = dot(&o, &cut::times_n(s, &o)) - wall * wall;
    let disc = b * b - a * cc;
    if disc <= 0.0 {
        return 0.0;
    }
    let root = disc.sqrt();
    let mut t1 = (-b - root) / a;
    let mut t2 = (-b + root) / a;
    for k in 0..2 {
        if let Some((n, w)) = cut::face(s, k) {
            let along = dot(ray, &n);
            let room = w - dot(&rel, &n);
            if along > 0.0 {
                t2 = t2.min(room / along);
            } else if along < 0.0 {
                t1 = t1.max(room / along);
            } else if room < 0.0 {
                return 0.0;
            }
        }
    }
    (t2 - t1.max(0.0)).max(0.0)
}

/// What a cell measures near it: how much of each ray runs inside its near neighbours, and the
/// tissue they leave in the lines its far count reads, to take back out of it.
#[derive(Clone, Copy, Debug)]
pub struct Near {
    pub crossed: [f32; DIRECTIONS],
    /// The eight voxels around the cell (`Lattice::corners`), where its far count is read.
    reads: [([i32; 3], f32); 8],
    /// Units the near neighbours leave in the far count read from each of those voxels, along
    /// each direction.
    hidden: [[f32; 8]; DIRECTIONS],
}

/// The lowest voxel above a read voxel that the far count includes, in steps up the line.
pub const FAR_FROM: i32 = 2;

impl Near {
    pub fn new(lattice: &Lattice, me: &[f32; 4]) -> Self {
        Self {
            crossed: [0.0; DIRECTIONS],
            reads: lattice.corners(me),
            hidden: [[0.0; 8]; DIRECTIONS],
        }
    }

    /// Measures `other` as far as it lies near `me`: fully within `near` of it, fading out over
    /// its radius beyond. Most cells lie too far and add nothing.
    pub fn add(&mut self, lattice: &Lattice, me: &Cell, other: &Cell) {
        let v = [0, 1, 2].map(|k| other.pr[k] - me.pr[k]);
        let d2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        let fade = other.pr[3];
        let far = lattice.near + fade;
        if d2 >= far * far {
            return;
        }
        let share = ((far - d2.sqrt()) / fade).min(1.0);
        // PERF: no point of the cell's wall lies further than this from its position.
        let span = lattice.wall * cut::bound(&other.shape);
        for (sum, ray) in self.crossed.iter_mut().zip(&lattice.rays) {
            let along = dot(&v, ray);
            if along > -span && d2 - along * along < span * span {
                *sum += share * chord(&me.pr, other, ray, lattice.wall);
            }
        }
        let corners = lattice.corners(&other.pr);
        // PERF: a cell whose voxels do not rise two above the cell's own adds nothing far.
        if corners[7].0[1] < self.reads[0].0[1] + FAR_FROM {
            return;
        }
        for (u, w) in corners {
            let units = share * deposit(lattice, other.pr[3], w) as f32;
            for (r, (v, _)) in self.reads.iter().enumerate() {
                if let Some(k) = on_line(v, &u) {
                    self.hidden[k][r] += units;
                }
            }
        }
    }
}

/// The direction along which voxel `u` lies on the line up from voxel `v`, at least `FAR_FROM`
/// steps above it.
fn on_line(v: &[i32; 3], u: &[i32; 3]) -> Option<usize> {
    let rise = u[1] - v[1];
    if rise < FAR_FROM {
        return None;
    }
    let (sx, sz) = (u[0] - v[0], u[2] - v[2]);
    let lies = sx % rise == 0 && sz % rise == 0 && (sx / rise).abs() <= 1 && (sz / rise).abs() <= 1;
    lies.then(|| ((sz / rise + 1) * 3 + sx / rise + 1) as usize)
}

/// The share of the light of an open sky that reaches a cell, from the length of each ray inside
/// its near neighbours (`crossed`) and the optical depth each meets further (`far`).
pub fn open(p: &Params, crossed: &[f32; DIRECTIONS], far: &[f32; DIRECTIONS]) -> f32 {
    let near_depth = p.shade / (2.0 * p.r_div);
    let mut sum = 0.0f32;
    for (near, far) in crossed.iter().zip(far) {
        sum += (-(near_depth * near + far)).exp();
    }
    sum / DIRECTIONS as f32
}

/// The far tissue the whole plant holds, where its cells are now.
pub struct Sky {
    lattice: Lattice,
    /// Lowest voxel of the box that holds the tissue, and its size.
    low: [i32; 3],
    size: [i32; 3],
    density: Vec<u32>,
    /// For each direction, then each voxel of the box: the tissue in the voxels at least
    /// `FAR_FROM` steps above it along the direction (mirrors `sky_sweep` in `shaders/sky.wgsl`).
    tissue: Vec<u32>,
}

impl Sky {
    pub fn new(c: &Cells, p: &Params) -> Self {
        let lattice = Lattice::new(c.capacity(), p);
        let top = lattice.g1 as i32 - 1;
        let (mut low, mut high) = ([top; 3], [0; 3]);
        for q in c.alive() {
            let corners = lattice.corners(q);
            for a in 0..3 {
                low[a] = low[a].min(corners[0].0[a]);
                high[a] = high[a].max(corners[7].0[a]);
            }
        }
        let size = [0, 1, 2].map(|a| (high[a] - low[a] + 1).max(0));
        let cells = size.iter().map(|&s| s as usize).product::<usize>();
        let mut sky = Self {
            lattice,
            low,
            size,
            density: vec![0; cells],
            tissue: vec![0; cells * DIRECTIONS],
        };
        for q in c.alive() {
            for (v, w) in lattice.corners(q) {
                if let Some(at) = sky.slot(v) {
                    sky.density[at] += deposit(&lattice, q[3], w);
                }
            }
        }
        for k in 0..DIRECTIONS {
            sky.sum_down(k);
        }
        sky
    }

    pub fn lattice(&self) -> &Lattice {
        &self.lattice
    }

    /// Where voxel `v` sits in the box, if it does.
    fn slot(&self, v: [i32; 3]) -> Option<usize> {
        let r = [0, 1, 2].map(|a| v[a] - self.low[a]);
        let inside = (0..3).all(|a| r[a] >= 0 && r[a] < self.size[a]);
        inside.then(|| (r[0] + self.size[0] * (r[1] + self.size[1] * r[2])) as usize)
    }

    /// Fills `tissue` for direction `k`, from the top of the box down: the tissue above a voxel
    /// is the tissue above the next voxel up the line, plus what that voxel holds; the far count
    /// of a voxel is the tissue above the next one.
    fn sum_down(&mut self, k: usize) {
        let (dx, dz) = direction(k);
        let cells = self.density.len();
        let mut above = vec![0u32; cells];
        let s = self.size;
        let flat = |r: [i32; 3]| (r[0] + s[0] * (r[1] + s[1] * r[2])) as usize;
        for y in (0..s[1]).rev() {
            for z in 0..s[2] {
                for x in 0..s[0] {
                    let at = flat([x, y, z]);
                    let up = [x + dx, y + 1, z + dz];
                    let inside = (0..3).all(|a| up[a] >= 0 && up[a] < s[a]);
                    (above[at], self.tissue[k * cells + at]) = if inside {
                        let n = flat(up);
                        (above[n] + self.density[n], above[n])
                    } else {
                        (0, 0)
                    };
                }
            }
        }
    }

    /// The tissue in the voxels at least `FAR_FROM` steps above voxel `v` along direction `k`.
    /// Outside the box there is no tissue, but a line from there may still enter it.
    fn beyond(&self, k: usize, v: [i32; 3]) -> u32 {
        if let Some(at) = self.slot(v) {
            return self.tissue[k * self.density.len() + at];
        }
        let (dx, dz) = direction(k);
        let g = self.lattice.g1 as i32;
        let mut sum = 0u32;
        let mut u = [v[0] + FAR_FROM * dx, v[1] + FAR_FROM, v[2] + FAR_FROM * dz];
        while (0..3).all(|a| u[a] >= 0 && u[a] < g) {
            sum += self.slot(u).map_or(0, |at| self.density[at]);
            u = [u[0] + dx, u[1] + 1, u[2] + dz];
        }
        sum
    }

    /// The optical depth each ray from a cell meets in the tissue it did not measure near it.
    pub fn far(&self, near: &Near) -> [f32; DIRECTIONS] {
        std::array::from_fn(|k| {
            let (dx, dz) = direction(k);
            let mut sum = 0.0f32;
            for (r, &(v, w)) in near.reads.iter().enumerate() {
                sum += w * (self.beyond(k, v) as f32 - near.hidden[k][r]);
            }
            self.lattice.far_depth * STEP_LENGTH[(dx.abs() + dz.abs()) as usize] * sum
        })
    }

    /// The share of the light of an open sky that reaches the cell `me`, which `near` measured.
    pub fn open(&self, p: &Params, near: &Near) -> f32 {
        open(p, &near.crossed, &self.far(near))
    }
}

/// The share of the light of an open sky that reaches each cell, every other cell measured near
/// it (all pairs, like the judge).
pub fn open_sky(c: &Cells, p: &Params) -> Vec<f32> {
    let sky = Sky::new(c, p);
    let l = sky.lattice();
    (0..c.count)
        .map(|i| {
            let me = c.get(i);
            let mut near = Near::new(l, &me.pr);
            for j in (0..c.count).filter(|&j| j != i) {
                near.add(l, &me, &c.get(j));
            }
            sky.open(p, &near)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::sphere;

    fn p() -> Params {
        Params::default()
    }

    fn cells_at(points: &[[f32; 3]], p: &Params) -> Cells {
        let mut c = Cells::empty(1024);
        for (i, q) in points.iter().enumerate() {
            c.pr[i] = [q[0], q[1], q[2], p.r_div];
            c.shape[i] = sphere(p.r_div, [0.0, 1.0, 0.0]);
        }
        c.count = points.len();
        c
    }

    /// The light of the open sky on one more cell set at `at`.
    fn open_at(c: &Cells, p: &Params, at: [f32; 3]) -> f32 {
        let mut with = c.clone();
        let n = c.count;
        with.pr[n] = [at[0], at[1], at[2], p.r_div];
        with.shape[n] = sphere(p.r_div, [0.0, 1.0, 0.0]);
        with.count = n + 1;
        open_sky(&with, p)[n]
    }

    #[test]
    fn the_lattice_stands_against_gravity_and_its_corners_share_a_point_whole() {
        let p = p();
        let l = Lattice::new(1024, &p);
        assert_eq!(l.frame, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
        assert_eq!(l.rays[4], [0.0, 1.0, 0.0]);
        assert_eq!(l.g1 % 2, 0);
        let total: f32 = l.corners(&[0.3, -1.7, 2.2]).iter().map(|c| c.1).sum();
        assert!((total - 1.0).abs() < 1e-6, "{total}");
        let tilted = Lattice::new(
            1024,
            &Params {
                gravity: [0.6, 0.0, 0.8],
                ..p
            },
        );
        assert!((dot(&tilted.rays[4], &[-0.6, 0.0, -0.8]) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_ray_crosses_a_ball_through_its_middle_along_its_diameter() {
        let p = p();
        let ball = cells_at(&[[0.0, 3.0, 0.0]], &p).get(0);
        let up = [0.0, 1.0, 0.0];
        assert!((chord(&[0.0, 0.0, 0.0], &ball, &up, 1.0) - 2.0).abs() < 1e-5);
        // Nothing behind the start counts.
        assert!((chord(&[0.0, 3.0, 0.0], &ball, &up, 1.0) - 1.0).abs() < 1e-5);
        assert_eq!(chord(&[0.0, 5.0, 0.0], &ball, &up, 1.0), 0.0);
        assert_eq!(chord(&[2.0, 0.0, 0.0], &ball, &up, 1.0), 0.0);
    }

    #[test]
    fn a_lone_cell_is_in_full_light() {
        let p = p();
        let c = cells_at(&[[0.0, 5.0, 0.0]], &p);
        assert_eq!(open_sky(&c, &p), [1.0]);
    }

    #[test]
    fn each_cell_is_counted_once_near_or_far() {
        // A cell straight above, moved up from inside the near range to well beyond it: the light
        // below it changes smoothly and never counts it twice.
        let p = Params { shade: 0.5, ..p() };
        let light = |h: f32| open_at(&cells_at(&[[0.0, h, 0.0]], &p), &p, [0.0, 0.0, 0.0]);
        let mut last = light(2.0);
        let mut worst = 0.0f32;
        for k in 1..=200 {
            let now = light(2.0 + k as f32 * 0.03);
            worst = worst.max((now - last).abs());
            last = now;
        }
        assert!(worst < 0.02, "largest change over a small move: {worst}");
        // Far above, it is spread over the voxels: the zenith ray meets it, but thinner than
        // through its middle.
        let zenith_only = 1.0 - (1.0 - (-p.shade).exp()) / DIRECTIONS as f32;
        let far = light(12.0);
        assert!(far < 1.0 && far > zenith_only, "{far} against {zenith_only}");
    }

    #[test]
    fn the_skin_is_lit_and_the_cell_under_it_is_not() {
        let p = p();
        // A sheet of cells two layers thick: one cell of the top layer, one of the bottom.
        let mut points = Vec::new();
        for y in 0..2 {
            for x in -6..=6 {
                for z in -6..=6 {
                    points.push([x as f32 * 1.9, 10.0 + y as f32 * 1.9, z as f32 * 1.9]);
                }
            }
        }
        let c = cells_at(&points, &p);
        let light = open_sky(&c, &p);
        let middle = |y: f32| points.iter().position(|q| *q == [0.0, y, 0.0]).unwrap_or(0);
        let (skin, under) = (light[middle(11.9)], light[middle(10.0)]);
        assert!(skin > 0.9, "skin {skin}");
        assert!(under < 0.3, "under {under}, skin {skin}");
    }

    #[test]
    fn a_cell_lying_under_others_gets_less_light_than_one_beside_them() {
        let p = p();
        let mut points = Vec::new();
        for i in -3..=3 {
            for j in -3..=3 {
                points.push([i as f32 * 1.9, 12.0, j as f32 * 1.9]);
            }
        }
        let c = cells_at(&points, &p);
        let under = open_at(&c, &p, [0.0, 4.0, 0.0]);
        let beside = open_at(&c, &p, [40.0, 4.0, 0.0]);
        let above = open_at(&c, &p, [0.0, 20.0, 0.0]);
        assert!(under < 0.7, "under {under}");
        assert!((beside - 1.0).abs() < 1e-6, "beside {beside}");
        assert!((above - 1.0).abs() < 1e-6, "above {above}");
    }

    #[test]
    fn the_flank_of_a_stem_gets_light_from_the_side_and_its_core_does_not() {
        let p = p();
        // A stem three cells across and twenty high: the light halfway up, in its core and on
        // the middle of one flank.
        let mut points = Vec::new();
        for y in 0..20 {
            for x in -1..=1 {
                for z in -1..=1 {
                    points.push([x as f32 * 1.9, y as f32 * 1.9, z as f32 * 1.9]);
                }
            }
        }
        let c = cells_at(&points, &p);
        let light = open_sky(&c, &p);
        let at = |q: [f32; 3]| light[points.iter().position(|o| *o == q).unwrap_or(0)];
        let (core, flank) = (at([0.0, 19.0, 0.0]), at([1.9, 19.0, 0.0]));
        assert!(core < 0.05, "core {core}");
        assert!(flank > 0.25, "flank {flank}, core {core}");
    }
}
