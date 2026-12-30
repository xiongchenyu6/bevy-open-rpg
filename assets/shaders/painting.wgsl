// The painted location: a flat picture that knows the height, slope and surface of every pixel, so it can
// take shadows, moving light, water, wind and rain.
#import bevy_pbr::{
    forward_io::Vertex,
    mesh_functions::{get_world_from_local, mesh_position_local_to_world},
    mesh_view_bindings::{view, globals, lights},
    shadows::fetch_directional_shadow,
    view_transformations::position_world_to_clip,
}
#import "shaders/place.wgsl"::{Frame, Weather, LEAF, FLAME, AIR, WATER, is, light_of, world_at, stored_height, hash2, hash1, noise, stirred, mist_amount}

const LAMPS: u32 = 48u;
const GLOWS: u32 = 8u;

struct Painting {
    frame: Frame,
    weather: Weather,
    key: vec4<f32>,      // towards the light that throws shadows, w: shadow strength
    shade: vec4<f32>,    // colour a shadow tints towards, w: fade to black 0..1
    counts: vec4<u32>,   // lamps in sight, places that lost their light, moving lights
    pointed: vec4<f32>,  // where somebody pointed, w: 0 just now .. 1 gone
    lamps: array<vec4<f32>, LAMPS>,       // position, w: how much brighter or darker than painted it burns now
    flames: array<vec4<f32>, LAMPS>,      // foot in the picture, metres right and up of its middle, z: height, w: how fast the light falls off
    quenched: array<vec4<f32>, 4>,        // position, w: reach
    quench: vec4<f32>,                    // how much of the light is gone at each of them
    glow_at: array<vec4<f32>, GLOWS>,   // moving lights: position, w: reach
    glow_colour: array<vec4<f32>, GLOWS>,
    later_at: vec4<f32>,  // the part that can change: left upper corner, size
    later: vec4<f32>,     // where it is a gate: middle of its opening, width of a leaf; z: how far it has changed
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Painting;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var picture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var picture_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var height_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var aux_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(5) var aux_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(6) var later_picture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(7) var later_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(8) var leaves_mask: texture_2d<f32>;   // r: the opening, g: its image in the water

struct Surface {
    height: f32,
    // shares of the four stored pixels around the point
    water: f32,
    leaves: f32,
};

// What the picture shows here, running smoothly from one stored pixel to the next, so that no edge has steps.
fn surface(uv: vec2<f32>) -> Surface {
    let dims = vec2<f32>(textureDimensions(height_map));
    let q = uv * dims - 0.5;
    let i = vec2<i32>(floor(q));
    let f = fract(q);
    let top = vec2<i32>(dims) - 1;
    var out = Surface(0.0, 0.0, 0.0);
    for (var k = 0; k < 4; k++) {
        let c = vec2(k & 1, k >> 1u);
        let s = textureLoad(height_map, clamp(i + c, vec2(0), top), 0);
        let share = mix(1.0 - f.x, f.x, f32(c.x)) * mix(1.0 - f.y, f.y, f32(c.y));
        out.height += stored_height(s) * share;
        out.water += select(0.0, share, is(s.b, WATER));
        out.leaves += select(0.0, share, is(s.b, LEAF));
    }
    return out;
}

// How much of its light the picture has lost here.
fn darkness(p: vec3<f32>) -> f32 {
    var gone = 0.0;
    for (var i = 0u; i < m.counts.y; i++) {
        let at = m.quenched[i];
        gone = max(gone, m.quench[i] * (1.0 - smoothstep(0.55, 1.0, distance(p.xz, at.xz) / at.w)));
    }
    return gone;
}

// 1 where the painted flame itself is.
fn burns(uv: vec2<f32>) -> f32 {
    let q = textureGather(2, height_map, aux_sampler, uv);
    let on = step(abs(q - FLAME), vec4(0.01));
    let f = fract(uv * vec2<f32>(textureDimensions(height_map)) - 0.5);
    return smoothstep(0.2, 0.8, mix(mix(on.w, on.z, f.x), mix(on.x, on.y, f.x), f.y));
}

fn height_at(uv: vec2<f32>) -> f32 {
    let dims = vec2<f32>(textureDimensions(height_map));
    return stored_height(textureLoad(height_map, clamp(vec2<i32>(uv * dims), vec2(0), vec2<i32>(dims) - 1), 0));
}

struct Ash {
    colour: vec3<f32>,
    share: f32,        // how much of it shows instead of the flame
    world: vec3<f32>,  // where what lies behind the flame is
};

// A painted flame that loses its light sinks from its tip to its foot. Behind it comes out what the picture shows to both sides
// of it, turned over like the page of a book.
fn died(uv: vec2<f32>, size: vec2<f32>) -> Ash {
    let plane = vec2(uv.x - 0.5, 0.5 - uv.y) * size;
    for (var i = 0u; i < m.counts.x; i++) {
        let flame = m.flames[i];
        let d = plane - flame.xy;
        let half = flame.z * 0.6 + 0.45;
        if (flame.z <= 0.0 || abs(d.x) > half || d.y < -flame.z * 0.8 - 0.1 || d.y > flame.z * 1.3 + 0.3) { continue; }
        let gone = darkness(m.lamps[i].xyz);
        let right = uv + vec2(2.0 * (half - d.x) / size.x, 0.0);
        let left = right - vec2(4.0 * half / size.x, 0.0);
        let seen = mix(textureSampleLevel(picture, picture_sampler, left, 1.0).rgb, textureSampleLevel(picture, picture_sampler, right, 1.0).rgb,
            smoothstep(-0.35, 0.35, d.x / half));
        let still = 1.2 - 2.0 * gone;   // share of its height that still burns
        return Ash(seen,
            smoothstep(still - 0.12, still + 0.12, d.y / flame.z) * step(0.02, gone),
            world_at(m.frame, uv, min(height_at(left), height_at(right))));
    }
    return Ash(vec3(0.0), 0.0, vec3(0.0));
}

// The part that can change, as far as it has: the second picture comes up. A gate shuts: its two leaves slide together over
// the light in the opening, and around it, and on the water, the light goes with them. Lengths are pixels of that picture.
fn changed(now: vec3<f32>, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>) -> vec3<f32> {
    let p = (uv - m.later_at.xy) / m.later_at.zw;
    if (m.later.z <= 0.0 || any(abs(p - 0.5) >= vec2(0.5))) { return now; }
    let size = vec2<f32>(textureDimensions(later_picture));
    let px = dx / m.later_at.zw;
    let py = dy / m.later_at.zw;
    let after = textureSampleGrad(later_picture, later_sampler, p, px, py);
    if (m.later.y == 0.0) { return mix(now, after.rgb, after.a * m.later.z); }

    let mask = textureSampleGrad(leaves_mask, later_sampler, p, px, py).rg;
    let gap = (1.0 - m.later.z) * m.later.y * size.x;
    let side = (p.x - m.later.x) * size.x;
    let past = abs(side) - gap;    // how far from the edge of its leaf, below 0 in the light
    let leaf = textureSampleGrad(later_picture, later_sampler, p - vec2(sign(side) * gap / size.x, 0.0), px, py).rgb;
    let pixel = max(length(vec2(px.x, py.x)) * size.x, 1.0);
    let stone = clamp(past / pixel + 0.5, 0.0, 1.0) * mask.r;

    let wave = 4.0 * sin(p.y * size.y * 0.16) + 3.0 * sin(p.y * size.y * 0.37 + 1.0);
    let water = smoothstep(0.0, 1.0, (past + wave) / 70.0 + 0.2 + m.later.z * 0.6);
    let gone = after.a * (1.0 - mask.r) * mix(m.later.z, water, mask.g);
    // the leaves throw a little shadow into the light beside them, and it catches their edges
    let light = now * (1.0 - 0.55 * exp(min(past, 0.0) / 14.0) * mask.r);
    let edge = exp(-max(past, 0.0) / 16.0) * min(1.0, gap / 24.0);
    return mix(mix(light, after.rgb, gone), mix(leaf, vec3(1.0, 0.402, 0.305), edge * 0.4), stone);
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

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    // how much brighter or darker than painted the lamps make it: too smooth to be worked out for every pixel
    @location(1) breath: f32,
};

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    out.position = position_world_to_clip(mesh_position_local_to_world(get_world_from_local(v.instance_index), vec4(v.position, 1.0)).xyz);
    out.uv = v.uv;
    let world = world_at(m.frame, v.uv, height_at(v.uv));
    for (var i = 0u; i < m.counts.x; i++) {
        let lamp = m.lamps[i];
        let to = lamp.xyz - world;
        let far = dot(to, to) * m.flames[i].w;
        let near = max(1.0 - far / 12.0, 0.0);
        out.breath += lamp.w * near * near / (1.0 + far);
    }
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let t = globals.time;
    let size = vec2(m.frame.right.w, m.frame.up.w);
    let dx = dpdx(in.uv);
    let dy = dpdy(in.uv);
    var uv = in.uv;

    // leaves, cloth, flames and what floats
    var fire = false;
    let much = textureSampleGrad(aux_map, aux_sampler, uv, dx, dy).b;
    if (much > 0.02) {
        let dims = vec2<f32>(textureDimensions(height_map));
        let kind = textureLoad(height_map, clamp(vec2<i32>(uv * dims), vec2(0), vec2<i32>(dims) - 1), 0).b;
        fire = is(kind, FLAME) || is(kind, AIR);
        uv += stirred(kind, much, uv * size, t, m.weather) * vec2(1.0, -1.0) / size;
    }
    let s = surface(uv);
    let water = s.water > 0.5;
    var world = world_at(m.frame, uv, s.height);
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
    if (fire) {
        // what is painted behind a flame stays where it is
        let still = textureSampleGrad(picture, picture_sampler, in.uv, dx, dy).rgb;
        let flame = max(burns(in.uv), burns(uv));
        colour = mix(still, colour, flame);
        if (m.counts.y > 0u) {
            let ash = died(in.uv, size);
            colour = mix(colour, ash.colour, ash.share * flame);
            world = mix(world, ash.world, ash.share * flame);
        }
    }
    colour = changed(colour, uv, dx, dy);
    let base = colour;

    if (water) {
        let sky = max(max(base.r, base.g), base.b);
        colour += (base * 1.6 + vec3(0.035, 0.05, 0.06)) * glint;
        colour = mix(colour, base * 1.7 + vec3(0.05, 0.065, 0.07) * (0.4 + sky), foam * 0.38);
    }

    // breathing lamps: only the change is added, the light itself is painted
    let breath = max(in.breath, -0.45);   // the painting has other light than that of its lamps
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

    // where the light went out it is dark and cold
    let dark = darkness(world);
    if (dark > 0.0) {
        let l = light_of(colour);
        colour = mix(colour, vec3(0.62, 0.74, 0.95) * l * 0.5 / (1.0 + 3.0 * l) + colour * 0.06, dark);
    }

    // shadows of people
    let view_z = (view.view_from_world * vec4(world, 1.0)).z;
    if (lights.n_directional_lights > 0u && !water) {
        let lit = fetch_directional_shadow(0u, vec4(world, 1.0), normal, view_z, in.position.xy);
        let edge = noise(world.xz * 7.0) * 0.16;
        let shadow = (1.0 - smoothstep(0.18 + edge, 0.72 + edge, lit)) * m.key.w * (1.0 - s.leaves);
        colour = mix(colour, mix(vec3(light_of(colour)), colour, 0.6) * m.shade.rgb, shadow);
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
