use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
};

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
};

use super::*;
use crate::game::{
    battle::{
        arena::stance, body_tests::seen_of, boss_person, encounter_pool, foe_person, formation,
        ui::layout::tests::canvases,
    },
    roguelike::{
        CHAPTERS, JOURNEY_MAPS, JOURNEY_MARKER_PLANS,
        graph::NodeKind,
        stages::{STAGES, map_zone},
    },
    world::painting::Mood,
};

const PARTY: [Companion; 3] = [
    Companion::Linger,
    Companion::SwordSister,
    Companion::SpiritWitch,
];
const FOE: Person = Person {
    girth: 0.55,
    ..Person::human("stone_guardian")
};

/// Where the fight takes place when nothing is painted.
fn on_bare_ground(place: &Place, near: Vec2, foe: &Person, formation: &Formation) -> Posts {
    find(place, near, foe, formation, |_| false, |_| None)
}

#[test]
fn a_wide_foe_keeps_clear_of_what_stands_in_front() {
    let place = Place::sketch(&[], |_| false);
    let foe = Person {
        girth: 1.3,
        ..Person::human("river_demon")
    };
    let formation = formation::formation(&canvases()[0], &[], foe.model);
    let near = Vec2::splat(12.0);
    let free = on_bare_ground(&place, near, &foe, &formation);
    // a post in front of its shoulder
    let post = place.stand(free.foe) + place.frame.right * 1.1;
    let before = |p: Vec3| (p - post).dot(place.frame.right).abs() < 0.08;
    let posts = find(&place, near, &foe, &formation, before, |_| None);
    let shoulder = place.stand(posts.foe) - post;
    assert!(shoulder.dot(place.frame.right).abs() > foe.girth - 0.15);
}

#[test]
fn a_fight_at_the_waterside_moves_onto_dry_ground() {
    let dry = |p: Vec2| p.x < 12.0;
    let place = Place::sketch(&[], |p| !dry(p));
    for screen in canvases() {
        let formation = formation::formation(&screen, &PARTY[..2], FOE.model);
        let posts = on_bare_ground(&place, Vec2::new(11.5, 12.0), &FOE, &formation);
        assert!(dry(posts.hero) && dry(posts.foe), "{posts:?}");
        let across = picture_of(&place, posts.foe) - picture_of(&place, posts.hero);
        assert!(
            (across * PX - formation.foe).length() < 2.0,
            "{:?}",
            screen.0
        );
    }
}

#[test]
fn a_fight_moves_a_few_steps_to_have_a_hall_behind_it_but_not_across_the_place() {
    let place = Place::sketch(&[], |_| false);
    let near = Vec2::splat(8.0);
    let start = picture_of(&place, near);
    for screen in canvases() {
        let formation = formation::formation(&screen, &[], FOE.model);
        let backdrop = formation.backdrop(FOE.model);
        // a hall four metres high whose foot is so many metres above them in the picture
        let look = |foot: f32| {
            let hall = move |at: Vec2| {
                (at.y > start.y + foot).then_some(Painted {
                    height: 4.0,
                    water: false,
                })
            };
            let posts = find(&place, near, &FOE, &formation, |_| false, hall);
            let view = view_from(&place, posts.hero, &backdrop, GOOD, &hall);
            (posts.hero.distance(near), view)
        };
        let above = backdrop.iter().map(|p| p.y).fold(0.0, f32::max) / PX;
        let (way, view) = look(above + 0.8);
        assert!(
            way < 6.0 && view > 0.8,
            "{view} after {way} m, {:?}",
            screen.0
        );
        let (way, view) = look(above + 6.0);
        assert!(way < 0.5, "goes {way} m for {view}, {:?}", screen.0);
    }
}

#[test]
fn people_walk_a_few_steps_to_a_fight_and_never_through_anything() {
    let ditch = Place::sketch(&[], |p| (p.x - 8.0).abs() < 0.5);
    let walk = |from: f32, to: f32| walkable(&ditch, Vec2::new(from, 12.0), Vec2::new(to, 12.0));
    assert!(walk(9.0, 14.0));
    assert!(!walk(9.0, 17.0), "too far");
    assert!(!walk(7.0, 9.0), "over the ditch");
}

#[test]
fn still_water_shows_what_stands_beyond_it() {
    let place = Place::sketch(&[], |_| false);
    let up = place.frame.up.y;
    // a gate of four metres on the far shore of a pond, and the pond without it
    let gate = |at: Vec2| {
        let height = if at.y < 4.0 * up { at.y / up } else { 0.0 };
        Some(Painted {
            height: height.max(0.0),
            water: at.y < 0.0,
        })
    };
    let pond = |at: Vec2| {
        Some(Painted {
            height: 0.0,
            water: at.y < 0.0,
        })
    };
    let below = |depth: f32| Vec2::new(0.0, -depth);
    assert_eq!(worth(&place, below(2.0), 0.0, &gate), Some(1.0));
    assert_eq!(worth(&place, below(2.0), 0.0, &pond), Some(0.4));
    assert_eq!(worth(&place, below(5.0), 0.0, &gate), Some(0.4));
}

#[test]
fn nobody_is_in_front_of_what_there_is_to_look_at() {
    for screen in canvases() {
        let formation = formation::formation(&screen, &PARTY, FOE.model);
        let backdrop = formation.backdrop(FOE.model);
        assert!(backdrop.len() > 20, "{} at {:?}", backdrop.len(), screen.0);
        let head = body_of("hero", Shape::of(&screen)).up;
        assert!(backdrop.iter().all(|p| p.y >= head), "{:?}", screen.0);
    }
}

/// A location with the heights that its painting shows.
struct Shown {
    place: Place,
    scenery: Scenery,
    images: Assets<Image>,
}

impl Shown {
    fn open(name: &str) -> Self {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/places");
        let bytes = |file: &str| {
            std::fs::read(root.join(name).join(file))
                .unwrap_or_else(|e| panic!("{name}/{file}: {e}"))
        };
        let heights = Image::from_buffer(
            &bytes("height.webp"),
            ImageType::Extension("webp"),
            CompressedImageFormats::NONE,
            false,
            ImageSampler::default(),
            RenderAssetUsages::default(),
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut images = Assets::default();
        let mut scenery = Scenery::bare(name, Mood::NIGHT, Handle::default());
        scenery.height = images.add(heights);
        Self {
            place: Place::from_bytes(&bytes("ground.place"))
                .unwrap_or_else(|e| panic!("{name}: {e}")),
            scenery,
            images,
        }
    }

    fn covers(&self, p: Vec3) -> bool {
        self.scenery.covers(&self.images, &self.place, p)
    }
}

/// Where in the journey somebody waits for a fight, and everyone it may be.
struct Waits {
    stage: String,
    place: &'static str,
    spot: &'static str,
    foes: Vec<Person>,
    party: &'static [Companion],
}

fn journey() -> Vec<Waits> {
    let mut all = Vec::new();
    for (chapter, stages) in STAGES.iter().enumerate() {
        let party = match chapter {
            0..=2 => &PARTY[..1],
            3 | 4 => &PARTY[..2],
            _ => &PARTY[..],
        };
        for (number, stage) in stages.iter().enumerate() {
            let mut waits = |spot, foes| {
                all.push(Waits {
                    stage: format!("{}.{}", chapter + 1, number + 1),
                    place: stage.place,
                    spot,
                    foes,
                    party,
                });
            };
            let plan = JOURNEY_MARKER_PLANS[chapter][number];
            if plan.contains(&NodeKind::Boss) {
                let bosses = CHAPTERS[chapter].bosses.iter();
                waits("boss", bosses.map(|boss| boss_person(*boss)).collect());
                continue;
            }
            let pool = encounter_pool(map_zone(JOURNEY_MAPS[chapter][number]));
            let anyone = || pool.iter().map(|foe| foe_person(*foe)).collect::<Vec<_>>();
            let mut named = stage.foes.iter();
            let mut fights = ["fight1", "fight2"].into_iter();
            for kind in plan {
                let spot = match kind {
                    NodeKind::Fight => fights.next().expect("two fights at most"),
                    NodeKind::Elite => "elite",
                    _ => continue,
                };
                waits(
                    spot,
                    named
                        .next()
                        .map_or_else(anyone, |foe| vec![foe_person(*foe)]),
                );
            }
            // a chest may bite
            waits("chest", anyone());
        }
    }
    all
}

/// One of these fights on one screen.
struct Found {
    what: String,
    /// What is seen above their heads, 0..1.
    view: f32,
    /// How far the camera would have to leave the painting, in interface units.
    beyond: f32,
    /// How much of everyone's real body is behind something painted, 0..1, where they wait and where the two are
    /// when they strike each other.
    hidden: Vec<(&'static str, f32)>,
    striking: Vec<(&'static str, f32)>,
    /// Metres of the picture between where the others stand and where the formation wants them.
    aside: Vec<(&'static str, f32)>,
    /// Whether they walk there.
    afoot: bool,
}

/// The bodies as one sees them, by model and the direction they look in.
type Bodies = Mutex<HashMap<(&'static str, i32), Arc<Vec<Vec3>>>>;

/// Every fight of the journey on every screen.
static FIGHTS: LazyLock<Vec<Found>> = LazyLock::new(|| {
    let bodies = &Bodies::default();
    let body = |person: &Person, facing: f32| {
        // turned by two degrees at most to the next one that is kept, whoever asks first
        const STEP: f32 = 4.0;
        let step = (facing.to_degrees() / STEP).round();
        let key = (person.model, step as i32);
        if let Some(body) = bodies.lock().unwrap().get(&key) {
            return body.clone();
        }
        let body = Arc::new(seen_of(person, (step * STEP).to_radians()));
        bodies.lock().unwrap().insert(key, body.clone());
        body
    };
    let one = |waits: &Waits| {
        let shown = Shown::open(waits.place);
        let place = &shown.place;
        let painted = painted(&shown.scenery, &shown.images, place);
        let mut found = Vec::new();
        let Some(near) = place.anchor(waits.spot, 0.4) else {
            return found;
        };
        for foe in &waits.foes {
            for screen in canvases() {
                let formation = formation::formation(&screen, waits.party, foe.model);
                let posts = find(
                    place,
                    near.at,
                    foe,
                    &formation,
                    |p| shown.covers(p),
                    &painted,
                );
                let centre = picture_of(place, posts.hero) + formation.centre() / PX;
                let room = view::room(place.frame.size, formation.half_view());
                let beyond = (centre.abs() - room).max(Vec2::ZERO) * PX * formation.scale;
                let ahead = (posts.foe - posts.hero).normalize();
                let hero = Person::human("hero");
                let gone = |person: &Person, at: Vec2, looks: Vec2| {
                    let (body, feet) = (body(person, looks.to_angle()), place.stand(at));
                    let gone = body.iter().filter(|p| shown.covers(feet + **p)).count();
                    (person.model, gone as f32 / body.len() as f32)
                };
                let allies = posts.allies.iter();
                let friends = allies.map(|(who, at)| (Person::human(companion_model(*who)), *at));
                let party = [(hero, posts.hero)].into_iter().chain(friends);
                let hidden = [gone(foe, posts.foe, stance(&place.frame, -ahead, true))]
                    .into_iter()
                    .chain(
                        party.map(|(who, at)| gone(&who, at, stance(&place.frame, ahead, false))),
                    )
                    .collect();
                let (his, its) = strike_from(posts.hero, posts.foe, foe);
                let striking = vec![gone(&hero, his, ahead), gone(foe, its, -ahead)];
                let aside = |who: &'static str, at: Vec2, offset: Vec2| {
                    let away = picture_of(place, at) - picture_of(place, posts.hero) - offset / PX;
                    (who, away.length())
                };
                let companions = posts.allies.iter().zip(&formation.allies);
                let companions = companions
                    .map(|((who, at), (_, offset))| aside(companion_model(*who), *at, *offset));
                found.push(Found {
                    what: format!(
                        "{} {} {} {} {}x{}",
                        waits.stage, waits.place, waits.spot, foe.model, screen.0.x, screen.0.y
                    ),
                    view: view_from(
                        place,
                        posts.hero,
                        &formation.backdrop(foe.model),
                        GOOD,
                        &painted,
                    ),
                    beyond: beyond.max_element(),
                    hidden,
                    striking,
                    aside: companions
                        .chain([aside(foe.model, posts.foe, formation.foe)])
                        .collect(),
                    afoot: posts.afoot,
                });
            }
        }
        found
    };
    let journey = journey();
    std::thread::scope(|all| {
        let one = &one;
        let each: Vec<_> = journey.iter().map(|w| all.spawn(move || one(w))).collect();
        each.into_iter().flat_map(|w| w.join().unwrap()).collect()
    })
});

/// Fails with every fight of which `fault` has something to say.
fn no_fight(fault: impl Fn(&Found) -> Option<String>) {
    let wrong: Vec<String> = FIGHTS
        .iter()
        .filter_map(|fight| Some(format!("{}: {}", fight.what, fault(fight)?)))
        .collect();
    let all = FIGHTS.len();
    assert!(all > 1000, "{all} fights");
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Wherever a foe waits, the camera can show the whole fight, so that nobody stands behind the interface.
#[test]
fn every_location_has_room_for_a_fight_on_every_screen() {
    no_fight(|f| (f.beyond > 12.0).then(|| format!("{} beyond the painting", f.beyond)));
}

/// Who of them has this much or more.
fn whoever(of: &[(&str, f32)], much: f32) -> Option<String> {
    let those = of.iter().filter(|(_, has)| *has >= much);
    let those: Vec<_> = those.map(|(who, has)| format!("{who} {has:.2}")).collect();
    (!those.is_empty()).then(|| those.join(", "))
}

#[test]
fn nobody_fights_behind_something_painted() {
    no_fight(|f| whoever(&f.hidden, 0.1));
}

/// Where a blow lands is what everybody looks at.
#[test]
fn nobody_strikes_from_behind_something_painted() {
    no_fight(|f| whoever(&f.striking, 0.2));
}

/// The formation keeps them clear of the plates and of each other. Who has no room there and goes elsewhere stands
/// behind somebody, or out of the picture.
#[test]
fn everybody_has_room_where_the_formation_wants_them() {
    no_fight(|f| whoever(&f.aside, 0.2));
}

/// Floor alone behind the foe is the worst a fight can look like. Where nothing stands within reach of the spot
/// at which the two meet, only another spot would help.
#[test]
fn hardly_a_fight_takes_place_on_bare_floor() {
    let mut views = HashMap::<&str, Vec<f32>>::new();
    for fight in FIGHTS.iter().filter(|f| !f.what.contains(" chest ")) {
        let spot = fight.what.rsplitn(3, ' ').last().unwrap();
        views.entry(spot).or_default().push(fight.view);
    }
    let mean = |views: &[f32]| views.iter().sum::<f32>() / views.len() as f32;
    let mut spots: Vec<_> = views.iter().map(|(spot, all)| (mean(all), *spot)).collect();
    spots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let bare: Vec<_> = spots.iter().filter(|(view, _)| *view < 0.3).collect();
    assert!(
        bare.len() <= 8,
        "{} of {}: {bare:.2?}",
        bare.len(),
        spots.len()
    );
    let all = spots.iter().map(|(view, _)| *view).collect::<Vec<_>>();
    assert!(mean(&all) > 0.5, "{:.2} on the whole", mean(&all));
}

/// The picture goes elsewhere for a chest in its corner, but the road leads into the fights that everybody has.
#[test]
fn people_walk_over_to_nearly_every_fight() {
    let met = FIGHTS.iter().filter(|f| !f.what.contains(" chest "));
    let (walked, cut): (Vec<_>, Vec<_>) = met.partition(|f| f.afoot);
    let cut: Vec<_> = cut.iter().map(|f| f.what.as_str()).collect();
    assert!(cut.len() * 50 < walked.len(), "{}", cut.join("\n"));
}
