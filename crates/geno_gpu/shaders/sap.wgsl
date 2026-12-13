// One round of the sap along the vessels (mirrors geno_sim::vessels::rounds and
// geno_sim::rules::sap_moves): only what flows between two cells of a vessel, between cells that
// touch as the step says. Run after the grid is built and before the step, `rounds` times: the
// first pass writes what each cell gains into `moved`, the second adds it to the cell.
@group(0) @binding(1) var<storage, read> S: State;
@group(0) @binding(2) var<storage, read> pos: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read> spos: array<vec4<f32>>;
@group(0) @binding(5) var<storage, read> shid: array<Tagged>;
@group(0) @binding(6) var<storage, read> offsets: array<u32>;
@group(0) @binding(9) var<storage, read> shape: array<Shape>;
@group(0) @binding(10) var<storage, read> sshape: array<Shape>;
@group(0) @binding(14) var<storage, read> life: array<Life>;
@group(0) @binding(15) var<storage, read_write> life_rw: array<Life>;
@group(0) @binding(16) var<storage, read_write> moved: array<f32>;

@compute @workgroup_size(256)
fn sap_round(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= S.count) { return; }
    let mine = life[i];
    var gained = 0.0;
    if (P.sugar_flow * mine.d.y > 0.0) {
        let pi = pos[i];
        let si = shape[i];
        let vi = pi.w * pi.w * pi.w;
        let si_sugar = mine.d.x / (1.0 + P.vein_loads * mine.d.y);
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
                        let theirs = life[t.id];
                        let passes = P.sugar_flow * min(mine.d.y, theirs.d.y);
                        if (passes <= 0.0) { continue; }
                        let q = spos[k];
                        let sq = sshape[k];
                        let dv = pi.xyz - q.xyz;
                        let d2 = dot(dv, dv);
                        let far = P.reach * pair_bound(si, sq, i < t.id);
                        if (d2 >= far * far || d2 <= 1e-12) { continue; }
                        let d = sqrt(d2);
                        let u = dv / d;
                        if (d >= P.reach * pair_reach(si, sq, u, i < t.id).z) { continue; }
                        let vj = q.w * q.w * q.w;
                        let level = 2.0 * vi * vj / (vi + vj);
                        let sj_sugar = theirs.d.x / (1.0 + P.vein_loads * theirs.d.y);
                        gained += passes * (sj_sugar / vj - si_sugar / vi) * level;
                    }
                }
            }
        }
    }
    moved[i] = gained;
}

@compute @workgroup_size(256)
fn sap_apply(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= S.count) { return; }
    life_rw[i].d.x += moved[i];
}
