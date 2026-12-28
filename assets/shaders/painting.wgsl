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

// Height field of the water: two crossing wave trains and a slow swell.
fn swell(p: vec2<f32>, t: f32) -> f32 {
    return noise(p * vec2(1.1, 2.3) + vec2(t * 0.35, t * 0.18)) * 0.5
        + noise(p * vec2(2.9, 1.7) - vec2(t * 0.27, t * 0.41)) * 0.32
        + noise(p * 5.3 + vec2(-t * 0.6, t * 0.5)) * 0.18;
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
        let e = 0.07;
        let h0 = swell(p, t);
        var slope = vec2(swell(p + vec2(e, 0.0), t) - h0, swell(p + vec2(0.0, e), t) - h0) / e;
        let ring = drops(p, t, 1.5, m.weather.rain * 0.8) + drops(p + 31.0, t * 1.1, 2.4, m.weather.rain * 0.7);
        slope += ring.xy * 2.6;
        // reflections stretch towards the viewer more than sideways
        let bend = vec2(dot(slope, vec2(0.7071, -0.7071)) * 0.030, dot(slope, vec2(0.7071, 0.7071)) * 0.085);
        for (var k = 1.0; k > 0.1; k *= 0.5) {
            let q = uv + bend * k / size;
            if (is_water(surface(q))) { uv = q; break; }
        }
        let crest = smoothstep(0.60, 0.74, h0 + slope.x * 0.10);
        glint = crest * 0.16 + ring.z * 0.55;
        // broken line of foam where the water meets a wall
        let near = f32(!is_water(surface(in.uv + vec2(0.0, -0.16 - 0.05 * h0) / size))) + f32(!is_water(surface(in.uv + vec2(0.13, 0.05) / size)))
            + f32(!is_water(surface(in.uv + vec2(-0.13, 0.05) / size)));
        foam = min(near, 1.0) * smoothstep(0.42, 0.60, noise(p * 3.7 + vec2(t * 0.35, -t * 0.2)));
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
        let cast = (1.0 - smoothstep(0.18 + edge, 0.72 + edge, lit)) * m.key.w;
        colour = mix(colour, colour * m.shade.rgb, cast);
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

    let mist = mist_amount(m.weather, world, t);
    colour = mix(colour, m.weather.mist.rgb, mist);

    // picture edge sinks into the dark, so the end of the world never shows as a line
    let rim = min(min(in.uv.x, 1.0 - in.uv.x) * size.x, min(in.uv.y, 1.0 - in.uv.y) * size.y);
    colour *= smoothstep(-0.1, 1.3, rim);
    return vec4(colour * (1.0 - m.shade.w), 1.0);
}
