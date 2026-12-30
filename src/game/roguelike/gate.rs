//! The last gate. When the last of them has fallen, the four go up to it and push it shut while that is told.
//!
//! One clock moves the leaves, the people, the light and the camera. The pages of the talk let it run, each up to its
//! own moment, so that nobody pushes before it is told, and whoever reads fast misses nothing.

use bevy::prelude::*;

use super::super::{
    journey::Companion,
    ui::Canvas,
    world::{
        Motion, Place, PlaceCamera, map_of,
        painting::{Quench, Scenery},
        people, view,
    },
};
use super::{
    CHAPTER_COUNT, RunState,
    cast::{Cast, HERO, OnStage, ROBED},
    dialogue_ui,
    event::RunDialogue,
    scene::Happening,
};

// Moments of the clock, in seconds. First the leaves come by themselves, as soon as the ink is off the stage.
const COMES: f32 = 0.7;
const STALLS: f32 = 3.0;
/// The four step up to it.
const STEPS_UP: f32 = 1.6;
/// They push, and each time it gives a little. Then only a crack is left.
const PUSH: f32 = 3.4;
const HEAVES: usize = 4;
const HEAVE: f32 = 0.9;
const CRACK: f32 = PUSH + HEAVES as f32 * HEAVE;
/// Nobody answers. They push once more, and it is shut.
const LAST: f32 = CRACK + 0.9;
const SHUT: f32 = LAST + 1.25;
/// They let go, and turn to each other.
const TURN: f32 = SHUT + 1.0;
const END: f32 = TURN + 2.0;

/// Up to when each page of the talk lets the clock run. A painting lies over the first three.
const UNTIL: [f32; 7] = [0.0, 0.0, 0.0, CRACK, CRACK, TURN, END];

/// Where the leaves meet, in metres to the right of the middle of the painting and away from the viewer.
const FOOT: Vec2 = Vec2::new(0.0, 12.18);
/// Metres a second that the feet of somebody who pushes go.
const PUSHES: f32 = 0.24;

struct Stand {
    /// Nobody is the hero.
    who: Option<Companion>,
    /// Metres to the right of the crack and back from the leaves, as long as they only look.
    waits: Vec2,
    /// Metres to the right of the crack where they push, and how far they turn towards it.
    pushes: f32,
    turned: f32,
    /// How far they turn to the one they look at when it is shut: 0 stays with the gate, 1 all the way.
    turns: f32,
}

/// The hero and Ling'er have the last of the light between them.
const STANDS: [Stand; 4] = [
    Stand {
        who: None,
        waits: Vec2::new(-0.42, 1.95),
        pushes: -0.30,
        turned: -0.12,
        turns: 0.8,
    },
    Stand {
        who: Some(Companion::Linger),
        waits: Vec2::new(0.17, 1.80),
        pushes: 0.28,
        turned: 0.12,
        turns: 0.8,
    },
    Stand {
        who: Some(Companion::SwordSister),
        waits: Vec2::new(-1.00, 2.35),
        pushes: -0.87,
        turned: -0.40,
        turns: 0.35,
    },
    Stand {
        who: Some(Companion::SpiritWitch),
        waits: Vec2::new(-1.45, 2.80),
        pushes: -1.43,
        turned: -0.55,
        turns: 0.0,
    },
];

/// From 0 to 1 between two moments, setting off and stopping gently.
fn eased(clock: f32, from: f32, to: f32) -> f32 {
    let x = ((clock - from) / (to - from)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How many times they have pushed, the last push not counted.
fn heaves(clock: f32) -> f32 {
    let starts = (0..HEAVES).map(|n| PUSH + n as f32 * HEAVE);
    starts.map(|from| eased(clock, from, from + 0.6)).sum()
}

/// The last push gets faster until stone meets stone.
fn last_push(clock: f32) -> f32 {
    ((clock - LAST) / (SHUT - LAST)).clamp(0.0, 1.0).powi(2)
}

/// How far the gate is shut.
fn shut(clock: f32) -> f32 {
    0.08 + 0.54 * eased(clock, COMES, STALLS)
        + 0.31 * heaves(clock) / HEAVES as f32
        + 0.07 * last_push(clock)
}

/// How far from the leaves they are who push, in metres: an arm's length at last.
fn away(clock: f32) -> f32 {
    0.95 - 0.25 * heaves(clock) / HEAVES as f32 - 0.10 * last_push(clock)
}

/// The talk after the last fight.
fn is_told(run: &RunState, dialogue: &RunDialogue) -> bool {
    dialogue.active && dialogue.reward_after && run.chapter + 1 == CHAPTER_COUNT
}

/// A point of the map by metres to the right of the middle of the painting and away from the viewer.
fn spot(place: &Place, p: Vec2) -> Vec2 {
    map_of(place.frame.right) * p.x + ahead(place) * p.y
}

/// The way into the picture, on the map.
fn ahead(place: &Place) -> Vec2 {
    map_of(place.frame.view).normalize_or(Vec2::Y)
}

impl Stand {
    fn at(&self, place: &Place, clock: f32) -> Vec2 {
        let gate = Vec2::new(self.pushes, away(clock));
        let at = self.waits.lerp(gate, eased(clock, STEPS_UP, PUSH));
        spot(place, FOOT + at * Vec2::new(1.0, -1.0))
    }

    /// Which way they look. When it is shut the hero turns to Ling'er, and everybody else more or less to him.
    fn looks(&self, place: &Place, clock: f32) -> f32 {
        let leans = eased(clock, PUSH - 0.4, PUSH) * (1.0 - eased(clock, SHUT + 0.3, TURN));
        let looks = ahead(place).to_angle() + self.turned * leans;
        let friend = &STANDS[usize::from(self.who.is_none())];
        let friend = friend.at(place, clock) - self.at(place, clock);
        // one after the other
        let from = TURN + 0.6 * self.pushes.abs();
        let round = Vec2::from_angle(looks).angle_to(friend) * eased(clock, from, from + 1.0);
        looks + round * self.turns
    }
}

/// What they do, and how fast. `t` goes on while the clock waits for the reader.
fn does(who: Option<Companion>, clock: f32, speed: f32, t: f32) -> (&'static str, f32) {
    if (PUSH - 0.2..SHUT + 0.3).contains(&clock) {
        // while it does not give they sway against it
        let sway = 0.3 * (t * 2.6).sin() * f32::from(speed < 0.02);
        return ("push", speed / PUSHES + sway);
    }
    if who == Some(Companion::Linger) && clock < STEPS_UP {
        return ("cast_hold", 1.0);
    }
    let gait = if who.is_some() { ROBED } else { HERO };
    gait.at(speed)
}

/// What the camera shows of the picture: first the whole gate and who stands before it, at last the crack and the four.
fn shown(clock: f32) -> Rect {
    const WHOLE: Rect = Rect {
        min: Vec2::new(-4.9, 5.7),
        max: Vec2::new(4.9, 14.4),
    };
    const NEAR: Rect = Rect {
        min: Vec2::new(-3.6, 5.7),
        max: Vec2::new(3.2, 12.2),
    };
    let closer = eased(clock, COMES, SHUT);
    Rect {
        min: WHOLE.min.lerp(NEAR.min, closer),
        max: WHOLE.max.lerp(NEAR.max, closer),
    }
}

/// The light that goes with the gate.
#[derive(Component)]
pub(super) struct LastLight;

/// Moves everything as far as it has been told.
#[allow(clippy::too_many_arguments)]
pub(super) fn close(
    time: Res<Time>,
    mut commands: Commands,
    run: Option<Res<RunState>>,
    dialogue: Res<RunDialogue>,
    scenery: Option<ResMut<Scenery>>,
    places: Res<Assets<Place>>,
    cast: Option<Res<Cast>>,
    canvas: Res<Canvas>,
    mut clock: Local<f32>,
    mut people: Query<(&mut Transform, &mut Motion)>,
    mut cameras: Query<&mut PlaceCamera>,
    mut lights: Query<&mut Quench, With<LastLight>>,
    mut happenings: MessageWriter<Happening>,
) {
    let (Some(run), Some(mut scenery), Some(cast)) = (run, scenery, cast) else {
        return;
    };
    let Some(place) = places.get(&scenery.place) else {
        return;
    };
    if cast.is_added() {
        *clock = 0.0;
    }
    let told = is_told(&run, &dialogue);
    if !told && *clock == 0.0 {
        return;
    }
    let before = *clock;
    let dt = time.delta_secs();
    if told {
        let page = dialogue.idx.min(UNTIL.len() - 1);
        // who reads ahead does not leave the gate behind
        let late = page > 0 && before < UNTIL[page - 1];
        *clock = (before + dt * if late { 3.0 } else { 1.0 }).min(UNTIL[page].max(before));
    }
    let clock = *clock;
    let passed = |moment: f32| before < moment && clock >= moment;
    if passed(COMES) {
        happenings.write(Happening::GateComes);
    }
    if (0..HEAVES).any(|n| passed(PUSH + n as f32 * HEAVE)) {
        happenings.write(Happening::GateGives);
    }
    if passed(LAST) {
        happenings.write(Happening::GateShuts);
    }

    scenery.later = shut(clock);
    if let Ok(mut light) = lights.single_mut() {
        light.amount = 0.5 * scenery.later;
    } else {
        let at = place.stand(spot(place, FOOT));
        let quench = Quench {
            reach: 9.0,
            amount: 0.0,
        };
        commands.spawn((OnStage, LastLight, quench, Transform::from_translation(at)));
    }

    for stand in &STANDS {
        let body = stand
            .who
            .map_or(Some(cast.hero()), |who| cast.companion(who));
        let Some(Ok((mut transform, mut motion))) = body.map(|body| people.get_mut(body)) else {
            continue;
        };
        let at = stand.at(place, clock);
        let speed = at.distance(stand.at(place, before)) / dt.max(1e-4);
        transform.translation = place.stand(at);
        transform.rotation = people::turned(stand.looks(place, clock));
        let t = time.elapsed_secs() + stand.pushes;
        (motion.idle, motion.pace) = does(stand.who, clock, speed, t);
    }

    let covered = dialogue_ui::covered(&canvas);
    let aspect = canvas.0.x / canvas.0.y;
    let seen = shown(clock);
    let free = dialogue_ui::above(&canvas) / canvas.0.y;
    let whole = Vec2::new(aspect, 1.0) * view::height_of(aspect);
    let far = view::farthest(place.frame.size, aspect, covered);
    let zoom = (whole * Vec2::new(1.0, free) / seen.size())
        .min_element()
        .max(far);
    // in the middle of what the ink leaves free
    let middle = seen.center() - Vec2::Y * (1.0 - free) / 2.0 * whole.y / zoom;
    let since = clock - SHUT;
    let jolt = if since > 0.0 {
        0.07 * (-7.0 * since).exp() * (32.0 * since).cos()
    } else {
        0.0
    };
    let frame = place.frame;
    for mut camera in &mut cameras {
        camera.target = frame.centre + frame.right * middle.x + frame.up * middle.y;
        (camera.zoom, camera.covered) = (zoom, covered);
        camera.glide = 0.6;
        camera.shake = Vec2::Y * jolt;
    }
}

#[cfg(test)]
mod tests {
    use super::super::{CHAPTER_CLEAR_REWARDS, page};
    use super::*;

    const STEP: f32 = 1.0 / 30.0;

    fn moments() -> impl Iterator<Item = f32> {
        (0..=(END / STEP) as usize).map(|i| i as f32 * STEP)
    }

    #[test]
    fn it_shuts_while_that_is_told() {
        let clear = &CHAPTER_CLEAR_REWARDS[CHAPTER_COUNT - 1];
        let mut pages = page::pages(clear.after);
        pages.push(page::Page::new(clear.line));
        assert_eq!(pages.len(), UNTIL.len());
        for (page, until) in pages.iter().zip(UNTIL) {
            // nothing moves behind a painting
            assert_eq!(page.plate.is_some(), until == 0.0, "{}", page.text);
        }
        let shut_after = |words: &str| {
            let page = pages.iter().position(|page| page.text.contains(words));
            shut(UNTIL[page.expect(words)])
        };
        let crack = shut_after("只剩一道缝");
        assert!((0.9..0.97).contains(&crack), "{crack}");
        assert_eq!(shut_after("灶上留了什么菜"), crack);
        assert!(shut_after("最后一道缝推上了") > 0.9999);
    }

    #[test]
    fn it_never_opens_again_and_nobody_steps_back() {
        for clock in moments() {
            assert!(shut(clock + STEP) >= shut(clock) - 1e-6, "{clock}");
            assert!(away(clock + STEP) <= away(clock) + 1e-6, "{clock}");
        }
    }

    #[test]
    fn the_four_stand_on_the_stones_and_not_in_each_other() {
        let place = Place::shipped("final_pool");
        for clock in moments() {
            let at = STANDS.each_ref().map(|stand| stand.at(&place, clock));
            for (i, p) in at.iter().enumerate() {
                assert!(place.ground.fits(*p, 0.06), "{i} at {p} after {clock}");
                let near = at[..i].iter().map(|other| other.distance(*p));
                assert!(near.fold(9.0, f32::min) > 0.5, "{i} after {clock}");
            }
        }
    }

    #[test]
    fn nobody_pushes_before_the_leaves_are_within_reach() {
        let wide = 0.3115 * 0.25 * 48.0;
        for clock in moments().filter(|clock| does(None, *clock, 0.0, 0.0).0 == "push") {
            let gap = (1.0 - shut(clock)) * wide;
            let farthest = STANDS.iter().map(|stand| stand.pushes.abs());
            assert!(gap < farthest.fold(0.0, f32::max) + 0.2, "{clock}: {gap}");
        }
    }
}
