// Shared by the painted location and everything standing in it.
#define_import_path love_rpg::place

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
    flicker: f32,         // how strongly lamps breathe
};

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

// 1 where the mist hides everything.
fn mist_amount(w: Weather, p: vec3<f32>, t: f32) -> f32 {
    if (w.mist.w <= 0.0) { return 0.0; }
    let drift = fbm(p.xz * 0.16 + vec2(t * 0.045, t * 0.02)) * 0.7 + fbm(p.xz * 0.42 - vec2(t * 0.08, t * 0.03)) * 0.45;
    let fall = exp(-max(p.y + 1.0, 0.0) / max(w.mist_top + 1.0, 0.05) * 1.1);
    return clamp(w.mist.w * fall * smoothstep(0.30, 0.85, drift) * 1.35, 0.0, 0.92);
}

// Brightness of a flame over time, around 1.
fn flame(t: f32, seed: f32, strength: f32) -> f32 {
    let slow = noise(vec2(t * 1.3, seed * 7.1));
    let fast = noise(vec2(t * 7.0, seed * 3.7 + 9.0));
    return 1.0 + (slow * 0.65 + fast * 0.35 - 0.5) * strength;
}
