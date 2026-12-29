//! How a life ends. A victory is told on a handscroll: its picture, its story and what this life was.
//! A defeat is one quiet picture with a way back in.

use bevy::{prelude::*, text::LineHeight};

use super::{
    RunOutcome, RunState,
    cast::OnStage,
    content::{self, Ending},
    narrative::{Gain, NarrativeKind, NarrativeRecord},
};
use crate::game::{
    InteractiveInputState,
    core::{Intent, PlayerStats},
    state::AppState,
    ui::{
        Canvas, INK, NOT_YET, ON_PAPER, PAPER, TEXT, Tooltip, VERMILION,
        ink::{Brush, Drawn, Kit, Paint, Tone},
        pieces::{self, Ground, STAMPED},
        unroll::{self, Unroll, Way},
        vista::{Canvases, Scene, Vista, settled},
    },
    world::{Person, PlaceCamera},
};

pub struct EndingPlugin;

impl Plugin for EndingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Telling>()
            .add_systems(OnEnter(AppState::Ending), begin)
            .add_systems(
                Update,
                (
                    pass,
                    (listen, tell_victory)
                        .chain()
                        .run_if(not(resource_exists::<Farewell>)),
                    (choose, tell_defeat, close_ink)
                        .chain()
                        .run_if(resource_exists::<Farewell>),
                    appear,
                    unroll::move_rollers,
                )
                    .chain()
                    .run_if(in_state(AppState::Ending)),
            )
            .add_systems(OnExit(AppState::Ending), |mut commands: Commands| {
                commands.remove_resource::<Farewell>();
            });
    }
}

fn victory(run: &RunState) -> Option<&'static Ending> {
    match run.outcome {
        Some(RunOutcome::VictoryLove) => Some(&content::ENDING_LOVE),
        Some(RunOutcome::VictoryResolve) => Some(&content::ENDING_RESOLVE),
        Some(RunOutcome::VictoryBoth) => Some(&content::ENDING_BOTH),
        _ => None,
    }
}

/// How much has been told.
#[derive(Resource, Debug, Default)]
struct Telling {
    secs: f32,
    /// When everything on the page is there.
    done: f32,
    /// Everything that is missing comes at once, this many times as fast.
    haste: f32,
    page: usize,
    pages: usize,
}

/// Seconds in which the rest appears once the reader does not want to wait.
const HURRY: f32 = 0.22;

impl Telling {
    fn pass(&mut self, secs: f32) {
        self.secs += secs * self.haste.max(1.0);
        if self.secs >= self.done {
            self.haste = 0.0;
        }
    }

    /// The first press shows all there is, the next one turns the page. Returns whether it was the
    /// last one.
    fn press(&mut self) -> bool {
        if self.haste > 0.0 || self.secs < NOT_YET {
            return false;
        }
        if self.secs < self.done {
            self.haste = (self.done - self.secs) / HURRY;
            return false;
        }
        if self.page + 1 < self.pages {
            self.page += 1;
            return false;
        }
        true
    }
}

/// Appears at a moment of the telling.
#[derive(Component, Clone, Copy, Debug)]
struct Told {
    at: f32,
    secs: f32,
}

impl Told {
    fn at(at: f32) -> Self {
        Self { at, secs: 0.55 }
    }

    fn seen(&self, now: f32) -> f32 {
        ((now - self.at) / self.secs).clamp(0.0, 1.0)
    }
}

#[derive(Component)]
struct EndingRoot;

/// The part of the paper that changes when the page is turned.
#[derive(Component)]
struct PageOf(&'static Ending);

/// Bobs when everything has been read.
#[derive(Component)]
struct Cue;

fn begin(
    mut commands: Commands,
    mut telling: ResMut<Telling>,
    run: Option<Res<RunState>>,
    assets: Res<AssetServer>,
    mut next: ResMut<NextState<AppState>>,
) {
    *telling = Telling::default();
    let Some(run) = run else {
        next.set(AppState::Title);
        return;
    };
    if victory(&run).is_none() {
        commands.insert_resource(Farewell {
            files: Canvases::load(&assets, content::ENDING_DEFEAT.picture),
            ready: false,
            ink: 0.0,
            chosen: 0,
        });
    }
}

fn pass(time: Res<Time>, mut telling: ResMut<Telling>) {
    telling.pass(time.delta_secs().min(0.05));
}

fn listen(
    mut commands: Commands,
    mut intent: ResMut<Intent>,
    mut telling: ResMut<Telling>,
    mut next: ResMut<NextState<AppState>>,
    paper: Query<&Interaction, (With<EndingRoot>, Changed<Interaction>)>,
) {
    let pressed = paper.iter().any(|i| *i == Interaction::Pressed);
    let on = pressed || intent.confirm || intent.cancel;
    intent.clear();
    if on && telling.press() {
        commands.remove_resource::<RunState>();
        next.set(AppState::Title);
    }
}

/// Where things are for the size of the screen, measured from the corner of the paper.
#[derive(Debug)]
struct Layout {
    way: Way,
    scroll: Rect,
    picture: Rect,
    /// Name and story.
    story: Rect,
    /// What this life was. On a small screen it takes the place of the story when the page is turned.
    life: Rect,
    pages: usize,
    name: f32,
    /// A decision has its words below its title instead of beside it.
    below: bool,
}

/// Width of an ending's picture in heights.
const WIDE: f32 = 1344.0 / 768.0;
/// How far its painted edge lies inside its node, in parts of the node.
const EDGE: Vec2 = Vec2::new(0.055, 0.05);
/// Beyond this part of the node the brush has thrown drops, which would lie among the writing.
const DROPS: Vec2 = Vec2::new(0.965, 0.978);

fn layout(canvas: &Canvas) -> Layout {
    let Vec2 { x: w, y: h } = canvas.0;
    let upright = h > w;
    let short = canvas.short();
    let size = if upright {
        Vec2::new((w - 8.0).min(700.0), (h - 16.0).min(1180.0))
    } else {
        Vec2::new((w - 14.0).min(1360.0), (h - 14.0).min(760.0))
    };
    let way = if upright {
        Way::Down { silk: 0.42 }
    } else {
        Way::Apart
    };
    let paper = unroll::paper(way, size);
    let edge = if upright || short {
        Vec2::new(14.0, 12.0)
    } else {
        Vec2::new(30.0, 18.0)
    };
    let room = Rect::from_corners(Vec2::ZERO, paper.size() - edge * 2.0);
    let moved = |area: Rect| Rect::from_corners(area.min + edge, area.max + edge);
    let scroll = Rect::from_center_size(canvas.0 * 0.5, size);
    if upright {
        let picture = Rect::new(0.0, 0.0, room.max.x, room.max.x / WIDE);
        let below = Rect::new(0.0, picture.max.y + 14.0, room.max.x, room.max.y);
        return Layout {
            way,
            scroll,
            picture: moved(picture),
            story: moved(below),
            life: moved(below),
            pages: 2,
            name: 56.0,
            below: true,
        };
    }
    let share = if short { 0.44 } else { 0.49 };
    let wide = room.max.x * share;
    let picture = Rect::new(0.0, 0.0, wide, wide / WIDE);
    let story = Rect::new(wide + 32.0, 0.0, room.max.x, room.max.y);
    Layout {
        way,
        scroll,
        picture: moved(picture),
        story: moved(story),
        life: moved(if short {
            story
        } else {
            Rect::new(0.0, picture.max.y + 14.0, wide, room.max.y)
        }),
        pages: if short { 2 } else { 1 },
        name: if short { 44.0 } else { 60.0 },
        below: false,
    }
}

/// The scroll is open after this many seconds; the picture is painted while it opens.
const OPEN: f32 = 0.60;
const PAINTED: f32 = 0.35;

#[allow(clippy::too_many_arguments)]
fn tell_victory(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    run: Option<Res<RunState>>,
    mut telling: ResMut<Telling>,
    roots: Query<Entity, With<EndingRoot>>,
    pages: Query<(Entity, &PageOf)>,
    mut painted: Local<Option<(Canvas, usize)>>,
    people: Query<(&Person, &Transform), With<OnStage>>,
    mut cameras: Query<&mut PlaceCamera>,
) {
    let Some(run) = run else { return };
    let Some(ending) = victory(&run) else { return };
    let before = painted.filter(|_| !roots.is_empty());
    *painted = Some((*canvas, telling.page));
    let at = layout(&canvas);
    if before.is_some_and(|(shape, _)| shape == *canvas) {
        if before.is_some_and(|(_, page)| page != telling.page) {
            for (page, of) in &pages {
                let mut page = commands.entity(page);
                page.despawn_children().with_children(|page| {
                    write_page(page, &mut kit, &at, of.0, &run, &mut telling);
                });
            }
        }
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    telling.pages = at.pages;
    telling.page = telling.page.min(at.pages - 1);
    let first = before.is_none();
    // the hero stands behind the scroll, not half beside it
    if let Some((_, hero)) = people.iter().find(|(person, _)| person.model == "hero") {
        for mut camera in &mut cameras {
            camera.target = hero.translation;
        }
    }
    let shade = kit.flood(INK.with_alpha(0.78), if first { 0.0 } else { 1.0 });
    commands
        .spawn((
            EndingRoot,
            Button,
            DespawnOnExit(AppState::Ending),
            unroll::node(Rect::from_corners(Vec2::ZERO, canvas.0)),
        ))
        .with_children(|root| {
            let mut shade = root.spawn((
                shade,
                unroll::node(Rect::from_corners(Vec2::ZERO, canvas.0)),
            ));
            if first {
                shade.insert(Drawn::after(0.0, 0.5));
            }
            let mut slot = root.spawn(unroll::node(at.scroll));
            let mut scroll = None;
            slot.with_children(|slot| {
                scroll = Some(unroll::unroll(
                    slot,
                    &mut kit,
                    at.way,
                    at.scroll.size(),
                    |window, kit| write_sheet(window, kit, &at, ending, &run, &mut telling),
                ));
            });
            slot.insert(scroll.expect("the slot was filled"));
        });
}

fn write_sheet(
    window: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    ending: &'static Ending,
    run: &RunState,
    telling: &mut Telling,
) -> Entity {
    let size = at.scroll.size();
    let paper = unroll::paper(at.way, size);
    let picture = kit.washed(kit.assets.load(ending.picture));
    window
        .spawn((unroll::sheet(kit, at.way, size), unroll::node(paper)))
        .with_children(|sheet| {
            sheet.spawn(unroll::node(paper)).with_children(|paper| {
                let bled = at.picture.size() * EDGE;
                let around = Rect::from_corners(at.picture.min - bled, at.picture.max + bled);
                paper
                    .spawn(Node {
                        overflow: Overflow::clip(),
                        ..unroll::node(Rect::from_corners(
                            around.min,
                            around.min + around.size() * DROPS,
                        ))
                    })
                    .with_child((
                        picture,
                        unroll::node(Rect::from_corners(Vec2::ZERO, around.size())),
                        Told {
                            at: PAINTED,
                            secs: 1.1,
                        },
                    ));
                paper
                    .spawn((
                        PageOf(ending),
                        unroll::node(Rect::from_corners(Vec2::ZERO, paper_size(at))),
                    ))
                    .with_children(|page| write_page(page, kit, at, ending, run, telling));
            });
        })
        .id()
}

fn paper_size(at: &Layout) -> Vec2 {
    unroll::paper(at.way, at.scroll.size()).size()
}

fn write_page(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    ending: &Ending,
    run: &RunState,
    telling: &mut Telling,
) {
    let mut now = if telling.page == 0 {
        OPEN + 0.15
    } else {
        telling.secs
    };
    // the echoes follow the story, or the decisions when these have a page of their own
    let echoes = run.side_story_echoes();
    if at.pages == 1 || telling.page == 0 {
        let echoes: &[&str] = if at.pages == 1 { &echoes } else { &[] };
        write_story(page, kit, at, ending, echoes, &mut now);
    }
    if at.pages == 1 || telling.page == 1 {
        let echoes: &[&str] = if at.pages == 1 { &[] } else { &echoes };
        write_life(page, kit, at, run, echoes, &mut now);
        write_seal(page, kit, at, ending, now);
        now += 0.5;
    }
    telling.done = now;
    page.spawn((
        Cue,
        Told::at(now),
        ImageNode::new(kit.assets.load("ui/icons/spirit.webp")).with_color(VERMILION),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(14.0),
            bottom: Val::Px(12.0),
            width: Val::Px(22.0),
            height: Val::Px(22.0),
            ..default()
        },
    ));
}

/// Letters read in a second, and the pause after a line.
const READING: f32 = 26.0;
const BREATH: f32 = 0.35;

/// Heights of a line of the story and of the gap after a paragraph, in sizes of its letters.
const LINE: f32 = 1.28;
const PARAGRAPH: f32 = 0.42;

/// The largest size at which the story and the echoes fit into their column, with whole phrases in a row.
fn story_size(at: &Layout, ending: &Ending, echoes: &[&str]) -> f32 {
    let room = at.story.size();
    let high = |text: &str, size: f32| pieces::rows(text, size, room.x) * size * LINE;
    let fits = |size: &f32| {
        let whole = |line: &&str| pieces::is_phrased(line, *size, room.x);
        let story: f32 = ending.lines.iter().map(|line| high(line, *size)).sum();
        let echoed: f32 = echoes.iter().map(|echo| high(echo, ECHO)).sum();
        let gaps = (ending.lines.len() + echoes.len() + 1) as f32 * size * PARAGRAPH;
        ending.lines.iter().all(whole) && at.name * 1.25 + story + echoed + gaps <= room.y
    };
    let sizes = (17..=23).rev().map(|size| size as f32);
    sizes.into_iter().find(fits).unwrap_or(17.0)
}

fn write_story(
    page: &mut ChildSpawnerCommands,
    kit: &Kit,
    at: &Layout,
    ending: &Ending,
    echoes: &[&str],
    now: &mut f32,
) {
    let text = story_size(at, ending, echoes);
    page.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(text * PARAGRAPH),
        ..unroll::node(at.story)
    })
    .with_children(|column| {
        column
            .spawn(Node {
                margin: UiRect::bottom(Val::Px(text * PARAGRAPH)),
                ..default()
            })
            .with_children(|name| {
                for letter in ending.name.chars() {
                    name.spawn((
                        kit.title(letter, at.name, ON_PAPER),
                        Told {
                            at: *now,
                            secs: 0.3,
                        },
                    ));
                    *now += 0.12;
                }
            });
        *now += 0.35;
        for line in ending.lines {
            column.spawn((
                kit.words(
                    pieces::phrased(line, text, at.story.width()),
                    text,
                    ON_PAPER,
                ),
                LineHeight::RelativeToFont(LINE),
                Told::at(*now),
            ));
            *now += line.chars().count() as f32 / READING + BREATH;
        }
        write_echoes(column, kit, at.story.width(), echoes, now);
    });
}

/// Size of an echo, and its ink, which has dried for a while.
const ECHO: f32 = 18.0;
const FADED: Color = Color::srgb(0.37, 0.31, 0.25);

/// What became of those the hero met on the way.
fn write_echoes(
    column: &mut ChildSpawnerCommands,
    kit: &Kit,
    room: f32,
    echoes: &[&str],
    now: &mut f32,
) {
    for echo in echoes {
        column.spawn((
            kit.words(pieces::phrased(echo, ECHO, room), ECHO, FADED),
            LineHeight::RelativeToFont(LINE),
            Told::at(*now),
        ));
        *now += 0.35;
    }
}

/// Sizes of the letters in which a life is told, and of the gap between two decisions.
#[derive(Clone, Copy, Debug)]
struct Hand {
    title: f32,
    text: f32,
    gap: f32,
    /// Width of the longest title, and what is left for the words of a decision.
    titles: f32,
    left: f32,
}

/// Line of a decision's words in sizes of its letters, and the gap below its title.
const DECISION: f32 = 1.25;
const BELOW_TITLE: f32 = 3.0;

impl Hand {
    /// Everything is written as large as it fits.
    fn of(at: &Layout, run: &RunState, decisions: &[&NarrativeRecord], echoes: &[&str]) -> Self {
        let room = at.life.size();
        let letters = decisions.iter().map(|r| r.title.chars().count());
        let letters = letters.max().unwrap_or(0) as f32;
        let hand = |text: f32| {
            let (title, gap) = if at.below { (1.45, 0.8) } else { (1.35, 0.5) };
            let titles = letters * text * title;
            let beside = if at.below { 0.0 } else { titles + APART };
            Self {
                title: text * title,
                text,
                gap: text * gap,
                titles,
                left: room.x - text * ICON - APART - beside,
            }
        };
        let figures: f32 = figures(run)
            .iter()
            .map(|(_, amount, _)| FIGURE * ICON + APART + pieces::width(amount, FIGURE) + 12.0)
            .sum();
        let figures = (figures / room.x).ceil() * FIGURE * 1.5;
        let echoed: f32 = echoes
            .iter()
            .map(|echo| pieces::rows(echo, ECHO, room.x) * ECHO * LINE)
            .sum();
        let fits = |hand: &Self| {
            let decided = decisions.iter().map(|record| {
                let title = hand.title * 1.2;
                let words = pieces::rows(&record.choice, hand.text, hand.left);
                let words = words * hand.text * DECISION;
                if at.below {
                    title + BELOW_TITLE + words
                } else {
                    title.max(words)
                }
            });
            let gaps = (decisions.len() + echoes.len()) as f32 * hand.gap;
            figures + decided.sum::<f32>() + echoed + gaps <= room.y
        };
        let mut hands = [20.0, 19.0, 18.0, 17.0].into_iter().map(hand);
        hands.find(fits).unwrap_or(hand(17.0))
    }
}

/// Icons in sizes of the letters beside them.
const ICON: f32 = 1.3;

/// Figures, decisions and echoes.
fn write_life(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    run: &RunState,
    echoes: &[&str],
    now: &mut f32,
) {
    let decisions = turning_points(&run.narrative_log);
    let hand = Hand::of(at, run, &decisions, echoes);
    page.spawn(Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(hand.gap),
        ..unroll::node(at.life)
    })
    .with_children(|column| {
        column
            .spawn(Node {
                justify_content: if at.below {
                    JustifyContent::SpaceBetween
                } else {
                    JustifyContent::Start
                },
                column_gap: Val::Px(if at.below { 12.0 } else { 24.0 }),
                row_gap: Val::Px(4.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            })
            .with_children(|row| {
                for (icon, amount, about) in figures(run) {
                    write_figure(row, kit, icon, amount, about, *now);
                    *now += 0.12;
                }
            });
        for record in decisions {
            write_decision(column, kit, at.below, hand, record, *now);
            *now += 0.35;
        }
        write_echoes(column, kit, at.life.width(), echoes, now);
    });
}

fn figures(run: &RunState) -> Vec<(&'static str, String, &'static str)> {
    let mut all = vec![
        ("time", spent(run.play_seconds), "一路走来的时光"),
        ("fight", run.fights_won.to_string(), "打赢的仗"),
        ("guide", run.route_contacts_helped.to_string(), "帮过的人"),
        ("puzzle", run.route_puzzles_solved.to_string(), "解开的机关"),
    ];
    if run.falls > 0 {
        all.push(("bell", run.falls.to_string(), "倒下后又被铃声唤醒"));
    }
    all
}

/// Size of a figure.
const FIGURE: f32 = 20.0;

/// Hours and minutes, the way one says them.
fn spent(secs: f32) -> String {
    let minutes = (secs.max(0.0) / 60.0).round() as u32;
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{} 分钟", m.max(1)),
        (h, 0) => format!("{h} 小时"),
        (h, m) => format!("{h} 小时 {m} 分"),
    }
}

fn write_figure(
    row: &mut ChildSpawnerCommands,
    kit: &Kit,
    icon: &str,
    amount: String,
    about: &'static str,
    at: f32,
) {
    row.spawn((
        Interaction::default(),
        Tooltip(about.into()),
        Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(7.0),
            ..default()
        },
    ))
    .with_children(|figure| {
        figure.spawn((kit.icon(icon, FIGURE * ICON, ON_PAPER), Told::at(at)));
        figure.spawn((kit.words(amount, FIGURE, ON_PAPER), Told::at(at)));
    });
}

/// The three decisions that weighed most, in the order they were taken.
fn turning_points(log: &[NarrativeRecord]) -> Vec<&NarrativeRecord> {
    let weight = |record: &NarrativeRecord| {
        let hearts: i32 = record
            .gains
            .iter()
            .map(|gain| match gain {
                Gain::Resolve(n) | Gain::Bond(n) => n.abs(),
                _ => 0,
            })
            .sum();
        hearts * 2 + i32::from(matches!(record.kind, NarrativeKind::Story(..)))
    };
    let mut order: Vec<usize> = (0..log.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse((weight(&log[*i]), *i)));
    let mut picked: Vec<usize> = Vec::new();
    // one of a chapter, unless there are not enough of them
    for any_chapter in [false, true] {
        for i in &order {
            let new = !picked.contains(i)
                && (any_chapter || picked.iter().all(|p| log[*p].chapter != log[*i].chapter));
            if new && picked.len() < 3 {
                picked.push(*i);
            }
        }
    }
    picked.sort_unstable();
    picked.into_iter().map(|i| &log[i]).collect()
}

/// Between the icon, the title and the words of a decision.
const APART: f32 = 9.0;

/// With its words `below` its title or beside it.
fn write_decision(
    column: &mut ChildSpawnerCommands,
    kit: &Kit,
    below: bool,
    hand: Hand,
    record: &NarrativeRecord,
    now: f32,
) {
    let align = if below {
        AlignItems::Start
    } else {
        AlignItems::Center
    };
    // which way the heart leaned
    let heart = |gain: &&Gain| matches!(gain, Gain::Resolve(_) | Gain::Bond(_));
    let leaning = record.gains.iter().find(heart);
    let leaning = leaning.map_or("story", |gain| gain.icon());
    column
        .spawn(Node {
            column_gap: Val::Px(APART),
            align_items: align,
            ..default()
        })
        .with_children(|row| {
            let ink = Ground::Paper.tint(VERMILION);
            row.spawn((kit.icon(leaning, hand.text * ICON, ink), Told::at(now)));
            row.spawn(Node {
                flex_direction: if below {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                align_items: align,
                column_gap: Val::Px(APART),
                row_gap: Val::Px(BELOW_TITLE),
                ..default()
            })
            .with_children(|words| {
                words
                    .spawn(Node {
                        width: Val::Px(hand.titles),
                        flex_shrink: 0.0,
                        ..default()
                    })
                    .with_child((
                        kit.title(record.title.clone(), hand.title, ON_PAPER),
                        TextLayout::no_wrap(),
                        Told::at(now),
                    ));
                let text = pieces::phrased(&record.choice, hand.text, hand.left);
                words.spawn((
                    kit.words(text, hand.text, ON_PAPER),
                    LineHeight::RelativeToFont(DECISION),
                    Told::at(now),
                ));
            });
        });
}

/// The seal of the ending over the lower corner of the picture.
fn write_seal(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    ending: &Ending,
    now: f32,
) {
    let side = (at.picture.height() * 0.30).clamp(64.0, 96.0);
    let middle = at.picture.max - Vec2::splat(side * 0.62);
    let area = Rect::from_center_size(middle, Vec2::splat(side));
    let drops = Told {
        at: now + STAMPED,
        secs: 0.10,
    };
    pieces::splash(page, kit, area, drops);
    page.spawn(unroll::node(area)).with_children(|place| {
        pieces::stamp(place, kit, ending.seal, side, sealed_at(now));
    });
}

/// The seal comes down at this moment of the telling.
#[derive(Component)]
struct SealAt(f32);

fn sealed_at(at: f32) -> impl Bundle {
    (SealAt(at), UiTransform::from_scale(Vec2::ZERO))
}

#[allow(clippy::type_complexity)]
fn appear(
    time: Res<Time>,
    telling: Res<Telling>,
    mut paints: ResMut<Assets<Paint>>,
    mut scrolls: Query<&mut Unroll>,
    painted: Query<(&Told, &MaterialNode<Paint>)>,
    mut texts: Query<(&Told, &mut TextColor)>,
    mut icons: Query<(&Told, &mut ImageNode, Option<&Cue>, &mut Node)>,
    mut seals: Query<(&SealAt, &mut UiTransform)>,
) {
    let now = telling.secs;
    for mut scroll in &mut scrolls {
        let open = EaseFunction::CubicInOut.sample_clamped(now / OPEN);
        if scroll.open != open {
            scroll.open = open;
        }
    }
    for (told, node) in &painted {
        if let Some(mut paint) = paints.get_mut(&node.0) {
            paint.spread(told.seen(now));
        }
    }
    for (told, mut text) in &mut texts {
        let seen = told.seen(now);
        if text.0.alpha() != seen {
            text.0.set_alpha(seen);
        }
    }
    for (told, mut icon, cue, mut node) in &mut icons {
        let seen = told.seen(now);
        if icon.color.alpha() != seen {
            icon.color.set_alpha(seen);
        }
        if cue.is_some() && seen > 0.0 {
            node.bottom = Val::Px(12.0 + 5.0 * (time.elapsed_secs() * 3.4).sin().abs());
        }
    }
    for (seal, mut form) in &mut seals {
        *form = pieces::pressing(now - seal.0);
    }
}

/// The quiet picture after a defeat.
#[derive(Resource)]
struct Farewell {
    files: Canvases,
    ready: bool,
    /// The ink has closed over the lost fight at 1 and drawn back from the picture at 2.
    ink: f32,
    chosen: usize,
}

const CHOICES: [&str; 2] = ["拔剑再战", "回到标题"];

#[derive(Component, Clone, Copy)]
struct Choice(usize);

#[derive(Component)]
struct Painting;

/// Ink over the screen: some closes over the lost fight, some opens on the picture.
#[derive(Component)]
struct Ink {
    opens: bool,
}

fn choose(
    mut commands: Commands,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    interactive: Option<Res<InteractiveInputState>>,
    telling: Res<Telling>,
    mut intent: ResMut<Intent>,
    mut farewell: ResMut<Farewell>,
    mut run: ResMut<RunState>,
    mut next: ResMut<NextState<AppState>>,
    strokes: Query<(&Choice, &Interaction), Changed<Interaction>>,
) {
    if telling.secs < NOT_YET {
        intent.clear();
        return;
    }
    let hover_allowed = interactive.is_none_or(|state| state.pointer_warm_secs > 0.0);
    let mut chosen = farewell.chosen;
    for (choice, interaction) in &strokes {
        let pressed = *interaction == Interaction::Pressed;
        if pressed || *interaction == Interaction::Hovered && hover_allowed {
            chosen = choice.0;
            intent.confirm |= pressed;
        }
    }
    let digits = [KeyCode::Digit1, KeyCode::Digit2];
    if let Some(index) = keys.and_then(|k| digits.iter().position(|d| k.just_pressed(*d))) {
        chosen = index;
        intent.confirm = true;
    }
    if intent.up || intent.left {
        chosen = 0;
    }
    if intent.down || intent.right {
        chosen = 1;
    }
    farewell.chosen = chosen;
    if intent.confirm && chosen == 0 {
        // `save::settle_on_ending` has put everyone back on their feet
        run.outcome = None;
        next.set(AppState::RunScene);
    } else if intent.confirm || intent.cancel {
        commands.remove_resource::<RunState>();
        next.set(AppState::Title);
    }
    intent.clear();
}

/// Where the quiet picture and its words are.
#[derive(Debug)]
struct Quiet {
    painting: Rect,
    scene: Scene,
    /// Its last light, from which it opens.
    light: Vec2,
    /// Below an upright picture the ink begins here.
    ink: Option<Rect>,
    words: Rect,
    name: f32,
    text: f32,
    stroke: Vec2,
    /// The strokes lie side by side.
    beside: bool,
}

fn quiet(canvas: &Canvas) -> Quiet {
    let Vec2 { x: w, y: h } = canvas.0;
    let scene = Scene {
        // the sword in the middle, clear of the words, and the lantern to the right of it
        keep: Vec2::new(0.3, 0.5),
        body: Vec2::new(0.465, 0.52),
        reach: Vec2::new(0.22, 0.42),
        gaze: Vec2::ZERO,
        seen: 0.80,
        shore: 0.55,
        shade: 0.82,
        mist: 0.40,
        lamps: 1.0,
        lanterns: 0.0,
        rain: 1.0,
        wind: 0.007,
    };
    if h > w {
        let edge = ((w - 560.0) * 0.5).max(24.0);
        // on a low screen the words begin higher and cover more of the water
        let top = (h * 0.63).min(h - 26.0 - 360.0);
        return Quiet {
            painting: Rect::new(0.0, 0.0, w, h * 0.62),
            scene: Scene {
                keep: Vec2::new(0.60, 0.5),
                shade: 0.0,
                ..scene
            },
            light: Vec2::new(w * 0.82, h * 0.42),
            // its lower ends lie outside
            ink: Some(Rect::new(w * -0.2, top - h * 0.11, w * 1.2, h)),
            words: Rect::new(edge, top, w - edge, h - 26.0),
            name: 54.0,
            text: 19.0,
            stroke: Vec2::new(206.0, 64.0),
            beside: true,
        };
    }
    let short = canvas.short();
    let left = (w * 0.066).max(24.0);
    Quiet {
        painting: Rect::from_corners(Vec2::ZERO, canvas.0),
        scene,
        light: canvas.0 * vec2(0.78, 0.68),
        ink: None,
        // as far as the sword
        words: Rect::new(left, h * 0.05, left + (w * 0.325).max(368.0), h * 0.95),
        name: if short { 48.0 } else { 68.0 },
        text: if short { 18.0 } else { 20.0 },
        stroke: if short {
            Vec2::new(178.0, 62.0)
        } else {
            Vec2::new(300.0, 68.0)
        },
        beside: short,
    }
}

fn tell_defeat(
    mut commands: Commands,
    mut kit: Kit,
    mut vistas: ResMut<Assets<Vista>>,
    canvas: Res<Canvas>,
    run: Option<Res<RunState>>,
    stats: Res<PlayerStats>,
    farewell: Res<Farewell>,
    roots: Query<Entity, With<EndingRoot>>,
    mut painted: Local<Option<Canvas>>,
    mut strokes: Query<(&Choice, &mut Tone)>,
) {
    let Some(run) = run else { return };
    for (choice, mut tone) in &mut strokes {
        tone.set_if_neq(Tone(if choice.0 == farewell.chosen {
            VERMILION
        } else {
            THIN_INK
        }));
    }
    if !roots.is_empty() && *painted == Some(*canvas) {
        return;
    }
    *painted = Some(*canvas);
    for root in &roots {
        commands.entity(root).despawn();
    }
    let at = quiet(&canvas);
    let whole = || unroll::node(Rect::from_corners(Vec2::ZERO, canvas.0));
    let painting = vistas.add(farewell.files.show(at.scene));
    let closing = kit.flood(INK, 0.0);
    let opening = kit.cover(INK, at.light, canvas.0);
    commands
        .spawn((EndingRoot, DespawnOnExit(AppState::Ending), whole()))
        .with_children(|root| {
            root.spawn((Painting, BackgroundColor(INK), Visibility::Hidden, whole()))
                .with_child((MaterialNode(painting), unroll::node(at.painting)));
            root.spawn((Ink { opens: false }, closing, whole()));
            root.spawn((Ink { opens: true }, opening, Visibility::Hidden));
            if let Some(below) = at.ink {
                let band = kit.paint(Brush::Band, INK);
                root.spawn((band, unroll::node(below), Told::at(0.2)));
            }
            write_farewell(root, &mut kit, &at, &run, stats.gold, farewell.chosen);
        });
}

/// Ink with much water, for a stroke that lies on a dark ground.
const THIN_INK: Color = Color::srgba(0.19, 0.25, 0.27, 0.92);

fn write_farewell(
    root: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Quiet,
    run: &RunState,
    gold: u32,
    chosen: usize,
) {
    let ending = &content::ENDING_DEFEAT;
    let line = |text: &str, colour: Color, now: f32| {
        let text = pieces::phrased(text, at.text, at.words.width());
        (
            kit.words(text, at.text, colour),
            LineHeight::RelativeToFont(1.5),
            Told::at(now),
        )
    };
    let mut lines = Vec::new();
    let mut now = 0.25;
    for text in ending.lines {
        lines.push(line(text, TEXT, now));
        now += 0.12;
    }
    let far = line(&kindly(run), PAPER, now);
    let left = line(awake(gold), TEXT, now + 0.12);
    root.spawn(Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        row_gap: Val::Px(at.text * 0.35),
        ..unroll::node(at.words)
    })
    .with_children(|column| {
        column
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(at.name * 0.3),
                // brush letters begin a little beside their place
                margin: UiRect::left(Val::Px(at.name * -0.08)),
                ..default()
            })
            .with_children(|name| {
                name.spawn((
                    kit.title(ending.name, at.name, PAPER),
                    TextLayout::no_wrap(),
                    Told::at(0.15),
                ));
                pieces::stamp(name, kit, ending.seal, at.name * 0.92, sealed_at(0.55));
            });
        for line in lines {
            column.spawn(line);
        }
        column
            .spawn(Node {
                margin: UiRect::top(Val::Px(at.text * 0.4)),
                ..default()
            })
            .with_child(far);
        column.spawn(left);
        column
            .spawn(Node {
                flex_direction: if at.beside {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                margin: UiRect::top(Val::Px(at.text * 0.9)),
                column_gap: Val::Px(12.0),
                row_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|choices| {
                for (index, name) in CHOICES.into_iter().enumerate() {
                    let node = Node {
                        width: Val::Px(at.stroke.x),
                        height: Val::Px(at.stroke.y),
                        padding: UiRect::left(Val::Px(at.stroke.x * 0.12)),
                        align_items: AlignItems::Center,
                        ..default()
                    };
                    let start = now + 0.55 + 0.1 * index as f32;
                    let marks = (Choice(index), Drawn::after(start, 0.26));
                    pieces::stroke(choices, kit, node, index == chosen, marks, |row, kit| {
                        row.spawn((
                            kit.title(name, 30.0, TEXT),
                            TextLayout::no_wrap(),
                            Drawn::after(start + 0.08, 0.2),
                        ));
                    });
                }
            });
    });
}

/// What `RunState::rise` has left him.
fn awake(gold: u32) -> &'static str {
    if gold > 0 {
        "气血和灵力都回来了，只是铜钱散了三成。"
    } else {
        "气血和灵力都回来了。"
    }
}

/// How far this journey came.
fn kindly(run: &RunState) -> String {
    let mut deeds = Vec::new();
    for (count, before, after) in [
        (run.fights_won, "打赢", "场恶战"),
        (run.route_contacts_helped, "帮过", "个人"),
        (run.route_puzzles_solved, "解开", "处机关"),
    ] {
        if count > 0 {
            deeds.push(format!("{before}{}{after}", counted(count)));
        }
    }
    let far = if (run.chapter, run.stage) == (0, 0) {
        "这一路，你才刚走出客栈".to_string()
    } else {
        format!("这一路，你走到了{}", run.journey_beat().place)
    };
    match deeds.pop() {
        None => format!("{far}，路还长着呢。"),
        Some(last) if deeds.is_empty() => format!("{far}，{last}。"),
        Some(last) => format!("{far}，{}，{last}。", deeds.join("，")),
    }
}

/// A number in words, the way it is said before a measure word.
fn counted(n: u32) -> String {
    const DIGITS: [&str; 10] = ["零", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    let digit = |n: u32| DIGITS[n as usize];
    match n {
        2 => "两".into(),
        0..10 => digit(n).into(),
        10..20 => format!("十{}", if n == 10 { "" } else { digit(n - 10) }),
        20..100 if n.is_multiple_of(10) => format!("{}十", digit(n / 10)),
        20..100 => format!("{}十{}", digit(n / 10), digit(n % 10)),
        _ => "上百".into(),
    }
}

/// Ink closes over the lost fight and opens again on the picture, as soon as that is there.
fn close_ink(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut paints: ResMut<Assets<Paint>>,
    mut farewell: ResMut<Farewell>,
    mut inks: Query<(Entity, &Ink, &MaterialNode<Paint>, &mut Visibility)>,
    mut paintings: Query<&mut Visibility, (With<Painting>, Without<Ink>)>,
) {
    let files = farewell.files.files();
    if !farewell.ready && files.into_iter().all(|file| settled(&assets, file)) {
        farewell.files.smooth(&mut images);
        farewell.ready = true;
    }
    let dt = time.delta_secs().min(0.05);
    farewell.ink = if farewell.ink < 1.0 {
        (farewell.ink + dt / 0.22).min(1.0)
    } else if farewell.ready {
        (farewell.ink + dt / 0.7).min(2.0)
    } else {
        1.0
    };
    let opening = farewell.ink > 1.0;
    for mut painting in &mut paintings {
        if opening {
            painting.set_if_neq(Visibility::Inherited);
        }
    }
    for (entity, ink, node, mut seen) in &mut inks {
        let done = if ink.opens {
            farewell.ink >= 2.0
        } else {
            opening
        };
        if done {
            commands.entity(entity).despawn();
            continue;
        }
        if ink.opens && opening {
            seen.set_if_neq(Visibility::Inherited);
        }
        if let Some(mut paint) = paints.get_mut(&node.0) {
            let far = farewell.ink - if ink.opens { 1.0 } else { 0.0 };
            paint.spread(EaseFunction::QuadraticIn.sample_clamped(far));
        }
    }
}

#[cfg(test)]
#[path = "ending_tests.rs"]
mod tests;
