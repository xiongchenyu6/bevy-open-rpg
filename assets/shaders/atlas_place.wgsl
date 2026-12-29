// A small painting set down in a wash: its edge wanders, runs out into the paper, and the paint has
// gathered where it dried. Without a picture it is a blot of plain ink.
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Place {
    tint: vec4<f32>,
    // size in units of the canvas, how far the paint runs out, seed
    look: vec4<f32>,
    // how much darker it dried at its edge, how uneven it is, how round its corners are up to 1, and
    // how much more than usual its edge wanders
    dry: vec4<f32>,
}

@group(1) @binding(0) var<uniform> place: Place;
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

// The painting is far larger than it is shown: several samples for every pixel, else it glitters.
fn look(uv: vec2<f32>) -> vec3<f32> {
    let right = dpdx(uv);
    let down = dpdy(uv);
    var sum = vec3(0.0);
    for (var i = 0; i < 16; i++) {
        let off = (vec2(f32(i % 4), f32(i / 4)) - 1.5) / 4.0;
        sum += textureSampleLevel(picture, picture_sampler, uv + right * off.x + down * off.y, 0.0).rgb;
    }
    return sum / 16.0;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * place.look.xy;
    let half = place.look.xy * 0.5;
    let soft = place.look.z;
    let seed = vec2(place.look.w * 7.3, place.look.w * 3.1);
    let wander = (grain(p / (soft * 3.6) + seed) - 0.5) * 1.5
        + (grain(p / (soft * 1.3) + seed * 1.7) - 0.5) * 0.9
        + (grain(p / (soft * 0.36) + seed) - 0.5) * 0.4;
    let round = max(min(half.x, half.y) - soft * 1.7, 0.0) * place.dry.z;
    let q = abs(p - half) - (half - soft * 1.7 - round);
    let d = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - round + wander * soft * (1.0 + place.dry.w);
    let cover = 1.0 - smoothstep(-soft * 0.7, soft * 0.7, d);
    let rim = smoothstep(-soft * 2.6, 0.0, d);
    let pool = grain(p / (soft * 5.0) + seed * 2.3) * 0.6 + grain(p / (soft * 1.6) + seed) * 0.4;
    let seen = look(in.uv) * place.tint.rgb;
    return vec4(
        seen * (1.0 - place.dry.x * rim),
        place.tint.a * cover * (1.0 - place.dry.y * (pool - 0.35 * rim)),
    );
}
