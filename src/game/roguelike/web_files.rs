//! What each chapter shows, for the web build: a browser loads a chapter when the player gets there.
//!
//! `tools/chapter_files.txt` is written from the stages by the test below, and read by
//! `tools/generate_web_manifest.py`. Files it does not name belong to every chapter.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    CHAPTERS, JOURNEY_MAPS,
    stages::{STAGES, event_actor, guide_actor, map_zone},
};
use crate::game::battle;

/// The party, the seller at every market, and those whose stories run through most chapters.
const EVERYWHERE: [&str; 6] = [
    "linger",
    "yueheng",
    "nanyao",
    "merchant",
    "fox_spirit",
    "qin_player",
];

fn chapter_files() -> String {
    let mut files: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (chapter, (stages, def)) in STAGES.iter().zip(&CHAPTERS).enumerate() {
        let mut people: BTreeSet<&str> = BTreeSet::new();
        for (index, stage) in stages.iter().enumerate() {
            let picture = stage.mood.picture;
            for file in [
                "ground.place".into(),
                "height.webp".into(),
                "aux.webp".into(),
                format!("{picture}.webp"),
                format!("{picture}.light.webp"),
            ] {
                let path = format!("places/{}/{file}", stage.place);
                files.entry(path).or_default().insert(chapter + 1);
            }
            let map = JOURNEY_MAPS[chapter][index];
            people.insert(guide_actor(map));
            people.extend(stage.teller.map(|(who, _)| who));
            people.extend(stage.folk.iter().map(|(_, who, _)| *who));
            let met = stage.events.iter().filter_map(|event| event_actor(*event));
            people.extend(met.map(|(who, _)| who));
            let foes = battle::encounter_pool(map_zone(map));
            people.extend(foes.iter().map(|foe| battle::foe_person(*foe).model));
        }
        people.extend(def.bosses.iter().map(|boss| battle::boss_face(*boss)));
        for who in people.into_iter().filter(|who| !EVERYWHERE.contains(who)) {
            for kind in ["glb", "webp"] {
                let path = format!("people/{who}.{kind}");
                files.entry(path).or_default().insert(chapter + 1);
            }
        }
    }
    let lines = files.iter().map(|(path, chapters)| {
        let chapters: Vec<String> = chapters.iter().map(usize::to_string).collect();
        format!("{} {path}\n", chapters.join(","))
    });
    lines.collect()
}

#[test]
fn the_web_build_knows_what_each_chapter_shows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let files = chapter_files();
    let list = root.join("tools/chapter_files.txt");
    if std::env::var_os("WRITE_LISTS").is_some() {
        std::fs::write(&list, &files).expect("the list");
    }
    assert!(
        std::fs::read_to_string(&list).is_ok_and(|known| known == files),
        "tools/chapter_files.txt is out of date: run this test once with WRITE_LISTS=1"
    );
    for line in files.lines() {
        let (_, path) = line.split_once(' ').expect("chapters and a path");
        assert!(
            root.join("assets").join(path).is_file(),
            "{path} is missing"
        );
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
