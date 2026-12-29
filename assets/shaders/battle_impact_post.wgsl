// What a blow does to the picture. A heavy one: ink on paper for an instant, and the air ripples outwards.
// When the hero bleeds, red soaks in from the edges of the paper.
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct ShockView {
    // xy: where it hit, z: aspect of the picture, w: how much of the picture is ink and paper
    at: vec4<f32>,
    // x: radius of the ripple in picture heights, y: its strength, z: how far red has soaked in
    ripple: vec4<f32>,
};

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> shock: ShockView;

fn dot_at(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
}

fn grain(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(dot_at(i), dot_at(i + vec2(1.0, 0.0)), u.x),
               mix(dot_at(i + vec2(0.0, 1.0)), dot_at(i + vec2(1.0, 1.0)), u.x), u.y);
}

// a wash that has crept in from the rim: uneven front, pigment gathered along it
fn soak(colour: vec3<f32>, uv: vec2<f32>, wound: f32) -> vec3<f32> {
    let p = uv * vec2(shock.at.z, 1.0);
    let rim = min(uv, 1.0 - uv) * vec2(shock.at.z, 1.0);
    let corner = 0.34;
    let far = corner - length(max(vec2(corner) - rim, vec2(0.0)));
    let rag = grain(p * 4.0) * 0.52 + grain(p * 11.0 + 7.0) * 0.30 + grain(p * 37.0 + 3.0) * 0.18;
    let wet = 0.02 + 0.13 * wound - far + (rag - 0.5) * 0.19;
    let body = smoothstep(0.0, 0.16, wet);
    let front = smoothstep(0.0, 0.006, wet) * (1.0 - smoothstep(0.006, 0.034, wet));
    let cover = clamp(body * 0.86 + front * 0.30 + 0.12 * smoothstep(0.0, 0.006, wet), 0.0, 1.0)
        * smoothstep(0.0, 0.25, wound);
    return colour * mix(vec3(1.0), vec3(0.62, 0.055, 0.045), cover) + vec3(0.085, 0.004, 0.003) * cover;
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // the ground is seen from above: circles on it are flatter than wide
    let out = (in.uv - shock.at.xy) * vec2(shock.at.z, 1.25);
    let far = length(out);
    let d = (far - shock.ripple.x) / 0.075;
    let push = shock.ripple.y * exp(-d * d) * -d * 1.6;
    let uv = in.uv - out / max(far, 0.001) * push * vec2(1.0 / max(shock.at.z, 0.1), 0.8);
    let seen = textureSampleLevel(screen, screen_sampler, uv, 0.0);
    var colour = seen.rgb;
    let ink = shock.at.w;
    if (ink > 0.0) {
        let tone = dot(colour, vec3(0.30, 0.59, 0.11));
        // darkest away from the blow, so that it stands on a clearing of paper
        let edge = mix(0.13, 0.42, smoothstep(0.12, 0.75, far));
        let paper = smoothstep(edge - 0.10, edge + 0.16, tone);
        colour = mix(colour, mix(vec3(0.030, 0.034, 0.045), vec3(0.93, 0.89, 0.79), paper), ink);
    }
    if (shock.ripple.z > 0.0) {
        colour = soak(colour, in.uv, shock.ripple.z);
    }
    return vec4(colour, seen.a);
}
