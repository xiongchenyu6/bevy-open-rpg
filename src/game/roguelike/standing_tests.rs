//! The shipped locations: the painting hides nobody, and nobody stands in leaves, behind a pole or in a fire.

use std::collections::BTreeMap;

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
};

use super::super::{
    cast::SITTING,
    event::RunDialogue,
    narrative::{NarrativeKind, NarrativeRecord},
    scene::{Target, stage_markers},
    stages::{STAGES, Stage},
    staging::Camp,
};
use super::*;
use crate::game::{core::Rng, world::painting};

struct Painted {
    place: Place,
    picture: Image,
}

fn painted(name: &str) -> Painted {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/places")
        .join(name)
        .join("height.webp");
    let bytes = std::fs::read(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
    Painted {
        place: Place::shipped(name),
        picture: Image::from_buffer(
            &bytes,
            ImageType::Extension("webp"),
            CompressedImageFormats::NONE,
            false,
            ImageSampler::default(),
            RenderAssetUsages::default(),
        )
        .expect("the height picture"),
    }
}

/// How tall somebody is who does that.
fn height_of(stand: &Stand) -> f32 {
    match stand.doing {
        Some("sleep") => 0.3,
        Some("sit" | "kneel" | "tend" | "bind" | "wounded" | "pray" | "trapped") => SITTING,
        _ if stand.who.model == FOX => 0.7,
        _ if stand.who.model == "chest" => 0.6,
        _ => 1.7,
    }
}

/// The journey on one of its stages, with everybody in the party who can be.
fn run_at(chapter: usize, stage: usize) -> RunState {
    let mut run = RunState::new(&mut Rng::default());
    (run.chapter, run.stage) = (chapter, stage);
    if (chapter, stage) != (0, 0) {
        run.narrative_log.push(NarrativeRecord {
            kind: NarrativeKind::Story(0, 0),
            chapter: 0,
            title: String::new(),
            choice: String::new(),
            gains: Vec::new(),
        });
    }
    run
}

/// Everybody who can be on a stage, by where and who: at the start, later, after its boss, the hero wherever he
/// stops to talk, whatever he comes from, and the party around the fire he has come to.
fn everybody(
    (chapter, index): (usize, usize),
    stage: &Stage,
    painted: &Painted,
) -> BTreeMap<String, Stand> {
    let place = &painted.place;
    let mut run = run_at(chapter, index);
    let mut all = BTreeMap::new();
    let hero = |at: Vec2, facing: f32| Stand::of("hero", at, facing);
    for seed in 1..60 {
        let markers = stage_markers(&mut run, stage, &mut Rng(seed));
        let mut scene = RunSceneState::new(run.journey_map(), markers);
        scene.place(place);
        let start = scene.at.expect("a start");
        all.insert("spawn hero".into(), hero(start, scene.facing));
        for (_, stand) in party(&run, place, start, scene.facing) {
            all.insert(format!("spawn {}", stand.who.model), stand);
        }
        for beaten in [false, true] {
            for marker in &mut scene.markers {
                marker.cleared = beaten && marker.kind == NodeKind::Boss;
            }
            for stand in others(&run, &scene, place) {
                let spot = match stand.role {
                    Role::Marker(i) => scene.markers[i].spot.clone(),
                    Role::Folk => {
                        let folk = stage.folk.iter();
                        let mut here = folk.filter(|(_, who, ..)| *who == stand.who.model);
                        here.next().map_or("folk".into(), |f| f.0.into())
                    }
                    _ => "boss".into(),
                };
                all.insert(format!("{spot} {} {:.1}", stand.who.model, stand.at), stand);
            }
        }
        let crowd = crowd(&run, &scene, place);
        scene.make_room(place, crowd.clone());
        let mut starts = vec![("spawn".to_string(), start)];
        starts.extend(scene.markers.iter().map(|m| (m.spot.clone(), m.at)));
        for i in 0..scene.markers.len() {
            let (spot, there) = (scene.markers[i].spot.clone(), scene.markers[i].at);
            for (from, start) in starts.iter().filter(|(from, _)| *from != spot) {
                let name = format!("{spot} the hero from {from}");
                if all.contains_key(&name) {
                    continue;
                }
                scene.at = Some(*start);
                if !scene.go(place, there, Some(Target::Marker(i))) {
                    panic!("no way to {spot} from {from}");
                }
                let mut stop = *scene.route.last().expect("a way");
                if scene.markers[i].is_foe() {
                    // the fight begins on the way to it
                    let last = scene
                        .route
                        .len()
                        .checked_sub(2)
                        .map_or(*start, |i| scene.route[i]);
                    stop += (last - stop).clamp_length_max(2.2);
                }
                all.insert(name, hero(stop, (there - stop).to_angle()));
                if scene.markers[i].kind != NodeKind::Rest {
                    continue;
                }
                (scene.at, scene.used) = (Some(stop), Some(Target::Marker(i)));
                let mut dialogue = RunDialogue::default();
                dialogue.open_rest(&run);
                let camp = Camp::of(&run, &scene, &dialogue, place).expect("a camp");
                let sits = Stand {
                    doing: Some("sit"),
                    ..hero(camp.seat, (camp.fire - camp.seat).to_angle())
                };
                all.insert(format!("{spot} the hero's seat"), sits);
                let near = crowd.iter().map(|(at, _)| *at);
                let near: Vec<Vec2> = near.filter(|at| at.distance(camp.fire) < 3.0).collect();
                let party = run.party_companions();
                let is_seen = |at| painting::is_seen(painted.hidden(at, SITTING, 0.4));
                for (who, seat) in party.iter().zip(camp.seats(place, &near, party, is_seen)) {
                    let who = companion_model(*who);
                    let sits = Stand {
                        doing: Some("sit"),
                        ..Stand::of(who, seat, (camp.fire - seat).to_angle())
                    };
                    all.insert(format!("{spot} {who}'s seat, the hero from {from}"), sits);
                }
            }
        }
    }
    all
}

impl Painted {
    fn hidden(&self, at: Vec2, tall: f32, wide: f32) -> [f32; 3] {
        painting::hidden(&self.picture, &self.place, at, tall, wide)
    }

    /// What is wrong with standing there.
    fn trouble(&self, stand: &Stand) -> Option<String> {
        let hidden = self.hidden(stand.at, height_of(stand), stand.who.girth * 1.4);
        let fires = self.place.fires_at(stand.at);
        let fire = fires.map(|f| f.distance(stand.at)).fold(99.0, f32::min);
        let parts = hidden.map(|h| (h * 100.0).round());
        let good = painting::is_seen(hidden) && fire >= 0.8;
        (!good).then(|| format!("{parts:?} % hidden, {fire:.2} m from a fire"))
    }
}

/// Whoever speaks the last words before a fight has a face.
#[test]
fn a_boss_waits_with_its_face_to_the_viewer() {
    let mut turned_away = Vec::new();
    for (chapter, stages) in STAGES.iter().enumerate() {
        let (index, stage) = (stages.len() - 1, &stages[stages.len() - 1]);
        let place = Place::shipped(stage.place);
        let mut run = run_at(chapter, index);
        for boss in run.chapter_def().bosses {
            run.boss = *boss;
            let markers = stage_markers(&mut run, stage, &mut Rng(1));
            let mut scene = RunSceneState::new(run.journey_map(), markers);
            scene.place(&place);
            let who = battle::boss_person(*boss).model;
            let mut all = others(&run, &scene, &place).into_iter();
            let stand = all.find(|stand| stand.who.model == who).expect(who);
            let viewer = place.frame.ground_direction(Vec2::NEG_Y);
            let seen = Vec2::from_angle(stand.facing).dot(viewer);
            if seen < 0.5 {
                turned_away.push(format!("{who} {seen:.2}"));
            }
        }
    }
    assert!(turned_away.is_empty(), "{}", turned_away.join(", "));
}

#[test]
fn everybody_is_seen_and_nobody_stands_in_a_fire() {
    let mut places: BTreeMap<&str, Vec<((usize, usize), &Stage)>> = BTreeMap::new();
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let here = places.entry(stage.place).or_default();
            here.push(((chapter, index), stage));
        }
    }
    let look = |name: &str, stages: Vec<((usize, usize), &Stage)>| {
        let painted = painted(name);
        let mut wrong = Vec::new();
        for (number, stage) in stages {
            for (who, stand) in everybody(number, stage, &painted) {
                if let Some(trouble) = painted.trouble(&stand) {
                    let (chapter, index) = (number.0 + 1, number.1 + 1);
                    let at = format!("{chapter}.{index} {name}, {who} at {:.1}", stand.at);
                    wrong.push(format!("{at}: {trouble}"));
                }
            }
        }
        wrong
    };
    let wrong: Vec<String> = std::thread::scope(|all| {
        let looks = places.into_iter();
        let looks: Vec<_> = looks.map(|(n, s)| all.spawn(move || look(n, s))).collect();
        looks.into_iter().flat_map(|l| l.join().unwrap()).collect()
    });
    assert!(
        wrong.is_empty(),
        "{} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
