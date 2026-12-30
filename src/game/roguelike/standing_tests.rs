//! The shipped locations: the painting hides nobody, nobody stands in leaves, behind a pole or in a fire, and nobody
//! walks over what the painting shows.

use std::collections::BTreeMap;

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
};

use super::super::{
    event::RunDialogue,
    narrative::{NarrativeKind, NarrativeRecord},
    scene::{BODY, SceneMarker, Target, stage_markers},
    stages::{STAGES, Stage},
    staging::{Camp, Spot},
};
use super::*;
use crate::game::{
    core::Rng,
    world::{painting, world},
};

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
/// stops to talk, whatever he comes from.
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
        scene.low = low(&others(&run, &scene, place));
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
                (scene.at, scene.used) = (Some(stop), Some(Target::Marker(i)));
                let is_seen = |at| painting::is_seen(painted.hidden(at, 1.7, 0.42));
                if let Some((spot, _)) = scene.clear_view(place, is_seen) {
                    stop = spot;
                }
                all.insert(name, hero(stop, (there - stop).to_angle()));
            }
        }
    }
    all
}

/// The hero and the companions, as they take their places at a fire.
fn who_rests(run: &RunState) -> impl Iterator<Item = &'static str> {
    let party = run.party_companions().iter();
    std::iter::once("hero").chain(party.map(|who| companion_model(*who)))
}

impl Painted {
    fn hidden(&self, at: Vec2, tall: f32, wide: f32) -> [f32; 3] {
        painting::hidden(&self.picture, &self.place, at, tall, wide)
    }

    /// What is wrong with standing there.
    fn trouble(&self, stand: &Stand) -> Option<String> {
        let hidden = self.hidden(stand.at, stand.height(), stand.who.girth * 1.4);
        let fires = self.place.fires_at(stand.at);
        let fire = fires.map(|f| f.distance(stand.at)).fold(99.0, f32::min);
        let parts = hidden.map(|h| (h * 100.0).round());
        let good = painting::is_seen(hidden) && fire >= 0.8;
        (!good).then(|| format!("{parts:?} % hidden, {fire:.2} m from a fire"))
    }

    /// Shares of somebody on this seat over which a flame is painted, and whom something in front of them hides.
    fn on_seat(&self, spot: &Spot) -> [f32; 2] {
        const FLAME: u8 = 32;
        const WIDE: usize = 12;
        const TALL: usize = 18;
        let (frame, size) = (&self.place.frame, self.picture.size().as_vec2());
        let seat = self.place.ground.height(spot.beside) + spot.seat.height;
        let pixels = self.picture.data.as_ref().expect("pixels");
        let (mut flames, mut hidden) = (0, 0);
        for i in 0..WIDE * TALL {
            let (x, up) = (
                (i % WIDE) as f32 / WIDE as f32 - 0.5,
                (i / WIDE) as f32 / TALL as f32,
            );
            let point = world(spot.seat.at, seat + up * 0.9) + frame.right * x * 0.6;
            let uv = frame.plane(point) / frame.size * Vec2::new(1.0, -1.0) + 0.5;
            let at = (uv * size).as_uvec2();
            let pixel = 4 * (at.y as usize * size.x as usize + at.x as usize);
            flames += i32::from(pixels[pixel + 2] == FLAME);
            hidden += i32::from(painting::hides(&self.picture, frame, point, seat));
        }
        [flames, hidden].map(|n| n as f32 / (WIDE * TALL) as f32)
    }
}

/// The names of all shipped locations.
fn all_places() -> std::collections::BTreeSet<&'static str> {
    STAGES.iter().copied().flatten().map(|s| s.place).collect()
}

impl Painted {
    /// Solid things that somebody can walk through, although they rise higher than any step: where each is, and how many
    /// square metres of the ground it takes.
    fn walked_through(&self) -> Vec<(Vec2, f32)> {
        const CELL: f32 = 0.125;
        const SOLID: u8 = 0;
        let (frame, ground, size) = (&self.place.frame, &self.place.ground, self.picture.size());
        let pixels = self.picture.data.as_ref().expect("pixels");
        let mut cells: BTreeMap<(i32, i32), u32> = BTreeMap::new();
        for y in (0..size.y).step_by(2) {
            for x in (0..size.x).step_by(2) {
                let at = 4 * (y * size.x + x) as usize;
                let [high, low, SOLID] = pixels[at..at + 3] else {
                    continue;
                };
                let height = (high as f32 * 256.0 + low as f32) * 0.01 - 8.0;
                let uv = (UVec2::new(x, y).as_vec2() + 0.5) / size.as_vec2();
                let plane = Vec2::new(uv.x - 0.5, 0.5 - uv.y) * frame.size;
                let map = map_of(frame.at_height(plane, height));
                let above = height - ground.height(map);
                if (0.45..1.6).contains(&above) && ground.fits(map, BODY) {
                    let cell = (map / CELL).floor().as_ivec2();
                    *cells.entry((cell.x, cell.y)).or_default() += 1;
                }
            }
        }
        cells.retain(|_, pixels| *pixels > 1);
        let mut things = Vec::new();
        while let Some((first, _)) = cells.pop_first() {
            let mut thing = vec![first];
            let mut next = 0;
            while let Some(&(x, y)) = thing.get(next) {
                let around = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (x + dx, y + dy)));
                thing.extend(around.filter(|cell| cells.remove(cell).is_some()));
                next += 1;
            }
            let at = (Vec2::new(first.0 as f32, first.1 as f32) + 0.5) * CELL;
            things.push((at, thing.len() as f32 * CELL * CELL));
        }
        things
    }
}

/// A loose rope or an arrow in the ground stops nobody.
#[test]
fn nobody_walks_through_what_the_picture_shows() {
    const LOOSE: f32 = 0.15;
    let look = |name: &'static str| {
        let things = painted(name).walked_through().into_iter();
        let big = things.filter(|(_, area)| *area > LOOSE);
        big.map(|(at, area)| format!("{name} at {at:.1}: {area:.2} m2"))
            .collect::<Vec<_>>()
    };
    let wrong: Vec<String> = std::thread::scope(|all| {
        let looks: Vec<_> =
            (all_places().into_iter().map(|n| all.spawn(move || look(n)))).collect();
        looks.into_iter().flat_map(|l| l.join().unwrap()).collect()
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Whether an outline goes around a spot.
fn encloses(outline: &[[f32; 2]], p: Vec2) -> bool {
    let corners = outline.iter().zip(outline.iter().cycle().skip(1));
    let crossed = corners.filter(|([ax, ay], [bx, by])| {
        (*ay > p.y) != (*by > p.y) && p.x < ax + (p.y - ay) / (by - ay) * (bx - ax)
    });
    crossed.count() % 2 == 1
}

/// Boulders and bushes that only the painter drew are written down in the workshop's files.
#[test]
fn what_only_the_painter_drew_stops_people_too() {
    let mut open = Vec::new();
    for name in all_places() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let file = root.join("tools/world/places").join(format!("{name}.json"));
        let text = std::fs::read_to_string(&file).expect(name);
        let words: serde_json::Value = serde_json::from_str(&text).expect(name);
        let place = Place::shipped(name);
        for outline in words["ground"]["closed"].as_array().into_iter().flatten() {
            let outline: Vec<[f32; 2]> = serde_json::from_value(outline.clone()).expect(name);
            let first = Vec2::from(outline[0]);
            let around =
                (-40..=40).flat_map(|x| (-40..=40).map(move |y| Vec2::new(x as f32, y as f32)));
            let spots = around
                .map(|d| first + d * 0.2)
                .filter(|p| encloses(&outline, *p));
            open.extend(
                spots
                    .filter(|p| place.ground.fits(*p, BODY))
                    .map(|p| format!("{name} {p:.1}")),
            );
        }
    }
    assert!(open.is_empty(), "{}", open.join(", "));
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

/// At every fire of the journey there is a seat for each of the party, in no flame, in full view and in nobody's way,
/// and they find the way to it.
#[test]
fn everybody_has_a_seat_at_every_fire() {
    let (mut wrong, mut fires) = (Vec::new(), 0);
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let mut run = run_at(chapter, index);
            let mut scene = RunSceneState::new(
                run.journey_map(),
                stage_markers(&mut run, stage, &mut Rng(7)),
            );
            let rest = |m: &SceneMarker| m.kind == NodeKind::Rest;
            let Some(rest) = scene.markers.iter().position(rest) else {
                continue;
            };
            fires += 1;
            let name = format!("{}.{} {}", chapter + 1, index + 1, stage.place);
            let painted = painted(stage.place);
            let place = &painted.place;
            scene.place(place);
            scene.at = Some(scene.markers[rest].at);
            scene.used = Some(Target::Marker(rest));
            let mut dialogue = RunDialogue::default();
            dialogue.open_rest(&run);
            let Some(camp) = Camp::of(&run, &scene, &dialogue, place) else {
                wrong.push(format!("{name}: no fire or no seats"));
                continue;
            };
            let from = scene.markers[rest].at;
            scene.at = Some(camp.spots[0].beside);
            if Camp::of(&run, &scene, &dialogue, place).is_none() {
                wrong.push(format!("{name}: the night is over before the hero sits"));
            }
            let party: Vec<_> = who_rests(&run).collect();
            if camp.spots.len() < party.len() {
                wrong.push(format!("{name}: {} seats for {party:?}", camp.spots.len()));
            }
            let others = others(&run, &scene, place);
            let mut taken: Vec<Vec2> = others.iter().map(|stand| stand.at).collect();
            for (who, spot) in party.iter().zip(&camp.spots) {
                let at = spot.seat.at;
                let near = |p: Vec2| p.distance(at).min(p.distance(spot.beside));
                let room = taken.iter().map(|p| near(*p)).fold(9.0, f32::min);
                let [flames, hidden] = painted.on_seat(spot).map(|share| share * 100.0);
                let fire = place.fires_at(spot.beside).map(near).fold(9.0, f32::min);
                let away = spot.beside.distance(at);
                let way = place.ground.path(from, spot.beside, BODY).is_some();
                let seen = flames <= 3.0 && hidden <= 10.0;
                if !seen || fire < 0.8 || room < 0.7 || away > 0.9 || !way {
                    wrong.push(format!(
                        "{name}: {who} at {at:.2}: {flames:.0} % in the flames, {hidden:.0} % hidden, {fire:.2} m from a \
                         fire, {room:.2} m from the next, stands {away:.2} m beside, a way there: {way}"
                    ));
                }
                taken.extend([at, spot.beside]);
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    assert!(fires >= 12, "{fires}");
}
