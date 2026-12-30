//! How a stage is played to the audience: the camera is a little ahead of the hero on the road, and on the people
//! while they talk, in the room that the words, the portrait and the answers leave them. At a fire they sit down.

use bevy::prelude::*;

use super::super::{
    journey::Companion,
    state::AppState,
    ui::Canvas,
    world::{self, Place, PlaceCamera, Seat, view, world},
};
use super::{
    RunCampTactic, RunState,
    cast::{Cast, SetFree},
    dialogue_ui::{self, Above},
    event::{DialogueSource, RunDialogue},
    scene::{BODY, Footing, RunSceneState},
    stages::stage_at,
};

/// A night at a fire: everybody sits around it, and then does what was chosen.
pub(super) struct Camp {
    pub fire: Vec2,
    /// The hero's place, then those of the companions.
    pub spots: Vec<Spot>,
    chosen: Option<RunCampTactic>,
}

/// Somebody's place at the fire.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub seat: Seat,
    /// Where they stand before they sit down, and when they have got up.
    pub beside: Vec2,
}

impl Spot {
    /// Metres from the ground to who sits in the clip "perch", and from there to the feet.
    const PERCH: f32 = 0.42;
    const SHINS: f32 = 0.45;

    fn new(seat: Seat, fire: Vec2, place: &Place) -> Option<Self> {
        let mut spot = Self {
            seat,
            beside: seat.at,
        };
        if spot.is_perch() {
            spot.beside += (fire - seat.at).normalize_or_zero() * Self::SHINS;
        }
        spot.beside = place.ground.nearest_open(spot.beside, BODY)?;
        Some(spot)
    }

    /// Whether it is as high as a log. On anything lower they sit cross-legged.
    fn is_perch(&self) -> bool {
        self.seat.height > 0.2
    }

    /// Where the feet of the model are when somebody who stands at `at` has sat down this far, 0..1.
    pub fn body(&self, place: &Place, at: Vec2, down: f32) -> Vec3 {
        let sunk = if self.is_perch() { Self::PERCH } else { 0.0 };
        let ground = place.ground.height(self.beside);
        let seated = world(self.seat.at, ground + self.seat.height - sunk);
        place
            .stand(at)
            .lerp(seated, EaseFunction::SmoothStep.sample_clamped(down))
    }
}

/// The clips in which people sit.
pub(super) const SEATED: [&str; 3] = ["perch", "fireside", "meditate"];

impl Camp {
    pub fn of(
        run: &RunState,
        scene: &RunSceneState,
        dialogue: &RunDialogue,
        place: &Place,
    ) -> Option<Self> {
        if !dialogue.active || dialogue.source != DialogueSource::Rest {
            return None;
        }
        let rest = scene.position_of(scene.used?);
        let near = place.fires_at(rest).filter(|f| f.distance(rest) < 3.0);
        let fire = near.min_by(|a, b| a.distance(rest).total_cmp(&b.distance(rest)))?;
        let seats = place.seats.iter();
        let spots: Vec<Spot> = seats.filter_map(|s| Spot::new(*s, fire, place)).collect();
        (!spots.is_empty()).then_some(Self {
            fire,
            spots,
            chosen: run.active_camp_tactic.filter(|_| dialogue.resolved),
        })
    }

    /// Where they look from there.
    pub fn looks_at(&self, hero: Vec2, who: Companion) -> Vec2 {
        match (self.chosen, who) {
            (Some(RunCampTactic::LingerWard), Companion::Linger) => hero,
            _ => self.fire,
        }
    }

    /// What the hero or a companion does at their place.
    pub fn does(&self, who: Option<Companion>, spot: &Spot) -> &'static str {
        use Companion::*;
        use RunCampTactic::*;
        match (self.chosen, who) {
            (Some(SpiritFocus), Some(SpiritWitch)) => "drum",
            (Some(SwordGuard), None) => "slash_combo",
            (Some(SwordGuard), Some(SwordSister)) => "sword_ready",
            (Some(LingerWard), Some(Linger)) => "cast_hold",
            _ if spot.is_perch() => "perch",
            (Some(Breath | SpiritFocus), _) => "meditate",
            _ => "fireside",
        }
    }

    /// Whether the hero or a companion has drawn.
    pub fn armed(&self, who: Option<Companion>) -> bool {
        self.chosen == Some(RunCampTactic::SwordGuard)
            && matches!(who, None | Some(Companion::SwordSister))
    }
}

/// Where the portrait stands beside the words.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Left,
    Right,
}

/// What the camera shows of a conversation while nothing else comes on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// The screen it was chosen for, and what stands there above the words.
    canvas: Canvas,
    above: Above,
    pub side: Side,
    /// Point of the picture in its middle, in metres from the middle of the painting.
    eye: Vec2,
    zoom: f32,
    /// Share of the screen, from below, where the painting may have ended: ink covers it.
    pub covered: f32,
    /// Share of the people that nothing covers.
    seen: f32,
    /// It shows how a night at a camp is spent, no longer the choice.
    night: bool,
}

/// What people take up of the picture, from the soles to the hair, in metres.
fn outline(place: &Place, people: &[Vec2]) -> Rect {
    const TALL: f32 = 1.85;
    const HALF: Vec2 = Vec2::new(0.5, 0.0);
    let one = |at: &Vec2| {
        let feet = place.stand(*at);
        let (low, high) = (
            place.frame.plane(feet),
            place.frame.plane(feet + Vec3::Y * TALL),
        );
        Rect::from_corners(low - HALF, high + HALF)
    };
    let all = people.iter().map(one).reduce(|a, b| a.union(b));
    all.unwrap_or_default()
}

/// The two who talk stand in the middle of their room, with everybody else if there is space for all.
pub(super) fn shot(
    place: &Place,
    pair: &[Vec2],
    others: &[Vec2],
    canvas: &Canvas,
    dialogue: &RunDialogue,
) -> Shot {
    let pair = outline(place, pair);
    let all = others.iter().map(|at| outline(place, &[*at]));
    let all = all.fold(pair, |all, one| all.union(one));
    let to_come = Above::to_come(canvas, dialogue);
    let known = dialogue.shot.filter(|shot| shot.canvas == *canvas);
    // the portrait stays where it is while the talk goes on, so its side has to suit all that will be shown
    let side = known.map(|shot| shot.side).unwrap_or_else(|| {
        let worst = |side| {
            let seen = to_come
                .iter()
                .map(|above| best(place, pair, canvas, *above, side).seen);
            seen.fold(1.0, f32::min)
        };
        if worst(Side::Right) > worst(Side::Left) + 0.02 {
            Side::Right
        } else {
            Side::Left
        }
    });
    let above = Above::now(canvas, dialogue);
    let everybody = best(place, all, canvas, above, side);
    if everybody.seen > 0.97 {
        everybody
    } else {
        best(place, pair, canvas, above, side)
    }
}

/// The room in which the people are seen best, and among equals the one in the middle of the screen.
fn best(place: &Place, people: Rect, canvas: &Canvas, above: Above, side: Side) -> Shot {
    let worth = |room: &Rect| {
        let shot = shot_of(place, people, canvas, above, side, *room);
        let aside = (room.center().x / canvas.0.x - 0.5).abs();
        (shot, shot.seen.min(0.98) * 8.0 + shot.zoom - aside * 0.5)
    };
    let shots = dialogue_ui::rooms(canvas, above, side);
    let shots = shots.iter().map(worth);
    let best = shots.max_by(|a, b| a.1.total_cmp(&b.1));
    best.expect("every conversation leaves some room").0
}

/// As close as the room allows.
fn shot_of(
    place: &Place,
    people: Rect,
    canvas: &Canvas,
    above: Above,
    side: Side,
    room: Rect,
) -> Shot {
    const NEAR: f32 = 1.22;
    /// On a tall screen everybody is small.
    const NEAR_ON_A_PHONE: f32 = 1.45;
    const FAR: f32 = 0.85;
    let aspect = canvas.0.x / canvas.0.y;
    let whole = Vec2::new(aspect, 1.0) * view::height_of(aspect);
    let room = Rect::from_corners(room.min / canvas.0, room.max / canvas.0);
    let near = if canvas.narrow() {
        NEAR_ON_A_PHONE
    } else {
        NEAR
    };
    let fits = (room.size() * whole / people.size()).min_element();
    let zoom = near.min(fits * 0.95).max(FAR);
    let shown = whole / zoom;
    // the picture counts upwards, the screen downwards
    let aside = (room.center() - 0.5) * shown * Vec2::new(1.0, -1.0);
    let goal = people.center() - aside;
    let (size, half) = (place.frame.size, shown / 2.0);
    // whoever stands at the lower rim of a painting has to be lifted above what covers it
    let covered = dialogue_ui::covered(canvas).max(view::ends(size, half, goal.y));
    let eye = view::within(size, half, covered, goal);
    let spot = |p: Vec2| (p - eye) * Vec2::new(1.0, -1.0) / shown + 0.5;
    let there = Rect::from_corners(spot(people.min), spot(people.max));
    let free = there.intersect(room).size();
    Shot {
        canvas: *canvas,
        above,
        side,
        eye,
        zoom,
        covered,
        seen: free.element_product() / there.size().element_product(),
        night: false,
    }
}

/// The camera shows what the opening words tell about. Then it keeps a little ahead of the hero, and leans in when
/// people talk.
pub(super) fn frame_scene(
    footing: Footing,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    cast: Option<Res<Cast>>,
    mut dialogue: ResMut<RunDialogue>,
    state: Res<State<AppState>>,
    canvas: Res<Canvas>,
    free: Query<&SetFree>,
    mut cameras: Query<&mut PlaceCamera>,
) {
    let (Some(run), Some(scene), Some(place)) = (run, scene, footing.place()) else {
        return;
    };
    let (Some(at), AppState::RunScene) = (scene.at, state.get()) else {
        return;
    };
    let frame = place.frame;
    let on = |p: Vec2| frame.centre + frame.right * p.x + frame.up * p.y;
    let covered = dialogue_ui::covered(&canvas);
    let camp = Camp::of(&run, &scene, &dialogue, place);
    let night = camp.as_ref().is_some_and(|camp| camp.chosen.is_some());
    let above = Above::now(&canvas, &dialogue);
    let holds = |shot: Shot| shot.canvas == *canvas && shot.above == above && shot.night == night;
    if dialogue.active && !dialogue.shot.is_some_and(holds) {
        const NEAR: f32 = 2.6;
        // a creature that comes free is seen up to where it looks back
        let freed = free.iter().flat_map(|it| it.last_seen(place));
        let party: Vec<Vec2> = cast.iter().flat_map(|cast| cast.party()).collect();
        let (mut pair, others): (Vec<Vec2>, Vec<Vec2>) = if let Some(camp) = &camp {
            let mut seats = camp.spots.iter().map(|spot| spot.seat.at);
            let pair = seats.next().into_iter().chain([camp.fire]).collect();
            (pair, seats.take(party.len()).collect())
        } else {
            let pair = std::iter::once(scene.stands().unwrap_or(at)).chain(scene.partner());
            let near = party.into_iter().filter(|p| p.distance(at) < NEAR);
            (pair.collect(), near.collect())
        };
        pair.extend(freed);
        dialogue.shot = Some(Shot {
            night,
            ..shot(place, &pair, &others, &canvas, &dialogue)
        });
    }
    let told = dialogue.opens && dialogue.page().is_some_and(|page| page.who.is_none());
    for mut camera in &mut cameras {
        camera.glide = view::GLIDE;
        if !scene.intro_shown || dialogue.active && told {
            let sight = &stage_at(run.chapter, run.stage).sight;
            let away = Vec2::new(sight.at.0.into(), sight.at.1.into()) / 100.0 - 0.5;
            let aspect = canvas.0.x / canvas.0.y;
            let zoom = sight.zoom.max(view::farthest(frame.size, aspect, covered));
            let shown = view::height_of(aspect) / zoom;
            // to the middle of what the words leave free
            let below = Vec2::Y * covered / 2.0 * shown;
            camera.target = on(away * frame.size * Vec2::new(1.0, -1.0) - below);
            (camera.zoom, camera.covered) = (zoom, covered);
            continue;
        }
        if let Some(shot) = dialogue.shot.filter(|_| dialogue.active) {
            camera.target = on(shot.eye);
            (camera.zoom, camera.covered) = (shot.zoom, shot.covered);
            // it leans in to a talk, and only shifts a little when answers come
            if dialogue.opens || dialogue.idx > 0 {
                camera.glide = 0.7;
            }
            continue;
        }
        // at the hero's height: what lies ahead of him may be deep water
        let ahead = world::world(scene.velocity * 0.28, 0.9);
        camera.target = place.stand(at) + ahead;
        (camera.zoom, camera.covered) = (1.0, 0.0);
    }
}

#[cfg(test)]
#[path = "staging_tests.rs"]
mod tests;
