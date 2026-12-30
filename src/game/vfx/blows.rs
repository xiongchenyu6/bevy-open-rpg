//! Blows with the body: what a blade leaves in the air, the instant of contact, guard and ultimate.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{Cue, Effect, Host, canvas::*, skills::*};
use crate::game::{
    battle::{ENEMY_POS, HERO_POS},
    roguelike::skill::{self, SkillId},
};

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

    /// Where the blade was between `run[i]` and the next moment: a smooth path through all of them. The blade
    /// turns about the hand, so its direction is blended and not the end point.
    fn between(run: &[(f32, Edge)], i: usize, k: f32) -> (Vec3, Vec3) {
        let at = |i: isize| run[i.clamp(0, run.len() as isize - 1) as usize].1;
        let i = i as isize;
        let near = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        let long = |e: Edge| (e.tip - e.hilt).length();
        let hilt = between(near.map(|e| e.hilt), k);
        let along = between(near.map(|e| (e.tip - e.hilt).normalize_or(Vec3::X)), k);
        let long = long(near[1]).lerp(long(near[2]), k);
        (hilt, hilt + along.normalize_or(Vec3::X) * long)
    }

    /// One stroke from the oldest moment to the blade itself, dry at the start, wet at the edge.
    pub fn paint(&self, c: &mut Canvas, width: f32, paint: Paint) {
        const STEPS: usize = 7;
        // the arm's swing counts, not the run that carries it; slow parts are drawn as nothing
        let arm = |e: &Edge| seen(e.tip - e.hilt).truncate();
        let steps: Vec<(Vec2, bool)> = self
            .edges
            .windows(2)
            .map(|w| {
                let step = arm(&w[1].1) - arm(&w[0].1);
                (step, step.length() / (w[1].0 - w[0].0) > SLOW)
            })
            .collect();
        let Some(end) = steps.iter().rposition(|(_, fast)| *fast) else {
            return;
        };
        // drawing back is not part of the stroke either: it starts where the blade turns round
        let start = (0..end)
            .rev()
            .find(|i| !steps[*i].1 || steps[*i].0.dot(steps[*i + 1].0) < 0.0)
            .map_or(0, |i| i + 1);
        let run = &self.edges[start..=end + 1];
        let age = self.now - run[run.len() - 1].0;
        let (mut inner, mut middle, mut outer) = (Vec::new(), Vec::new(), Vec::new());
        let total = (run.len() - 1) * STEPS;
        for n in 0..=total {
            let i = (n / STEPS).min(run.len() - 2);
            let (hilt, tip) = Self::between(run, i, n as f32 / STEPS as f32 - i as f32);
            let u = n as f32 / total as f32;
            let tip = tip + (tip - hilt).normalize_or_zero() * 10.0;
            let wide = width * (u * 1.15).min(1.0).powf(0.8) * (1.0 - 0.35 * way(age, 0.0, LINGER));
            outer.push(tip);
            middle.push(tip.lerp(hilt, wide * 0.55));
            inner.push(tip.lerp(hilt, wide));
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
            paint.dry(0.5).lean(0.85).fading(0.45 + gone, gone),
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

/// A body hits the ground: dust bursts out from under it to both sides, crumbs hop.
pub fn tumble(cue: Cue) -> Effect {
    let end = cue.contact + 0.85;
    Effect::new(cue, end, |c, t, cue| {
        let s = t - cue.contact;
        if s < 0.0 {
            return;
        }
        c.level(-2.0);
        c.stain(
            cue.to,
            190.0 * settle(way(s, -0.04, 0.10)),
            SOOT.alpha(0.55 * (1.0 - way(s, 0.10, 0.80))),
        );
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let n = i as f32;
            let at = cue.to + Vec3::X * 62.0 * side;
            c.level(-1.0 + 2.0 * n);
            c.dust(at, s - 0.03 * n, 0.8, 175.0, 9, SCUFF.seed(23.0 + 8.0 * n));
        }
        c.level(2.0);
        stones(c, cue.to, s, 9, 430.0, 15.0, EARTH.seed(12.0));
    })
}

/// Somebody pushes off or comes down hard: dust around their feet.
pub fn scuff(feet: Vec3, force: f32) -> Effect {
    let cue = Cue {
        from: feet,
        to: feet,
        contact: 0.0,
        seed: feet.x.fract() * 9.0,
    };
    Effect::new(cue, 0.6, move |c, t, cue| {
        let (count, radius) = ((4.0 + 4.0 * force) as usize, 60.0 + 70.0 * force);
        c.level(-1.0);
        c.dust(cue.to, t, 0.6, radius, count, SCUFF.seed(cue.seed));
        if force > 0.7 {
            c.level(1.0);
            let crumbs = (5.0 * force) as usize;
            stones(
                c,
                cue.to,
                t,
                crumbs,
                330.0 * force,
                10.0,
                EARTH.seed(cue.seed),
            );
        }
    })
}

/// The wind wipes a beaten foe off the picture: the ink it was drawn with blows away in dry strokes.
pub fn parting() -> Effect {
    Effect::new(Site::foe(0.0), 0.62, |c, t, cue| {
        for i in 0..22 {
            let n = i as f32;
            let start = 0.014 * n;
            let k = way(t, start, start + 0.24 + 0.10 * dice(n));
            if k <= 0.0 || k >= 1.0 {
                continue;
            }
            let from = cue.to
                + Vec3::new(
                    110.0 * throw(n),
                    10.0 + 120.0 * dice(n + 0.3),
                    26.0 * throw(n + 0.6),
                );
            let drift =
                |s: f32| from + Vec3::new(230.0 * s, 120.0 * s + 14.0 * (5.0 * s + n).sin(), 0.0);
            let paint = if i % 4 == 3 { CLOUD } else { SUMI };
            c.level(if i % 3 == 0 { -1.0 } else { 1.0 });
            c.stroke(
                &trace((k - 0.45).max(0.0), k, 10, drift),
                (9.0 + 17.0 * dice(n + 0.7)) * (1.0 - 0.5 * k),
                sweep,
                paint.dry(0.9).seed(n).fading(0.4 + 0.6 * k, k * k),
            );
        }
        c.shine(cue.to, 0xa8dcff, 0.7 * pulse(t, 0.6), 220.0);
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

/// One pull of a wide brush through `at`. It is there within two frames, never as a mere stub, and dries
/// from its start.
fn slash(c: &mut Canvas, at: Vec3, slant: f32, long: f32, s: f32, life: f32, paint: Paint) {
    let k = settle(way(s, -0.03, 0.045));
    let gone = way(s, 0.06, life);
    if k < 0.3 || gone >= 1.0 {
        return;
    }
    let dir = Vec3::new(slant.cos(), slant.sin(), 0.0);
    let side = Vec3::new(-dir.y, dir.x, 0.0);
    let (a, b) = (at - dir * long * 0.5, at + dir * long * 0.5);
    let path = curve(a, at + side * long * 0.13, b, 30);
    let to = ((path.len() - 1) as f32 * k) as usize;
    gash(
        c,
        &path[..=to],
        (long * 0.10).min(66.0),
        1.0,
        blade,
        paint.seed(slant + 5.0).fading(0.12 + gone * 1.1, gone),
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
                let p = at + a * (82.0 + 14.0 * j as f32);
                let long = 21.0 + 4.0 * j as f32;
                let paint = GOLD.dry(0.1).seed((i * 3 + j) as f32).alpha(on).worn(gone);
                let halves = if (i * 5 + j) % 3 == 0 {
                    vec![(-1.0, -0.24), (0.24, 1.0)]
                } else {
                    vec![(-1.0, 1.0)]
                };
                for (from, to) in halves {
                    let (a, b) = (p + side * long * from, p + side * long * to);
                    c.stroke(&[a, a.lerp(b, 0.5), b], 9.0, even, paint);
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
            c.level(-1.5);
            c.mark(
                Mark::Splat(3),
                at - NEARER * 90.0,
                Vec2::new(560.0, 430.0) * (0.75 + 0.3 * settle(s * 6.0)),
                0.3,
                SUMI.worn(0.04 + way(s, 0.12, 0.60)),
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
            stones(c, cue.to, s, 14, 760.0, 32.0, EARTH.seed(77.0));
        }
        let glare = pulse(s, 0.16) + 0.6 * pulse(s - 0.105, 0.14) + pulse(s - 0.225, 0.25);
        c.shine(cue.to, 0xffdf9a, 2.4 * glare, 420.0);
    })
}

// ---------------------------------------------------------------------------
// Foes and companions
// ---------------------------------------------------------------------------

/// What a foe's blow looks like, after the move it is struck with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Assault {
    Claws,
    /// Two blades swung from both sides.
    Blades,
    Fangs,
    /// An open palm: what hits is the air before it.
    Palm,
    /// Comes down with its weight, all of it at 1.
    Slam(f32),
    /// Sent across from where the foe stands.
    Curse,
    /// The foe has mastered one of the arts itself.
    Art(SkillId),
}

pub fn assault(kind: Assault, contact: f32) -> Effect {
    let cue = Site::hero(contact);
    match kind {
        Assault::Claws => Effect::new(cue, contact + 0.46, claws),
        Assault::Blades => Effect::new(cue, contact + 0.46, blades),
        Assault::Fangs => Effect::new(cue, contact + 0.46, fangs),
        Assault::Palm => Effect::new(cue, contact + 0.60, palm),
        Assault::Slam(force) => {
            Effect::new(cue, contact + 0.95, move |c, t, cue| slam(c, t, cue, force))
        }
        Assault::Curse => Effect::new(cue, contact + 0.65, curse),
        Assault::Art(id) => returned(skill::skill(id).vfx, cue),
    }
}

/// Blood that leaves the wound in ink, red only where it thins out.
fn spatter(c: &mut Canvas, at: Vec3, s: f32, towards: Vec3, scatter: f32) {
    c.flicks(
        at,
        s,
        Throw {
            count: 10,
            speed: 900.0,
            towards,
            scatter,
            life: 0.4,
            size: 8.0,
            ..default()
        },
        Paint::new(BLOOD.ink, BLOOD.ink, BLOOD.body),
    );
}

fn claws(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let at = cue.to + UP * 150.0 + NEARER * 140.0;
    // down and across; the rips lie side by side, the outer ones shorter and later
    let down = Vec2::new(-0.62, -0.78);
    let aside = down.perp();
    let on_picture = |p: Vec2| at + Vec3::X * p.x + SKY * p.y;
    for (i, (off, from, long)) in [
        (-66.0, 72.0, 150.0),
        (-24.0, 128.0, 250.0),
        (20.0, 116.0, 236.0),
        (62.0, 88.0, 168.0),
    ]
    .into_iter()
    .enumerate()
    {
        let n = i as f32;
        let late = 0.010 * (n - 1.2).abs();
        let k = settle(way(s, -0.034 + late, 0.030 + late));
        let gone = way(s, 0.07 + 0.02 * n, 0.32 + 0.03 * n);
        if k <= 0.0 {
            continue;
        }
        let start = aside * off - down * from;
        let path = curve(
            on_picture(start),
            on_picture(start + down * long * 0.5 * k + aside * 13.0 * k),
            on_picture(start + down * long * k),
            14,
        );
        c.level(3.0);
        c.stroke(&path, 30.0, claw, SUMI.dry(0.55).seed(n).worn(0.05 + gone));
        c.stroke(
            &path,
            12.0,
            claw,
            BLOOD
                .shine(0.25)
                .dry(0.5)
                .lean(0.3)
                .seed(n + 0.5)
                .worn(0.05 + gone),
        );
    }
    spatter(c, at, s, Vec3::new(down.x, down.y, 0.0), 0.35);
}

fn blades(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let at = cue.to + UP * 150.0 + NEARER * 140.0;
    c.level(3.0);
    for (i, side) in [1.0, -1.0].into_iter().enumerate() {
        let late = 0.024 * i as f32;
        let k = settle(way(s, -0.050 + late, 0.026 + late));
        let gone = way(s, 0.07 + late, 0.32 + late);
        if k <= 0.0 || gone >= 1.0 {
            continue;
        }
        // from the shoulder on one side to the hip on the other, bowed like the arm that swings it
        let on_picture = |x: f32, y: f32| at + Vec3::X * side * x + SKY * y;
        let (from, bow, to) = (
            on_picture(134.0, 102.0),
            on_picture(-20.0, 54.0),
            on_picture(-126.0, -112.0),
        );
        let path = trace(0.0, k, 18, |u| from.lerp(bow, u).lerp(bow.lerp(to, u), u));
        gash(
            c,
            &path,
            29.0,
            side,
            blade,
            BLOOD.seed(3.0 + i as f32).fading(gone, gone * gone),
        );
    }
    spatter(c, at, s, Vec3::NEG_Y, 0.8);
    c.shine(cue.to, 0xff8050, 0.9 * pulse(s, 0.2), 200.0);
}

fn fangs(c: &mut Canvas, t: f32, cue: &Cue) {
    const BONE: Paint = Paint::new(0x2a0a10, 0xd6c4a2, 0xfffaea).dry(0.2);
    let s = t - cue.contact;
    let at = cue.to + Vec3::X * 8.0 + UP * 146.0 + NEARER * 140.0;
    let open = 1.0 - rush(way(s, -0.12, 0.0));
    let there = way(s, -0.14, -0.08);
    let gone = way(s, 0.05, 0.24);
    if there <= 0.0 || gone >= 1.0 {
        return;
    }
    let (across, along) = (Vec2::from_angle(-0.22), Vec2::from_angle(-0.22).perp());
    let on_picture = |x: f32, y: f32| {
        let p = across * x + along * y;
        at + Vec3::X * p.x + SKY * p.y
    };
    c.level(3.0);
    for jaw in [-1.0, 1.0] {
        // shut, the two rows stand in each other's gaps
        let gum = |x: f32| jaw * (112.0 * open + 34.0 - 0.0026 * x * x);
        let shift = if jaw > 0.0 { 0.0 } else { 14.0 };
        c.stroke(
            &trace(-1.0, 1.0, 14, |u| on_picture(u * 108.0, gum(u * 108.0))),
            26.0,
            needle,
            SUMI.dry(0.7).seed(jaw).alpha(0.9 * there).worn(gone),
        );
        for (i, (x, long)) in [
            (-78.0, 40.0),
            (-47.0, 82.0),
            (-16.0, 52.0),
            (14.0, 52.0),
            (44.0, 78.0),
            (72.0, 36.0),
        ]
        .into_iter()
        .enumerate()
        {
            let x = x + shift;
            let long = if jaw > 0.0 { long } else { 0.85 * long };
            let root = gum(x) + jaw * 5.0;
            c.stroke(
                &curve(
                    on_picture(x, root),
                    on_picture(x + 5.0, root - jaw * long * 0.5),
                    on_picture(x * 0.9, root - jaw * long),
                    8,
                ),
                0.17 * long + 9.0,
                thorn,
                BONE.alpha(there).seed(i as f32 + jaw).worn(gone),
            );
        }
    }
    spatter(c, at, s, Vec3::Y, 1.6);
}

fn palm(c: &mut Canvas, t: f32, cue: &Cue) {
    /// Pressed air, with a little of the night it comes from.
    const BREATH: Paint = Paint::new(0x17111f, 0x9488ac, 0xf8f3f6);
    let s = t - cue.contact;
    let at = cue.to + Vec3::X * 40.0 + UP * 150.0;
    c.level(3.0);
    gather(
        c,
        at + NEARER * 60.0,
        s + 0.26,
        0.26,
        120.0,
        BREATH.dry(0.5),
    );
    if s < -0.03 {
        return;
    }
    // it goes in at the chest, through the body, and out at the back in ever smaller rings
    for (i, (start, x, size, near)) in [
        (-0.03, 0.0, 128.0, 60.0),
        (0.03, -98.0, 88.0, -60.0),
        (0.08, -172.0, 62.0, -60.0),
    ]
    .into_iter()
    .enumerate()
    {
        let k = settle(way(s, start, start + 0.18));
        let gone = way(s, start + 0.06, start + 0.30);
        if k <= 0.0 || gone >= 1.0 {
            continue;
        }
        let middle = at + Vec3::X * (x - 40.0 * k) + NEARER * near;
        c.level(if near > 0.0 { 3.0 } else { -1.0 });
        // two strokes that do not quite meet
        for (from, sweep) in [(1.3, 2.9), (4.5, 2.2)] {
            let arc = |by: f32| {
                let r = size * (0.24 + 0.76 * k) + by;
                trace(0.0, 1.0, 20, |u| {
                    let a = from + 0.5 * i as f32 + sweep * u;
                    middle + Vec3::X * 0.34 * r * a.cos() + SKY * r * a.sin()
                })
            };
            let wide = 0.22 * size;
            c.stroke(
                &arc(5.0),
                1.3 * wide,
                needle,
                SUMI.dry(0.95).alpha(0.7).worn(gone),
            );
            c.stroke(
                &arc(0.0),
                wide,
                needle,
                BREATH.dry(0.7).shine(0.2).seed(from + i as f32).worn(gone),
            );
        }
    }
    for i in 0..11 {
        let n = i as f32;
        let off = (n - 5.0) * 17.0 + 8.0 * throw(n);
        let late = 0.012 * dice(n + 0.4);
        let k = settle(way(s, late, 0.09 + late));
        let gone = way(s, 0.05 + late, 0.28 + 0.08 * dice(n));
        if k <= 0.0 || gone >= 1.0 {
            continue;
        }
        let front = i % 3 == 0;
        let long = (350.0 - 1.6 * off.abs()) * (0.7 + 0.4 * dice(n + 0.2));
        let from = at - Vec3::X * 40.0 + SKY * off + NEARER * if front { 60.0 } else { -60.0 };
        let to = from - Vec3::X * long + SKY * 0.5 * off;
        c.level(if front { 3.0 } else { -1.0 });
        c.stroke(
            &trace(0.0, k, 8, |u| from.lerp(to, u)),
            14.0 + 11.0 * dice(n + 0.6),
            sweep,
            if i % 4 == 1 { SUMI } else { BREATH }
                .dry(0.8)
                .seed(n)
                .fading(gone.sqrt(), gone * gone),
        );
    }
    c.level(3.0);
    c.flicks(
        at + NEARER * 60.0,
        s,
        Throw {
            count: 9,
            speed: 1100.0,
            towards: Vec3::NEG_X,
            scatter: 0.55,
            life: 0.4,
            size: 8.0,
            ..default()
        },
        BREATH,
    );
    c.dust(cue.to - Vec3::X * 40.0, s, 0.5, 110.0, 6, DUST.seed(6.0));
    c.shine(cue.to, 0xd8cfe4, pulse(s, 0.25), 240.0);
}

fn slam(c: &mut Canvas, t: f32, cue: &Cue, force: f32) {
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
        440.0 * force * settle(way(s, -0.02, 0.06)),
        0.5,
        CRACK.worn(gone),
    );
    c.ring(
        at,
        (60.0 + 200.0 * settle(way(s, 0.0, 0.5))) * force,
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
        let foot = at + around(a) * 118.0 * force;
        c.level(if back { -1.0 } else { 1.0 });
        let tall = (70.0 + 50.0 * dice(n)) * force * if back { 1.0 } else { 0.5 };
        c.crag(
            foot,
            foot + (around(a) * 0.35 + UP) * tall * up,
            56.0 * force,
            EARTH.seed(n),
        );
    }
    c.level(3.0);
    c.dust(at, s, 0.75, 190.0 * force, 10, DUST.seed(3.0));
    stones(
        c,
        at,
        s,
        (14.0 * force) as usize,
        720.0 * force,
        32.0 * force,
        EARTH.seed(41.0),
    );
    c.shine(at, 0xff8050, 1.6 * force * pulse(s, 0.3), 260.0);
}

fn curse(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let from = cue.from + Vec3::new(-60.0, 190.0, 30.0);
    let to = cue.to + UP * 145.0 + NEARER * 80.0;
    // it gathers as a turning blot
    let leave = cue.contact - 0.22;
    let swell = settle(way(t, 0.0, leave));
    let left = way(t, leave, leave + 0.12);
    if left < 1.0 {
        c.level(1.0);
        c.mark(
            Mark::Splat(2),
            from,
            Vec2::splat(150.0 * swell * (1.0 - 0.5 * left)),
            t * 5.0,
            GLOOM.dry(0.8).worn(left),
        );
        for i in 0..5 {
            let a = i as f32 * TAU / 5.0 + t * 7.0;
            let path = trace(0.0, 1.0, 10, |u| {
                from + facing(a + u * 1.9) * (96.0 - 52.0 * u) * swell
            });
            let paint = if i % 2 == 0 { BLOOD } else { GLOOM };
            c.stroke(&path, 15.0, sweep, paint.dry(0.5).seed(i as f32).worn(left));
        }
    }
    // four souls are let go, one after the other, and wail their way across
    for i in 0..4 {
        let n = i as f32;
        let lane = [0.2, -1.0, 1.0, -0.3][i];
        let k = way(t, leave + 0.018 * n, cue.contact + 0.018 * n);
        let bow = Vec3::new(0.0, 150.0 * lane, 90.0 * lane);
        let path = |u: f32| {
            let mid = from.lerp(to, 0.45) + bow;
            from.lerp(mid, u).lerp(mid.lerp(to, u), u)
                + SKY * 20.0 * (u * 11.0 - t * 14.0 + n).sin() * (1.0 - u)
        };
        let gone = way(s, 0.02, 0.16);
        if k > 0.0 && gone < 1.0 {
            c.level(1.0 + 0.1 * n);
            soul(
                c,
                &path,
                0.35 * k + 0.65 * k * k,
                104.0 - 9.0 * n,
                SPITE.seed(n).worn(gone),
            );
        }
    }
    if s >= 0.0 {
        let gone = way(s, 0.05, 0.45);
        c.level(-1.0);
        c.mark(
            Mark::Splat(0),
            to - NEARER * 200.0,
            Vec2::splat(300.0 + 90.0 * settle(s * 6.0)),
            0.8,
            GLOOM.dry(0.8).worn(0.03 + gone),
        );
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
        c.level(3.0);
        c.flicks(
            to,
            s,
            Throw {
                count: 14,
                speed: 1000.0,
                scatter: 0.7,
                life: 0.45,
                size: 9.0,
                ..default()
            },
            SPITE,
        );
    }
    c.shine(cue.from, 0xc03a5a, 0.8 * swell * (1.0 - left), 220.0);
    c.shine(cue.to, 0xc03a5a, 1.7 * pulse(s, 0.35), 260.0);
}

/// The rip of a claw: set down hard, torn out to a long point.
fn claw(u: f32) -> f32 {
    (u * 7.0).min(1.0) * (1.0 - u).powf(0.6) * (0.86 + 0.14 * (u * 37.0).sin())
}

/// A scroll of cloud as in old embroidery: it climbs `high` from `foot`, then curls in on itself towards
/// `turn`, -1 or 1.
fn scroll(foot: Vec3, high: f32, size: f32, turn: f32) -> impl Fn(f32) -> Vec3 {
    const CLIMB: f32 = 0.40;
    move |u| {
        let v = (u - CLIMB) / (1.0 - CLIMB);
        if v < 0.0 {
            let up = u / CLIMB;
            let bow = 0.5 * size * (up * PI).sin().powi(2);
            foot + UP * high * up - Vec3::X * turn * bow
        } else {
            let r = size * (1.0 - 0.72 * v);
            let a = PI * (1.0 - 2.35 * v);
            foot + UP * (high + r * a.sin()) + Vec3::X * turn * (size + r * a.cos())
        }
    }
}

/// Something does the hero good, a companion's help or a potion: scrolls of cloud climb on both sides of
/// the body, and what they carry goes on rising. It starts `late`, when another comes first.
pub fn blessing(paint: Paint, late: f32) -> Effect {
    Effect::new(Site::hero(0.0), late + 1.2, move |c, t, cue| {
        let (t, seed) = (t - late, 9.0 * late);
        if t < 0.0 {
            return;
        }
        let gone = way(t, 0.60, 1.10);
        let on = settle(way(t, 0.0, 0.25)) * (1.0 - gone);
        c.level(-3.0);
        c.wash(
            cue.to + UP * 120.0 - NEARER * 60.0,
            Vec2::new(150.0, 200.0),
            Paint::new(0, paint.body, paint.light)
                .shine(0.4)
                .alpha(0.45 * on),
        );
        c.level(-2.0);
        c.ring(
            cue.to,
            70.0 + 62.0 * settle(way(t, 0.0, 0.7)),
            21.0,
            seed,
            5.4,
            enso,
            paint.dry(0.75).seed(seed).worn(gone),
        );
        for (i, (x, y, z, high, size)) in [
            (82.0, 2.0, 40.0, 104.0, 47.0),
            (-88.0, 18.0, 40.0, 88.0, 42.0),
            (60.0, 128.0, -50.0, 92.0, 36.0),
            (-56.0, 138.0, -50.0, 106.0, 41.0),
        ]
        .into_iter()
        .enumerate()
        {
            let n = i as f32 + seed;
            let start = 0.075 * i as f32;
            let drawn = settle(way(t, start, start + 0.44));
            let dried = way(t, start + 0.42, start + 0.88);
            if drawn <= 0.0 || dried >= 1.0 {
                continue;
            }
            let foot =
                cue.to + Vec3::new(x + 12.0 * throw(n), y + 16.0 * throw(n + 0.5) + 52.0 * t, z);
            c.level(if z < 0.0 { -1.0 } else { 1.0 });
            c.stroke(
                &trace(0.0, drawn, 40, scroll(foot, high, size, x.signum())),
                0.56 * size,
                sweep,
                paint
                    .dry(0.62)
                    .shine(0.2)
                    .seed(n)
                    .fading(dried.sqrt(), dried * dried),
            );
        }
        c.level(2.0);
        for i in 0..10 {
            let n = i as f32 * 2.4 + seed;
            let k = way(t, 0.12 + 0.045 * i as f32, 0.66 + 0.05 * i as f32);
            if k > 0.0 && k < 1.0 {
                let p = cue.to
                    + around(n) * (40.0 + 52.0 * dice(n))
                    + UP * (20.0 + 230.0 * k * (0.7 + 0.5 * dice(n + 0.3)));
                let up = (UP + Vec3::X * 0.3 * throw(n)) * (13.0 - 6.0 * k);
                c.stroke(
                    &[p - up, p, p + up],
                    8.0 * (1.0 - k).sqrt(),
                    needle,
                    Paint::new(paint.body, paint.light, 0xffffff)
                        .dry(0.0)
                        .shine(0.3),
                );
            }
        }
        c.shine(cue.to, paint.light, on, 220.0);
    })
    .staying_with(Host::Hero)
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
        // between the samples the tip stays on its circle, and it does not turn a corner at them
        let run: Vec<_> = (0..6).map(|i| (i as f32, edge(i))).collect();
        let tips: Vec<Vec3> = (0..40)
            .map(|n| Trail::between(&run, n / 8, (n % 8) as f32 / 8.0).1)
            .collect();
        assert!(tips.iter().all(|tip| (tip.length() - 150.0).abs() < 0.5));
        for w in tips.windows(3) {
            let corner = (w[1] - w[0]).angle_between(w[2] - w[1]);
            assert!(corner < 0.2, "a corner of {corner}");
        }
    }

    #[test]
    fn drawing_the_blade_back_is_not_part_of_the_stroke() {
        let edge = |a: f32| Edge {
            hilt: Vec3::ZERO,
            tip: Vec3::new(a.cos(), a.sin(), 0.0) * 150.0,
        };
        let painted = |angles: &[f32]| {
            let mut trail = Trail::default();
            for a in angles {
                trail.advance(1.0 / 60.0, Some(edge(*a)));
            }
            let mut c = Canvas::default();
            trail.paint(&mut c, 0.6, STEEL);
            c.position.len()
        };
        assert_eq!(
            painted(&[1.0, 1.5, 2.0, 1.4, 0.8, 0.2]),
            painted(&[2.0, 1.4, 0.8, 0.2])
        );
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
            tumble(Site::foe(0.46)),
            parting(),
            assault(Assault::Claws, 0.36),
            assault(Assault::Blades, 0.36),
            assault(Assault::Fangs, 0.36),
            assault(Assault::Palm, 0.36),
            assault(Assault::Slam(1.0), 0.36),
            assault(Assault::Curse, 0.36),
            blessing(WATER, 0.3),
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
