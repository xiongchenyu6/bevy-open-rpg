//! How the book moves: out of the bag and open, from page to page, and back into the bag.

use bevy::{math::curve::EaseFunction, prelude::*, text::LineHeight, ui::VisualBox};

use super::{
    BookRoot, InventoryOpen, Leaf, Page, Reading,
    layout::{Layout, PULLED, Side},
    pieces::{placed, upright},
};
use crate::game::ui::{
    Canvas, ON_PAPER,
    ink::{Kit, Paint, Tone},
};

/// Seconds, counted from the moment the bag is opened.
const FLIGHT: f32 = 0.17;
const SWING: (f32, f32) = (0.12, 0.26);
const SLIDE: (f32, f32) = (0.27, 0.14);
const STAMP: (f32, f32) = (0.36, 0.12);
const SETTLED: f32 = 0.52;
/// A single sheet has no cover: what follows after it comes this much sooner.
const NO_COVER: f32 = 0.13;
/// A page takes this long to turn.
const TURN: f32 = 0.30;
/// The book is put away faster than it is taken out.
const HASTE: f32 = 2.2;

/// Silk of a bookmark, and of the chosen one. The weave darkens both.
pub const SILK: Color = Color::srgb(0.27, 0.47, 0.45);
const CHOSEN: Color = Color::srgb(0.86, 0.20, 0.15);

/// The book on the table, from the moment it is taken out.
#[derive(Component)]
pub struct Lying {
    age: f32,
    turning: Option<Turning>,
}

struct Turning {
    forward: bool,
    age: f32,
}

impl Lying {
    pub fn new(settled: bool) -> Self {
        Self {
            age: if settled { SETTLED } else { 0.0 },
            turning: None,
        }
    }

    /// When the first page can be seen.
    pub fn readable(at: &Layout) -> f32 {
        if at.single { 0.03 } else { 0.16 }
    }

    pub fn turn(&mut self, forward: bool) {
        self.turning = Some(Turning { forward, age: 0.0 });
    }
}

/// The halves of the book, and the cover that lies over them while it is shut.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    Half(Side),
    Cover,
}

#[derive(Component)]
pub struct Bookmark {
    page: Page,
    pull: f32,
}

impl Bookmark {
    pub fn new(page: Page) -> Self {
        Self { page, pull: 0.0 }
    }
}

#[derive(Component)]
pub struct Silk(pub Page);

/// Is pressed on last; it gives way below the finger.
#[derive(Component, Default)]
pub struct Seal {
    give: f32,
}

/// The two halves with their cloth edges, or nothing below a single sheet.
pub fn bind(book: &mut ChildSpawnerCommands, kit: &Kit, at: &Layout) {
    if at.single {
        return;
    }
    for side in [Side::Left, Side::Right] {
        // cloth and fold keep their width, the paper takes what is left
        let (outer, fold) = (64.0, 96.0);
        let (min, max) = match side {
            Side::Left => (outer, fold),
            Side::Right => (fold, outer),
        };
        book.spawn((
            Binding::Half(side),
            placed(at.half(side)),
            ImageNode {
                image: kit.assets.load("ui/paper/book.webp"),
                rect: Some(side.half()),
                image_mode: NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect {
                        min_inset: Vec2::new(min, 52.0),
                        max_inset: Vec2::new(max, 52.0),
                    },
                    ..default()
                }),
                visual_box: VisualBox::BorderBox,
                ..default()
            },
        ));
    }
}

/// The front cover, which swings open, with the title on its slip of paper.
pub fn cover(book: &mut ChildSpawnerCommands, kit: &Kit, at: &Layout) {
    let area = at.half(Side::Right);
    let picture = |name: &str| ImageNode {
        image: kit.assets.load(format!("ui/paper/{name}.webp")),
        image_mode: NodeImageMode::Stretch,
        visual_box: VisualBox::BorderBox,
        ..default()
    };
    let wide = at.letters * 1.6;
    let slip = Rect::from_corners(
        Vec2::new(area.width() * 0.93 - wide, area.height() * 0.055),
        Vec2::new(area.width() * 0.93, area.height() * 0.055 + wide * 3.3),
    );
    book.spawn((Binding::Cover, placed(area), ZIndex(5), picture("cover")))
        .with_children(|cover| {
            cover
                .spawn((
                    picture("slip"),
                    Node {
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..placed(slip)
                    },
                ))
                .with_child((
                    kit.title(upright("御剑行"), at.letters, ON_PAPER),
                    LineHeight::RelativeToFont(1.12),
                ));
        });
}

/// Which leaf lies above the others while the page turns: the one that moves.
pub fn order(side: Side, old: bool, forward: bool, single: bool) -> i32 {
    let moves = if single {
        old == forward
    } else {
        (old == (side == Side::Right)) == forward
    };
    if moves { 3 } else { 1 }
}

/// A leaf that hangs on the fold: 1 lies flat on its own side, 0 stands upright.
fn hinged(side: Side, wide: f32) -> UiTransform {
    let away = (1.0 - wide) * if side == Side::Left { 50.0 } else { -50.0 };
    UiTransform {
        translation: Val2::percent(away, 0.0),
        // its edge comes nearer to the eye
        scale: Vec2::new(
            wide.max(0.001),
            1.0 + 0.035 * (1.0 - wide * wide).max(0.0).sqrt(),
        ),
        ..default()
    }
}

/// How far something that begins at `from` and takes `secs` has come.
fn progress(age: f32, (from, secs): (f32, f32), way: EaseFunction) -> f32 {
    way.sample_clamped(((age - from) / secs).clamp(0.0, 1.0))
}

fn grey(light: f32) -> Color {
    Color::srgb(light, light, light)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn play(
    time: Res<Time>,
    mut commands: Commands,
    canvas: Res<Canvas>,
    inventory: Res<InventoryOpen>,
    reading: Res<Reading>,
    mut paints: ResMut<Assets<Paint>>,
    mut books: Query<(&mut Lying, &mut UiTransform, &ChildOf)>,
    washes: Query<(Entity, &MaterialNode<Paint>), With<BookRoot>>,
    mut bindings: Query<(&Binding, &mut UiTransform, &mut Visibility), Without<Lying>>,
    mut leaves: Query<
        (
            Entity,
            &Leaf,
            &mut UiTransform,
            &mut Visibility,
            &mut ImageNode,
        ),
        (Without<Lying>, Without<Binding>),
    >,
    mut bookmarks: Query<
        (&mut Bookmark, &Interaction, &mut UiTransform),
        (Without<Lying>, Without<Binding>, Without<Leaf>),
    >,
    mut silks: Query<(&Silk, &mut Tone)>,
    mut seals: Query<
        (&mut Seal, &Interaction, &mut Visibility, &mut UiTransform),
        (
            Without<Lying>,
            Without<Binding>,
            Without<Leaf>,
            Without<Bookmark>,
        ),
    >,
) {
    let Ok((mut lying, mut form, root)) = books.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let at = Layout::of(&canvas);
    let sooner = if at.single { NO_COVER } else { 0.0 };
    let before = lying.age;
    lying.age = if inventory.0 {
        (before + dt).min(SETTLED - sooner)
    } else {
        before - dt * HASTE
    };
    let age = lying.age;
    if age <= 0.0 && !inventory.0 {
        commands.entity(root.parent()).despawn();
        return;
    }
    if age != before {
        *form = in_flight(&at, &canvas, age);
        if let Ok((_, wash)) = washes.get(root.parent())
            && let Some(mut paint) = paints.get_mut(&wash.0)
        {
            paint.spread(progress(age, (0.0, 0.30), EaseFunction::QuadraticOut));
        }
    }

    let swing = if at.single {
        1.0
    } else {
        progress(age, SWING, EaseFunction::QuadraticInOut)
    };
    let upright = (swing * std::f32::consts::PI).cos();
    for (binding, mut form, mut seen) in &mut bindings {
        let (shown, now) = match binding {
            Binding::Half(Side::Right) => (true, UiTransform::IDENTITY),
            Binding::Half(Side::Left) => (upright < 0.0, hinged(Side::Left, -upright)),
            Binding::Cover => (upright > 0.0, hinged(Side::Right, upright)),
        };
        form.set_if_neq(now);
        seen.set_if_neq(visible(shown));
    }

    let mut turned = None;
    if let Some(turning) = &mut lying.turning {
        turning.age += dt;
        turned = Some((turning.forward, (turning.age / TURN).min(1.0)));
        if turning.age >= TURN {
            lying.turning = None;
        }
    }
    for (entity, leaf, mut form, mut seen, mut paper) in &mut leaves {
        let (wide, light) = match turned {
            Some((_, done)) if done >= 1.0 && leaf.old => {
                commands.entity(entity).despawn();
                continue;
            }
            Some((forward, done)) => turning_leaf(leaf, forward, done, at.single),
            None if leaf.side == Side::Left => (-upright, 1.0),
            None => (1.0, 1.0),
        };
        form.set_if_neq(hinged(leaf.side, wide.max(0.0)));
        seen.set_if_neq(visible(wide > 0.0 && swing > 0.0));
        if paper.color != grey(light) {
            paper.color = grey(light);
        }
    }

    for (i, (mut mark, interaction, mut form)) in bookmarks.iter_mut().enumerate() {
        let goal = match interaction {
            _ if mark.page == reading.page => 1.0,
            Interaction::None => 0.0,
            _ => 0.5,
        };
        mark.pull += (goal - mark.pull) * (1.0 - (-dt * 18.0).exp());
        let late = SLIDE.0 + 0.035 * i as f32;
        let out = progress(age + sooner, (late, SLIDE.1), EaseFunction::CubicOut);
        let back = (mark.pull - 1.0) * PULLED - (1.0 - out) * (at.ribbon.x - PULLED);
        form.set_if_neq(UiTransform::from_translation(if at.single {
            Val2::px(0.0, back)
        } else {
            Val2::px(back, 0.0)
        }));
    }
    for (silk, mut tone) in &mut silks {
        tone.set_if_neq(Tone(if silk.0 == reading.page { CHOSEN } else { SILK }));
    }
    let pressed = progress(age + sooner, STAMP, EaseFunction::CubicIn);
    for (mut seal, interaction, mut seen, mut form) in &mut seals {
        let goal = match interaction {
            Interaction::None => 0.0,
            Interaction::Hovered => 0.08,
            Interaction::Pressed => -0.08,
        };
        seal.give += (goal - seal.give) * (1.0 - (-dt * 18.0).exp());
        let size = 1.7 - 0.7 * pressed + seal.give;
        seen.set_if_neq(visible(pressed > 0.0));
        form.set_if_neq(UiTransform::from_scale(Vec2::splat(size)));
    }
}

fn visible(yes: bool) -> Visibility {
    if yes {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The book between the bag in the corner of the screen and its place, shut until it is there. A
/// single sheet is pulled up from below.
fn in_flight(at: &Layout, canvas: &Canvas, age: f32) -> UiTransform {
    let there = progress(age, (0.0, FLIGHT), EaseFunction::CubicOut);
    if at.single {
        let below = (canvas.0.y - at.lies.min.y) * (1.0 - there);
        return UiTransform::from_translation(Val2::px(0.0, below));
    }
    let bag = canvas.0 - Vec2::splat(50.0) - at.lies.center();
    // a shut book is only its right half
    let swing = progress(age, SWING, EaseFunction::QuadraticInOut);
    let shut = Vec2::new(-at.lies.width() * 0.25 * (1.0 - swing), 0.0);
    let from = bag.lerp(shut, there);
    // straight before it opens: writing that goes on below its page is only cut off upright
    let tilt = 1.0 - progress(age, (0.0, SWING.0), EaseFunction::CubicOut);
    UiTransform {
        translation: Val2::px(from.x, from.y),
        scale: Vec2::splat(0.08 + 0.92 * there),
        rotation: Rot2::degrees(14.0 * tilt),
    }
}

/// Width and light of a leaf while the page turns.
fn turning_leaf(leaf: &Leaf, forward: bool, done: f32, single: bool) -> (f32, f32) {
    let done = EaseFunction::SineInOut.sample_clamped(done);
    let moves = order(leaf.side, leaf.old, forward, single) > 1;
    if !moves {
        // the shadow of the moving leaf wanders over the ones that lie
        let shade = if leaf.old { done } else { 1.0 - done };
        return (1.0, 1.0 - 0.28 * shade);
    }
    // a single sheet only has to get out of the way, a leaf goes over to the other side
    let angle = done * std::f32::consts::PI * if single { 0.5 } else { 1.0 };
    let wide = if leaf.old {
        angle.cos()
    } else if single {
        angle.sin()
    } else {
        -angle.cos()
    };
    (wide, 1.0 - 0.34 * (1.0 - wide.max(0.0)))
}
