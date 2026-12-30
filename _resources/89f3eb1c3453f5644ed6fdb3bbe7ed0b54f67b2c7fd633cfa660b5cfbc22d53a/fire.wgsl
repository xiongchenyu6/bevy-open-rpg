// What leaves a painted flame: tongues that tear off its tip and sparks, drawn anew nine times a second in the colours
// of the flame underneath. The painted flame itself moves in painting.wgsl.
#import bevy_pbr::{forward_io::Vertex, mesh_view_bindings::globals, view_transformations::position_world_to_clip}
#import "shaders/place.wgsl"::{Frame, Weather, light_of, picture_uv, hash2, noise}

const FLAMES: u32 = 48u;

struct Fire {
    frame: Frame,
    weather: Weather,
    fade: vec4<f32>,                     // x: fade to black
    flames: array<vec4<f32>, FLAMES>,    // foot, w: height; below 0 it is out
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Fire;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var picture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var picture_sampler: sampler;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) @interpolate(flat) kind: vec4<f32>,  // 0 tongue, 1 spark; seed; age; drawing
    @location(2) @interpolate(flat) core: vec3<f32>,
    @location(3) @interpolate(flat) rim: vec3<f32>,
};

// uv: which stroke of the flame this is, and 1 for a spark
@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    out.position = vec4(0.0, 0.0, -1.0, 1.0);
    let number = floor(v.position.z + 0.5);
    let flame = m.flames[u32(number)];
    if (flame.w <= 0.0) { return out; }
    let spark = v.uv.y > 0.5;
    let own = hash2(vec2(number * 7.3 + 1.0, v.uv.x * 3.1 + v.uv.y * 11.0));
    let beat = floor(globals.time * 9.0) / 9.0;
    let secs = select(mix(0.55, 0.85, own.x), mix(1.1, 2.2, own.x), spark);
    let clock = select(beat, globals.time, spark) / secs + own.y * 23.0;
    let age = fract(clock);
    let chance = hash2(vec2(floor(clock) % 256.0 + number * 3.0, v.uv.x * 5.7 + v.uv.y));
    let right = m.frame.right.xyz;
    let up = m.frame.up.xyz;
    let high = flame.w;
    let close = -m.frame.view.xyz * 0.25;

    // the colour it has towards its tip
    let here = picture_uv(m.frame, flame.xyz + vec3(0.0, high * 0.72, 0.0));
    let seen = textureSampleLevel(picture, picture_sampler, here, clamp(log2(high * 14.0), 0.0, 5.0)).rgb;
    let strong = max(max(seen.r, seen.g), max(seen.b, 0.05));
    let hue = seen / strong;
    out.core = mix(hue, vec3(1.0), 0.15) * (1.0 - m.fade.x);
    out.rim = pow(hue, vec3(3.0)) * 0.28 * (1.0 - m.fade.x);
    out.at = v.position.xy;
    let seed = chance.x * 31.0 + own.y * 7.0;
    out.kind = vec4(select(0.0, 1.0, spark), seed, age, beat);
    if (spark) {
        let rise = high * 0.7 + age * (0.7 + high * 0.55) * mix(0.6, 1.3, chance.y);
        let side = (chance.x - 0.5) * high * 0.35 + sin(age * 7.0 + seed) * 0.10 * age + age * age * m.weather.wind * 0.35;
        let size = mix(0.030, 0.016, age) * (0.8 + min(high, 3.0) * 0.25);
        let way = normalize(vec2(cos(age * 7.0 + seed) * 0.5 + m.weather.wind * 0.25, 1.0));
        let p = flame.xyz + vec3(0.0, rise, 0.0) + right * side + close;
        out.position = position_world_to_clip(p + (right * way.y - up * way.x) * v.position.x * size + (right * way.x + up * way.y) * v.position.y * size * 2.6);
        return out;
    }
    let size = high * mix(0.09, 0.22, chance.x * chance.x);
    let from_middle = chance.y - 0.5;
    let side = from_middle * high * 0.42 * (1.0 - age * 0.3) + sin(beat * 9.0 + seed) * high * 0.03;
    let rise = high * (0.90 - abs(from_middle) * 0.62 + 0.46 * age);
    let p = flame.xyz + vec3(0.0, rise, 0.0) + right * side + close;
    out.position = position_world_to_clip(p + right * v.position.x * size * 0.62 + up * v.position.y * size);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let seed = in.kind.y;
    let age = in.kind.z;
    if (in.kind.x > 0.5) {
        let full = 1.0 - in.at.y * in.at.y;
        let ink = 1.0 - smoothstep(full * 0.4, full, abs(in.at.x));
        return vec4(mix(in.core, in.rim, age), ink * (1.0 - smoothstep(0.55, 1.0, age)));
    }
    // a tongue torn off the tip: a comma of the brush, filled flat, with the dark line the painting draws around its flames
    let y = in.at.y * 0.5 + 0.5;
    let lean = select(-1.0, 1.0, fract(seed) > 0.5);
    let bend = lean * ((y - 0.3) * (y - 0.3) * 1.5 - 0.15) + sin(y * 5.0 + seed + in.kind.w * 9.0) * 0.10;
    let rough = noise(vec2(y * 6.0 + seed, in.kind.w * 9.0));
    // it dries up from its edges
    let wide = 1.55 * pow(y, 0.7) * pow(1.0 - y, 1.1) * (0.75 + 0.5 * rough) * (1.0 - smoothstep(0.45, 1.0, age));
    let off = abs(in.at.x - bend) / max(wide, 0.001);
    let shape = 1.0 - smoothstep(0.90, 1.0, off);
    let line = smoothstep(0.62, 0.72, off) * smoothstep(0.25, 0.40, noise(vec2(y * 7.0, seed + sign(in.at.x - bend) * 3.0)) + 0.15);
    return vec4(mix(in.core, in.rim, line), shape * smoothstep(0.0, 0.10, age) * step(0.03, wide));
}
