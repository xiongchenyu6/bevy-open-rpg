//! What people leave on the ground: the dark where a foot or a body touches it, and rings where they step into water.

use bevy::{
    asset::AssetEventSystems,
    camera::visibility::NoFrustumCulling,
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    transform::TransformSystems,
};

use super::{
    Bones, Person, PersonLook, Place, map_of,
    painting::{FrameUniform, Scenery, SceneryPart, quads},
};

const MARKS: usize = 128;
/// Rings that can be on the water at once, and the seconds each lasts.
const RINGS: usize = 24;
const RING_SECS: f32 = 1.3;
/// Marks of one creature at most: it can have more bones than anybody sees.
const EACH: usize = 14;

#[derive(Clone, Copy, Debug, Default, ShaderType)]
struct Mark {
    at: Vec4,
    shape: Vec4,
}

impl Mark {
    /// A wash of ink under something `size` metres from the middle to its ends and sides.
    fn wash(at: Vec3, along: Vec2, size: Vec2, dark: f32) -> Self {
        Self {
            at: at.extend(dark),
            shape: Vec4::new(along.x, -along.y, size.x, size.y),
        }
    }

    fn ring(at: Vec3, age: f32) -> Self {
        Self {
            at: at.extend(-1.0 - age),
            shape: Vec4::ZERO,
        }
    }
}

#[derive(Clone, Debug, ShaderType)]
struct MarksUniform {
    frame: FrameUniform,
    ink: Vec4,
    marks: [Mark; MARKS],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
struct MarksMaterial {
    #[uniform(0)]
    uniform: MarksUniform,
    #[texture(1)]
    height: Handle<Image>,
}

impl Material for MarksMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/marks.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/marks.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    /// Before the people.
    fn depth_bias(&self) -> f32 {
        -3000.0
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// The sheet with all marks of the location.
#[derive(Component)]
struct Marks(Handle<MarksMaterial>);

/// Rings on the water: where, and how old.
#[derive(Resource, Default)]
struct Rings(Vec<(Vec3, f32)>);

/// Which feet are in the air.
#[derive(Component, Default)]
struct Steps([bool; 2]);

pub struct MarksPlugin;

impl Plugin for MarksPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<MarksMaterial>::default())
            .init_resource::<Rings>()
            .add_systems(
                PostUpdate,
                (lay_out, mark)
                    .chain()
                    .after(TransformSystems::Propagate)
                    .before(AssetEventSystems)
                    .run_if(resource_exists::<Scenery>),
            );
    }
}

fn lay_out(
    mut commands: Commands,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    sheets: Query<(), With<Marks>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<MarksMaterial>>,
) {
    let Some(place) = places.get(&scenery.place).filter(|_| scenery.ready) else {
        return;
    };
    if !sheets.is_empty() {
        return;
    }
    let material = materials.add(MarksMaterial {
        uniform: MarksUniform {
            frame: (&place.frame).into(),
            ink: Vec4::ZERO,
            marks: [Mark::default(); MARKS],
        },
        height: scenery.height.clone(),
    });
    commands.spawn((
        SceneryPart,
        Name::new("marks on the ground"),
        Mesh3d(meshes.add(quads(MARKS))),
        MeshMaterial3d(material.clone()),
        Marks(material),
        NoFrustumCulling,
    ));
}

/// Metres from the middle of a part of the body to its side, for the parts that touch the ground when somebody sits,
/// kneels or lies. Creatures touch it with whatever is low enough.
fn girth_of(bone: &str, who: &Person) -> Option<f32> {
    if who.moves != "human" {
        let own = !matches!(bone, "root" | "Body" | "Armature" | "chest");
        let foot = ["paw", "hoof", "heel", "claws", "foot", "ball"];
        let small = foot.iter().any(|part| bone.starts_with(part));
        return own.then_some(if small {
            0.11
        } else {
            (who.girth * 0.32).clamp(0.10, 0.45)
        });
    }
    Some(match bone {
        "pelvis" => 0.21,
        "spine_02" => 0.19,
        "head" => 0.13,
        "thigh_l" | "thigh_r" => 0.14,
        "calf_l" | "calf_r" => 0.11,
        "hand_l" | "hand_r" | "lowerarm_l" | "lowerarm_r" => 0.08,
        _ => return None,
    })
}

const FEET: [(&str, &str); 2] = [("foot_l", "ball_l"), ("foot_r", "ball_r")];

/// Goes from 1 to 0 between two heights.
fn fades(from: f32, to: f32, height: f32) -> f32 {
    let x = ((height - from) / (to - from)).clamp(0.0, 1.0);
    1.0 - x * x * (3.0 - 2.0 * x)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn mark(
    time: Res<Time>,
    mut commands: Commands,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    images: Res<Assets<Image>>,
    mut rings: ResMut<Rings>,
    sheets: Query<&Marks>,
    mut materials: ResMut<Assets<MarksMaterial>>,
    mut people: Query<(
        Entity,
        &Person,
        &PersonLook,
        &Bones,
        &GlobalTransform,
        Option<&mut Steps>,
    )>,
    bones: Query<&GlobalTransform>,
) {
    let (Some(place), Some(sheet)) = (places.get(&scenery.place), sheets.iter().next()) else {
        return;
    };
    let Some(mut material) = materials.get_mut(&sheet.0) else {
        return;
    };
    for ring in &mut rings.0 {
        ring.1 += time.delta_secs() / RING_SECS;
    }
    rings.0.retain(|ring| ring.1 < 1.0);
    let mut marks = Vec::with_capacity(MARKS);
    for (entity, who, look, skeleton, at, steps) in &mut people {
        if !look.shadow || look.dissolve > 0.8 {
            continue;
        }
        let there = 1.0 - look.dissolve;
        let level = place.ground.height(map_of(at.translation()));
        let on_ground = |p: Vec3| p.with_y(level);
        let place_of = |name: &str| Some(bones.get(skeleton.get(name)?).ok()?.translation());
        let mut lifted = [false; 2];
        if who.moves == "human" {
            for ((heel, ball), lifted) in FEET.into_iter().zip(&mut lifted) {
                let (Some(heel), Some(ball)) = (place_of(heel), place_of(ball)) else {
                    continue;
                };
                let sole = (heel.y - 0.10).min(ball.y - 0.02) - level;
                *lifted = sole > 0.05;
                let wet = scenery.wet(&images, place, on_ground(ball));
                let along = map_of(ball - heel).normalize_or(Vec2::X);
                let dark = 0.85 * fades(0.02, 0.24, sole) * there * if wet { 0.35 } else { 1.0 };
                let spread = 1.0 + sole.clamp(0.0, 0.3) * 2.0;
                marks.push(Mark::wash(
                    on_ground(heel.lerp(ball, 0.62)),
                    along,
                    Vec2::new(0.25, 0.15) * spread,
                    dark,
                ));
            }
        }
        // what the whole figure keeps from the sky
        let wide = Vec2::splat(who.girth * 2.2);
        marks.push(Mark::wash(
            on_ground(at.translation()),
            Vec2::X,
            wide,
            0.52 * there,
        ));
        let mut low: Vec<(f32, f32, Vec3)> = skeleton
            .iter()
            .filter_map(|(name, bone)| {
                let girth = girth_of(name, who)?;
                let p = bones.get(bone).ok()?.translation();
                let near = fades(girth * 0.9, girth * 2.3, p.y - level);
                (near > 0.05).then_some((near, girth, p))
            })
            .collect();
        low.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (near, girth, p) in low.into_iter().take(EACH) {
            marks.push(Mark::wash(
                on_ground(p),
                Vec2::X,
                Vec2::splat(girth * 1.25),
                0.62 * near * there,
            ));
        }
        match steps {
            Some(mut steps) => {
                for (foot, (now, before)) in lifted.into_iter().zip(steps.0).enumerate() {
                    let ball = place_of(FEET[foot].1).filter(|_| before && !now);
                    if let Some(ball) = ball.filter(|b| scenery.wet(&images, place, on_ground(*b)))
                    {
                        rings.0.push((on_ground(ball), 0.0));
                    }
                }
                steps.0 = lifted;
            }
            None => {
                commands.entity(entity).insert(Steps(lifted));
            }
        }
    }
    let surplus = rings.0.len().saturating_sub(RINGS);
    rings.0.drain(..surplus);
    marks.truncate(MARKS - rings.0.len());
    marks.extend(rings.0.iter().map(|(at, age)| Mark::ring(*at, *age)));
    marks.resize(MARKS, Mark::default());
    let u = &mut material.uniform;
    u.marks.copy_from_slice(&marks);
    u.ink = Vec4::new(0.020, 0.014, 0.030, scenery.fade);
}
