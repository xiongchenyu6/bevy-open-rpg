// A painting that lives: it drifts slowly, mist lies over what is far, painted lights burn, cloth moves
// in the wind, lanterns rise, rain falls or rings run over water.
//
// The clock of a shader starts again after an hour, so everything comes round a whole number of times
// in it.
#import bevy_render::globals::Globals
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Vista {
    // what stays when the sides of the picture do not fit: 0 the left or upper end, 1 the other one
    keep: vec2<f32>,
    // who stands in front and how far that reaches, in parts of the picture
    body: vec2<f32>,
    reach: vec2<f32>,
    // how far the eye has moved aside
    gaze: vec2<f32>,
    // how much of the picture is seen at once; the rest is room to drift
    seen: f32,
    // where the water begins
    shore: f32,
    // darkens the left side for what is written there
    shade: f32,
    mist: f32,
    lamps: f32,
    lanterns: f32,
    rain: f32,
    wind: f32,
    // whoever stands in front is only seen in water
    water: f32,
    // hair and tassels that swing: where each is fixed, and from there to its tip
    strands: array<vec4<f32>, 2>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> vista: Vista;
// its alpha says where a light is painted
@group(1) @binding(1) var art: texture_2d<f32>;
@group(1) @binding(2) var art_sampler: sampler;
@group(1) @binding(3) var mist: texture_2d<f32>;
@group(1) @binding(4) var mist_sampler: sampler;

const TURN: f32 = 6.2831853;
const LANTERNS: i32 = 11;
const INK: vec3<f32> = vec3(0.0060, 0.0094, 0.0104);

// from 0 to 1, this many times in an hour
fn turned(times: f32) -> f32 {
    return fract(globals.time / 3600.0 * times);
}

fn hash(n: f32) -> f32 {
    return fract(sin(n * 78.233 + 1.7) * 43758.547);
}

fn fog(at: vec2<f32>, size: f32, times: f32) -> f32 {
    return textureSampleLevel(mist, mist_sampler, at / size + vec2(turned(times), 0.0), 0.0).r;
}

// A paper lantern rises from the water, sways, and has faded before it comes again: its colour and how
// much of it covers the picture.
fn lantern(n: f32, at: vec2<f32>, wide: f32) -> vec4<f32> {
    // most are far away
    let near = 0.34 + 0.66 * hash(n) * hash(n);
    let life = fract(turned(40.0 + floor(hash(n + 20.0) * 34.0)) + hash(n + 40.0));
    let spot = vec2(
        hash(n + 60.0) * wide * 1.1 - 0.12 + 0.16 * life + 0.010 * sin((life * 5.0 + hash(n)) * TURN),
        vista.shore + 0.12 * near - life * (0.45 + 0.35 * near),
    );
    let p = (at - spot) / (0.0125 * near);
    let seen = smoothstep(0.0, 0.10, life) * smoothstep(1.0, 0.70, life);
    // wider above, open below, where the flame is
    let side = abs(p.x) / (0.80 - 0.14 * p.y);
    let body = smoothstep(1.10, 0.80, max(side, abs(p.y)));
    let flame = smoothstep(-1.1, 0.9, p.y);
    let breath = 0.88 + 0.12 * sin((life * 43.0 + hash(n + 80.0)) * TURN);
    let paper = mix(vec3(0.50, 0.085, 0.012), vec3(1.0, 0.66, 0.24), flame * breath);
    let halo = vec3(1.0, 0.38, 0.09) * 0.34 * breath * exp(-length(p - vec2(0.0, 0.3)) * 0.60);
    return vec4(paper * body + halo * (1.0 - body), body) * seen;
}

// `pixel` is one of the screen in heights.
fn drops(at: vec2<f32>, size: f32, times: f32, pixel: f32) -> f32 {
    let p = vec2((at.x + at.y * 0.16) * 64.0, at.y * 2.4) / size;
    let column = floor(p.x);
    let fall = p.y - turned(times) * 97.0 + hash(column) * 17.0;
    let here = hash(column * 3.1 + floor(fall) * 0.713);
    let along = fract(fall);
    let long = smoothstep(0.55, 0.62, along) * smoothstep(0.98, 0.94, along);
    // never thinner than a pixel, or it breaks into dots
    let thick = max(0.055, pixel * 64.0) / size;
    let across = smoothstep(thick, 0.0, abs(fract(p.x) - 0.5));
    return long * across * step(0.45, here) * here;
}

// How far a strand has swung aside here: not at all where it is fixed, and a wave runs out to its tip.
fn swing(p: vec2<f32>, strand: vec4<f32>, own: f32) -> vec2<f32> {
    let way = strand.zw * vec2(own, 1.0);
    let long = max(length(way), 0.001);
    let side = vec2(-way.y, way.x) / long;
    let from_root = (p - strand.xy) * vec2(own, 1.0);
    let along = dot(from_root, way) / (long * long);
    let off = abs(dot(from_root, side)) / long;
    let free = smoothstep(0.05, 0.9, along) * smoothstep(1.3, 1.02, along) * smoothstep(0.42, 0.24, off);
    let wave = 0.6 * sin((turned(1130.0) - along * 0.30) * TURN) + 0.4 * sin((turned(2490.0) - along * 0.55) * TURN);
    return side * wave * free * long * 0.13;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(art));
    let own = size.x / size.y;
    let wide = in.size.x / max(in.size.y, 1.0);
    let part = vec2(min(wide / own, 1.0), min(own / wide, 1.0)) * vista.seen;
    // as far as the picture sways
    let spare = min((1.0 - vista.seen) * 0.5, 0.025);
    let corner = clamp((1.0 - part) * vista.keep, vec2(spare), 1.0 - part - spare);
    let still = corner + in.uv * part;

    // who stands in front moves more than what is behind, and the ground between them gives way
    let apart = length((still - vista.body) / vista.reach);
    let near = smoothstep(1.7, 0.8, apart);
    let clear = smoothstep(0.80, 1.20, apart);
    let sway = vec2(sin(turned(38.0) * TURN), sin((turned(51.0) + 0.2) * TURN)) * 0.011 + vista.gaze;
    let moved = still + sway * (1.0 + 0.45 * near);

    // cloth is warm in a cold night; it moves most where it is far from the body
    let soft = textureSampleLevel(art, art_sampler, moved, 4.0).rgb;
    let out = (still - vista.body) * vec2(own, 1.0);
    let cloth = smoothstep(0.010, 0.060, soft.r - soft.b) * smoothstep(0.10, 0.34, length(out)) * near;
    let phase = (turned(1500.0) - length(out) * 2.6) * TURN;
    let gust = 0.65 + 0.35 * sin((turned(410.0) + out.x * 0.3) * TURN);
    let flutter = vec2(0.35 * cos(phase + 1.1), sin(phase)) * gust * cloth * vista.wind;
    // rings run from where something was dipped into it
    let touched = (still - vista.body) / vista.reach - vec2(0.0, 0.62);
    let far_off = length(touched);
    let ring = sin((far_off * 3.5 - turned(1700.0)) * TURN) * exp(-far_off * 0.8);
    let wet = vista.water * smoothstep(1.02, 0.90, apart);
    let bent = touched / max(far_off, 0.05) * ring * wet * 0.006;
    let swung = swing(moved, vista.strands[0], own) + swing(moved, vista.strands[1], own);
    let at = moved + (flutter + swung + bent) * vec2(1.0 / own, 1.0);

    let painted = textureSampleBias(art, art_sampler, at, -0.4);
    // white paper around the painting stays out of sight
    let rim = min(at, 1.0 - at) * vec2(own, 1.0);
    var colour = mix(INK, painted.rgb, smoothstep(0.0, 0.014, min(rim.x, rim.y)));

    // deep and cool, with light on the rings
    colour = mix(colour, colour * vec3(0.52, 0.78, 0.84), wet);
    colour += vec3(0.50, 0.66, 0.70) * smoothstep(0.55, 1.0, ring * exp(far_off * 0.8)) * exp(-far_off * 1.1) * wet * 0.22;

    let p = at * vec2(own, 1.0);
    let beat = 0.80 + 0.20 * sin((turned(1300.0) + fog(p, 0.31, 0.0) * 5.0) * TURN);
    let about = textureSampleLevel(art, art_sampler, at, 3.0).a * 0.30
        + textureSampleLevel(art, art_sampler, at, 5.0).a * 0.90;
    colour *= 1.0 + painted.a * vista.lamps * beat * 0.55;
    colour += vec3(1.0, 0.42, 0.10) * about * vista.lamps * beat;

    let far = smoothstep(0.012, 0.050, soft.b - soft.r);
    let lying = smoothstep(vista.shore - 0.36, vista.shore - 0.02, at.y) * smoothstep(vista.shore + 0.50, vista.shore + 0.10, at.y);
    let q = p + sway * 1.5;
    let veil = fog(q, 2.1, 34.0) * 0.55 + fog(q * vec2(1.0, 1.5) + 0.37, 1.3, -52.0) * 0.45;
    colour = mix(colour, vec3(0.30, 0.42, 0.50), smoothstep(0.38, 0.78, veil) * lying * far * clear * vista.mist);

    // what is written on the left has a calm ground
    colour *= 1.0 - vista.shade * smoothstep(0.60 / max(wide, 0.6), 0.0, in.uv.x - 0.12);

    let screen = vec2(in.uv.x * wide, in.uv.y) + sway;
    if vista.lanterns > 0.0 {
        for (var i = 0; i < LANTERNS; i++) {
            let one = lantern(f32(i) + 1.0, screen, wide) * vista.lanterns * mix(0.05, 1.0, max(far, clear));
            colour = colour * (1.0 - one.a) + one.rgb;
        }
    }
    if vista.rain > 0.0 {
        let pixel = 1.0 / max(in.size.y, 1.0);
        let falling = drops(screen, 1.0, 90.0, pixel) * 0.40 + drops(screen + 3.1, 0.7, 70.0, pixel) * 0.20;
        colour += vec3(0.42, 0.52, 0.60) * falling * vista.rain;
    }
    return vec4(colour, 1.0);
}
