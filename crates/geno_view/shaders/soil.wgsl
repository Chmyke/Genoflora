// The sky behind the plant and the soil it stands in, cut open on the side of the camera and a
// little see-through, so that the roots show.

struct View {
    clip: mat4x4<f32>,
    unclip: mat4x4<f32>,
    sun_clip: mat4x4<f32>,
    eye: vec4<f32>,
    ahead: vec4<f32>,
    sun: vec4<f32>,
    cut: vec4<f32>,
    face: vec4<f32>,
}
@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var shade_map: texture_depth_2d;
@group(1) @binding(1) var shade_test: sampler_comparison;
@group(1) @binding(2) var plant: texture_depth_2d;

struct Screen { @builtin(position) at: vec4<f32>, @location(0) uv: vec2<f32> }

@vertex
fn cover(@builtin(vertex_index) v: u32) -> Screen {
    let p = vec2(f32((v << 1u) & 2u), f32(v & 2u)) * 2.0 - 1.0;
    return Screen(vec4(p, 0.0, 1.0), p);
}

fn hash(p: vec3<f32>) -> f32 {
    var q = fract(p * vec3(0.1031, 0.1030, 0.0973));
    q += dot(q, q.yxz + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash(i), hash(i + vec3(1.0, 0.0, 0.0)), u.x), mix(hash(i + vec3(0.0, 1.0, 0.0)), hash(i + vec3(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(hash(i + vec3(0.0, 0.0, 1.0)), hash(i + vec3(1.0, 0.0, 1.0)), u.x), mix(hash(i + vec3(0.0, 1.0, 1.0)), hash(i + vec3(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}
// Clods: distance to the nearest of scattered points, and which one it is.
fn clods(p: vec3<f32>) -> vec2<f32> {
    let i = floor(p);
    var best = vec2(9.0, 0.0);
    for (var x = -1; x <= 1; x++) { for (var y = -1; y <= 1; y++) { for (var z = -1; z <= 1; z++) {
        let c = i + vec3(f32(x), f32(y), f32(z));
        let q = c + vec3(hash(c), hash(c + 17.0), hash(c + 31.0));
        let d = distance(p, q);
        if d < best.x { best = vec2(d, hash(c + 7.0)); }
    } } }
    return best;
}
fn earth(p: vec3<f32>) -> vec3<f32> {
    let big = clods(p * 0.16);
    let small = clods(p * 0.55);
    var c = mix(vec3(0.115, 0.075, 0.05), vec3(0.21, 0.145, 0.095), noise(p * 0.07));
    c *= 0.72 + 0.35 * big.y + 0.3 * small.y;
    c *= 1.15 - 0.45 * smoothstep(0.35, 0.95, big.x) - 0.3 * smoothstep(0.4, 0.95, small.x);
    // A few pale stones.
    if big.y > 0.93 { c = mix(c, vec3(0.38, 0.34, 0.29), smoothstep(0.42, 0.3, big.x)); }
    return c;
}
fn sunlit(p: vec3<f32>) -> f32 {
    let q = view.sun_clip * vec4(p, 1.0);
    let uv = q.xy * vec2(0.5, -0.5) + 0.5;
    if any(uv < vec2(0.0)) || any(uv > vec2(1.0)) { return 1.0; }
    var sum = 0.0;
    let texel = 1.6 / f32(textureDimensions(shade_map).x);
    for (var x = -2; x <= 2; x++) { for (var y = -2; y <= 2; y++) {
        sum += textureSampleCompareLevel(shade_map, shade_test, uv + vec2(f32(x), f32(y)) * texel, q.z);
    } }
    return sum / 25.0;
}

@fragment
fn compose(s: Screen) -> @location(0) vec4<f32> {
    let back = view.unclip * vec4(s.uv, 1.0, 1.0);
    let rd = normalize(back.xyz / back.w - view.eye.xyz);
    let ro = view.eye.xyz;
    let deep = textureLoad(plant, vec2<i32>(s.at.xy), 0);
    var tp = 1e9;
    if deep < 1.0 {
        let q = view.unclip * vec4(s.uv, deep, 1.0);
        tp = distance(q.xyz / q.w, ro);
    }
    // Backdrop: a soft glow behind the plant.
    let glow = exp(-1.6 * dot(s.uv * vec2(0.8, 1.0) - vec2(0.15, 0.1), s.uv * vec2(0.8, 1.0) - vec2(0.15, 0.1)));
    let sky = mix(vec3(0.50, 0.60, 0.62), vec3(0.93, 0.93, 0.86), glow);
    var ts = 1e9;
    var c = vec3(0.0);
    let n = view.face.xyz;
    let tw = (view.face.w - dot(n, ro)) / dot(n, rd);
    if tw > 0.0 && ro.y + rd.y * tw < 0.0 {
        ts = tw;
        let p = ro + rd * tw;
        c = earth(p) * (0.75 + 0.35 * exp(p.y * 0.05)) * mix(1.0, 1.5, smoothstep(-0.9, 0.0, p.y));
    } else if rd.y < 0.0 {
        let t = -ro.y / rd.y;
        let p = ro + rd * t;
        if dot(p, n) < view.face.w {
            ts = t;
            let far = 1.0 - exp(-0.0022 * max(view.face.w - dot(p, n), 0.0));
            c = earth(p) * (0.7 + 1.5 * sunlit(p)) * vec3(1.05, 1.0, 0.92);
            c = mix(c, pow(sky, vec3(2.2)), smoothstep(0.0, 1.0, far * 1.2));
        }
    }
    if ts > 1e8 {
        return vec4(sky, select(0.0, 1.0, tp > 1e8));
    }
    c = pow(c, vec3(1.0 / 2.2));
    if tp > 1e8 { return vec4(c, 1.0); }
    return vec4(c, clamp(1.0 - exp(-(tp - ts) * 0.12), 0.0, 1.0));
}
