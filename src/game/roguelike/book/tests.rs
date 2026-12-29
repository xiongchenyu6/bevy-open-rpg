//! The book as a player has it in hand: laid out with its real letters, pressed with a real pointer.

use std::time::Duration;

use bevy::{
    camera::{ComputedCameraValues, RenderTargetInfo, visibility::VisibilityPlugin},
    input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        mouse::MouseButtonInput,
    },
    math::DVec2,
    mesh::skinning::SkinnedMeshInverseBindposes,
    state::app::StatesPlugin,
    text::TextPlugin,
    time::{TimePlugin, TimeUpdateStrategy},
    ui::UiPlugin,
    window::{PrimaryWindow, WindowResolution},
};

use super::*;
use crate::game::{
    core::{GameFont, Rng},
    roguelike::{
        ALL_RELICS, JOURNEY_BEATS, content,
        hex::ALL_HEXES,
        narrative::{Gain, NarrativeKind, NarrativeRecord, promise},
        scene::SceneMarker,
        skill::ALL_SKILLS,
    },
    ui::ink::Paint,
    ui_scroll::{ScrollPanel, UiScrollPlugin},
};

/// Desktops, windows on them, tablets, and phones lying and standing.
const SHAPES: [Vec2; 10] = [
    Vec2::new(1280.0, 720.0),
    Vec2::new(1024.0, 768.0),
    Vec2::new(1040.0, 480.0),
    Vec2::new(480.0, 1040.0),
    Vec2::new(480.0, 854.0),
    Vec2::new(600.0, 960.0),
    Vec2::new(820.0, 1180.0),
    Vec2::new(854.0, 480.0),
    Vec2::new(900.0, 700.0),
    Vec2::new(960.0, 1080.0),
];

fn app(screen: Vec2) -> App {
    let mut app = App::new();
    app.add_plugins((
        TaskPoolPlugin::default(),
        AssetPlugin::default(),
        StatesPlugin,
        TimePlugin,
        InputPlugin,
        TextPlugin,
        UiPlugin,
        UiScrollPlugin,
    ))
    .add_plugins(VisibilityPlugin)
    .init_asset::<Mesh>()
    .init_asset::<SkinnedMeshInverseBindposes>()
    .init_asset::<Image>()
    .init_asset::<TextureAtlasLayout>()
    .init_asset::<Paint>()
    .init_state::<AppState>();
    let frame = TimeUpdateStrategy::ManualDuration(Duration::from_millis(33));
    let font = GameFont::load(app.world().resource::<AssetServer>());
    let mut rng = Rng(42);
    let mut run = RunState::new(&mut rng);
    run.accept_journey_task();
    let scene = RunSceneState::new(run.journey_map(), Vec::<SceneMarker>::new());
    app.insert_resource(frame)
        .insert_resource(font)
        .insert_resource(Canvas(screen))
        .insert_resource(PlayerStats::default())
        .insert_resource(run)
        .insert_resource(scene)
        .init_resource::<Intent>()
        .init_resource::<RunDialogue>()
        .init_resource::<InventoryOpen>()
        .init_resource::<Reading>()
        .add_systems(
            Update,
            (interact, toggle, write, ApplyDeferred, play, cover_edges).chain(),
        );
    let physical = screen.as_uvec2();
    app.world_mut().spawn((
        PrimaryWindow,
        Window {
            resolution: WindowResolution::new(physical.x, physical.y),
            ..default()
        },
    ));
    app.world_mut().spawn((
        Camera2d,
        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: physical,
                    scale_factor: 1.0,
                }),
                ..default()
            },
            ..default()
        },
    ));
    // both hands have to be there before anything is measured
    let assets = app.world().resource::<AssetServer>().clone();
    let hands = ["fonts/body.ttf", "fonts/brush.ttf"].map(|path| assets.load::<Font>(path));
    for _ in 0..3000 {
        app.update();
        if hands.iter().all(|hand| assets.is_loaded(hand)) {
            app.update();
            return app;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("the fonts did not load");
}

/// Everything there is to find, and decisions that take much room.
fn live_long(app: &mut App) {
    let mut run = app.world_mut().resource_mut::<RunState>();
    run.chapter = 5;
    run.relics = ALL_RELICS.to_vec();
    run.skills = ALL_SKILLS.to_vec();
    run.hexes = ALL_HEXES.to_vec();
    run.chapter_seals = (0..6).collect();
    (run.daoxin, run.qingyuan) = (38, 41);
    (run.fights_won, run.route_puzzles_solved) = (214, 42);
    run.route_contacts_helped = 37;
    run.play_seconds = 37_777.0;
    run.set_camp_tactic(super::super::RunCampTactic::LingerWard);
    let meeting = NarrativeRecord {
        kind: NarrativeKind::Story(0, 0),
        chapter: 0,
        title: "后院来客".into(),
        choice: "护着她先走".into(),
        gains: vec![Gain::Bond(2)],
    };
    let events = content::EVENTS.iter().enumerate().map(|(i, event)| {
        let longest = event.options.iter().max_by_key(|o| o.label.len()).unwrap();
        let mut gains = promise(longest.success.effect);
        gains.extend([
            Gain::Resolve(1),
            Gain::Bond(2),
            Gain::Skill(ALL_SKILLS[i % 20]),
        ]);
        NarrativeRecord {
            kind: NarrativeKind::Event(event.id),
            chapter: i / 5,
            title: event.title.into(),
            choice: longest.label.into(),
            gains,
        }
    });
    run.narrative_log = std::iter::once(meeting).chain(events).collect();
    let mut stats = app.world_mut().resource_mut::<PlayerStats>();
    (stats.hp, stats.max_hp) = (1352, 1486);
    (stats.mp, stats.max_mp) = (118, 218);
    (stats.atk, stats.def) = (127, 148);
    (stats.potions, stats.gold) = (23, 12840);
}

fn updates(app: &mut App, frames: usize) {
    for _ in 0..frames {
        app.update();
    }
}

/// Until nothing moves any more.
fn settle(app: &mut App) {
    updates(app, 36);
}

fn ask(app: &mut App, how: impl FnOnce(&mut Intent)) {
    how(&mut app.world_mut().resource_mut::<Intent>());
    settle(app);
}

fn open_at(app: &mut App, page: Page) {
    app.world_mut().resource_mut::<Reading>().page = page;
    ask(app, |intent| intent.cancel = true);
    assert!(is_open(app));
}

fn is_open(app: &App) -> bool {
    app.world().resource::<InventoryOpen>().0
}

fn reading(app: &App) -> Reading {
    *app.world().resource::<Reading>()
}

/// Whether anything of the book is still to be seen.
fn is_there(app: &mut App) -> bool {
    let mut roots = app.world_mut().query::<&BookRoot>();
    roots.iter(app.world()).next().is_some()
}

/// Puts a pointer there, presses and lets go.
fn tap(app: &mut App, at: Vec2) {
    let mut windows = app.world_mut().query::<(Entity, &mut Window)>();
    let (window, mut view) = windows.single_mut(app.world_mut()).unwrap();
    view.set_physical_cursor_position(Some(DVec2::new(at.x as f64, at.y as f64)));
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state,
            window,
        });
        app.update();
    }
    let (_, mut view) = windows.single_mut(app.world_mut()).unwrap();
    view.set_physical_cursor_position(None);
    settle(app);
}

fn area(node: &ComputedNode, at: &UiGlobalTransform) -> Rect {
    let form = at.to_scale_angle_translation();
    let size = Vec2::from_angle(form.1).rotate(node.size()).abs();
    Rect::from_center_size(form.2, size)
}

/// Where a part of the book is that does this.
fn part(app: &mut App, what: Action) -> Rect {
    let mut parts = app
        .world_mut()
        .query_filtered::<(&Action, &ComputedNode, &UiGlobalTransform), Without<BookRoot>>();
    let found = parts
        .iter(app.world())
        .find(|(action, ..)| **action == what);
    let (_, node, at) = found.unwrap_or_else(|| panic!("nothing does {what:?}"));
    area(node, at)
}

#[test]
fn escape_opens_the_book_and_puts_it_away() {
    let mut app = app(SHAPES[0]);
    ask(&mut app, |intent| intent.cancel = true);
    assert!(is_open(&app) && is_there(&mut app));
    ask(&mut app, |intent| intent.cancel = true);
    assert!(!is_open(&app) && !is_there(&mut app));
}

#[test]
fn it_opens_again_while_it_is_being_put_away() {
    let mut app = app(SHAPES[0]);
    open_at(&mut app, Page::Hero);
    for _ in 0..2 {
        app.world_mut().resource_mut::<Intent>().cancel = true;
        updates(&mut app, 2);
    }
    settle(&mut app);
    assert!(is_open(&app) && is_there(&mut app));
}

#[test]
fn the_bag_button_opens_it_except_during_a_conversation() {
    let mut app = app(SHAPES[0]);
    let bag = app
        .world_mut()
        .spawn((HudBagButton, Interaction::None))
        .id();
    for (talking, opens) in [(true, false), (false, true)] {
        app.world_mut().resource_mut::<RunDialogue>().active = talking;
        app.world_mut().entity_mut(bag).insert(Interaction::Pressed);
        updates(&mut app, 2);
        app.world_mut().entity_mut(bag).insert(Interaction::None);
        assert_eq!(is_open(&app), opens);
    }
}

#[test]
fn a_press_beside_the_book_puts_it_away_and_one_on_its_paper_does_not() {
    for screen in SHAPES {
        let mut app = app(screen);
        open_at(&mut app, Page::Hero);
        let lies = Layout::of(&Canvas(screen)).lies;
        tap(&mut app, lies.center() + Vec2::new(-60.0, 40.0));
        assert!(is_open(&app), "{screen}: pressed on the paper");
        tap(&mut app, Vec2::new(4.0, screen.y - 4.0));
        assert!(!is_open(&app), "{screen}: pressed beside it");
    }
}

#[test]
fn the_seal_puts_it_away() {
    let mut app = app(SHAPES[3]);
    open_at(&mut app, Page::Hero);
    let seal = part(&mut app, Action::PutAway);
    tap(&mut app, seal.center());
    assert!(!is_open(&app));
}

#[test]
fn a_press_on_a_bookmark_turns_to_its_page() {
    for screen in SHAPES {
        let mut app = app(screen);
        open_at(&mut app, Page::Hero);
        for page in [Page::Journal, Page::Arts, Page::Treasures, Page::Hero] {
            let mark = part(&mut app, Action::Turn(page));
            // what sticks out of the paper
            let out = Vec2::new(mark.width() * 0.3, mark.height() * 0.3);
            let single = Layout::of(&Canvas(screen)).single;
            let way = if single { Vec2::Y } else { Vec2::X };
            tap(&mut app, mark.center() + out * way);
            assert_eq!(reading(&app).page, page, "{screen}");
            assert!(is_open(&app));
        }
    }
}

#[test]
fn the_digits_turn_to_the_pages_in_their_order() {
    let mut app = app(SHAPES[0]);
    open_at(&mut app, Page::Hero);
    let mut windows = app
        .world_mut()
        .query_filtered::<Entity, With<PrimaryWindow>>();
    let window = windows.single(app.world()).unwrap();
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    for (key_code, page) in digits.into_iter().zip(Page::ALL).rev() {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Unidentified(NativeKey::Unidentified),
                state,
                text: None,
                repeat: false,
                window,
            });
            app.update();
        }
        assert_eq!(reading(&app).page, page);
    }
}

#[test]
fn arrows_turn_from_the_last_page_to_the_first() {
    let mut app = app(SHAPES[0]);
    open_at(&mut app, Page::Journal);
    ask(&mut app, |intent| intent.right = true);
    assert_eq!(reading(&app).page, Page::Hero);
    ask(&mut app, |intent| intent.left = true);
    assert_eq!(reading(&app).page, Page::Journal);
}

#[test]
fn arrows_walk_over_the_pictures_and_past_their_edge_to_the_next_bookmark() {
    let now = Reading {
        page: Page::Treasures,
        treasure: 0,
        art: 5,
    };
    let go = |now: Reading, way: &str| {
        let mut intent = Intent::default();
        match way {
            "left" => intent.left = true,
            "right" => intent.right = true,
            "up" => intent.up = true,
            _ => intent.down = true,
        }
        // seven pictures: three, three and one
        follow_arrows(now, &intent, 7, 3)
    };
    let walk = |ways: &[&str]| ways.iter().fold(now, |now, way| go(now, way));
    assert_eq!(walk(&["right", "down"]).treasure, 4);
    assert_eq!(walk(&["right", "down", "down"]).treasure, 6);
    assert_eq!(walk(&["down", "down", "down"]).treasure, 6);
    assert_eq!(walk(&["down", "up", "up"]).treasure, 0);
    assert_eq!(walk(&["left"]).page, Page::Hero);
    assert_eq!(walk(&["right", "right", "right"]).page, Page::Arts);
    assert_eq!(walk(&["right", "right", "right"]).art, 5);
}

#[test]
fn a_press_on_a_picture_tells_about_it() {
    for screen in SHAPES {
        let mut app = app(screen);
        live_long(&mut app);
        open_at(&mut app, Page::Treasures);
        let picture = part(&mut app, Action::LookAt(8));
        tap(&mut app, picture.center());
        assert_eq!(reading(&app).treasure, 8, "{screen}");
        let mut texts = app.world_mut().query::<&Text>();
        let world = app.world();
        let life = Life {
            stats: world.resource(),
            run: world.resource(),
            place: default(),
        };
        let deed = finds::deed(&life, Page::Treasures, 8);
        let whole = |text: &str| text.replace([' ', '\n'], "");
        let told = texts
            .iter(app.world())
            .filter(|text| whole(&text.0) == whole(&deed));
        assert_eq!(told.count(), 1, "{screen}: {deed}");
    }
}

/// Words, where they stand, their page, and whether they can be scrolled to.
fn words(app: &mut App) -> Vec<(String, Rect, Rect, bool)> {
    let mut texts = app
        .world_mut()
        .query::<(Entity, &Text, &ComputedNode, &UiGlobalTransform)>();
    let world = app.world();
    let up = |entity: Entity| {
        std::iter::successors(Some(entity), |e| {
            world.get::<ChildOf>(*e).map(|c| c.parent())
        })
    };
    texts
        .iter(world)
        .filter_map(|(entity, text, node, at)| {
            let leaf = up(entity).find(|e| world.get::<Leaf>(*e).is_some())?;
            let paper = area(world.get(leaf)?, world.get(leaf)?);
            let scrolled = up(entity).any(|e| world.get::<ScrollPanel>(e).is_some());
            Some((text.0.replace('\n', ""), area(node, at), paper, scrolled))
        })
        .collect()
}

/// No word leaves its page, and none is written over another.
fn check_words(app: &mut App, about: &str) {
    let words = words(app);
    assert!(!words.is_empty(), "{about}: nothing is written");
    for (i, (text, at, paper, scrolled)) in words.iter().enumerate() {
        let across = at.min.x >= paper.min.x + 8.0 && at.max.x <= paper.max.x - 8.0;
        assert!(across, "{about}: {text} {at:?} is too wide for {paper:?}");
        let down = at.min.y >= paper.min.y + 6.0 && at.max.y <= paper.max.y - 6.0;
        assert!(down || *scrolled, "{about}: {text} {at:?} in {paper:?}");
        for (other, there, ..) in &words[i + 1..] {
            let both = at.intersect(*there);
            let covered = both.width().min(both.height()) > 5.0;
            assert!(!covered, "{about}: {text} {at:?} on {other} {there:?}");
        }
    }
}

/// On a single sheet the pictures begin where the telling of one of them has ended.
fn check_telling(app: &mut App, about: &str) {
    let shape = *app.world().resource::<Canvas>();
    if !Layout::of(&shape).single {
        return;
    }
    let pictures = part(app, Action::LookAt(0)).min.y;
    let mut tellings = app.world_mut().query_filtered::<&Children, With<Telling>>();
    let world = app.world();
    let ends = tellings.iter(world).flatten().map(|&told| {
        area(world.get(told).unwrap(), world.get(told).unwrap())
            .max
            .y
    });
    let ends = ends.fold(0.0, f32::max);
    assert!(ends > 0.0 && ends <= pictures, "{about}: {ends} {pictures}");
}

#[test]
fn everything_is_readable_on_every_screen() {
    for screen in SHAPES {
        for long in [false, true] {
            let mut app = app(screen);
            if long {
                live_long(&mut app);
            }
            open_at(&mut app, Page::Hero);
            for page in Page::ALL {
                app.world_mut().resource_mut::<Reading>().page = page;
                settle(&mut app);
                check_words(&mut app, &format!("{screen} {page:?} long {long}"));
            }
        }
    }
}

#[test]
fn every_task_of_the_journey_fits_into_the_journal() {
    for screen in SHAPES {
        let mut app = app(screen);
        live_long(&mut app);
        open_at(&mut app, Page::Journal);
        for (chapter, tasks) in JOURNEY_BEATS.iter().enumerate() {
            for stage in 0..tasks.len() {
                let mut run = app.world_mut().resource_mut::<RunState>();
                (run.chapter, run.stage) = (chapter, stage);
                run.chapter_seals = (0..chapter).collect();
                for page in [Page::Hero, Page::Journal] {
                    app.world_mut().resource_mut::<Reading>().page = page;
                    updates(&mut app, 12);
                }
                check_words(&mut app, &format!("{screen} chapter {chapter} {stage}"));
            }
        }
    }
}

#[test]
fn every_treasure_and_art_can_be_told_on_every_screen() {
    for screen in SHAPES {
        let mut app = app(screen);
        live_long(&mut app);
        open_at(&mut app, Page::Treasures);
        for i in 0..ALL_RELICS.len() {
            app.world_mut().resource_mut::<Reading>().treasure = i;
            updates(&mut app, 3);
            check_words(&mut app, &format!("{screen} treasure {i}"));
            check_telling(&mut app, &format!("{screen} treasure {i}"));
        }
        app.world_mut().resource_mut::<Reading>().page = Page::Arts;
        settle(&mut app);
        for i in 0..ALL_SKILLS.len() {
            app.world_mut().resource_mut::<Reading>().art = i;
            updates(&mut app, 3);
            check_words(&mut app, &format!("{screen} art {i}"));
            check_telling(&mut app, &format!("{screen} art {i}"));
        }
    }
}

#[test]
fn everything_to_press_lies_on_the_screen_and_is_large_enough_for_a_finger() {
    for screen in SHAPES {
        let mut app = app(screen);
        live_long(&mut app);
        open_at(&mut app, Page::Treasures);
        let mut parts = app
            .world_mut()
            .query_filtered::<(&Action, &ComputedNode, &UiGlobalTransform), Without<BookRoot>>();
        let whole = Rect::from_corners(Vec2::ZERO, screen).inflate(1.0);
        for (action, node, at) in parts.iter(app.world()) {
            let area = area(node, at);
            assert!(
                whole.contains(area.min) && whole.contains(area.max),
                "{screen} {action:?}"
            );
            assert!(
                area.size().min_element() >= 44.0,
                "{screen} {action:?} {area:?}"
            );
        }
    }
}

#[test]
fn any_number_of_pictures_fits_on_a_page() {
    for screen in SHAPES {
        for page in [Page::Treasures, Page::Arts] {
            let room = finds::room(&Layout::of(&Canvas(screen)), page).size();
            for count in 1..=22 {
                let grid = finds::Grid::of(room, count);
                let rows = count.div_ceil(grid.columns) as f32;
                let needs = grid.cell * Vec2::new(grid.columns as f32, rows);
                assert!(needs.cmple(room).all(), "{screen} {count} {grid:?}");
                // a run seldom finds more than twelve
                let least = if count > 12 { 50.0 } else { 60.0 };
                assert!(
                    grid.cell.min_element() >= least,
                    "{screen} {count} {grid:?}"
                );
            }
        }
    }
}

#[test]
fn the_journal_scrolls_and_begins_at_the_top_when_it_is_opened_again() {
    let mut app = app(SHAPES[0]);
    live_long(&mut app);
    open_at(&mut app, Page::Journal);
    let scrolled = |app: &mut App| {
        let mut panels = app.world_mut().query::<(&ScrollPosition, &ScrollPanel)>();
        panels.single(app.world()).unwrap().0.y
    };
    assert_eq!(scrolled(&mut app), 0.0);
    app.world_mut()
        .write_message(bevy::input::mouse::MouseWheel {
            unit: bevy::input::mouse::MouseScrollUnit::Line,
            x: 0.0,
            y: -4.0,
            window: Entity::PLACEHOLDER,
            phase: bevy::input::touch::TouchPhase::Moved,
        });
    settle(&mut app);
    assert!(scrolled(&mut app) > 200.0);
    ask(&mut app, |intent| intent.cancel = true);
    ask(&mut app, |intent| intent.cancel = true);
    assert_eq!(scrolled(&mut app), 0.0);
}
