//! The fight on screen: the same people on the same ground as before it, seen from closer.
//!
//! The rules in [`super`] only change [`BattleState`]; this module acts it out. Where everyone stands and how
//! close the camera is comes from [`formation`]. The flat camera above is glued to the location so that
//! [`HERO_POS`] is always the middle of the hero; the sheet that effects are painted on hangs in the location
//! itself.

use bevy::{
    camera::{ClearColorConfig, ScalingMode},
    ecs::system::SystemParam,
    prelude::*,
};

use super::super::{
    journey::Companion,
    roguelike::{
        cast::{self, Cast, Unseen},
        scene::RunSceneState,
    },
    state::AppState,
    vfx::{
        self, Effect, Sheet, Strides,
        blows::{self, Assault, Edge, Site, Trail},
        canvas::{Canvas, on_ground, on_stage, seen},
    },
    world::{
        Motion, Person, PersonLook, Place, PlaceCamera,
        painting::{Glow, Scenery},
        people::{self, Bones, Held},
        view,
    },
};
use super::PendingEncounter;
use super::{
    BattleFeel, BattleState, EncounterKind, EnemyIntent, HERO_POS, Phase, PlayerAction, cues,
    feel::{self, FiredImpact, Target, Weight},
    formation::{self, Formation},
    ui::moments::Entrance,
};
use crate::game::{
    PlayerStats,
    roguelike::{RunState, skill::SkillId},
    sound::Sound,
    ui,
    world::map_of,
};

/// Flat-camera units per metre.
pub(super) const PX: f32 = 720.0 / view::HEIGHT * 1.85;
/// From the middle of the body, where effects aim, down to the feet.
const FEET: f32 = 104.0;

/// Everyone is in place.
#[derive(Resource)]
pub(super) struct Arena {
    /// Picture point that the flat camera's origin lies on.
    origin: Vec2,
    hero: Vec2,
    foe: Vec2,
    formation: Formation,
}

impl Arena {
    fn new(place: &Place, posts: &Posts, formation: Formation) -> Self {
        Self {
            origin: place.frame.plane(place.stand(posts.hero)) + Vec2::new(0.0, FEET / PX)
                - HERO_POS.truncate() / PX,
            hero: posts.hero,
            foe: posts.foe,
            formation,
        }
    }

    /// From where effects expect the foe to where it stands on this screen.
    fn moved(&self) -> Vec3 {
        on_ground(self.formation.foe) - (Site::foe_feet() - Site::hero_feet())
    }

    fn aim(&self, place: &Place, camera: &mut PlaceCamera) {
        let centre = picture_of(place, self.hero) + self.formation.centre() / PX;
        camera.target = place.frame.at_height(centre, 0.0);
        camera.zoom = self.formation.zoom();
    }

    /// From stage space (see [`vfx::canvas`]) into the location. The ground may be higher at one of the
    /// two; the sheet turns a little so that both stand at the depth they are painted at.
    fn sheet(&self, place: &Place) -> Transform {
        let f = place.frame;
        let near = |p: Vec2| -(place.stand(p) - f.centre).dot(f.view) * PX;
        let (hero, foe) = (
            seen(Site::hero_feet()),
            seen(Site::foe_feet() + self.moved()),
        );
        let slope = (near(self.foe) - near(self.hero) - (foe.z - hero.z)) / (foe.x - hero.x);
        let base = near(self.hero) - hero.z - slope * hero.x;
        let across = (f.right - f.view * slope).normalize();
        Transform {
            translation: f.centre + f.right * self.origin.x + f.up * self.origin.y
                - f.view * base / PX,
            rotation: Quat::from_mat3(&Mat3::from_cols(across, f.up, across.cross(f.up))),
            scale: Vec3::splat(1.0 / PX),
        }
    }
}

/// Where the two are on the screen right now, for what the interface writes next to them.
#[derive(SystemParam)]
pub(super) struct Sight<'w, 's> {
    arena: Option<Res<'w, Arena>>,
    scenery: Option<Res<'w, Scenery>>,
    places: Res<'w, Assets<Place>>,
    screen: Res<'w, ui::Canvas>,
    scale: Res<'w, UiScale>,
    cameras: Query<
        'w,
        's,
        (&'static Camera, &'static Transform, &'static Projection),
        With<PlaceCamera>,
    >,
    fighters: Query<'w, 's, (&'static Fighter, &'static Person)>,
}

impl Sight<'_, '_> {
    /// Their feet, and how many interface units a picture unit has.
    fn feet(&self, who: Target) -> Option<(Vec2, f32, &'static str)> {
        let place = self.places.get(&self.scenery.as_ref()?.place)?;
        let (camera, eye, projection) = self.cameras.single().ok()?;
        let lens = view::Lens::new(place.frame, camera, eye, projection, &self.scale)?;
        let role = match who {
            Target::Hero => Role::Hero,
            Target::Enemy => Role::Foe,
        };
        let (fighter, person) = self.fighters.iter().find(|(f, _)| f.role == role)?;
        let feet = lens.spot(place.stand(fighter.at));
        Some((feet, lens.metre / PX, person.model))
    }

    /// What someone takes of the screen, in interface units.
    pub fn figure(&self, who: Target) -> Option<Rect> {
        let (feet, scale, model) = self.feet(who)?;
        let body = formation::body_of(model, formation::Shape::of(&self.screen));
        Some(body.on_screen(feet, scale))
    }

    /// The middle of a piece of this size that goes with the foe's head without covering anybody.
    pub fn berth(&self, size: Vec2) -> Option<Vec2> {
        let (feet, scale, model) = self.feet(Target::Enemy)?;
        let arena = self.arena.as_ref()?;
        Some(feet + arena.formation.berth(model, size) * scale)
    }

    /// The free room between the two.
    pub fn between(&self) -> Option<Rect> {
        let (.., model) = self.feet(Target::Enemy)?;
        Some(self.arena.as_ref()?.formation.between(model))
    }

    /// The free room once the foe lies on the ground.
    pub fn after(&self) -> Option<Rect> {
        let (.., model) = self.feet(Target::Enemy)?;
        Some(self.arena.as_ref()?.formation.after(model))
    }
}

/// Where someone's feet are in the picture, in metres.
fn picture_of(place: &Place, at: Vec2) -> Vec2 {
    place.frame.plane(place.stand(at))
}

/// Keeps the sheet that effects are painted on where the two stand, and tells it when one leaves their place.
pub(super) fn hold_sheet(
    arena: Option<Res<Arena>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    fighters: Query<&Fighter>,
    mut strides: ResMut<Strides>,
    mut sheets: Query<&mut Transform, With<Sheet>>,
) {
    let (Some(arena), Some(place)) = (arena, scenery.and_then(|s| places.get(&s.place))) else {
        return;
    };
    for mut transform in &mut sheets {
        *transform = arena.sheet(place);
    }
    strides.moved = arena.moved();
    for fighter in &fighters {
        let gone = picture_of(place, fighter.at) - picture_of(place, fighter.home);
        let gone = on_ground(gone * PX);
        match fighter.role {
            Role::Hero => strides.hero = gone,
            Role::Foe => strides.foe = gone,
            Role::Ally(_) => {}
        }
    }
}

/// A blade in the axes of the hand's bone: from the guard to the tip, in metres along z.
fn blade_of(model: &str) -> Option<f32> {
    Some(match model {
        "hero" => 0.915,
        "yueheng" => 0.875,
        "shadow_swordsman" => 1.055,
        "nanyao" => 1.049,
        _ => return None,
    })
}

/// Seconds from the victory to the moment the beaten foe begins to vanish, before the fight closes.
pub(super) const PARTING: f32 = 0.45;
/// How much faster than recorded a body falls.
const FALLING: f32 = 1.5;

/// Seconds before and after the blow between which the blade leaves a stroke: before, it is drawn back.
const CUT: f32 = 0.09;
const FOLLOW_THROUGH: f32 = 0.16;

/// Paints what every swung blade leaves in the air, read from the hand that holds it.
pub(super) fn follow_blades(
    arena: Option<Res<Arena>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    feel: Res<BattleFeel>,
    mut canvas: ResMut<Canvas>,
    mut fighters: Query<(&Fighter, &Person, &Bones, &mut Trail)>,
    hands: Query<&GlobalTransform>,
) {
    use vfx::skills::{BLOOD, GOLD, MOON, STEEL, WOOD};
    let (Some(arena), Some(place)) = (arena, scenery.and_then(|s| places.get(&s.place))) else {
        return;
    };
    let to_sheet = arena.sheet(place).to_matrix().inverse();
    for (fighter, person, bones, mut trail) in &mut fighters {
        let Some(tip) = blade_of(person.model) else {
            continue;
        };
        let Some(hand) = bones.get("hand_r").and_then(|e| hands.get(e).ok()) else {
            continue;
        };
        let swinging = fighter.act.filter(|a| {
            let after = a.clock - a.contact;
            a.swung && a.reach.is_some() && (-CUT..FOLLOW_THROUGH).contains(&after)
        });
        let point = |along: f32| {
            let p = hand.transform_point(people::GRIP + Vec3::Z * along);
            on_stage(to_sheet.transform_point3(p))
        };
        trail.advance(
            feel.dt(),
            swinging.map(|_| Edge {
                hilt: point(0.12),
                tip: point(tip),
            }),
        );
        let heavy = fighter.act.is_some_and(|a| a.blow == fighter.moves.heavy);
        let paint = match (fighter.role, person.model) {
            (Role::Foe, _) => BLOOD,
            (_, "yueheng") => MOON,
            (_, "nanyao") => WOOD,
            _ if heavy => GOLD,
            _ => STEEL,
        };
        canvas.level(1.0);
        trail.paint(
            &mut canvas,
            if heavy { 0.86 } else { 0.66 },
            paint.shine(0.3),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Role {
    Hero,
    Foe,
    Ally(Companion),
}

#[derive(Component)]
pub(super) struct Fighter {
    role: Role,
    at: Vec2,
    home: Vec2,
    facing: f32,
    act: Option<Act>,
    moves: &'static Moves,
    /// Down for good.
    fallen: bool,
    /// Seconds since they were beaten.
    down: f32,
}

impl Fighter {
    /// Shows a blow that hurts. The one that kills throws the foe down; the hero may still be called back,
    /// and falls when the fight is lost. Whoever dies of a wound while striking finishes the blow first.
    fn suffer(&mut self, hit: &FiredImpact, guarded: bool, motion: &mut Motion) -> Option<Effect> {
        if hit.kill && self.role == Role::Foe && self.act.is_none() {
            return self.fall(self.way_down(hit.weight), motion);
        }
        if self.fallen || self.act.is_some_and(|a| !a.swung) {
            return None;
        }
        let clip = match hit.weight {
            _ if guarded => self.moves.guard,
            Weight::Light => return None,
            Weight::Heavy | Weight::Crit => self.moves.struck,
            Weight::Normal => self.moves.hurt,
        };
        motion.once(clip, 1.0);
        None
    }

    /// A heavy blow throws them off their feet, after any other they topple.
    fn way_down(&self, weight: Weight) -> Blow {
        if weight >= Weight::Heavy {
            self.moves.thrown
        } else {
            self.moves.topple
        }
    }

    /// Goes down and stays there; the dust rises when the body hits the ground.
    fn fall(&mut self, way: Blow, motion: &mut Motion) -> Option<Effect> {
        if self.fallen {
            return None;
        }
        self.fallen = true;
        motion.end_with(way.clip, FALLING);
        let lands = way.strike / FALLING;
        Some(blows::tumble(match self.role {
            Role::Foe => Site::foe(lands),
            _ => Site::hero(lands),
        }))
    }
}

/// Seconds until the body of somebody felled this moment hits the ground, and its girth, for the ear.
/// `None` while they stand.
pub(super) fn landing(
    fighters: &Query<(&Fighter, &Person)>,
    who: Target,
    weight: Weight,
) -> Option<(f32, f32)> {
    let role = match who {
        Target::Hero => Role::Hero,
        Target::Enemy => Role::Foe,
    };
    match fighters.iter().find(|(f, _)| f.role == role) {
        Some((f, person)) => f
            .fallen
            .then(|| (f.way_down(weight).strike / FALLING, person.girth)),
        None => Some((0.6, 0.5)),
    }
}

/// One blow or gesture on the battle's clock.
#[derive(Clone, Copy, Debug)]
struct Act {
    blow: Blow,
    /// Seconds from the start to the blow landing.
    contact: f32,
    end: f32,
    /// Where to strike from.
    reach: Option<Vec2>,
    clock: f32,
    swung: bool,
}

impl Act {
    /// How far they have come from their place to where they strike, 0..1.
    fn there(&self) -> f32 {
        if self.clock < self.contact {
            // the last step goes with the swing
            1.0 - (1.0 - (self.clock / (self.contact - 0.03)).clamp(0.0, 1.0)).powf(1.7)
        } else {
            let away = self.contact + 0.24;
            1.0 - ease((self.clock - away) / (self.end - 0.02 - away).max(0.1))
        }
    }
}

/// A clip and the second in it at which it strikes.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Blow {
    clip: &'static str,
    strike: f32,
}

const fn blow(clip: &'static str, strike: f32) -> Blow {
    Blow { clip, strike }
}

/// How someone fights.
#[derive(Debug)]
struct Moves {
    ready: &'static str,
    strike: [Blow; 3],
    heavy: Blow,
    /// Thrown from where they stand.
    cast: Blow,
    charge: &'static str,
    /// Waits like this while a heavy blow is announced.
    poised: &'static str,
    guard: &'static str,
    hurt: &'static str,
    /// Hurt by a heavy blow.
    struck: &'static str,
    /// Out of balance.
    reeling: &'static str,
    /// Off the feet by a heavy blow, or toppling over; the body strikes the ground.
    thrown: Blow,
    topple: Blow,
    /// Clip of the approach, and the metres a second it is made for.
    run: (&'static str, f32),
    /// Metres it keeps between its side and the hero when it strikes as a foe.
    reach: f32,
}

const SWORD: Moves = Moves {
    ready: "sword_ready",
    strike: [
        blow("slash_a", 0.21),
        blow("slash_b", 0.21),
        blow("slash_c", 0.62),
    ],
    heavy: blow("heavy_slash", 0.46),
    cast: blow("cast_in", 0.50),
    charge: "power_up",
    poised: "sword_ready",
    guard: "guard",
    hurt: "hit",
    struck: "hit_head",
    reeling: "dizzy",
    thrown: blow("fall_c", 0.60),
    topple: blow("fall_b", 1.06),
    run: ("run", 4.4),
    reach: 0.32,
};
/// Stands with the chest to whoever looks on: with the hero's stance one saw a hood from behind.
const SHADOW: Moves = Moves {
    ready: "sword_low",
    poised: "sword_low",
    ..SWORD
};
const STAFF: Moves = Moves {
    ready: "staff_ready",
    poised: "staff_ready",
    strike: [blow("swing", 0.50); 3],
    cast: blow("cast_in", 0.50),
    run: ("run_light", 3.12),
    ..SWORD
};
const SPIRIT: Moves = Moves {
    ready: "idle_easy",
    poised: "idle_easy",
    strike: [blow("cast_out", 0.22); 3],
    run: ("run_light", 3.12),
    ..STAFF
};
const BRUTE: Moves = Moves {
    ready: "ready",
    poised: "ready",
    strike: [blow("claw", 0.58), blow("slam", 0.67), blow("claw", 0.58)],
    heavy: blow("pound", 1.04),
    cast: blow("roar", 1.10),
    ..SWORD
};
const TALONS: Moves = Moves {
    strike: [
        blow("dual_cross", 0.50),
        blow("claw", 0.58),
        blow("dual_cross", 0.50),
    ],
    heavy: blow("spin_kick", 0.50),
    ..BRUTE
};
const WRAITH: Moves = Moves {
    ready: "float",
    poised: "float",
    strike: [
        blow("blast", 0.15),
        blow("throw", 0.35),
        blow("cast_out", 0.22),
    ],
    heavy: blow("slam", 0.67),
    cast: blow("cast_in", 0.50),
    ..SPIRIT
};
/// A creature with a skeleton and clips of its own: how fast its approach is made for, and the second in its
/// fall at which the body hits the ground.
const fn beast(pace: f32, lands: f32) -> Moves {
    Moves {
        ready: "ready",
        strike: [
            blow("strike", 0.40),
            blow("strike_b", 0.40),
            blow("strike", 0.40),
        ],
        heavy: blow("heavy", 0.70),
        cast: blow("cast", 0.80),
        charge: "charge",
        poised: "charge",
        guard: "guard",
        hurt: "hit",
        struck: "hit",
        reeling: "stagger",
        thrown: blow("fall", lands),
        topple: blow("fall", lands),
        run: ("run", pace),
        reach: 0.32,
    }
}
/// It hardly leaves its place: its neck comes out of the coil and reaches across.
const SERPENT: Moves = Moves {
    run: ("creep", 1.4),
    reach: 2.6,
    ..beast(4.4, 0.93)
};
const BAT: Moves = beast(5.0, 0.67);
const WISP: Moves = beast(4.0, 0.70);
const ROC: Moves = beast(5.0, 1.03);
const TURTLE: Moves = beast(1.8, 1.13);
const DRAGON: Moves = beast(3.0, 1.00);
const QILIN: Moves = beast(6.0, 1.10);

fn moves_of(person: &Person) -> &'static Moves {
    match person.model {
        "hero" | "yueheng" => &SWORD,
        "shadow_swordsman" => &SHADOW,
        "nanyao" => &STAFF,
        "linger" => &SPIRIT,
        "stone_guardian" | "mountain_fiend" | "miasma_root" | "dream_eclipse" => &BRUTE,
        "blood_mantis" => &TALONS,
        "water_serpent" => &SERPENT,
        "cave_bat" => &BAT,
        "fire_wisp" => &WISP,
        "thunder_roc" => &ROC,
        "moss_turtle" => &TURTLE,
        "river_demon" => &DRAGON,
        "thunder_qilin" => &QILIN,
        _ => &WRAITH,
    }
}

/// What somebody fights with.
pub fn weapon_of(model: &str) -> Option<Held> {
    Some(Held::new(match model {
        "hero" => "sword_hero",
        "yueheng" => "sword_moon",
        "shadow_swordsman" => "sword_blood",
        "nanyao" => "staff_witch",
        _ => return None,
    }))
}

/// The battle's two cameras: the location's below, the flat one for numbers and menus above.
pub(super) fn open(
    mut commands: Commands,
    assets: Res<AssetServer>,
    run: Res<RunState>,
    scenery: Option<Res<Scenery>>,
    unseen: Option<Res<Unseen>>,
    parts: Query<Entity, With<super::super::world::painting::SceneryPart>>,
    cameras: Query<Entity, With<PlaceCamera>>,
    mut flat: Query<(Entity, &mut Camera, Option<&bevy::camera::RenderTarget>), With<Camera2d>>,
) {
    cast::show_place(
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
    let below = cameras
        .iter()
        .next()
        .unwrap_or_else(|| commands.spawn((cast::OnStage, view::camera())).id());
    commands.entity(below).remove::<IsDefaultUiCamera>();
    for (entity, mut camera, target) in &mut flat {
        camera.is_active = true;
        camera.order = 1;
        camera.clear_color = ClearColorConfig::None;
        commands.entity(entity).insert(IsDefaultUiCamera);
        if let Some(target) = target {
            commands.entity(below).insert(target.clone());
        }
    }
}

/// What a won or lost fight leads to is shown over its place.
pub(super) fn close(
    mut commands: Commands,
    state: Res<State<AppState>>,
    mut flat: Query<(&mut Camera, &mut Transform, &mut Projection), With<Camera2d>>,
) {
    if matches!(state.get(), AppState::Reward | AppState::Ending) {
        return;
    }
    commands.remove_resource::<Arena>();
    for (mut camera, mut transform, mut projection) in &mut flat {
        camera.order = 0;
        camera.clear_color = ClearColorConfig::Default;
        *transform = Transform::default();
        if let Projection::Orthographic(p) = &mut *projection {
            p.scaling_mode = ScalingMode::Fixed {
                width: 1280.0,
                height: 720.0,
            };
        }
    }
}

/// Ground point at a flat offset from another one.
fn beside(place: &Place, from: Vec2, flat: Vec2) -> Vec2 {
    let plane = picture_of(place, from) + flat / PX;
    let mut spot = from;
    for _ in 0..8 {
        spot = map_of(place.frame.at_height(plane, place.ground.height(spot)));
    }
    spot
}

/// Where everyone stands in the location.
#[derive(Debug)]
struct Posts {
    hero: Vec2,
    foe: Vec2,
    allies: Vec<(Companion, Vec2)>,
}

/// Finds room for the fight near where the two met: open ground, nothing painted in front of anyone, and
/// everyone where the formation wants them on the screen.
fn find_room(
    place: &Place,
    near: Vec2,
    girth: f32,
    formation: &Formation,
    covered: impl Fn(Vec3) -> bool,
) -> Posts {
    let open = |p: Vec2, r: f32| place.ground.fits(p, r);
    let hidden = |spot: Vec2, half: f32| {
        let reach = (half * 10.0) as i32;
        let mut hidden = 0;
        for up in [0.3, 1.0, 1.6] {
            // a lamp post is a hand's breadth wide and must not slip through
            for side in -reach..=reach {
                let aside = place.frame.right * side as f32 * 0.1;
                hidden += u32::from(covered(place.stand(spot) + Vec3::Y * up + aside));
            }
        }
        hidden as f32
    };
    let room = view::room(place.frame.size, formation.half_view());
    let mut best = (f32::MAX, near, beside(place, near, formation.foe));
    for ring in 0..26 {
        for step in 0..(1 + ring * 5) {
            let angle = step as f32 / (1 + ring * 5) as f32 * std::f32::consts::TAU;
            let hero = near + Vec2::from_angle(angle) * ring as f32 * 0.4;
            let foe = beside(place, hero, formation.foe);
            let mut cost = ring as f32 * 0.4;
            if !open(hero, 0.3) || !open(foe, girth.min(0.7)) {
                continue;
            }
            // where the camera cannot follow, someone would stand behind the interface
            let centre = picture_of(place, hero) + formation.centre() / PX;
            cost += (centre.abs() - room).max(Vec2::ZERO).length() * 30.0;
            cost += (place.ground.height(hero) - place.ground.height(foe)).abs() * 4.0;
            if !place.ground.clear_line(hero, foe, 0.2) {
                cost += 6.0;
            }
            if cost >= best.0 {
                continue;
            }
            for (_, offset) in &formation.allies {
                let spot = beside(place, hero, *offset);
                cost += if open(spot, 0.25) { 0.0 } else { 2.0 } + hidden(spot, 0.4) * 0.2;
            }
            // the two, where they strike from, and what is between them
            for i in 0..=8 {
                let end = matches!(i, 0 | 2 | 6 | 8);
                let spot = hero.lerp(foe, i as f32 / 8.0);
                let half = if i == 8 { girth.max(0.4) } else { 0.4 };
                cost += hidden(spot, half) * if end { 0.5 } else { 0.06 };
                if !open(spot, 0.3) {
                    cost += 0.6;
                }
            }
            if cost < best.0 {
                best = (cost, hero, foe);
            }
        }
        if best.0 <= ring as f32 * 0.4 {
            break;
        }
    }
    let (_, hero, foe) = best;
    let beside_him = |(who, offset): &(Companion, Vec2)| {
        let spot = beside(place, hero, *offset);
        (*who, place.ground.nearest_open(spot, 0.25).unwrap_or(spot))
    };
    Posts {
        hero,
        foe,
        allies: formation.allies.iter().map(beside_him).collect(),
    }
}

/// Whether someone who stands here would be in front of someone there, or in their way.
fn crowds(place: &Place, here: Vec2, there: Vec2) -> bool {
    let apart = (picture_of(place, here) - picture_of(place, there)).abs();
    apart.x < 0.9 && apart.y < 1.4
}

/// Sends everyone to their places once the location is known.
#[allow(clippy::too_many_arguments)]
pub(super) fn line_up(
    mut commands: Commands,
    assets: Res<AssetServer>,
    arena: Option<Res<Arena>>,
    unseen: Option<Res<Unseen>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    images: Res<Assets<Image>>,
    screen: Res<ui::Canvas>,
    run: Res<RunState>,
    encounter: Option<Res<PendingEncounter>>,
    scene: Option<Res<RunSceneState>>,
    cast: Option<Res<Cast>>,
    bodies: Query<(Entity, &Transform, &Person)>,
    mut cameras: Query<&mut PlaceCamera>,
) {
    let (Some(scenery), None, None) = (scenery.filter(|s| s.ready), arena, unseen) else {
        return;
    };
    let Some(place) = places.get(&scenery.place) else {
        return;
    };
    let foe = match encounter.as_ref() {
        Some(e) => match e.kind {
            EncounterKind::Random => super::foe_person(e.foe),
            EncounterKind::Boss(boss) => super::boss_person(boss),
        },
        None => super::foe_person(0),
    };
    let marker = scene
        .as_ref()
        .and_then(|s| s.battle_marker.map(|i| (i, s.markers[i].at)));
    let start = scene.as_ref().and_then(|s| s.at);
    let near = start
        .or_else(|| {
            place
                .anchor("fight1", 0.4)
                .or(place.anchor("boss", 0.4))
                .map(|a| a.at)
        })
        .unwrap_or_default();
    let formation = formation::formation(&screen, run.party_companions(), foe.model);
    let posts = find_room(place, near, foe.girth, &formation, |p| {
        scenery.covers(&images, place, p)
    });
    let facing = (posts.foe - posts.hero).to_angle();
    let back = Vec2::from_angle(facing);

    // whoever is already on the map walks over; the others step in from the side
    let mut enlist = |role: Role, person: Person, home: Vec2, there: Option<Entity>| {
        let facing = if role == Role::Foe {
            facing + std::f32::consts::PI
        } else {
            facing
        };
        let known = there.and_then(|e| bodies.get(e).ok());
        // a chest that bites is replaced by what was in it
        let known = known.filter(|(_, _, p)| p.model == person.model);
        let at = known.map_or(
            home - back * if role == Role::Foe { -1.6 } else { 1.6 },
            |(_, t, _)| map_of(t.translation),
        );
        let entity = match known {
            Some((entity, ..)) => entity,
            None => {
                if let Some(old) = there {
                    commands.entity(old).despawn();
                }
                people::spawn(&mut commands, &assets, person, place.stand(at), facing)
            }
        };
        commands.entity(entity).insert((
            cast::OnStage,
            Fighter {
                role,
                at,
                home,
                facing,
                act: None,
                moves: moves_of(&person),
                fallen: false,
                down: 0.0,
            },
        ));
        if let Some(weapon) = weapon_of(person.model) {
            commands.entity(entity).insert((weapon, Trail::default()));
        }
        entity
    };
    let mut fighting = vec![
        enlist(
            Role::Hero,
            Person::human("hero"),
            posts.hero,
            cast.as_ref().map(|c| c.hero()),
        ),
        enlist(
            Role::Foe,
            foe,
            posts.foe,
            cast.as_ref().zip(marker).and_then(|(c, (i, _))| c.actor(i)),
        ),
    ];
    for (who, spot) in &posts.allies {
        fighting.push(enlist(
            Role::Ally(*who),
            Person::human(cast::companion_model(*who)),
            *spot,
            cast.as_ref().and_then(|c| c.companion(*who)),
        ));
    }
    // bystanders make room
    for (entity, transform, _) in &bodies {
        let at = map_of(transform.translation);
        let along = (at - posts.hero)
            .dot(back)
            .clamp(-2.0, posts.hero.distance(posts.foe) + 1.0);
        let near = at.distance(posts.hero + back * along) < 1.7
            || posts
                .allies
                .iter()
                .any(|(_, ally)| crowds(place, at, *ally));
        if near && !fighting.contains(&entity) {
            commands.entity(entity).despawn();
        }
    }
    for _ in 0..3 {
        commands.spawn((
            cast::OnStage,
            Glow {
                colour: LinearRgba::WHITE,
                strength: 0.0,
                reach: 5.0,
            },
            Lit,
            Transform::default(),
        ));
    }
    let arena = Arena::new(place, &posts, formation);
    for mut camera in &mut cameras {
        arena.aim(place, &mut camera);
        camera.cut = cast.is_none();
    }
    commands.insert_resource(arena);
}

/// Another shape of the screen is another formation: everyone walks over.
pub(super) fn regroup(
    arena: Option<ResMut<Arena>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    images: Res<Assets<Image>>,
    screen: Res<ui::Canvas>,
    run: Res<RunState>,
    mut fighters: Query<(&mut Fighter, &Person)>,
    mut cameras: Query<&mut PlaceCamera>,
) {
    let (Some(mut arena), Some(scenery)) =
        (arena.filter(|a| a.formation.canvas != *screen), scenery)
    else {
        return;
    };
    let Some(place) = places.get(&scenery.place) else {
        return;
    };
    let Some(foe) = fighters
        .iter()
        .find(|(f, _)| f.role == Role::Foe)
        .map(|(_, person)| *person)
    else {
        return;
    };
    let formation = formation::formation(&screen, run.party_companions(), foe.model);
    let posts = find_room(place, arena.hero, foe.girth, &formation, |p| {
        scenery.covers(&images, place, p)
    });
    for (mut fighter, _) in &mut fighters {
        fighter.home = match fighter.role {
            Role::Hero => posts.hero,
            Role::Foe => posts.foe,
            Role::Ally(who) => posts
                .allies
                .iter()
                .find(|(ally, _)| *ally == who)
                .map_or(fighter.home, |(_, at)| *at),
        };
    }
    *arena = Arena::new(place, &posts, formation);
    for mut camera in &mut cameras {
        arena.aim(place, &mut camera);
    }
}

/// Keeps the flat layer on the ground of the location, through zoom and shake.
pub(super) fn glue(
    arena: Option<Res<Arena>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    below: Query<(&Transform, &Projection), (With<PlaceCamera>, Without<Camera2d>)>,
    mut flat: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let (Some(arena), Some(place)) = (arena, scenery.and_then(|s| places.get(&s.place))) else {
        return;
    };
    let Ok((camera, projection)) = below.single() else {
        return;
    };
    let offset = (place.frame.plane(camera.translation) - arena.origin) * PX;
    for (mut transform, mut flat) in &mut flat {
        transform.translation = offset.extend(transform.translation.z);
        if let Projection::Orthographic(p) = &mut *flat {
            p.scaling_mode = ScalingMode::FixedVertical {
                viewport_height: view::visible_height(projection) * PX,
            };
            p.scale = 1.0;
        }
    }
}

/// A light of the location that follows the brightest effect.
#[derive(Component)]
pub(super) struct Lit;

/// Effects light up the ground and everyone near.
pub(super) fn shine(
    arena: Option<Res<Arena>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    canvas: Res<Canvas>,
    mut lights: Query<(&mut Glow, &mut Transform), With<Lit>>,
) {
    let (Some(arena), Some(place)) = (arena, scenery.and_then(|s| places.get(&s.place))) else {
        return;
    };
    let mut bright: Vec<_> = canvas.lights.iter().collect();
    bright.sort_by(|a, b| b.strength.total_cmp(&a.strength));
    for (i, (mut glow, mut transform)) in lights.iter_mut().enumerate() {
        let Some(light) = bright.get(i) else {
            glow.strength = 0.0;
            continue;
        };
        let feet = arena.origin + seen(light.at).truncate() / PX;
        transform.translation =
            place.stand(map_of(place.frame.at_height(feet, 0.0))) + Vec3::Y * 1.0;
        glow.colour = Srgba::rgb_u8(
            (light.colour >> 16) as u8,
            (light.colour >> 8) as u8,
            light.colour as u8,
        )
        .into();
        glow.strength = light.strength.min(3.0);
        glow.reach = (light.reach / PX * 2.2).clamp(2.5, 7.0);
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// What a fighter does in the phase that just began.
fn plan(
    state: &BattleState,
    fighter: &Fighter,
    swings: u32,
    foe: Vec2,
    hero: Vec2,
    girth: f32,
) -> Option<Act> {
    let moves = fighter.moves;
    let act = |blow: Blow, contact: f32, reach: Option<Vec2>| {
        Some(Act {
            blow,
            contact,
            end: state.phase_duration,
            reach,
            clock: 0.0,
            swung: false,
        })
    };
    let to =
        |target: Vec2, room: f32| Some(target - (target - fighter.home).normalize_or_zero() * room);
    match (state.phase, fighter.role) {
        (Phase::PlayerActing, Role::Hero) => {
            let action = state.player_action?;
            let contact = feel::contact_delay(state, action);
            let hit = state.tactics.last_hit;
            match action {
                PlayerAction::Attack if hit.counter || hit.exposed || hit.broke => {
                    act(moves.heavy, contact, to(foe, girth + 0.62))
                }
                PlayerAction::Attack => act(
                    moves.strike[swings as usize % 3],
                    contact,
                    to(foe, girth + 0.62),
                ),
                PlayerAction::Combo => act(moves.heavy, contact, to(foe, girth + 0.62)),
                PlayerAction::Spell => act(moves.cast, contact.max(0.35), None),
                PlayerAction::Guard => act(blow(moves.guard, 0.1), 0.1, None),
                PlayerAction::Item => act(blow("drink", 0.42), 0.35, None),
                PlayerAction::Flee => None,
            }
        }
        (Phase::PlayerActing, Role::Ally(who)) => match (who, state.player_action?) {
            (
                Companion::SwordSister,
                PlayerAction::Attack | PlayerAction::Spell | PlayerAction::Combo,
            ) if state.tactics.last_hit.damage > 0 => {
                let contact =
                    feel::contact_delay(state, state.player_action?) + feel::FOLLOWUP_GAP_SECS;
                let side = (foe - fighter.home).normalize_or_zero().perp() * -0.7;
                act(
                    moves.strike[(swings as usize + 1) % 3],
                    contact,
                    to(foe + side, girth + 0.6),
                )
            }
            (Companion::SwordSister, _) => None,
            _ => act(moves.cast, 0.45, None),
        },
        // it takes the sword up and turns it back
        (Phase::PlayerActing, Role::Foe) if state.tactics.last_hit.parried => {
            let contact = feel::contact_delay(state, state.player_action?);
            act(moves.strike[0], contact, None)
        }
        (Phase::EnemyActing, Role::Foe) if state.enemy_attacked => {
            let contact = state.phase_duration * feel::ENEMY_CONTACT_FRACTION;
            let near = to(hero, girth + moves.reach);
            match state.executing_intent {
                EnemyIntent::Strike | EnemyIntent::Brace => {
                    act(moves.strike[state.enemy_turns as usize % 3], contact, near)
                }
                EnemyIntent::Heavy | EnemyIntent::Crush => act(moves.heavy, contact, near),
                EnemyIntent::Special | EnemyIntent::Drain => act(moves.cast, contact, None),
                EnemyIntent::Charge
                | EnemyIntent::Gather
                | EnemyIntent::Spread
                | EnemyIntent::Parry
                | EnemyIntent::Soar => None,
            }
        }
        (Phase::EnemyActing, Role::Foe) if state.executing_intent == EnemyIntent::Parry => {
            act(blow(moves.guard, 0.2), 0.2, None)
        }
        (Phase::EnemyActing, Role::Foe)
            if state.enemy.hp > 0 && !state.statuses.frozen && !state.tactics.broken =>
        {
            act(blow(moves.charge, 0.2), 0.2, None)
        }
        _ => None,
    }
}

/// What the foe's blow looks like where it lands: it follows what was announced, and for a common strike
/// the move it is struck with. A drawn blade speaks for itself.
fn assault_of(intent: EnemyIntent, foe: &str, clip: &str) -> Option<Assault> {
    match intent {
        EnemyIntent::Special => {
            return Some(match foe {
                // 碎石妖火
                "mountain_fiend" => Assault::Art(SkillId::CinderMeteor),
                // 逆浪压船
                "river_demon" => Assault::Art(SkillId::TidalDragon),
                // 瘴雨藤影
                "miasma_root" => Assault::Art(SkillId::ThornCage),
                // 开镜反照
                "mirror_minister" => Assault::Art(SkillId::BladeStorm),
                // 雷踏九霄
                "thunder_qilin" => Assault::Art(SkillId::ThunderPrison),
                // 旧梦潮声
                "dream_eclipse" => Assault::Art(SkillId::WhaleBreath),
                // 月影噬灵
                _ => Assault::Curse,
            });
        }
        EnemyIntent::Drain => return Some(Assault::Curse),
        EnemyIntent::Heavy | EnemyIntent::Crush => return Some(Assault::Slam(1.0)),
        EnemyIntent::Charge
        | EnemyIntent::Gather
        | EnemyIntent::Spread
        | EnemyIntent::Parry
        | EnemyIntent::Soar => return None,
        EnemyIntent::Strike | EnemyIntent::Brace => {}
    }
    match (foe, clip) {
        (_, "slash_a" | "slash_b" | "slash_c") => None,
        (_, "slam") => Some(Assault::Slam(0.6)),
        (_, "dual_cross") => Some(Assault::Blades),
        (_, "blast" | "throw" | "cast_out") => Some(Assault::Palm),
        ("water_serpent", _)
        | ("cave_bat" | "fire_wisp" | "moss_turtle" | "river_demon", "strike") => {
            Some(Assault::Fangs)
        }
        // shell and paw come down together; the antlers ram
        ("moss_turtle", _) | ("thunder_qilin", "strike") => Some(Assault::Slam(0.6)),
        _ => Some(Assault::Claws),
    }
}

/// What a fighter does while nothing happens.
fn waiting(state: &BattleState, stats: &PlayerStats, fighter: &Fighter) -> &'static str {
    let moves = fighter.moves;
    match fighter.role {
        Role::Foe if state.tactics.broken || state.statuses.stunned => moves.reeling,
        Role::Foe => match state.intent {
            EnemyIntent::Charge | EnemyIntent::Heavy | EnemyIntent::Crush => moves.poised,
            EnemyIntent::Brace | EnemyIntent::Parry => moves.guard,
            EnemyIntent::Soar => moves.charge,
            _ => moves.ready,
        },
        Role::Hero if stats.hp * 10 <= stats.max_hp * 3 && state.phase == Phase::Menu => "tired",
        _ => moves.ready,
    }
}

/// Acts the battle out: walking up, striking on the beat of the rules, reacting, falling.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn perform(
    mut commands: Commands,
    mut sound: ResMut<Sound>,
    time: Res<Time>,
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    entrances: Query<(), Added<Entrance>>,
    mut last_phase: Local<Option<Phase>>,
    mut swings: Local<u32>,
    mut fighters: Query<(
        &mut Fighter,
        &Person,
        &mut Motion,
        &mut PersonLook,
        &mut Transform,
    )>,
) {
    let Some(place) = scenery.and_then(|s| places.get(&s.place)) else {
        return;
    };
    let dt = feel.dt();
    let home = |role: Role| {
        fighters
            .iter()
            .find(|(f, ..)| f.role == role)
            .map(|(f, p, ..)| (f.home, p.girth))
    };
    let (Some((hero, _)), Some((foe, girth))) = (home(Role::Hero), home(Role::Foe)) else {
        *last_phase = None;
        return;
    };
    let entered = *last_phase != Some(state.phase);
    *last_phase = Some(state.phase);
    if entered && state.phase == Phase::PlayerActing {
        *swings = swings.wrapping_add(1);
    }
    let hits = feel.fired_impacts();
    for (mut fighter, person, mut motion, mut look, mut transform) in &mut fighters {
        let fighter = &mut *fighter;
        let target = match fighter.role {
            Role::Hero => Some(Target::Hero),
            Role::Foe => Some(Target::Enemy),
            Role::Ally(_) => None,
        };
        let (forward, line) = {
            let line = (foe - hero).normalize_or_zero();
            (
                if fighter.role == Role::Foe {
                    -line
                } else {
                    line
                },
                line,
            )
        };
        if entered {
            fighter.act = plan(&state, fighter, *swings, foe, hero, girth);
            if let (Phase::EnemyActing, Role::Foe, Some(act)) =
                (state.phase, fighter.role, fighter.act)
                && state.enemy_attacked
            {
                let kind = assault_of(state.executing_intent, person.model, act.blow.clip);
                cues::assault(kind, act.contact - dt, &mut sound);
                if let Some(kind) = kind {
                    commands.spawn(blows::assault(kind, act.contact));
                }
            }
            match (state.phase, fighter.role) {
                (Phase::Won, Role::Foe) | (Phase::Lost, Role::Hero) => {
                    if let Some(dust) = fighter.fall(fighter.moves.topple, &mut motion) {
                        commands.spawn(dust);
                    }
                }
                (Phase::Won, _) => {
                    // a cheer, then they stand at ease
                    (motion.idle, motion.pace) = ("idle", 1.0);
                    let hero = fighter.role == Role::Hero;
                    motion.once(if hero { "victory" } else { "cheer" }, 1.0)
                }
                _ => {}
            }
        }
        if fighter.role == Role::Foe && !entrances.is_empty() {
            motion.once(fighter.moves.cast.clip, 1.0);
        }
        let over = matches!(state.phase, Phase::Won | Phase::Lost);
        let guarded = fighter.role == Role::Hero && state.guarded;
        for hit in hits
            .iter()
            .filter(|h| !over && Some(h.target) == target && h.damage > 0)
        {
            if let Some(dust) = fighter.suffer(hit, guarded, &mut motion) {
                commands.spawn(dust);
            }
        }

        // where the act has taken them
        let mut speed = 0.0;
        let before = fighter.at;
        let mut goal = fighter.home;
        let mut facing = forward.to_angle();
        let fleeing = state.phase == Phase::Fled
            || state.phase == Phase::PlayerActing
                && state.player_action == Some(PlayerAction::Flee);
        if fleeing && fighter.role != Role::Foe {
            goal = fighter.at - line * 3.0 * dt / 0.35;
            facing = (-line).to_angle();
        }
        if let Some(act) = &mut fighter.act {
            act.clock += dt;
            let lead = act.blow.strike.min(act.contact * 0.7);
            let swing = act.contact - lead;
            if let Some(reach) = act.reach {
                let there = act.there();
                goal = fighter.home.lerp(reach, there);
                fighter.at = goal;
            }
            if !act.swung && act.clock >= swing {
                act.swung = true;
                motion.once(act.blow.clip, act.blow.strike / lead);
            }
            if act.clock >= act.end {
                fighter.act = None;
            }
        }
        if fighter.act.is_none_or(|a| a.reach.is_none()) {
            let way = goal - fighter.at;
            let pace = (way.length() / 0.12).clamp(0.0, 5.6);
            fighter.at += way.normalize_or_zero() * (pace * dt).min(way.length());
        }
        if dt > 0.0 {
            speed = (fighter.at - before).length() / dt;
        }
        let backwards = (fighter.at - before).dot(Vec2::from_angle(facing)) < 0.0;
        let (run, stride) = fighter.moves.run;
        if !over {
            (motion.idle, motion.pace) = if speed > 0.6 {
                (
                    run,
                    (speed / stride).clamp(0.5, 1.9) * if backwards { -1.0 } else { 1.0 },
                )
            } else {
                (waiting(&state, &stats, fighter), 1.0)
            };
        }
        fighter.facing = super::super::roguelike::scene::turn(fighter.facing, facing, 14.0, dt);

        // how the blow shows
        let pose = target.map_or(feel::Pose::REST, |t| feel.pose(t));
        let nudge = line * (pose.recoil / PX) * if fighter.role == Role::Foe { 1.0 } else { -1.0 };
        let shiver =
            place.frame.right * (pose.tremor.x / PX) + place.frame.up * (pose.tremor.y / PX);
        transform.translation = place.stand(fighter.at + nudge) + shiver;
        transform.rotation = people::turned(fighter.facing);
        let frozen = fighter.role == Role::Foe && state.statuses.frozen;
        motion.frozen = feel.is_hit_stopped() && pose.hurt > 0.0 || frozen && !fighter.fallen;
        // glazes: how bright each colour makes what it covers
        let (glaze, amount) = if frozen {
            (LinearRgba::rgb(0.75, 1.5, 2.2), 0.65)
        } else if fighter.role == Role::Foe && state.statuses.burn.turns > 0 {
            (
                LinearRgba::rgb(2.2, 0.55, 0.10),
                0.22 + 0.10 * (time.elapsed_secs() * 9.0).sin(),
            )
        } else if fighter.role == Role::Foe && state.statuses.poison.turns > 0 {
            (LinearRgba::rgb(0.50, 1.50, 0.25), 0.34)
        } else {
            (LinearRgba::rgb(1.75, 1.4, 1.0), 0.0)
        };
        // and a blow lights it up
        look.flash = glaze * (1.0 + 0.5 * pose.flash);
        look.flash_amount = (pose.flash * 0.5).max(amount);
        if fighter.fallen {
            // nobody has to be able to find a body behind the scenery
            look.hidden = 0.0;
        }
        if state.phase == Phase::Won && fighter.role == Role::Foe && fighter.down == 0.0 {
            fighter.down = f32::MIN_POSITIVE;
        }
    }
}

/// A beaten foe falls first, then the wind takes the body. That takes longer than the fight itself.
pub(super) fn fall(
    mut commands: Commands,
    time: Res<Time>,
    mut fighters: Query<(&mut Fighter, &mut PersonLook)>,
) {
    for (mut fighter, mut look) in &mut fighters {
        if fighter.down > 0.0 {
            look.flash = LinearRgba::rgb(0.75, 0.95, 1.15);
            let before = fighter.down;
            fighter.down += time.delta_secs();
            if (before..fighter.down).contains(&PARTING) {
                commands.spawn(blows::parting());
            }
            look.dissolve = ((fighter.down - PARTING) / 0.5).clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::game::battle::{
        ENEMIES, EnemyDef, boss_def, creature, tests::status_test_state,
        ui::layout::tests::canvases,
    };
    use crate::game::journey::BossKind;

    const FAR: Vec2 = Vec2::new(5.0, 0.0);

    fn fighter(role: Role, person: &Person, home: Vec2) -> Fighter {
        Fighter {
            role,
            at: home,
            home,
            facing: 0.0,
            act: None,
            moves: moves_of(person),
            fallen: false,
            down: 0.0,
        }
    }

    /// Everyone there is to fight.
    fn foes() -> impl Iterator<Item = &'static EnemyDef> {
        let bosses = [
            BossKind::MountainFiend,
            BossKind::MoonWraith,
            BossKind::RiverDemon,
            BossKind::MiasmaRoot,
            BossKind::MirrorMinister,
            BossKind::ThunderQilin,
            BossKind::DreamEclipse,
        ];
        ENEMIES.iter().chain(bosses.map(boss_def))
    }

    #[test]
    fn a_blow_lands_with_the_attacker_in_front_of_the_target_and_ends_back_home() {
        let mut state = status_test_state(EncounterKind::Random);
        let hero = fighter(Role::Hero, &Person::human("hero"), Vec2::ZERO);
        for action in [PlayerAction::Attack, PlayerAction::Combo] {
            super::super::start_player_acting(&mut state, action);
            let mut act = plan(&state, &hero, 0, FAR, Vec2::ZERO, 0.5).unwrap();
            let gap = act.reach.unwrap().distance(FAR);
            assert!((0.8..1.5).contains(&gap), "strikes from {gap} m");
            act.clock = act.contact;
            assert!(act.there() > 0.99);
            act.clock = act.end;
            assert!(act.there() < 0.01, "it ends away from home");
        }
    }

    #[test]
    fn every_enemy_acts_on_every_intent() {
        let mut state = status_test_state(EncounterKind::Random);
        state.phase = Phase::EnemyActing;
        state.phase_duration = 0.72;
        state.enemy_attacked = true;
        for def in foes() {
            let foe = fighter(Role::Foe, &creature(def), FAR);
            for intent in [
                EnemyIntent::Strike,
                EnemyIntent::Heavy,
                EnemyIntent::Special,
                EnemyIntent::Drain,
            ] {
                state.executing_intent = intent;
                let act = plan(&state, &foe, 0, FAR, Vec2::ZERO, 0.5).unwrap();
                assert!(act.contact < act.end, "{} {intent:?}", def.name);
            }
        }
    }

    /// Clips in a file of `assets/people`, with their seconds.
    fn clips(name: &str) -> HashMap<String, f64> {
        let path = format!("{}/assets/people/{name}.glb", env!("CARGO_MANIFEST_DIR"));
        let file = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        let glb: serde_json::Value = serde_json::from_slice(&file[20..20 + length]).unwrap();
        let seconds = |clip: &serde_json::Value| {
            let ends = clip["samplers"].as_array().unwrap().iter().map(|s| {
                let times = s["input"].as_u64().unwrap() as usize;
                glb["accessors"][times]["max"][0].as_f64().unwrap()
            });
            ends.fold(0.0, f64::max)
        };
        let clips = glb["animations"].as_array().unwrap().iter();
        clips
            .map(|c| (c["name"].as_str().unwrap().to_string(), seconds(c)))
            .collect()
    }

    #[test]
    fn everyone_has_the_clips_they_fight_with() {
        let party = ["hero", "yueheng", "nanyao", "linger"].map(Person::human);
        for person in party.into_iter().chain(foes().map(creature)) {
            let (moves, clips) = (moves_of(&person), clips(person.moves));
            let has = |clip: &str| {
                *clips
                    .get(clip)
                    .unwrap_or_else(|| panic!("{person:?}: {clip}"))
            };
            for clip in [
                moves.ready,
                moves.charge,
                moves.poised,
                moves.guard,
                moves.hurt,
                moves.struck,
                moves.reeling,
                moves.run.0,
            ] {
                has(clip);
            }
            let blows = [moves.heavy, moves.cast, moves.thrown, moves.topple];
            for blow in moves.strike.into_iter().chain(blows) {
                assert!(
                    f64::from(blow.strike) < has(blow.clip),
                    "{person:?} {blow:?}"
                );
            }
        }
    }

    #[test]
    fn a_common_strike_looks_like_the_move_it_is_struck_with() {
        let looks = |def| {
            let foe = creature(def);
            moves_of(&foe)
                .strike
                .map(|blow| assault_of(EnemyIntent::Strike, foe.model, blow.clip))
        };
        let common = |model: &str| looks(ENEMIES.iter().find(|e| e.model == model).unwrap());
        assert_eq!(common("shadow_swordsman"), [None; 3]);
        assert_eq!(common("water_serpent"), [Some(Assault::Fangs); 3]);
        assert_eq!(common("blood_mantis")[0], Some(Assault::Blades));
        assert_eq!(common("stone_guardian")[0], Some(Assault::Claws));
        assert_eq!(common("stone_guardian")[1], Some(Assault::Slam(0.6)));
        assert_eq!(
            looks(boss_def(BossKind::MoonWraith))[1],
            Some(Assault::Palm)
        );
        assert_eq!(
            looks(boss_def(BossKind::ThunderQilin))[1],
            Some(Assault::Claws)
        );
    }

    #[test]
    fn a_boss_throws_the_art_its_name_tells_of() {
        let special = |foe| assault_of(EnemyIntent::Special, foe, "cast");
        let art = |id| Some(Assault::Art(id));
        assert_eq!(special("river_demon"), art(SkillId::TidalDragon));
        assert_eq!(special("thunder_qilin"), art(SkillId::ThunderPrison));
        assert_eq!(special("moon_wraith"), Some(Assault::Curse));
        let drain = assault_of(EnemyIntent::Drain, "dream_eclipse", "cast");
        assert_eq!(drain, Some(Assault::Curse));
    }

    #[test]
    fn a_wide_foe_keeps_clear_of_what_stands_in_front() {
        let place = Place::sketch(&[], |_| false);
        let screen = &canvases()[0];
        let formation = formation::formation(screen, &[], "river_demon");
        let (near, girth) = (Vec2::splat(12.0), 1.3);
        let free = find_room(&place, near, girth, &formation, |_| false);
        // a post in front of its shoulder
        let post = place.stand(free.foe) + place.frame.right * 1.1;
        let before = |p: Vec3| (p - post).dot(place.frame.right).abs() < 0.08;
        let posts = find_room(&place, near, girth, &formation, before);
        let shoulder = place.stand(posts.foe) - post;
        assert!(shoulder.dot(place.frame.right).abs() > girth - 0.15);
    }

    #[test]
    fn the_blow_that_kills_throws_the_foe_down_once() {
        let blow = |target| FiredImpact {
            target,
            weight: Weight::Heavy,
            damage: 9,
            kill: true,
        };
        let mut motion = Motion::new("ready");
        let mut foe = fighter(Role::Foe, &Person::human("stone_guardian"), FAR);
        let hit = blow(Target::Enemy);
        assert!(foe.suffer(&hit, false, &mut motion).is_some());
        assert!(foe.fallen);
        assert!(
            foe.suffer(&hit, false, &mut motion).is_none(),
            "falls twice"
        );

        let mut hero = fighter(Role::Hero, &Person::human("hero"), Vec2::ZERO);
        hero.suffer(&blow(Target::Hero), false, &mut motion);
        assert!(!hero.fallen, "a charm may still call the hero back");
    }

    #[test]
    fn a_foe_killed_by_poison_does_not_gather_strength() {
        let mut state = status_test_state(EncounterKind::Random);
        let foe = fighter(Role::Foe, &Person::human("stone_guardian"), FAR);
        state.phase = Phase::EnemyActing;
        assert!(plan(&state, &foe, 0, FAR, Vec2::ZERO, 0.5).is_some());
        state.enemy.hp = 0;
        assert!(plan(&state, &foe, 0, FAR, Vec2::ZERO, 0.5).is_none());
    }

    /// The shipped locations: wherever a foe waits, the camera can show the whole fight, so that nobody stands
    /// behind the interface.
    #[test]
    fn every_location_has_room_for_a_fight_on_every_screen() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/places");
        let party = [
            Companion::Linger,
            Companion::SwordSister,
            Companion::SpiritWitch,
        ];
        let (mut wrong, mut fights) = (Vec::new(), 0);
        for entry in std::fs::read_dir(root).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let bytes = std::fs::read(entry.path().join("ground.place"))
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let place = Place::from_bytes(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            for spot in ["fight1", "fight2", "elite", "chest", "boss"] {
                let Some(anchor) = place.anchor(spot, 0.4) else {
                    continue;
                };
                for screen in canvases() {
                    let formation = formation::formation(&screen, &party, "stone_guardian");
                    let posts = find_room(&place, anchor.at, 0.55, &formation, |_| false);
                    let centre = picture_of(&place, posts.hero) + formation.centre() / PX;
                    let room = view::room(place.frame.size, formation.half_view());
                    let beyond = (centre.abs() - room).max(Vec2::ZERO) * PX * formation.scale;
                    fights += 1;
                    if beyond.max_element() > 12.0 {
                        wrong.push(format!("{name} {spot} {:?}: {beyond}", screen.0));
                    }
                }
            }
        }
        assert!(fights > 0);
        assert!(
            wrong.is_empty(),
            "{} of {fights}:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    #[test]
    fn a_fight_at_the_waterside_moves_onto_dry_ground() {
        let dry = |p: Vec2| p.x < 12.0;
        let place = Place::sketch(&[], |p| !dry(p));
        for screen in canvases() {
            let party = [Companion::Linger, Companion::SwordSister];
            let formation = formation::formation(&screen, &party, "stone_guardian");
            let posts = find_room(&place, Vec2::new(11.5, 12.0), 0.5, &formation, |_| false);
            assert!(dry(posts.hero) && dry(posts.foe), "{posts:?}");
            let across = picture_of(&place, posts.foe) - picture_of(&place, posts.hero);
            assert!(
                (across * PX - formation.foe).length() < 2.0,
                "{:?}",
                screen.0
            );
        }
    }
}
