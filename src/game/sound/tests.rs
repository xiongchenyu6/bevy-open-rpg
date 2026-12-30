use bevy::state::app::StatesPlugin;

use super::*;
use crate::game::{
    Rng,
    roguelike::{Relic, book::Page, hex::HexMark, scene::SceneMarker, skill::SkillId},
    world::Place,
};

/// Whether `tools/sound` has made something of this name.
pub(in crate::game) fn exists(kind: &str, name: &str) -> bool {
    // read while testing, not compiled in: new sounds do not need a new engine
    static CATALOGUE: std::sync::LazyLock<serde_json::Value> = std::sync::LazyLock::new(|| {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/sound/sound.json");
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
    });
    match kind {
        "effect" => CATALOGUE["sprites"]
            .as_object()
            .unwrap()
            .values()
            .any(|group| group.get(name).is_some()),
        _ => CATALOGUE[kind].get(name).is_some(),
    }
}

/// The game's sound without the game: a stage of the first chapter with one fight waiting.
fn app() -> App {
    let mut app = App::new();
    let mut run = RunState::new(&mut Rng(7));
    run.skills = vec![SkillId::SwordGleam];
    app.add_plugins((MinimalPlugins, StatesPlugin, SoundPlugin))
        .init_state::<AppState>()
        .insert_resource(run)
        .insert_resource(RunSceneState::new(
            stage_map(),
            vec![SceneMarker::new(NodeKind::Fight, "spot", 0)],
        ))
        .init_resource::<Assets<Place>>()
        .init_resource::<PlayerStats>()
        .init_resource::<RunDialogue>()
        .init_resource::<InventoryOpen>()
        .init_resource::<Reading>()
        .init_resource::<Atlas>()
        .init_resource::<Looking>()
        .init_resource::<Menu>()
        .init_resource::<RewardChoices>()
        .add_message::<Happening>();
    app.update();
    app
}

fn stage_map() -> crate::game::journey::MapKind {
    RunState::new(&mut Rng(7)).journey_map()
}

/// Everything heard in the frame after `change`.
fn hear(app: &mut App, change: impl FnOnce(&mut World)) -> Vec<&'static str> {
    app.world_mut().resource_mut::<Sound>().record.clear();
    change(app.world_mut());
    app.update();
    let sound = app.world().resource::<Sound>();
    sound.record.iter().map(|cue| cue.name).collect()
}

fn go(state: AppState) -> impl FnOnce(&mut World) {
    move |world| world.resource_mut::<NextState<AppState>>().set(state)
}

fn on_stage() -> App {
    let mut app = app();
    hear(&mut app, go(AppState::RunScene));
    app
}

fn scene(app: &App) -> &Scene {
    &app.world().resource::<Sound>().scene
}

fn beds(app: &App) -> Vec<&'static str> {
    scene(app).ambience.iter().map(|(bed, _)| *bed).collect()
}

/// Every effect named in the code, as opposed to those that `voices` and the like pick.
fn named(source: &'static str) -> impl Iterator<Item = &'static str> {
    source
        .split("play(\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
}

#[test]
fn what_a_defeat_costs_is_not_heard_over_its_music() {
    let mut app = on_stage();
    let cues = hear(&mut app, |world| {
        go(AppState::Ending)(world);
        world.resource_scope(|world, mut stats: Mut<PlayerStats>| {
            (stats.hp, stats.gold, stats.potions) = (0, 100, 0);
            world.resource_mut::<RunState>().rise(&mut stats);
        });
    });
    assert_eq!(cues, ["defeat"]);
}

#[test]
fn every_effect_exists() {
    let sources = [
        include_str!("../sound.rs"),
        include_str!("../battle/cues.rs"),
    ];
    let mut names: Vec<_> = sources.into_iter().flat_map(named).collect();
    assert!(names.len() > 40);
    for surface in [
        Surface::Stone,
        Surface::Wood,
        Surface::Grass,
        Surface::Water,
    ] {
        names.push(surface.step());
    }
    for model in [
        "water_serpent",
        "stone_guardian",
        "cave_bat",
        "fire_wisp",
        "thunder_roc",
        "blood_mantis",
        "moss_turtle",
        "lotus_spirit",
        "mountain_fiend",
        "miasma_root",
        "mirror_minister",
        "thunder_qilin",
        "dream_eclipse",
        "moon_wraith",
    ] {
        let (roar, cry) = voices(model);
        names.extend([roar, cry]);
    }
    for name in names {
        assert!(exists("effect", name), "{name}");
    }
}

#[test]
fn every_stage_has_music_and_ambience_that_exist() {
    for stage in STAGES.iter().copied().flatten() {
        let (piece, ..) = air(stage.place);
        assert!(exists("music", piece), "{}: {piece}", stage.place);
        let beds = ambience(stage);
        assert!(!beds.is_empty(), "{}", stage.place);
        for (bed, _) in beds {
            assert!(exists("beds", bed), "{}: {bed}", stage.place);
        }
    }
    for piece in [
        "battle",
        "onslaught",
        "boss",
        "siege",
        "fate",
        "shop",
        "sorrow",
        "title",
    ] {
        assert!(exists("music", piece), "{piece}");
    }
    for sting in ["victory", "triumph", "defeat"] {
        assert!(exists("stings", sting), "{sting}");
    }
}

#[test]
fn the_title_has_its_theme_and_leaves_with_a_splash() {
    let mut app = app();
    assert_eq!((scene(&app).piece, beds(&app)), ("title", vec![]));
    assert_eq!(hear(&mut app, go(AppState::NodeMap)), ["splash_title"]);
}

#[test]
fn the_way_on_opens_a_gate_and_a_fallen_guardian_makes_the_hero_stronger() {
    let mut app = on_stage();
    assert_eq!(hear(&mut app, go(AppState::NodeMap)), ["gate"]);
    hear(&mut app, go(AppState::Reward));
    assert_eq!(hear(&mut app, go(AppState::NodeMap)), ["breakthrough"]);
}

#[test]
fn a_stage_sounds_like_its_place_and_prepares_its_fight() {
    let app = on_stage();
    assert_eq!(scene(&app).piece, "inn");
    assert_eq!(beds(&app), ["rain"]);
    for piece in ["battle", "victory"] {
        assert!(scene(&app).next.contains(&piece), "{piece}");
    }
}

#[test]
fn rain_silences_insects_and_leaves() {
    let slope = stage_at(0, 1);
    assert!(slope.mood.rain > 0.0);
    assert_eq!(ambience(slope), [("rain", 1.0)]);
}

#[test]
fn a_fight_changes_the_music_and_gives_it_back() {
    let mut app = on_stage();
    let mut piece = |rank, fight| {
        hear(&mut app, |world| {
            world.resource_mut::<RunState>().current_fight = Some(rank);
            world.resource_mut::<Sound>().fight = fight;
            go(AppState::Battle)(world);
        });
        (scene(&app).piece, scene(&app).more)
    };
    assert_eq!(piece(FightRank::Normal, Fight::Even), ("battle", false));
    assert_eq!(piece(FightRank::Normal, Fight::Serious), ("battle", true));
    assert_eq!(piece(FightRank::Boss, Fight::Even), ("boss", false));
    assert_eq!(piece(FightRank::Boss, Fight::Lost), ("", false));
    assert_eq!(piece(FightRank::Boss, Fight::Over), ("inn", false));
}

#[test]
fn the_later_chapters_have_fight_music_of_their_own() {
    let mut run = RunState::new(&mut Rng(7));
    let mut piece = |chapter, rank, boss| {
        (run.chapter, run.current_fight, run.boss) = (chapter, Some(rank), boss);
        fight_piece(&run)
    };
    let guardian = BossKind::ThunderQilin;
    assert_eq!(piece(2, FightRank::Elite, guardian), "battle");
    assert_eq!(piece(3, FightRank::Elite, guardian), "onslaught");
    assert_eq!(piece(3, FightRank::Boss, guardian), "siege");
    assert_eq!(piece(6, FightRank::Boss, BossKind::DreamEclipse), "fate");
}

#[test]
fn a_serious_fight_prepares_for_its_worst_end() {
    let mut app = on_stage();
    hear(&mut app, |world| {
        world.resource_mut::<Sound>().fight = Fight::Serious;
        go(AppState::Battle)(world);
    });
    for piece in ["defeat", "sorrow"] {
        assert!(scene(&app).next.contains(&piece), "{piece}");
    }
}

#[test]
fn talk_turns_the_music_to_what_it_is_about() {
    let mut app = on_stage();
    let mut piece = |source, boss| {
        hear(&mut app, |world| {
            let mut dialogue = world.resource_mut::<RunDialogue>();
            (dialogue.active, dialogue.source) = (true, source);
            dialogue.boss_battle_after = boss;
        });
        scene(&app).piece
    };
    assert_eq!(piece(DialogueSource::Plain, false), "inn");
    assert_eq!(piece(DialogueSource::Market, false), "shop");
    assert_eq!(piece(DialogueSource::Plain, true), "");
    let parting = DialogueSource::Story {
        chapter: 6,
        roll: 0,
    };
    assert_eq!(piece(parting, false), "sorrow");
}

#[test]
fn a_conversation_is_heard_line_by_line() {
    let mut app = on_stage();
    let mut say = |change: fn(&mut RunDialogue)| {
        hear(&mut app, |world| {
            change(&mut world.resource_mut::<RunDialogue>())
        })
    };
    assert_eq!(say(|d| d.active = true), ["talk_open"]);
    assert_eq!(say(|d| d.idx = 1), ["page"]);
    assert_eq!(say(|d| d.selected = Some(1)), ["ui_move"]);
    assert_eq!(say(|d| d.refusal = Some("文钱不足".into())), ["ui_cancel"]);
    assert_eq!(say(|d| (d.idx, d.resolved) = (2, true)), ["choice"]);
    assert_eq!(say(|_| {}), [""; 0]);
    assert_eq!(say(|d| d.active = false), ["panel_close"]);
}

#[test]
fn a_purchase_rings_and_an_empty_purse_does_not() {
    let mut app = on_stage();
    hear(&mut app, |world| {
        let mut dialogue = world.resource_mut::<RunDialogue>();
        (dialogue.active, dialogue.source) = (true, DialogueSource::Market);
    });
    let bought = hear(&mut app, |world| {
        world.resource_mut::<RunDialogue>().idx = 1;
        world.resource_mut::<PlayerStats>().gold -= 30;
        world.resource_mut::<PlayerStats>().potions += 1;
    });
    assert_eq!(bought, ["coin", "token"]);
    let refused = hear(&mut app, |world| {
        world.resource_mut::<RunDialogue>().refusal = Some("文钱不足".into());
    });
    assert_eq!(refused, ["ui_cancel"]);
}

#[test]
fn gains_and_losses_are_heard() {
    let mut app = on_stage();
    let mut change = |change: fn(&mut World)| hear(&mut app, change);
    assert_eq!(
        change(|w| w.resource_mut::<RunState>().relics.push(Relic::JadeVial)),
        ["bless"]
    );
    assert_eq!(
        change(|w| w.resource_mut::<RunState>().hexes.push(HexMark::BloodRage)),
        ["curse"]
    );
    assert_eq!(
        change(|w| w.resource_mut::<PlayerStats>().hp = 40),
        ["hurt"]
    );
    assert_eq!(
        change(|w| w.resource_mut::<PlayerStats>().hp = 80),
        ["heal"]
    );
    assert_eq!(
        change(|w| w.resource_mut::<PlayerStats>().atk += 2),
        ["bless"]
    );
}

#[test]
fn panels_open_turn_and_close_over_muffled_music() {
    let mut app = on_stage();
    let open = hear(&mut app, |w| w.resource_mut::<InventoryOpen>().0 = true);
    assert_eq!(open, ["panel_open"]);
    assert!(scene(&app).veiled);
    let turn = hear(&mut app, |w| w.resource_mut::<Reading>().page = Page::Arts);
    assert_eq!(turn, ["page"]);
    let point = hear(&mut app, |w| w.resource_mut::<Reading>().art = 1);
    assert_eq!(point, ["ui_move"]);
    let close = hear(&mut app, |w| w.resource_mut::<InventoryOpen>().0 = false);
    assert_eq!(close, ["panel_close"]);
    assert!(!scene(&app).veiled);
}

#[test]
fn the_atlas_unrolls_turns_and_points() {
    let mut app = on_stage();
    let mut view = |view: Option<View>| hear(&mut app, |w| w.resource_mut::<Atlas>().view = view);
    assert_eq!(view(Some(View::Journey)), ["panel_open"]);
    assert_eq!(view(Some(View::Here)), ["page"]);
    assert_eq!(view(None), ["panel_close"]);
    view(Some(View::Here));
    let point = hear(&mut app, |w| w.resource_mut::<Looking>().0 = Some(1));
    assert_eq!(point, ["ui_move"]);
    assert!(scene(&app).veiled);
}

#[test]
fn what_happens_on_a_stage_is_heard() {
    for (happening, heard) in [
        (Happening::Touched(0), vec!["token"]),
        (Happening::Broke(0), vec!["failed"]),
        (Happening::Solved, vec!["solved"]),
        (Happening::Opened(0), vec!["chest"]),
        (Happening::Drank(0), vec!["drink"]),
        (Happening::GateComes, vec!["gate"]),
        (Happening::GateGives, vec!["cast_earth"]),
        (Happening::GateShuts, vec!["gate"]),
        (Happening::Spotted(0), vec!["alert", "cry_serpent"]),
    ] {
        let mut app = on_stage();
        let cues = hear(&mut app, |world| {
            world.write_message(happening);
        });
        assert_eq!(cues, heard);
    }
}

#[test]
fn the_end_has_a_piece_of_its_own() {
    for (outcome, piece, stings) in [
        (RunOutcome::Defeat, "sorrow", vec!["defeat"]),
        (RunOutcome::VictoryLove, "title", vec![]),
    ] {
        let mut app = on_stage();
        let heard = hear(&mut app, |world| {
            world.resource_mut::<RunState>().outcome = Some(outcome);
            go(AppState::Ending)(world);
        });
        assert_eq!((heard, scene(&app).piece), (stings, piece));
    }
}

#[test]
fn a_storm_thunders_now_and_then() {
    let (chapter, stage) = STAGES
        .iter()
        .enumerate()
        .find_map(|(c, stages)| stages.iter().position(storm).map(|s| (c, s)))
        .expect("a stormy stage");
    let mut app = on_stage();
    app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
        std::time::Duration::from_millis(250),
    ));
    let mut thunder = 0;
    for _ in 0..240 {
        thunder += hear(&mut app, |world| {
            let mut run = world.resource_mut::<RunState>();
            (run.chapter, run.stage) = (chapter, stage);
        })
        .iter()
        .filter(|name| **name == "thunder_far")
        .count();
    }
    assert!((2..=6).contains(&thunder), "{thunder} in a minute");
    assert!(beds(&app).contains(&"storm"));
}

#[test]
fn runners_tread_harder_than_walkers_and_bystanders_hardly_at_all() {
    let mut lunge = Motion::new("sword_ready");
    lunge.once("slash_a", 1.0);
    let treads = ["run_light", "walk", "idle_easy"].map(|clip| tread(&Motion::new(clip)));
    assert!(treads[0] > treads[1] && treads[1] > treads[2]);
    assert_eq!(tread(&lunge), treads[1]);
}

#[test]
fn a_foot_is_heard_once_each_time_it_comes_down() {
    let mut up = false;
    let steps = (0..200)
        .map(|frame| 0.01 + 0.12 * (frame as f32 * 0.2).sin().max(0.0))
        .filter(|height| lands(&mut up, *height))
        .count();
    assert_eq!(steps, 6);
    // someone who stands breathing makes no steps
    let mut up = false;
    let sway = |frame: i32| 0.03 + 0.02 * (frame as f32 * 0.1).sin();
    assert!(!(0..200).any(|frame| lands(&mut up, sway(frame))));
}
