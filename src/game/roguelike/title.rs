//! The first picture: a lake at night, the name of the game written over it, and the way in.

use bevy::{asset::UntypedAssetId, prelude::*};

use super::{RunState, save, scene::RunSceneState, skill};
use crate::game::{
    InteractiveInputState,
    core::{Intent, PlayerStats, Rng},
    state::AppState,
    ui::{
        Canvas, INK, NOT_YET, PAPER, TEXT,
        ink::{Brush, Drawn, Kit, Paint, Tone},
        pieces,
        unroll::node,
        vista::{Canvases, MIST, Scene, Vista, settled},
    },
    web_runtime::{self, Files, StageAt},
};

pub struct TitlePlugin;

impl Plugin for TitlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Menu>()
            .init_resource::<SettingOut>()
            .add_systems(OnEnter(AppState::Title), open)
            .add_systems(
                Update,
                (
                    (
                        fetch,
                        input,
                        paint,
                        (open_cover, look_around, pieces::press_seals),
                    )
                        .chain()
                        .run_if(in_state(AppState::Title)),
                    set_out.run_if(in_state(AppState::Title).or_else(in_state(AppState::Ending))),
                )
                    .chain(),
            );
    }
}

/// What can be chosen here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    GoOn,
    Anew,
}

/// Where a journey stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stand {
    pub place: &'static str,
    pub chapter: &'static str,
}

impl Stand {
    pub fn of(run: &RunState) -> Self {
        Self {
            place: run.journey_beat().title,
            chapter: run.chapter_def().title,
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Menu {
    /// The journey that can be gone on with.
    pub saved: Option<Stand>,
    /// There is none, but one from before the story was told anew.
    pub bygone: bool,
    selected: usize,
    /// The saved journey is about to be given up; the same press again does it.
    pub sure: bool,
}

impl Menu {
    fn entries(&self) -> &'static [Entry] {
        if self.saved.is_some() {
            &[Entry::GoOn, Entry::Anew]
        } else {
            &[Entry::Anew]
        }
    }

    pub fn select(&mut self, index: usize) {
        if index < self.entries().len() && index != self.selected {
            self.selected = index;
            self.sure = false;
        }
    }

    /// Nobody loses a journey by a single press.
    fn press(&mut self) -> Option<Entry> {
        let entry = self.entries()[self.selected];
        if entry == Entry::Anew && self.saved.is_some() && !self.sure {
            self.sure = true;
            return None;
        }
        Some(entry)
    }
}

/// What was decided. It happens as soon as the stage is there, which a browser may have to fetch.
#[derive(Resource, Default)]
pub struct SettingOut(Option<(Entry, StageAt)>);

impl SettingOut {
    pub fn begin(&mut self, entry: Entry, stage: StageAt) {
        web_runtime::fetch_stage(stage, false);
        self.0 = Some((entry, stage));
    }
}

fn open(
    interactive: Option<Res<InteractiveInputState>>,
    mut menu: ResMut<Menu>,
    picture: Option<ResMut<FirstPicture>>,
) {
    if let Some(mut picture) = picture {
        picture.seen = 0.0;
    }
    // runs that follow a script leave the player's own journey alone
    let (saved, bygone) = if interactive.is_some() {
        let saved = save::load_saved_run().map(|saved| Stand::of(&saved.run));
        (saved, saved.is_none() && save::has_bygone_run())
    } else {
        (menu.saved, menu.bygone)
    };
    *menu = Menu {
        saved,
        bygone,
        ..default()
    };
}

fn input(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    interactive: Option<Res<InteractiveInputState>>,
    mut intent: ResMut<Intent>,
    mut menu: ResMut<Menu>,
    mut setting_out: ResMut<SettingOut>,
    picture: Option<Res<FirstPicture>>,
    strokes: Query<(&Choice, &Interaction), Changed<Interaction>>,
) {
    if !picture.is_some_and(|picture| picture.listening()) {
        intent.clear();
        return;
    }
    let hover_allowed = interactive
        .as_ref()
        .is_none_or(|state| state.pointer_warm_secs > 0.0);
    for (choice, interaction) in &strokes {
        let pressed = *interaction == Interaction::Pressed;
        if pressed || *interaction == Interaction::Hovered && hover_allowed {
            menu.select(choice.0);
            intent.confirm |= pressed;
        }
    }
    let digits = [KeyCode::Digit1, KeyCode::Digit2];
    if let Some(index) = keys.and_then(|k| digits.iter().position(|d| k.just_pressed(*d)))
        && index < menu.entries().len()
    {
        menu.select(index);
        intent.confirm = true;
    }
    if intent.up || intent.left {
        let before = menu.selected.saturating_sub(1);
        menu.select(before);
    }
    if intent.down || intent.right {
        let after = menu.selected + 1;
        menu.select(after);
    }
    if intent.cancel {
        menu.sure = false;
    }
    let decided = if intent.confirm { menu.press() } else { None };
    intent.clear();
    if let Some(entry) = decided {
        let stage = match entry {
            Entry::GoOn if interactive.is_some() => {
                save::load_saved_run().map_or((0, 0), |saved| (saved.run.chapter, saved.run.stage))
            }
            _ => (0, 0),
        };
        setting_out.begin(entry, stage);
    }
}

fn set_out(
    mut commands: Commands,
    mut setting_out: ResMut<SettingOut>,
    interactive: Option<Res<InteractiveInputState>>,
    mut stats: ResMut<PlayerStats>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<AppState>>,
    time: Res<Time<Real>>,
) {
    let Some((entry, stage)) = setting_out.0 else {
        return;
    };
    match web_runtime::stage_files(stage) {
        Files::Coming => return,
        Files::Missing => {
            setting_out.0 = None;
            return;
        }
        Files::Here => setting_out.0 = None,
    }
    commands.remove_resource::<RunSceneState>();
    if entry == Entry::GoOn
        && interactive.is_some()
        && let Some(saved) = save::load_saved_run()
    {
        *stats = saved.stats;
        *rng = saved.rng;
        commands.insert_resource(saved.run);
        next.set(if let Some(scene) = saved.scene {
            commands.insert_resource(scene);
            AppState::RunScene
        } else {
            AppState::NodeMap
        });
        return;
    }
    if interactive.is_some() {
        save::clear_saved_run();
    }
    *stats = PlayerStats::default();
    stats.atk += 2;
    stats.def += 1;
    stats.potions += 1;
    rng.0 ^= (moment(&time) << 16) | 1;
    let mut run = RunState::new(&mut rng);
    run.skills = skill::starting_skills(&mut rng);
    commands.insert_resource(run);
    next.set(AppState::NodeMap);
}

/// A number that no two journeys begin with.
fn moment(time: &Time<Real>) -> u64 {
    // a browser has no wall clock here, but nobody presses twice at the same nanosecond
    #[cfg(target_arch = "wasm32")]
    return time.elapsed().as_nanos() as u64;
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = time;
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.subsec_nanos() as u64)
    }
}

/// Everything the title is painted from, besides the shaders. Of the last two only the one for the
/// shape of the screen is needed.
pub const SHOWN: [&str; 7] = [
    "ui/ink/name.webp",
    "ui/ink/stroke.webp",
    "ui/ink/blot.webp",
    "ui/paper/seal.webp",
    MIST,
    "ui/title/wide.webp",
    "ui/title/tall.webp",
];

/// The files of the title. It is shown when they are all there, and a browser waits for that before it
/// shows the game.
#[derive(Resource)]
pub struct FirstPicture {
    canvas: Canvas,
    painting: Canvases,
    pieces: [Handle<Image>; 4],
    /// Everything is there, and since when it can be seen.
    ready: bool,
    seen: f32,
}

impl FirstPicture {
    fn load(assets: &AssetServer, canvas: Canvas) -> Self {
        let upright = canvas.0.y > canvas.0.x;
        Self {
            canvas,
            painting: Canvases::load(assets, SHOWN[if upright { 6 } else { 5 }]),
            pieces: std::array::from_fn(|i| assets.load(SHOWN[i])),
            ready: false,
            seen: 0.0,
        }
    }

    pub fn files(&self) -> impl Iterator<Item = UntypedAssetId> {
        let pieces = self.pieces.iter().map(|image| image.id().untyped());
        self.painting.files().into_iter().chain(pieces)
    }

    /// Whether one can choose already.
    pub fn listening(&self) -> bool {
        self.seen > NOT_YET
    }
}

fn fetch(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    canvas: Res<Canvas>,
    mut images: ResMut<Assets<Image>>,
    picture: Option<ResMut<FirstPicture>>,
) {
    let Some(mut picture) = picture.filter(|p| p.canvas == *canvas) else {
        commands.insert_resource(FirstPicture::load(&assets, *canvas));
        return;
    };
    if picture.ready {
        picture.seen += time.delta_secs();
    } else if picture.files().all(|file| settled(&assets, file)) {
        picture.painting.smooth(&mut images);
        picture.ready = true;
    }
}

/// Ink that draws back from the picture, from the moon outwards.
#[derive(Component)]
struct Cover(f32);

const OPENS: f32 = 0.45;

fn open_cover(
    time: Res<Time>,
    mut commands: Commands,
    mut paints: ResMut<Assets<Paint>>,
    mut covers: Query<(Entity, &mut Cover, &MaterialNode<Paint>)>,
) {
    for (entity, mut cover, node) in &mut covers {
        cover.0 += time.delta_secs().min(0.05) / OPENS;
        if cover.0 >= 1.0 {
            commands.entity(entity).despawn();
        } else if let Some(mut paint) = paints.get_mut(&node.0) {
            paint.spread(EaseFunction::QuadraticIn.sample_clamped(cover.0));
        }
    }
}

/// How far the picture gives way when the pointer is at the edge of the screen.
const GAZE: f32 = 0.006;

/// The eye follows the pointer a little, which tells near from far.
fn look_around(
    time: Res<Time>,
    windows: Query<&Window>,
    pictures: Query<&MaterialNode<Vista>>,
    mut vistas: ResMut<Assets<Vista>>,
) {
    let Some(at) = windows.iter().find_map(|window| {
        let at = window.cursor_position()?;
        Some(at / window.size() * 2.0 - 1.0)
    }) else {
        return;
    };
    let goal = at.clamp(Vec2::NEG_ONE, Vec2::ONE) * GAZE;
    let by = 1.0 - (-time.delta_secs() * 2.5).exp();
    for picture in &pictures {
        let now = vistas.get(&picture.0).map_or(goal, |v| v.scene.gaze);
        if now.distance(goal) > 0.00002
            && let Some(mut vista) = vistas.get_mut(&picture.0)
        {
            vista.scene.gaze = now.lerp(goal, by);
        }
    }
}

#[derive(Component)]
struct TitleRoot;

/// The stroke of one entry, and its place in the list.
#[derive(Component, Clone, Copy)]
struct Choice(usize);

#[derive(Component)]
struct Entries;

/// Where things are for the size of the screen.
#[derive(Debug)]
struct Layout {
    scene: Scene,
    moon: Vec2,
    name: Rect,
    seal: Rect,
    /// Of the lowest stroke; the others stand above it.
    stroke: Rect,
}

/// Width of the written name in heights.
const NAME: f32 = 382.0 / 1358.0;
const GAP: f32 = 12.0;
/// An entry has its words on the wet part of the stroke, before it runs dry.
const STROKE: Vec2 = Vec2::new(452.0, 74.0);

fn layout(canvas: &Canvas) -> Layout {
    let Vec2 { x: w, y: h } = canvas.0;
    let upright = h > w;
    let (high, corner) = if upright {
        ((h * 0.5).min(620.0), Vec2::new(w * 0.08, h * 0.04))
    } else {
        (h * 0.88, Vec2::new((w * 0.066).max(24.0), h * 0.05))
    };
    let name = Rect::from_corners(corner, corner + Vec2::new(high * NAME, high));
    // beside the last stroke, which is drawn out below the others
    let side = (high * 0.105).max(50.0);
    let seal = Vec2::new(corner.x + high * 0.012, name.max.y - high * 0.01 - side);
    let foot = if upright {
        Vec2::new(((w - STROKE.x) * 0.5).max(20.0), h - 34.0 - STROKE.y)
    } else {
        Vec2::new(name.max.x + w * 0.035, name.max.y - STROKE.y)
    };
    let night = Scene {
        // the hero and his moon to the right of the name
        keep: Vec2::new(0.7, 0.3),
        body: Vec2::new(0.76, 0.50),
        reach: Vec2::new(0.21, 0.56),
        gaze: Vec2::ZERO,
        seen: 0.93,
        shore: 0.66,
        shade: 0.46,
        mist: 0.55,
        lamps: 1.0,
        lanterns: 1.0,
        rain: 0.0,
        wind: 0.008,
        water: 0.0,
        strands: [
            vec4(0.841, 0.157, 0.073, 0.025),
            vec4(0.756, 0.187, 0.038, 0.068),
        ],
    };
    Layout {
        scene: if upright {
            Scene {
                keep: Vec2::new(0.0, 0.5),
                body: Vec2::new(0.51, 0.70),
                reach: Vec2::new(0.28, 0.32),
                shore: 0.60,
                shade: 0.10,
                strands: [
                    vec4(0.664, 0.487, 0.003, 0.065),
                    vec4(0.495, 0.488, -0.026, 0.037),
                ],
                ..night
            }
        } else {
            night
        },
        moon: canvas.0
            * if upright {
                vec2(0.60, 0.15)
            } else {
                vec2(0.75, 0.20)
            },
        name,
        seal: Rect::from_corners(seal, seal + side),
        stroke: Rect::from_corners(foot, foot + STROKE),
    }
}

#[allow(clippy::too_many_arguments)]
fn paint(
    mut commands: Commands,
    mut kit: Kit,
    mut vistas: ResMut<Assets<Vista>>,
    picture: Option<Res<FirstPicture>>,
    menu: Res<Menu>,
    mut painted: Local<Option<(Canvas, Menu)>>,
    roots: Query<Entity, With<TitleRoot>>,
    entries: Query<Entity, With<Entries>>,
    mut strokes: Query<(&Choice, &mut Tone)>,
) {
    let Some(picture) = picture.filter(|p| p.ready) else {
        return;
    };
    let before = painted.filter(|_| !roots.is_empty());
    *painted = Some((picture.canvas, *menu));
    let at = layout(&picture.canvas);
    let Some((_, before)) = before.filter(|(shape, _)| *shape == picture.canvas) else {
        for root in &roots {
            commands.entity(root).despawn();
        }
        let whole = || node(Rect::from_corners(Vec2::ZERO, picture.canvas.0));
        let vista = vistas.add(picture.painting.show(at.scene));
        let cover = kit.cover(INK, at.moon, picture.canvas.0);
        commands
            .spawn((TitleRoot, DespawnOnExit(AppState::Title), whole()))
            .with_children(|root| {
                root.spawn((MaterialNode(vista), whole()));
                root.spawn((Cover(0.0), cover));
                write_name(root, &mut kit, &at);
                root.spawn((Entries, whole()))
                    .with_children(|list| write_entries(list, &mut kit, &at, &menu, Some(0.22)));
            });
        return;
    };
    if before.saved != menu.saved || before.sure != menu.sure {
        for list in &entries {
            commands
                .entity(list)
                .despawn_children()
                .with_children(|list| write_entries(list, &mut kit, &at, &menu, None));
        }
    }
    for (choice, mut tone) in &mut strokes {
        tone.set_if_neq(Tone(pieces::stroke_colour(choice.0 == menu.selected)));
    }
}

fn write_name(root: &mut ChildSpawnerCommands, kit: &mut Kit, at: &Layout) {
    let name = kit.written("name", PAPER);
    root.spawn((name, node(at.name), Drawn::after(0.05, 0.50)));
    let side = at.seal.width();
    root.spawn(node(at.seal)).with_children(|place| {
        pieces::stamp(place, kit, "逍遥", side, pieces::pressed_after(0.50));
    });
}

/// Said to whoever comes back to a journey that nobody can go on with.
const TOLD_ANEW: &str = "故事已重写，旧旅程难续，还请从头再走一遭。";

/// A few words on a stroke of ink above `foot`, drawn at `opening`.
fn write_note(
    list: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    foot: Rect,
    text: &str,
    opening: Option<f32>,
) {
    const SIZE: f32 = 21.0;
    // the brush runs dry beyond the words
    const LEFT: f32 = 28.0;
    const RIGHT: f32 = 100.0;
    const AIR: f32 = 14.0;
    let text = pieces::phrased(text, SIZE, foot.width() - LEFT - RIGHT);
    let high = text.lines().count() as f32 * SIZE * 1.45 + 2.0 * AIR;
    let below = foot.min.y - GAP;
    let ground = kit.paint(Brush::Stroke, INK.with_alpha(0.74));
    let area = Node {
        padding: UiRect::left(Val::Px(LEFT)),
        align_items: AlignItems::Center,
        ..node(Rect::new(foot.min.x, below - high, foot.max.x, below))
    };
    let mut stroke = list.spawn((ground, area));
    let mut words = Entity::PLACEHOLDER;
    stroke.with_children(|stroke| {
        let text = (kit.words(text, SIZE, TEXT), TextLayout::no_wrap());
        words = stroke.spawn(text).id();
    });
    if let Some(at) = opening {
        stroke.insert(Drawn::after(at, 0.26));
        let mut commands = list.commands();
        commands.entity(words).insert(Drawn::after(at + 0.06, 0.18));
    }
}

/// `opening` is the moment at which the first stroke is drawn, when the screen opens.
fn write_entries(
    list: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    menu: &Menu,
    opening: Option<f32>,
) {
    if menu.bygone {
        write_note(list, kit, at.stroke, TOLD_ANEW, opening);
    }
    let count = menu.entries().len();
    for (index, entry) in menu.entries().iter().enumerate() {
        let up = (count - 1 - index) as f32 * (at.stroke.height() + GAP);
        let area = Rect::from_corners(at.stroke.min - Vec2::Y * up, at.stroke.max - Vec2::Y * up);
        let row = Node {
            padding: UiRect::left(Val::Px(33.0)),
            align_items: AlignItems::Center,
            column_gap: Val::Px(15.0),
            ..node(area)
        };
        let (name, lines) = match (entry, menu.saved) {
            (Entry::GoOn, Some(stand)) => (
                "继续",
                // the volume and its name, with room between them
                Some((stand.place, stand.chapter.replace(" · ", "  "))),
            ),
            (Entry::Anew, Some(_)) if menu.sure => (
                "新的旅程",
                Some(("旧的旅程就此结束", "再按一次便启程".into())),
            ),
            _ => ("新的旅程", None),
        };
        let start = opening.map(|at| at + 0.05 * index as f32);
        let mut words = Vec::new();
        let stroke = pieces::stroke(
            list,
            kit,
            row,
            pieces::stroke_colour(index == menu.selected),
            Choice(index),
            |row, kit| {
                let name = (kit.title(name, 35.0, TEXT), TextLayout::no_wrap());
                words.push(row.spawn(name).id());
                let Some((first, second)) = lines else { return };
                row.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|column| {
                    let first = (kit.words(first, 19.0, TEXT), TextLayout::no_wrap());
                    words.push(column.spawn(first).id());
                    let second = (kit.words(second, 17.0, PAPER), TextLayout::no_wrap());
                    words.push(column.spawn(second).id());
                });
            },
        );
        if let Some(start) = start {
            let mut commands = list.commands();
            commands.entity(stroke).insert(Drawn::after(start, 0.26));
            for word in words {
                commands
                    .entity(word)
                    .insert(Drawn::after(start + 0.06, 0.18));
            }
        }
    }
}

#[cfg(test)]
#[path = "title_tests.rs"]
mod tests;
