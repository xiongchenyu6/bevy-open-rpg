// Ink and paint of the interface: a painted mask in one colour, or a picture inside it.
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Paint {
    colour: vec4<f32>,
    // what a gauge shows where it is empty, and what it has just lost
    empty: vec4<f32>,
    lost: vec4<f32>,
    // how far it is drawn, how full it is, how full it was, width of the mask in heights
    form: vec4<f32>,
    // how it is laid: 0 stretched, 1 a stroke that keeps its ends, 2 a flood without a mask,
    // 3 letters whose red says when a point is written, 4 a flood that draws back from the middle
    way: vec4<f32>,
    // the part of the picture that is shown: corner and size
    part: vec4<f32>,
}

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

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let wide = in.size.x / max(in.size.y, 1.0);
    let own = paint.form.w;
    let way = paint.way.x;
    var at = in.uv;
    if way == 1.0 && wide > own {
        let x = in.uv.x * wide;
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
    let shown = textureSample(picture, picture_sampler, paint.part.xy + in.uv * paint.part.zw);

    var ink = brushed.a;
    let drawn = paint.form.x;
    if way == 2.0 || way == 4.0 {
        // spreads from the middle, faster along the fibres of the paper
        let p = in.uv * vec2(wide, 1.0);
        let rough = grain(p * 3.0) * 0.55 + grain(p * 9.0) * 0.30 + grain(p * 31.0) * 0.15;
        let far = length((in.uv - 0.5) * vec2(1.25, 1.1));
        let outside = smoothstep(0.0, 0.05, far + rough * 0.42 - drawn * 1.38);
        ink = select(1.0 - outside, outside, way == 4.0);
    } else if way == 3.0 {
        ink *= smoothstep(0.0, 0.06, drawn * 1.06 - brushed.r);
    } else if drawn < 1.0 {
        let streak = grain(vec2(in.uv.x * 5.0, in.uv.y * 17.0));
        var front = in.uv.x;
        if way == 0.0 {
            front = length(in.uv - 0.5) * 1.35;
        }
        ink *= smoothstep(0.0, 0.10, drawn * 1.30 - front - streak * 0.20);
    }

    var colour = paint.colour;
    if paint.form.y < 1.0 || paint.form.z < 1.0 {
        let streak = (grain(vec2(3.7, in.uv.y * 9.0)) - 0.5) * 0.05 / max(wide * 0.25, 1.0);
        let here = in.uv.x + streak;
        let soft = 0.6 / max(in.size.x, 1.0);
        let was = smoothstep(-soft, soft, paint.form.z - here) * step(0.001, paint.form.z);
        let full = smoothstep(-soft, soft, paint.form.y - here) * step(0.001, paint.form.y);
        colour = mix(mix(paint.empty, paint.lost, was), paint.colour, full);
    }
    return vec4(colour.rgb * shown.rgb, colour.a * shown.a * ink);
}
