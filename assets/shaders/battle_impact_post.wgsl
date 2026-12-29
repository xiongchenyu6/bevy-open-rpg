// A heavy blow: the picture is ink on paper for an instant, and the air ripples outwards.
#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct ShockView {
    // xy: where it hit, z: aspect of the picture, w: how much of the picture is ink and paper
    at: vec4<f32>,
    // x: radius of the ripple in picture heights, y: its strength
    ripple: vec4<f32>,
};

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;
@group(0) @binding(2) var<uniform> shock: ShockView;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // the ground is seen from above: circles on it are flatter than wide
    let out = (in.uv - shock.at.xy) * vec2(shock.at.z, 1.25);
    let far = length(out);
    let d = (far - shock.ripple.x) / 0.075;
    let push = shock.ripple.y * exp(-d * d) * -d * 1.6;
    let uv = in.uv - out / max(far, 0.001) * push * vec2(1.0 / max(shock.at.z, 0.1), 0.8);
    let seen = textureSampleLevel(screen, screen_sampler, uv, 0.0);
    let ink = shock.at.w;
    if (ink <= 0.0) {
        return seen;
    }
    let tone = dot(seen.rgb, vec3(0.30, 0.59, 0.11));
    // darkest away from the blow, so that it stands on a clearing of paper
    let edge = mix(0.13, 0.42, smoothstep(0.12, 0.75, far));
    let paper = smoothstep(edge - 0.10, edge + 0.16, tone);
    let print = mix(vec3(0.030, 0.034, 0.045), vec3(0.93, 0.89, 0.79), paper);
    return vec4(mix(seen.rgb, print, ink), seen.a);
}
