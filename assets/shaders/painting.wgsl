// The painted location: a flat picture that knows the height, slope and surface of every pixel, so it can
// take shadows, moving light, water, wind and rain.
#import bevy_pbr::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals, lights},
    shadows::fetch_directional_shadow,
}
#import "shaders/place.wgsl"::{Frame, Weather, picture_uv, world_at, stored_height, hash2, hash1, noise, fbm, wind_offset, mist_amount, flame}

const LAMPS: u32 = 48u;
const PEOPLE: u32 = 24u;
const GLOWS: u32 = 8u;

struct Painting {
    frame: Frame,
    weather: Weather,
    key: vec4<f32>,      // towards the light that throws shadows, w: shadow strength
    shade: vec4<f32>,    // colour a shadow tints towards, w: fade to black 0..1
    counts: vec4<u32>,   // lamps, people, glows
    pointed: vec4<f32>,  // where somebody pointed, w: 0 just now .. 1 gone
    lamps: array<vec4<f32>, LAMPS>,     // position, w: 1 lantern, 2 open fire
    people: array<vec4<f32>, PEOPLE>,   // feet, w: radius of the contact shadow
    glow_at: array<vec4<f32>, GLOWS>,   // moving lights: position, w: reach
    glow_colour: array<vec4<f32>, GLOWS>,
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Painting;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var picture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var picture_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var height_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var aux_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(5) var aux_sampler: sampler;

fn surface(uv: vec2<f32>) -> vec4<f32> {
    let dims = vec2<f32>(textureDimensions(height_map));
    return textureLoad(height_map, clamp(vec2<i32>(uv * dims), vec2(0), vec2<i32>(dims) - 1), 0);
}

fn is_water(s: vec4<f32>) -> bool {
    return s.b > 0.3 && s.b < 0.7;
}

// Slope (xy) and height (z) of the water: a few wave trains whose fronts wander, so no pattern repeats.
fn swell(p: vec2<f32>, t: f32) -> vec3<f32> {
    let q = p + vec2(noise(p * 0.45 + t * 0.05), noise(p * 0.45 + 40.0 - t * 0.04)) * 2.6;
    let gust = 0.35 + 0.65 * noise(p * 0.22 + vec2(t * 0.09, -t * 0.05));
    var out = vec3(0.0);
    var waves = array<vec4<f32>, 5>(vec4(1.9, 1.1, 0.9, 0.34), vec4(-1.6, 3.1, 1.3, 0.26), vec4(4.6, 2.7, 1.7, 0.20),
        vec4(-5.9, 4.4, 2.2, 0.13), vec4(3.2, 9.7, 2.9, 0.09));
    for (var i = 0; i < 5; i++) {
        let w = waves[i];
        let a = dot(q, w.xy) + t * w.z;
        out += vec3(normalize(w.xy) * cos(a), sin(a)) * w.w;
    }
    return out * gust;
}

// Expanding rings where drops land; returns slope along the ring's radius.
fn drops(p: vec2<f32>, t: f32, scale: f32, amount: f32) -> vec3<f32> {
    let q = p * scale;
    let cell = floor(q);
    var out = vec3(0.0);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = cell + vec2(f32(x), f32(y));
            let h = hash2(c);
            let rate = 0.9 + h.x * 0.5;
            let phase = t * rate + h.y * 7.0;
            let turn = floor(phase);
            let r = hash2(c + turn * 3.17);
            if (hash1(c + turn * 1.7) > amount) { continue; }
            let age = fract(phase);
            let d = q - (c + r);
            let len = length(d);
            let radius = age * 0.62;
            let ring = exp(-pow((len - radius) * 13.0, 2.0)) * (1.0 - age) * (1.0 - age);
            out += vec3(d / max(len, 0.001) * ring, ring);
        }
    }
    return out;
}

// A ring drawn in one breath of the brush: x its pale paint, y the ink that sets it off from bright ground.
fn stroke_round(d: vec3<f32>, age: f32) -> vec2<f32> {
    if (age >= 1.0 || abs(d.y) > 0.5) { return vec2(0.0); }
    let far = length(d.xz);
    let turn = fract(atan2(d.z, d.x) / 6.2832 + 0.4);   // 0 where the brush comes down .. 1 where it lifts
    let off = abs(far - 0.30 - 0.03 * age - 0.02 * sin(turn * 5.0));
    let wide = mix(0.050, 0.020, turn) * smoothstep(0.0, 0.06, turn);
    let bristles = smoothstep(0.30, 0.62, noise(vec2(far * 130.0, turn * 9.0)) + 0.55 - turn * 0.6 - age * 0.5);
    let drawn = smoothstep(turn, turn + 0.08, age * 5.0) * (1.0 - smoothstep(0.35, 1.0, age));
    return vec2(1.0 - smoothstep(wide * 0.55, wide, off), 1.0 - smoothstep(wide, wide + 0.035, off)) * bristles * drawn;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = globals.time;
    let size = vec2(m.frame.right.w, m.frame.up.w);
    let dx = dpdx(in.uv);
    let dy = dpdy(in.uv);
    var uv = in.uv;

    // leaves and cloth
    let sway = textureSampleGrad(aux_map, aux_sampler, uv, dx, dy).b;
    if (sway > 0.02) {
        uv += wind_offset(uv * size, t, sway * m.weather.wind) * vec2(1.0, -1.0) / size;
    }
    let s = surface(uv);
    let water = is_water(s);
    let world = world_at(m.frame, uv, stored_height(s));
    let aux = textureSampleGrad(aux_map, aux_sampler, uv, dx, dy);
    let nxy = aux.rg * 2.0 - 1.0;
    // the map's +y is the world's -z
    var normal = normalize(vec3(nxy.x, sqrt(max(1.0 - dot(nxy, nxy), 0.02)), -nxy.y));

    var glint = 0.0;
    var foam = 0.0;
    if (water) {
        normal = vec3(0.0, 1.0, 0.0);
        let p = world.xz;
        let deep = (1.0 - aux.a) * 1.2;   // metres to the nearest edge
        let wave = swell(p, t);
        let ring = drops(p, t, 1.5, m.weather.rain * 0.8) + drops(p + 31.0, t * 1.1, 2.4, m.weather.rain * 0.7);
        let slope = wave.xy + ring.xy * 1.6;
        // reflections stretch towards the viewer more than sideways, and lie still against an edge
        uv += vec2(dot(slope, vec2(0.7071, -0.7071)) * 0.045, dot(slope, vec2(0.7071, 0.7071)) * 0.11) * smoothstep(0.03, 0.5, deep) / size;
        glint = smoothstep(0.42, 0.75, wave.z) * 0.14 + ring.z * 0.5;
        let lap = 0.07 + 0.05 * wave.z;
        foam = (1.0 - smoothstep(0.02, 0.06, abs(deep - lap))) * smoothstep(0.38, 0.62, noise(p * 3.1 + vec2(t * 0.3, -t * 0.17)));
    }

    var colour = textureSampleGrad(picture, picture_sampler, uv, dx, dy).rgb;
    let base = colour;

    if (water) {
        let sky = max(max(base.r, base.g), base.b);
        colour += (base * 1.6 + vec3(0.035, 0.05, 0.06)) * glint;
        colour = mix(colour, base * 1.7 + vec3(0.05, 0.065, 0.07) * (0.4 + sky), foam * 0.38);
    }

    // breathing lamps: only the change is added, the light itself is painted
    var breath = 0.0;
    for (var i = 0u; i < m.counts.x; i++) {
        let lamp = m.lamps[i];
        let d = distance(lamp.xyz, world);
        if (d < 6.0) {
            let fire = lamp.w - 1.0;
            let f = flame(t, f32(i) * 1.37, m.weather.flicker * (0.55 + fire * 0.9)) - 1.0;
            breath += f / (1.0 + d * d * (0.55 - fire * 0.3));
        }
    }
    colour *= vec3(1.0 + breath * 1.05, 1.0 + breath * 0.9, 1.0 + breath * 0.6);

    // moving lights: a carried lantern, a spell
    for (var i = 0u; i < m.counts.z; i++) {
        let at = m.glow_at[i];
        let to = at.xyz - world;
        let d = length(to);
        if (d < at.w) {
            let fall = pow(1.0 - d / at.w, 2.0) / (1.0 + d * d * 0.35);
            let facing = clamp(dot(normal, to / max(d, 0.01)) * 0.75 + 0.25, 0.0, 1.0);
            colour += (base * 2.4 + 0.012) * m.glow_colour[i].rgb * m.glow_colour[i].w * fall * facing;
        }
    }

    // people: cast shadow, and the darkness right under their feet
    let view_z = (view.view_from_world * vec4(world, 1.0)).z;
    if (lights.n_directional_lights > 0u && !water) {
        let lit = fetch_directional_shadow(0u, vec4(world, 1.0), normal, view_z, in.position.xy);
        let edge = noise(world.xz * 7.0) * 0.16;
        let shadow = (1.0 - smoothstep(0.18 + edge, 0.72 + edge, lit)) * m.key.w;
        colour = mix(colour, colour * m.shade.rgb, shadow);
    }
    var contact = 0.0;
    for (var i = 0u; i < m.counts.y; i++) {
        let f = m.people[i];
        let d = world - f.xyz;
        if (abs(d.y) < 0.45) {
            let r = length(d.xz) / f.w;
            contact = max(contact, exp(-r * r * 1.8) * (1.0 - smoothstep(0.1, 0.45, abs(d.y))));
        }
    }
    colour *= 1.0 - contact * select(0.62, 0.25, water);

    // drops on stone and roofs
    if (m.weather.rain > 0.0 && !water && normal.y > 0.6) {
        let ring = drops(world.xz, t, 2.6, m.weather.rain * 0.55);
        colour += (colour * 1.4 + vec3(0.03, 0.04, 0.05)) * ring.z * 0.55;
    }

    let ring = stroke_round(world - m.pointed.xyz, m.pointed.w);
    colour = mix(colour * (1.0 - ring.y * 0.55), vec3(0.86, 0.80, 0.66), ring.x * 0.85);

    let mist = mist_amount(m.weather, world, t);
    colour = mix(colour, m.weather.mist.rgb, mist);

    // picture edge sinks into the dark, so the end of the world never shows as a line
    let rim = min(min(in.uv.x, 1.0 - in.uv.x) * size.x, min(in.uv.y, 1.0 - in.uv.y) * size.y);
    colour *= smoothstep(-0.1, 1.3, rim);
    return vec4(colour * (1.0 - m.shade.w), 1.0);
}
