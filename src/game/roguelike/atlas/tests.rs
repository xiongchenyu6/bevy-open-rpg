//! What opens, rolls, is chosen and closes the atlas, and that everything has its room on every screen.

use std::time::Duration;

use bevy::{
    input::touch::{TouchPhase, Touches},
    math::DVec2,
};

use super::{
    super::{
        CHAPTERS, JOURNEY_BEATS, JOURNEY_MARKER_PLANS,
        graph::NodeKind,
        puzzle::PARTS,
        scene::{SceneMarker, Target},
        stages::STAGES,
    },
    here::{ENTRY, MOST, Page, things},
    journey::{BEYOND, COUNTRY},
    plan::stages,
    *,
};
use crate::game::{core::Rng, journey::MapKind, world::Place};

/// Desktop, wide desktop, tablet, phones lying and upright, a tablet upright, a small window.
const SCREENS: [[f32; 2]; 9] = [
    [1280.0, 720.0],
    [1720.0, 720.0],
    [1024.0, 768.0],
    [1040.0, 480.0],
    [853.0, 480.0],
    [480.0, 1040.0],
    [480.0, 853.0],
    [768.0, 1024.0],
    [800.0, 600.0],
];

fn plans() -> impl Iterator<Item = (Canvas, Plan)> {
    SCREENS.into_iter().map(|size| {
        let canvas = Canvas(size.into());
        (canvas, Plan::new(canvas))
    })
}

fn letters(text: &str) -> usize {
    text.chars().count()
}

fn holds(outer: Rect, inner: Rect) -> bool {
    outer.inflate(0.5).union(inner) == outer.inflate(0.5)
}

/// By how much two rectangles lie over each other, the smaller way.
fn over(a: Rect, b: Rect) -> f32 {
    let both = a.intersect(b);
    if both.is_empty() {
        0.0
    } else {
        both.size().min_element()
    }
}

// ---------------------------------------------------------------- everything has its room

#[test]
fn the_scroll_lies_on_the_screen_and_the_paper_on_the_scroll() {
    for (canvas, plan) in plans() {
        let screen = Rect::from_corners(Vec2::ZERO, canvas.0);
        assert!(holds(screen, plan.silk), "{canvas:?}: {:?}", plan.silk);
        assert!(holds(plan.silk, plan.paper), "{canvas:?}: {:?}", plan.paper);
        let rollers = if plan.upright {
            plan.silk.min.y >= plan.roller.x && plan.silk.width() + plan.roller.y <= canvas.0.x
        } else {
            plan.silk.min.x >= plan.roller.x
        };
        assert!(rollers, "{canvas:?}: no room for the rollers");
        assert!(
            plan.paper.size().min_element() > 200.0,
            "{canvas:?}: the paper is {}",
            plan.paper.size()
        );
    }
}

#[test]
fn every_place_and_name_lies_on_the_painting_and_clear_of_the_others() {
    for (canvas, plan) in plans() {
        let whole = Rect::from_corners(Vec2::ZERO, plan.size());
        let all: Vec<_> = stages().collect();
        for (n, now) in all.iter().enumerate() {
            // what stands near the present place: some places before and after it, two chapters
            let mut parts = Vec::new();
            for stage in &all[n.saturating_sub(3)..=(n + 2).min(all.len() - 1)] {
                let here = stage == now;
                let size = if here { plan.here } else { plan.place };
                let picture = Rect::from_center_size(plan.spot(*stage, here), size);
                parts.push((format!("{stage:?}"), picture));
                if stage <= now {
                    let title = JOURNEY_BEATS[stage.0][stage.1].title;
                    parts.push((title.into(), plan.name(*stage, here, letters(title)).0));
                }
                if here {
                    parts.push(("the hero".into(), plan.hero(*stage)));
                }
            }
            for chapter in [now.0, now.0 + 1] {
                if let Some(def) = CHAPTERS.get(chapter) {
                    let name = def.title.split_once(" · ").expect("number and name").1;
                    let (room, seal) = plan.title(chapter, letters(name));
                    parts.push((name.into(), room));
                    if chapter < now.0 {
                        parts.push((format!("seal of {name}"), seal));
                    }
                }
            }
            for (i, (what, room)) in parts.iter().enumerate() {
                assert!(
                    holds(whole, *room),
                    "{canvas:?}, at {now:?}: {what} leaves the paper: {room:?}"
                );
                for (other, its) in &parts[i + 1..] {
                    // the portrait stands on the edge of the present picture
                    if other == "the hero" || what == "the hero" {
                        continue;
                    }
                    assert!(
                        over(*room, *its) < 6.0,
                        "{canvas:?}, at {now:?}: {what} {room:?} lies on {other} {its:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_country_has_no_gaps() {
    for (canvas, plan) in plans() {
        let along = |rect: Rect| {
            if plan.upright {
                (rect.min.y, rect.max.y)
            } else {
                (plan.length() - rect.max.x, plan.length() - rect.min.x)
            }
        };
        let pieces: Vec<_> = (0..COUNTRY.len())
            .map(|i| along(plan.country(i).0))
            .collect();
        for pair in pieces.windows(2) {
            assert!(pair[0].1 > pair[1].0 + 60.0, "{canvas:?}: {pair:?}");
        }
        let end = pieces.last().expect("pieces").1;
        assert!(
            (end - plan.length()).abs() < 0.5,
            "{canvas:?}: ends at {end}"
        );
    }
}

#[test]
fn every_piece_of_country_is_painted() {
    for name in COUNTRY.iter().chain([&BEYOND]) {
        for end in ["", "_up"] {
            let file = format!("assets/ui/atlas/{name}{end}.webp");
            assert!(std::path::Path::new(&file).is_file(), "{file} is missing");
        }
    }
}

#[test]
fn the_page_of_a_place_has_room_for_everything() {
    let most = stages()
        .map(|(c, s)| {
            // a mechanism, three finds and the way out
            JOURNEY_MARKER_PLANS[c][s].len() + usize::from(STAGES[c][s].puzzle) + 4
        })
        .max();
    assert!(most <= Some(MOST), "a stage holds {most:?} things");
    for (canvas, plan) in plans() {
        let page = Page::new(&plan);
        let paper = Rect::from_corners(Vec2::ZERO, plan.paper.size());
        assert!(page.holds() >= MOST, "{canvas:?}: {}", page.holds());
        let title = if plan.upright {
            page.name.0
        } else {
            // vertical, and only as long as the longest name
            let longest = JOURNEY_BEATS.iter().flat_map(|c| c.iter());
            let longest = longest.map(|beat| letters(beat.title)).max();
            let high = page.name.1 * plan::LINE * longest.expect("beats") as f32;
            assert!(high <= page.name.0.height(), "{canvas:?}: the name is cut");
            Rect::from_corners(
                page.name.0.min,
                Vec2::new(page.name.0.max.x, page.name.0.min.y + high),
            )
        };
        let mut parts = vec![page.map, title, page.list];
        parts.extend(page.words);
        for (i, part) in parts.iter().enumerate() {
            assert!(holds(paper, *part), "{canvas:?}: {part:?} leaves the page");
            for other in &parts[i + 1..] {
                assert!(
                    over(*part, *other) < 1.0,
                    "{canvas:?}: {part:?} on {other:?}"
                );
            }
        }
        assert!(
            page.map.width() > 220.0,
            "{canvas:?}: a map of {:?}",
            page.map
        );
        assert!(page.row.x >= ENTRY, "{canvas:?}: lines of {}", page.row.x);
        let finger = if canvas.narrow() || canvas.short() {
            60.0
        } else {
            44.0
        };
        assert!(page.row.y >= finger && plan.press() >= finger, "{canvas:?}");
    }
}

#[test]
fn everyone_on_the_map_can_be_seen() {
    for (canvas, plan) in plans() {
        let page = Page::new(&plan);
        // all in one corner, two of them in the same spot, and a mechanism with all its parts
        let crowd: Vec<Vec2> = (0..MOST + PARTS.len())
            .map(|i| Vec2::new(0.02, 0.96) + Vec2::splat((i / 2) as f32 * 0.01))
            .collect();
        let stands = page.stands(&crowd);
        let room = Rect::from_corners(Vec2::ZERO, page.map.size());
        for (i, at) in stands.iter().enumerate() {
            assert!(room.contains(*at), "{canvas:?}: {at} is beside the map");
            for other in &stands[i + 1..] {
                let apart = at.distance(*other);
                assert!(apart > page.dot() * 0.8, "{canvas:?}: {apart} apart");
            }
        }
    }
}

// ---------------------------------------------------------------- what a player does

fn app(size: [f32; 2]) -> App {
    let mut app = App::new();
    let place = Place::sketch(&[("spawn", Vec2::new(4.0, 12.0))], |_| false);
    let mut places = Assets::<Place>::default();
    let handle = places.add(place);
    let markers = [NodeKind::Story, NodeKind::Fight, NodeKind::Spring]
        .iter()
        .enumerate()
        .map(|(i, kind)| {
            let mut marker = SceneMarker::new(*kind, "spot", 0);
            marker.at = Vec2::new(5.0 + 6.0 * i as f32, 12.0);
            marker
        })
        .collect();
    let mut scene = RunSceneState::new(MapKind::MoonEchoCorridor, markers);
    scene.at = Some(Vec2::new(4.0, 12.0));
    scene.exit = Some((Vec2::new(20.0, 12.0), 1.0));
    let mut run = RunState::new(&mut Rng(42));
    (run.chapter, run.stage) = (2, 1);
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(33));
    app.insert_resource(places)
        .insert_resource(Scenery::bare("sketch", STAGES[0][0].mood, handle))
        .insert_resource(scene)
        .insert_resource(run)
        .insert_resource(time)
        .insert_resource(Canvas(size.into()))
        .init_resource::<UiScale>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Touches>()
        .init_resource::<Intent>()
        .init_resource::<InventoryOpen>()
        .init_resource::<RunDialogue>()
        .init_resource::<Atlas>()
        .init_resource::<Looking>()
        .add_message::<MouseWheel>()
        .add_systems(Update, (roll, interact).chain());
    app.world_mut().spawn((
        Window {
            resolution: (size[0] as u32, size[1] as u32).into(),
            ..default()
        },
        PrimaryWindow,
    ));
    app
}

/// Opens the journey and lays its painting down, rolled on so far.
fn journey(app: &mut App, at: f32) -> Entity {
    app.world_mut().resource_mut::<Atlas>().open(View::Journey);
    let roll = Roll { at, ..default() };
    app.world_mut()
        .spawn((Painting, roll, UiTransform::default()))
        .id()
}

fn press(app: &mut App, key: KeyCode) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app.update();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.release(key);
    keys.clear();
}

fn wish(app: &mut App, what: impl FnOnce(&mut Intent)) {
    what(&mut app.world_mut().resource_mut::<Intent>());
    app.update();
}

fn point(app: &mut App, entity: Entity, how: Interaction) {
    app.world_mut().entity_mut(entity).insert(how);
    app.update();
}

fn view(app: &App) -> Option<View> {
    app.world().resource::<Atlas>().view
}

fn rolled(app: &App, painting: Entity) -> f32 {
    app.world().get::<Roll>(painting).expect("a painting").at
}

/// Puts the pointer somewhere, with its button down or not.
fn touch(app: &mut App, at: Vec2, down: bool) {
    let mut windows = app.world_mut().query::<&mut Window>();
    let mut window = windows.single_mut(app.world_mut()).expect("a window");
    window.set_physical_cursor_position(Some(DVec2::new(at.x as f64, at.y as f64)));
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    if down {
        buttons.press(MouseButton::Left);
    } else {
        buttons.release(MouseButton::Left);
    }
    app.update();
}

#[test]
fn m_opens_the_place_then_the_journey_and_then_closes_both() {
    let mut app = app(SCREENS[0]);
    for expected in [Some(View::Here), Some(View::Journey), None] {
        press(&mut app, KeyCode::KeyM);
        assert_eq!(view(&app), expected);
    }
}

#[test]
fn the_scroll_closes_from_where_it_is_and_can_be_opened_again_halfway() {
    let mut root = AtlasRoot {
        canvas: Canvas(SCREENS[0].into()),
        age: 0.1,
        leaving: None,
        view: View::Journey,
    };
    let half = root.open();
    root.leave();
    assert!(
        (root.open() - half).abs() < 0.001,
        "it jumps when it closes"
    );
    root.age = ROLL_UP * 0.5;
    let less = root.open();
    assert!(less < half);
    root.stay();
    assert!((root.open() - less).abs() < 0.001, "it jumps when it opens");
    root.age += 0.05;
    assert!(root.open() > less);
}

#[test]
fn the_small_map_opens_the_place_and_escape_leaves_it() {
    let mut app = app(SCREENS[0]);
    let small = app.world_mut().spawn(Action::Open(View::Here)).id();
    point(&mut app, small, Interaction::Pressed);
    assert_eq!(view(&app), Some(View::Here));
    wish(&mut app, |intent| intent.cancel = true);
    assert_eq!(view(&app), None);
}

#[test]
fn from_the_journey_escape_goes_one_step_back_at_a_time() {
    let mut app = app(SCREENS[0]);
    journey(&mut app, 0.0);
    wish(&mut app, |intent| intent.confirm = true);
    assert_eq!(view(&app), Some(View::Here));
    wish(&mut app, |intent| intent.cancel = true);
    assert_eq!(view(&app), Some(View::Journey));
    wish(&mut app, |intent| intent.cancel = true);
    assert_eq!(view(&app), None);
}

#[test]
fn nothing_opens_over_a_conversation_or_the_bag() {
    let mut app = app(SCREENS[0]);
    app.world_mut().resource_mut::<RunDialogue>().active = true;
    press(&mut app, KeyCode::KeyM);
    assert_eq!(view(&app), None);
    app.world_mut().resource_mut::<RunDialogue>().active = false;
    app.world_mut().resource_mut::<InventoryOpen>().0 = true;
    press(&mut app, KeyCode::KeyM);
    assert_eq!(view(&app), None);
}

#[test]
fn nobody_walks_on_while_the_atlas_is_open() {
    let mut app = app(SCREENS[0]);
    journey(&mut app, 0.0);
    wish(&mut app, |intent| {
        intent.move_dir = Some(IVec2::NEG_X);
        intent.confirm = true;
    });
    let intent = app.world().resource::<Intent>();
    assert!(intent.move_dir.is_none() && !intent.confirm);
}

#[test]
fn an_arrow_leads_onward_and_the_paper_ends_softly() {
    for (screen, onward) in [(SCREENS[0], IVec2::NEG_X), (SCREENS[5], IVec2::Y)] {
        let mut app = app(screen);
        let end = Plan::new(Canvas(screen.into())).furthest();
        let painting = journey(&mut app, end - 600.0);
        let mut before = rolled(&app, painting);
        for _ in 0..60 {
            wish(&mut app, |intent| intent.move_dir = Some(onward));
            let now = rolled(&app, painting);
            assert!(now >= before - 40.0, "{screen:?}: thrown back to {now}");
            assert!(now < end + 60.0, "{screen:?}: rolled past the end to {now}");
            before = now;
        }
        for _ in 0..30 {
            app.update();
        }
        assert_eq!(rolled(&app, painting), end, "{screen:?}");
        for _ in 0..12 {
            wish(&mut app, |intent| intent.move_dir = Some(-onward));
        }
        assert!(rolled(&app, painting) < end - 100.0, "{screen:?}: stuck");
    }
}

#[test]
fn the_wheel_rolls_on_when_it_is_turned_towards_the_player() {
    let mut app = app(SCREENS[0]);
    let painting = journey(&mut app, 400.0);
    app.world_mut().write_message(MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: -2.0,
        window: Entity::PLACEHOLDER,
        phase: TouchPhase::Moved,
    });
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(rolled(&app, painting), 400.0 + 2.0 * NOTCH);
}

#[test]
fn a_finger_that_rolls_the_paper_does_not_press_what_lies_on_it() {
    let mut app = app(SCREENS[0]);
    let painting = journey(&mut app, 400.0);
    let here = (OnPaper, Action::Open(View::Here), Interaction::None);
    let here = app.world_mut().spawn(here).id();
    // to the right is onward
    let from = Vec2::new(600.0, 300.0);
    app.world_mut()
        .entity_mut(here)
        .insert(Interaction::Pressed);
    touch(&mut app, from, true);
    touch(&mut app, from + Vec2::X * 80.0, true);
    assert_eq!(rolled(&app, painting), 480.0);
    app.world_mut().entity_mut(here).insert(Interaction::None);
    touch(&mut app, from + Vec2::X * 80.0, false);
    assert_eq!(view(&app), Some(View::Journey), "a drag opened the place");
    // a finger that only trembles means it
    app.world_mut()
        .entity_mut(here)
        .insert(Interaction::Pressed);
    touch(&mut app, from, true);
    touch(&mut app, from + Vec2::X * 4.0, true);
    app.world_mut()
        .entity_mut(here)
        .insert(Interaction::Hovered);
    touch(&mut app, from + Vec2::X * 4.0, false);
    assert_eq!(view(&app), Some(View::Here));
}

#[test]
fn a_seal_leads_to_its_chapter_and_the_ring_back_to_the_party() {
    let mut app = app(SCREENS[0]);
    let plan = Plan::new(Canvas(SCREENS[0].into()));
    let painting = journey(&mut app, 2000.0);
    for (key, to) in [
        (KeyCode::Digit2, plan.begins(1) - 24.0),
        (KeyCode::Digit3, plan.centred(plan.along((2, 1)))),
        (KeyCode::Digit7, plan.begins(6) - 24.0),
    ] {
        press(&mut app, key);
        for _ in 0..90 {
            app.update();
        }
        assert_eq!(rolled(&app, painting), to, "{key:?}");
    }
    // also from the map of the place
    app.world_mut().resource_mut::<Atlas>().open(View::Here);
    press(&mut app, KeyCode::Digit1);
    assert_eq!(view(&app), Some(View::Journey));
}

#[test]
fn the_page_lists_what_the_party_knows_and_what_is_left_to_do_first() {
    let mut app = app(SCREENS[0]);
    let mut scene = app.world_mut().resource_mut::<RunSceneState>();
    let names = |scene: &RunSceneState| -> Vec<&str> {
        things(scene).iter().map(|thing| thing.name).collect()
    };
    // the spring has not been found yet
    assert_eq!(names(&scene), ["要紧的事", "拦路的妖物", "去路未开"]);
    scene.markers[0].cleared = true;
    scene.at = Some(scene.markers[2].at);
    assert_eq!(
        names(&scene),
        ["拦路的妖物", "清水", "要紧的事", "去路未开"]
    );
    assert!(things(&scene)[2].done);
    for marker in &mut scene.markers {
        marker.cleared = true;
    }
    assert_eq!(names(&scene).last(), Some(&"去路"));
}

#[test]
fn the_arrows_choose_a_line_and_confirm_sends_the_hero_there() {
    let mut app = app(SCREENS[0]);
    app.world_mut().resource_mut::<Atlas>().open(View::Here);
    wish(&mut app, |intent| intent.confirm = true);
    assert_eq!(view(&app), Some(View::Here), "nothing was chosen yet");
    for chosen in [0, 1, 2, 0] {
        wish(&mut app, |intent| intent.down = true);
        assert_eq!(app.world().resource::<Looking>().0, Some(chosen));
    }
    wish(&mut app, |intent| intent.up = true);
    wish(&mut app, |intent| intent.up = true);
    assert_eq!(app.world().resource::<Looking>().0, Some(1));
    wish(&mut app, |intent| intent.confirm = true);
    assert_eq!(view(&app), None);
    let scene = app.world().resource::<RunSceneState>();
    assert_eq!(scene.errand, Some(Target::Marker(1)));
    assert!(!scene.route.is_empty());
}

#[test]
fn looking_at_a_line_chooses_it_and_a_press_sends_the_hero() {
    let mut app = app(SCREENS[0]);
    app.world_mut().resource_mut::<Atlas>().open(View::Here);
    let line = (Action::Go(0, None), Interaction::None);
    let line = app.world_mut().spawn(line);
    let line = line.id();
    app.update();
    point(&mut app, line, Interaction::Hovered);
    assert_eq!(app.world().resource::<Looking>().0, Some(0));
    assert_eq!(view(&app), Some(View::Here));
    point(&mut app, line, Interaction::Pressed);
    assert_eq!(view(&app), None);
    let scene = app.world().resource::<RunSceneState>();
    assert_eq!(scene.errand, Some(Target::Marker(0)));
}

#[test]
fn every_part_of_a_mechanism_is_on_the_map_until_it_has_been_tried() {
    let mut app = app(SCREENS[0]);
    let mut scene = app.world_mut().resource_mut::<RunSceneState>();
    let mut mechanism = SceneMarker::new(NodeKind::Puzzle, "spot", 0);
    let parts = [3.0, 9.0, 15.0].map(|x| Vec2::new(x, 12.0));
    mechanism.at = parts[0];
    scene.markers = vec![mechanism];
    scene.parts = parts.to_vec();
    let part = |n: usize| (parts[n], Some(Target::Part(0, n)));
    assert_eq!(things(&scene)[0].parts, [part(0), part(1), part(2)]);
    scene.refused.push(0);
    let left = &things(&scene)[0];
    assert_eq!(left.parts, [part(1), part(2)]);
    // its line leads to the nearest, a mark on the map to its own
    assert_eq!(left.part(None, scene.at), Some(part(1)));
    assert_eq!(left.part(Some(1), scene.at), Some(part(2)));
    scene.markers[0].cleared = true;
    assert_eq!(things(&scene)[0].parts, [(parts[0], None)]);
}
