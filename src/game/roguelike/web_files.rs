//! What each stage shows, for the web build: a browser loads what a stage needs when the player gets there.
//!
//! `tools/stage_files.txt` is written from the stages by the test below, and read by
//! `tools/generate_web_manifest.py`. Files it does not name belong to every stage.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    NodeKind, RunState,
    cast::companion_model,
    content,
    narrative::{NarrativeKind, NarrativeRecord},
    page::{self, Page},
    puzzle,
    scene::stage_markers,
    stages::{STAGES, event_actor, guide_actor, map_zone, stage_at},
    standing::freed,
};
use crate::game::{battle, core::Rng, world::painting};

/// The journey on one of its stages, with everybody in the party who can be.
pub fn run_at(chapter: usize, stage: usize) -> RunState {
    let mut run = RunState::new(&mut Rng::default());
    (run.chapter, run.stage) = (chapter, stage);
    run.narrative_log.push(NarrativeRecord {
        kind: NarrativeKind::Story(0, 0),
        chapter: 0,
        title: String::new(),
        choice: String::new(),
        gains: Vec::new(),
    });
    run
}

/// Every meeting that the stories beside the way may bring in a chapter, whatever has come before.
pub fn side_stories(chapter: usize) -> impl Iterator<Item = usize> {
    let mut run = run_at(chapter, 0);
    let befores = (0..24).map(|n: u8| (n % 4, (n / 4 % 2) as i8, n / 8));
    befores.filter_map(move |(fox, warm, qin)| {
        (run.fox_stage, run.fox_kind, run.qin_stage) = (fox, warm, qin);
        run.side_story()
    })
}

/// Everybody who may be on a stage, besides the hero.
fn people_of(chapter: usize, index: usize) -> BTreeSet<&'static str> {
    let (stage, run) = (stage_at(chapter, index), run_at(chapter, index));
    let party = run.party_companions().iter().copied().map(companion_model);
    let mut people: BTreeSet<&str> = party.collect();
    people.extend(stage.folk.iter().map(|(_, who, ..)| *who));
    people.extend(stage.found.iter().map(|(_, who, ..)| *who));
    people.extend(stage.teller.map(|(who, _)| who));
    if run.is_boss_stage() {
        let bosses = run.chapter_def().bosses.iter();
        people.extend(bosses.clone().map(|boss| battle::boss_face(*boss)));
        people.extend(bosses.filter_map(|boss| freed(*boss)));
        return people;
    }
    let (plan, map) = (run.journey_marker_plan(), run.journey_map());
    people.insert(guide_actor(map));
    if plan.contains(&NodeKind::Market) {
        people.insert("merchant");
    }
    if plan.contains(&NodeKind::Event) {
        let met = stage.events.iter().copied().chain(side_stories(chapter));
        people.extend(met.filter_map(event_actor).map(|(who, _)| who));
    }
    let fights = |kind: &&NodeKind| matches!(kind, NodeKind::Fight | NodeKind::Elite);
    let mut foes = stage.foes.to_vec();
    if plan.iter().filter(fights).count() > foes.len() {
        foes.extend(battle::encounter_pool(map_zone(map)));
    }
    people.extend(foes.iter().map(|foe| battle::foe_person(*foe).model));
    people
}

/// Everything that may be told on a stage, as far as it has faces and paintings of its own.
fn told_on(chapter: usize, index: usize) -> Vec<Page> {
    let (stage, mut run) = (stage_at(chapter, index), run_at(chapter, index));
    let mut lines = vec![run.journey_intro().party_line];
    if (chapter, index) == content::CORD_STAGE {
        lines.extend(content::RED_CORD);
    }
    if run.is_boss_stage() {
        let before = |boss| [true, false].map(|heart| content::boss_taunt(boss, heart).1);
        lines.extend(
            run.chapter_def()
                .bosses
                .iter()
                .copied()
                .flat_map(before)
                .flatten(),
        );
        lines.extend(run.chapter_clear_reward().after);
        return lines.iter().map(Page::new).collect();
    }
    let holds = |index, kind| run_at(chapter, index).journey_marker_plan().contains(&kind);
    if holds(index, NodeKind::Story) {
        // a chapter tells its stories in order
        let before = (0..index).filter(|index| holds(*index, NodeKind::Story));
        let story = content::pick_story(chapter, before.count());
        lines.extend(story.lines);
        lines.push(story.prompt);
        lines.extend(story.options.iter().flat_map(|option| option.outcome.lines));
    }
    if holds(index, NodeKind::Event) {
        let met = stage.events.iter().copied().chain(side_stories(chapter));
        for event in met.map(content::event) {
            lines.extend(event.lines);
            let outcomes = event
                .options
                .iter()
                .flat_map(|o| [Some(o.success), o.failure]);
            lines.extend(outcomes.flatten().flat_map(|outcome| outcome.lines));
        }
    }
    if holds(index, NodeKind::Rest) {
        for fox in [0, 1] {
            run.fox_kind = fox;
            lines.extend(run.camp_lines());
        }
    }
    if stage.puzzle {
        lines.extend(puzzle::riddle(run.journey_map()).clues);
    }
    lines.iter().map(Page::new).collect()
}

fn stage_files() -> String {
    let mut files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let (dir, picture) = (format!("places/{}", stage.place), stage.mood.picture);
            let mut shown = vec![
                format!("{dir}/ground.place"),
                format!("{dir}/height.webp"),
                format!("{dir}/aux.webp"),
                format!("{dir}/{picture}.webp"),
                format!("{dir}/{picture}.light.webp"),
            ];
            let later = painting::later_files(stage.place, picture);
            shown.extend(later.map(|file| format!("{dir}/{file}")));
            for who in people_of(chapter, index) {
                shown.extend(["glb", "webp"].map(|kind| format!("people/{who}.{kind}")));
            }
            for page in told_on(chapter, index) {
                // calm faces look out of many screens and belong to every stage
                shown.extend(page.portrait().filter(|_| page.mood.is_some()));
                shown.extend(page.plate.map(|plate| format!("plates/{plate}.webp")));
            }
            for file in shown.into_iter().collect::<BTreeSet<_>>() {
                let stages = files.entry(file).or_default();
                stages.push(format!("{}.{}", chapter + 1, index + 1));
            }
        }
    }
    let lines = files.iter();
    lines
        .map(|(path, stages)| format!("{} {path}\n", stages.join(",")))
        .collect()
}

#[test]
fn the_web_build_knows_what_each_stage_shows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = stage_files();
    let list = root.join("tools/stage_files.txt");
    if std::env::var_os("WRITE_LISTS").is_some() {
        std::fs::write(&list, &files).expect("the list");
    }
    assert!(
        std::fs::read_to_string(&list).is_ok_and(|known| known == files),
        "tools/stage_files.txt is out of date: run this test once with WRITE_LISTS=1"
    );
    for line in files.lines() {
        let (_, path) = line.split_once(' ').expect("stages and a path");
        assert!(
            root.join("assets").join(path).is_file(),
            "{path} is missing"
        );
    }
}

#[test]
fn whoever_a_journey_brings_to_a_stage_is_in_its_list() {
    let mut rng = Rng(7);
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let listed = people_of(chapter, index);
            for roll in 0..40 {
                let mut run = run_at(chapter, index);
                (run.fox_stage, run.fox_kind) = (roll % 4, (roll % 2) as i8);
                run.qin_stage = roll % 3;
                for marker in stage_markers(&mut run, stage, &mut rng) {
                    let who = match marker.kind {
                        NodeKind::Fight | NodeKind::Elite => {
                            Some(battle::foe_person(marker.content).model)
                        }
                        NodeKind::Event => event_actor(marker.content).map(|(who, _)| who),
                        _ => None,
                    };
                    let known = who.is_none_or(|who| listed.contains(who));
                    assert!(known, "{who:?} on {}.{}", chapter + 1, index + 1);
                }
            }
        }
    }
}

#[test]
fn whoever_the_words_call_over_is_there() {
    let mut called = 0;
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            for who in told_on(chapter, index)
                .into_iter()
                .filter_map(|page| page.comes)
            {
                let here = stage.folk.iter().any(|(_, folk, ..)| *folk == who);
                assert!(here, "{who} on {}.{}", chapter + 1, index + 1);
                called += 1;
            }
        }
    }
    assert!(called > 0);
}

/// Weapons and the chest have names of their own, and everybody moves by the clips of `human`.
#[test]
fn nobody_is_shipped_whom_no_stage_shows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let everywhere = ["hero", "human", "chest"];
    let shown: BTreeSet<&str> = STAGES
        .iter()
        .enumerate()
        .flat_map(|(chapter, stages)| (0..stages.len()).flat_map(move |i| people_of(chapter, i)))
        .chain(everywhere)
        .collect();
    for file in std::fs::read_dir(root.join("assets/people")).expect("people") {
        let file = file.expect("a file").path();
        let who = file
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        let held = ["sword_", "staff_"]
            .iter()
            .any(|held| who.starts_with(held));
        let known = held || shown.contains(who) || file.extension().is_some_and(|e| e == "txt");
        assert!(known, "nobody meets {who}");
    }
}

#[test]
fn every_face_and_every_painting_is_seen_on_some_stage() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let files = stage_files();
    for folder in ["faces", "plates"] {
        for file in std::fs::read_dir(assets.join(folder)).expect(folder) {
            let name = file.expect("a file").file_name();
            let path = format!("{folder}/{}", name.to_str().expect("a plain name"));
            let own = |mood: &&str| path.ends_with(&format!("_{mood}.webp"));
            if folder == "plates" || page::MOODS.iter().any(own) {
                assert!(files.contains(&path), "nobody sees {path}");
            }
        }
    }
}

/// What the atlas shows of a place is made from its painting by `tools/world/thumbs.py`.
#[test]
fn the_atlas_has_a_small_picture_of_every_stage() {
    let places = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/places");
    for stage in STAGES.iter().flat_map(|stages| stages.iter()) {
        let small = format!("{}/{}.small.webp", stage.place, stage.mood.picture);
        assert!(places.join(&small).is_file(), "{small} is missing");
    }
}
