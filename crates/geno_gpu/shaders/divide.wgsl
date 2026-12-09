// Division on the GPU: engage the ready cells and grow their plates, flag the cells whose plate
// reached their wall, (prefix sum in scan.wgsl gives each one its
// rank), write the daughters at `count + rank`, then update the count and the indirect dispatch.
@group(0) @binding(1) var<storage, read_write> S: State;
@group(0) @binding(2) var<storage, read_write> pos: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> hh: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> flags: array<u32>;
@group(0) @binding(5) var<storage, read> rank: array<u32>;
@group(0) @binding(6) var<storage, read_write> indirect: array<u32>;
@group(0) @binding(7) var<storage, read_write> shape: array<Shape>;
@group(0) @binding(8) var<storage, read_write> pin: array<vec4<f32>>;
// Youth, skin and stress felt (see Life): all go to the daughter.
@group(0) @binding(9) var<storage, read_write> life: array<Life>;

fn mix(v: u32) -> u32 {
    var x = v;
    x ^= x >> 16u;
    x *= 0x7feb352du;
    x ^= x >> 15u;
    x *= 0x846ca68bu;
    x ^= x >> 16u;
    return x;
}

fn hash(seed: u32, id: u32, salt: u32) -> u32 {
    return mix(seed ^ mix(id ^ mix(salt)));
}

fn unit(h: u32) -> f32 {
    return f32(h >> 8u) * (1.0 / 16777216.0);
}

fn axis(id: u32, epoch: u32) -> vec3<f32> {
    let salt = 16u + epoch * 4u;
    let v = vec3<f32>(unit(hash(P.seed, id, salt)), unit(hash(P.seed, id, salt + 1u)), unit(hash(P.seed, id, salt + 2u))) * 2.0 - 1.0;
    let d2 = max(dot(v, v), 1e-6);
    return v * (1.0 / sqrt(d2));
}

// Engagement and plate (mirrors rules::divide): a young cell that is ready settles its plane and
// starts a plate; an engaged cell grows its plate and is flagged once the plate reaches its wall.
// Only cell i is written.
@compute @workgroup_size(256)
fn flag(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= arrayLength(&flags)) { return; }
    var f = 0u;
    if (i < S.count) {
        let s = shape[i];
        if (s.d.w < 0.0) {
            // 1.001 = geno_sim::params::LENGTH_MARGIN, 0.5 = geno_sim::params::YOUNG.
            let ready = pos[i].w >= P.r_div || longest(s) >= P.r_div * P.max_half_length * 1.001;
            if (life[i].a.x > 0.5 && ready) {
                let v = long_axis(s, axis(i, S.epoch));
                shape[i].d.w = 0.0;
                shape[i].e = vec4<f32>(v * (1.0 / sqrt(max(dot(v, v), 1e-24))), s.e.w);
            }
        } else {
            let plate = s.d.w + P.plate_speed;
            if (plate < rim(s, s.e.xyz)) {
                shape[i].d.w = plate;
            } else {
                f = 1u;
            }
        }
    }
    flags[i] = f;
}

// A face of the mother seen from a daughter moved by delta, kept while it still cuts her
// ellipsoid (w above FREE_FACE: dropped).
fn inherited(daughter: Shape, f: vec4<f32>, delta: vec3<f32>) -> vec4<f32> {
    if (f.w >= FREE_FACE) { return f; }
    let w = f.w - dot(f.xyz, delta);
    if (w < reach_round(daughter, f.xyz)) { return vec4<f32>(f.xyz, w); }
    return vec4<f32>(0.0, 0.0, 0.0, 1.0e30);
}

// The half of cell (m, s) on the `side` of its plate of normal d (mirrors rules::half).
struct Half { at: vec3<f32>, s: Shape }

fn half(m: vec4<f32>, s: Shape, d: vec3<f32>, side: f32) -> Half {
    let toward = side * d;
    let far = 0.5 * reach(s, toward);
    let delta = toward * far;
    var out = s;
    out.d = vec4<f32>(s.d.xyz - delta, -1.0);
    out.c.z = 0.5 * s.c.z;
    // The new face first, then the first face of the mother it still touches.
    out.f = vec4<f32>(-side * d, far);
    out.g = vec4<f32>(0.0, 0.0, 0.0, 1.0e30);
    let f0 = inherited(out, s.f, delta);
    let f1 = inherited(out, s.g, delta);
    if (f0.w < FREE_FACE) { out.g = f0; } else if (f1.w < FREE_FACE) { out.g = f1; }
    return Half(m.xyz + delta, out);
}

@compute @workgroup_size(256)
fn apply(@builtin(global_invocation_id) g: vec3<u32>) {
    let i = g.x;
    if (i >= S.count) { return; }
    if (flags[i] == 0u) { return; }
    let j = S.count + rank[i];
    let s = shape[i];
    if (j >= P.capacity) {
        // No room: the plate waits at the wall.
        shape[i].d.w = s.d.w + P.plate_speed;
        return;
    }
    let m = pos[i];
    let d = s.e.xyz;
    let a = half(m, s, d, -1.0);
    let b = half(m, s, d, 1.0);
    let h = hh[i] * 0.5;
    pos[i] = vec4<f32>(a.at, radius_cut(a.s));
    pos[j] = vec4<f32>(b.at, radius_cut(b.s));
    shape[i] = a.s;
    shape[j] = b.s;
    hh[i] = h;
    hh[j] = h;
    pin[j] = pin[i];
    // The new wall carries pumps on both its faces at first (mirrors rules::divide).
    if (P.pin_plate > 0.0) {
        let q = pin[i];
        pin[i] = vec4<f32>((1.0 - P.pin_plate) * q.xyz + P.pin_plate * d, q.w);
        pin[j] = vec4<f32>((1.0 - P.pin_plate) * q.xyz - P.pin_plate * d, q.w);
    }
    life[j] = life[i];
}

@compute @workgroup_size(1)
fn finalize() {
    let last = arrayLength(&flags) - 1u;
    let count = min(S.count + rank[last] + flags[last], P.capacity);
    S.count = count;
    S.epoch += 1u;
    indirect[0] = (count + 255u) / 256u;
    indirect[1] = 1u;
    indirect[2] = 1u;
}
