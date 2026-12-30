//! How a stage is played to the audience: the camera is a little ahead of the hero on the road, and on the people
//! while they talk, in the room that the words, the portrait and the answers leave them. At a fire they sit down.

use bevy::prelude::*;

use super::super::{
    journey::Companion,
    state::AppState,
    ui::Canvas,
    world::{self, Place, PlaceCamera, map_of, view},
};
use super::{
    RunCampTactic, RunState,
    cast::{Cast, SetFree},
    dialogue_ui::{self, Above},
    event::{DialogueSource, RunDialogue},
    scene::{Footing, RunSceneState},
    stages::stage_at,
};

/// A night at a fire: everybody sits around it, and then does what was chosen.
pub(super) struct Camp {
    pub fire: Vec2,
    /// Where the hero sits.
    pub seat: Vec2,
    chosen: Option<RunCampTactic>,
}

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
        let seat = scene.partner()?;
        Some(Self {
            fire: Self::fire_at(place, seat),
            seat,
            chosen: run.active_camp_tactic.filter(|_| dialogue.resolved),
        })
    }

    /// The painted fire that belongs to a seat.
    fn fire_at(place: &Place, seat: Vec2) -> Vec2 {
        let near = place.fires_at(seat).filter(|f| f.distance(seat) < 3.0);
        near.min_by(|a, b| a.distance(seat).total_cmp(&b.distance(seat)))
            .unwrap_or(seat)
    }

    /// Seats for `party` around the fire: open ground as high as the hero's, clear of the others who are there, and
    /// where the audience sees them. The sword sister has the fire between herself and the hero.
    pub fn seats(
        &self,
        place: &Place,
        others: &[Vec2],
        party: &[Companion],
        is_seen: impl Fn(Vec2) -> bool,
    ) -> Vec<Vec2> {
        const FAR: [f32; 3] = [1.4, 1.9, 2.4];
        let behind = map_of(place.frame.view).normalize_or(Vec2::Y);
        let mut taken = vec![self.seat];
        taken.extend(others);
        let across = (self.fire - self.seat).normalize_or(behind);
        let level = place.ground.height(self.seat);
        let mut seats = Vec::new();
        for who in party {
            let worth = |seat: &Vec2| {
                let crowd = taken.iter().map(|other| other.distance(*seat));
                let alone = crowd.fold(1.6, f32::min);
                let out = (*seat - self.fire).normalize_or_zero();
                let faces = if *who == Companion::SwordSister {
                    out.dot(across)
                } else {
                    0.0
                };
                let hidden = if is_seen(*seat) { 0.0 } else { 9.0 };
                let far = seat.distance(self.fire) * 0.5;
                alone * 2.0 + out.dot(behind) * 0.5 + faces - far - hidden
            };
            let at = |turn: i32| Vec2::from_angle(turn as f32 * 0.36).rotate(behind);
            let rings = FAR
                .iter()
                .flat_map(|far| (-7..=7).map(move |turn| self.fire + at(turn) * *far));
            let cool = |p: Vec2| place.fires_at(p).all(|fire| fire.distance(p) > 0.9);
            let even = |p: Vec2| (place.ground.height(p) - level).abs() < 0.4;
            let open = rings.filter(|p| place.ground.fits(*p, 0.3) && even(*p) && cool(*p));
            let seat = open.max_by(|a, b| worth(a).total_cmp(&worth(b)));
            let seat = seat.unwrap_or(self.seat);
            taken.push(seat);
            seats.push(seat);
        }
        seats
    }

    /// Where they look from there.
    pub fn looks_at(&self, hero: Vec2, who: Companion) -> Vec2 {
        match (self.chosen, who) {
            (Some(RunCampTactic::LingerWard), Companion::Linger) => hero,
            _ => self.fire,
        }
    }

    /// What the hero or a companion does.
    pub fn does(&self, who: Option<Companion>) -> &'static str {
        use Companion::*;
        use RunCampTactic::*;
        match (self.chosen, who) {
            (Some(Breath), _) | (Some(SpiritFocus), None | Some(Linger | SwordSister)) => {
                "meditate"
            }
            (Some(SpiritFocus), Some(SpiritWitch)) => "drum",
            (Some(SwordGuard), None) => "slash_combo",
            (Some(SwordGuard), Some(SwordSister)) => "sword_ready",
            (Some(LingerWard), Some(Linger)) => "cast_hold",
            _ => "sit",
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
        let fire = camp.as_ref().map(|camp| camp.fire);
        let pair = std::iter::once(scene.stands().unwrap_or(at)).chain(scene.partner());
        let pair = pair.chain(fire).chain(freed);
        let pair: Vec<Vec2> = pair.collect();
        let others: Vec<Vec2> = match (&camp, &cast) {
            (Some(_), Some(cast)) => cast.seats.clone(),
            (None, Some(cast)) => cast.party().filter(|p| p.distance(at) < NEAR).collect(),
            (_, None) => Vec::new(),
        };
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
