//! CPU-only integration checks for Intent → real dialogue/map settlement.
use super::*;
use crate::game::roguelike::event;
use bevy::state::app::StatesPlugin;

fn app(marker: Option<NodeKind>) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin).init_state::<AppState>();
    let mut map = MapData::build(MapKind::MoonEchoCorridor);
    map.tiles = vec![vec![Tile::Path; MAP_W as usize]; MAP_H as usize];
    map.tiles[2][5] = Tile::Portal;
    let scene = RunSceneState {
        map: MapKind::MoonEchoCorridor,
        tiles: map.tiles.clone(),
        revealed: vec![vec![true; MAP_W as usize]; MAP_H as usize],
        col: 2,
        row: 2,
        facing_left: false,
        markers: marker
            .map(|kind| {
                vec![SceneMarker {
                    kind,
                    col: 3,
                    row: 2,
                    cleared: false,
                }]
            })
            .unwrap_or_default(),
        portals: vec![(5, 2)],
        flow: Vec::new(),
        hazards: Vec::new(),
        intro_shown: true,
        ..default()
    };
    let mut rng = Rng(42);
    let mut run = RunState::new(&mut rng);
    run.accept_journey_task();
    app.insert_resource(scene)
        .insert_resource(RunSceneMap(map))
        .insert_resource(run)
        .insert_resource(rng)
        .insert_resource(Time::<()>::default())
        .insert_resource(GameFont(Handle::default()))
        .insert_resource(PlayerStats::default())
        .insert_resource(Intent::default())
        .insert_resource(InventoryOpen::default())
        .insert_resource(RunDialogue::default())
        .add_systems(
            Update,
            (event::run_dialogue_input, run_scene_movement).chain(),
        );
    app
}

#[test]
fn walking_over_story_does_not_trigger_until_confirm_then_real_choice_records_reward() {
    let mut app = app(Some(NodeKind::Story));
    app.world_mut().resource_mut::<Intent>().move_dir = Some(IVec2::new(1, 0));
    app.update();
    assert_eq!(app.world().resource::<RunSceneState>().col, 3);
    assert!(!app.world().resource::<RunDialogue>().active);
    assert!(!app.world().resource::<RunSceneState>().markers[0].cleared);
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
    assert!(app.world().resource::<RunDialogue>().active);
    assert!(app.world().resource::<RunSceneState>().markers[0].cleared);
    assert!(app.world().resource::<RunState>().narrative_log.is_empty());
    let last = app.world().resource::<RunDialogue>().lines.len() - 1;
    app.world_mut().resource_mut::<RunDialogue>().idx = last;
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
    assert_eq!(app.world().resource::<RunState>().narrative_log.len(), 1);
    assert!(app.world().resource::<RunDialogue>().resolved);
}

#[test]
fn wrong_puzzle_retreat_and_retry_settle_marker_and_commission_once_only_on_correct_answer() {
    let mut app = app(Some(NodeKind::Puzzle));
    app.world_mut()
        .resource_mut::<RunState>()
        .accept_route_commission(NodeKind::Puzzle);
    let before = app.world().resource::<PlayerStats>().max_mp;
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
    let answer = app.world().resource::<RunDialogue>().puzzle_answer.unwrap();
    let last = app.world().resource::<RunDialogue>().lines.len() - 1;
    {
        let mut dialogue = app.world_mut().resource_mut::<RunDialogue>();
        dialogue.idx = last;
        dialogue.selected = (answer + 1) % 3;
    }
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
    assert!(!app.world().resource::<RunSceneState>().markers[0].cleared);
    assert_eq!(app.world().resource::<RunState>().puzzle_mistakes, 1);
    assert_eq!(app.world().resource::<RunState>().route_puzzles_solved, 0);
    assert_eq!(app.world().resource::<RunState>().route_contacts_helped, 0);
    assert_eq!(app.world().resource::<PlayerStats>().max_mp, before);
    app.world_mut().resource_mut::<RunDialogue>().selected = 3;
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
    assert!(!app.world().resource::<RunDialogue>().active);
    assert!(!app.world().resource::<RunSceneState>().markers[0].cleared);
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
    let answer = app.world().resource::<RunDialogue>().puzzle_answer.unwrap();
    let last = app.world().resource::<RunDialogue>().lines.len() - 1;
    {
        let mut dialogue = app.world_mut().resource_mut::<RunDialogue>();
        dialogue.idx = last;
        dialogue.selected = answer;
    }
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
    assert!(app.world().resource::<RunSceneState>().markers[0].cleared);
    assert_eq!(app.world().resource::<RunState>().route_puzzles_solved, 1);
    assert_eq!(app.world().resource::<RunState>().route_contacts_helped, 1);
    assert_eq!(app.world().resource::<PlayerStats>().max_mp, before + 3);
    assert!(
        app.world()
            .resource::<RunDialogue>()
            .pending_commission
            .is_none()
    );
    app.update();
    assert_eq!(app.world().resource::<RunState>().route_puzzles_solved, 1);
    assert_eq!(app.world().resource::<RunState>().route_contacts_helped, 1);
}

#[test]
fn portal_moves_directly_to_next_stage_without_dialogue_and_ignores_optional_guide() {
    let mut app = app(Some(NodeKind::Guide));
    app.world_mut().resource_mut::<RunSceneState>().col = 4;
    app.world_mut().resource_mut::<Intent>().move_dir = Some(IVec2::new(1, 0));
    app.update();
    assert_eq!(app.world().resource::<RunState>().stage, 1);
    assert_eq!(
        app.world()
            .resource::<RunState>()
            .completed_journey_tasks
            .len(),
        1
    );
    assert!(!app.world().resource::<RunDialogue>().active);
    assert!(matches!(
        app.world().resource::<NextState<AppState>>(),
        NextState::Pending(AppState::NodeMap)
    ));
}

#[test]
fn portal_refuses_unfinished_mandatory_story_without_advancing_or_opening_paperwork() {
    let mut app = app(Some(NodeKind::Story));
    app.world_mut().resource_mut::<RunSceneState>().col = 4;
    app.world_mut().resource_mut::<Intent>().move_dir = Some(IVec2::new(1, 0));
    app.update();
    assert_eq!(app.world().resource::<RunState>().stage, 0);
    assert!(!app.world().resource::<RunDialogue>().active);
    assert_eq!(
        app.world()
            .resource::<RunState>()
            .completed_journey_tasks
            .len(),
        0
    );
    assert_eq!(
        app.world_mut()
            .query_filtered::<Entity, With<SceneFloatText>>()
            .iter(app.world())
            .count(),
        1
    );
}

fn confirm(app: &mut App) {
    app.insert_resource(NextState::<AppState>::Unchanged);
    app.world_mut().resource_mut::<Intent>().confirm = true;
    app.update();
}

fn battle_requested(app: &App) -> bool {
    matches!(
        app.world().resource::<NextState<AppState>>(),
        NextState::Pending(AppState::Battle)
    )
}

fn saved_and_restored(app: &App) -> RunSceneState {
    let world = app.world();
    let raw = super::super::save::serialize_run(
        world.resource::<PlayerStats>(),
        world.resource::<Rng>(),
        world.resource::<RunState>(),
        world.get_resource::<RunSceneState>(),
    );
    let saved = super::super::save::deserialize_run(&raw).expect("checkpoint loads");
    saved.scene.expect("checkpoint keeps the stage")
}

#[test]
fn fight_marker_survives_flight_and_can_be_challenged_again() {
    for kind in [NodeKind::Fight, NodeKind::Elite] {
        let mut app = app(Some(kind));
        for _ in 0..2 {
            confirm(&mut app);
            assert!(battle_requested(&app), "{kind:?}");
            let mut scene = app.world_mut().resource_mut::<RunSceneState>();
            assert_eq!(scene.battle_marker, Some(0));
            scene.finish_battle(false);
            assert!(!scene.markers[0].cleared);
        }
        confirm(&mut app);
        let mut scene = app.world_mut().resource_mut::<RunSceneState>();
        scene.finish_battle(true);
        assert!(scene.markers[0].cleared);
        assert_eq!(scene.battle_marker, None);
    }
}

#[test]
fn checkpoint_saved_during_a_battle_restores_the_marker_uncleared() {
    let mut app = app(Some(NodeKind::Fight));
    confirm(&mut app);
    assert!(battle_requested(&app));
    let scene = saved_and_restored(&app);
    assert!(!scene.markers[0].cleared);
    assert_eq!(scene.battle_marker, None);
}

#[test]
fn boss_marker_stays_through_the_taunt_and_into_the_battle() {
    let mut app = app(Some(NodeKind::Boss));
    confirm(&mut app);
    assert!(app.world().resource::<RunDialogue>().active);
    assert!(!battle_requested(&app));
    for _ in 0..20 {
        if battle_requested(&app) {
            break;
        }
        confirm(&mut app);
    }
    assert!(battle_requested(&app));
    assert_eq!(
        app.world().resource::<RunSceneState>().battle_marker,
        Some(0)
    );
    assert!(!saved_and_restored(&app).markers[0].cleared);
}

#[test]
fn a_mimic_stays_a_mimic_until_it_is_beaten() {
    let mut app = app(Some(NodeKind::Chest));
    let seed = (1..100)
        .map(|n: u64| n.wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .find(|seed| Rng(*seed).unit() < 0.20)
        .expect("one seed in five wakes the mimic");
    app.insert_resource(Rng(seed));
    for _ in 0..12 {
        confirm(&mut app);
        assert!(battle_requested(&app));
        app.world_mut()
            .resource_mut::<RunSceneState>()
            .finish_battle(false);
        let restored = saved_and_restored(&app);
        assert!(restored.mimic_awake && !restored.markers[0].cleared);
    }
    confirm(&mut app);
    let mut scene = app.world_mut().resource_mut::<RunSceneState>();
    scene.finish_battle(true);
    assert!(scene.markers[0].cleared && !scene.mimic_awake);
}
