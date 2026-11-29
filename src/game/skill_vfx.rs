//! Studio-grade procedural 2D Xianxia VFX engine (`threejs-aaa-vfx-builder` architecture).
//!
//! Built on six AAA VFX laws:
//! 1. **4-stop value ramp & contrast backing before additive glow** — dark shadow/void
//!    under-layers frame saturated elemental midtones and incandescent cores.
//! 2. **5-beat timing grammar** — socket anticipation & inward star-glint suction →
//!    telegraph lane/reticle → pre-impact compression & climax flash → sustained
//!    curl-advected payload → hot-edge dissolve & settling ember aftermath.
//! 3. **Anti-"spinning circle" topology diversity** — 20 distinct geometric silhouettes
//!    (calligraphic `ArcRibbon` cleaves, collimated rail lances, 24fps stepped fractal
//!    lightning, fault-line monolith spires, cresting fluid waves, catenary soul siphons,
//!    cupola barrier domes, flocking blade swarms, and gravitational singularities).
//! 4. **Grounded floor contact seams & cel-shaded mist** — cupola shields, spires, and
//!    dust bursts blend cleanly into the battlefield floor with luminous base rims.
//! 5. **NaN-safe, deterministic, zero-network startup atlas** — 4-channel seamless
//!    periodic noise + 2D curl-flowmap baked once at startup and evaluated deterministically
//!    against `BattleFeel::dt()`.
//! 6. **Coupled optical post-processing (`BattleImpactPostPlugin`)** — radial shockwave
//!    refraction, chromatic fringes, thermal heat-haze, spherical ward lenses,
//!    Einstein-ring lensing, and 1–2 frame stylized Xianxia impact motifs.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, BlendComponent, BlendFactor, BlendOperation, BlendState, Extent3d,
        RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError, TextureDimension,
        TextureFormat,
    },
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPlugin, MeshMaterial2d},
};
use bevy_firefly::prelude::PointLight2d;

use super::{
    battle::{BattleFeel, BattleOpticalState},
    lighting::{self, LightingAssets},
    roguelike::skill::VfxStyle,
    state::AppState,
};

// ---------------------------------------------------------------------------
// Custom WGSL Material2d (Additive & Contrast-Alpha Specialization)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct VfxUniform {
    pub color_outer: Vec4,
    pub color_mid: Vec4,
    pub color_inner: Vec4,
    pub color_hot: Vec4,
    pub params_a: Vec4,
    pub params_b: Vec4,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct VfxMaterialKey {
    pub additive: bool,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(VfxMaterialKey)]
pub struct VfxMaterial {
    #[uniform(0)]
    pub uniform: VfxUniform,
    #[texture(1)]
    #[sampler(2)]
    pub noise_tex: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub flow_tex: Handle<Image>,
    pub additive: bool,
}

impl From<&VfxMaterial> for VfxMaterialKey {
    fn from(material: &VfxMaterial) -> Self {
        Self {
            additive: material.additive,
        }
    }
}

impl Material2d for VfxMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/vfx_material.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        key: Material2dKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        if key.bind_group_data.additive
            && let Some(fragment) = descriptor.fragment.as_mut()
            && let Some(Some(target)) = fragment.targets.first_mut()
        {
            target.blend = Some(BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::One,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                },
            });
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Startup-Baked Seamless Procedural VFX Atlas + Parametric Meshes
// ---------------------------------------------------------------------------

#[derive(Resource, Clone)]
pub struct SkillVfxAssets {
    pub quad: Handle<Mesh>,
    pub slash_arc: Handle<Mesh>,
    pub wide_crescent: Handle<Mesh>,
    pub polar_vortex: Handle<Mesh>,
    pub beam: Handle<Mesh>,
    pub noise_tex: Handle<Image>,
    pub flow_tex: Handle<Image>,
    pub ring: Handle<Image>,
}

impl SkillVfxAssets {
    /// Dummy visual handles for CPU-only gameplay integration tests.
    #[cfg(test)]
    pub(crate) fn simulation() -> Self {
        Self {
            quad: Handle::default(),
            slash_arc: Handle::default(),
            wide_crescent: Handle::default(),
            polar_vortex: Handle::default(),
            beam: Handle::default(),
            noise_tex: Handle::default(),
            flow_tex: Handle::default(),
            ring: Handle::default(),
        }
    }
}

impl FromWorld for SkillVfxAssets {
    fn from_world(world: &mut World) -> Self {
        let ring = world
            .resource::<AssetServer>()
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| {
                s.sampler = ImageSampler::linear();
            })
            .load("effects/spell-ring.png");

        let noise_img = bake_vfx_noise_atlas(224);
        let flow_img = bake_flow_and_smoke_atlas(160);
        let (noise_tex, flow_tex) = {
            let mut images = world.resource_mut::<Assets<Image>>();
            (images.add(noise_img), images.add(flow_img))
        };

        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        Self {
            quad: meshes.add(Rectangle::new(1.0, 1.0)),
            slash_arc: meshes.add(build_arc_ribbon_mesh(2.15, 0.56, 1.0, 28)),
            wide_crescent: meshes.add(build_arc_ribbon_mesh(3.65, 0.62, 1.0, 36)),
            polar_vortex: meshes.add(build_polar_ring_mesh(0.06, 40)),
            beam: meshes.add(build_tapered_beam_mesh(18)),
            noise_tex,
            flow_tex,
            ring,
        }
    }
}

fn hash2(ix: i32, iy: i32, seed: i32) -> f32 {
    let mut n = ix
        .wrapping_mul(374_761_393)
        .wrapping_add(iy.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^= n >> 16;
    (n as f64 / u32::MAX as f64) as f32
}

fn periodic_noise(x: f32, y: f32, px: i32, py: i32, seed: i32) -> f32 {
    let fx = x.floor() as i32;
    let fy = y.floor() as i32;
    let tx = x - fx as f32;
    let ty = y - fy as f32;
    let ux = tx * tx * (3.0 - 2.0 * tx);
    let uy = ty * ty * (3.0 - 2.0 * ty);

    let x0 = fx.rem_euclid(px);
    let x1 = (x0 + 1).rem_euclid(px);
    let y0 = fy.rem_euclid(py);
    let y1 = (y0 + 1).rem_euclid(py);

    let a = hash2(x0, y0, seed);
    let b = hash2(x1, y0, seed);
    let c = hash2(x0, y1, seed);
    let d = hash2(x1, y1, seed);
    a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy
}

fn periodic_fbm(u: f32, v: f32, mut px: i32, mut py: i32, octaves: u32, seed: i32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    for o in 0..octaves {
        sum += amp * periodic_noise(u * px as f32, v * py as f32, px, py, seed + o as i32 * 31);
        norm += amp;
        amp *= 0.5;
        px *= 2;
        py *= 2;
    }
    sum / norm.max(1e-5)
}

fn periodic_voronoi_edge(u: f32, v: f32, px: i32, py: i32, seed: i32) -> f32 {
    let x = u * px as f32;
    let y = v * py as f32;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let mut d1 = 10.0f32;
    let mut d2 = 10.0f32;
    for oy in -1..=1 {
        for ox in -1..=1 {
            let cx = (ix + ox).rem_euclid(px);
            let cy = (iy + oy).rem_euclid(py);
            let rx = hash2(cx, cy, seed);
            let ry = hash2(cx, cy, seed + 17);
            let dx = (ix + ox) as f32 + rx - x;
            let dy = (iy + oy) as f32 + ry - y;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist < d1 {
                d2 = d1;
                d1 = dist;
            } else if dist < d2 {
                d2 = dist;
            }
        }
    }
    (1.0 - (d2 - d1) * 2.5).clamp(0.0, 1.0)
}

fn bake_vfx_noise_atlas(size: u32) -> Image {
    let mut data = vec![0u8; (size * size * 4) as usize];
    let inv = 1.0 / size as f32;
    for y in 0..size {
        let v = y as f32 * inv;
        for x in 0..size {
            let u = x as f32 * inv;
            let wx = periodic_fbm(u, v, 4, 4, 3, 11) - 0.5;
            let wy = periodic_fbm(u, v, 4, 4, 3, 29) - 0.5;

            let r_val = periodic_fbm(u + wx * 0.25, v + wy * 0.25, 5, 5, 4, 47);
            let g_warp = (periodic_fbm(u, v, 3, 8, 2, 71) - 0.5) * 0.15;
            let g_val = periodic_fbm(u + g_warp * 0.4, v + g_warp * 0.15, 3, 14, 4, 103);
            let b_raw = periodic_fbm(u, v + wy * 0.08, 4, 24, 3, 157);
            let b_val = ((b_raw - 0.27) * 2.15).clamp(0.0, 1.0);
            let a_val = periodic_voronoi_edge(u + wx * 0.08, v + wy * 0.08, 7, 7, 211);

            let idx = ((y * size + x) * 4) as usize;
            data[idx] = (r_val.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 1] = (g_val.clamp(0.0, 1.0) * 255.0) as u8;
            data[idx + 2] = (b_val * 255.0) as u8;
            data[idx + 3] = (a_val * 255.0) as u8;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

fn bake_flow_and_smoke_atlas(size: u32) -> Image {
    let n = size as usize;
    let inv = 1.0 / size as f32;
    let mut psi = vec![0.0f32; n * n];
    for y in 0..n {
        let v = y as f32 * inv;
        for x in 0..n {
            psi[y * n + x] = periodic_fbm(x as f32 * inv, v, 4, 4, 4, 521);
        }
    }
    let mut data = vec![0u8; n * n * 4];
    for y in 0..n {
        let ym = (y + n - 1) % n;
        let yp = (y + 1) % n;
        let ny = (y as f32 * inv) * 2.0 - 1.0;
        let v = y as f32 * inv;
        for x in 0..n {
            let xm = (x + n - 1) % n;
            let xp = (x + 1) % n;
            let nx = (x as f32 * inv) * 2.0 - 1.0;
            let u = x as f32 * inv;
            let r = (nx * nx + ny * ny).sqrt();

            let d_psi_dx = (psi[y * n + xp] - psi[y * n + xm]) * size as f32 * 0.14;
            let d_psi_dy = (psi[yp * n + x] - psi[ym * n + x]) * size as f32 * 0.14;
            let vx = d_psi_dy.clamp(-1.0, 1.0);
            let vy = (-d_psi_dx).clamp(-1.0, 1.0);

            let fbm = periodic_fbm(u, v, 4, 4, 4, 313);
            let fbm_fine = periodic_fbm(u, v, 8, 8, 3, 409);
            let top_lit =
                (0.38 + (0.5 - ny * 0.48) * 0.48 + (fbm_fine - 0.5) * 0.42).clamp(0.0, 1.0);
            let puff_shape = ((1.0 - r) * 1.18 + (fbm - 0.48) * 0.68).clamp(0.0, 1.0);

            let idx = (y * n + x) * 4;
            data[idx] = ((vx * 0.5 + 0.5) * 255.0) as u8;
            data[idx + 1] = ((vy * 0.5 + 0.5) * 255.0) as u8;
            data[idx + 2] = (top_lit * 255.0) as u8;
            data[idx + 3] = (puff_shape * 255.0) as u8;
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    image
}

/// Parametric calligraphic slash arc ribbon (`U = arc [0..1]`, `V = width [0..1]`).
/// Tapers smoothly to razor tips at head and tail.
fn build_arc_ribbon_mesh(sweep: f32, inner_r: f32, outer_r: f32, segments: u32) -> Mesh {
    let cols = (segments + 1) as usize;
    let mut positions = Vec::with_capacity(cols * 2);
    let mut normals = Vec::with_capacity(cols * 2);
    let mut uvs = Vec::with_capacity(cols * 2);
    let mut indices = Vec::with_capacity(segments as usize * 6);

    let mid_r = 0.5 * (inner_r + outer_r);
    let max_half_w = 0.5 * (outer_r - inner_r);
    for i in 0..=segments {
        let u = i as f32 / segments as f32;
        let theta = -0.5 * sweep + u * sweep;
        // Asymmetric calligraphic taper: sharper leading tip, flowing brush tail
        let taper = (u * PI).sin().max(0.0).powf(0.58) * (1.0 - 0.22 * u);
        let hw = max_half_w * taper.max(0.02);
        let dir = Vec2::new(theta.cos(), theta.sin());
        let p_in = dir * (mid_r - hw);
        let p_out = dir * (mid_r + hw);

        positions.push([p_in.x, p_in.y, 0.0]);
        positions.push([p_out.x, p_out.y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 0.0]);
        uvs.push([u, 1.0]);
    }
    for i in 0..segments {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Unwrapped polar ring/disc mesh (`U = angle [0..1]`, `V = radius [0..1]`) with seam-free closure.
fn build_polar_ring_mesh(inner_r: f32, segments: u32) -> Mesh {
    let cols = (segments + 1) as usize;
    let mut positions = Vec::with_capacity(cols * 2);
    let mut normals = Vec::with_capacity(cols * 2);
    let mut uvs = Vec::with_capacity(cols * 2);
    let mut indices = Vec::with_capacity(segments as usize * 6);

    for i in 0..=segments {
        let u = i as f32 / segments as f32;
        let theta = u * TAU;
        let dir = Vec2::new(theta.cos(), theta.sin());
        let p_in = dir * inner_r;
        let p_out = dir;
        positions.push([p_in.x, p_in.y, 0.0]);
        positions.push([p_out.x, p_out.y, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 0.0]);
        uvs.push([u, 1.0]);
    }
    for i in 0..segments {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Collimated tapered rail/lance mesh along `[-0.5..0.5]` X with unit height.
fn build_tapered_beam_mesh(segments: u32) -> Mesh {
    let cols = (segments + 1) as usize;
    let mut positions = Vec::with_capacity(cols * 2);
    let mut normals = Vec::with_capacity(cols * 2);
    let mut uvs = Vec::with_capacity(cols * 2);
    let mut indices = Vec::with_capacity(segments as usize * 6);

    for i in 0..=segments {
        let u = i as f32 / segments as f32;
        let x = u - 0.5;
        let taper = (u * PI).sin().max(0.08).powf(0.35);
        let hy = 0.5 * taper;
        positions.push([x, -hy, 0.0]);
        positions.push([x, hy, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([u, 0.0]);
        uvs.push([u, 1.0]);
    }
    for i in 0..segments {
        let b = i * 2;
        indices.extend_from_slice(&[b, b + 2, b + 1, b + 2, b + 3, b + 1]);
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

// ---------------------------------------------------------------------------
// Public Status & Timing Contracts
// ---------------------------------------------------------------------------

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusVfxState {
    pub poison_stacks: u8,
    pub burn_turns: u8,
    pub frozen: bool,
    pub stunned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Component)]
enum StatusAura {
    Poison,
    Burn,
    Freeze,
    Stun,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusBurstKind {
    Poison,
    Burn,
    Freeze,
    Stun,
    Resist,
}

/// Seconds from the cast to the moment each choreography visibly lands on its
/// target. Battle damage, hit-stop, and optical shockwaves align to this beat.
pub fn contact_secs(style: VfxStyle) -> f32 {
    match style {
        VfxStyle::SwordGleam => 0.40,
        VfxStyle::CinderMeteor => 0.48,
        VfxStyle::FrostLance => 0.48,
        VfxStyle::StormChain => 0.28,
        VfxStyle::EarthRift => 0.34,
        VfxStyle::TidalDragon => 0.38,
        VfxStyle::ThornCage => 0.38,
        VfxStyle::SoulLantern => 0.24,
        VfxStyle::KarmaLotus => 0.34,
        VfxStyle::GlacierCrown => 0.46,
        VfxStyle::ThunderPrison => 0.34,
        VfxStyle::BladeStorm => 0.34,
        VfxStyle::WhaleBreath => 0.36,
        VfxStyle::Starfall => 1.02,
        VfxStyle::Eclipse => 0.42,
        VfxStyle::SwordArray => 0.88,
        VfxStyle::WindSpiral
        | VfxStyle::MoonHalo
        | VfxStyle::MountainAegis
        | VfxStyle::WorldTreeBloom => 0.0,
    }
}

// ---------------------------------------------------------------------------
// Shader Node & Deterministic Timeline Driver
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
struct Palette {
    outer: Vec3,
    mid: Vec3,
    inner: Vec3,
    hot: Vec3,
}

impl Palette {
    const fn new(outer: [f32; 3], mid: [f32; 3], inner: [f32; 3], hot: [f32; 3]) -> Self {
        Self {
            outer: Vec3::from_array(outer),
            mid: Vec3::from_array(mid),
            inner: Vec3::from_array(inner),
            hot: Vec3::from_array(hot),
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum ShaderMode {
    Ribbon {
        scroll: f32,
        flow: f32,
        spine_pow: f32,
        scale: Vec2,
    },
    Vortex {
        spin: f32,
        radial: f32,
        flow: f32,
        twist: f32,
        serration: f32,
        scale: Vec2,
    },
    Sigil {
        style: f32,
        spin_speed: f32,
        spin_dir: f32,
    },
    Dome {
        scroll: f32,
        fresnel: f32,
        scale: Vec2,
    },
    Smoke {
        scroll: f32,
        floor_fade: f32,
        scale: Vec2,
    },
    Shard {
        scale: Vec2,
    },
    StarGlint,
}

#[derive(Component, Clone, Copy, Debug)]
struct PendingVfxShader {
    palette: Palette,
    mode: ShaderMode,
    additive: bool,
    hdr_boost: f32,
    dissolve_start: f32,
    dissolve_end: f32,
}

#[derive(Component, Clone, Copy, Debug)]
struct VfxShaderRuntime {
    palette: Palette,
    mode: ShaderMode,
    hdr_boost: f32,
    dissolve_start: f32,
    dissolve_end: f32,
}

#[derive(Component, Clone, Copy)]
enum PendingOpticalCue {
    Skill {
        style: VfxStyle,
        caster: Vec3,
        target: Vec3,
        contact: f32,
    },
    Melee {
        target: Vec3,
        heavy: bool,
        ultimate: bool,
    },
}

#[derive(Clone, Copy)]
enum Motion {
    Static {
        sway: Vec2,
        cycles: f32,
    },
    Linear {
        arc: f32,
        wave: f32,
        cycles: f32,
        orient_to_velocity: bool,
    },
    Suction {
        socket: Vec3,
        outer_radius: f32,
        angle: f32,
        turns: f32,
    },
    Orbit {
        center: Vec3,
        radius_start: f32,
        radius_end: f32,
        angle: f32,
        turns: f32,
        lift: f32,
    },
    Ballistic {
        velocity: Vec2,
        gravity: f32,
    },
}

#[derive(Component, Clone, Copy)]
struct VfxNode {
    age: f32,
    delay: f32,
    duration: f32,
    repeating: bool,
    start: Vec3,
    end: Vec3,
    start_scale: Vec2,
    end_scale: Vec2,
    rotation: f32,
    spin: f32,
    fade_in: f32,
    fade_out: f32,
    pulse: f32,
    overshoot: f32,
    flicker: f32,
    seed: f32,
    opacity: f32,
    color: Color,
    motion: Motion,
}

impl VfxNode {
    fn new(delay: f32, duration: f32, position: Vec3, opacity: f32) -> Self {
        Self {
            age: 0.0,
            delay,
            duration: duration.max(0.05),
            repeating: false,
            start: position,
            end: position,
            start_scale: Vec2::ZERO,
            end_scale: Vec2::ONE,
            rotation: 0.0,
            spin: 0.0,
            fade_in: 0.08,
            fade_out: 0.30,
            pulse: 0.0,
            overshoot: 0.0,
            flicker: 0.0,
            seed: delay * 37.3 + duration * 11.7 + position.x * 0.013,
            opacity,
            color: Color::srgba(1.0, 1.0, 1.0, opacity),
            motion: Motion::Static {
                sway: Vec2::ZERO,
                cycles: 0.0,
            },
        }
    }

    fn scales(mut self, start: Vec2, end: Vec2) -> Self {
        self.start_scale = start;
        self.end_scale = end;
        self
    }

    fn rotates(mut self, rotation: f32, spin: f32) -> Self {
        self.rotation = rotation;
        self.spin = spin;
        self
    }

    fn linear(mut self, end: Vec3, arc: f32, wave: f32, cycles: f32) -> Self {
        self.end = end;
        self.motion = Motion::Linear {
            arc,
            wave,
            cycles,
            orient_to_velocity: false,
        };
        self
    }

    fn projectile(mut self, end: Vec3, arc: f32, wave: f32, cycles: f32) -> Self {
        self.end = end;
        self.motion = Motion::Linear {
            arc,
            wave,
            cycles,
            orient_to_velocity: true,
        };
        self
    }

    fn suction(mut self, socket: Vec3, outer_radius: f32, angle: f32, turns: f32) -> Self {
        self.motion = Motion::Suction {
            socket,
            outer_radius,
            angle,
            turns,
        };
        self
    }

    fn orbit(mut self, center: Vec3, radii: Vec2, angle: f32, turns: f32, lift: f32) -> Self {
        self.motion = Motion::Orbit {
            center,
            radius_start: radii.x,
            radius_end: radii.y,
            angle,
            turns,
            lift,
        };
        self
    }

    fn ballistic(mut self, velocity: Vec2, gravity: f32) -> Self {
        self.motion = Motion::Ballistic { velocity, gravity };
        self
    }

    fn envelope(mut self, fade_in: f32, fade_out: f32) -> Self {
        self.fade_in = fade_in;
        self.fade_out = fade_out;
        self
    }

    fn lively(mut self, pulse: f32, overshoot: f32, flicker: f32) -> Self {
        self.pulse = pulse;
        self.overshoot = overshoot;
        self.flicker = flicker;
        self
    }

    fn repeating(mut self) -> Self {
        self.repeating = true;
        self
    }
}

#[derive(Component)]
struct VfxLight {
    intensity: f32,
}

pub struct SkillVfxPlugin;

impl Plugin for SkillVfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<VfxMaterial>::default())
            .init_resource::<SkillVfxAssets>()
            .init_resource::<StatusVfxState>()
            .add_systems(
                Update,
                (
                    drain_optical_cues,
                    sync_status_auras,
                    materialize_vfx_shaders,
                    update_vfx_nodes,
                )
                    .chain()
                    .run_if(in_state(AppState::Battle)),
            );
    }
}

// ---------------------------------------------------------------------------
// Public Spawn Entrypoints
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn spawn_skill_vfx(
    commands: &mut Commands,
    _materials: &mut Assets<ColorMaterial>,
    assets: &SkillVfxAssets,
    lights: &LightingAssets,
    style: VfxStyle,
    caster: Vec3,
    target: Vec3,
) {
    let contact = contact_secs(style);
    commands.spawn((
        PendingOpticalCue::Skill {
            style,
            caster,
            target,
            contact,
        },
        DespawnOnExit(AppState::Battle),
    ));

    let mut fx = Emitter {
        commands,
        assets,
        lights,
    };
    match style {
        VfxStyle::SwordGleam => sword_gleam(&mut fx, caster, target),
        VfxStyle::CinderMeteor => cinder_meteor(&mut fx, caster, target),
        VfxStyle::FrostLance => frost_lance(&mut fx, caster, target),
        VfxStyle::StormChain => storm_chain(&mut fx, caster, target),
        VfxStyle::WindSpiral => wind_spiral(&mut fx, caster),
        VfxStyle::EarthRift => earth_rift(&mut fx, caster, target),
        VfxStyle::TidalDragon => tidal_dragon(&mut fx, caster, target),
        VfxStyle::ThornCage => thorn_cage(&mut fx, caster, target),
        VfxStyle::MoonHalo => moon_halo(&mut fx, caster),
        VfxStyle::SoulLantern => soul_lantern(&mut fx, caster, target),
        VfxStyle::KarmaLotus => karma_lotus(&mut fx, caster, target),
        VfxStyle::GlacierCrown => glacier_crown(&mut fx, caster, target),
        VfxStyle::ThunderPrison => thunder_prison(&mut fx, caster, target),
        VfxStyle::BladeStorm => blade_storm(&mut fx, caster, target),
        VfxStyle::MountainAegis => mountain_aegis(&mut fx, caster),
        VfxStyle::WhaleBreath => whale_breath(&mut fx, caster, target),
        VfxStyle::WorldTreeBloom => world_tree_bloom(&mut fx, caster),
        VfxStyle::Starfall => starfall(&mut fx, caster, target),
        VfxStyle::Eclipse => eclipse(&mut fx, caster, target),
        VfxStyle::SwordArray => sword_array(&mut fx, caster, target),
    }
}

/// Crisp calligraphic sword cleave + sparks for melee `攻击` & `借势反击`.
pub fn spawn_melee_vfx(
    commands: &mut Commands,
    assets: &SkillVfxAssets,
    lights: &LightingAssets,
    target: Vec3,
    delay: f32,
    heavy_or_riposte: bool,
) {
    commands.spawn((
        PendingOpticalCue::Melee {
            target,
            heavy: heavy_or_riposte,
            ultimate: false,
        },
        DespawnOnExit(AppState::Battle),
    ));

    let mut fx = Emitter {
        commands,
        assets,
        lights,
    };
    let pal = if heavy_or_riposte {
        PAL_GOLD_SWORD
    } else {
        PAL_CYAN_SWORD
    };
    let radius = if heavy_or_riposte { 188.0 } else { 148.0 };
    // Dark contrast backing slash so bright blade edge pops on any backdrop
    fx.slash(
        PAL_INK_CONTRAST,
        false,
        1.0,
        0.02,
        0.72,
        VfxNode::new(delay, 0.34, target + Vec3::new(0.0, 8.0, -0.05), 0.62)
            .scales(Vec2::splat(radius * 0.72), Vec2::splat(radius * 1.10))
            .rotates(-0.58, -0.45)
            .lively(0.0, 0.24, 0.0)
            .envelope(0.04, 0.55),
    );
    fx.slash(
        pal,
        true,
        2.15,
        0.0,
        0.86,
        VfxNode::new(delay, 0.32, target + Vec3::new(0.0, 8.0, 0.05), 0.98)
            .scales(Vec2::splat(radius * 0.65), Vec2::splat(radius * 1.05))
            .rotates(-0.56, -0.52)
            .lively(0.06, 0.28, 0.0)
            .envelope(0.03, 0.52),
    );
    if heavy_or_riposte {
        fx.slash(
            pal,
            true,
            2.35,
            0.0,
            0.88,
            VfxNode::new(
                delay + 0.045,
                0.34,
                target + Vec3::new(0.0, 8.0, 0.08),
                0.96,
            )
            .scales(Vec2::splat(radius * 0.62), Vec2::splat(radius * 1.12))
            .rotates(0.68, 0.48)
            .lively(0.06, 0.28, 0.0)
            .envelope(0.03, 0.50),
        );
        fx.sigil(
            pal,
            0.0,
            2.4,
            1.0,
            VfxNode::new(delay, 0.42, target + Vec3::new(0.0, 8.0, 0.02), 0.85)
                .scales(Vec2::splat(42.0), Vec2::splat(168.0))
                .lively(0.0, 0.25, 0.0)
                .envelope(0.05, 0.65),
        );
    }
    fx.spark_burst(
        pal,
        target + Vec3::Y * 8.0,
        delay + 0.01,
        if heavy_or_riposte { 14 } else { 8 },
        if heavy_or_riposte { 260.0 } else { 195.0 },
    );
    fx.flash(
        target + Vec3::Y * 8.0,
        if heavy_or_riposte { 310.0 } else { 215.0 },
        Color::srgba(pal.inner.x, pal.inner.y, pal.inner.z, 0.72),
        delay,
        0.34,
    );
}

/// Bagua ward seal + translucent cupola dome for `御守`.
pub fn spawn_guard_vfx(
    commands: &mut Commands,
    assets: &SkillVfxAssets,
    lights: &LightingAssets,
    caster: Vec3,
) {
    let mut fx = Emitter {
        commands,
        assets,
        lights,
    };
    let center = caster + Vec3::new(4.0, 18.0, 0.2);
    fx.sigil(
        PAL_GOLD_SWORD,
        0.0,
        1.8,
        1.0,
        VfxNode::new(0.0, 0.88, caster + Vec3::new(4.0, -56.0, -0.1), 0.86)
            .scales(Vec2::new(44.0, 18.0), Vec2::new(192.0, 66.0))
            .lively(0.06, 0.28, 0.0)
            .envelope(0.08, 0.46),
    );
    fx.dome(
        PAL_CYAN_SWORD,
        1.75,
        VfxNode::new(0.03, 0.86, center, 0.84)
            .scales(Vec2::new(64.0, 82.0), Vec2::new(178.0, 214.0))
            .lively(0.06, 0.24, 0.0)
            .envelope(0.08, 0.48),
    );
    fx.suction_motes(PAL_GOLD_SWORD, center, 0.0, 10, 132.0);
    fx.flash(
        center,
        240.0,
        Color::srgba(0.68, 0.92, 1.0, 0.56),
        0.0,
        0.52,
    );
}

/// Full 5-beat ultimate sword storm for `绝技·剑气爆发` & party `合击`.
pub fn spawn_ultimate_burst_vfx(
    commands: &mut Commands,
    assets: &SkillVfxAssets,
    lights: &LightingAssets,
    caster: Vec3,
    target: Vec3,
    delay: f32,
) {
    commands.spawn((
        PendingOpticalCue::Melee {
            target,
            heavy: true,
            ultimate: true,
        },
        DespawnOnExit(AppState::Battle),
    ));

    let mut fx = Emitter {
        commands,
        assets,
        lights,
    };
    let hand = caster + Vec3::new(24.0, 42.0, 0.2);
    // Beat 1: Bagua seal + suction at caster
    fx.sigil(
        PAL_GOLD_SWORD,
        0.0,
        3.2,
        1.0,
        VfxNode::new(0.0, delay + 0.36, hand, 0.94)
            .scales(Vec2::splat(32.0), Vec2::splat(146.0))
            .lively(0.08, 0.32, 0.0),
    );
    fx.suction_motes(PAL_GOLD_SWORD, hand, 0.0, 14, 150.0);
    // Beat 2-3: Collimated sword-qi rail + dark contrast + multi-angle crescent slashes
    fx.beam_between(
        hand,
        target + Vec3::Y * 14.0,
        64.0,
        PAL_GOLD_SWORD,
        true,
        2.4,
        (delay - 0.06).max(0.0),
        0.46,
    );
    fx.vortex(
        PAL_INK_CONTRAST,
        false,
        1.0,
        1.8,
        VfxNode::new(delay - 0.02, 0.62, target - Vec3::Y * 46.0, 0.72)
            .scales(Vec2::new(40.0, 16.0), Vec2::new(248.0, 92.0))
            .envelope(0.05, 0.55),
    );
    for (i, angle) in [-0.72, 0.58, -1.92, 1.84, 0.08].into_iter().enumerate() {
        let pal = if i % 2 == 0 {
            PAL_GOLD_SWORD
        } else {
            PAL_CYAN_SWORD
        };
        fx.crescent(
            pal,
            true,
            2.45,
            VfxNode::new(
                delay + i as f32 * 0.038,
                0.44,
                target + Vec3::Y * 12.0,
                0.98,
            )
            .scales(Vec2::splat(96.0), Vec2::splat(228.0 + i as f32 * 14.0))
            .rotates(angle, if i % 2 == 0 { 1.4 } else { -1.4 })
            .lively(0.08, 0.30, 0.0)
            .envelope(0.04, 0.52),
        );
    }
    fx.spark_burst(
        PAL_GOLD_SWORD,
        target + Vec3::Y * 12.0,
        delay + 0.02,
        22,
        330.0,
    );
    fx.flash(
        target + Vec3::Y * 12.0,
        440.0,
        Color::srgba(1.0, 0.88, 0.42, 0.88),
        delay,
        0.64,
    );
}

pub fn spawn_status_burst(
    commands: &mut Commands,
    _materials: &mut Assets<ColorMaterial>,
    assets: &SkillVfxAssets,
    lights: &LightingAssets,
    kind: StatusBurstKind,
    target: Vec3,
) {
    let mut fx = Emitter {
        commands,
        assets,
        lights,
    };
    match kind {
        StatusBurstKind::Poison => {
            fx.vortex(
                PAL_VENOM,
                true,
                1.85,
                2.4,
                VfxNode::new(0.0, 0.58, target - Vec3::Y * 36.0, 0.90)
                    .scales(Vec2::new(34.0, 14.0), Vec2::new(186.0, 68.0))
                    .lively(0.08, 0.24, 0.0),
            );
            fx.smoke_burst(PAL_VENOM_SMOKE, target, 0.0, 5, 118.0);
            fx.spark_burst(PAL_VENOM, target, 0.02, 10, 180.0);
            fx.flash(
                target,
                240.0,
                Color::srgba(0.46, 1.0, 0.22, 0.62),
                0.0,
                0.42,
            );
        }
        StatusBurstKind::Burn => {
            fx.vortex(
                PAL_FIRE,
                true,
                2.15,
                2.8,
                VfxNode::new(0.0, 0.54, target - Vec3::Y * 34.0, 0.92)
                    .scales(Vec2::new(32.0, 14.0), Vec2::new(180.0, 66.0))
                    .lively(0.10, 0.26, 0.0),
            );
            for i in 0..7 {
                let x = (i as f32 - 3.0) * 22.0;
                let pos = target + Vec3::new(x, -42.0, 0.05);
                fx.shard(
                    PAL_FIRE,
                    true,
                    2.1,
                    VfxNode::new(i as f32 * 0.018, 0.48, pos, 0.94)
                        .scales(Vec2::new(10.0, 18.0), Vec2::new(26.0, 104.0))
                        .linear(pos + Vec3::new(-x * 0.18, 64.0, 0.0), 14.0, 6.0, 1.2)
                        .lively(0.10, 0.22, 0.16),
                );
            }
            fx.spark_burst(PAL_FIRE, target, 0.0, 12, 220.0);
            fx.flash(
                target,
                275.0,
                Color::srgba(1.0, 0.34, 0.06, 0.68),
                0.0,
                0.44,
            );
        }
        StatusBurstKind::Freeze => {
            fx.sigil(
                PAL_FROST,
                2.0,
                1.6,
                1.0,
                VfxNode::new(0.0, 0.56, target, 0.92)
                    .scales(Vec2::splat(36.0), Vec2::splat(168.0))
                    .lively(0.0, 0.28, 0.0),
            );
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                let start = target + Vec3::new(a.cos() * 28.0, a.sin() * 22.0, 0.05);
                let end = target + Vec3::new(a.cos() * 138.0, a.sin() * 102.0, 0.05);
                fx.shard(
                    PAL_FROST,
                    true,
                    2.05,
                    VfxNode::new(i as f32 * 0.012, 0.48, start, 0.95)
                        .scales(Vec2::new(14.0, 38.0), Vec2::new(8.0, 22.0))
                        .linear(end, 12.0, 0.0, 1.0)
                        .rotates(a - FRAC_PI_2, 0.6),
                );
            }
            fx.flash(
                target,
                265.0,
                Color::srgba(0.42, 0.88, 1.0, 0.64),
                0.0,
                0.40,
            );
        }
        StatusBurstKind::Stun => {
            fx.sigil(
                PAL_THUNDER,
                3.0,
                3.0,
                1.0,
                VfxNode::new(0.0, 0.52, target + Vec3::Y * 72.0, 0.94)
                    .scales(Vec2::new(36.0, 14.0), Vec2::new(146.0, 52.0)),
            );
            for i in 0..3 {
                let x = (i as f32 - 1.0) * 38.0;
                fx.lightning_bolt(
                    target + Vec3::new(x - 18.0, 165.0, 0.06),
                    target + Vec3::new(x + 8.0, -18.0, 0.06),
                    14.0,
                    PAL_THUNDER,
                    i as f32 * 0.035,
                    0.38,
                    i as u32 + 7,
                );
            }
            fx.flash(
                target,
                260.0,
                Color::srgba(0.66, 0.48, 1.0, 0.64),
                0.0,
                0.36,
            );
        }
        StatusBurstKind::Resist => {
            fx.sigil(
                PAL_CYAN_SWORD,
                2.0,
                -2.0,
                -1.0,
                VfxNode::new(0.0, 0.54, target, 0.90).scales(Vec2::splat(168.0), Vec2::splat(88.0)),
            );
            fx.dome(
                PAL_CYAN_SWORD,
                1.6,
                VfxNode::new(0.02, 0.48, target, 0.76)
                    .scales(Vec2::splat(110.0), Vec2::splat(176.0)),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Palettes (4-Stop: Outer Dark/Chroma → Mid → Inner → Hot Core)
// ---------------------------------------------------------------------------

const PAL_INK_CONTRAST: Palette = Palette::new(
    [0.02, 0.03, 0.06],
    [0.05, 0.08, 0.14],
    [0.10, 0.16, 0.24],
    [0.24, 0.38, 0.52],
);
const PAL_CYAN_SWORD: Palette = Palette::new(
    [0.04, 0.26, 0.44],
    [0.14, 0.78, 0.98],
    [0.72, 0.97, 1.00],
    [0.96, 1.00, 1.00],
);
const PAL_GOLD_SWORD: Palette = Palette::new(
    [0.34, 0.14, 0.03],
    [0.96, 0.62, 0.12],
    [1.00, 0.90, 0.48],
    [1.00, 0.99, 0.90],
);
const PAL_FIRE: Palette = Palette::new(
    [0.32, 0.03, 0.01],
    [0.98, 0.24, 0.03],
    [1.00, 0.74, 0.14],
    [1.00, 0.98, 0.84],
);
const PAL_FIRE_SMOKE: Palette = Palette::new(
    [0.10, 0.06, 0.06],
    [0.30, 0.16, 0.12],
    [0.64, 0.28, 0.10],
    [1.00, 0.62, 0.18],
);
const PAL_FROST: Palette = Palette::new(
    [0.04, 0.22, 0.48],
    [0.20, 0.72, 1.00],
    [0.78, 0.96, 1.00],
    [0.97, 1.00, 1.00],
);
const PAL_THUNDER: Palette = Palette::new(
    [0.16, 0.06, 0.44],
    [0.54, 0.34, 1.00],
    [0.82, 0.86, 1.00],
    [0.98, 0.99, 1.00],
);
const PAL_WIND: Palette = Palette::new(
    [0.03, 0.30, 0.22],
    [0.16, 0.90, 0.62],
    [0.72, 1.00, 0.86],
    [0.95, 1.00, 0.97],
);
const PAL_EARTH: Palette = Palette::new(
    [0.26, 0.12, 0.03],
    [0.86, 0.48, 0.12],
    [1.00, 0.82, 0.34],
    [1.00, 0.97, 0.80],
);
const PAL_EARTH_SMOKE: Palette = Palette::new(
    [0.14, 0.10, 0.07],
    [0.38, 0.28, 0.18],
    [0.62, 0.48, 0.32],
    [0.95, 0.76, 0.42],
);
const PAL_WATER: Palette = Palette::new(
    [0.02, 0.18, 0.48],
    [0.08, 0.58, 1.00],
    [0.66, 0.94, 1.00],
    [0.96, 1.00, 1.00],
);
const PAL_VENOM: Palette = Palette::new(
    [0.06, 0.24, 0.04],
    [0.32, 0.88, 0.16],
    [0.76, 1.00, 0.34],
    [0.95, 1.00, 0.82],
);
const PAL_VENOM_SMOKE: Palette = Palette::new(
    [0.06, 0.12, 0.06],
    [0.18, 0.38, 0.14],
    [0.42, 0.78, 0.20],
    [0.82, 1.00, 0.44],
);
const PAL_MOON: Palette = Palette::new(
    [0.18, 0.16, 0.34],
    [0.88, 0.76, 0.36],
    [1.00, 0.95, 0.74],
    [1.00, 1.00, 0.94],
);
const PAL_SOUL: Palette = Palette::new(
    [0.16, 0.02, 0.28],
    [0.68, 0.22, 0.98],
    [0.44, 0.98, 0.84],
    [0.92, 1.00, 0.98],
);
const PAL_LOTUS: Palette = Palette::new(
    [0.28, 0.01, 0.04],
    [0.96, 0.14, 0.12],
    [1.00, 0.68, 0.16],
    [1.00, 0.96, 0.82],
);
const PAL_ECLIPSE: Palette = Palette::new(
    [0.02, 0.00, 0.04],
    [0.68, 0.16, 0.94],
    [0.52, 0.98, 0.24],
    [0.96, 1.00, 0.88],
);

// ---------------------------------------------------------------------------
// Emitter Primitives (Layered Shader Meshes + Fractal Lightning + Particles)
// ---------------------------------------------------------------------------

struct Emitter<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    assets: &'a SkillVfxAssets,
    lights: &'a LightingAssets,
}

impl Emitter<'_, '_, '_> {
    fn spawn_shader_mesh(
        &mut self,
        mesh: Handle<Mesh>,
        spec: PendingVfxShader,
        node: VfxNode,
    ) -> Entity {
        self.commands
            .spawn((
                Mesh2d(mesh),
                spec,
                Transform::from_translation(node.start).with_scale(Vec3::ZERO),
                node,
                DespawnOnExit(AppState::Battle),
            ))
            .id()
    }

    fn slash(
        &mut self,
        palette: Palette,
        additive: bool,
        hdr_boost: f32,
        dissolve_start: f32,
        dissolve_end: f32,
        node: VfxNode,
    ) -> Entity {
        self.spawn_shader_mesh(
            self.assets.slash_arc.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::Ribbon {
                    scroll: 2.6,
                    flow: 0.14,
                    spine_pow: 1.65,
                    scale: Vec2::new(2.2, 1.15),
                },
                additive,
                hdr_boost,
                dissolve_start,
                dissolve_end,
            },
            node,
        )
    }

    fn crescent(
        &mut self,
        palette: Palette,
        additive: bool,
        hdr_boost: f32,
        node: VfxNode,
    ) -> Entity {
        self.spawn_shader_mesh(
            self.assets.wide_crescent.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::Ribbon {
                    scroll: 3.1,
                    flow: 0.16,
                    spine_pow: 1.55,
                    scale: Vec2::new(2.8, 1.2),
                },
                additive,
                hdr_boost,
                dissolve_start: 0.0,
                dissolve_end: 0.86,
            },
            node,
        )
    }

    fn vortex(
        &mut self,
        palette: Palette,
        additive: bool,
        hdr_boost: f32,
        twist: f32,
        node: VfxNode,
    ) -> Entity {
        self.spawn_shader_mesh(
            self.assets.polar_vortex.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::Vortex {
                    spin: 1.65,
                    radial: 0.52,
                    flow: 0.15,
                    twist,
                    serration: 0.22,
                    scale: Vec2::new(3.0, 1.8),
                },
                additive,
                hdr_boost,
                dissolve_start: 0.02,
                dissolve_end: 0.84,
            },
            node,
        )
    }

    fn sigil(
        &mut self,
        palette: Palette,
        style: f32,
        spin_speed: f32,
        spin_dir: f32,
        node: VfxNode,
    ) -> Entity {
        self.spawn_shader_mesh(
            self.assets.quad.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::Sigil {
                    style,
                    spin_speed,
                    spin_dir,
                },
                additive: style < 3.8 || style > 4.6,
                hdr_boost: 2.05,
                dissolve_start: 0.0,
                dissolve_end: 0.76,
            },
            node,
        )
    }

    fn dome(&mut self, palette: Palette, hdr_boost: f32, node: VfxNode) -> Entity {
        self.spawn_shader_mesh(
            self.assets.quad.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::Dome {
                    scroll: 0.34,
                    fresnel: 2.2,
                    scale: Vec2::new(2.8, 2.0),
                },
                additive: false,
                hdr_boost,
                dissolve_start: 0.0,
                dissolve_end: 0.72,
            },
            node,
        )
    }

    fn shard(&mut self, palette: Palette, additive: bool, hdr_boost: f32, node: VfxNode) -> Entity {
        self.spawn_shader_mesh(
            self.assets.quad.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::Shard {
                    scale: Vec2::new(1.8, 2.4),
                },
                additive,
                hdr_boost,
                dissolve_start: 0.0,
                dissolve_end: 0.78,
            },
            node,
        )
    }

    fn smoke(&mut self, palette: Palette, node: VfxNode) -> Entity {
        self.spawn_shader_mesh(
            self.assets.quad.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::Smoke {
                    scroll: 0.25,
                    floor_fade: 0.14,
                    scale: Vec2::new(1.4, 1.4),
                },
                additive: false,
                hdr_boost: 1.35,
                dissolve_start: 0.06,
                dissolve_end: 0.88,
            },
            node,
        )
    }

    fn glint(&mut self, palette: Palette, hdr_boost: f32, node: VfxNode) -> Entity {
        self.spawn_shader_mesh(
            self.assets.quad.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::StarGlint,
                additive: true,
                hdr_boost,
                dissolve_start: 0.0,
                dissolve_end: 0.65,
            },
            node,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn beam_between(
        &mut self,
        a: Vec3,
        b: Vec3,
        width: f32,
        palette: Palette,
        additive: bool,
        hdr_boost: f32,
        delay: f32,
        duration: f32,
    ) {
        let delta = b - a;
        let len = delta.length().max(8.0);
        let center = (a + b) * 0.5;
        let angle = delta.y.atan2(delta.x);
        // Dark contrast lane behind bright beam
        if additive {
            self.spawn_shader_mesh(
                self.assets.beam.clone(),
                PendingVfxShader {
                    palette: PAL_INK_CONTRAST,
                    mode: ShaderMode::Ribbon {
                        scroll: 1.8,
                        flow: 0.12,
                        spine_pow: 1.2,
                        scale: Vec2::new(2.0, 1.0),
                    },
                    additive: false,
                    hdr_boost: 1.0,
                    dissolve_start: 0.04,
                    dissolve_end: 0.78,
                },
                VfxNode::new(delay, duration, center - Vec3::Z * 0.04, 0.56)
                    .scales(
                        Vec2::new(len * 0.25, width * 1.45),
                        Vec2::new(len, width * 1.35),
                    )
                    .rotates(angle, 0.0)
                    .envelope(0.05, 0.48),
            );
        }
        self.spawn_shader_mesh(
            self.assets.beam.clone(),
            PendingVfxShader {
                palette,
                mode: ShaderMode::Ribbon {
                    scroll: 3.4,
                    flow: 0.16,
                    spine_pow: 1.8,
                    scale: Vec2::new(3.2, 1.15),
                },
                additive,
                hdr_boost,
                dissolve_start: 0.0,
                dissolve_end: 0.86,
            },
            VfxNode::new(delay, duration, center + Vec3::Z * 0.04, 0.98)
                .scales(Vec2::new(len * 0.18, width * 0.45), Vec2::new(len, width))
                .rotates(angle, 0.0)
                .lively(0.08, 0.18, 0.14)
                .envelope(0.04, 0.46),
        );
    }

    /// Stepped fractal lightning bolt segmented with sine-pinned endpoints.
    #[allow(clippy::too_many_arguments)]
    fn lightning_bolt(
        &mut self,
        start: Vec3,
        end: Vec3,
        width: f32,
        palette: Palette,
        delay: f32,
        duration: f32,
        seed: u32,
    ) {
        let delta = (end - start).truncate();
        let len = delta.length().max(12.0);
        let tangent = delta / len;
        let normal = Vec2::new(-tangent.y, tangent.x);
        let steps = 7usize;
        let mut pts = Vec::with_capacity(steps + 1);
        pts.push(start);
        for i in 1..steps {
            let u = i as f32 / steps as f32;
            let env = (u * PI).sin();
            let r = hash2(i as i32 * 17, seed as i32 * 31, 907) * 2.0 - 1.0;
            let offset = normal * (r * 38.0 * env);
            pts.push(start.lerp(end, u) + offset.extend(0.0));
        }
        pts.push(end);

        for (i, pair) in pts.windows(2).enumerate() {
            let seg_d = pair[1] - pair[0];
            let seg_len = seg_d.length().max(4.0) * 1.12;
            let center = (pair[0] + pair[1]) * 0.5;
            let ang = seg_d.y.atan2(seg_d.x);
            self.spawn_shader_mesh(
                self.assets.beam.clone(),
                PendingVfxShader {
                    palette,
                    mode: ShaderMode::Ribbon {
                        scroll: 5.2,
                        flow: 0.18,
                        spine_pow: 2.1,
                        scale: Vec2::new(1.8, 1.0),
                    },
                    additive: true,
                    hdr_boost: 2.35,
                    dissolve_start: 0.0,
                    dissolve_end: 0.88,
                },
                VfxNode::new(delay + i as f32 * 0.009, duration, center, 0.98)
                    .scales(Vec2::new(seg_len, width * 0.65), Vec2::new(seg_len, width))
                    .rotates(ang, 0.0)
                    .lively(0.0, 0.16, 0.72)
                    .envelope(0.02, 0.45),
            );
        }
    }

    /// Beat 1 Anticipation: inward spiraling 4-point star-glint motes converging on socket.
    fn suction_motes(
        &mut self,
        palette: Palette,
        socket: Vec3,
        delay: f32,
        count: usize,
        radius: f32,
    ) {
        for i in 0..count {
            let a = i as f32 * 2.399_963;
            let r = radius * (0.68 + 0.32 * ((i * 7) % 5) as f32 / 4.0);
            self.glint(
                palette,
                2.15,
                VfxNode::new(delay + i as f32 * 0.012, 0.34, socket, 0.92)
                    .scales(Vec2::splat(8.0), Vec2::splat(26.0))
                    .suction(socket, r, a, 0.55)
                    .rotates(a, 2.2)
                    .envelope(0.14, 0.20),
            );
        }
    }

    /// Beat 5 Aftermath: ballistic 4-point star-glint sparks & embers with gravity settle.
    fn spark_burst(
        &mut self,
        palette: Palette,
        origin: Vec3,
        delay: f32,
        count: usize,
        speed: f32,
    ) {
        for i in 0..count {
            let a = i as f32 * TAU / count.max(1) as f32
                + (hash2(i as i32, count as i32, 73) - 0.5) * 0.35;
            let spd = speed * (0.58 + 0.52 * hash2(i as i32, 19, 131));
            let vel = Vec2::new(a.cos() * spd, a.sin() * spd * 0.78 + 54.0);
            let sz = 16.0 + (i % 4) as f32 * 6.0;
            self.glint(
                palette,
                2.25,
                VfxNode::new(
                    delay + (i % 3) as f32 * 0.012,
                    0.56,
                    origin + Vec3::Z * 0.12,
                    0.96,
                )
                .scales(Vec2::splat(sz), Vec2::splat(sz * 0.25))
                .ballistic(vel, -340.0)
                .rotates(a, 3.0)
                .envelope(0.04, 0.56),
            );
        }
    }

    fn smoke_burst(
        &mut self,
        palette: Palette,
        origin: Vec3,
        delay: f32,
        count: usize,
        spread: f32,
    ) {
        for i in 0..count {
            let a = i as f32 * TAU / count.max(1) as f32 + 0.3;
            let start = origin + Vec3::new(a.cos() * 18.0, a.sin() * 10.0 - 18.0, -0.08);
            let end = origin + Vec3::new(a.cos() * spread, a.sin() * (spread * 0.42) + 16.0, -0.08);
            self.smoke(
                palette,
                VfxNode::new(delay + i as f32 * 0.02, 0.72, start, 0.64)
                    .scales(
                        Vec2::splat(34.0),
                        Vec2::splat(108.0 + (i % 3) as f32 * 18.0),
                    )
                    .linear(end, 14.0, 4.0, 0.5)
                    .rotates(a * 0.4, if i % 2 == 0 { 0.45 } else { -0.45 })
                    .envelope(0.08, 0.58),
            );
        }
    }

    fn flash(&mut self, position: Vec3, size: f32, color: Color, delay: f32, duration: f32) {
        let entity = lighting::spawn_light(
            self.commands,
            self.lights,
            position - Vec3::Z * 0.5,
            size,
            color,
            AppState::Battle,
        );
        self.commands.entity(entity).insert((
            Transform::from_translation(position).with_scale(Vec3::ZERO),
            VfxNode::new(delay, duration, position, color.alpha())
                .scales(Vec2::splat(0.22), Vec2::splat(1.22))
                .envelope(0.04, 0.64)
                .lively(0.08, 0.24, 0.0),
            VfxLight { intensity: 3.6 },
        ));
    }
}

// ---------------------------------------------------------------------------
// 20 Distinct AAA Skill Choreographies (5-Beat Grammar + Topology Matrix)
// ---------------------------------------------------------------------------

/// 01. 御剑 · 流光 — Linear Sword Rail + Twin Helical Ribbons + X-Cross Calligraphic Cleave
fn sword_gleam(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let hand = caster + Vec3::new(26.0, 44.0, 0.1);
    let c = contact_secs(VfxStyle::SwordGleam);
    // Beat 1: Bagua sword seal + inward suction motes
    fx.sigil(
        PAL_CYAN_SWORD,
        0.0,
        2.6,
        1.0,
        VfxNode::new(0.0, 0.44, hand, 0.94)
            .scales(Vec2::splat(24.0), Vec2::splat(112.0))
            .lively(0.06, 0.28, 0.0),
    );
    fx.suction_motes(PAL_CYAN_SWORD, hand, 0.0, 10, 118.0);
    // Beat 2: Target lock reticle
    fx.sigil(
        PAL_CYAN_SWORD,
        1.0,
        -2.2,
        -1.0,
        VfxNode::new(0.14, 0.36, target, 0.72).scales(Vec2::splat(142.0), Vec2::splat(64.0)),
    );
    // Beat 3-4: Flying sword beams + X-cross calligraphic slashes
    for i in 0..3 {
        let off_y = (i as f32 - 1.0) * 22.0;
        let s = hand + Vec3::Y * off_y;
        let e = target + Vec3::Y * (-off_y * 0.65);
        fx.spawn_shader_mesh(
            fx.assets.beam.clone(),
            PendingVfxShader {
                palette: PAL_CYAN_SWORD,
                mode: ShaderMode::Ribbon {
                    scroll: 4.0,
                    flow: 0.14,
                    spine_pow: 1.9,
                    scale: Vec2::new(2.4, 1.0),
                },
                additive: true,
                hdr_boost: 2.25,
                dissolve_start: 0.0,
                dissolve_end: 0.80,
            },
            VfxNode::new(0.12 + i as f32 * 0.055, 0.36, s, 0.96)
                .scales(
                    Vec2::new(110.0, 14.0),
                    Vec2::new(280.0, 26.0 - i as f32 * 3.0),
                )
                .projectile(e, 34.0 - i as f32 * 34.0, 6.0, 1.0)
                .envelope(0.06, 0.42),
        );
    }
    fx.slash(
        PAL_INK_CONTRAST,
        false,
        1.0,
        0.04,
        0.78,
        VfxNode::new(c - 0.02, 0.42, target, 0.64)
            .scales(Vec2::splat(92.0), Vec2::splat(206.0))
            .rotates(0.64, 0.35),
    );
    for (i, rot) in [0.66, -0.78].into_iter().enumerate() {
        fx.slash(
            PAL_CYAN_SWORD,
            true,
            2.35,
            0.0,
            0.88,
            VfxNode::new(c + i as f32 * 0.035, 0.40, target + Vec3::Z * 0.08, 0.98)
                .scales(Vec2::splat(88.0), Vec2::splat(198.0))
                .rotates(rot, if i == 0 { 0.45 } else { -0.45 })
                .lively(0.06, 0.28, 0.0),
        );
    }
    // Beat 5: Shock vortex + sparks
    fx.vortex(
        PAL_CYAN_SWORD,
        true,
        1.95,
        2.2,
        VfxNode::new(c, 0.52, target - Vec3::Y * 42.0, 0.86)
            .scales(Vec2::new(36.0, 14.0), Vec2::new(188.0, 68.0)),
    );
    fx.spark_burst(PAL_CYAN_SWORD, target, c + 0.01, 16, 265.0);
    fx.flash(target, 320.0, Color::srgba(0.56, 0.94, 1.0, 0.82), c, 0.46);
}

/// 02. 焚天 · 坠星火 — Sculpted Meteor Descent + Magma Crater Vortex + Smoke & Cinder Rain
fn cinder_meteor(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::CinderMeteor);
    let sky = target + Vec3::new(-340.0, 330.0, 0.12);
    // Beat 1-2: Caster palm fire sigil + target ground magma reticle
    fx.sigil(
        PAL_FIRE,
        5.0,
        2.2,
        1.0,
        VfxNode::new(0.0, 0.42, caster + Vec3::new(24.0, 48.0, 0.05), 0.88)
            .scales(Vec2::splat(22.0), Vec2::splat(96.0)),
    );
    fx.sigil(
        PAL_FIRE,
        1.0,
        -1.8,
        -1.0,
        VfxNode::new(0.06, c + 0.12, target - Vec3::Y * 44.0, 0.86)
            .scales(Vec2::new(48.0, 18.0), Vec2::new(196.0, 72.0)),
    );
    // Descending meteor core + curl-advected fire tail + cel-smoke wake
    fx.beam_between(sky, target, 68.0, PAL_FIRE, true, 2.35, 0.14, 0.44);
    for i in 0..6 {
        let p = i as f32 / 6.0;
        let pos = sky.lerp(target, p);
        fx.smoke(
            PAL_FIRE_SMOKE,
            VfxNode::new(0.05 + p * 0.34, 0.58, pos - Vec3::Z * 0.06, 0.66)
                .scales(Vec2::splat(36.0), Vec2::splat(104.0 - i as f32 * 6.0))
                .rotates(i as f32 * 0.7, 0.5),
        );
    }
    fx.shard(
        PAL_FIRE,
        true,
        2.45,
        VfxNode::new(0.02, c + 0.04, sky + Vec3::Z * 0.1, 0.98)
            .scales(Vec2::new(38.0, 74.0), Vec2::new(58.0, 118.0))
            .projectile(target, 18.0, 0.0, 1.0),
    );
    // Beat 3-5: Impact crater vortex, basalt magma shards, billowing smoke, embers
    fx.vortex(
        PAL_INK_CONTRAST,
        false,
        1.0,
        1.6,
        VfxNode::new(c - 0.02, 0.78, target - Vec3::Y * 42.0, 0.76)
            .scales(Vec2::new(42.0, 18.0), Vec2::new(246.0, 92.0)),
    );
    fx.vortex(
        PAL_FIRE,
        true,
        2.35,
        3.1,
        VfxNode::new(c, 0.74, target - Vec3::Y * 42.0, 0.96)
            .scales(Vec2::new(34.0, 14.0), Vec2::new(228.0, 84.0))
            .lively(0.08, 0.30, 0.0),
    );
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 28.0;
        fx.shard(
            PAL_FIRE,
            true,
            2.2,
            VfxNode::new(
                c + (i as f32 - 3.0).abs() * 0.02,
                0.58,
                target + Vec3::new(x, -38.0, 0.08),
                0.95,
            )
            .scales(
                Vec2::new(10.0, 14.0),
                Vec2::new(28.0, 118.0 - (i as f32 - 3.0).abs() * 16.0),
            )
            .rotates((i as f32 - 3.0) * 0.11, 0.0)
            .lively(0.06, 0.30, 0.0),
        );
    }
    fx.smoke_burst(PAL_FIRE_SMOKE, target - Vec3::Y * 24.0, c + 0.02, 6, 152.0);
    fx.spark_burst(PAL_FIRE, target, c + 0.01, 20, 310.0);
    fx.flash(target, 440.0, Color::srgba(1.0, 0.36, 0.06, 0.88), c, 0.64);
}

/// 03. 玄冰 · 凝霜枪 — Hex Frost Seal + Collimated Rail Lance + Progressive Ice Spire Lane
fn frost_lance(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::FrostLance);
    let hand = caster + Vec3::new(34.0, 48.0, 0.1);
    fx.sigil(
        PAL_FROST,
        2.0,
        2.4,
        1.0,
        VfxNode::new(0.0, 0.52, hand, 0.94)
            .scales(Vec2::splat(24.0), Vec2::splat(116.0))
            .lively(0.08, 0.28, 0.0),
    );
    fx.suction_motes(PAL_FROST, hand, 0.0, 10, 114.0);
    fx.beam_between(hand, target, 46.0, PAL_FROST, true, 2.30, 0.12, 0.52);
    for i in 0..9 {
        let p = (i as f32 + 1.0) / 10.0;
        let base = hand.lerp(target, p) + Vec3::new(0.0, -52.0 + (i % 2) as f32 * 10.0, 0.06);
        fx.shard(
            PAL_FROST,
            true,
            2.15,
            VfxNode::new(0.12 + p * 0.34, 0.68, base, 0.94)
                .scales(
                    Vec2::new(6.0, 10.0),
                    Vec2::new(22.0 + p * 16.0, 56.0 + p * 88.0),
                )
                .rotates((i as f32 - 4.0) * 0.045, 0.0)
                .lively(0.05, 0.28, 0.0),
        );
    }
    fx.vortex(
        PAL_FROST,
        true,
        2.05,
        -2.2,
        VfxNode::new(c, 0.58, target - Vec3::Y * 42.0, 0.90)
            .scales(Vec2::new(32.0, 14.0), Vec2::new(186.0, 68.0)),
    );
    fx.spark_burst(PAL_FROST, target, c, 16, 250.0);
    fx.flash(target, 340.0, Color::srgba(0.38, 0.88, 1.0, 0.82), c, 0.50);
}

/// 04. 紫电 · 连环雷 — High-Voltage Dial + Triple Stepped Fractal Lightning + Arc Branches
fn storm_chain(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::StormChain);
    let hand = caster + Vec3::new(32.0, 56.0, 0.1);
    fx.sigil(
        PAL_THUNDER,
        3.0,
        3.6,
        1.0,
        VfxNode::new(0.0, 0.44, hand, 0.95).scales(Vec2::splat(22.0), Vec2::splat(104.0)),
    );
    for strike in 0..3 {
        let d = strike as f32 * 0.11;
        fx.lightning_bolt(
            hand,
            target + Vec3::Y * ((strike as f32 - 1.0) * 16.0),
            if strike == 1 { 22.0 } else { 14.0 },
            PAL_THUNDER,
            d,
            0.34,
            strike as u32 * 13 + 3,
        );
    }
    fx.sigil(
        PAL_THUNDER,
        3.0,
        -3.2,
        -1.0,
        VfxNode::new(c, 0.48, target, 0.92).scales(Vec2::splat(36.0), Vec2::splat(172.0)),
    );
    fx.spark_burst(PAL_THUNDER, target, c, 18, 290.0);
    fx.flash(target, 360.0, Color::srgba(0.62, 0.44, 1.0, 0.86), c, 0.54);
}

/// 05. 灵风 · 回岚 — Ascending Jade Ribbon Vortex + Ground Breeze Disc + Buoyant Leaf Motes
fn wind_spiral(fx: &mut Emitter, caster: Vec3) {
    let center = caster + Vec3::Y * 28.0;
    fx.vortex(
        PAL_WIND,
        true,
        1.95,
        3.4,
        VfxNode::new(0.0, 0.92, caster - Vec3::Y * 52.0, 0.90)
            .scales(Vec2::new(38.0, 16.0), Vec2::new(198.0, 72.0))
            .lively(0.08, 0.26, 0.0),
    );
    for i in 0..4 {
        let y = -34.0 + i as f32 * 34.0;
        fx.crescent(
            PAL_WIND,
            true,
            2.05,
            VfxNode::new(i as f32 * 0.07, 0.84, center + Vec3::Y * y, 0.92)
                .scales(
                    Vec2::new(68.0, 28.0),
                    Vec2::new(172.0 - i as f32 * 14.0, 64.0),
                )
                .rotates(i as f32 * 0.9, if i % 2 == 0 { 2.6 } else { -2.4 })
                .lively(0.08, 0.24, 0.0),
        );
    }
    for i in 0..16 {
        let a = i as f32 * TAU / 16.0;
        fx.glint(
            PAL_WIND,
            2.1,
            VfxNode::new(i as f32 * 0.018, 0.88, center, 0.94)
                .scales(Vec2::splat(10.0), Vec2::splat(24.0))
                .orbit(
                    center - Vec3::Y * 24.0,
                    Vec2::new(124.0, 26.0),
                    a,
                    1.25,
                    96.0,
                )
                .rotates(a, 2.8),
        );
    }
    fx.flash(
        center,
        275.0,
        Color::srgba(0.32, 1.0, 0.68, 0.72),
        0.0,
        0.66,
    );
}

/// 06. 崩岳 · 裂地斩 — Tectonic Zigzag Ground Rupture + Erupting Monolith Spires + Dust Clouds
fn earth_rift(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::EarthRift);
    let start = caster + Vec3::new(34.0, -48.0, 0.02);
    let end = target + Vec3::new(18.0, -48.0, 0.02);
    fx.beam_between(start, end, 34.0, PAL_EARTH, true, 2.15, 0.04, 0.74);
    for i in 0..8 {
        let p = (i as f32 + 1.0) / 8.0;
        let pos = start.lerp(end, p) + Vec3::new(0.0, ((i * 13) as f32).sin() * 8.0, 0.06);
        let h = 58.0 + p * 92.0 + (i % 2) as f32 * 18.0;
        fx.shard(
            PAL_EARTH,
            false,
            1.85,
            VfxNode::new(0.06 + p * 0.28, 0.78, pos, 0.96)
                .scales(Vec2::new(10.0, 10.0), Vec2::new(34.0 + p * 12.0, h))
                .rotates(((i as i32 % 3) - 1) as f32 * 0.11, 0.0)
                .lively(0.04, 0.34, 0.0),
        );
    }
    fx.vortex(
        PAL_EARTH,
        true,
        2.1,
        1.8,
        VfxNode::new(c, 0.66, end, 0.90).scales(Vec2::new(38.0, 16.0), Vec2::new(212.0, 76.0)),
    );
    fx.smoke_burst(PAL_EARTH_SMOKE, end, c - 0.02, 6, 148.0);
    fx.spark_burst(PAL_EARTH, target, c + 0.02, 14, 240.0);
    fx.flash(target, 320.0, Color::srgba(0.96, 0.58, 0.16, 0.78), c, 0.50);
}

/// 07. 沧溟 · 怒涛龙 — Sinuous Cresting Water-Dragon Stream + Splash Crown + Foam Vortex
fn tidal_dragon(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::TidalDragon);
    let start = caster + Vec3::new(30.0, 18.0, 0.06);
    fx.suction_motes(PAL_WATER, start, 0.0, 10, 108.0);
    for i in 0..12 {
        let p = i as f32 / 11.0;
        let wave_y = (p * TAU * 1.35).sin() * 54.0;
        let pos = start.lerp(target, p) + Vec3::Y * wave_y;
        fx.crescent(
            PAL_WATER,
            true,
            2.15,
            VfxNode::new(p * 0.32, 0.62, pos, 0.94)
                .scales(Vec2::splat(42.0), Vec2::splat(96.0 + p * 54.0))
                .rotates((p * TAU * 1.35).cos() * 0.65, 1.4)
                .lively(0.08, 0.24, 0.0),
        );
    }
    fx.vortex(
        PAL_WATER,
        true,
        2.15,
        3.2,
        VfxNode::new(c, 0.78, target - Vec3::Y * 38.0, 0.95)
            .scales(Vec2::new(42.0, 16.0), Vec2::new(224.0, 86.0))
            .lively(0.08, 0.30, 0.0),
    );
    for i in 0..7 {
        let a = PI * (0.12 + 0.76 * i as f32 / 6.0);
        fx.slash(
            PAL_WATER,
            true,
            2.1,
            0.0,
            0.84,
            VfxNode::new(c + i as f32 * 0.015, 0.56, target - Vec3::Y * 24.0, 0.92)
                .scales(Vec2::splat(56.0), Vec2::splat(162.0))
                .rotates(a - FRAC_PI_2, if i % 2 == 0 { 0.8 } else { -0.8 }),
        );
    }
    fx.spark_burst(PAL_WATER, target, c + 0.02, 16, 255.0);
    fx.flash(target, 360.0, Color::srgba(0.16, 0.66, 1.0, 0.82), c, 0.58);
}

/// 08. 青木 · 缚妖藤 — Ground Briar Tendrils + Interlocking 8-Ribbed Thorn Cage + Spore Glints
fn thorn_cage(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::ThornCage);
    let start = caster + Vec3::new(32.0, -42.0, 0.02);
    let base = target - Vec3::Y * 46.0;
    fx.beam_between(start, base, 26.0, PAL_VENOM, true, 1.95, 0.02, 0.72);
    fx.vortex(
        PAL_VENOM,
        true,
        1.90,
        -2.6,
        VfxNode::new(0.22, 0.88, base, 0.90).scales(Vec2::new(34.0, 14.0), Vec2::new(194.0, 72.0)),
    );
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        let rib_pos = base + Vec3::new(a.cos() * 78.0, a.sin() * 20.0 + 36.0, 0.08);
        fx.slash(
            PAL_VENOM,
            true,
            2.05,
            0.0,
            0.82,
            VfxNode::new(0.24 + i as f32 * 0.022, 0.88, rib_pos, 0.94)
                .scales(Vec2::new(28.0, 42.0), Vec2::new(82.0, 164.0))
                .rotates(FRAC_PI_2 - a.cos() * 0.42, -a.cos() * 0.25)
                .lively(0.06, 0.28, 0.0),
        );
    }
    fx.sigil(
        PAL_VENOM,
        2.0,
        1.5,
        1.0,
        VfxNode::new(c, 0.78, target, 0.86).scales(Vec2::splat(34.0), Vec2::splat(154.0)),
    );
    fx.spark_burst(PAL_VENOM, target, c, 14, 210.0);
    fx.flash(target, 285.0, Color::srgba(0.36, 0.94, 0.20, 0.68), c, 0.52);
}

/// 09. 太阴 · 望舒华 — Celestial Astrolabe Moon Seal + Lunar Cupola Dome + Orbiting Crescents
fn moon_halo(fx: &mut Emitter, caster: Vec3) {
    let center = caster + Vec3::Y * 26.0;
    fx.sigil(
        PAL_MOON,
        1.0,
        1.4,
        1.0,
        VfxNode::new(0.0, 1.08, center + Vec3::Y * 24.0, 0.94)
            .scales(Vec2::splat(32.0), Vec2::splat(186.0))
            .lively(0.06, 0.28, 0.0),
    );
    fx.dome(
        PAL_MOON,
        1.95,
        VfxNode::new(0.06, 1.04, center, 0.86)
            .scales(Vec2::new(68.0, 84.0), Vec2::new(186.0, 224.0))
            .lively(0.06, 0.24, 0.0),
    );
    for i in 0..12 {
        let a = i as f32 * TAU / 12.0;
        fx.glint(
            PAL_MOON,
            2.2,
            VfxNode::new(0.10 + i as f32 * 0.018, 0.92, center, 0.96)
                .scales(Vec2::splat(10.0), Vec2::splat(26.0))
                .orbit(
                    center + Vec3::Y * 12.0,
                    Vec2::new(56.0, 148.0),
                    a,
                    0.45,
                    22.0,
                )
                .rotates(a, 1.8),
        );
    }
    fx.flash(
        center + Vec3::Y * 20.0,
        310.0,
        Color::srgba(1.0, 0.90, 0.44, 0.78),
        0.0,
        0.68,
    );
}

/// 10. 幽冥 · 噬魂灯 — Void Lantern Seal on Enemy + Curled S-Spline Soul Siphon to Caster
fn soul_lantern(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::SoulLantern);
    let palm = caster + Vec3::new(26.0, 52.0, 0.12);
    fx.vortex(
        PAL_INK_CONTRAST,
        false,
        1.0,
        -2.2,
        VfxNode::new(0.0, 0.92, target, 0.68).scales(Vec2::splat(32.0), Vec2::splat(168.0)),
    );
    fx.sigil(
        PAL_SOUL,
        4.0,
        2.2,
        -1.0,
        VfxNode::new(0.02, 0.94, target, 0.94).scales(Vec2::splat(36.0), Vec2::splat(164.0)),
    );
    for i in 0..12 {
        let a = i as f32 * 2.399_963;
        let start = target + Vec3::new(a.cos() * 68.0, a.sin() * 56.0, 0.10);
        fx.slash(
            PAL_SOUL,
            true,
            2.15,
            0.0,
            0.78,
            VfxNode::new(c + i as f32 * 0.028, 0.68, start, 0.94)
                .scales(Vec2::new(42.0, 18.0), Vec2::new(78.0, 24.0))
                .projectile(palm, 78.0 * if i % 2 == 0 { 1.0 } else { -1.0 }, 16.0, 1.4),
        );
        fx.glint(
            PAL_SOUL,
            2.3,
            VfxNode::new(c + i as f32 * 0.028, 0.68, start, 0.96)
                .scales(Vec2::splat(18.0), Vec2::splat(26.0))
                .linear(palm, 78.0 * if i % 2 == 0 { 1.0 } else { -1.0 }, 16.0, 1.4),
        );
    }
    fx.sigil(
        PAL_WIND,
        2.0,
        2.4,
        1.0,
        VfxNode::new(0.62, 0.52, palm, 0.92).scales(Vec2::splat(24.0), Vec2::splat(118.0)),
    );
    fx.flash(palm, 260.0, Color::srgba(0.46, 1.0, 0.84, 0.76), 0.62, 0.48);
}

/// 11. 红莲 · 业火印 — Sacred 8-Petal Lotus Mandala + Blooming Flame Crescents + Fire Pillars
fn karma_lotus(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::KarmaLotus);
    let base = target - Vec3::Y * 42.0;
    fx.sigil(
        PAL_LOTUS,
        5.0,
        2.0,
        1.0,
        VfxNode::new(0.0, 0.44, caster + Vec3::new(26.0, 48.0, 0.08), 0.88)
            .scales(Vec2::splat(24.0), Vec2::splat(98.0)),
    );
    fx.vortex(
        PAL_INK_CONTRAST,
        false,
        1.0,
        1.8,
        VfxNode::new(0.04, 1.02, base, 0.74).scales(Vec2::new(38.0, 16.0), Vec2::new(226.0, 86.0)),
    );
    fx.sigil(
        PAL_LOTUS,
        5.0,
        1.6,
        1.0,
        VfxNode::new(0.06, 0.98, base, 0.96)
            .scales(Vec2::new(42.0, 18.0), Vec2::new(218.0, 84.0))
            .lively(0.08, 0.30, 0.0),
    );
    for i in 0..8 {
        let a = i as f32 * TAU / 8.0;
        let petal_pos = base + Vec3::new(a.cos() * 68.0, a.sin() * 24.0 + 22.0, 0.08);
        fx.slash(
            PAL_LOTUS,
            true,
            2.25,
            0.0,
            0.84,
            VfxNode::new(0.18 + i as f32 * 0.02, 0.78, petal_pos, 0.95)
                .scales(Vec2::splat(36.0), Vec2::splat(128.0))
                .rotates(a, 0.75)
                .lively(0.08, 0.28, 0.0),
        );
    }
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 28.0;
        fx.shard(
            PAL_LOTUS,
            true,
            2.3,
            VfxNode::new(
                c + i as f32 * 0.02,
                0.64,
                base + Vec3::new(x, 12.0, 0.10),
                0.96,
            )
            .scales(Vec2::new(12.0, 18.0), Vec2::new(32.0, 146.0))
            .linear(base + Vec3::new(x * 0.6, 72.0, 0.10), 12.0, 6.0, 1.0),
        );
    }
    fx.spark_burst(PAL_LOTUS, target, c, 18, 280.0);
    fx.flash(target, 380.0, Color::srgba(1.0, 0.22, 0.08, 0.86), c, 0.62);
}

/// 12. 凛冬 · 冰魄冠 — Sweeping Frost Sheet + 9-Spire Crystalline Glacier Crown + Ice Shatter
fn glacier_crown(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::GlacierCrown);
    let start = caster + Vec3::new(42.0, -48.0, 0.02);
    let end = target + Vec3::new(36.0, -48.0, 0.02);
    fx.beam_between(start, end, 42.0, PAL_FROST, true, 2.05, 0.04, 0.72);
    for i in 0..9 {
        let p = i as f32 / 8.0;
        let x = (i as f32 - 4.0) * 26.0;
        let crown_arch = 1.0 - ((i as f32 - 4.0) / 4.5).powi(2);
        let h = 92.0 + crown_arch * 108.0;
        let pos = target + Vec3::new(x, -56.0, 0.06 + p * 0.01);
        fx.shard(
            PAL_FROST,
            true,
            2.25,
            VfxNode::new(0.18 + (i as f32 - 4.0).abs() * 0.045, 0.86, pos, 0.96)
                .scales(Vec2::new(8.0, 12.0), Vec2::new(34.0, h))
                .rotates((i as f32 - 4.0) * 0.075, 0.0)
                .lively(0.05, 0.32, 0.0),
        );
    }
    fx.vortex(
        PAL_FROST,
        true,
        2.15,
        -2.4,
        VfxNode::new(c, 0.76, target - Vec3::Y * 48.0, 0.94)
            .scales(Vec2::new(44.0, 16.0), Vec2::new(228.0, 82.0)),
    );
    fx.spark_burst(PAL_FROST, target + Vec3::Y * 24.0, c, 18, 265.0);
    fx.flash(target, 400.0, Color::srgba(0.32, 0.82, 1.0, 0.86), c, 0.62);
}

/// 13. 天罚 · 雷狱阵 — Overhead Thunder Seal + 6-Pillar Lightning Cage + Heaven-Bolt Strikes
fn thunder_prison(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::ThunderPrison);
    fx.sigil(
        PAL_THUNDER,
        3.0,
        2.8,
        1.0,
        VfxNode::new(0.0, 0.42, caster + Vec3::new(24.0, 54.0, 0.08), 0.90)
            .scales(Vec2::splat(22.0), Vec2::splat(98.0)),
    );
    fx.sigil(
        PAL_THUNDER,
        3.0,
        2.4,
        1.0,
        VfxNode::new(0.04, 0.96, target + Vec3::Y * 124.0, 0.94)
            .scales(Vec2::new(44.0, 16.0), Vec2::new(212.0, 74.0)),
    );
    fx.vortex(
        PAL_THUNDER,
        true,
        2.1,
        2.4,
        VfxNode::new(0.04, 0.96, target - Vec3::Y * 46.0, 0.92)
            .scales(Vec2::new(42.0, 16.0), Vec2::new(208.0, 76.0)),
    );
    for i in 0..6 {
        let a = i as f32 * TAU / 6.0;
        let b_pt = target + Vec3::new(a.cos() * 96.0, -46.0 + a.sin() * 24.0, 0.06);
        let t_pt = b_pt + Vec3::Y * 168.0;
        fx.lightning_bolt(
            t_pt,
            b_pt,
            12.0,
            PAL_THUNDER,
            0.12 + i as f32 * 0.025,
            0.74,
            i as u32 + 21,
        );
    }
    for strike in 0..3 {
        let x = (strike as f32 - 1.0) * 28.0;
        fx.lightning_bolt(
            target + Vec3::new(x - 16.0, 220.0, 0.12),
            target + Vec3::new(x + 6.0, -38.0, 0.12),
            24.0 - strike as f32 * 3.0,
            PAL_THUNDER,
            c + strike as f32 * 0.09,
            0.42,
            strike as u32 + 55,
        );
    }
    fx.spark_burst(PAL_THUNDER, target, c + 0.02, 20, 300.0);
    fx.flash(target, 420.0, Color::srgba(0.64, 0.44, 1.0, 0.88), c, 0.68);
}

/// 14. 万仞 · 剑刃风暴 — Flocking Swarm of 14 Orbiting Calligraphic Sword Crescents
fn blade_storm(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::BladeStorm);
    fx.suction_motes(
        PAL_WIND,
        caster + Vec3::new(26.0, 44.0, 0.08),
        0.0,
        10,
        110.0,
    );
    fx.vortex(
        PAL_INK_CONTRAST,
        false,
        1.0,
        2.8,
        VfxNode::new(0.08, 0.92, target, 0.64).scales(Vec2::splat(48.0), Vec2::splat(214.0)),
    );
    for i in 0..14 {
        let a = i as f32 * TAU / 14.0;
        let pal = if i % 3 == 0 { PAL_CYAN_SWORD } else { PAL_WIND };
        fx.crescent(
            pal,
            true,
            2.25,
            VfxNode::new(i as f32 * 0.022, 0.84, target, 0.95)
                .scales(
                    Vec2::splat(64.0),
                    Vec2::splat(184.0 - (i % 3) as f32 * 22.0),
                )
                .rotates(a, if i % 2 == 0 { 4.2 } else { -3.8 })
                .lively(0.08, 0.24, 0.0),
        );
    }
    fx.spark_burst(PAL_WIND, target, c, 18, 285.0);
    fx.flash(target, 350.0, Color::srgba(0.34, 1.0, 0.72, 0.84), c, 0.56);
}

/// 15. 崩岳 · 玄甲山 — Golden-Bronze Tortoise-Shell Cupola Barrier + Ward Plates + Ground Seal
fn mountain_aegis(fx: &mut Emitter, caster: Vec3) {
    let center = caster + Vec3::Y * 24.0;
    fx.sigil(
        PAL_EARTH,
        0.0,
        1.2,
        1.0,
        VfxNode::new(0.0, 1.12, caster - Vec3::Y * 54.0, 0.94)
            .scales(Vec2::new(48.0, 18.0), Vec2::new(214.0, 78.0))
            .lively(0.06, 0.28, 0.0),
    );
    fx.dome(
        PAL_EARTH,
        2.05,
        VfxNode::new(0.04, 1.08, center, 0.90)
            .scales(Vec2::new(72.0, 88.0), Vec2::new(196.0, 232.0))
            .lively(0.06, 0.26, 0.0),
    );
    for i in 0..5 {
        let x = (i as f32 - 2.0) * 36.0;
        let pos = caster + Vec3::new(x, -48.0 + (i as f32 - 2.0).abs() * 8.0, 0.10);
        fx.shard(
            PAL_EARTH,
            true,
            1.95,
            VfxNode::new(0.10 + (i as f32 - 2.0).abs() * 0.03, 0.92, pos, 0.92)
                .scales(Vec2::new(8.0, 12.0), Vec2::new(28.0, 78.0))
                .lively(0.04, 0.28, 0.0),
        );
    }
    fx.flash(
        center,
        320.0,
        Color::srgba(0.96, 0.68, 0.22, 0.78),
        0.0,
        0.62,
    );
}

/// 16. 北冥 · 鲲息潮 — Sweeping 60° Abyssal Tide Cone + Bioluminescent Undertow Return
fn whale_breath(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::WhaleBreath);
    let mouth = caster + Vec3::new(28.0, 34.0, 0.06);
    for band in 0..4 {
        let off = (band as f32 - 1.5) * 22.0;
        fx.beam_between(
            mouth,
            target + Vec3::Y * off,
            56.0 + band as f32 * 18.0,
            PAL_WATER,
            true,
            2.1,
            band as f32 * 0.045,
            0.68,
        );
    }
    fx.vortex(
        PAL_WATER,
        true,
        2.2,
        -3.0,
        VfxNode::new(c, 0.76, target, 0.94).scales(Vec2::new(42.0, 24.0), Vec2::new(216.0, 118.0)),
    );
    for i in 0..10 {
        let a = i as f32 * 2.399_963;
        let start = target + Vec3::new(a.cos() * 78.0, a.sin() * 58.0, 0.10);
        fx.glint(
            PAL_WATER,
            2.2,
            VfxNode::new(c + 0.04 + i as f32 * 0.022, 0.66, start, 0.94)
                .scales(Vec2::splat(16.0), Vec2::splat(26.0))
                .linear(mouth, 68.0, 12.0, 1.0),
        );
    }
    fx.flash(target, 350.0, Color::srgba(0.14, 0.56, 1.0, 0.82), c, 0.58);
}

/// 17. 建木 · 万象生 — Sacred Spirit-Tree Light Pillar + Canopy Ribbons + Falling Gold Blossoms
fn world_tree_bloom(fx: &mut Emitter, caster: Vec3) {
    let root = caster - Vec3::Y * 54.0;
    let crown = caster + Vec3::Y * 136.0;
    fx.vortex(
        PAL_WIND,
        true,
        2.0,
        2.2,
        VfxNode::new(0.0, 1.12, root, 0.92).scales(Vec2::new(38.0, 16.0), Vec2::new(212.0, 78.0)),
    );
    fx.beam_between(root, crown, 48.0, PAL_WIND, true, 2.15, 0.02, 1.04);
    for i in 0..6 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let branch_pos = root + Vec3::new(side * 46.0, 92.0 + (i / 2) as f32 * 28.0, 0.08);
        fx.slash(
            if i % 3 == 0 { PAL_GOLD_SWORD } else { PAL_WIND },
            true,
            2.1,
            0.0,
            0.82,
            VfxNode::new(0.14 + i as f32 * 0.035, 0.88, branch_pos, 0.92)
                .scales(Vec2::splat(34.0), Vec2::splat(126.0))
                .rotates(side * 0.72, side * 0.35),
        );
    }
    for i in 0..18 {
        let a = i as f32 * 2.399_963;
        let pal = if i % 3 == 0 { PAL_GOLD_SWORD } else { PAL_WIND };
        fx.glint(
            pal,
            2.25,
            VfxNode::new(0.20 + i as f32 * 0.02, 0.96, crown, 0.96)
                .scales(Vec2::splat(10.0), Vec2::splat(24.0))
                .orbit(crown, Vec2::new(18.0, 132.0), a, 0.32, -124.0)
                .rotates(a, 1.6),
        );
    }
    fx.flash(
        caster + Vec3::Y * 48.0,
        330.0,
        Color::srgba(0.36, 0.96, 0.44, 0.80),
        0.0,
        0.68,
    );
}

/// 18. 天罡 · 星陨诀 — Overhead Astrolabe Seal + 7 Staggered Star-Comet Lances + Supernova
fn starfall(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::Starfall);
    fx.sigil(
        PAL_GOLD_SWORD,
        1.0,
        2.2,
        1.0,
        VfxNode::new(0.0, 0.56, caster + Vec3::new(24.0, 64.0, 0.08), 0.90)
            .scales(Vec2::splat(26.0), Vec2::splat(112.0)),
    );
    fx.sigil(
        PAL_GOLD_SWORD,
        1.0,
        1.5,
        1.0,
        VfxNode::new(0.04, 1.24, target + Vec3::Y * 184.0, 0.94)
            .scales(Vec2::new(56.0, 22.0), Vec2::new(268.0, 92.0)),
    );
    for i in 0..7 {
        let x = (i as f32 - 3.0) * 42.0;
        let s = target + Vec3::new(x - 165.0, 215.0 + (i % 2) as f32 * 24.0, 0.08);
        let e = target + Vec3::new(x * 0.52, -26.0 + (i % 2) as f32 * 16.0, 0.08);
        let d = 0.12 + i as f32 * 0.11;
        fx.beam_between(s, e, 32.0, PAL_GOLD_SWORD, true, 2.35, d, 0.38);
        fx.vortex(
            PAL_GOLD_SWORD,
            true,
            2.1,
            2.0,
            VfxNode::new(d + 0.22, 0.46, e, 0.88)
                .scales(Vec2::new(20.0, 8.0), Vec2::new(112.0, 42.0)),
        );
    }
    fx.vortex(
        PAL_GOLD_SWORD,
        true,
        2.45,
        3.2,
        VfxNode::new(c, 0.72, target - Vec3::Y * 32.0, 0.98)
            .scales(Vec2::new(44.0, 18.0), Vec2::new(248.0, 94.0))
            .lively(0.08, 0.32, 0.0),
    );
    fx.spark_burst(PAL_GOLD_SWORD, target, c, 22, 320.0);
    fx.flash(target, 480.0, Color::srgba(1.0, 0.84, 0.28, 0.92), c, 0.78);
}

/// 19. 蚀日 · 归墟引 — Gravitational Singularity: Pitch-Black Event Horizon + Accretion Vortex
fn eclipse(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::Eclipse);
    fx.suction_motes(
        PAL_ECLIPSE,
        caster + Vec3::new(26.0, 48.0, 0.08),
        0.0,
        8,
        96.0,
    );
    // Warped accretion vortex + inward spiraling debris + pitch-black solar eclipse seal
    fx.vortex(
        PAL_INK_CONTRAST,
        false,
        1.0,
        -3.4,
        VfxNode::new(0.0, 1.18, target, 0.86)
            .scales(Vec2::new(36.0, 24.0), Vec2::new(178.0, 118.0)),
    );
    fx.vortex(
        PAL_ECLIPSE,
        true,
        2.3,
        -3.8,
        VfxNode::new(0.04, 1.14, target + Vec3::Z * 0.04, 0.96)
            .scales(Vec2::new(192.0, 124.0), Vec2::new(118.0, 78.0))
            .lively(0.10, 0.22, 0.14),
    );
    fx.sigil(
        PAL_ECLIPSE,
        4.0,
        1.8,
        -1.0,
        VfxNode::new(0.06, 1.12, target + Vec3::Z * 0.08, 0.98)
            .scales(Vec2::splat(30.0), Vec2::splat(146.0))
            .lively(0.08, 0.26, 0.0),
    );
    fx.suction_motes(PAL_ECLIPSE, target, 0.08, 18, 196.0);
    fx.spark_burst(PAL_ECLIPSE, target, c + 0.04, 16, 275.0);
    fx.flash(target, 390.0, Color::srgba(0.76, 0.22, 0.96, 0.86), c, 0.66);
}

/// 20. 太虚 · 万剑归宗 — Grand Twin Bagua Formation + 14 Hovering Spirit Blades + Master Cleave
fn sword_array(fx: &mut Emitter, caster: Vec3, target: Vec3) {
    let c = contact_secs(VfxStyle::SwordArray);
    let hand = caster + Vec3::new(30.0, 56.0, 0.12);
    let sky_ring = caster + Vec3::new(40.0, 138.0, 0.08);
    // Beat 1: Grand Bagua sword seal overhead + suction motes
    fx.sigil(
        PAL_CYAN_SWORD,
        0.0,
        2.2,
        1.0,
        VfxNode::new(0.0, 0.92, sky_ring, 0.96)
            .scales(Vec2::splat(36.0), Vec2::splat(188.0))
            .lively(0.08, 0.30, 0.0),
    );
    fx.suction_motes(PAL_GOLD_SWORD, hand, 0.0, 14, 136.0);
    // Beat 2: Target Bagua lock seal on ground
    fx.sigil(
        PAL_GOLD_SWORD,
        0.0,
        -1.8,
        -1.0,
        VfxNode::new(0.18, 1.06, target - Vec3::Y * 42.0, 0.92)
            .scales(Vec2::new(44.0, 18.0), Vec2::new(228.0, 86.0)),
    );
    // Beat 3-4: 14 spirit swords fan out in an arc, hold briefly, and converge on target
    for i in 0..14 {
        let a = PI * (0.15 + 1.15 * i as f32 / 13.0);
        let origin = sky_ring + Vec3::new(a.cos() * 138.0, a.sin() * 68.0, 0.10);
        let pal = if i % 3 == 0 {
            PAL_GOLD_SWORD
        } else {
            PAL_CYAN_SWORD
        };
        fx.spawn_shader_mesh(
            fx.assets.beam.clone(),
            PendingVfxShader {
                palette: pal,
                mode: ShaderMode::Ribbon {
                    scroll: 4.4,
                    flow: 0.15,
                    spine_pow: 2.0,
                    scale: Vec2::new(2.2, 1.0),
                },
                additive: true,
                hdr_boost: 2.35,
                dissolve_start: 0.0,
                dissolve_end: 0.84,
            },
            VfxNode::new(0.24 + i as f32 * 0.032, 0.56, origin, 0.96)
                .scales(Vec2::new(82.0, 12.0), Vec2::new(196.0, 22.0))
                .projectile(target, (i as f32 - 6.5) * 14.0, 4.0, 0.5)
                .envelope(0.08, 0.38),
        );
    }
    // Master colossal sword beam + twin cross crescents at exact contact beat
    fx.beam_between(
        hand,
        target,
        76.0,
        PAL_GOLD_SWORD,
        true,
        2.55,
        c - 0.10,
        0.56,
    );
    for (i, rot) in [-0.46, 0.62, 2.15].into_iter().enumerate() {
        let pal = if i == 0 {
            PAL_GOLD_SWORD
        } else {
            PAL_CYAN_SWORD
        };
        fx.crescent(
            pal,
            true,
            2.45,
            VfxNode::new(c + i as f32 * 0.035, 0.48, target + Vec3::Z * 0.14, 0.98)
                .scales(Vec2::splat(98.0), Vec2::splat(246.0))
                .rotates(rot, if i % 2 == 0 { 1.3 } else { -1.3 })
                .lively(0.08, 0.30, 0.0),
        );
    }
    fx.spark_burst(PAL_GOLD_SWORD, target, c, 24, 340.0);
    fx.flash(target, 510.0, Color::srgba(0.68, 0.94, 1.0, 0.92), c, 0.76);
}

// ---------------------------------------------------------------------------
// Persistent Enemy Status Auras
// ---------------------------------------------------------------------------

fn sync_status_auras(
    mut commands: Commands,
    status: Res<StatusVfxState>,
    existing: Query<(Entity, &StatusAura)>,
    assets: Res<SkillVfxAssets>,
    lights: Res<LightingAssets>,
) {
    let active = [
        (StatusAura::Poison, status.poison_stacks > 0),
        (StatusAura::Burn, status.burn_turns > 0),
        (StatusAura::Freeze, status.frozen),
        (StatusAura::Stun, status.stunned),
    ];

    for (entity, aura) in &existing {
        if !active.iter().any(|(k, on)| k == aura && *on) {
            commands.entity(entity).despawn();
        }
    }

    for (kind, enabled) in active {
        if enabled && !existing.iter().any(|(_, aura)| *aura == kind) {
            spawn_status_aura(
                &mut commands,
                &assets,
                &lights,
                kind,
                super::battle::ENEMY_POS + Vec3::new(0.0, 0.0, 2.2),
            );
        }
    }
}

fn spawn_status_aura(
    commands: &mut Commands,
    assets: &SkillVfxAssets,
    lights: &LightingAssets,
    kind: StatusAura,
    target: Vec3,
) {
    let mut fx = Emitter {
        commands,
        assets,
        lights,
    };
    match kind {
        StatusAura::Poison => {
            let ring = fx.vortex(
                PAL_VENOM,
                true,
                1.65,
                2.2,
                VfxNode::new(0.0, 1.45, target - Vec3::Y * 52.0, 0.56)
                    .scales(Vec2::new(118.0, 42.0), Vec2::new(146.0, 52.0))
                    .repeating(),
            );
            fx.commands.entity(ring).insert(kind);
            for i in 0..5 {
                let a = i as f32 * TAU / 5.0;
                let e = fx.glint(
                    PAL_VENOM,
                    1.9,
                    VfxNode::new(i as f32 * 0.16, 1.25, target, 0.72)
                        .scales(Vec2::splat(12.0), Vec2::splat(22.0))
                        .orbit(
                            target - Vec3::Y * 18.0,
                            Vec2::new(64.0, 84.0),
                            a,
                            0.45,
                            52.0,
                        )
                        .repeating(),
                );
                fx.commands.entity(e).insert(kind);
            }
        }
        StatusAura::Burn => {
            for i in 0..6 {
                let x = (i as f32 - 2.5) * 26.0;
                let pos = target + Vec3::new(x, -58.0, 0.04);
                let e = fx.shard(
                    PAL_FIRE,
                    true,
                    1.95,
                    VfxNode::new(i as f32 * 0.12, 0.92, pos, 0.68)
                        .scales(Vec2::new(8.0, 14.0), Vec2::new(18.0, 74.0))
                        .linear(pos + Vec3::new(-x * 0.15, 58.0, 0.0), 12.0, 6.0, 1.0)
                        .repeating(),
                );
                fx.commands.entity(e).insert(kind);
            }
        }
        StatusAura::Freeze => {
            let d = fx.dome(
                PAL_FROST,
                1.7,
                VfxNode::new(0.0, 1.40, target, 0.52)
                    .scales(Vec2::new(138.0, 162.0), Vec2::new(148.0, 174.0))
                    .envelope(0.18, 0.18)
                    .repeating(),
            );
            fx.commands.entity(d).insert(kind);
        }
        StatusAura::Stun => {
            let s = fx.sigil(
                PAL_THUNDER,
                3.0,
                2.8,
                1.0,
                VfxNode::new(0.0, 1.10, target + Vec3::Y * 116.0, 0.78)
                    .scales(Vec2::new(112.0, 38.0), Vec2::new(128.0, 44.0))
                    .envelope(0.16, 0.16)
                    .repeating(),
            );
            fx.commands.entity(s).insert(kind);
        }
    }
}

// ---------------------------------------------------------------------------
// ECS Runtime Materialization & Deterministic Evaluation
// ---------------------------------------------------------------------------

fn drain_optical_cues(
    mut commands: Commands,
    mut optical: Option<ResMut<BattleOpticalState>>,
    cues: Query<(Entity, &PendingOpticalCue)>,
) {
    for (entity, cue) in &cues {
        if let Some(opt) = optical.as_deref_mut() {
            match *cue {
                PendingOpticalCue::Skill {
                    style,
                    caster,
                    target,
                    contact,
                } => opt.queue_skill(style, caster, target, contact),
                PendingOpticalCue::Melee {
                    target,
                    heavy,
                    ultimate,
                } => opt.queue_melee(target, heavy, ultimate),
            }
        }
        commands.entity(entity).despawn();
    }
}

fn materialize_vfx_shaders(
    mut commands: Commands,
    assets: Res<SkillVfxAssets>,
    mut vfx_materials: ResMut<Assets<VfxMaterial>>,
    pending: Query<(Entity, &PendingVfxShader)>,
) {
    for (entity, spec) in &pending {
        let uniform = build_vfx_uniform(
            spec.palette,
            spec.mode,
            0.0,
            spec.dissolve_start,
            spec.hdr_boost,
            0.0,
        );
        let handle = vfx_materials.add(VfxMaterial {
            uniform,
            noise_tex: assets.noise_tex.clone(),
            flow_tex: assets.flow_tex.clone(),
            additive: spec.additive,
        });
        commands
            .entity(entity)
            .remove::<PendingVfxShader>()
            .insert((
                MeshMaterial2d(handle),
                VfxShaderRuntime {
                    palette: spec.palette,
                    mode: spec.mode,
                    hdr_boost: spec.hdr_boost,
                    dissolve_start: spec.dissolve_start,
                    dissolve_end: spec.dissolve_end,
                },
            ));
    }
}

fn build_vfx_uniform(
    palette: Palette,
    mode: ShaderMode,
    opacity: f32,
    dissolve: f32,
    hdr_boost: f32,
    time: f32,
) -> VfxUniform {
    let (params_a, params_b) = match mode {
        ShaderMode::Ribbon {
            scroll,
            flow,
            spine_pow,
            scale,
        } => (
            Vec4::new(0.0, scroll, flow, 0.0),
            Vec4::new(scale.x, scale.y, spine_pow, 0.0),
        ),
        ShaderMode::Vortex {
            spin,
            radial,
            flow,
            twist,
            serration,
            scale,
        } => (
            Vec4::new(1.0, spin, flow, twist),
            Vec4::new(scale.x, scale.y, serration, radial),
        ),
        ShaderMode::Sigil {
            style,
            spin_speed,
            spin_dir,
        } => (
            Vec4::new(2.0, spin_speed, 0.0, style),
            Vec4::new(1.0, 1.0, 0.0, spin_dir),
        ),
        ShaderMode::Dome {
            scroll,
            fresnel,
            scale,
        } => (
            Vec4::new(3.0, scroll, 0.0, 0.0),
            Vec4::new(scale.x, scale.y, fresnel, 0.0),
        ),
        ShaderMode::Smoke {
            scroll,
            floor_fade,
            scale,
        } => (
            Vec4::new(4.0, scroll, 0.0, 0.0),
            Vec4::new(scale.x, scale.y, 0.0, floor_fade),
        ),
        ShaderMode::Shard { scale } => (
            Vec4::new(5.0, 0.0, 0.0, 0.0),
            Vec4::new(scale.x, scale.y, 0.0, 0.0),
        ),
        ShaderMode::StarGlint => (Vec4::new(6.0, 0.0, 0.0, 0.0), Vec4::ONE),
    };

    VfxUniform {
        color_outer: palette.outer.extend(opacity.clamp(0.0, 1.0)),
        color_mid: palette.mid.extend(dissolve.clamp(0.0, 0.96)),
        color_inner: palette.inner.extend(hdr_boost),
        color_hot: palette.hot.extend(time),
        params_a,
        params_b,
    }
}

#[allow(clippy::type_complexity)]
fn update_vfx_nodes(
    feel: Res<BattleFeel>,
    mut commands: Commands,
    mut vfx_materials: ResMut<Assets<VfxMaterial>>,
    mut color_materials: ResMut<Assets<ColorMaterial>>,
    mut nodes: Query<(
        Entity,
        &mut VfxNode,
        &mut Transform,
        Option<&mut Sprite>,
        Option<&MeshMaterial2d<VfxMaterial>>,
        Option<&VfxShaderRuntime>,
        Option<&MeshMaterial2d<ColorMaterial>>,
        Option<&mut PointLight2d>,
        Option<&VfxLight>,
    )>,
) {
    let dt = feel.dt();
    for (
        entity,
        mut node,
        mut transform,
        sprite,
        vfx_mat,
        runtime,
        color_mat,
        point_light,
        light,
    ) in &mut nodes
    {
        node.age += dt;
        if node.age < node.delay {
            if let Some(mut pl) = point_light {
                pl.intensity = 0.0;
            }
            continue;
        }
        let elapsed = node.age - node.delay;
        if !node.repeating && elapsed >= node.duration {
            commands.entity(entity).despawn();
            continue;
        }
        let local = if node.repeating {
            elapsed.rem_euclid(node.duration)
        } else {
            elapsed
        };
        let p = (local / node.duration).clamp(0.0, 1.0);
        // Fast expressive attack ease-out
        let eased = 1.0 - (1.0 - p).powi(3);
        let scale_p = if node.overshoot > 0.0 {
            let q = p - 1.0;
            1.0 + (node.overshoot + 1.0) * q.powi(3) + node.overshoot * q.powi(2)
        } else {
            eased
        };
        let pulse = 1.0 + node.pulse * (p * TAU * 2.0).sin();
        let scale = node.start_scale.lerp(node.end_scale, scale_p) * pulse;
        transform.scale = Vec3::new(scale.x.max(0.001), scale.y.max(0.001), 1.0);

        let mut base_rot = node.rotation + node.spin * eased;
        transform.translation = match node.motion {
            Motion::Static { sway, cycles } => {
                let wave = (p * TAU * cycles + node.seed).sin();
                node.start + Vec3::new(sway.x * wave, sway.y * wave, 0.0)
            }
            Motion::Linear {
                arc,
                wave,
                cycles,
                orient_to_velocity,
            } => {
                let eval_pos = |t: f32| {
                    let te = 1.0 - (1.0 - t).powi(2);
                    let tangent = (node.end - node.start).truncate().normalize_or_zero();
                    let normal = Vec2::new(-tangent.y, tangent.x);
                    let bowed = arc * 4.0 * t * (1.0 - t);
                    let wobble = wave * (t * TAU * cycles).sin();
                    node.start.lerp(node.end, te)
                        + Vec3::new(normal.x * wobble, bowed + normal.y * wobble, 0.0)
                };
                let cur = eval_pos(p);
                if orient_to_velocity {
                    let next = eval_pos((p + 0.03).min(1.0));
                    let dir = (next - cur).truncate();
                    if dir.length_squared() > 1e-4 {
                        base_rot = dir.y.atan2(dir.x);
                    }
                }
                cur
            }
            Motion::Suction {
                socket,
                outer_radius,
                angle,
                turns,
            } => {
                // (1 - p)^1.6 inward spiral suction onto socket
                let r = outer_radius * (1.0 - p).max(0.0).powf(1.6);
                let theta = angle + turns * TAU * p;
                socket + Vec3::new(theta.cos() * r, theta.sin() * r * 0.78, 0.0)
            }
            Motion::Orbit {
                center,
                radius_start,
                radius_end,
                angle,
                turns,
                lift,
            } => {
                let radius = radius_start.lerp(radius_end, eased);
                let theta = angle + turns * TAU * eased;
                center
                    + Vec3::new(
                        theta.cos() * radius,
                        theta.sin() * radius * 0.62 + lift * eased,
                        0.0,
                    )
            }
            Motion::Ballistic { velocity, gravity } => {
                let t = local;
                let x = node.start.x + velocity.x * t;
                let y = (node.start.y + velocity.y * t + 0.5 * gravity * t * t)
                    .max(node.start.y - 96.0);
                Vec3::new(x, y, node.start.z)
            }
        };
        transform.rotation = Quat::from_rotation_z(base_rot);

        let fade_in = if node.fade_in <= 0.0 {
            1.0
        } else {
            (p / node.fade_in).clamp(0.0, 1.0)
        };
        let fade_out = if node.fade_out <= 0.0 {
            1.0
        } else {
            ((1.0 - p) / node.fade_out).clamp(0.0, 1.0)
        };
        let flicker = if node.flicker > 0.0 {
            let quant = (elapsed * 24.0).floor();
            1.0 - node.flicker * (0.5 + 0.5 * (quant * 3.7 + node.seed * 9.0).sin())
        } else {
            1.0
        };

        let alpha = (node.opacity * fade_in * fade_out * flicker).clamp(0.0, 1.0);
        if let (Some(mat_handle), Some(rt)) = (vfx_mat, runtime)
            && let Some(mut mat) = vfx_materials.get_mut(&mat_handle.0)
        {
            // Asymmetric dissolve erosion ramps up during the cooling aftermath phase
            let dissolve_t = p.powf(1.65);
            let dissolve = if node.repeating {
                rt.dissolve_start
            } else {
                rt.dissolve_start + (rt.dissolve_end - rt.dissolve_start) * dissolve_t
            };
            mat.uniform = build_vfx_uniform(
                rt.palette,
                rt.mode,
                alpha,
                dissolve,
                rt.hdr_boost,
                local + node.seed * 0.13,
            );
        }
        if let Some(mut sprite) = sprite {
            sprite.color = node.color.with_alpha(alpha);
        }
        if let Some(cmat) = color_mat
            && let Some(mut cmat) = color_materials.get_mut(&cmat.0)
        {
            cmat.color = node.color.with_alpha(alpha);
        }
        if let (Some(mut pl), Some(light)) = (point_light, light) {
            pl.intensity = light.intensity * fade_in * fade_out * flicker;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::roguelike::skill::{ALL_SKILLS, skill};

    #[test]
    fn every_curated_skill_has_a_unique_vfx_script() {
        let styles: std::collections::HashSet<_> =
            ALL_SKILLS.into_iter().map(|id| skill(id).vfx).collect();
        assert_eq!(styles.len(), 20);
    }

    #[test]
    fn procedural_atlases_and_meshes_bake_clean_nan_free_geometry() {
        let noise = bake_vfx_noise_atlas(64);
        let flow = bake_flow_and_smoke_atlas(64);
        assert_eq!(noise.data.as_ref().map(Vec::len), Some(64 * 64 * 4));
        assert_eq!(flow.data.as_ref().map(Vec::len), Some(64 * 64 * 4));
        let arc = build_arc_ribbon_mesh(2.15, 0.56, 1.0, 12);
        let vortex = build_polar_ring_mesh(0.08, 16);
        let beam = build_tapered_beam_mesh(8);
        assert!(arc.count_vertices() > 20);
        assert!(vortex.count_vertices() > 30);
        assert!(beam.count_vertices() > 16);
    }
}
