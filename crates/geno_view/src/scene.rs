//! The plant as the renderer needs it: each visible cell, its proportions, its walls, its colour.

use geno_plant::{Cell, Plant, Tissue};
use glam::{Mat3, Vec3, Vec4};

/// What the colour of the cells shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Natural,
    Centre,
    Stem,
    Auxin,
    Organ,
    Age,
    Light,
}

impl Mode {
    pub const ALL: [Self; 7] = [
        Self::Natural,
        Self::Centre,
        Self::Stem,
        Self::Auxin,
        Self::Organ,
        Self::Age,
        Self::Light,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Natural => "couleurs naturelles",
            Self::Centre => "centre des pointes",
            Self::Stem => "facteur de jeunesse",
            Self::Auxin => "auxine",
            Self::Organ => "organes et leurs deux faces",
            Self::Age => "âge",
            Self::Light => "lumière",
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Body {
    pos: [f32; 4],
    axes: [[f32; 4]; 3],
    out: [f32; 4],
    colour: [f32; 4],
    more: [f32; 4],
}

#[derive(Default)]
pub struct Scene {
    pub bodies: Vec<Body>,
    pub walls: Vec<[f32; 4]>,
    pub low: Vec3,
    pub high: Vec3,
    /// Middle of the centre of each tip, shoot then root.
    pub tips: [Option<Vec3>; 2],
}

/// Colours are linear light.
fn natural(c: &Cell) -> Vec4 {
    let pale = Vec3::new(0.86, 0.80, 0.55);
    if !c.shoot {
        return Vec3::new(0.84, 0.77, 0.62).extend(0.2);
    }
    let organ = c.organ > 0.5;
    let fresh = Vec3::new(0.27, 0.46, 0.07);
    let grown = if organ && c.face < 0.0 {
        Vec3::new(0.17, 0.30, 0.09)
    } else {
        Vec3::new(0.075, 0.225, 0.04)
    };
    let stalk = Vec3::new(0.33, 0.47, 0.13);
    let green = if organ {
        fresh.lerp(grown, c.age.powf(0.7))
    } else {
        stalk
    };
    pale.lerp(green, c.green.clamp(0.0, 1.0))
        .extend(if organ { 0.8 } else { 0.25 })
}

fn scale(v: f32) -> Vec4 {
    let v = v.clamp(0.0, 1.0);
    let (a, b, c) = (
        Vec3::new(0.05, 0.04, 0.16),
        Vec3::new(0.06, 0.38, 0.36),
        Vec3::new(0.95, 0.75, 0.10),
    );
    (if v < 0.5 {
        a.lerp(b, v * 2.0)
    } else {
        b.lerp(c, v * 2.0 - 1.0)
    })
    .extend(0.0)
}

fn colour(c: &Cell, mode: Mode) -> Vec4 {
    match mode {
        Mode::Natural => natural(c),
        Mode::Centre => scale(c.centre),
        Mode::Stem => scale(c.stem),
        Mode::Auxin => scale(c.auxin / 3.0),
        Mode::Organ if c.organ < 0.5 => Vec4::new(0.3, 0.3, 0.3, 0.0),
        Mode::Organ => scale(0.5 + 0.5 * c.face),
        Mode::Age => scale(c.age),
        Mode::Light => scale(c.light),
    }
}

/// Outward direction of a skin cell as it is drawn: square to the plane its skin neighbours really lie in.
///
/// WHY not the direction the cell itself holds: it leans 9 degrees from that plane, up to 20, and a long
/// cell so drawn lifts one end like a tile. The skin looked like bark, though its cells sit level.
fn lay(t: &Tissue, i: usize) -> Vec3 {
    let own = (t.turn[i] * t.cells[i].out).normalize_or(Vec3::X);
    let w = &t.walls[i];
    let mut sheet = Mat3::ZERO;
    let mut near = 0;
    for &j in &w.to[..w.len()] {
        if t.cells[j as usize].skin {
            let d = t.pos[j as usize] - t.pos[i];
            sheet += Mat3::from_cols(d * d.x, d * d.y, d * d.z);
            near += 1;
        }
    }
    let all = sheet.x_axis.x + sheet.y_axis.y + sheet.z_axis.z;
    let mut out = own;
    for _ in 0..30 {
        out = (out * all - sheet * out).normalize_or(out);
    }
    // On a sharp edge the skin folds, and its neighbours make no plane.
    if near < 3 || out.dot(own) < 0.7 { own } else { out }
}

impl Scene {
    /// `inside`: also hands over the cells under the skin, for a plant cut open.
    pub fn of(plant: &Plant, mode: Mode, inside: bool) -> Self {
        let t = &plant.tissue;
        let mut s = Self {
            low: Vec3::MAX,
            high: Vec3::MIN,
            ..Self::default()
        };
        for i in 0..t.len() {
            let (c, p) = (&t.cells[i], t.pos[i]);
            s.low = s.low.min(p);
            s.high = s.high.max(p);
            if !c.skin && !inside {
                continue;
            }
            let w = &t.walls[i];
            let first = s.walls.len();
            let (squash, back) = (c.squash(), t.turn[i].inverse());
            for &j in &w.to[..w.len()] {
                // What lies under the skin only shows when the plant is cut open.
                if c.skin && !inside && !t.cells[j as usize].skin {
                    continue;
                }
                let d = t.pos[j as usize] - p;
                // The wall sits nearer the smaller cell.
                let (mine, theirs) = (
                    c.volume.max(0.05).cbrt(),
                    t.cells[j as usize].volume.max(0.05).cbrt(),
                );
                // Two long cells side by side share a long wall, whatever the slant between their middles.
                let n = &t.cells[j as usize];
                let there = t.turn[j as usize];
                let faces =
                    t.turn[i] * squash.facing(back * d) - there * n.squash().facing(there.inverse() * -d);
                let faces = faces.normalize_or(d.normalize_or(Vec3::Y));
                s.walls
                    .push(faces.extend(faces.dot(d) * mine / (mine + theirs)).to_array());
            }
            let n = if c.skin {
                back * lay(t, i)
            } else {
                c.out.normalize_or(Vec3::X)
            };
            let u = c
                .along
                .reject_from_normalized(n)
                .try_normalize()
                .unwrap_or_else(|| n.any_orthonormal_vector());
            let v = n.cross(u);
            // Real spacing of the neighbours, so that a cell reaches the walls it shares.
            let mut m = Mat3::ZERO;
            for &j in &w.to[..w.len()] {
                let d = back * (t.pos[j as usize] - p);
                m += Mat3::from_cols(d * d.x, d * d.y, d * d.z) * (1.0 / w.len() as f32);
            }
            // Never past what its volume can fill: a cell torn from its neighbours would cover a leaf.
            let most = 2.0 * c.volume.max(0.05).cbrt() * c.slender().powf(2.0 / 3.0);
            let reach = |a: Vec3, k: f32| (0.5 * k * (3.0 * a.dot(m * a)).sqrt()).clamp(0.15, most);
            let axis = |a: Vec3, k: f32| (t.turn[i] * a).extend(reach(a, k)).to_array();
            // Laid flat, a thinner skin cell would leave the corners where three meet open to the sky.
            let thick = if c.skin { 1.6 } else { 1.15 };
            // The surface as the eye reads it: evened out with the skin around.
            let mut out = Vec3::ZERO;
            if c.skin {
                out = t.turn[i] * c.out * 1.5;
                for &j in &w.to[..w.len()] {
                    out += t.turn[j as usize] * t.cells[j as usize].out;
                }
                out = out.normalize_or(t.turn[i] * c.out);
            }
            s.bodies.push(Body {
                pos: p.extend((s.walls.len() - first) as f32).to_array(),
                axes: [axis(u, 1.7), axis(v, 1.7), axis(n, thick)],
                out: out.extend(first as f32).to_array(),
                colour: colour(c, mode).to_array(),
                more: [c.light, 0.0, 0.0, 0.0],
            });
        }
        s.tips = [true, false].map(|shoot| {
            let centre = (0..t.len())
                .filter(|&i| t.cells[i].shoot == shoot && t.cells[i].centre > 0.5)
                .map(|i| t.pos[i]);
            let (sum, n) = centre.fold((Vec3::ZERO, 0.0), |(s, n), p| (s + p, n + 1.0));
            (n > 0.0).then(|| sum / n)
        });
        if s.walls.is_empty() {
            s.walls.push([0.0; 4]);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use geno_plant::Genome;

    /// WHY: drawn along the direction it holds, a long cell lifted one end like a tile, and stem and root
    /// looked like bark. Between two cells of the skin, the step was over 0.4 cell high one time in ten.
    #[test]
    fn two_cells_of_the_skin_meet_without_a_step() {
        let mut plant = Plant::seed(Genome::default());
        for _ in 0..120 {
            plant.step();
        }
        let t = &plant.tissue;
        let scene = Scene::of(&plant, Mode::Natural, false);
        let skin: Vec<usize> = (0..t.len()).filter(|&i| t.cells[i].skin).collect();
        assert_eq!(skin.len(), scene.bodies.len());
        let mut steps = Vec::new();
        for (a, &i) in skin.iter().enumerate() {
            let w = &t.walls[i];
            for &j in &w.to[..w.len()] {
                let Ok(b) = skin.binary_search(&(j as usize)) else {
                    continue;
                };
                let middle = (t.pos[i] + t.pos[j as usize]) * 0.5;
                let [one, two] = [a, b].map(|k| Vec4::from_array(scene.bodies[k].axes[2]));
                let up = (one + two).truncate().normalize();
                // Height of the flat top of each, over the middle of the wall they share.
                let top = |at: Vec3, n: Vec4| {
                    (at + n.truncate() * n.w - middle).dot(n.truncate()) / n.truncate().dot(up).max(0.2)
                };
                steps.push(
                    (top(t.pos[i], one) - top(t.pos[j as usize], two)).abs() / t.cells[i].volume.cbrt(),
                );
            }
        }
        steps.sort_by(f32::total_cmp);
        let high = steps[steps.len() * 9 / 10];
        assert!(high < 0.35, "one step in ten is over {high} cell high");
    }
}
