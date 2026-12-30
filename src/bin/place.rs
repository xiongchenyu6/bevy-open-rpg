//! Shows one painted location with people in it and saves frames, for reviewing art.
//!
//! ```text
//! cargo run --bin place -- <place> <outdir> [picture=night] [walk=start,ferry] [cast=hero,linger]
//!     [frames=120] [every=30] [zoom=1] [size=1920x1080] [rain=0.6] [mist=0.4] [quench=0:4.5:3]
//! ```
//!
//! `quench` lets the painting lose its light around a point, as far as the third number says, within two seconds.
//! A stop of the walk is the name of an anchor or a point of the map: `walk=3.6:8.7,ferry`.

use std::{collections::HashMap, f32::consts::FRAC_PI_4, time::Duration};

use bevy::{
    app::PluginsState,
    asset::RenderAssetUsages,
    camera::RenderTarget,
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, save_to_disk},
    },
    time::TimeUpdateStrategy,
    window::ExitCondition,
    winit::WinitPlugin,
};
use love_rpg::game::{
    roguelike::scene::BODY,
    world::{
        Motion, Person, Place, PlaceCamera, WorldPlugin, WorldSet,
        painting::{self, Mood, Quench, Scenery},
        people, view, world,
    },
};

/// Follows a list of spots, then stands still.
#[derive(Component)]
struct Walker {
    stops: Vec<Vec2>,
    at: Vec2,
    facing: f32,
}

#[derive(Resource)]
struct Options {
    walk: Vec<String>,
    cast: Vec<String>,
    zoom: f32,
    quench: Option<[f32; 3]>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let place = args.first().expect("which place?").clone();
    let out = args.get(1).expect("which output directory?").clone();
    let options: HashMap<&str, &str> = args
        .iter()
        .skip(2)
        .filter_map(|a| a.split_once('='))
        .collect();
    let number = |name: &str, default: f32| {
        options
            .get(name)
            .map_or(default, |v| v.parse().expect(name))
    };
    let list = |name: &str| {
        options.get(name).map_or(Vec::new(), |v| {
            v.split(',')
                .filter(|v| !v.is_empty())
                .map(String::from)
                .collect::<Vec<_>>()
        })
    };
    let size = options
        .get("size")
        .and_then(|s| s.split_once('x'))
        .map_or(UVec2::new(1920, 1080), |(w, h)| {
            UVec2::new(w.parse().expect("width"), h.parse().expect("height"))
        });
    std::fs::create_dir_all(&out).expect("output directory");

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                synchronous_pipeline_compilation: true,
                ..default()
            })
            .set(AssetPlugin {
                meta_check: bevy::asset::AssetMetaCheck::Never,
                ..default()
            })
            .disable::<WinitPlugin>(),
    )
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
        1.0 / 30.0,
    )))
    .add_plugins(WorldPlugin)
    .insert_resource(Options {
        walk: list("walk"),
        cast: list("cast"),
        zoom: number("zoom", 1.0),
        quench: options.get("quench").map(|v| {
            let parts: Vec<f32> = v.split(':').map(|n| n.parse().expect("quench")).collect();
            parts.try_into().expect("quench=x:y:reach")
        }),
    })
    .add_systems(Update, (enter, walk, dim).chain().in_set(WorldSet::Act));

    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    image.asset_usage = RenderAssetUsages::default();
    let target = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let picture: &'static str = Box::leak(
        options
            .get("picture")
            .unwrap_or(&"night")
            .to_string()
            .into_boxed_str(),
    );
    let mood = Mood {
        picture,
        rain: number("rain", 0.0),
        mist_density: number("mist", 0.0),
        wind: number("wind", Mood::NIGHT.wind),
        people: number("people", Mood::NIGHT.people),
        key_strength: number("key", Mood::NIGHT.key_strength),
        lamp_strength: number("lamp", Mood::NIGHT.lamp_strength),
        ..Mood::NIGHT
    };
    let scenery = painting::load(app.world().resource::<AssetServer>(), &place, mood);
    app.insert_resource(scenery);
    app.world_mut()
        .spawn((view::camera(), RenderTarget::Image(target.clone().into())));

    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let started = std::time::Instant::now();
    while !settled(app.world_mut()) {
        app.update();
        std::thread::sleep(Duration::from_millis(5));
        assert!(
            started.elapsed().as_secs() < 90,
            "the place never finished loading"
        );
    }
    println!("loaded in {:.1}s", started.elapsed().as_secs_f32());
    let (frames, every) = (number("frames", 60.0) as u32, number("every", 30.0) as u32);
    let started = std::time::Instant::now();
    for frame in 0..=frames {
        if frame % every == 0 {
            app.world_mut()
                .spawn(Screenshot::image(target.clone()))
                .observe(save_to_disk(format!("{out}/{frame:04}.png")));
        }
        app.update();
    }
    println!(
        "{:.1} ms a frame",
        started.elapsed().as_secs_f32() * 1000.0 / frames.max(1) as f32
    );
    for _ in 0..12 {
        app.update();
        std::thread::sleep(Duration::from_millis(30));
    }
}

fn settled(world: &mut World) -> bool {
    let ready = world.resource::<Scenery>().ready;
    let mut people = world.query::<(&Person, Has<AnimationPlayer>)>();
    let dressed = people.iter(world).all(|(_, animated)| animated);
    let expected = world.resource::<Options>().cast.len();
    ready && dressed && people.iter(world).count() == expected
}

/// Puts the cast on the first stop, side by side, and gives the camera its subject.
fn enter(
    mut commands: Commands,
    options: Res<Options>,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    assets: Res<AssetServer>,
    mut cameras: Query<&mut PlaceCamera>,
    mut done: Local<bool>,
) {
    let Some(place) = places
        .get(&scenery.place)
        .filter(|_| scenery.ready && !*done)
    else {
        return;
    };
    *done = true;
    let first = options.walk.first().map_or("start", String::as_str);
    let spot = |name: &str| {
        if let Some((x, y)) = name.split_once(':') {
            let at = Vec2::new(x.parse().expect("x"), y.parse().expect("y"));
            return (at, FRAC_PI_4 * 5.0);
        }
        let anchor = place
            .anchor(name, BODY)
            .unwrap_or_else(|| panic!("no spot called {name}: {:?}", place.anchors.keys()));
        (anchor.at, anchor.facing)
    };
    let (start, facing) = spot(first);
    for mut camera in &mut cameras {
        camera.target = place.stand(start);
        camera.zoom = options.zoom;
        camera.cut = true;
    }
    if let Some([x, y, reach]) = options.quench {
        let at = Transform::from_translation(place.stand(Vec2::new(x, y)));
        commands.spawn((Quench { reach, amount: 0.0 }, at));
    }
    for (i, name) in options.cast.iter().enumerate() {
        let side = Vec2::from_angle(facing).perp()
            * (i as f32 - (options.cast.len() - 1) as f32 / 2.0)
            * 0.95;
        let at = place
            .ground
            .nearest_open(start + side, BODY)
            .unwrap_or(start);
        let model: &'static str = Box::leak(name.clone().into_boxed_str());
        let person = people::spawn(
            &mut commands,
            &assets,
            Person::human(model),
            place.stand(at),
            facing,
        );
        let mut stops = Vec::new();
        let mut from = at;
        for name in options.walk.iter().skip(1) {
            let to = place
                .ground
                .nearest_open(spot(name).0 + side, BODY)
                .unwrap_or(spot(name).0);
            stops.extend(
                place
                    .ground
                    .path(from, to, BODY)
                    .unwrap_or_else(|| panic!("no way to {name}")),
            );
            from = to;
        }
        commands.entity(person).insert(Walker { stops, at, facing });
    }
}

fn dim(time: Res<Time>, mut quenches: Query<&mut Quench>) {
    for mut quench in &mut quenches {
        quench.amount = (quench.amount + time.delta_secs() / 2.0).min(1.0);
    }
}

fn walk(
    time: Res<Time>,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    mut walkers: Query<(&mut Walker, &mut Transform, &mut Motion)>,
    mut cameras: Query<&mut PlaceCamera>,
) {
    let Some(place) = places.get(&scenery.place) else {
        return;
    };
    let mut middle = Vec3::ZERO;
    let count = walkers.iter().count();
    for (mut w, mut transform, mut motion) in &mut walkers {
        let speed = 3.4;
        if let Some(next) = w.stops.first().copied() {
            let way = next - w.at;
            let step = speed * time.delta_secs();
            if way.length() <= step {
                w.stops.remove(0);
            }
            w.at = place.ground.slide(w.at, way.clamp_length_max(step), BODY);
            let turn = (way.to_angle() - w.facing + std::f32::consts::PI)
                .rem_euclid(std::f32::consts::TAU)
                - std::f32::consts::PI;
            w.facing += turn * (1.0 - (-10.0 * time.delta_secs()).exp());
            motion.idle = "run_light";
        } else {
            motion.idle = "idle";
        }
        transform.translation = world(w.at, place.ground.height(w.at));
        transform.rotation = people::turned(w.facing);
        middle += transform.translation / count as f32;
    }
    if count > 0 {
        for mut camera in &mut cameras {
            camera.target = middle + Vec3::Y * 0.9;
        }
    }
}
