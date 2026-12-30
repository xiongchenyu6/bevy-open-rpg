//! Battle effects, painted with a brush.
//!
//! An [`Effect`] is a function of time: every frame it paints what it looks like at its age onto the
//! [`Canvas`](canvas::Canvas), and nothing is remembered in between. The canvas becomes one mesh among the people of the
//! location, so strokes pass behind and in front of them.
//!
//! - [`canvas`]: strokes, marks, crystals, flames, lightning, dust and the space they live in
//! - [`skills`]: the twenty skills
//! - [`blows`]: swords, claws, guard, the ultimate, the instant of contact, companions
//! - [`status`]: what poison, fire, ice and thunder leave on someone
//! - [`mirror`]: the water of the last one, which is there on the road as well

use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages},
    camera::visibility::{NoFrustumCulling, VisibilitySystems},
    image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::{Indices, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError, VertexFormat,
    },
    shader::ShaderRef,
    transform::TransformSystems,
};

use super::{battle::BattleFeel, state::AppState, world::painting::add_mips};

pub mod blows;
pub mod canvas;
pub mod mirror;
pub mod skills;
pub mod status;

use canvas::Canvas;
pub use skills::contact_secs;
pub use status::StatusVfxState;

/// Who does it, to whom, and when it lands. Points are feet, in stage space.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub from: Vec3,
    pub to: Vec3,
    /// Seconds from the start to the contact.
    pub contact: f32,
    pub seed: f32,
}

/// Whom an effect stays with when they leave their place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    Hero,
    Foe,
}

/// How far the two are from their places, in stage space. The arena keeps it.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub(super) struct Strides {
    pub hero: Vec3,
    pub foe: Vec3,
    /// From [`blows::Site::foe_feet`] to the foe's place on this shape of screen.
    pub moved: Vec3,
}

impl Strides {
    /// Where one of the two sites is on this screen.
    pub fn site(&self, feet: Vec3) -> Vec3 {
        if feet == blows::Site::foe_feet() {
            feet + self.moved
        } else {
            feet
        }
    }
}

/// Seconds in which an effect fades that is told to leave.
const LEAVING: f32 = 0.3;

/// Something painted for a while on the battle's clock.
#[derive(Component)]
#[require(DespawnOnExit::<AppState>(AppState::Battle))]
pub struct Effect {
    age: f32,
    life: f32,
    leaving: bool,
    cue: Cue,
    host: Option<Host>,
    mirrored: bool,
    paint: Painter,
}

/// Paints an effect as it looks so many seconds after its start.
type Painter = Box<dyn Fn(&mut Canvas, f32, &Cue) + Send + Sync>;

impl Effect {
    /// Paints with `paint(canvas, seconds since the start, cue)` for `life` seconds.
    pub fn new(
        cue: Cue,
        life: f32,
        paint: impl Fn(&mut Canvas, f32, &Cue) + Send + Sync + 'static,
    ) -> Self {
        Self {
            age: 0.0,
            life,
            leaving: false,
            cue,
            host: None,
            mirrored: false,
            paint: Box::new(paint),
        }
    }

    /// Made for somebody on the left who strikes to the right, and done here from right to left.
    pub fn mirrored(mut self) -> Self {
        self.mirrored = true;
        self
    }

    /// Goes where `host` goes: `cue.to` is their feet at every moment.
    pub fn staying_with(mut self, host: Host) -> Self {
        self.host = Some(host);
        self
    }

    /// Fades from now on, then it is gone.
    fn leave(&mut self) {
        self.leaving = true;
        self.life = self.age + LEAVING;
    }
}

pub struct VfxPlugin;

impl Plugin for VfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((MaterialPlugin::<BrushMaterial>::default(), mirror::plugin))
            .init_resource::<Canvas>()
            .init_resource::<StatusVfxState>()
            .init_resource::<Strides>()
            .add_systems(Update, status::follow.run_if(in_state(AppState::Battle)))
            .add_systems(
                PostUpdate,
                (play, show)
                    .chain()
                    .in_set(Painting)
                    .after(TransformSystems::Propagate)
                    // a mesh changed or shown later than this is drawn a frame late, after the blow it
                    // belongs to
                    .before(AssetEventSystems)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .run_if(in_state(AppState::Battle)),
            );
    }
}

/// Effects are painted here; whoever adds marks of their own does it between [`play`] and [`show`].
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(super) struct Painting;

pub(super) fn play(
    feel: Res<BattleFeel>,
    strides: Res<Strides>,
    mut commands: Commands,
    mut canvas: ResMut<Canvas>,
    mut effects: Query<(Entity, &mut Effect)>,
) {
    canvas.clear();
    for (entity, mut effect) in &mut effects {
        effect.age += feel.dt();
        if effect.age >= effect.life {
            commands.entity(entity).despawn();
            continue;
        }
        let gone = match effect.host {
            None => Vec3::ZERO,
            Some(Host::Hero) => strides.hero,
            Some(Host::Foe) => strides.foe,
        };
        let cue = Cue {
            from: strides.site(effect.cue.from),
            to: strides.site(effect.cue.to) + gone,
            ..effect.cue
        };
        canvas.level(0.0);
        canvas.fade(if effect.leaving {
            1.0 - (effect.life - effect.age) / LEAVING
        } else {
            0.0
        });
        if effect.mirrored {
            let across = cue.from.x + cue.to.x;
            let cue = Cue {
                from: cue.from.with_x(cue.to.x),
                to: cue.to.with_x(cue.from.x),
                ..cue
            };
            canvas.mirrored(across, |c| (effect.paint)(c, effect.age, &cue));
        } else {
            (effect.paint)(&mut canvas, effect.age, &cue);
        }
    }
    canvas.fade(0.0);
}

const UV: MeshVertexAttribute =
    MeshVertexAttribute::new("Brush_Uv", 611_001, VertexFormat::Float32x4);
const INK: MeshVertexAttribute =
    MeshVertexAttribute::new("Brush_Ink", 611_002, VertexFormat::Unorm8x4);
const BODY: MeshVertexAttribute =
    MeshVertexAttribute::new("Brush_Body", 611_003, VertexFormat::Unorm8x4);
const LIGHT: MeshVertexAttribute =
    MeshVertexAttribute::new("Brush_Light", 611_004, VertexFormat::Unorm8x4);
const HOW: MeshVertexAttribute =
    MeshVertexAttribute::new("Brush_How", 611_005, VertexFormat::Float32x4);

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct BrushMaterial {
    #[texture(0)]
    #[sampler(1)]
    brush: Handle<Image>,
    #[texture(2)]
    #[sampler(3)]
    marks: Handle<Image>,
}

impl Material for BrushMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/brush.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/brush.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        descriptor.vertex.buffers = vec![layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            UV.at_shader_location(1),
            INK.at_shader_location(2),
            BODY.at_shader_location(3),
            LIGHT.at_shader_location(4),
            HOW.at_shader_location(5),
        ])?];
        Ok(())
    }
}

/// The sheet everything is painted on. The arena keeps its transform in step with the location.
#[derive(Component)]
pub(super) struct Sheet;

/// Hangs an empty sheet into the location. Its textures load with the fight.
pub(super) fn hang_sheet(
    mut commands: Commands,
    assets: Res<AssetServer>,
    meshes: Res<Assets<Mesh>>,
    mut materials: ResMut<Assets<BrushMaterial>>,
) {
    let texture = |name: &str, mode: ImageAddressMode| {
        assets
            .load_builder()
            .with_settings(move |s: &mut ImageLoaderSettings| {
                s.is_srgb = false;
                s.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    address_mode_u: mode,
                    address_mode_v: mode,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load(format!("effects/{name}.webp"))
    };
    commands.spawn((
        Sheet,
        // an empty mesh cannot be uploaded: there is none until something is painted
        Mesh3d(meshes.reserve_handle()),
        MeshMaterial3d(materials.add(BrushMaterial {
            brush: texture("brush", ImageAddressMode::Repeat),
            marks: texture("marks", ImageAddressMode::ClampToEdge),
        })),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        DespawnOnExit(AppState::Battle),
    ));
}

fn mesh_of(canvas: &mut Canvas) -> Mesh {
    let triangles = canvas.triangles();
    let take = std::mem::take::<Vec<[f32; 4]>>;
    let bytes = std::mem::take::<Vec<[u8; 4]>>;
    use bevy::mesh::VertexAttributeValues::Unorm8x4;
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        std::mem::take(&mut canvas.position),
    )
    .with_inserted_attribute(UV, take(&mut canvas.uv))
    .with_inserted_attribute(INK, Unorm8x4(bytes(&mut canvas.ink)))
    .with_inserted_attribute(BODY, Unorm8x4(bytes(&mut canvas.body)))
    .with_inserted_attribute(LIGHT, Unorm8x4(bytes(&mut canvas.light)))
    .with_inserted_attribute(HOW, take(&mut canvas.how))
    .with_inserted_indices(Indices::U32(triangles))
}

/// Puts this frame's canvas on the sheet.
pub(super) fn show(
    mut canvas: ResMut<Canvas>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    materials: Res<Assets<BrushMaterial>>,
    mut sheets: Query<(&Mesh3d, &MeshMaterial3d<BrushMaterial>, &mut Visibility), With<Sheet>>,
) {
    for (mesh, material, mut visibility) in &mut sheets {
        if let Some(marks) = materials.get(&material.0).map(|m| &m.marks)
            && images
                .get(marks)
                .is_some_and(|i| i.texture_descriptor.mip_level_count == 1 && i.data.is_some())
            && let Some(mut image) = images.get_mut(marks)
        {
            add_mips(&mut image);
        }
        visibility.set_if_neq(if canvas.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if !canvas.is_empty() {
            let _ = meshes.insert(&mesh.0, mesh_of(&mut canvas));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::{
        camera::visibility::VisibilityPlugin, mesh::skinning::SkinnedMeshInverseBindposes,
        state::app::StatesPlugin,
    };

    #[test]
    fn a_mirrored_effect_goes_from_the_right_to_the_left() {
        let paint = |c: &mut Canvas, cue: &Cue| {
            assert!(cue.from.x < cue.to.x, "it is painted as if from the left");
            c.stroke(&[cue.from, cue.to], 9.0, canvas::even, skills::DUST);
            c.shine(cue.to, 0xffffff, 1.0, 90.0);
        };
        let (from, to) = (Vec3::new(300.0, 0.0, 10.0), Vec3::new(-400.0, 0.0, 40.0));
        let turned = Cue {
            from: from.with_x(to.x),
            to: to.with_x(from.x),
            contact: 0.0,
            seed: 0.0,
        };
        let mut canvas = Canvas::default();
        canvas.stain(from, 20.0, skills::DUST);
        let before = canvas.position.clone();
        canvas.mirrored(from.x + to.x, |c| paint(c, &turned));
        assert_eq!(canvas.position[..before.len()], before);
        let first = canvas.position[before.len()][0];
        let last = canvas.position.last().unwrap()[0];
        assert!((first - from.x).abs() < 20.0 && (last - to.x).abs() < 20.0);
        assert!(canvas.lights[0].at.distance(to) < 0.1);
    }

    #[test]
    fn an_effect_is_seen_in_the_frame_it_begins() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            StatesPlugin,
            TransformPlugin,
            VisibilityPlugin,
        ))
        .init_asset::<Image>()
        .init_asset::<Mesh>()
        .init_asset::<SkinnedMeshInverseBindposes>()
        .init_resource::<BattleFeel>()
        .insert_state(AppState::Battle)
        .add_plugins(VfxPlugin);
        let sheet = app
            .world_mut()
            .spawn((
                Sheet,
                Mesh3d::default(),
                MeshMaterial3d::<BrushMaterial>::default(),
                Visibility::Hidden,
            ))
            .id();
        let seen = |app: &App| app.world().get::<InheritedVisibility>(sheet).unwrap().get();
        app.update();
        assert!(!seen(&app), "there is nothing on the sheet yet");
        app.world_mut()
            .spawn(Effect::new(blows::Site::hero(0.0), 1.0, |c, _, cue| {
                c.stain(cue.to, 90.0, skills::DUST);
            }));
        app.update();
        assert!(seen(&app), "the first frame of an effect is lost");
    }
}
