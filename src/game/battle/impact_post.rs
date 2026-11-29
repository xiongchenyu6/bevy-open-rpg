//! Unified Core2d optical post-processing pass for AAA combat & skill VFX.
//!
//! Drives expanding radial shockwave refraction, chromatic ring fringes,
//! localized thermal heat-haze, spherical ward/frost lens distortion,
//! Einstein-ring gravitational lensing, and 1–2 frame stylized Xianxia impact
//! pulses — with a dormant single-sample fast-path whenever idle.

use bevy::{
    core_pipeline::{
        Core2d, Core2dSystems,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
        tonemapping::tonemapping,
    },
    ecs::{
        schedule::{ScheduleConfigs, ScheduleLabel},
        system::BoxedSystem,
    },
    prelude::*,
    render::{extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

use super::BattleFeel;
use crate::game::{roguelike::skill::VfxStyle, state::AppState};

#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default, Debug)]
pub struct BattleImpactPostSettings {
    pub target_time: Vec4,
    pub wave_params: Vec4,
    pub lens_params: Vec4,
    pub impact_params: Vec4,
    pub wash_a: Vec4,
    pub wash_b: Vec4,
}

impl FullscreenMaterial for BattleImpactPostSettings {
    fn fragment_shader() -> ShaderRef {
        "shaders/battle_impact_post.wgsl".into()
    }

    fn schedule() -> impl ScheduleLabel + Clone {
        Core2d
    }

    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core2dSystems::PostProcess).after(tonemapping)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OpticalEvent {
    pub delay: f32,
    pub age: f32,
    pub duration: f32,
    pub target_uv: Vec2,
    pub shockwave_strength: f32,
    pub chroma: f32,
    pub heat_haze: f32,
    pub bubble_distort: f32,
    pub bubble_radius: f32,
    pub black_hole_mass: f32,
    pub black_hole_radius: f32,
    pub impact_peak: f32,
    pub impact_mode: f32,
    pub impact_angle: f32,
    pub radial_flash: f32,
    pub wash_strength: f32,
    pub color_a: Vec3,
    pub color_b: Vec3,
}

impl OpticalEvent {
    fn base(delay: f32, duration: f32, world_pos: Vec3, color_a: Vec3, color_b: Vec3) -> Self {
        Self {
            delay,
            age: 0.0,
            duration: duration.max(0.18),
            target_uv: world_to_screen_uv(world_pos),
            shockwave_strength: 0.0,
            chroma: 0.0,
            heat_haze: 0.0,
            bubble_distort: 0.0,
            bubble_radius: 0.24,
            black_hole_mass: 0.0,
            black_hole_radius: 0.13,
            impact_peak: 0.0,
            impact_mode: 0.0,
            impact_angle: -0.42,
            radial_flash: 0.0,
            wash_strength: 0.0,
            color_a,
            color_b,
        }
    }
}

#[derive(Resource, Default, Debug)]
pub struct BattleOpticalState {
    pub elapsed: f32,
    pub events: Vec<OpticalEvent>,
    pub reduced_motion: bool,
}

impl BattleOpticalState {
    pub fn clear(&mut self) {
        self.events.clear();
    }

    pub fn push(&mut self, event: OpticalEvent) {
        if self.events.len() >= 12 {
            self.events.remove(0);
        }
        self.events.push(event);
    }

    pub fn queue_melee(&mut self, target: Vec3, heavy_or_break: bool, ultimate: bool) {
        if ultimate {
            let mut ev = OpticalEvent::base(
                0.08,
                0.68,
                target,
                Vec3::new(0.26, 0.90, 1.0),
                Vec3::new(1.0, 0.94, 0.62),
            );
            ev.shockwave_strength = 0.92;
            ev.chroma = 0.0065;
            ev.impact_peak = 0.50;
            ev.impact_mode = 1.0;
            ev.impact_angle = -0.38;
            ev.radial_flash = 0.58;
            ev.wash_strength = 0.24;
            self.push(ev);
        } else if heavy_or_break {
            let mut ev = OpticalEvent::base(
                0.04,
                0.52,
                target,
                Vec3::new(1.0, 0.78, 0.28),
                Vec3::new(1.0, 0.98, 0.86),
            );
            ev.shockwave_strength = 0.68;
            ev.chroma = 0.0045;
            ev.impact_peak = 0.36;
            ev.impact_mode = 1.0;
            ev.impact_angle = -0.52;
            ev.radial_flash = 0.42;
            ev.wash_strength = 0.16;
            self.push(ev);
        } else {
            let mut ev = OpticalEvent::base(
                0.04,
                0.34,
                target,
                Vec3::new(0.68, 0.92, 1.0),
                Vec3::new(1.0, 1.0, 0.95),
            );
            ev.shockwave_strength = 0.32;
            ev.chroma = 0.0020;
            ev.radial_flash = 0.22;
            self.push(ev);
        }
    }

    pub fn queue_skill(&mut self, style: VfxStyle, caster: Vec3, target: Vec3, contact: f32) {
        match style {
            VfxStyle::SwordGleam => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.50,
                    target,
                    Vec3::new(0.28, 0.88, 1.0),
                    Vec3::new(0.95, 1.0, 1.0),
                );
                ev.shockwave_strength = 0.58;
                ev.chroma = 0.0038;
                ev.impact_peak = 0.34;
                ev.impact_mode = 1.0;
                ev.impact_angle = -0.46;
                ev.radial_flash = 0.38;
                ev.wash_strength = 0.14;
                self.push(ev);
            }
            VfxStyle::CinderMeteor => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.82,
                    target,
                    Vec3::new(1.0, 0.30, 0.05),
                    Vec3::new(1.0, 0.86, 0.34),
                );
                ev.shockwave_strength = 0.88;
                ev.chroma = 0.0052;
                ev.heat_haze = 0.92;
                ev.impact_peak = 0.38;
                ev.impact_mode = 0.0;
                ev.radial_flash = 0.56;
                ev.wash_strength = 0.24;
                self.push(ev);
            }
            VfxStyle::FrostLance => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.58,
                    target,
                    Vec3::new(0.26, 0.82, 1.0),
                    Vec3::new(0.90, 0.99, 1.0),
                );
                ev.shockwave_strength = 0.56;
                ev.chroma = 0.0035;
                ev.impact_peak = 0.38;
                ev.impact_mode = 3.0;
                ev.radial_flash = 0.36;
                ev.wash_strength = 0.16;
                self.push(ev);
            }
            VfxStyle::StormChain => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.54,
                    target,
                    Vec3::new(0.56, 0.42, 1.0),
                    Vec3::new(0.92, 0.96, 1.0),
                );
                ev.shockwave_strength = 0.62;
                ev.chroma = 0.0056;
                ev.impact_peak = 0.42;
                ev.impact_mode = 4.0;
                ev.radial_flash = 0.44;
                ev.wash_strength = 0.18;
                self.push(ev);
            }
            VfxStyle::WindSpiral => {
                let mut ev = OpticalEvent::base(
                    0.06,
                    0.68,
                    caster + Vec3::Y * 32.0,
                    Vec3::new(0.24, 0.96, 0.68),
                    Vec3::new(0.88, 1.0, 0.94),
                );
                ev.shockwave_strength = 0.36;
                ev.bubble_distort = 0.38;
                ev.bubble_radius = 0.22;
                ev.radial_flash = 0.28;
                ev.wash_strength = 0.12;
                self.push(ev);
            }
            VfxStyle::EarthRift => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.66,
                    target - Vec3::Y * 24.0,
                    Vec3::new(0.95, 0.56, 0.14),
                    Vec3::new(1.0, 0.90, 0.46),
                );
                ev.shockwave_strength = 0.80;
                ev.chroma = 0.0042;
                ev.heat_haze = 0.45;
                ev.radial_flash = 0.42;
                ev.wash_strength = 0.18;
                self.push(ev);
            }
            VfxStyle::TidalDragon => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.68,
                    target,
                    Vec3::new(0.10, 0.62, 1.0),
                    Vec3::new(0.82, 0.98, 1.0),
                );
                ev.shockwave_strength = 0.74;
                ev.bubble_distort = 0.52;
                ev.bubble_radius = 0.26;
                ev.radial_flash = 0.42;
                ev.wash_strength = 0.18;
                self.push(ev);
            }
            VfxStyle::ThornCage => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.56,
                    target,
                    Vec3::new(0.24, 0.88, 0.24),
                    Vec3::new(0.76, 1.0, 0.30),
                );
                ev.shockwave_strength = 0.48;
                ev.radial_flash = 0.30;
                ev.wash_strength = 0.14;
                self.push(ev);
            }
            VfxStyle::MoonHalo => {
                let mut ev = OpticalEvent::base(
                    0.08,
                    0.78,
                    caster + Vec3::Y * 36.0,
                    Vec3::new(1.0, 0.88, 0.42),
                    Vec3::new(1.0, 0.99, 0.86),
                );
                ev.bubble_distort = 0.56;
                ev.bubble_radius = 0.24;
                ev.shockwave_strength = 0.42;
                ev.radial_flash = 0.34;
                ev.wash_strength = 0.14;
                self.push(ev);
            }
            VfxStyle::SoulLantern => {
                let mut pull = OpticalEvent::base(
                    contact,
                    0.58,
                    target,
                    Vec3::new(0.72, 0.24, 1.0),
                    Vec3::new(0.46, 1.0, 0.86),
                );
                pull.black_hole_mass = 0.42;
                pull.black_hole_radius = 0.11;
                pull.chroma = 0.0036;
                pull.wash_strength = 0.16;
                self.push(pull);
            }
            VfxStyle::KarmaLotus => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.78,
                    target,
                    Vec3::new(1.0, 0.16, 0.06),
                    Vec3::new(1.0, 0.78, 0.18),
                );
                ev.shockwave_strength = 0.76;
                ev.heat_haze = 0.95;
                ev.impact_peak = 0.36;
                ev.impact_mode = 2.0;
                ev.radial_flash = 0.48;
                ev.wash_strength = 0.22;
                self.push(ev);
            }
            VfxStyle::GlacierCrown => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.74,
                    target,
                    Vec3::new(0.24, 0.76, 1.0),
                    Vec3::new(0.92, 1.0, 1.0),
                );
                ev.shockwave_strength = 0.74;
                ev.bubble_distort = 0.68;
                ev.bubble_radius = 0.27;
                ev.impact_peak = 0.44;
                ev.impact_mode = 3.0;
                ev.radial_flash = 0.46;
                ev.wash_strength = 0.20;
                self.push(ev);
            }
            VfxStyle::ThunderPrison => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.72,
                    target,
                    Vec3::new(0.60, 0.40, 1.0),
                    Vec3::new(0.96, 0.98, 1.0),
                );
                ev.shockwave_strength = 0.82;
                ev.chroma = 0.0068;
                ev.impact_peak = 0.48;
                ev.impact_mode = 4.0;
                ev.radial_flash = 0.52;
                ev.wash_strength = 0.22;
                self.push(ev);
            }
            VfxStyle::BladeStorm => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.66,
                    target,
                    Vec3::new(0.28, 1.0, 0.72),
                    Vec3::new(0.94, 1.0, 0.98),
                );
                ev.shockwave_strength = 0.70;
                ev.chroma = 0.0046;
                ev.impact_peak = 0.42;
                ev.impact_mode = 1.0;
                ev.impact_angle = 0.58;
                ev.radial_flash = 0.42;
                ev.wash_strength = 0.18;
                self.push(ev);
            }
            VfxStyle::MountainAegis => {
                let mut ev = OpticalEvent::base(
                    0.06,
                    0.78,
                    caster + Vec3::Y * 34.0,
                    Vec3::new(0.88, 0.54, 0.18),
                    Vec3::new(1.0, 0.88, 0.40),
                );
                ev.bubble_distort = 0.66;
                ev.bubble_radius = 0.25;
                ev.shockwave_strength = 0.52;
                ev.radial_flash = 0.36;
                ev.wash_strength = 0.16;
                self.push(ev);
            }
            VfxStyle::WhaleBreath => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.70,
                    target,
                    Vec3::new(0.08, 0.48, 0.98),
                    Vec3::new(0.68, 0.96, 1.0),
                );
                ev.shockwave_strength = 0.72;
                ev.bubble_distort = 0.54;
                ev.bubble_radius = 0.28;
                ev.radial_flash = 0.40;
                ev.wash_strength = 0.18;
                self.push(ev);
            }
            VfxStyle::WorldTreeBloom => {
                let mut ev = OpticalEvent::base(
                    0.12,
                    0.82,
                    caster + Vec3::Y * 44.0,
                    Vec3::new(0.28, 0.92, 0.36),
                    Vec3::new(1.0, 0.92, 0.48),
                );
                ev.shockwave_strength = 0.48;
                ev.impact_peak = 0.28;
                ev.impact_mode = 0.0;
                ev.radial_flash = 0.38;
                ev.wash_strength = 0.16;
                self.push(ev);
            }
            VfxStyle::Starfall => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.86,
                    target,
                    Vec3::new(1.0, 0.80, 0.24),
                    Vec3::new(1.0, 1.0, 0.90),
                );
                ev.shockwave_strength = 0.94;
                ev.chroma = 0.0058;
                ev.heat_haze = 0.58;
                ev.impact_peak = 0.48;
                ev.impact_mode = 0.0;
                ev.radial_flash = 0.62;
                ev.wash_strength = 0.26;
                self.push(ev);
            }
            VfxStyle::Eclipse => {
                let mut ev = OpticalEvent::base(
                    contact * 0.55,
                    1.05,
                    target,
                    Vec3::new(0.76, 0.20, 0.96),
                    Vec3::new(0.52, 1.0, 0.22),
                );
                ev.black_hole_mass = 0.72;
                ev.black_hole_radius = 0.102;
                ev.shockwave_strength = 0.68;
                ev.chroma = 0.0062;
                ev.impact_peak = 0.46;
                ev.impact_mode = 2.0;
                ev.radial_flash = 0.44;
                ev.wash_strength = 0.24;
                self.push(ev);
            }
            VfxStyle::SwordArray => {
                let mut ev = OpticalEvent::base(
                    contact,
                    0.88,
                    target,
                    Vec3::new(0.46, 0.86, 1.0),
                    Vec3::new(1.0, 1.0, 0.96),
                );
                ev.shockwave_strength = 0.98;
                ev.chroma = 0.0072;
                ev.impact_peak = 0.54;
                ev.impact_mode = 1.0;
                ev.impact_angle = -0.34;
                ev.radial_flash = 0.64;
                ev.wash_strength = 0.28;
                self.push(ev);
            }
        }
    }
}

pub fn world_to_screen_uv(world: Vec3) -> Vec2 {
    Vec2::new(
        (world.x / 1280.0 + 0.5).clamp(0.08, 0.92),
        (0.5 - world.y / 720.0).clamp(0.08, 0.92),
    )
}

pub struct BattleImpactPostPlugin;

impl Plugin for BattleImpactPostPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BattleOpticalState>()
            .add_plugins(FullscreenMaterialPlugin::<BattleImpactPostSettings>::default())
            .add_systems(OnEnter(AppState::Battle), attach_battle_post)
            .add_systems(OnExit(AppState::Battle), detach_battle_post)
            .add_systems(
                Update,
                update_battle_post.run_if(in_state(AppState::Battle)),
            );
    }
}

fn attach_battle_post(
    mut commands: Commands,
    mut state: ResMut<BattleOpticalState>,
    cameras: Query<Entity, With<Camera2d>>,
) {
    state.clear();
    for cam in &cameras {
        commands
            .entity(cam)
            .insert(BattleImpactPostSettings::default());
    }
}

fn detach_battle_post(
    mut commands: Commands,
    mut state: ResMut<BattleOpticalState>,
    cameras: Query<Entity, With<Camera2d>>,
) {
    state.clear();
    for cam in &cameras {
        commands.entity(cam).remove::<BattleImpactPostSettings>();
    }
}

fn update_battle_post(
    time: Res<Time>,
    feel: Option<Res<BattleFeel>>,
    mut state: ResMut<BattleOpticalState>,
    mut cameras: Query<(&Camera, &mut BattleImpactPostSettings), With<Camera2d>>,
) {
    // Advance delay timers along the battle clock (holds on hit-stop), while
    // active optical pulses tick gently on real time even inside hit-stop frames!
    let real_dt = time.delta_secs();
    let battle_dt = feel.map_or(real_dt, |f| f.dt());
    state.elapsed += real_dt;

    let mut active_uv = Vec2::splat(0.5);
    let mut best_weight = 0.0f32;
    let mut shock_prog = 0.0f32;
    let mut shock_str = 0.0f32;
    let mut chroma = 0.0f32;
    let mut heat_haze = 0.0f32;
    let mut bubble_distort = 0.0f32;
    let mut bubble_radius = 0.24f32;
    let mut bh_mass = 0.0f32;
    let mut bh_radius = 0.14f32;
    let mut impact_frame = 0.0f32;
    let mut impact_mode = 0.0f32;
    let mut impact_angle = -0.42f32;
    let mut radial_flash = 0.0f32;
    let mut wash_strength = 0.0f32;
    let mut color_a = Vec3::ONE;
    let mut color_b = Vec3::ONE;

    let reduced = state.reduced_motion;
    state.events.retain_mut(|ev| {
        if ev.delay > 0.0 {
            ev.delay -= battle_dt;
            if ev.delay > 0.0 {
                return true;
            }
            ev.age = -ev.delay;
            ev.delay = 0.0;
        } else {
            ev.age += real_dt;
        }
        if ev.age >= ev.duration {
            return false;
        }

        let p = (ev.age / ev.duration).clamp(0.0, 1.0);
        // Fast attack, smooth exponential decay
        let decay = (1.0 - p) * (1.0 - p);
        let flash_env = (-ev.age * 9.5).exp();
        // Crisp 1-2 frame bespoke impact window (first ~85ms after contact)
        let impact_env = if reduced || ev.age > 0.095 {
            0.0
        } else {
            (1.0 - ev.age / 0.095).powi(2)
        };
        // Smooth bell curve for gravitational / shield lenses
        let lens_env = (p * std::f32::consts::PI).sin().powi(2);

        let weight = ev.shockwave_strength * decay
            + ev.black_hole_mass * lens_env
            + ev.bubble_distort * lens_env
            + ev.heat_haze * decay
            + ev.radial_flash * flash_env;

        if weight >= best_weight {
            best_weight = weight;
            active_uv = ev.target_uv;
            color_a = ev.color_a;
            color_b = ev.color_b;
        }
        if ev.shockwave_strength * decay >= shock_str {
            shock_str = ev.shockwave_strength;
            shock_prog = (p * 1.18).clamp(0.002, 0.998);
        }
        if !reduced {
            chroma = chroma.max(ev.chroma * flash_env);
        }
        heat_haze = heat_haze.max(ev.heat_haze * decay);
        if ev.bubble_distort * lens_env > bubble_distort {
            bubble_distort = ev.bubble_distort * lens_env;
            bubble_radius = ev.bubble_radius;
        }
        if ev.black_hole_mass * lens_env > bh_mass {
            bh_mass = ev.black_hole_mass * lens_env;
            bh_radius = ev.black_hole_radius;
        }
        if ev.impact_peak * impact_env > impact_frame {
            impact_frame = ev.impact_peak * impact_env;
            impact_mode = ev.impact_mode;
            impact_angle = ev.impact_angle;
        }
        radial_flash = radial_flash.max(ev.radial_flash * flash_env);
        wash_strength = wash_strength.max(ev.wash_strength * decay);
        true
    });

    for (camera, mut settings) in &mut cameras {
        let aspect = camera
            .logical_viewport_size()
            .map(|s| (s.x / s.y.max(1.0)).clamp(0.4, 3.5))
            .unwrap_or(16.0 / 9.0);
        settings.target_time = Vec4::new(active_uv.x, active_uv.y, aspect, state.elapsed);
        settings.wave_params = Vec4::new(shock_prog, shock_str, chroma, heat_haze);
        settings.lens_params = Vec4::new(bubble_distort, bubble_radius, bh_mass, bh_radius);
        settings.impact_params = Vec4::new(impact_frame, impact_mode, impact_angle, radial_flash);
        settings.wash_a = color_a.extend(wash_strength);
        settings.wash_b = color_b.extend(0.0);
    }
}
