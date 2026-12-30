//! The picture of a location and everything that moves in it without being a person.

use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages},
    image::{ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    transform::TransformSystems,
};

use super::{
    Place, PlaceCamera, WorldSet, map_of,
    place::{Frame, Lamp},
    view,
};

const LAMPS: usize = 48;
const GLOWS: usize = 8;
const QUENCHES: usize = 4;

/// A part of a painting that comes to look different: a second picture of it lies next to the painting. Where that
/// one is transparent nothing changes.
struct Later {
    place: &'static str,
    painting: &'static str,
    picture: &'static str,
    /// What it shows of the painting: left upper corner and size, in parts of the painting.
    at: Vec4,
    /// Two leaves that slide together over an opening, where the picture does not just come up: the mask of the
    /// opening, its middle, and the width of a leaf in parts of the picture.
    leaves: Option<(&'static str, Vec2)>,
}

/// The upper left corner and the size of a part of a painting, in its pixels.
const fn part(x: f32, y: f32, size: f32) -> Vec4 {
    Vec4::new(x / 4608.0, y / 2880.0, size / 4608.0, size / 2880.0)
}

const LATER: [Later; 3] = [
    Later {
        place: "mirror_gallery",
        painting: "reflections",
        picture: "mirror.turned.webp",
        at: part(2110.0, 838.0, 768.0),
        leaves: None,
    },
    Later {
        place: "nuwa_altar",
        painting: "mirror",
        picture: "pearl.out.webp",
        at: part(2386.0, 1426.0, 448.0),
        leaves: None,
    },
    Later {
        place: "final_pool",
        painting: "fate",
        picture: "gate.shut.webp",
        at: part(1725.0, 0.0, 1152.0),
        leaves: Some(("gate.mask.webp", Vec2::new(0.5029, 0.3115))),
    },
];

fn later(place: &str, painting: &str) -> Option<&'static Later> {
    LATER
        .iter()
        .find(|later| later.place == place && later.painting == painting)
}

/// The pictures this painting needs beside itself.
pub fn later_files(place: &str, painting: &str) -> impl Iterator<Item = &'static str> {
    later(place, painting)
        .into_iter()
        .flat_map(|later| std::iter::once(later.picture).chain(later.leaves.map(|(mask, _)| mask)))
}

/// Light and weather of one visit to a location.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    /// Name of the painting: `places/<place>/<picture>.webp`.
    pub picture: &'static str,
    pub key: LinearRgba,
    /// How strongly the key light and its shadows show, 0..1.
    pub key_strength: f32,
    /// What a shadow on the painting multiplies towards.
    pub shade: LinearRgba,
    /// Colour of flames and lanterns.
    pub lamp: LinearRgba,
    pub lamp_strength: f32,
    pub mist: LinearRgba,
    pub mist_density: f32,
    pub mist_top: f32,
    pub rain: f32,
    pub wind: f32,
    /// How strongly lamps breathe.
    pub flicker: f32,
    /// Whether the fires painted in it burn.
    pub fires: bool,
    /// Exposure of people against the painting.
    pub people: f32,
}

impl Mood {
    pub const NIGHT: Mood = Mood {
        picture: "night",
        key: LinearRgba::rgb(0.42, 0.62, 1.0),
        key_strength: 0.42,
        shade: LinearRgba::rgb(0.33, 0.29, 0.40),
        lamp: LinearRgba::rgb(1.0, 0.56, 0.22),
        lamp_strength: 1.5,
        mist: LinearRgba::rgb(0.075, 0.12, 0.15),
        mist_density: 0.0,
        mist_top: 0.6,
        rain: 0.0,
        wind: 0.7,
        flicker: 0.5,
        fires: true,
        people: 2.3,
    };
}

#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct FrameUniform {
    centre: Vec4,
    right: Vec4,
    up: Vec4,
    view: Vec4,
}

impl From<&Frame> for FrameUniform {
    fn from(f: &Frame) -> Self {
        Self {
            centre: f.centre.extend(0.0),
            right: f.right.extend(f.size.x),
            up: f.up.extend(f.size.y),
            view: f.view.extend(0.0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct WeatherUniform {
    mist: Vec4,
    rain: f32,
    wind: f32,
    mist_top: f32,
    fires: f32,
}

impl From<&Mood> for WeatherUniform {
    fn from(m: &Mood) -> Self {
        Self {
            mist: Vec4::new(m.mist.red, m.mist.green, m.mist.blue, m.mist_density),
            rain: m.rain,
            wind: m.wind,
            mist_top: m.mist_top,
            fires: f32::from(m.fires),
        }
    }
}

#[derive(Clone, Debug, ShaderType)]
struct PaintingUniform {
    frame: FrameUniform,
    weather: WeatherUniform,
    key: Vec4,
    shade: Vec4,
    counts: UVec4,
    pointed: Vec4,
    lamps: [Vec4; LAMPS],
    flames: [Vec4; LAMPS],
    quenched: [Vec4; QUENCHES],
    quench: Vec4,
    glow_at: [Vec4; GLOWS],
    glow_colour: [Vec4; GLOWS],
    later_at: Vec4,
    later: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PaintingMaterial {
    #[uniform(0)]
    uniform: PaintingUniform,
    #[texture(1)]
    #[sampler(2)]
    picture: Handle<Image>,
    #[texture(3)]
    height: Handle<Image>,
    #[texture(4)]
    #[sampler(5)]
    aux: Handle<Image>,
    #[texture(6)]
    #[sampler(7)]
    later: Option<Handle<Image>>,
    #[texture(8)]
    leaves: Option<Handle<Image>>,
}

impl Material for PaintingMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/painting.wgsl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/painting.wgsl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// A light that moves: a carried lantern, a spell, a spirit.
#[derive(Component, Clone, Copy, Debug)]
pub struct Glow {
    pub colour: LinearRgba,
    pub strength: f32,
    /// Metres until it has faded out.
    pub reach: f32,
}

/// Takes the light out of the painting around a point of the ground: it gets dark and cold there, with a soft edge,
/// lamps go out, and a flame that is painted there sinks and is gone.
#[derive(Component, Clone, Copy, Debug)]
pub struct Quench {
    /// Metres on the ground.
    pub reach: f32,
    /// 0 leaves the light as it is painted, 1 takes all of it.
    pub amount: f32,
}

impl Quench {
    /// How much of the light at `p` is gone when this is at `at`. The same as `darkness` in painting.wgsl.
    pub fn takes(&self, at: Vec3, p: Vec3) -> f32 {
        let far = map_of(at).distance(map_of(p)) / self.reach;
        let edge = ((far - 0.55) / 0.45).clamp(0.0, 1.0);
        self.amount * (1.0 - edge * edge * (3.0 - 2.0 * edge))
    }
}

/// How bright lamp number `number` of a place burns now, 1 as it is painted.
pub fn burning<'a>(
    number: usize,
    lamp: &Lamp,
    mood: &Mood,
    t: f32,
    quenches: impl Iterator<Item = (&'a Quench, &'a GlobalTransform)>,
) -> f32 {
    let restless = match lamp.fire {
        true if !mood.fires => 0.0,
        true => mood.flicker * 1.45,
        false => mood.flicker * 0.55,
    };
    let gone = quenches
        .map(|(quench, at)| quench.takes(at.translation(), lamp.position))
        .fold(0.0, f32::max);
    (1.0 + (wander(t * 1.3, number) * 0.65 + wander(t * 7.0, number + 512) * 0.35 - 0.5) * restless)
        * (1.0 - gone)
}

/// Goes from one random height between 0 and 1 to the next with every whole step of `x`.
fn wander(x: f32, lane: usize) -> f32 {
    let height = |step: f32| {
        ((step * 12.9898 + lane as f32 * 78.233).sin() * 43758.547)
            .fract()
            .abs()
    };
    let (step, f) = (x.floor(), x.fract());
    height(step) + (height(step + 1.0) - height(step)) * f * f * (3.0 - 2.0 * f)
}

/// Somebody pointed at the ground: one stroke of the brush shows where.
#[derive(Message, Clone, Copy, Debug)]
pub struct Pointed(pub Vec3);

/// Metres that the light of a lamp goes.
const LAMP_REACH: f32 = 7.0;

/// Seconds until that stroke has dried up.
const POINTED_SECS: f32 = 0.8;

/// The location on screen. Ready once [`Scenery::ready`] is true.
#[derive(Resource)]
pub struct Scenery {
    pub name: String,
    pub mood: Mood,
    pub place: Handle<Place>,
    pub height: Handle<Image>,
    pub aux: Handle<Image>,
    pub light: Handle<Image>,
    pub picture: Handle<Image>,
    material: Handle<PaintingMaterial>,
    pub ready: bool,
    /// 0 shows everything, 1 is black.
    pub fade: f32,
    /// The pictures of the part that can change.
    changes: Vec<Handle<Image>>,
    /// How far it has changed: 0 as it is painted, 1 all the way.
    pub later: f32,
}

/// Everything spawned for the current location.
#[derive(Component)]
pub struct SceneryPart;

/// Starts loading a location; [`open`] shows it when its files are in.
pub fn load(assets: &AssetServer, name: &str, mood: Mood) -> Scenery {
    let linear = |s: &mut ImageLoaderSettings| s.is_srgb = false;
    let dir = format!("places/{name}");
    Scenery {
        name: name.into(),
        mood,
        place: assets.load(format!("{dir}/ground.place")),
        height: assets
            .load_builder()
            .with_settings(linear)
            .load(format!("{dir}/height.webp")),
        aux: assets
            .load_builder()
            .with_settings(linear)
            .load(format!("{dir}/aux.webp")),
        light: assets
            .load_builder()
            .with_settings(linear)
            .load(format!("{dir}/{}.light.webp", mood.picture)),
        picture: assets.load(format!("{dir}/{}.webp", mood.picture)),
        material: Handle::default(),
        ready: false,
        fade: 0.0,
        changes: later_files(name, mood.picture)
            .enumerate()
            .map(|(n, file)| {
                let file = format!("{dir}/{file}");
                match n {
                    0 => assets.load(file),
                    _ => assets.load_builder().with_settings(linear).load(file),
                }
            })
            .collect(),
        later: 0.0,
    }
}

/// Metres above the zero level that a pixel of `height.webp` stands for.
///
/// Split over red and green, as in place.wgsl: numbers, not colours.
pub fn picture_height(c: Color) -> f32 {
    let c = c.to_linear();
    (c.red * 65280.0 + c.green * 255.0) * 0.01 - 8.0
}

/// What `height.webp` holds where a point is drawn.
pub fn stored(picture: &Image, frame: &Frame, p: Vec3) -> Option<Color> {
    let size = picture.size();
    let at = (frame.uv(p) * size.as_vec2())
        .clamp(Vec2::ZERO, size.as_vec2() - 1.0)
        .as_uvec2();
    picture.get_color_at(at.x, at.y).ok()
}

/// Metres above the feet: what is lower lies in front of nobody, as in people.wgsl. Only plants cover the feet there, and
/// that hides nobody.
const KERB: f32 = 0.36;

/// Whether the painting is in front of a point of somebody whose feet are this high.
pub fn hides(picture: &Image, frame: &Frame, p: Vec3, feet: f32) -> bool {
    let level = (p.y + 0.14).max(feet + KERB);
    stored(picture, frame, p).is_some_and(|c| picture_height(c) > level)
}

/// Whether the painting shows this point of the ground: what is in front of it is no more than leaves or a flame.
pub fn shows(picture: &Image, frame: &Frame, ground: Vec3) -> bool {
    stored(picture, frame, ground).is_none_or(|c| {
        let firm = c.to_linear().blue < 8.0 / 255.0;
        !firm || picture_height(c) <= ground.y + KERB
    })
}

/// Share of somebody that the painting hides, by how tall and wide they are: there, and when they shift their weight
/// to the left or the right.
pub fn hidden(picture: &Image, place: &Place, at: Vec2, tall: f32, wide: f32) -> [f32; 3] {
    let frame = &place.frame;
    [0.0, -0.3, 0.3].map(|aside| {
        let feet = place.stand(at) + frame.right * aside;
        let spots: Vec<Vec3> = (1..=12)
            .flat_map(|y| (-2..=2).map(move |x| (x as f32 / 4.0, y as f32 / 12.0)))
            .map(|(x, y)| feet + frame.right * x * wide + Vec3::Y * y * tall)
            .collect();
        let gone = spots.iter().filter(|p| hides(picture, frame, **p, feet.y));
        gone.count() as f32 / spots.len() as f32
    })
}

/// Whether somebody can be seen of whom the painting hides so much.
pub fn is_seen(hidden: [f32; 3]) -> bool {
    hidden[0] <= 0.10 && hidden[1].max(hidden[2]) <= 0.35
}

/// The location without its pictures, for runs that nobody watches.
pub fn load_ground(assets: &AssetServer, name: &str, mood: Mood) -> Scenery {
    Scenery::bare(
        name,
        mood,
        assets.load(format!("places/{name}/ground.place")),
    )
}

impl Scenery {
    /// Whether painted scenery is in front of a point.
    pub fn covers(&self, images: &Assets<Image>, place: &Place, p: Vec3) -> bool {
        let picture = images.get(&self.height);
        picture
            .and_then(|picture| stored(picture, &place.frame, p))
            .is_some_and(|c| picture_height(c) > p.y + 0.14)
    }

    /// Whether the painting shows water at a point.
    pub fn wet(&self, images: &Assets<Image>, place: &Place, p: Vec3) -> bool {
        let picture = images.get(&self.height);
        picture
            .and_then(|picture| stored(picture, &place.frame, p))
            .is_some_and(|c| (c.to_linear().blue - 128.0 / 255.0).abs() < 0.01)
    }

    pub fn bare(name: &str, mood: Mood, place: Handle<Place>) -> Self {
        Self {
            name: name.into(),
            mood,
            place,
            height: Handle::default(),
            aux: Handle::default(),
            light: Handle::default(),
            picture: Handle::default(),
            material: Handle::default(),
            ready: false,
            fade: 0.0,
            changes: Vec::new(),
            later: 0.0,
        }
    }
}

pub struct PaintingPlugin;

impl Plugin for PaintingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<PaintingMaterial>::default())
            .add_message::<Pointed>()
            .insert_resource(DirectionalLightShadowMap { size: 2048 })
            .add_systems(
                Update,
                open.before(WorldSet::Act)
                    .run_if(resource_exists::<Scenery>),
            )
            .add_systems(
                PostUpdate,
                // a light's strength and its place must be of the same frame, and of the one that is drawn
                paint
                    .after(TransformSystems::Propagate)
                    .before(AssetEventSystems)
                    .run_if(resource_exists::<Scenery>),
            );
    }
}

fn open(
    mut commands: Commands,
    mut scenery: ResMut<Scenery>,
    assets: Res<AssetServer>,
    places: Res<Assets<Place>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<PaintingMaterial>>,
) {
    if scenery.ready || scenery.picture == Handle::default() {
        return;
    }
    let is_loaded = [
        &scenery.picture,
        &scenery.height,
        &scenery.aux,
        &scenery.light,
    ]
    .into_iter()
    .chain(&scenery.changes)
    .all(|file| assets.is_loaded_with_dependencies(file));
    if !is_loaded {
        return;
    }
    let Some(place) = places.get(&scenery.place) else {
        return;
    };
    let changed = scenery.changes.first().cloned();
    for picture in std::iter::once(&scenery.picture).chain(&changed) {
        if let Some(mut picture) = images.get_mut(picture) {
            add_mips(&mut picture);
        }
    }
    let m = &scenery.mood;
    let part = later(&scenery.name, m.picture);
    let leaves = part.and_then(|later| later.leaves);
    let frame = place.frame;
    let material = materials.add(PaintingMaterial {
        uniform: PaintingUniform {
            frame: (&frame).into(),
            weather: m.into(),
            key: place.key(m.picture).extend(m.key_strength.sqrt()),
            shade: Vec4::new(m.shade.red, m.shade.green, m.shade.blue, 1.0),
            counts: UVec4::ZERO,
            pointed: Vec4::W,
            lamps: [Vec4::ZERO; LAMPS],
            flames: [Vec4::ZERO; LAMPS],
            quenched: [Vec4::ZERO; QUENCHES],
            quench: Vec4::ZERO,
            glow_at: [Vec4::ZERO; GLOWS],
            glow_colour: [Vec4::ZERO; GLOWS],
            later_at: part.map_or(Vec4::ZERO, |later| later.at),
            later: leaves.map_or(Vec4::ZERO, |(_, leaves)| leaves.extend(0.0).extend(0.0)),
        },
        picture: scenery.picture.clone(),
        height: scenery.height.clone(),
        aux: scenery.aux.clone(),
        later: changed,
        leaves: scenery.changes.get(1).cloned(),
    });
    // fine enough for the light of a candle, which is worked out at its corners
    let canvas = Plane3d::new(Vec3::Z, frame.size / 2.0);
    let canvas = canvas.mesh().subdivisions(127).build();
    commands.spawn((
        SceneryPart,
        Name::new("painting"),
        Mesh3d(meshes.add(canvas)),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(frame.centre + frame.view * 60.0)
            .with_rotation(frame.rotation()),
        NotShadowCaster,
    ));
    commands.spawn((
        SceneryPart,
        Name::new("key light"),
        DirectionalLight {
            shadow_maps_enabled: true,
            illuminance: 1.0,
            ..default()
        },
        // the camera hangs 100 m back: one tight cascade around the ground it sees
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 82.0,
            maximum_distance: 118.0,
            first_cascade_far_bound: 118.0,
            ..default()
        }
        .build(),
        Transform::default().looking_to(-place.key(m.picture), Vec3::Y),
    ));
    scenery.material = material;
    scenery.ready = true;
}

/// Moves lights, the fade and what somebody pointed at into the painting's shader.
#[allow(clippy::too_many_arguments)]
fn paint(
    time: Res<Time>,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    mut pointed: MessageReader<Pointed>,
    mut materials: ResMut<Assets<PaintingMaterial>>,
    glows: Query<(&Glow, &GlobalTransform)>,
    quenches: Query<(&Quench, &GlobalTransform)>,
    cameras: Query<(&Camera, &GlobalTransform, &Projection), With<PlaceCamera>>,
) {
    let (Some(mut material), Some(place)) = (
        materials.get_mut(&scenery.material),
        places.get(&scenery.place),
    ) else {
        return;
    };
    let u = &mut material.uniform;
    u.pointed.w = (u.pointed.w + time.delta_secs() / POINTED_SECS).min(1.0);
    if let Some(Pointed(at)) = pointed.read().last() {
        u.pointed = at.extend(0.0);
    }
    u.weather = (&scenery.mood).into();
    u.shade.w = scenery.fade;
    u.later.z = if scenery.changes.is_empty() {
        0.0
    } else {
        scenery.later
    };
    // the lamps whose light reaches what the camera shows
    let shown = cameras.iter().next().map(|(camera, eye, projection)| {
        let aspect = camera.logical_viewport_size().map_or(1.8, |s| s.x / s.y);
        let high = view::visible_height(projection) / 2.0;
        let middle = place.frame.plane(eye.translation());
        Rect::from_center_half_size(middle, Vec2::new(high * aspect, high) + LAMP_REACH)
    });
    let mut n = 0;
    for (number, lamp) in place.lamps.iter().enumerate() {
        let at = place.frame.plane(lamp.position);
        if n == LAMPS || shown.is_some_and(|shown| !shown.contains(at)) {
            continue;
        }
        let bright = burning(
            number,
            lamp,
            &scenery.mood,
            time.elapsed_secs(),
            quenches.iter(),
        );
        u.lamps[n] = lamp.position.extend(bright - 1.0);
        let high = lamp.flame.map_or(0.0, |f| f.tip - f.foot);
        let fall = if high > 1.5 {
            0.10
        } else if lamp.fire {
            0.25
        } else {
            0.55
        };
        u.flames[n] = lamp.flame.map_or(Vec4::ZERO, |flame| {
            let foot = lamp.position.with_y(flame.foot) + place.frame.right * flame.side;
            let foot = place.frame.plane(foot);
            foot.extend(high * place.frame.up.y).extend(0.0)
        });
        u.flames[n].w = fall;
        n += 1;
    }
    u.counts.x = n as u32;
    let mut n = 0;
    for (quench, at) in quenches
        .iter()
        .filter(|(q, _)| q.amount > 0.0)
        .take(QUENCHES)
    {
        u.quenched[n] = at.translation().extend(quench.reach);
        u.quench[n] = quench.amount;
        n += 1;
    }
    u.counts.y = n as u32;
    let mut n = 0;
    for (glow, at) in glows.iter().filter(|(g, _)| g.strength > 0.0).take(GLOWS) {
        u.glow_at[n] = at.translation().extend(glow.reach);
        u.glow_colour[n] = Vec4::new(
            glow.colour.red,
            glow.colour.green,
            glow.colour.blue,
            glow.strength,
        );
        n += 1;
    }
    u.counts.z = n as u32;
}

/// `n` squares, one behind the other, for a shader that puts each in its place: corners from -1 to 1, and the number
/// of the square on z.
pub fn quads(n: usize) -> Mesh {
    let corner = |i: usize| {
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[x, y]| [x, y, i as f32])
    };
    let points: Vec<[f32; 3]> = (0..n).flat_map(corner).collect();
    let faces = (0..n as u32).flat_map(|i| [0, 1, 2, 0, 2, 3].map(|c| i * 4 + c));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_indices(Indices::U32(faces.collect()))
}

/// Adds smaller versions of an 8-bit RGBA picture so it stays calm when drawn below full size.
pub fn add_mips(image: &mut Image) {
    let size = image.texture_descriptor.size;
    let (mut w, mut h) = (size.width as usize, size.height as usize);
    let Some(data) = image.data.as_mut() else {
        return;
    };
    if image.texture_descriptor.mip_level_count > 1 || data.len() != w * h * 4 {
        return;
    }
    let (mut start, mut levels) = (0, 1);
    while w > 64 && h > 64 {
        let (nw, nh) = (w / 2, h / 2);
        let mut next = Vec::with_capacity(nw * nh * 4);
        let above = &data[start..];
        for y in 0..nh {
            let (a, b) = (&above[y * 2 * w * 4..], &above[(y * 2 + 1) * w * 4..]);
            for x in 0..nw {
                for c in 0..4 {
                    let i = x * 8 + c;
                    next.push(
                        ((a[i] as u16 + a[i + 4] as u16 + b[i] as u16 + b[i + 4] as u16 + 2) / 4)
                            as u8,
                    );
                }
            }
        }
        start += w * h * 4;
        data.extend(next);
        (w, h) = (nw, nh);
        levels += 1;
    }
    image.texture_descriptor.mip_level_count = levels;
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

    #[test]
    fn mips_halve_down_to_the_smallest_side() {
        let size = Extent3d {
            width: 512,
            height: 256,
            depth_or_array_layers: 1,
        };
        let mut image = Image::new_fill(
            size,
            TextureDimension::D2,
            &[40, 80, 120, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        add_mips(&mut image);
        assert_eq!(image.texture_descriptor.mip_level_count, 3);
        let data = image.data.unwrap();
        assert_eq!(data.len(), (512 * 256 + 256 * 128 + 128 * 64) * 4);
        assert_eq!(&data[data.len() - 4..], &[40, 80, 120, 255]);
    }

    #[test]
    fn a_painted_height_hides_what_is_lower_and_nothing_higher() {
        let mut images = Assets::<Image>::default();
        // 10.00 m above the lowest level of -8 m: a surface two metres high everywhere
        let [high, low] = 1000u16.to_be_bytes();
        let size = Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        };
        let mut scenery = Scenery::bare("sketch", Mood::NIGHT, Handle::default());
        scenery.height = images.add(Image::new_fill(
            size,
            TextureDimension::D2,
            &[high, low, 0, 255],
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::default(),
        ));
        let place = Place::sketch(&[], |_| false);
        let covers = |y: f32| scenery.covers(&images, &place, Vec3::Y * y);
        assert!(covers(1.7) && !covers(2.1));
    }
}
