//! What a blow does to the picture itself. A heavy one leaves only ink and paper for an instant, and the air
//! ripples outwards from the victim; when the hero bleeds, red soaks in from the edges of the paper; when he
//! falls, the colours run out of it.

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

use super::{
    BattleState, CLOSING, Phase,
    feel::{self, BattleFeel, Target},
};
use crate::game::{
    PlayerStats,
    state::AppState,
    vfx::canvas::{UP, seen},
};

/// Seconds the picture stays in ink. Real time: the blow itself is held.
const INK_SECS: f32 = 0.075;
/// Seconds the ripple runs.
const RIPPLE_SECS: f32 = 0.42;

#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default, Debug, PartialEq)]
pub struct ShockView {
    /// Where it hit in the picture (0..1), the picture's aspect, how much is ink and paper.
    at: Vec4,
    /// Radius of the ripple in picture heights, its strength, how far red has soaked in (0..1), how much of
    /// the colour is gone (0..1).
    ripple: Vec4,
}

impl FullscreenMaterial for ShockView {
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

/// The last heavy blow.
#[derive(Resource, Debug)]
pub struct Shock {
    age: f32,
    /// In the units of the flat camera.
    at: Vec2,
    force: f32,
}

impl Default for Shock {
    fn default() -> Self {
        Self {
            age: f32::INFINITY,
            at: Vec2::ZERO,
            force: 0.0,
        }
    }
}

impl Shock {
    /// A blow at someone whose feet are at `feet`.
    pub fn strike(&mut self, feet: Vec3, hardest: bool) {
        *self = Self {
            age: 0.0,
            at: seen(feet + UP * 140.0).truncate(),
            force: if hardest { 1.0 } else { 0.6 },
        };
    }

    fn view(&self, uv: Vec2, aspect: f32, wound: f32, faded: f32) -> ShockView {
        let ink = (1.0 - self.age / INK_SECS).clamp(0.0, 1.0).sqrt() * self.force;
        let k = (self.age / RIPPLE_SECS).min(1.0);
        if k >= 1.0 && wound <= 0.0 && faded <= 0.0 {
            return ShockView::default();
        }
        ShockView {
            at: Vec4::new(uv.x, uv.y, aspect, ink * 0.85),
            ripple: Vec4::new(
                0.06 + 0.62 * (1.0 - (1.0 - k).powi(2)),
                self.force * (1.0 - k).powi(2) * 0.011,
                wound,
                faded,
            ),
        }
    }
}

pub struct BattleImpactPostPlugin;

impl Plugin for BattleImpactPostPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shock>()
            .add_plugins(FullscreenMaterialPlugin::<ShockView>::default())
            .add_systems(OnEnter(AppState::Battle), attach)
            .add_systems(OnExit(AppState::Battle), detach)
            .add_systems(
                Update,
                follow
                    .after(super::arena::glue)
                    .run_if(in_state(AppState::Battle)),
            );
    }
}

fn attach(
    mut commands: Commands,
    mut shock: ResMut<Shock>,
    cameras: Query<Entity, With<Camera2d>>,
) {
    *shock = Shock::default();
    for camera in &cameras {
        commands.entity(camera).insert(ShockView::default());
    }
}

fn detach(mut commands: Commands, cameras: Query<Entity, With<Camera2d>>) {
    for camera in &cameras {
        commands.entity(camera).remove::<ShockView>();
    }
}

fn follow(
    time: Res<Time>,
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    mut shock: ResMut<Shock>,
    mut cameras: Query<(&Camera, &Transform, &Projection, &mut ShockView)>,
) {
    let hp = (stats.hp + feel.pending_damage(Target::Hero)).min(stats.max_hp);
    let wound = feel::wound(
        feel.hurt_flash(),
        feel::low_hp_ratio(hp, stats.max_hp),
        feel.clock(),
    );
    let faded = if state.phase == Phase::Lost {
        (1.0 - state.timer / CLOSING).clamp(0.0, 1.0)
    } else {
        0.0
    };
    for (camera, transform, projection, mut view) in &mut cameras {
        let Projection::Orthographic(flat) = projection else {
            continue;
        };
        let size = flat.area.size().max(Vec2::ONE);
        let from = (shock.at - transform.translation.truncate()) / size;
        let aspect = camera
            .logical_viewport_size()
            .map_or(16.0 / 9.0, |s| s.x / s.y.max(1.0));
        let at = Vec2::new(0.5 + from.x, 0.5 - from.y);
        view.set_if_neq(shock.view(at, aspect, wound, faded));
    }
    shock.age += time.delta_secs();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shock_is_over_within_half_a_second_and_leaves_the_picture_alone() {
        let mut shock = Shock::default();
        assert_eq!(shock.view(Vec2::ZERO, 1.6, 0.0, 0.0), ShockView::default());
        shock.strike(Vec3::ZERO, true);
        assert!(shock.view(Vec2::ZERO, 1.6, 0.0, 0.0).at.w > 0.5);
        shock.age = INK_SECS;
        assert_eq!(shock.view(Vec2::ZERO, 1.6, 0.0, 0.0).at.w, 0.0);
        shock.age = 0.5;
        assert_eq!(shock.view(Vec2::ZERO, 1.6, 0.0, 0.0), ShockView::default());
    }

    #[test]
    fn a_wound_shows_without_a_shock() {
        let view = Shock::default().view(Vec2::ZERO, 1.6, 0.7, 0.0);
        assert_eq!((view.at.w, view.ripple.y, view.ripple.z), (0.0, 0.0, 0.7));
    }
}
