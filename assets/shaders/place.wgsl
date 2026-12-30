// Shared by the painted location and everything standing in it.

struct Frame {
    centre: vec4<f32>,
    right: vec4<f32>,  // w: metres the picture is wide
    up: vec4<f32>,     // w: metres the picture is high
    view: vec4<f32>,   // into the picture
};

struct Weather {
    mist: vec4<f32>,      // colour, w: density at ground level
    rain: f32,            // 0 dry .. 1 pouring
    wind: f32,            // 1 is a light breeze
    mist_top: f32,        // height in metres where the mist has thinned to a third
    fires: f32,           // 1 where the painted fires burn
};

// What a pixel of the height map shows, in its blue channel. Everything else is solid.
const LEAF: f32 = 0.0627;    // 16: leaves, needles, reeds
const FLAME: f32 = 0.1255;   // 32
const AIR: f32 = 0.1412;     // 36: close to a flame, which licks into it
const BOAT: f32 = 0.1725;    // 44
const BUOYED: f32 = 0.2196;  // 56: lamps on the water
const WATER: f32 = 0.502;    // 128

// Metres above its foot at which a flame moves with full strength.
const FLAME_TOP: f32 = 1.6;

fn is(kind: f32, what: f32) -> bool {
    return abs(kind - what) < 0.01;
}

fn light_of(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.30, 0.59, 0.11));
}

fn picture_uv(f: Frame, p: vec3<f32>) -> vec2<f32> {
    let d = p - f.centre.xyz;
    return vec2(dot(d, f.right.xyz) / f.right.w + 0.5, 0.5 - dot(d, f.up.xyz) / f.up.w);
}

fn world_at(f: Frame, uv: vec2<f32>, height: f32) -> vec3<f32> {
    let b = f.centre.xyz + f.right.xyz * ((uv.x - 0.5) * f.right.w) + f.up.xyz * ((0.5 - uv.y) * f.up.w);
    return b + f.view.xyz * ((height - b.y) / f.view.y);
}

fn stored_height(t: vec4<f32>) -> f32 {
    return (t.r * 65280.0 + t.g * 255.0) * 0.01 - 8.0;
}

fn hash2(p: vec2<f32>) -> vec2<f32> {
    let q = vec3(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)), dot(p, vec2(419.2, 371.9)));
    return fract(sin(q.xy + q.z * 0.13) * 43758.5453);
}

fn hash1(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash1(i), hash1(i + vec2(1.0, 0.0)), u.x), mix(hash1(i + vec2(0.0, 1.0)), hash1(i + vec2(1.0, 1.0)), u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    return noise(p) * 0.55 + noise(p * 2.03 + 17.0) * 0.28 + noise(p * 4.1 + 5.0) * 0.17;
}

// Metres in the picture plane that leaves and cloth move: gusts crossing the place plus single branches.
fn wind_offset(plane: vec2<f32>, t: f32, strength: f32) -> vec2<f32> {
    let gust = 0.5 + 0.5 * sin(dot(plane, vec2(0.33, 0.21)) - t * 0.8) * sin(dot(plane, vec2(-0.12, 0.37)) - t * 0.47);
    let bough = sin(plane.x * 1.7 + plane.y * 0.9 + t * 1.6);
    let leaf = sin(plane.x * 7.3 + t * 3.9) * sin(plane.y * 6.1 - t * 3.1);
    return vec2(bough * (0.4 + gust) * 0.034 + gust * 0.03 + leaf * 0.010, leaf * 0.008 + bough * 0.006) * strength;
}

// A flame is drawn anew nine times a second: every drawing leans and stretches the painted one, most at its tip and
// not at all where it lies in its bowl or on its stones.
fn lick(plane: vec2<f32>, t: f32, above: f32) -> vec2<f32> {
    let high = above * smoothstep(0.03, 0.24, above);
    let beat = floor(t * 9.0) / 9.0;
    let lean = sin(plane.y * 4.6 + beat * 8.3 + plane.x * 1.7) * 0.15 + sin(plane.y * 13.0 + beat * 17.0 + plane.x * 5.0) * 0.07;
    let stretch = sin(beat * 6.1 + plane.x * 6.0) * 0.10 + sin(beat * 14.3 - plane.x * 15.0) * 0.09;
    return vec2(lean, stretch) * high;
}

// What floats rises, sinks and drifts with the water around it.
fn bob(plane: vec2<f32>, t: f32, wind: f32) -> vec2<f32> {
    let along = sin(plane.x * 0.31 + plane.y * 0.17 + t * 0.53) * 0.042 + sin(plane.x * 1.1 - plane.y * 0.7 - t * 0.91) * 0.018;
    let rise = sin(plane.x * 0.42 - plane.y * 0.30 - t * 0.83) * 0.030 + sin(plane.x * 1.3 + plane.y * 0.9 + t * 1.37) * 0.014;
    return vec2(along, rise) * (0.7 + 0.5 * wind);
}

// Metres right and up in the picture between what is drawn here now and where it was painted. `plane` is metres right
// and down from the picture's corner.
fn stirred(kind: f32, much: f32, plane: vec2<f32>, t: f32, w: Weather) -> vec2<f32> {
    if (is(kind, FLAME) || is(kind, AIR)) { return lick(plane, t, much * FLAME_TOP) * w.fires; }
    if (is(kind, WATER) || is(kind, BOAT) || is(kind, BUOYED)) { return bob(plane, t, w.wind) * much; }
    return wind_offset(plane, t, much * w.wind);
}

// 1 where the mist hides everything.
fn mist_amount(w: Weather, p: vec3<f32>, t: f32) -> f32 {
    if (w.mist.w <= 0.0) { return 0.0; }
    let drift = fbm(p.xz * 0.16 + vec2(t * 0.045, t * 0.02)) * 0.7 + fbm(p.xz * 0.42 - vec2(t * 0.08, t * 0.03)) * 0.45;
    let fall = exp(-max(p.y + 1.0, 0.0) / max(w.mist_top + 1.0, 0.05) * 1.1);
    return clamp(w.mist.w * fall * smoothstep(0.30, 0.85, drift) * 1.35, 0.0, 0.92);
}
