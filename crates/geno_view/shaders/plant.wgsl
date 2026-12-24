// Draws each cell as what it is: a rounded body cut flat where it meets each neighbour.

struct View {
    clip: mat4x4<f32>,
    unclip: mat4x4<f32>,
    sun_clip: mat4x4<f32>,
    eye: vec4<f32>,      // w: 1 when the rays are parallel (shadow map)
    ahead: vec4<f32>,    // direction of parallel rays; w: angle one pixel covers
    sun: vec4<f32>,
    cut: vec4<f32>,      // plane hiding what is in front of it: normal, offset; zero when off
    face: vec4<f32>,     // horizontal normal of the soil's cut face, offset
}
struct Cell {
    pos: vec4<f32>,      // w: number of walls
    a: vec4<f32>,        // axis, half length
    b: vec4<f32>,
    c: vec4<f32>,
    out: vec4<f32>,      // w: first wall
    colour: vec4<f32>,   // w: how much light goes through
    more: vec4<f32>,     // x: sky seen by the cell
}
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> cells: array<Cell>;
@group(0) @binding(2) var<storage, read> walls: array<vec4<f32>>;
@group(1) @binding(0) var shade_map: texture_depth_2d;
@group(1) @binding(1) var shade_test: sampler_comparison;

struct Corner {
    @builtin(position) at: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) id: u32,
}

@vertex
fn body(@builtin(vertex_index) v: u32, @builtin(instance_index) id: u32) -> Corner {
    let cell = cells[id];
    // The far faces of a box: seen from inside or outside, each ray meets them once.
    let axis = v / 12u;
    let side = select(-1.0, 1.0, (v / 6u) % 2u == 1u);
    var quad = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    let q = quad[v % 6u];
    var p = vec3(side, q.x, q.y);
    if axis == 1u { p = vec3(q.x, side, q.y); }
    if axis == 2u { p = vec3(q.x, q.y, side); }
    let world = cell.pos.xyz + cell.a.xyz * cell.a.w * p.x + cell.b.xyz * cell.b.w * p.y + cell.c.xyz * cell.c.w * p.z;
    var axes = array<vec3<f32>, 3>(cell.a.xyz, cell.b.xyz, cell.c.xyz);
    let ray = select(world - view.eye.xyz, view.ahead.xyz, view.eye.w > 0.5);
    var o: Corner;
    o.at = view.clip * vec4(world, 1.0);
    if dot(ray, axes[axis] * side) < 0.0 { o.at = vec4(2.0, 2.0, 2.0, 1.0); }
    o.world = world;
    o.id = id;
    return o;
}

struct Hit { p: vec3<f32>, n: vec3<f32>, ok: bool }

fn meet(i: Corner) -> Hit {
    let cell = cells[i.id];
    var h: Hit;
    h.ok = false;
    let rd = select(normalize(i.world - view.eye.xyz), view.ahead.xyz, view.eye.w > 0.5);
    let ro = select(view.eye.xyz, i.world - view.ahead.xyz * 40.0, view.eye.w > 0.5) - cell.pos.xyz;
    let size = vec3(cell.a.w, cell.b.w, cell.c.w);
    let o = vec3(dot(ro, cell.a.xyz), dot(ro, cell.b.xyz), dot(ro, cell.c.xyz)) / size;
    let d = vec3(dot(rd, cell.a.xyz), dot(rd, cell.b.xyz), dot(rd, cell.c.xyz)) / size;
    let qa = dot(d, d);
    let qb = dot(o, d);
    let disc = qb * qb - qa * (dot(o, o) - 1.0);
    if disc < 0.0 { return h; }
    var near = (-qb - sqrt(disc)) / qa;
    var far = (-qb + sqrt(disc)) / qa;
    var flat_n = vec3(0.0);
    let first = u32(cell.out.w);
    for (var k = first; k < first + u32(cell.pos.w); k++) {
        let w = walls[k];
        let slope = dot(w.xyz, rd);
        let gap = w.w - dot(w.xyz, ro);
        if abs(slope) < 1e-6 {
            if gap < 0.0 { return h; }
        } else if slope > 0.0 {
            far = min(far, gap / slope);
        } else if gap / slope > near {
            near = gap / slope;
            flat_n = w.xyz;
        }
        if near > far { return h; }
    }
    if dot(view.cut.xyz, view.cut.xyz) > 0.0 {
        let slope = dot(view.cut.xyz, rd);
        let gap = view.cut.w - dot(view.cut.xyz, ro + cell.pos.xyz);
        if slope > 0.0 { far = min(far, gap / slope); } else if gap / slope > near { near = gap / slope; flat_n = view.cut.xyz; }
        if near > far { return h; }
    }
    let p = ro + rd * near;
    h.p = p + cell.pos.xyz;
    if dot(flat_n, flat_n) > 0.0 {
        h.n = flat_n;
    } else {
        let e = vec3(dot(p, cell.a.xyz), dot(p, cell.b.xyz), dot(p, cell.c.xyz)) / (size * size);
        h.n = normalize(cell.a.xyz * e.x + cell.b.xyz * e.y + cell.c.xyz * e.z);
    }
    h.ok = true;
    return h;
}

fn sunlit(p: vec3<f32>, n: vec3<f32>) -> f32 {
    let q = view.sun_clip * vec4(p + n * 0.6 + view.sun.xyz * 0.5, 1.0);
    let uv = q.xy * vec2(0.5, -0.5) + 0.5;
    if any(uv < vec2(0.0)) || any(uv > vec2(1.0)) { return 1.0; }
    var sum = 0.0;
    let texel = 1.4 / f32(textureDimensions(shade_map).x);
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            sum += textureSampleCompareLevel(shade_map, shade_test, uv + vec2(f32(x), f32(y)) * texel, q.z);
        }
    }
    return sum / 9.0;
}

/// How far a point of a cell is from its nearest wall.
fn groove(id: u32, p: vec3<f32>) -> f32 {
    let cell = cells[id];
    let first = u32(cell.out.w);
    var least = 1e3;
    for (var k = first; k < first + u32(cell.pos.w); k++) {
        least = min(least, walls[k].w - dot(walls[k].xyz, p - cell.pos.xyz));
    }
    return least;
}

struct Paint { @location(0) colour: vec4<f32>, @builtin(frag_depth) depth: f32 }

@fragment
fn paint(i: Corner) -> Paint {
    let h = meet(i);
    if !h.ok { discard; }
    let cell = cells[i.id];
    // Near by, each cell stands out in its walls; from afar, where a cell is a few pixels wide, the
    // eye reads the surface they make together.
    let width = 1.4 * length(vec2(cell.a.w, cell.b.w));
    let near = smoothstep(6.0, 24.0, width / (distance(view.eye.xyz, h.p) * max(view.ahead.w, 1e-6)));
    var n = h.n;
    if dot(cell.out.xyz, cell.out.xyz) > 0.5 { n = normalize(mix(h.n, cell.out.xyz, mix(0.7, 0.15, near))); }
    let eye = normalize(view.eye.xyz - h.p);
    let sun = view.sun.xyz;
    let base = cell.colour.rgb * mix(1.0, 0.55 + 0.45 * smoothstep(0.0, 0.16 * width, groove(i.id, h.p)), near);
    let clear = cell.colour.w;
    let lit = sunlit(h.p, n);
    let facing = dot(n, sun);
    let warm = vec3(1.0, 0.94, 0.82);
    let under = smoothstep(0.5, -2.0, h.p.y);
    let sky = mix(vec3(0.34, 0.31, 0.27), vec3(0.62, 0.72, 0.86), n.y * 0.5 + 0.5) * mix(0.45, 1.0, cell.more.x);
    var c = base * (warm * max(facing, 0.0) * lit * 1.5 + sky * 0.75);
    // Light coming through thin tissue takes its colour, warmer.
    c += base * vec3(1.15, 1.1, 0.45) * clear * lit * max(-facing, 0.0) * 1.1;
    let half_way = normalize(sun + eye);
    c += warm * pow(max(dot(n, half_way), 0.0), 40.0) * 0.16 * lit;
    c += sky * pow(1.0 - max(dot(n, eye), 0.0), 4.0) * 0.12;
    // Underground: the soft light of the camera side, no sun.
    let lamp = 0.35 + 0.65 * max(dot(n, normalize(eye + vec3(0.0, 0.7, 0.0))), 0.0);
    c = mix(c, base * lamp * vec3(0.98, 0.95, 0.9), under);
    c = c / (1.0 + 0.25 * c);
    var o: Paint;
    o.colour = vec4(pow(clamp(c * 1.12, vec3(0.0), vec3(1.0)), vec3(1.0 / 2.2)), 1.0);
    let q = view.clip * vec4(h.p, 1.0);
    o.depth = q.z / q.w;
    return o;
}

@fragment
fn shadow(i: Corner) -> @builtin(frag_depth) f32 {
    let h = meet(i);
    if !h.ok { discard; }
    let q = view.clip * vec4(h.p, 1.0);
    return q.z / q.w;
}
