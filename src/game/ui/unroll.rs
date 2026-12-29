//! Scrolls that open. What is still rolled up is hidden, and the rollers move with its edge.

use bevy::prelude::*;

use super::ink::Kit;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    /// A hanging scroll (`ui/paper/scroll.webp`) from its upper roller down. `silk` is the scale its
    /// silk and rollers are drawn at.
    Down { silk: f32 },
    /// A handscroll from the middle to both sides.
    Apart,
}

/// `ui/paper/scroll.webp`: its size, where the paper begins inside the silk, height of a roller.
pub const SCROLL: Vec2 = Vec2::new(494.0, 1024.0);
pub const SILK: Vec2 = Vec2::new(84.0, 163.0);
const ROLLER: f32 = 39.0;

/// A handscroll is the silk of the hanging one, side by side as often as it needs, between the wooden
/// rollers of `ui/paper/handscroll.webp`.
const CLOTH: Rect = Rect {
    min: Vec2::new(SILK.x, 45.0),
    max: Vec2::new(SCROLL.x - SILK.x, 981.0),
};
const HAND: Vec2 = Vec2::new(1536.0, 751.0);
/// Where its left roller stands, without the knob, and the rows of the caps.
const WOOD: (f32, f32) = (52.0, 138.0);
const CAPS: (f32, f32) = (64.0, 655.0);
const SHAFT: (f32, f32) = (70.0, 270.0);
/// How far the rollers stand out above and below the cloth, and how much of it is under them.
const OUT: (f32, f32) = (34.0, 66.0);
const UNDER: f32 = 8.0;

/// Scales of the rollers and of the silk of a handscroll.
fn hand(size: Vec2) -> (f32, f32) {
    let full = (size.y / 720.0).min(1.0);
    (full * 0.58, full * 0.42)
}

/// A scroll and how far it is open.
#[derive(Component, Debug)]
pub struct Unroll {
    /// From rolled up at 0 to open at 1.
    pub open: f32,
    pub way: Way,
    pub size: Vec2,
    pub window: Entity,
    pub sheet: Entity,
    pub rollers: Vec<Entity>,
}

/// Where everything is, measured from the upper left corner of the whole scroll.
#[derive(Debug, PartialEq)]
struct Parts {
    window: Rect,
    /// The sheet does not move while it is uncovered.
    sheet: Rect,
    rollers: Vec<Rect>,
}

fn parts(way: Way, size: Vec2, open: f32) -> Parts {
    match way {
        Way::Down { silk } => {
            let roller = ROLLER * silk;
            let edge = roller + (size.y - roller) * open;
            // the more is rolled up, the thicker the roll
            let thick = roller * (1.0 + 1.6 * (1.0 - open));
            Parts {
                window: Rect::new(0.0, 0.0, size.x, edge),
                sheet: Rect::from_corners(Vec2::ZERO, size),
                rollers: vec![Rect::new(0.0, edge - roller, size.x, edge - roller + thick)],
            }
        }
        Way::Apart => {
            let (wood, _) = hand(size);
            let roller = (WOOD.1 - WOOD.0) * wood;
            let from = (size.x * 0.5 - roller) * (1.0 - open);
            let cloth = |from: f32| {
                let side = from + roller - UNDER;
                Rect::new(side, OUT.0 * wood, size.x - side, size.y - OUT.1 * wood)
            };
            Parts {
                window: cloth(from),
                sheet: cloth(0.0),
                rollers: vec![
                    Rect::new(from, 0.0, from + roller, size.y),
                    Rect::new(size.x - from - roller, 0.0, size.x - from, size.y),
                ],
            }
        }
    }
}

/// Where one writes on the sheet of a scroll, measured from the sheet's corner.
pub fn paper(way: Way, size: Vec2) -> Rect {
    match way {
        Way::Down { silk } => Rect::from_corners(SILK * silk, size - SILK * silk),
        Way::Apart => {
            let sheet = parts(way, size, 1.0).sheet.size();
            let (_, silk) = hand(size);
            Rect::new(
                UNDER,
                (SILK.y - CLOTH.min.y) * silk,
                sheet.x - UNDER,
                sheet.y - (SILK.y - (SCROLL.y - CLOTH.max.y)) * silk,
            )
        }
    }
}

/// The silk with its paper, to be written on.
pub fn sheet(kit: &Kit, way: Way, size: Vec2) -> impl Bundle + use<> {
    let whole = Rect::from_corners(Vec2::ZERO, SCROLL);
    let (rect, border, scale, sides) = match way {
        Way::Down { silk } => (
            whole,
            BorderRect::axes(SILK.x, SILK.y),
            silk,
            SliceScaleMode::Stretch,
        ),
        Way::Apart => {
            let (_, silk) = hand(size);
            let wide = parts(way, size, 1.0).sheet.width() / CLOTH.width();
            (
                CLOTH,
                BorderRect {
                    min_inset: Vec2::new(0.0, SILK.y - CLOTH.min.y),
                    max_inset: Vec2::new(0.0, SILK.y - (SCROLL.y - CLOTH.max.y)),
                },
                silk,
                SliceScaleMode::Tile {
                    stretch_value: wide / (wide / silk).round(),
                },
            )
        }
    };
    ImageNode {
        image: kit.assets.load("ui/paper/scroll.webp"),
        rect: Some(rect),
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border,
            max_corner_scale: scale,
            sides_scale_mode: sides,
            ..default()
        }),
        visual_box: VisualBox::BorderBox,
        ..default()
    }
}

/// Puts a rolled-up scroll into its place. `fill` spawns the sheet and returns it.
pub fn unroll(
    slot: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    way: Way,
    size: Vec2,
    fill: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit) -> Entity,
) -> Unroll {
    let at = parts(way, size, 0.0);
    let mut sheet = Entity::PLACEHOLDER;
    let window = slot
        .spawn(Node {
            overflow: Overflow::clip(),
            ..node(at.window)
        })
        .with_children(|window| sheet = fill(window, kit))
        .id();
    let rollers = at
        .rollers
        .iter()
        .enumerate()
        .map(|(i, area)| roller(slot, kit, way, i, *area))
        .collect();
    Unroll {
        open: 0.0,
        way,
        size,
        window,
        sheet,
        rollers,
    }
}

fn roller(
    slot: &mut ChildSpawnerCommands,
    kit: &Kit,
    way: Way,
    index: usize,
    area: Rect,
) -> Entity {
    let Way::Down { silk } = way else {
        return wood(slot, kit, index == 1, area);
    };
    let roll = ImageNode {
        image: kit.assets.load("ui/paper/scroll.webp"),
        rect: Some(Rect::new(0.0, SCROLL.y - ROLLER, SCROLL.x, SCROLL.y)),
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::axes(SILK.x, 0.0),
            max_corner_scale: silk,
            ..default()
        }),
        ..default()
    };
    slot.spawn((roll, node(area))).id()
}

/// A standing roller of wood between its two caps.
fn wood(slot: &mut ChildSpawnerCommands, kit: &Kit, right: bool, area: Rect) -> Entity {
    let scale = area.width() / (WOOD.1 - WOOD.0);
    let (from, to) = if right {
        (HAND.x - WOOD.1, HAND.x - WOOD.0)
    } else {
        WOOD
    };
    slot.spawn(Node {
        flex_direction: FlexDirection::Column,
        ..node(area)
    })
    .with_children(|roller| {
        for (rows, high) in [
            ((0.0, CAPS.0), Val::Px(CAPS.0 * scale)),
            (SHAFT, Val::Auto),
            ((CAPS.1, HAND.y), Val::Px((HAND.y - CAPS.1) * scale)),
        ] {
            roller.spawn((
                ImageNode {
                    image: kit.assets.load("ui/paper/handscroll.webp"),
                    rect: Some(Rect::new(from, rows.0, to, rows.1)),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
                Node {
                    height: high,
                    flex_grow: if rows == SHAFT { 1.0 } else { 0.0 },
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        }
    })
    .id()
}

pub fn node(area: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(area.min.x),
        top: Val::Px(area.min.y),
        width: Val::Px(area.width()),
        height: Val::Px(area.height()),
        ..default()
    }
}

fn put(node: &mut Mut<Node>, area: Rect) {
    let now = (node.left, node.top, node.width, node.height);
    let then = (
        Val::Px(area.min.x),
        Val::Px(area.min.y),
        Val::Px(area.width()),
        Val::Px(area.height()),
    );
    if now != then {
        (node.left, node.top, node.width, node.height) = then;
    }
}

/// Moves the parts of every scroll to where they are when it is open as far as it says.
pub fn move_rollers(scrolls: Query<&Unroll, Changed<Unroll>>, mut nodes: Query<&mut Node>) {
    for scroll in &scrolls {
        let at = parts(scroll.way, scroll.size, scroll.open);
        if let Ok(mut window) = nodes.get_mut(scroll.window) {
            put(&mut window, at.window);
        }
        if let Ok(mut sheet) = nodes.get_mut(scroll.sheet) {
            let corner = at.sheet.min - at.window.min;
            put(
                &mut sheet,
                Rect::from_corners(corner, corner + at.sheet.size()),
            );
        }
        for (roller, area) in scroll.rollers.iter().zip(at.rollers) {
            if let Ok(mut roller) = nodes.get_mut(*roller) {
                put(&mut roller, area);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAYS: [(Way, Vec2); 3] = [
        (Way::Down { silk: 0.6 }, Vec2::new(334.0, 618.0)),
        (Way::Down { silk: 0.4 }, Vec2::new(472.0, 1024.0)),
        (Way::Apart, Vec2::new(1264.0, 700.0)),
    ];

    #[test]
    fn an_open_scroll_shows_its_whole_paper_between_the_rollers() {
        for (way, size) in WAYS {
            let open = parts(way, size, 1.0);
            let paper = paper(way, size);
            let on_screen =
                Rect::from_corners(paper.min + open.sheet.min, paper.max + open.sheet.min);
            assert!(open.window.contains(on_screen.min), "{way:?}");
            assert!(open.window.contains(on_screen.max), "{way:?}");
            for roller in open.rollers {
                assert!(roller.intersect(on_screen).is_empty(), "{way:?} {roller:?}");
            }
        }
    }

    #[test]
    fn a_closed_scroll_is_nothing_but_its_rollers() {
        for (way, size) in WAYS {
            let closed = parts(way, size, 0.0);
            let bare = closed.window.width().min(closed.window.height());
            assert!(bare < 30.0, "{way:?} still shows {:?}", closed.window);
        }
    }
}
