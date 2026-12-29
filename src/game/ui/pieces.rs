//! Pieces that several screens share: tags with an icon, painted scrolls, strokes to press.

use std::borrow::Cow;

use bevy::{prelude::*, text::LineHeight};

use super::{
    CORAL, GOLD, INK, JADE, ON_PAPER, ON_PAPER_DIM, PAPER, TEXT, Tooltip, VERMILION,
    ink::{Brush, Drawn, Kit, Tone},
};
use crate::game::roguelike::{
    Grade, Relic,
    hex::HexMark,
    narrative::Gain,
    skill::{Element, SkillId},
};

/// What a piece lies on, which decides its colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground {
    Ink,
    Paper,
}

impl Ground {
    pub fn text(self) -> Color {
        match self {
            Self::Ink => TEXT,
            Self::Paper => ON_PAPER,
        }
    }

    pub fn quiet(self) -> Color {
        match self {
            Self::Ink => super::MUTED,
            Self::Paper => ON_PAPER_DIM,
        }
    }

    /// `colour` as it reads on this ground.
    pub fn tint(self, colour: Color) -> Color {
        match self {
            Self::Ink => colour,
            Self::Paper => colour.mix(&ON_PAPER, 0.42),
        }
    }
}

/// An icon with a word or number beside it. Whoever wonders what it means points at it.
pub fn tag(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    ground: Ground,
    icon: &str,
    colour: Color,
    amount: impl Into<String>,
    about: impl Into<Cow<'static, str>>,
) -> Entity {
    parent
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                flex_shrink: 0.0,
                ..default()
            },
            Interaction::default(),
            Tooltip(about.into()),
        ))
        .with_children(|tag| {
            tag.spawn(kit.icon(icon, 24.0, ground.tint(colour)));
            let amount: String = amount.into();
            if !amount.is_empty() {
                tag.spawn(kit.words(amount, 19.0, ground.text()));
            }
        })
        .id()
}

fn gain_colour(gain: Gain, ground: Ground) -> Color {
    if gain.is_loss() {
        return CORAL;
    }
    match gain {
        Gain::Hp(_) | Gain::HpPct(_) | Gain::MaxHp(_) => super::HEALTH,
        Gain::Mp(_) | Gain::MpPct(_) | Gain::MaxMp(_) => super::SPIRIT,
        Gain::Gold(_) | Gain::Relic(_) | Gain::AnyRelic | Gain::Skill(_) => GOLD,
        Gain::Bond(_) => Color::srgb(0.92, 0.62, 0.68),
        Gain::Resolve(_) | Gain::Potions(_) | Gain::Favour(_) => JADE,
        _ => ground.text(),
    }
}

pub fn gain_tag(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    ground: Ground,
    gain: Gain,
) -> Entity {
    tag(
        parent,
        kit,
        ground,
        gain.icon(),
        gain_colour(gain, ground),
        gain.amount(),
        gain.about(),
    )
}

/// `MoonHalo` is painted in `moon_halo.webp`.
fn file(thing: impl std::fmt::Debug) -> String {
    let mut name = String::new();
    for c in format!("{thing:?}").chars() {
        if c.is_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.extend(c.to_lowercase());
    }
    name
}

pub fn relic_picture(relic: Relic) -> String {
    format!("ui/cards/{}.webp", file(relic))
}

pub fn skill_picture(skill: SkillId) -> String {
    format!("ui/skills/{}.webp", file(skill))
}

pub fn hex_picture(mark: HexMark) -> String {
    format!("ui/hex/{}.webp", file(mark))
}

/// Icon and word of an element.
pub fn nature(element: Element) -> (&'static str, &'static str) {
    match element {
        Element::Sword => ("elem_sword", "剑"),
        Element::Fire => ("elem_fire", "火"),
        Element::Ice => ("elem_ice", "冰"),
        Element::Thunder => ("elem_thunder", "雷"),
        Element::Wind => ("elem_wind", "风"),
        Element::Earth => ("elem_earth", "土"),
        Element::Water => ("elem_water", "水"),
        Element::Wood => ("elem_wood", "木"),
        Element::Light => ("elem_light", "光"),
        Element::Dark => ("elem_dark", "暗"),
    }
}

/// A vermilion seal. Its letters stand in columns of two that are read from the right.
pub fn stamp(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    letters: &str,
    side: f32,
    marks: impl Bundle,
) -> Entity {
    let letters: Vec<char> = letters.chars().collect();
    // two letters stand one below the other on a slim seal
    let (size, wide) = match letters.len() {
        1 => (0.64, 1.0),
        2 => (0.37, 0.64),
        _ => (0.42, 1.0),
    };
    let (size, wide) = (side * size, side * wide);
    parent
        .spawn((
            ImageNode::new(kit.assets.load("ui/paper/seal.webp")),
            Node {
                width: Val::Px(wide),
                height: Val::Px(side),
                flex_direction: FlexDirection::RowReverse,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            marks,
        ))
        .with_children(|seal| {
            for column in letters.chunks(2) {
                let column: Vec<String> = column.iter().map(char::to_string).collect();
                seal.spawn((
                    kit.title(column.join("\n"), size, PAPER),
                    LineHeight::RelativeToFont(1.0),
                ));
            }
        })
        .id()
}

/// Seconds after which a seal that comes down has reached the paper.
pub const STAMPED: f32 = 0.10;

/// A seal that began to come down `secs` ago.
pub fn pressing(secs: f32) -> UiTransform {
    let down = EaseFunction::QuadraticIn.sample_clamped(secs / STAMPED);
    UiTransform {
        scale: Vec2::splat(if secs < 0.0 { 0.0 } else { 1.8 - 0.8 * down }),
        rotation: Rot2::degrees(-4.0),
        ..default()
    }
}

/// Counts the seconds since its seal began to come down.
#[derive(Component)]
pub struct Pressed(f32);

/// Lets a seal come down by itself.
pub fn pressed_after(wait: f32) -> impl Bundle {
    (Pressed(-wait), pressing(-wait))
}

pub fn press_seals(time: Res<Time>, mut seals: Query<(&mut Pressed, &mut UiTransform)>) {
    for (mut seal, mut form) in &mut seals {
        if seal.0 <= STAMPED {
            seal.0 += time.delta_secs().min(0.05);
            *form = pressing(seal.0);
        }
    }
}

/// How rare a thing is, as a small seal with one letter.
pub fn grade_seal(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    grade: Grade,
    side: f32,
    node: Node,
) {
    let about = match grade {
        Grade::Common => "凡品：随处可得，却也实用",
        Grade::Fine => "良品：走江湖的人多半认得",
        Grade::Superior => "上品：足以让人另眼相看",
        Grade::Epic => "极品：一生难得遇见几回",
        Grade::Celestial => "仙品：本不该落在人间",
    };
    parent
        .spawn((node, Interaction::default(), Tooltip(about.into())))
        .with_children(|place| {
            stamp(place, kit, &grade.name()[..3], side, ());
        });
}

/// A stroke of ink to press, with its words in it. `chosen` makes it vermilion.
pub fn stroke(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    node: Node,
    chosen: bool,
    marks: impl Bundle,
    inside: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit),
) -> Entity {
    let colour = stroke_colour(chosen);
    let paint = kit.paint(Brush::Stroke, colour);
    parent
        .spawn((Button, node, paint, Tone(colour), marks))
        .with_children(|row| inside(row, kit))
        .id()
}

pub fn stroke_colour(chosen: bool) -> Color {
    if chosen {
        VERMILION
    } else {
        INK.with_alpha(0.90)
    }
}

/// Width of a line to read.
pub fn width(text: &str, size: f32) -> f32 {
    let ems = text.chars().map(|c| if c.is_ascii() { 0.55 } else { 1.0 });
    ems.sum::<f32>() * size
}

/// The parts of a text between which one can pause. Closing marks stay with what they close.
fn phrases(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut from = 0;
    let mut paused = false;
    for (at, c) in text.char_indices() {
        let closing = "」』”）》—".contains(c);
        if paused && !closing {
            parts.push(&text[from..at]);
            from = at;
        }
        paused = "，；：。？！,;—".contains(c) || paused && closing;
    }
    parts.push(&text[from..]);
    parts
}

/// A text in as few rows as fit, broken where one pauses instead of wherever the paper ends. The rows
/// are about equally long.
pub fn phrased(text: &str, size: f32, room: f32) -> String {
    let phrases = phrases(text);
    let rows = |room: f32| {
        let mut rows = vec![String::new()];
        for phrase in &phrases {
            let row = rows.last_mut().expect("there is always a row");
            if row.is_empty() || width(row, size) + width(phrase, size) <= room {
                row.push_str(phrase);
            } else {
                rows.push(phrase.to_string());
            }
        }
        rows
    };
    let fits = |rows: &[String], room: f32| rows.iter().all(|row| width(row, size) <= room);
    let mut best = rows(room);
    let mut narrower = room - size;
    while best.len() > 1 {
        let tried = rows(narrower);
        if tried.len() > best.len() || !fits(&tried, narrower) {
            break;
        }
        best = tried;
        narrower -= size;
    }
    best.join("\n")
}

/// Rows that a text takes when it is `room` wide.
pub fn rows(text: &str, size: f32, room: f32) -> f32 {
    let text = phrased(text, size, room);
    text.lines()
        .map(|row| (width(row, size) / room).ceil())
        .sum()
}

/// A hanging scroll with a picture, a name in brush letters and tags below.
pub struct Scroll<'a> {
    pub picture: String,
    pub name: &'a str,
    /// A line below the name.
    pub about: String,
    pub tags: Vec<Gain>,
    pub size: Vec2,
}

/// `ui/paper/scroll.webp` and where the paper begins inside its silk.
const SCROLL: Vec2 = Vec2::new(494.0, 1024.0);
const SILK: Vec2 = Vec2::new(84.0, 163.0);

/// Widths of silk around the paper of a scroll drawn at this size.
fn silk(size: Vec2) -> Vec2 {
    SILK * (size / SCROLL).min_element().min(1.0)
}

pub fn scroll(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    card: Scroll,
    wait: f32,
    marks: impl Bundle,
    below: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit),
) -> Entity {
    let Vec2 { x: w, y: h } = card.size;
    let edge = silk(card.size) + Vec2::new(5.0, 7.0);
    let paper = card.size - edge * 2.0;
    let side = paper
        .x
        .min(paper.y * if card.about.is_empty() { 0.60 } else { 0.50 });
    let letters = card.name.chars().count() as f32;
    let picture = kit.picture(Brush::Blot, kit.assets.load(card.picture));
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(w),
                height: Val::Px(h),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(edge.x), Val::Px(edge.y)),
                row_gap: Val::Px(h * 0.008),
                flex_shrink: 0.0,
                ..default()
            },
            ImageNode {
                image: kit.assets.load("ui/paper/scroll.webp"),
                image_mode: NodeImageMode::Sliced(TextureSlicer {
                    border: BorderRect::axes(SILK.x, SILK.y),
                    ..default()
                }),
                visual_box: VisualBox::BorderBox,
                ..default()
            },
            marks,
        ))
        .with_children(|sheet| {
            sheet.spawn((
                Node {
                    width: Val::Px(side),
                    height: Val::Px(side),
                    flex_shrink: 0.0,
                    ..default()
                },
                picture,
                Drawn::after(wait, 0.45),
            ));
            sheet.spawn((
                kit.title(card.name, (paper.x / letters).min(h * 0.082), ON_PAPER),
                TextLayout::no_wrap(),
            ));
            if !card.about.is_empty() {
                sheet.spawn((
                    kit.words(card.about, 17.0, ON_PAPER),
                    TextLayout::justify(Justify::Center),
                ));
            }
            sheet
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(12.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|tags| {
                    for gain in card.tags {
                        gain_tag(tags, kit, Ground::Paper, gain);
                    }
                });
            below(sheet, kit);
        })
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_text_stays_on_one_row() {
        assert_eq!(phrased("攻击减 2 点", 18.0, 200.0), "攻击减 2 点");
    }

    #[test]
    fn a_long_text_breaks_where_one_pauses_and_leaves_no_lonely_letter() {
        let text = "此后江湖传闻：有位无名剑客，斩妖不留名，过村不饮酒，只在每年雾起之夜，回余杭替婶婶守一晚渡口。";
        for room in [260.0, 340.0, 430.0, 540.0, 700.0] {
            let broken = phrased(text, 20.0, room);
            assert_eq!(broken.replace('\n', ""), text);
            for row in broken.lines() {
                assert!(width(row, 20.0) <= room, "{row} is wider than {room}");
                assert!(row.chars().count() > 5, "{broken}");
                assert!("，：。".contains(row.chars().last().unwrap()), "{broken}");
            }
        }
    }

    #[test]
    fn closing_marks_stay_with_what_they_close() {
        let text = "「回来啦？」「回来了。这次，带你看真正的月亮。」";
        for room in [130.0, 200.0, 300.0] {
            for row in phrased(text, 20.0, room).lines() {
                assert!(!row.starts_with(['」', '，', '。']), "{row}");
            }
        }
        assert_eq!(phrases("也没有收起剑——道心"), ["也没有收起剑——", "道心"]);
    }

    #[test]
    fn a_text_without_a_pause_is_left_to_the_paper() {
        assert_eq!(
            phrased("得到法宝的机会减半", 20.0, 100.0),
            "得到法宝的机会减半"
        );
        assert_eq!(rows("得到法宝的机会减半", 20.0, 100.0), 2.0);
    }
}
