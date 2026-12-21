// Shared by grid, step and divide shaders. Layout mirrors `params_bytes` in src/lib.rs.
struct Params {
    inv_cell: f32, half: f32, g1: u32, capacity: u32,
    mob_rep: f32, mob_adh: f32, reach: f32, diffusion: f32,
    production: f32, decay: f32, growth: f32, r_div: f32,
    inv_cbrt2: f32, seed: u32, grid_cells: u32, polar: f32,
    gx: f32, gy: f32, gz: f32, half_sat: f32,
    ck_diffusion: f32, ck_decay: f32, ck_half: f32, ck_block: f32,
    elong: f32, e_half: f32, e_block: f32, max_half_length: f32,
    pin_rate: f32, pin_switch: f32, flux_half: f32, gravisense: f32,
    surface: f32, soil_grip: f32, soil_hardness: f32, light_production: f32,
    light_depth: f32, youth_rate: f32, youth_half: f32, ck_light: f32,
    shade: f32, squeeze_hold: f32, restraint_made: f32, restraint_diffusion: f32,
    restraint_decay: f32, restraint_half: f32, relay_made: f32, relay_diffusion: f32,
    relay_decay: f32, relay_half: f32, ck_brake: f32, relay_frees: f32,
    pin_fair: f32, grav_skin: f32, burn: f32, burn_half: f32,
    relay_steep: f32, dark_stretch: f32, reserve_half: f32, young_production: f32,
    auxin_lifts: f32, statolith_half: f32, pin_hold: f32, skin_rate: f32,
    skin_half: f32, skin_steep: f32, stress_align: f32, stress_memory: f32,
    stress_spread: f32, bud_rate: f32, bud_half: f32, bud_steep: f32,
    pin_half: f32, relay_dulls: f32, wall_soft: f32, skin_takes: f32,
    plate_speed: f32, face_relax: f32, photo: f32, plastid_young: f32,
    growth_cost: f32, tor_young: f32, tor_relay: f32, relay_young: f32,
    commit_half: f32, commit_steep: f32, identity_rate: f32, identity_self: f32,
    restraint_dual: f32, sugar_spread: f32, pin_leaves: f32, vein_rate: f32,
    vein_half: f32, vein_pumps: f32, sugar_flow: f32, vein_loads: f32,
    vein_young: f32, vein_steep: f32, made_cytoplasm: f32, pin_axis: f32,
    axis_rate: f32, skin_axis: f32, skin_flat: f32, pin_steep: f32,
    bud_leaves: f32, relay_inner: f32, tor_gates: f32, pif_stretch: f32,
    // The sky (mirrors geno_sim::canopy::Lattice): its voxels, turned across, up, across, and
    // the unit vectors toward it.
    sky_inv_width: f32, sky_g1: u32, sky_units: f32, sky_far_depth: f32,
    sky_ax: f32, sky_ay: f32, sky_az: f32, sky_ux: f32,
    sky_uy: f32, sky_uz: f32, sky_bx: f32, sky_by: f32,
    sky_bz: f32, sky_near: f32, sky_near_depth: f32, ck_skin: f32,
    skin_represses: f32, repress_diffusion: f32, repress_decay: f32, repress_half: f32,
    wall_hardens: f32, wall_longest: f32, tor_auxin: f32, tor_auxin_half: f32,
    slide_drag: f32, organ_silences: f32, bud_organ: f32, identity_ck: f32,
    stm_ck: f32, identity_auxin: f32, relay_identity: f32, pad_z3: f32,
    sky_rays: array<vec4<f32>, 9>,
}
struct State { count: u32, epoch: u32, pad0: u32, pad1: u32 }
// h = hormone amounts (auxin, cytokinin, restraint signal, relay). 32 bytes with its padding.
struct Tagged { h: vec4<f32>, id: u32 }

@group(0) @binding(0) var<uniform> P: Params;

// What a cell keeps besides its hormones and its pumps (80 bytes): a = (youth, how far it is skin,
// stress felt xx, yy), b = (stress felt zz, xy, xz, yz), c = (meristem identity, how far it has
// switched on a new organ, repressor of the skin, stiffness of its wall), d = its sap (sugar, vessel, -, -), e = its
// own axis (xyz to its root end, the part of the embryo it comes from as an exact whole
// number). Mirrors Cell::felt, Cell::meristem, Cell::bud, Cell::repressor, Cell::wall, Cell::sap,
// Cell::axis and Cell::origin.
// f = (how far the cell moved at its last step, organ genes), see Cell::moved and Cell::organ.
struct Life { a: vec4<f32>, b: vec4<f32>, c: vec4<f32>, d: vec4<f32>, e: vec4<f32>, f: vec4<f32>, g: vec4<f32> }

// Cell shape, mirrors geno_sim::shape (same 112 bytes): the ellipsoid x^T N x = 1 and the growth
// direction. a = (n00, n11, n22, n01), b = (n02, n12, dir x, dir y), c = (dir z, half-length, -,
// outflow), d = (centre xyz, plate radius), e = (plate normal, -), f and g = the two flat
// faces (outward normal, offset from the cell position).
struct Shape { a: vec4<f32>, b: vec4<f32>, c: vec4<f32>, d: vec4<f32>, e: vec4<f32>, f: vec4<f32>, g: vec4<f32> }

fn sh_dir(s: Shape) -> vec3<f32> {
    return vec3<f32>(s.b.z, s.b.w, s.c.x);
}

fn sh_quad(s: Shape, u: vec3<f32>) -> f32 {
    return s.a.x * u.x * u.x + s.a.y * u.y * u.y + s.a.z * u.z * u.z
        + 2.0 * (s.a.w * u.x * u.y + s.b.x * u.x * u.z + s.b.y * u.y * u.z);
}

// Distance from the centre of a cell to its surface along the unit vector `u`.
fn extent(s: Shape, u: vec3<f32>) -> f32 {
    return 1.0 / sqrt(sh_quad(s, u));
}

// Smallest eigenvalue of N: 4 sweeps of cyclic Jacobi rotations (mirrors shape::eigen_extremes).
fn eigen_low(s: Shape) -> f32 {
    var a = mat3x3<f32>(s.a.x, s.a.w, s.b.x, s.a.w, s.a.y, s.b.y, s.b.x, s.b.y, s.a.z);
    for (var sweep = 0; sweep < 4; sweep++) {
        a = jacobi(a, 0, 1, 2);
        a = jacobi(a, 0, 2, 1);
        a = jacobi(a, 1, 2, 0);
    }
    return min(min(a[0][0], a[1][1]), a[2][2]);
}

// One Jacobi rotation zeroing a[p][q] (r is the third index), mirrors shape::rotate.
fn jacobi(m: mat3x3<f32>, p: i32, q: i32, r: i32) -> mat3x3<f32> {
    var a = m;
    let apq = a[p][q];
    if (apq == 0.0) { return a; }
    let theta = (a[q][q] - a[p][p]) / (2.0 * apq);
    var sgn = 1.0;
    if (theta < 0.0) { sgn = -1.0; }
    let t = sgn / (abs(theta) + sqrt(theta * theta + 1.0));
    let c = 1.0 / sqrt(t * t + 1.0);
    let s = t * c;
    a[p][p] -= t * apq;
    a[q][q] += t * apq;
    a[p][q] = 0.0;
    a[q][p] = 0.0;
    let arp = a[r][p];
    let arq = a[r][q];
    a[r][p] = c * arp - s * arq;
    a[p][r] = a[r][p];
    a[r][q] = s * arp + c * arq;
    a[q][r] = a[r][q];
    return a;
}

fn settle(s: Shape) -> Shape {
    var out = s;
    out.c.y = 1.0 / sqrt(max(eigen_low(s), 1e-12));
    return out;
}

fn sh_det(s: Shape) -> f32 {
    let a = s.a.x; let b = s.a.y; let c = s.a.z; let d = s.a.w; let e = s.b.x; let f = s.b.y;
    return a * (b * c - f * f) - d * (d * c - f * e) + e * (d * f - b * e);
}

// Even growth by the radius factor k: the added volume goes to a sphere, which rounds the cell off
// (mirrors shape::grow_even).
fn grow_even(s: Shape, k: f32) -> Shape {
    if (k <= 1.0) { return s; }
    let added = 1.0 - 1.0 / (k * k * k);
    let d = sh_det(s);
    let round = pow(d, 1.0 / 3.0);
    var out = s;
    out.a = vec4<f32>(
        (1.0 - added) * s.a.x + added * round,
        (1.0 - added) * s.a.y + added * round,
        (1.0 - added) * s.a.z + added * round,
        (1.0 - added) * s.a.w);
    out.b = vec4<f32>((1.0 - added) * s.b.x, (1.0 - added) * s.b.y, s.b.z, s.b.w);
    let fix = pow(d / (k * k * k * k * k * k * sh_det(out)), 1.0 / 3.0);
    out.a = out.a * fix;
    out.b = vec4<f32>(out.b.x * fix, out.b.y * fix, out.b.z, out.b.w);
    return settle(out);
}

// Grows the cell by the factor 1 + eps along the unit vector g only.
fn grow_along(s: Shape, g: vec3<f32>, eps: f32) -> Shape {
    let c = -eps / (1.0 + eps);
    let v = vec3<f32>(
        s.a.x * g.x + s.a.w * g.y + s.b.x * g.z,
        s.a.w * g.x + s.a.y * g.y + s.b.y * g.z,
        s.b.x * g.x + s.b.y * g.y + s.a.z * g.z);
    let w = dot(g, v);
    let cw = c * c * w;
    var out = s;
    out.a = s.a + vec4<f32>(
        c * (g.x * v.x + v.x * g.x) + cw * g.x * g.x,
        c * (g.y * v.y + v.y * g.y) + cw * g.y * g.y,
        c * (g.z * v.z + v.z * g.z) + cw * g.z * g.z,
        c * (g.x * v.y + v.x * g.y) + cw * g.x * g.y);
    out.b = vec4<f32>(
        s.b.x + c * (g.x * v.z + v.x * g.z) + cw * g.x * g.z,
        s.b.y + c * (g.y * v.z + v.y * g.z) + cw * g.y * g.z,
        s.b.z, s.b.w);
    return settle(out);
}

// N^-1 x up to a positive factor: x leaning toward the long axis of the cell.
fn stretched(s: Shape, x: vec3<f32>) -> vec3<f32> {
    let a = s.a.x; let b = s.a.y; let c = s.a.z; let d = s.a.w; let e = s.b.x; let f = s.b.y;
    let m0 = b * c - f * f; let m1 = e * f - d * c; let m2 = d * f - b * e;
    let m3 = a * c - e * e; let m4 = d * e - a * f; let m5 = a * b - d * d;
    return vec3<f32>(m0 * x.x + m1 * x.y + m2 * x.z, m1 * x.x + m3 * x.y + m4 * x.z, m2 * x.x + m4 * x.y + m5 * x.z);
}

fn with_dir(s: Shape, g: vec3<f32>) -> Shape {
    var out = s;
    out.b = vec4<f32>(s.b.x, s.b.y, g.x, g.y);
    out.c = vec4<f32>(g.z, s.c.y, s.c.z, s.c.w);
    return out;
}

// How much of a point is soil (mirrors soil::share).
fn soil_share(at: vec3<f32>) -> f32 {
    let height = -dot(at, vec3<f32>(P.gx, P.gy, P.gz));
    return clamp((P.surface - height) / P.r_div + 0.5, 0.0, 1.0);
}

// Light reaching a point (mirrors soil::light).
fn light(at: vec3<f32>) -> f32 {
    let height = -dot(at, vec3<f32>(P.gx, P.gy, P.gz));
    return exp(-max(P.surface - height, 0.0) / P.light_depth);
}

// Whether two cells touch must come out the same on both sides of the pair, to the last bit:
// otherwise one cell takes in what the other never sends. The shader compiler may round the same
// formula differently at two places of the code, so what each cell of the pair brings (its
// bound, its reach toward the other) is worked out at one place for the cell of lower index and
// at another for the other, whichever of the two runs it, and added in that order.
// WHY: measured 2026-12-11 (conservation test, step 971): two cells exactly at the edge of reach
// read reaches one rounding apart from each side; one took in 0.27 of auxin the other never sent.
// `mine_first`: the cell that runs has the lower index. `u` points from the other cell to it.
// Gives (its reach, the other's reach, their sum in index order).
fn pair_reach(si: Shape, sq: Shape, u: vec3<f32>, mine_first: bool) -> vec3<f32> {
    var sa = sq;
    var va = u;
    var sb = si;
    var vb = -u;
    if (mine_first) {
        sa = si;
        va = -u;
        sb = sq;
        vb = u;
    }
    let ea = reach(sa, va);
    let eb = reach(sb, vb);
    if (mine_first) { return vec3<f32>(ea, eb, ea + eb); }
    return vec3<f32>(eb, ea, ea + eb);
}

// The bounds of two cells, added in index order (see pair_reach).
fn pair_bound(si: Shape, sq: Shape, mine_first: bool) -> f32 {
    var sa = sq;
    var sb = si;
    if (mine_first) {
        sa = si;
        sb = sq;
    }
    return bound(sa) + bound(sb);
}

fn cell_coord(p: vec3<f32>) -> vec3<u32> {
    let top = f32(P.g1 - 1u);
    return vec3<u32>(clamp((p + vec3<f32>(P.half)) * P.inv_cell, vec3<f32>(0.0), vec3<f32>(top)));
}

fn cell_index(c: vec3<u32>) -> u32 {
    return c.x + P.g1 * (c.y + P.g1 * c.z);
}

// ---- Cut cells (mirrors geno_sim::cut): the ellipsoid, centred at d.xyz from the cell position,
// minus what lies beyond the flat faces f and g. A whole cell gives exactly what `extent` gives.

const FREE_FACE: f32 = 0.5e30;
// Most of what a cell holds that its pumps send in one step (mirrors rules::SEND).
const SEND: f32 = 0.9;

fn face_n(s: Shape, k: u32) -> vec4<f32> {
    if (k == 0u) { return s.f; }
    return s.g;
}

fn has_face(s: Shape, k: u32) -> bool {
    return face_n(s, k).w < FREE_FACE;
}

fn is_cut(s: Shape) -> bool {
    return has_face(s, 0u) || has_face(s, 1u);
}

fn is_whole(s: Shape) -> bool {
    return !is_cut(s) && all(s.d.xyz == vec3<f32>(0.0));
}

fn times_n(s: Shape, v: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(
        s.a.x * v.x + s.a.w * v.y + s.b.x * v.z,
        s.a.w * v.x + s.a.y * v.y + s.b.y * v.z,
        s.b.x * v.x + s.b.y * v.y + s.a.z * v.z);
}

fn reach_round(s: Shape, u: vec3<f32>) -> f32 {
    let c = s.d.xyz;
    if (all(c == vec3<f32>(0.0))) { return extent(s, u); }
    let nc = times_n(s, c);
    let a = dot(u, times_n(s, u));
    let b = dot(u, nc);
    let cc = dot(c, nc) - 1.0;
    return max((b + sqrt(max(b * b - a * cc, 0.0))) / a, 0.0);
}

fn reach(s: Shape, u: vec3<f32>) -> f32 {
    if (is_whole(s)) { return extent(s, u); }
    var t = reach_round(s, u);
    for (var k = 0u; k < 2u; k++) {
        let f = face_n(s, k);
        if (f.w < FREE_FACE) {
            let along = dot(u, f.xyz);
            if (along > 1e-6) { t = min(t, max(f.w / along, 0.0)); }
        }
    }
    return t;
}

fn bound(s: Shape) -> f32 {
    return sqrt(dot(s.d.xyz, s.d.xyz)) + s.c.y;
}

fn ball_cap(h: f32) -> f32 {
    return (1.0 - h) * (1.0 - h) * (2.0 + h) / 4.0;
}

const PI: f32 = 3.14159265;

fn slice_area(t: f32, h2: f32, cosv: f32, sinv: f32) -> f32 {
    let rho2 = max(1.0 - t * t, 0.0);
    let disc = PI * rho2;
    if (sinv < 1e-4) {
        if (cosv * t > h2) { return disc; }
        return 0.0;
    }
    let rho = sqrt(rho2);
    let s0 = (h2 - cosv * t) / sinv;
    if (s0 >= rho) { return 0.0; }
    if (s0 <= -rho) { return disc; }
    return rho2 * acos(s0 / rho) - s0 * sqrt(max(rho2 - s0 * s0, 0.0));
}

// Share of the unit ball beyond both planes (mirrors cut::beyond_both, 32 Simpson slices).
fn beyond_both(h1: f32, h2: f32, cosv: f32) -> f32 {
    let sinv = sqrt(max(1.0 - cosv * cosv, 0.0));
    let step = (1.0 - h1) / 32.0;
    var sum = slice_area(h1, h2, cosv, sinv) + slice_area(1.0, h2, cosv, sinv);
    for (var i = 1u; i < 32u; i++) {
        var weight = 2.0;
        if (i % 2u == 1u) { weight = 4.0; }
        sum += weight * slice_area(h1 + step * f32(i), h2, cosv, sinv);
    }
    return (sum * step / 3.0) / (4.0 / 3.0 * PI);
}

// Plane of a face mapped onto the unit ball: its distance from the centre (mirrors cut::on_ball).
fn ball_h(s: Shape, f: vec4<f32>, det: f32) -> f32 {
    let nn = max(dot(f.xyz, stretched(s, f.xyz)), 1e-30);
    return clamp((f.w - dot(f.xyz, s.d.xyz)) * sqrt(det / nn), -1.0, 1.0);
}

// Share of the ellipsoid the faces leave to the cell (mirrors cut::kept).
fn kept(s: Shape) -> f32 {
    let det = sh_det(s);
    var share = 1.0;
    let one = has_face(s, 0u);
    let two = has_face(s, 1u);
    if (one) { share -= ball_cap(ball_h(s, s.f, det)); }
    if (two) { share -= ball_cap(ball_h(s, s.g, det)); }
    if (one && two) {
        let a1 = stretched(s, s.f.xyz);
        let nn1 = max(dot(s.f.xyz, a1), 1e-30);
        let nn2 = max(dot(s.g.xyz, stretched(s, s.g.xyz)), 1e-30);
        let cosv = clamp(dot(s.g.xyz, a1) / sqrt(nn1 * nn2), -1.0, 1.0);
        share += beyond_both(ball_h(s, s.f, det), ball_h(s, s.g, det), cosv);
    }
    return max(share, 0.0);
}

fn radius_round(s: Shape) -> f32 {
    return pow(sh_det(s), -1.0 / 6.0);
}

fn radius_cut(s: Shape) -> f32 {
    if (!is_cut(s)) { return radius_round(s); }
    return radius_round(s) * pow(kept(s), 1.0 / 3.0);
}

fn volume_cut(s: Shape) -> f32 {
    let r = radius_cut(s);
    return 4.0 / 3.0 * PI * r * r * r;
}

fn cube_dir(k: u32) -> vec3<f32> {
    // The 26 directions of a cube, in the order of cut::DIRS (skipping the centre).
    var n = k;
    if (n >= 13u) { n += 1u; }
    let v = vec3<f32>(f32(n / 9u), f32((n / 3u) % 3u), f32(n % 3u)) - vec3<f32>(1.0);
    return v / sqrt(dot(v, v));
}

fn longest(s: Shape) -> f32 {
    if (is_whole(s)) { return s.c.y; }
    // Half the longest span through the cell position (mirrors cut::longest).
    var far = 0.0;
    for (var k = 0u; k < 13u; k++) { far = max(far, 0.5 * (reach(s, cube_dir(k)) + reach(s, cube_dir(25u - k)))); }
    return far;
}

fn long_axis(s: Shape, x: vec3<f32>) -> vec3<f32> {
    if (is_whole(s)) { return stretched(s, x); }
    var out = vec3<f32>(0.0);
    for (var k = 0u; k < 26u; k++) {
        let u = cube_dir(k);
        let r = reach(s, u);
        out += (r * r * r * r * r * dot(u, x)) * u;
    }
    return out;
}

fn rim(s: Shape, d: vec3<f32>) -> f32 {
    var a = vec3<f32>(0.0, 1.0, 0.0);
    if (abs(d.x) < 0.9) { a = vec3<f32>(1.0, 0.0, 0.0); }
    let e = cross(d, a);
    let e1 = e / max(sqrt(dot(e, e)), 1e-12);
    let e2 = cross(d, e1);
    let h = 0.70710678;
    var far = 0.0;
    let cs = array<vec2<f32>, 8>(vec2<f32>(1.0, 0.0), vec2<f32>(h, h), vec2<f32>(0.0, 1.0), vec2<f32>(-h, h),
        vec2<f32>(-1.0, 0.0), vec2<f32>(-h, -h), vec2<f32>(0.0, -1.0), vec2<f32>(h, -h));
    for (var k = 0u; k < 8u; k++) { far = max(far, reach(s, cs[k].x * e1 + cs[k].y * e2)); }
    return far;
}

// Scales the cell about its position back to `target` volume, faces included (mirrors
// cut::conserve).
fn conserve(s: Shape, goal: f32) -> Shape {
    let f = pow(goal / max(volume_cut(s), 1e-30), 1.0 / 3.0);
    let q = 1.0 / (f * f);
    var out = s;
    out.a = out.a * q;
    out.b = vec4<f32>(out.b.x * q, out.b.y * q, out.b.z, out.b.w);
    out.c.y = out.c.y * f;
    out.d = vec4<f32>(out.d.xyz * f, out.d.w);
    if (has_face(s, 0u)) { out.f.w = out.f.w * f; }
    if (has_face(s, 1u)) { out.g.w = out.g.w * f; }
    return out;
}

// Face k pressed by nothing: the ellipsoid flattens along the face normal from its far end and
// draws back; the face is gone once the ellipsoid no longer reaches it (mirrors cut::round_off).
fn round_off(s: Shape, k: u32, rate: f32) -> Shape {
    let alpha = clamp(rate, 0.0, 0.5);
    let f = face_n(s, k);
    if (f.w >= FREE_FACE) { return s; }
    let h = sqrt(max(dot(f.xyz, stretched(s, f.xyz)) / sh_det(s), 0.0));
    var out = grow_along(s, f.xyz, -alpha);
    out.d = vec4<f32>(out.d.xyz - alpha * h * f.xyz, out.d.w);
    let near = dot(f.xyz, out.d.xyz) + (1.0 - alpha) * h;
    if (near <= f.w) {
        if (k == 0u) { out.f.w = 1.0e30; } else { out.g.w = 1.0e30; }
    }
    return out;
}

// ---- The sky (mirrors geno_sim::canopy).

const FOUR_THIRDS_PI = 4.1887903;

// Length of one lattice step along a sky direction, by how many sideways steps are not zero.
fn step_length(sideways: i32) -> f32 {
    return select(select(1.7320508, 1.4142135, sideways == 1), 1.0, sideways == 0);
}

// Where a point lies along each axis of the sky, in voxels, voxel centres on whole numbers
// (mirrors Lattice::coords).
fn sky_coords(at: vec3<f32>) -> vec3<f32> {
    let mid = f32(P.sky_g1 / 2u);
    let a = vec3<f32>(P.sky_ax, P.sky_ay, P.sky_az);
    let u = vec3<f32>(P.sky_ux, P.sky_uy, P.sky_uz);
    let b = vec3<f32>(P.sky_bx, P.sky_by, P.sky_bz);
    return vec3<f32>(
        (at.x * a.x + at.y * a.y + at.z * a.z) * P.sky_inv_width + mid - 0.5,
        (at.x * u.x + at.y * u.y + at.z * u.z) * P.sky_inv_width + mid - 0.5,
        (at.x * b.x + at.y * b.y + at.z * b.z) * P.sky_inv_width + mid - 0.5);
}

// One of the eight voxels around a point at `c` (k: bit a set for the upper voxel along axis a),
// and how much of the point it takes (mirrors Lattice::corners).
struct Corner { v: vec3<i32>, w: f32 }

fn sky_corner(c: vec3<f32>, k: u32) -> Corner {
    let top = i32(P.sky_g1) - 1;
    let f = floor(c);
    let frac = c - f;
    let pick = vec3<u32>(k & 1u, (k >> 1u) & 1u, (k >> 2u) & 1u);
    let v = clamp(vec3<i32>(f) + vec3<i32>(pick), vec3<i32>(0), vec3<i32>(top));
    let w = select(vec3<f32>(1.0) - frac, frac, pick == vec3<u32>(1u));
    return Corner(v, w.x * w.y * w.z);
}

fn sky_index(v: vec3<i32>) -> u32 {
    return u32(v.x) + P.sky_g1 * (u32(v.y) + P.sky_g1 * u32(v.z));
}

// Density units a cell of radius r leaves in a voxel that takes w of it (mirrors canopy::deposit).
fn sky_deposit_units(r: f32, w: f32) -> u32 {
    return u32(floor(FOUR_THIRDS_PI * r * r * r * w * P.sky_units + 0.5));
}
