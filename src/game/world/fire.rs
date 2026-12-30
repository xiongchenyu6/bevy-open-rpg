//! Tongues and sparks over the painted flames.

use bevy::{
    asset::AssetEventSystems,
    camera::visibility::NoFrustumCulling,
    mesh::VertexAttributeValues,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use super::{
    Place,
    painting::{FrameUniform, Quench, Scenery, SceneryPart, WeatherUniform, burning, quads},
    place::Lamp,
};

const FLAMES: usize = 48;

#[derive(Clone, Debug, ShaderType)]
struct FireUniform {
    frame: FrameUniform,
    weather: WeatherUniform,
    fade: Vec4,
    flames: [Vec4; FLAMES],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct FireMaterial {
    #[uniform(0)]
    uniform: FireUniform,
    #[texture(1, visibility(vertex, fragment))]
    #[sampler(2, visibility(vertex, fragment))]
    picture: Handle<Image>,
}

impl Material for FireMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/fire.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/fire.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// After the people.
    fn depth_bias(&self) -> f32 {
        -500.0
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Component)]
struct Fires(Handle<FireMaterial>);

pub struct FirePlugin;

impl Plugin for FirePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<FireMaterial>::default())
            .add_systems(
                PostUpdate,
                burn.after(bevy::transform::TransformSystems::Propagate)
                    .before(AssetEventSystems)
                    .run_if(resource_exists::<Scenery>),
            );
    }
}

/// Tongues and sparks of a flame of this height.
fn strokes(high: f32) -> (usize, usize) {
    match high {
        h if h > 1.5 => (6, 12),
        h if h > 0.6 => (3, 5),
        h if h > 0.35 => (2, 1),
        _ => (0, 0),
    }
}

fn flames(place: &Place) -> impl Iterator<Item = (usize, &Lamp, Vec3, f32)> {
    place.lamps.iter().enumerate().filter_map(|(number, lamp)| {
        let flame = lamp.flame?;
        let foot = lamp.position.with_y(flame.foot) + place.frame.right * flame.side;
        Some((number, lamp, foot, flame.tip - flame.foot))
    })
}

fn burn(
    time: Res<Time>,
    mut commands: Commands,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    fires: Query<&Fires>,
    quenches: Query<(&Quench, &GlobalTransform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FireMaterial>>,
) {
    let Some(place) = places.get(&scenery.place).filter(|_| scenery.ready) else {
        return;
    };
    if let Some(Fires(material)) = fires.iter().next() {
        let Some(mut material) = materials.get_mut(material) else {
            return;
        };
        let u = &mut material.uniform;
        u.fade.x = scenery.fade;
        for (slot, (number, lamp, foot, high)) in u.flames.iter_mut().zip(flames(place)) {
            let t = time.elapsed_secs();
            let bright = burning(number, lamp, &scenery.mood, t, quenches.iter());
            *slot = foot.extend(if bright > 0.3 {
                high * bright.sqrt()
            } else {
                -1.0
            });
        }
        return;
    }
    if !scenery.mood.fires {
        return;
    }
    // flame, stroke, and whether it is a spark
    let mut all = Vec::new();
    for (i, (.., high)) in flames(place).take(FLAMES).enumerate() {
        let (tongues, sparks) = strokes(high);
        all.extend((0..tongues).map(|n| (i, n, 0.0)));
        all.extend((0..sparks).map(|n| (i, n, 1.0)));
    }
    if all.is_empty() {
        return;
    }
    let mut mesh = quads(all.len());
    if let Some(VertexAttributeValues::Float32x3(points)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for (point, (flame, ..)) in points.iter_mut().zip(all.iter().flat_map(|s| [s; 4])) {
            point[2] = *flame as f32;
        }
    }
    let strokes: Vec<[f32; 2]> = all
        .iter()
        .flat_map(|(_, stroke, spark)| [[*stroke as f32, *spark]; 4])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, strokes);
    let material = materials.add(FireMaterial {
        uniform: FireUniform {
            frame: (&place.frame).into(),
            weather: (&scenery.mood).into(),
            fade: Vec4::ZERO,
            flames: [Vec4::NEG_ONE; FLAMES],
        },
        picture: scenery.picture.clone(),
    });
    commands.spawn((
        SceneryPart,
        Name::new("fires"),
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(material.clone()),
        Fires(material),
        NoFrustumCulling,
    ));
}
