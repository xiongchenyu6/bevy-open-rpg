//! 3D people and creatures standing in the painting.
//!
//! A model is `people/<name>.glb` (skinned mesh, no materials) and `people/<name>.webp` (its painted
//! skin). Everyone of one build shares the clips in `people/<moves>.glb`, matched by bone names.

use std::{collections::HashMap, time::Duration};

use bevy::{
    animation::{AnimatedBy, AnimationTargetId, RepeatAnimation, transition::AnimationTransitions},
    asset::AssetEventSystems,
    camera::visibility::NoFrustumCulling,
    gltf::{Gltf, GltfAssetLabel},
    light::NotShadowCaster,
    mesh::{MeshVertexBufferLayoutRef, skinning::SkinnedMesh},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Face, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
    transform::TransformSystems,
    world_serialization::WorldInstanceReady,
};

use super::{
    Place, WorldSet,
    painting::{FrameUniform, Glow, Scenery, WeatherUniform, add_mips},
};

/// Someone standing in the location. The entity's transform is where their feet are.
#[derive(Component, Clone, Copy, Debug)]
pub struct Person {
    pub model: &'static str,
    /// Clip library they move with.
    pub moves: &'static str,
    /// Metres from the middle to the side: contact shadow and room needed to pass.
    pub girth: f32,
}

impl Person {
    pub const fn human(model: &'static str) -> Self {
        Self {
            model,
            moves: "human",
            girth: 0.3,
        }
    }
}

/// What the story or a fight does to someone's appearance.
#[derive(Component, Clone, Copy, Debug)]
pub struct PersonLook {
    pub flash: LinearRgba,
    /// How much of the flash colour covers the skin.
    pub flash_amount: f32,
    /// 0 whole, 1 gone.
    pub dissolve: f32,
    /// Opacity where scenery is in front of them.
    pub hidden: f32,
    /// Ink line in metres.
    pub outline: f32,
    pub shadow: bool,
}

impl Default for PersonLook {
    fn default() -> Self {
        Self {
            flash: LinearRgba::WHITE,
            flash_amount: 0.0,
            dissolve: 0.0,
            hidden: 0.25,
            outline: 0.013,
            shadow: true,
        }
    }
}

/// What someone is doing: a repeating clip, optionally interrupted by one that plays once.
#[derive(Component, Clone, Debug)]
pub struct Motion {
    pub idle: &'static str,
    /// Playback speed of the repeating clip.
    pub pace: f32,
    once: Option<(&'static str, f32)>,
    playing: Option<&'static str>,
    fade: f32,
    restart: bool,
    /// Stays in the last frame of the clip that played once.
    stay: bool,
    /// Holds the pose, as in ice or on the frame of a blow.
    pub frozen: bool,
}

impl Motion {
    pub fn new(idle: &'static str) -> Self {
        Self {
            idle,
            pace: 1.0,
            once: None,
            playing: None,
            fade: 0.22,
            restart: false,
            stay: false,
            frozen: false,
        }
    }

    /// Plays `clip` one time, then returns to the repeating clip.
    pub fn once(&mut self, clip: &'static str, speed: f32) {
        self.once = Some((clip, speed));
        self.restart = true;
        self.fade = 0.10;
        self.stay = false;
    }

    /// Plays `clip` one time and remains as it ends: a fall.
    pub fn end_with(&mut self, clip: &'static str, speed: f32) {
        self.once(clip, speed);
        self.stay = true;
    }

    pub fn is_busy(&self) -> bool {
        self.once.is_some()
    }

    pub fn stop(&mut self) {
        self.once = None;
        self.stay = false;
    }
}

/// Bones by name, once the model is in.
#[derive(Component, Debug)]
pub struct Bones(HashMap<String, Entity>);

impl Bones {
    pub fn get(&self, name: &str) -> Option<Entity> {
        self.0.get(name).copied()
    }
}

/// Clip libraries by name.
#[derive(Resource, Default)]
struct Libraries(HashMap<&'static str, Library>);

struct Library {
    file: Handle<Gltf>,
    graph: Handle<AnimationGraph>,
    clips: HashMap<String, AnimationNodeIndex>,
    /// Seconds of each clip.
    length: HashMap<String, f32>,
}

#[derive(Component)]
struct Dressed {
    skin: Handle<InkMaterial>,
    line: Handle<InkMaterial>,
    seed: f32,
    /// Materials of what they hold.
    held: Vec<Handle<InkMaterial>>,
}

/// Something in the right hand: `people/<name>.glb`, modelled in the axes of the hand's bone.
#[derive(Component, Clone, Copy, Debug)]
pub struct Held {
    name: &'static str,
    given: bool,
}

impl Held {
    pub const fn new(name: &'static str) -> Self {
        Self { name, given: false }
    }
}

/// A mesh in somebody's hand.
#[derive(Component)]
struct InHand(Entity);

/// Whoever no longer holds a thing has an empty hand.
fn lay_down(
    mut commands: Commands,
    mut empty: RemovedComponents<Held>,
    parts: Query<(Entity, &InHand)>,
    mut people: Query<&mut Dressed>,
) {
    for person in empty.read() {
        for (part, _) in parts.iter().filter(|(_, hand)| hand.0 == person) {
            commands.entity(part).despawn();
        }
        if let Ok(mut dressed) = people.get_mut(person) {
            dressed.held.clear();
        }
    }
}

/// Middle of the closed fist in the axes of the hand's bone.
pub const GRIP: Vec3 = Vec3::new(-0.030, 0.082, 0.0);

fn hand_over(
    mut commands: Commands,
    assets: Res<AssetServer>,
    scenery: Option<Res<Scenery>>,
    mut people: Query<(Entity, &mut Held, &Bones, &mut Dressed)>,
    mut materials: ResMut<Assets<InkMaterial>>,
) {
    let Some(scenery) = scenery else { return };
    for (person, mut held, bones, mut dressed) in &mut people {
        let Some(hand) = bones.get("hand_r").filter(|_| !held.given) else {
            continue;
        };
        held.given = true;
        let mesh = assets.load(
            GltfAssetLabel::Primitive {
                mesh: 0,
                primitive: 0,
            }
            .from_asset(format!("people/{}.glb", held.name)),
        );
        for outline in [false, true] {
            let material = materials.add(InkMaterial {
                uniform: PersonUniform::default(),
                skin: assets.load(format!("people/{}.webp", held.name)),
                height: scenery.height.clone(),
                aux: scenery.aux.clone(),
                outline,
            });
            let mut part = commands.spawn((
                InHand(person),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(GRIP),
                NoFrustumCulling,
                ChildOf(hand),
            ));
            if outline {
                part.insert(NotShadowCaster);
            }
            dressed.held.push(material);
        }
    }
}

/// A fire somebody carries. It hangs from one of their bones and dies with them.
#[derive(Component)]
struct Carried {
    by: Entity,
    strength: f32,
}

/// Creatures that burn, and the bone they burn at.
fn fire_of(model: &str) -> Option<(&'static str, Glow)> {
    let (bone, colour, strength, reach) = match model {
        "fire_wisp" => ("core", LinearRgba::rgb(1.0, 0.42, 0.12), 1.3, 4.5),
        "river_demon" => ("flame", LinearRgba::rgb(1.0, 0.70, 0.30), 0.9, 3.5),
        _ => return None,
    };
    let glow = Glow {
        colour,
        strength,
        reach,
    };
    Some((bone, glow))
}

fn burn(
    time: Res<Time>,
    people: Query<(&PersonLook, &Motion)>,
    mut fires: Query<(&Carried, &mut Glow)>,
) {
    let t = time.elapsed_secs();
    let flicker = 1.0 + 0.10 * (t * 9.0).sin() * (t * 5.3).cos();
    for (fire, mut glow) in &mut fires {
        let alive = people
            .get(fire.by)
            .ok()
            .filter(|(_, motion)| !motion.stay)
            .map_or(0.0, |(look, _)| 1.0 - look.dissolve);
        let goal = fire.strength * alive * flicker;
        glow.strength += (goal - glow.strength) * (1.0 - (-5.0 * time.delta_secs()).exp());
    }
}

/// Puts a person into the location, feet at `at`, facing `facing` radians from +x of the map.
pub fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    person: Person,
    at: Vec3,
    facing: f32,
) -> Entity {
    commands
        .spawn((
            person,
            PersonLook::default(),
            Motion::new("idle"),
            WorldAssetRoot(
                assets.load(
                    GltfAssetLabel::Scene(0).from_asset(format!("people/{}.glb", person.model)),
                ),
            ),
            Transform::from_translation(at).with_rotation(turned(facing)),
        ))
        .id()
}

/// Rotation of a model that looks along `facing` (radians from the map's +x).
pub fn turned(facing: f32) -> Quat {
    // glTF models look along +z, which is the map's -y
    Quat::from_rotation_y(facing + std::f32::consts::FRAC_PI_2)
}

#[derive(Clone, Copy, Debug, Default, ShaderType)]
struct PersonUniform {
    frame: FrameUniform,
    weather: WeatherUniform,
    feet: Vec4,
    ambient: Vec4,
    key: Vec4,
    key_colour: Vec4,
    flash: Vec4,
    look: Vec4,
    lamps: [Vec4; 8],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
#[bind_group_data(InkKey)]
struct InkMaterial {
    #[uniform(0)]
    uniform: PersonUniform,
    #[texture(1)]
    #[sampler(2)]
    skin: Handle<Image>,
    #[texture(3)]
    height: Handle<Image>,
    #[texture(4)]
    #[sampler(5)]
    aux: Handle<Image>,
    outline: bool,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct InkKey {
    outline: bool,
}

impl From<&InkMaterial> for InkKey {
    fn from(m: &InkMaterial) -> Self {
        Self { outline: m.outline }
    }
}

impl Material for InkMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/people.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/people.wgsl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "shaders/people.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::AlphaToCoverage
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.outline {
            descriptor.vertex.shader_defs.push("OUTLINE".into());
            if let Some(fragment) = &mut descriptor.fragment {
                fragment.shader_defs.push("OUTLINE".into());
            }
            descriptor.primitive.cull_mode = Some(Face::Front);
        }
        Ok(())
    }
}

pub struct PeoplePlugin;

impl Plugin for PeoplePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<InkMaterial>::default())
            .init_resource::<Libraries>()
            .add_observer(dress)
            .add_systems(
                Update,
                (open_libraries, start, lay_down, hand_over, animate, burn)
                    .chain()
                    .in_set(WorldSet::Show),
            )
            .add_systems(
                PostUpdate,
                light
                    .after(TransformSystems::Propagate)
                    .before(AssetEventSystems)
                    .run_if(resource_exists::<Scenery>),
            );
    }
}

/// Turns the plain model that just loaded into a painted, outlined, animatable person.
fn dress(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    scenery: Option<Res<Scenery>>,
    people: Query<(&Person, &Transform)>,
    children: Query<&Children>,
    names: Query<&Name>,
    meshes: Query<(&Mesh3d, Option<&SkinnedMesh>, &Transform)>,
    mut materials: ResMut<Assets<InkMaterial>>,
) {
    let (Ok((person, at)), Some(scenery)) = (people.get(ready.entity), scenery) else {
        return;
    };
    let skin = InkMaterial {
        uniform: PersonUniform::default(),
        skin: assets.load(format!("people/{}.webp", person.model)),
        height: scenery.height.clone(),
        aux: scenery.aux.clone(),
        outline: false,
    };
    let line = materials.add(InkMaterial {
        outline: true,
        ..skin.clone()
    });
    let skin = materials.add(skin);
    let mut bones = HashMap::new();
    let mut open = vec![(ready.entity, Vec::<Name>::new())];
    while let Some((entity, path)) = open.pop() {
        for child in children.get(entity).into_iter().flatten().copied() {
            let mut path = path.clone();
            if let Ok(name) = names.get(child) {
                // clip targets are named from the armature down
                if name.as_str() == "Armature" || !path.is_empty() {
                    path.push(name.clone());
                    commands.entity(child).insert((
                        AnimationTargetId::from_names(path.iter()),
                        AnimatedBy(ready.entity),
                    ));
                    bones.insert(name.to_string(), child);
                }
            }
            if let Ok((mesh, joints, transform)) = meshes.get(child) {
                commands
                    .entity(child)
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    .insert((MeshMaterial3d(skin.clone()), NoFrustumCulling));
                let mut outline = commands.spawn((
                    mesh.clone(),
                    MeshMaterial3d(line.clone()),
                    *transform,
                    NoFrustumCulling,
                    NotShadowCaster,
                    ChildOf(entity),
                ));
                if let Some(joints) = joints {
                    outline.insert(joints.clone());
                }
            }
            open.push((child, path));
        }
    }
    if let Some((bone, glow)) = fire_of(person.model)
        && let Some(bone) = bones.get(bone)
    {
        let strength = glow.strength;
        commands.entity(*bone).insert((
            glow,
            Carried {
                by: ready.entity,
                strength,
            },
        ));
    }
    let seed = (at.translation.x * 12.9 + at.translation.z * 78.2)
        .sin()
        .abs()
        * 60.0;
    commands.entity(ready.entity).insert((
        Bones(bones),
        Dressed {
            skin,
            line,
            seed,
            held: Vec::new(),
        },
    ));
}

/// Loads the clip library of everyone who needs one.
fn open_libraries(
    assets: Res<AssetServer>,
    people: Query<&Person, Added<Person>>,
    files: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    mut libraries: ResMut<Libraries>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    for person in &people {
        libraries.0.entry(person.moves).or_insert_with(|| Library {
            file: assets.load(format!("people/{}.glb", person.moves)),
            graph: Handle::default(),
            clips: HashMap::new(),
            length: HashMap::new(),
        });
    }
    for library in libraries.0.values_mut().filter(|l| l.clips.is_empty()) {
        let Some(file) = files.get(&library.file) else {
            continue;
        };
        let named: Vec<_> = file.named_animations.iter().collect();
        let (graph, nodes) =
            AnimationGraph::from_clips(named.iter().map(|(_, clip)| (*clip).clone()));
        library.graph = graphs.add(graph);
        for ((name, clip), node) in named.into_iter().zip(nodes) {
            library.clips.insert(name.to_string(), node);
            library.length.insert(
                name.to_string(),
                clips.get(clip).map_or(1.0, AnimationClip::duration),
            );
        }
    }
}

/// Gives a dressed person the player for their library.
fn start(
    mut commands: Commands,
    libraries: Res<Libraries>,
    people: Query<(Entity, &Person), (With<Dressed>, Without<AnimationPlayer>)>,
) {
    for (entity, person) in &people {
        let Some(library) = libraries
            .0
            .get(person.moves)
            .filter(|l| !l.clips.is_empty())
        else {
            continue;
        };
        commands.entity(entity).insert((
            AnimationPlayer::default(),
            AnimationTransitions::new(),
            AnimationGraphHandle(library.graph.clone()),
        ));
    }
}

fn animate(
    libraries: Res<Libraries>,
    mut people: Query<(
        &Person,
        &mut Motion,
        &mut AnimationPlayer,
        &mut AnimationTransitions,
    )>,
) {
    for (person, mut motion, mut player, mut transitions) in &mut people {
        let Some(library) = libraries.0.get(person.moves) else {
            continue;
        };
        let node = |clip: &str| library.clips.get(clip).copied();
        if let Some((clip, _)) = motion.once
            && !motion.restart
            && !motion.stay
            && node(clip)
                .and_then(|n| player.animation(n))
                .is_none_or(|a| a.is_finished())
        {
            motion.once = None;
            motion.fade = 0.22;
        }
        let (clip, speed, repeat) = match motion.once {
            Some((clip, speed)) => (clip, speed, RepeatAnimation::Never),
            None => (motion.idle, motion.pace, RepeatAnimation::Forever),
        };
        let Some(node) = node(clip) else {
            if motion.playing != Some(clip) {
                warn!("{} has no clip {clip}", person.moves);
                motion.playing = Some(clip);
                motion.once = None;
            }
            continue;
        };
        if motion.playing != Some(clip) || motion.restart {
            let first = motion.playing.is_none();
            let fade = Duration::from_secs_f32(if first { 0.0 } else { motion.fade });
            // walking and running keep the same foot forward
            let step = motion
                .playing
                .filter(|p| repeat == RepeatAnimation::Forever && is_gait(p) && is_gait(clip));
            let phase = step.and_then(|p| {
                Some(
                    player
                        .animation(library.clips.get(p).copied()?)?
                        .seek_time()
                        / library.length[p],
                )
            });
            let active = transitions.play(&mut player, node, fade);
            active.set_repeat(repeat).set_speed(speed);
            if let Some(phase) = phase {
                active.seek_to(phase.fract() * library.length[clip]);
            }
            motion.playing = Some(clip);
            motion.restart = false;
        }
        let speed = if motion.frozen { 0.0 } else { speed };
        if let Some(active) = player.animation_mut(node)
            && active.speed() != speed
        {
            active.set_speed(speed);
        }
    }
}

fn is_gait(clip: &str) -> bool {
    matches!(clip, "walk" | "walk_light" | "run" | "run_light" | "jog")
}

/// Takes each person's light from the painting around them and from the nearest lamps.
fn light(
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<InkMaterial>>,
    people: Query<(Entity, &PersonLook, &Dressed, &GlobalTransform)>,
    glows: Query<(&Glow, &GlobalTransform, Option<&Carried>)>,
) {
    let Some(place) = places.get(&scenery.place).filter(|_| scenery.ready) else {
        return;
    };
    let mood = &scenery.mood;
    for (person, look, dressed, at) in &people {
        let feet = at.translation();
        let chest = feet + Vec3::Y * 1.1;
        let ground = images
            .get(&scenery.light)
            .map_or(Vec3::splat(0.2), |i| sample(i, place.frame.uv(feet)));
        let lamp_colour = Vec3::new(mood.lamp.red, mood.lamp.green, mood.lamp.blue);
        let mut lamps: Vec<(f32, Vec4, Vec4)> = place
            .lamps
            .iter()
            .map(|l| {
                (
                    l.position,
                    if l.fire { 8.0 } else { 6.0 },
                    lamp_colour,
                    mood.lamp_strength,
                )
            })
            .chain(
                glows
                    .iter()
                    .filter(|(g, _, fire)| {
                        g.strength > 0.0 && fire.is_none_or(|fire| fire.by != person)
                    })
                    .map(|(g, p, _)| {
                        (
                            p.translation(),
                            g.reach,
                            Vec3::new(g.colour.red, g.colour.green, g.colour.blue),
                            g.strength * 1.6,
                        )
                    }),
            )
            .filter_map(|(p, reach, colour, strength)| {
                let d = p.distance(chest);
                (d < reach).then(|| (d, p.extend(reach), colour.extend(strength)))
            })
            .collect();
        lamps.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut slots = [Vec4::ZERO; 8];
        for (i, (_, at, colour)) in lamps.into_iter().take(4).enumerate() {
            slots[i * 2] = at;
            slots[i * 2 + 1] = colour;
        }
        let uniform = PersonUniform {
            frame: (&place.frame).into(),
            weather: mood.into(),
            feet: feet.extend(look.outline),
            ambient: (ground * mood.people).extend(1.0),
            key: place
                .key(mood.picture)
                .extend(mood.key_strength * mood.people),
            key_colour: Vec4::new(mood.key.red, mood.key.green, mood.key.blue, 0.55),
            flash: Vec4::new(
                look.flash.red,
                look.flash.green,
                look.flash.blue,
                look.flash_amount,
            ),
            look: Vec4::new(look.hidden, look.dissolve, dressed.seed, scenery.fade),
            lamps: slots,
        };
        for handle in [&dressed.skin, &dressed.line]
            .into_iter()
            .chain(&dressed.held)
        {
            if let Some(mut material) = materials.get_mut(handle) {
                material.uniform = uniform;
            }
        }
        if let Some(skin) = materials.get(&dressed.skin).map(|m| m.skin.clone())
            && images
                .get(&skin)
                .is_some_and(|i| i.texture_descriptor.mip_level_count == 1 && i.data.is_some())
            && let Some(mut image) = images.get_mut(&skin)
        {
            add_mips(&mut image);
        }
    }
}

/// Light stored in the picture's small companion, as linear colour.
fn sample(image: &Image, uv: Vec2) -> Vec3 {
    let size = image.size().as_vec2();
    let q = (uv * size - 0.5).clamp(Vec2::ZERO, size - 1.001);
    let (i, f) = (q.as_uvec2(), q.fract());
    let at = |dx: u32, dy: u32| {
        let c = image
            .get_color_at(i.x + dx, i.y + dy)
            .unwrap_or(Color::BLACK)
            .to_linear();
        // the file holds square roots
        Vec3::new(c.red, c.green, c.blue) * Vec3::new(c.red, c.green, c.blue)
    };
    at(0, 0)
        .lerp(at(1, 0), f.x)
        .lerp(at(0, 1).lerp(at(1, 1), f.x), f.y)
}
