// People and creatures: painted skin, two-tone brushed light taken from the location, ink outline, and
// occlusion against the painted scenery.
#import bevy_pbr::{
    mesh_functions,
    skinning,
    forward_io::Vertex,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::{view, globals, lights},
    shadows::fetch_directional_shadow,
}
#import "shaders/place.wgsl"::{Frame, Weather, picture_uv, stored_height, noise, wind_offset, mist_amount, flame}

struct Person {
    frame: Frame,
    weather: Weather,
    feet: vec4<f32>,       // world position, w: outline width in metres
    ambient: vec4<f32>,    // light of the painting around them, w: 1 when the height map is in use
    key: vec4<f32>,        // towards the key light, w: strength
    key_colour: vec4<f32>, // w: strength of the light edge
    flash: vec4<f32>,      // colour laid over the skin, w: amount
    look: vec4<f32>,       // x: opacity where scenery hides them, y: dissolve 0..1, z: seed, w: fade to black
    lamps: array<vec4<f32>, 8>,  // four nearest lights: position and reach, colour and strength
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Person;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var skin_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var skin_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var height_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var aux_map: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(5) var aux_sampler: sampler;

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
    out.world += out.normal * m.feet.w * brush;
#endif
    out.position = position_world_to_clip(out.world);
#ifdef OUTLINE
    out.position.z -= 0.00006 * out.position.w;
#endif
    return out;
}

// 1 where the person is in front of the painted scenery, smooth over one stored pixel.
fn in_front(world: vec3<f32>) -> f32 {
    if (m.ambient.w < 0.5) { return 1.0; }
    var uv = picture_uv(m.frame, world);
    let size = vec2(m.frame.right.w, m.frame.up.w);
    let sway = textureSampleLevel(aux_map, aux_sampler, uv, 0.0).b;
    if (sway > 0.02) {
        uv += wind_offset(uv * size, globals.time, sway * m.weather.wind) * vec2(1.0, -1.0) / size;
    }
    let dims = vec2<f32>(textureDimensions(height_map));
    let q = uv * dims - 0.5;
    let i = vec2<i32>(floor(q));
    let f = fract(q);
    let top = vec2<i32>(dims) - 1;
    var seen: array<f32, 4>;
    for (var k = 0; k < 4; k++) {
        let c = clamp(i + vec2(k & 1, k >> 1u), vec2(0), top);
        seen[k] = f32(stored_height(textureLoad(height_map, c, 0)) < world.y + 0.14);
    }
    return mix(mix(seen[0], seen[1], f.x), mix(seen[2], seen[3], f.x), f.y);
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let t = globals.time;
    let seen = in_front(in.world);
    // dissolve from the ragged edge of a noise field
    let burn = noise(in.world.xy * 9.0 + m.look.z) * 0.7 + noise(in.world.zy * 23.0) * 0.3;
    if (m.look.y > 0.0 && burn < m.look.y * 1.05) { discard; }
#ifdef OUTLINE
    let ink = vec3(0.012, 0.010, 0.016) + m.ambient.rgb * 0.02;
    let mist_line = mist_amount(m.weather, in.world, t);
    return vec4(mix(mix(ink, m.flash.rgb, m.flash.w * 0.5), m.weather.mist.rgb, mist_line) * (1.0 - m.look.w), seen);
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
        light += colour.rgb * colour.w * fall * (0.22 + side) * flame(t, f32(i) + at.x, m.weather.flicker);
    }
    var colour = mix(skin * light, skin * (1.75 + 0.35 * sin(t * 2.3 + m.look.z)), glow);

    // thin cold edge on the side of the sky keeps them readable against the painting
    let edge = pow(1.0 - clamp(dot(n, to_viewer), 0.0, 1.0), 2.6) * smoothstep(-0.1, 0.7, n.y) * clear;
    colour += (m.key_colour.rgb * 0.75 + m.ambient.rgb * 0.5) * edge * m.key_colour.w;

    if (m.look.y > 0.0) {
        colour = mix(m.flash.rgb * 3.0, colour, smoothstep(0.0, 0.10, burn - m.look.y * 1.05));
    }
    colour = mix(colour, m.flash.rgb, m.flash.w);
    colour = mix(colour, m.weather.mist.rgb, mist_amount(m.weather, in.world, t) * 0.9);
    // behind scenery only a flat wash of the ambient light remains
    let hidden = m.ambient.rgb * 1.6 + vec3(0.02, 0.05, 0.06);
    return vec4(mix(hidden, colour, seen) * (1.0 - m.look.w), mix(m.look.x, 1.0, seen));
#endif
}
