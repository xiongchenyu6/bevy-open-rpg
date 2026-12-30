//! Where in the location a fight takes place: open ground close to where the two met, with something to look at
//! behind them.

use bevy::prelude::*;

use super::{
    acts::strike_from,
    arena::PX,
    formation::{Body, Formation, Shape, body_of},
    stature,
};
use crate::game::{
    journey::Companion,
    roguelike::cast::companion_model,
    world::{
        Person, Place, map_of,
        painting::{Scenery, picture_height},
        view,
    },
};

/// Where everyone stands in the location.
#[derive(Debug)]
pub(super) struct Posts {
    pub hero: Vec2,
    pub foe: Vec2,
    pub allies: Vec<(Companion, Vec2)>,
    /// Whether they walk there from where the two met.
    pub afoot: bool,
}

/// Metres that people gladly walk to a fight.
const STROLL: f32 = 6.0;

/// Nobody runs across the whole place to a fight, or through a wall.
fn walkable(place: &Place, from: Vec2, to: Vec2) -> bool {
    from.distance(to) < STROLL + 0.1 && place.ground.clear_line(from, to, 0.2)
}

/// What the painting shows at a point of the picture.
#[derive(Clone, Copy, Debug)]
pub(super) struct Painted {
    /// Metres above the zero level.
    pub height: f32,
    pub water: bool,
}

/// Reads the painting at points of the picture, in metres from its middle.
pub(super) fn painted<'a>(
    scenery: &Scenery,
    images: &'a Assets<Image>,
    place: &'a Place,
) -> impl Fn(Vec2) -> Option<Painted> + 'a {
    let heights = images.get(&scenery.height);
    move |at| read(heights?, place, at)
}

fn read(heights: &Image, place: &Place, at: Vec2) -> Option<Painted> {
    let part = Vec2::new(
        0.5 + at.x / place.frame.size.x,
        0.5 - at.y / place.frame.size.y,
    );
    let pixel = (part * heights.size().as_vec2()).as_ivec2();
    if pixel.min_element() < 0 {
        return None;
    }
    let colour = heights.get_color_at(pixel.x as u32, pixel.y as u32).ok()?;
    Some(Painted {
        height: picture_height(colour),
        water: colour.to_linear().blue > 0.25,
    })
}

/// Where someone's feet are in the picture, in metres.
pub(super) fn picture_of(place: &Place, at: Vec2) -> Vec2 {
    place.frame.plane(place.stand(at))
}

/// The point at a flat offset from another one, if the ground went on there at the same height.
fn level(place: &Place, from: Vec2, flat: Vec2) -> Vec2 {
    let plane = picture_of(place, from) + flat / PX;
    map_of(place.frame.at_height(plane, place.ground.height(from)))
}

/// Ground point at a flat offset from another one. There is none where the ground breaks off.
fn beside(place: &Place, from: Vec2, flat: Vec2) -> Option<Vec2> {
    let plane = picture_of(place, from) + flat / PX;
    let mut spot = from;
    for _ in 0..8 {
        spot = map_of(place.frame.at_height(plane, place.ground.height(spot)));
    }
    (picture_of(place, spot).distance(plane) < 0.05).then_some(spot)
}

/// Whether someone who stands here would be in front of someone there, or in their way.
pub(super) fn crowds(place: &Place, here: Vec2, there: Vec2) -> bool {
    let apart = (picture_of(place, here) - picture_of(place, there)).abs();
    apart.x < 0.9 && apart.y < 1.4
}

/// How much there is to look at at a point of the picture for someone whose feet are at the height `ground`, 0..1.
/// What stands there counts, a hall, trees, a gate, and as much what the water mirrors of it; bare water and what
/// lies deep below count for less, and bare ground for nothing.
fn worth(
    place: &Place,
    at: Vec2,
    ground: f32,
    painted: &impl Fn(Vec2) -> Option<Painted>,
) -> Option<f32> {
    let seen = painted(at)?;
    let stands = |rise: f32| ((rise - 0.5) / 1.5).clamp(0.0, 1.0);
    let rise = seen.height - ground;
    if !seen.water {
        return Some(stands(rise).max(if rise < -1.5 { 0.4 } else { 0.0 }));
    }
    // it shows a thing as far below the shore as it stands above it
    let mirrored = (1..=16).filter_map(|step| {
        let above = step as f32 * 0.5;
        let rise = painted(at + Vec2::Y * above)?.height - seen.height;
        ((2.0 * rise * place.frame.up.y - above).abs() < 0.4).then(|| stands(rise))
    });
    Some(mirrored.fold(0.4, f32::max))
}

/// How much there is to look at above everyone's heads, 0..1. The first of it is worth most: with this share of the
/// picture filled, two thirds of what can be had are there.
const GOOD: f32 = 0.2;

fn view_from(
    place: &Place,
    hero: Vec2,
    backdrop: &[Vec2],
    good: f32,
    painted: &impl Fn(Vec2) -> Option<Painted>,
) -> f32 {
    let (feet, ground) = (picture_of(place, hero), place.ground.height(hero));
    let sum: f32 = backdrop
        .iter()
        .filter_map(|p| worth(place, feet + *p / PX, ground, painted))
        .sum();
    1.0 - (-sum / backdrop.len().max(1) as f32 / good).exp()
}

/// Share of somebody that the painting is in front of, 0..1: of a rounded shape as large as they are, upright on
/// `spot`. Wings reach into its corners, so it is fuller than an oval; but towards its sides and its top there is
/// less of them than in the middle and at the feet.
fn hidden(place: &Place, spot: Vec2, body: Body, covered: &impl Fn(Vec3) -> bool) -> f32 {
    /// Metres. A lamp post is a hand's breadth wide and must not slip through.
    const STEP: f32 = 0.1;
    /// Arms and wings reach back from the feet as well: this much of their height they are lower than an upright
    /// board that is drawn at the same spot.
    const LEAN: f32 = 0.15;
    let (frame, feet) = (&place.frame, place.stand(spot));
    let nearer = Vec3::new(-frame.view.x, 0.0, -frame.view.z).normalize();
    // wings and what somebody lifts reach higher than the head
    let top = body.up * 1.15;
    let half = Vec2::new(body.left + body.right, top + body.down) * 0.5 / PX;
    let middle = Vec2::new(body.right - body.left, top - body.down) * 0.5 / PX;
    let steps = (half / STEP).ceil().as_ivec2();
    let (mut all, mut gone) = (0.0, 0.0);
    for x in -steps.x..=steps.x {
        for y in -steps.y..=steps.y {
            let part = IVec2::new(x, y).as_vec2() / steps.as_vec2();
            let rim = (part * part * part).abs();
            if rim.element_sum() >= 1.0 {
                continue;
            }
            let much = 1.0 - rim.x - if part.y > 0.0 { rim.y } else { 0.0 };
            // what is drawn above the feet stands over them, what is drawn below them lies nearer to the viewer
            let at = middle + part * half;
            let from_feet = if at.y > 0.0 {
                (Vec3::Y - frame.view * (LEAN / frame.view.y)) * (at.y / frame.up.y)
            } else {
                nearer * (at.y / frame.view.y)
            };
            all += much;
            if covered(feet + frame.right * at.x + from_feet) {
                gone += much;
            }
        }
    }
    gone / all
}

/// Finds room for the fight near where the two met: open ground, nothing painted in front of anyone, everyone
/// where the formation wants them on the screen, and something to look at behind them.
pub(super) fn find(
    place: &Place,
    near: Vec2,
    person: &Person,
    formation: &Formation,
    covered: impl Fn(Vec3) -> bool,
    painted: impl Fn(Vec2) -> Option<Painted>,
) -> Posts {
    /// Metres between two rings around the meeting place, near it and far from it.
    const RINGS: (f32, f32) = (0.4, 0.8);
    /// Every metre further than a stroll counts for more than two.
    const FURTHER: f32 = 2.5;
    const FURTHEST: f32 = 18.0;
    /// Metres that the best view is worth.
    const WORTH: f32 = 14.0;
    /// Metres they would walk rather than have somebody hidden, and rather than have more of them hidden than can
    /// be borne: of who waits, and of who strikes.
    const HIDDEN: f32 = 200.0;
    const LOST: f32 = 2000.0;
    const BORNE: (f32, f32) = (0.04, 0.12);
    /// The same for every metre that the camera would have to leave the painting.
    const BEYOND: f32 = 400.0;
    /// And for every metre that a companion stands beside their place, and how much of that can be borne.
    const ASIDE: (f32, f32) = (8.0, 0.1);
    let open = |p: Vec2, r: f32| place.ground.fits(p, r);
    let shape = Shape::of(&formation.canvas);
    let hidden = |spot: Vec2, model: &str| hidden(place, spot, body_of(model, shape), &covered);
    let ghost = |spot: Vec2, model: &str, borne: f32| {
        let share = hidden(spot, model);
        share * HIDDEN + (share - borne).max(0.0) * LOST
    };
    // a companion whose place is not free stands as close to it as the ground of the others reaches, and how far
    // that is in the picture
    let beside_him = |hero: Vec2, offset: Vec2| {
        if let Some(spot) = beside(place, hero, offset).filter(|spot| open(*spot, 0.25)) {
            return (spot, 0.0);
        }
        let near = level(place, hero, offset);
        let free = place.ground.nearest_open(near, 0.25).unwrap_or(hero);
        let away = picture_of(place, free) - picture_of(place, hero) - offset / PX;
        (free, away.length())
    };
    let room = view::room(place.frame.size, formation.half_view());
    let (model, girth) = (person.model, person.girth);
    let backdrop = formation.backdrop(model);
    // where one sees more of the place, more of it has to be filled
    let good = GOOD * stature(model);
    let mut best = (f32::MAX, near, level(place, near, formation.foe));
    let mut ring: f32 = 0.0;
    while ring <= FURTHEST {
        // no view can make up for more than it is worth
        let way = ring + (ring - STROLL).max(0.0) * (FURTHER - 1.0) - WORTH;
        if best.0 <= way {
            break;
        }
        let steps = 1 + (ring * 12.5) as usize;
        for step in 0..steps {
            let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
            let hero = near + Vec2::from_angle(angle) * ring;
            let foe = beside(place, hero, formation.foe);
            let Some(foe) = foe.filter(|foe| open(hero, 0.3) && open(*foe, girth.min(0.7))) else {
                continue;
            };
            let mut cost = way;
            // where the camera cannot follow, someone would stand behind the interface
            let centre = picture_of(place, hero) + formation.centre() / PX;
            cost += (centre.abs() - room).max(Vec2::ZERO).length() * BEYOND;
            cost += (place.ground.height(hero) - place.ground.height(foe)).abs() * 4.0;
            if !place.ground.clear_line(hero, foe, 0.2) {
                cost += 6.0;
            }
            if !place.ground.clear_line(near, hero, 0.2) {
                cost += 4.0;
            }
            if cost >= best.0 {
                continue;
            }
            cost += ghost(hero, "hero", BORNE.0) + ghost(foe, model, BORNE.0);
            for (who, offset) in &formation.allies {
                if cost >= best.0 {
                    break;
                }
                let (spot, aside) = beside_him(hero, *offset);
                cost += aside * ASIDE.0 + (aside - ASIDE.1).max(0.0) * LOST;
                cost += ghost(spot, companion_model(*who), BORNE.0);
            }
            if cost >= best.0 {
                continue;
            }
            // where the two strike from, and what is between them
            let (his, its) = strike_from(hero, foe, person);
            cost += ghost(his, "hero", BORNE.1) + ghost(its, model, BORNE.1);
            for i in 1..8 {
                let spot = hero.lerp(foe, i as f32 / 8.0);
                cost += hidden(spot, "hero") * 2.0;
                if !open(spot, 0.3) {
                    cost += 0.6;
                }
            }
            if cost < best.0 {
                cost += WORTH * (1.0 - view_from(place, hero, &backdrop, good, &painted));
            }
            if cost < best.0 {
                best = (cost, hero, foe);
            }
        }
        ring += if ring < STROLL { RINGS.0 } else { RINGS.1 };
    }
    let (_, hero, foe) = best;
    Posts {
        hero,
        foe,
        allies: formation
            .allies
            .iter()
            .map(|(who, offset)| (*who, beside_him(hero, *offset).0))
            .collect(),
        afoot: walkable(place, near, hero),
    }
}

#[cfg(test)]
#[path = "posts_tests.rs"]
mod tests;
