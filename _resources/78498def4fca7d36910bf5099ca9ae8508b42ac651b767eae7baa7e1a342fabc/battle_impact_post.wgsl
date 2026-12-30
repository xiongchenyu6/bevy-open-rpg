#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput

struct BattleImpactPostSettings {
    // x = target_u, y = target_v, z = aspect, w = time
    target_time: vec4<f32>,
    // x = shockwave_progress [0..1], y = shockwave_strength, z = chroma, w = heat_haze
    wave_params: vec4<f32>,
    // x = bubble_distort, y = bubble_radius, z = black_hole_mass, w = black_hole_radius
    lens_params: vec4<f32>,
    // x = impact_frame [0..1], y = impact_mode [0..4], z = impact_angle, w = radial_flash
    impact_params: vec4<f32>,
    // rgb = primary elemental wash color, a = color_wash_strength
    wash_a: vec4<f32>,
    // rgb = secondary hot wash color, a = vignette_tint_strength
    wash_b: vec4<f32>,
};

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;
@group(0) @binding(2) var<uniform> settings: BattleImpactPostSettings;

fn sq(x: f32) -> f32 {
    return x * x;
}

fn hash11(p_in: f32) -> f32 {
    var p = fract(p_in * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
}

fn hash22(p: vec2<f32>) -> vec2<f32> {
    let q = vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)));
    return fract(sin(q) * 43758.5453);
}

fn angular_noise(ang: f32, freq: f32, seed: f32) -> f32 {
    let x = (ang / 6.2831853 + 0.5) * freq;
    let i = floor(x);
    let f = fract(x);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash11((i - floor(i / freq) * freq) + seed * 37.0);
    let ip1 = i + 1.0;
    let b = hash11((ip1 - floor(ip1 / freq) * freq) + seed * 37.0);
    return mix(a, b, u);
}

fn voronoi_crack(x: vec2<f32>) -> f32 {
    let n = floor(x);
    let f = fract(x);
    var md = 8.0;
    var mr = vec2<f32>(0.0);
    for (var j: i32 = -1; j <= 1; j = j + 1) {
        for (var i: i32 = -1; i <= 1; i = i + 1) {
            let g = vec2<f32>(f32(i), f32(j));
            let r = g + hash22(n + g) - f;
            let d = dot(r, r);
            if d < md {
                md = d;
                mr = r;
            }
        }
    }
    md = 8.0;
    for (var j: i32 = -1; j <= 1; j = j + 1) {
        for (var i: i32 = -1; i <= 1; i = i + 1) {
            let g = vec2<f32>(f32(i), f32(j));
            let r = g + hash22(n + g) - f;
            let diff = r - mr;
            let diff_len = length(diff);
            if diff_len > 0.002 {
                md = min(md, dot(0.5 * (mr + r), diff / diff_len));
            }
        }
    }
    return md;
}

fn speed_lines(ang: f32, r: f32, seed: f32) -> f32 {
    let l1 = angular_noise(ang, 140.0, 2.0 + seed);
    let l2 = angular_noise(ang, 280.0, 8.0 + seed);
    let base = clamp(l1 * 0.5 + l2 * 0.65, 0.0, 1.0);
    return pow(max(0.0001, base), 3.0) * smoothstep(0.10, 0.36, r);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let shock_prog = settings.wave_params.x;
    let shock_str = settings.wave_params.y;
    let chroma = settings.wave_params.z;
    let heat_haze = settings.wave_params.w;
    let bubble_distort = settings.lens_params.x;
    let bubble_radius = settings.lens_params.y;
    let bh_mass = settings.lens_params.z;
    let bh_radius = settings.lens_params.w;
    let impact_frame = settings.impact_params.x;
    let impact_mode = settings.impact_params.y;
    let impact_angle = settings.impact_params.z;
    let radial_flash = settings.impact_params.w;
    let color_wash = settings.wash_a.a;

    let active_sum = shock_str + chroma + heat_haze + bubble_distort + bh_mass
        + impact_frame + radial_flash + color_wash;

    // Dormant fast-path: zero math overhead when calm
    if active_sum <= 0.001 {
        return textureSampleLevel(screen_texture, texture_sampler, in.uv, 0.0);
    }

    let target_uv = settings.target_time.xy;
    let aspect = max(settings.target_time.z, 0.25);
    let time = settings.target_time.w;

    var uv = in.uv;
    let to_target = uv - target_uv;
    let to_aspect = vec2<f32>(to_target.x * aspect, to_target.y);
    let r = length(to_aspect);
    let ang = atan2(to_aspect.y, to_aspect.x);
    let raw_len = length(to_target);
    let rad_dir = select(vec2<f32>(0.0), to_target / max(raw_len, 0.0001), raw_len > 0.0001);

    // 1. Expanding radial optical shockwave refraction
    var shock_ca = 0.0;
    if shock_str > 0.001 && shock_prog > 0.001 && shock_prog < 0.999 {
        let wave_r = shock_prog * 0.95;
        let dist_wave = r - wave_r;
        let band_arg = dist_wave / 0.058;
        let wave_band = exp(-sq(band_arg));
        let fade_wave = (1.0 - shock_prog) * shock_str;
        uv = uv + rad_dir * sin(dist_wave * 44.0) * wave_band * 0.022 * fade_wave;
        shock_ca = wave_band * fade_wave * 0.011;
    }

    // 2. Localized thermal heat-haze shimmer
    if heat_haze > 0.001 {
        let heat_mask = exp(-r * r * 5.6) * heat_haze;
        let hx = sin(uv.y * 56.0 - time * 13.5 + uv.x * 16.0);
        let hy = cos(uv.x * 44.0 - time * 11.0);
        uv = uv + vec2<f32>(hx, hy) * 0.0036 * heat_mask;
    }

    // 3. Spherical lens refraction (shields / frost crowns)
    if bubble_distort > 0.001 && r < bubble_radius * 1.08 {
        let norm_r = clamp(r / max(bubble_radius, 0.01), 0.0, 1.0);
        let lens = sin(norm_r * 3.14159265);
        uv = uv - to_target * (sq(lens) * 0.044 * bubble_distort * (1.0 + 0.42 * norm_r));
    }

    // 4. Einstein-ring gravitational lensing (Eclipse / Void)
    var bh_photon = 0.0;
    var bh_core_mask = 0.0;
    if bh_mass > 0.001 {
        let rs = max(bh_radius, 0.02);
        let outside = smoothstep(rs * 0.70, rs * 1.08, r);
        let bend = (sq(rs) * 1.55 * bh_mass) / max(sq(r) + rs * 0.24, 0.004);
        uv = uv - rad_dir * min(bend, 0.20) * outside;
        let ring_arg = (r - rs * 1.05) / max(rs * 0.16, 0.005);
        bh_photon = exp(-sq(ring_arg)) * bh_mass;
        bh_core_mask = (1.0 - smoothstep(rs * 0.64, rs * 0.94, r)) * bh_mass;
    }

    let total_ca = chroma + shock_ca;
    let uv_min = vec2<f32>(0.001);
    let uv_max = vec2<f32>(0.999);
    var col = vec3<f32>(0.0);
    if total_ca > 0.0004 {
        let ca_off = rad_dir * total_ca;
        col.r = textureSampleLevel(screen_texture, texture_sampler, clamp(uv + ca_off, uv_min, uv_max), 0.0).r;
        col.g = textureSampleLevel(screen_texture, texture_sampler, clamp(uv, uv_min, uv_max), 0.0).g;
        col.b = textureSampleLevel(screen_texture, texture_sampler, clamp(uv - ca_off, uv_min, uv_max), 0.0).b;
    } else {
        col = textureSampleLevel(screen_texture, texture_sampler, clamp(uv, uv_min, uv_max), 0.0).rgb;
    }

    if bh_core_mask > 0.001 {
        col = col * (1.0 - clamp(bh_core_mask, 0.0, 0.94));
    }
    if bh_photon > 0.001 {
        col = col + mix(settings.wash_a.rgb, settings.wash_b.rgb, 0.5) * bh_photon * 1.45;
    }

    if color_wash > 0.001 {
        let wash = mix(settings.wash_a.rgb, settings.wash_b.rgb, smoothstep(0.1, 0.9, in.uv.x + in.uv.y * 0.35));
        col = mix(col, col * wash * 1.28 + wash * 0.12, clamp(color_wash, 0.0, 0.72));
    }

    if radial_flash > 0.001 {
        let rf = exp(-r * r * 2.6) * radial_flash;
        col = col + mix(settings.wash_b.rgb, vec3<f32>(1.0), 0.55) * rf * 0.72;
    }

    // 5. Bespoke 1-2 frame stylized Xianxia impact motifs
    if impact_frame > 0.001 {
        let lum = dot(col, vec3<f32>(0.299, 0.587, 0.114));
        let lines = speed_lines(ang, r, floor(impact_mode + 0.5));
        var impact_col = col;

        if impact_mode < 0.5 {
            // Mode 0: Celestial Astrolabe Dial Pulse
            let dial = exp(-sq((r - 0.28) * 42.0)) + exp(-sq((r - 0.38) * 34.0));
            let ticks = smoothstep(0.92, 0.99, cos(ang * 12.0))
                * smoothstep(0.27, 0.30, r) * (1.0 - smoothstep(0.36, 0.40, r));
            let ink = smoothstep(0.28, 0.62, lum);
            impact_col = mix(vec3<f32>(0.03, 0.05, 0.09), settings.wash_b.rgb, ink * 0.85)
                + settings.wash_a.rgb * (dial + ticks + lines * 0.85);
        } else if impact_mode < 1.5 {
            // Mode 1: Diagonal Sword-Intent Dimension Cleave
            let ca = cos(impact_angle);
            let sa = sin(impact_angle);
            let rot = vec2<f32>(to_aspect.x * ca - to_aspect.y * sa, to_aspect.x * sa + to_aspect.y * ca);
            let cut = exp(-abs(rot.y) * 58.0);
            let side = step(0.0, rot.y);
            let hi = mix(vec3<f32>(0.03, 0.05, 0.08), settings.wash_a.rgb, smoothstep(0.25, 0.65, lum));
            impact_col = mix(hi, vec3<f32>(1.0) - hi * 0.75, side * 0.52)
                + vec3<f32>(1.0) * cut * 1.55 + settings.wash_b.rgb * lines * 0.75;
        } else if impact_mode < 2.5 {
            // Mode 2: Void Solar Eclipse Corona
            let sun = 1.0 - smoothstep(0.15, 0.19, r);
            let corona = exp(-sq((r - 0.20) * 18.0)) * (1.1 + lines * 1.9);
            impact_col = mix(vec3<f32>(0.02, 0.015, 0.04), settings.wash_a.rgb * 1.35, corona + lines * 0.65)
                * (1.0 - sun * 0.9);
        } else if impact_mode < 3.5 {
            // Mode 3: Shattered Frost Voronoi Fracture
            let crack = 1.0 - smoothstep(0.012, 0.055, voronoi_crack(to_aspect * 6.5));
            impact_col = mix(vec3<f32>(0.03, 0.08, 0.16), settings.wash_a.rgb, smoothstep(0.32, 0.70, lum))
                + mix(settings.wash_b.rgb, vec3<f32>(1.0), 0.65) * (crack * 1.35 + lines * 0.6);
        } else {
            // Mode 4: High-Voltage Thunder Scan
            let scan = step(0.5, fract(in.uv.y * 84.0 + time * 18.0));
            let inv = vec3<f32>(1.0) - col * 0.75;
            impact_col = mix(inv * settings.wash_a.rgb * 1.3, vec3<f32>(0.03, 0.04, 0.10), scan * 0.45)
                + settings.wash_b.rgb * lines * 0.95;
        }

        col = mix(col, impact_col, clamp(impact_frame, 0.0, 0.58));
    }

    return vec4<f32>(clamp(col, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
