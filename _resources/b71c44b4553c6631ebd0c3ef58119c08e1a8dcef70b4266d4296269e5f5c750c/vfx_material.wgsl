#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct VfxUniform {
    // rgb = outer dark/contrast color, a = opacity
    color_outer: vec4<f32>,
    // rgb = mid saturated elemental color, a = dissolve [0..1]
    color_mid: vec4<f32>,
    // rgb = inner highlight color, a = hdr_boost [1.0..2.8]
    color_inner: vec4<f32>,
    // rgb = incandescent core & erode edge color, a = time
    color_hot: vec4<f32>,
    // x = mode (0=Ribbon, 1=Vortex, 2=SdfSigil, 3=Dome, 4=Smoke, 5=Shard, 6=StarGlint)
    // y = scroll_speed, z = flow_strength, w = swirl_or_style
    params_a: vec4<f32>,
    // x = scale_u, y = scale_v, z = serration_or_fresnel, w = floor_fade_or_spin
    params_b: vec4<f32>,
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> material: VfxUniform;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var noise_tex: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var noise_sampler: sampler;
@group(#{MATERIAL_BIND_GROUP}) @binding(3) var flow_tex: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(4) var flow_sampler: sampler;

fn sq(x: f32) -> f32 {
    return x * x;
}

fn safe_pow(base: f32, exp_val: f32) -> f32 {
    return pow(max(0.0001, base), exp_val);
}

fn sd_polygon(p: vec2<f32>, r: f32, n: f32) -> f32 {
    let a = atan2(p.y, p.x);
    let seg = 6.2831853 / max(n, 3.0);
    let len_p = length(p);
    return cos(floor(0.5 + a / seg) * seg - a) * len_p - r;
}

fn glow_line(d: f32, sharp: f32) -> f32 {
    let x = d * sharp;
    return exp(-sq(x));
}

fn sample_advected_noise(base_uv: vec2<f32>, flow_uv: vec2<f32>, time: f32, flow_strength: f32) -> vec4<f32> {
    let flow_raw = textureSampleLevel(flow_tex, flow_sampler, fract(flow_uv), 0.0).rg;
    let flow_vec = (flow_raw * 2.0 - vec2<f32>(1.0)) * flow_strength;
    let f_time = time * 0.72;
    let p0 = fract(f_time);
    let p1 = fract(f_time + 0.5);
    let blend = abs(p0 * 2.0 - 1.0);
    let s0 = textureSampleLevel(noise_tex, noise_sampler, fract(base_uv + flow_vec * p0), 0.0);
    let s1 = textureSampleLevel(noise_tex, noise_sampler, fract(base_uv + flow_vec * p1), 0.0);
    return mix(s0, s1, blend);
}

fn eval_ramp(energy: f32, dissolve: f32, hdr_boost: f32) -> vec4<f32> {
    let d = clamp(dissolve, 0.0, 0.96);
    let mask = smoothstep(d, min(d + 0.16, 0.999), energy);
    let erode_edge = smoothstep(d, min(d + 0.045, 0.995), energy)
        * (1.0 - smoothstep(min(d + 0.045, 0.995), min(d + 0.165, 0.999), energy));

    var col = mix(material.color_outer.rgb, material.color_mid.rgb, smoothstep(0.12, 0.46, energy));
    col = mix(col, material.color_inner.rgb, smoothstep(0.46, 0.76, energy));
    col = mix(col, material.color_hot.rgb * hdr_boost, smoothstep(0.76, 0.95, energy));
    col = col + material.color_hot.rgb * erode_edge * hdr_boost * 0.95;
    return vec4<f32>(min(col, vec3<f32>(2.6)), mask);
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let opacity = material.color_outer.a;
    if opacity <= 0.002 {
        discard;
    }

    let dissolve = material.color_mid.a;
    let hdr_boost = clamp(material.color_inner.a, 0.5, 2.8);
    let time = material.color_hot.a;
    let mode = material.params_a.x;
    let scroll_speed = material.params_a.y;
    let flow_strength = material.params_a.z;
    let swirl_or_style = material.params_a.w;
    let scale_uv = max(material.params_b.xy, vec2<f32>(0.1));
    let serration = material.params_b.z;
    let aux_w = material.params_b.w;
    let uv = mesh.uv;

    var out_col = vec3<f32>(0.0);
    var out_alpha = 0.0;

    if mode < 0.5 {
        // 0: Calligraphic Energy Ribbon / Sword Slash / Beam / Lightning Strip
        let base_uv = vec2<f32>(uv.x * scale_uv.x - time * scroll_speed, uv.y * scale_uv.y);
        let n1 = sample_advected_noise(base_uv, uv * vec2<f32>(1.6, 1.1), time, flow_strength);
        let n2 = textureSampleLevel(
            noise_tex,
            noise_sampler,
            fract(vec2<f32>(uv.x * scale_uv.x * 1.65 - time * scroll_speed * 1.35, uv.y * scale_uv.y * 1.4 + (n1.r - 0.5) * 0.22)),
            0.0,
        );

        let head_fade = smoothstep(0.0, 0.11, uv.x);
        let tail_fade = 1.0 - smoothstep(0.68, 1.0, uv.x);
        let end_fade = head_fade * tail_fade;
        let cross_center = max(0.0, 1.0 - abs(uv.y * 2.0 - 1.0));
        let core_spine = safe_pow(cross_center, max(0.85, serration));
        let shred = n1.g * 0.36 + n1.b * 0.34 + n2.b * 0.22;
        let energy = clamp((core_spine * 0.78 + shred * (0.45 + 0.55 * cross_center)) * end_fade, 0.0, 1.0);
        let ramp = eval_ramp(energy, dissolve, hdr_boost);
        // Razor white-hot filament down the exact spine
        let filament = exp(-sq((uv.y - 0.5) * 15.0)) * end_fade * (1.0 - dissolve * 0.85);
        out_col = ramp.rgb + material.color_hot.rgb * filament * hdr_boost * 0.55;
        out_alpha = ramp.a * opacity;
    } else if mode < 1.5 {
        // 1: Polar Ground Vortex / Shockwave Disc (uv.x = angle [0..1], uv.y = radius [0..1])
        let angle = uv.x;
        let rad = clamp(uv.y, 0.0, 1.0);
        let twist = safe_pow(1.0 - rad, 1.35) * swirl_or_style;
        let base_uv = vec2<f32>(
            angle * scale_uv.x + twist - time * scroll_speed,
            rad * scale_uv.y - time * aux_w,
        );
        let n1 = sample_advected_noise(base_uv, vec2<f32>(angle * 2.0, rad * 1.5), time, flow_strength);
        let warp_uv = vec2<f32>(
            angle * scale_uv.x * 1.5 + twist * 1.25 - time * scroll_speed * 1.25 + (n1.r - 0.5) * 0.22,
            rad * scale_uv.y * 1.35 + time * aux_w * 0.55 + (n1.g - 0.5) * 0.16,
        );
        let n2 = textureSampleLevel(noise_tex, noise_sampler, fract(warp_uv), 0.0);
        let r_dist = rad + (n2.g - 0.46) * serration + (n1.b - 0.42) * serration * 0.65;
        let geo_rim = smoothstep(0.02, 0.15, rad) * (1.0 - smoothstep(0.80, 0.985, rad));
        let radial_mask = smoothstep(0.06, 0.22, r_dist) * (1.0 - smoothstep(0.72, 0.95, r_dist)) * geo_rim;
        let energy = clamp((n1.r * 0.40 + n2.g * 0.36 + n1.b * 0.34 + n2.a * 0.18) * radial_mask * 1.22, 0.0, 1.0);
        let ramp = eval_ramp(energy, dissolve, hdr_boost);
        out_col = ramp.rgb;
        out_alpha = ramp.a * opacity;
    } else if mode < 2.5 {
        // 2: Procedural SDF Xianxia Runic Seal / Formation Quad
        let p = (uv - vec2<f32>(0.5)) * 2.0;
        let r = length(p);
        if r > 1.02 {
            discard;
        }
        let a0 = atan2(p.y, p.x);
        let spin_dir = select(1.0, aux_w, abs(aux_w) > 0.01);
        let rot1 = time * scroll_speed * spin_dir;
        let rot2 = -time * scroll_speed * 1.45 * spin_dir;
        let c1 = cos(rot1);
        let s1 = sin(rot1);
        let c2 = cos(rot2);
        let s2 = sin(rot2);
        let p1 = vec2<f32>(p.x * c1 - p.y * s1, p.x * s1 + p.y * c1);
        let p2 = vec2<f32>(p.x * c2 - p.y * s2, p.x * s2 + p.y * c2);

        var line = 0.0;
        var accent = 0.0;

        if swirl_or_style < 0.5 {
            // Style 0: 八卦剑印 (Octagonal Bagua Sword Seal)
            line = glow_line(abs(sd_polygon(p1, 0.74, 8.0)), 28.0) * 1.15
                + glow_line(abs(sd_polygon(p2, 0.48, 8.0)), 32.0) * 0.90
                + glow_line(r - 0.90, 30.0) * 0.75;
            let trigrams = smoothstep(0.62, 0.92, cos(atan2(p1.y, p1.x) * 8.0))
                * (glow_line(r - 0.81, 44.0) + glow_line(r - 0.85, 44.0));
            accent = trigrams * 1.1 + glow_line(r - 0.24, 30.0) * 0.8;
        } else if swirl_or_style < 1.5 {
            // Style 1: 周天星盘 (Celestial Astrolabe Dial)
            let teeth = smoothstep(0.50, 0.82, cos(atan2(p1.y, p1.x) * 12.0))
                * smoothstep(0.74, 0.79, r) * (1.0 - smoothstep(0.88, 0.93, r));
            line = glow_line(r - 0.86, 32.0) + glow_line(r - 0.58, 34.0) * 0.9 + teeth * 0.95;
            accent = (exp(-abs(p2.x) * 38.0) + exp(-abs(p2.y) * 38.0))
                * (1.0 - smoothstep(0.38, 0.56, r));
        } else if swirl_or_style < 2.5 {
            // Style 2: 六合仙阵 (Interlocking Hexagram Talismans)
            line = (glow_line(abs(sd_polygon(p1, 0.64, 3.0)), 28.0)
                + glow_line(abs(sd_polygon(-p1, 0.64, 3.0)), 28.0)) * 0.95
                + glow_line(r - 0.88, 30.0) * 0.88;
            accent = smoothstep(0.68, 0.96, sin(atan2(p2.y, p2.x) * 12.0))
                * smoothstep(0.66, 0.72, r) * (1.0 - smoothstep(0.80, 0.86, r)) * 1.2;
        } else if swirl_or_style < 3.5 {
            // Style 3: 紫霄雷篆 (High-Voltage Thunder Waveform Ring)
            let wave_r = 0.68 + 0.09 * sin(a0 * 8.0 + time * 9.0 * spin_dir);
            let ap = abs(p1);
            let box_d = max(ap.x, ap.y);
            line = glow_line(r - wave_r, 28.0) * 1.2 + glow_line(box_d - 0.52, 30.0) * 0.75;
            accent = glow_line(r - 0.34, 28.0) * (0.5 + 0.5 * cos(a0 * 12.0 - time * 11.0));
        } else if swirl_or_style < 4.5 {
            // Style 4: 归墟日蚀 (Void Eclipse Corona)
            let void_core = 1.0 - smoothstep(0.42, 0.54, r);
            let corona = glow_line(r - 0.60, 18.0) * (0.78 + 0.36 * sin(a0 * 6.0 + time * 5.5));
            line = corona * 1.35 + glow_line(r - 0.86, 26.0) * 0.60;
            accent = glow_line(r - 0.53, 32.0) * 1.35;
            let edge_fade = (1.0 - smoothstep(0.92, 1.0, r)) * (1.0 - dissolve);
            let rim_col = material.color_mid.rgb * line * 1.25
                + material.color_inner.rgb * accent * 1.35
                + material.color_hot.rgb * max(line, accent) * hdr_boost * 0.55;
            out_col = mix(rim_col, material.color_outer.rgb, void_core * 0.92);
            out_alpha = clamp(max(void_core * 0.92, line + accent) * edge_fade * opacity, 0.0, 1.0);
            if out_alpha < 0.01 {
                discard;
            }
            return vec4<f32>(min(out_col, vec3<f32>(2.6)), out_alpha);
        } else {
            // Style 5: 红莲梵印 (Sacred 8-Petal Lotus Mandala)
            let petal_r = 0.52 + 0.24 * abs(cos(atan2(p1.y, p1.x) * 4.0));
            let inner_r = 0.30 + 0.14 * abs(sin(atan2(p2.y, p2.x) * 4.0));
            line = glow_line(r - petal_r, 26.0) * 1.2 + glow_line(r - 0.88, 30.0) * 0.72;
            accent = glow_line(r - inner_r, 30.0) * 1.1 + glow_line(r - 0.18, 34.0) * 0.85;
        }

        let edge_fade = (1.0 - smoothstep(0.92, 1.0, r)) * (1.0 - dissolve);
        out_col = material.color_mid.rgb * line * 1.2
            + material.color_inner.rgb * accent * 1.3
            + material.color_hot.rgb * max(line, accent) * hdr_boost * 0.55;
        out_alpha = clamp((line + accent) * edge_fade * opacity, 0.0, 1.0);
    } else if mode < 3.5 {
        // 3: Translucent Cupola Barrier Dome / Ward Shield with Floor Contact Rim
        let p = (uv - vec2<f32>(0.5)) * 2.0;
        // Cupola arch silhouette: semi-ellipse above flat/curved base
        let arch_y = (uv.y - 0.08) / 0.92;
        if arch_y < -0.02 {
            discard;
        }
        let dome_r = length(vec2<f32>(p.x, max(0.0, arch_y * 2.0 - 0.85)));
        let radial = length(vec2<f32>(p.x, (1.0 - uv.y) * 1.65 - 0.65));
        let shell_mask = 1.0 - smoothstep(0.90, 1.0, max(abs(p.x), dome_r));
        if shell_mask <= 0.01 {
            discard;
        }
        let fresnel = safe_pow(clamp(radial, 0.0, 1.0), max(1.2, serration));
        let n1 = textureSampleLevel(
            noise_tex,
            noise_sampler,
            fract(vec2<f32>(uv.x * scale_uv.x - time * scroll_speed, uv.y * scale_uv.y + time * scroll_speed * 0.6)),
            0.0,
        );
        let caustics = smoothstep(0.42, 0.92, n1.a);
        // Luminous ground contact seam along base of dome
        let base_seam = (1.0 - smoothstep(0.0, 0.16, arch_y)) * (1.0 - smoothstep(0.75, 0.98, abs(p.x)));
        let energy = clamp(0.20 + fresnel * 0.64 + caustics * 0.34 + base_seam * 0.85, 0.0, 1.0);
        let mask = smoothstep(dissolve, min(dissolve + 0.18, 0.999), energy) * shell_mask;
        var col = mix(material.color_outer.rgb, material.color_mid.rgb, clamp(fresnel + caustics * 0.45, 0.0, 1.0));
        col = mix(col, material.color_inner.rgb, clamp(caustics * 0.6 + base_seam * 0.7, 0.0, 1.0));
        col = col + material.color_hot.rgb * (base_seam * 1.15 + fresnel * caustics * 0.65) * hdr_boost;
        out_col = min(col, vec3<f32>(2.6));
        out_alpha = clamp(mask * (0.26 + fresnel * 0.58 + caustics * 0.24 + base_seam * 0.68) * opacity, 0.0, 1.0);
    } else if mode < 4.5 {
        // 4: Painterly Cel-Smoke / Ink-Mist / Dark Contrast Backing Puff
        let s = textureSampleLevel(flow_tex, flow_sampler, clamp(uv, vec2<f32>(0.01), vec2<f32>(0.99)), 0.0);
        let n = textureSampleLevel(
            noise_tex,
            noise_sampler,
            fract(uv * scale_uv + vec2<f32>(time * scroll_speed, -time * scroll_speed * 0.6)),
            0.0,
        );
        let puff_shape = clamp(s.a * 0.82 + (n.r - 0.45) * 0.34, 0.0, 1.0);
        let mask = smoothstep(dissolve, min(dissolve + 0.24, 0.999), puff_shape);
        let floor_fade = smoothstep(0.0, max(0.02, aux_w), uv.y);
        let cel_band = smoothstep(0.32, 0.68, s.b + (n.g - 0.5) * 0.22);
        var col = mix(material.color_outer.rgb, material.color_mid.rgb, cel_band);
        let hot_rim = smoothstep(dissolve, min(dissolve + 0.05, 0.995), puff_shape)
            * (1.0 - smoothstep(min(dissolve + 0.05, 0.995), min(dissolve + 0.14, 0.999), puff_shape));
        col = col + material.color_hot.rgb * hot_rim * hdr_boost * 0.65;
        out_col = min(col, vec3<f32>(2.4));
        out_alpha = clamp(mask * floor_fade * opacity, 0.0, 1.0);
    } else if mode < 5.5 {
        // 5: Faceted Crystal / Ice Spire / Basalt Monolith Shard
        // Tapered pointed shard silhouette inside unit UV quad
        let half_w = mix(0.46, 0.02, safe_pow(uv.y, 1.35));
        let dx = abs(uv.x - 0.5);
        let shard_mask = 1.0 - smoothstep(max(0.0, half_w - 0.05), half_w + 0.02, dx);
        let base_fade = smoothstep(0.0, 0.10, uv.y);
        if shard_mask * base_fade <= 0.01 {
            discard;
        }
        let n = textureSampleLevel(noise_tex, noise_sampler, fract(uv * scale_uv), 0.0);
        let ridge = exp(-sq(dx / max(half_w, 0.04) * 2.4));
        let left_facet = step(uv.x, 0.5);
        let facet_shade = mix(0.42, 0.88, left_facet) + ridge * 0.48 + n.a * 0.35;
        let energy = clamp(facet_shade * (0.65 + 0.35 * uv.y), 0.0, 1.0);
        let ramp = eval_ramp(energy, dissolve, hdr_boost);
        let base_contact = (1.0 - smoothstep(0.0, 0.18, uv.y)) * shard_mask;
        out_col = ramp.rgb + material.color_hot.rgb * base_contact * hdr_boost * 0.55;
        out_alpha = clamp(shard_mask * base_fade * ramp.a * opacity, 0.0, 1.0);
    } else {
        // 6: Concave 4-Point Star Glint / Ember Mote
        let p = (uv - vec2<f32>(0.5)) * 2.0;
        let r = length(p);
        if r > 1.0 {
            discard;
        }
        let ax = abs(p.x);
        let ay = abs(p.y);
        let core = exp(-r * r * 26.0);
        let spike_x = exp(-ay * 17.0) * max(0.0, 1.0 - ax * 1.02);
        let spike_y = exp(-ax * 17.0) * max(0.0, 1.0 - ay * 1.02);
        let spikes = safe_pow(max(spike_x, spike_y), 1.3) * 0.95;
        let halo = exp(-r * r * 6.0) * 0.34 * max(0.0, 1.0 - r);
        let edge_fade = clamp((1.0 - r) * 4.0, 0.0, 1.0);
        let glint = clamp((core + spikes + halo) * edge_fade, 0.0, 1.0);
        let mask = smoothstep(dissolve, min(dissolve + 0.25, 0.999), glint);
        out_col = mix(material.color_mid.rgb, material.color_hot.rgb * hdr_boost, clamp(core + spikes * 0.75, 0.0, 1.0));
        out_alpha = clamp(mask * glint * opacity, 0.0, 1.0);
    }

    if out_alpha < 0.008 {
        discard;
    }
    return vec4<f32>(min(out_col, vec3<f32>(2.6)), out_alpha);
}
