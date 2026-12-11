// How squarely the pumps of each cell face the neighbours it has now (mirrors
// geno_sim::rules::facing): summed before the step, so that the step shares what a cell holds
// between the neighbours it has at this step, not those of the step before. Run after the grid
// is built and the sap has moved, just before the step.
@group(0) @binding(1) var<storage, read> S: State;
@group(0) @binding(2) var<storage, read> pos: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read> hh: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read> spos: array<vec4<f32>>;
@group(0) @binding(5) var<storage, read> shid: array<Tagged>;
@group(0) @binding(6) var<storage, read> offsets: array<u32>;
@group(0) @binding(9) var<storage, read> shape: array<Shape>;
@group(0) @binding(10) var<storage, read> sshape: array<Shape>;
@group(0) @binding(12) var<storage, read> pin: array<vec4<f32>>;
@group(0) @binding(14) var<storage, read> life: array<Life>;
@group(0) @binding(16) var<storage, read_write> facing: array<f32>;

@compute @workgroup_size(256)
fn face(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= S.count) { return; }
    let pi = pos[i];
    let si = shape[i];
    let hi = hh[i];
    let vi = pi.w * pi.w * pi.w;
    let qi = pin[i].xyz;
    let mine = life[i];
    let ski = mine.a.y;
    // Under the skin, a cell carries pumps as far as it answers auxin; a vessel carries more
    // (mirrors rules::pumps_toward).
    var carry = 1.0;
    if (P.pin_half > 0.0) {
        let wi = hi.w / vi;
        let ai = max(hi.x / vi, 0.0) * (1.0 - P.relay_dulls * wi / (P.relay_half + wi));
        carry = ski + (1.0 - ski) * ai / (P.pin_half + ai);
    }
    let carried = carry * (1.0 + P.vein_pumps * mine.d.y);
    var faced = 0.0;
    let c = vec3<i32>(cell_coord(pi.xyz));
    let top = i32(P.g1) - 1;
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
                    let far = P.reach * pair_bound(si, sq, i < t.id);
                    if (d2 >= far * far || d2 <= 1e-12) { continue; }
                    let d = sqrt(d2);
                    let u = dv / d;
                    if (d >= P.reach * pair_reach(si, sq, u, i < t.id).z) { continue; }
                    faced += max(-dot(qi, u), 0.0) * carried;
                }
            }
        }
    }
    facing[i] = faced;
}
