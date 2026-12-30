//! The shipped locations: the painting hides nobody, and nobody stands in leaves, behind a pole or in a fire.

use std::collections::BTreeMap;

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
};

use super::super::{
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

impl Painted {
    /// Share of somebody that the picture hides if they stand `aside` metres to the right.
    fn hidden(&self, stand: &Stand, aside: f32) -> f32 {
        let frame = &self.place.frame;
        let feet = self.place.stand(stand.at) + frame.right * aside;
        let tall = match stand.doing {
            Some("sleep") => 0.3,
            Some("sit" | "kneel" | "tend" | "bind" | "wounded" | "pray" | "trapped") => 1.1,
            _ if stand.who.model == FOX => 0.7,
            _ if stand.who.model == "chest" => 0.6,
            _ => 1.7,
        };
        let half = stand.who.girth * 0.7;
        let spots: Vec<Vec3> = (1..=12)
            .flat_map(|y| (-2..=2).map(move |x| (x as f32 / 2.0, y as f32 / 12.0)))
            .map(|(x, y)| feet + frame.right * x * half + Vec3::Y * y * tall)
            .collect();
        let hides = |p: &&Vec3| painting::hides(&self.picture, frame, **p, feet.y);
        spots.iter().filter(hides).count() as f32 / spots.len() as f32
    }

    /// Metres to the nearest fire that burns at their height.
    fn to_fire(&self, stand: &Stand) -> f32 {
        let level = self.place.ground.height(stand.at);
        let near = self.place.lamps.iter().filter_map(|lamp| {
            let foot = lamp.flame?.foot - level;
            let at = super::super::super::world::map_of(lamp.position);
            (-0.5..1.5).contains(&foot).then(|| at.distance(stand.at))
        });
        near.fold(99.0, f32::min)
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
    place: &Place,
) -> BTreeMap<String, Stand> {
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
                let camp = Camp::of(&run, &scene, &dialogue).expect("a camp");
                let near = crowd.iter().map(|(at, _)| *at);
                let near = near.filter(|at| at.distance(camp.fire) < 3.0);
                let taken: Vec<Vec2> = std::iter::once(stop).chain(near).collect();
                let party = run.party_companions();
                for (who, seat) in party.iter().zip(camp.seats(place, &taken, party)) {
                    let who = companion_model(*who);
                    let sits = Stand {
                        doing: Some("sit"),
                        ..Stand::of(who, seat, (there - seat).to_angle())
                    };
                    all.insert(format!("{spot} {who}'s seat, the hero from {from}"), sits);
                }
            }
        }
    }
    all
}

impl Painted {
    /// What is wrong with standing there. Whoever shifts their weight to one side must not vanish either.
    fn trouble(&self, stand: &Stand) -> Option<String> {
        let hidden = [0.0, -0.3, 0.3].map(|aside| self.hidden(stand, aside));
        let fire = self.to_fire(stand);
        let good = hidden[0] <= 0.10 && hidden[1].max(hidden[2]) <= 0.35 && fire >= 0.8;
        let parts = hidden.map(|h| (h * 100.0).round());
        (!good).then(|| format!("{parts:?} % hidden, {fire:.2} m from a fire"))
    }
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
            for (who, stand) in everybody(number, stage, &painted.place) {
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
