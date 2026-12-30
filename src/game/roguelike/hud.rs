//! What a stage writes over the painting: vitals, the next thing to do, a small map, names and hints
//! next to people, and the title while a location opens.

use std::borrow::Cow;

use bevy::{ecs::system::SystemParam, prelude::*, ui::UiSystems};

use super::super::{
    InteractiveInputState,
    core::{Intent, PlayerStats},
    state::AppState,
    ui::{
        CORAL, Canvas, GOLD, GOLD_BRIGHT, HEALTH, INK, JADE, MUTED, PAPER, SPIRIT, TEXT, Tooltip,
        VERMILION, VIOLET, even,
        ink::{Brush, Drawn, Foreseen, Kit, Level, Paint, Tone},
        pieces,
    },
    world::{PlaceCamera, painting::Scenery, view},
};
use super::{
    JourneyBeat, RunState,
    atlas::{Action, Atlas, View},
    book::{HudBagButton, InventoryOpen},
    cast::Unseen,
    dialogue_ui,
    event::RunDialogue,
    graph::NodeKind,
    plate, puzzle,
    scene::{Footing, Notice, RunSceneState, SceneMarker, Target},
    stages::{FOX, event_actor},
};

/// Everything that makes room for a conversation, and the shape it was laid out for.
#[derive(Component)]
pub(super) struct HudRoot {
    narrow: bool,
}

/// Health or spirit of the hero: its gauge, and the number beside it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Vital {
    Hp,
    Mp,
}

#[derive(Component, Clone, Copy)]
pub(super) enum Line {
    Gold,
    Potions,
    Task,
}

/// The ring around the hero's face; it reddens when he is badly hurt.
#[derive(Component)]
pub(crate) struct Ring;

/// The plate with the hero's face, wherever it is shown.
#[derive(SystemParam)]
pub(crate) struct Plate<'w, 's> {
    gauges: Query<'w, 's, (&'static Vital, &'static mut Level)>,
    numbers: Query<'w, 's, (&'static Vital, &'static mut Text), Without<Line>>,
    rings: Query<'w, 's, &'static mut Tone, With<Ring>>,
}

impl Plate<'_, '_> {
    /// `hp` is what the plate shows of his health: a blow that has not landed yet is not in it.
    pub fn show(&mut self, stats: &PlayerStats, hp: i32) {
        let part = |now: i32, max: i32| (now as f32 / max.max(1) as f32).clamp(0.0, 1.0);
        let of = |vital: Vital| match vital {
            Vital::Hp => (hp, stats.max_hp),
            Vital::Mp => (stats.mp, stats.max_mp),
        };
        for (vital, mut level) in &mut self.gauges {
            let (now, max) = of(*vital);
            level.set_if_neq(Level(part(now, max)));
        }
        for (vital, mut text) in &mut self.numbers {
            let (now, max) = of(*vital);
            text.set_if_neq(Text(format!("{}/{max}", now.max(0))));
        }
        for mut tone in &mut self.rings {
            tone.set_if_neq(Tone(if part(hp, stats.max_hp) < 0.3 {
                VERMILION
            } else {
                PAPER
            }));
        }
    }
}

/// What there is to do of one kind; it fades when all of it is done.
#[derive(Component)]
pub(super) struct Goal(NodeKind);

/// The mark for having done all there was of one kind.
#[derive(Component)]
pub(super) struct Done(NodeKind);

#[derive(Component)]
pub(super) struct Errand;

/// Follows a point of the location.
#[derive(Component)]
pub(super) struct Pinned {
    at: Vec3,
    /// Pixels above the point.
    lift: f32,
}

/// Over something that can be used, or at the edge of the screen on the side where it is.
#[derive(Component)]
pub(super) struct Badge {
    marker: usize,
    /// Every part of a mechanism has its own.
    part: Option<usize>,
}

impl Badge {
    fn thing(&self) -> Target {
        match self.part {
            Some(part) => Target::Part(self.marker, part),
            None => Target::Marker(self.marker),
        }
    }
}

/// The badges as something to press.
#[derive(SystemParam)]
pub(super) struct Signs<'w, 's> {
    badges: Query<
        'w,
        's,
        (
            &'static Badge,
            &'static ComputedNode,
            &'static UiGlobalTransform,
        ),
    >,
}

impl Signs<'_, '_> {
    /// What the badge at this point of the screen stands for, with some room around it for a finger. In real pixels.
    pub fn at(&self, point: Vec2) -> Option<Target> {
        const ROOM: f32 = 8.0;
        let mut hit = self.badges.iter().filter(|(_, node, at)| {
            let room = ROOM / node.inverse_scale_factor();
            let badge = Rect::from_center_size(at.translation, node.size());
            node.size().min_element() > 0.0 && badge.inflate(room).contains(point)
        });
        hit.next().map(|(badge, ..)| badge.thing())
    }
}

/// Pressing it leads the hero to the nearest thing of this kind.
#[derive(Component)]
pub(super) struct Leads(pub NodeKind);

/// What the hero can do right now. Pressing it does it.
#[derive(Component)]
pub struct Prompt;

#[derive(Component)]
pub(super) struct PromptText;

#[derive(Component)]
pub(super) struct PromptKey;

#[derive(Component)]
pub(super) struct Rising {
    text: String,
    age: f32,
    life: f32,
}

/// Ink over the screen until the location is there. With its name on it, the ink draws back to a patch behind the
/// words, and is gone once they could be read.
#[derive(Component)]
pub(super) struct Veil {
    age: f32,
    open: f32,
    named: bool,
}

impl Veil {
    fn new(named: bool) -> Self {
        let (age, open) = (0.0, 0.0);
        Self { age, open, named }
    }
}

const DRAW_BACK: f32 = 0.9;
const READ: f32 = 2.5;
const LEAVE: f32 = 0.6;
const PATCH: f32 = 0.5;
/// Room at either side of the words under the small map, and the size of their letters.
const MARGIN: f32 = 2.0;
const AIM: f32 = 18.0;

/// The hero, the way out, or something left to do.
#[derive(Component)]
pub struct MapDot(usize);

const DOTS: usize = 16;

/// A dot for everyone who matters, on a picture of the location.
fn map_dots(map: &mut ChildSpawnerCommands, dot: f32) {
    for i in 0..DOTS {
        map.spawn((
            MapDot(i),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(dot),
                height: Val::Px(dot),
                margin: UiRect {
                    left: Val::Px(-dot / 2.0),
                    top: Val::Px(-dot / 2.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(dot)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(GOLD),
            BorderColor::all(INK),
        ));
    }
}

pub fn marker_colour(kind: NodeKind) -> Color {
    match kind {
        NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => CORAL,
        NodeKind::Rest | NodeKind::Spring => JADE,
        NodeKind::Puzzle => VIOLET,
        NodeKind::Market | NodeKind::Chest => GOLD,
        _ => PAPER,
    }
}

pub(super) fn move_dots(
    scene: Option<Res<RunSceneState>>,
    footing: Footing,
    mut dots: Query<(&MapDot, &mut Node, &mut BackgroundColor)>,
) {
    let (Some(scene), Some(place)) = (scene, footing.place()) else {
        return;
    };
    let mut shown: Vec<(Vec2, Color)> = Vec::new();
    shown.extend(scene.at.map(|at| (at, Color::WHITE)));
    let way_on = if scene.gate_open() { JADE } else { MUTED };
    shown.extend(scene.exit.map(|(at, _)| (at, way_on)));
    for (i, marker) in scene.markers.iter().enumerate() {
        if scene.knows(i) {
            let left = scene.left_of(i).into_iter();
            shown.extend(left.map(|t| (scene.position_of(t), marker_colour(marker.kind))));
        }
    }
    for (dot, mut node, mut colour) in &mut dots {
        let shown = shown.get(dot.0).copied();
        node.display = if shown.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if let Some((at, tint)) = shown {
            let uv = place.frame.uv(place.stand(at));
            (node.left, node.top) = (Val::Percent(uv.x * 100.0), Val::Percent(uv.y * 100.0));
            colour.0 = tint;
        }
    }
}

/// The picture of what waits there.
pub fn marker_icon(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Fight => "fight",
        NodeKind::Elite => "elite",
        NodeKind::Event => "event",
        NodeKind::Story => "story",
        NodeKind::Rest => "camp",
        NodeKind::Market => "market",
        NodeKind::Puzzle => "puzzle",
        NodeKind::Boss => "boss",
        NodeKind::Chest => "chest",
        NodeKind::Spring => "spring",
        NodeKind::Guide => "guide",
    }
}

/// People and finds speak for themselves; the rest is pointed out from afar.
fn has_badge(kind: NodeKind) -> bool {
    !kind.optional() && kind != NodeKind::Fight
}

/// What using a marker is called: verb and name.
fn invitation(run: &RunState, scene: &RunSceneState, target: Target) -> String {
    let index = match target {
        Target::Part(marker, part) => {
            let riddle = puzzle::riddle(scene.map);
            let read = scene.markers[marker].content > 0;
            return if read {
                format!("{}{}", riddle.verb, riddle.parts[part])
            } else {
                format!("查看{}", riddle.title)
            };
        }
        Target::Marker(index) => index,
        Target::Bystander(_) => return "搭话".into(),
    };
    let marker = &scene.markers[index];
    match marker.kind {
        NodeKind::Fight | NodeKind::Elite => {
            let name = super::super::battle::foe_name(marker.content);
            if marker.watch.alert < 1.0 {
                format!("偷袭 {name}")
            } else {
                format!("迎战 {name}")
            }
        }
        NodeKind::Boss => "拔剑上前".into(),
        NodeKind::Event if event_actor(marker.content).is_some_and(|(who, _)| who != FOX) => {
            "搭话".into()
        }
        NodeKind::Event => "上前查看".into(),
        NodeKind::Story => super::content::pick_story(run.chapter, marker.content)
            .title
            .into(),
        NodeKind::Rest => "歇脚".into(),
        NodeKind::Market => "看看货物".into(),
        NodeKind::Chest => "打开宝箱".into(),
        NodeKind::Spring => "喝一口清水".into(),
        NodeKind::Guide => format!(
            "与{}交谈",
            super::page::name_of(super::stages::guide_actor(scene.map))
        ),
        NodeKind::Puzzle => format!("查看{}", puzzle::riddle(scene.map).title),
    }
}

fn scope() -> impl Bundle {
    DespawnOnExit(AppState::RunScene)
}

fn at_corner(left: Val, right: Val, top: Val, bottom: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left,
        right,
        top,
        bottom,
        ..default()
    }
}

/// Dark enough behind the words to read them on a sunlit courtyard.
fn wash() -> Color {
    INK.with_alpha(0.78)
}

pub(super) fn spawn(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    scenery: Option<Res<Scenery>>,
    unseen: Option<Res<Unseen>>,
) {
    let (Some(run), Some(scene), None) = (run, scene, unseen) else {
        return;
    };
    let there = scenery.as_ref().is_some_and(|s| s.ready);
    let picture = scenery.map(|s| s.picture.clone()).unwrap_or_default();
    stand(&mut commands, &mut kit, &canvas, &run, &scene, picture);
    let parts = puzzle::riddle(scene.map).parts.len();
    let badges = scene.markers.iter().enumerate();
    let badges = badges.filter(|(_, marker)| has_badge(marker.kind));
    for (badge, marker) in badges.flat_map(|(i, marker)| {
        let parts: Vec<Option<usize>> = match marker.kind {
            NodeKind::Puzzle => (0..parts).map(Some).collect(),
            _ => vec![None],
        };
        let badge = move |part| (Badge { marker: i, part }, marker);
        parts.into_iter().map(badge)
    }) {
        let ground = kit.paint(Brush::Blot, INK.with_alpha(0.84));
        commands
            .spawn((
                badge,
                Pinned {
                    at: Vec3::ZERO,
                    lift: 0.0,
                },
                scope(),
                ground,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(46.0),
                    height: Val::Px(46.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    display: Display::None,
                    ..default()
                },
                GlobalZIndex(4),
            ))
            .with_child(kit.icon(marker_icon(marker.kind), 28.0, marker_colour(marker.kind)));
    }
    let ground = kit.paint(Brush::Stroke, INK.with_alpha(0.90));
    let key = kit.paint(Brush::Dab, PAPER);
    commands
        .spawn((
            Prompt,
            Button,
            Pinned {
                at: Vec3::ZERO,
                lift: 0.0,
            },
            scope(),
            ground,
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::new(Val::Px(24.0), Val::Px(56.0), Val::Px(10.0), Val::Px(10.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(6),
        ))
        .with_children(|prompt| {
            prompt
                .spawn((
                    PromptKey,
                    key,
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(2.0)),
                        ..default()
                    },
                ))
                .with_child(kit.words("空格", 16.0, INK));
            prompt.spawn((PromptText, kit.words("", 21.0, TEXT)));
        });
    plate::spawn(&mut commands, scope());
    dialogue_ui::spawn(&mut commands, scope());
    // a new place gets its title; back from a fight it is still open; gone on with, it comes out of the ink
    if !scene.intro_shown {
        title(&mut commands, &mut kit, &canvas, &run);
    } else if !there {
        let ground = kit.flood(INK, 1.0);
        commands.spawn((Veil::new(false), scope(), ground, over_all()));
    }
}

/// Vitals, map and buttons, for a wide or a narrow screen.
fn stand(
    commands: &mut Commands,
    kit: &mut Kit,
    canvas: &Canvas,
    run: &RunState,
    scene: &RunSceneState,
    picture: Handle<Image>,
) {
    let narrow = canvas.narrow();
    vitals(
        commands,
        kit,
        narrow,
        (HudRoot { narrow }, scope()),
        |row, kit| {
            for (icon, colour, line, tip) in [
                ("coin", GOLD, Line::Gold, "铜钱，货摊上用得着"),
                ("item", JADE, Line::Potions, "灵药，战斗中能救急"),
            ] {
                row.spawn((
                    Interaction::default(),
                    Tooltip(tip.into()),
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|purse| {
                    purse.spawn(kit.icon(icon, 25.0, colour));
                    purse.spawn((line, kit.words("", 19.0, TEXT)));
                });
            }
        },
    );
    whereabouts(commands, kit, narrow, run, scene, picture);
    for (i, (icon, tip)) in [("bag", "行囊（Esc）"), ("map", "地图（M），再按 M 看全程")]
        .into_iter()
        .enumerate()
    {
        let ground = kit.paint(Brush::Blot, INK.with_alpha(0.80));
        let mut button = commands.spawn((
            HudRoot { narrow },
            scope(),
            Button,
            Tooltip(tip.into()),
            ground,
            Node {
                width: Val::Px(68.0),
                height: Val::Px(68.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..at_corner(
                    Val::Auto,
                    Val::Px(16.0 + 74.0 * i as f32),
                    Val::Auto,
                    Val::Px(14.0),
                )
            },
        ));
        button.with_child(kit.icon(icon, 38.0, PAPER));
        if i == 0 {
            button.insert(HudBagButton);
        } else {
            button.insert(Action::Open(View::Here));
        }
    }
}

/// The hero's face, health and spirit in the upper left corner, and below them what `row` adds. A fight shows
/// the same plate in the same place.
pub(crate) fn vitals(
    commands: &mut Commands,
    kit: &mut Kit,
    narrow: bool,
    marks: impl Bundle,
    row: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit),
) {
    let inset = if narrow { 10.0 } else { 122.0 };
    let ground = kit.paint(Brush::Stroke, wash());
    commands
        .spawn((
            marks,
            Node {
                height: Val::Px(116.0),
                padding: UiRect {
                    left: Val::Px(inset),
                    right: Val::Px(34.0),
                    top: Val::Px(15.0),
                    bottom: Val::ZERO,
                },
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                ..at_corner(Val::Px(12.0), Val::Auto, Val::Px(10.0), Val::Auto)
            },
        ))
        .with_children(|hud| {
            hud.spawn((
                ground,
                at_corner(
                    Val::Px(inset - 74.0),
                    Val::Px(-26.0),
                    Val::Px(0.0),
                    Val::Px(2.0),
                ),
            ));
            if !narrow {
                let side = |inset: f32, size: f32| Node {
                    width: Val::Px(size),
                    height: Val::Px(size),
                    ..at_corner(Val::Px(inset), Val::Auto, Val::Px(inset), Val::Auto)
                };
                let face = ImageNode::new(kit.assets.load("faces/hero.webp"));
                hud.spawn((
                    face,
                    Node {
                        // its edge lies under the ring
                        border_radius: BorderRadius::MAX,
                        ..side(10.0, 96.0)
                    },
                ));
                let ring = kit.paint(Brush::Enso, PAPER);
                hud.spawn((Ring, side(0.0, 116.0), ring, Tone(PAPER)));
            }
            let long = if narrow { 156.0 } else { 208.0 };
            for (vital, colour, width, height, size) in [
                (Vital::Hp, HEALTH, long, 19.0, 19.0),
                (Vital::Mp, SPIRIT, long * 0.8, 16.0, 17.0),
            ] {
                let bar = kit.gauge(colour, 1.0);
                hud.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        vital,
                        bar,
                        Foreseen::default(),
                        Node {
                            width: Val::Px(width),
                            height: Val::Px(height),
                            ..default()
                        },
                    ));
                    row.spawn(Node::default()).with_children(|number| {
                        number.spawn(pieces::touch(kit));
                        number.spawn((vital, kit.words("", size, TEXT)));
                    });
                });
            }
            hud.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(20.0),
                ..default()
            })
            .with_children(|below| row(below, kit));
        });
}

fn map_size(narrow: bool) -> Vec2 {
    if narrow {
        Vec2::new(190.0, 120.0)
    } else {
        Vec2::new(236.0, 150.0)
    }
}

/// The small map, the place's name and what is left to do in it.
fn whereabouts(
    commands: &mut Commands,
    kit: &mut Kit,
    narrow: bool,
    run: &RunState,
    scene: &RunSceneState,
    picture: Handle<Image>,
) {
    let size = map_size(narrow);
    let map = kit.picture(Brush::Blot, picture);
    let ground = kit.paint(Brush::Stroke, INK.with_alpha(0.88));
    let mut goals: Vec<NodeKind> = Vec::new();
    for marker in &scene.markers {
        if !marker.kind.optional() && !goals.contains(&marker.kind) {
            goals.push(marker.kind);
        }
    }
    // what one may do comes after what has to be done
    goals.sort_by_key(|kind| !kind.needed());
    commands
        .spawn((
            HudRoot { narrow },
            scope(),
            Node {
                width: Val::Px(size.x),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..at_corner(Val::Auto, Val::Px(14.0), Val::Px(10.0), Val::Auto)
            },
        ))
        .with_children(|hud| {
            hud.spawn((
                Button,
                Action::Open(View::Here),
                Tooltip("细看此地，点哪儿去哪儿（M）".into()),
                map,
                Node {
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    ..default()
                },
            ))
            .with_children(|map| map_dots(map, 12.0));
            hud.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(MARGIN), Val::Px(7.0)),
                row_gap: Val::Px(3.0),
                margin: UiRect::top(Val::Px(-10.0)),
                ..default()
            })
            .with_children(|below| {
                // the brush runs dry beyond the words, and its lower edge is ragged
                below.spawn((
                    ground,
                    at_corner(Val::Px(-34.0), Val::Px(-76.0), Val::ZERO, Val::Px(-14.0)),
                ));
                below.spawn((
                    kit.title(
                        run.journey_beat().title,
                        if narrow { 23.0 } else { 28.0 },
                        TEXT,
                    ),
                    TextLayout::no_wrap(),
                ));
                below
                    .spawn(Node {
                        column_gap: Val::Px(12.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for kind in goals {
                            goal(row, kit, kind);
                        }
                        row.spawn((
                            Errand,
                            Interaction::default(),
                            Tooltip(String::new().into()),
                            Node {
                                display: Display::None,
                                ..default()
                            },
                        ))
                        .with_child(kit.icon("guide", 28.0, JADE));
                    });
                below.spawn((
                    Line::Task,
                    kit.words("", AIM, TEXT),
                    TextLayout::justify(Justify::Center),
                    Node::default(),
                ));
            });
        });
}

fn goal(row: &mut ChildSpawnerCommands, kit: &Kit, kind: NodeKind) {
    let (size, about) = if kind.needed() {
        (28.0, format!("{}，点一下就过去", kind.label()))
    } else {
        (22.0, format!("{}，去不去随你", kind.label()))
    };
    row.spawn((
        Button,
        Leads(kind),
        Tooltip(about.into()),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            align_self: AlignSelf::Center,
            ..default()
        },
    ))
    .with_children(|goal| {
        goal.spawn((
            Goal(kind),
            UiTransform::default(),
            kit.icon(marker_icon(kind), size, marker_colour(kind)),
        ));
        goal.spawn((Done(kind), tick(kit, size), Visibility::Hidden));
    });
}

/// A tick at the lower corner of a sign of this size, which can still be seen.
pub(super) fn tick(kit: &Kit, sign: f32) -> impl Bundle {
    let side = Val::Px(sign * 0.6);
    let node = Node {
        width: side,
        height: side,
        ..at_corner(
            Val::Auto,
            Val::Px(sign * -0.28),
            Val::Auto,
            Val::Px(sign * -0.2),
        )
    };
    let picture = kit.assets.load("ui/icons/confirm.webp");
    (ImageNode::new(picture).with_color(JADE), node)
}

/// What the party wants here. Once something of it is settled, or at the closed way on, what the way still needs,
/// and at last where it leads.
fn aim(beat: &JourneyBeat, scene: &RunSceneState) -> Cow<'static, str> {
    let settled = |marker: &SceneMarker| marker.kind.needed() && marker.cleared;
    match &beat.way {
        Some(way) if scene.gate_open() => way.open.into(),
        Some(_) if scene.is_held_up() || scene.markers.iter().any(settled) => {
            scene.left_to_do().into()
        }
        _ => beat.objective.into(),
    }
}

/// The whole screen, above everything else of a location.
fn over_all() -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        row_gap: Val::Px(10.0),
        ..default()
    };
    (node, GlobalZIndex(60))
}

fn title(commands: &mut Commands, kit: &mut Kit, canvas: &Canvas, run: &RunState) {
    let beat = run.journey_beat();
    let ground = kit.flood(INK, 1.0);
    let ring = kit.paint(Brush::Enso, VERMILION.with_alpha(0.75));
    let letters = beat.title.chars().count() as f32;
    let size = (canvas.0.x * 0.86 / letters).min(104.0);
    let round = (canvas.0.y * 0.62).min(420.0);
    commands
        .spawn((Veil::new(true), scope(), ground, over_all()))
        .with_children(|veil| {
            veil.spawn((
                ring,
                Drawn::after(0.15, 1.5),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(round),
                    height: Val::Px(round),
                    ..default()
                },
            ));
            veil.spawn(kit.words(run.chapter_def().title, 22.0, GOLD));
            veil.spawn((kit.title(beat.title, size, TEXT), TextLayout::no_wrap()));
            veil.spawn((
                kit.words(beat.objective, 21.0, TEXT),
                TextLayout::justify(Justify::Center),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px((canvas.0.y + round) * 0.5 + 6.0),
                    max_width: Val::Px(even(beat.objective, 21.0, (canvas.0.x * 0.8).min(560.0))),
                    ..default()
                },
            ));
        });
}

/// Lifts the ink once the location is there, and a name never before it could be read.
#[allow(clippy::type_complexity)]
pub(super) fn lift_veil(
    time: Res<Time>,
    mut commands: Commands,
    intent: Res<Intent>,
    scenery: Option<Res<Scenery>>,
    undressed: Query<
        (),
        (
            With<super::super::world::Person>,
            Without<super::super::world::Bones>,
        ),
    >,
    mut paints: ResMut<Assets<Paint>>,
    mut veils: Query<(Entity, &mut Veil, &MaterialNode<Paint>, Option<&Children>)>,
) {
    let there = scenery.is_some_and(|s| s.ready);
    let dt = time.delta_secs().min(0.05);
    for (entity, mut veil, node, children) in &mut veils {
        veil.age += dt;
        // a model that fails to load must not keep the curtain down
        let whole = there && (undressed.is_empty() || veil.age > 6.0);
        if veil.open == 0.0 && (!whole || veil.named && veil.age < 0.8) {
            continue;
        }
        let before = veil.open;
        veil.open += dt;
        if (!veil.named || intent.confirm || intent.cancel) && veil.open < READ {
            veil.open = READ;
        }
        if veil.open >= READ && before < READ {
            for child in children.into_iter().flat_map(|c| c.iter()) {
                commands.entity(child).insert(Tone(Color::NONE));
            }
        }
        if veil.open >= READ + LEAVE {
            commands.entity(entity).despawn();
            continue;
        }
        let back = EaseFunction::CubicInOut.sample_clamped(veil.open / DRAW_BACK);
        let patch = if veil.named {
            1.0 - (1.0 - PATCH) * back
        } else {
            1.0
        };
        let leave = ((veil.open - READ) / LEAVE).clamp(0.0, 1.0);
        if let Some(mut paint) = paints.get_mut(&node.0) {
            paint.spread(patch * (1.0 - leave * leave));
        }
    }
}

/// Another way of holding the screen needs another layout.
pub(super) fn reshape(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    scenery: Option<Res<Scenery>>,
    roots: Query<(Entity, &HudRoot)>,
) {
    let (Some(run), Some(scene)) = (run, scene) else {
        return;
    };
    if roots.iter().all(|(_, root)| root.narrow == canvas.narrow()) {
        return;
    }
    for (entity, _) in &roots {
        commands.entity(entity).despawn();
    }
    let picture = scenery.map(|s| s.picture.clone()).unwrap_or_default();
    stand(&mut commands, &mut kit, &canvas, &run, &scene, picture);
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    stats: Res<PlayerStats>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    inventory: Res<InventoryOpen>,
    atlas: Res<Atlas>,
    mut roots: Query<&mut Visibility, (With<HudRoot>, Without<Done>)>,
    mut plate: Plate,
    time: Res<Time>,
    canvas: Res<Canvas>,
    mut lines: Query<(&Line, &mut Text, &TextFont, &mut Node, &mut TextColor), Without<Errand>>,
    mut goals: Query<(&Goal, &mut ImageNode, &mut UiTransform)>,
    mut ticks: Query<(&Done, &mut Visibility), Without<HudRoot>>,
    mut errands: Query<(&mut Node, &mut Tooltip), With<Errand>>,
) {
    let (Some(run), Some(scene)) = (run, scene) else {
        return;
    };
    let quiet = dialogue.active || inventory.0 || atlas.is_open();
    for mut visibility in &mut roots {
        visibility.set_if_neq(if quiet {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    plate.show(&stats, stats.hp);
    for (line, mut text, font, mut node, mut colour) in &mut lines {
        let now = match line {
            Line::Gold => stats.gold.to_string(),
            Line::Potions => stats.potions.to_string(),
            Line::Task => {
                let open = scene.gate_open();
                colour.set_if_neq(TextColor(if open { GOLD_BRIGHT } else { TEXT }));
                aim(run.journey_beat(), &scene).into_owned()
            }
        };
        if text.0 != now {
            if let (Line::Task, FontSize::Px(size)) = (line, font.font_size) {
                let most = map_size(canvas.narrow()).x - 2.0 * MARGIN;
                node.max_width = Val::Px(even(&now, size, most));
            }
            text.0 = now;
        }
    }
    let all = |kind| {
        let mut of_kind = scene.markers.iter().filter(|m| m.kind == kind);
        of_kind.all(|m| m.cleared)
    };
    // at a closed way on, what is missing makes itself felt
    let beat = if scene.is_held_up() {
        1.0 + 0.16 * (time.elapsed_secs() * 7.0).sin().max(0.0)
    } else {
        1.0
    };
    for (goal, mut icon, mut form) in &mut goals {
        let left = goal.0.needed() && !all(goal.0);
        let scale = Vec2::splat(if left { beat } else { 1.0 });
        if form.scale != scale {
            form.scale = scale;
        }
        let colour = if all(goal.0) {
            MUTED.with_alpha(0.55)
        } else {
            marker_colour(goal.0)
        };
        if icon.color != colour {
            icon.color = colour;
        }
    }
    for (done, mut visibility) in &mut ticks {
        visibility.set_if_neq(if all(done.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let errand = run.errand_taken();
    for (mut node, mut tooltip) in &mut errands {
        let shown = if errand.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != shown {
            node.display = shown;
            if let Some(target) = errand {
                tooltip.0 = format!("受人之托：{}", target.label()).into();
            }
        }
    }
}

/// Badges over objectives, and the hint for what can be used.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn point_out(
    time: Res<Time>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    footing: Footing,
    player: Option<Res<InteractiveInputState>>,
    dialogue: Res<RunDialogue>,
    inventory: Res<InventoryOpen>,
    atlas: Res<Atlas>,
    mut badges: Query<
        (&Badge, &mut Pinned, &mut Node, &mut UiTransform, &Children),
        (Without<Prompt>, Without<Rising>),
    >,
    mut icons: Query<&mut ImageNode>,
    mut prompts: Query<(&mut Pinned, &mut Node), (With<Prompt>, Without<Rising>)>,
    mut keys: Query<&mut Node, (With<PromptKey>, Without<Pinned>)>,
    mut words: Query<&mut Text, With<PromptText>>,
    rising: Query<&Pinned, (With<Rising>, Without<Badge>, Without<Prompt>)>,
) {
    let (Some(run), Some(scene), Some(place)) = (run, scene, footing.place()) else {
        return;
    };
    let quiet = dialogue.active || inventory.0 || atlas.is_open() || !scene.placed;
    let above = |at: Vec2, height: f32| place.stand(at) + Vec3::Y * height;
    let shown = |yes: bool| if yes { Display::Flex } else { Display::None };
    let target = scene.target().filter(|_| !quiet);
    let bob = (time.elapsed_secs() * 2.4).sin() * 3.0;
    for (badge, mut pinned, mut node, mut form, inside) in &mut badges {
        let Some(marker) = scene.markers.get(badge.marker) else {
            continue;
        };
        let at = match badge.part {
            Some(part) => match scene.parts.get(part) {
                Some(at) => *at,
                None => continue,
            },
            None => marker.at,
        };
        pinned.at = above(at, 2.15);
        // what is said about it stands in the same spot
        let told = rising.iter().any(|said| said.at.distance(pinned.at) < 0.5);
        let over = marker.cleared || badge.part.is_some_and(|p| scene.refused.contains(&p));
        node.display = shown(!quiet && !over && target != Some(badge.thing()) && !told);
        pinned.lift = bob;
        let lit = badge.part.is_some_and(|part| scene.touched.contains(&part));
        for icon in inside {
            if let Ok(mut icon) = icons.get_mut(*icon) {
                let colour = if lit {
                    JADE
                } else {
                    marker_colour(marker.kind)
                };
                if icon.color != colour {
                    icon.color = colour;
                }
            }
        }
        // far ones stay in the background
        let near = scene
            .at
            .map_or(0.0, |hero| 1.0 - (hero.distance(at) - 4.0) / 8.0);
        form.scale = Vec2::splat(near.clamp(0.72, 1.0));
    }
    for (mut pinned, mut node) in &mut prompts {
        node.display = shown(target.is_some());
        let Some(target) = target else { continue };
        pinned.at = above(scene.position_of(target), 2.1);
        for mut text in &mut words {
            let now = invitation(&run, &scene, target);
            if text.0 != now {
                text.0 = now;
            }
        }
    }
    // the key means nothing to a finger
    let finger = player.is_some_and(|p| p.finger);
    for mut node in &mut keys {
        node.display = shown(!finger);
    }
}

/// What the world answers rises from the place it comes from, and dries up again.
pub(super) fn speak(
    time: Res<Time>,
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    footing: Footing,
    mut notices: MessageReader<Notice>,
    mut rising: Query<(Entity, &mut Rising, &mut Pinned, &Children)>,
) {
    let Some(place) = footing.place() else { return };
    for notice in notices.read() {
        // what is said again does not stand there twice
        for (entity, before, ..) in &rising {
            if before.text == notice.text {
                commands.entity(entity).despawn();
            }
        }
        let life = 1.6 + notice.text.chars().count() as f32 * 0.06;
        let ground = kit.paint(Brush::Stroke, INK.with_alpha(0.86));
        let most = (canvas.0.x - 110.0).min(560.0);
        let longest = notice.text.lines().map(|line| even(line, 21.0, most));
        let wide = longest.fold(0.0, f32::max);
        commands
            .spawn((
                Rising {
                    text: notice.text.clone(),
                    age: 0.0,
                    life,
                },
                Pinned {
                    at: place.stand(notice.at) + Vec3::Y * 2.0,
                    lift: 0.0,
                },
                scope(),
                ground,
                Drawn::after(0.0, 0.18),
                Node {
                    position_type: PositionType::Absolute,
                    // the brush runs dry beyond the words
                    padding: UiRect::new(Val::Px(30.0), Val::Px(58.0), Val::Px(8.0), Val::Px(8.0)),
                    ..default()
                },
                GlobalZIndex(8),
            ))
            .with_child((
                kit.words(notice.text.clone(), 21.0, notice.colour),
                TextLayout::justify(Justify::Center),
                Node {
                    max_width: Val::Px(wide),
                    ..default()
                },
            ));
    }
    for (entity, mut note, mut pinned, children) in &mut rising {
        let before = note.age;
        note.age += time.delta_secs();
        // above the badge of what it is about
        pinned.lift = 44.0 + 34.0 * (1.0 - (-note.age * 3.0).exp());
        if note.age >= note.life {
            commands.entity(entity).despawn();
        } else if before < note.life - 0.4 && note.age >= note.life - 0.4 {
            commands.entity(entity).insert(Tone(Color::NONE));
            for child in children.iter() {
                commands.entity(child).insert(Tone(Color::NONE));
            }
        }
    }
}

/// The page keeps its settings here, from the lower left corner; as large as a finger needs them.
const SETTINGS: Rect = Rect {
    min: Vec2::new(16.0, 18.0),
    max: Vec2::new(76.0, 78.0),
};

/// Where a label of this size stands for a point of the screen: over it, or at the edge of the
/// screen on the side where it is, and beside what stands there already.
fn over_or_beside(point: Vec2, size: Vec2, canvas: Vec2, taken: &[Rect]) -> Vec2 {
    const EDGE: Vec2 = Vec2::splat(6.0);
    const AIR: f32 = 4.0;
    let last = (canvas - size - EDGE).max(EDGE);
    let at = (point - size * Vec2::new(0.5, 1.0)).clamp(EDGE, last);
    let label = |y: f32| Rect::from_corners(Vec2::new(at.x, y), Vec2::new(at.x, y) + size);
    let free = |y: &f32| {
        let apart = |piece: &Rect| piece.intersect(label(*y)).is_empty();
        (EDGE.y..=last.y).contains(y) && taken.iter().all(apart)
    };
    let beside = |piece: &Rect| [piece.max.y + AIR, piece.min.y - size.y - AIR];
    let y = std::iter::once(at.y)
        .chain(taken.iter().flat_map(beside))
        .filter(free)
        .min_by(|a, b| (a - at.y).abs().total_cmp(&(b - at.y).abs()));
    Vec2::new(at.x, y.unwrap_or(at.y))
}

/// Moves pinned labels to where the camera now draws their point.
pub(super) fn pin(
    footing: Footing,
    scale: Res<UiScale>,
    canvas: Res<Canvas>,
    cameras: Query<(&Camera, &Transform, &Projection), With<PlaceCamera>>,
    fixed: Query<(&ComputedNode, &UiGlobalTransform), With<HudRoot>>,
    mut labels: Query<(&Pinned, &mut Node, &ComputedNode, Has<Badge>), Without<HudRoot>>,
) {
    let (Some(place), Ok((camera, transform, projection))) = (footing.place(), cameras.single())
    else {
        return;
    };
    let Some(lens) = view::Lens::new(place.frame, camera, transform, projection, &scale) else {
        return;
    };
    let mut taken: Vec<Rect> = fixed
        .iter()
        .map(|(node, at)| {
            let unit = node.inverse_scale_factor();
            Rect::from_center_size(at.translation * unit, node.size() * unit)
        })
        .collect();
    let low = |y: f32| canvas.0.y - y;
    let (from, to) = (SETTINGS.min, SETTINGS.max);
    taken.push(Rect::new(from.x, low(to.y), to.x, low(from.y)));
    let mut badges = taken.clone();
    for (pinned, mut node, computed, badge) in &mut labels {
        let point = lens.spot(pinned.at) - Vec2::Y * pinned.lift;
        let own = computed.size() * computed.inverse_scale_factor();
        let at = over_or_beside(point, own, canvas.0, if badge { &badges } else { &taken });
        (node.left, node.top) = (Val::Px(at.x), Val::Px(at.y));
        // no badge hides another, and no words others
        let others = if badge { &mut badges } else { &mut taken };
        others.push(Rect::from_corners(at, at + own));
    }
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            pin.before(UiSystems::Layout)
                .run_if(in_state(AppState::RunScene)),
        );
    }
}

/// Interactive sessions wait for the title; scripted ones do not.
pub(super) fn curtain_up(
    player: Option<Res<InteractiveInputState>>,
    veils: Query<(), With<Veil>>,
) -> bool {
    player.is_none() || veils.is_empty()
}

#[cfg(test)]
mod tests {
    use super::super::{scene::stage_markers, stages::STAGES, web_files::run_at};
    use super::*;
    use crate::game::{
        core::Rng,
        ui::trial::{self, SHAPES},
        world::{Place, painting::Mood},
    };
    use bevy::{ecs::system::RunSystemOnce, math::Affine2};
    use std::time::Duration;

    /// Seconds until the ink is off a location that is there after `loading` seconds.
    fn gone_after(loading: f32, named: bool) -> f32 {
        const STEP: f32 = 1.0 / 30.0;
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Intent>()
            .init_resource::<Assets<Paint>>()
            .insert_resource(Scenery::bare("", Mood::NIGHT, Handle::default()))
            .add_systems(Update, lift_veil);
        let paint = MaterialNode(Handle::<Paint>::default());
        let veil = app.world_mut().spawn((Veil::new(named), paint)).id();
        for step in 1..600 {
            let now = step as f32 * STEP;
            let world = app.world_mut();
            world.resource_mut::<Scenery>().ready = now >= loading;
            let step = Duration::from_secs_f32(STEP);
            world.resource_mut::<Time>().advance_by(step);
            app.update();
            if app.world().get_entity(veil).is_err() {
                return now;
            }
        }
        panic!("the ink never leaves");
    }

    #[test]
    fn a_badge_is_pressed_where_it_is_and_a_little_around_it() {
        let mut app = App::new();
        let badge = |marker, part, size: f32, at: Vec2| {
            let node = ComputedNode {
                size: Vec2::splat(size),
                inverse_scale_factor: 0.5,
                ..default()
            };
            let at = UiGlobalTransform::from(Affine2::from_translation(at));
            (Badge { marker, part }, node, at)
        };
        let world = app.world_mut();
        world.spawn(badge(0, None, 60.0, Vec2::new(1000.0, 300.0)));
        world.spawn(badge(1, Some(2), 60.0, Vec2::new(1000.0, 500.0)));
        world.spawn(badge(2, None, 0.0, Vec2::new(200.0, 200.0))); // not shown
        let mut at = |x: f32, y: f32| {
            let look = move |signs: Signs| signs.at(Vec2::new(x, y));
            app.world_mut().run_system_once(look).unwrap()
        };
        assert_eq!(at(1000.0, 300.0), Some(Target::Marker(0)));
        assert_eq!(at(1044.0, 300.0), Some(Target::Marker(0)));
        assert_eq!(at(1050.0, 300.0), None);
        assert_eq!(at(990.0, 520.0), Some(Target::Part(1, 2)));
        assert_eq!(at(200.0, 200.0), None);
    }

    #[test]
    fn once_something_is_done_the_line_names_all_that_is_left() {
        for (chapter, stages) in STAGES.iter().enumerate() {
            for (number, stage) in stages.iter().enumerate() {
                let mut run = run_at(chapter, number);
                let beat = run.journey_beat();
                let Some(way) = &beat.way else { continue };
                let markers = stage_markers(&mut run, stage, &mut Rng(7));
                let mut scene = RunSceneState::new(run.journey_map(), markers);
                assert_eq!(aim(beat, &scene), beat.objective);
                for done in 0..scene.markers.len() {
                    scene.markers[done].cleared = true;
                    let (said, left) = (aim(beat, &scene), scene.missing());
                    if left.is_empty() {
                        assert_eq!(said, way.open);
                    } else if said != beat.objective {
                        let names = left.iter().all(|kind| said.contains(kind.label()));
                        assert!(names, "{}: {said}", beat.title);
                    } else {
                        let settled = scene.markers[..=done].iter().any(|m| m.kind.needed());
                        assert!(!settled, "{}: {said}", beat.title);
                    }
                }
                assert!(scene.gate_open());
            }
        }
    }

    #[test]
    fn what_is_said_twice_stands_there_once() {
        let mut app = trial::app(SHAPES[0]);
        let place = Place::sketch(&[], |_| false);
        let place = app.world_mut().resource_mut::<Assets<Place>>().add(place);
        app.insert_resource(Scenery::bare("sketch", Mood::NIGHT, place))
            .add_message::<Notice>()
            .add_systems(Update, speak);
        for (text, count) in [("门还没开", 1), ("门还没开", 1), ("水很清", 2)] {
            app.world_mut().write_message(Notice {
                text: text.into(),
                at: Vec2::ZERO,
                colour: TEXT,
            });
            app.update();
            let mut said = app.world_mut().query::<&Rising>();
            assert_eq!(said.iter(app.world()).count(), count, "{text}");
        }
    }

    #[test]
    fn a_label_stays_on_the_screen_beside_what_always_stands_there() {
        let canvas = Vec2::new(1280.0, 800.0);
        let own = Vec2::splat(46.0);
        let vitals = Rect::new(10.0, 10.0, 430.0, 128.0);
        let button = Rect::new(1196.0, 718.0, 1264.0, 786.0);
        for (point, at) in [
            // over what is on the screen
            (Vec2::new(600.0, 400.0), Vec2::new(577.0, 354.0)),
            // at the edge on the side where it is, below as well as above and beside
            (Vec2::new(600.0, 1500.0), Vec2::new(577.0, 748.0)),
            (Vec2::new(600.0, -900.0), Vec2::new(577.0, 6.0)),
            (Vec2::new(-300.0, 400.0), Vec2::new(6.0, 354.0)),
            (Vec2::new(2000.0, 400.0), Vec2::new(1228.0, 354.0)),
            // not on the vitals and not on the buttons
            (Vec2::new(200.0, -900.0), Vec2::new(177.0, 132.0)),
            (Vec2::new(1230.0, 1500.0), Vec2::new(1207.0, 668.0)),
        ] {
            assert_eq!(over_or_beside(point, own, canvas, &[vitals, button]), at);
        }
        // the second of two for the same corner goes below the first, a third below both
        let corner = Vec2::new(-300.0, -900.0);
        let mut taken = vec![vitals, button];
        for top in [132.0, 182.0, 232.0] {
            let at = over_or_beside(corner, own, canvas, &taken);
            assert_eq!(at, Vec2::new(6.0, top));
            taken.push(Rect::from_corners(at, at + own));
        }
    }

    #[test]
    fn ink_stays_until_the_place_is_there_and_a_name_until_it_is_read() {
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.1, "{a} instead of {b}");
        near(gone_after(4.0, false), 4.0 + LEAVE);
        near(gone_after(4.0, true), 4.0 + READ + LEAVE);
        near(gone_after(0.0, true), 0.8 + READ + LEAVE);
    }
}
