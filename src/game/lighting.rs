//! Lights of the effects layer: a soft orb, and [`Flare`], which lights the location below it.

use bevy::prelude::*;

use super::state::AppState;

#[derive(Resource)]
pub struct LightingAssets {
    pub orb: Handle<Image>,
}

impl LightingAssets {
    pub fn load(assets: &AssetServer) -> Self {
        Self {
            orb: assets.load("effects/light_orb.png"),
        }
    }
}

/// How brightly an effect shines on the ground and people around it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Flare {
    pub colour: LinearRgba,
    pub intensity: f32,
    /// In units of the effects layer.
    pub radius: f32,
}

pub fn spawn_light(
    commands: &mut Commands,
    assets: &LightingAssets,
    pos: Vec3,
    size: f32,
    color: Color,
    exit_state: AppState,
) -> Entity {
    commands
        .spawn((
            Flare {
                colour: color.with_alpha(1.0).to_linear(),
                intensity: 0.45 + color.alpha() * 2.0,
                radius: size * 0.72,
            },
            Sprite {
                image: assets.orb.clone(),
                color,
                custom_size: Some(Vec2::splat(size)),
                ..default()
            },
            Transform::from_translation(pos),
            DespawnOnExit(exit_state),
        ))
        .id()
}
