//! Blows with the body: what a blade leaves in the air, the instant of contact, guard and ultimate.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{Cue, Effect, canvas::*, skills::*};
use crate::game::battle::{ENEMY_POS, HERO_POS};

/// From the middle of a body to its feet on screen.
const FEET: f32 = 104.0;

/// Where the two stand, in stage space.
pub struct Site;

impl Site {
    pub fn hero_feet() -> Vec3 {
        on_ground(HERO_POS.truncate() - Vec2::Y * FEET)
    }

    pub fn foe_feet() -> Vec3 {
        on_ground(ENEMY_POS.truncate() - Vec2::Y * FEET)
    }

    /// The hero acts on the foe.
    pub fn foe(contact: f32) -> Cue {
        Cue {
            from: Self::hero_feet(),
            to: Self::foe_feet(),
            contact,
            seed: 0.0,
        }
    }

    /// The foe acts on the hero.
    pub fn hero(contact: f32) -> Cue {
        Cue {
            from: Self::foe_feet(),
            to: Self::hero_feet(),
            contact,
            seed: 0.0,
        }
    }
}

// ---------------------------------------------------------------------------
// The path of a blade
// ---------------------------------------------------------------------------

/// Where a blade was at one moment, in stage space.
#[derive(Clone, Copy, Debug)]
pub struct Edge {
    pub hilt: Vec3,
    pub tip: Vec3,
}

/// What the air remembers of a swing.
#[derive(Component, Default)]
pub struct Trail {
    /// Seconds on the battle's clock.
    now: f32,
    edges: Vec<(f32, Edge)>,
}

/// Seconds a swept stroke stays.
const LINGER: f32 = 0.24;
/// Pixels a second below which a blade draws nothing.
const SLOW: f32 = 700.0;

impl Trail {
    /// Lets time pass, forgets what has faded and remembers where a swinging blade is now.
    pub fn advance(&mut self, dt: f32, edge: Option<Edge>) {
        self.now += dt;
        let now = self.now;
        self.edges.retain(|(at, _)| now - at < LINGER);
        let Some(edge) = edge else { return };
        match self.edges.last_mut() {
            // held on the frame of a blow: no time has passed
            Some((at, last)) if now - *at < 1e-4 => *last = edge,
            _ => self.edges.push((now, edge)),
        }
    }

    /// Between two moments the blade turns about the hand: the angle is blended, not the end points.
    fn between(a: &Edge, b: &Edge, k: f32) -> (Vec3, Vec3) {
        let hilt = a.hilt.lerp(b.hilt, k);
        let (from, to) = (a.tip - a.hilt, b.tip - b.hilt);
        let turn = Quat::from_rotation_arc(from.normalize_or(Vec3::X), to.normalize_or(Vec3::X));
        let along = Quat::IDENTITY.slerp(turn, k) * from.normalize_or(Vec3::X);
        (hilt, hilt + along * from.length().lerp(to.length(), k))
    }

    /// One stroke from the oldest moment to the blade itself, dry at the start, wet at the edge.
    pub fn paint(&self, c: &mut Canvas, width: f32, paint: Paint) {
        const STEPS: usize = 7;
        // the arm's swing counts, not the run that carries it; slow parts are drawn as nothing
        let steps: Vec<bool> = self
            .edges
            .windows(2)
            .map(|w| {
                let arm = |e: &Edge| seen(e.tip - e.hilt).truncate();
                arm(&w[1].1).distance(arm(&w[0].1)) / (w[1].0 - w[0].0) > SLOW
            })
            .collect();
        let Some(end) = steps.iter().rposition(|f| *f) else {
            return;
        };
        let start = steps[..end].iter().rposition(|f| !*f).map_or(0, |i| i + 1);
        let run = &self.edges[start..=end + 1];
        let age = self.now - run[run.len() - 1].0;
        let (mut inner, mut middle, mut outer) = (Vec::new(), Vec::new(), Vec::new());
        let total = (run.len() - 1) * STEPS;
        for (i, w) in run.windows(2).enumerate() {
            for j in 0..=STEPS {
                if j == STEPS && i + 2 < run.len() {
                    continue;
                }
                let (hilt, tip) = Self::between(&w[0].1, &w[1].1, j as f32 / STEPS as f32);
                let u = (i * STEPS + j) as f32 / total as f32;
                let tip = tip + (tip - hilt).normalize_or_zero() * 10.0;
                let wide =
                    width * (u * 1.15).min(1.0).powf(0.8) * (1.0 - 0.35 * way(age, 0.0, LINGER));
                outer.push(tip);
                middle.push(tip.lerp(hilt, wide * 0.42));
                inner.push(tip.lerp(hilt, wide));
            }
        }
        let gone = way(age, 0.0, LINGER * 0.9);
        let paint = paint.seed(run[0].0.fract() * 9.0);
        c.band(
            &inner,
            &outer,
            Paint::new(paint.ink, paint.ink, paint.body)
                .dry(0.95)
                .alpha(0.62)
                .seed(paint.seed + 0.4)
                .fading(0.55 + gone, 0.10 + gone),
        );
        c.band(
            &middle,
            &outer,
            paint.dry(0.45).lean(0.45).fading(0.45 + gone, gone),
        );
    }
}

// ---------------------------------------------------------------------------
// The instant of contact
// ---------------------------------------------------------------------------

/// How a blow shows on whom it hits.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    /// Feet of the victim.
    pub at: Vec3,
    /// 1 when the blow drives to the right, -1 to the left.
    pub side: f32,
    /// 0.4 a scratch, 0.8 an ordinary blow, 1.35 the heaviest.
    pub force: f32,
    pub kill: bool,
    pub paint: Paint,
}

/// Ink thrown out on the far side, a dry burst on the near one, chips, dust at the feet.
pub fn impact(hit: Hit) -> Effect {
    let cue = Cue {
        from: hit.at,
        to: hit.at,
        contact: 0.0,
        seed: hit.force * 7.0,
    };
    let life = if hit.kill { 1.0 } else { 0.6 };
    Effect::new(cue, life, move |c, t, cue| {
        let f = hit.force;
        let at = cue.to + UP * 142.0 + NEARER * 130.0 - Vec3::X * hit.side * 14.0;
        let drive = Vec3::new(hit.side, 0.24, 0.1);
        let size = 150.0 + 120.0 * f;
        let open = 0.72 + 0.34 * settle(t * 9.0);
        if f > 0.6 {
            c.level(1.0);
            c.mark(
                Mark::Splat(if f > 1.0 { 3 } else { 1 }),
                at + drive * (30.0 + 40.0 * settle(t * 6.0)) - NEARER * 20.0,
                Vec2::new(size * 1.15 * hit.side, size * 0.80) * open,
                0.15 * hit.side,
                Paint::new(hit.paint.ink, hit.paint.ink, hit.paint.body)
                    .dry(0.6)
                    .worn(0.06 + way(t, 0.05, 0.34)),
            );
        }
        c.level(2.0);
        c.mark(
            Mark::Burst,
            at,
            Vec2::splat(size * 0.92) * open,
            cue.seed,
            hit.paint
                .shine(0.5)
                .dry(0.4)
                .worn(0.05 + way(t, 0.02, 0.17)),
        );
        c.flicks(
            at,
            t,
            Throw {
                count: (5.0 + 9.0 * f) as usize,
                speed: 850.0 + 500.0 * f,
                towards: drive,
                scatter: 0.42,
                life: 0.40,
                size: 5.0 + 3.0 * f,
                seed: cue.seed,
                ..default()
            },
            hit.paint.shine(0.5),
        );
        if f > 0.6 {
            // the heels dig in
            c.level(0.0);
            c.dust(
                cue.to + Vec3::X * hit.side * 22.0,
                t,
                0.5,
                60.0 + 50.0 * f,
                (3.0 + 4.0 * f) as usize,
                DUST.seed(cue.seed),
            );
        }
        if f > 1.0 {
            c.level(-1.0);
            let k = way(t, 0.0, 0.42);
            c.ring(
                cue.to,
                60.0 + 150.0 * settle(k),
                24.0,
                0.6,
                5.6,
                needle,
                hit.paint.dry(0.75).worn(k),
            );
        }
        if hit.kill {
            // the last breath leaves as a ring of ink and rising flecks
            c.level(-1.0);
            for i in 0..2 {
                let k = way(t, 0.06 * i as f32, 0.75 + 0.12 * i as f32);
                c.ring(
                    cue.to,
                    70.0 + 250.0 * settle(k),
                    44.0 - 16.0 * i as f32,
                    1.3 * i as f32,
                    5.9,
                    needle,
                    SUMI.dry(0.85).seed(i as f32).worn(k),
                );
            }
            c.level(1.0);
            for i in 0..12 {
                let n = i as f32;
                let k = way(t, 0.05 + 0.03 * n, 0.55 + 0.035 * n);
                if k > 0.0 && k < 1.0 {
                    let p = cue.to
                        + Vec3::new(
                            70.0 * throw(n),
                            60.0 + 150.0 * dice(n + 0.4) + 190.0 * k,
                            30.0 * throw(n + 0.8),
                        );
                    let d = Vec3::new(8.0 * (k * 8.0 + n).sin(), 20.0, 0.0);
                    c.stroke(
                        &[p - d, p, p + d],
                        12.0 * (1.0 - k),
                        needle,
                        hit.paint.dry(0.2).seed(n),
                    );
                }
            }
        }
        c.shine(
            cue.to,
            hit.paint.body,
            (0.7 + 1.3 * f) * (1.0 - t / 0.28).max(0.0),
            200.0 + 90.0 * f,
        );
    })
}

/// A line cut through the foe: the sword sister's extra stroke, the echo of a counter.
pub fn cut(contact: f32, slant: f32, long: f32, paint: Paint) -> Effect {
    Effect::new(Site::foe(contact), contact + 0.42, move |c, t, cue| {
        let s = t - cue.contact;
        slash(
            c,
            cue.to + UP * 140.0 + NEARER * 140.0,
            slant,
            long,
            s,
            0.42,
            paint,
        );
    })
}

/// One pull of a wide brush through `at`. It is there within two frames and dries from its start.
fn slash(c: &mut Canvas, at: Vec3, slant: f32, long: f32, s: f32, life: f32, paint: Paint) {
    let k = settle(way(s, -0.03, 0.045));
    let gone = way(s, 0.06, life);
    if s < -0.03 || gone >= 1.0 {
        return;
    }
    let dir = Vec3::new(slant.cos(), slant.sin(), 0.0);
    let side = Vec3::new(-dir.y, dir.x, 0.0);
    let (a, b) = (at - dir * long * 0.5, at + dir * long * 0.5);
    let path = curve(a, at + side * long * 0.13, b, 30);
    let to = ((path.len() - 1) as f32 * k).max(2.0) as usize;
    let width = long * 0.085;
    c.stroke(
        &path[..=to],
        width * 2.1,
        blade,
        SUMI.dry(0.9)
            .alpha(0.72)
            .seed(slant + 3.0)
            .fading(0.25 + gone, gone),
    );
    c.stroke(
        &path[..=to],
        width,
        blade,
        paint
            .shine(0.45)
            .dry(0.35)
            .lean(0.55)
            .seed(slant + 5.0)
            .fading(0.12 + gone * 1.1, gone),
    );
}

// ---------------------------------------------------------------------------
// Guard
// ---------------------------------------------------------------------------

/// A circle on the ground with the eight signs, and the air in front of the hero drawn tight.
pub fn guard() -> Effect {
    Effect::new(Site::hero(0.0), 1.05, |c, t, cue| {
        let k = settle(way(t, 0.0, 0.16));
        let gone = way(t, 0.66, 1.02);
        let at = cue.to;
        c.level(-2.0);
        c.stain(
            at,
            170.0 * k,
            Paint::new(0, 0x12303b, 0x9fd4da)
                .shine(0.35)
                .alpha(0.40 * (1.0 - gone)),
        );
        c.ring(
            at,
            138.0 - 20.0 * (1.0 - k),
            15.0,
            1.9,
            TAU * 0.96 * smooth(way(t, 0.0, 0.22)),
            enso,
            STEEL.dry(0.6).worn(gone),
        );
        for i in 0..8 {
            let a = around(TAU * i as f32 / 8.0 + 0.3 + 0.5 * t);
            let side = Vec3::new(-a.z, 0.0, a.x);
            let on = way(t, 0.04 + 0.012 * i as f32, 0.12 + 0.012 * i as f32);
            for j in 0..3 {
                let p = at + a * (92.0 + 10.0 * j as f32);
                let paint = GOLD.dry(0.1).seed((i * 3 + j) as f32).alpha(on).worn(gone);
                if (i * 5 + j) % 3 == 0 {
                    for s in [-1.0, 1.0] {
                        c.stroke(
                            &[p + side * s * 4.0, p + side * s * 10.0, p + side * s * 17.0],
                            6.0,
                            even,
                            paint,
                        );
                    }
                } else {
                    c.stroke(&[p - side * 17.0, p, p + side * 17.0], 6.0, even, paint);
                }
            }
        }
        // upright bows between the hero and the foe, one inside the other
        for i in 0..3 {
            let n = i as f32;
            let on = settle(way(t, 0.03 + 0.035 * n, 0.16 + 0.035 * n));
            if on <= 0.02 {
                continue;
            }
            let r = 104.0 + 21.0 * n;
            let from = 1.05 - 0.14 * n;
            let bow = trace(-from, -from + 2.0 * from * on, 22, |x| {
                at + Vec3::new(x.cos() * r + 8.0, 138.0 + x.sin() * (150.0 + 12.0 * n), 0.0)
            });
            c.level(2.0 - n);
            c.stroke(
                &bow,
                19.0 - 4.0 * n,
                needle,
                STEEL
                    .shine(0.3)
                    .dry(0.45 + 0.15 * n)
                    .lean(-0.4)
                    .seed(n)
                    .flow(t * 120.0)
                    .worn(way(gone, 0.12 * (2.0 - n), 1.0)),
            );
        }
        c.shine(at, 0xa8dce4, 0.9 * k * (1.0 - gone), 230.0);
    })
}

// ---------------------------------------------------------------------------
// Ultimate
// ---------------------------------------------------------------------------

/// 绝技: the light goes out and five strokes cross the foe, the last the longest.
pub fn ultimate(contact: f32) -> Effect {
    Effect::new(Site::foe(contact), contact + 1.0, |c, t, cue| {
        let s = t - cue.contact;
        let gone = way(s, 0.42, 0.85);
        let at = cue.to + UP * 140.0;
        c.dusk(
            0x05070c,
            0.80 * smooth(way(t, 0.02, cue.contact)) * (1.0 - way(s, 0.36, 0.78)),
        );
        // breath rises from the ground around the hero as they set off
        if t < 0.34 {
            for i in 0..9 {
                let n = i as f32;
                let a = TAU * n / 9.0;
                let k = way(t, 0.012 * n, 0.26 + 0.01 * n);
                let foot = cue.from + around(a) * 74.0 + UP * 150.0 * k;
                c.level(if a.sin() > 0.0 { -1.0 } else { 1.0 });
                c.stroke(
                    &[foot, foot + UP * 55.0, foot + UP * 130.0],
                    13.0 * (1.0 - k),
                    needle,
                    GOLD.shine(0.4).dry(0.4).seed(n),
                );
            }
            c.level(-2.0);
            let k = way(t, 0.0, 0.34);
            c.ring(
                cue.from,
                60.0 + 130.0 * settle(k),
                26.0,
                0.5,
                5.8,
                needle,
                GOLD.dry(0.7).worn(k),
            );
        }
        // strokes behind and in front of the foe in turn
        for (i, (after, slant, long, near)) in [
            (0.0, 0.62, 560.0, 1.0),
            (0.055, -0.70, 600.0, -1.0),
            (0.105, 0.12, 640.0, 1.0),
            (0.155, -1.18, 520.0, -1.0),
            (0.225, 0.42, 980.0, 1.0),
        ]
        .into_iter()
        .enumerate()
        {
            let paint = if i % 2 == 0 { GOLD } else { STEEL };
            c.level(if near > 0.0 { 2.0 } else { -1.0 });
            let off = UP * 26.0 * throw(i as f32 + 0.3);
            slash(
                c,
                at + off + NEARER * 150.0 * near,
                slant,
                long,
                s - after,
                0.55 - after * 0.4,
                paint,
            );
            if s >= after {
                c.level(3.0);
                let dir = Vec3::new(slant.cos(), slant.sin(), 0.0);
                c.flicks(
                    at + NEARER * 120.0,
                    s - after,
                    Throw {
                        count: 7,
                        speed: 1500.0,
                        towards: dir,
                        scatter: 0.25,
                        life: 0.35,
                        size: 8.0,
                        seed: i as f32 * 9.0,
                        ..default()
                    },
                    paint.shine(0.6),
                );
            }
        }
        if s >= 0.0 {
            c.level(1.0);
            c.mark(
                Mark::Splat(3),
                at + NEARER * 110.0,
                Vec2::new(430.0, 330.0) * (0.75 + 0.3 * settle(s * 6.0)),
                0.3,
                SUMI.worn(0.08 + way(s, 0.10, 0.55)),
            );
            c.level(-2.0);
            c.decal(
                Mark::Cracks,
                cue.to,
                520.0 * settle(way(s, -0.02, 0.06)),
                1.4,
                CRACK.worn(gone),
            );
            for i in 0..2 {
                let k = way(s, 0.225 * i as f32, 0.45 + 0.225 * i as f32);
                c.ring(
                    cue.to,
                    70.0 + 250.0 * settle(k),
                    38.0,
                    i as f32 * 2.0,
                    5.9,
                    needle,
                    GOLD.shine(0.2).dry(0.75).seed(i as f32).worn(k),
                );
            }
            c.level(3.0);
            c.dust(cue.to, s, 0.8, 210.0, 10, DUST.seed(2.0));
            c.dust(cue.to, s - 0.225, 0.7, 260.0, 9, DUST.seed(5.0));
            stones_from(c, cue.to, s);
        }
        let glare = pulse(s, 0.16) + 0.6 * pulse(s - 0.105, 0.14) + pulse(s - 0.225, 0.25);
        c.shine(cue.to, 0xffdf9a, 2.4 * glare, 420.0);
    })
}

fn stones_from(c: &mut Canvas, at: Vec3, s: f32) {
    c.flicks(
        at + UP * 20.0,
        s,
        Throw {
            count: 14,
            speed: 1100.0,
            scatter: 0.55,
            weight: 2600.0,
            life: 0.7,
            size: 11.0,
            seed: 77.0,
            ..default()
        },
        EARTH,
    );
}

// ---------------------------------------------------------------------------
// Foes and companions
// ---------------------------------------------------------------------------

/// How a foe reaches the hero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assault {
    Claws,
    /// Comes down with its whole weight.
    Slam,
    /// Sent across from where the foe stands.
    Curse,
}

pub fn assault(kind: Assault, contact: f32) -> Effect {
    let cue = Site::hero(contact);
    match kind {
        Assault::Claws => Effect::new(cue, contact + 0.42, |c, t, cue| {
            let s = t - cue.contact;
            let at = cue.to + UP * 150.0 + NEARER * 140.0;
            for i in 0..3 {
                let n = i as f32 - 1.0;
                let k = settle(way(s, -0.035 + 0.008 * i as f32, 0.04 + 0.008 * i as f32));
                let gone = way(s, 0.05, 0.36);
                if k <= 0.0 {
                    continue;
                }
                let off = Vec3::new(30.0 * n, 22.0 * n, 0.0);
                let path = curve(
                    at + off + Vec3::new(86.0, 108.0, 0.0),
                    at + off + Vec3::new(-16.0, 34.0, 0.0),
                    at + off + Vec3::new(-74.0, -100.0, 0.0),
                    16,
                );
                let to = (16.0 * k).max(2.0) as usize;
                let width = 25.0 - 5.0 * n.abs();
                c.level(3.0);
                c.stroke(
                    &path[..=to],
                    width * 1.7,
                    needle,
                    SUMI.dry(0.7).alpha(0.8).seed(n).worn(0.1 + gone),
                );
                c.stroke(
                    &path[..=to],
                    width * 0.8,
                    needle,
                    BLOOD.shine(0.3).dry(0.3).seed(n + 0.5).worn(gone),
                );
            }
        }),
        Assault::Slam => Effect::new(cue, contact + 0.95, |c, t, cue| {
            let s = t - cue.contact;
            if s < -0.02 {
                return;
            }
            let gone = way(s, 0.35, 0.85);
            let at = cue.to + Vec3::X * 40.0;
            c.level(-2.0);
            c.decal(
                Mark::Cracks,
                at,
                440.0 * settle(way(s, -0.02, 0.06)),
                0.5,
                CRACK.worn(gone),
            );
            c.ring(
                at,
                60.0 + 200.0 * settle(way(s, 0.0, 0.5)),
                36.0,
                0.4,
                5.8,
                needle,
                BLOOD.dry(0.8).worn(way(s, 0.0, 0.5)),
            );
            // slabs jump up along the rim
            for i in 0..8 {
                let n = i as f32;
                let a = TAU * (n + 0.3 * throw(n)) / 8.0;
                let up = settle(way(s, 0.0, 0.08)) * (1.0 - rush(way(s, 0.25, 0.6)));
                let back = a.sin() > 0.0;
                let foot = at + around(a) * 118.0;
                c.level(if back { -1.0 } else { 1.0 });
                let tall = (70.0 + 50.0 * dice(n)) * if back { 1.0 } else { 0.5 };
                c.spike(
                    foot,
                    foot + (around(a) * 0.35 + UP) * tall * up,
                    48.0,
                    EARTH.seed(n),
                );
            }
            c.level(3.0);
            c.dust(at, s, 0.75, 190.0, 10, DUST.seed(3.0));
            stones_from(c, at, s);
            c.shine(at, 0xff8050, 1.6 * pulse(s, 0.3), 260.0);
        }),
        Assault::Curse => Effect::new(cue, contact + 0.65, |c, t, cue| {
            let s = t - cue.contact;
            let from = cue.from + Vec3::new(-50.0, 190.0, 30.0);
            let to = cue.to + UP * 145.0 + NEARER * 80.0;
            // it gathers as a turning blot
            let k = way(t, cue.contact - 0.16, cue.contact);
            let swell = settle(way(t, 0.0, cue.contact - 0.10));
            if k <= 0.0 {
                c.mark(
                    Mark::Splat(2),
                    from,
                    Vec2::splat(120.0 * swell),
                    t * 5.0,
                    GLOOM.dry(0.8),
                );
                for i in 0..4 {
                    let a = i as f32 * TAU / 4.0 + t * 7.0;
                    let path = trace(0.0, 1.0, 8, |u| {
                        from + facing(a + u * 1.7) * (72.0 - 34.0 * u) * swell
                    });
                    c.stroke(&path, 13.0, sweep, BLOOD.dry(0.4).seed(i as f32));
                }
            }
            // three heads of ink wind across
            for i in 0..3 {
                let n = i as f32 - 1.0;
                let path = |u: f32| {
                    from.lerp(to, u)
                        + Vec3::new(
                            0.0,
                            (u * PI).sin() * 95.0 * n
                                + 24.0 * (u * 13.0 - t * 16.0 + n).sin() * (1.0 - u),
                            50.0 * n,
                        )
                };
                let head = rush(k).max(k * 0.6);
                let tail = (head - 0.55).max(way(s, 0.0, 0.18));
                if k > 0.0 && tail < head {
                    let spine = trace(tail, head, 24, path);
                    c.level(1.0);
                    c.stroke(
                        &spine,
                        46.0,
                        sweep,
                        GLOOM.dry(0.7).seed(n).flow(t * 700.0).fading(0.6, 0.05),
                    );
                    c.stroke(
                        &spine,
                        17.0,
                        sweep,
                        BLOOD
                            .shine(0.35)
                            .dry(0.4)
                            .seed(n + 0.5)
                            .flow(t * 900.0)
                            .fading(0.6, 0.0),
                    );
                }
            }
            if s >= 0.0 {
                let gone = way(s, 0.05, 0.50);
                c.level(2.0);
                c.mark(
                    Mark::Splat(0),
                    to + NEARER * 60.0,
                    Vec2::splat(230.0 + 70.0 * settle(s * 6.0)),
                    0.8,
                    GLOOM.dry(0.8).worn(0.05 + gone),
                );
                c.level(-1.0);
                c.stain(cue.to, 170.0, GLOOM.alpha(0.7 * (1.0 - gone)));
                c.ring(
                    cue.to,
                    60.0 + 130.0 * settle(s * 2.2),
                    22.0,
                    1.0,
                    5.7,
                    needle,
                    BLOOD.dry(0.7).worn(gone),
                );
            }
            c.shine(cue.from, 0xc03a5a, 0.8 * swell * (1.0 - k), 220.0);
            c.shine(cue.to, 0xc03a5a, 1.7 * pulse(s, 0.35), 260.0);
        }),
    }
}

/// A companion's help reaches the hero: a ribbon winds down and flecks rise.
pub fn blessing(paint: Paint, side: f32) -> Effect {
    Effect::new(Site::hero(0.0), 1.0, move |c, t, cue| {
        let coil = |x: f32| {
            let a = side + x * TAU * 1.25;
            cue.to + around(a) * (74.0 + 26.0 * x) + UP * (250.0 * (1.0 - x) + 12.0)
        };
        let k = settle(way(t, 0.0, 0.8)) * 1.02;
        c.stroke(
            &trace((k - 0.5).max(0.0), k, 24, coil),
            17.0,
            sweep,
            paint
                .dry(0.45)
                .shine(0.2)
                .flow(t * 200.0)
                .fading(0.4 + 0.6 * k, way(t, 0.45, 0.95)),
        );
        for i in 0..7 {
            let n = i as f32 + side;
            let k = way(t, 0.15 + 0.05 * i as f32, 0.62 + 0.05 * i as f32);
            if k > 0.0 && k < 1.0 {
                let p = cue.to + around(n * 2.4) * 62.0 + UP * (30.0 + 170.0 * k);
                c.stroke(
                    &[p - UP * 9.0, p, p + UP * 9.0],
                    7.0 * (1.0 - k),
                    needle,
                    paint.dry(0.0).shine(0.4),
                );
            }
        }
        c.level(-1.0);
        let k = way(t, 0.35, 0.95);
        c.ring(
            cue.to,
            50.0 + 70.0 * settle(k),
            13.0,
            side,
            5.5,
            needle,
            paint.dry(0.6).alpha(k * 8.0).worn(k),
        );
        c.shine(
            cue.to,
            paint.body,
            0.6 * (t * 5.0).min(1.0) * (1.0 - t),
            200.0,
        );
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_swing_is_one_unbroken_stroke_along_the_tip() {
        // a blade turning about a still hand, seen six times
        let edge = |i: usize| {
            let a = 2.2 - i as f32 * 0.6;
            Edge {
                hilt: Vec3::ZERO,
                tip: Vec3::new(a.cos(), a.sin(), 0.0) * 150.0,
            }
        };
        let mut trail = Trail::default();
        (0..6).for_each(|i| trail.advance(1.0 / 60.0, Some(edge(i))));
        let mut c = Canvas::default();
        trail.paint(&mut c, 0.6, STEEL);
        assert!(c.position.len() > 60);
        // between two samples the tip stays on its circle
        for k in [0.25, 0.5, 0.75] {
            let (_, tip) = Trail::between(&edge(0), &edge(1), k);
            assert!((tip.length() - 150.0).abs() < 0.5);
        }
    }

    #[test]
    fn a_blade_at_rest_draws_nothing() {
        let mut trail = Trail::default();
        for _ in 0..8 {
            let edge = Edge {
                hilt: Vec3::ZERO,
                tip: Vec3::X * 150.0,
            };
            trail.advance(1.0 / 60.0, Some(edge));
        }
        let mut c = Canvas::default();
        trail.paint(&mut c, 0.6, STEEL);
        assert!(c.is_empty());
    }

    #[test]
    fn blows_paint_numbers_from_start_to_end() {
        let hit = |force, kill| {
            impact(Hit {
                at: Site::foe_feet(),
                side: 1.0,
                force,
                kill,
                paint: STEEL,
            })
        };
        for effect in [
            hit(0.4, false),
            hit(1.35, true),
            cut(0.2, 0.5, 300.0, STEEL),
            guard(),
            ultimate(0.276),
            assault(Assault::Claws, 0.36),
            assault(Assault::Slam, 0.36),
            assault(Assault::Curse, 0.36),
            blessing(WATER, 0.0),
        ] {
            for i in 0..=(effect.life * 60.0) as usize {
                let mut c = Canvas::default();
                (effect.paint)(&mut c, i as f32 / 60.0, &effect.cue);
                assert!(
                    c.position
                        .iter()
                        .flatten()
                        .chain(c.uv.iter().flatten())
                        .all(|x| x.is_finite())
                );
                assert!(c.position.len() < 14_000);
            }
        }
    }
}
