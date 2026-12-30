// Battle effects: brush strokes and painted marks, all in one mesh that src/game/vfx/canvas.rs builds
// every frame. Colours are premultiplied, so a mark can cover and shine at once.
#import bevy_pbr::{mesh_functions, view_transformations::position_world_to_clip}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var brush: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var brush_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var marks: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var marks_sampler: sampler;

struct Vertex {
    @builtin(instance_index) instance: u32,
    @location(0) position: vec3<f32>,
    @location(1) uv: vec4<f32>,
    @location(2) ink: vec4<f32>,
    @location(3) body: vec4<f32>,
    @location(4) light: vec4<f32>,
    @location(5) how: vec4<f32>,
};

struct Out {
    @builtin(position) position: vec4<f32>,
    // stroke: along 0..1, then pixels: from the middle line, along, half the width
    // mark: texture position; wash: -1..1; facet: pixels from the rim, tone, pixels along and across
    // flame: across -1..1, up 0..1, how far it has burnt upwards, height over width
    @location(0) uv: vec4<f32>,
    @location(1) ink: vec4<f32>,    // a: opacity
    @location(2) body: vec4<f32>,   // a: how much the light parts shine
    @location(3) light: vec4<f32>,  // a: dryness
    // kind, seed, share worn away, side of a stroke that is light -1..1 or softness of a mark's rim
    @location(4) how: vec4<f32>,
    @location(5) at: vec2<f32>,
};

@vertex
fn vertex(v: Vertex) -> Out {
    var out: Out;
    let world = mesh_functions::mesh_position_local_to_world(
        mesh_functions::get_world_from_local(v.instance), vec4(v.position, 1.0));
    out.position = position_world_to_clip(world.xyz);
    out.uv = v.uv;
    out.ink = vec4(pow(v.ink.rgb, vec3(2.2)), v.ink.a);
    out.body = vec4(pow(v.body.rgb, vec3(2.2)), v.body.a);
    out.light = vec4(pow(v.light.rgb, vec3(2.2)), v.light.a);
    out.how = v.how;
    out.at = v.position.xy;
    return out;
}

fn laid(colour: vec3<f32>, cover: f32, shine: f32) -> vec4<f32> {
    return vec4(colour * cover * (1.0 + 0.45 * shine), cover * (1.0 - 0.55 * shine));
}

fn hairs(at: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(brush, brush_sampler, at, 0.0);
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let kind = in.how.x;
    let seed = in.how.y;
    let worn = in.how.z;
    let dry = in.light.a;
    let paper = hairs(in.at / vec2(430.0, 230.0)).b;
    // sampled for every kind: derivatives need uniform control flow
    let mark = textureSample(marks, marks_sampler, in.uv.xy);

    if (kind < 0.5) {
        let along = in.uv.x;
        let w = max(in.uv.w, 0.01);
        let v = clamp(in.uv.y / w, -1.0, 1.0);
        let at = vec2(in.uv.z / 470.0 + seed * 0.377, in.uv.y / 170.0 + seed * 0.619);
        let fine = hairs(at);
        let wide = hairs(at * vec2(0.63, 0.41) + 0.31);
        let inner = 1.0 - abs(v);
        // bristles end at different places
        let rag = (fine.r * 0.7 + paper * 0.3) * min(w * 0.5, 12.0) * (0.12 + dry);
        var cover = smoothstep(rag - 0.7, rag + 0.9, inner * w);
        // and run out of paint towards the start of a stroke, which was laid first
        let load = fine.g * 0.62 + wide.g * 0.22 + inner * 0.16;
        let thirst = dry * (0.16 + 0.80 * pow(1.0 - along, 1.2));
        let gone = mix(thirst, 1.12, worn) - 0.04;
        cover *= smoothstep(gone - 0.05, gone + 0.05, load);
        // the pigment lies in streaks and gathers on one side
        let tone = 0.46 + 0.64 * (fine.r - 0.5) + 0.46 * (wide.g - 0.5) + 0.66 * v * in.how.w + 0.16 * inner;
        var colour = mix(in.ink.rgb, in.body.rgb, smoothstep(0.08, 0.40, tone));
        let bright = smoothstep(0.60, 0.98, tone);
        colour = mix(colour, in.light.rgb, bright) * (0.86 + 0.28 * paper);
        return laid(colour, cover * in.ink.a, in.body.a * bright);
    }
    if (kind < 1.5) {
        let soft = in.how.w;
        let edge = worn * 1.04;
        // the last scrap of it does not stay behind as a flat patch
        let cover = smoothstep(edge, edge + 0.09 + 0.5 * soft, mark.r) * (1.0 - smoothstep(0.62, 0.95, worn));
        var colour = mix(in.ink.rgb, in.body.rgb, smoothstep(0.0, 0.48, mark.g));
        let bright = smoothstep(0.48, 0.98, mark.g);
        colour = mix(colour, in.light.rgb, bright);
        // the line stays where a crisp mark is worn away
        let torn = (1.0 - smoothstep(0.0, 0.16, mark.r - edge)) * step(0.01, worn) * 0.8 * (1.0 - 2.0 * soft);
        colour = mix(colour, in.ink.rgb, max(mark.b, torn) * dry) * (0.88 + 0.24 * paper);
        return laid(colour, cover * in.ink.a, in.body.a * bright);
    }
    if (kind < 2.5) {
        let r = length(in.uv.xy);
        let fall = clamp(1.0 - r, 0.0, 1.0);
        let soft = fall * fall * (3.0 - 2.0 * fall);
        let cover = clamp(soft * (0.72 + 0.56 * paper), 0.0, 1.0) * in.ink.a;
        return laid(mix(in.body.rgb, in.light.rgb, soft), cover, in.body.a);
    }
    if (kind < 3.5) {
        // facet of a crystal or slab, brushed along its length; `dry` roughens it
        let at = vec2(in.uv.z / 470.0 + seed * 0.377, in.uv.w / 170.0 + in.uv.y * 0.9 + seed * 0.619);
        let fine = hairs(at);
        let rough = hairs(at * vec2(1.9, 0.8) + 0.43).r - 0.5;
        let tone = clamp(in.uv.y + (fine.r - 0.5) * (0.22 + 0.30 * dry) + rough * 0.62 * dry * dry
            + (paper - 0.5) * 0.35, 0.0, 1.0);
        var colour = mix(in.ink.rgb, in.body.rgb, smoothstep(0.0, 0.5, tone));
        let bright = smoothstep(0.5, 1.0, tone);
        colour = mix(colour, in.light.rgb, bright);
        let rim = 1.0 - smoothstep(0.9 + paper * 1.4, 2.2 + paper * 1.8, in.uv.x);
        colour = mix(colour, in.ink.rgb, rim * 0.9);
        let gone = worn * 1.1 - 0.05;
        let cover = smoothstep(gone - 0.04, gone + 0.04, paper);
        return laid(colour, cover * in.ink.a, in.body.a * bright);
    }
    // flame: a tongue whose outline is torn by streaks that run upwards
    let y = clamp(in.uv.y, 0.0, 1.0);
    let t = in.uv.z;
    let high = y * in.uv.w;
    let sway = hairs(vec2(in.uv.x * 0.10 + seed * 0.37, high * 0.16 - t * 0.55)).b - 0.5;
    let x = in.uv.x + sway * 1.5 * pow(y, 1.2);
    let quick = hairs(vec2(high * 0.22 - t * 0.90, x * 0.11 + seed * 0.61)).g;
    let slow = hairs(vec2(high * 0.10 - t * 0.50 + 0.4, x * 0.05 + seed * 0.29)).g;
    let wide = 0.90 * pow(1.0 - y, 0.62) * (0.52 + 1.10 * y) * sqrt(clamp(0.12 + y * 9.0, 0.0, 1.0));
    let deep = 1.0 - abs(x) / max(wide, 0.02);
    let heat = deep * 0.80 + (quick * 0.55 + slow * 0.45 - 0.5) * (0.35 + 1.25 * y) - 0.42 * pow(y, 1.5) - worn * (0.95 + y);
    let rim = 1.0 - smoothstep(0.0, 0.12, heat);
    let tone = heat * 0.95 + 0.42 * (1.0 - y) * clamp(deep, 0.0, 1.0) + 0.10 * (quick - 0.5) - 0.12 * rim;
    var colour = mix(in.ink.rgb, in.body.rgb, smoothstep(0.0, 0.20, tone));
    let bright = smoothstep(0.38, 0.85, tone);
    colour = mix(colour, in.light.rgb, bright) * (0.88 + 0.24 * paper);
    return laid(colour, smoothstep(0.0, 0.07, heat) * in.ink.a, in.body.a * bright);
}
