//! What the hero can do: six commands along the lower edge, or the arts he has learned in their place, and a
//! strip of ink that says what would come of the chosen one.

use bevy::{prelude::*, ui::VisualBox};

use super::{
    super::{
        ARTS, BattleLesson, BattleState, COMMANDS, EnemyIntent, Phase,
        rules::{self, Answer, Command, Forecast, Refusal},
        skill_cost,
    },
    Bearing, Foresight, HAZE, Late, around, at, hollow,
    intent::range,
    layout::{MOST, art_layout, layout, page},
    nature,
    sides::tally,
};
use crate::game::{
    InteractiveInputState,
    core::{Intent, PlayerStats},
    roguelike::{
        RunState,
        skill::{Element, SkillId, SkillStatus, skill},
    },
    state::AppState,
    ui::{
        CORAL, Canvas, GOLD, GOLD_BRIGHT, HEALTH, INK, JADE, MUTED, ON_PAPER, PAPER, PAPER_DIM,
        SPIRIT, TEXT, Tooltip, VERMILION,
        ink::{After, Brush, Drawn, Drying, Facing, Kit, Tone},
        pieces,
    },
};

/// Something to press.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::battle) enum Slot {
    Command(usize),
    Art(usize),
    /// Turns to the arts that found no room.
    More,
    /// Anywhere else while the arts are open.
    Elsewhere,
}

/// Name and icon of every command.
pub(super) const MENU: [(&str, &str); COMMANDS] = [
    ("出剑", "attack"),
    ("御守", "guard"),
    ("仙术", "spell"),
    ("绝技", "special"),
    ("灵药", "item"),
    ("脱身", "flee"),
];
const GREAT_ART: usize = 3;
const ELIXIR: usize = 4;
const FLEE: usize = 5;

const DIGITS: [KeyCode; 8] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
];

/// Turns presses and number keys into what the rules listen to. With the mouse, pointing at something chooses it
/// and a click does it. A finger chooses with the first touch, which shows what would come of it, and does it with
/// the second.
pub(in crate::game::battle) fn point(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    interactive: Option<Res<InteractiveInputState>>,
    mut state: ResMut<BattleState>,
    mut intent: ResMut<Intent>,
    run: Res<RunState>,
    slots: Query<(&Slot, &Interaction), Changed<Interaction>>,
) {
    if state.phase != Phase::Menu {
        return;
    }
    let open = state.skill_menu;
    let arts = page(state.skill_cursor, run.skills.len());
    let next = if arts.end < run.skills.len() {
        arts.end
    } else {
        0
    };
    let mut choose = |i: usize| {
        let chosen = if open {
            &mut state.skill_cursor
        } else {
            &mut state.menu_index
        };
        std::mem::replace(chosen, i) == i
    };
    let digit = keys.and_then(|keys| DIGITS.iter().position(|key| keys.just_pressed(*key)));
    match digit {
        Some(digit) if !open && digit < COMMANDS => {
            choose(digit);
            intent.confirm = true;
            return;
        }
        Some(digit) if open && digit < arts.len() => {
            choose(arts.start + digit);
            intent.confirm = true;
            return;
        }
        Some(digit) if open && digit == MOST - 1 => {
            choose(next);
            return;
        }
        _ => {}
    }
    let hover = interactive.as_ref().is_none_or(|h| h.pointer_active());
    let finger = interactive.is_some_and(|hand| hand.finger);
    for (slot, interaction) in &slots {
        let pressed = *interaction == Interaction::Pressed;
        if *interaction == Interaction::None || !pressed && !hover {
            continue;
        }
        let i = match slot {
            Slot::Command(i) if !open => *i,
            Slot::Art(i) if open && arts.contains(i) => *i,
            Slot::More if open => {
                if pressed {
                    choose(next);
                }
                continue;
            }
            Slot::Elsewhere if open => {
                intent.cancel |= pressed;
                continue;
            }
            // it is drying away
            _ => continue,
        };
        let known = choose(i);
        // the arts only unroll
        if pressed && (known || !finger || !open && i == ARTS) {
            intent.confirm = true;
        }
    }
}

/// What lies along the lower edge.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tray {
    Commands,
    /// From this one on.
    Arts(usize),
}

/// What a painted piece of a slot is, which decides its colour.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Ground,
    /// Looks out from under the others.
    Backing,
    /// Fills as his momentum grows.
    Well,
    Icon,
    /// The picture of an art.
    Painting,
    /// The number key that does the same.
    Key,
}

#[derive(Clone, Copy, Debug, Default)]
struct Standing {
    chosen: bool,
    usable: bool,
    /// The great art, with nothing missing.
    ready: bool,
    /// He plays with the keyboard.
    typing: bool,
}

fn standing(slot: Slot, state: &BattleState, stats: &PlayerStats, run: &RunState) -> Standing {
    let can = |command| rules::refusal(command, state, stats, run).is_none();
    let usable = match slot {
        Slot::Command(ARTS) => !run.skills.is_empty(),
        Slot::Command(GREAT_ART) => can(Command::GreatArt),
        Slot::Command(ELIXIR) => can(Command::Elixir),
        Slot::Command(FLEE) => can(Command::Flee),
        Slot::Art(i) => run.skills.get(i).is_some_and(|id| can(Command::Art(*id))),
        _ => true,
    };
    Standing {
        chosen: match slot {
            Slot::Command(i) => !state.skill_menu && state.menu_index == i,
            Slot::Art(i) => state.skill_menu && state.skill_cursor == i,
            Slot::More | Slot::Elsewhere => false,
        },
        usable,
        ready: usable && slot == Slot::Command(GREAT_ART),
        typing: false,
    }
}

impl Part {
    fn colour(self, slot: Slot, now: Standing) -> Color {
        match self {
            Self::Ground | Self::Backing | Self::Well if now.chosen => VERMILION,
            Self::Ground => INK.with_alpha(0.86),
            Self::Backing => INK,
            Self::Well if now.ready => GOLD,
            Self::Well => GOLD.mix(&INK, 0.5),
            Self::Icon => match slot {
                Slot::Command(GREAT_ART) if now.ready && now.chosen => GOLD_BRIGHT,
                Slot::Command(GREAT_ART) if now.ready => INK,
                Slot::Command(GREAT_ART) => PAPER.with_alpha(0.62),
                _ if !now.usable => PAPER.with_alpha(0.38),
                Slot::Command(ELIXIR) => JADE,
                _ => PAPER,
            },
            Self::Painting => match (now.usable, now.chosen) {
                (false, _) => Color::srgb(0.36, 0.38, 0.40),
                (true, true) => Color::WHITE,
                (true, false) => Color::srgb(0.80, 0.80, 0.80),
            },
            Self::Key if now.typing => PAPER_DIM,
            Self::Key => Color::NONE,
        }
    }
}

/// Lays out the commands or the arts when it is the hero's turn, and lets them dry when he acts.
#[allow(clippy::too_many_arguments)]
pub(super) fn set_out(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    run: Res<RunState>,
    trays: Query<(Entity, &Tray), Without<Drying>>,
) {
    let open = page(state.skill_cursor, run.skills.len());
    let wanted = (state.phase == Phase::Menu).then_some(if state.skill_menu {
        Tray::Arts(open.start)
    } else {
        Tray::Commands
    });
    let there = trays.iter().next().map(|(_, tray)| *tray);
    let turned = canvas.is_changed() && there.is_some();
    if there == wanted && !turned {
        return;
    }
    for (tray, _) in &trays {
        if turned {
            commands.entity(tray).despawn();
        } else {
            commands.entity(tray).insert(Drying::within(0.2));
        }
    }
    let Some(tray) = wanted else { return };
    let root = commands
        .spawn((
            tray,
            DespawnOnExit(AppState::Battle),
            around(0.0),
            GlobalZIndex(5),
        ))
        .id();
    commands.entity(root).with_children(|parent| match tray {
        Tray::Commands => {
            let places = layout(&canvas).commands;
            for (i, place) in places.into_iter().enumerate() {
                command(parent, &mut kit, i, place, &state, &stats, &run);
            }
        }
        Tray::Arts(first) => {
            let layout = art_layout(&canvas, run.skills.len());
            parent.spawn((Slot::Elsewhere, Interaction::default(), around(0.0)));
            way_back(parent, &mut kit, layout.back);
            for (nth, (i, place)) in open.clone().zip(&layout.arts).enumerate() {
                let id = run.skills[i];
                let cost = skill_cost(id, &run);
                let art = Art {
                    id,
                    cost,
                    affordable: stats.mp >= cost,
                    weak: state.enemy.weak.contains(&skill(id).element),
                };
                slip(parent, &mut kit, Slot::Art(i), nth, *place, art);
            }
            if open.len() < run.skills.len() {
                let each = MOST - 1;
                let pages = (first / each + 1, run.skills.len().div_ceil(each));
                turn(parent, &mut kit, layout.arts[each], pages);
            }
        }
    });
}

fn command(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    i: usize,
    place: Rect,
    state: &BattleState,
    stats: &PlayerStats,
    run: &RunState,
) {
    let own = Slot::Command(i);
    let now = standing(own, state, stats, run);
    let wait = 0.05 * i as f32;
    parent
        .spawn((
            Button,
            own,
            Bearing::from(0.8, -10.0).breathing(if now.ready { 0.03 } else { 0.0 }),
            UiTransform::default(),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..at(place)
            },
        ))
        .with_children(|slot| {
            let colour = |part: Part| part.colour(own, now);
            let lay = |part: Part, more: f32| {
                (
                    part,
                    Tone(colour(part)),
                    Drawn::after(wait, 0.2),
                    around(more),
                )
            };
            if i == GREAT_ART {
                let paint = kit.paint(Brush::Blot, colour(Part::Backing));
                slot.spawn((paint, lay(Part::Backing, 4.0)));
                let level = state.momentum as f32 / run.hex_burst_cost().max(1) as f32;
                let paint = kit.well(colour(Part::Well), level.min(1.0));
                slot.spawn((paint, lay(Part::Well, 0.0)));
            } else {
                // no two patches of ink are alike
                let facing = if i.is_multiple_of(2) {
                    Facing::Right
                } else {
                    Facing::Left
                };
                let paint = kit.paint_facing(facing, Brush::Blot, colour(Part::Ground));
                slot.spawn((paint, lay(Part::Ground, 0.0)));
            }
            let ink = colour(Part::Icon);
            slot.spawn((
                Part::Icon,
                kit.icon(MENU[i].1, place.width() * 0.55, hollow(ink)),
                Tone(ink),
                After(wait + 0.06),
            ));
            slot.spawn((key(), kit.words((i + 1).to_string(), 17.0, Color::NONE)));
            if i == ELIXIR {
                let left = stats.potions;
                let colour = if left > 0 { TEXT } else { CORAL };
                slot.spawn((
                    kit.title(left.to_string(), 24.0, hollow(colour)),
                    Tone(colour),
                    After(wait + 0.06),
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(6.0),
                        bottom: Val::Px(1.0),
                        ..default()
                    },
                ));
            }
        });
}

fn way_back(parent: &mut ChildSpawnerCommands, kit: &mut Kit, place: Rect) {
    let ground = VERMILION;
    let paint = kit.paint(Brush::Blot, ground);
    parent
        .spawn((
            Button,
            Slot::Elsewhere,
            Tooltip("收起（Esc）".into()),
            paint,
            Drawn::after(0.0, 0.2),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..at(place)
            },
        ))
        .with_child(kit.icon(MENU[ARTS].1, place.width() * 0.56, PAPER));
}

struct Art {
    id: SkillId,
    cost: i32,
    affordable: bool,
    /// The foe cannot bear its element.
    weak: bool,
}

/// The slip that turns the page: which one lies open, and how many there are.
fn turn(parent: &mut ChildSpawnerCommands, kit: &mut Kit, place: Rect, pages: (usize, usize)) {
    let wait = 0.04 * MOST as f32;
    let ground = kit.paint(Brush::Blot, INK.with_alpha(0.86));
    let written = After(wait + 0.12);
    parent
        .spawn((
            Button,
            Slot::More,
            Tooltip(format!("余下的仙术（{MOST}）").into()),
            Bearing::from(0.92, -46.0),
            UiTransform::default(),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..at(place)
            },
        ))
        .with_children(|slip| {
            slip.spawn((ground, Drawn::after(wait, 0.2), around(0.0)));
            let name = kit.title("翻页", place.height() * 0.29, hollow(PAPER));
            slip.spawn((name, Tone(PAPER), written, TextLayout::no_wrap()));
            let (now, all) = pages;
            let number = kit.words(format!("{now}/{all}"), 18.0, hollow(PAPER_DIM));
            slip.spawn((number, Tone(PAPER_DIM), written));
            slip.spawn((key(), kit.words(MOST.to_string(), 17.0, Color::NONE)));
        });
}

/// An art as a painted slip with its element and what it costs, the `nth` that lies open.
fn slip(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    slot: Slot,
    nth: usize,
    place: Rect,
    art: Art,
) {
    let wait = 0.04 * nth as f32;
    let picture = kit.assets.load::<Image>(pieces::skill_picture(art.id));
    let picture = kit.picture(Brush::Blot, picture);
    let backing = kit.paint(Brush::Blot, INK);
    let element = skill(art.id).element;
    let small = place.height() < 90.0;
    let (sign, digits) = if small { (23.0, 18.0) } else { (28.0, 21.0) };
    parent
        .spawn((
            Button,
            slot,
            Bearing::from(0.92, -46.0),
            UiTransform::default(),
            at(place),
        ))
        .with_children(|slip| {
            slip.spawn((
                Part::Backing,
                backing,
                Tone(INK),
                Drawn::after(wait, 0.2),
                around(5.0),
            ));
            slip.spawn((
                Part::Painting,
                picture,
                Tone(Color::WHITE),
                Drawn::after(wait + 0.04, 0.24),
                around(0.0),
            ));
            let written = After(wait + 0.16);
            let ground = kit.paint(Brush::Dab, INK.with_alpha(0.86));
            slip.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-3.0),
                    top: Val::Px(-4.0),
                    padding: UiRect::axes(Val::Px(5.0), Val::Px(3.0)),
                    ..default()
                },
                ground,
                Drawn::after(wait + 0.1, 0.15),
            ))
            .with_children(|corner| {
                let colour = element.color().mix(&PAPER, 0.25);
                let icon = kit.icon(nature(element).0, sign, hollow(colour));
                corner.spawn((icon, Tone(colour), written));
            });
            if art.weak {
                slip.spawn((
                    Late(wait + 0.2),
                    Visibility::Hidden,
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(-5.0),
                        top: Val::Px(-5.0),
                        ..default()
                    },
                ))
                .with_children(|corner| stamp(corner, kit, "克", sign + 3.0));
            }
            slip.spawn((key(), kit.words((nth + 1).to_string(), 17.0, Color::NONE)));
            let ground = kit.paint(Brush::Dab, INK.with_alpha(0.86));
            slip.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(-2.0),
                    bottom: Val::Px(-4.0),
                    padding: UiRect::new(Val::Px(9.0), Val::Px(12.0), Val::Px(1.0), Val::Px(2.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(3.0),
                    ..default()
                },
                ground,
                Drawn::after(wait + 0.1, 0.15),
            ))
            .with_children(|cost| {
                let colour = if art.affordable { SPIRIT } else { CORAL };
                let drop = kit.icon("spirit", digits - 1.0, hollow(colour));
                cost.spawn((drop, Tone(colour), written));
                let colour = if art.affordable { TEXT } else { CORAL };
                let number = kit.words(art.cost.to_string(), digits, hollow(colour));
                cost.spawn((number, Tone(colour), written));
            });
        });
}

/// A small red seal with one letter.
fn stamp(parent: &mut ChildSpawnerCommands, kit: &Kit, letter: &str, side: f32) {
    parent
        .spawn((
            ImageNode::new(kit.assets.load("ui/paper/seal.webp")),
            UiTransform::from_rotation(Rot2::degrees(-5.0)),
            Node {
                width: Val::Px(side),
                height: Val::Px(side),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
        ))
        .with_child((kit.title(letter, side * 0.68, PAPER), TextLayout::no_wrap()));
}

/// The number key of a slot. It shows once a key has been pressed.
fn key() -> impl Bundle {
    (
        Part::Key,
        Tone(Color::NONE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(8.0),
            bottom: Val::Px(3.0),
            ..default()
        },
    )
}

/// Brings the chosen command or art forward, and leaves in the shade what cannot be done.
pub(super) fn mark(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut typing: Local<bool>,
    canvas: Res<Canvas>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    run: Res<RunState>,
    // what dries away can no longer be pressed, and keeps its colours
    mut slots: Query<(&Slot, &mut Bearing, &Children), With<Interaction>>,
    mut parts: Query<(&Part, &mut Tone)>,
) {
    *typing |= keys.is_some_and(|keys| keys.get_just_pressed().next().is_some());
    for (slot, mut bearing, inside) in &mut slots {
        let now = Standing {
            typing: *typing,
            ..standing(*slot, &state, &stats, &run)
        };
        let scale = if now.chosen { 1.12 } else { 1.0 };
        let lift = match slot {
            Slot::Art(_) if now.chosen && canvas.short() => 6.0,
            Slot::Art(_) if now.chosen => 10.0,
            _ => 0.0,
        };
        if (bearing.scale, bearing.lift) != (scale, lift) {
            (bearing.scale, bearing.lift) = (scale, lift);
        }
        for piece in inside.iter() {
            if let Ok((part, mut tone)) = parts.get_mut(piece) {
                tone.set_if_neq(Tone(part.colour(*slot, now)));
            }
        }
    }
}

/// The strip that says what would come of the chosen command.
#[derive(Component, Clone, PartialEq)]
pub(super) struct Strip {
    /// Whether the arts are open.
    arts: bool,
    says: Foresight,
}

/// One thing that would come of a command.
#[derive(Clone, Debug, PartialEq)]
enum Fact {
    /// An icon, what is written beside it, and what the two mean.
    Count {
        icon: &'static str,
        colour: Color,
        amount: String,
        ink: Color,
        about: String,
    },
    /// Marks that the foe's stance would take.
    Marks(u8),
    /// What it takes of his spirit, and whether he has that much.
    Price {
        cost: i32,
        enough: bool,
    },
    /// A seal with one letter, for something that matters more than a number.
    Seal(&'static str, &'static str),
    Words(&'static str),
}

fn count(icon: &'static str, colour: Color, amount: String, about: impl Into<String>) -> Fact {
    Fact::Count {
        icon,
        colour,
        amount,
        ink: TEXT,
        about: about.into(),
    }
}

impl Fact {
    fn written_in(mut self, colour: Color) -> Self {
        if let Self::Count { ink, .. } = &mut self {
            *ink = colour;
        }
        self
    }
}

/// What the strip says about a command, the most important first.
fn facts(command: Command, ahead: &Foresight, state: &BattleState) -> Vec<Fact> {
    let Forecast {
        blow,
        pressure,
        breaks,
        weak,
        stronger,
        resisted,
        parried,
        fells,
        healed,
        restored,
        cost,
        shield,
        recoil,
        affliction,
        odds,
        clears,
        answer,
        ..
    } = ahead.forecast;
    let mut all = Vec::new();
    match ahead.refusal {
        Some(Refusal::NoWayOut) => return vec![Fact::Words("它堵死了退路")],
        Some(Refusal::NoElixir) => return vec![Fact::Words("药已经喝完了")],
        Some(Refusal::Whole) => return vec![Fact::Words("气血还满着，先留着吧")],
        Some(Refusal::Momentum) => all.push(Fact::Words("气势还没攒满")),
        Some(Refusal::Spirit) | None => {}
    }
    let (icon, colour) = match command {
        Command::Art(id) => {
            let element = skill(id).element;
            (nature(element).0, element.color().mix(&PAPER, 0.25))
        }
        Command::GreatArt => ("special", GOLD),
        _ => ("attack", PAPER),
    };
    if blow.1 > 0 {
        let ink = if weak || stronger { GOLD_BRIGHT } else { TEXT };
        let amount = range(blow.0, blow.1);
        all.push(count(icon, colour, amount, "这一下能伤它多少").written_in(ink));
    }
    if fells {
        all.push(Fact::Seal("诛", "这一下它必倒"));
    } else if breaks {
        all.push(Fact::Seal(
            "破",
            "这一下打散它的架势：它动不了，下一击还多伤一半",
        ));
    }
    if weak {
        all.push(Fact::Seal("克", "正中它的弱处：多伤四分之一"));
    }
    if stronger {
        all.push(Fact::Seal("势", "趁势出手：多伤一半"));
    }
    if resisted {
        all.push(count("defence", MUTED, String::new(), "剑招只伤得了它一半"));
    }
    if parried {
        let about = "它正等着你的剑：这一剑伤不到它，还会还到你身上";
        all.push(count("parry", CORAL, String::new(), about));
    }
    if pressure > 0 && !fells && !breaks {
        all.push(Fact::Marks(pressure));
    }
    if clears > 0 && !fells {
        let about = if clears == state.miasma {
            "瘴气会散得干干净净"
        } else {
            "能吹薄一层瘴气"
        };
        all.push(count("miasma", HAZE, format!("−{clears}"), about));
    }
    if cost > 0 {
        let enough = ahead.refusal != Some(Refusal::Spirit);
        all.push(Fact::Price { cost, enough });
    }
    if command == Command::Guard {
        let crushing = state.intent == EnemyIntent::Crush;
        if crushing && matches!(answer, Answer::Blow(..)) {
            all.push(Fact::Words("这一下守不住"));
        } else if let (Answer::Blow(..), Answer::Blow(least, most)) = (ahead.reply.answer, answer) {
            let about = "守住之后还会伤到你多少";
            all.push(count("guard", SPIRIT, range(least, most), about));
        }
        if state.intent.heavy() && answer != Answer::Prevented {
            let about = "守住这一下，就能借力反击";
            all.push(count("counter", GOLD, String::new(), about));
        }
    }
    if healed.1 > 0 {
        let amount = format!("+{}", range(healed.0, healed.1));
        all.push(count("health", HEALTH, amount, "补回的气血"));
    }
    if restored > 0 {
        all.push(count(
            "spirit",
            SPIRIT,
            format!("+{restored}"),
            "回复的灵力",
        ));
    }
    if shield > 0 {
        let about = "灵光护身：先替你挨打";
        all.push(count("guard", SPIRIT, format!("+{shield}"), about));
    }
    if recoil.1 > 0 {
        let amount = format!("−{}", range(recoil.0, recoil.1));
        all.push(count("health", CORAL, amount, "反震回来，自己也要受伤"));
    }
    if let Some(status) = affliction.filter(|_| !fells) {
        all.push(gnaws(status, odds));
    } else if command == Command::Flee {
        // without a throw it is certain
        let odds = odds.unwrap_or(1.0);
        all.push(count("flee", PAPER, percent(odds), "脱身的把握"));
    }
    all
}

fn percent(odds: f32) -> String {
    format!("{:.0}%", odds * 100.0)
}

/// `odds` are missing where the foe is on its guard against being held a second time.
fn gnaws(status: SkillStatus, odds: Option<f32>) -> Fact {
    let chance = percent(odds.unwrap_or(0.0));
    match status {
        SkillStatus::Poison { damage, turns } => count(
            "poison",
            Color::srgb(0.72, 0.88, 0.34),
            format!("{damage}×{turns}"),
            format!("中毒：每回合 {damage} 点，共 {turns} 回合，可以叠三层"),
        ),
        SkillStatus::Burn { damage, turns } => count(
            "burn",
            Color::srgb(1.0, 0.58, 0.24),
            format!("{damage}×{turns}"),
            format!("灼烧：每回合 {damage} 点，共 {turns} 回合"),
        ),
        SkillStatus::Freeze { .. } => count(
            "freeze",
            Color::srgb(0.55, 0.88, 1.0),
            chance,
            "有这么大把握冻住它一回合",
        ),
        SkillStatus::Stun { .. } => count(
            "stun",
            Color::srgb(0.72, 0.66, 1.0),
            chance,
            "有这么大把握震住它一回合",
        ),
    }
}

/// What an art does, in one breath.
fn line(id: SkillId) -> &'static str {
    match id {
        SkillId::SwordGleam => "一道剑光，去得快，收得也快。",
        SkillId::CinderMeteor => "天火砸落，余烬还要烧上几回合。",
        SkillId::FrostLance => "霜枪破甲，或许还能把它冻住。",
        SkillId::StormChain => "雷链接连抽落，震散它的架势。",
        SkillId::WindSpiral => "借一阵风，把气血养回来。",
        SkillId::EarthRift => "地脉裂开，震散架势，削去护甲。",
        SkillId::TidalDragon => "它只剩一口气时，这一击翻倍。",
        SkillId::ThornCage => "藤刺缠身，削去护甲，又种下毒。",
        SkillId::MoonHalo => "月轮护身，先替你挨这一下。",
        SkillId::SoulLantern => "灯火噬魂，伤它两分，还你一分。",
        SkillId::KarmaLotus => "业火不急，慢慢烧它。",
        SkillId::GlacierCrown => "冰棘拔地而起，偶尔能冻住它。",
        SkillId::ThunderPrison => "天雷作牢，多半能震得它动弹不得。",
        SkillId::BladeStorm => "风里藏刀，接连割过去。",
        SkillId::MountainAegis => "唤一座小山，挡在身前。",
        SkillId::WhaleBreath => "潮水卷走它的精气，一半归你。",
        SkillId::WorldTreeBloom => "扶桑开花，落你一身生机。",
        SkillId::Starfall => "满天星子砸下来，谁也躲不开。",
        SkillId::Eclipse => "月蚀入骨，剧毒久久不散。",
        SkillId::SwordArray => "万剑齐落。它将倒时，威力加倍。",
    }
}

/// Writes the strip, and anew whenever something else is chosen.
#[allow(clippy::too_many_arguments)]
pub(super) fn foretell(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    run: Res<RunState>,
    ahead: Res<Foresight>,
    mut strips: Query<(Entity, &mut Strip), Without<Drying>>,
) {
    if state.phase != Phase::Menu {
        for (strip, _) in &strips {
            commands.entity(strip).insert(Drying::within(0.2));
        }
        return;
    }
    let place = if state.skill_menu {
        art_layout(&canvas, run.skills.len()).outlook
    } else {
        layout(&canvas).outlook
    };
    let says = Strip {
        arts: state.skill_menu,
        says: *ahead,
    };
    let mut there = None;
    for (entity, mut strip) in &mut strips {
        if strip.arts != says.arts || canvas.is_changed() {
            commands.entity(entity).despawn();
        } else if *strip == says {
            return;
        } else {
            *strip = says.clone();
            commands.entity(entity).despawn_related::<Children>();
            there = Some(entity);
        }
    }
    let new = there.is_none();
    // what a small phone has no room for runs on over the slips, not over the way back
    let (justify, align) = if place.width() < 320.0 {
        (JustifyContent::FlexStart, AlignItems::FlexStart)
    } else {
        (JustifyContent::Center, AlignItems::Center)
    };
    let entity = there.unwrap_or_else(|| {
        commands
            .spawn((
                says,
                UiTransform::default(),
                DespawnOnExit(AppState::Battle),
                GlobalZIndex(6),
                Node {
                    justify_content: justify,
                    ..at(place)
                },
            ))
            .id()
    });
    let ground = kit.paint(Brush::Stroke, INK.with_alpha(0.86));
    commands.entity(entity).with_children(|strip| {
        strip
            .spawn(Node {
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|words| {
                // the ground is as long as the words, and runs dry beyond them
                let mut patch = words.spawn((
                    ground,
                    Node {
                        left: Val::Px(-32.0),
                        right: Val::Px(-52.0),
                        ..around(0.0)
                    },
                ));
                if new {
                    patch.insert(Drawn::after(0.05, 0.2));
                }
                let mut said = words.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: align,
                    ..default()
                });
                if new {
                    said.insert((Late(0.14), Visibility::Hidden));
                }
                said.with_children(|said| match ahead.chosen {
                    Some(Command::Art(id)) => {
                        let facts = facts(Command::Art(id), &ahead, &state);
                        let name = rules::short_name(id);
                        write(said, &mut kit, place.size(), name, facts, Some(line(id)));
                    }
                    Some(command) => {
                        let facts = facts(command, &ahead, &state);
                        let name = MENU[state.menu_index].0;
                        write(said, &mut kit, place.size(), name, facts, None);
                    }
                    None => repertoire(said, &kit, place.size(), &state, &stats, &run),
                });
            });
    });
}

/// How large the strip is written.
struct Hand {
    name: f32,
    about: f32,
    icon: f32,
    digits: f32,
    seal: f32,
    mark: f32,
    /// Between two facts.
    gap: f32,
}

impl Hand {
    const LARGE: Self = Self {
        name: 32.0,
        about: 17.0,
        icon: 29.0,
        digits: 28.0,
        seal: 32.0,
        mark: 14.0,
        gap: 14.0,
    };
    /// For the strips of a phone.
    const SMALL: Self = Self {
        name: 28.0,
        about: 16.0,
        icon: 27.0,
        digits: 26.0,
        seal: 29.0,
        mark: 13.0,
        gap: 11.0,
    };

    fn for_room(room: Vec2) -> &'static Self {
        if room.x < 420.0 {
            &Self::SMALL
        } else {
            &Self::LARGE
        }
    }
}

fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: Val::Px(gap),
        ..default()
    }
}

/// The name and what would come of it, with a word about an art below. A phone is too narrow for that: there
/// the facts have a line of their own, without the price that stands on the slip.
fn write(
    strip: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    room: Vec2,
    name: &str,
    mut facts: Vec<Fact>,
    about: Option<&'static str>,
) {
    let hand = Hand::for_room(room);
    let title = (kit.title(name, hand.name, TEXT), TextLayout::no_wrap());
    let words = |about: &'static str| {
        let words = kit.words(about, hand.about, PAPER_DIM);
        (words, TextLayout::no_wrap())
    };
    let Some(about) = about else {
        strip.spawn(row(18.0)).with_children(|line| {
            line.spawn(title);
            tell(line, kit, facts, hand);
        });
        return;
    };
    if room.x < 420.0 {
        let about = (room.x > 320.0).then(|| words(about));
        strip.spawn(row(12.0)).with_children(|line| {
            line.spawn(title);
            if let Some(about) = about {
                line.spawn(about);
            }
        });
        facts.retain(|fact| !matches!(fact, Fact::Price { enough: true, .. }));
        tell(strip, kit, facts, hand);
    } else {
        let about = words(about);
        strip.spawn(row(18.0)).with_children(|line| {
            line.spawn(title);
            tell(line, kit, facts, hand);
        });
        strip.spawn(about);
    }
}

fn tell(line: &mut ChildSpawnerCommands, kit: &mut Kit, facts: Vec<Fact>, hand: &Hand) {
    line.spawn(row(hand.gap)).with_children(|row| {
        for fact in facts {
            put(row, kit, fact, hand);
        }
    });
}

fn put(row: &mut ChildSpawnerCommands, kit: &mut Kit, fact: Fact, hand: &Hand) {
    let ask = |about: String| {
        (
            Interaction::default(),
            Tooltip(about.into()),
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                flex_shrink: 0.0,
                ..default()
            },
        )
    };
    match fact {
        Fact::Count {
            icon,
            colour,
            amount,
            ink,
            about,
        } => {
            row.spawn(ask(about)).with_children(|count| {
                count.spawn(kit.icon(icon, hand.icon, colour));
                if !amount.is_empty() {
                    count.spawn((kit.title(amount, hand.digits, ink), TextLayout::no_wrap()));
                }
            });
        }
        Fact::Price { cost, enough } => {
            let (colour, ink, about) = if enough {
                (SPIRIT, TEXT, "要耗去的灵力")
            } else {
                (CORAL, CORAL, "灵力不够")
            };
            let price = count("spirit", colour, format!("−{cost}"), about);
            put(row, kit, price.written_in(ink), hand);
        }
        Fact::Marks(marks) => {
            row.spawn(ask("架势要添的格数，填满便散".into()))
                .with_children(|all| {
                    all.spawn(Node::default()).with_children(|strokes| {
                        for _ in 0..marks {
                            tally(strokes, kit, hand.mark, GOLD, ());
                        }
                    });
                });
        }
        Fact::Seal(letter, about) => {
            row.spawn(ask(about.into()))
                .with_children(|seal| stamp(seal, kit, letter, hand.seal));
        }
        Fact::Words(words) => {
            row.spawn((kit.words(words, 19.0, CORAL), TextLayout::no_wrap()));
        }
    }
}

/// The seal beside an element that the foe cannot bear.
const WEAK_SEAL: f32 = 26.0;

/// The size of the signs of so many elements and the space between them: smaller where all ten would run out of
/// the room beside the name and the seals of two weaknesses.
fn signs(elements: usize, hand: &Hand, room: Vec2) -> (f32, f32) {
    const MARGIN: f32 = 16.0;
    let others = 2.0 * (hand.name + WEAK_SEAL + MARGIN);
    let each = ((room.x - others) / elements.max(1) as f32).min(hand.icon + hand.gap);
    let icon = hand.icon.min(each * 0.8);
    (icon, each - icon)
}

/// The elements he commands, while the arts are still rolled up: dim where his spirit reaches for none of its
/// arts, with a seal where the foe cannot bear it.
fn repertoire(
    strip: &mut ChildSpawnerCommands,
    kit: &Kit,
    room: Vec2,
    state: &BattleState,
    stats: &PlayerStats,
    run: &RunState,
) {
    let mut elements: Vec<Element> = run.skills.iter().map(|id| skill(*id).element).collect();
    let mut seen = Vec::new();
    elements.retain(|element| {
        !seen.contains(element) && {
            seen.push(*element);
            true
        }
    });
    let hand = Hand::for_room(room);
    let (icon, gap) = signs(elements.len(), hand, room);
    strip.spawn(row(gap)).with_children(|row| {
        row.spawn((
            kit.title(MENU[ARTS].0, hand.name, TEXT),
            TextLayout::no_wrap(),
        ));
        if elements.is_empty() {
            row.spawn(kit.words("你还没有学会仙术", 19.0, CORAL));
        }
        for element in elements {
            let arts = || {
                run.skills
                    .iter()
                    .filter(|id| skill(**id).element == element)
            };
            let affordable = arts().any(|id| stats.mp >= skill_cost(*id, run));
            let names: Vec<_> = arts().map(|id| rules::short_name(*id)).collect();
            let colour = element.color().mix(&PAPER, 0.25);
            row.spawn((
                Interaction::default(),
                Tooltip(names.join("、").into()),
                Node {
                    align_items: AlignItems::Center,
                    flex_shrink: 0.0,
                    ..default()
                },
            ))
            .with_children(|sign| {
                let alpha = if affordable { 1.0 } else { 0.32 };
                sign.spawn(kit.icon(nature(element).0, icon, colour.with_alpha(alpha)));
                if affordable && state.enemy.weak.contains(&element) {
                    stamp(sign, kit, "克", WEAK_SEAL);
                }
            });
        }
    });
}

/// Shakes the strip when he asks for something that he cannot do.
pub(super) fn refuse(
    time: Res<Time>,
    state: Res<BattleState>,
    mut refused: Local<u32>,
    mut left: Local<f32>,
    mut strips: Query<&mut UiTransform, With<Strip>>,
) {
    const SHAKE: f32 = 0.36;
    let asked = std::mem::replace(&mut *refused, state.refused) < state.refused;
    if asked {
        *left = SHAKE;
    } else if *left > 0.0 {
        *left = (*left - time.delta_secs()).max(0.0);
        for mut form in &mut strips {
            form.translation = Val2::px((*left * 46.0).sin() * 10.0 * *left / SHAKE, 0.0);
        }
    }
}

/// A scrap of paper with something a beginner should know, beside the command that it is about.
#[derive(Component, PartialEq)]
pub(super) struct Scrap(BattleLesson);

/// The command that a lesson is about, and its words.
fn lesson(lesson: BattleLesson) -> (usize, &'static str) {
    match lesson {
        BattleLesson::Charge => (0, "它在蓄力，这回合不会动手。\n放手进攻！"),
        BattleLesson::Heavy => (1, "重击要落下来了。\n先御守，挡住便能反击。"),
        BattleLesson::Counter => (0, "借到了它的力，\n下一剑多伤一半。"),
        BattleLesson::Break => (0, "它的架势散了，\n趁现在狠狠来一下。"),
        BattleLesson::Haze => (ARTS, "御守挡不住瘴气。\n用风用火，吹散它！"),
        BattleLesson::Crush => (0, "这一下御守挡不住，\n可它也护不住自己。先打！"),
        BattleLesson::Parry => (ARTS, "它架着剑等你先动手。\n别用剑，用仙术。"),
        BattleLesson::Soar => (ARTS, "它飞高了，剑够不着。\n仙术打得到。"),
    }
}

/// Puts the lesson of this turn beside its command, until the next press.
pub(super) fn teach(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    state: Res<BattleState>,
    scraps: Query<(Entity, &Scrap), Without<Drying>>,
) {
    let wanted = state
        .lesson
        .filter(|_| state.phase == Phase::Menu && !state.skill_menu);
    let mut there = false;
    for (entity, scrap) in &scraps {
        if Some(scrap.0) == wanted && !canvas.is_changed() {
            there = true;
        } else {
            commands.entity(entity).insert(Drying::within(0.15));
        }
    }
    let Some(about) = wanted.filter(|_| !there) else {
        return;
    };
    let (command, words) = lesson(about);
    let places = layout(&canvas);
    let sheet = ImageNode {
        image: kit.assets.load("ui/paper/sheet.webp"),
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(110.0),
            max_corner_scale: 0.20,
            ..default()
        }),
        visual_box: VisualBox::BorderBox,
        color: Color::WHITE.with_alpha(0.0),
        ..default()
    };
    let note = commands
        .spawn((
            Scrap(about),
            sheet,
            Tone(Color::WHITE),
            After(0.3),
            Bearing::from(0.9, 26.0),
            UiTransform::from_rotation(Rot2::degrees(-2.0)),
            DespawnOnExit(AppState::Battle),
            GlobalZIndex(6),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(Val::Px(20.0), Val::Px(12.0)),
                ..at(places.note)
            },
        ))
        .id();
    commands.entity(note).with_child((
        kit.words(words, 19.0, hollow(ON_PAPER)),
        Tone(ON_PAPER),
        After(0.35),
        TextLayout::justify(Justify::Center),
    ));
    let ring = kit.paint(Brush::Enso, GOLD);
    commands.spawn((
        Scrap(about),
        ring,
        Drawn::after(0.35, 0.4),
        DespawnOnExit(AppState::Battle),
        GlobalZIndex(6),
        at(places.commands[command].inflate(14.0)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        battle::{EncounterKind, tests::status_test_state},
        core::Rng,
        journey::BossKind,
        roguelike::skill::ALL_SKILLS,
    };

    fn app(skills: &[SkillId]) -> App {
        let mut state = status_test_state(EncounterKind::Random);
        state.phase = Phase::Menu;
        let mut run = RunState::new(&mut Rng::default());
        run.skills = skills.to_vec();
        let mut app = App::new();
        app.insert_resource(state)
            .insert_resource(run)
            .init_resource::<Intent>()
            .add_systems(Update, point);
        app
    }

    fn touch(app: &mut App, slot: Slot, with: Interaction) -> Intent {
        app.world_mut().resource_mut::<Intent>().clear();
        app.world_mut().spawn((slot, with));
        app.update();
        std::mem::take(&mut *app.world_mut().resource_mut::<Intent>())
    }

    fn state(app: &App) -> &BattleState {
        app.world().resource()
    }

    const ARTS_OF_FIRE: [SkillId; 3] = [
        SkillId::CinderMeteor,
        SkillId::KarmaLotus,
        SkillId::FrostLance,
    ];

    #[test]
    fn pointing_chooses_and_does_nothing_yet() {
        let mut app = app(&[]);
        let intent = touch(&mut app, Slot::Command(3), Interaction::Hovered);
        assert_eq!(state(&app).menu_index, 3);
        assert!(!intent.confirm);
    }

    fn with_a_finger(skills: &[SkillId]) -> App {
        let mut app = app(skills);
        app.insert_resource(InteractiveInputState::of_a_finger());
        app
    }

    #[test]
    fn a_click_does_what_it_is_on() {
        for i in 0..COMMANDS {
            let mut app = app(&[]);
            assert!(touch(&mut app, Slot::Command(i), Interaction::Pressed).confirm);
            assert_eq!(state(&app).menu_index, i);
        }
    }

    #[test]
    fn a_finger_chooses_first_and_acts_with_the_second_touch() {
        for i in (1..COMMANDS).filter(|i| *i != ARTS) {
            let mut app = with_a_finger(&[]);
            assert!(!touch(&mut app, Slot::Command(i), Interaction::Pressed).confirm);
            assert_eq!(state(&app).menu_index, i);
            assert!(touch(&mut app, Slot::Command(i), Interaction::Pressed).confirm);
        }
        let mut app = with_a_finger(&ARTS_OF_FIRE);
        assert!(touch(&mut app, Slot::Command(ARTS), Interaction::Pressed).confirm);
    }

    #[test]
    fn the_first_touch_shows_an_art_and_the_second_casts_it() {
        let mut app = with_a_finger(&ARTS_OF_FIRE);
        app.world_mut().resource_mut::<BattleState>().skill_menu = true;
        assert!(!touch(&mut app, Slot::Art(2), Interaction::Pressed).confirm);
        assert_eq!(state(&app).skill_cursor, 2);
        assert!(touch(&mut app, Slot::Art(2), Interaction::Pressed).confirm);
    }

    #[test]
    fn the_last_slip_turns_the_page_and_the_last_page_leads_to_the_first() {
        let mut app = app(&ALL_SKILLS[..9]);
        app.world_mut().resource_mut::<BattleState>().skill_menu = true;
        assert!(!touch(&mut app, Slot::Art(8), Interaction::Pressed).confirm);
        assert_eq!(state(&app).skill_cursor, 0, "it lies on the other page");
        for cursor in [7, 0] {
            assert!(!touch(&mut app, Slot::More, Interaction::Pressed).confirm);
            assert_eq!(state(&app).skill_cursor, cursor);
        }
    }

    #[test]
    fn a_touch_elsewhere_closes_the_arts() {
        let mut app = app(&ARTS_OF_FIRE);
        assert!(!touch(&mut app, Slot::Elsewhere, Interaction::Pressed).cancel);
        app.world_mut().resource_mut::<BattleState>().skill_menu = true;
        assert!(!touch(&mut app, Slot::Elsewhere, Interaction::Hovered).cancel);
        assert!(touch(&mut app, Slot::Elsewhere, Interaction::Pressed).cancel);
    }

    #[test]
    fn what_is_drying_away_cannot_be_pressed() {
        let mut app = app(&ARTS_OF_FIRE);
        app.world_mut().resource_mut::<BattleState>().skill_menu = true;
        assert!(!touch(&mut app, Slot::Command(1), Interaction::Pressed).confirm);
        assert!(!touch(&mut app, Slot::Art(7), Interaction::Pressed).confirm);
        assert_eq!((state(&app).menu_index, state(&app).skill_cursor), (0, 0));
    }

    #[test]
    fn nothing_is_queued_while_somebody_acts() {
        let mut app = app(&[]);
        app.world_mut().resource_mut::<BattleState>().phase = Phase::EnemyActing;
        assert!(!touch(&mut app, Slot::Command(1), Interaction::Pressed).confirm);
        assert_eq!(state(&app).menu_index, 0);
    }

    #[test]
    fn a_number_key_does_what_it_counts() {
        let mut app = app(&ARTS_OF_FIRE);
        app.init_resource::<ButtonInput<KeyCode>>();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Digit2);
        app.update();
        assert_eq!(state(&app).menu_index, 1);
        assert!(app.world().resource::<Intent>().confirm);
    }

    fn foresight(command: Command, state: &BattleState, stats: &PlayerStats) -> Foresight {
        let run = RunState::new(&mut Rng::default());
        Foresight {
            chosen: Some(command),
            refusal: rules::refusal(command, state, stats, &run),
            forecast: rules::foresee(command, state, stats, &run),
            reply: rules::reply(state, stats, &run),
        }
    }

    fn seals(facts: &[Fact]) -> Vec<&'static str> {
        facts
            .iter()
            .filter_map(|fact| match fact {
                Fact::Seal(letter, _) => Some(*letter),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_great_art_lights_up_when_nothing_is_missing() {
        let mut state = status_test_state(EncounterKind::Random);
        let (stats, run) = (PlayerStats::default(), RunState::new(&mut Rng::default()));
        let great = Slot::Command(GREAT_ART);
        let well =
            |state: &BattleState| Part::Well.colour(great, standing(great, state, &stats, &run));
        let dim = well(&state);
        state.momentum = run.hex_burst_cost();
        assert_ne!(well(&state), dim);
        assert!(standing(great, &state, &stats, &run).ready);
        state.menu_index = GREAT_ART;
        assert_eq!(well(&state), VERMILION);
    }

    #[test]
    fn the_strip_stamps_what_decides_the_fight() {
        let mut state = status_test_state(EncounterKind::Random);
        state.enemy.weak = [Element::Fire, Element::Water];
        state.tactics.pressure = state.tactics.limit - 2;
        let stats = PlayerStats::default();
        let art = Command::Art(SkillId::CinderMeteor);
        let told = facts(art, &foresight(art, &state, &stats), &state);
        assert_eq!(seals(&told), ["破", "克"]);
        state.enemy.hp = 5;
        let told = facts(art, &foresight(art, &state, &stats), &state);
        assert_eq!(seals(&told), ["诛", "克"]);
    }

    #[test]
    fn the_price_says_whether_he_can_pay_it() {
        let state = status_test_state(EncounterKind::Random);
        let art = Command::Art(SkillId::CinderMeteor);
        let price = |stats: &PlayerStats| {
            facts(art, &foresight(art, &state, stats), &state)
                .into_iter()
                .find_map(|fact| match fact {
                    Fact::Price { enough, .. } => Some(enough),
                    _ => None,
                })
        };
        let mut stats = PlayerStats::default();
        assert_eq!(price(&stats), Some(true));
        stats.mp = 0;
        assert_eq!(price(&stats), Some(false));
    }

    /// Roughly: a Chinese letter is as wide as it is high, a digit of the brush font less than half of it.
    fn wide(facts: &[Fact], hand: &Hand) -> f32 {
        let each = facts.iter().map(|fact| match fact {
            Fact::Count { amount, .. } if amount.is_empty() => hand.icon,
            Fact::Count { amount, .. } => {
                hand.icon + 5.0 + amount.chars().count() as f32 * hand.digits * 0.42
            }
            Fact::Marks(marks) => f32::from(*marks) * hand.mark,
            Fact::Price { .. } => hand.icon + 5.0 + 3.0 * hand.digits * 0.42,
            Fact::Seal(..) => hand.seal,
            Fact::Words(words) => words.chars().count() as f32 * 19.0,
        });
        each.sum::<f32>() + hand.gap * (facts.len() as f32 - 1.0)
    }

    #[test]
    fn all_ten_elements_find_room_with_both_weaknesses() {
        for (width, height) in [
            (480.0, 1040.0),
            (854.0, 480.0),
            (1040.0, 480.0),
            (1280.0, 720.0),
        ] {
            let room = layout(&Canvas(Vec2::new(width, height))).outlook.size();
            let hand = Hand::for_room(room);
            let (icon, gap) = signs(10, hand, room);
            let all = 2.0 * (hand.name + WEAK_SEAL) + 10.0 * (icon + gap);
            assert!(all < room.x - 30.0, "{width}: {all} of {}", room.x);
            assert!(icon > 15.0, "{width}: {icon} is too small to tell apart");
        }
    }

    #[test]
    fn a_phone_has_room_for_everything_an_art_does() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::MiasmaRoot));
        (state.miasma, state.enemy.hp, state.enemy.max_hp) = (3, 900, 900);
        state.tactics.exposed = true;
        let stats = PlayerStats::default();
        for canvas in [Vec2::new(480.0, 1040.0), Vec2::new(1040.0, 480.0)] {
            let room = art_layout(&Canvas(canvas), MOST).outlook.size();
            let hand = Hand::for_room(room);
            for id in ALL_SKILLS {
                let art = Command::Art(id);
                state.enemy.weak = [skill(id).element; 2];
                let mut told = facts(art, &foresight(art, &state, &stats), &state);
                told.retain(|fact| !matches!(fact, Fact::Price { .. }));
                let numbers = wide(&told, hand);
                assert!(numbers < room.x, "{id:?}: {numbers} of {}", room.x);
                let letters = |text: &str, size: f32| text.chars().count() as f32 * size;
                let first = letters(rules::short_name(id), hand.name)
                    + 12.0
                    + letters(line(id), hand.about);
                assert!(first < room.x, "{id:?}: {first} of {}", room.x);
            }
        }
    }

    #[test]
    fn a_boss_on_its_guard_is_not_to_be_frozen_again() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::MoonWraith));
        let stats = PlayerStats::default();
        let art = Command::Art(SkillId::FrostLance);
        let odds = |state: &BattleState| {
            facts(art, &foresight(art, state, &stats), state)
                .into_iter()
                .find_map(|fact| match fact {
                    Fact::Count {
                        icon: "freeze",
                        amount,
                        ..
                    } => Some(amount),
                    _ => None,
                })
                .unwrap()
        };
        assert_ne!(odds(&state), "0%");
        state.statuses.control_immunity = 1;
        assert_eq!(odds(&state), "0%");
    }

    #[test]
    fn a_guard_against_a_heavy_blow_promises_the_counter() {
        let mut state = status_test_state(EncounterKind::Random);
        let stats = PlayerStats::default();
        let counters = |state: &BattleState| {
            facts(
                Command::Guard,
                &foresight(Command::Guard, state, &stats),
                state,
            )
            .iter()
            .any(|fact| {
                matches!(
                    fact,
                    Fact::Count {
                        icon: "counter",
                        ..
                    }
                )
            })
        };
        assert!(!counters(&state));
        state.intent = EnemyIntent::Heavy;
        assert!(counters(&state));
    }
}
