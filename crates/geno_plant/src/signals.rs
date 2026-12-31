//! What cells make, lose and hand to the cells they touch.

use crate::Genome;
use crate::mechanics::Edges;
use crate::tissue::{Cell, GRAIN, MOST, Tissue};
use glam::Vec3;
use rayon::prelude::*;

/// Rounds of exchange per step: signals travel faster than tissue grows.
const ROUNDS: usize = 8;

/// True while a cell belongs to the meristem.
pub fn young(c: &Cell, g: &Genome) -> bool {
    c.stem > g.stem_leave && c.organ < 0.5
}

/// Auxin a cell responds to: only the young tissue around the centre hears it fully (MONOPTEROS
/// is silent in the centre and fades as cells leave the meristem).
pub fn heard(c: &Cell, g: &Genome) -> f32 {
    let youth = (c.stem / g.stem_leave).powi(2);
    c.auxin * youth / (1.0 + youth) / (1.0 + (c.stem / g.organ_deaf).powi(6))
}

/// How much looser its walls get as a cell of an organ stops dividing and swells with water: it grows
/// faster, and gives way as much more to what pulls on it. The boundary holds back the foot.
pub(crate) fn swells(c: &Cell, g: &Genome) -> f32 {
    if c.organ > 0.5 && c.age >= g.divide_leaf {
        1.0 + g.leaf_swells * blade(c, g)
    } else {
        1.0
    }
}

/// Share of its widening the signal of the foot leaves to a cell of an organ.
pub(crate) fn blade(c: &Cell, g: &Genome) -> f32 {
    1.0 / (1.0 + (c.foot / g.foot_half).powi(4))
}

/// How far the walls of a cell loosen: around the foot of an organ, those of the stem hardly do (CUC
/// and LOB hold brassinosteroid back there), so they neither grow nor give way.
pub fn loose(c: &Cell, g: &Genome) -> f32 {
    if c.organ > 0.5 {
        1.0
    } else {
        1.0 / (1.0 + (c.foot / g.node_half).powi(4))
    }
}

/// Ease of passing through each wall, and share of its auxin a cell pumps through it.
struct Ways {
    ease: [f32; MOST],
    pump: [f32; MOST],
}

fn ways(t: &Tissue, g: &Genome) -> Vec<Ways> {
    (0..t.len())
        .into_par_iter()
        .with_min_len(GRAIN)
        .map(|i| {
            let (w, c) = (&t.walls[i], &t.cells[i]);
            let (squash, back) = (c.squash(), t.turn[i].inverse());
            let mut way = Ways {
                ease: [0.0; MOST],
                pump: [0.0; MOST],
            };
            // The skin of the meristem and of the stem just under it pumps auxin towards the cells
            // that respond to it most: up the stem, away from the centre, to the ring between.
            let climbs = if c.shoot && c.skin && c.organ < 0.5 {
                let lit = (c.light * 3.0).min(1.0);
                (1.0 - c.age / g.pin_climbs).max(0.0) * (g.pin_dark + (1.0 - g.pin_dark) * lit)
            } else {
                0.0
            };
            // Starch grains of the lengthening cells: only what pulls sideways turns the pumps.
            // In the root only the very tip holds such grains (columella); the skin then carries the auxin
            // of each side back to the cells that lengthen.
            let falls = if !c.shoot && young(c, g) {
                let along = t.turn[i] * c.along;
                (Vec3::NEG_Y - along * along.dot(Vec3::NEG_Y)) * (g.pin_cap * c.centre.min(1.0))
            } else if c.organ > 0.5 && c.age < 1.0 {
                let along = t.turn[i] * c.along;
                // The pumps of a leaf also turn towards the hollow side of what bends, where auxin brings it
                // back straight. Not in the stem nor the root: it would undo what gravity tells them.
                // It feels how much it is bent from one of its ends to the other: a long cell, more.
                let own = t.turn[i] * c.bend * c.length();
                let falls = Vec3::NEG_Y - along * along.dot(Vec3::NEG_Y);
                falls * g.pin_gravity_leaf + (own * g.pin_bend).clamp_length_max(2.0 * g.pin_gravity)
            } else if c.shoot && !young(c, g) && c.age < 1.0 {
                let along = t.turn[i] * c.along;
                (Vec3::NEG_Y - along * along.dot(Vec3::NEG_Y)) * g.pin_gravity
            } else {
                Vec3::ZERO
            };
            // The fountain of the root: auxin comes down its core to the tip, and goes back up its skin.
            let flows = match (c.shoot, c.skin) {
                (true, _) => 0.0,
                (_, true) if c.age < 1.0 => g.pin_back,
                (_, true) => 0.0,
                _ => -g.pin_down,
            };
            let falls = falls + t.turn[i] * c.along * flows;
            // A young organ drains its auxin inwards: the first thread of its vein.
            let drains = c.organ > 0.5 && c.skin && c.age < g.organ_open;
            let inner = w.to[..w.len()]
                .iter()
                .filter(|&&j| !t.cells[j as usize].skin)
                .count()
                .max(1) as f32;
            let mut total = 0.0;
            // The more neighbours, the smaller the wall shared with each.
            let part = |n: usize| 6.0 / n.max(8) as f32;
            for k in 0..w.len() {
                let j = w.to[k] as usize;
                let d = t.pos[j] - t.pos[i];
                let d2 = squash.of(back * d).length_squared().max(0.25);
                way.ease[k] = 0.5 * (part(w.len()) + part(t.walls[j].len())) / d2;
                let n = &t.cells[j];
                if drains && !n.skin {
                    way.pump[k] = g.pin_vein / inner;
                }
                if climbs > 0.0 && n.skin {
                    way.pump[k] = heard(n, g).max(1e-4).powf(g.pin_steep);
                    total += way.pump[k];
                }
            }
            for k in 0..w.len() {
                if total > 0.0 {
                    way.pump[k] *= climbs * g.pin_pump / total;
                }
                let d = t.pos[w.to[k] as usize] - t.pos[i];
                way.pump[k] += falls.dot(t.turn[i] * squash.facing(back * d)).max(0.0);
            }
            way
        })
        .collect()
}

pub fn exchange(t: &mut Tissue, g: &Genome) {
    let ways = ways(t, g);
    let edges = Edges::of(t);
    let part = |pick: fn(&Ways) -> &[f32; MOST]| -> Vec<f32> {
        ways.iter()
            .zip(&t.walls)
            .flat_map(|(way, w)| pick(way)[..w.len()].iter().copied())
            .collect()
    };
    let (ease, pump) = (part(|w| &w.ease), part(|w| &w.pump));
    let pumped_in: Vec<f32> = edges.twin.iter().map(|&e| pump[e as usize]).collect();
    let fixed: Vec<Fixed> = (0..t.len())
        .into_par_iter()
        .with_min_len(GRAIN)
        .map(|i| {
            let (c, at) = (&t.cells[i], edges.range(i));
            let organ = c.organ > 0.5;
            let near = || {
                edges.to[at.clone()]
                    .iter()
                    .zip(&ease[at.clone()])
                    .map(|(&j, &e)| (&t.cells[j as usize], e))
            };
            Fixed {
                organ,
                edge: if organ && near().any(|(n, _)| n.organ <= 0.5) {
                    1.0 - c.age
                } else {
                    0.0
                },
                able: if organ { 0.0 } else { 1.0 },
                crowns: if c.skin && young(c, g) { g.crown_made } else { 0.0 },
                half: if c.shoot {
                    g.restraint_half
                } else {
                    g.restraint_half_root
                },
                seeks: if c.shoot { 0.0 } else { g.centre_auxin },
                eases: if c.shoot { g.crown_eases } else { 1.0 },
                new: (1.0 - c.age / g.organ_open).max(0.0),
                ease: ease[at.clone()].iter().sum(),
                kin: if organ {
                    near().filter(|(n, _)| n.organ > 0.5).map(|(_, e)| e).sum()
                } else {
                    0.0
                },
                out: pump[at.clone()].iter().sum(),
                sheds: if c.shoot {
                    // Its usual dose stays the same; only what piles up beyond it goes faster.
                    let excess = if young(c, g) || c.organ > 0.5 {
                        0.0
                    } else {
                        g.auxin_sheds_stem
                    };
                    let dose = c.auxin * g.auxin_decay / g.auxin_made;
                    g.auxin_decay * (1.0 + excess * dose) / (1.0 + excess)
                } else {
                    g.auxin_decay * (1.0 + g.auxin_sheds * c.auxin * g.auxin_decay / g.auxin_made)
                },
            }
        })
        .collect();
    let mut now: Vec<[f32; 8]> = t
        .cells
        .par_iter()
        .with_min_len(GRAIN)
        .map(|c| {
            [
                c.centre,
                c.restraint,
                c.stem,
                c.auxin,
                c.face,
                c.balance,
                c.foot,
                c.crown,
            ]
        })
        .collect();
    let mut next = Vec::new();
    for _ in 0..ROUNDS {
        (0..now.len())
            .into_par_iter()
            .with_min_len(GRAIN)
            .map(|i| {
                let f = &fixed[i];
                let mut near = [0.0f32; 8];
                let mut pumped = 0.0;
                for e in edges.range(i) {
                    let j = edges.to[e] as usize;
                    let n = &now[j];
                    for (sum, v) in near.iter_mut().zip(n) {
                        *sum += ease[e] * v;
                    }
                    pumped += pumped_in[e] * n[AUXIN];
                }
                turn_over(&now[i], &near, pumped, f, g)
            })
            .collect_into_vec(&mut next);
        std::mem::swap(&mut now, &mut next);
    }
    let cells = t.cells.par_iter_mut().zip(&now).with_min_len(GRAIN);
    cells.for_each(|(c, n)| {
        [
            c.centre,
            c.restraint,
            c.stem,
            c.auxin,
            c.face,
            c.balance,
            c.foot,
            c.crown,
        ] = *n;
    });
}

/// Place of auxin among the signals of a cell.
const AUXIN: usize = 3;

/// What does not change while the signals of one step travel.
struct Fixed {
    organ: bool,
    /// Signal made by an organ cell glued to something else: the foot, which weakens as it ages.
    edge: f32,
    able: f32,
    /// Signal made by the skin while it is young.
    crowns: f32,
    /// Dose of restraint that halves the centre's hold.
    half: f32,
    eases: f32,
    /// Dose of auxin under which the centre of the root hardly holds.
    seeks: f32,
    /// 1 when the organ is founded, 0 once its faces are set.
    new: f32,
    ease: f32,
    /// Ease of passing to cells of the organ only.
    kin: f32,
    out: f32,
    /// Loss of auxin: the more a root cell holds, the faster it breaks it down (GH3, DAO1).
    sheds: f32,
}

/// The signals of one cell after one round. Each exchange is solved for the new value: stable
/// whatever the rates, as long as a cell loses through a wall as much as it could take from it. Outside
/// organs, face and balance are zero: `kin` is then the right loss for them.
fn turn_over(c: &[f32; 8], near: &[f32; 8], pumped: f32, f: &Fixed, g: &Genome) -> [f32; 8] {
    let [centre, restraint, stem, auxin, face, balance, foot, crown] = *c;
    // The skin's signal deafens the cell to the restraint: what counts is how much centre there is
    // for so much young skin, whatever the size of the tip.
    let need = g.centre_half
        * (1.0 + restraint / (f.half * (1.0 - f.eases + f.eases * crown)).max(1e-3))
        * (1.0 + (g.crown_half / crown.max(1e-3)).powi(2))
        // The centre of the root holds where auxin gathers.
        * (1.0 + (f.seeks / auxin.max(1e-3)).powi(2))
        / (1.0 + f.seeks * f.seeks);
    // The state is kept up by the cell and the cells around together: stray cells lose it, a spot
    // holds as one.
    let around = 0.5 * (centre + near[0] / f.ease.max(1e-3));
    let held = 1.0 / (1.0 + (need / around.max(1e-3)).powi(8));
    let (r, s) = (g.centre_rate, g.centre_spread);
    let mut new = [
        (centre + r * f.able * held + s * near[0]) / (1.0 + r + s * f.ease),
        (restraint + g.restraint_made * centre + g.restraint_spread * near[1])
            / (1.0 + g.restraint_decay + g.restraint_spread * f.ease),
        (stem + g.stem_made * centre + g.stem_spread * near[2])
            / (1.0 + g.stem_decay + g.stem_spread * f.ease),
        (auxin + g.auxin_made + g.auxin_spread * near[AUXIN] + pumped)
            / (1.0 + f.sheds + g.auxin_spread * f.ease + f.out),
        0.0,
        0.0,
        // The foot of an organ tells the stem cells around it.
        (foot + g.foot_spread * near[6]) / (1.0 + g.node_decay + g.foot_spread * f.ease),
        (crown + f.crowns + g.crown_spread * near[7]) / (1.0 + g.crown_decay + g.crown_spread * f.ease),
    ];
    if f.organ {
        let side = g.face_bias * stem;
        // Set while the organ is young, by the side that looks at the tip. Then each cell keeps its face;
        // what is left of the balance only moves the border between the two, so that neither face eats the other up.
        let force = face - face.powi(3) + g.face_balance * f.new * (side - balance) - g.face_evens * balance;
        new[4] = (face + g.face_rate * force).clamp(-1.2, 1.2);
        new[5] = (balance + 0.02 * (face + f.new * side) + g.face_spread * near[5])
            / (1.02 + g.face_spread * f.kin);
        new[6] = if f.edge > 0.0 {
            f.edge
        } else {
            (foot + g.foot_spread * near[6]) / (1.0 + g.foot_decay + g.foot_spread * f.ease)
        };
    }
    new
}
