//! What a stage writes over the painting: vitals, the next thing to do, a small map, names and hints
//! next to people, and the title while a location opens.

use bevy::{prelude::*, ui::UiSystems};

use super::super::{
    InteractiveInputState,
    core::{GameFont, PlayerStats},
    state::AppState,
    ui as theme,
    world::{PlaceCamera, painting::Scenery, view},
};
use super::{
    RunState,
    atlas_ui::{AtlasOpen, HudMinimapButton},
    cast::Unseen,
    dialogue_ui,
    event::RunDialogue,
    graph::NodeKind,
    inventory_ui::{HudBagButton, InventoryOpen},
    puzzle,
    scene::{Footing, Notice, RunSceneState, Target},
    stages::event_actor,
};

#[derive(Component)]
pub(super) struct HudRoot;

#[derive(Component, Clone, Copy)]
pub(super) enum Gauge {
    Hp,
    Mp,
}

#[derive(Component, Clone, Copy)]
pub(super) enum Line {
    Hp,
    Mp,
    Gold,
    Potions,
    Task,
}

/// Follows a point of the location.
#[derive(Component)]
pub(super) struct Pinned {
    at: Vec3,
    /// Pixels above the point.
    lift: f32,
}

#[derive(Component)]
pub(super) struct Badge(usize);

#[derive(Component)]
pub(super) struct Prompt;

#[derive(Component)]
pub(super) struct PromptText;

#[derive(Component)]
pub(super) struct Rising {
    age: f32,
    life: f32,
}

#[derive(Component)]
pub(super) struct Veil {
    age: f32,
    lifting: f32,
}

/// A picture of the location with a dot for everyone who matters.
#[derive(Component)]
pub struct MapDot(usize);

const DOTS: usize = 16;

/// Fills `parent` with the location's picture and its dots.
pub fn location_map(parent: &mut ChildSpawnerCommands, picture: Handle<Image>, dot: f32) {
    parent
        .spawn((
            ImageNode::new(picture),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .with_children(|map| {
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
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(dot)),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(theme::GOLD),
                    BorderColor::all(Color::srgba(0.02, 0.03, 0.05, 0.9)),
                ));
            }
        });
}

pub fn marker_colour(kind: NodeKind) -> Color {
    match kind {
        NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => theme::CORAL,
        NodeKind::Rest | NodeKind::Spring => theme::JADE,
        NodeKind::Puzzle => theme::VIOLET,
        NodeKind::Market | NodeKind::Chest => theme::GOLD_BRIGHT,
        _ => Color::srgb(0.98, 0.72, 0.42),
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
    for (dot, mut node, mut colour) in &mut dots {
        let shown = match dot.0 {
            0 => scene.at.map(|at| (at, Color::WHITE)),
            1 => scene.exit.map(|(at, _)| {
                (
                    at,
                    if scene.gate_open() {
                        theme::JADE
                    } else {
                        theme::MUTED
                    },
                )
            }),
            i => scene
                .markers
                .get(i - 2)
                .filter(|m| !m.cleared && (!m.kind.optional() || seen(&scene, m.at)))
                .map(|m| (m.at, marker_colour(m.kind))),
        };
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

/// Finds show up once the hero has come near.
fn seen(scene: &RunSceneState, at: Vec2) -> bool {
    scene.at.is_some_and(|hero| hero.distance(at) < 8.0)
}

fn badge_icon(kind: NodeKind) -> Option<&'static str> {
    Some(match kind {
        NodeKind::Event => "ui/icons/event.png",
        NodeKind::Story => "ui/icons/story.png",
        NodeKind::Rest => "ui/icons/camp.png",
        NodeKind::Market => "ui/icons/market.png",
        NodeKind::Puzzle => "ui/icons/elem_light.png",
        NodeKind::Elite | NodeKind::Boss => "ui/icons/attack.png",
        NodeKind::Fight | NodeKind::Chest | NodeKind::Spring | NodeKind::Guide => return None,
    })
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
                "查看机关".into()
            };
        }
        Target::Marker(index) => index,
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
        NodeKind::Event if event_actor(marker.content).is_some() => "搭话".into(),
        NodeKind::Event => "上前查看".into(),
        NodeKind::Story => super::content::pick_story(run.chapter, marker.content)
            .title
            .into(),
        NodeKind::Rest => "歇脚".into(),
        NodeKind::Market => "看看货物".into(),
        NodeKind::Chest => "打开宝箱".into(),
        NodeKind::Spring => "饮一口灵泉".into(),
        NodeKind::Guide => format!("与{}交谈", super::commission::route_contact_name(scene.map)),
        NodeKind::Puzzle => "查看机关".into(),
    }
}

/// One line: what is left to do here.
pub fn task_line(run: &RunState, scene: &RunSceneState) -> String {
    let mut lines = vec![];
    if run.is_boss_stage() {
        lines.push(run.journey_beat().objective.to_string());
    } else if scene.gate_open() {
        lines.push("此地事了，沿路离开".to_string());
    } else {
        let mut left: Vec<&str> = scene
            .markers
            .iter()
            .filter(|m| !m.cleared && !m.kind.optional())
            .map(|m| m.kind.label())
            .collect();
        left.dedup();
        lines.push(format!("还需：{}", left.join("、")));
    }
    if let Some(errand) = run
        .active_route_commission
        .filter(|_| run.is_route_commission_active())
    {
        lines.push(format!("受托：{}", errand.target.label()));
    }
    lines.join("\n")
}

fn shadowed() -> TextShadow {
    TextShadow {
        offset: Vec2::splat(1.5),
        color: Color::srgba(0.0, 0.0, 0.0, 0.85),
    }
}

pub(super) fn spawn(
    mut commands: Commands,
    assets: Res<AssetServer>,
    font: Res<GameFont>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    scenery: Option<Res<Scenery>>,
    unseen: Option<Res<Unseen>>,
) {
    let (Some(run), Some(scene), None) = (run, scene, unseen) else {
        return;
    };
    let scope = || DespawnOnExit(AppState::RunScene);
    let text = |size: f32, colour: Color| (font.text_font(size), TextColor(colour), shadowed());
    commands
        .spawn((
            HudRoot,
            scope(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(26.0),
                top: Val::Px(20.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(7.0),
                ..default()
            },
        ))
        .with_children(|hud| {
            for (gauge, line, colour, width) in [
                (Gauge::Hp, Line::Hp, theme::HEALTH, 218.0),
                (Gauge::Mp, Line::Mp, theme::SPIRIT, 176.0),
            ] {
                hud.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(9.0),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Node {
                            width: Val::Px(width),
                            height: Val::Px(11.0),
                            padding: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.01, 0.02, 0.03, 0.72)),
                    ))
                    .with_child((
                        gauge,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(colour),
                    ));
                    row.spawn((line, Text::new(""), text(13.5, theme::TEXT)));
                });
            }
            hud.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                margin: UiRect::top(Val::Px(2.0)),
                ..default()
            })
            .with_children(|row| {
                for (icon, line) in [
                    ("ui/icons/coin.png", Line::Gold),
                    ("ui/icons/item.png", Line::Potions),
                ] {
                    row.spawn((
                        ImageNode::new(assets.load(icon)),
                        Node {
                            width: Val::Px(20.0),
                            height: Val::Px(20.0),
                            ..default()
                        },
                    ));
                    row.spawn((
                        line,
                        Text::new(""),
                        text(14.0, theme::TEXT),
                        Node {
                            margin: UiRect::right(Val::Px(10.0)),
                            ..default()
                        },
                    ));
                }
            });
        });
    commands
        .spawn((
            HudRoot,
            scope(),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(24.0),
                top: Val::Px(20.0),
                width: Val::Px(208.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(8.0),
                ..default()
            },
        ))
        .with_children(|hud| {
            hud.spawn((
                Button,
                HudMinimapButton,
                Node {
                    width: Val::Px(208.0),
                    height: Val::Px(130.0),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.01, 0.02, 0.03, 0.6)),
                BorderColor::all(theme::EDGE),
            ))
            .with_children(|frame| {
                location_map(
                    frame,
                    scenery.map(|s| s.picture.clone()).unwrap_or_default(),
                    9.0,
                );
            });
            hud.spawn((
                Text::new(run.journey_beat().title),
                text(19.0, theme::GOLD_BRIGHT),
            ));
            hud.spawn((
                Line::Task,
                Text::new(""),
                text(14.0, theme::TEXT),
                TextLayout::justify(Justify::Right),
            ));
        });
    commands
        .spawn((
            HudRoot,
            scope(),
            Button,
            HudBagButton,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(24.0),
                bottom: Val::Px(20.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                border_radius: BorderRadius::all(Val::Px(18.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.01, 0.02, 0.03, 0.55)),
        ))
        .with_children(|bag| {
            bag.spawn((
                ImageNode::new(assets.load("ui/icons/bag.png")),
                Node {
                    width: Val::Px(24.0),
                    height: Val::Px(24.0),
                    ..default()
                },
            ));
            bag.spawn((Text::new("行囊 Esc"), text(14.0, theme::TEXT)));
        });
    for (i, marker) in scene.markers.iter().enumerate() {
        let Some(icon) = badge_icon(marker.kind) else {
            continue;
        };
        commands.spawn((
            Badge(i),
            Pinned {
                at: Vec3::ZERO,
                lift: 0.0,
            },
            scope(),
            ImageNode::new(assets.load(icon)),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(30.0),
                height: Val::Px(30.0),
                display: Display::None,
                ..default()
            },
            GlobalZIndex(4),
        ));
    }
    commands
        .spawn((
            Prompt,
            Pinned {
                at: Vec3::ZERO,
                lift: 0.0,
            },
            scope(),
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                border_radius: BorderRadius::all(Val::Px(16.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.03, 0.05, 0.82)),
            GlobalZIndex(6),
        ))
        .with_children(|prompt| {
            prompt
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(7.0), Val::Px(1.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BorderColor::all(theme::GOLD),
                ))
                .with_child((
                    Text::new("空格"),
                    font.text_font(12.0),
                    TextColor(theme::GOLD_BRIGHT),
                ));
            prompt.spawn((
                PromptText,
                Text::new(""),
                font.text_font(16.0),
                TextColor(theme::TEXT),
            ));
        });
    dialogue_ui::spawn(&mut commands, &assets, &font, scope());
    // back from a fight the place is still open; a new one gets its title
    if !scene.intro_shown {
        let beat = run.journey_beat();
        commands
            .spawn((
                Veil {
                    age: 0.0,
                    lifting: 0.0,
                },
                scope(),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.012, 0.018, 0.026)),
                GlobalZIndex(60),
            ))
            .with_children(|veil| {
                for (line, size, colour) in [
                    (run.chapter_def().title, 18.0, theme::GOLD),
                    (beat.title, 50.0, theme::TEXT),
                    (beat.place, 18.0, theme::MUTED),
                ] {
                    veil.spawn((Text::new(line), font.text_font(size), TextColor(colour)));
                }
            });
    }
}

/// Lifts the title once the location is there, and never before it could be read.
pub(super) fn lift_veil(
    time: Res<Time>,
    mut commands: Commands,
    scenery: Option<Res<Scenery>>,
    undressed: Query<
        (),
        (
            With<super::super::world::Person>,
            Without<super::super::world::Bones>,
        ),
    >,
    mut veils: Query<(Entity, &mut Veil, &mut BackgroundColor, &Children)>,
    mut texts: Query<&mut TextColor>,
) {
    let there = scenery.is_some_and(|s| s.ready);
    for (entity, mut veil, mut colour, children) in &mut veils {
        veil.age += time.delta_secs().min(0.05);
        // a model that fails to load must not keep the curtain down
        let whole = there && (undressed.is_empty() || veil.age > 6.0);
        if veil.lifting == 0.0 && (!whole || veil.age < 1.3) {
            continue;
        }
        veil.lifting += time.delta_secs().min(0.05) / 0.8;
        let left = (1.0 - veil.lifting).max(0.0).powi(2);
        if left == 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        colour.0 = colour.0.with_alpha(left);
        for child in children.iter() {
            if let Ok(mut text) = texts.get_mut(child) {
                text.0 = text.0.with_alpha(left);
            }
        }
    }
}

pub(super) fn update(
    stats: Res<PlayerStats>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    inventory: Res<InventoryOpen>,
    atlas: Res<AtlasOpen>,
    mut roots: Query<&mut Visibility, With<HudRoot>>,
    mut gauges: Query<(&Gauge, &mut Node)>,
    mut lines: Query<(&Line, &mut Text)>,
) {
    let (Some(run), Some(scene)) = (run, scene) else {
        return;
    };
    let quiet = dialogue.active || inventory.0 || atlas.0;
    for mut visibility in &mut roots {
        visibility.set_if_neq(if quiet {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    for (gauge, mut node) in &mut gauges {
        let (now, max) = match gauge {
            Gauge::Hp => (stats.hp, stats.max_hp),
            Gauge::Mp => (stats.mp, stats.max_mp),
        };
        node.width = Val::Percent((now as f32 / max.max(1) as f32 * 100.0).clamp(0.0, 100.0));
    }
    for (line, mut text) in &mut lines {
        let now = match line {
            Line::Hp => format!("{}/{}", stats.hp, stats.max_hp),
            Line::Mp => format!("{}/{}", stats.mp, stats.max_mp),
            Line::Gold => stats.gold.to_string(),
            Line::Potions => stats.potions.to_string(),
            Line::Task => task_line(&run, &scene),
        };
        if text.0 != now {
            text.0 = now;
        }
    }
}

/// Badges over objectives, the hint for what can be used, and passing notices.
pub(super) fn point_out(
    time: Res<Time>,
    mut commands: Commands,
    font: Res<GameFont>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    footing: Footing,
    dialogue: Res<RunDialogue>,
    inventory: Res<InventoryOpen>,
    atlas: Res<AtlasOpen>,
    mut notices: MessageReader<Notice>,
    mut badges: Query<
        (&Badge, &mut Pinned, &mut Node, &mut ImageNode),
        (Without<Prompt>, Without<Rising>),
    >,
    mut prompts: Query<(&mut Pinned, &mut Node), (With<Prompt>, Without<Rising>)>,
    mut words: Query<&mut Text, With<PromptText>>,
    mut rising: Query<(Entity, &mut Rising, &mut Pinned, &mut TextColor), Without<Prompt>>,
) {
    let (Some(run), Some(scene), Some(place)) = (run, scene, footing.place()) else {
        return;
    };
    let quiet = dialogue.active || inventory.0 || atlas.0 || !scene.placed;
    let above = |at: Vec2, height: f32| place.stand(at) + Vec3::Y * height;
    let target = scene.target().filter(|_| !quiet);
    let bob = (time.elapsed_secs() * 2.4).sin() * 3.0;
    for (badge, mut pinned, mut node, mut image) in &mut badges {
        let Some(marker) = scene.markers.get(badge.0) else {
            continue;
        };
        let aimed = matches!(target, Some(Target::Marker(i) | Target::Part(i, _)) if i == badge.0);
        let shown = !quiet && !marker.cleared && !aimed;
        node.display = if shown { Display::Flex } else { Display::None };
        pinned.at = above(marker.at, 2.15);
        pinned.lift = bob;
        // far ones stay in the background
        let near = scene
            .at
            .map_or(0.0, |at| 1.0 - (at.distance(marker.at) - 4.0) / 6.0);
        image.color = Color::WHITE.with_alpha(near.clamp(0.45, 1.0));
    }
    for (mut pinned, mut node) in &mut prompts {
        node.display = if target.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        let Some(target) = target else { continue };
        pinned.at = above(scene.position_of(target), 2.1);
        for mut text in &mut words {
            let now = invitation(&run, &scene, target);
            if text.0 != now {
                text.0 = now;
            }
        }
    }
    for notice in notices.read() {
        let life = 1.6 + notice.text.chars().count() as f32 * 0.06;
        commands.spawn((
            Rising { age: 0.0, life },
            Pinned {
                at: above(notice.at, 2.0),
                lift: 0.0,
            },
            DespawnOnExit(AppState::RunScene),
            Text::new(notice.text.clone()),
            font.text_font(19.0),
            TextColor(notice.colour),
            shadowed(),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            GlobalZIndex(8),
        ));
    }
    for (entity, mut note, mut pinned, mut colour) in &mut rising {
        note.age += time.delta_secs();
        if note.age >= note.life {
            commands.entity(entity).despawn();
            continue;
        }
        pinned.lift = 34.0 * (1.0 - (-note.age * 3.0).exp());
        colour.0 = colour.0.with_alpha(((note.life - note.age) / 0.5).min(1.0));
    }
}

/// Moves pinned labels to where the camera now draws their point.
pub(super) fn pin(
    footing: Footing,
    scale: Res<UiScale>,
    cameras: Query<(&Camera, &Transform, &Projection), With<PlaceCamera>>,
    mut labels: Query<(&Pinned, &mut Node, &ComputedNode)>,
) {
    let (Some(place), Ok((camera, transform, projection))) = (footing.place(), cameras.single())
    else {
        return;
    };
    let Some(size) = camera.logical_viewport_size() else {
        return;
    };
    let per_metre = size.y / view::visible_height(projection);
    let eye = place.frame.plane(transform.translation);
    for (pinned, mut node, computed) in &mut labels {
        let spot = (place.frame.plane(pinned.at) - eye) * per_metre;
        let screen = Vec2::new(size.x / 2.0 + spot.x, size.y / 2.0 - spot.y) / scale.0;
        let own = computed.size() * computed.inverse_scale_factor() / scale.0;
        let limit = size / scale.0 - own - 6.0;
        node.left = Val::Px((screen.x - own.x / 2.0).clamp(6.0, limit.x.max(6.0)));
        node.top = Val::Px((screen.y - own.y - pinned.lift).max(6.0));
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
