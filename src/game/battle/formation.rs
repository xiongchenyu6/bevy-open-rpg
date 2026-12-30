//! Where everyone stands in a fight, and how close the camera is, for every shape of screen.
//!
//! Distances are in picture units: 155 to a metre across the picture, y up the screen, measured from the
//! hero's feet. A person is about 200 of them tall. All of it is worked out from the room that the interface
//! leaves free, so that nobody ever stands behind it.

use bevy::prelude::*;

use super::stature;
pub(super) use super::ui::layout::Shape;
use super::ui::{
    intent,
    layout::{MOST, art_layout, layout, meet, nearest_free},
};
use crate::game::{journey::Companion, roguelike::cast, ui::Canvas, vfx::canvas, world::view};

/// Picture units that a metre of height takes.
pub(super) const RISE: f32 = super::arena::PX * canvas::COS;

/// What someone who stands ready takes of the picture, from the point they stand on: to both sides, up to
/// the head, down to the nearest foot. Wings may reach higher.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Body {
    pub left: f32,
    pub right: f32,
    pub up: f32,
    pub down: f32,
}

/// Measured in captures: seen from the side on wide screens, from behind or in front on upright ones.
pub(super) fn body_of(model: &str, shape: Shape) -> Body {
    let (side, end) = match model {
        "hero" => ([99, 89, 209, 25], [90, 79, 207, 33]),
        "yueheng" => ([54, 48, 228, 21], [40, 68, 232, 16]),
        "linger" => ([65, 62, 227, 26], [56, 39, 226, 34]),
        "nanyao" => ([50, 67, 235, 21], [50, 87, 255, 16]),
        "water_serpent" => ([131, 127, 243, 88], [109, 130, 223, 84]),
        "stone_guardian" => ([71, 90, 237, 24], [59, 76, 246, 37]),
        "cave_bat" => ([163, 164, 246, 0], [178, 175, 228, 0]),
        "fire_wisp" => ([56, 53, 199, 14], [57, 54, 200, 23]),
        "thunder_roc" => ([132, 197, 263, 68], [202, 213, 250, 58]),
        "blood_mantis" => ([173, 119, 247, 40], [120, 113, 229, 40]),
        "shadow_swordsman" => ([171, 87, 209, 18], [118, 79, 223, 48]),
        "moss_turtle" => ([146, 133, 240, 89], [136, 111, 242, 82]),
        "lotus_spirit" => ([46, 68, 272, 0], [56, 69, 272, 0]),
        "mountain_fiend" => ([82, 93, 261, 23], [65, 81, 267, 41]),
        "moon_wraith" => ([43, 88, 268, 0], [77, 90, 260, 0]),
        "river_demon" => ([140, 254, 325, 92], [149, 196, 297, 72]),
        "miasma_root" => ([67, 87, 244, 29], [50, 74, 252, 43]),
        "mirror_minister" => ([47, 51, 277, 0], [52, 60, 272, 0]),
        "thunder_qilin" => ([178, 153, 224, 63], [104, 96, 246, 68]),
        "dream_eclipse" => ([151, 76, 376, 55], [77, 66, 374, 61]),
        _ => ([80, 80, 240, 32], [80, 80, 240, 32]),
    };
    let [left, right, up, down] = match shape {
        Shape::Tall => end,
        _ => side,
    }
    .map(|n| n as f32);
    Body {
        left,
        right,
        up,
        down,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Formation {
    pub canvas: Canvas,
    /// The foe's feet.
    pub foe: Vec2,
    pub allies: Vec<(Companion, Vec2)>,
    /// Interface units to a picture unit.
    pub scale: f32,
    /// The hero's feet on the screen, in interface units from the upper left corner.
    pub hero: Vec2,
}

impl Body {
    /// What it takes of the screen where the feet are at `feet`, `scale` interface units to a picture unit.
    pub fn on_screen(self, feet: Vec2, scale: f32) -> Rect {
        Rect::from_corners(
            feet + Vec2::new(-self.left, self.down) * scale,
            feet + Vec2::new(self.right, -self.up) * scale,
        )
    }
}

/// Where numbers rise from the head of someone who takes this of the screen, beside it on the side that the blow
/// comes from. There is room for two or three of them.
pub(super) fn rising(figure: Rect, side: f32) -> Rect {
    let head = Vec2::new(
        figure.center().x + side * figure.width() * 0.22,
        figure.min.y,
    );
    Rect::from_center_size(head - Vec2::Y * 18.0, Vec2::new(140.0, 110.0))
}

impl Formation {
    /// Where someone's feet are on the screen.
    fn spot(&self, at: Vec2) -> Vec2 {
        self.hero + Vec2::new(at.x, -at.y) * self.scale
    }

    /// What someone takes of the screen, with what they hold.
    fn figure(&self, model: &str, at: Vec2) -> Rect {
        body_of(model, Shape::of(&self.canvas)).on_screen(self.spot(at), self.scale)
    }

    /// Where a piece of this size hangs close to the head of the foe, who is so many metres above its place, and
    /// covers nobody and nothing: its middle, in picture units from that place, y down the screen. What hangs there
    /// while numbers rise leaves `room` for them.
    pub fn berth(&self, foe: &str, high: f32, size: Vec2, room: Option<Rect>) -> Vec2 {
        let place = self.free_at_head(foe, high, size, room);
        (place.unwrap_or(self.over_head(foe, high, size)) - self.spot(self.foe)) / self.scale
    }

    /// Metres that a foe rises to be out of the sword's reach, or less where the plates are in the way.
    pub fn headroom(&self, foe: &str) -> f32 {
        const OUT_OF_REACH: f32 = 0.6;
        let head = self.figure(foe, self.foe).min.y;
        let room = head - layout(&self.canvas).foe.max.y - AIR;
        (room / self.scale / RISE).clamp(0.0, OUT_OF_REACH)
    }

    /// What the foe takes of the screen so many metres above its place.
    fn aloft(&self, foe: &str, high: f32) -> Rect {
        self.figure(foe, self.foe + Vec2::Y * high * RISE)
    }

    fn over_head(&self, foe: &str, high: f32, size: Vec2) -> Vec2 {
        let head = self.aloft(foe, high).min.y;
        Vec2::new(self.spot(self.foe).x, head - size.y * 0.5 - 2.0)
    }

    /// Nothing that belongs to the foe's head lies above the plates.
    fn free_at_head(&self, foe: &str, high: f32, size: Vec2, kept: Option<Rect>) -> Option<Vec2> {
        let places = layout(&self.canvas);
        let mut room = Rect::from_corners(Vec2::ZERO, self.canvas.0).inflate(-AIR);
        room.min.y = places.foe.max.y;
        let allies = self
            .allies
            .iter()
            .map(|(who, at)| (cast::companion_model(*who), *at));
        let taken: Vec<Rect> = std::iter::once(("hero", Vec2::ZERO))
            .chain(allies)
            .map(|(model, at)| self.figure(model, at))
            .chain([self.aloft(foe, high)])
            .chain(places.parts())
            .chain(art_layout(&self.canvas, MOST).parts())
            .chain(kept)
            .collect();
        nearest_free(self.over_head(foe, high, size), size, room, &taken)
    }

    /// The free room between the two, for something large that nobody has to stand behind. Whoever writes there
    /// has to keep the news and the sign over the foe's head back meanwhile.
    pub fn between(&self, foe: &str) -> Rect {
        let (hero, other) = (self.figure("hero", Vec2::ZERO), self.figure(foe, self.foe));
        let places = layout(&self.canvas);
        let top = places.hero.max.y.max(places.foe.max.y) + AIR;
        if places.shape == Shape::Tall {
            let heads = self
                .allies
                .iter()
                .map(|(who, at)| self.figure(cast::companion_model(*who), *at).min.y)
                .fold(hero.min.y, f32::min);
            Rect::new(2.0 * AIR, top, other.min.x - AIR, heads - AIR)
        } else {
            let bottom = places.outlook.min.y - AIR;
            Rect::new(hero.max.x + AIR, top, other.min.x - AIR, bottom)
        }
    }

    /// The same once the foe lies on the ground: on an upright screen the whole width is free then.
    pub fn after(&self, foe: &str) -> Rect {
        let room = self.between(foe);
        match Shape::of(&self.canvas) {
            Shape::Tall => Rect {
                max: room.max.with_x(self.canvas.0.x - 2.0 * AIR),
                ..room
            },
            _ => room,
        }
    }

    /// Points where one sees the place above the party's heads, in picture units from the hero's feet: neither
    /// the plates nor the foe is in front of them.
    pub fn backdrop(&self, foe: &str) -> Vec<Vec2> {
        const STEP: f32 = 40.0;
        let foe = self.figure(foe, self.foe);
        let places = layout(&self.canvas);
        let taken: Vec<Rect> = [places.hero, places.foe, foe]
            .into_iter()
            .chain(places.friends)
            .collect();
        let bottom = self.figure("hero", Vec2::ZERO).min.y;
        let columns = (self.canvas.0.x / STEP) as i32;
        let rows = (bottom / STEP) as i32;
        (0..rows * columns)
            .map(|i| (Vec2::new((i % columns) as f32, (i / columns) as f32) + 0.5) * STEP)
            .filter(|at| !taken.iter().any(|part| part.contains(*at)))
            .map(|at| Vec2::new(at.x - self.hero.x, self.hero.y - at.y) / self.scale)
            .collect()
    }

    /// Whether all of somebody is seen who stands there while a blow is struck.
    pub fn shows(&self, model: &str, at: Vec2) -> bool {
        let figure = self.figure(model, at).inflate(AIR);
        let screen = Rect::from_corners(Vec2::ZERO, self.canvas.0);
        let covered = |part: &Rect| meet(*part, figure);
        screen.contains(figure.min)
            && screen.contains(figure.max)
            && !layout(&self.canvas).parts().iter().any(covered)
    }

    /// Whether everyone can be seen, the two whatever is open, the others while the commands are there, and the
    /// foe's next move beside its head.
    fn is_clear(&self, foe: &str) -> bool {
        let screen = Rect::from_corners(Vec2::ZERO, self.canvas.0).inflate(-AIR);
        let parts = layout(&self.canvas).parts();
        let arts = art_layout(&self.canvas, MOST).parts();
        let seen = |figure: Rect, parts: &[Rect]| {
            let air = figure.inflate(AIR);
            screen.contains(figure.min)
                && screen.contains(figure.max)
                && !parts.iter().any(|part| meet(*part, air))
        };
        [("hero", Vec2::ZERO), (foe, self.foe)]
            .into_iter()
            .map(|(model, at)| self.figure(model, at))
            .all(|figure| seen(figure, &parts) && seen(figure, &arts))
            && self.free_at_head(foe, 0.0, intent::SIZE, None).is_some()
            && self
                .allies
                .iter()
                .all(|(who, at)| seen(self.figure(cast::companion_model(*who), *at), &parts))
    }

    /// The middle of the screen.
    pub fn centre(&self) -> Vec2 {
        let away = self.canvas.0 * 0.5 - self.hero;
        Vec2::new(away.x, -away.y) / self.scale
    }

    /// Half of what the screen shows, in metres of the picture.
    pub fn half_view(&self) -> Vec2 {
        self.canvas.0 * 0.5 / self.scale / super::arena::PX
    }

    /// Zoom of the location's camera.
    pub fn zoom(&self) -> f32 {
        let aspect = self.canvas.0.x / self.canvas.0.y;
        view::height_of(aspect) / (self.half_view().y * 2.0)
    }
}

/// Everyone of the party who is there, in the order in which the places next to the hero are given away.
const ORDER: [Companion; 3] = [
    Companion::SwordSister,
    Companion::Linger,
    Companion::SpiritWitch,
];

/// Space between people and the interface or the edge of the screen.
const AIR: f32 = 6.0;

pub(super) fn formation(canvas: &Canvas, party: &[Companion], foe: &str) -> Formation {
    let allies: Vec<Companion> = ORDER
        .into_iter()
        .filter(|who| party.contains(who))
        .collect();
    match Shape::of(canvas) {
        shape @ (Shape::Wide | Shape::Low) => abreast(canvas, shape, &allies, foe),
        Shape::Tall => aslant(canvas, &allies, foe),
    }
}

/// The formation from as close as everyone can be seen.
fn closest(from: f32, foe: &str, at: impl Fn(f32) -> Formation) -> Formation {
    let mut scale = from;
    loop {
        let formation = at(scale);
        if formation.is_clear(foe) || scale < from * 0.4 {
            return formation;
        }
        scale *= 0.985;
    }
}

/// Side by side across the picture: the companions behind the hero, the foe on the far side. The camera stays
/// far enough back for the place to be seen above their heads.
fn abreast(canvas: &Canvas, shape: Shape, allies: &[Companion], foe: &str) -> Formation {
    /// Between the hero and the foe, where they strike and dodge.
    const GAP: f32 = 520.0;
    const WIDEST: f32 = 620.0;
    // there is less room up and down on a phone
    let (behind, nearest, further): (_, f32, f32) = match shape {
        Shape::Low => ([(-128.0, 24.0), (-238.0, 0.0), (-350.0, 22.0)], 0.82, 8.0),
        _ => (
            [(-128.0, 30.0), (-238.0, -22.0), (-350.0, 26.0)],
            0.85,
            20.0,
        ),
    };
    let body = |model| body_of(model, shape);
    let (hero, other) = (body("hero"), body(foe));
    let allies: Vec<_> = allies.iter().copied().zip(behind.map(Vec2::from)).collect();
    let back = allies
        .iter()
        .map(|(who, at)| body(cast::companion_model(*who)).left - at.x)
        .fold(hero.left, f32::max);
    // a giant is seen from as much further away as it is larger, and most of the place with it
    let nearest = nearest / stature(foe);
    let floor = art_layout(canvas, MOST).outlook.min.y - 2.0 * AIR;
    let width = canvas.0.x - 4.0 * AIR;
    let needed = back + GAP + other.right;
    closest(nearest.min(width / needed), foe, |scale| {
        let spare = width / scale - needed;
        let gap = GAP + spare.min(WIDEST - GAP);
        let left = 2.0 * AIR + (spare + GAP - gap) * 0.5 * scale;
        Formation {
            canvas: *canvas,
            foe: Vec2::new(gap, (other.down - hero.down).max(further)),
            allies: allies.clone(),
            scale,
            hero: Vec2::new(left + back * scale, floor - hero.down * scale),
        }
    })
}

/// Up the picture: the party in a line below, seen from behind, the foe beyond it to the right.
fn aslant(canvas: &Canvas, allies: &[Companion], foe: &str) -> Formation {
    /// Everyone's feet as laid out for a phone of 480 by 1040, where the fight has this much height.
    const DRAWN: Vec2 = Vec2::new(480.0, 498.0);
    let (nearest, foe_at, hero_at, places): (f32, _, _, &[_]) = match allies {
        [] => (0.92, (346.0, 255.0), (120.0, 465.0), &[]),
        [_] => (0.92, (362.0, 255.0), (168.0, 465.0), &[(58.0, 474.0)]),
        [_, _] => (
            0.89,
            (362.0, 246.0),
            (141.0, 443.0),
            &[(283.0, 494.0), (52.0, 480.0)],
        ),
        _ => (
            0.83,
            (345.0, 230.0),
            (151.0, 423.0),
            &[(377.0, 494.0), (306.0, 476.0), (48.0, 455.0)],
        ),
    };
    let (top, bottom) = (
        layout(canvas).news.max.y,
        art_layout(canvas, MOST).outlook.min.y,
    );
    let by = Vec2::new(canvas.0.x, bottom - top) / DRAWN;
    let place = |(x, y): (f32, f32)| Vec2::new(0.0, top) + Vec2::new(x, y) * by;
    let (hero, body) = (place(hero_at), body_of(foe, Shape::Tall));
    closest(nearest * by.min_element(), foe, |scale| {
        // whoever stands wide or deep steps back from the edge and from the party
        let edge = canvas.0.x - 2.0 * AIR - body.right * scale;
        let at = place(foe_at) - Vec2::Y * (body.down - 34.0).max(0.0) * scale;
        let from_hero = |at: Vec2| {
            let away = (at - hero) / scale;
            Vec2::new(away.x, -away.y)
        };
        Formation {
            canvas: *canvas,
            foe: from_hero(at.with_x(at.x.min(edge))),
            allies: allies
                .iter()
                .zip(places)
                .map(|(who, at)| (*who, from_hero(place(*at))))
                .collect(),
            scale,
            hero,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::battle::{
        ENEMIES, EnemyIntent, boss_def,
        ui::{layout::tests::canvases, numbers::STREAK},
    };
    use crate::game::journey::BossKind;

    const PARTIES: [&[Companion]; 4] = [
        &[],
        &[Companion::Linger],
        &[Companion::Linger, Companion::SwordSister],
        &[
            Companion::Linger,
            Companion::SwordSister,
            Companion::SpiritWitch,
        ],
    ];

    fn foes() -> Vec<&'static str> {
        let bosses = [
            BossKind::MountainFiend,
            BossKind::MoonWraith,
            BossKind::RiverDemon,
            BossKind::MiasmaRoot,
            BossKind::MirrorMinister,
            BossKind::ThunderQilin,
            BossKind::DreamEclipse,
        ];
        ENEMIES
            .iter()
            .chain(bosses.map(boss_def))
            .map(|def| def.model)
            .collect()
    }

    /// Head, trunk and legs, without what they hold or stretch out.
    fn trunk(f: &Formation, model: &str, at: Vec2) -> Rect {
        let whole = f.figure(model, at);
        let middle = f.hero.x + at.x * f.scale;
        let half = 40.0 * f.scale;
        Rect::new(
            whole.min.x.max(middle - half),
            whole.min.y,
            whole.max.x.min(middle + half),
            whole.max.y,
        )
    }

    /// Everyone in the fight and where they stand, the two opponents first.
    fn everyone(f: &Formation, foe: &'static str) -> Vec<(&'static str, Vec2)> {
        let allies = f
            .allies
            .iter()
            .map(|(who, at)| (cast::companion_model(*who), *at));
        [("hero", Vec2::ZERO), (foe, f.foe)]
            .into_iter()
            .chain(allies)
            .collect()
    }

    /// Whether it is one of those that fly out of reach.
    fn soars(foe: &str) -> bool {
        let mut known = ENEMIES.iter().filter(|def| def.model == foe);
        known.any(|def| def.moves.contains(&EnemyIntent::Soar))
    }

    /// Every shape of screen with every party and every foe.
    fn fights() -> impl Iterator<Item = (Canvas, &'static str, Formation)> {
        canvases().into_iter().flat_map(|canvas| {
            PARTIES.into_iter().flat_map(move |party| {
                foes()
                    .into_iter()
                    .map(move |foe| (canvas, foe, formation(&canvas, party, foe)))
            })
        })
    }

    /// Fails with everything that is wrong, not only the first of it.
    fn nothing(wrong: Vec<String>) {
        let some: Vec<_> = wrong.iter().take(24).cloned().collect();
        assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), some.join("\n"));
    }

    /// The way from one piece to the other.
    fn apart(a: Rect, b: Rect) -> f32 {
        (a.min - b.max).max(b.min - a.max).max(Vec2::ZERO).length()
    }

    fn covered(parts: Vec<Rect>, who: &str, outline: Rect, screen: &Canvas) -> Vec<String> {
        parts
            .into_iter()
            .filter(|part| meet(outline, *part))
            .map(|part| format!("{part:?} covers {who} {outline:?} at {:?}", screen.0))
            .collect()
    }

    #[test]
    fn the_interface_never_covers_the_hero_or_the_foe() {
        let mut wrong = Vec::new();
        for (canvas, foe, f) in fights() {
            for (who, at) in &everyone(&f, foe)[..2] {
                for parts in [
                    layout(&canvas).parts(),
                    art_layout(&canvas, 4).parts(),
                    art_layout(&canvas, MOST).parts(),
                ] {
                    wrong.extend(covered(parts, who, f.figure(who, *at), &canvas));
                }
            }
        }
        nothing(wrong);
    }

    #[test]
    fn the_commands_never_cover_a_companion() {
        let mut wrong = Vec::new();
        for (canvas, foe, f) in fights() {
            for (who, at) in &everyone(&f, foe)[2..] {
                let parts = layout(&canvas).parts();
                wrong.extend(covered(parts, who, f.figure(who, *at), &canvas));
            }
        }
        nothing(wrong);
    }

    #[test]
    fn everyone_is_seen_completely() {
        let mut wrong = Vec::new();
        for (canvas, foe, f) in fights() {
            let screen = Rect::from_corners(Vec2::ZERO, canvas.0);
            let all = everyone(&f, foe);
            for (i, (who, at)) in all.iter().enumerate() {
                let outline = f.figure(who, *at);
                if !(screen.contains(outline.min) && screen.contains(outline.max)) {
                    wrong.push(format!("{who} {outline:?} leaves {:?}", canvas.0));
                }
                for (other, there) in &all[i + 1..] {
                    let (a, b) = (trunk(&f, who, *at), trunk(&f, other, *there));
                    if meet(a, b) {
                        wrong.push(format!("{who} {a:?} meets {other} {b:?} at {:?}", canvas.0));
                    }
                }
            }
        }
        nothing(wrong);
    }

    #[test]
    fn the_sign_over_a_foe_covers_neither_people_nor_the_interface() {
        let mut wrong = Vec::new();
        let fights = fights().flat_map(|(canvas, foe, f)| {
            let heights = [Some(0.0), soars(foe).then(|| f.headroom(foe))];
            let heights = heights.into_iter().flatten();
            heights.map(move |high| (canvas, foe, f.clone(), high))
        });
        for (canvas, foe, f, high) in fights {
            let size = intent::SIZE;
            let middle = f.spot(f.foe) + f.berth(foe, high, size, None) * f.scale;
            let sign = Rect::from_center_size(middle, size);
            let screen = Rect::from_corners(Vec2::ZERO, canvas.0);
            if !(screen.contains(sign.min) && screen.contains(sign.max)) {
                wrong.push(format!("{foe}'s sign {sign:?} leaves {:?}", canvas.0));
            }
            let people = everyone(&f, foe)
                .into_iter()
                .filter(|(who, _)| *who != foe)
                .map(|(who, at)| f.figure(who, at))
                .chain([f.aloft(foe, high)])
                .collect();
            let parts = layout(&canvas).parts();
            for others in [people, parts] {
                wrong.extend(covered(others, &format!("{foe}'s sign"), sign, &canvas));
            }
            let away = apart(sign, f.aloft(foe, high));
            if away > 40.0 {
                wrong.push(format!("{foe}'s sign is {away} away at {:?}", canvas.0));
            }
        }
        nothing(wrong);
    }

    /// Fails where `room` is too narrow, or not free of `people` and the plates.
    fn roomy(
        what: &str,
        room: Rect,
        width: f32,
        people: Vec<Rect>,
        canvas: &Canvas,
    ) -> Vec<String> {
        let at = layout(canvas);
        let mut wrong = covered(people, what, room, canvas);
        wrong.extend(covered(
            vec![at.hero, at.foe, at.outlook],
            what,
            room,
            canvas,
        ));
        if room.width() < width || room.height() < 180.0 {
            wrong.push(format!("{what} has only {room:?} at {:?}", canvas.0));
        }
        wrong
    }

    #[test]
    fn the_name_of_a_boss_fits_beside_it() {
        let mut wrong = Vec::new();
        for (canvas, foe, f) in fights().filter(|(_, foe, _)| foes()[ENEMIES.len()..].contains(foe))
        {
            let people = everyone(&f, foe)
                .into_iter()
                .map(|(who, at)| f.figure(who, at))
                .collect();
            wrong.extend(roomy(foe, f.between(foe), 150.0, people, &canvas));
        }
        nothing(wrong);
    }

    #[test]
    fn a_victory_has_room_beside_the_party() {
        let mut wrong = Vec::new();
        for (canvas, foe, f) in fights() {
            let people = everyone(&f, foe)
                .into_iter()
                .filter(|(who, _)| *who != foe)
                .map(|(who, at)| f.figure(who, at))
                .collect();
            wrong.extend(roomy(foe, f.after(foe), 150.0, people, &canvas));
        }
        nothing(wrong);
    }

    #[test]
    fn the_count_of_blows_covers_neither_the_numbers_nor_anybody() {
        let mut wrong = Vec::new();
        for (canvas, foe, f) in fights() {
            let numbers = rising(f.figure(foe, f.foe), -1.0);
            let middle = f.spot(f.foe) + f.berth(foe, 0.0, STREAK, Some(numbers)) * f.scale;
            let count = Rect::from_center_size(middle, STREAK);
            wrong.extend(covered(vec![numbers], "the count", count, &canvas));
            wrong.extend(covered(
                layout(&canvas).parts(),
                "the count",
                count,
                &canvas,
            ));
            for (who, at) in everyone(&f, foe) {
                wrong.extend(covered(vec![count], who, f.figure(who, at), &canvas));
            }
        }
        nothing(wrong);
    }

    #[test]
    fn who_soars_is_seen_to_rise_and_stays_clear_of_the_plates() {
        let mut wrong = Vec::new();
        for (canvas, foe, f) in fights().filter(|(_, foe, _)| soars(foe)) {
            let high = f.headroom(foe);
            if high < 0.25 {
                wrong.push(format!("{foe} rises {high} m at {:?}", canvas.0));
            }
            let plates = vec![layout(&canvas).hero, layout(&canvas).foe];
            wrong.extend(covered(plates, foe, f.aloft(foe, high), &canvas));
        }
        nothing(wrong);
    }

    #[test]
    fn people_are_large_on_every_screen() {
        let mut wrong = Vec::new();
        for (canvas, foe, f) in fights() {
            let part = |figure: Rect| figure.height() / canvas.0.min_element();
            let [hero, other] =
                [("hero", Vec2::ZERO), (foe, f.foe)].map(|(model, at)| part(f.figure(model, at)));
            // before a giant he is small, and the giant is not
            let giant = stature(foe) > 1.0;
            if hero < if giant { 0.165 } else { 0.2 } || giant && other < 0.3 {
                let party = f.allies.len();
                wrong.push(format!(
                    "{hero} at {:?}, {party} against {foe}, {other}",
                    canvas.0
                ));
            }
        }
        nothing(wrong);
    }
}
