//! Puts a stage on screen: its location, the hero and companions, locals, enemies and finds.

use std::{
    collections::{HashMap, VecDeque},
    f32::consts::FRAC_PI_2,
};

use bevy::{camera::RenderTarget, prelude::*};

use super::super::{
    battle,
    journey::{BossKind, Companion},
    state::AppState,
    world::{
        Held, Motion, Person, PersonLook, Place, PlaceCamera, map_of,
        painting::{self, Glow, Scenery, SceneryPart},
        people, view,
    },
};
use super::{
    RunState,
    event::RunDialogue,
    graph::NodeKind,
    page::Page,
    puzzle,
    scene::{Bystander, Footing, Happening, RunSceneState, turn},
    stages::{FOX, adds, event_actor, goes_away, guide_actor, stage_at},
    staging::Camp,
};

/// Metres a second at which each gait's feet stay planted.
const WALKING: f32 = 0.92;
const RUNNING: f32 = 4.4;
const RUNNING_LIGHT: f32 = 3.12;
/// The fox limps away.
const FOX_PACE: f32 = 0.9;
/// Distance between people walking in line.
const SPACING: f32 = 1.15;

/// Skips pictures and models: for runs that nobody watches.
#[derive(Resource)]
pub struct Unseen;

/// Who stands where. Exists while a stage's people are on screen.
#[derive(Resource)]
pub struct Cast {
    hero: Entity,
    party: Vec<Fellow>,
    /// People, enemies and finds, by marker.
    actors: HashMap<usize, Entity>,
    /// Where the hero has been, newest first, 0.2 m apart.
    trail: VecDeque<Vec2>,
    /// The companions' places around a camp fire, as long as they rest there.
    pub(super) seats: Vec<Vec2>,
}

struct Fellow {
    who: Companion,
    entity: Entity,
    at: Vec2,
    facing: f32,
    pace: f32,
}

/// Belongs to the stage on screen and leaves with it.
#[derive(Component)]
pub struct OnStage;

/// Looks at the hero when they come near, otherwise this way.
#[derive(Component)]
pub(super) struct Local {
    facing: f32,
    /// Has somebody else to talk to and looks up only when spoken to.
    engaged: bool,
}

/// A creature that is held no longer. It leaves its prison this way while that is told.
#[derive(Component)]
pub(super) struct SetFree {
    way: Vec2,
    /// Where it stops and looks back.
    stops: Vec2,
    /// Metres it has gone.
    gone: f32,
    /// Seconds it has stood at the rim.
    paused: f32,
}

impl SetFree {
    /// To beyond the rim of its prison, and one step more.
    const RIM: f32 = 5.0;
    const ONE_MORE: f32 = 0.8;

    pub fn new(place: &Place, from: Vec2, people: &[Vec2]) -> Self {
        let way = way_out(place, from, people);
        Self {
            way,
            stops: from + way * (Self::RIM + Self::ONE_MORE),
            gone: 0.0,
            paused: 0.0,
        }
    }

    /// What has to be in the picture until it leaves: where it looks back, and as it is taller than a person, the
    /// ground a little further up.
    pub fn last_seen(&self, place: &Place) -> [Vec2; 2] {
        let up = map_of(place.frame.view).normalize_or_zero();
        [self.stops, self.stops + up * 1.3]
    }
}

/// Fades out and is gone, or first walks off at some pace.
#[derive(Component)]
pub(super) struct Leaving {
    pace: f32,
}

/// Lies asleep until the stage's story is told.
#[derive(Component)]
pub(super) struct Sleeper;

/// What a beaten boss does while its end is told.
enum Fallen {
    Lies,
    GoesFree,
    Fades,
}

fn fallen(boss: BossKind) -> Fallen {
    match boss {
        BossKind::MountainFiend => Fallen::Lies,
        BossKind::ThunderQilin => Fallen::GoesFree,
        _ => Fallen::Fades,
    }
}

/// Who comes free with a boss's end and stands there while it is told.
pub(super) fn freed(boss: BossKind) -> Option<&'static str> {
    match boss {
        BossKind::RiverDemon => Some("boatman_young"),
        BossKind::MirrorMinister => Some("taoist"),
        _ => None,
    }
}

fn local_person(model: &'static str) -> Person {
    Person {
        moves: if model == FOX { FOX } else { "human" },
        ..Person::human(model)
    }
}

/// Light of a mechanism's part.
#[derive(Component)]
pub(super) struct PartLight(usize);

/// The light that rises when the story has been told.
#[derive(Component)]
pub(super) struct Kindled;

pub(in crate::game) fn companion_model(who: Companion) -> &'static str {
    match who {
        Companion::Linger => "linger",
        Companion::SwordSister => "yueheng",
        Companion::SpiritWitch => "nanyao",
    }
}

impl Cast {
    pub(in crate::game) fn hero(&self) -> Entity {
        self.hero
    }

    pub(in crate::game) fn actor(&self, marker: usize) -> Option<Entity> {
        self.actors.get(&marker).copied()
    }

    /// Where the companions are.
    pub(super) fn party(&self) -> impl Iterator<Item = Vec2> {
        self.party.iter().map(|fellow| fellow.at)
    }

    pub(in crate::game) fn companion(&self, who: Companion) -> Option<Entity> {
        self.party.iter().find(|f| f.who == who).map(|f| f.entity)
    }
}

/// Makes the stage's location the one on screen. One that is already open stays.
pub(in crate::game) fn show_place(
    commands: &mut Commands,
    assets: &AssetServer,
    run: &RunState,
    scenery: Option<&Scenery>,
    unseen: bool,
    parts: &Query<Entity, With<SceneryPart>>,
) {
    let stage = stage_at(run.chapter, run.stage);
    if scenery.is_some_and(|s| s.name == stage.place && s.mood.picture == stage.mood.picture) {
        return;
    }
    for part in parts {
        commands.entity(part).despawn();
    }
    commands.insert_resource(if unseen {
        painting::load_ground(assets, stage.place, stage.mood)
    } else {
        painting::load(assets, stage.place, stage.mood)
    });
}

/// Opens the stage's location with its own camera.
pub(super) fn open_place(
    mut commands: Commands,
    assets: Res<AssetServer>,
    run: Option<Res<RunState>>,
    scenery: Option<Res<Scenery>>,
    unseen: Option<Res<Unseen>>,
    parts: Query<Entity, With<SceneryPart>>,
    mut flat: Query<(Entity, &mut Camera, Option<&RenderTarget>), With<Camera2d>>,
) {
    let Some(run) = run else { return };
    show_place(
        &mut commands,
        &assets,
        &run,
        scenery.as_deref(),
        unseen.is_some(),
        &parts,
    );
    if unseen.is_some() {
        return;
    }
    // one camera at a time: the painting's replaces the flat one, menus included
    let camera = commands
        .spawn((OnStage, view::camera(), IsDefaultUiCamera))
        .id();
    for (entity, mut flat, target) in &mut flat {
        flat.is_active = false;
        commands.entity(entity).remove::<IsDefaultUiCamera>();
        if let Some(target) = target {
            commands.entity(camera).insert(target.clone());
        }
    }
}

/// Takes the stage off the screen. A fight keeps it, and so does what comes of the fight.
pub(in crate::game) fn close_place(
    mut commands: Commands,
    state: Res<State<AppState>>,
    everyone: Query<Entity, With<OnStage>>,
    mut flat: Query<(Entity, &mut Camera), With<Camera2d>>,
) {
    if matches!(
        state.get(),
        AppState::Battle | AppState::Reward | AppState::Ending
    ) {
        return;
    }
    for entity in &everyone {
        commands.entity(entity).despawn();
    }
    for (entity, mut camera) in &mut flat {
        camera.is_active = true;
        commands.entity(entity).insert(IsDefaultUiCamera);
    }
    commands.remove_resource::<Cast>();
}

/// Where the hero came from when he appears at `at`, newest first.
pub(super) fn way_here(place: &Place, at: Vec2, facing: f32) -> VecDeque<Vec2> {
    let back = -Vec2::from_angle(facing);
    (0..24)
        .map(|i| place.ground.slide(at, back * i as f32 * 0.2, 0.25))
        .collect()
}

/// How far back on the hero's way the companion number `i` walks.
pub(super) fn in_line(i: usize) -> usize {
    ((i + 1) as f32 * SPACING / 0.2) as usize
}

/// Places everyone once the location is known.
pub(super) fn enter(
    mut commands: Commands,
    assets: Res<AssetServer>,
    footing: Footing,
    run: Option<Res<RunState>>,
    scene: Option<ResMut<RunSceneState>>,
    cast: Option<Res<Cast>>,
    unseen: Option<Res<Unseen>>,
    mut cameras: Query<&mut PlaceCamera>,
) {
    let (Some(run), Some(mut scene), Some(place)) = (run, scene, footing.place()) else {
        return;
    };
    let (Some(at), None, None) = (scene.at, cast, unseen) else {
        return;
    };
    let stage = stage_at(run.chapter, run.stage);
    let mut person = |who: Person, at: Vec2, facing: f32| {
        let entity = people::spawn(&mut commands, &assets, who, place.stand(at), facing);
        commands.entity(entity).insert(OnStage);
        entity
    };
    let hero = person(Person::human("hero"), at, scene.facing);
    let trail = way_here(place, at, scene.facing);
    let party = run
        .party_companions()
        .iter()
        .enumerate()
        .map(|(i, who)| {
            let spot = trail[in_line(i) % trail.len()];
            let entity = person(Person::human(companion_model(*who)), spot, scene.facing);
            Fellow {
                who: *who,
                entity,
                at: spot,
                facing: scene.facing,
                pace: 0.0,
            }
        })
        .collect();
    let mut actors = HashMap::new();
    let mut locals = Vec::new();
    let mut busy = Vec::new();
    let mut sleepers = Vec::new();
    let mut gone = None;
    let mut free = None;
    let mut bystanders = Vec::new();
    let story = scene.markers.iter().position(|m| m.kind == NodeKind::Story);
    let beside = |at: Vec2, facing: f32| {
        let ahead = Vec2::from_angle(facing);
        let side = ahead.perp() * 1.1 - ahead * 0.4;
        let mut sides = [at + side, at - side].into_iter();
        let free = sides.find(|spot| place.ground.fits(*spot, 0.3));
        free.unwrap_or(at + side)
    };
    // who binds a wound is seen from the side on which she works
    let leftwards = map_of(-place.frame.right).to_angle();
    for (i, marker) in scene.markers.iter().enumerate() {
        let local = match marker.kind {
            NodeKind::Fight | NodeKind::Elite if !marker.cleared => {
                actors.insert(
                    i,
                    person(battle::foe_person(marker.content), marker.at, marker.facing),
                );
                continue;
            }
            NodeKind::Boss if !marker.cleared => {
                actors.insert(
                    i,
                    person(battle::boss_person(run.boss), marker.at, marker.facing),
                );
                continue;
            }
            NodeKind::Boss => {
                let entity = person(battle::boss_person(run.boss), marker.at, marker.facing);
                match fallen(run.boss) {
                    Fallen::Lies => busy.push((entity, "sleep")),
                    Fallen::GoesFree => {
                        let people: Vec<Vec2> = trail.iter().copied().take(12).collect();
                        free = Some((entity, SetFree::new(place, marker.at, &people)));
                    }
                    Fallen::Fades => gone = Some(entity),
                }
                if let Some(who) = freed(run.boss) {
                    let at = beside(marker.at, marker.facing);
                    let at = place.ground.nearest_open(at, 0.3).unwrap_or(at);
                    person(Person::human(who), at, marker.facing);
                }
                continue;
            }
            NodeKind::Chest => {
                let who = Person {
                    model: "chest",
                    moves: "chest",
                    girth: 0.4,
                };
                let entity = person(who, marker.at, marker.facing);
                busy.push((entity, if marker.cleared { "opened" } else { "idle" }));
                actors.insert(i, entity);
                continue;
            }
            NodeKind::Story => stage.teller,
            NodeKind::Event => event_actor(marker.content),
            NodeKind::Market => Some(("merchant", "idle")),
            NodeKind::Guide => Some((guide_actor(scene.map), "idle")),
            _ => None,
        };
        // Linger tells the first story herself, then she is in the party
        let joined = |model: &str| {
            let mut party = run.party_companions().iter();
            party.any(|c| companion_model(*c) == model)
        };
        let left = marker.cleared && goes_away(&run, marker);
        if let Some((model, doing)) = local.filter(|(model, _)| !left && !joined(model)) {
            let (at, facing) = marker.seat.unwrap_or((marker.at, marker.facing));
            let facing = match doing {
                // the snare holds its hind leg from the side of the cage
                "trapped" => facing + FRAC_PI_2,
                "bind" => leftwards,
                _ => facing,
            };
            let entity = person(local_person(model), at, facing);
            actors.insert(i, entity);
            busy.push((entity, doing));
            bystanders.extend(adds(&run, marker).map(|line| Bystander {
                at,
                reach: marker.reach + at.distance(marker.at),
                says: Page::new(line),
                after: Some(i),
            }));
            if doing == "idle" {
                locals.push((entity, facing, false));
            }
        }
    }
    for (spot, model, doing, says) in stage.folk {
        let Some(anchor) = place.anchor(spot, 0.3) else {
            continue;
        };
        let bound = *spot == stage.story_spot && stage.teller.is_some_and(|t| t.1 == "bind");
        let (at, facing) = if *doing == "sleep" {
            (anchor.at, anchor.facing)
        } else if bound {
            // face to face with her, one leg beside her knees
            let ahead = Vec2::from_angle(leftwards);
            let at = anchor.at + ahead * 0.5 + ahead.perp() * 0.05;
            (at, leftwards + std::f32::consts::PI)
        } else {
            (beside(anchor.at, anchor.facing), anchor.facing)
        };
        let at = place.ground.nearest_open(at, 0.3).unwrap_or(at);
        let entity = person(Person::human(model), at, facing);
        busy.push((entity, *doing));
        if *doing == "sleep" {
            sleepers.push(entity);
        } else if doing.starts_with("idle") || *doing == "talk" {
            locals.push((entity, facing, *doing == "talk"));
        }
        bystanders.push(Bystander {
            at,
            reach: 1.6,
            says: Page::new(says),
            after: story.filter(|_| *doing == "sleep"),
        });
    }
    scene.bystanders = bystanders;
    for (entity, doing) in busy {
        commands.entity(entity).insert(Motion::new(doing));
    }
    for (entity, facing, engaged) in locals {
        commands.entity(entity).insert(Local { facing, engaged });
    }
    for entity in sleepers {
        commands.entity(entity).insert(Sleeper);
    }
    if let Some(entity) = gone {
        commands.entity(entity).insert(Leaving { pace: 0.0 });
    }
    if let Some((entity, free)) = free {
        commands.entity(entity).insert(free);
    }
    if let Some(anchor) = stage.kindled.and_then(|spot| place.anchor(spot, 0.3)) {
        commands.spawn((
            OnStage,
            Kindled,
            Glow {
                colour: LinearRgba::rgb(0.42, 1.0, 0.82),
                strength: 0.0,
                reach: 7.0,
            },
            Transform::from_translation(place.stand(anchor.at) + Vec3::Y * 0.8),
        ));
    }
    if stage.puzzle {
        for (part, spot) in scene.parts.iter().enumerate() {
            // it stands before whoever stands on the spot
            let facing = puzzle::PARTS.get(part).and_then(|p| place.anchors.get(*p));
            let ahead = facing.map_or(Vec2::ZERO, |a| Vec2::from_angle(a.facing) * 1.2);
            commands.spawn((
                OnStage,
                PartLight(part),
                Glow {
                    colour: stage.mood.lamp,
                    strength: 0.0,
                    reach: 4.5,
                },
                Transform::from_translation(place.stand(*spot + ahead) + Vec3::Y * 1.6),
            ));
        }
    }
    for mut camera in &mut cameras {
        camera.cut = true;
    }
    commands.insert_resource(Cast {
        hero,
        party,
        actors,
        trail,
        seats: Vec::new(),
    });
}

/// Gait for a speed: clip and how fast to play it.
fn gait(speed: f32, robed: bool) -> (&'static str, f32) {
    if speed < 0.12 {
        ("idle", 1.0)
    } else if speed < 2.0 {
        (
            if robed { "walk_light" } else { "walk" },
            (speed / WALKING).max(0.6),
        )
    } else if robed {
        ("run_light", speed / RUNNING_LIGHT)
    } else {
        ("run", speed / RUNNING)
    }
}

/// Somebody draws or sheathes.
fn arm(mut body: EntityCommands, model: &str, holds: bool, armed: bool) {
    if holds && !armed {
        body.remove::<Held>();
    } else if let Some(weapon) = battle::weapon_of(model).filter(|_| armed && !holds) {
        body.insert(weapon);
    }
}

/// Shows the hero and lets the companions come along.
pub(super) fn follow_hero(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<AssetServer>,
    footing: Footing,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    cast: Option<ResMut<Cast>>,
    mut bodies: Query<(Entity, &mut Transform, &mut Motion, Has<Held>)>,
) {
    let (Some(run), Some(scene), Some(place), Some(mut cast)) = (run, scene, footing.place(), cast)
    else {
        return;
    };
    let Some(at) = scene.at else { return };
    let dt = time.delta_secs().max(1e-4);
    let cast = &mut *cast;
    let camp = Camp::of(&run, &scene, &dialogue);
    if let Ok((_, mut transform, mut motion, holds)) = bodies.get_mut(cast.hero) {
        transform.translation = place.stand(at);
        transform.rotation = people::turned(scene.facing);
        (motion.idle, motion.pace) = match &camp {
            Some(camp) => (camp.does(None), 1.0),
            None => gait(scene.velocity.length(), false),
        };
        let armed = camp.as_ref().is_some_and(|camp| camp.armed(None));
        arm(commands.entity(cast.hero), "hero", holds, armed);
    }
    while cast.trail[0].distance(at) >= 0.2 {
        let next = cast.trail[0] + (at - cast.trail[0]).clamp_length_max(0.2);
        cast.trail.push_front(next);
        cast.trail.truncate(48);
    }
    // someone who joins steps out of the scene they were met in
    for who in run.party_companions() {
        if cast.party.iter().any(|f| f.who == *who) {
            continue;
        }
        let met = scene.markers.iter().position(|m| m.kind == NodeKind::Story);
        let actor = met.and_then(|i| Some((cast.actors.remove(&i)?, scene.markers[i].at)));
        let (entity, at) = actor.unwrap_or_else(|| {
            let person = Person::human(companion_model(*who));
            (
                people::spawn(
                    &mut commands,
                    &assets,
                    person,
                    place.stand(at),
                    scene.facing,
                ),
                at,
            )
        });
        commands.entity(entity).insert(OnStage).remove::<Local>();
        cast.party.push(Fellow {
            who: *who,
            entity,
            at,
            facing: scene.facing,
            pace: 0.0,
        });
    }
    if camp.is_none() {
        cast.seats.clear();
    } else if let Some(camp) = camp.as_ref().filter(|_| cast.seats.is_empty()) {
        let party: Vec<Companion> = cast.party.iter().map(|fellow| fellow.who).collect();
        let ours = |entity| entity == cast.hero || cast.party.iter().any(|f| f.entity == entity);
        let others = bodies.iter().filter(|(entity, ..)| !ours(*entity));
        let others = others.map(|(_, transform, ..)| map_of(transform.translation));
        let near = others.filter(|other| other.distance(camp.fire) < 3.0);
        let taken: Vec<Vec2> = std::iter::once(at).chain(near).collect();
        cast.seats = camp.seats(place, &taken, &party);
    }
    for i in 0..cast.party.len() {
        let mut goal = cast.trail[in_line(i).min(cast.trail.len() - 1)];
        if let Some(seat) = cast.seats.get(i) {
            goal = *seat;
        }
        let others: Vec<Vec2> = std::iter::once(at)
            .chain(
                cast.party
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, f)| f.at),
            )
            .collect();
        let fellow = &mut cast.party[i];
        let mut way = goal - fellow.at;
        let resting = scene.velocity.length() < 0.3;
        // near enough while everyone rests: stay, do not shuffle
        let (near, still) = if camp.is_some() {
            (0.12, 0.3)
        } else {
            (0.55, 0.9)
        };
        if resting && (way.length() < near || fellow.pace < 0.1 && way.length() < still) {
            way = Vec2::ZERO;
        }
        let wanted = if way == Vec2::ZERO {
            0.0
        } else {
            (way.length() * 3.2).clamp(0.7, 5.2)
        };
        fellow.pace += (wanted - fellow.pace) * (1.0 - (-9.0 * dt).exp());
        if wanted == 0.0 && fellow.pace < 0.25 {
            fellow.pace = 0.0;
        }
        let mut push = Vec2::ZERO;
        for other in others {
            let gap = fellow.at - other;
            if gap.length() < 0.62 {
                push += gap.normalize_or(Vec2::X) * (0.62 - gap.length()) * 4.0;
            }
        }
        let before = fellow.at;
        fellow.at = place.ground.slide(
            before,
            (way.normalize_or_zero() * fellow.pace + push) * dt,
            0.24,
        );
        if fellow.at.distance(goal) > 6.0 {
            fellow.at = place.ground.nearest_open(goal, 0.24).unwrap_or(goal);
        }
        let look = match &camp {
            _ if fellow.pace > 0.3 => way,
            Some(camp) => camp.looks_at(at, fellow.who) - fellow.at,
            None => at - fellow.at,
        };
        if look.length() > 0.1 {
            fellow.facing = turn(
                fellow.facing,
                look.to_angle(),
                if fellow.pace > 0.3 { 11.0 } else { 3.0 },
                dt,
            );
        }
        if let Ok((_, mut transform, mut motion, holds)) = bodies.get_mut(fellow.entity) {
            transform.translation = place.stand(fellow.at);
            transform.rotation = people::turned(fellow.facing);
            (motion.idle, motion.pace) = match &camp {
                Some(camp) if fellow.pace == 0.0 => (camp.does(Some(fellow.who)), 1.0),
                _ => gait(fellow.pace.min(before.distance(fellow.at) / dt + 0.2), true),
            };
            let armed = camp
                .as_ref()
                .is_some_and(|camp| camp.armed(Some(fellow.who)));
            let model = companion_model(fellow.who);
            arm(commands.entity(fellow.entity), model, holds, armed);
        }
    }
}

/// Enemies move, locals look up, sleepers wake, and who has no more business here sets off.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn animate_others(
    time: Res<Time>,
    mut commands: Commands,
    footing: Footing,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    cast: Option<ResMut<Cast>>,
    mut happenings: MessageReader<Happening>,
    mut bodies: Query<(&mut Transform, &mut Motion, &Person, Option<&Local>), Without<Sleeper>>,
    mut sleepers: Query<&mut Motion, With<Sleeper>>,
) {
    let (Some(run), Some(scene), Some(place), Some(mut cast)) = (run, scene, footing.place(), cast)
    else {
        return;
    };
    let dt = time.delta_secs();
    let asked = scene.partner().filter(|_| dialogue.active);
    for (mut transform, _, _, local) in &mut bodies {
        let (Some(Local { facing, engaged }), Some(hero)) = (local, scene.at) else {
            continue;
        };
        let here = map_of(transform.translation);
        let spoken_to = asked.is_some_and(|at| at.distance(here) < 0.2);
        let look = if spoken_to || !engaged && hero.distance(here) < 3.0 {
            (hero - here).to_angle()
        } else {
            *facing
        };
        let now = transform.rotation;
        transform.rotation = now.slerp(people::turned(look), 1.0 - (-4.0 * dt).exp());
    }
    for happening in happenings.read() {
        let (index, clip) = match happening {
            Happening::Spotted(index) => (index, "roar"),
            Happening::Opened(index) => (index, "open"),
            _ => continue,
        };
        let actor = cast.actors.get(index);
        if let Some(Ok((_, mut motion, ..))) = actor.map(|e| bodies.get_mut(*e)) {
            motion.once(clip, 1.4);
        }
    }
    for mut motion in &mut sleepers {
        motion.idle = if story_told(&scene, &dialogue) {
            "sit"
        } else {
            "sleep"
        };
    }
    let mut gone = Vec::new();
    for (index, entity) in &cast.actors {
        let marker = &scene.markers[*index];
        let Ok((mut transform, mut motion, who, _)) = bodies.get_mut(*entity) else {
            continue;
        };
        if marker.is_foe() {
            transform.translation = place.stand(marker.at);
            transform.rotation = people::turned(marker.facing);
            (motion.idle, motion.pace) = gait(marker.watch.pace, false);
            if marker.watch.pace < 0.12 && marker.watch.alert > 0.0 {
                motion.idle = "ready";
            }
            if marker.cleared {
                gone.push((*index, *entity, 0.0));
            }
        } else if marker.kind == NodeKind::Chest {
            motion.idle = if marker.cleared { "opened" } else { "idle" };
        } else if marker.cleared && !dialogue.active && goes_away(&run, marker) {
            let walks = who.model == FOX;
            if let Some(hero) = scene.at.filter(|_| walks) {
                let away = map_of(transform.translation) - hero;
                transform.rotation = people::turned(away.to_angle());
                motion.idle = "walk";
            }
            gone.push((*index, *entity, if walks { FOX_PACE } else { 0.0 }));
        }
    }
    for (index, entity, pace) in gone {
        cast.actors.remove(&index);
        let mut body = commands.entity(entity);
        body.remove::<Local>().insert(Leaving { pace });
    }
}

/// Whoever leaves walks off or fades, even while the hero looks at what the fight has brought.
pub(super) fn see_off(
    time: Res<Time>,
    mut commands: Commands,
    footing: Footing,
    mut leaving: Query<(Entity, &Leaving, &mut PersonLook, &mut Transform)>,
) {
    let Some(place) = footing.place() else { return };
    let dt = time.delta_secs();
    for (entity, Leaving { pace }, mut look, mut transform) in &mut leaving {
        if *pace > 0.0 {
            let ahead = map_of(transform.rotation * Vec3::Z);
            let at = map_of(transform.translation);
            transform.translation = place.stand(place.ground.slide(at, ahead * pace * dt, 0.25));
            look.dissolve += dt / 3.2;
        } else {
            look.dissolve += dt / 0.9;
        }
        if look.dissolve >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Where a way leads far over open ground, up the picture rather than behind the words, and not among people.
fn way_out(place: &Place, from: Vec2, people: &[Vec2]) -> Vec2 {
    const WIDE: f32 = 0.8;
    const FAR: usize = 18;
    const STEP: f32 = 0.5;
    let up = map_of(place.frame.view).normalize_or(Vec2::Y);
    let worth = |way: &Vec2| {
        let steps = (1..=FAR).map(|i| from + *way * i as f32 * STEP);
        let clear = steps.take_while(|p| place.ground.fits(*p, WIDE)).count();
        let ahead = people.iter().map(|p| (*p - from).normalize_or_zero());
        let among = ahead.map(|to| to.dot(*way)).fold(0.0, f32::max);
        clear as f32 * STEP + way.dot(up) * 2.0 - among * 3.0
    };
    let ways = (0..16).map(|i| Vec2::from_angle(i as f32 * FRAC_PI_2 / 4.0));
    ways.max_by(|a, b| worth(a).total_cmp(&worth(b)))
        .unwrap_or(up)
}

/// It steps over the rim of its prison, stops, dares one step more and looks back. When the telling has got that
/// far, it goes.
pub(super) fn go_free(
    time: Res<Time>,
    mut commands: Commands,
    footing: Footing,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    mut free: Query<(Entity, &mut SetFree, &mut Transform, &mut Motion)>,
) {
    const PACE: f32 = 1.2;
    /// Metres a second at which its walking feet stay planted.
    const WALKS: f32 = 1.5;
    let (Some(scene), Some(place)) = (scene, footing.place()) else {
        return;
    };
    let dt = time.delta_secs();
    let goes = !dialogue.active || dialogue.idx >= 2;
    for (entity, mut it, mut transform, mut motion) in &mut free {
        let last = SetFree::RIM + SetFree::ONE_MORE;
        let walks = goes || it.gone < SetFree::RIM || it.paused > 1.1 && it.gone < last;
        let at = map_of(transform.translation);
        let (look, rate) = match scene.at {
            Some(hero) if !walks && it.gone > SetFree::RIM => ((hero - at).to_angle(), 1.6),
            _ => (it.way.to_angle(), 3.0),
        };
        let now = transform.rotation;
        transform.rotation = now.slerp(people::turned(look), 1.0 - (-rate * dt).exp());
        (motion.idle, motion.pace) = if walks {
            ("walk", PACE / WALKS)
        } else {
            ("idle", 1.0)
        };
        if goes {
            let mut body = commands.entity(entity);
            body.remove::<SetFree>().insert(Leaving { pace: PACE });
        } else if walks {
            // it turns before it walks
            let ahead = map_of(transform.rotation * Vec3::Z).dot(it.way).max(0.0);
            let to = place.ground.slide(at, it.way * PACE * ahead * dt, 0.5);
            it.gone += PACE * ahead * dt;
            transform.translation = place.stand(to);
        } else if it.gone < last {
            it.paused += dt;
        }
    }
}

/// The stage's story has been answered: what comes of it is being told, or has been.
fn story_told(scene: &RunSceneState, dialogue: &RunDialogue) -> bool {
    let mut stories = scene.markers.iter().filter(|m| m.kind == NodeKind::Story);
    stories.any(|m| m.cleared) && (dialogue.resolved || !dialogue.active)
}

/// Lit parts of the mechanism glow, and the right ones once it is solved. Where one has to be put out, the others do.
pub(super) fn light_parts(
    time: Res<Time>,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    mut lights: Query<(Option<&PartLight>, &mut Glow), Or<(With<PartLight>, With<Kindled>)>>,
) {
    let Some(scene) = scene else { return };
    let told = story_told(&scene, &dialogue);
    let solved = scene
        .markers
        .iter()
        .any(|m| m.kind == NodeKind::Puzzle && m.cleared);
    let riddle = puzzle::riddle(scene.map);
    for (part, mut glow) in &mut lights {
        let lit = part.map_or(told, |PartLight(part)| {
            let right = scene.touched.contains(part) || solved && riddle.answer.contains(part);
            right != riddle.quench
        });
        let goal = match part {
            None if lit => 1.5 + (time.elapsed_secs() * 2.1).sin() * 0.15,
            Some(_) if lit => 4.2 + (time.elapsed_secs() * 2.1).sin() * 0.4,
            None => 0.2,
            Some(_) => 0.0,
        };
        glow.strength += (goal - glow.strength) * (1.0 - (-5.0 * time.delta_secs()).exp());
    }
}
