//! Pieces that several screens share: tags with an icon, painted scrolls, strokes to press.

use std::borrow::Cow;

use bevy::{prelude::*, text::LineHeight};

use super::{
    CORAL, GOLD, INK, JADE, ON_PAPER, ON_PAPER_DIM, PAPER, TEXT, Tooltip, VERMILION,
    ink::{Brush, Drawn, Kit, Tone},
    unroll,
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
            // the lighter a colour, the more ink it needs to be seen on paper
            Self::Paper => colour.mix(&ON_PAPER, 0.30 + 0.55 * colour.luminance()),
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

/// One of the letters behind the letter that make its edge.
#[derive(Component)]
pub struct Edge;

/// Brush letters with an edge of ink, to be read on snow and on black water alike.
pub fn edged(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    text: impl Into<String>,
    size: f32,
    colour: Color,
    marks: impl Bundle,
) -> Entity {
    let text: String = text.into();
    let edge = (size * 0.055).max(1.6);
    parent
        .spawn((Node::default(), marks))
        .with_children(|letters| {
            for i in 0..8 {
                let way = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * edge;
                letters.spawn((
                    Edge,
                    kit.title(text.clone(), size, INK.with_alpha(colour.alpha())),
                    TextLayout::no_wrap(),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(way.x),
                        top: Val::Px(way.y),
                        ..default()
                    },
                ));
            }
            letters.spawn((kit.title(text, size, colour), TextLayout::no_wrap()));
        })
        .id()
}

/// A touch of ink under what lies beside it in the same node. A stroke runs dry towards its end, and light letters
/// there would drown in a light ground.
pub fn touch(kit: &mut Kit) -> impl Bundle + use<> {
    (
        kit.paint(Brush::Dab, INK.with_alpha(0.62)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-9.0),
            right: Val::Px(-9.0),
            top: Val::Px(-4.0),
            bottom: Val::Px(-4.0),
            ..default()
        },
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
            ImageNode {
                image_mode: NodeImageMode::Stretch,
                visual_box: VisualBox::BorderBox,
                ..ImageNode::new(kit.assets.load("ui/paper/seal.webp"))
            },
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

/// The drops that a seal throws from its lower left corner when it is pressed.
pub fn splash(parent: &mut ChildSpawnerCommands, kit: &mut Kit, seal: Rect, marks: impl Bundle) {
    let middle = seal.center() - Vec2::Y * seal.height() * 0.1;
    let around = Rect::from_center_size(middle, seal.size() * 1.6);
    // what flies past the opposite corner would lie there like dirt
    let shown = Rect::from_corners(Vec2::new(around.min.x, seal.min.y), around.max);
    let drops = Rect::from_corners(around.min - shown.min, around.max - shown.min);
    let ink = kit.paint(Brush::Splash, VERMILION);
    parent
        .spawn(Node {
            overflow: Overflow::clip(),
            ..unroll::node(shown)
        })
        .with_child((ink, unroll::node(drops), marks));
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

/// The share of a stroke at its end where the brush has run dry: nothing can be read on it.
pub const DRY: f32 = 0.22;

/// A stroke of ink to press, with its words in it.
pub fn stroke(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    node: Node,
    colour: Color,
    marks: impl Bundle,
    inside: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit),
) -> Entity {
    let paint = kit.paint(Brush::Stroke, colour);
    parent
        .spawn((Button, node, paint, Tone(colour), marks))
        .with_children(|row| inside(row, kit))
        .id()
}

/// Vermilion for the one that is chosen.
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

/// Places in a text where one can pause, and how bad it is to end a row there: after a sentence, or within
/// it. Closing marks stay with what they close.
fn pauses(text: &str) -> Vec<(usize, f32)> {
    let mut pauses = Vec::new();
    let mut before: Option<f32> = None;
    for (at, c) in text.char_indices() {
        let closing = "」』”）》—".contains(c);
        if let (Some(bad), false) = (before, closing) {
            pauses.push((at, bad));
        }
        before = match c {
            '。' | '？' | '！' | '：' | '；' | ';' => Some(0.0),
            '，' | ',' | '—' => Some(50.0),
            _ if closing => before,
            _ => None,
        };
    }
    pauses.push((text.len(), 0.0));
    pauses
}

/// Places where a phrase parts if it is longer than a row: at a joint, or before a number, which stays with
/// its measure word.
fn joints(phrase: &str) -> impl Iterator<Item = (usize, f32)> {
    let letters = phrase.char_indices();
    letters
        .zip(phrase.chars().skip(1))
        .filter_map(|((at, c), next)| {
            let bad = match c {
                '的' | '时' => 200.0,
                _ if "并与和或再".contains(next) => 200.0,
                ' ' if next.is_ascii_digit() => 400.0,
                _ => return None,
            };
            Some((at + c.len_utf8(), bad))
        })
}

/// Where a row can end when it is `room` wide.
fn breaks(text: &str, size: f32, room: f32) -> Vec<(usize, f32)> {
    let mut breaks = Vec::new();
    let mut from = 0;
    for (end, bad) in pauses(text) {
        let phrase = &text[from..end];
        if width(phrase.trim_end(), size) > room {
            breaks.extend(joints(phrase).map(|(at, bad)| (from + at, bad)));
        }
        breaks.push((end, bad));
        from = end;
    }
    breaks
}

/// Rows of about the same length for a phrase that is longer than one, so that no letter is left alone.
fn shared(phrase: &str, size: f32, room: f32) -> Vec<&str> {
    let long = width(phrase, size);
    if long <= room {
        return vec![phrase];
    }
    let each = long / (long / room).ceil();
    let mut parts = Vec::new();
    let mut from = 0;
    let mut letters = phrase.char_indices().peekable();
    while let Some((at, c)) = letters.next() {
        let Some(&(next, after)) = letters.peek() else {
            break;
        };
        // words of digits stay whole, and no row begins with a mark
        let apart = c.is_ascii() && after.is_ascii() || "，。；：？！」』”）》、—".contains(after);
        let half = width(&phrase[at..next], size) * 0.5;
        if !apart && width(&phrase[from..next], size) + half > each {
            parts.push(phrase[from..next].trim());
            from = next;
        }
    }
    parts.push(phrase[from..].trim());
    parts
}

/// A text in as few rows as fit, broken where one pauses instead of wherever the paper ends. The rows
/// are about equally long.
pub fn phrased(text: &str, size: f32, room: f32) -> String {
    let breaks = breaks(text, size, room);
    // for the text up to each break: rows, how bad they are, and the break before the last row
    let mut best = vec![(0, 0.0, 0)];
    let begin = |n: usize| if n == 0 { 0 } else { breaks[n - 1].0 };
    for (to, (end, bad)) in breaks.iter().enumerate() {
        let mut found = (usize::MAX, 0.0, to);
        for from in (0..=to).rev() {
            let long = width(text[begin(from)..*end].trim_end(), size);
            if long > room && from < to {
                break;
            }
            let bare = ((room - long) / size).max(0.0);
            let (rows, worse, _) = best[from];
            let tried = (rows + 1, worse + bad + bare * bare, from);
            if (tried.0, tried.1) < (found.0, found.1) {
                found = tried;
            }
        }
        best.push(found);
    }
    let mut rows = Vec::new();
    let mut to = breaks.len();
    while to > 0 {
        let from = best[to].2;
        rows.push(text[begin(from)..begin(to)].trim_end());
        to = from;
    }
    rows.reverse();
    let rows = rows.into_iter().flat_map(|row| shared(row, size, room));
    rows.collect::<Vec<_>>().join("\n")
}

/// Rows that a text takes when it is `room` wide.
pub fn rows(text: &str, size: f32, room: f32) -> f32 {
    phrased(text, size, room).lines().count() as f32
}

/// Whether a text can be written `room` wide without breaking within a phrase.
pub fn is_phrased(text: &str, size: f32, room: f32) -> bool {
    let mut from = 0;
    pauses(text).into_iter().all(|(end, _)| {
        let long = width(text[from..end].trim_end(), size);
        from = end;
        long <= room
    })
}

/// A hanging scroll with a picture, a name in brush letters and tags below.
pub struct Scroll<'a> {
    pub picture: String,
    pub name: &'a str,
    /// A line below the name.
    pub about: String,
    pub tags: Vec<Gain>,
    /// Rows kept free for tags: the most that a scroll of the page needs, so that all look alike.
    pub rows: usize,
    pub size: Vec2,
}

/// `ui/paper/scroll.webp` and where the paper begins inside its silk.
const SCROLL: Vec2 = Vec2::new(494.0, 1024.0);
const SILK: Vec2 = Vec2::new(84.0, 163.0);
/// Room between two tags.
const BETWEEN: f32 = 12.0;

/// How large the silk of a scroll is drawn. A small one keeps more of its room for the paper.
fn silk_scale(size: Vec2) -> f32 {
    (size / SCROLL).min_element().min(1.0) * (size.y / 380.0).clamp(0.55, 1.0)
}

/// Silk and margin around what is written on a scroll.
fn edge(size: Vec2) -> Vec2 {
    SILK * silk_scale(size) + Vec2::new(5.0, 7.0)
}

/// How many rows these tags need on a scroll of this size.
pub fn tag_rows(tags: &[Gain], size: Vec2) -> usize {
    let width = size.x - edge(size).x * 2.0;
    let (mut rows, mut x) = (tags.len().min(1), 0.0);
    for gain in tags {
        let letters = gain.amount();
        let wide = letters.chars().filter(|c| !c.is_ascii()).count();
        let own = 30.0 + 19.0 * wide as f32 + 12.0 * (letters.chars().count() - wide) as f32;
        if x > 0.0 && x + own > width {
            rows += 1;
            x = 0.0;
        }
        x += own + BETWEEN;
    }
    rows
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
    let scale = silk_scale(card.size);
    let edge = edge(card.size);
    let paper = card.size - edge * 2.0;
    let letters = card.name.chars().count() as f32;
    let name = (paper.x / letters).min(h * 0.082);
    // the picture takes what the name, the lines and the tags leave
    let lines: usize = card
        .about
        .lines()
        .map(|line| line.chars().count().div_ceil((paper.x / 17.0) as usize))
        .sum();
    let written = name * 1.4 + lines as f32 * 23.0 + card.rows as f32 * 29.0;
    let side = paper.x.min(paper.y - written).max(paper.y * 0.34);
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
                    max_corner_scale: scale,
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
            sheet.spawn((kit.title(card.name, name, ON_PAPER), TextLayout::no_wrap()));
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
                    column_gap: Val::Px(BETWEEN),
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
    use crate::game::roguelike::{
        ALL_RELICS, graph::NodeKind, hex::ALL_HEXES, hud::marker_icon, skill::ALL_SKILLS,
    };

    #[test]
    fn every_relic_art_mark_and_sign_has_its_own_picture() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let signs = [
            NodeKind::Fight,
            NodeKind::Elite,
            NodeKind::Event,
            NodeKind::Story,
            NodeKind::Rest,
            NodeKind::Market,
            NodeKind::Puzzle,
            NodeKind::Boss,
            NodeKind::Chest,
            NodeKind::Spring,
            NodeKind::Guide,
        ];
        let pictures: Vec<String> = ALL_RELICS
            .iter()
            .map(|relic| relic_picture(*relic))
            .chain(ALL_SKILLS.iter().map(|skill| skill_picture(*skill)))
            .chain(ALL_HEXES.iter().map(|mark| hex_picture(*mark)))
            .chain(signs.map(|kind| format!("ui/icons/{}.webp", marker_icon(kind))))
            .collect();
        for (index, path) in pictures.iter().enumerate() {
            assert!(assets.join(path).is_file(), "{path}");
            assert!(
                !pictures[..index].contains(path),
                "{path} stands for two things"
            );
        }
    }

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
        assert_eq!(
            phrased("也没有收起剑——道心", 20.0, 170.0),
            "也没有收起剑——\n道心"
        );
    }

    #[test]
    fn a_row_ends_with_a_sentence_rather_than_within_one() {
        let text = "林月衡回白河护送药船，南瑶回南疆重修祭道。四人留下约定，哪一地再起水患，便循证物上的印记相会。";
        assert_eq!(
            phrased(text, 20.0, 490.0).lines().next(),
            Some("林月衡回白河护送药船，南瑶回南疆重修祭道。")
        );
        let text = "林月衡带白河医札回乡复诊，南瑶返回南疆守鼓。你和灵儿把药船名册交给婶婶，补完这一夜救人的约定。";
        assert_eq!(
            phrased(text, 20.0, 484.0).lines().collect::<Vec<_>>(),
            [
                "林月衡带白河医札回乡复诊，南瑶返回南疆守鼓。",
                "你和灵儿把药船名册交给婶婶，",
                "补完这一夜救人的约定。"
            ],
            "a phrase that fits into a row is not parted"
        );
    }

    #[test]
    fn a_long_phrase_parts_at_a_joint_and_a_number_keeps_its_measure_word() {
        for (text, broken) in [
            ("仙术多造成 6 点伤害", "仙术多造成\n6 点伤害"),
            ("御守时再多挡 8 点伤害", "御守时\n再多挡 8 点伤害"),
            ("9 点伤害并削去敌防 3 点;", "9 点伤害\n并削去敌防 3 点;"),
        ] {
            assert_eq!(phrased(text, 20.0, 180.0), broken);
        }
    }

    #[test]
    fn a_long_phrase_without_a_pause_is_shared_among_its_rows() {
        for (text, broken) in [
            ("灵泉疗效只剩下一半", "灵泉疗效只\n剩下一半"),
            ("心渊里升起一轮月亮。", "心渊里升起\n一轮月亮。"),
        ] {
            assert_eq!(phrased(text, 20.0, 170.0), broken);
            assert!(!is_phrased(text, 20.0, 170.0));
            assert!(is_phrased(text, 20.0, 210.0));
        }
    }
}
