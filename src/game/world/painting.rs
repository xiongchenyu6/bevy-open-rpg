//! The picture of a location and everything that moves in it without being a person.

use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages},
    image::{ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    transform::TransformSystems,
};

use super::{Person, PersonLook, Place, WorldSet, place::Frame};

const LAMPS: usize = 48;
const PEOPLE: usize = 24;
const GLOWS: usize = 8;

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
    pub flicker: f32,
    /// Exposure of people against the painting.
    pub people: f32,
}

impl Mood {
    pub const NIGHT: Mood = Mood {
        picture: "night",
        key: LinearRgba::rgb(0.42, 0.62, 1.0),
        key_strength: 0.42,
        shade: LinearRgba::rgb(0.34, 0.38, 0.50),
        lamp: LinearRgba::rgb(1.0, 0.56, 0.22),
        lamp_strength: 1.5,
        mist: LinearRgba::rgb(0.075, 0.12, 0.15),
        mist_density: 0.0,
        mist_top: 0.6,
        rain: 0.0,
        wind: 0.7,
        flicker: 0.5,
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
    flicker: f32,
}

impl From<&Mood> for WeatherUniform {
    fn from(m: &Mood) -> Self {
        Self {
            mist: Vec4::new(m.mist.red, m.mist.green, m.mist.blue, m.mist_density),
            rain: m.rain,
            wind: m.wind,
            mist_top: m.mist_top,
            flicker: m.flicker,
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
    people: [Vec4; PEOPLE],
    glow_at: [Vec4; GLOWS],
    glow_colour: [Vec4; GLOWS],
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
}

impl Material for PaintingMaterial {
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

/// Somebody pointed at the ground: one stroke of the brush shows where.
#[derive(Message, Clone, Copy, Debug)]
pub struct Pointed(pub Vec3);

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
    }
}

/// Metres above the zero level that a pixel of `height.webp` stands for.
///
/// Split over red and green, as in place.wgsl: numbers, not colours.
pub fn picture_height(c: Color) -> f32 {
    let c = c.to_linear();
    (c.red * 65280.0 + c.green * 255.0) * 0.01 - 8.0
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
        let Some(image) = images.get(&self.height) else {
            return false;
        };
        let size = image.size();
        let at = (place.frame.uv(p) * size.as_vec2())
            .clamp(Vec2::ZERO, size.as_vec2() - 1.0)
            .as_uvec2();
        image
            .get_color_at(at.x, at.y)
            .is_ok_and(|c| picture_height(c) > p.y + 0.14)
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
    let files = [
        &scenery.picture,
        &scenery.height,
        &scenery.aux,
        &scenery.light,
    ];
    if !files.iter().all(|h| assets.is_loaded_with_dependencies(*h)) {
        return;
    }
    let Some(place) = places.get(&scenery.place) else {
        return;
    };
    if let Some(mut picture) = images.get_mut(&scenery.picture) {
        add_mips(&mut picture);
    }
    let mut lamps = [Vec4::ZERO; LAMPS];
    for (slot, lamp) in lamps.iter_mut().zip(&place.lamps) {
        *slot = lamp.position.extend(if lamp.fire { 2.0 } else { 1.0 });
    }
    let m = &scenery.mood;
    let frame = place.frame;
    let material = materials.add(PaintingMaterial {
        uniform: PaintingUniform {
            frame: (&frame).into(),
            weather: m.into(),
            key: place.key(m.picture).extend(m.key_strength.sqrt()),
            shade: Vec4::new(m.shade.red, m.shade.green, m.shade.blue, 1.0),
            counts: UVec4::new(place.lamps.len().min(LAMPS) as u32, 0, 0, 0),
            pointed: Vec4::W,
            lamps,
            people: [Vec4::ZERO; PEOPLE],
            glow_at: [Vec4::ZERO; GLOWS],
            glow_colour: [Vec4::ZERO; GLOWS],
        },
        picture: scenery.picture.clone(),
        height: scenery.height.clone(),
        aux: scenery.aux.clone(),
    });
    commands.spawn((
        SceneryPart,
        Name::new("painting"),
        Mesh3d(meshes.add(Rectangle::from_size(frame.size))),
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

/// Moves people, lights, the fade and what somebody pointed at into the painting's shader.
fn paint(
    time: Res<Time>,
    scenery: Res<Scenery>,
    mut pointed: MessageReader<Pointed>,
    mut materials: ResMut<Assets<PaintingMaterial>>,
    people: Query<(&Person, &PersonLook, &GlobalTransform)>,
    glows: Query<(&Glow, &GlobalTransform)>,
) {
    let Some(mut material) = materials.get_mut(&scenery.material) else {
        return;
    };
    let u = &mut material.uniform;
    u.pointed.w = (u.pointed.w + time.delta_secs() / POINTED_SECS).min(1.0);
    if let Some(Pointed(at)) = pointed.read().last() {
        u.pointed = at.extend(0.0);
    }
    u.weather = (&scenery.mood).into();
    u.shade.w = scenery.fade;
    let mut n = 0;
    for (person, look, at) in people
        .iter()
        .filter(|(_, look, _)| look.dissolve < 0.8 && look.shadow)
        .take(PEOPLE)
    {
        u.people[n] = at
            .translation()
            .extend(person.girth * (1.0 - look.dissolve));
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
