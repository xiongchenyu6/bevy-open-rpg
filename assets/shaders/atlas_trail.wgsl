// One stroke of a brush along a curve or around an ellipse.
#import bevy_ui::ui_vertex_output::UiVertexOutput

struct Trail {
    colour: vec4<f32>,
    // paper beside the stroke
    clear: vec4<f32>,
    // the four points of the curve, or the middle and the half axes of the ellipse
    a: vec4<f32>,
    b: vec4<f32>,
    // size of the node in the units of the points, length of the stroke, how far it is drawn
    size: vec4<f32>,
    // half width, length of a dash or 0, seed, 1 for an ellipse
    look: vec4<f32>,
    // what is left out at the beginning and at the end
    short: vec4<f32>,
}

@group(1) @binding(0) var<uniform> trail: Trail;

const STEPS: i32 = 16;
const TURN: f32 = 6.2831853;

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

fn curve(t: f32) -> vec2<f32> {
    let s = 1.0 - t;
    return s * s * s * trail.a.xy + 3.0 * s * s * t * trail.a.zw + 3.0 * s * t * t * trail.b.xy + t * t * t * trail.b.zw;
}

// ink at `along` (0 to 1) and `aside` from the middle of the stroke, `pixel` wide at its edge, and
// how much of the paper beside it is left clear
fn ink(along: f32, aside: f32, pixel: f32) -> vec2<f32> {
    let half = trail.look.x;
    let seed = trail.look.z;
    let s = along * trail.size.z;
    let press = 0.62 + 0.62 * grain(vec2(s * 0.021 + seed, seed)) + 0.18 * grain(vec2(s * 0.13, seed + 3.0));
    let ragged = (grain(vec2(s * 0.17 + seed, seed + 11.0 * sign(aside))) - 0.5) * half * 0.34
        + (grain(vec2(s * 0.7 + seed, seed + 5.0 * sign(aside))) - 0.5) * half * 0.16;
    let ends = min(s - trail.short.x, trail.size.z - trail.short.y - s);
    var wide = half * press;
    var cover = 1.0;
    if trail.look.y > 0.0 {
        // every dash is set down, pressed and lifted
        let at = fract(s / trail.look.y);
        let lift = 1.0 - pow(abs(at / 0.58 * 2.0 - 1.0), 2.6);
        cover = step(at, 0.58);
        wide *= sqrt(max(lift, 0.0));
    }
    var worn = 0.0;
    if trail.look.w > 0.5 {
        // a ring is begun with a round press, and the brush leaves the paper while it still moves
        worn = smoothstep(0.86, 1.0, along);
        wide *= sqrt(clamp(s / (half * 2.2), 0.0, 1.0)) * (1.0 - 0.4 * worn);
    }
    let clear = cover * (1.0 - worn) * (1.0 - smoothstep(wide, wide + half * 1.5, abs(aside)));
    cover *= 1.0 - smoothstep(wide - pixel, wide + pixel, abs(aside) + ragged);
    // where the brush runs fast its hairs part; a dash is too short for that
    let hairs = grain(vec2(s * 0.035 + seed, aside / half * 3.4 + seed * 5.0));
    let fast = smoothstep(0.42, 0.86, grain(vec2(s * 0.016 + seed * 1.7, 4.0))) * step(trail.look.y, 0.0);
    cover *= 1.0 - max(fast, worn) * (1.0 - smoothstep(0.30 + 0.55 * worn, 0.52 + 0.55 * worn, hairs)) * mix(0.85, 1.0, worn);
    let begun = select(smoothstep(-half, half, ends), 1.0, trail.look.w > 0.5);
    return vec2(cover, clear) * begun * smoothstep(0.0, 0.05, trail.size.w * 1.06 - along);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let p = in.uv * trail.size.xy;
    let pixel = 0.75 * trail.size.y / max(in.size.y, 1.0);
    var shade = vec2(0.0);
    if trail.look.w > 0.5 {
        // a little more than one turn, winding outwards
        let q = (p - trail.a.xy) / trail.a.zw;
        let turn = fract((atan2(q.y, q.x) + 2.3) / TURN);
        let r = length(q);
        let scale = length(p - trail.a.xy) / max(r, 0.001);
        for (var i = 0; i < 2; i++) {
            let t = turn + f32(i);
            if t < 1.12 {
                let own = 0.955 + 0.05 * t + 0.018 * sin(turn * 9.0 + trail.look.z);
                shade = max(shade, ink(t / 1.12, (r - own) * scale, pixel));
            }
        }
    } else {
        var near = 1e9;
        var along = 0.0;
        var aside = 0.0;
        var last = trail.a.xy;
        for (var i = 1; i <= STEPS; i++) {
            let to = curve(f32(i) / f32(STEPS));
            let way = to - last;
            let off = p - last;
            let h = clamp(dot(off, way) / max(dot(way, way), 0.0001), 0.0, 1.0);
            let gap = off - way * h;
            let far = dot(gap, gap);
            if far < near {
                near = far;
                along = (f32(i - 1) + h) / f32(STEPS);
                aside = sqrt(far) * sign(way.x * off.y - way.y * off.x);
            }
            last = to;
        }
        shade = ink(along, aside, pixel);
    }
    let paint = trail.colour.a * shade.x;
    let paper = trail.clear.a * shade.y * (1.0 - paint);
    let all = paint + paper;
    return vec4((trail.colour.rgb * paint + trail.clear.rgb * paper) / max(all, 0.0001), all);
}
