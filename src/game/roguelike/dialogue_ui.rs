//! The conversation on the screen: a band of ink, who speaks, what they say, and the answers.
//!
//! [`RunDialogue`] says what is going on. A part of the picture is painted anew when what it shows
//! has changed, and only the typing and the chosen answer move in between.

use bevy::prelude::*;

use super::{
    event::{Aside, DialogueSource, RunDialogue},
    narrative::{Gain, Terms},
    page::{Choice, Page},
    skill,
    staging::Side,
};
use crate::game::{
    InteractiveInputState,
    core::{Intent, PlayerStats},
    ui::{
        Canvas, GOLD, INK, MUTED, TEXT, VERMILION, full,
        ink::{Brush, Drawn, Kit, Tone},
        lines,
        pieces::{self, Ground, Scroll},
    },
    web_runtime,
};

/// Characters a second, and how much longer a stop is.
const TYPING: f32 = 44.0;
const COMMA: f32 = 5.0;
const STOP: f32 = 11.0;
/// Seconds for which a page is seen when the reader runs through them.
const FLEETING: f32 = 0.12;

#[derive(Component)]
pub struct DialogueRoot;

/// The parts of the picture that change on their own.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Band,
    Picture,
    Words,
    Answers,
}

#[derive(Component, Clone, Copy, Debug)]
pub enum Action {
    ReadOn,
    Answer(usize),
}

/// Text that is still being written.
#[derive(Component)]
pub struct Typing {
    text: Vec<char>,
    shown: usize,
    wait: f32,
}

impl Typing {
    fn goes_on(&self) -> bool {
        self.shown < self.text.len()
    }
}

/// Bobs while the reader is waited for.
#[derive(Component)]
pub struct Cue(f32);

/// Shows that the words run past.
#[derive(Component)]
pub struct Rush;

/// The line below the words.
#[derive(Component)]
pub struct Below;

pub fn spawn(commands: &mut Commands, scope: impl Bundle) {
    let part = |part: Part| {
        (
            part,
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
        )
    };
    commands
        .spawn((
            DialogueRoot,
            scope,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            // anywhere on the screen reads on
            Button,
            Action::ReadOn,
            GlobalZIndex(40),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            for name in [Part::Band, Part::Picture, Part::Words, Part::Answers] {
                root.spawn(part(name));
            }
        });
}

/// Pointer, number keys, finishing the line that is being typed, and running through the lines.
#[allow(clippy::too_many_arguments)]
pub fn pointer_input(
    time: Res<Time>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut dialogue: ResMut<RunDialogue>,
    mut intent: ResMut<Intent>,
    interactive: Option<Res<InteractiveInputState>>,
    buttons: Query<(&Action, &Interaction), Changed<Interaction>>,
    mut typing: Query<&mut Typing>,
    mut seen: Local<f32>,
) {
    if !dialogue.active {
        return;
    }
    // whoever holds on gets to the next question, but never answers it
    let rushes = interactive.as_ref().is_some_and(|hand| hand.rushes());
    *seen = if rushes {
        *seen + time.delta_secs()
    } else {
        0.0
    };
    if *seen >= FLEETING && !dialogue.in_choice() {
        *seen = 0.0;
        intent.confirm = true;
    }
    let hover_allowed = interactive
        .as_ref()
        .is_none_or(|hand| hand.pointer_active());
    let finger = interactive.is_some_and(|hand| hand.finger);
    let writing = typing.iter().any(Typing::goes_on);
    let mut answered = false;
    for (action, interaction) in &buttons {
        let pressed = *interaction == Interaction::Pressed;
        if *interaction == Interaction::None || !pressed && !hover_allowed {
            continue;
        }
        match *action {
            Action::Answer(index) if dialogue.in_choice() && index < dialogue.choices.len() => {
                let known = dialogue.selected == Some(index);
                if !known {
                    dialogue.selected = Some(index);
                    dialogue.refusal = None;
                }
                // a finger brings a picture forward before it takes it
                let picture = dialogue.choices[index].card.is_some();
                answered |= pressed && (known || !finger || !picture);
            }
            Action::ReadOn if pressed && (writing || !dialogue.in_choice()) => {
                intent.confirm = true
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
    if dialogue.in_choice()
        && let Some(index) = keys.and_then(|k| digits.iter().position(|d| k.just_pressed(*d)))
        && index < dialogue.choices.len()
    {
        dialogue.selected = Some(index);
        dialogue.refusal = None;
        answered = true;
    }
    if answered {
        dialogue.choice_guard_secs = 0.0;
        intent.confirm = true;
    } else if intent.confirm && writing {
        // the first press shows the whole line, the next one goes on or answers
        intent.confirm = false;
        for mut line in &mut typing {
            line.shown = line.text.len();
        }
    }
}

/// What is painted at the moment.
#[derive(Default, PartialEq, Clone)]
pub struct Painted {
    open: bool,
    canvas: Canvas,
    page: usize,
    picture: Option<String>,
    answers: bool,
    side: Side,
    /// Height of the ink, more than usual where the painting ends early or answers lie on it.
    ink: f32,
}

/// Where things are for the size of the screen and the side of the portrait.
struct Layout {
    side: Side,
    /// Height of the band, and how much of it lies below its ragged edge.
    band: f32,
    written: f32,
    /// Side of the portrait, its left edge and how high it stands.
    picture: (f32, f32, f32),
    /// Left and right edge of the words.
    words: (f32, f32),
    text: f32,
}

/// Width of the words on a wide screen, and what is left free beside them where it is not that wide.
const WIDE: f32 = 860.0;
const MARGIN: f32 = 96.0;

fn layout(canvas: &Canvas, side: Side) -> Layout {
    let mut at = if canvas.narrow() {
        Layout {
            side,
            band: 356.0,
            written: 270.0,
            picture: (212.0, 12.0, 312.0),
            words: (32.0, 32.0),
            text: 23.0,
        }
    } else if canvas.short() {
        Layout {
            side,
            band: 206.0,
            written: 182.0,
            picture: (232.0, 24.0, 6.0),
            words: (274.0, 72.0),
            text: 21.0,
        }
    } else {
        // where the rows are shorter, the words take one more
        let row = if canvas.0.x < 1200.0 { 36.0 } else { 0.0 };
        Layout {
            side,
            band: 250.0 + row,
            written: 205.0 + row,
            picture: (332.0, 32.0, 8.0),
            words: (384.0, (canvas.0.x - 384.0 - WIDE).max(MARGIN)),
            text: 25.0,
        }
    };
    if side == Side::Right {
        let (wide, left, bottom) = at.picture;
        at.picture = (wide, canvas.0.x - left - wide, bottom);
        at.words = (at.words.1, at.words.0);
    }
    at
}

/// What stays free below the words: at the foot of a phone lies a bar of its own.
fn below_words(canvas: &Canvas) -> f32 {
    if canvas.short() || canvas.narrow() {
        20.0
    } else {
        12.0
    }
}

/// Share of the screen that the words cover from below.
pub(super) fn covered(canvas: &Canvas) -> f32 {
    layout(canvas, Side::Left).written / canvas.0.y
}

/// Height of the screen above the ink that the words lie on.
pub(super) fn above(canvas: &Canvas) -> f32 {
    canvas.0.y - layout(canvas, Side::Left).band
}

/// What stands above the words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Above {
    #[default]
    Nothing,
    /// Answers one below the other, so high in all.
    Strokes(u32),
    /// Answers with pictures side by side, and strokes that end their row.
    Scrolls {
        count: usize,
        beside: usize,
    },
    Gifts(usize),
}

impl Above {
    /// What stands there at the moment.
    pub fn now(canvas: &Canvas, dialogue: &RunDialogue) -> Self {
        if dialogue.in_choice() {
            Self::answers(canvas, dialogue)
        } else {
            Self::gifts(dialogue.page().map_or(&[], |page| &page.gains))
        }
    }

    /// Everything that may stand there until the conversation is over.
    pub fn to_come(canvas: &Canvas, dialogue: &RunDialogue) -> Vec<Self> {
        let pages = dialogue.pages.iter().skip(dialogue.idx);
        let mut all: Vec<Self> = pages.map(|page| Self::gifts(&page.gains)).collect();
        if !dialogue.resolved && !dialogue.choices.is_empty() {
            if !dialogue.pages.last().is_some_and(is_painted) {
                all.push(Self::answers(canvas, dialogue));
            }
            // what becomes of an answer is told too
            all.push(Self::Nothing);
            all.extend(dialogue.choices.iter().map(|c| Self::gifts(&c.terms.gains)));
        }
        all
    }

    fn answers(canvas: &Canvas, dialogue: &RunDialogue) -> Self {
        match scrolls(canvas, dialogue) {
            0 => Self::Strokes(strokes_high(answer_width(canvas, false), &dialogue.choices) as u32),
            count => Self::Scrolls {
                count,
                beside: dialogue.choices.len() - count,
            },
        }
    }

    fn gifts(gains: &[Gain]) -> Self {
        match gains.iter().filter(|gain| prize(**gain).is_some()).count() {
            0 => Self::Nothing,
            count => Self::Gifts(count),
        }
    }
}

/// The parts of the screen that a conversation leaves to the people, with the portrait on this side of the words.
pub(super) fn rooms(canvas: &Canvas, above: Above, side: Side) -> Vec<Rect> {
    let at = layout(canvas, Side::Left);
    let (wide, left, bottom) = at.picture;
    let (floor, head) = (canvas.0.y - at.band, canvas.0.y - bottom - wide);
    let below = |right: f32, low: f32| Rect::new(0.0, 0.0, right, low);
    let beside_portrait = |from: f32, low: f32| Rect::new(from, 0.0, canvas.0.x, low);
    if canvas.narrow() {
        return vec![match above {
            Above::Nothing => below(canvas.0.x, head),
            Above::Strokes(high) => below(canvas.0.x, floor - 14.0 - high as f32),
            Above::Scrolls { count, beside } => {
                let size = scroll_size(canvas, &at, count, beside);
                let across = ((canvas.0.x - 16.0) / (size.x + 6.0)).floor().max(1.0);
                let rows = (count as f32 / across).ceil();
                below(canvas.0.x, floor - rows * (size.y + 4.0) - 14.0)
            }
            Above::Gifts(1) => below(
                canvas.0.x,
                head.min(floor - gift_size(canvas, &at, 1).y - 14.0),
            ),
            Above::Gifts(_) => below(left + wide, head),
        }];
    }
    let words = at.words.0 - 20.0;
    // where a row of pictures ends that begins with the words
    let end = |count: usize, beside: usize, size: Vec2| {
        let row = count as f32 * (size.x + 6.0) + beside as f32 * (LEAVE + 6.0);
        words + row.min(canvas.0.x - words)
    };
    let mut rooms = match above {
        Above::Nothing => vec![beside_portrait(left + wide, floor)],
        Above::Strokes(high) => vec![
            below(canvas.0.x - EDGE - ANSWERS, head),
            beside_portrait(left + wide, floor - 14.0 - high as f32),
        ],
        Above::Scrolls { count, beside } => {
            let size = scroll_size(canvas, &at, count, beside);
            vec![
                below(words, head),
                beside_portrait(end(count, beside, size), floor),
            ]
        }
        Above::Gifts(count) => {
            let size = gift_size(canvas, &at, count);
            vec![
                below(words, head),
                beside_portrait(end(count, 0, size), floor),
            ]
        }
    };
    // nobody fits into less
    rooms.retain(|room| room.width() > 230.0 && room.height() > 170.0);
    if side == Side::Right {
        for room in &mut rooms {
            let (low, high) = (canvas.0.x - room.max.x, canvas.0.x - room.min.x);
            (room.min.x, room.max.x) = (low, high);
        }
    }
    rooms
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    dialogue: Res<RunDialogue>,
    stats: Option<Res<PlayerStats>>,
    interactive: Option<Res<InteractiveInputState>>,
    mut painted: Local<Painted>,
    mut roots: Query<&mut Visibility, With<DialogueRoot>>,
    mut parts: Query<(Entity, &Part, &mut Node)>,
    mut answers: Query<(&Action, &mut Tone)>,
    below: Query<Entity, With<Below>>,
    mut told: Local<Option<Aside>>,
    mut cards: Local<Vec<Handle<Image>>>,
) {
    let Ok(mut visibility) = roots.single_mut() else {
        *painted = Painted::default();
        return;
    };
    let page = dialogue.page().filter(|_| dialogue.active);
    // a painting has its own place for everybody, and whoever speaks in it is seen there
    let place = page.filter(|page| page.plate.is_none());
    let shot = dialogue.shot.filter(|_| place.is_some());
    let asked = answers_below(&canvas, &dialogue);
    let now = Painted {
        open: page.is_some(),
        canvas: *canvas,
        page: dialogue.pages.len() * 1000 + dialogue.idx,
        picture: place.and_then(|page| page.portrait().or_else(|| dialogue.scene.clone())),
        answers: dialogue.in_choice(),
        side: shot.map(|shot| shot.side).unwrap_or_default(),
        ink: (shot.map_or(0.0, |shot| shot.covered) * canvas.0.y).max(asked),
    };
    let first = now.open && !painted.open;
    let fresh = first || now.canvas != painted.canvas || now.side != painted.side;
    if now.open != painted.open {
        // the pictures of what will be offered arrive while the words are read
        *cards = dialogue
            .choices
            .iter()
            .filter_map(|choice| choice.card.clone())
            .map(|path| kit.assets.load(path))
            .collect();
    }
    let mut rewritten = false;
    if now != *painted {
        let mut at = layout(&canvas, now.side);
        if now.picture.is_none() {
            // nobody stands beside the words
            if !canvas.narrow() {
                let side = ((canvas.0.x - WIDE) * 0.5).max(MARGIN);
                at.words = (side, side);
            }
        }
        let on_ink = on_ink(&dialogue);
        if on_ink && !canvas.narrow() {
            at.words.1 = EDGE + answer_width(&canvas, true) + 20.0;
        }
        for (entity, part, mut node) in &mut parts {
            let changed = match part {
                Part::Band => fresh || now.ink != painted.ink,
                Part::Picture => {
                    fresh || now.picture != painted.picture || now.answers != painted.answers
                }
                Part::Words => fresh || now.page != painted.page,
                Part::Answers => {
                    fresh || now.answers != painted.answers || now.page != painted.page
                }
            } || !now.open;
            if !changed {
                continue;
            }
            commands.entity(entity).despawn_children();
            rewritten |= *part == Part::Words;
            let Some(page) = page else { continue };
            let wait = if first { 0.22 } else { 0.0 };
            commands.entity(entity).with_children(|parent| match part {
                Part::Band => {
                    *node = Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        right: Val::Px(0.0),
                        bottom: Val::Px(0.0),
                        height: Val::Px(at.band.max(now.ink + at.band - at.written)),
                        ..default()
                    };
                    paint_band(parent, &mut kit);
                }
                Part::Picture => {
                    let (side, left, bottom) = at.picture;
                    *node = Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        bottom: Val::Px(bottom),
                        width: Val::Px(side),
                        height: Val::Px(side),
                        ..default()
                    };
                    // answers need the room on a narrow screen
                    if let Some(path) = &now.picture
                        && !(canvas.narrow() && now.answers)
                    {
                        let fade = fresh || now.picture != painted.picture;
                        paint_picture(parent, &mut kit, path, fade, wait);
                    }
                }
                Part::Words => {
                    let (left, right) = at.words;
                    *node = Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        right: Val::Px(right),
                        bottom: Val::Px(0.0),
                        // what does not fit grows upwards
                        min_height: Val::Px(at.written.max(asked)),
                        padding: UiRect::bottom(Val::Px(below_words(&canvas))),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.0),
                        ..default()
                    };
                    // at a stall one counts what is left
                    let trades = dialogue.source == DialogueSource::Market;
                    let purse = stats.as_ref().filter(|_| trades).map(|s| s.gold);
                    // the drop falls beside the words, never on the portrait
                    let cue = match now.side {
                        _ if canvas.narrow() => -6.0,
                        Side::Left => -40.0,
                        Side::Right => 0.0,
                    };
                    write_words(
                        parent,
                        &mut kit,
                        &dialogue,
                        page,
                        (at.text, canvas.0.x - left - right, cue),
                        canvas.short(),
                        purse,
                        interactive.as_deref(),
                        wait,
                    );
                }
                Part::Answers => {
                    let cards = scrolls(&canvas, &dialogue) > 0 || !now.answers;
                    *node = if on_ink {
                        on_ink_node(&canvas, &at, &dialogue)
                    } else {
                        answers_node(&canvas, &at, cards)
                    };
                    if !now.answers && canvas.narrow() {
                        // beside the portrait
                        let beside = Val::Px(at.picture.0 + EDGE_ON_A_PHONE);
                        match now.side {
                            Side::Left => node.left = beside,
                            Side::Right => node.right = beside,
                        }
                    }
                    if now.answers {
                        write_answers(parent, &mut kit, &canvas, &at, &dialogue);
                    } else {
                        show_prizes(parent, &mut kit, &canvas, &at, page);
                    }
                }
            });
        }
        *visibility = if now.open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        *painted = now;
    }
    if !dialogue.active {
        return;
    }
    for (action, mut tone) in &mut answers {
        if let Action::Answer(index) = action {
            tone.set_if_neq(Tone(answer_colour(&dialogue, *index)));
        }
    }
    let aside = dialogue.aside();
    if *told != aside || rewritten {
        for entity in &below {
            commands.entity(entity).try_despawn();
        }
        let words = parts.iter().find(|(_, part, _)| **part == Part::Words);
        if let (Some(aside), Some((words, ..))) = (&aside, words) {
            let (text, colour) = match aside {
                Aside::Refusal(reason) => (reason.as_str(), crate::game::ui::CORAL),
                Aside::About(about) => (*about, MUTED),
            };
            commands.entity(words).with_children(|line| {
                let size = if canvas.short() { 18.0 } else { 21.0 };
                line.spawn((Below, kit.words(text, size, colour)));
            });
        }
        *told = aside;
    }
}

fn paint_band(parent: &mut ChildSpawnerCommands, kit: &mut Kit) {
    let band = kit.paint(Brush::Band, INK.with_alpha(0.95));
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        band,
        Drawn::after(0.0, 0.32),
    ));
}

fn paint_picture(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    path: &str,
    fade: bool,
    wait: f32,
) {
    let full = Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    };
    let picture = kit.picture(Brush::Blot, kit.assets.load(path.to_string()));
    let mut entity = parent.spawn((full, picture));
    if fade {
        entity.insert(Drawn::after(wait * 0.5, 0.38));
    }
}

#[allow(clippy::too_many_arguments)]
fn write_words(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    dialogue: &RunDialogue,
    page: &Page,
    (size, room, cue): (f32, f32, f32),
    low: bool,
    purse: Option<u32>,
    reader: Option<&InteractiveInputState>,
    wait: f32,
) {
    let name = match &page.who {
        Some((_, name)) => kit.title(name.clone(), 34.0, GOLD),
        None => kit.title(dialogue.title.clone(), 28.0, MUTED),
    };
    let small = page.gains.iter().filter(|gain| prize(**gain).is_none());
    let small: Vec<Gain> = small.copied().collect();
    let tags = |line: &mut ChildSpawnerCommands, kit: &mut Kit| {
        for gain in &small {
            pieces::gain_tag(line, kit, Ground::Ink, *gain);
        }
    };
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(30.0),
            ..default()
        })
        .with_children(|line| {
            line.spawn(name);
            if let Some(purse) = purse {
                let about = "身上的铜钱";
                pieces::tag(
                    line,
                    kit,
                    Ground::Ink,
                    "coin",
                    GOLD,
                    purse.to_string(),
                    about,
                );
            }
            // a low screen has no row to spare for them
            if low {
                tags(line, kit);
            }
        });
    let text: Vec<char> = page.text.chars().collect();
    let rushes = reader.is_some_and(|hand| hand.rushes());
    let typed = reader.is_some() && !rushes;
    let shown = if typed { 0 } else { text.len() };
    parent
        .spawn((
            kit.words(text[..shown].iter().collect::<String>(), size, TEXT),
            bevy::text::LineHeight::RelativeToFont(1.45),
            Node {
                max_width: Val::Px(full(&page.text, size, room)),
                ..default()
            },
        ))
        .with_child((
            // the rest is there already, unseen, so that no line jumps while it is written
            TextSpan::new(text[shown..].iter().collect::<String>()),
            kit.font.text_font(size),
            bevy::text::LineHeight::RelativeToFont(1.45),
            TextColor(Color::NONE),
        ))
        .insert(Typing { text, shown, wait });
    if !low && !small.is_empty() {
        parent
            .spawn(Node {
                margin: UiRect::top(Val::Px(6.0)),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(26.0),
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|line| tags(line, kit));
    }
    if !dialogue.in_choice() {
        parent.spawn((
            Cue(0.0),
            ImageNode::new(kit.assets.load("ui/icons/spirit.webp")).with_color(Color::NONE),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(cue),
                bottom: Val::Px(24.0),
                width: Val::Px(22.0),
                height: Val::Px(22.0),
                ..default()
            },
        ));
        const SIGN: f32 = 34.0;
        parent.spawn((
            Rush,
            ImageNode::new(kit.assets.load("ui/icons/rush.webp")).with_color(rush_colour(rushes)),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(cue + (22.0 - SIGN) / 2.0),
                bottom: Val::Px(20.0),
                width: Val::Px(SIGN),
                height: Val::Px(SIGN),
                ..default()
            },
        ));
    }
}

fn rush_colour(rushes: bool) -> Color {
    GOLD.with_alpha(if rushes { 1.0 } else { 0.0 })
}

/// What deserves a scroll of its own when it is received: picture, name and what it does.
fn prize(gain: Gain) -> Option<(String, &'static str, String)> {
    match gain {
        Gain::Relic(relic) => Some((
            pieces::relic_picture(relic),
            relic.name(),
            relic.desc().into(),
        )),
        Gain::Skill(id) => {
            let def = skill::skill(id);
            Some((pieces::skill_picture(id), def.name, def.desc()))
        }
        _ => None,
    }
}

fn answers_node(canvas: &Canvas, at: &Layout, cards: bool) -> Node {
    let base = Node {
        position_type: PositionType::Absolute,
        bottom: Val::Px(at.band + if canvas.short() { 2.0 } else { 14.0 }),
        ..default()
    };
    if cards {
        let (left, right, justify_content) = match at.side {
            _ if canvas.narrow() => (8.0, 8.0, JustifyContent::Center),
            Side::Left => (at.words.0 - 20.0, 8.0, JustifyContent::FlexStart),
            Side::Right => (8.0, at.words.1 - 20.0, JustifyContent::FlexEnd),
        };
        Node {
            left: Val::Px(left),
            right: Val::Px(right),
            justify_content,
            align_items: AlignItems::FlexEnd,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(4.0),
            ..base
        }
    } else {
        let (left, right) = match at.side {
            _ if canvas.narrow() => (Val::Auto, Val::Px(14.0)),
            Side::Left => (Val::Auto, Val::Px(EDGE)),
            Side::Right => (Val::Px(EDGE), Val::Auto),
        };
        Node {
            left,
            right,
            width: Val::Px(answer_width(canvas, false)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(BETWEEN),
            ..base
        }
    }
}

/// Width of the answers, their distance from the edge of a wide screen and from each other.
const ANSWERS: f32 = 660.0;
const BETWEEN: f32 = 10.0;
const EDGE: f32 = 56.0;
/// Room between the portrait and the edge of a tall screen.
const EDGE_ON_A_PHONE: f32 = 12.0;
/// How high scrolls that lie side by side on a tall screen reach: the people stand above them.
const ONE_ROW: f32 = 290.0;
/// Width of the stroke that leaves a page of scrolls.
const LEAVE: f32 = 168.0;
/// Room between two answers, and what an answer without a scroll needs in height.
const GAP: f32 = 8.0;
const ROW: f32 = 64.0;

/// Size of the letters of an answer; what a row of them and a row of its terms need in height, and room above and
/// below them.
const LETTERS: f32 = 22.0;
const LINE: f32 = LETTERS * 1.2;
const TERMS: f32 = 27.0;
const AIR: f32 = 9.0;

fn is_painted(page: &Page) -> bool {
    page.plate.is_some()
}

/// The answers to a painting lie on the ink, so that nothing covers the people in it: beside the question, on an
/// upright screen below it.
fn on_ink(dialogue: &RunDialogue) -> bool {
    dialogue.in_choice() && dialogue.page().is_some_and(is_painted)
}

fn on_ink_node(canvas: &Canvas, at: &Layout, dialogue: &RunDialogue) -> Node {
    let wide = answer_width(canvas, true);
    let high = strokes_high(wide, &dialogue.choices);
    let (right, height) = if canvas.narrow() {
        (FOOT, high)
    } else {
        (EDGE, high.max(at.written - FOOT))
    };
    Node {
        position_type: PositionType::Absolute,
        bottom: Val::Px(FOOT),
        right: Val::Px(right),
        width: Val::Px(wide),
        height: Val::Px(height),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        row_gap: Val::Px(BETWEEN),
        ..default()
    }
}

/// Room below answers that lie on the ink, and what the name of a question needs above it.
const FOOT: f32 = 14.0;
const NAME: f32 = 45.0;

/// How high the ink of an upright screen is for a question whose answers lie below it, as soon as its painting is
/// there.
fn answers_below(canvas: &Canvas, dialogue: &RunDialogue) -> f32 {
    let open = canvas.narrow() && !dialogue.resolved && !dialogue.choices.is_empty();
    let question = dialogue
        .pages
        .last()
        .filter(|page| open && is_painted(page));
    let shown = dialogue.page().is_some_and(is_painted);
    let Some(question) = question.filter(|_| shown) else {
        return 0.0;
    };
    let at = layout(canvas, Side::Left);
    let rows = lines(
        &question.text,
        at.text,
        canvas.0.x - at.words.0 - at.words.1,
    );
    let answers = strokes_high(answer_width(canvas, true), &dialogue.choices);
    NAME + rows as f32 * at.text * 1.45 + BETWEEN + answers + FOOT
}

fn answer_width(canvas: &Canvas, on_ink: bool) -> f32 {
    let wide = if on_ink { 600.0 } else { ANSWERS };
    wide.min(canvas.0.x * 0.94)
}

/// How high the strokes of all answers are together.
fn strokes_high(wide: f32, choices: &[Choice]) -> f32 {
    let high = choices.iter().map(|choice| written(wide, choice).1);
    high.sum::<f32>() + BETWEEN * choices.len().saturating_sub(1) as f32
}

fn answer_colour(dialogue: &RunDialogue, index: usize) -> Color {
    let chosen = dialogue.selected == Some(index);
    if !chosen && on_ink(dialogue) {
        Color::srgb(0.17, 0.22, 0.23)
    } else {
        pieces::stroke_colour(chosen)
    }
}

/// Where the words of an answer begin in a stroke so wide, and how much room they have before it runs dry.
fn column(wide: f32, choice: &Choice) -> (f32, f32) {
    let left = if choice.card.is_some() { 84.0 } else { 38.0 };
    (left, wide * (1.0 - pieces::DRY) - left)
}

/// The words of an answer in rows that end where one pauses, and how high its stroke is.
fn written(wide: f32, choice: &Choice) -> (String, f32) {
    let (_, room) = column(wide, choice);
    let words = pieces::phrased(&choice.label, LETTERS, room);
    let rows = words.lines().count() as f32;
    let high = rows * LINE + terms_rows(&choice.terms, room) as f32 * TERMS + 2.0 * AIR;
    (words, high.max(60.0))
}

/// Room between two terms of an answer.
const APART: f32 = 18.0;

/// How many rows the terms of an answer need when they are `room` wide.
fn terms_rows(terms: &Terms, room: f32) -> usize {
    let tag = |words: &str| 30.0 + pieces::width(words, 19.0);
    let gain = |gain: &Gain| tag(&gain.amount());
    let mut wide: Vec<f32> = terms.cost.iter().chain(&terms.gains).map(gain).collect();
    if let Some((chance, otherwise)) = &terms.risk {
        wide.push(tag(&format!("{chance}%")));
        if !otherwise.is_empty() {
            wide.push(pieces::width("否则", 18.0));
            wide.extend(otherwise.iter().map(gain));
        }
    }
    wide.extend(terms.note.map(|note| pieces::width(note, 18.0)));
    let (mut rows, mut x) = (wide.len().min(1), 0.0);
    for own in wide {
        if x > 0.0 && x + own > room {
            rows += 1;
            x = 0.0;
        }
        x += own + APART;
    }
    rows
}

/// How many answers are scrolls. More than a row of them would hide everybody on a tall screen.
fn scrolls(canvas: &Canvas, dialogue: &RunDialogue) -> usize {
    let count = dialogue.choices.iter().filter(|c| c.card.is_some()).count();
    if canvas.narrow() && count > 3 {
        0
    } else {
        count
    }
}

/// The largest size at which `count` scrolls and `beside` strokes fit above the band.
fn scroll_size(canvas: &Canvas, at: &Layout, count: usize, beside: usize) -> Vec2 {
    let left = if canvas.narrow() {
        16.0
    } else {
        at.words.0.max(at.words.1)
    };
    let across = canvas.0.x - left - 24.0;
    let mut up = canvas.0.y - at.band - 30.0;
    if canvas.narrow() && count <= 3 {
        up = up.min(ONE_ROW);
    }
    let strokes = beside as f32 * (LEAVE + GAP);
    let count = count.max(1);
    let mut best = 0.0_f32;
    for columns in 1..=count {
        let rows = count.div_ceil(columns);
        let last = count - (rows - 1) * columns;
        let wide = across / columns as f32 - GAP;
        // the strokes end the last row, or have one of their own
        for (wide, up) in [
            (wide.min((across - strokes) / last as f32 - GAP), up),
            (wide, up - ROW),
        ] {
            let high = up / rows as f32 - GAP;
            best = best.max(high.min(wide * 1.52));
        }
    }
    let h = best.min(396.0);
    Vec2::new(h / 1.52, h)
}

fn write_answers(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    canvas: &Canvas,
    at: &Layout,
    dialogue: &RunDialogue,
) {
    let scrolls = scrolls(canvas, dialogue);
    let size = scroll_size(canvas, at, scrolls, dialogue.choices.len() - scrolls);
    let tags = |choice: &Choice| {
        let terms = &choice.terms;
        let mut tags = terms.gains.clone();
        tags.extend(terms.cost);
        tags
    };
    let rows = dialogue
        .choices
        .iter()
        .map(|choice| pieces::tag_rows(&tags(choice), size))
        .max()
        .unwrap_or(0);
    for (index, choice) in dialogue.choices.iter().enumerate() {
        let wait = 0.05 * index as f32;
        match choice.card.clone().filter(|_| scrolls > 0) {
            Some(picture) => {
                pieces::scroll(
                    parent,
                    kit,
                    Scroll {
                        picture,
                        name: &choice.label,
                        about: String::new(),
                        tags: tags(choice),
                        rows,
                        size,
                    },
                    wait,
                    (Action::Answer(index), Lifted(index)),
                    |_, _| {},
                );
            }
            None => {
                // a short stroke ends a row of scrolls
                let line = dialogue.source == DialogueSource::Market;
                let wide = answer_width(canvas, on_ink(dialogue));
                let (left, room) = column(wide, choice);
                let (words, _) = written(wide, choice);
                let (width, dry) = if line {
                    (LEAVE, left)
                } else {
                    (wide, wide - left - room - 1.0)
                };
                let node = Node {
                    width: Val::Px(width),
                    min_height: Val::Px(60.0),
                    padding: UiRect::new(Val::Px(left), Val::Px(dry), Val::Px(AIR), Val::Px(AIR)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(3.0),
                    ..default()
                };
                let row = pieces::stroke(
                    parent,
                    kit,
                    node,
                    answer_colour(dialogue, index),
                    Action::Answer(index),
                    |row, kit| {
                        if let Some(picture) = choice.card.clone() {
                            let picture = kit.assets.load(picture);
                            row.spawn((
                                kit.picture(Brush::Blot, picture),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(22.0),
                                    top: Val::Px(6.0),
                                    width: Val::Px(52.0),
                                    height: Val::Px(52.0),
                                    ..default()
                                },
                            ));
                        }
                        row.spawn((kit.words(words, LETTERS, TEXT), TextLayout::no_wrap()));
                        write_terms(row, kit, choice);
                    },
                );
                parent
                    .commands()
                    .entity(row)
                    .insert(Drawn::after(wait, 0.26));
            }
        }
    }
}

/// What an answer costs, gives and risks, as tags below its words.
fn write_terms(row: &mut ChildSpawnerCommands, kit: &mut Kit, choice: &Choice) {
    let Terms {
        cost,
        gains,
        risk,
        note,
    } = &choice.terms;
    if cost.is_none() && gains.is_empty() && risk.is_none() && note.is_none() {
        return;
    }
    row.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::Center,
        column_gap: Val::Px(APART),
        row_gap: Val::Px(2.0),
        ..default()
    })
    .with_children(|tags| {
        if let Some(cost) = cost {
            pieces::gain_tag(tags, kit, Ground::Ink, *cost);
        }
        if let Some((chance, _)) = risk {
            pieces::tag(
                tags,
                kit,
                Ground::Ink,
                "event",
                GOLD,
                format!("{chance}%"),
                format!("有 {chance}% 的机会成事"),
            );
        }
        for gain in gains {
            pieces::gain_tag(tags, kit, Ground::Ink, *gain);
        }
        if let Some((_, otherwise)) = risk
            && !otherwise.is_empty()
        {
            tags.spawn(kit.words("否则", 18.0, MUTED));
            for gain in otherwise {
                pieces::gain_tag(tags, kit, Ground::Ink, *gain);
            }
        }
        if let Some(note) = note {
            tags.spawn(kit.words(*note, 18.0, MUTED));
        }
    });
}

/// A card that comes forward when it is the chosen one.
#[derive(Component)]
pub struct Lifted(usize);

/// The size of what is received, when it is `count` things at once.
fn gift_size(canvas: &Canvas, at: &Layout, count: usize) -> Vec2 {
    if !canvas.narrow() {
        return scroll_size(canvas, at, count, 0);
    }
    // one above the other, beside the portrait
    let wide = canvas.0.x - at.picture.0 - EDGE_ON_A_PHONE - 24.0;
    let high = (canvas.0.y - at.band - 30.0) / count as f32 - GAP;
    let h = high.min(wide * 1.52);
    Vec2::new(h / 1.52, h)
}

/// Received relics and skills are unrolled above the words.
fn show_prizes(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    canvas: &Canvas,
    at: &Layout,
    page: &Page,
) {
    let prizes: Vec<_> = page.gains.iter().filter_map(|gain| prize(*gain)).collect();
    let size = gift_size(canvas, at, prizes.len().max(1));
    for (index, (picture, name, about)) in prizes.into_iter().enumerate() {
        pieces::scroll(
            parent,
            kit,
            Scroll {
                picture,
                name,
                about,
                tags: Vec::new(),
                rows: 0,
                size,
            },
            0.25 + index as f32 * 0.15,
            Action::ReadOn,
            |_, _| {},
        );
    }
}

/// Writes on, bobs the cue once the line is there, shows that the words run past, and brings the chosen card forward.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn animate(
    time: Res<Time>,
    interactive: Option<Res<InteractiveInputState>>,
    mut lines: Query<(&mut Typing, &mut Text, &Children)>,
    mut rest: Query<&mut TextSpan>,
    mut cues: Query<(&mut Cue, &mut ImageNode, &mut Node)>,
    mut signs: Query<&mut ImageNode, (With<Rush>, Without<Cue>)>,
    dialogue: Res<RunDialogue>,
    stats: Res<PlayerStats>,
    mut cards: Query<(&Lifted, &mut UiTransform, &mut ImageNode), (Without<Cue>, Without<Rush>)>,
) {
    let dt = time.delta_secs();
    let pace = web_runtime::writing_pace();
    let mut writing = false;
    for (mut line, mut text, children) in &mut lines {
        let before = line.shown;
        line.wait -= dt * pace;
        while line.wait <= 0.0 && line.shown < line.text.len() {
            let c = line.text[line.shown];
            line.shown += 1;
            line.wait += match c {
                '，' | '、' | '：' | '；' => COMMA,
                '。' | '！' | '？' | '…' | '—' => STOP,
                _ => 1.0,
            } / TYPING;
        }
        writing |= line.goes_on();
        let written = text.0.chars().count();
        if line.shown != before || written != line.shown {
            text.0 = line.text[..line.shown].iter().collect();
            for child in children {
                if let Ok(mut span) = rest.get_mut(*child) {
                    span.0 = line.text[line.shown..].iter().collect();
                }
            }
        }
    }
    let rushes = interactive.is_some_and(|hand| hand.rushes());
    for mut sign in &mut signs {
        sign.color = rush_colour(rushes);
    }
    for (mut cue, mut image, mut node) in &mut cues {
        cue.0 = if writing || rushes { 0.0 } else { cue.0 + dt };
        let there = (cue.0 * 4.0).min(1.0);
        image.color = VERMILION.with_alpha(there);
        node.bottom = Val::Px(24.0 + 4.0 * (cue.0 * 4.2).sin());
    }
    for (card, mut at, mut sheet) in &mut cards {
        let chosen = dialogue.selected == Some(card.0);
        let goal = if chosen { -12.0 } else { 0.0 };
        let now = match at.translation.y {
            Val::Px(y) => y,
            _ => 0.0,
        };
        let next = now + (goal - now) * (1.0 - (-dt * 16.0).exp());
        if (next - now).abs() > 0.01 {
            at.translation.y = Val::Px(next);
        }
        let cost = dialogue.choices.get(card.0).and_then(|c| c.terms.cost);
        let light = match cost {
            // out of reach
            Some(Gain::Gold(price)) if stats.gold as i32 + price < 0 => 0.42,
            _ if chosen || dialogue.selected.is_none() => 1.0,
            _ => 0.72,
        };
        let colour = Color::srgb(light, light, light);
        if sheet.color != colour {
            sheet.color = colour;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::super::{
        CHAPTERS, JOURNEY_MARKER_PLANS, RunState, commission, content,
        event::resolve_choice,
        graph::NodeKind,
        page, puzzle,
        stages::stage_at,
        web_files::{run_at, side_stories},
    };
    use super::*;
    use crate::game::{
        core::Rng,
        ui::trial::{self, SHAPES},
    };

    /// The conversation as it is laid out on a screen.
    fn on_screen(screen: Vec2) -> App {
        let mut app = trial::app(screen);
        app.init_resource::<RunDialogue>()
            .init_resource::<PlayerStats>()
            .add_systems(Update, (update, animate).chain());
        spawn(&mut app.world_mut().commands(), ());
        app.update();
        app
    }

    /// Everything that is said and asked on a stage, and what every answer leads to.
    fn talks(chapter: usize, stage: usize) -> Vec<RunDialogue> {
        let run = run_at(chapter, stage);
        let (own, map) = (stage_at(chapter, stage), run.journey_map());
        let mut talks = Vec::new();
        let mut tell = |title: &str, pages: Vec<Page>| {
            let mut talk = RunDialogue::default();
            talk.tell(title, pages, None);
            talks.push(talk);
        };
        let (beat, intro) = (run.journey_beat(), run.journey_intro());
        let arrival = [intro.scene_line, intro.party_line].map(Page::new);
        tell(beat.title, arrival.into());
        if stage == 0 {
            let card = content::CHAPTER_CARDS[chapter];
            tell(run.chapter_def().title, page::pages(card));
        }
        if run.is_boss_stage() {
            for boss in run.chapter_def().bosses {
                for heart in [true, false] {
                    let (title, lines) = content::boss_taunt(*boss, heart);
                    tell(title, page::pages(lines));
                }
            }
            tell(beat.title, page::pages(run.chapter_clear_reward().after));
            return talks;
        }
        if own.puzzle {
            let riddle = puzzle::riddle(map);
            tell(riddle.title, riddle.clues.iter().map(Page::new).collect());
            tell(riddle.title, vec![Page::new(riddle.solved)]);
        }
        tell("", commission::small_talk(&run, map));
        let plan = JOURNEY_MARKER_PLANS[chapter][stage];
        let mut ask = |open: &dyn Fn(&mut RunDialogue, &RunState)| {
            let mut asked = RunDialogue::default();
            open(&mut asked, &run);
            // whatever luck has to do with it
            for (pick, seed) in (0..asked.choices.len()).flat_map(|n| (1..6).map(move |s| (n, s))) {
                let (mut talk, mut run) = (asked.clone(), run_at(chapter, stage));
                let mut stats = PlayerStats {
                    gold: 999,
                    potions: 9,
                    ..default()
                };
                resolve_choice(&mut talk, pick, &mut stats, &mut run, &mut Rng(seed * 977));
                talks.push(talk);
            }
            talks.push(asked);
        };
        for target in commission::ERRANDS {
            ask(&|talk, run| talk.open_errand(map, target, run));
        }
        for event in own.events.iter().copied().chain(side_stories(chapter)) {
            ask(&|talk, run| talk.open_event(event, run));
        }
        if plan.contains(&NodeKind::Rest) {
            ask(&|talk, run| talk.open_rest(run));
        }
        if plan.contains(&NodeKind::Market) {
            ask(&|talk, run| talk.open_market(run));
        }
        if stage == 0 {
            for roll in 0..content::story_count(chapter) {
                ask(&|talk, _| talk.open_story(chapter, roll));
            }
        }
        talks
    }

    fn app(choosing: bool) -> App {
        let mut app = App::new();
        let mut dialogue = RunDialogue::default();
        // 「仙丹」贩子: two pages, somebody speaks and then the story goes on
        dialogue.open_event(12, &RunState::new(&mut Rng::default()));
        dialogue.idx = if choosing {
            dialogue.pages.len() - 1
        } else {
            0
        };
        app.insert_resource(dialogue)
            .insert_resource(Intent::default())
            .init_resource::<Time>()
            .add_systems(Update, pointer_input);
        app
    }

    /// Whether the reader got on within a second of holding a key, the mouse or a finger.
    fn holds(app: &mut App, secs: f32) -> bool {
        app.insert_resource(InteractiveInputState::held_for(secs));
        (0..20).any(|_| {
            let mut time = app.world_mut().resource_mut::<Time>();
            time.advance_by(std::time::Duration::from_millis(50));
            app.update();
            std::mem::take(&mut app.world_mut().resource_mut::<Intent>().confirm)
        })
    }

    fn selected(app: &App) -> Option<usize> {
        app.world().resource::<RunDialogue>().selected
    }

    fn confirmed(app: &App) -> bool {
        app.world().resource::<Intent>().confirm
    }

    /// Every answer of an event or a story.
    fn all_answers() -> Vec<Choice> {
        let run = RunState::new(&mut Rng::default());
        let mut dialogue = RunDialogue::default();
        let mut all = Vec::new();
        for event in &content::EVENTS {
            dialogue.open_event(event.id, &run);
            all.append(&mut dialogue.choices);
        }
        for chapter in 0..CHAPTERS.len() {
            for roll in 0..content::story_count(chapter) {
                dialogue.open_story(chapter, roll);
                all.append(&mut dialogue.choices);
            }
        }
        all
    }

    #[test]
    fn answers_are_written_where_their_stroke_has_ink() {
        let answers = all_answers();
        assert!(answers.len() > 80, "{}", answers.len());
        for screen in [(1280.0, 720.0), (844.0, 390.0), (390.0, 844.0)] {
            let canvas = Canvas::fit(Vec2::from(screen)).0;
            for (choice, on_ink) in answers.iter().flat_map(|own| [(own, false), (own, true)]) {
                let wide = answer_width(&canvas, on_ink);
                let (left, room) = column(wide, choice);
                let (words, high) = written(wide, choice);
                let longest = words.lines().map(|row| pieces::width(row, LETTERS));
                let longest = longest.fold(0.0, f32::max);
                let ink = wide * (1.0 - pieces::DRY);
                assert!(left + longest <= ink, "{words} on {screen:?}");
                assert!(words.lines().count() <= 3, "{words} on {screen:?}");
                assert!(high <= 150.0, "{words} on {screen:?}: {high}");
                assert!(room > 200.0, "{screen:?}");
                if std::env::var("SHOW_ANSWERS").is_ok() {
                    let rows = terms_rows(&choice.terms, room);
                    println!(
                        "{:.0} {high:.0} {rows} {}",
                        canvas.0.x,
                        words.replace('\n', " | ")
                    );
                }
            }
        }
    }

    #[test]
    fn question_and_answers_to_a_painting_fit_on_the_ink() {
        let mut dialogue = RunDialogue::default();
        let stories = (0..CHAPTERS.len()).flat_map(|chapter| {
            (0..content::story_count(chapter)).map(move |roll| (chapter, roll))
        });
        let mut painted = 0;
        for (chapter, roll) in stories {
            dialogue.open_story(chapter, roll);
            dialogue.idx = dialogue.pages.len() - 1;
            if !on_ink(&dialogue) {
                continue;
            }
            painted += 1;
            for screen in [(1280.0, 720.0), (844.0, 390.0), (390.0, 844.0)] {
                let canvas = Canvas::fit(Vec2::from(screen)).0;
                let at = layout(&canvas, Side::Left);
                let high = strokes_high(answer_width(&canvas, true), &dialogue.choices);
                let below = answers_below(&canvas, &dialogue);
                let title = &dialogue.title;
                if canvas.narrow() {
                    assert!(
                        (high + 90.0..at.band - 40.0).contains(&below),
                        "{title}: {below}"
                    );
                } else {
                    assert_eq!(below, 0.0, "{title}");
                    assert!(
                        FOOT + high <= at.band - 8.0,
                        "{title} on {screen:?}: {high}"
                    );
                }
            }
        }
        assert!(painted >= 5, "{painted}");
    }

    #[test]
    fn people_stand_beside_the_answers_or_above_them() {
        for screen in [
            (1280.0, 720.0),
            (1920.0, 1080.0),
            (844.0, 390.0),
            (390.0, 844.0),
        ] {
            let canvas = Canvas::fit(Vec2::from(screen)).0;
            let at = layout(&canvas, Side::Left);
            for lines in 2..=3 {
                let all = lines as f32 * (ROW + BETWEEN);
                let above = Above::Strokes(all as u32);
                let high = canvas.0.y - at.band - all;
                for side in [Side::Left, Side::Right] {
                    let rooms = rooms(&canvas, above, side);
                    assert!(!rooms.is_empty(), "{screen:?}");
                    for room in rooms {
                        assert!(room.width() > 230.0 && room.height() > 170.0, "{screen:?}");
                        let clear = match side {
                            Side::Left => room.max.x <= canvas.0.x - EDGE - ANSWERS,
                            Side::Right => room.min.x >= EDGE + ANSWERS,
                        };
                        assert!(room.max.y <= high || clear, "{screen:?} {room:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn people_stand_clear_of_pictures_and_gifts() {
        let screens = [(1280.0, 720.0), (844.0, 390.0), (390.0, 844.0)];
        for screen in screens {
            let canvas = Canvas::fit(Vec2::from(screen)).0;
            let at = layout(&canvas, Side::Left);
            for count in 1..=3 {
                let size = gift_size(&canvas, &at, count);
                let from = if canvas.narrow() {
                    at.picture.0 + EDGE_ON_A_PHONE
                } else {
                    at.words.0 - 20.0
                };
                let (columns, rows) = if canvas.narrow() {
                    (1, count)
                } else {
                    (count, 1)
                };
                let to = from + columns as f32 * (size.x + 6.0);
                let top = canvas.0.y - at.band - rows as f32 * size.y - 14.0;
                let rooms = rooms(&canvas, Above::Gifts(count), Side::Left);
                assert!(!rooms.is_empty(), "{count} on {screen:?}");
                for room in rooms {
                    let clear = room.max.x <= from || room.min.x >= to - 1.0;
                    assert!(
                        clear || room.max.y <= top + 1.0,
                        "{count} on {screen:?} {room:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn hover_previews_press_confirms_and_pointer_leave_preserves_keyboard_selection() {
        let mut app = app(true);
        let button = app
            .world_mut()
            .spawn((Button, Action::Answer(1), Interaction::Hovered))
            .id();
        app.update();
        assert_eq!((selected(&app), confirmed(&app)), (Some(1), false));
        app.world_mut().entity_mut(button).insert(Interaction::None);
        app.world_mut().resource_mut::<RunDialogue>().selected = Some(0);
        app.update();
        assert_eq!(selected(&app), Some(0));
        app.world_mut()
            .entity_mut(button)
            .insert(Interaction::Pressed);
        app.update();
        assert_eq!((selected(&app), confirmed(&app)), (Some(1), true));
    }

    #[test]
    fn a_finger_says_a_line_at_once_but_looks_at_wares_first() {
        let touch = |app: &mut App, index| {
            app.world_mut().resource_mut::<Intent>().clear();
            app.world_mut()
                .spawn((Button, Action::Answer(index), Interaction::Pressed));
            app.update();
            confirmed(app)
        };
        let mut talk = app(true);
        talk.insert_resource(InteractiveInputState::of_a_finger());
        assert!(touch(&mut talk, 1));
        let mut stall = app(true);
        stall.insert_resource(InteractiveInputState::of_a_finger());
        let run = RunState::new(&mut Rng::default());
        let mut dialogue = stall.world_mut().resource_mut::<RunDialogue>();
        dialogue.open_market(&run);
        let goodbye = dialogue.choices.len() - 1;
        assert_eq!(dialogue.selected, None);
        assert!(!touch(&mut stall, 0));
        assert_eq!(selected(&stall), Some(0));
        assert!(touch(&mut stall, 0));
        assert!(touch(&mut stall, goodbye));
    }

    #[test]
    fn reading_and_closed_dialogues_ignore_hidden_answers() {
        let mut app = app(false);
        app.world_mut()
            .spawn((Button, Action::Answer(1), Interaction::Pressed));
        app.update();
        assert!(!confirmed(&app));
        app.world_mut().resource_mut::<RunDialogue>().active = false;
        app.world_mut()
            .spawn((Button, Action::ReadOn, Interaction::Pressed));
        app.update();
        assert!(!confirmed(&app));
    }

    #[test]
    fn a_press_anywhere_reads_on_but_never_answers() {
        for (choosing, reads) in [(false, true), (true, false)] {
            let mut app = app(choosing);
            app.world_mut()
                .spawn((Button, Action::ReadOn, Interaction::Pressed));
            app.update();
            assert_eq!(confirmed(&app), reads);
        }
    }

    #[test]
    fn whoever_holds_on_runs_through_the_lines_but_never_answers() {
        assert!(holds(&mut app(false), 1.0));
        assert!(!holds(&mut app(false), 0.3));
        assert!(!holds(&mut app(true), 5.0));
    }

    #[test]
    fn the_first_press_finishes_the_line_and_the_second_goes_on_or_answers() {
        for choosing in [false, true] {
            let mut app = app(choosing);
            app.world_mut().spawn(Typing {
                text: "半山腰竟有一间酒肆".chars().collect(),
                shown: 2,
                wait: 0.0,
            });
            for expected in [false, true] {
                app.world_mut().resource_mut::<Intent>().confirm = true;
                app.update();
                assert_eq!(confirmed(&app), expected);
            }
        }
    }

    #[test]
    fn below_the_last_line_there_is_room_for_the_bar_of_a_phone() {
        let stages = (0..CHAPTERS.len()).flat_map(|chapter| {
            (0..JOURNEY_MARKER_PLANS[chapter].len()).map(move |n| (chapter, n))
        });
        let talks: Vec<RunDialogue> = stages.flat_map(|(c, n)| talks(c, n)).collect();
        let low = Vec2::new(854.0, 480.0);
        let mut tight = Vec::new();
        for screen in SHAPES.into_iter().chain([low]) {
            let mut app = on_screen(screen);
            let canvas = Canvas(screen);
            let mut seen = HashSet::new();
            for talk in &talks {
                let picks = (0..talk.pages.len())
                    .flat_map(|idx| (0..talk.choices.len().max(1)).map(move |pick| (idx, pick)));
                for (idx, pick) in picks {
                    let mut now = talk.clone();
                    (now.idx, now.selected) = (idx, Some(pick));
                    let (page, about) = (&talk.pages[idx], now.in_choice().then(|| now.aside()));
                    if !seen.insert(format!("{page:?} {about:?}")) {
                        continue;
                    }
                    app.insert_resource(now);
                    app.update();
                    app.update();
                    trial::assert_fits(&mut app, &page.text);
                    let left = screen.y - trial::lowest(&mut app);
                    if left < below_words(&canvas) {
                        tight.push(format!("{screen} {left:.0} {about:?} {}", page.text));
                    }
                }
            }
            assert!(seen.len() > 600, "{}", seen.len());
        }
        assert!(tight.is_empty(), "{}: {tight:#?}", tight.len());
    }

    #[test]
    fn the_goods_stay_where_they_are_when_one_is_bought() {
        let goods = |app: &mut App| -> Vec<Vec2> {
            trial::wait(app, 0.6);
            let of = |index| move |it: &Action| matches!(it, Action::Answer(i) if *i == index);
            let places = (0..4).flat_map(|index| trial::places(app, of(index)));
            places.map(|place| place.center()).collect()
        };
        // the second stall sells a treasure too, and something else takes its place
        for (screen, (chapter, stage)) in SHAPES
            .into_iter()
            .flat_map(|screen| [(0, 0), (1, 2)].map(|stage| (screen, stage)))
        {
            for ware in 0..3 {
                let (mut run, mut rng) = (run_at(chapter, stage), Rng(5));
                let mut stats = PlayerStats {
                    gold: 999,
                    ..default()
                };
                let mut app = on_screen(screen);
                let mut stall = RunDialogue::default();
                stall.open_market(&run);
                stall.selected = Some(ware);
                app.insert_resource(stall.clone());
                let before = goods(&mut app);
                assert_eq!(before.len(), 4);
                resolve_choice(&mut stall, ware, &mut stats, &mut run, &mut rng);
                assert!(stats.gold < 999);
                stall.selected = Some(ware);
                app.insert_resource(stall);
                let after = goods(&mut app);
                let moved = before.iter().zip(&after).map(|(a, b)| a.distance(*b));
                let far = moved.fold(0.0, f32::max);
                assert!(after.len() == 4 && far < 0.5, "{ware} on {screen}: {far}");
            }
        }
    }

    #[test]
    fn scrolls_fit_above_the_band_on_every_screen() {
        for size in [
            Vec2::new(1280.0, 720.0),
            Vec2::new(1024.0, 768.0),
            Vec2::new(1039.0, 480.0),
            Vec2::new(480.0, 1039.0),
        ] {
            let canvas = Canvas(size);
            let at = layout(&canvas, Side::Left);
            for count in 1..=4 {
                let scroll = scroll_size(&canvas, &at, count, 1);
                let across = size.x - at.words.0.min(16.0) - 8.0;
                // the way the row wraps
                let (mut x, mut high, mut row) = (0.0, 0.0, 0.0_f32);
                for item in std::iter::repeat_n(scroll, count).chain([Vec2::new(LEAVE, 60.0)]) {
                    if x > 0.0 && x + item.x > across {
                        high += row + 4.0;
                        (x, row) = (0.0, 0.0);
                    }
                    x += item.x + 6.0;
                    row = row.max(item.y);
                }
                assert!(high + row + at.band < size.y, "{size} {count} {scroll}");
                assert!(scroll.x > 130.0, "{size} {count} {scroll}");
            }
        }
    }
}
