//! The atlas: the whole journey on a painted scroll, and the map of the place where the party is.
//!
//! [`Atlas`] says what lies open. [`Plan`] knows where everything goes, [`journey`] and [`here`]
//! paint it, and the painting of the journey is longer than the scroll: [`roll`] moves it.

mod here;
mod journey;
mod paint;
mod plan;
#[cfg(test)]
mod tests;

use bevy::{
    ecs::system::SystemParam,
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    ui::FocusPolicy,
    window::PrimaryWindow,
};

use self::{
    here::{Large, Leaf},
    journey::{Painting, Paints},
    paint::{Land, Trail, Vignette},
    plan::Plan,
};
pub use self::{
    here::{Looking, grow, look, write},
    journey::{draw, swell},
};
use super::{
    RunState, book::InventoryOpen, event::RunDialogue, scene::Footing, scene::RunSceneState,
};
use crate::game::{
    InteractiveInputState,
    core::Intent,
    state::AppState,
    ui::{
        Canvas, INK, PAPER, TEXT,
        ink::{Kit, Paint},
        pieces::{stroke, stroke_colour},
    },
    world::painting::Scenery,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// The whole way, from the first inn to the last gate.
    Journey,
    /// The place where the party is.
    Here,
}

/// What lies open, if anything.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct Atlas {
    pub view: Option<View>,
    /// The map of the place was opened from the journey, and leads back to it.
    from_journey: bool,
}

impl Atlas {
    pub fn is_open(&self) -> bool {
        self.view.is_some()
    }

    pub fn open(&mut self, view: View) {
        self.from_journey = self.view == Some(View::Journey);
        self.view = Some(view);
    }

    fn close(&mut self) {
        *self = Self::default();
    }

    /// One step back: from the place to the journey it was opened from, else out.
    fn back(&mut self) {
        if self.from_journey && self.view == Some(View::Here) {
            self.view = Some(View::Journey);
            self.from_journey = false;
        } else {
            self.close();
        }
    }
}

/// What a press does, here and on the HUD.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Open(View),
    /// Rolls the painting to a chapter.
    Chapter(usize),
    /// Sends the hero to something on the map of the place: to this part of it, or to the nearest.
    Go(usize, Option<usize>),
    Close,
}

/// How far the painting is rolled on, in units from its beginning, and what moves it.
#[derive(Component, Default, Debug)]
pub struct Roll {
    at: f32,
    speed: f32,
    /// Where it glides by itself.
    goal: Option<f32>,
    held: Option<Held>,
    /// The finger has moved too far for a press.
    dragged: bool,
}

/// A finger on the paper.
#[derive(Clone, Copy, Debug)]
struct Held {
    from: f32,
    at: f32,
    last: f32,
}

/// Units a second while an arrow is held, how quickly it gets there, and how a throw dies down.
const WALK: f32 = 1150.0;
const HASTE: f32 = 7.0;
const FRICTION: f32 = 3.2;
/// A finger may tremble this much and still be a press.
const TREMBLE: f32 = 9.0;
/// What a turn of the wheel rolls on.
const NOTCH: f32 = 130.0;

#[derive(SystemParam)]
pub struct Finger<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    touches: Option<Res<'w, Touches>>,
    scale: Res<'w, UiScale>,
}

impl Finger<'_, '_> {
    /// Where the screen is being touched, in units of the canvas.
    fn at(&self) -> Option<Vec2> {
        let touch = self
            .touches
            .as_ref()
            .and_then(|t| t.iter().next().map(|t| t.position()));
        let pointer = || {
            self.mouse
                .as_ref()
                .filter(|m| m.pressed(MouseButton::Left))
                .and_then(|_| self.windows.single().ok()?.cursor_position())
        };
        touch.or_else(pointer).map(|at| at / self.scale.0.max(0.1))
    }
}

/// Moves the painting: arrows, wheel, a dragging finger, and what they set in motion.
pub fn roll(
    time: Res<Time>,
    canvas: Res<Canvas>,
    atlas: Res<Atlas>,
    intent: Res<Intent>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut wheel: MessageReader<MouseWheel>,
    finger: Finger,
    mut paintings: Query<(&mut Roll, &mut UiTransform), With<Painting>>,
) {
    let turned: f32 = wheel
        .read()
        .map(|turn| match turn.unit {
            MouseScrollUnit::Line => (turn.y + turn.x) * NOTCH,
            MouseScrollUnit::Pixel => turn.y + turn.x,
        })
        .sum();
    let Ok((mut roll, mut form)) = paintings.single_mut() else {
        return;
    };
    let plan = Plan::new(*canvas);
    let dt = time.delta_secs().min(0.05);
    let end = plan.furthest();
    if atlas.view == Some(View::Journey) {
        // onward is to the left, or down
        let ahead = |at: Vec2| if plan.upright { -at.y } else { at.x };
        let touch = finger.at();
        match (roll.held, touch) {
            (None, Some(at)) if plan.paper.contains(at) => {
                roll.held = Some(Held {
                    from: ahead(at),
                    at: roll.at,
                    last: roll.at,
                });
                (roll.dragged, roll.speed, roll.goal) = (false, 0.0, None);
            }
            (Some(held), Some(at)) => {
                let way = ahead(at) - held.from;
                roll.dragged |= way.abs() > TREMBLE;
                if roll.dragged {
                    let free = held.at + way;
                    // the paper gives a little beyond its ends
                    roll.at = free.clamp(0.0, end) + (free - free.clamp(0.0, end)) * 0.32;
                }
                let speed = (roll.at - held.last) / dt.max(0.001);
                roll.speed += (speed - roll.speed) * 0.35;
                roll.held = Some(Held {
                    last: roll.at,
                    ..held
                });
            }
            (_, None) => roll.held = None,
            _ => {}
        }
        let push = intent.move_dir.map_or(0, |way| (way.y - way.x).signum());
        if push != 0 {
            roll.goal = None;
            let speed = push as f32 * WALK;
            roll.speed += (speed - roll.speed) * (1.0 - (-dt * HASTE).exp());
        }
        if turned != 0.0 {
            let from = roll.goal.unwrap_or(roll.at);
            roll.goal = Some((from - turned).clamp(0.0, end));
        }
        if let Some(keys) = keys {
            let window = plan.window() * 0.8;
            for (key, to) in [
                (KeyCode::PageDown, roll.at + window),
                (KeyCode::PageUp, roll.at - window),
                (KeyCode::Home, 0.0),
                (KeyCode::End, end),
            ] {
                if keys.just_pressed(key) {
                    roll.goal = Some(to.clamp(0.0, end));
                }
            }
        }
        if roll.held.is_none() {
            coast(&mut roll, dt, end, push != 0);
        }
    }
    let at = if plan.upright {
        Val2::px(0.0, -roll.at)
    } else {
        Val2::px(roll.at, 0.0)
    };
    if form.translation != at {
        form.translation = at;
    }
}

/// What the painting does when no finger holds it.
fn coast(roll: &mut Roll, dt: f32, end: f32, pushed: bool) {
    if let Some(goal) = roll.goal {
        roll.speed = 0.0;
        roll.at += (goal - roll.at) * (1.0 - (-dt * 8.0).exp());
        if (goal - roll.at).abs() < 0.3 {
            (roll.at, roll.goal) = (goal, None);
        }
        return;
    }
    roll.at += roll.speed * dt;
    let edge = roll.at.clamp(0.0, end);
    let beyond = roll.at != edge;
    if beyond {
        roll.at += (edge - roll.at) * (1.0 - (-dt * 13.0).exp());
        if (edge - roll.at).abs() < 0.3 {
            roll.at = edge;
        }
    }
    if beyond || !pushed {
        roll.speed *= (-dt * if beyond { 16.0 } else { FRICTION }).exp();
        if roll.speed.abs() < 4.0 {
            roll.speed = 0.0;
        }
    }
}

/// Opens, turns and closes the atlas. While it lies open nothing else hears the keys.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn interact(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    player: Option<Res<InteractiveInputState>>,
    canvas: Res<Canvas>,
    inventory: Res<InventoryOpen>,
    dialogue: Res<RunDialogue>,
    run: Option<Res<RunState>>,
    scene: Option<ResMut<RunSceneState>>,
    footing: Footing,
    mut atlas: ResMut<Atlas>,
    mut looking: ResMut<Looking>,
    mut intent: ResMut<Intent>,
    mut paintings: Query<&mut Roll, With<Painting>>,
    actions: Query<(&Action, Ref<Interaction>, Has<OnPaper>)>,
    mut touched: Local<Option<Action>>,
) {
    let (Some(run), Some(mut scene)) = (run, scene) else {
        return;
    };
    if !atlas.is_open() && (inventory.0 || dialogue.active) {
        return;
    }
    let hovers = player.is_none_or(|player| player.pointer_active());
    let mut asked = None;
    for (action, interaction, on_paper) in &actions {
        let pressed = *interaction == Interaction::Pressed;
        if !interaction.is_changed() || interaction.is_added() && !pressed {
            continue;
        }
        if let Action::Go(index, _) = action
            && (pressed || *interaction == Interaction::Hovered && hovers)
        {
            looking.0 = Some(*index);
        }
        if !on_paper {
            asked = asked.or(pressed.then_some(*action));
        } else if pressed {
            *touched = Some(*action);
        } else if *touched == Some(*action) {
            // the finger is gone; it may have rolled the paper instead
            *touched = None;
            if paintings.iter().all(|roll| !roll.dragged) {
                asked = Some(*action);
            }
        }
    }
    let key = |key| keys.as_deref().is_some_and(|k| k.just_pressed(key));
    if !atlas.is_open() {
        match asked {
            Some(Action::Open(view)) => atlas.open(view),
            _ if key(KeyCode::KeyM) => atlas.open(View::Here),
            _ => return,
        }
        looking.0 = None;
        intent.clear();
        return;
    }
    let chapter = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
    ]
    .iter()
    .position(|digit| key(*digit));
    let here = atlas.view == Some(View::Here);
    asked = asked.or(match chapter {
        Some(chapter) => Some(Action::Chapter(chapter)),
        None if key(KeyCode::KeyM) => Some(if here {
            Action::Open(View::Journey)
        } else {
            Action::Close
        }),
        None if intent.confirm && here => looking.0.map(|line| Action::Go(line, None)),
        None if intent.confirm => Some(Action::Open(View::Here)),
        None => None,
    });
    match asked {
        Some(Action::Open(view)) => {
            looking.0 = None;
            atlas.open(view);
        }
        Some(Action::Close) => atlas.close(),
        Some(Action::Chapter(chapter)) => {
            atlas.view = Some(View::Journey);
            let plan = Plan::new(*canvas);
            let here = (run.chapter, run.stage);
            let to = if chapter == here.0 {
                plan.centred(plan.along(here))
            } else {
                (plan.begins(chapter) - 24.0).clamp(0.0, plan.furthest())
            };
            for mut roll in &mut paintings {
                roll.goal = Some(to);
            }
        }
        Some(Action::Go(index, part)) => {
            let things = here::things(&scene);
            if let Some((at, errand)) = things.get(index).and_then(|t| t.part(part, scene.at))
                && let Some(place) = footing.place()
            {
                scene.go(place, at, errand);
                atlas.close();
            }
        }
        None if intent.cancel => atlas.back(),
        None if here => {
            let count = here::things(&scene).len();
            let step = i32::from(intent.down) - i32::from(intent.up);
            if step != 0 && count > 0 {
                looking.0 = Some(match looking.0 {
                    Some(now) => (now as i32 + step).rem_euclid(count as i32) as usize,
                    None if step > 0 => 0,
                    None => count - 1,
                });
            }
        }
        None => {}
    }
    intent.clear();
}

/// Lies on the painting, where a press may turn out to be the beginning of a drag.
#[derive(Component)]
pub struct OnPaper;

#[derive(Component)]
pub struct AtlasRoot {
    canvas: Canvas,
    /// Seconds since it was opened or closed.
    age: f32,
    /// How far it was unrolled when it was closed.
    leaving: Option<f32>,
    /// What lies on it.
    view: View,
}

impl AtlasRoot {
    /// How far it is unrolled.
    fn open(&self) -> f32 {
        match self.leaving {
            Some(from) => {
                from * (1.0 - EaseFunction::QuadraticIn.sample_clamped(self.age / ROLL_UP))
            }
            None => EaseFunction::CubicOut.sample_clamped(self.age / UNROLL),
        }
    }

    /// Rolls it up from where it is.
    fn leave(&mut self) {
        (self.leaving, self.age) = (Some(self.open()), 0.0);
    }

    /// Unrolls it again, should it just be rolled up.
    fn stay(&mut self) {
        if self.leaving.is_some() {
            self.age = UNROLL * (1.0 - (1.0 - self.open()).cbrt());
            self.leaving = None;
        }
    }
}

/// Silk and paper; what is painted and what can be pressed lies on it.
#[derive(Component)]
pub struct Silk;

/// The chapters' seals and the buttons, on the edge of the silk.
#[derive(Component)]
pub struct Edge;

/// The part of the scroll that is unrolled.
#[derive(Component)]
pub struct Sheet;

/// The ink around it, which hides the world.
#[derive(Component)]
pub struct Night;

/// A roller: at the beginning of the paper or at its end.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Roller {
    First,
    Last,
}

const UNROLL: f32 = 0.42;
const ROLL_UP: f32 = 0.20;
/// The rollers lie together that long before they are gone.
const REST: f32 = 0.08;

/// Puts the scroll on the screen when the atlas is opened, and changes what lies on it.
#[allow(clippy::too_many_arguments)]
pub fn show(
    mut commands: Commands,
    mut kit: Kit,
    mut paints: Paints,
    canvas: Res<Canvas>,
    atlas: Res<Atlas>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    scenery: Option<Res<Scenery>>,
    footing: Footing,
    mut roots: Query<(Entity, &mut AtlasRoot)>,
    silks: Query<Entity, With<Silk>>,
    edges: Query<Entity, With<Edge>>,
    leaves: Query<(Entity, &Children), With<Leaf>>,
    larges: Query<(), With<Large>>,
    paintings: Query<&Roll, With<Painting>>,
) {
    let (Some(run), Some(scene)) = (run, scene) else {
        return;
    };
    let picture = scenery.map(|s| s.picture.clone()).unwrap_or_default();
    let plan = Plan::new(*canvas);
    let mut turned = None;
    for (entity, mut root) in &mut roots {
        match atlas.view {
            None if root.leaving.is_none() => root.leave(),
            None => {}
            // another way of holding the screen needs another scroll
            Some(_) if root.canvas != *canvas => {
                commands.entity(entity).despawn();
                turned = Some(false);
            }
            Some(view) if root.view != view => {
                root.stay();
                root.view = view;
                for edge in &edges {
                    commands.entity(edge).despawn();
                }
                let Ok(silk) = silks.single() else { continue };
                let at = paintings.iter().next().map_or(0.0, |roll| roll.at);
                let small = journey::present(&plan, &run, at);
                commands.entity(silk).with_children(|silk| {
                    if view == View::Here {
                        here::paint(
                            silk,
                            &mut kit,
                            &mut paints,
                            &plan,
                            (&run, &scene),
                            (footing.place(), picture.clone()),
                            Some(small),
                        );
                    }
                    edge(silk, &mut kit, &mut paints.trails, &plan, &run, view);
                });
                if view == View::Journey {
                    for (leaf, parts) in &leaves {
                        here::shrink(&mut commands, &plan, leaf, parts, &larges, small);
                    }
                }
                return;
            }
            Some(_) => {
                if root.leaving.is_some() {
                    root.stay();
                }
                return;
            }
        }
    }
    let Some(view) = atlas.view else { return };
    let fresh = turned.is_none();
    let full = Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    };
    let night = kit.flood(INK.with_alpha(0.955), if fresh { 0.0 } else { 1.0 });
    commands
        .spawn((
            AtlasRoot {
                canvas: *canvas,
                age: if fresh { 0.0 } else { UNROLL },
                leaving: None,
                view,
            },
            DespawnOnExit(AppState::RunScene),
            // what is below must not be pressed through it
            FocusPolicy::Block,
            Interaction::default(),
            full.clone(),
            GlobalZIndex(85),
        ))
        .with_children(|root| {
            root.spawn((Night, full, night));
            // the knobs stand out beyond the silk, which hides the rest of where it is wound up
            for roller in [Roller::First, Roller::Last] {
                wood(root, &kit, &plan, roller);
            }
            root.spawn((
                Sheet,
                Node {
                    position_type: PositionType::Absolute,
                    overflow: Overflow::clip(),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_children(|sheet| {
                let size = plan.silk.size();
                sheet
                    .spawn((
                        Silk,
                        Node {
                            width: Val::Px(size.x),
                            height: Val::Px(size.y),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ))
                    .with_children(|silk| {
                        spread(silk, &kit, &plan);
                        journey::paint(silk, &mut kit, &mut paints, &plan, &run, fresh);
                        if view == View::Here {
                            here::paint(
                                silk,
                                &mut kit,
                                &mut paints,
                                &plan,
                                (&run, &scene),
                                (footing.place(), picture),
                                None,
                            );
                        }
                        shade(silk, &plan);
                        edge(silk, &mut kit, &mut paints.trails, &plan, &run, view);
                    });
            });
        });
}

/// The seals of the chapters, which lead there, and the buttons.
fn edge(
    silk: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    trails: &mut Assets<Trail>,
    plan: &Plan,
    run: &RunState,
    view: View,
) {
    // on the plain part of the silk
    let (from, to) = if plan.upright {
        (24.0, 98.0)
    } else {
        (0.0, 62.0)
    };
    let low = Rect::new(
        plan.silk.min.x,
        plan.paper.max.y + from,
        plan.silk.max.x,
        plan.paper.max.y + to,
    );
    let row = Node {
        align_items: AlignItems::Center,
        justify_content: if plan.upright {
            JustifyContent::SpaceEvenly
        } else {
            JustifyContent::SpaceBetween
        },
        padding: UiRect::horizontal(Val::Px(if plan.upright { 10.0 } else { 22.0 })),
        ..covering(low, plan.silk.min)
    };
    if plan.upright {
        let high = Rect::new(
            plan.silk.min.x,
            plan.silk.min.y + 47.0,
            plan.silk.max.x,
            plan.paper.min.y - 19.0,
        );
        silk.spawn((
            Edge,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..covering(high, plan.silk.min)
            },
        ))
        .with_children(|row| journey::seals(row, kit, trails, plan, run));
    }
    silk.spawn((Edge, row)).with_children(|row| {
        if !plan.upright {
            row.spawn(Node::default())
                .with_children(|row| journey::seals(row, kit, trails, plan, run));
        }
        let (icon, words, action) = match view {
            View::Journey => ("map", "细看此地", Action::Open(View::Here)),
            View::Here => ("guide", "纵览全程", Action::Open(View::Journey)),
        };
        let high = plan.press();
        let mut buttons = |row: &mut ChildSpawnerCommands| {
            for (icon, words, action) in [(icon, words, action), ("", "收起", Action::Close)] {
                let node = Node {
                    height: Val::Px(high),
                    // the stroke runs dry towards its end
                    padding: UiRect::new(Val::Px(24.0), Val::Px(40.0), Val::ZERO, Val::ZERO),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                };
                stroke(
                    row,
                    kit,
                    node,
                    stroke_colour(false),
                    action,
                    |button, kit| {
                        if !icon.is_empty() {
                            button.spawn(kit.icon(icon, 28.0, PAPER));
                        }
                        button.spawn((kit.words(words, 21.0, TEXT), TextLayout::no_wrap()));
                    },
                );
            }
        };
        if plan.upright {
            buttons(row);
        } else {
            row.spawn(Node {
                column_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(buttons);
        }
    });
}

/// A node that covers `rect`, measured from `origin`.
fn covering(rect: Rect, origin: Vec2) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(rect.min.x - origin.x),
        top: Val::Px(rect.min.y - origin.y),
        width: Val::Px(rect.width()),
        height: Val::Px(rect.height()),
        ..default()
    }
}

/// The picture of the scroll, and where the paper lies on it.
fn mount(plan: &Plan) -> (&'static str, Rect) {
    if plan.upright {
        ("ui/paper/scroll.webp", Rect::new(84.0, 156.0, 412.0, 855.0))
    } else {
        (
            "ui/paper/handscroll.webp",
            Rect::new(160.0, 101.0, 1376.0, 584.0),
        )
    }
}

/// A part of a picture, stretched.
fn patch(image: Handle<Image>, part: Rect) -> ImageNode {
    ImageNode {
        image,
        rect: Some(part),
        image_mode: NodeImageMode::Stretch,
        ..default()
    }
}

/// The plain paper of the scroll.
fn blank(kit: &Kit, plan: &Plan) -> ImageNode {
    let (file, paper) = mount(plan);
    patch(kit.assets.load(file), paper)
}

/// Silk and paper of the scroll, without its rollers.
fn spread(silk: &mut ChildSpawnerCommands, kit: &Kit, plan: &Plan) {
    let (file, sheet) = mount(plan);
    let picture = kit.assets.load(file);
    let (whole, paper) = (plan.silk, plan.paper);
    // rows of the picture, and where they lie on the screen
    let rows = if plan.upright {
        // the seals lie between the ornament and the border, the buttons below the border
        vec![
            [64.0, 120.0, whole.min.y, whole.min.y + 48.0],
            [120.0, 137.0, whole.min.y + 48.0, paper.min.y - 19.0],
            [137.0, 155.0, paper.min.y - 19.0, paper.min.y],
            [sheet.min.y, sheet.max.y, paper.min.y, paper.max.y],
            [856.0, 878.0, paper.max.y, paper.max.y + 24.0],
            [918.0, 948.0, paper.max.y + 24.0, whole.max.y - 10.0],
            [948.0, 984.0, whole.max.y - 10.0, whole.max.y],
        ]
    } else {
        // the buttons lie on the pale band
        let pale = [
            whole.min.y + (paper.min.y - whole.min.y) * 0.7,
            paper.max.y + 62.0,
        ];
        vec![
            [8.0, 77.0, whole.min.y, pale[0]],
            [77.0, 98.0, pale[0], paper.min.y],
            [sheet.min.y, sheet.max.y, paper.min.y, paper.max.y],
            [587.0, 652.0, paper.max.y, pale[1]],
            [652.0, 714.0, pale[1], whole.max.y],
        ]
    };
    for (i, [top, bottom, from, to]) in rows.into_iter().enumerate() {
        let columns = match (plan.upright, i) {
            (true, 0) => vec![[52.0, 444.0, whole.min.x, whole.max.x]],
            (true, _) => vec![
                [52.0, 84.0, whole.min.x, paper.min.x],
                [84.0, 412.0, paper.min.x, paper.max.x],
                [412.0, 444.0, paper.max.x, whole.max.x],
            ],
            _ => vec![[sheet.min.x, sheet.max.x, whole.min.x, whole.max.x]],
        };
        for [left, right, start, end] in columns {
            // each reaches a little below the next, so that nothing shows between them
            let on_screen = Rect::new(start, from, end, to + 1.0).intersect(whole);
            silk.spawn((
                covering(on_screen, whole.min),
                patch(picture.clone(), Rect::new(left, top, right, bottom)),
            ));
        }
    }
}

/// How far a roller beside the silk reaches below it, as a part of its width.
const WOUND: f32 = 20.0 / 160.0;

fn wood(root: &mut ChildSpawnerCommands, kit: &Kit, plan: &Plan, roller: Roller) {
    let first = roller == Roller::First;
    // the beginning of the paper is at the top, or on the right
    let (size, parts) = if plan.upright {
        // the knobs of the lower roller at both ends, for the upper ones are of another make
        let low = [986.0, 1024.0];
        let rod = if first { [3.0, 37.0] } else { low };
        let (long, high) = (plan.silk.width() + plan.roller.y, plan.roller.x);
        let knob = plan.roller.y * 0.5 - 5.0;
        let part = |[a, b]: [f32; 2], rows: [f32; 2], [from, to]: [f32; 2]| {
            (
                Rect::new(a, rows[0], b, rows[1]),
                Rect::new(from, 0.0, to, high),
            )
        };
        (
            Vec2::new(long, high),
            vec![
                part([0.0, 28.0], low, [0.0, knob]),
                part([466.0, 494.0], low, [long - knob, long]),
                part([47.0, 449.0], rod, [knob - 1.0, long - knob + 1.0]),
            ],
        )
    } else {
        let columns = if first {
            [1376.0, 1536.0]
        } else {
            [0.0, 160.0]
        };
        let size = plan.roller / Vec2::new(1.0 - WOUND, 1.0);
        (
            size,
            vec![(
                Rect::new(columns[0], 0.0, columns[1], 751.0),
                Rect::from_corners(Vec2::ZERO, size),
            )],
        )
    };
    let picture: Handle<Image> = kit.assets.load(mount(plan).0);
    root.spawn((
        roller,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            ..default()
        },
    ))
    .with_children(|rod| {
        for (part, on_screen) in parts {
            rod.spawn((
                covering(on_screen, Vec2::ZERO),
                patch(picture.clone(), part),
            ));
        }
    });
}

/// The paper bends away into the shade where it is wound up.
fn shade(silk: &mut ChildSpawnerCommands, plan: &Plan) {
    let (deep, none) = (INK.with_alpha(0.62), INK.with_alpha(0.0));
    let size = plan.silk.size();
    let wide = if plan.upright { 20.0 } else { 30.0 };
    for first in [true, false] {
        let (rect, way) = match (plan.upright, first) {
            (true, true) => (Rect::new(-2.0, -2.0, size.x + 2.0, wide), 180.0),
            (true, false) => (
                Rect::new(-2.0, size.y - wide, size.x + 2.0, size.y + 2.0),
                0.0,
            ),
            (false, true) => (
                Rect::new(size.x - wide, -2.0, size.x + 2.0, size.y + 2.0),
                270.0,
            ),
            (false, false) => (Rect::new(-2.0, -2.0, wide, size.y + 2.0), 90.0),
        };
        silk.spawn((
            covering(rect, Vec2::ZERO),
            // over whatever is laid on the paper later
            ZIndex(1),
            BackgroundGradient::from(LinearGradient::new(
                f32::to_radians(way),
                vec![
                    ColorStop::percent(deep, 0.0),
                    ColorStop::percent(INK.with_alpha(0.20), 38.0),
                    ColorStop::percent(none, 100.0),
                ],
            )),
        ));
    }
}

/// Unrolls the scroll and rolls it up again. The night comes and goes with it.
#[allow(clippy::type_complexity)]
pub fn unroll(
    time: Res<Time>,
    mut commands: Commands,
    mut inks: ResMut<Assets<Paint>>,
    mut roots: Query<(Entity, &mut AtlasRoot, &Children)>,
    nights: Query<&MaterialNode<Paint>, With<Night>>,
    mut sheets: Query<&mut Node, (With<Sheet>, Without<Roller>)>,
    mut rollers: Query<(&Roller, &mut Node, &Children), Without<Sheet>>,
    mut wood: Query<&mut ImageNode>,
) {
    for (entity, mut root, children) in &mut roots {
        let before = root.open();
        root.age += time.delta_secs();
        let open = root.open();
        let gone = root.leaving.map_or(0.0, |_| (root.age - ROLL_UP) / REST);
        if gone >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let plan = Plan::new(root.canvas);
        let whole = plan.silk;
        // a long scroll opens to both sides, a hanging one falls open
        let now = if plan.upright {
            Rect::from_corners(
                whole.min,
                Vec2::new(whole.max.x, whole.min.y + whole.height() * open),
            )
        } else {
            Rect::from_center_size(
                whole.center(),
                Vec2::new(whole.width() * open, whole.height()),
            )
        };
        for child in children.iter() {
            if open != before
                && let Ok(night) = nights.get(child)
                && let Some(mut ink) = inks.get_mut(&night.0)
            {
                ink.spread(open);
            }
            if let Ok(mut node) = sheets.get_mut(child) {
                let to = Node {
                    left: Val::Px(now.min.x),
                    top: Val::Px(now.min.y),
                    width: Val::Px(now.width()),
                    height: Val::Px(now.height()),
                    ..node.clone()
                };
                node.set_if_neq(to);
            }
            if let Ok((roller, mut node, parts)) = rollers.get_mut(child) {
                let solid = 1.0 - gone.max(0.0);
                for part in parts.iter() {
                    if let Ok(mut part) = wood.get_mut(part)
                        && part.color.alpha() != solid
                    {
                        part.color.set_alpha(solid);
                    }
                }
                let first = *roller == Roller::First;
                let at = if plan.upright {
                    Vec2::new(
                        whole.min.x - plan.roller.y * 0.5,
                        if first {
                            now.min.y - plan.roller.x + 1.0
                        } else {
                            now.max.y - 1.0
                        },
                    )
                } else {
                    Vec2::new(
                        if first {
                            now.max.x - plan.roller.x * WOUND / (1.0 - WOUND)
                        } else {
                            now.min.x - plan.roller.x
                        },
                        whole.min.y - plan.roller.y * 8.0 / 751.0,
                    )
                };
                let to = Node {
                    left: Val::Px(at.x),
                    top: Val::Px(at.y),
                    ..node.clone()
                };
                node.set_if_neq(to);
            }
        }
    }
}

/// Nothing is left open from the last place.
pub fn close(mut atlas: ResMut<Atlas>) {
    atlas.close();
}

pub struct AtlasPlugin;

impl Plugin for AtlasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Atlas>()
            .init_resource::<Looking>()
            .add_plugins((
                UiMaterialPlugin::<Trail>::default(),
                UiMaterialPlugin::<Land>::default(),
                UiMaterialPlugin::<Vignette>::default(),
            ));
    }
}
