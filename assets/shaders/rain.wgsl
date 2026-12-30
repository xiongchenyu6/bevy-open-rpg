// Rain in strokes of the brush: a few long ones close to the viewer, thinner ones that come down somewhere in the
// picture, and where they land a splash and a ring. All of it is measured in metres of the place, so it keeps its
// proportion to the people on every screen; whoever sees more of the place sees more drops. Every second square of
// the mesh is the splash of the one before.
#import bevy_pbr::{forward_io::Vertex, mesh_view_bindings::{globals, view}, view_transformations::position_world_to_clip}
#import "shaders/place.wgsl"::{Frame, Weather, WATER, is, light_of, world_at, stored_height, hash1, hash2, noise}

struct Rain {
    frame: Frame,
    weather: Weather,
    fade: vec4<f32>,   // x: fade to black, y: drops in the mesh
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Rain;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var height_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var aux_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var aux_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var picture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(5) var picture_sampler: sampler;

// Share of a drop's time that it falls, and that its splash lasts.
const FALL: f32 = 0.36;
const SPLASH: f32 = 0.56;
// Drops on their way to a square metre of the picture when it pours.
const DENSE: f32 = 1.15;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,                       // in the square: across and along the stroke, or metres on the ground
    @location(1) @interpolate(flat) kind: vec4<f32>,  // 0 stroke, 1 splash; seed; how strong; age of the splash
    @location(2) @interpolate(flat) look: vec4<f32>,  // colour, w: 1 on water
};

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    out.position = vec4(0.0, 0.0, -1.0, 1.0);
    let number = u32(v.position.z + 0.5);
    let drop = f32(number / 2u);
    let splash = number % 2u == 1u;
    let own = hash2(vec2(drop, 3.7));
    let near = own.x < 0.22;
    // the drops fill a field that repeats: it does not follow the camera, and grows in steps with what that sees
    let half = vec2(1.0 / view.clip_from_view[0][0], 1.0 / view.clip_from_view[1][1]);
    let field = exp2(ceil(log2(half * 2.0 + vec2(2.0, 5.0)) * 4.0) / 4.0);
    let many = min(field.x * field.y * DENSE, m.fade.y) * m.weather.rain;
    if (drop >= many || near && splash) { return out; }

    let clock = globals.time / mix(0.80, 1.25, own.y) + own.x * 37.0;
    let phase = fract(clock);
    let chance = hash2(vec2(drop * 1.31, floor(clock) % 512.0));

    let d = view.world_position.xyz - m.frame.centre.xyz;
    let eye = vec2(dot(d, m.frame.right.xyz), dot(d, m.frame.up.xyz));
    let plane = eye + (fract(chance - eye / field) - 0.5) * field;
    let uv = vec2(plane.x / m.frame.right.w + 0.5, 0.5 - plane.y / m.frame.up.w);
    if (any(uv < vec2(0.0)) || any(uv > vec2(1.0))) { return out; }

    let s = textureLoad(height_map, vec2<i32>(uv * vec2<f32>(textureDimensions(height_map))), 0);
    let ground = world_at(m.frame, uv, stored_height(s));
    let wet = is(s.b, WATER);
    let under = light_of(textureSampleLevel(picture, picture_sampler, uv, 5.0).rgb);
    // pale on the picture, ink where that is lighter than the stroke
    let pale = vec3(0.66, 0.74, 0.80) * (0.40 + 0.60 * smoothstep(0.0, 0.16, under));
    out.look = vec4(select(pale, vec3(0.05, 0.05, 0.07), under > 0.50) * (1.0 - m.fade.x), select(0.0, 1.0, wet));

    let right = m.frame.right.xyz;
    let up = m.frame.up.xyz;
    if (splash) {
        let age = (phase - FALL) / SPLASH;
        let n = textureSampleLevel(aux_map, aux_sampler, uv, 0.0).rg * 2.0 - 1.0;
        if (age < 0.0 || age > 1.0 || (!wet && dot(n, n) > 0.55)) { return out; }
        let reach = select(0.24, 0.46, wet);
        out.at = v.position.xy;
        out.kind = vec4(1.0, chance.x * 40.0, 0.90, age);
        out.position = position_world_to_clip(ground + (right * v.position.x + up * v.position.y) * reach - m.frame.view.xyz * 0.05);
        return out;
    }
    // lengths in metres above the place where it lands
    let far = select(4.4, 9.0, near);
    let long = mix(0.8, 1.7, chance.x) * select(1.0, 2.6, near);
    let gone = phase / select(FALL, 0.55, near);
    if (gone > 1.0) { return out; }
    let head = far - gone * (far + long);
    let low = select(max(head, 0.0), head - far * 0.5, near);
    let high = select(max(head + long, 0.0), head + long - far * 0.5, near);
    let wind = 0.10 + 0.16 * m.weather.wind + (own.y - 0.5) * 0.05;
    let along = vec3(0.0, 1.0, 0.0) + right * wind;
    let across = normalize(cross(m.frame.view.xyz, along));
    let wide = select(0.016, 0.030, near);
    let base = select(ground, ground - m.frame.view.xyz * 30.0, near);
    let part = v.position.y * 0.5 + 0.5;
    out.at = vec2(v.position.x, part);
    out.kind = vec4(0.0, chance.y * 40.0, select(0.85, 0.42, near), 0.0);
    out.position = position_world_to_clip(base + along * mix(low, high, part) + across * v.position.x * wide);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let seed = in.kind.y;
    if (in.kind.x < 0.5) {
        // comes down with a point, and the brush runs dry behind it
        let v = in.at.y;
        let full = smoothstep(0.0, 0.10, v) * mix(1.0, 0.35, v);
        let ink = 1.0 - smoothstep(full * 0.5, full, abs(in.at.x + (noise(vec2(v * 5.0, seed)) - 0.5) * 0.5));
        let dry = smoothstep(0.12, 0.45, noise(vec2(v * 9.0 + seed, in.at.x * 1.4 + seed)) + 0.42 - v * 0.55);
        return vec4(in.look.rgb, ink * dry * in.kind.z);
    }
    let age = in.kind.w;
    // the square stands upright, the ground lies: what is round there is low here
    let p = vec2(in.at.x, in.at.y / 0.59);
    let far = length(p);
    let turn = atan2(p.y, p.x);
    let brush = smoothstep(0.15, 0.55, noise(vec2(turn * 1.3 + seed, seed)) + 0.15);
    let line = mix(0.09, 0.05, in.look.w);
    // on stone the ring is there only once the crown has fallen
    let begun = mix(smoothstep(0.30, 0.45, age), 1.0, in.look.w);
    var ink = (1.0 - smoothstep(line * 0.4, line, abs(far - mix(0.12, 0.90, sqrt(age))))) * brush * (1.0 - age) * mix(0.70, 1.0, in.look.w) * begun;
    ink = max(ink, (1.0 - smoothstep(line * 0.4, line, abs(far - 0.55 * sqrt(age)))) * (1.0 - age) * (1.0 - age) * 0.7 * in.look.w);
    // three short strokes thrown up
    if (age < 0.32) {
        let rise = age / 0.32;
        for (var i = 0; i < 3; i++) {
            let lean = (f32(i) - 1.0) * 0.75 + (hash1(vec2(seed, f32(i))) - 0.5) * 0.5;
            let way = vec2(sin(lean), cos(lean));
            let q = in.at - way * (0.15 + 0.55 * rise);
            let along = dot(q, way);
            let off = abs(dot(q, vec2(-way.y, way.x)));
            ink = max(ink, (1.0 - smoothstep(0.03, 0.09, off)) * (1.0 - smoothstep(0.06, 0.20, abs(along))) * (1.0 - rise * rise));
        }
    }
    return vec4(in.look.rgb, ink * in.kind.z);
}
