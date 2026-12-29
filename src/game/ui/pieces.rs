//! Pieces that several screens share: tags with an icon, painted scrolls, strokes to press.

use std::borrow::Cow;

use bevy::prelude::*;

use super::{
    CORAL, GOLD, INK, JADE, ON_PAPER, ON_PAPER_DIM, PAPER, TEXT, Tooltip, VERMILION,
    ink::{Brush, Drawn, Kit, Tone},
};
use crate::game::roguelike::{Relic, narrative::Gain, skill::SkillId};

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

fn gain_colour(gain: Gain) -> Color {
    if gain.is_loss() {
        return CORAL;
    }
    match gain {
        Gain::Hp(_) | Gain::HpPct(_) | Gain::MaxHp(_) => super::HEALTH,
        Gain::Mp(_) | Gain::MpPct(_) | Gain::MaxMp(_) => super::SPIRIT,
        Gain::Gold(_) | Gain::Relic(_) | Gain::AnyRelic | Gain::Skill(_) => GOLD,
        Gain::Bond(_) => Color::srgb(0.92, 0.62, 0.68),
        Gain::Resolve(_) | Gain::Potions(_) | Gain::Favour(_) => JADE,
        _ => PAPER,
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
        gain_colour(gain),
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
pub fn rows(tags: &[Gain], size: Vec2) -> usize {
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
