// What people leave on the ground, laid over the painting before anybody stands on it: a wash of ink where a foot or
// a body touches it, and a ring where somebody steps into water.
#import bevy_pbr::{forward_io::Vertex, mesh_view_bindings::globals, view_transformations::position_world_to_clip}
#import "shaders/place.wgsl"::{Frame, picture_uv, world_at, stored_height, noise}

const MARKS: u32 = 128u;

struct Mark {
    at: vec4<f32>,     // w: how dark 0..1, or -1 .. -2 for a ring that begins and ends
    shape: vec4<f32>,  // direction on the ground, half the length and the width in metres
};

struct Marks {
    frame: Frame,
    ink: vec4<f32>,    // w: fade to black
    marks: array<Mark, MARKS>,
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Marks;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var height_map: texture_2d<f32>;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) @interpolate(flat) mark: u32,
};

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    out.mark = u32(v.position.z + 0.5);
    let mark = m.marks[out.mark];
    // the ground is seen at an angle: a round spot is lower than it is wide
    let wide = select(max(mark.shape.z, mark.shape.w) * 1.4, 0.8, mark.at.w < 0.0);
    let high = wide * 0.6 + 0.12;
    out.world = mark.at.xyz + (m.frame.right.xyz * v.position.x * wide + m.frame.up.xyz * v.position.y * high) * select(1.0, 0.0, mark.at.w == 0.0);
    out.position = position_world_to_clip(out.world);
    return out;
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let mark = m.marks[in.mark];
    let uv = picture_uv(m.frame, in.world);
    let dims = vec2<f32>(textureDimensions(height_map));
    let q = uv * dims - 0.5;
    let i = vec2<i32>(floor(q));
    let f = fract(q);
    let h = vec4(stored_height(textureLoad(height_map, i, 0)), stored_height(textureLoad(height_map, i + vec2(1, 0), 0)),
        stored_height(textureLoad(height_map, i + vec2(0, 1), 0)), stored_height(textureLoad(height_map, i + 1, 0)));
    let ground = world_at(m.frame, uv, mix(mix(h.x, h.y, f.x), mix(h.z, h.w, f.x), f.y));
    let d = ground - mark.at.xyz;
    // only the ground they stand on, not what is painted in front of it
    let level = 1.0 - smoothstep(0.14, 0.34, abs(d.y));
    if (mark.at.w < 0.0) {
        let age = -mark.at.w - 1.0;
        let far = length(d.xz);
        let brush = noise(vec2(atan2(d.z, d.x) * 2.2 + mark.at.x, age * 3.0)) * 0.7 + 0.3;
        let off = abs(far - (0.10 + 0.52 * sqrt(age)));
        let line = (1.0 - smoothstep(0.008, 0.024, off)) * brush * (1.0 - age) * level;
        let second = (1.0 - smoothstep(0.006, 0.018, abs(far - 0.30 * sqrt(age)))) * brush * (1.0 - age) * (1.0 - age) * level;
        return vec4(vec3(0.62, 0.68, 0.70) * (1.0 - m.ink.w), max(line, second * 0.8) * 0.7);
    }
    let local = vec2(dot(d.xz, mark.shape.xy), dot(d.xz, vec2(-mark.shape.y, mark.shape.x))) / mark.shape.zw;
    // the wash runs a little into the paper
    let r = length(local) + (noise(ground.xz * 19.0) - 0.5) * 0.34;
    let dark = mark.at.w * (0.40 * (1.0 - smoothstep(0.62, 0.80, r)) + 0.60 * (1.0 - smoothstep(0.20, 1.15, r))) * level;
    return vec4(m.ink.rgb * (1.0 - m.ink.w), dark);
}
