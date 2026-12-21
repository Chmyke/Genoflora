// One step for every cell: gather neighbours (no float atomics), mechanics, hormone diffusion and
// pumping, growth, turning of the growth direction, moving of the pumps. Reads the current buffers, writes the next ones.
// Mirrors geno_sim::rules::{interact, finish}.
@group(0) @binding(1) var<storage, read> S: State;
@group(0) @binding(2) var<storage, read> pos: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> hh: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read> spos: array<vec4<f32>>;
@group(0) @binding(5) var<storage, read> shid: array<Tagged>;
@group(0) @binding(6) var<storage, read> offsets: array<u32>;
@group(0) @binding(7) var<storage, read_write> pos_out: array<vec4<f32>>;
@group(0) @binding(8) var<storage, read_write> hh_out: array<vec4<f32>>;
@group(0) @binding(9) var<storage, read> shape: array<Shape>;
@group(0) @binding(10) var<storage, read> sshape: array<Shape>;
@group(0) @binding(11) var<storage, read_write> shape_out: array<Shape>;
// Pump polarity (xyz; w: light received, display only), read by cell id: neighbours are looked up unsorted.
@group(0) @binding(12) var<storage, read> pin: array<vec4<f32>>;
@group(0) @binding(13) var<storage, read_write> pin_out: array<vec4<f32>>;
// Youth, skin and stress felt (see Life). Read by cell id, like the pumps.
@group(0) @binding(14) var<storage, read> life: array<Life>;
@group(0) @binding(15) var<storage, read_write> life_out: array<Life>;
// The far tissue of the plant, direction by direction then voxel by voxel (sky.wgsl).
@group(0) @binding(16) var<storage, read> sky_tissue: array<u32>;

// What the cell measures near it (mirrors canopy::Near): how much of each ray runs inside its
// near neighbours, and the tissue they leave in the far count it reads, direction by direction
// then read voxel by read voxel.
var<private> crossed: array<f32, 9>;
var<private> hidden: array<f32, 72>;
var<private> reads: array<Corner, 8>;

// Length of the ray from `at` along the unit `ray` that lies inside the cell at `q`, ahead of
// `at` (mirrors canopy::chord).
fn chord(at: vec3<f32>, q: vec4<f32>, s: Shape, ray: vec3<f32>) -> f32 {
    let wall = P.reach;
    let rel = at - q.xyz;
    let o = rel - s.d.xyz;
    let nu = times_n(s, ray);
    let a = dot(ray, nu);
    let b = dot(o, nu);
    let cc = dot(o, times_n(s, o)) - wall * wall;
    let disc = b * b - a * cc;
    if (disc <= 0.0) { return 0.0; }
    let root = sqrt(disc);
    var t1 = (-b - root) / a;
    var t2 = (-b + root) / a;
    for (var k = 0u; k < 2u; k++) {
        let f = face_n(s, k);
        if (f.w < FREE_FACE) {
            let along = dot(ray, f.xyz);
            let room = f.w - dot(rel, f.xyz);
            if (along > 0.0) {
                t2 = min(t2, room / along);
            } else if (along < 0.0) {
                t1 = max(t1, room / along);
            } else if (room < 0.0) {
                return 0.0;
            }
        }
    }
    return max(t2 - max(t1, 0.0), 0.0);
}

// The direction along which voxel u lies on the line up from voxel v, at least two steps above
// it, or -1 (mirrors canopy::on_line).
fn on_line(v: vec3<i32>, u: vec3<i32>) -> i32 {
    let rise = u.y - v.y;
    if (rise < 2) { return -1; }
    let sx = u.x - v.x;
    let sz = u.z - v.z;
    if (sx % rise != 0 || sz % rise != 0 || abs(sx / rise) > 1 || abs(sz / rise) > 1) { return -1; }
    return (sz / rise + 1) * 3 + sx / rise + 1;
}

// Measures the cell at q as far as it lies near the cell at `at` (mirrors Near::add).
fn measure_near(at: vec3<f32>, q: vec4<f32>, s: Shape) {
    let v = q.xyz - at;
    let d2 = v.x * v.x + v.y * v.y + v.z * v.z;
    let fade = q.w;
    let far = P.sky_near + fade;
    if (d2 >= far * far) { return; }
    let share = min((far - sqrt(d2)) / fade, 1.0);
    let span = P.reach * bound(s);
    for (var k = 0u; k < 9u; k++) {
        let ray = P.sky_rays[k].xyz;
        let along = v.x * ray.x + v.y * ray.y + v.z * ray.z;
        if (along > -span && d2 - along * along < span * span) {
            crossed[k] += share * chord(at, q, s, ray);
        }
    }
    let c = sky_coords(q.xyz);
    if (sky_corner(c, 7u).v.y < reads[0].v.y + 2) { return; }
    for (var n = 0u; n < 8u; n++) {
        let u = sky_corner(c, n);
        let units = share * f32(sky_deposit_units(q.w, u.w));
        for (var r = 0u; r < 8u; r++) {
            let k = on_line(reads[r].v, u.v);
            if (k >= 0) { hidden[u32(k) * 8u + r] += units; }
        }
    }
}

// The share of the light of an open sky that reaches the cell (mirrors canopy::Sky::open).
fn open_sky() -> f32 {
    let voxels = P.sky_g1 * P.sky_g1 * P.sky_g1;
    var sum = 0.0;
    for (var k = 0u; k < 9u; k++) {
        let dx = i32(k % 3u) - 1;
        let dz = i32(k / 3u) - 1;
        var seen = 0.0;
        for (var r = 0u; r < 8u; r++) {
            let beyond = f32(sky_tissue[k * voxels + sky_index(reads[r].v)]);
            seen += reads[r].w * (beyond - hidden[k * 8u + r]);
        }
        let far = P.sky_far_depth * step_length(abs(dx) + abs(dz)) * seen;
        sum += exp(-(P.sky_near_depth * crossed[k] + far));
    }
    return sum / 9.0;
}
// How squarely each cell's pumps face the neighbours it has now (facing.wgsl), by cell id.
@group(0) @binding(17) var<storage, read> facing_now: array<f32>;

// The gap from face fk of cell (pi) to the face of neighbour (sq at q) that answers it, nearest
// first; y is 1 when one does (mirrors rules::meet_faces).
fn meet(fk: vec4<f32>, sq: Shape, pi: vec4<f32>, q: vec4<f32>, d2: f32, dv: vec3<f32>) -> vec2<f32> {
    var best = vec2<f32>(0.0);
    if (fk.w >= FREE_FACE) { return best; }
    let ahead = dot(-dv, fk.xyz);
    let aside = d2 - ahead * ahead;
    let wide = pi.w + q.w;
    if (aside > wide * wide) { return best; }
    for (var l = 0u; l < 2u; l++) {
        let fl = face_n(sq, l);
        if (fl.w >= FREE_FACE || dot(fk.xyz, fl.xyz) >= -0.99) { continue; }
        let gap = (dot(fk.xyz, q.xyz) - fl.w) - (dot(fk.xyz, pi.xyz) + fk.w);
        if (abs(gap) > 0.25 * pi.w) { continue; }
        if (best.y == 0.0 || abs(gap) < abs(best.x)) { best = vec2<f32>(gap, 1.0); }
    }
    return best;
}

@compute @workgroup_size(256)
fn step(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= S.count) { return; }
    let pi = pos[i];
    let si = shape[i];
    let hi = hh[i];
    let vi = pi.w * pi.w * pi.w;
    let c = vec3<i32>(cell_coord(pi.xyz));
    let top = i32(P.g1) - 1;
    var disp = vec3<f32>(0.0);
    var spread = vec4<f32>(0.0);
    var pumped = 0.0;
    var facing = 0.0;
    var flux = vec3<f32>(0.0);
    // The part of that flow that leaves the cell (mirrors Gathered::leaving).
    var leaves = vec3<f32>(0.0);
    // Sugar passed in from the neighbours, minus what passes out (mirrors Gathered::sugar).
    var sugar_in = 0.0;
    var repressed = 0.0;
    var richer = vec3<f32>(0.0);
    var richness = 0.0;
    var around = vec3<f32>(0.0);
    var neighbours = 0.0;
    var squeeze = 0.0;
    // How far the neighbours within reach moved at their last step (mirrors Gathered::slid).
    var slid = vec3<f32>(0.0);
    // What the neighbours do to the cell, direction by direction (mirrors Gathered::press):
    // xx, yy, zz then xy, xz, yz.
    var press_d = vec3<f32>(0.0);
    var press_o = vec3<f32>(0.0);
    let qi = pin[i].xyz;
    let mine = life[i];
    let ski = mine.a.y;
    // Stress felt: xx, yy, zz then xy, xz, yz, and how the neighbours differ (mirrors
    // Gathered::shared).
    let felt_d = vec3<f32>(mine.a.z, mine.a.w, mine.b.x);
    let felt_o = mine.b.yzw;
    var shared_d = vec3<f32>(0.0);
    var shared_o = vec3<f32>(0.0);
    // Gap to the face of a neighbour that answers each flat face of the cell (mirrors
    // Gathered::face_gap and face_met).
    var gap0 = 0.0;
    var met0 = 0.0;
    var gap1 = 0.0;
    var met1 = 0.0;
    let cut_i = is_cut(si);
    let ci = sky_coords(pi.xyz);
    for (var r = 0u; r < 8u; r++) { reads[r] = sky_corner(ci, r); }
    for (var z = max(c.z - 1, 0); z <= min(c.z + 1, top); z++) {
        for (var y = max(c.y - 1, 0); y <= min(c.y + 1, top); y++) {
            for (var x = max(c.x - 1, 0); x <= min(c.x + 1, top); x++) {
                let cell = cell_index(vec3<u32>(vec3<i32>(x, y, z)));
                let e = offsets[cell + 1u];
                for (var k = offsets[cell]; k < e; k++) {
                    let t = shid[k];
                    if (t.id == i) { continue; }
                    let q = spos[k];
                    let sq = sshape[k];
                    let dv = pi.xyz - q.xyz;
                    let d2 = dot(dv, dv);
                    measure_near(pi.xyz, q, sq);
                    let far = P.reach * pair_bound(si, sq, i < t.id);
                    if (d2 >= far * far || d2 <= 1e-12) { continue; }
                    let d = sqrt(d2);
                    let u = dv / d;
                    // The walls that answer each other (mirrors rules::meet_faces).
                    if (cut_i && is_cut(sq)) {
                        let m0 = meet(si.f, sq, pi, q, d2, dv);
                        if (m0.y > 0.0 && (met0 == 0.0 || abs(m0.x) < abs(gap0))) { gap0 = m0.x; met0 = 1.0; }
                        let m1 = meet(si.g, sq, pi, q, d2, dv);
                        if (m1.y > 0.0 && (met1 == 0.0 || abs(m1.x) < abs(gap1))) { gap1 = m1.x; met1 = 1.0; }
                    }
                    // Each cell reaches toward the other (mirrors interact).
                    // Worked out alike on both sides of the pair (pair_reach).
                    let ext = pair_reach(si, sq, u, i < t.id);
                    let rs = ext.z;
                    let near = P.reach * rs;
                    if (d >= near) { continue; }
                    let s = rs - d;
                    let sticking = min(-s, near - d);
                    var f = P.mob_rep * s;
                    if (s <= 0.0) { f = -P.mob_adh * sticking; }
                    let coef = f / d;
                    disp += coef * dv;
                    let push = coef * d;
                    press_d += push * u * u;
                    press_o += push * vec3<f32>(u.x * u.y, u.x * u.z, u.y * u.z);
                    let theirs = life[t.id];
                    around += u;
                    neighbours += 1.0;
                    squeeze += max(s, 0.0);
                    slid += theirs.f.xyz;
                    shared_d += vec3<f32>(theirs.a.z, theirs.a.w, theirs.b.x) - felt_d;
                    shared_o += theirs.b.yzw - felt_o;
                    let vj = q.w * q.w * q.w;
                    let level = 2.0 * vi * vj / (vi + vj);
                    var gap = (t.h / vj - hi / vi) * level;
                    // The skin takes auxin up from the walls (mirrors interact).
                    if (P.skin_takes > 0.0) {
                        gap.x = (t.h.x / vj / (1.0 + P.skin_takes * theirs.a.y) - hi.x / vi / (1.0 + P.skin_takes * ski)) * level;
                    }
                    spread += gap;
                    repressed += (theirs.c.z / vj - mine.c.z / vi) * level;
                    // Sugar levels out through the walls, fast between two cells of a vessel
                    // (mirrors vessels::sugar_passes).
                    sugar_in += (P.sugar_spread + P.sugar_flow * min(mine.d.y, theirs.d.y))
                        * (theirs.d.x / (1.0 + P.vein_loads * theirs.d.y) / vj
                            - mine.d.x / (1.0 + P.vein_loads * mine.d.y) / vi) * level;
                    let qj = pin[t.id].xyz;
                    // A cell cannot send more than it holds (mirrors rules::interact).
                    // Under the skin it carries pumps as far as it answers auxin (mirrors rules::carries).
                    var carry_i = 1.0;
                    var carry_j = 1.0;
                    if (P.pin_half > 0.0) {
                        // ...and as far as the relay lets it answer (mirrors rules::answering).
                        let wi = hi.w / vi;
                        let wj = t.h.w / vj;
                        let ai = max(hi.x / vi, 0.0) * (1.0 - P.relay_dulls * wi / (P.relay_half + wi));
                        let aj = max(t.h.x / vj, 0.0) * (1.0 - P.relay_dulls * wj / (P.relay_half + wj));
                        // The skin carries them all (mirrors rules::carries).
                        carry_i = ski + (1.0 - ski) * ai / (P.pin_half + ai);
                        carry_j = theirs.a.y + (1.0 - theirs.a.y) * aj / (P.pin_half + aj);
                    }
                    // A cell of a vessel carries more pumps (mirrors vessels::pumps).
                    let faced = max(-dot(qi, u), 0.0) * carry_i * (1.0 + P.vein_pumps * mine.d.y);
                    let moved = t.h.x * (max(dot(qj, u), 0.0) * carry_j * (1.0 + P.vein_pumps * theirs.d.y))
                        / max(P.polar * facing_now[t.id] / SEND, 1.0)
                        - hi.x * faced / max(P.polar * facing_now[i] / SEND, 1.0);
                    facing += faced;
                    pumped += moved;
                    // Steeply toward the neighbour that holds more (mirrors rules::steep_pull).
                    var cj = t.h.x / vj;
                    if (P.pin_steep > 0.0) {
                        cj = exp(min(P.pin_steep * (t.h.x / vj - hi.x / vi), 30.0));
                    }
                    richer -= cj * u;
                    richness += cj;
                    let sent = P.diffusion * gap.x + P.polar * moved;
                    flux += sent * u;
                    leaves += min(sent, 0.0) * u;
                }
            }
        }
    }
    let lit = light(pi.xyz) * open_sky();
    // By its cytoplasm, no more than a cell of dividing size holds as far as made_cytoplasm says
    // (mirrors rules::cytoplasm).
    let cytoplasm = vi - P.made_cytoplasm * max(vi - P.r_div * P.r_div * P.r_div, 0.0);
    let made = (P.production + P.light_production * lit + P.young_production * mine.a.x) * cytoplasm;
    // Auxin switches on its own breakdown (mirrors finish).
    let dose = hi.x / vi;
    let burnt = P.burn * hi.x * dose / (P.burn_half + dose);
    let auxin = hi.x + P.diffusion * spread.x + P.polar * pumped + made - P.decay * hi.x - burnt;
    // Made where light reaches the cell, as far as ck_skin says only by young skin (mirrors finish).
    let maker = 1.0 - P.ck_skin + P.ck_skin * ski * mine.a.x;
    // A meristematic cell makes its own, too (mirrors finish, Params::stm_ck).
    let cytokinin = hi.y + P.ck_diffusion * spread.y + P.ck_light * lit * vi * maker - P.ck_decay * hi.y
        + P.stm_ck * mine.c.x * vi;
    let ca = hi.x / vi;
    let cc = hi.y / vi;
    let cw = hi.w / vi;
    // The relay a cell holds lifts its brakes on cytokinin (mirrors rules::ck_call).
    // As a switch: the dose counts at the power `relay_steep`.
    let frees = pow(P.relay_frees, P.relay_steep);
    // Auxin lifts them too (MONOPTEROS), in proportion to what the cell holds.
    let brakes = frees / (frees + pow(max(cw, 0.0), P.relay_steep)) / (1.0 + P.auxin_lifts * max(ca, 0.0));
    let ck_heard = P.ck_half * (1.0 + P.ck_brake * brakes);
    let hears = cc / (ck_heard + cc);
    // The relay holds down what a cell does in answer to auxin (mirrors finish).
    let told = cw / (P.relay_half + cw);
    let answering = 1.0 - P.relay_dulls * told;
    let ck_push = hears * (P.ck_block / (P.ck_block + ca * answering));
    // The seed reserve, then sugar, feeds growth and keeps young (mirrors finish).
    let cr = mine.d.x / vi;
    let fill = cr / (P.reserve_half + cr);
    // Sugar wakes only a meristematic cell: its identity when it has one apart from youth
    // (mirrors sugar::wakes).
    let on = P.identity_rate > 0.0;
    var meristematic = mine.a.x;
    if (on) { meristematic = mine.c.x; }
    // In a shoot tip, only with auxin (mirrors sugar::with_auxin).
    let with_auxin = 1.0 - P.tor_auxin + P.tor_auxin * max(ca, 0.0) / (P.tor_auxin_half + max(ca, 0.0));
    let fed = fill * (1.0 - P.tor_young + P.tor_young * meristematic) * with_auxin;
    let drive = ca / (P.half_sat + ca) + ck_push + fed + mine.c.y;
    // Soil: solid friction on the move, and push-back on walls pressing on it (mirrors finish).
    let soil = soil_share(pi.xyz);
    var exposed = 1.0;
    if (neighbours > 0.0) { exposed = sqrt(dot(around, around)) / neighbours; }
    // Skin, as an identity (mirrors rules::skin): inner cells read exactly none.
    var skin = 1.0;
    if (neighbours >= 2.0) {
        skin = sqrt(max((dot(around, around) - neighbours) / (neighbours * neighbours - neighbours), 0.0));
    }
    // Relay made where cytokinin calls, restraint signal made by the skin that holds relay.
    let reading = ck_push * (P.restraint_half / (P.restraint_half + hi.z / vi));
    // Only a meristematic cell switches the relay on, and sugar calls it too through TOR (mirrors
    // finish and sugar::calls).
    // Read on youth, or on the meristem identity as far as relay_identity says.
    let state = mine.a.x + P.relay_identity * (mine.c.x - mine.a.x);
    let competent = (1.0 - P.relay_young + P.relay_young * state) * (1.0 - P.relay_inner * ski);
    var induced = reading;
    if (P.tor_relay > 0.0) { induced = min(reading + P.tor_relay * fill, 1.0); }
    if (P.tor_gates > 0.0) { induced = induced * (1.0 - P.tor_gates + P.tor_gates * fill); }
    // Under the skin, the repressor it sends keeps the relay from being made (mirrors finish).
    var kept = 1.0;
    if (P.skin_represses > 0.0) { kept = P.repress_half / (P.repress_half + mine.c.z / vi); }
    let relay = hi.w + P.relay_diffusion * spread.w + P.relay_made * induced * competent * vi * kept - P.relay_decay * hi.w;
    let repressor = mine.c.z + P.repress_diffusion * repressed + P.skin_represses * ski * vi - P.repress_decay * mine.c.z;
    // Less restraint where the relay is richest (mirrors centre::makes_restraint).
    let restraint = hi.z + P.restraint_diffusion * spread.z
        + P.restraint_made * told * (1.0 - P.restraint_dual * told) * skin * vi - P.restraint_decay * hi.z;
    hh_out[i] = vec4<f32>(auxin, cytokinin, restraint, relay);
    let held = max(1.0 - P.soil_grip * soil * exposed / max(sqrt(dot(disp, disp)), 1e-12), 0.0);
    let free = max(1.0 - P.squeeze_hold * squeeze / pi.w, 0.0);
    let slowed = free / (1.0 + P.soil_hardness * soil * exposed);
    // Walls under the skin soften where auxin is answered (mirrors finish).
    let peak = pow(max(ca, 0.0), P.bud_steep);
    let switched = peak / (pow(P.bud_half, P.bud_steep) + peak);
    let soft = 1.0 + P.wall_soft * (1.0 - ski) * switched * hears * answering;
    var even = max(min(pi.w + P.growth * min(drive, 1.0) * slowed * soft, P.r_div), pi.w);
    let old = sh_dir(si);
    // Away from the way the cell feels stretched the most, and within the skin as far as the cell
    // is skin (mirrors finish).
    let eased = vec3<f32>(
        felt_d.x * old.x + felt_o.x * old.y + felt_o.y * old.z,
        felt_o.x * old.x + felt_d.y * old.y + felt_o.z * old.z,
        felt_o.y * old.x + felt_o.z * old.y + felt_d.z * old.z);
    let a0 = old + P.stress_align * eased;
    let outward = around / max(sqrt(dot(around, around)), 1e-12);
    let a1 = a0 - (ski * dot(a0, outward)) * outward;
    let len_a = sqrt(dot(a1, a1));
    var a = old;
    if (len_a > 1e-6) { a = a1 / len_a; }
    // Walls that harden: a mature cell stretches past the dividing length (mirrors finish).
    let walls = P.wall_hardens > 0.0;
    var limit = P.max_half_length;
    var yields = 1.0;
    if (walls) {
        limit = P.max_half_length + max(P.wall_longest - P.max_half_length, 0.0) * (1.0 - mine.a.x);
        yields = 1.0 - mine.c.w;
    }
    let room = max(1.0 - longest(si) / (P.r_div * limit), 0.0);
    // Light holds the lengthening back (mirrors finish).
    // In the dark, PIFs let a cell stretch even with little auxin (mirrors finish).
    var heard_e = ca / (P.e_half + ca);
    heard_e = heard_e + P.pif_stretch * (1.0 - lit) * (1.0 - heard_e);
    var eps = P.elong * heard_e * (P.e_block / (P.e_block + ca)) * room * slowed * (1.0 + P.dark_stretch * (1.0 - lit)) * soft * yields;
    // Growth is paid in sugar: only as far as the cell can pay (mirrors sugar::afford).
    if (P.growth_cost > 0.0) {
        let wanted = even * even * even * (1.0 + eps) - vi;
        let cost = P.growth_cost * wanted;
        var paid = 1.0;
        if (cost > mine.d.x) { paid = max(mine.d.x / cost, 0.0); }
        even = pi.w + (even - pi.w) * paid;
        eps *= paid;
    }
    var grown = with_dir(grow_along(grow_even(si, even / pi.w), a, eps), a);
    grown.c.w = facing;
    let r = even * pow(1.0 + eps, 1.0 / 3.0);
    var moving = held * disp;
    // Glued cells do not slide past their neighbours (mirrors finish).
    if (P.slide_drag > 0.0 && neighbours > 0.0) {
        moving += P.slide_drag * (slid / neighbours - moving);
    }
    var at = pi.xyz + moving;
    // Flat faces: pressed ones meet halfway, free ones round off; the volume is kept, and a cell
    // left with no face is centred on its ellipsoid again (mirrors rules::settle_faces).
    if (is_cut(grown)) {
                // A wall never passes the position of its cell; pressed or not, the cell rounds off behind
        // its face (mirrors rules::settle_faces).
        if (grown.f.w < FREE_FACE) {
            if (met0 > 0.0) { grown.f.w = max(grown.f.w + 0.5 * gap0, 0.05 * r); }
            grown = round_off(grown, 0u, P.face_relax);
        }
        if (grown.g.w < FREE_FACE) {
            if (met1 > 0.0) { grown.g.w = max(grown.g.w + 0.5 * gap1, 0.05 * r); }
            grown = round_off(grown, 1u, P.face_relax);
        }
        grown = conserve(grown, 4.0 / 3.0 * PI * r * r * r);
        if (!is_cut(grown)) {
            at += grown.d.xyz;
            grown.d = vec4<f32>(0.0, 0.0, 0.0, grown.d.w);
        }
    }
    shape_out[i] = grown;
    pos_out[i] = vec4<f32>(at, r);
    var moved = vec3<f32>(0.0);
    if (P.slide_drag > 0.0) { moved = at - pi.xyz; }
    // Pumps: toward richer neighbours, along the flow, down (mirrors rules::polarise).
    let follow = ca / (P.pin_switch + ca);
    let uphill = (1.0 - follow) / max(richness, 1e-12);
    // All the flow through the cell, or only what leaves it, as far as `pin_leaves` says.
    var flow = flux;
    if (P.pin_leaves > 0.0) { flow = flux + P.pin_leaves * (leaves - flux); }
    let along = follow / (P.flux_half + sqrt(dot(flow, flow)));
    // Read fairly, even neighbours pull the pumps nowhere; the skin holds no heavy grains.
    let fair = P.pin_fair * richness / max(neighbours, 1.0);
    // Heavy grains form where auxin peaks (mirrors rules::polarise).
    var grains = 1.0;
    if (P.statolith_half > 0.0) {
        grains = ca / (P.statolith_half + ca);
    }
    let down = P.gravisense * grains * max(1.0 - P.grav_skin * skin, 0.0);
    // Inside the plant, toward the root end of the cell's own axis; in the skin, toward its shoot
    // end (mirrors rules::polarise).
    let basal = P.pin_axis * (1.0 - ski) - P.skin_axis * ski;
    var goal = uphill * (richer + fair * around) + along * flow + down * vec3<f32>(P.gx, P.gy, P.gz)
        + basal * mine.e.xyz;
    // The skin keeps its pumps off its inner wall (mirrors rules::polarise).
    if (P.skin_flat > 0.0) {
        goal = goal - (min(dot(goal, outward), 0.0) * P.skin_flat * ski) * outward;
    }
    // Pumps that hold their place only leave their side as far as they are pulled.
    let leaving = 1.0 - P.pin_hold + P.pin_hold * sqrt(dot(goal, goal));
    let n = qi + P.pin_rate * (goal - leaving * qi);
    let len = sqrt(dot(n, n));
    var keep = 1.0;
    if (len > 1.0) { keep = 1.0 / len; }
    // w keeps the light received, for display only.
    pin_out[i] = vec4<f32>(n * keep, lit);
    // Youth: toward what the auxin calls for (mirrors finish).
    // Only as far as the cell is meristematic: by its identity apart from youth, or, without one,
    // by its youth itself (mirrors finish, fate::competence and fate::identity).
    var held_in = 1.0;
    if (on) {
        held_in = mine.c.x;
    } else if (P.commit_steep > 0.0) {
        let yc = pow(max(mine.a.x, 0.0), P.commit_steep);
        held_in = yc / (pow(P.commit_half, P.commit_steep) + yc);
    }
    var calls = min(ca / (P.youth_half + ca) + told + fed + mine.c.y, 1.0) * held_in;
    // A new organ that leaves the meristem is kept young by its own genes (mirrors finish).
    if (on && P.bud_leaves > 0.0) {
        calls = min(min(ca / (P.youth_half + ca) + told + fed, 1.0) * held_in + mine.c.y, 1.0);
    }
    // It holds itself by what keeps it at the cell's pole, g.x (mirrors fate::memory).
    let memory_id = 1.0 - mine.g.x * P.identity_ck * (1.0 - hears)
        - (1.0 - mine.g.x) * P.identity_auxin * (1.0 - ca / (P.youth_half + ca));
    let drive_id = min(min(ca / (P.youth_half + ca) + told + mine.c.y, 1.0) + P.identity_self * memory_id * mine.c.x, 1.0);
    var target_id = drive_id;
    if (P.commit_steep > 0.0) {
        let dc = pow(max(drive_id, 0.0), P.commit_steep);
        target_id = dc / (pow(P.commit_half, P.commit_steep) + dc);
    }
    // A new organ silences the meristem genes (mirrors fate::identity, Params::bud_leaves).
    target_id = target_id * (1.0 - min(P.bud_leaves * mine.c.y + P.organ_silences * mine.f.w, 1.0));
    let meristem = mine.c.x + P.identity_rate * (target_id - mine.c.x);
    // Where it answers as a new organ, the cell may become an organ for good: the same switch
    // with memory, called by its bud (mirrors fate::founds, Params::bud_organ).
    var organ = mine.f.w;
    if (P.bud_organ > 0.0) {
        let drive_o = min(mine.c.y + P.identity_self * 1.0 * mine.f.w, 1.0);
        var target_o = drive_o;
        if (P.commit_steep > 0.0) {
            let dc_o = pow(max(drive_o, 0.0), P.commit_steep);
            target_o = dc_o / (pow(P.commit_half, P.commit_steep) + dc_o);
        }
        organ = mine.f.w + P.bud_organ * (target_o - mine.f.w);
    }
    // A young skin cell switches on a new organ where its auxin peaks (mirrors finish).
    // Only as far as the cell hears cytokinin, and held down by the relay (see `rules::finish`).
    let bud = mine.c.y + P.bud_rate * (ski * mine.a.x * switched * hears * answering - mine.c.y);
    // Skin: an identity taken on where part of the walls faces no cell (mirrors finish).
    let outside = pow(exposed, P.skin_steep);
    let becoming = outside / (pow(P.skin_half, P.skin_steep) + outside);
    // Stress felt: toward what the neighbours do to the cell, evened out with theirs (mirrors
    // finish).
    let now_d = felt_d + (P.stress_memory * (press_d - felt_d) + P.stress_spread * shared_d);
    let now_o = felt_o + (P.stress_memory * (press_o - felt_o) + P.stress_spread * shared_o);
    // Sugar levels out with the neighbours, a lit cell makes it, growth spends it (mirrors finish
    // and sugar::made).
    // The cell becomes a vessel where auxin flows through it (mirrors vessels::becomes).
    let through = sqrt(dot(flux, flux)) / vi;
    // As far as the cell is still young enough (mirrors vessels::vein_competent).
    let vein_competent = 1.0 - P.vein_young + P.vein_young * mine.a.x;
    // What the flow calls for, a switch as far as vein_steep says (mirrors vessels::called).
    var called = through / max(P.vein_half + through, 1.17549435e-38);
    if (P.vein_steep > 0.0) {
        let f = pow(through, P.vein_steep);
        called = f / max(pow(P.vein_half, P.vein_steep) + f, 1.17549435e-38);
    }
    let vein = mine.d.y + P.vein_rate * vein_competent * (called - mine.d.y);
    var sugar = mine.d.x + (sugar_in + P.photo * lit * max(1.0 - (1.0 - P.plastid_young) * mine.a.x, 0.0) * vi);
    if (P.growth_cost > 0.0) { sugar = max(sugar - P.growth_cost * (r * r * r - vi), 0.0); }
    life_out[i] = Life(
        vec4<f32>(
            mine.a.x + P.youth_rate * (calls - mine.a.x),
            ski + P.skin_rate * (becoming - ski),
            now_d.x, now_d.y),
        vec4<f32>(now_d.z, now_o),
        vec4<f32>(meristem, bud, repressor, mine.c.w + P.wall_hardens * ((1.0 - mine.a.x) - mine.c.w)),
        vec4<f32>(sugar, vein, mine.d.zw),
        // The axis follows where the pumps sat, slowly (mirrors rules::follow_axis).
        // e.w is the lineage tag (Cell::origin): kept as it is.
        vec4<f32>(mine.e.xyz + P.axis_rate * (qi - mine.e.xyz), mine.e.w),
        vec4<f32>(moved, organ),
        // g.x is the pole (Cell::shoot): kept as it is.
        mine.g);
}
