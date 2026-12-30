//! From `Intent` to what it changes, on a sketched location with a pond in the middle.

use std::time::Duration;

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    state::app::StatesPlugin,
};

use super::super::{
    atlas::Atlas,
    event, hud, save,
    stages::{STAGES, Stage},
    staging, standing,
};
use super::*;
use crate::game::{
    InteractiveInputState,
    core::GameFont,
    ui::Canvas,
    world::{
        PlaceCamera, map_of,
        painting::{self, Scenery},
        place::world,
    },
};

const SPAWN: Vec2 = Vec2::new(4.0, 12.0);
const SPOT: Vec2 = Vec2::new(4.0, 15.0);
const EXIT: Vec2 = Vec2::new(20.0, 12.0);

fn in_pond(p: Vec2) -> bool {
    p.distance(Vec2::new(12.0, 12.0)) < 4.0
}

fn app(markers: Vec<SceneMarker>) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin).init_state::<AppState>();
    let place = Place::sketch(
        &[
            ("spawn", SPAWN),
            ("spot", SPOT),
            ("exit", EXIT),
            ("puzzle1", Vec2::new(3.0, 18.0)),
            ("puzzle2", Vec2::new(6.5, 18.0)),
            ("puzzle3", Vec2::new(10.0, 19.0)),
        ],
        in_pond,
    );
    let mut places = Assets::<Place>::default();
    let handle = places.add(place);
    let mut scene = RunSceneState::new(MapKind::MoonEchoCorridor, markers);
    scene.intro_shown = true;
    let mut rng = Rng(42);
    let mut run = RunState::new(&mut rng);
    run.accept_journey_task();
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(33));
    app.insert_resource(places)
        .insert_resource(Scenery::bare("sketch", STAGES[0][0].mood, handle))
        .insert_resource(scene)
        .insert_resource(run)
        .insert_resource(rng)
        .insert_resource(time)
        .insert_resource(GameFont::default())
        .insert_resource(PlayerStats::default())
        .init_resource::<Intent>()
        .init_resource::<InventoryOpen>()
        .init_resource::<Atlas>()
        .init_resource::<RunDialogue>()
        .add_message::<Notice>()
        .add_message::<Happening>()
        .add_systems(
            Update,
            (event::run_dialogue_input, place_stage, walk, watch).chain(),
        );
    app.update();
    // the state machine is not run here: enemies only move while the stage is on
    app.insert_resource(State::new(AppState::RunScene));
    app
}

fn one(kind: NodeKind) -> App {
    app(vec![SceneMarker::new(kind, "spot", 0)])
}

fn scene(app: &App) -> &RunSceneState {
    app.world().resource()
}

fn stand(app: &mut App, at: Vec2) {
    app.world_mut().resource_mut::<RunSceneState>().at = Some(at);
}

fn confirm(app: &mut App) {
    app.insert_resource(NextState::<AppState>::Unchanged);
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
}

fn hold(app: &mut App, dir: IVec2, frames: usize) {
    for _ in 0..frames {
        app.world_mut().resource_mut::<Intent>().move_dir = Some(dir);
        app.update();
    }
}

/// Lets a walk that was set off for play out.
fn arrive(app: &mut App) {
    for _ in 0..600 {
        app.update();
        if scene(app).route.is_empty() && scene(app).velocity == Vec2::ZERO {
            return;
        }
    }
    panic!("still walking after 20 s at {:?}", scene(app).at);
}

fn set_off(app: &mut App, to: Vec2, errand: Option<Target>) {
    app.world_mut()
        .resource_scope(|world, mut scene: Mut<RunSceneState>| {
            let place = world
                .resource::<Assets<Place>>()
                .get(&world.resource::<Scenery>().place)
                .expect("sketch");
            assert!(scene.go(place, to, errand), "no way to {to}");
        });
}

fn heading(app: &App) -> Option<AppState> {
    match app.world().resource::<NextState<AppState>>() {
        NextState::Pending(state) => Some(*state),
        _ => None,
    }
}

fn opening(app: &App) -> Opening {
    app.world().resource::<PendingEncounter>().opening
}

fn finish(app: &mut App, won: bool) {
    app.world_mut()
        .resource_mut::<RunSceneState>()
        .finish_battle(won);
    app.insert_resource(NextState::<AppState>::Unchanged);
}

fn saved_and_restored(app: &App) -> RunSceneState {
    let world = app.world();
    let raw = save::serialize_run(
        world.resource(),
        world.resource(),
        world.resource(),
        world.get_resource(),
    );
    save::deserialize_run(&raw)
        .expect("checkpoint loads")
        .scene
        .expect("checkpoint keeps the stage")
}

#[test]
fn nobody_walks_on_water() {
    let dirs = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    let mut app = app(vec![]);
    for start in [
        Vec2::new(12.0, 5.0),
        Vec2::new(5.0, 12.0),
        Vec2::new(12.0, 19.0),
        Vec2::new(18.0, 9.0),
    ] {
        for (x, y) in dirs {
            stand(&mut app, start);
            for _ in 0..90 {
                hold(&mut app, IVec2::new(x, y), 1);
                let at = scene(&app).at.unwrap();
                assert!(!in_pond(at), "{at} is in the pond");
            }
        }
    }
}

#[test]
fn all_eight_directions_move_that_way_on_the_screen() {
    let frame = Place::sketch(&[], |_| false).frame;
    let mut app = app(vec![]);
    for (x, y) in [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ] {
        let start = Vec2::new(5.0, 18.0);
        stand(&mut app, start);
        app.world_mut().resource_mut::<RunSceneState>().velocity = Vec2::ZERO;
        hold(&mut app, IVec2::new(x, y), 12);
        let moved = scene(&app).at.unwrap() - start;
        let seen = frame.plane(crate::game::world::world(moved, 0.0)) - frame.plane(Vec3::ZERO);
        assert!(moved.length() > 0.8, "{x},{y} moved {moved}");
        // down is positive in the intent, up in the picture
        let way = |by: f32| {
            if by.abs() > 0.05 {
                by.signum() as i32
            } else {
                0
            }
        };
        assert_eq!((way(seen.x), way(-seen.y)), (x, y));
    }
}

#[test]
fn a_click_across_the_pond_walks_around_it() {
    let mut app = app(vec![]);
    set_off(&mut app, Vec2::new(18.5, 12.0), None);
    while !scene(&app).route.is_empty() {
        app.update();
        assert!(!in_pond(scene(&app).at.unwrap()));
    }
    assert!(scene(&app).at.unwrap().distance(Vec2::new(18.5, 12.0)) < 0.4);
}

#[test]
fn walking_past_a_story_does_not_start_it_and_its_choice_is_recorded_once() {
    let mut app = one(NodeKind::Story);
    set_off(&mut app, SPOT + Vec2::X, None);
    arrive(&mut app);
    assert!(!app.world().resource::<RunDialogue>().active && !scene(&app).markers[0].cleared);
    confirm(&mut app);
    assert!(app.world().resource::<RunDialogue>().active && scene(&app).markers[0].cleared);
    assert!(app.world().resource::<RunState>().narrative_log.is_empty());
    let last = app.world().resource::<RunDialogue>().pages.len() - 1;
    app.world_mut().resource_mut::<RunDialogue>().idx = last;
    confirm(&mut app);
    assert_eq!(app.world().resource::<RunState>().narrative_log.len(), 1);
    assert!(app.world().resource::<RunDialogue>().resolved);
}

#[test]
fn a_click_on_somebody_walks_up_and_talks() {
    let fox = SceneMarker::new(NodeKind::Event, "spot", content::EV_FOX1);
    let mut app = app(vec![fox]);
    set_off(&mut app, SPOT, Some(Target::Marker(0)));
    arrive(&mut app);
    assert!(app.world().resource::<RunDialogue>().active);
    assert!(
        scene(&app).at.unwrap().distance(SPOT) > 0.5,
        "stops in front of them"
    );
}

#[test]
fn a_click_uses_what_was_clicked_and_not_what_stands_beside_it() {
    let mut app = app(vec![
        SceneMarker::new(NodeKind::Event, "spot", content::EV_FOX1),
        SceneMarker::new(NodeKind::Spring, "spot", 0),
    ]);
    // one who stands in the pond, and a spring on the shore where the hero has to stop
    let bather = Vec2::new(8.6, 12.0);
    let mut stage = app.world_mut().resource_mut::<RunSceneState>();
    stage.markers[0].at = bather;
    stage.markers[1].at = Vec2::new(7.4, 12.0);
    set_off(&mut app, bather, Some(Target::Marker(0)));
    arrive(&mut app);
    let used: Vec<bool> = scene(&app).markers.iter().map(|m| m.cleared).collect();
    assert_eq!(used, [true, false]);
}

#[test]
fn the_mechanism_resets_on_a_mistake_and_pays_once() {
    let mut app = app(vec![SceneMarker::new(NodeKind::Puzzle, "puzzle1", 0)]);
    app.world_mut()
        .resource_mut::<RunState>()
        .accept_route_commission(NodeKind::Puzzle);
    let before = app.world().resource::<PlayerStats>().max_mp;
    let touch = |app: &mut App, part: usize| {
        let spot = scene(app).parts[part];
        stand(app, spot);
        confirm(app);
    };
    // the first touch reads the clues
    touch(&mut app, 0);
    assert!(app.world().resource::<RunDialogue>().active && scene(&app).touched.is_empty());
    app.world_mut().resource_mut::<RunDialogue>().active = false;
    touch(&mut app, 0);
    assert_eq!(scene(&app).touched, [0]);
    touch(&mut app, 2);
    assert!(scene(&app).touched.is_empty() && !scene(&app).markers[0].cleared);
    let run = app.world().resource::<RunState>();
    assert_eq!(
        (
            run.puzzle_mistakes,
            run.route_puzzles_solved,
            run.route_contacts_helped
        ),
        (1, 0, 0)
    );
    for part in 0..3 {
        touch(&mut app, part);
    }
    assert!(scene(&app).markers[0].cleared && scene(&app).gate_open());
    for _ in 0..3 {
        app.update();
    }
    let run = app.world().resource::<RunState>();
    assert_eq!(
        (run.route_puzzles_solved, run.route_contacts_helped),
        (1, 1)
    );
    assert_eq!(app.world().resource::<PlayerStats>().max_mp, before + 3);
}

#[test]
fn the_way_out_opens_once_the_required_things_are_done() {
    let mut app = app(vec![
        SceneMarker::new(NodeKind::Story, "spot", 0),
        SceneMarker::new(NodeKind::Guide, "spot", 0),
    ]);
    stand(&mut app, EXIT);
    app.update();
    assert_eq!(
        (heading(&app), app.world().resource::<RunState>().stage),
        (None, 0)
    );
    assert_eq!(
        app.world().resource::<Messages<Notice>>().len(),
        1,
        "says why, once"
    );
    app.update();
    assert_eq!(app.world().resource::<Messages<Notice>>().len(), 1);
    app.world_mut().resource_mut::<RunSceneState>().markers[0].cleared = true;
    app.update();
    let run = app.world().resource::<RunState>();
    assert_eq!((run.stage, run.completed_journey_tasks.len()), (1, 1));
    assert_eq!(heading(&app), Some(AppState::NodeMap));
}

#[test]
fn a_fight_can_be_fled_and_fought_again() {
    for kind in [NodeKind::Fight, NodeKind::Elite] {
        let mut app = one(kind);
        for won in [false, false, true] {
            let foe = scene(&app).markers[0].at;
            stand(&mut app, foe - Vec2::Y);
            confirm(&mut app);
            assert_eq!(heading(&app), Some(AppState::Battle), "{kind:?}");
            assert!(
                !saved_and_restored(&app).markers[0].cleared,
                "saved mid-fight"
            );
            finish(&mut app, won);
            assert_eq!(scene(&app).markers[0].cleared, won);
        }
    }
}

#[test]
fn enemies_give_chase_and_catch_whoever_stands_still() {
    let mut app = one(NodeKind::Fight);
    app.world_mut().resource_mut::<RunState>().stage = 1;
    stand(&mut app, SPOT + Vec2::new(3.0, 0.0));
    let mut spotted = false;
    for _ in 0..240 {
        app.update();
        spotted |= scene(&app).markers[0].watch.chasing;
        if heading(&app).is_some() {
            break;
        }
    }
    assert!(spotted);
    assert_eq!(
        (heading(&app), opening(&app)),
        (Some(AppState::Battle), Opening::Caught)
    );
    // it holds off after the hero has fled
    finish(&mut app, false);
    for _ in 0..60 {
        app.update();
        assert_eq!(heading(&app), None);
    }
}

#[test]
fn whoever_comes_back_to_the_game_is_left_alone_at_first() {
    let mut app = one(NodeKind::Fight);
    app.world_mut().resource_mut::<RunState>().stage = 1;
    stand(&mut app, SPOT + Vec2::new(0.8, 0.0));
    let world = app.world();
    let saved = save::serialize_run(
        world.resource(),
        world.resource(),
        world.resource(),
        Some(scene(&app)),
    );
    let scene = save::deserialize_run(&saved).unwrap().scene.unwrap();
    app.insert_resource(scene);
    let mut met = |seconds: f32| {
        (0..(seconds / 0.033) as usize).any(|_| {
            app.update();
            heading(&app).is_some()
        })
    };
    assert!(!met(4.5), "it strikes at once");
    assert!(met(3.0), "it never strikes");
}

#[test]
fn whoever_has_lost_here_is_not_caught_again() {
    let mut app = one(NodeKind::Fight);
    let mut run = app.world_mut().resource_mut::<RunState>();
    (run.stage, run.lost_here) = (1, 1);
    stand(&mut app, SPOT + Vec2::new(3.0, 0.0));
    for _ in 0..240 {
        app.update();
        if heading(&app).is_some() {
            break;
        }
    }
    assert_eq!(
        (heading(&app), opening(&app)),
        (Some(AppState::Battle), Opening::Even)
    );
}

#[test]
fn an_enemy_that_has_not_noticed_is_ambushed() {
    let mut app = one(NodeKind::Fight);
    app.world_mut().resource_mut::<RunState>().stage = 1;
    // it faces +x: come from behind
    stand(&mut app, SPOT - Vec2::X * 1.8);
    confirm(&mut app);
    assert_eq!(
        (heading(&app), opening(&app)),
        (Some(AppState::Battle), Opening::Ambush)
    );
}

#[test]
fn enemies_do_not_see_across_the_pond_or_leave_their_ground() {
    let mut app = one(NodeKind::Fight);
    app.world_mut().resource_mut::<RunState>().stage = 1;
    stand(&mut app, Vec2::new(20.0, 8.0));
    for _ in 0..900 {
        app.update();
        let foe = &scene(&app).markers[0];
        assert!(!foe.watch.chasing && foe.at.distance(foe.home) < 3.0 && !in_pond(foe.at));
    }
}

#[test]
fn the_boss_waits_for_the_end_of_the_talk() {
    let mut app = one(NodeKind::Boss);
    stand(&mut app, SPOT - Vec2::Y);
    confirm(&mut app);
    assert!(app.world().resource::<RunDialogue>().active && heading(&app).is_none());
    for _ in 0..20 {
        if heading(&app).is_none() {
            confirm(&mut app);
        }
    }
    assert_eq!(
        (heading(&app), scene(&app).battle_marker),
        (Some(AppState::Battle), Some(0))
    );
}

#[test]
fn a_mimic_stays_a_mimic_until_it_is_beaten() {
    let mut app = one(NodeKind::Chest);
    let seed = (1..100)
        .map(|n: u64| n.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .find(|seed| Rng(*seed).unit() < 0.20)
        .expect("one seed in five wakes the mimic");
    app.insert_resource(Rng(seed));
    stand(&mut app, SPOT - Vec2::Y);
    for attempt in 0..6 {
        confirm(&mut app);
        assert_eq!(heading(&app), Some(AppState::Battle));
        // whoever has seen its teeth keeps his hand back
        let bites = attempt == 0;
        assert_eq!(opening(&app), Opening::Chest { bites });
        finish(&mut app, false);
        let restored = saved_and_restored(&app);
        assert!(restored.mimic_awake && !restored.markers[0].cleared);
    }
    confirm(&mut app);
    finish(&mut app, true);
    assert!(scene(&app).markers[0].cleared && !scene(&app).mimic_awake);
}

/// The shipped locations: everything a stage puts somewhere can be walked to.
#[test]
fn every_spot_of_every_location_can_be_reached() {
    let mut wrong = Vec::new();
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let place = Place::shipped(stage.place);
            let mut run = RunState::new(&mut Rng(7));
            (run.chapter, run.stage) = (chapter, index);
            let mut needed: Vec<String> = (1..60)
                .flat_map(|seed| stage_markers(&mut run, stage, &mut Rng(seed)))
                .map(|m| m.spot)
                .collect();
            if !run.is_boss_stage() {
                needed.push("exit".into());
            }
            if stage.puzzle {
                let parts = puzzle::riddle(run.journey_map()).parts.len();
                needed.extend(puzzle::PARTS.iter().take(parts).map(|p| p.to_string()));
            }
            needed.sort();
            needed.dedup();
            for (spot, who, ..) in stage.folk {
                if place.anchor(spot, 0.3).is_none() {
                    wrong.push(format!(
                        "stage {chapter}-{index} {}: {spot} of {who}",
                        stage.place
                    ));
                }
            }
            let spawn = place
                .anchor("spawn", BODY)
                .unwrap_or_else(|| panic!("{}: no spawn", stage.place));
            for spot in needed {
                let there = place
                    .anchor(&spot, BODY)
                    .is_some_and(|a| place.ground.path(spawn.at, a.at, BODY).is_some());
                if !there {
                    wrong.push(format!("stage {chapter}-{index} {}: {spot}", stage.place));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The shipped locations: from anything to anything else, a click leads there and uses what was clicked.
#[test]
fn a_click_leads_to_anything_in_any_location() {
    let walks = |chapter: usize, index: usize, stage: &Stage| -> Vec<String> {
        let place = Place::shipped(stage.place);
        let mut run = RunState::new(&mut Rng(7));
        (run.chapter, run.stage) = (chapter, index);
        // one roll with everything the stage can hold
        let markers = (1..60)
            .map(|seed| stage_markers(&mut run, stage, &mut Rng(seed)))
            .max_by_key(Vec::len)
            .unwrap_or_default();
        let mut scene = RunSceneState::new(run.journey_map(), markers);
        scene.place(&place);
        scene.make_room(&place, standing::crowd(&run, &scene, &place));
        let spawn = scene.at.unwrap();
        let mut things: Vec<Target> = (0..scene.markers.len()).map(Target::Marker).collect();
        things.retain(
            |t| !matches!(t, Target::Marker(i) if scene.markers[*i].kind == NodeKind::Puzzle),
        );
        if let Some(i) = scene
            .markers
            .iter()
            .position(|m| m.kind == NodeKind::Puzzle)
        {
            things.extend((0..scene.parts.len()).map(|part| Target::Part(i, part)));
        }
        let mut wrong = Vec::new();
        let mut walk = |from: Vec2, thing: Target| {
            (scene.at, scene.velocity) = (Some(from), Vec2::ZERO);
            let to = scene.position_of(thing);
            if !scene.go(&place, to, Some(thing)) {
                wrong.push(format!(
                    "{chapter}-{index} {}: no way from {from} to {thing:?}",
                    stage.place
                ));
                return from;
            }
            let mut long = 0.0;
            let mut at = from;
            for corner in &scene.route {
                long += at.distance(*corner);
                at = *corner;
            }
            let frames = (long / RUN * 1.6 + 2.0) * 30.0;
            for _ in 0..frames as usize {
                let used = follow(&mut scene, &place, 1.0 / 30.0);
                if used == Some(thing) {
                    return scene.at.unwrap();
                }
                if scene.route.is_empty() {
                    break;
                }
            }
            wrong.push(format!(
                "{chapter}-{index} {}: from {from} to {thing:?} at {to} the hero gets to {} with {} corners left",
                stage.place, scene.at.unwrap(), scene.route.len()
            ));
            scene.at.unwrap()
        };
        for first in &things {
            for second in things.iter().filter(|t| *t != first) {
                let at = walk(spawn, *first);
                walk(at, *second);
            }
        }
        wrong
    };
    let stages = STAGES.iter().enumerate().flat_map(|(chapter, stages)| {
        let numbered = stages.iter().enumerate();
        numbered.map(move |(index, stage)| (chapter, index, stage))
    });
    let walks = &walks;
    let wrong: Vec<String> = std::thread::scope(|all| {
        let each: Vec<_> = stages
            .map(|(chapter, index, stage)| all.spawn(move || walks(chapter, index, stage)))
            .collect();
        each.into_iter()
            .flat_map(|one| one.join().unwrap())
            .collect()
    });
    assert!(
        wrong.is_empty(),
        "{} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The shipped locations: wherever somebody can stand, the picture shows ground or at most a puddle.
#[test]
fn nobody_can_walk_on_water() {
    const PUDDLE: f32 = 0.08;
    /// A gap between two stepping stones is crossed without wet feet.
    const STRIDE: f32 = 0.4;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/places");
    let mut wrong = Vec::new();
    for dir in std::fs::read_dir(root).expect("locations") {
        let dir = dir.expect("a location").path();
        let read = |file: &str| {
            std::fs::read(dir.join(file))
                .unwrap_or_else(|error| panic!("{}/{file}: {error}", dir.display()))
        };
        let place = Place::from_bytes(&read("ground.place")).expect("the ground");
        let picture = Image::from_buffer(
            &read("height.webp"),
            ImageType::Extension("webp"),
            CompressedImageFormats::NONE,
            false,
            ImageSampler::default(),
            RenderAssetUsages::default(),
        )
        .expect("the height picture");
        // what is drawn where this point would be: whether it is firm, and how high it is
        let drawn = |p: Vec2, height: f32| {
            let at = place.frame.uv(world(p, height)) * picture.size().as_vec2();
            let c = picture.get_color_at(at.x as u32, at.y as u32).ok()?;
            Some((c.to_linear().blue < 0.25, painting::picture_height(c)))
        };
        let under_water = |p: Vec2| {
            const NEAR: f32 = 0.03;
            let ground = place.ground.height(p) + PUDDLE + NEAR;
            (0..50).map(|i| ground + i as f32 * 0.05).any(|height| {
                drawn(p, height).is_some_and(|(firm, seen)| !firm && (seen - height).abs() < NEAR)
            })
        };
        let firm = |p: Vec2| {
            let ground = place.ground.height(p);
            drawn(p, ground).is_none_or(|(firm, seen)| firm || seen > ground - PUDDLE)
        };
        let over_water = |p: Vec2| {
            let turns = (0..8).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4));
            !firm(p) && !turns.into_iter().any(|turn| firm(p + turn * STRIDE))
        };
        let step = 0.2;
        let wet: Vec<Vec2> = (-200..200)
            .flat_map(|x| (-200..200).map(move |y| Vec2::new(x as f32, y as f32) * step))
            .filter(|p| place.ground.fits(*p, BODY) && (under_water(*p) || over_water(*p)))
            .collect();
        if let Some(first) = wet.first() {
            wrong.push(format!(
                "{}: {} spots, one at {first}",
                dir.file_name().unwrap_or_default().display(),
                wet.len()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_held_finger_leads_the_hero_and_a_tap_does_not() {
    let start = Vec2::new(400.0, 300.0);
    let mut lead = Lead::new(start, 10.0);
    assert!(!lead.turns(start, 10.2, false), "still a tap");
    assert!(lead.turns(start, 10.3, false));
    assert!(!lead.turns(start, 10.35, false), "asked again too soon");
    assert!(lead.turns(start, 10.45, false));
}

#[test]
fn a_finger_on_somebody_keeps_the_errand_until_it_moves_away() {
    let start = Vec2::new(400.0, 300.0);
    let mut lead = Lead::new(start, 10.0);
    assert!(!lead.turns(start + Vec2::splat(4.0), 11.0, true));
    assert!(lead.turns(start + Vec2::X * 60.0, 11.0, true));
}

/// A world that tells what is told on arrival and after the boss.
fn telling(run: RunState, markers: Vec<SceneMarker>) -> App {
    let mut app = app(markers);
    let telling = (open_journey_intro, take_cord, end_chapter).chain();
    app.add_systems(Update, telling.after(walk));
    app.insert_resource(run);
    app.world_mut().resource_mut::<RunSceneState>().intro_shown = false;
    app
}

fn at_stage(chapter: usize, stage: usize) -> RunState {
    let mut run = RunState::new(&mut Rng(5));
    run.chapter = chapter;
    run.stage = stage;
    run
}

/// The first words of every page until nothing more is told.
fn hear(app: &mut App) -> Vec<String> {
    let mut heard = Vec::new();
    for _ in 0..60 {
        app.update();
        let dialogue = app.world().resource::<RunDialogue>();
        let Some(page) = dialogue.page().filter(|_| dialogue.active) else {
            break;
        };
        heard.push(page.text.chars().take(12).collect());
        app.world_mut().resource_mut::<Intent>().confirm = true;
    }
    heard
}

/// The app that comes of what `app` would have saved.
fn reopened(app: &App) -> App {
    let world = app.world();
    let raw = save::serialize_run(
        world.resource(),
        world.resource(),
        world.resource(),
        world.get_resource(),
    );
    let saved = save::deserialize_run(&raw).expect("checkpoint loads");
    let mut app = telling(saved.run, Vec::new());
    app.insert_resource(saved.scene.expect("checkpoint keeps the stage"));
    app
}

/// Reads on until somebody of the party speaks.
fn hear_out_the_narration(app: &mut App) {
    for _ in 0..20 {
        let dialogue = app.world().resource::<RunDialogue>();
        if dialogue.page().is_some_and(|page| page.who.is_some()) {
            return;
        }
        app.world_mut().resource_mut::<Intent>().confirm = true;
        app.update();
    }
    panic!("nobody of the party speaks");
}

#[test]
fn the_camera_shows_what_the_opening_tells_about_and_then_the_hero() {
    let mut app = telling(at_stage(2, 1), Vec::new());
    app.insert_resource(Canvas(Vec2::new(1280.0, 720.0)))
        .insert_resource(State::new(AppState::RunScene))
        .add_systems(Update, staging::frame_scene.after(end_chapter));
    let camera = app.world_mut().spawn(PlaceCamera::default()).id();
    let shown = |app: &App| {
        let camera = app.world().get::<PlaceCamera>(camera).unwrap();
        (map_of(camera.target).distance(SPAWN), camera.zoom)
    };
    app.update();
    let (away, far) = shown(&app);
    hear_out_the_narration(&mut app);
    let (beside, near) = shown(&app);
    assert!(far < 0.5 && near > 1.0, "{far} {near}");
    assert!(beside < away, "{beside} {away}");
}

#[test]
fn a_chapter_begins_with_its_card_once() {
    for chapter in 0..super::super::CHAPTER_COUNT {
        let card = page::pages(content::CHAPTER_CARDS[chapter]);
        let mut app = telling(at_stage(chapter, 0), Vec::new());
        let heard = hear(&mut app);
        assert_eq!(heard.len(), card.len() + 2, "chapter {chapter}: {heard:?}");
        assert!(card[0].text.starts_with(&heard[0]));
        assert_eq!(hear(&mut reopened(&app)), Vec::<String>::new());
        // the next stage only tells of itself
        let mut run = at_stage(chapter, 1);
        run.card_shown = true;
        assert_eq!(hear(&mut telling(run, Vec::new())).len(), 2);
    }
}

#[test]
fn what_becomes_of_a_boss_is_told_before_its_reward_even_after_a_break() {
    for (chapter, clear) in super::super::CHAPTER_CLEAR_REWARDS.iter().enumerate() {
        let stage = super::super::CHAPTERS[chapter].depth - 1;
        let mut run = at_stage(chapter, stage);
        run.current_fight = Some(FightRank::Boss);
        assert_eq!(run.after_victory(), AppState::RunScene);
        let mut app = telling(run, vec![SceneMarker::new(NodeKind::Boss, "spot", 0)]);
        {
            let mut scene = app.world_mut().resource_mut::<RunSceneState>();
            (scene.intro_shown, scene.battle_marker) = (true, Some(0));
        }
        finish(&mut app, true);
        app.update();
        assert!(app.world().resource::<RunDialogue>().active);
        assert_eq!(heading(&app), None, "no reward while it is told");
        // the window is closed over the first page
        let mut app = reopened(&app);
        assert_eq!(app.world().resource::<RunState>().current_fight, None);
        let told = hear(&mut app);
        let (run, pages) = (app.world().resource::<RunState>(), page::pages(clear.after));
        if chapter + 1 == CHAPTER_COUNT {
            // nothing is left to need: the journey ends
            assert_eq!(told.len(), pages.len() + 1);
            assert_eq!(heading(&app), Some(AppState::Ending));
            assert!(run.outcome.is_some());
            continue;
        }
        assert_eq!(told.len(), pages.len());
        assert_eq!(heading(&app), Some(AppState::Reward));
        assert_eq!(run.current_fight, Some(FightRank::Boss));
    }
}

fn bystander(at: Vec2, after: Option<usize>) -> Bystander {
    Bystander {
        at,
        reach: 1.6,
        says: Page::new("@aunt 「臭小子。」"),
        after,
    }
}

#[test]
fn whoever_only_stands_there_waits_until_nothing_else_is_near() {
    let mut app = one(NodeKind::Spring);
    app.world_mut()
        .resource_mut::<RunSceneState>()
        .bystanders
        .push(bystander(SPOT + Vec2::X, None));
    stand(&mut app, SPOT + Vec2::X * 0.6);
    assert_eq!(scene(&app).target(), Some(Target::Marker(0)));
    app.world_mut().resource_mut::<RunSceneState>().markers[0].cleared = true;
    assert_eq!(scene(&app).target(), Some(Target::Bystander(0)));
    confirm(&mut app);
    let talk = app.world().resource::<RunDialogue>();
    assert_eq!((talk.title.as_str(), talk.pages.len()), ("婶婶", 1));
}

#[test]
fn somebody_asleep_has_nothing_to_say() {
    let mut app = one(NodeKind::Story);
    app.world_mut()
        .resource_mut::<RunSceneState>()
        .bystanders
        .push(bystander(SPAWN, Some(0)));
    stand(&mut app, SPAWN);
    assert_eq!(scene(&app).target(), None);
    app.world_mut().resource_mut::<RunSceneState>().markers[0].cleared = true;
    assert_eq!(scene(&app).target(), Some(Target::Bystander(0)));
}

#[test]
fn water_is_left_for_somebody_who_needs_it() {
    let mut app = one(NodeKind::Spring);
    stand(&mut app, SPOT - Vec2::Y);
    confirm(&mut app);
    assert!(!scene(&app).markers[0].cleared);
    app.world_mut().resource_mut::<PlayerStats>().hp = 1;
    confirm(&mut app);
    assert!(scene(&app).markers[0].cleared);
    assert!(app.world().resource::<PlayerStats>().hp > 1);
}

#[test]
fn the_red_cord_is_taken_once_where_its_guard_fell() {
    let (chapter, stage) = content::CORD_STAGE;
    let run = at_stage(chapter, stage);
    let mut app = telling(run, vec![SceneMarker::new(NodeKind::Elite, "spot", 0)]);
    app.world_mut().resource_mut::<RunSceneState>().intro_shown = true;
    assert_eq!(hear(&mut app), Vec::<String>::new(), "it is still guarded");
    app.world_mut()
        .resource_mut::<RunSceneState>()
        .battle_marker = Some(0);
    finish(&mut app, true);
    assert_eq!(hear(&mut app).len(), content::RED_CORD.len());
    assert_eq!(hear(&mut app), Vec::<String>::new());
    assert_eq!(hear(&mut reopened(&app)), Vec::<String>::new());
}

/// A phone has no space bar.
#[test]
fn the_prompt_at_a_foe_names_its_key_only_to_who_has_keys() {
    let mut app = one(NodeKind::Fight);
    app.add_systems(Update, hud::point_out);
    let key = app
        .world_mut()
        .spawn((hud::PromptKey, Node::default()))
        .id();
    stand(&mut app, SPOT);
    let mut shown = |hand: InteractiveInputState| {
        app.insert_resource(hand);
        app.update();
        app.world().get::<Node>(key).unwrap().display != Display::None
    };
    assert!(shown(InteractiveInputState::default()));
    assert!(!shown(InteractiveInputState::of_a_finger()));
}
