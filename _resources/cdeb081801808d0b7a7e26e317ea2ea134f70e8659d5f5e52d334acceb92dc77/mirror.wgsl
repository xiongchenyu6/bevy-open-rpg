// Still water in which one sees where the hero came through: the robe of the last one, and the pool that its water
// runs into. A drop falls in, its ring spreads, and behind the ring the next place comes up.
#import bevy_pbr::{
    mesh_functions,
    skinning,
    forward_io::Vertex,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::globals,
}
#import "shaders/place.wgsl"::{Frame, picture_uv, stored_height, noise}

struct Water {
    frame: Frame,
    middle: vec4<f32>,  // the feet, or the middle of the pool; w: size of the body, or how far the pool reaches
    key: vec4<f32>,     // towards the light; w: 1 is black
    drop: vec4<f32>,    // where the last one fell, seconds since; w: metres that one place takes
    look: vec4<f32>,    // how far the place before and this one have moved past, in widths; how much shows, how bright
    kind: vec4<f32>,    // x: 1 for the pool; y: height on the body up to which its clothes are water
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> m: Water;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var now: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var now_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var before: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var height_map: texture_2d<f32>;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) body: vec3<f32>,  // where on the body, however it stands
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
    out.body = v.position;
    out.position = position_world_to_clip(out.world);
    // on the skin, not in it
    out.position.z += 0.00003 * out.position.w;
    return out;
}

struct Seen {
    colour: vec3<f32>,
    ring: f32,
};

// What the water shows at `p`, metres of the picture from its middle; `along` is the same measured along its surface.
fn seen_at(p: vec2<f32>, along: vec2<f32>, bend: vec2<f32>, pace: f32) -> Seen {
    let away = along - m.drop.xy;
    let far = length(away) + (noise(along * 5.0) - 0.5) * 0.09 * pace;
    let behind = (m.drop.z * 0.6 * pace - far) / pace;
    let ring = sin(behind * 58.0) * smoothstep(-0.02, 0.03, behind) * exp(-behind * 5.0 - m.drop.z * 0.5);
    let still = vec2(sin(p.y * 26.0 / pace + globals.time * 1.7 + p.x * 4.0) * 0.007, 0.0) * pace;
    let at = p + bend + still + away / max(far, 0.05) * ring * 0.03 * pace;
    let uv = vec2(at.x, -at.y * 1.6) / m.drop.w + 0.5;
    let gone = textureSample(before, now_sampler, uv + vec2(m.look.x, 0.0)).rgb;
    let come = textureSample(now, now_sampler, uv + vec2(m.look.y, 0.0)).rgb;
    return Seen(mix(gone, come, smoothstep(0.0, 0.12, behind)), max(ring, 0.0));
}

// 1 where the ground is bare, 0 where the picture shows something that stands there.
fn is_bare(world: vec3<f32>) -> f32 {
    let dims = vec2<f32>(textureDimensions(height_map));
    let q = picture_uv(m.frame, world) * dims - 0.5;
    let i = vec2<i32>(floor(q));
    let f = fract(q);
    let top = vec2<i32>(dims) - 1;
    var bare: array<f32, 4>;
    for (var k = 0; k < 4; k++) {
        let c = clamp(i + vec2(k & 1, k >> 1u), vec2(0), top);
        bare[k] = f32(stored_height(textureLoad(height_map, c, 0)) < world.y + 0.16);
    }
    return mix(mix(bare[0], bare[1], f.x), mix(bare[2], bare[3], f.x), f.y);
}

const DEEP: vec3<f32> = vec3<f32>(0.010, 0.022, 0.045);
const GLINT: vec3<f32> = vec3<f32>(0.55, 0.85, 1.0);

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let from_middle = in.world - m.middle.xyz;
    let p = vec2(dot(from_middle, m.frame.right.xyz), dot(from_middle, m.frame.up.xyz));
    let day = 1.0 - m.key.w;
    if (m.kind.x > 0.5) {
        // the ground is seen at an angle
        let along = vec2(p.x, -p.y / m.frame.view.y);
        let reach = m.middle.w;
        let edge = length(along) / reach + (noise(along * 1.3 + 7.0) - 0.5) * 0.26 + (noise(along * 6.0) - 0.5) * 0.07;
        let seen = seen_at(p, along, vec2(0.0), 2.4);
        // deep at the rim, clear in the middle; whoever stands in it is mirrored as a dark shape
        let clear = 1.0 - smoothstep(0.55, 0.95, edge);
        var colour = mix(DEEP, seen.colour * vec3(0.86, 0.97, 1.05) * m.look.w, 0.10 + 0.90 * clear);
        colour += GLINT * seen.ring * 0.30;
        let inside = 1.0 - smoothstep(0.93, 1.0, edge);
        return vec4(colour * day, inside * is_bare(in.world) * m.look.z);
    }
    let size = m.middle.w;
    let on_body = p / size - vec2(0.0, 0.5);
    let n = normalize(in.normal);
    // folds bend what one sees
    let fold = vec2(dot(n, m.frame.right.xyz), dot(n, m.frame.up.xyz)) * 0.06;
    let seen = seen_at(on_body, on_body, fold, 1.0);
    let lit = smoothstep(0.48, 0.64, dot(n, m.key.xyz) * 0.5 + 0.5);
    let grey = vec3(dot(seen.colour, vec3(0.30, 0.59, 0.11)));
    let colour = mix(DEEP, mix(grey, seen.colour, 0.7) * vec3(0.50, 0.86, 1.10) * m.look.w, mix(0.55, 0.85, lit)) + GLINT * seen.ring * 0.35;
    // torn at the hem, a waterline above, no hands; where the cloth turns away only its own dark remains
    let ragged = (noise(in.body.xy * 14.0) - 0.5) * 0.09;
    let hem = smoothstep(0.08, 0.24, in.body.y + ragged);
    let line = 1.0 - smoothstep(m.kind.y - 0.05, m.kind.y + 0.03, in.body.y + ragged);
    let hands = 1.0 - smoothstep(0.58, 0.66, abs(in.body.x) + ragged);
    let rim = 1.0 - clamp(-dot(n, m.frame.view.xyz), 0.0, 1.0);
    return vec4(colour * day, hem * line * hands * (1.0 - 0.8 * rim * rim) * m.look.z);
}
