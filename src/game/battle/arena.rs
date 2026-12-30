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
    roguelike::{
        cast::{self, Cast, Leaving, Unseen},
        scene::RunSceneState,
    },
    state::AppState,
    vfx::{
        Sheet, Strides,
        blows::{Site, Trail},
        canvas::{Canvas, on_ground, on_stage, seen},
    },
    world::{
        Person, Place, PlaceCamera,
        painting::{Glow, Scenery},
        people,
        place::Frame,
        view,
    },
};
use super::PendingEncounter;
use super::{
    EncounterKind, HERO_POS,
    acts::{self, Fighter, Role},
    feel::Target,
    formation::{self, Formation, RISE},
    moves::{moves_of, weapon_of},
    posts::{self, Posts, crowds, picture_of},
    ui::numbers::STREAK,
};
use crate::game::{
    roguelike::{FightRank, RunState},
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
    /// Where somebody comes down who leaps past the foe.
    pub flank: Option<Vec2>,
    /// Metres that the foe rises where it soars.
    pub headroom: f32,
    /// Whether everyone walked here from the road. Otherwise the picture has changed.
    pub afoot: bool,
    formation: Formation,
}

impl Arena {
    fn new(place: &Place, posts: &Posts, foe: &Person, formation: Formation) -> Self {
        Self {
            flank: acts::flank(place, &formation, (posts.hero, posts.foe), foe.girth),
            headroom: formation.headroom(foe.model),
            afoot: posts.afoot,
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
    pub fn sheet(&self, place: &Place) -> Transform {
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

/// Where a point of the location is in stage space.
pub(super) fn staged(sheet: &Transform, at: Vec3) -> Vec3 {
    on_stage(sheet.to_matrix().inverse().transform_point3(at))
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
    /// Their feet as if they stood on the ground, how many interface units a picture unit has, and who it is.
    fn feet(&self, who: Target) -> Option<(Vec2, f32, &Fighter, &'static str)> {
        let place = self.places.get(&self.scenery.as_ref()?.place)?;
        let (camera, eye, projection) = self.cameras.single().ok()?;
        let lens = view::Lens::new(place.frame, camera, eye, projection, &self.scale)?;
        let role = match who {
            Target::Hero => Role::Hero,
            Target::Enemy => Role::Foe,
        };
        let (fighter, person) = self.fighters.iter().find(|(f, _)| f.role == role)?;
        let feet = lens.spot(place.stand(fighter.at));
        Some((feet, lens.metre / PX, fighter, person.model))
    }

    /// Where numbers rise from someone's head, on the side that a blow comes from.
    pub fn numbers(&self, who: Target) -> Option<Rect> {
        let (feet, scale, fighter, model) = self.feet(who)?;
        let feet = feet - Vec2::Y * fighter.high * RISE * scale;
        let body = formation::body_of(model, formation::Shape::of(&self.screen));
        let side = if who == Target::Hero { 1.0 } else { -1.0 };
        Some(formation::rising(body.on_screen(feet, scale), side))
    }

    /// The middle of a piece of this size that goes with the foe's head without covering anybody, nor `room`.
    pub fn berth(&self, size: Vec2, room: Option<Rect>) -> Option<Vec2> {
        let (feet, scale, fighter, model) = self.feet(Target::Enemy)?;
        let formation = &self.arena.as_ref()?.formation;
        Some(feet + formation.berth(model, fighter.keeps, size, room) * scale)
    }

    /// Where the blows are counted.
    pub fn count(&self) -> Option<Rect> {
        let middle = self.berth(STREAK, self.numbers(Target::Enemy))?;
        Some(Rect::from_center_size(middle, STREAK))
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
        let gone = on_ground(gone * PX) + Vec3::Y * fighter.high * PX;
        match fighter.role {
            Role::Hero => strides.hero = gone,
            Role::Foe => strides.foe = gone,
            Role::Ally(_) => {}
        }
    }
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
    // without a road before it, a fight takes place where its rank waits
    let spot = match run.current_fight {
        Some(FightRank::Boss) => "boss",
        Some(FightRank::Elite) => "elite",
        _ => "fight1",
    };
    let waits = |spot| place.anchor(spot, 0.4).map(|a| a.at);
    let near = start
        .or_else(|| [spot, "fight1", "boss"].into_iter().find_map(waits))
        .unwrap_or_default();
    let formation = formation::formation(&screen, run.party_companions(), foe.model);
    let posts = posts::find(
        place,
        near,
        &foe,
        &formation,
        |p| scenery.covers(&images, place, p),
        posts::painted(&scenery, &images, place),
    );
    let ahead = (posts.foe - posts.hero).normalize_or_zero();

    // whoever is already on the map walks over; the others step in from the side, and all of them do where it is
    // too far to walk
    let mut enlist = |role: Role, person: Person, home: Vec2, there: Option<Entity>| {
        let away = if role == Role::Foe { ahead } else { -ahead };
        let facing = stance(&place.frame, -away, role == Role::Foe).to_angle();
        let known = there.and_then(|e| bodies.get(e).ok());
        // a chest that bites is replaced by what was in it
        let known = known.filter(|(_, _, p)| p.model == person.model);
        let at = known
            .filter(|_| posts.afoot)
            .map_or(home + away * 1.6, |(_, t, _)| map_of(t.translation));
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
            Fighter::new(role, moves_of(&person), at, home, facing),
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
    let in_the_way = |at: Vec2| {
        let along = (at - posts.hero)
            .dot(ahead)
            .clamp(-2.0, posts.hero.distance(posts.foe) + 1.0);
        let mut allies = posts.allies.iter();
        at.distance(posts.hero + ahead * along) < 1.7
            || allies.any(|(_, ally)| crowds(place, at, *ally))
    };
    // nobody looks on while they fight; a chest stays unless it is in the way
    for (entity, transform, person) in &bodies {
        let stays = person.model == "chest" && !in_the_way(map_of(transform.translation));
        if stays || fighting.contains(&entity) {
            continue;
        }
        let mut body = commands.entity(entity);
        if posts.afoot {
            body.insert(Leaving::default());
        } else {
            body.despawn();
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
    let arena = Arena::new(place, &posts, &foe, formation);
    for mut camera in &mut cameras {
        arena.aim(place, &mut camera);
        camera.cut = cast.is_none() || !posts.afoot;
    }
    commands.insert_resource(arena);
}

/// Another shape of the screen is another formation: everyone walks over, or is there at once.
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
    let posts = posts::find(
        place,
        arena.hero,
        &foe,
        &formation,
        |p| scenery.covers(&images, place, p),
        posts::painted(&scenery, &images, place),
    );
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
        if !posts.afoot {
            (fighter.at, fighter.act) = (fighter.home, None);
        }
    }
    *arena = Arena::new(place, &posts, &foe, formation);
    for mut camera in &mut cameras {
        arena.aim(place, &mut camera);
        camera.cut |= !posts.afoot;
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

/// Which way someone looks who waits with their opponent `ahead`: turned a part of the way to the viewer, so
/// that one sees their face, a foe more than the party.
pub(in crate::game) fn stance(frame: &Frame, ahead: Vec2, foe: bool) -> Vec2 {
    let viewer = frame.ground_direction(Vec2::NEG_Y);
    let part = if foe { 0.45 } else { 0.22 };
    Vec2::from_angle(ahead.angle_to(viewer) * part).rotate(ahead)
}

#[cfg(test)]
mod tests {
    use bevy::world_serialization::WorldAsset;

    use super::*;
    use crate::game::{core::Rng, world::painting::Mood};

    #[test]
    fn nobody_looks_on_while_they_fight() {
        let place = Place::shipped("yuhang_inn");
        let at = |spot| place.anchor(spot, 0.4).expect("a spot").at;
        let (fight, chest) = (at("fight1"), at("chest"));
        let folk = [
            ("merchant", at("market")),
            ("guide", fight + Vec2::new(1.0, -3.0)),
            ("chest", chest),
        ];
        let folk = folk.map(|(who, at)| {
            let at = Transform::from_translation(place.stand(at));
            (Person::human(who), at)
        });
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<WorldAsset>()
            .init_asset::<Image>()
            .init_asset::<Place>()
            .init_resource::<ui::Canvas>()
            .insert_resource(RunState::new(&mut Rng(7)))
            .add_systems(Update, line_up);
        let place = app.world_mut().resource_mut::<Assets<Place>>().add(place);
        let mut scenery = Scenery::bare("yuhang_inn", Mood::NIGHT, place);
        scenery.ready = true;
        app.insert_resource(scenery);
        for body in folk {
            app.world_mut().spawn(body);
        }
        app.update();
        let mut people = app
            .world_mut()
            .query_filtered::<&Person, Without<Leaving>>();
        let mut there: Vec<_> = people.iter(app.world()).map(|p| p.model).collect();
        there.sort_unstable();
        assert_eq!(there, ["chest", "hero", battle_foe()]);
    }

    /// Who waits at the first fight.
    fn battle_foe() -> &'static str {
        super::super::foe_person(0).model
    }
}
