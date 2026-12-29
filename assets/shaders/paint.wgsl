// Ink and paint of the interface: a painted mask in one colour, or a picture inside it.
#import bevy_render::globals::Globals
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Paint {
    colour: vec4<f32>,
    // what a gauge shows where it is empty, and what it has just lost
    empty: vec4<f32>,
    lost: vec4<f32>,
    // how far it is drawn, how full it is, how full it was, width of the mask in heights
    form: vec4<f32>,
    // how it is laid: 0 stretched, 1 a stroke that keeps its ends, 2 a flood without a mask,
    // 3 letters whose red says when a point is written, 4 a flood that draws back from the middle, 5 a ring,
    // 6 stretched and filled from below;
    // 1 if it runs from right to left; how full a gauge will be after the least and the most loss
    way: vec4<f32>,
    // the part of the picture that is shown: corner and size
    part: vec4<f32>,
}

@group(0) @binding(1) var<uniform> globals: Globals;
@group(1) @binding(0) var<uniform> paint: Paint;
@group(1) @binding(1) var mask: texture_2d<f32>;
@group(1) @binding(2) var mask_sampler: sampler;
@group(1) @binding(3) var picture: texture_2d<f32>;
@group(1) @binding(4) var picture_sampler: sampler;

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

fn up_to(level: f32, here: f32, soft: f32) -> f32 {
    return smoothstep(-soft, soft, level - here) * step(0.001, level);
}

// where to look in the picture: a whole one fills its piece without being stretched, a part is shown as asked for
fn look(uv: vec2<f32>, wide: f32) -> vec2<f32> {
    if any(paint.part != vec4(0.0, 0.0, 1.0, 1.0)) {
        return paint.part.xy + uv * paint.part.zw;
    }
    let size = vec2<f32>(textureDimensions(picture));
    let more = wide / (size.x / size.y);
    return (uv - 0.5) * vec2(min(more, 1.0), min(1.0 / more, 1.0)) + 0.5;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let wide = in.size.x / max(in.size.y, 1.0);
    let own = paint.form.w;
    let way = paint.way.x;
    let uv = vec2(mix(in.uv.x, 1.0 - in.uv.x, paint.way.y), in.uv.y);
    var at = uv;
    if way == 1.0 && wide > own {
        let x = uv.x * wide;
        let head = own * 0.30;
        let tail = own * 0.45;
        if x < head {
            at.x = x / own;
        } else if x > wide - tail {
            at.x = 1.0 - (wide - x) / own;
        } else {
            at.x = (head + (x - head) / (wide - head - tail) * (own - head - tail)) / own;
        }
    }
    let brushed = textureSample(mask, mask_sampler, at);
    let shown = textureSample(picture, picture_sampler, look(in.uv, wide));

    var ink = brushed.a;
    let drawn = paint.form.x;
    if way == 2.0 || way == 4.0 {
        // spreads from the middle, faster along the fibres of the paper
        let p = uv * vec2(wide, 1.0);
        let rough = grain(p * 3.0) * 0.55 + grain(p * 9.0) * 0.30 + grain(p * 31.0) * 0.15;
        let far = length((uv - 0.5) * vec2(1.25, 1.1));
        let outside = smoothstep(0.0, 0.05, far + rough * 0.42 - drawn * 1.38);
        ink = select(1.0 - outside, outside, way == 4.0);
    } else if way == 3.0 {
        ink *= smoothstep(0.0, 0.06, drawn * 1.06 - brushed.r);
    } else if drawn < 1.0 {
        let streak = grain(vec2(uv.x * 5.0, uv.y * 17.0));
        var front = uv.x;
        if way == 0.0 || way == 6.0 {
            front = length(uv - 0.5) * 1.35;
        } else if way == 5.0 {
            // clockwise from the gap where its ends nearly meet
            front = fract((atan2(uv.y - 0.5, uv.x - 0.5) + 0.62) / 6.2832);
        }
        ink *= smoothstep(0.0, 0.10, drawn * 1.30 - front - streak * 0.20);
    }

    var colour = paint.colour;
    if min(paint.form.y, paint.form.z) < 1.0 || paint.way.w < 1.0 {
        let streak = (grain(vec2(3.7, uv.y * 9.0)) - 0.5) * 0.05 / max(wide * 0.25, 1.0);
        var here = uv.x + streak;
        var soft = 0.6 / max(in.size.x, 1.0);
        if way == 6.0 {
            // a surface that is never quite still
            here = 1.0 - uv.y + (grain(vec2(uv.x * 6.0 + globals.time * 0.7, 1.9)) - 0.5) * 0.12;
            soft = 0.012;
        }
        let was = up_to(paint.form.z, here, soft);
        let full = up_to(paint.form.y, here, soft);
        // what a command would take breathes
        let taken = (1.0 - up_to(paint.way.z, here, soft)) * 0.55
            + (1.0 - up_to(paint.way.w, here, soft)) * 0.30;
        let breath = 0.62 + 0.38 * sin(globals.time * 5.0);
        colour = mix(mix(paint.empty, paint.lost, was), mix(paint.colour, paint.lost, taken * breath), full);
    }
    return vec4(colour.rgb * shown.rgb, colour.a * shown.a * ink);
}
