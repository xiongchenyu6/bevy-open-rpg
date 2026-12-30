//! Puts a stage on screen: its location, the hero and companions, locals, enemies and finds.

use std::{
    collections::{HashMap, VecDeque},
    f32::consts::FRAC_PI_2,
};

use bevy::{camera::RenderTarget, prelude::*};

use super::super::{
    battle,
    journey::Companion,
    state::AppState,
    world::{
        Gaze, Held, Motion, Person, PersonLook, Place, PlaceCamera, map_of,
        painting::{self, Glow, Quench, Scenery, SceneryPart},
        people,
        place::{Lamp, world},
        view,
    },
};
use super::{
    RunState, content,
    event::RunDialogue,
    graph::NodeKind,
    puzzle::{self, Light},
    scene::{Footing, Happening, RunSceneState, SceneMarker, turn},
    stages::{FOX, goes_away, stage_at},
    staging::{Camp, SEATED, Spot},
    standing::{self, Role, Stand},
};

/// The clips somebody walks and runs with, and the metres a second at which their feet stay planted.
pub(super) struct Gait {
    walk: (&'static str, f32),
    run: (&'static str, f32),
}

pub(super) const HERO: Gait = Gait {
    walk: ("walk", 0.90),
    run: ("jog", 4.71),
};
pub(super) const ROBED: Gait = Gait {
    walk: ("walk_light", 0.99),
    run: ("run_light", 3.25),
};
const FOE: Gait = Gait {
    walk: ("walk", 0.92),
    run: ("run", 4.4),
};

impl Gait {
    /// Clip for a speed, and how fast to play it.
    pub fn at(&self, speed: f32) -> (&'static str, f32) {
        if speed < 0.12 {
            return ("idle", 1.0);
        }
        let (clip, planted) = if speed < 2.2 { self.walk } else { self.run };
        (clip, (speed / planted).max(0.6))
    }
}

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
    /// How far the hero has sat down.
    down: Down,
    /// Whoever the story brings to light is here.
    complete: bool,
}

/// How far somebody has sat down at a fire, 0..1, and where.
#[derive(Clone, Copy, Default)]
struct Down {
    spot: Option<Spot>,
    far: f32,
}

impl Down {
    /// Sits down at `spot` or gets up again, half a second each. Returns where the body of who stands at `at` is.
    fn settle(&mut self, place: &Place, at: Vec2, spot: Option<Spot>, dt: f32) -> Vec3 {
        let step = dt * 2.0;
        self.far += (f32::from(spot.is_some()) - self.far).clamp(-step, step);
        self.spot = spot.or(self.spot);
        self.spot
            .map_or(place.stand(at), |spot| spot.body(place, at, self.far))
    }
}

struct Fellow {
    who: Companion,
    entity: Entity,
    at: Vec2,
    facing: f32,
    pace: f32,
    down: Down,
}

/// Belongs to the stage on screen and leaves with it.
#[derive(Component)]
pub struct OnStage;

/// Stays there, and everybody walks around them.
#[derive(Component)]
pub(super) struct Settled {
    at: Vec2,
    room: f32,
}

/// Somebody awake who stays there and looks up when the hero comes near.
#[derive(Component)]
pub(super) struct Onlooker {
    home: Vec2,
    facing: f32,
    doing: &'static str,
    /// How far they have stepped aside.
    aside: Vec2,
}

impl Onlooker {
    /// Has nothing else to do with their body, and turns round.
    fn turns(&self) -> bool {
        self.doing.starts_with("idle") || self.is_engaged()
    }

    /// Metres from which they see the hero. Who binds a wound looks at that, and so does the wounded.
    fn sees(&self) -> f32 {
        match self.doing {
            "bind" | "wounded" => 0.0,
            "talk" => 2.2,
            _ => 4.5,
        }
    }

    /// Has somebody else to talk to and turns round only when spoken to.
    fn is_engaged(&self) -> bool {
        self.doing == "talk"
    }

    fn is_on_foot(&self) -> bool {
        self.turns() || matches!(self.doing, "clap" | "sing")
    }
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

/// Has been called over to whoever lies where the story is told.
#[derive(Component)]
pub(super) struct Called;

/// Comes out of the dark.
#[derive(Component)]
pub(super) struct Arriving;

/// Fades out and is gone, or walks off first.
#[derive(Component, Default)]
pub(in crate::game) struct Leaving {
    /// Metres a second, for one who walks.
    course: Vec2,
    /// How often it stops on its way and looks back at the hero.
    looks: u8,
    secs: f32,
}

impl Leaving {
    /// Seconds from one look back to the next, and how many of them it stands.
    const ROUND: f32 = 2.3;
    const STANDS: f32 = 0.9;

    fn looks_back(&self) -> bool {
        self.secs < Self::ROUND * f32::from(self.looks)
            && self.secs % Self::ROUND > Self::ROUND - Self::STANDS
    }

    fn fades(&self) -> bool {
        self.secs >= Self::ROUND * f32::from(self.looks)
    }
}

/// Lies asleep until the stage's story is told.
#[derive(Component)]
pub(super) struct Sleeper;

/// Light of a mechanism's part.
#[derive(Component)]
pub(super) struct PartLight(usize);

/// The same where the light is in the painting and can go out.
#[derive(Component)]
pub(super) struct PaintedLight {
    part: usize,
    /// Seconds until it burns again.
    back: f32,
}

/// The light that rises when the story has been told.
#[derive(Component)]
pub(super) struct Kindled;

/// A spark that drowns in the water before the hero, until this marker has been told.
#[derive(Component)]
pub(super) struct Drowning(usize);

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

/// Puts somebody where they belong, and what goes with it.
fn settle(commands: &mut Commands, assets: &AssetServer, place: &Place, stand: &Stand) -> Entity {
    let feet = place.stand(stand.at);
    let entity = people::spawn(commands, assets, stand.who, feet, stand.facing);
    let mut body = commands.entity(entity);
    body.insert(OnStage);
    if let Some(doing) = stand.doing {
        body.insert(Motion::new(doing));
    }
    if let Some(doing) = stand.doing.filter(|_| stand.is_awake()) {
        body.insert(Onlooker {
            home: stand.at,
            facing: stand.facing,
            doing,
            aside: Vec2::ZERO,
        });
        if stand.who.moves == "human" {
            body.insert(Gaze::default());
        }
    }
    if let Some(room) = stand.room() {
        body.insert(Settled { at: stand.at, room });
    }
    entity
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
    let person = |commands: &mut Commands, stand: &Stand| settle(commands, &assets, place, stand);
    let hero = person(&mut commands, &Stand::of("hero", at, scene.facing));
    let trail = way_here(place, at, scene.facing);
    let party = standing::party(&run, place, at, scene.facing)
        .into_iter()
        .map(|(who, stand)| Fellow {
            who,
            entity: person(&mut commands, &stand),
            at: stand.at,
            facing: stand.facing,
            pace: 0.0,
            down: Down::default(),
        })
        .collect();
    let mut actors = HashMap::new();
    let others = standing::others(&run, &scene, place);
    scene.bystanders = standing::bystanders(&others, &scene);
    scene.low = standing::low(&others);
    for stand in others {
        let entity = person(&mut commands, &stand);
        let mut body = commands.entity(entity);
        match stand.role {
            Role::Marker(i) => {
                actors.insert(i, entity);
            }
            Role::Folk if stand.doing == Some("sleep") => {
                body.insert(Sleeper);
            }
            Role::ComesFree => {
                let people: Vec<Vec2> = trail.iter().copied().take(12).collect();
                body.insert(SetFree::new(place, stand.at, &people));
            }
            Role::Fades => {
                body.insert(Leaving::default());
            }
            _ => {}
        }
    }
    let drowns = |m: &SceneMarker| m.kind == NodeKind::Event && m.content == content::EV_SPARK;
    if let Some(i) = scene.markers.iter().position(drowns) {
        let marker = &scene.markers[i];
        // over the water, which has no ground of its own
        let water = marker.at + Vec2::from_angle(marker.facing + 0.08) * 3.3;
        let high = place.ground.height(marker.at) - 0.2;
        commands.spawn((
            OnStage,
            Drowning(i),
            Glow {
                colour: LinearRgba::rgb(1.5, 1.05, 0.30),
                strength: 0.0,
                reach: 1.15,
            },
            Transform::from_translation(world(water, high)),
        ));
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
        let riddle = puzzle::riddle(scene.map);
        for (part, spot) in scene.parts.iter().enumerate() {
            // it stands before whoever stands on the spot
            let facing = puzzle::PARTS.get(part).and_then(|p| place.anchors.get(*p));
            let ahead = facing.map_or(Vec2::ZERO, |a| Vec2::from_angle(a.facing) * 1.2);
            let near = place.stand(*spot + ahead);
            let shines = riddle.light == Light::Answering;
            if riddle.light != Light::Kindled {
                let far = |lamp: &&Lamp| lamp.position.distance_squared(near);
                let lamp = place.lamps.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
                // what shines by itself has none
                let lamp = lamp.filter(|lamp| !shines || lamp.position.distance(near) < 2.5);
                commands.spawn((
                    OnStage,
                    PaintedLight { part, back: 0.0 },
                    Quench {
                        // the right one has a picture of what it leaves behind, and only its lamp goes out
                        reach: if !shines && riddle.answer.contains(&part) {
                            0.05
                        } else {
                            3.0
                        },
                        amount: 0.0,
                    },
                    Transform::from_translation(lamp.map_or(near, |lamp| lamp.position)),
                ));
            }
            if shines || riddle.light == Light::Kindled {
                commands.spawn((
                    OnStage,
                    PartLight(part),
                    Glow {
                        colour: stage.mood.lamp,
                        strength: 0.0,
                        reach: 4.5,
                    },
                    Transform::from_translation(near + Vec3::Y * 1.6),
                ));
            }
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
        down: Down::default(),
        complete: scene.markers.iter().any(told),
    });
}

/// A story that has been answered.
fn told(marker: &SceneMarker) -> bool {
    marker.kind == NodeKind::Story && marker.cleared
}

/// Whoever was hidden comes to light with the answer to the story.
#[allow(clippy::too_many_arguments)]
pub(super) fn turn_up(
    mut commands: Commands,
    assets: Res<AssetServer>,
    footing: Footing,
    run: Option<Res<RunState>>,
    scene: Option<ResMut<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    cast: Option<ResMut<Cast>>,
) {
    let (Some(run), Some(mut scene), Some(place), Some(mut cast)) =
        (run, scene, footing.place(), cast)
    else {
        return;
    };
    if cast.complete || !story_told(&scene, &dialogue) {
        return;
    }
    cast.complete = true;
    let others = standing::others(&run, &scene, place);
    for stand in others.iter().filter(|stand| stand.role == Role::Found) {
        let entity = settle(&mut commands, &assets, place, stand);
        let unseen = PersonLook {
            dissolve: 1.0,
            ..default()
        };
        commands.entity(entity).insert((unseen, Arriving));
    }
    scene.bystanders = standing::bystanders(&others, &scene);
    scene.low = standing::low(&others);
}

/// They step out of the dark as soon as they can be drawn.
pub(super) fn come_to_light(
    time: Res<Time>,
    mut commands: Commands,
    mut people: Query<(Entity, &mut PersonLook), (With<Arriving>, With<people::Bones>)>,
) {
    for (entity, mut look) in &mut people {
        look.dissolve = (look.dissolve - time.delta_secs() / 0.9).max(0.0);
        if look.dissolve == 0.0 {
            commands.entity(entity).remove::<Arriving>();
        }
    }
}

/// Whoever the words call over walks there, sees to the one who lies there, and goes back to their place when the talk
/// is over.
#[allow(clippy::type_complexity)]
pub(super) fn come_over(
    time: Res<Time>,
    mut commands: Commands,
    footing: Footing,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    mut people: Query<
        (
            Entity,
            &Person,
            &Onlooker,
            Option<&mut Gaze>,
            &mut Transform,
            &mut Motion,
            Has<Called>,
        ),
        Without<Leaving>,
    >,
) {
    const PACE: f32 = 1.7;
    let (Some(scene), Some(place)) = (scene, footing.place()) else {
        return;
    };
    let page = dialogue.page().filter(|_| dialogue.active);
    let called = page.and_then(|page| page.comes.as_deref());
    let there = scene.partner().filter(|_| dialogue.active);
    let dt = time.delta_secs();
    for (entity, who, stand, gaze, mut transform, mut motion, is_called) in &mut people {
        if !is_called {
            if called == Some(who.model) {
                commands.entity(entity).insert(Called);
            }
            continue;
        }
        if let Some(mut gaze) = gaze {
            gaze.at = None;
        }
        let (to, facing, does) = match there {
            // on the side on which one sees what they do
            Some(at) => (at, map_of(-place.frame.right).to_angle(), "bind"),
            None => (stand.home, stand.facing, stand.doing),
        };
        let at = map_of(transform.translation);
        let look = if at.distance(to) < 0.05 {
            (motion.idle, motion.pace) = (does, 1.0);
            if there.is_none() {
                commands.entity(entity).remove::<Called>();
            }
            facing
        } else {
            // the last step leads in between whoever sits and lies there
            let far = at.distance(to) > 1.2;
            let route = far.then(|| scene.ground(place).path(at, to, 0.24));
            let next = route.flatten().and_then(|route| route.first().copied());
            let next = next.filter(|next| next.distance(at) > 0.05).unwrap_or(to);
            (motion.idle, motion.pace) = ROBED.at(PACE);
            transform.translation = place.stand(at + (next - at).clamp_length_max(PACE * dt));
            (next - at).to_angle()
        };
        let now = transform.rotation;
        transform.rotation = now.slerp(people::turned(look), 1.0 - (-7.0 * dt).exp());
    }
}

/// Everybody walks around those who stay where they are.
pub(super) fn make_room(
    footing: Footing,
    scene: Option<ResMut<RunSceneState>>,
    settled: Query<&Settled, (Without<Leaving>, Without<Called>)>,
) {
    let (Some(mut scene), Some(place)) = (scene, footing.place()) else {
        return;
    };
    let mut crowd: Vec<(Vec2, f32)> = settled.iter().map(|who| (who.at, who.room)).collect();
    crowd.sort_by(|(a, _), (b, _)| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    if scene.crowd != crowd {
        scene.make_room(place, crowd);
    }
}

/// Whoever stands around looks at the hero when he comes near or speaks to them, and takes half a step back when he
/// brushes past.
pub(super) fn look_up(
    time: Res<Time>,
    footing: Footing,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    mut people: Query<
        (
            &mut Onlooker,
            Option<&mut Gaze>,
            &mut Transform,
            &mut Motion,
        ),
        (Without<Leaving>, Without<Called>),
    >,
) {
    const STEP: (&str, f32) = ROBED.walk;
    let (Some(scene), Some(place)) = (scene, footing.place()) else {
        return;
    };
    let Some(hero) = scene.at else { return };
    let asked = scene.partner().filter(|_| dialogue.active);
    let dt = time.delta_secs();
    for (mut who, gaze, mut transform, mut motion) in &mut people {
        let to_hero = hero - who.home;
        let far = to_hero.length();
        let spoken_to = asked.is_some_and(|at| at.distance(who.home) < 0.2);
        if let Some(mut gaze) = gaze {
            gaze.at = (far < who.sees()).then(|| place.stand(hero) + Vec3::Y * 1.5);
        }
        if who.turns() {
            let look = if spoken_to || far < 3.0 && !who.is_engaged() {
                to_hero.to_angle()
            } else {
                who.facing
            };
            let now = transform.rotation;
            transform.rotation = now.slerp(people::turned(look), 1.0 - (-4.0 * dt).exp());
        }
        if !who.is_on_foot() {
            continue;
        }
        let close = 1.0 - ((far - 0.75) / 0.4).clamp(0.0, 1.0);
        let left = -to_hero.normalize_or_zero() * 0.3 * close - who.aside;
        who.aside += left.clamp_length_max(0.6 * dt);
        if left.length() > 0.04 {
            (motion.idle, motion.pace) = (STEP.0, 0.6 / STEP.1);
            transform.translation = place.stand(place.ground.slide(who.home, who.aside, 0.2));
        } else if motion.idle == STEP.0 {
            (motion.idle, motion.pace) = (who.doing, 1.0);
        }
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
    let camp = Camp::of(&run, &scene, &dialogue, place);
    if let Ok((_, mut transform, mut motion, holds)) = bodies.get_mut(cast.hero) {
        let spot = camp.as_ref().map(|camp| camp.spots[0]);
        let there = |spot: &Spot| scene.route.is_empty() && spot.beside.distance(at) < 0.4;
        let spot = spot.filter(|spot| scene.velocity == Vec2::ZERO && there(spot));
        (motion.idle, motion.pace) = match (&camp, &spot) {
            (Some(camp), Some(spot)) => (camp.does(None, spot), 1.0),
            _ => HERO.at(scene.velocity.length()),
        };
        let seat = spot.filter(|_| SEATED.contains(&motion.idle));
        transform.translation = cast.down.settle(place, at, seat, dt);
        transform.rotation = people::turned(scene.facing);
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
        commands
            .entity(entity)
            .insert(OnStage)
            .remove::<(Onlooker, Gaze, Settled)>();
        cast.party.push(Fellow {
            who: *who,
            entity,
            at,
            facing: scene.facing,
            pace: 0.0,
            down: Down::default(),
        });
    }
    for i in 0..cast.party.len() {
        let behind = in_line(i).min(cast.trail.len() - 1);
        let mut goal = cast.trail[behind];
        // one more to the left, the next more to the right
        let ahead = (cast.trail[behind.saturating_sub(2)] - goal).normalize_or_zero();
        let side = goal + ahead.perp() * [0.26, -0.30, 0.12][i % 3];
        let spot = camp.as_ref().and_then(|camp| camp.spots.get(i + 1));
        if let Some(spot) = spot {
            goal = spot.beside;
        } else if scene.ground(place).fits(side, 0.3) {
            goal = side;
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
            (0.55, 0.9 + 0.25 * i as f32)
        };
        if resting && way.length() < near || fellow.pace < 0.1 && way.length() < still {
            way = Vec2::ZERO;
        }
        let wanted = if way == Vec2::ZERO {
            0.0
        } else {
            (way.length() * 3.2).clamp(0.7, 5.2)
        };
        // around the fire to the seat, not through it
        if camp.is_some() && wanted > 0.0 {
            let route = scene.ground(place).path(fellow.at, goal, 0.24);
            way = route.map_or(way, |route| route[0] - fellow.at);
        }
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
        fellow.at = scene.ground(place).slide(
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
            let spot = spot.filter(|_| fellow.pace == 0.0);
            (motion.idle, motion.pace) = match (&camp, spot) {
                (Some(camp), Some(spot)) => (camp.does(Some(fellow.who), spot), 1.0),
                _ => ROBED.at(fellow.pace.min(before.distance(fellow.at) / dt + 0.2)),
            };
            let seat = spot.copied().filter(|_| SEATED.contains(&motion.idle));
            transform.translation = fellow.down.settle(place, fellow.at, seat, dt);
            transform.rotation = people::turned(fellow.facing);
            let armed = camp
                .as_ref()
                .is_some_and(|camp| camp.armed(Some(fellow.who)));
            let model = companion_model(fellow.who);
            arm(commands.entity(fellow.entity), model, holds, armed);
        }
    }
}

/// Enemies move, sleepers wake, and who has no more business here sets off.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn animate_others(
    mut commands: Commands,
    footing: Footing,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    cast: Option<ResMut<Cast>>,
    mut happenings: MessageReader<Happening>,
    mut bodies: Query<(&mut Transform, &mut Motion, &Person), Without<Sleeper>>,
    mut sleepers: Query<&mut Motion, With<Sleeper>>,
) {
    let (Some(run), Some(scene), Some(place), Some(mut cast)) = (run, scene, footing.place(), cast)
    else {
        return;
    };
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
        let Ok((mut transform, mut motion, who)) = bodies.get_mut(*entity) else {
            continue;
        };
        if marker.is_foe() {
            transform.translation = place.stand(marker.at);
            transform.rotation = people::turned(marker.facing);
            (motion.idle, motion.pace) = FOE.at(marker.watch.pace);
            if marker.watch.pace < 0.12 && marker.watch.alert > 0.0 {
                motion.idle = "ready";
            }
            if marker.cleared {
                gone.push((*index, *entity, Leaving::default()));
            }
        } else if marker.kind == NodeKind::Chest {
            motion.idle = if marker.cleared { "opened" } else { "idle" };
        } else if marker.cleared && !dialogue.active && goes_away(&run, marker) {
            let mut leaving = Leaving::default();
            if who.model == FOX {
                let party = cast.party.iter().map(|fellow| fellow.at);
                let people: Vec<Vec2> = scene.at.into_iter().chain(party).collect();
                let way = way_out(place, map_of(transform.translation), &people);
                (leaving.course, leaving.looks) = (way * FOX_PACE, 3);
            }
            gone.push((*index, *entity, leaving));
        }
    }
    for (index, entity, leaving) in gone {
        cast.actors.remove(&index);
        commands.entity(entity).insert(leaving);
    }
}

/// Whoever leaves walks off or fades, whatever goes on meanwhile.
pub(super) fn see_off(
    time: Res<Time>,
    mut commands: Commands,
    footing: Footing,
    scene: Option<Res<RunSceneState>>,
    mut leaving: Query<(
        Entity,
        &mut Leaving,
        &mut PersonLook,
        &mut Transform,
        &mut Motion,
    )>,
) {
    let Some(place) = footing.place() else { return };
    let hero = scene.and_then(|scene| scene.at);
    let dt = time.delta_secs();
    for (entity, mut it, mut look, mut transform, mut motion) in &mut leaving {
        it.secs += dt;
        let walks = it.course != Vec2::ZERO;
        if walks {
            let at = map_of(transform.translation);
            let back = hero.filter(|_| it.looks_back()).map(|hero| hero - at);
            let now = transform.rotation;
            let to = people::turned(back.unwrap_or(it.course).to_angle());
            transform.rotation = now.slerp(to, 1.0 - (-5.0 * dt).exp());
            motion.idle = if back.is_some() { "idle" } else { "walk" };
            if back.is_none() {
                // it turns before it walks
                let ahead = map_of(transform.rotation * Vec3::Z);
                let step = it.course * ahead.dot(it.course.normalize()).max(0.0) * dt;
                transform.translation = place.stand(place.ground.slide(at, step, 0.25));
            }
        }
        if it.fades() {
            look.dissolve += dt / if walks { 3.2 } else { 0.9 };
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
        clear as f32 * STEP + way.dot(up) * 1.5 - among * 3.0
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
            body.remove::<SetFree>().insert(Leaving {
                course: it.way * PACE,
                ..default()
            });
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
    scene.markers.iter().any(told) && (dialogue.resolved || !dialogue.active)
}

/// The right one of the painted lights goes out for good, and a wrong one, where it can, for a moment. Those that
/// answer to a touch are never put out, and go dark together.
pub(super) fn put_out(
    time: Res<Time>,
    scene: Option<Res<RunSceneState>>,
    mut happenings: MessageReader<Happening>,
    mut scenery: ResMut<Scenery>,
    mut lights: Query<(&mut PaintedLight, &mut Quench)>,
) {
    let Some(scene) = scene else { return };
    let riddle = puzzle::riddle(scene.map);
    let broke = happenings.read().filter_map(|happening| match happening {
        Happening::Broke(part) => Some(*part),
        _ => None,
    });
    let broke = broke.last();
    let wrong = |part| match riddle.light {
        Light::Relit => broke == Some(part),
        Light::Answering => broke.is_some_and(|b| b == part || riddle.answer.len() > 1),
        Light::Kindled | Light::PutOut => false,
    };
    let ends = |part: &usize| riddle.light != Light::Answering && riddle.answer.contains(part);
    let solved = scene
        .markers
        .iter()
        .any(|m| m.kind == NodeKind::Puzzle && m.cleared);
    for (mut light, mut quench) in &mut lights {
        light.back -= time.delta_secs();
        if wrong(light.part) {
            light.back = 0.9;
        }
        let out = light.back > 0.0 || solved && ends(&light.part);
        let goal = f32::from(u8::from(out));
        quench.amount += (goal - quench.amount) * (1.0 - (-7.0 * time.delta_secs()).exp());
        if solved && out {
            scenery.later += (1.0 - scenery.later) * (1.0 - (-3.0 * time.delta_secs()).exp());
        }
    }
}

/// The spark flutters, sinks and flutters again.
pub(super) fn drown(
    time: Res<Time>,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    mut sparks: Query<(&Drowning, &mut Glow)>,
) {
    let Some(scene) = scene else { return };
    let t = time.elapsed_secs();
    for (Drowning(marker), mut glow) in &mut sparks {
        let told = scene.markers.get(*marker).is_none_or(|m| m.cleared);
        let asked = dialogue.active && !dialogue.resolved;
        let goal = if told && !asked {
            0.0
        } else {
            let wings = 0.75 + 0.25 * (t * 19.0).sin();
            2.5 + 9.0 * (t * 1.4).sin().max(0.0).powi(2) * wings
        };
        glow.strength += (goal - glow.strength) * (1.0 - (-9.0 * time.delta_secs()).exp());
    }
}

/// Lit parts of the mechanism glow, and the right ones once it is solved.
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
            scene.touched.contains(part) || solved && riddle.answer.contains(part)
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::{time::TimeUpdateStrategy, world_serialization::WorldAsset};

    use super::{
        super::{
            MapKind,
            page::Page,
            scene::{Target, stage_markers},
            stages::STAGES,
        },
        *,
    };
    use crate::game::core::Rng;

    /// How dark each of the painted lights is some time after this has happened.
    fn darkness(map: MapKind, happening: Happening, seconds: f32) -> Vec<f32> {
        let mut scene = RunSceneState::new(map, vec![SceneMarker::new(NodeKind::Puzzle, "", 1)]);
        scene.markers[0].cleared = happening == Happening::Solved;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .insert_resource(scene)
            .insert_resource(Scenery::bare("", stage_at(0, 0).mood, Handle::default()))
            .add_message::<Happening>()
            .add_systems(Update, put_out);
        let mut world = app.world_mut();
        let lights = [0, 1, 2].map(|part| {
            let quench = Quench {
                reach: 3.0,
                amount: 0.0,
            };
            world.spawn((PaintedLight { part, back: 0.0 }, quench)).id()
        });
        world.write_message(happening);
        for _ in 0..(seconds / 0.02) as u32 {
            app.update();
        }
        world = app.world_mut();
        let dark = lights.map(|light| world.get::<Quench>(light).expect("a light").amount);
        dark.into()
    }

    #[test]
    fn the_fox_looks_back_three_times_before_it_is_gone() {
        let mut places = Assets::<Place>::default();
        let place = places.add(Place::sketch(&[("spawn", Vec2::new(4.0, 4.0))], |_| false));
        let mut scene = RunSceneState::new(MapKind::MoonEchoCorridor, Vec::new());
        scene.at = Some(Vec2::new(4.0, 4.0));
        let from = Vec2::new(5.5, 4.0);
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .insert_resource(places)
            .insert_resource(scene)
            .insert_resource(Scenery::bare("sketch", stage_at(0, 0).mood, place))
            .add_systems(Update, see_off);
        let fox = Leaving {
            course: Vec2::X * FOX_PACE,
            looks: 3,
            secs: 0.0,
        };
        let at = Transform::from_translation(Vec3::ZERO).with_rotation(people::turned(0.0));
        let body = (fox, PersonLook::default(), Motion::new("trapped"), at);
        let fox = app.world_mut().spawn(body).id();
        let placed = |app: &App| {
            app.world()
                .resource::<Assets<Place>>()
                .iter()
                .next()
                .unwrap()
                .1
                .stand(from)
        };
        let start = placed(&app);
        app.world_mut()
            .get_mut::<Transform>(fox)
            .unwrap()
            .translation = start;
        let (mut looks, mut stood, mut gone) = (0, false, 0.0);
        for _ in 0..1000 {
            app.update();
            let Ok(it) = app.world().get_entity(fox) else {
                assert_eq!(looks, 3);
                assert!(gone > 3.0, "it fades after {gone} metres");
                return;
            };
            let stands = it.get::<Motion>().unwrap().idle == "idle";
            looks += u32::from(stands && !stood);
            stood = stands;
            let whole = it.get::<PersonLook>().unwrap().dissolve == 0.0;
            if whole {
                gone = map_of(it.get::<Transform>().unwrap().translation).distance(from);
            }
        }
        panic!("it never leaves");
    }

    #[test]
    fn the_right_light_stays_out_and_a_wrong_one_comes_back() {
        let right = darkness(MapKind::MansionMirrorGallery, Happening::Solved, 2.0);
        assert!(
            right[1] > 0.95 && right[0] + right[2] == 0.0,
            "mirrors {right:?}"
        );
        let wrong = |after| darkness(MapKind::DreamWaterway, Happening::Broke(0), after);
        assert!(wrong(0.8)[0] > 0.95, "it does not go out: {:?}", wrong(0.8));
        assert!(
            wrong(2.0)[0] < 0.05,
            "it does not come back: {:?}",
            wrong(2.0)
        );
        // a mirror that does not turn leaves its light as it is
        let still = darkness(MapKind::MansionMirrorGallery, Happening::Broke(0), 0.8);
        assert_eq!(still, [0.0; 3]);
    }

    /// A stage as the journey opens it, with everybody on it.
    fn staged(chapter: usize, index: usize) -> App {
        let stage = stage_at(chapter, index);
        let mut run = RunState::new(&mut Rng(7));
        (run.chapter, run.stage) = (chapter, index);
        let markers = stage_markers(&mut run, stage, &mut Rng(7));
        let mut scene = RunSceneState::new(run.journey_map(), markers);
        let place = Place::shipped(stage.place);
        scene.place(&place);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<WorldAsset>()
            .init_asset::<Place>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .init_resource::<RunDialogue>()
            .insert_resource(run)
            .insert_resource(scene)
            .add_systems(
                Update,
                (enter, turn_up, make_room, look_up, come_over).chain(),
            );
        let place = app.world_mut().resource_mut::<Assets<Place>>().add(place);
        app.insert_resource(Scenery::bare(stage.place, stage.mood, place));
        app.update();
        app
    }

    fn story(app: &App) -> usize {
        let scene = app.world().resource::<RunSceneState>();
        let mut markers = scene.markers.iter();
        let story = markers.position(|m| m.kind == NodeKind::Story);
        story.expect("a story")
    }

    #[test]
    fn whoever_is_called_over_sees_to_the_wounded_and_goes_back() {
        let mut app = staged(0, 0);
        let index = story(&app);
        let mut scene = app.world_mut().resource_mut::<RunSceneState>();
        let there = scene.markers[index].at;
        (scene.at, scene.used) = (
            Some(there + Vec2::new(1.2, 1.2)),
            Some(Target::Marker(index)),
        );
        let mut people = app.world_mut().query::<(&Person, &Onlooker)>();
        let mut folk = people.iter(app.world());
        let home = folk
            .find(|(who, _)| who.model == "aunt")
            .expect("her")
            .1
            .home;
        assert!(home.distance(there) > 3.0);
        let settles = |app: &mut App| {
            for _ in 0..400 {
                app.update();
            }
            let mut people = app
                .world_mut()
                .query_filtered::<(&Person, &Transform, &Motion), With<Onlooker>>();
            let mut folk = people.iter(app.world());
            let (_, at, motion) = folk.find(|(who, ..)| who.model == "aunt").expect("her");
            (map_of(at.translation), motion.idle)
        };
        let words = vec![Page::new(">aunt 婶婶一句话没问。")];
        let mut dialogue = app.world_mut().resource_mut::<RunDialogue>();
        dialogue.tell("", words, None);
        let (at, does) = settles(&mut app);
        assert!(at.distance(there) < 0.1 && does == "bind", "{at} {does}");
        app.world_mut().resource_mut::<RunDialogue>().active = false;
        let (at, does) = settles(&mut app);
        assert!(
            at.distance(home) < 0.1 && does == "idle_easy",
            "{at} {does}"
        );
    }

    #[test]
    fn whoever_the_story_brings_to_light_stays() {
        let standing = |app: &mut App| -> Vec<Vec2> {
            let mut people = app.world_mut().query::<&Settled>();
            people.iter(app.world()).map(|it| it.at).collect()
        };
        let mut found = 0;
        for (chapter, stages) in STAGES.iter().enumerate() {
            for (index, stage) in stages.iter().enumerate() {
                if stage.found.is_empty() {
                    continue;
                }
                let mut app = staged(chapter, index);
                let before = standing(&mut app).len();
                let index = story(&app);
                let mut scene = app.world_mut().resource_mut::<RunSceneState>();
                scene.markers[index].cleared = true;
                app.update();
                app.update();
                let there = standing(&mut app);
                assert_eq!(there.len(), before + stage.found.len());
                for (i, at) in there.iter().enumerate() {
                    let near = |other: &Vec2| other.distance(*at) < 0.9;
                    assert!(!there[..i].iter().any(near), "{} {at}", stage.place);
                }
                // a fight later
                let mut everybody = app.world_mut().query_filtered::<Entity, With<OnStage>>();
                let everybody: Vec<Entity> = everybody.iter(app.world()).collect();
                for entity in everybody {
                    app.world_mut().despawn(entity);
                }
                app.world_mut().remove_resource::<Cast>();
                app.update();
                app.update();
                assert_eq!(standing(&mut app).len(), there.len());
                found += stage.found.len();
            }
        }
        assert!(found > 0);
    }

    #[test]
    fn the_crystals_go_dark_together_and_shine_again() {
        let crystals = |what, after| darkness(MapKind::MoonEchoCorridor, what, after);
        let dark = crystals(Happening::Broke(2), 0.8);
        assert!(dark.iter().all(|dark| *dark > 0.95), "{dark:?}");
        let light = crystals(Happening::Broke(2), 2.0);
        assert!(light.iter().all(|dark| *dark < 0.05), "{light:?}");
        assert_eq!(crystals(Happening::Solved, 2.0), [0.0; 3]);
        // of the lanterns, which have no order, only the one that was touched
        let lanterns = darkness(MapKind::RiverReedBed, Happening::Broke(0), 0.8);
        assert!(
            lanterns[0] > 0.95 && lanterns[1] + lanterns[2] == 0.0,
            "{lanterns:?}"
        );
    }
}
