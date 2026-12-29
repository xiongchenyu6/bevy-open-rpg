//! The ordinary game in a window, beginning at any stage, or a save at every stage.
//!
//! ```text
//! cargo run --bin playtest -- [<chapter>.<stage>]    1.1 to 7.11
//! cargo run --bin playtest -- saves <folder>         one file a stage, to be put into a browser's localStorage
//!                                                    under the key that `roguelike/save.rs` names
//! ```
//!
//! The way up to that stage is settled with the first choice or the second by turns and the growth of every
//! chapter, but without what a player would have found on the road.
use bevy::prelude::*;
use love_rpg::{
    DesktopInputPlugin, GamePlugin,
    game::{
        AppState, PlayerStats, Rng,
        roguelike::{
            CHAPTER_CLEAR_REWARDS, CHAPTERS, RunState, event,
            save::serialize_run,
            scene::{RunSceneState, stage_markers},
            skill::ALL_SKILLS,
            stages::stage_at,
        },
    },
};

/// Both count from 0.
fn journey_at(chapter: usize, stage: usize) -> (PlayerStats, Rng, RunState) {
    let mut rng = Rng(0x28_2026_5EED);
    let mut run = RunState::new(&mut rng);
    let mut stats = PlayerStats::default();
    for (act, clear) in CHAPTER_CLEAR_REWARDS.iter().enumerate().take(chapter) {
        run.chapter = act;
        event::settle_story(act, 0, act % 2, &mut stats, &mut run, &mut rng);
        stats.max_hp += clear.hp;
        stats.max_mp += clear.mp;
        stats.atk += clear.atk;
        stats.def += clear.def;
        run.chapter_seals.push(act);
    }
    run.chapter = chapter;
    run.stage = stage;
    run.boss = run.chapter_def().bosses[0];
    if stage > 0 {
        event::settle_story(chapter, 0, 0, &mut stats, &mut run, &mut rng);
        run.card_shown = true;
    }
    run.skills = ALL_SKILLS[..(1 + chapter * 2).min(ALL_SKILLS.len())].to_vec();
    run.fights_won = (chapter * 4 + stage) as u32;
    stats.hp = stats.max_hp;
    stats.mp = stats.max_mp;
    (stats, rng, run)
}

fn write_saves(folder: &std::path::Path) {
    std::fs::create_dir_all(folder).expect("the folder for the saves");
    for (chapter, def) in CHAPTERS.iter().enumerate() {
        for stage in 0..def.depth {
            let (stats, mut rng, mut run) = journey_at(chapter, stage);
            run.accept_journey_task();
            let map = run.roll_map();
            let markers = stage_markers(&mut run, stage_at(chapter, stage), &mut rng);
            let scene = RunSceneState::new(map, markers);
            let file = folder.join(format!("{}.{}.txt", chapter + 1, stage + 1));
            std::fs::write(file, serialize_run(&stats, &rng, &run, Some(&scene))).expect("a save");
        }
    }
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let wanted = arguments.next().unwrap_or_else(|| "1.1".into());
    if wanted == "saves" {
        return write_saves(&std::path::PathBuf::from(
            arguments.next().expect("saves <folder>"),
        ));
    }
    let (chapter, stage) = wanted
        .split_once('.')
        .and_then(|(c, s)| {
            let (c, s): (usize, usize) = (c.parse().ok()?, s.parse().ok()?);
            Some((c.checked_sub(1)?, s.checked_sub(1)?))
        })
        .filter(|(c, s)| CHAPTERS.get(*c).is_some_and(|def| *s < def.depth))
        .expect("<chapter>.<stage>, from 1.1 to 7.11");
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "御剑行".into(),
                    resolution: (1280u32, 720u32).into(),
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                meta_check: bevy::asset::AssetMetaCheck::Never,
                ..default()
            }),
    )
    .add_plugins(GamePlugin)
    .add_plugins(DesktopInputPlugin);
    let (stats, rng, run) = journey_at(chapter, stage);
    app.insert_resource(run)
        .insert_resource(stats)
        .insert_resource(rng);
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::NodeMap);
    app.run();
}
