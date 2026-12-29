// A landscape on paper: its picture is painted on white, which is where the paper stays bare. Its ends
// run out, and what lies ahead of the traveller is only sketched in pale ink.
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Land {
    // the part of the picture: left, top, width, height
    cut: vec4<f32>,
    // how softly it ends at the left, top, right and bottom, in parts of the node
    fade: vec4<f32>,
    // ink of what is still to come
    pale: vec4<f32>,
    paper: vec4<f32>,
    // where the paint ends and how softly, along x or y (1 or -1 towards what is ahead)
    front: vec4<f32>,
}

@group(1) @binding(0) var<uniform> land: Land;
@group(1) @binding(1) var picture: texture_2d<f32>;
@group(1) @binding(2) var picture_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1031, 0.1137)) + dot(fract(p * 0.071), vec2(19.19, 7.3));
    return fract(sin(q.x * 12.9898 + q.y * 78.233) * 43758.547);
}

fn grain(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
        mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
        u.y,
    );
}

// Four samples for every pixel, since the picture is larger than it is shown on small screens.
fn look(uv: vec2<f32>) -> vec3<f32> {
    let right = dpdx(uv) * 0.25;
    let down = dpdy(uv) * 0.25;
    return 0.25 * (textureSampleLevel(picture, picture_sampler, uv + right + down, 0.0)
        + textureSampleLevel(picture, picture_sampler, uv + right - down, 0.0)
        + textureSampleLevel(picture, picture_sampler, uv - right + down, 0.0)
        + textureSampleLevel(picture, picture_sampler, uv - right - down, 0.0)).rgb;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * vec2(in.size.x / max(in.size.y, 1.0), 1.0);
    let rough = grain(p * 4.0) * 0.6 + grain(p * 13.0) * 0.4 - 0.5;
    let seen = look(land.cut.xy + in.uv * land.cut.zw);
    // mineral colours lie on the paper like glass: its own tone comes through
    let colour = seen * land.paper.rgb;
    let paint = smoothstep(0.0, 0.06, 1.0 - min(seen.r, min(seen.g, seen.b)));
    let dark = 1.0 - dot(seen, vec3(0.30, 0.55, 0.15));

    let ends = vec4(in.uv, 1.0 - in.uv) + rough * 0.35 * land.fade;
    let edge = smoothstep(vec4(0.0), max(land.fade, vec4(0.0001)), ends);
    let whole = edge.x * edge.y * edge.z * edge.w;

    let ahead = dot(in.uv, land.front.zw) - land.front.x + rough * land.front.y * 0.9;
    let done = 1.0 - smoothstep(-land.front.y * 0.5, land.front.y * 0.5, ahead);
    return vec4(
        mix(land.pale.rgb, colour, done),
        mix(land.pale.a * dark, paint, done) * whole,
    );
}
