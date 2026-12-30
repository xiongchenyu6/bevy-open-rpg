//! The bag is an open book: who travels, what they carry, what they know, what they have decided.
//!
//! [`InventoryOpen`] says whether it lies open and [`Reading`] where. [`write`] puts on paper what
//! that asks for, [`motion::play`] opens it, turns its pages and puts it away again.

mod finds;
mod hero;
mod journal;
mod layout;
mod motion;
mod pieces;

use bevy::{prelude::*, text::LineHeight, ui::FocusPolicy};

use super::{RunState, event::RunDialogue, scene::RunSceneState};
use crate::game::{
    InteractiveInputState,
    core::{Intent, PlayerStats},
    state::AppState,
    ui::{
        Canvas, INK, PAPER, Tooltip,
        ink::{Kit, Tone},
    },
    world::painting::Scenery,
};
use layout::{Layout, Side};
pub use motion::play;
pub use pieces::cover_edges;

#[derive(Resource, Default)]
pub struct InventoryOpen(pub bool);

/// The button of the head-up display that opens the book.
#[derive(Component)]
pub struct HudBagButton;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Hero,
    Treasures,
    Arts,
    Journal,
}

impl Page {
    pub const ALL: [Self; 4] = [Self::Hero, Self::Treasures, Self::Arts, Self::Journal];

    fn name(self) -> &'static str {
        match self {
            Self::Hero => "人物",
            Self::Treasures => "法宝",
            Self::Arts => "仙术",
            Self::Journal => "行记",
        }
    }

    /// What one finds there.
    fn about(self) -> &'static str {
        match self {
            Self::Hero => "修为、同伴与彼此的心意",
            Self::Treasures => "一路寻来的法宝",
            Self::Arts => "已经学会的招式",
            Self::Journal => "走过的路，许下的诺言",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Hero => "story",
            Self::Treasures => "relic",
            Self::Arts => "spell",
            Self::Journal => "save",
        }
    }

    /// The page behind the neighbouring bookmark; after the last comes the first again.
    fn beside(self, forward: bool) -> Self {
        let step = if forward { 1 } else { Self::ALL.len() - 1 };
        Self::ALL[(self as usize + step) % Self::ALL.len()]
    }
}

/// Where the book is open, and what is looked at on the pages with pictures.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reading {
    pub page: Page,
    pub treasure: usize,
    pub art: usize,
}

impl Reading {
    fn looked_at(&mut self) -> Option<&mut usize> {
        match self.page {
            Page::Treasures => Some(&mut self.treasure),
            Page::Arts => Some(&mut self.art),
            _ => None,
        }
    }
}

/// What pressing a part of the book does.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    PutAway,
    Turn(Page),
    LookAt(usize),
}

/// The whole screen; a press beside the book puts it away.
#[derive(Component)]
pub struct BookRoot;

/// One written side of paper. An old one is on its way out while the page turns.
#[derive(Component)]
pub struct Leaf {
    side: Side,
    old: bool,
}

/// What is told about the picture that is looked at.
#[derive(Component)]
pub struct Telling;

/// Everything that the pages tell of.
struct Life<'a> {
    stats: &'a PlayerStats,
    run: &'a RunState,
    /// The painting of the place where the hero stands.
    place: Handle<Image>,
}

/// Bag button, bookmarks, pictures, and the keys that do the same.
#[allow(clippy::too_many_arguments)]
pub fn interact(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    interactive: Option<Res<InteractiveInputState>>,
    canvas: Res<Canvas>,
    inventory: Res<InventoryOpen>,
    dialogue: Res<RunDialogue>,
    run: Option<Res<RunState>>,
    mut reading: ResMut<Reading>,
    mut intent: ResMut<Intent>,
    bag: Query<&Interaction, (With<HudBagButton>, Changed<Interaction>)>,
    parts: Query<(&Action, &Interaction), Changed<Interaction>>,
) {
    if !inventory.0 {
        if !dialogue.active && bag.iter().any(|i| *i == Interaction::Pressed) {
            intent.cancel = true;
        }
        return;
    }
    let mut now = *reading;
    let hover_allowed = interactive.is_none_or(|state| state.pointer_warm_secs > 0.0);
    for (action, interaction) in &parts {
        let pressed = *interaction == Interaction::Pressed;
        match *action {
            Action::PutAway if pressed => intent.cancel = true,
            Action::Turn(page) if pressed => now.page = page,
            Action::LookAt(index)
                if pressed || *interaction == Interaction::Hovered && hover_allowed =>
            {
                if let Some(at) = now.looked_at() {
                    *at = index;
                }
            }
            _ => {}
        }
    }
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    if let Some(i) = keys.and_then(|keys| digits.iter().position(|d| keys.just_pressed(*d))) {
        now.page = Page::ALL[i];
    }
    if let Some(run) = run {
        let count = finds::count(&run, now.page);
        let room = finds::room(&Layout::of(&canvas), now.page).size();
        let columns = finds::Grid::of(room, count).columns;
        now = follow_arrows(now, &intent, count, columns);
    }
    (intent.left, intent.right, intent.up, intent.down) = (false, false, false, false);
    reading.set_if_neq(now);
}

/// Arrows walk over the pictures of a page, and over its edge to the next bookmark.
fn follow_arrows(mut now: Reading, intent: &Intent, count: usize, columns: usize) -> Reading {
    let page = now.page;
    let Some(at) = now.looked_at().filter(|_| count > 0) else {
        if intent.left || intent.right {
            now.page = page.beside(intent.right);
        }
        return now;
    };
    let here = (*at).min(count - 1);
    *at = here;
    if intent.up && here >= columns {
        *at = here - columns;
    } else if intent.down && here / columns < (count - 1) / columns {
        *at = (here + columns).min(count - 1);
    } else if intent.left && here % columns > 0 {
        *at = here - 1;
    } else if intent.right && here % columns + 1 < columns && here + 1 < count {
        *at = here + 1;
    } else if intent.left || intent.right {
        now.page = page.beside(intent.right);
    }
    now
}

/// Opens and closes the book, except in the middle of a conversation.
pub fn toggle(
    mut intent: ResMut<Intent>,
    dialogue: Res<RunDialogue>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    mut inventory: ResMut<InventoryOpen>,
) {
    if intent.cancel && !dialogue.active && run.is_some() && scene.is_some() {
        intent.cancel = false;
        inventory.0 = !inventory.0;
    }
}

/// Puts on paper what has changed: the whole book, the page that was turned to, or what is told
/// about another picture.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn write(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    inventory: Res<InventoryOpen>,
    reading: Res<Reading>,
    stats: Res<PlayerStats>,
    run: Option<Res<RunState>>,
    scenery: Option<Res<Scenery>>,
    mut written: Local<Option<(Canvas, Reading)>>,
    roots: Query<Entity, With<BookRoot>>,
    mut books: Query<(Entity, &mut motion::Lying)>,
    mut leaves: Query<(Entity, &mut Leaf, &mut ZIndex)>,
    tellings: Query<Entity, With<Telling>>,
    mut rings: Query<(&pieces::Ring, &mut Tone)>,
) {
    if roots.is_empty() {
        *written = None;
    }
    // while it is put away it still shows what it showed
    let Some(run) = run.filter(|_| inventory.0) else {
        return;
    };
    let now = (*canvas, *reading);
    let before = written.replace(now);
    if before == Some(now) {
        return;
    }
    let at = Layout::of(&canvas);
    let life = Life {
        stats: &stats,
        run: &run,
        place: scenery.map(|s| s.picture.clone()).unwrap_or_default(),
    };
    let same_shape = before.filter(|(shape, _)| *shape == *canvas);
    let (Some((_, before)), Ok((book, mut lying))) = (same_shape, books.single_mut()) else {
        // opened just now, or the screen was turned
        for root in &roots {
            commands.entity(root).despawn();
        }
        let settled = before.is_some();
        spawn(&mut commands, &mut kit, &at, &life, &reading, settled);
        return;
    };
    if before.page != reading.page {
        let forward = reading.page as usize > before.page as usize;
        for (entity, mut leaf, mut order) in &mut leaves {
            if leaf.old {
                commands.entity(entity).despawn();
            }
            leaf.old = true;
            order.0 = motion::order(leaf.side, true, forward, at.single);
        }
        lying.turn(forward);
        commands.entity(book).with_children(|book| {
            for &side in at.sides() {
                let order = motion::order(side, false, forward, at.single);
                spawn_leaf(book, &mut kit, &at, &life, &reading, (side, order), 0.05);
            }
        });
        return;
    }
    for telling in &tellings {
        commands
            .entity(telling)
            .despawn_children()
            .with_children(|telling| {
                finds::tell(telling, &mut kit, &at, &life, &reading, 0.0);
            });
    }
    let chosen = finds::looked_at(&run, &reading);
    for (ring, mut tone) in &mut rings {
        tone.set_if_neq(pieces::ring_tone(ring.0 == chosen));
    }
}

fn spawn(
    commands: &mut Commands,
    kit: &mut Kit,
    at: &Layout,
    life: &Life,
    reading: &Reading,
    settled: bool,
) {
    let wash = kit.flood(INK.with_alpha(0.80), if settled { 1.0 } else { 0.0 });
    commands
        .spawn((
            BookRoot,
            DespawnOnExit(AppState::RunScene),
            Button,
            Action::PutAway,
            wash,
            GlobalZIndex(50),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    motion::Lying::new(settled),
                    // a press on the paper is not a press beside it
                    FocusPolicy::Block,
                    pieces::placed(at.lies),
                ))
                .with_children(|book| {
                    motion::bind(book, kit, at);
                    for page in Page::ALL {
                        spawn_bookmark(book, kit, at, page);
                    }
                    book.spawn(pieces::shade(kit, at));
                    let wait = motion::Lying::readable(at);
                    for &side in at.sides() {
                        spawn_leaf(book, kit, at, life, reading, (side, 1), wait);
                    }
                    if !at.single {
                        motion::cover(book, kit, at);
                    }
                    spawn_seal(book, kit, at);
                });
        });
}

fn spawn_leaf(
    book: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    life: &Life,
    reading: &Reading,
    (side, order): (Side, i32),
    wait: f32,
) {
    let (image, rect) = pieces::paper(kit, at, side);
    book.spawn((
        Leaf { side, old: false },
        FocusPolicy::Block,
        ZIndex(order),
        pieces::placed(at.leaf(side)),
        ImageNode {
            image,
            rect,
            image_mode: NodeImageMode::Stretch,
            ..default()
        },
    ))
    .with_children(|leaf| match reading.page {
        Page::Hero => hero::write(leaf, kit, at, life, side, wait),
        Page::Treasures | Page::Arts => finds::write(leaf, kit, at, life, reading, side, wait),
        Page::Journal => journal::write(leaf, kit, at, life, side, wait),
    });
}

fn spawn_bookmark(book: &mut ChildSpawnerCommands, kit: &mut Kit, at: &Layout, page: Page) {
    let area = at.bookmark(page);
    let silk = pieces::silk(kit, at, area.size());
    // the words begin where it leaves the paper; hanging down, it is written downwards
    let begin = Val::Px(layout::TUCKED + layout::PULLED + 5.0);
    let (name, ways, begins) = if at.single {
        let ways = (FlexDirection::Column, AlignItems::Center);
        (pieces::upright(page.name()), ways, UiRect::top(begin))
    } else {
        let ways = (FlexDirection::Row, AlignItems::Center);
        (page.name().into(), ways, UiRect::left(begin))
    };
    book.spawn((
        motion::Bookmark::new(page),
        Button,
        Action::Turn(page),
        Tooltip(format!("{}（{}）", page.about(), page as usize + 1).into()),
        Node {
            flex_direction: ways.0,
            align_items: ways.1,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(2.0),
            padding: begins,
            ..pieces::placed(area)
        },
    ))
    .with_children(|ribbon| {
        ribbon.spawn((motion::Silk(page), Tone(motion::SILK), silk));
        ribbon.spawn(kit.icon(page.icon(), 28.0, PAPER));
        ribbon.spawn((
            kit.title(name, layout::NAMES, PAPER),
            LineHeight::RelativeToFont(1.04),
            TextLayout::no_wrap(),
        ));
    });
}

fn spawn_seal(book: &mut ChildSpawnerCommands, kit: &mut Kit, at: &Layout) {
    book.spawn((
        motion::Seal::default(),
        Button,
        Action::PutAway,
        Tooltip("合上（Esc）".into()),
        ZIndex(4),
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..pieces::placed(at.seal())
        },
    ))
    .with_children(|place| {
        place
            .spawn((
                ImageNode::new(kit.assets.load("ui/paper/seal_round.webp")),
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..pieces::square(52.0)
                },
            ))
            .with_child((
                kit.title("合", layout::NAMES, PAPER),
                LineHeight::RelativeToFont(1.0),
            ));
    });
}

#[cfg(test)]
mod tests;
