//! What several pages of the book are put together from.

use bevy::{prelude::*, text::LineHeight, ui::VisualBox};

use super::{
    Leaf,
    layout::{BOOK, Layout, NAMES, Side},
};
use crate::game::{
    ui::{
        INK, ON_PAPER, ON_PAPER_DIM, VERMILION,
        ink::{Brush, Drawn, Kit, Tone},
        pieces::{phrased, stamp},
    },
    ui_scroll::ScrollPanel,
};

pub fn placed(area: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(area.min.x),
        top: Val::Px(area.min.y),
        width: Val::Px(area.width()),
        height: Val::Px(area.height()),
        ..default()
    }
}

pub fn square(side: f32) -> Node {
    Node {
        width: Val::Px(side),
        height: Val::Px(side),
        flex_shrink: 0.0,
        ..default()
    }
}

pub fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(gap),
        ..default()
    }
}

pub fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: Val::Px(gap),
        ..default()
    }
}

/// The picture of the paper of a page, and which part of it.
pub fn paper(kit: &Kit, at: &Layout, side: Side) -> (Handle<Image>, Option<Rect>) {
    if at.single {
        (kit.assets.load("ui/paper/sheet.webp"), None)
    } else {
        (kit.assets.load("ui/paper/book.webp"), Some(side.paper()))
    }
}

/// One character below the other, as names are written with a brush.
pub fn upright(text: &str) -> String {
    let letters: Vec<String> = text.chars().map(String::from).collect();
    letters.join("\n")
}

/// Sentences to read, in rows of at most `room`.
pub fn prose(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    text: impl AsRef<str>,
    room: f32,
    size: f32,
    colour: Color,
) {
    parent.spawn((
        kit.words(phrased(text.as_ref(), size, room), size, colour),
        LineHeight::RelativeToFont(1.42),
    ));
}

/// A large picture and its name in upright brush letters beside it.
pub struct Plate<'a> {
    pub picture: Handle<Image>,
    /// The part of it that is shown: corner and size in fractions.
    pub part: (Vec2, Vec2),
    /// Stands small beside the name.
    pub before: &'a str,
    pub name: &'a str,
}

pub const WHOLE: (Vec2, Vec2) = (Vec2::ZERO, Vec2::ONE);

/// `below` may put a seal of the given size under the name.
pub fn plate(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    plate: Plate,
    wait: f32,
    below: impl FnOnce(&mut ChildSpawnerCommands, &Kit, f32),
) {
    let picture = kit.part(Brush::Blot, plate.picture, plate.part);
    parent
        .spawn(Node {
            column_gap: Val::Px(at.letters * 0.22),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    // the paint begins a little inside its node, but in line with the writing
                    margin: UiRect::left(Val::Px(at.plate * -0.06)),
                    ..square(at.plate)
                },
                picture,
                Drawn::after(wait, 0.36),
            ));
            row.spawn(Node {
                align_items: AlignItems::Center,
                ..column(at.letters * 0.16)
            })
            .with_children(|names| {
                names.spawn((
                    kit.title(upright(plate.name), at.letters, ON_PAPER),
                    LineHeight::RelativeToFont(1.03),
                ));
                below(names, kit, at.letters * 0.88);
            });
            if !plate.before.is_empty() {
                row.spawn((
                    kit.title(upright(plate.before), NAMES, ON_PAPER_DIM),
                    LineHeight::RelativeToFont(1.03),
                ));
            }
        });
}

/// The ground behind the picture that is looked at.
#[derive(Component)]
pub struct Ring(pub usize);

pub fn ring_tone(chosen: bool) -> Tone {
    Tone(VERMILION.with_alpha(if chosen { 1.0 } else { 0.0 }))
}

/// `ui/paper/ribbon.webp`, drawn lying with its free end on the right.
const RIBBON: Vec2 = Vec2::new(620.0, 190.0);

/// The silk of a bookmark, under its words. On a single sheet it hangs down.
pub fn silk(kit: &Kit, at: &Layout, size: Vec2) -> impl Bundle + use<> {
    let long = if at.single { size.yx() } else { size };
    // what is too long stays under the paper
    let seen = (RIBBON.y * long.x / long.y).min(RIBBON.x);
    (
        ImageNode {
            image: kit.assets.load("ui/paper/ribbon.webp"),
            rect: Some(Rect::from_corners(Vec2::new(RIBBON.x - seen, 0.0), RIBBON)),
            image_mode: NodeImageMode::Stretch,
            ..default()
        },
        placed(Rect::from_center_size(size * 0.5, long)),
        UiTransform::from_rotation(Rot2::degrees(if at.single { 90.0 } else { 0.0 })),
    )
}

/// The shadow of the paper on the bookmarks that come from under it.
pub fn shade(kit: &Kit, at: &Layout) -> impl Bundle + use<> {
    const DEEP: f32 = 16.0;
    let paper = at.leaf(Side::Right);
    let (centre, long, turned) = if at.single {
        let below = Vec2::new(paper.center().x, paper.max.y + DEEP * 0.5);
        (below, paper.width() - 12.0, 180.0)
    } else {
        let beside = Vec2::new(paper.max.x + DEEP * 0.5, paper.center().y);
        (beside, paper.height() - 12.0, 90.0)
    };
    (
        ImageNode {
            image: kit.assets.load("ui/ink/fade.webp"),
            image_mode: NodeImageMode::Stretch,
            color: INK.with_alpha(0.62),
            ..default()
        },
        placed(Rect::from_center_size(centre, Vec2::new(long, DEEP))),
        UiTransform::from_rotation(Rot2::degrees(turned)),
    )
}

/// How much of the writing fades into the paper where it goes on.
const FADE: f32 = 30.0;

/// Paper over the upper or the lower end of a text that is longer than the page.
#[derive(Component)]
pub struct Edge {
    pub panel: Entity,
    pub low: bool,
}

/// Writing that may be longer than its page: wheel, finger and keys move it.
pub fn scrolled(
    leaf: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    side: Side,
    gap: f32,
    inside: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit),
) {
    let area = at.written(side);
    let paper = at.leaf(side).size();
    let panel = leaf
        .spawn((
            ScrollPanel,
            Node {
                overflow: Overflow::scroll_y(),
                flex_direction: FlexDirection::Column,
                ..placed(area)
            },
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    flex_shrink: 0.0,
                    width: Val::Percent(100.0),
                    ..column(gap)
                })
                .with_children(|column| inside(column, kit));
        })
        .id();
    let (image, part) = paper_part(kit, at, side);
    for low in [false, true] {
        let top = if low { area.max.y - FADE } else { area.min.y };
        let strip = Rect::from_corners(
            Vec2::new(area.min.x, top),
            Vec2::new(area.max.x, top + FADE),
        );
        // what covers the writing is the very paper below it; the upper one is turned over
        let (from, to) = if low {
            (strip.min.y, strip.max.y)
        } else {
            (strip.max.y, strip.min.y)
        };
        let seen = Vec2::new(strip.min.x, from) / paper;
        let far = Vec2::new(strip.max.x, to) / paper;
        let (corner, size) = (part.min + seen * part.size(), (far - seen) * part.size());
        let paint = kit.part(Brush::Fade, image.clone(), (corner, size));
        leaf.spawn((
            Edge { panel, low },
            placed(strip),
            paint,
            Tone(Color::WHITE.with_alpha(0.0)),
            UiTransform::from_scale(Vec2::new(1.0, if low { 1.0 } else { -1.0 })),
        ));
    }
}

/// The paper of a page in fractions of its picture.
fn paper_part(kit: &Kit, at: &Layout, side: Side) -> (Handle<Image>, Rect) {
    let (image, part) = paper(kit, at, side);
    let part = part.map_or(Rect::from_corners(Vec2::ZERO, Vec2::ONE), |part| {
        Rect::from_corners(part.min / BOOK, part.max / BOOK)
    });
    (image, part)
}

/// The ends of a text are only covered while it goes on there, in the light that is on the page.
pub fn cover_edges(
    panels: Query<(&ScrollPosition, &ComputedNode), With<ScrollPanel>>,
    leaves: Query<&ImageNode, With<Leaf>>,
    mut edges: Query<(&Edge, &ChildOf, &mut Tone)>,
) {
    for (edge, leaf, mut tone) in &mut edges {
        let (Ok((position, node)), Ok(paper)) = (panels.get(edge.panel), leaves.get(leaf.parent()))
        else {
            continue;
        };
        let range = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
        let beyond = if edge.low {
            range - position.y
        } else {
            position.y
        };
        let covered = if beyond > 1.0 { 1.0 } else { 0.0 };
        tone.set_if_neq(Tone(paper.color.with_alpha(covered)));
    }
}

/// Between writing and the picture or heading it stands beside.
pub const BESIDE: f32 = 14.0;

/// A part of a page with its heading upright in the margin. What is written in it is told how much
/// room its lines have.
pub fn section(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    heading: &str,
    first: bool,
    inside: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit, f32),
) {
    let room = at.line() - NAMES - BESIDE;
    if !first {
        divide(page, kit);
    }
    page.spawn(Node {
        column_gap: Val::Px(BESIDE),
        ..default()
    })
    .with_children(|part| {
        part.spawn((
            kit.title(upright(heading), NAMES, ON_PAPER_DIM),
            LineHeight::RelativeToFont(1.05),
        ));
        part.spawn(Node {
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            ..column(12.0)
        })
        .with_children(|inner| inside(inner, kit, room));
    });
}

/// A thin stroke across the page.
pub fn divide(page: &mut ChildSpawnerCommands, kit: &mut Kit) {
    let line = kit.paint(Brush::Line, ON_PAPER.with_alpha(0.42));
    page.spawn((
        line,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(5.0),
            flex_shrink: 0.0,
            ..default()
        },
    ));
}

/// How dark a drawing is: hardly there below writing, clearer where little is written, or all
/// that there is to see.
pub const FAINT: f32 = 0.17;
pub const CLEAR: f32 = 0.42;
pub const STRONG: f32 = 0.85;

/// A drawing goes over both pages, below everything that is written on them; this is the half
/// that belongs to one side.
pub fn drawing(leaf: &mut ChildSpawnerCommands, kit: &Kit, name: &str, side: Side, dark: f32) {
    const HALF: Vec2 = Vec2::splat(768.0);
    let corner = Vec2::new(if side == Side::Left { 0.0 } else { HALF.x }, 0.0);
    leaf.spawn((
        ImageNode {
            color: ON_PAPER.with_alpha(dark),
            visual_box: VisualBox::BorderBox,
            rect: Some(Rect::from_corners(corner, corner + HALF)),
            ..ImageNode::new(kit.assets.load(format!("ui/ink/{name}.webp")))
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::ZERO,
            right: Val::ZERO,
            bottom: Val::Percent(1.5),
            ..default()
        },
    ));
}

/// Two lines written as painters do on their pictures: downwards, from the right, with a seal.
pub fn inscription(
    leaf: &mut ChildSpawnerCommands,
    kit: &Kit,
    at: &Layout,
    side: Side,
    lines: [&str; 2],
) {
    const APART: f32 = 1.12;
    let area = at.written(side);
    let letters = lines.map(|line| line.chars().count()).into_iter().max();
    let size = (area.height() * 0.70 / (letters.unwrap_or(1) as f32 * APART))
        .min(42.0)
        .round();
    leaf.spawn(Node {
        flex_direction: FlexDirection::RowReverse,
        column_gap: Val::Px(size * 0.55),
        ..placed(area)
    })
    .with_children(|page| {
        for (i, line) in lines.into_iter().enumerate() {
            page.spawn(Node {
                align_items: AlignItems::Center,
                ..column(size * 0.4)
            })
            .with_children(|column| {
                column.spawn((
                    kit.title(upright(line), size, ON_PAPER),
                    LineHeight::RelativeToFont(APART),
                ));
                if i + 1 == lines.len() {
                    stamp(column, kit, "御剑", size * 1.1, ());
                }
            });
        }
    });
}
