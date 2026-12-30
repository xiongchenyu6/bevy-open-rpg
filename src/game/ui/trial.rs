//! Lays screens out as the game does, without drawing them, to see that everything on them fits.

use std::time::Duration;

use bevy::{
    camera::{ComputedCameraValues, RenderTargetInfo, visibility::VisibilityPlugin},
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::MouseButtonInput,
    },
    mesh::skinning::SkinnedMeshInverseBindposes,
    prelude::*,
    state::app::StatesPlugin,
    text::{TextLayoutInfo, TextPlugin},
    time::TimeUpdateStrategy,
    ui::{UiGlobalTransform, UiPlugin},
    window::{PrimaryWindow, WindowResolution},
};

use super::{Canvas, ink::Paint, vista::Vista};
use crate::game::{
    core::{GameFont, Intent},
    state::AppState,
    world::Place,
};

/// Two desktops, two phones held upright and one that lies.
pub const SHAPES: [Vec2; 5] = [
    Vec2::new(1280.0, 720.0),
    Vec2::new(1024.0, 768.0),
    Vec2::new(480.0, 1040.0),
    Vec2::new(480.0, 854.0),
    Vec2::new(1040.0, 480.0),
];

/// A frame of the trial.
const FRAME: f32 = 1.0 / 30.0;

/// The game without a picture: its clock, its input, its letters and its layout.
pub fn app(screen: Vec2) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/assets").into(),
            ..default()
        },
        StatesPlugin,
        InputPlugin,
        TransformPlugin,
    ))
    .init_asset::<Image>()
    .init_asset::<Mesh>()
    .init_asset::<SkinnedMeshInverseBindposes>()
    .init_asset::<TextureAtlasLayout>()
    .init_asset::<Paint>()
    .init_asset::<Vista>()
    .init_asset::<Place>()
    .add_plugins((VisibilityPlugin, TextPlugin, UiPlugin))
    .init_state::<AppState>()
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
        FRAME,
    )))
    .insert_resource(Canvas(screen))
    .init_resource::<Intent>();
    let size = screen.as_uvec2();
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            resolution: WindowResolution::new(size.x, size.y),
            ..default()
        },
    ));
    app.world_mut().spawn((
        Camera2d,
        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: size,
                    scale_factor: 1.0,
                }),
                ..default()
            },
            ..default()
        },
    ));
    let assets = app.world().resource::<AssetServer>().clone();
    let font = GameFont::load(&assets);
    while !font.files().all(|file| assets.is_loaded(file)) {
        std::thread::sleep(Duration::from_millis(1));
        app.update();
    }
    app.insert_resource(font);
    app
}

/// Goes to another part of the game, also when it is there already.
pub fn enter(app: &mut App, state: AppState) {
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(state);
    app.update();
}

pub fn state(app: &App) -> AppState {
    *app.world().resource::<State<AppState>>().get()
}

/// Presses one of the keys that mean something everywhere, for one frame.
pub fn press(app: &mut App, key: impl FnOnce(&mut Intent)) {
    key(&mut app.world_mut().resource_mut::<Intent>());
    app.update();
}

fn window(app: &mut App) -> Entity {
    let mut windows = app.world_mut().query_filtered::<Entity, With<Window>>();
    windows.single(app.world()).expect("there is one window")
}

/// Strikes a key of the keyboard and lets it go.
pub fn strike(app: &mut App, key: KeyCode) {
    let window = window(app);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: key,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
        app.update();
    }
}

/// Moves the pointer to the middle of what `found` picks.
pub fn point<C: Component>(app: &mut App, found: impl Fn(&C) -> bool) {
    let mut all = app.world_mut().query::<(&C, &UiGlobalTransform)>();
    let at = all
        .iter(app.world())
        .find(|(mark, _)| found(mark))
        .map(|(_, at)| at.translation)
        .expect("there is something to point at");
    let window = window(app);
    let mut window = app.world_mut().get_mut::<Window>(window).unwrap();
    window.set_cursor_position(Some(at));
    app.update();
}

/// Points at what `found` picks and presses.
pub fn click<C: Component>(app: &mut App, found: impl Fn(&C) -> bool) {
    point(app, found);
    let window = window(app);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window,
        });
        app.update();
    }
}

/// Lets that many seconds go by.
pub fn wait(app: &mut App, secs: f32) {
    for _ in 0..(secs / FRAME).ceil() as usize {
        app.update();
    }
}

fn area(world: &World, entity: Entity) -> Option<Rect> {
    let size = world.get::<ComputedNode>(entity)?.size;
    let at = world.get::<UiGlobalTransform>(entity)?.translation;
    Some(Rect::from_center_size(at, size))
}

/// Every text that is shown, and where its letters lie.
fn texts(app: &mut App) -> Vec<(Entity, String, Rect)> {
    let mut found = Vec::new();
    let mut all = app.world_mut().query::<(
        Entity,
        &Text,
        &ComputedNode,
        &TextLayoutInfo,
        &InheritedVisibility,
    )>();
    let world = app.world();
    for (entity, text, node, letters, shown) in all.iter(world) {
        if text.0.is_empty() || !shown.get() {
            continue;
        }
        let place = area(world, entity).expect("a text has a place");
        // what is too long for its node sticks out to the right and below
        let over = (letters.size - node.size).max(Vec2::ZERO);
        let place = Rect::from_corners(place.min, place.max + over);
        found.push((entity, text.0.clone(), place));
    }
    found
}

/// Where the letters end that are lowest on the screen.
pub fn lowest(app: &mut App) -> f32 {
    let ends = texts(app).into_iter().map(|(_, _, place)| place.max.y);
    ends.fold(0.0, f32::max)
}

/// Where everything lies that `found` picks.
pub fn places<C: Component>(app: &mut App, found: impl Fn(&C) -> bool) -> Vec<Rect> {
    let mut all = app.world_mut().query::<(Entity, &C)>();
    let world = app.world();
    let picked = all.iter(world).filter(|(_, mark)| found(mark));
    picked
        .filter_map(|(entity, _)| area(world, entity))
        .collect()
}

fn ancestors(world: &World, entity: Entity) -> impl Iterator<Item = Entity> {
    let mut at = entity;
    std::iter::from_fn(move || {
        at = world.get::<ChildOf>(at)?.parent();
        Some(at)
    })
}

/// Everything that is written lies on the screen and inside what it is written on, no text covers
/// another one, and a finger can hit what is to be pressed.
pub fn assert_fits(app: &mut App, what: &str) {
    let texts = texts(app);
    assert!(!texts.is_empty(), "{what}: nothing is written");
    let world = app.world();
    let Canvas(size) = *world.resource::<Canvas>();
    // letters have a little air around them, brush letters begin beside their place, seals hang askew
    const AIR: f32 = 5.0;
    for (i, (entity, text, place)) in texts.iter().enumerate() {
        let around = ancestors(world, *entity).filter_map(|e| area(world, e));
        for room in around.chain([Rect::from_corners(Vec2::ZERO, size)]) {
            let room = room.inflate(AIR);
            assert!(
                room.contains(place.min) && room.contains(place.max),
                "{what} on {size}: \"{text}\" at {place:?} sticks out of {room:?}"
            );
        }
        for (_, other, there) in &texts[i + 1..] {
            let shared = place.intersect(*there).size();
            assert!(
                shared.min_element() <= AIR,
                "{what} on {size}: \"{text}\" at {place:?} and \"{other}\" at {there:?}"
            );
        }
    }
    let canvas = world.resource::<Canvas>();
    let finger = if canvas.narrow() || canvas.short() {
        60.0
    } else {
        44.0
    };
    let mut buttons = world
        .try_query_filtered::<&ComputedNode, With<Button>>()
        .expect("nodes are known");
    for button in buttons.iter(world) {
        let side = button.size.min_element();
        assert!(side >= finger, "{what} on {size}: {side} high");
    }
}
