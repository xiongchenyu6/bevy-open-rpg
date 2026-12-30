// People and creatures: painted skin, two-tone brushed light taken from the location, ink outline, and
// occlusion against the painted scenery.
#ifdef PREPASS_PIPELINE
#import bevy_pbr::prepass_io::VertexOutput
#else
#import bevy_pbr::{
    mesh_functions,
    skinning,
    forward_io::Vertex,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::{view, globals, lights},
    shadows::fetch_directional_shadow,
}
#endif
#import "shaders/place.wgsl"::{Frame, Weather, LEAF, FLAME, AIR, is, light_of, picture_uv, stored_height, noise, stirred, mist_amount}

struct Person {
    frame: Frame,
    weather: Weather,
    feet: vec4<f32>,       // world position, w: outline width in metres
    ambient: vec4<f32>,    // light of the painting around them, w: 1 when the height map is in use
    key: vec4<f32>,        // towards the key light, w: strength
    key_colour: vec4<f32>, // w: strength of the light edge
    flash: vec4<f32>,      // colour laid over the skin, w: amount
    look: vec4<f32>,       // x: opacity of the outline where scenery hides them, y: dissolve 0..1, z: seed, w: fade to black
    lamps: array<vec4<f32>, 8>,  // four nearest lights: position and reach, colour and strength
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Person;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var skin_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var skin_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var height_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var aux_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(5) var aux_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(6) var picture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(7) var picture_sampler: sampler;

// Metres above the feet: what is lower never lies in front of anybody, so no kerb or step takes their feet.
const STEP: f32 = 0.36;
// Pixels that the outline is wide at least where scenery covers them: there it is all there is to see.
const LINE: f32 = 1.7;

// What is left of somebody who dissolves, below 0 nothing, from 0.34 all of it: dry strokes wipe the figure off the
// picture along the wind. Measured in the picture plane, so that a hole goes through the body and its outline alike.
fn left_of(world: vec3<f32>) -> f32 {
    if (m.look.y <= 0.0) { return 1.0; }
    let p = vec2(dot(world, m.frame.right.xyz), dot(world, m.frame.up.xyz));
    let along = vec2(p.x * 0.92 + p.y * 0.39, p.y * 0.92 - p.x * 0.39);
    let strokes = noise(along * vec2(1.6, 7.0) + m.look.z) * 0.6 + noise(along * vec2(5.0, 46.0)) * 0.4;
    return smoothstep(0.18, 0.82, strokes) + 0.34 - m.look.y * 1.40;
}

#ifdef PREPASS_PIPELINE
// the shadow goes with them
@fragment
fn fragment(in: VertexOutput) {
    if (left_of(in.world_position.xyz) < 0.0) { discard; }
}
#else
struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
#ifdef SKINNED
    let from_local = skinning::skin_model(v.joint_indices, v.joint_weights, v.instance_index);
    out.normal = skinning::skin_normals(from_local, v.normal);
#else
    let from_local = mesh_functions::get_world_from_local(v.instance_index);
    out.normal = mesh_functions::mesh_normal_local_to_world(v.normal, v.instance_index);
#endif
    out.world = mesh_functions::mesh_position_local_to_world(from_local, vec4(v.position, 1.0)).xyz;
    out.uv = v.uv;
#ifdef OUTLINE
    // a brush line swells and thins
    let brush = 0.55 + 0.9 * noise(v.position.xy * 9.0 + v.position.z * 5.0 + m.look.z);
    out.world += out.normal * select(m.feet.w, max(m.feet.w, LINE * pixel()), covered(out.world)) * brush;
#endif
    out.position = position_world_to_clip(out.world);
#ifdef OUTLINE
    out.position.z -= 0.00006 * out.position.w;
#endif
    return out;
}

// Metres that one pixel of the screen shows.
fn pixel() -> f32 { return 2.0 / (view.clip_from_view[1][1] * view.viewport.w); }

// Lower than this at the picture's place of a point the scenery does not hide it.
fn hides_from(world: vec3<f32>) -> f32 { return max(world.y + 0.14, m.feet.y + STEP); }

fn covered(world: vec3<f32>) -> bool {
    let s = textureLoad(height_map, vec2<i32>(picture_uv(m.frame, world) * vec2<f32>(textureDimensions(height_map))), 0);
    return m.ambient.w > 0.5 && stored_height(s) > hides_from(world) && !is(s.b, AIR) && !is(s.b, FLAME);
}

// Whoever walks through ferns and grass stands in them, not on them: what grows no higher than a step hides the feet.
fn wades(world: vec3<f32>, s: vec4<f32>) -> bool {
    let high = stored_height(s);
    return is(s.b, LEAF) && high > world.y + 0.05 && high < m.feet.y + STEP;
}

// How much of the figure shows in front of the painted scenery, 0..1, and how much of it stands in low plants. The edge
// runs smoothly between the stored pixels and is as sharp as the screen; leaves and flames lie over the figure in the
// strokes they are painted with.
fn in_front(world: vec3<f32>) -> vec2<f32> {
    if (m.ambient.w < 0.5) { return vec2(1.0, 0.0); }
    var uv = picture_uv(m.frame, world);
    let size = vec2(m.frame.right.w, m.frame.up.w);
    let dims = vec2<f32>(textureDimensions(height_map));
    let much = textureSampleLevel(aux_map, aux_sampler, uv, 0.0).b;
    if (much > 0.02) {
        let kind = textureLoad(height_map, clamp(vec2<i32>(uv * dims), vec2(0), vec2<i32>(dims) - 1), 0).b;
        uv += stirred(kind, much, uv * size, globals.time, m.weather) * vec2(1.0, -1.0) / size;
    }
    let q = uv * dims - 0.5;
    let i = vec2<i32>(floor(q));
    let f = fract(q);
    let g = 1.0 - f;
    var across = array<vec2<f32>, 4>(g * g * g / 6.0, (4.0 - 6.0 * f * f + 3.0 * f * f * f) / 6.0, (4.0 - 6.0 * g * g + 3.0 * g * g * g) / 6.0, f * f * f / 6.0);
    let top = vec2<i32>(dims) - 1;
    let level = hides_from(world);
    var solid = 0.0;
    var plants = 0.0;
    var leaves = 0.0;
    var fire = 0.0;
    for (var y = 0; y < 4; y++) {
        for (var x = 0; x < 4; x++) {
            let s = textureLoad(height_map, clamp(i + vec2(x, y) - 1, vec2(0), top), 0);
            let share = across[x].x * across[y].y;
            if (wades(world, s)) { plants += share; continue; }
            if (stored_height(s) < level || is(s.b, AIR)) { continue; }
            if (is(s.b, LEAF)) { leaves += share; } else if (is(s.b, FLAME)) { fire += share * m.weather.fires; } else { solid += share; }
        }
    }
    // stored pixels to one pixel of the screen; across an edge the sum above rises by two thirds in each of them
    let soft = min(0.45, 0.5 * pixel() * dims.x / size.x);
    var hidden = smoothstep(0.5 - soft, 0.5 + soft, solid + plants + leaves * 0.5);
    if (leaves + fire > 0.0) {
        let here = light_of(textureSampleLevel(picture, picture_sampler, uv, 0.0).rgb);
        hidden = max(hidden, smoothstep(0.0, 0.5, fire) * smoothstep(0.12, 0.34, here) * 0.94);
        let around = light_of(textureSampleLevel(picture, picture_sampler, uv, 5.0).rgb);
        let stroke = 1.0 - smoothstep(0.55, 0.95, here / max(around, 0.001));
        hidden = max(hidden, smoothstep(0.05, 0.6, leaves) * (0.25 + 0.75 * stroke));
    }
    return vec2(1.0 - hidden, smoothstep(0.0, 0.5, plants));
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let t = globals.time;
    let front = in_front(in.world);
    let seen = front.x;
    let left = left_of(in.world);
    if (left < 0.0) { discard; }
#ifdef OUTLINE
    let ink = vec3(0.012, 0.010, 0.016) + m.ambient.rgb * 0.02;
    let mist_line = mist_amount(m.weather, in.world, t);
    var line = mix(mix(ink, m.flash.rgb * 0.12, m.flash.w), m.weather.mist.rgb, mist_line);
    // over what hides them, though not over grass at their feet, the line goes on: pale, and paler the lighter the
    // scenery is, in ink on what is bright
    let under = light_of(textureSampleLevel(picture, picture_sampler, picture_uv(m.frame, in.world), 5.0).rgb);
    let pale = vec3(1.0, 0.95, 0.82) * min(0.20 + 3.6 * under, 0.80);
    line = mix(mix(pale, ink, smoothstep(0.17, 0.24, under)), line, seen);
    return vec4(line * (1.0 - m.look.w), mix(m.look.x * (1.0 - front.y), 1.0, seen));
#else
    let painted = textureSample(skin_map, skin_sampler, in.uv);
    let skin = painted.rgb;
    // eyes, lamps and embers shine by themselves; the skin's alpha is 1 where nothing does
    let glow = clamp((1.0 - painted.a) / 0.9, 0.0, 1.0);
    let n = normalize(in.normal);
    let to_viewer = -m.frame.view.xyz;
    let brush = (noise(in.uv * 110.0) - 0.5) * 0.10;

    let view_z = (view.view_from_world * vec4(in.world, 1.0)).z;
    var clear = 1.0;
    if (lights.n_directional_lights > 0u) {
        clear = fetch_directional_shadow(0u, vec4(in.world, 1.0), n, view_z, in.position.xy);
    }
    let facing = dot(n, m.key.xyz) * 0.5 + 0.5;
    let lit = smoothstep(0.50, 0.62, facing + brush) * mix(0.25, 1.0, clear);
    let sky = mix(0.58, 1.0, n.y * 0.5 + 0.5);
    var light = m.ambient.rgb * sky + m.key_colour.rgb * m.key.w * lit;
    for (var i = 0; i < 4; i++) {
        let at = m.lamps[i * 2];
        let colour = m.lamps[i * 2 + 1];
        if (colour.w <= 0.0) { continue; }
        let to = at.xyz - in.world;
        let d = length(to);
        let fall = pow(clamp(1.0 - d / at.w, 0.0, 1.0), 1.5) / (1.0 + d * d * 0.22);
        let side = smoothstep(0.38, 0.62, dot(n, to / max(d, 0.01)) * 0.5 + 0.5 + brush);
        light += colour.rgb * colour.w * fall * (0.22 + side);
    }
    var colour = mix(skin * light, skin * (1.75 + 0.35 * sin(t * 2.3 + m.look.z)), glow);

    // thin cold edge on the side of the sky keeps them readable against the painting
    let edge = pow(1.0 - clamp(dot(n, to_viewer), 0.0, 1.0), 2.6) * smoothstep(-0.1, 0.7, n.y) * clear;
    colour += (m.key_colour.rgb * 0.75 + m.ambient.rgb * 0.5) * edge * m.key_colour.w;

    // ink gathers along the edge of what is left, and behind it the figure pales
    let pale = m.flash.rgb * (0.10 + 0.55 * light_of(colour));
    colour = mix(pale, colour, smoothstep(0.10, 0.34, left)) * smoothstep(0.0, 0.09, left);
    // a glaze: it takes the brightness of what it covers, so ink in the drawing stays ink
    let tone = 0.03 + light_of(colour);
    colour = mix(colour, m.flash.rgb * tone, m.flash.w);
    colour = mix(colour, m.weather.mist.rgb, mist_amount(m.weather, in.world, t) * 0.9);
    return vec4(colour * (1.0 - m.look.w), seen);
#endif
}
#endif
