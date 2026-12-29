//! The map of the place where the party is: its painting, everyone who matters, and what they are.

use bevy::prelude::*;

use super::super::{
    CHAPTERS, RunState,
    graph::NodeKind,
    hud::{marker_colour, marker_icon, seen},
    puzzle,
    scene::{RunSceneState, Target},
};
use super::{
    Action, blank, covering,
    journey::{COUNTRY, Paints, SHEET, column},
    paint::{Land, Trail, Vignette},
    plan::Plan,
};
use crate::game::{
    ui::{
        INK, JADE, ON_PAPER, ON_PAPER_DIM, TEXT, Tooltip, VERMILION,
        ink::{Brush, Kit, Tone},
        pieces::Ground,
    },
    world::Place,
};

/// Everything of this map, from its paper down.
#[derive(Component)]
pub struct Leaf;

/// The painting, which grows out of the small one on the journey.
#[derive(Component)]
pub struct Growing {
    /// The small picture, seen from the large one.
    offset: Vec2,
    scale: Vec2,
    age: f32,
    /// It goes back into the small one.
    away: bool,
}

/// The large painting of the place.
#[derive(Component)]
pub struct Large;

/// Something on the map, by its line in the list, and the ink it stands on.
#[derive(Component, Clone, Copy, Debug)]
pub struct Spot {
    pub index: usize,
    rest: Color,
    now: Color,
}

/// A line of the list, and what is written in it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Entry(pub usize);

#[derive(Component)]
pub struct Written(usize, Color);

/// Which line is looked at.
#[derive(Resource, Default, Debug, PartialEq, Clone, Copy)]
pub struct Looking(pub Option<usize>);

/// One thing on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub icon: &'static str,
    pub name: &'static str,
    pub colour: Color,
    pub at: Vec2,
    pub done: bool,
    pub errand: Option<Target>,
}

/// What the party knows of the place: what has to be done, finds it has come across, the way out.
pub fn things(scene: &RunSceneState) -> Vec<Thing> {
    let answer = puzzle::riddle(scene.map).answer;
    let mut things: Vec<Thing> = scene
        .markers
        .iter()
        .enumerate()
        .filter(|(_, m)| !m.kind.optional() || m.cleared || seen(scene, m.at))
        .map(|(i, m)| Thing {
            icon: marker_icon(m.kind),
            name: m.kind.label(),
            colour: marker_colour(m.kind),
            at: m.at,
            done: m.cleared,
            errand: match m.kind {
                _ if m.cleared => None,
                NodeKind::Puzzle => answer
                    .get(scene.touched.len())
                    .map(|part| Target::Part(i, *part)),
                _ => Some(Target::Marker(i)),
            },
        })
        .collect();
    // first what is left to do
    things.sort_by_key(|thing| thing.done);
    if let Some((at, _)) = scene.exit {
        things.push(Thing {
            icon: "exit",
            name: if scene.gate_open() {
                "去路"
            } else {
                "去路未开"
            },
            colour: if scene.gate_open() {
                JADE
            } else {
                ON_PAPER_DIM
            },
            at,
            done: false,
            errand: None,
        });
    }
    things
}

/// No stage has more on it: three that have to be settled, a mechanism, three finds, the way out.
pub const MOST: usize = 8;

/// Where everything lies on the paper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub map: Rect,
    /// The name of the place and the size of its letters; written downwards unless it is wide.
    pub name: (Rect, f32),
    pub list: Rect,
    pub columns: usize,
    pub row: Vec2,
    /// What the party wants here, where there is room to say it.
    pub words: Option<Rect>,
}

impl Page {
    pub fn new(plan: &Plan) -> Self {
        let paper = plan.paper.size();
        // the paintings are 48 by 30 metres
        const SHAPE: f32 = 1.6;
        if plan.upright {
            const ROW: f32 = 60.0;
            const WORDS: f32 = 84.0;
            let (columns, name) = (2, 52.0);
            let below = name + 10.0 + MOST.div_ceil(columns) as f32 * ROW + 8.0;
            let largest = (paper.x - 4.0) / SHAPE;
            let words = paper.y >= 10.0 + largest + below + WORDS;
            let high = largest.min(paper.y - 10.0 - below);
            let map = Rect::from_center_size(
                Vec2::new(paper.x * 0.5, 10.0 + high * 0.5),
                Vec2::new(high * SHAPE, high),
            );
            let name = Rect::new(0.0, map.max.y + 8.0, paper.x, map.max.y + 8.0 + name);
            let words = words
                .then(|| Rect::new(24.0, name.max.y + 4.0, paper.x - 24.0, name.max.y + WORDS));
            let from = words.map_or(name.max.y, |words| words.max.y) + 2.0;
            let list = Rect::new(8.0, from, paper.x - 8.0, paper.y - 8.0);
            return Self {
                map,
                name: (name, 42.0),
                list,
                columns,
                row: Vec2::new(list.width() / columns as f32, ROW),
                words,
            };
        }
        let short = paper.y < 400.0;
        let edge = if short { 8.0 } else { 16.0 };
        let (columns, row, letters) = if short {
            (2, Vec2::new(150.0, 60.0), 32.0)
        } else {
            (1, Vec2::new(184.0, 44.0), 48.0)
        };
        let beside = columns as f32 * row.x + letters * 1.25 + edge * 2.0;
        let high = (paper.y - edge * 2.0).min((paper.x - beside - edge * 2.0) / SHAPE);
        let map = Rect::from_center_size(
            Vec2::new(edge + high * SHAPE * 0.5, paper.y * 0.5),
            Vec2::new(high * SHAPE, high),
        );
        let (top, bottom) = (edge * 1.2, paper.y - edge * 1.2);
        let name = Rect::new(paper.x - edge - letters * 1.25, top, paper.x - edge, bottom);
        let words = (!short).then(|| {
            Rect::new(
                map.max.x + edge * 1.5,
                bottom - 84.0,
                paper.x - edge * 1.5,
                bottom,
            )
        });
        let list = Rect::new(
            name.min.x - edge * 0.5 - columns as f32 * row.x,
            top,
            name.min.x - edge * 0.5,
            words.map_or(bottom, |words| words.min.y - 4.0),
        );
        Self {
            map,
            name: (name, letters),
            list,
            columns,
            row,
            words,
        }
    }

    /// Room for the lines of the list.
    pub fn holds(&self) -> usize {
        self.columns * (self.list.height() / self.row.y) as usize
    }

    /// Where those at these points of the painting are shown: not so near its edge that they would
    /// stand on the paper, and apart from each other, so that each can be seen. The first stays.
    pub fn stands(&self, uvs: &[Vec2]) -> Vec<Vec2> {
        let size = self.map.size();
        let edge = self.dot() * 0.75;
        let inside = |p: Vec2| p.clamp(Vec2::splat(edge), size - edge);
        let mut stands: Vec<Vec2> = uvs.iter().map(|uv| inside(*uv * size)).collect();
        for _ in 0..32 {
            for b in 1..stands.len() {
                for a in 0..b {
                    let way = stands[b] - stands[a];
                    let lacks = self.dot() * 1.06 - way.length();
                    if lacks > 0.0 {
                        let push = way
                            .try_normalize()
                            .unwrap_or_else(|| Vec2::from_angle(b as f32 * 2.4))
                            * lacks;
                        let share = if a == 0 { 0.0 } else { 0.5 };
                        stands[a] = inside(stands[a] - push * share);
                        stands[b] = inside(stands[b] + push * (1.0 - share));
                    }
                }
            }
        }
        stands
    }

    /// Diameter of what stands for somebody on the map.
    pub fn dot(&self) -> f32 {
        (self.map.width() * 0.062).clamp(30.0, 44.0)
    }
}

pub fn paint(
    silk: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    paints: &mut Paints,
    plan: &Plan,
    (run, scene): (&RunState, &RunSceneState),
    (place, picture): (Option<&Place>, Handle<Image>),
    grow: Option<Rect>,
) {
    let page = Page::new(plan);
    let things = things(scene);
    let mut sheet = blank(kit, plan);
    if grow.is_some() {
        sheet.color.set_alpha(0.0);
    }
    silk.spawn((
        Leaf,
        // what is below rests meanwhile
        Interaction::default(),
        sheet,
        covering(plan.paper, plan.silk.min),
    ))
    .with_children(|leaf| {
        backdrop(leaf, kit, paints, plan, run);
        let painting = Vignette::painting(picture, page.map.size(), 8.0, 3.0);
        let mut map = leaf.spawn((
            Large,
            MaterialNode(paints.vignettes.add(painting)),
            covering(page.map, Vec2::ZERO),
            UiTransform::default(),
        ));
        if let Some(small) = grow {
            map.insert(Growing {
                offset: small.center() - page.map.center(),
                scale: small.size() / page.map.size(),
                age: 0.0,
                away: false,
            });
        }
        if let Some(place) = place {
            map.with_children(|map| {
                let at = scene.at.into_iter().chain(things.iter().map(|t| t.at));
                let uvs: Vec<Vec2> = at.map(|at| place.frame.uv(place.stand(at))).collect();
                let stands = page.stands(&uvs);
                let others = &stands[stands.len() - things.len()..];
                for (i, (thing, at)) in things.iter().zip(others).enumerate() {
                    spot(map, kit, &mut paints.vignettes, &page, *at, i, thing);
                }
                if scene.at.is_some() {
                    hero(map, kit, &mut paints.trails, &page, stands[0]);
                }
            });
        }
        let (room, letters) = page.name;
        let title = run.journey_beat().title;
        if plan.upright {
            leaf.spawn(Node {
                justify_content: JustifyContent::Center,
                ..covering(room, Vec2::ZERO)
            })
            .with_child((kit.title(title, letters, ON_PAPER), TextLayout::no_wrap()));
        } else {
            let count = title.chars().count() as f32;
            let high = letters * 1.06 * count;
            column(
                leaf,
                kit,
                title,
                letters,
                ON_PAPER,
                Vec2::new(room.center().x, room.min.y + high * 0.5),
            );
        }
        if let Some(room) = page.words {
            leaf.spawn((
                kit.words(run.journey_beat().objective, 19.0, ON_PAPER_DIM),
                bevy::text::LineHeight::RelativeToFont(1.45),
                covering(room, Vec2::ZERO),
            ));
        }
        // as many lines in every column
        let lines = things.len().min(page.holds()).div_ceil(page.columns);
        let list = Rect {
            max: Vec2::new(page.list.max.x, page.list.min.y + lines as f32 * page.row.y),
            ..page.list
        };
        leaf.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_wrap: FlexWrap::Wrap,
            align_content: AlignContent::FlexStart,
            ..covering(list, Vec2::ZERO)
        })
        .with_children(|list| {
            for (i, thing) in things.iter().enumerate().take(page.holds()) {
                entry(list, kit, &page, i, thing);
            }
        });
    });
}

/// The hills of the chapter, like the faint print on writing paper.
fn backdrop(
    leaf: &mut ChildSpawnerCommands,
    kit: &Kit,
    paints: &mut Paints,
    plan: &Plan,
    run: &RunState,
) {
    let paper = plan.paper.size();
    let size = if plan.upright {
        Vec2::new(paper.x, 226.0)
    } else {
        Vec2::new(paper.x * 0.52, paper.y * 0.50)
    };
    let rect = Rect::from_corners(paper - size, paper);
    // from the summits down to where their feet end in mist, as large as on the journey
    let part = size / Vec2::new(1166.0, 502.0);
    let cut = Rect::from_corners(
        Vec2::new(0.66 - part.x, 0.58 - part.y),
        Vec2::new(0.66, 0.58),
    );
    let half = usize::from(run.chapter + 1 == CHAPTERS.len() && run.stage > 4);
    let mut land = Land::new(
        kit.assets
            .load(format!("ui/atlas/{}.webp", COUNTRY[run.chapter + half])),
        cut,
        Vec4::new(if plan.upright { 0.0 } else { 0.30 }, 0.24, 0.0, 0.0),
        [SHEET, ON_PAPER_DIM.with_alpha(0.36)],
        Vec2::NEG_X,
    );
    land.paint_to(-1.0, 0.1);
    leaf.spawn((
        MaterialNode(paints.lands.add(land)),
        covering(rect, Vec2::ZERO),
    ));
}

/// A round thing of `size` at a point of the map.
fn at(middle: Vec2, size: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..covering(
            Rect::from_center_size(middle, Vec2::splat(size)),
            Vec2::ZERO,
        )
    }
}

fn spot(
    map: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    vignettes: &mut Assets<Vignette>,
    page: &Page,
    stand: Vec2,
    index: usize,
    thing: &Thing,
) {
    let size = page.dot();
    let ink = INK.with_alpha(if thing.done { 0.5 } else { 0.9 });
    let tint = if thing.done {
        thing.colour.with_alpha(0.5)
    } else {
        thing.colour
    };
    map.spawn((
        Spot {
            index,
            rest: ink,
            now: ink,
        },
        Action::Go(index),
        Interaction::default(),
        Tooltip(thing.name.into()),
        MaterialNode(vignettes.add(Vignette::drop(size, index as f32, ink))),
        UiTransform::default(),
        at(stand, size),
    ))
    .with_children(|spot| {
        spot.spawn(kit.icon(thing.icon, size * 0.58, tint));
        if thing.done {
            tick(spot, kit, size * 0.6);
        }
    });
}

fn tick(parent: &mut ChildSpawnerCommands, kit: &Kit, size: f32) {
    parent.spawn((
        ImageNode::new(kit.assets.load("ui/icons/confirm.webp")).with_color(VERMILION),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(-size * 0.25),
            bottom: Val::Px(-size * 0.15),
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
    ));
}

fn hero(
    map: &mut ChildSpawnerCommands,
    kit: &Kit,
    trails: &mut Assets<Trail>,
    page: &Page,
    stand: Vec2,
) {
    let size = page.dot() * 1.05;
    map.spawn((
        ImageNode::new(kit.assets.load("faces/hero.webp")),
        Node {
            border_radius: BorderRadius::MAX,
            ..at(stand, size)
        },
    ));
    let edge = Vec2::splat(size + 12.0);
    map.spawn((
        MaterialNode(trails.add(Trail::around(edge, 2.8, 5.0, VERMILION))),
        at(stand, edge.x),
    ));
}

fn entry(list: &mut ChildSpawnerCommands, kit: &mut Kit, page: &Page, index: usize, thing: &Thing) {
    let ground = kit.paint(Brush::Dab, Color::NONE);
    let (words, tint) = if thing.done {
        (ON_PAPER_DIM, ON_PAPER_DIM)
    } else {
        (ON_PAPER, Ground::Paper.tint(thing.colour))
    };
    list.spawn((
        Entry(index),
        Action::Go(index),
        Interaction::default(),
        ground,
        Tone(Color::NONE),
        Node {
            width: Val::Px(page.row.x),
            height: Val::Px(page.row.y),
            padding: UiRect::left(Val::Px(12.0)),
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            flex_shrink: 0.0,
            ..default()
        },
    ))
    .with_children(|row| {
        row.spawn(Node {
            width: Val::Px(26.0),
            height: Val::Px(26.0),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|mark| {
            mark.spawn((
                kit.icon(thing.icon, 26.0, tint),
                Written(index, tint),
                Tone(tint),
            ));
            if thing.done {
                tick(mark, kit, 22.0);
            }
        });
        row.spawn((
            kit.words(thing.name, 19.0, words),
            TextLayout::no_wrap(),
            Written(index, words),
            Tone(words),
        ));
    });
}

/// Brings the line that is looked at forward, and its spot on the map.
pub fn look(
    time: Res<Time>,
    looking: Res<Looking>,
    mut vignettes: ResMut<Assets<Vignette>>,
    mut entries: Query<(&Entry, &mut Tone), Without<Written>>,
    mut written: Query<(&Written, &mut Tone), Without<Entry>>,
    mut spots: Query<(&mut Spot, &mut UiTransform, &MaterialNode<Vignette>)>,
) {
    for (entry, mut tone) in &mut entries {
        let chosen = looking.0 == Some(entry.0);
        tone.set_if_neq(Tone(if chosen { VERMILION } else { Color::NONE }));
    }
    for (written, mut tone) in &mut written {
        let chosen = looking.0 == Some(written.0);
        tone.set_if_neq(Tone(if chosen { TEXT } else { written.1 }));
    }
    let by = 1.0 - (-time.delta_secs() * 16.0).exp();
    for (mut spot, mut form, ink) in &mut spots {
        let chosen = looking.0 == Some(spot.index);
        let (size, colour) = if chosen {
            (1.3, VERMILION)
        } else {
            (1.0, spot.rest)
        };
        if (size - form.scale.x).abs() > 0.004 {
            form.scale = Vec2::splat(form.scale.x.lerp(size, by));
            spot.now = spot.now.mix(&colour, by);
            if let Some(mut ink) = vignettes.get_mut(&ink.0) {
                ink.tint(spot.now);
            }
        }
    }
}

const GROW: f32 = 0.34;

/// Lets the painting grow out of the small one, and go back into it.
pub fn grow(
    time: Res<Time>,
    mut commands: Commands,
    mut leaves: Query<(Entity, &mut ImageNode), With<Leaf>>,
    mut maps: Query<(Entity, &mut Growing, &mut UiTransform)>,
) {
    for (entity, mut growing, mut form) in &mut maps {
        growing.age += time.delta_secs() * if growing.away { -1.4 } else { 1.0 };
        let far = EaseFunction::CubicOut.sample_clamped(growing.age / GROW);
        let offset = growing.offset * (1.0 - far);
        form.translation = Val2::px(offset.x, offset.y);
        form.scale = growing.scale.lerp(Vec2::ONE, far);
        for (leaf, mut paper) in &mut leaves {
            paper
                .color
                .set_alpha((growing.age / GROW * 1.6).clamp(0.0, 1.0));
            if growing.away && growing.age <= 0.0 {
                commands.entity(leaf).despawn();
            }
        }
        if !growing.away && growing.age >= GROW {
            commands.entity(entity).remove::<Growing>();
        }
    }
}

/// Sends the painting back into the small one; the words beside it go at once.
pub fn shrink(
    commands: &mut Commands,
    plan: &Plan,
    leaf: Entity,
    parts: &Children,
    maps: &Query<(), With<Large>>,
    small: Rect,
) {
    let map = Page::new(plan).map;
    commands.entity(leaf).remove::<Interaction>();
    for part in parts.iter() {
        if maps.contains(part) {
            commands.entity(part).insert(Growing {
                offset: small.center() - map.center(),
                scale: small.size() / map.size(),
                age: GROW,
                away: true,
            });
        } else {
            commands.entity(part).despawn();
        }
    }
}
