//! Rain over the painting, in strokes of the brush. The shader does all of it.

use bevy::{
    camera::visibility::NoFrustumCulling,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use super::{
    Place, WorldSet,
    painting::{FrameUniform, Scenery, SceneryPart, WeatherUniform, quads},
};

/// Drops on their way when it pours and the camera shows as much of a place as it ever does.
const DROPS: usize = 2000;

#[derive(Clone, Debug, ShaderType)]
struct RainUniform {
    frame: FrameUniform,
    weather: WeatherUniform,
    fade: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct RainMaterial {
    #[uniform(0)]
    uniform: RainUniform,
    #[texture(1, visibility(vertex, fragment))]
    height: Handle<Image>,
    #[texture(2, visibility(vertex, fragment))]
    #[sampler(3, visibility(vertex, fragment))]
    aux: Handle<Image>,
    #[texture(4, visibility(vertex, fragment))]
    #[sampler(5, visibility(vertex, fragment))]
    picture: Handle<Image>,
}

impl Material for RainMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/rain.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/rain.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// After people and flames, before the strokes of a fight.
    fn depth_bias(&self) -> f32 {
        -400.0
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Component)]
struct Drops(Handle<RainMaterial>);

pub struct RainPlugin;

impl Plugin for RainPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<RainMaterial>::default())
            .add_systems(
                Update,
                rain.in_set(WorldSet::Show)
                    .run_if(resource_exists::<Scenery>),
            );
    }
}

fn rain(
    mut commands: Commands,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    drops: Query<&Drops>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<RainMaterial>>,
) {
    let Some(place) = places.get(&scenery.place).filter(|_| scenery.ready) else {
        return;
    };
    if let Some(Drops(material)) = drops.iter().next() {
        let fades = materials
            .get(material)
            .is_some_and(|m| m.uniform.fade.x != scenery.fade);
        if fades && let Some(mut material) = materials.get_mut(material) {
            material.uniform.fade.x = scenery.fade;
        }
        return;
    }
    if scenery.mood.rain <= 0.0 {
        return;
    }
    let material = materials.add(RainMaterial {
        uniform: RainUniform {
            frame: (&place.frame).into(),
            weather: (&scenery.mood).into(),
            fade: Vec4::new(scenery.fade, DROPS as f32, 0.0, 0.0),
        },
        height: scenery.height.clone(),
        aux: scenery.aux.clone(),
        picture: scenery.picture.clone(),
    });
    commands.spawn((
        SceneryPart,
        Name::new("rain"),
        Mesh3d(meshes.add(quads(DROPS * 2))),
        MeshMaterial3d(material.clone()),
        Drops(material),
        NoFrustumCulling,
    ));
}
