// The far tissue of the plant (mirrors geno_sim::canopy::Sky): every cell leaves its volume in
// the eight voxels around it, as integers (the same sum in any order); then one pass per sky
// direction walks each line of voxels along it from the top down and writes, for each voxel, the
// tissue in the voxels at least FAR_FROM steps above it. The last pass empties the density for
// the next step, so no clear is needed.
//
// PERF: the lattice is sized for the largest plant; the sweeps only walk the box that holds the
// tissue this step (`bounds`, voxel coordinates: lowest x, y, z then highest x, y, z). Outside
// it there is no tissue to count and no cell reads.
@group(0) @binding(1) var<storage, read> S: State;
@group(0) @binding(2) var<storage, read> pos: array<vec4<f32>>;
@group(0) @binding(16) var<storage, read_write> density: array<atomic<u32>>;
@group(0) @binding(17) var<storage, read_write> tissue: array<u32>;
@group(0) @binding(18) var<uniform> D: SkyDirection;
@group(0) @binding(19) var<storage, read_write> bounds: array<atomic<u32>, 6>;

// Sideways steps per step up, and which of the nine directions it is (`canopy::direction`).
struct SkyDirection { dx: i32, dz: i32, k: u32, pad: u32 }

const LAST_DIRECTION = 8u;
const NONE = 4294967295u;

var<workgroup> box: array<atomic<u32>, 6>;

@compute @workgroup_size(1)
fn sky_reset() {
    for (var a = 0u; a < 3u; a++) {
        atomicStore(&bounds[a], NONE);
        atomicStore(&bounds[a + 3u], 0u);
    }
}

@compute @workgroup_size(256)
fn sky_deposit(@builtin(global_invocation_id) g: vec3<u32>, @builtin(local_invocation_index) l: u32) {
    if (l < 3u) {
        atomicStore(&box[l], NONE);
        atomicStore(&box[l + 3u], 0u);
    }
    workgroupBarrier();
    let i = g.x;
    if (i < S.count) {
        let q = pos[i];
        let c = sky_coords(q.xyz);
        for (var k = 0u; k < 8u; k++) {
            let corner = sky_corner(c, k);
            atomicAdd(&density[sky_index(corner.v)], sky_deposit_units(q.w, corner.w));
        }
        let low = vec3<u32>(sky_corner(c, 0u).v);
        let high = vec3<u32>(sky_corner(c, 7u).v);
        for (var a = 0u; a < 3u; a++) {
            atomicMin(&box[a], low[a]);
            atomicMax(&box[a + 3u], high[a]);
        }
    }
    workgroupBarrier();
    if (l < 3u) {
        atomicMin(&bounds[l], atomicLoad(&box[l]));
        atomicMax(&bounds[l + 3u], atomicLoad(&box[l + 3u]));
    }
}

@compute @workgroup_size(64)
fn sky_sweep(@builtin(global_invocation_id) gid: vec3<u32>) {
    let g = i32(P.sky_g1);
    let span = 2 * g - 1;
    if (gid.x >= u32(span * span)) { return; }
    let lo = vec3<i32>(i32(atomicLoad(&bounds[0])), i32(atomicLoad(&bounds[1])), i32(atomicLoad(&bounds[2])));
    let hi = vec3<i32>(i32(atomicLoad(&bounds[3])), i32(atomicLoad(&bounds[4])), i32(atomicLoad(&bounds[5])));
    // No cell: the bounds were never lowered.
    if (lo.x > hi.x) { return; }
    let a = i32(gid.x) % span;
    let b = i32(gid.x) / span;
    let sx = select(0, -(g - 1), D.dx < 0);
    let sz = select(0, -(g - 1), D.dz < 0);
    // Where the line lies at the top and at the bottom of the box: it crosses the box only if
    // both its spans meet it.
    let x_top = a + sx - D.dx * (g - 1 - hi.y);
    let x_bottom = a + sx - D.dx * (g - 1 - lo.y);
    let z_top = b + sz - D.dz * (g - 1 - hi.y);
    let z_bottom = b + sz - D.dz * (g - 1 - lo.y);
    if (max(x_top, x_bottom) < lo.x || min(x_top, x_bottom) > hi.x) { return; }
    if (max(z_top, z_bottom) < lo.z || min(z_top, z_bottom) > hi.z) { return; }
    let voxels = P.sky_g1 * P.sky_g1 * P.sky_g1;
    // The tissue in the voxels of the line above this one, and in the one right above (the far
    // count starts two steps up: FAR_FROM).
    var above = 0u;
    var last = 0u;
    for (var y = hi.y; y >= lo.y; y--) {
        let x = a + sx - D.dx * (g - 1 - y);
        let z = b + sz - D.dz * (g - 1 - y);
        if (x < lo.x || x > hi.x || z < lo.z || z > hi.z) {
            last = 0u;
            continue;
        }
        let v = sky_index(vec3<i32>(x, y, z));
        let d = atomicLoad(&density[v]);
        tissue[D.k * voxels + v] = above - last;
        above += d;
        last = d;
        if (D.k == LAST_DIRECTION) { atomicStore(&density[v], 0u); }
    }
}
