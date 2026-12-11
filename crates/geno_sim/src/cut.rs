//! The shape of a cell cut by a division: its ellipsoid, whose centre may lie off the cell
//! position, minus what lies beyond its flat faces.
//!
//! A plant cell does not pinch in two: a plate grows across it and the two daughters are the two
//! halves of their mother, each with a flat wall against its sister. So a daughter keeps the
//! ellipsoid of its mother and the plane of the cut (see `docs/Mitose par plaque.md`).
//!
//! Every distance here is measured from the cell position. A cell with no face and its ellipsoid
//! centred on its position is whole: then every function gives exactly what `shape` gives, bit
//! for bit, so a plant whose cells are never cut grows as it did before.

use crate::shape::{CENTRE, FACES, FREE, HALF, Shape, det, extent, grow_along, radius, stretched};

const S2: f32 = std::f32::consts::FRAC_1_SQRT_2;
const S3: f32 = 0.577_350_26;

/// The 26 directions of a cube (faces, edges, corners), unit length. A cut cell is sounded along
/// them where a whole one has a closed form.
pub const DIRS: [[f32; 3]; 26] = [
    [-S3, -S3, -S3],
    [-S2, -S2, 0.0],
    [-S3, -S3, S3],
    [-S2, 0.0, -S2],
    [-1.0, 0.0, 0.0],
    [-S2, 0.0, S2],
    [-S3, S3, -S3],
    [-S2, S2, 0.0],
    [-S3, S3, S3],
    [0.0, -S2, -S2],
    [0.0, -1.0, 0.0],
    [0.0, -S2, S2],
    [0.0, 0.0, -1.0],
    [0.0, 0.0, 1.0],
    [0.0, S2, -S2],
    [0.0, 1.0, 0.0],
    [0.0, S2, S2],
    [S3, -S3, -S3],
    [S2, -S2, 0.0],
    [S3, -S3, S3],
    [S2, 0.0, -S2],
    [1.0, 0.0, 0.0],
    [S2, 0.0, S2],
    [S3, S3, -S3],
    [S2, S2, 0.0],
    [S3, S3, S3],
];

/// Slices (even) of the integral that counts the part of the ellipsoid beyond both faces.
const SLICES: usize = 32;

fn dot(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `N v`.
pub fn times_n(s: &Shape, v: &[f32; 3]) -> [f32; 3] {
    [
        s[0] * v[0] + s[3] * v[1] + s[4] * v[2],
        s[3] * v[0] + s[1] * v[1] + s[5] * v[2],
        s[4] * v[0] + s[5] * v[1] + s[2] * v[2],
    ]
}

fn centre(s: &Shape) -> [f32; 3] {
    [s[CENTRE], s[CENTRE + 1], s[CENTRE + 2]]
}

/// Face `k`: its outward normal and the distance from the cell position to its plane, when the
/// slot holds one.
pub fn face(s: &Shape, k: usize) -> Option<([f32; 3], f32)> {
    let f = FACES[k];
    (s[f + 3] < 0.5 * FREE).then(|| ([s[f], s[f + 1], s[f + 2]], s[f + 3]))
}

/// Whether the cell has at least one flat face.
pub fn is_cut(s: &Shape) -> bool {
    face(s, 0).is_some() || face(s, 1).is_some()
}

/// Whole: no face and the ellipsoid centred on the cell position.
fn whole(s: &Shape) -> bool {
    !is_cut(s) && centre(s) == [0.0; 3]
}

/// Distance from the cell position to the surface of the ellipsoid alone along the unit `u`.
pub fn reach_round(s: &Shape, u: &[f32; 3]) -> f32 {
    let c = centre(s);
    if c == [0.0; 3] {
        return extent(s, u);
    }
    let nc = times_n(s, &c);
    let a = dot(u, &times_n(s, u));
    let b = dot(u, &nc);
    let cc = dot(&c, &nc) - 1.0;
    ((b + (b * b - a * cc).max(0.0).sqrt()) / a).max(0.0)
}

/// Distance from the cell position to its surface along the unit vector `u`.
pub fn reach(s: &Shape, u: &[f32; 3]) -> f32 {
    if whole(s) {
        return extent(s, u);
    }
    let mut t = reach_round(s, u);
    for k in 0..2 {
        if let Some((n, w)) = face(s, k) {
            let along = dot(u, &n);
            if along > 1e-6 {
                t = t.min((w / along).max(0.0));
            }
        }
    }
    t
}

/// No point of the cell lies further than this from its position.
pub fn bound(s: &Shape) -> f32 {
    let c = centre(s);
    dot(&c, &c).sqrt() + s[HALF]
}

/// Plane of face `k` mapped onto the unit ball the ellipsoid is an image of: its distance from the
/// centre and the vector `N^-1 n` that gives its normal there (up to a factor).
fn on_ball(s: &Shape, n: &[f32; 3], w: f32, d: f32) -> (f32, [f32; 3], f32) {
    let adj_n = stretched(s, n);
    let nn = dot(n, &adj_n).max(1e-30);
    let h = (w - dot(n, &centre(s))) * (d / nn).sqrt();
    (h.clamp(-1.0, 1.0), adj_n, nn)
}

/// Share of the unit ball beyond the plane at distance `h` from its centre.
fn cap(h: f32) -> f32 {
    (1.0 - h) * (1.0 - h) * (2.0 + h) / 4.0
}

/// Share of the unit ball beyond both planes (unit normals at cosine `cos` to each other, at
/// distances `h1` and `h2`), by slices across the first normal.
fn beyond_both(h1: f32, h2: f32, cos: f32) -> f32 {
    let sin = (1.0 - cos * cos).max(0.0).sqrt();
    let area = |t: f32| {
        let rho2 = (1.0 - t * t).max(0.0);
        let disc = std::f32::consts::PI * rho2;
        if sin < 1e-4 {
            return if cos * t > h2 { disc } else { 0.0 };
        }
        let rho = rho2.sqrt();
        let s0 = (h2 - cos * t) / sin;
        if s0 >= rho {
            0.0
        } else if s0 <= -rho {
            disc
        } else {
            rho2 * (s0 / rho).acos() - s0 * (rho2 - s0 * s0).max(0.0).sqrt()
        }
    };
    let step = (1.0 - h1) / SLICES as f32;
    let mut sum = area(h1) + area(1.0);
    for i in 1..SLICES {
        let weight = if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += weight * area(h1 + step * i as f32);
    }
    (sum * step / 3.0) / (4.0 / 3.0 * std::f32::consts::PI)
}

/// Share of the ellipsoid the faces leave to the cell.
fn kept(s: &Shape) -> f32 {
    let d = det(s);
    let planes = [face(s, 0), face(s, 1)].map(|f| f.map(|(n, w)| on_ball(s, &n, w, d)));
    let mut share = 1.0;
    for (h, _, _) in planes.iter().flatten() {
        share -= cap(*h);
    }
    if let [Some((h1, adj1, nn1)), Some((h2, _, nn2))] = planes {
        let [_, f1] = [0, 1].map(|k| face(s, k));
        let n2 = f1.map_or([0.0; 3], |(n, _)| n);
        let cos = (dot(&n2, &adj1) / (nn1 * nn2).sqrt()).clamp(-1.0, 1.0);
        share += beyond_both(h1, h2, cos);
    }
    share.max(0.0)
}

/// Volume of the cell.
pub fn volume(s: &Shape) -> f32 {
    let r = radius_cut(s);
    4.0 / 3.0 * std::f32::consts::PI * r * r * r
}

/// Radius of the sphere of the same volume as the cell.
pub fn radius_cut(s: &Shape) -> f32 {
    if !is_cut(s) {
        return radius(s);
    }
    radius(s) * kept(s).cbrt()
}

/// Half the longest span of the cell through its position: its half-length. Sounded along the
/// 13 lines of `DIRS` once cut (`DIRS[k]` and `DIRS[25 - k]` are opposite).
pub fn longest(s: &Shape) -> f32 {
    if whole(s) {
        return s[HALF];
    }
    (0..13)
        .map(|k| 0.5 * (reach(s, &DIRS[k]) + reach(s, &DIRS[25 - k])))
        .fold(0.0, f32::max)
}

/// The vector `x` stretched like the cell, leaning toward its long axis: `N^-1 x` for a whole
/// cell, and the second moment of the cut shape times `x` for a cut one.
pub fn long_axis(s: &Shape, x: &[f32; 3]) -> [f32; 3] {
    if whole(s) {
        return stretched(s, x);
    }
    let mut out = [0.0; 3];
    for u in &DIRS {
        let r = reach(s, u);
        let weight = r * r * r * r * r * dot(u, x);
        for k in 0..3 {
            out[k] += weight * u[k];
        }
    }
    out
}

/// Farthest the cell reaches from its position within the plane of normal `d` (unit), sounded
/// along eight directions: how far a plate across that plane must grow to reach the wall.
pub fn rim(s: &Shape, d: &[f32; 3]) -> f32 {
    let a = if d[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let e1 = cross(d, &a);
    let len = dot(&e1, &e1).sqrt().max(1e-12);
    let e1 = e1.map(|v| v / len);
    let e2 = cross(d, &e1);
    let mut far: f32 = 0.0;
    for (c, sn) in [
        (1.0, 0.0),
        (S2, S2),
        (0.0, 1.0),
        (-S2, S2),
        (-1.0, 0.0),
        (-S2, -S2),
        (0.0, -1.0),
        (S2, -S2),
    ] {
        let u = [0, 1, 2].map(|k| c * e1[k] + sn * e2[k]);
        far = far.max(reach(s, &u));
    }
    far
}

fn cross(a: &[f32; 3], b: &[f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// The cell brought back to `target` volume by scaling it about its position, ellipsoid, centre
/// and faces alike: the share the faces cut off stays the same, so one scale is exact.
pub fn conserve(s: &Shape, target: f32) -> Shape {
    let f = (target / volume(s).max(1e-30)).cbrt();
    let mut out = *s;
    for v in &mut out[..6] {
        *v /= f * f;
    }
    out[HALF] *= f;
    for v in &mut out[CENTRE..CENTRE + 3] {
        *v *= f;
    }
    for k in 0..2 {
        if face(s, k).is_some() {
            out[FACES[k] + 3] *= f;
        }
    }
    out
}

/// Face `k` pressed by nothing: the cell rounds off on that side. Its ellipsoid flattens along the
/// face normal by the share `alpha`, its far end staying where it is, so it draws back from the
/// face; once it no longer reaches the face, the face is gone. A half ball thus becomes the
/// ellipsoid inscribed in its half, which touches the old wall at one point.
pub fn round_off(s: &Shape, k: usize, alpha: f32) -> Shape {
    let Some((n, w)) = face(s, k) else {
        return *s;
    };
    let alpha = alpha.clamp(0.0, 0.5);
    let h = (dot(&n, &stretched(s, &n)) / det(s)).max(0.0).sqrt();
    let mut out = grow_along(s, &n, -alpha);
    for j in 0..3 {
        out[CENTRE + j] -= alpha * h * n[j];
    }
    let near = dot(&n, &centre(&out)) + (1.0 - alpha) * h;
    if near <= w {
        out[FACES[k] + 3] = FREE;
    }
    out
}

/// A cell left with no face: its ellipsoid centre becomes its position. Gives the new shape and
/// how far the position moves (the surface does not move). A cut cell is left as it is.
pub fn recentre(s: &Shape) -> (Shape, [f32; 3]) {
    if is_cut(s) {
        return (*s, [0.0; 3]);
    }
    let mut out = *s;
    let c = centre(s);
    out[CENTRE..CENTRE + 3].copy_from_slice(&[0.0; 3]);
    (out, c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shape::sphere;

    /// Sets face `k` of `s`.
    fn with_face(mut s: Shape, k: usize, n: [f32; 3], w: f32) -> Shape {
        let f = FACES[k];
        s[f..f + 4].copy_from_slice(&[n[0], n[1], n[2], w]);
        s
    }

    fn with_centre(mut s: Shape, c: [f32; 3]) -> Shape {
        s[CENTRE..CENTRE + 3].copy_from_slice(&c);
        s
    }

    fn long() -> Shape {
        let s = sphere(1.0, [0.6, 0.8, 0.0]);
        grow_along(&s, &[0.6, 0.8, 0.0], 1.0)
    }

    #[test]
    fn reach_matches_extent_bit_for_bit_on_a_whole_cell() {
        let s = long();
        for u in &DIRS {
            assert_eq!(reach(&s, u).to_bits(), extent(&s, u).to_bits());
        }
        assert_eq!(longest(&s).to_bits(), s[HALF].to_bits());
        assert_eq!(radius_cut(&s).to_bits(), radius(&s).to_bits());
        assert_eq!(long_axis(&s, &[0.0, 0.0, 1.0]), stretched(&s, &[0.0, 0.0, 1.0]));
    }

    #[test]
    fn a_half_sphere_reaches_its_face_and_its_dome() {
        // Seen from the centre of mass of the half x < 0 of a unit ball: the ball's centre is 3/8
        // ahead, and so is the face.
        let s = with_face(
            with_centre(sphere(1.0, [1.0, 0.0, 0.0]), [0.375, 0.0, 0.0]),
            0,
            [1.0, 0.0, 0.0],
            0.375,
        );
        assert!((reach(&s, &[1.0, 0.0, 0.0]) - 0.375).abs() < 1e-5);
        assert!((reach(&s, &[-1.0, 0.0, 0.0]) - 0.625).abs() < 1e-5);
        assert!(bound(&s) >= 1.375 - 1e-6);
    }

    #[test]
    fn half_an_ellipsoid_holds_half_the_volume() {
        let s = with_face(long(), 0, [0.6, 0.8, 0.0], 0.0);
        let whole = volume(&long());
        assert!(
            (volume(&s) - 0.5 * whole).abs() < 1e-5 * whole,
            "{} {}",
            volume(&s),
            whole
        );
        assert!((radius_cut(&s) - radius(&s) * crate::params::INV_CBRT2).abs() < 1e-5);
    }

    #[test]
    fn overlapping_caps_are_counted_once() {
        // A unit ball cut by two perpendicular planes, and by two planes at 60 degrees; exact
        // volumes measured on a fine grid (400^3 points) before writing the test.
        let ball = sphere(1.0, [1.0, 0.0, 0.0]);
        let two = |h: f32, n2: [f32; 3]| {
            let s = with_face(ball, 0, [1.0, 0.0, 0.0], h);
            volume(&with_face(s, 1, n2, h))
        };
        let quarter = two(0.0, [0.0, 1.0, 0.0]);
        // A quarter of the ball: pi / 3 exactly.
        let exact = std::f32::consts::FRAC_PI_3;
        assert!((quarter - exact).abs() < 0.01 * exact, "{quarter}");
        let near = two(0.3, [0.0, 1.0, 0.0]);
        assert!((near - 2.136_0).abs() < 0.01 * 2.136_0, "{near}");
        let half = two(0.5, [0.0, 1.0, 0.0]);
        assert!((half - 2.942_6).abs() < 0.01 * 2.942_6, "{half}");
        // Two opposite faces that do not meet: two caps, no overlap.
        let slab = two(0.5, [-1.0, 0.0, 0.0]);
        let exact = 4.0 / 3.0 * std::f32::consts::PI * (1.0 - 2.0 * cap(0.5));
        assert!((slab - exact).abs() < 1e-4, "{slab} {exact}");
    }

    #[test]
    fn the_long_axis_of_a_half_ball_lies_in_its_face() {
        let s = with_face(
            with_centre(sphere(1.0, [1.0, 0.0, 0.0]), [0.375, 0.0, 0.0]),
            0,
            [1.0, 0.0, 0.0],
            0.375,
        );
        let a = long_axis(&s, &[0.5, 0.6, 0.62]);
        let len = dot(&a, &a).sqrt();
        // Sounded on 26 directions only: the lean is clear, not exact.
        assert!(a[0].abs() < 0.2 * len, "{a:?}");
    }

    #[test]
    fn conserving_restores_the_volume() {
        let s = with_face(long(), 0, [0.6, 0.8, 0.0], 0.0);
        let target = volume(&s);
        let moved = with_face(s, 0, [0.6, 0.8, 0.0], 0.1);
        assert!(volume(&moved) > target * 1.01);
        let back = conserve(&moved, target);
        assert!(
            (volume(&back) - target).abs() < 1e-4 * target,
            "{} {target}",
            volume(&back)
        );
        // Scaled about the position: the face comes in with the rest.
        let f = back[HALF] / moved[HALF];
        assert!(f < 1.0 && (back[FACES[0] + 3] - 0.1 * f).abs() < 1e-6);
    }

    #[test]
    fn a_free_cell_is_recentred_without_moving_its_surface() {
        let s = with_centre(long(), [0.2, -0.1, 0.05]);
        let (r, shift) = recentre(&s);
        assert_eq!(shift, [0.2, -0.1, 0.05]);
        for u in &DIRS {
            // The same surface point, seen from the old and the new position.
            let far = reach(&s, u);
            let p = [0, 1, 2].map(|k| u[k] * far - shift[k]);
            let d = dot(&p, &p).sqrt();
            let v = p.map(|x| x / d);
            assert!((reach(&r, &v) - d).abs() < 1e-4, "{u:?}");
        }
    }

    #[test]
    fn a_half_ball_rounds_off_into_the_ellipsoid_inscribed_in_it() {
        let s = with_face(
            with_centre(sphere(1.0, [1.0, 0.0, 0.0]), [0.5, 0.0, 0.0]),
            0,
            [1.0, 0.0, 0.0],
            0.5,
        );
        let far = reach(&s, &[-1.0, 0.0, 0.0]);
        let mut r = s;
        let mut rounds = 0;
        while is_cut(&r) && rounds < 1000 {
            r = round_off(&r, 0, 0.05);
            rounds += 1;
            // The far end does not move.
            assert!((reach(&r, &[-1.0, 0.0, 0.0]) - far).abs() < 1e-4);
        }
        assert!(!is_cut(&r), "still cut after {rounds} rounds");
        // Half as long across the old wall, as wide as before.
        assert!((reach_round(&r, &[1.0, 0.0, 0.0]) + far - 1.0).abs() < 0.05);
        assert!((extent(&r, &[0.0, 1.0, 0.0]) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn the_rim_of_a_ball_is_its_radius() {
        let s = sphere(2.0, [1.0, 0.0, 0.0]);
        assert!((rim(&s, &[0.0, 0.0, 1.0]) - 2.0).abs() < 1e-5);
    }
}
