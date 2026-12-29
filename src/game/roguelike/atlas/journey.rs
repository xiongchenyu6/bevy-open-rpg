//! The journey as somebody painted it who went along: in colour as far as the party has come.

use bevy::{ecs::system::SystemParam, prelude::*};

use super::super::{CHAPTER_CLEAR_REWARDS, CHAPTERS, JOURNEY_BEATS, RunState, stages::stage_at};
use super::{
    Action, OnPaper, Roll, View, covering,
    paint::{Land, Trail, Vignette},
    plan::{Plan, stages},
};
use crate::game::ui::{ON_PAPER, ON_PAPER_DIM, PAPER, Tooltip, VERMILION, ink::Kit};

/// The long painting that is rolled behind the edges of the scroll.
#[derive(Component)]
pub struct Painting;

/// A stroke that is still being drawn.
#[derive(Component)]
pub struct Drawing {
    wait: f32,
    secs: f32,
}

/// The small painting of a place; it comes a little closer when it is looked at.
#[derive(Component)]
pub struct Pictured;

pub fn swell(time: Res<Time>, mut places: Query<(&Interaction, &mut UiTransform), With<Pictured>>) {
    let by = 1.0 - (-time.delta_secs() * 14.0).exp();
    for (interaction, mut form) in &mut places {
        let size = if *interaction == Interaction::None {
            1.0
        } else {
            1.06
        };
        if (size - form.scale.x).abs() > 0.001 {
            form.scale = Vec2::splat(form.scale.x.lerp(size, by));
        }
    }
}

/// What the painting is made with.
#[derive(SystemParam)]
pub struct Paints<'w> {
    pub trails: ResMut<'w, Assets<Trail>>,
    pub lands: ResMut<'w, Assets<Land>>,
    pub vignettes: ResMut<'w, Assets<Vignette>>,
}

/// The paper of the scroll.
pub const SHEET: Color = Color::srgb(0.898, 0.863, 0.753);

/// The country along the way, painted by tools/atlas/scenes.py, and what is seen of it from afar.
const BEYOND: &str = "beyond";
pub const COUNTRY: [&str; 8] = [
    "yuhang", "moon", "suzhou", "baihe", "capital", "south", "ruins", "abyss",
];

/// Every letter below the last.
fn downwards(text: &str) -> String {
    let letters: Vec<String> = text.chars().map(String::from).collect();
    letters.join("\n")
}

/// Letters below each other around `middle`; returns the room they take.
pub fn column(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    text: &str,
    size: f32,
    colour: Color,
    middle: Vec2,
) -> Rect {
    const LINE: f32 = 1.06;
    let count = text.chars().count() as f32;
    let room = Rect::from_center_size(middle, Vec2::new(size * 1.12, size * LINE * count));
    parent.spawn((
        kit.title(downwards(text), size, colour),
        bevy::text::LineHeight::RelativeToFont(LINE),
        TextLayout::justify(Justify::Center).with_no_wrap(),
        covering(room, Vec2::ZERO),
    ));
    room
}

/// Where the picture of the present place shows on the paper.
pub fn present(plan: &Plan, run: &RunState, rolled: f32) -> Rect {
    let middle = plan.spot((run.chapter, run.stage), true);
    let edge = if plan.upright {
        Vec2::new(0.0, rolled)
    } else {
        Vec2::new(plan.length() - plan.window() - rolled, 0.0)
    };
    Rect::from_center_size(middle - edge, plan.here)
}

/// Every chapter by its number: stamped when it is done, faint when nobody has been there.
pub fn seals(
    row: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    trails: &mut Assets<Trail>,
    plan: &Plan,
    run: &RunState,
) {
    let high = plan.press();
    let side = high * 0.76;
    // read from the right, like the scroll
    let order: Vec<usize> = if plan.upright {
        (0..CHAPTERS.len()).collect()
    } else {
        (0..CHAPTERS.len()).rev().collect()
    };
    for chapter in order {
        let (number, name) = CHAPTERS[chapter]
            .title
            .split_once(" · ")
            .unwrap_or_default();
        let done = run.chapter_seals.contains(&chapter);
        let known = chapter <= run.chapter + 1;
        // "第四卷" is "四", "终卷" is "终"
        let sign = number.trim_start_matches('第').chars().next();
        let mut cell = row.spawn(Node {
            width: Val::Px(high * 0.92),
            height: Val::Px(high),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        });
        if known {
            cell.insert((
                Action::Chapter(chapter),
                Interaction::default(),
                Tooltip(name.into()),
            ));
        }
        let here = chapter == run.chapter;
        let (stamp, ink) = if done {
            (Color::WHITE, PAPER)
        } else if here {
            (Color::NONE, PAPER)
        } else {
            (Color::NONE, PAPER.with_alpha(0.42))
        };
        cell.with_children(|cell| {
            if here {
                // the same ring as around the place on the map
                let size = Vec2::splat(high * 0.96);
                cell.spawn((
                    MaterialNode(trails.add(Trail::around(size, 2.6, 4.0, VERMILION))),
                    covering(
                        Rect::from_center_size(Vec2::new(high * 0.46, high * 0.5), size),
                        Vec2::ZERO,
                    ),
                ));
            }
            cell.spawn((
                ImageNode::new(kit.assets.load("ui/paper/seal.webp")).with_color(stamp),
                Node {
                    width: Val::Px(side),
                    height: Val::Px(side),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_child(kit.title(
                sign.map(String::from).unwrap_or_default(),
                side * if here && !done { 0.64 } else { 0.72 },
                ink,
            ));
        });
    }
}

pub fn paint(
    silk: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    paints: &mut Paints,
    plan: &Plan,
    run: &RunState,
    fresh: bool,
) {
    let now = (run.chapter, run.stage);
    let size = plan.size();
    let at = plan.centred(plan.along(now));
    silk.spawn(Node {
        overflow: Overflow::clip(),
        ..covering(plan.paper, plan.silk.min)
    })
    .with_children(|window| {
        window
            .spawn((
                Painting,
                Roll { at, ..default() },
                UiTransform::default(),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    top: Val::Px(0.0),
                    left: if plan.upright {
                        Val::Px(0.0)
                    } else {
                        Val::Auto
                    },
                    right: if plan.upright {
                        Val::Auto
                    } else {
                        Val::Px(0.0)
                    },
                    ..default()
                },
            ))
            .with_children(|painting| fill(painting, kit, paints, plan, run, fresh));
    });
}

fn fill(
    painting: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    paints: &mut Paints,
    plan: &Plan,
    run: &RunState,
    fresh: bool,
) {
    let now = (run.chapter, run.stage);
    for (index, name) in COUNTRY.iter().enumerate() {
        let known = index.min(CHAPTERS.len() - 1) <= run.chapter + 1;
        let name = if known { *name } else { BEYOND };
        let lands = &mut paints.lands;
        country(painting, kit, lands, plan, (index, name), now, fresh);
    }
    let all: Vec<_> = stages().collect();
    for (i, pair) in all.windows(2).enumerate() {
        let been = pair[1] <= now;
        let ends = [pair[0], pair[1]].map(|stage| plan.spot(stage, stage == now));
        let (half, dash, colour) = if been {
            (3.6, 0.0, VERMILION)
        } else {
            (2.4, 17.0, ON_PAPER_DIM.with_alpha(0.62))
        };
        let (rect, trail) = Trail::along(
            plan.way(ends[0], ends[1]),
            half,
            dash,
            i as f32 * 3.7,
            colour,
        );
        // the paintings hide where it arrives, thin blots would not
        let short = |stage| {
            let size = if stage == now { plan.here } else { plan.place };
            size.min_element() * if stage > now { 0.44 } else { 0.40 }
        };
        let mut trail = trail
            .clear(SHEET.with_alpha(if been { 0.72 } else { 0.5 }))
            .shortened(short(pair[0]), short(pair[1]));
        let last = pair[1] == now && fresh;
        if last {
            trail.draw(0.0);
        }
        let mut line = painting.spawn((
            MaterialNode(paints.trails.add(trail)),
            covering(rect, Vec2::ZERO),
        ));
        if last {
            line.insert(Drawing {
                wait: 0.12,
                secs: 0.28,
            });
        }
    }
    frontispiece(painting, kit, plan);
    for (chapter, _) in CHAPTERS.iter().enumerate() {
        heading(painting, kit, plan, run, chapter);
    }
    for stage in all {
        place(painting, kit, paints, plan, stage, now, fresh);
    }
}

/// How much of a stretch of country is in colour, and how softly the colour ends.
fn coloured(plan: &Plan, index: usize, now: (usize, usize)) -> (f32, f32) {
    let (rect, lap) = plan.country(index);
    let length = if plan.upright {
        rect.height()
    } else {
        rect.width()
    };
    let end = stages().last() == Some(now);
    let from = plan.begins(index.min(CHAPTERS.len() - 1));
    let from = if index < CHAPTERS.len() {
        from - lap * length * 0.5
    } else {
        plan.length() - length
    };
    let soft = plan.step() * 1.1 / length;
    let at = (plan.along(now) + plan.step() * 0.62 - from) / length;
    (if end { 2.0 } else { at }, soft)
}

/// A stretch of country: in colour as far as the party has come, ahead of it only sketched.
fn country(
    painting: &mut ChildSpawnerCommands,
    kit: &Kit,
    lands: &mut Assets<Land>,
    plan: &Plan,
    (index, name): (usize, &str),
    now: (usize, usize),
    fresh: bool,
) {
    let (rect, lap) = plan.country(index);
    let (end, ahead) = if plan.upright {
        ("_up", Vec2::Y)
    } else {
        ("", Vec2::NEG_X)
    };
    let last = index + 1 == COUNTRY.len();
    let (start, stop) = (lap, if last { 0.06 } else { lap });
    let fade = if plan.upright {
        Vec4::new(0.0, start, 0.0, stop)
    } else {
        Vec4::new(stop, 0.0, start, 0.0)
    };
    let mut cut = plan.cut();
    if name == BEYOND && index % 2 == 1 {
        // the same ridges, the other way round
        (cut.min.x, cut.max.x) = (cut.max.x, cut.min.x);
    }
    let mut land = Land::new(
        kit.assets.load(format!("ui/atlas/{name}{end}.webp")),
        cut,
        fade,
        [SHEET, ON_PAPER_DIM.with_alpha(0.42)],
        ahead,
    );
    let (at, soft) = coloured(plan, index, now);
    // the colour comes with the last step of the way
    let from = if fresh {
        at - plan.step() / rect.size().dot(ahead.abs())
    } else {
        at
    };
    land.paint_to(from, soft);
    let mut node = painting.spawn((MaterialNode(lands.add(land)), covering(rect, Vec2::ZERO)));
    if fresh && at > -soft && from < 1.0 + soft {
        node.insert(Colouring {
            from,
            to: at,
            soft,
            age: -0.10,
        });
    }
}

/// Country that takes on colour.
#[derive(Component)]
pub struct Colouring {
    from: f32,
    to: f32,
    soft: f32,
    age: f32,
}

/// What stands at the beginning of the scroll: its title and a seal.
fn frontispiece(painting: &mut ChildSpawnerCommands, kit: &mut Kit, plan: &Plan) {
    const TITLE: &str = "御剑行旅图";
    let along = plan.begins(0) * 0.46;
    let (side, middle) = if plan.upright {
        // across the top, for the way downwards is needed for the journey
        let letters = 46.0;
        let long = letters * TITLE.chars().count() as f32;
        let room = Rect::from_center_size(
            Vec2::new(plan.breadth() * 0.46, along + 8.0),
            Vec2::new(long, letters * 1.2),
        );
        painting.spawn((
            kit.title(TITLE, letters, ON_PAPER),
            TextLayout::justify(Justify::Center).with_no_wrap(),
            covering(room, Vec2::ZERO),
        ));
        let side = letters * 0.86;
        (
            side,
            Vec2::new(room.max.x + side * 0.72, room.center().y + 3.0),
        )
    } else {
        let letters = plan.letters[2] * 1.3;
        let middle = plan.point(along, plan.breadth() * 0.47);
        let room = column(painting, kit, TITLE, letters, ON_PAPER, middle);
        let side = letters * 0.84;
        (
            side,
            Vec2::new(room.min.x - side * 0.8, room.max.y - side * 0.5),
        )
    };
    stamp(painting, kit, "万里同行", side, middle, 1.5);
}

/// The name of a chapter, with its seal below when it is done.
fn heading(
    painting: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    plan: &Plan,
    run: &RunState,
    chapter: usize,
) {
    if chapter > run.chapter + 1 {
        return;
    }
    let ahead = chapter > run.chapter;
    let colour = if ahead {
        ON_PAPER_DIM.with_alpha(0.38)
    } else {
        ON_PAPER
    };
    let (number, name) = CHAPTERS[chapter]
        .title
        .split_once(" · ")
        .unwrap_or(("", CHAPTERS[chapter].title));
    let letters = plan.letters[2];
    let along = plan.heading(chapter);
    let high = letters * 1.06 * name.chars().count() as f32;
    let middle = if plan.upright {
        Vec2::new(plan.breadth() * 0.68, along - 12.0)
    } else {
        plan.point(along, plan.breadth() * 0.045 + high * 0.5)
    };
    let room = column(painting, kit, name, letters, colour, middle);
    let small = letters * 0.40;
    column(
        painting,
        kit,
        number,
        small,
        if ahead { colour } else { ON_PAPER_DIM },
        Vec2::new(room.max.x + small * 0.9, room.min.y + small * 2.0),
    );
    if run.chapter_seals.contains(&chapter) {
        let side = letters * 1.18;
        let middle = if plan.upright {
            Vec2::new(room.max.x + side * 0.66, room.max.y - side * 0.5)
        } else {
            Vec2::new(middle.x, room.max.y + side * 0.62)
        };
        seal(painting, kit, chapter, side, middle);
    }
}

/// The impression of a chapter's seal: its first four characters.
fn seal(parent: &mut ChildSpawnerCommands, kit: &mut Kit, chapter: usize, side: f32, middle: Vec2) {
    let reward = &CHAPTER_CLEAR_REWARDS[chapter];
    let turn = (chapter as f32 * 2.3).sin() * 3.0;
    stamp(parent, kit, reward.seal, side, middle, turn).insert((
        Interaction::default(),
        Tooltip(format!("{}。{}", reward.seal, reward.line).into()),
    ));
}

/// A square seal with four characters, read from the right, a little askew.
fn stamp<'a>(
    parent: &'a mut ChildSpawnerCommands,
    kit: &mut Kit,
    text: &str,
    side: f32,
    middle: Vec2,
    turn: f32,
) -> EntityCommands<'a> {
    let c: Vec<char> = text.chars().collect();
    let text = format!("{}{}\n{}{}", c[2], c[0], c[3], c[1]);
    let mut stamp = parent.spawn((
        ImageNode::new(kit.assets.load("ui/paper/seal.webp")),
        UiTransform::from_rotation(Rot2::degrees(turn)),
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..covering(
                Rect::from_center_size(middle, Vec2::splat(side)),
                Vec2::ZERO,
            )
        },
    ));
    stamp.with_child((
        kit.title(text, side * 0.40, PAPER),
        bevy::text::LineHeight::RelativeToFont(1.0),
        TextLayout::justify(Justify::Center).with_no_wrap(),
    ));
    stamp
}

fn place(
    painting: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    paints: &mut Paints,
    plan: &Plan,
    stage: (usize, usize),
    now: (usize, usize),
    fresh: bool,
) {
    let here = stage == now;
    let middle = plan.spot(stage, here);
    let size = if here { plan.here } else { plan.place };
    let room = covering(Rect::from_center_size(middle, size), Vec2::ZERO);
    let seed = (stage.0 * 11 + stage.1) as f32;
    if stage > now {
        // only a drop of thin ink fell where it will be
        let ink = ON_PAPER_DIM.with_alpha(0.34);
        let size = size * Vec2::new(0.56, 0.62);
        painting.spawn((
            MaterialNode(paints.vignettes.add(Vignette::blot(size, seed, ink))),
            covering(Rect::from_center_size(middle, size), Vec2::ZERO),
        ));
        return;
    }
    // shows until the painting is there
    let blot = Vignette::blot(size, seed, ON_PAPER_DIM.with_alpha(0.5));
    painting.spawn((MaterialNode(paints.vignettes.add(blot)), room.clone()));
    let beat = &JOURNEY_BEATS[stage.0][stage.1];
    let at = stage_at(stage.0, stage.1);
    let picture = kit.assets.load(format!(
        "places/{}/{}.small.webp",
        at.place, at.mood.picture
    ));
    let mut place = painting.spawn((
        MaterialNode(
            paints
                .vignettes
                .add(Vignette::painting(picture, size, 5.0, seed)),
        ),
        room,
        UiTransform::default(),
        Pictured,
        Interaction::default(),
        Tooltip(format!("{}。{}", beat.place, beat.objective).into()),
    ));
    if here {
        place.insert((OnPaper, Action::Open(View::Here)));
    }
    let letters = plan.letters[usize::from(here)];
    let ring = plan.ring();
    let reach = if here { ring.x * 0.5 } else { size.x * 0.5 } + letters * 0.72;
    // beside the picture, on the side where there is more paper
    let side = if plan.upright && middle.x < plan.breadth() * 0.5 {
        reach
    } else {
        -reach
    };
    // on a hanging scroll the next piece of country comes close below
    let lift = if plan.upright && here { -12.0 } else { 0.0 };
    let middle_of_name = middle + Vec2::new(side, lift);
    let high = letters * 1.06 * beat.title.chars().count() as f32;
    let mist = Vec2::new(letters * 2.6, high + letters * 1.6);
    painting.spawn((
        MaterialNode(paints.vignettes.add(Vignette::mist(
            mist,
            seed + 0.5,
            SHEET.with_alpha(0.74),
        ))),
        covering(Rect::from_center_size(middle_of_name, mist), Vec2::ZERO),
    ));
    column(painting, kit, beat.title, letters, ON_PAPER, middle_of_name);
    if !here {
        return;
    }
    let mut circle = Trail::around(ring, 4.6, 2.0, VERMILION).clear(SHEET.with_alpha(0.72));
    if fresh {
        circle.draw(0.0);
    }
    let mut circle = painting.spawn((
        MaterialNode(paints.trails.add(circle)),
        covering(Rect::from_center_size(middle, ring), Vec2::ZERO),
    ));
    if fresh {
        circle.insert(Drawing {
            wait: 0.24,
            secs: 0.36,
        });
    }
    // the hero stands at the foot of the ring, away from the name
    let face = 62.0_f32.min(plan.here.y * 0.5);
    let mut stand = middle + Vec2::new(-side.signum() * ring.x * 0.40, ring.y * 0.36);
    if plan.upright {
        let edge = face * 0.5 + 14.0;
        stand.x = stand.x.clamp(edge, plan.breadth() - edge);
    }
    painting.spawn((
        ImageNode::new(kit.assets.load("faces/hero.webp")),
        Node {
            border_radius: BorderRadius::MAX,
            ..covering(Rect::from_center_size(stand, Vec2::splat(face)), Vec2::ZERO)
        },
    ));
    let edge = Vec2::splat(face + 14.0);
    painting.spawn((
        MaterialNode(paints.trails.add(Trail::around(edge, 3.0, 5.0, VERMILION))),
        covering(Rect::from_center_size(stand, edge), Vec2::ZERO),
    ));
}

/// Draws the last stretch of the way and the ring around the present place, and lets the country
/// take on colour as far as there.
pub fn draw(
    time: Res<Time>,
    mut commands: Commands,
    mut paints: Paints,
    mut strokes: Query<(Entity, &mut Drawing, &MaterialNode<Trail>)>,
    mut lands: Query<(Entity, &mut Colouring, &MaterialNode<Land>)>,
) {
    for (entity, mut stroke, node) in &mut strokes {
        stroke.wait -= time.delta_secs();
        if stroke.wait > 0.0 {
            continue;
        }
        let far = (-stroke.wait / stroke.secs).min(1.0);
        if let Some(mut trail) = paints.trails.get_mut(&node.0) {
            trail.draw(EaseFunction::SineInOut.sample_clamped(far));
        }
        if far >= 1.0 {
            commands.entity(entity).remove::<Drawing>();
        }
    }
    for (entity, mut colour, node) in &mut lands {
        colour.age += time.delta_secs();
        let far = EaseFunction::SineInOut.sample_clamped(colour.age / 0.45);
        if let Some(mut land) = paints.lands.get_mut(&node.0) {
            land.paint_to(colour.from.lerp(colour.to, far), colour.soft);
        }
        if far >= 1.0 {
            commands.entity(entity).remove::<Colouring>();
        }
    }
}
