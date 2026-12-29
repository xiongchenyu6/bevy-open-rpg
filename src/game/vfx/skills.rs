//! The twenty skills. Each has a silhouette and a rhythm of its own.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{Cue, Effect, canvas::*};
use crate::game::roguelike::skill::VfxStyle;

// ---------------------------------------------------------------------------
// Pigments: ink, body, light
// ---------------------------------------------------------------------------

/// Plain ink, for shadows of strokes, cuts and blots.
pub const SUMI: Paint = Paint::new(0x0b0d12, 0x14171f, 0x2a2f3a);
pub const STEEL: Paint = Paint::new(0x1f4a5c, 0x9fcdd4, 0xf4fbf6);
pub const GOLD: Paint = Paint::new(0x7a4c14, 0xe8c676, 0xfff8e4);
pub const FIRE: Paint = Paint::new(0x5a1208, 0xe2491a, 0xffc552);
pub const EMBER: Paint = Paint::new(0x7a1c08, 0xf0702a, 0xffd57a);
pub const SOOT: Paint = Paint::new(0x120c0c, 0x3a2a28, 0x7d5a4a);
pub const ICE: Paint = Paint::new(0x173a63, 0x6fa9d6, 0xeef8fa);
pub const RIME: Paint = Paint::new(0x3f6f9a, 0x86b6d8, 0xd9edf4);
pub const THUNDER: Paint = Paint::new(0x1c1046, 0x7c58dc, 0xf6ecff);
pub const WIND: Paint = Paint::new(0x17392f, 0x7cbf9c, 0xeef7dc);
pub const EARTH: Paint = Paint::new(0x24160c, 0x9a6a38, 0xe2bd7c);
pub const DUST: Paint = Paint::new(0x4c3b2c, 0x9c8668, 0xd8c6a2);
/// Broken paving: the lip of a break catches light, the break itself is dark.
pub const CRACK: Paint = Paint::new(0xb4a586, 0x1c1814, 0x0a0a0d);
pub const WATER: Paint = Paint::new(0x0c2745, 0x2c7aa8, 0xdaf1f0);
pub const WOOD: Paint = Paint::new(0x11230f, 0x47803a, 0xc6d873);
pub const VENOM: Paint = Paint::new(0x16240a, 0x5d8f1f, 0xcfe860);
pub const VENOM_MIST: Paint = Paint::new(0x1d1a2b, 0x4c5a35, 0x9ab25a);
pub const MOON: Paint = Paint::new(0x6a688c, 0xd8d2a8, 0xfffdf0);
pub const NIGHT: Paint = Paint::new(0x15162a, 0x2c2e4e, 0x6a6c9a);
pub const CLOUD: Paint = Paint::new(0x5a5c84, 0xa6a8c8, 0xf4f4fa);
pub const GHOST: Paint = Paint::new(0x0d2a2c, 0x2f8f80, 0xbdf7da);
pub const GLOOM: Paint = Paint::new(0x0d0716, 0x32184a, 0x7a4a96);
pub const BLOOD: Paint = Paint::new(0x26060c, 0x9c1c26, 0xf0855a);
pub const LOTUS: Paint = Paint::new(0x4a0a14, 0xd2383a, 0xffd9b8);

/// Seconds from the cast to the moment each skill lands on its target. Damage, hit-stop and the shock
/// of the picture follow this beat.
pub fn contact_secs(style: VfxStyle) -> f32 {
    match style {
        VfxStyle::SwordGleam => 0.40,
        VfxStyle::CinderMeteor => 0.48,
        VfxStyle::FrostLance => 0.48,
        VfxStyle::StormChain => 0.28,
        VfxStyle::EarthRift => 0.34,
        VfxStyle::TidalDragon => 0.38,
        VfxStyle::ThornCage => 0.38,
        VfxStyle::SoulLantern => 0.24,
        VfxStyle::KarmaLotus => 0.34,
        VfxStyle::GlacierCrown => 0.46,
        VfxStyle::ThunderPrison => 0.34,
        VfxStyle::BladeStorm => 0.34,
        VfxStyle::WhaleBreath => 0.36,
        VfxStyle::Starfall => 1.02,
        VfxStyle::Eclipse => 0.42,
        VfxStyle::SwordArray => 0.88,
        VfxStyle::WindSpiral
        | VfxStyle::MoonHalo
        | VfxStyle::MountainAegis
        | VfxStyle::WorldTreeBloom => 0.0,
    }
}

pub fn skill(style: VfxStyle, from: Vec3, to: Vec3) -> Effect {
    let (life, paint): (f32, fn(&mut Canvas, f32, &Cue)) = match style {
        VfxStyle::SwordGleam => (1.05, sword_gleam),
        VfxStyle::CinderMeteor => (1.75, cinder_meteor),
        VfxStyle::FrostLance => (1.35, frost_lance),
        VfxStyle::StormChain => (0.85, storm_chain),
        VfxStyle::WindSpiral => (1.35, wind_spiral),
        VfxStyle::EarthRift => (1.45, earth_rift),
        VfxStyle::TidalDragon => (1.35, tidal_dragon),
        VfxStyle::ThornCage => (1.45, thorn_cage),
        VfxStyle::MoonHalo => (1.45, moon_halo),
        VfxStyle::SoulLantern => (1.45, soul_lantern),
        VfxStyle::KarmaLotus => (1.55, karma_lotus),
        VfxStyle::GlacierCrown => (1.55, glacier_crown),
        VfxStyle::ThunderPrison => (1.15, thunder_prison),
        VfxStyle::BladeStorm => (1.10, blade_storm),
        VfxStyle::MountainAegis => (1.45, mountain_aegis),
        VfxStyle::WhaleBreath => (1.60, whale_breath),
        VfxStyle::WorldTreeBloom => (1.70, world_tree_bloom),
        VfxStyle::Starfall => (1.95, starfall),
        VfxStyle::Eclipse => (1.45, eclipse),
        VfxStyle::SwordArray => (1.75, sword_array),
    };
    let cue = Cue {
        from,
        to,
        contact: contact_secs(style),
        seed: 0.0,
    };
    Effect::new(cue, life, paint)
}

// ---------------------------------------------------------------------------
// Shared passages
// ---------------------------------------------------------------------------

/// Raised hand of the caster.
fn hand(cue: &Cue) -> Vec3 {
    cue.from + Vec3::new(48.0, 178.0, 20.0)
}

fn chest(at: Vec3) -> Vec3 {
    at + UP * 135.0
}

/// Strokes that curl inwards to a point: breath being gathered.
fn gather(c: &mut Canvas, at: Vec3, t: f32, time: f32, radius: f32, paint: Paint) {
    for i in 0..7 {
        let n = i as f32;
        let k = way(t, n * 0.02, time - 0.02 * (6.0 - n) * 0.5);
        if k <= 0.0 || k >= 1.0 {
            continue;
        }
        let from = TAU * (n / 7.0 + 0.06 * throw(n));
        let far = radius * (0.7 + 0.5 * dice(n));
        let path = trace((k - 0.34).max(0.0), k, 8, |s| {
            let a = from + 2.1 * s;
            at + facing(a) * far * (1.0 - s).powf(1.3)
        });
        c.stroke(
            &path,
            9.0 * (1.0 - 0.5 * k),
            sweep,
            paint.seed(n).alpha((1.0 - k) * 4.0),
        );
    }
}

/// Standing crystals in a circle, the far ones first so that near ones cover them.
#[allow(clippy::too_many_arguments)]
pub(super) fn ice_ring(
    c: &mut Canvas,
    at: Vec3,
    radius: f32,
    count: usize,
    tall: f32,
    width: f32,
    seed: f32,
    paint: Paint,
) {
    let mut spots: Vec<(f32, f32)> = (0..count)
        .map(|i| {
            let n = seed + i as f32 * 1.7;
            (TAU * (i as f32 + 0.35 * throw(n)) / count as f32, n)
        })
        .collect();
    spots.sort_by(|a, b| b.0.sin().total_cmp(&a.0.sin()));
    for (a, n) in spots {
        let out = around(a);
        let foot = at + out * radius * (0.8 + 0.4 * dice(n + 0.2));
        let high = tall * (0.45 + 0.65 * dice(n + 0.4));
        let tip = foot + out * high * (0.25 + 0.25 * dice(n + 0.5)) + UP * high;
        c.spike(
            foot,
            tip,
            width * (0.7 + 0.6 * dice(n + 0.6)),
            paint.seed(n),
        );
    }
}

/// Splinters of ice that fly, fall and lie.
pub(super) fn shatter(c: &mut Canvas, at: Vec3, t: f32, count: usize, speed: f32, seed: f32) {
    if t < 0.0 {
        return;
    }
    for i in 0..count {
        let n = seed + i as f32 * 1.9;
        let life = 0.45 + 0.3 * dice(n + 0.1);
        if t > life {
            continue;
        }
        let dir = Vec3::new(throw(n + 0.2), 0.25 + 0.9 * dice(n + 0.3), throw(n + 0.4)).normalize();
        let p = at + dir * speed * (0.4 + 0.6 * dice(n + 0.5)) * t - UP * 900.0 * t * t;
        let p = Vec3::new(p.x, p.y.max(4.0), p.z);
        let turn = n + 9.0 * t * throw(n + 0.6);
        let half = Vec3::new(turn.cos(), turn.sin(), 0.0) * (9.0 + 12.0 * dice(n + 0.7));
        c.spike(
            p - half,
            p + half,
            11.0,
            ICE.seed(n).alpha((life - t) * 6.0),
        );
    }
}

/// Stones thrown up that come down again and lie there for a moment.
fn stones(c: &mut Canvas, at: Vec3, t: f32, count: usize, speed: f32, size: f32, paint: Paint) {
    if t < 0.0 {
        return;
    }
    for i in 0..count {
        let n = paint.seed + i as f32 * 2.3;
        let out = around(TAU * (i as f32 + 0.5 * throw(n)) / count as f32);
        let up = speed * (0.7 + 0.6 * dice(n + 0.2));
        let fall = 2.0 * up / 2600.0;
        let s = t.min(fall);
        let p =
            at + out * (40.0 + 230.0 * dice(n + 0.4) * s / fall) + UP * (up * s - 1300.0 * s * s);
        let big = size * (0.5 + 0.8 * dice(n + 0.6));
        c.mark(
            Mark::Rock,
            p + UP * big * 0.3,
            Vec2::splat(big),
            n + 7.0 * s * throw(n + 0.8),
            paint.dry(1.0).worn(way(t, fall + 0.10, fall + 0.45)),
        );
    }
}

// ---------------------------------------------------------------------------
// 御剑·流光: one sword, one line
// ---------------------------------------------------------------------------

fn sword_gleam(c: &mut Canvas, t: f32, cue: &Cue) {
    let start = cue.from + Vec3::new(-30.0, 262.0, 20.0);
    let hit = chest(cue.to) + NEARER * 40.0;
    let way_on = (hit - start).normalize();
    let end = hit + way_on * 330.0;
    let draw = 0.24;
    // it wakes above the shoulder, with one turn of the brush
    let ready = settle(way(t, 0.0, 0.14));
    if t < 0.42 {
        let fade = 1.0 - way(t, 0.26, 0.42);
        let loop_ = trace(-0.4, -0.4 + 5.4 * ready, 26, |a| {
            start + facing(a) * 66.0 - NEARER * 60.0
        });
        c.stroke(
            &loop_,
            17.0,
            sweep,
            STEEL.dry(0.65).fading(1.0 - fade, 0.6 - 0.6 * fade),
        );
    }
    let flight = rush(way(t, draw, cue.contact)) * 0.999;
    let past = way(t, cue.contact, cue.contact + 0.10);
    let tip = if past > 0.0 {
        hit.lerp(end, settle(past))
    } else {
        start.lerp(hit, flight)
    };
    if t >= draw {
        let gone = way(t, cue.contact + 0.05, 1.0);
        c.level(1.0);
        c.stroke(
            &curve(start, start.lerp(tip, 0.5) - UP * 16.0, tip - UP * 4.0, 20),
            54.0,
            sweep,
            SUMI.dry(0.95)
                .alpha(0.62)
                .seed(2.0)
                .fading(0.35 + gone, 0.15 + gone),
        );
        c.stroke(
            &curve(start, start.lerp(tip, 0.5), tip, 20),
            30.0 * (1.0 - 0.5 * gone),
            sweep,
            STEEL
                .shine(0.55)
                .dry(0.5)
                .lean(0.25)
                .flow(t * 700.0)
                .fading(0.2 + 1.2 * gone, gone * 1.1),
        );
    }
    if past < 1.0 {
        let back = way_on * 46.0 * rush(way(t, 0.12, draw)) * (1.0 - flight);
        c.level(2.0);
        c.arrow(
            Mark::Sword,
            tip - back - way_on * 50.0,
            way_on,
            150.0,
            62.0,
            STEEL.shine(0.35).dry(1.0).alpha(ready).worn(past),
        );
    }
    let s = t - cue.contact;
    if s >= 0.0 {
        // the cut opens across the line of flight
        let cut = settle(way(s, -0.02, 0.07));
        let slant = Vec3::new(-70.0, 150.0, 0.0);
        let at = hit + NEARER * 60.0;
        let gone = way(s, 0.12, 0.42);
        c.level(3.0);
        c.stroke(
            &curve(
                at + slant,
                at + Vec3::new(24.0, 10.0, 0.0),
                at + slant - slant * 2.0 * cut,
                14,
            ),
            30.0,
            needle,
            STEEL.shine(0.4).dry(0.35).worn(gone),
        );
        c.mark(
            Mark::Splat(1),
            at + way_on * 60.0,
            Vec2::new(230.0, 150.0) * (0.7 + 0.3 * cut),
            0.1,
            SUMI.worn(0.05 + gone),
        );
        c.flicks(
            at,
            s,
            Throw {
                count: 12,
                speed: 1300.0,
                towards: way_on,
                scatter: 0.30,
                size: 8.0,
                ..default()
            },
            STEEL.shine(0.4),
        );
    }
    c.shine(
        tip.with_y(0.0),
        0x9fe4f0,
        0.8 * ready * (1.0 - way(s, 0.0, 0.3)) + 1.8 * pulse(s, 0.25),
        280.0,
    );
}

// ---------------------------------------------------------------------------
// 烈焰·陨星: a rock on fire falls out of the sky
// ---------------------------------------------------------------------------

fn cinder_meteor(c: &mut Canvas, t: f32, cue: &Cue) {
    let sky = cue.to + Vec3::new(-420.0, 760.0, -60.0);
    let hit = cue.to + UP * 40.0;
    let k = way(t, 0.10, cue.contact).powf(1.7);
    let s = t - cue.contact;
    gather(c, hand(cue), t, 0.30, 90.0, FIRE);
    if s < 0.0 {
        // its shadow finds the place first
        c.level(-2.0);
        c.stain(cue.to, 60.0 + 110.0 * k, SOOT.alpha(0.75 * k));
        let at = sky.lerp(hit, k);
        let back = (sky - hit).normalize();
        let on = way(t, 0.10, 0.16);
        c.level(1.0);
        for i in 0..3 {
            let n = i as f32;
            let side = Vec3::new(back.y, -back.x, 0.0) * 26.0 * (n - 1.0);
            let far = at + back * (330.0 - 60.0 * n);
            let wave = Vec3::new(back.y, -back.x, 0.0) * 24.0 * (t * 40.0 + n * 2.0).sin();
            c.stroke(
                &curve(
                    far + side * 1.8,
                    at + back * 150.0 + side + wave,
                    at + side * 0.4,
                    14,
                ),
                74.0,
                sweep,
                SOOT.dry(0.9)
                    .seed(n)
                    .alpha(0.8 * on)
                    .flow(-t * 900.0)
                    .fading(0.75, 0.0),
            );
        }
        for i in 0..5 {
            let n = i as f32;
            let side = Vec3::new(back.y, -back.x, 0.0) * 17.0 * (n - 2.0);
            let far = at + back * (170.0 + 110.0 * dice(n));
            c.stroke(
                &curve(
                    far,
                    at + back * 80.0 + side * 1.6,
                    at - back * 12.0 + side,
                    12,
                ),
                42.0,
                sweep,
                FIRE.shine(0.35)
                    .seed(n)
                    .alpha(on)
                    .flow(-t * 1400.0)
                    .fading(0.55, 0.0),
            );
        }
        c.mark(
            Mark::Rock,
            at,
            Vec2::splat(96.0),
            t * 9.0,
            Paint::new(0x1d0a08, 0x7a2c14, 0xffa040)
                .dry(1.0)
                .shine(0.4)
                .alpha(on),
        );
        c.shine(at.with_y(0.0), 0xff7a2a, 1.6 * k, 340.0);
        return;
    }
    let cool = way(s, 0.10, 1.15);
    c.level(-2.0);
    c.stain(
        cue.to,
        215.0,
        SOOT.alpha(0.8 * (1.0 - rush(way(s, 0.5, 1.25)))),
    );
    c.decal(
        Mark::Cracks,
        cue.to,
        430.0 * settle(way(s, -0.03, 0.08)),
        0.7,
        Paint::new(0x2a0805, 0xd8431a, 0xffc552)
            .shine(0.6 * (1.0 - cool))
            .worn(rush(way(s, 0.35, 1.2))),
    );
    // the blast: tongues thrown outwards, tallest at the back
    for i in 0..13 {
        let n = i as f32;
        let a = TAU * (n / 13.0 + 0.02 * throw(n));
        let life = way(s, -0.05 + 0.012 * (i % 3) as f32, 0.40 + 0.28 * dice(n));
        if life >= 1.0 {
            continue;
        }
        let out = around(a);
        let foot = cue.to + out * (34.0 + 74.0 * settle(life));
        let tall = 175.0 + 150.0 * dice(n + 0.3) + 60.0 * a.sin();
        c.level(if a.sin() > 0.0 { -1.0 } else { 2.0 });
        let tall = if a.sin() > 0.0 { tall } else { tall * 0.42 };
        c.flame(foot, tall, 74.0, s, life, FIRE.shine(0.35).seed(n));
    }
    c.level(3.0);
    c.dust(cue.to, s, 0.85, 190.0, 10, SOOT.seed(3.0).alpha(0.85));
    stones(
        c,
        cue.to,
        s,
        9,
        760.0,
        34.0,
        Paint::new(0x1d0a08, 0x5a2a1c, 0xe07a3a).seed(5.0),
    );
    c.flicks(
        cue.to + UP * 50.0,
        s,
        Throw {
            count: 22,
            speed: 1250.0,
            scatter: 0.62,
            life: 0.75,
            size: 8.0,
            ..default()
        },
        EMBER.shine(0.6),
    );
    // smoke stands over the place
    for i in 0..5 {
        let n = i as f32;
        let k = way(s, 0.10 + 0.05 * n, 0.85 + 0.08 * n);
        if k > 0.0 && k < 1.0 {
            let at =
                cue.to + Vec3::new(38.0 * throw(n), 70.0 + 45.0 * n + 130.0 * settle(k), -50.0);
            let size = 90.0 + 80.0 * settle(k);
            c.level(-1.0);
            c.mark(
                Mark::Puff(i),
                at,
                Vec2::new(size * 1.2, size),
                0.5 * throw(n),
                SOOT.alpha(0.7).worn(0.2 + 0.8 * k),
            );
        }
    }
    c.shine(
        cue.to,
        0xff6a20,
        3.0 * pulse(s, 0.45) + 0.8 * (1.0 - cool),
        420.0,
    );
}

// ---------------------------------------------------------------------------
// 玄冰·霜枪: a spear of ice, thrown flat; ice bursts out behind
// ---------------------------------------------------------------------------

fn frost_lance(c: &mut Canvas, t: f32, cue: &Cue) {
    let grip = cue.from + Vec3::new(20.0, 232.0, 30.0);
    let hit = chest(cue.to) + UP * 10.0;
    let dir = (hit - grip).normalize();
    let throw_at = 0.30;
    let grow = settle(way(t, 0.04, 0.24));
    let s = t - cue.contact;
    let k = way(t, throw_at, cue.contact).powf(1.4);
    // cold falls from it
    if t < throw_at + 0.12 {
        for i in 0..6 {
            let n = i as f32;
            let u = (t * 2.2 + n / 6.0).fract();
            let at = grip + dir * (n - 2.5) * 34.0 - UP * 70.0 * u;
            c.mark(
                Mark::Puff(i),
                at,
                Vec2::new(54.0, 34.0) * (0.6 + u),
                0.0,
                RIME.dry(0.2).alpha(0.5 * grow).worn(0.35 + 0.65 * u),
            );
        }
    }
    if s < 0.03 {
        let at = grip.lerp(hit, k) - dir * 40.0 * way(t, 0.20, throw_at) * (1.0 - k);
        if k > 0.0 {
            let tail = grip.lerp(at, (k - 0.55).max(0.0) / k.max(0.01));
            c.stroke(
                &[tail, tail.lerp(at, 0.5), at],
                50.0,
                sweep,
                RIME.dry(0.9).alpha(0.8).fading(0.8, 0.1).flow(-t * 900.0),
            );
        }
        let half = dir * 118.0 * grow;
        for (i, off) in [(0, -9.0), (1, 9.0)] {
            c.spike(
                at - half * 0.5 + UP * off,
                at - half * 0.95 + UP * off * 3.2,
                15.0 * grow,
                ICE.seed(i as f32),
            );
        }
        c.spike(
            at - half * 0.9,
            at + half,
            32.0 * grow,
            ICE.shine(0.25).seed(4.0),
        );
        c.shine(at.with_y(0.0), 0x9fd0ff, 0.9 * grow, 240.0);
    }
    if s < 0.0 {
        return;
    }
    let gone = way(s, 0.45, 0.85);
    c.level(-2.0);
    c.stain(
        cue.to + Vec3::X * 40.0,
        210.0 * settle(way(s, -0.02, 0.2)),
        RIME.alpha(0.75 * (1.0 - gone)),
    );
    // the thrust goes on through: crystals fan out on the far side
    let far = cue.to + Vec3::new(16.0, 118.0, -30.0);
    for i in 0..9 {
        let n = i as f32;
        let a = -0.75 + 1.7 * (n + 0.3 * throw(n)) / 8.0;
        let long =
            (150.0 + 130.0 * dice(n + 0.2)) * settle(way(s, -0.035 + 0.008 * (i % 3) as f32, 0.07));
        let out = Vec3::new(a.cos(), a.sin(), 0.35 * throw(n + 0.4));
        c.level(-1.0);
        c.spike(
            far + out * 14.0,
            far + out * long,
            36.0,
            ICE.shine(0.15).seed(n).worn(gone),
        );
    }
    c.level(1.0);
    ice_ring(
        c,
        cue.to,
        62.0,
        7,
        92.0 * settle(way(s, 0.0, 0.12)),
        28.0,
        8.0,
        ICE.worn(gone),
    );
    c.level(2.0);
    c.mark(
        Mark::Burst,
        hit + NEARER * 90.0,
        Vec2::splat(250.0 * (0.75 + 0.5 * settle(s * 6.0))),
        0.2,
        ICE.shine(0.5).dry(0.4).worn(0.1 + way(s, 0.02, 0.22)),
    );
    shatter(c, hit, s, 16, 900.0, 3.0);
    shatter(c, far, s - 0.45, 12, 420.0, 40.0);
    c.shine(
        cue.to,
        0x9fd0ff,
        2.2 * pulse(s, 0.4) + 0.4 * (1.0 - gone),
        320.0,
    );
}

// ---------------------------------------------------------------------------
// 奔雷·天链: lightning leaps, and leaps again
// ---------------------------------------------------------------------------

fn storm_chain(c: &mut Canvas, t: f32, cue: &Cue) {
    let palm = hand(cue);
    let hit = chest(cue.to);
    let charge = way(t, 0.0, 0.18);
    // it crackles round the hand
    if t < cue.contact {
        let beat = (t * 30.0).floor();
        for i in 0..4 {
            let n = beat * 3.1 + i as f32;
            let out = Vec3::new(throw(n), throw(n + 0.3), 0.0).normalize_or(Vec3::X)
                * (24.0 + 52.0 * charge);
            c.stroke(
                &jagged(palm, palm + out, 12.0, n),
                4.5,
                thorn,
                THUNDER.dry(0.0),
            );
        }
        c.wash(
            palm - NEARER * 20.0,
            Vec2::splat(120.0 * charge),
            Paint::new(0x1c1046, 0x3b2590, 0x9a80ea).alpha(0.7),
        );
    }
    // links of the chain: palm to foe, foe to the ground and back, each a new stroke
    let left = cue.to + Vec3::new(-190.0, 0.0, 120.0);
    let right = cue.to + Vec3::new(190.0, 0.0, -60.0);
    let links = [
        (cue.contact - 0.034, palm, hit, 17.0, 62.0),
        (cue.contact + 0.06, hit, left, 11.0, 40.0),
        (cue.contact + 0.10, hit + UP * 40.0, right, 11.0, 40.0),
        (cue.contact + 0.17, palm, hit + UP * 30.0, 14.0, 70.0),
        (cue.contact + 0.24, left, hit, 9.0, 36.0),
        (cue.contact + 0.27, right, hit - UP * 30.0, 9.0, 36.0),
    ];
    c.level(2.0);
    for (i, (at, a, b, width, wild)) in links.into_iter().enumerate() {
        let age = t - at;
        if !(0.0..0.17).contains(&age) {
            continue;
        }
        // holds its shape for two beats, then jumps to another
        let seed = i as f32 * 5.3 + (age / 0.055).floor() * 0.71;
        let thin = 1.0 - (age / 0.17).powi(2);
        c.bolt(
            a,
            b,
            width * thin,
            wild,
            seed,
            THUNDER.shine(0.45).alpha(0.4 + thin),
        );
        if b.y < 1.0 {
            c.level(-1.0);
            c.decal(Mark::Burst, b, 130.0, i as f32, THUNDER.worn(age / 0.17));
            c.level(2.0);
        }
    }
    let s = t - cue.contact;
    if s >= 0.0 {
        c.level(1.0);
        let gone = way(s, 0.10, 0.45);
        c.mark(
            Mark::Splat(3),
            hit + NEARER * 60.0,
            Vec2::splat(230.0),
            0.7,
            Paint::new(0x120a30, 0x2a1a66, 0x7c58dc).worn(0.1 + gone),
        );
        for at in [0.0, 0.17] {
            c.flicks(
                hit,
                s - at,
                Throw {
                    count: 9,
                    speed: 1100.0,
                    scatter: 0.9,
                    weight: 900.0,
                    life: 0.3,
                    size: 5.0,
                    seed: at * 9.0,
                    ..default()
                },
                THUNDER.shine(0.6),
            );
        }
        c.level(-2.0);
        c.stain(
            cue.to,
            150.0,
            Paint::new(0, 0x120a24, 0x120a24).alpha(0.55 * (1.0 - gone)),
        );
    }
    let glare = pulse(s, 0.16) + pulse(s - 0.17, 0.16) * 0.8;
    c.shine(cue.to, 0xb8a0ff, 3.0 * glare, 420.0);
    c.shine(
        cue.from,
        0xb8a0ff,
        0.8 * charge * (1.0 - way(s, 0.0, 0.3)),
        260.0,
    );
}

// ---------------------------------------------------------------------------
// 灵风·回岚: a breeze winds up around the hero and leaves float in it
// ---------------------------------------------------------------------------

fn wind_spiral(c: &mut Canvas, t: f32, cue: &Cue) {
    let base = cue.from;
    let spiral = |lead: f32, wide: f32, high: f32| {
        move |x: f32| {
            let a = lead + x * TAU * 1.6;
            base + around(a) * (wide * (1.0 - 0.35 * x)) + UP * (12.0 + high * x)
        }
    };
    for i in 0..4 {
        let n = i as f32;
        let k = way(t, 0.07 * n, 0.95 + 0.09 * n);
        if k <= 0.0 || k >= 1.0 {
            continue;
        }
        let head = settle(k) * 1.02;
        let path = trace(
            (head - 0.52).max(0.0),
            head,
            26,
            spiral(n * TAU / 4.0 + 0.4, 105.0 + 14.0 * n, 285.0),
        );
        c.stroke(
            &path,
            26.0 - 3.0 * n,
            sweep,
            WIND.dry(0.55)
                .seed(n)
                .lean(0.3)
                .flow(t * 260.0)
                .fading(0.35 + 0.65 * k, rush(k)),
        );
    }
    c.level(-1.0);
    for i in 0..2 {
        let k = way(t, 0.12 * i as f32, 0.7 + 0.12 * i as f32);
        c.ring(
            base,
            60.0 + 110.0 * settle(k),
            22.0,
            i as f32 * 2.6 + 2.0 * k,
            4.4,
            sweep,
            WIND.dry(0.8)
                .seed(i as f32)
                .alpha(0.8)
                .fading(0.4 + k, k * k),
        );
    }
    c.level(0.0);
    for i in 0..12 {
        let n = i as f32;
        let k = way(t, 0.05 + 0.03 * n, 1.0 + 0.03 * n);
        if k <= 0.0 || k >= 1.0 {
            continue;
        }
        let at = spiral(n * 2.4, 80.0 + 70.0 * dice(n), 230.0 + 80.0 * dice(n + 0.4));
        let (p, q) = (at(k * 0.9), at(k * 0.9 + 0.03));
        let turn = (seen(q) - seen(p)).truncate().to_angle() + 0.8 * (t * 7.0 + n).sin();
        let flat = 0.45 + 0.55 * (t * 9.0 + n * 2.0).sin().abs();
        c.mark(
            Mark::Leaf,
            p,
            Vec2::new(44.0, 44.0 * flat),
            turn,
            WOOD.dry(1.0).alpha(k * 8.0).worn(way(k, 0.75, 1.0)),
        );
    }
    let on = way(t, 0.0, 0.2) * (1.0 - way(t, 0.8, 1.3));
    c.shine(base, 0xa8f0c0, 0.9 * on, 260.0);
}

// ---------------------------------------------------------------------------
// 崩岳·地脉: the ground splits towards the foe and slabs close in
// ---------------------------------------------------------------------------

fn earth_rift(c: &mut Canvas, t: f32, cue: &Cue) {
    let a = cue.from + Vec3::X * 60.0;
    let k = way(t, 0.05, cue.contact);
    let s = t - cue.contact;
    let gone = way(s, 0.55, 1.05);
    // the split itself
    let rift: Vec<Vec3> = trace(0.0, 1.0, 22, |u| {
        a.lerp(cue.to, u) + Vec3::NEG_Z * 34.0 * throw((u * 22.0).round()) * (u * PI).sin()
    });
    let seen_to = ((rift.len() - 1) as f32 * k) as usize;
    c.level(-2.0);
    if seen_to >= 2 {
        c.stroke(&rift[..=seen_to], 46.0, needle, SUMI.dry(0.7).worn(gone));
        c.stroke(
            &rift[..=seen_to],
            13.0,
            needle,
            GOLD.shine(0.6).dry(0.4).worn(way(s, 0.05, 0.6)),
        );
    }
    // slabs tip up along it, one after the other
    for i in 0..8 {
        let n = i as f32;
        let u = (n + 0.7) / 8.6;
        let up = settle(way(
            t,
            0.05 + (cue.contact - 0.05) * u,
            0.13 + (cue.contact - 0.05) * u,
        ));
        if up <= 0.0 {
            continue;
        }
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let foot = a.lerp(cue.to, u) + Vec3::Z * side * 30.0;
        let tall = (46.0 + 40.0 * u + 22.0 * dice(n)) * up;
        let sink = 1.0 - rush(way(s, 0.30 + 0.03 * n, 0.75 + 0.03 * n));
        c.level(side);
        c.spike(
            foot,
            foot + Vec3::new(26.0, tall * sink, side * 20.0),
            44.0,
            EARTH.seed(n),
        );
        c.dust(
            foot,
            t - (0.05 + (cue.contact - 0.05) * u),
            0.4,
            42.0,
            3,
            DUST.seed(n).alpha(0.7),
        );
    }
    if s < -0.03 {
        return;
    }
    // at the foe they stand up around them like a closing hand
    let rise = settle(way(s, -0.03, 0.09));
    let hold = 1.0 - rush(way(s, 0.60, 1.0));
    c.level(-1.0);
    c.decal(Mark::Cracks, cue.to, 470.0 * rise, 2.1, CRACK.worn(gone));
    let mut around_foe: Vec<usize> = (0..9).collect();
    let angle = |i: usize| TAU * (i as f32 + 0.25 * throw(i as f32)) / 9.0;
    around_foe.sort_by(|a, b| angle(*b).sin().total_cmp(&angle(*a).sin()));
    for i in around_foe {
        let n = 20.0 + i as f32;
        let out = around(angle(i));
        let back = -out.z;
        let tall =
            (120.0 + 80.0 * dice(n) + 85.0 * back.max(0.0) - 70.0 * (-back).max(0.0)) * rise * hold;
        let foot = cue.to + out * 104.0;
        c.level(if back > 0.0 { -1.0 } else { 2.0 });
        c.spike(
            foot,
            foot - out * tall * 0.30 + UP * tall,
            74.0,
            EARTH.seed(n),
        );
    }
    c.level(3.0);
    c.dust(cue.to, s, 0.75, 180.0, 10, DUST.seed(4.0));
    stones(c, cue.to, s, 11, 640.0, 34.0, EARTH.seed(9.0));
    c.shine(cue.to, 0xffb45a, 1.6 * pulse(s, 0.35), 280.0);
}

// ---------------------------------------------------------------------------
// 沧浪·龙吟: a dragon of water rises, strikes and breaks into spray
// ---------------------------------------------------------------------------

fn tidal_dragon(c: &mut Canvas, t: f32, cue: &Cue) {
    let foe = chest(cue.to);
    let s = t - cue.contact;
    // it leaves the ground behind the caster, arches over and comes down on the foe
    let course = |u: f32| {
        let a = cue.from + Vec3::new(-120.0, -40.0, -40.0);
        let b = cue.from + Vec3::new(150.0, 560.0, -30.0);
        let d = foe + Vec3::new(-210.0, 150.0, 10.0);
        let e = foe + Vec3::new(26.0, -6.0, 40.0);
        let p = a.lerp(b, u).lerp(b.lerp(d, u), u);
        let q = b.lerp(d, u).lerp(d.lerp(e, u), u);
        let wave = (u * 15.0 - t * 9.0).sin() * 30.0 * (u * PI).sin();
        p.lerp(q, u) + UP * wave
    };
    let head = 1.0 - (1.0 - way(t, 0.0, cue.contact)).powf(1.35);
    let tail = (settle(way(t, 0.18, 0.75)) * 1.02 - 0.05).max(0.0);
    let broken = way(s, 0.0, 0.40);
    if head > tail + 0.03 {
        let spine = trace(tail, head, 44, course);
        c.level(1.0);
        c.stroke(
            &spine,
            112.0,
            body,
            SUMI.dry(0.7)
                .alpha(0.55)
                .seed(1.0)
                .fading(0.4 + broken, broken),
        );
        c.stroke(
            &spine,
            88.0,
            body,
            WATER
                .dry(0.3)
                .lean(0.35)
                .flow(t * 900.0)
                .seed(2.0)
                .fading(0.25 + broken, broken),
        );
        // white water along the back
        for i in 0..7 {
            let n = i as f32;
            let u = tail + (head - tail) * (0.12 + 0.12 * n);
            let (p, q) = (course(u), course(u + 0.03));
            let back = (q - p).normalize_or(Vec3::X);
            let fin = Vec3::new(-back.y, back.x, 0.0);
            c.stroke(
                &curve(
                    p + fin * 26.0,
                    p + fin * 52.0,
                    p + fin * 62.0 - back * 46.0,
                    7,
                ),
                22.0,
                thorn,
                WATER.lean(0.4).seed(n).worn(broken),
            );
        }
    }
    if s < 0.10 {
        let (p, q) = (course(head), course((head - 0.05).max(0.0)));
        let dir = (seen(p) - seen(q)).truncate();
        let size = 178.0 * settle(way(t, 0.0, 0.12)) * (1.0 + 0.10 * way(s, -0.06, 0.0));
        let up = if dir.x < 0.0 { -1.0 } else { 1.0 };
        c.level(2.0);
        c.mark(
            Mark::Dragon,
            p + (p - q).normalize_or(Vec3::X) * 30.0,
            Vec2::new(size, size * up),
            dir.to_angle(),
            WATER.dry(1.0).worn(way(s, 0.0, 0.10)),
        );
    }
    c.level(-2.0);
    if t < 0.6 {
        // the pool it came from
        let k = way(t, 0.0, 0.6);
        for i in 0..2 {
            c.ring(
                cue.from + Vec3::new(-110.0, 0.0, -30.0),
                (40.0 + 50.0 * i as f32) * (0.5 + settle(k)),
                16.0,
                i as f32,
                5.6,
                needle,
                WATER.dry(0.6).seed(i as f32).worn(k),
            );
        }
    }
    if s >= 0.0 {
        c.stain(
            cue.to,
            220.0 * settle(way(s, -0.02, 0.2)),
            Paint::new(0, 0x0c2745, 0x1b4a6e).alpha(0.6 * (1.0 - way(s, 0.5, 0.95))),
        );
        splash(c, cue.to, s, 1.0, 11.0);
        c.level(3.0);
        c.mark(
            Mark::Splat(0),
            foe + NEARER * 100.0,
            Vec2::new(300.0, 250.0) * (0.75 + 0.35 * settle(s * 7.0)),
            0.3,
            WATER.dry(0.8).worn(0.08 + way(s, 0.02, 0.30)),
        );
        for i in 0..3 {
            let k = way(s, 0.05 * i as f32, 0.55 + 0.1 * i as f32);
            c.level(-1.0);
            c.ring(
                cue.to,
                60.0 + 190.0 * settle(k),
                15.0,
                i as f32 * 2.0,
                5.8,
                needle,
                WATER.dry(0.5).seed(i as f32).worn(k),
            );
        }
    }
    c.shine(cue.to, 0x7fd0f0, 1.5 * pulse(s, 0.4), 300.0);
    c.shine(cue.from, 0x7fd0f0, 0.5 * (1.0 - way(t, 0.2, 0.5)), 240.0);
}

/// Thickness of a long body: slim tail, strong neck.
fn body(u: f32) -> f32 {
    (0.12 + 0.88 * u.powf(0.75)) * (1.0 - 0.25 * (u - 0.8).max(0.0) * 5.0)
}

/// Water thrown up in a crown: bent tongues that rise, curl over and fall as drops.
fn splash(c: &mut Canvas, at: Vec3, s: f32, size: f32, seed: f32) {
    let k = way(s, -0.03, 0.50);
    if k > 0.0 && k < 1.0 {
        for i in 0..13 {
            let n = seed + i as f32;
            let a = TAU * (i as f32 + 0.4 * throw(n)) / 13.0;
            let out = around(a);
            let high =
                size * (120.0 + 130.0 * dice(n + 0.2)) * settle(k * 1.7) * (1.0 - 0.55 * rush(k));
            let foot = at + out * size * (44.0 + 60.0 * settle(k));
            let wide = size * (40.0 + 70.0 * k);
            c.level(if a.sin() > 0.0 { -1.0 } else { 2.0 });
            c.stroke(
                &curve(
                    foot,
                    foot + UP * high * 1.05 + out * wide * 0.3,
                    foot + UP * high * (1.0 - 0.7 * k) + out * wide,
                    10,
                ),
                size * 46.0 * (1.0 - 0.4 * k),
                thorn,
                WATER
                    .seed(n)
                    .lean(0.35)
                    .dry(0.25)
                    .flow(s * 500.0)
                    .fading(way(k, 0.35, 1.0), 0.15 + 0.85 * way(k, 0.2, 0.85)),
            );
        }
    }
    c.level(3.0);
    c.flicks(
        at + UP * 60.0,
        s,
        Throw {
            count: 24,
            speed: 1150.0 * size,
            scatter: 0.55,
            weight: 2300.0,
            life: 0.8,
            size: 10.0,
            seed,
            ..default()
        },
        WATER.lean(0.2),
    );
}

// ---------------------------------------------------------------------------
// 青藤·森罗缚: vines break out of the ground, wind up the body and pull tight
// ---------------------------------------------------------------------------

fn thorn_cage(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let gone = way(s, 0.60, 1.05);
    // roots run under the ground from the caster's side
    c.level(-2.0);
    for i in 0..3 {
        let n = i as f32;
        let k = settle(way(t, 0.0, 0.20 + 0.03 * n));
        let a = cue.from + Vec3::new(70.0, 0.0, 34.0 * (n - 1.0));
        let path = trace(0.0, k, 18, |u| {
            a.lerp(cue.to, u) + Vec3::Z * 32.0 * (u * 9.0 + n * 2.1).sin()
        });
        c.stroke(
            &path,
            14.0,
            sweep,
            WOOD.dry(0.8)
                .seed(n)
                .fading(0.3 + way(t, 0.2, 0.7), way(t, 0.3, 0.8)),
        );
    }
    let squeeze = settle(way(s, -0.05, 0.05));
    for i in 0..6 {
        let n = i as f32;
        let grow = settle(way(t, 0.12 + 0.012 * n, cue.contact + 0.02));
        if grow <= 0.0 {
            continue;
        }
        let from = TAU * n / 6.0;
        let way_round = if i % 2 == 0 { 1.0 } else { -1.0 };
        let vine = |u: f32| {
            let a = from + way_round * u * 4.6;
            let loose = 150.0 - 74.0 * squeeze * smooth(u * 3.0);
            let r = loose * (1.0 - 0.45 * u * u) + 7.0 * (u * 21.0 + n).sin();
            cue.to + around(a) * r + UP * (268.0 * u.powf(0.85))
        };
        let path = trace(0.0, grow, 34, vine);
        c.level(0.0);
        c.stroke(
            &path,
            26.0,
            thorn_vine,
            WOOD.dry(0.35).lean(-0.3).seed(n).fading(rush(gone), gone),
        );
        for j in 1..8 {
            let u = j as f32 / 8.0;
            if u > grow - 0.04 {
                break;
            }
            let (p, q) = (vine(u), vine(u + 0.02));
            let along = (q - p).normalize_or(Vec3::Y);
            let side = Vec3::new(-along.y, along.x, 0.0) * if j % 2 == 0 { 1.0 } else { -1.0 };
            c.stroke(
                &[
                    p,
                    p + side * 15.0 + along * 4.0,
                    p + side * 27.0 + along * 13.0,
                ],
                11.0,
                thorn,
                WOOD.dry(0.1).seed(n + u).worn(gone),
            );
            if j % 3 == i % 3 {
                let open = settle(way(t, cue.contact - 0.1 + 0.04 * u, cue.contact + 0.12));
                c.mark(
                    Mark::Leaf,
                    p - side * 18.0,
                    Vec2::new(46.0, 58.0) * open,
                    (seen(-side) + seen(along) * 0.6).truncate().to_angle(),
                    WOOD.dry(1.0).worn(gone),
                );
            }
        }
    }
    if s >= -0.02 {
        c.level(-1.0);
        c.decal(Mark::Cracks, cue.to, 330.0, 1.0, CRACK.worn(gone));
        c.level(3.0);
        c.mark(
            Mark::Burst,
            chest(cue.to) + NEARER * 100.0,
            Vec2::splat(200.0 + 260.0 * s.max(0.0)),
            0.5,
            WOOD.dry(0.2).worn(0.12 + way(s, 0.0, 0.22)),
        );
        c.dust(cue.to, s, 0.6, 130.0, 7, DUST.seed(2.0).alpha(0.8));
        // leaves come down
        for i in 0..10 {
            let n = i as f32;
            let k = way(s, 0.02 * n, 0.75 + 0.03 * n);
            if k > 0.0 && k < 1.0 {
                let p = cue.to
                    + around(n * 2.4) * (60.0 + 120.0 * settle(k))
                    + UP * (220.0 * (1.0 - k) + 60.0 * dice(n))
                    + Vec3::X * 18.0 * (t * 6.0 + n).sin();
                c.mark(
                    Mark::Leaf,
                    p,
                    Vec2::new(36.0, 40.0 * (0.3 + 0.7 * (t * 8.0 + n).sin().abs())),
                    n + t * 3.0,
                    WOOD.dry(1.0).alpha((1.0 - k) * 5.0),
                );
            }
        }
        c.stain(cue.to, 130.0, VENOM_MIST.alpha(0.5 * (1.0 - gone)));
    }
    c.shine(cue.to, 0xa8d860, 1.0 * pulse(s, 0.4), 240.0);
}

fn thorn_vine(u: f32) -> f32 {
    (1.0 - u).powf(0.55) * 0.9 + 0.08
}

// ---------------------------------------------------------------------------
// 皓月·清辉轮: a full moon is drawn behind the hero in one round stroke
// ---------------------------------------------------------------------------

fn moon_halo(c: &mut Canvas, t: f32, cue: &Cue) {
    let middle = cue.from + UP * 150.0 + SKY * 40.0 - NEARER * 230.0;
    let gone = way(t, 0.95, 1.42);
    let up = settle(way(t, 0.0, 0.40));
    c.level(-4.0);
    c.wash(
        middle,
        Vec2::splat(560.0) * (0.7 + 0.3 * up),
        Paint::new(0, 0x2a2850, 0x7a78b0).alpha(0.45 * up * (1.0 - gone)),
    );
    // it comes up behind the shoulders
    c.level(-3.0);
    c.mark(
        Mark::Moon,
        middle - SKY * 80.0 * (1.0 - up),
        Vec2::splat(300.0 * (0.84 + 0.16 * up)),
        0.0,
        MOON.shine(0.15)
            .dry(0.9)
            .alpha(way(t, 0.0, 0.18))
            .worn(gone),
    );
    // and one round stroke closes about it, wet at the start and dry at the end
    let drawn = smooth(way(t, 0.06, 0.44));
    let circle = trace(-2.2, -2.2 - TAU * 0.93 * drawn, 60, |a| {
        middle + facing(a) * 168.0
    });
    c.level(-2.5);
    c.stroke(
        &circle,
        46.0,
        enso,
        NIGHT
            .dry(0.80)
            .lean(-0.2)
            .alpha(0.9)
            .fading(rush(gone), gone),
    );
    // clouds drift across it
    for (i, (x, y, half)) in [
        (-150.0, -70.0, 120.0),
        (120.0, -20.0, 104.0),
        (-30.0, -118.0, 136.0),
    ]
    .into_iter()
    .enumerate()
    {
        let n = i as f32;
        let on = way(t, 0.16 + 0.08 * n, 0.46 + 0.08 * n);
        let at = middle + NEARER * 20.0 + Vec3::X * (x + 46.0 * t - 30.0) + SKY * y;
        c.level(-2.0);
        c.stroke(
            &curve(
                at - Vec3::X * half,
                at + SKY * 26.0,
                at + Vec3::X * half - SKY * 4.0,
                12,
            ),
            34.0,
            needle,
            CLOUD
                .dry(0.75)
                .seed(n)
                .lean(0.5)
                .alpha(0.92 * on)
                .worn(gone),
        );
    }
    // its light lies on the ground and closes into a ward
    c.level(-1.0);
    let ward = settle(way(t, 0.20, 0.55));
    c.stain(
        cue.from,
        190.0 * ward,
        Paint::new(0, 0x7a76a8, 0xfffbe2)
            .shine(0.4)
            .alpha(0.42 * (1.0 - gone)),
    );
    for i in 0..3 {
        let a = i as f32 * TAU / 3.0 + 1.3 * t;
        c.ring(
            cue.from,
            150.0 * ward,
            13.0,
            a,
            1.75,
            sweep,
            MOON.dry(0.5).seed(i as f32).fading(0.2 + gone, gone),
        );
    }
    // petals of the laurel in the moon
    c.level(1.0);
    for i in 0..11 {
        let n = i as f32;
        let k = way(t, 0.22 + 0.04 * n, 1.05 + 0.035 * n);
        if k > 0.0 && k < 1.0 {
            let p = cue.from
                + Vec3::new(
                    150.0 * throw(n) + 30.0 * (t * 3.0 + n).sin(),
                    330.0 * (1.0 - k) + 8.0,
                    70.0 * throw(n + 0.4),
                );
            c.mark(
                Mark::Petal,
                p,
                Vec2::new(24.0, 26.0 * (0.35 + 0.65 * (t * 6.0 + n).sin().abs())),
                n + 2.6 * t,
                MOON.dry(1.0).alpha(k * 9.0).worn(way(k, 0.85, 1.0)),
            );
        }
    }
    c.shine(cue.from, 0xf4ecc0, 1.1 * up * (1.0 - gone), 300.0);
}

// ---------------------------------------------------------------------------
// 幽冥·噬魂灯: a lantern lights by the caster and drinks the foe's soul
// ---------------------------------------------------------------------------

fn soul_lantern(c: &mut Canvas, t: f32, cue: &Cue) {
    let hang = cue.from + Vec3::new(104.0, 214.0 + 6.0 * (t * 4.0).sin(), 30.0);
    let up = settle(way(t, 0.0, 0.18));
    let gone = way(t, 1.05, 1.42);
    let s = t - cue.contact;
    let full = smooth(way(s, 0.25, 0.85));
    c.dusk(0x07040e, 0.34 * up * (1.0 - gone));
    c.level(-2.0);
    c.wash(
        hang - NEARER * 40.0,
        Vec2::splat(190.0 + 130.0 * full),
        Paint::new(0, 0x103c3a, 0x6fd8b8)
            .shine(0.5)
            .alpha(0.6 * up * (1.0 - gone)),
    );
    c.level(3.0);
    c.mark(
        Mark::Lantern,
        hang - UP * 24.0 * (1.0 - up),
        Vec2::splat(118.0 + 14.0 * full + 5.0 * (t * 21.0).sin() * full),
        0.10 * (t * 3.1).sin(),
        GHOST
            .shine(0.35 + 0.3 * full)
            .dry(1.0)
            .alpha(up * 1.5)
            .worn(gone),
    );
    // the claim: a dark hand of ink closes on the foe
    let foe = chest(cue.to);
    let grip = settle(way(t, 0.06, cue.contact));
    let slack = way(s, 0.55, 1.0);
    for i in 0..6 {
        let n = i as f32;
        let a = around(TAU * (n + 0.3 * throw(n)) / 6.0);
        let foot = cue.to + a * 96.0;
        let top = foe + a * 28.0 + UP * (40.0 * throw(n + 0.3));
        let path = curve(
            foot,
            foot + UP * 170.0 + a * 30.0,
            foot.lerp(top, grip) + UP * 20.0,
            14,
        );
        c.level(0.0);
        c.stroke(
            &path,
            26.0 * grip,
            thorn,
            GLOOM
                .dry(0.5)
                .seed(n)
                .flow(t * 200.0)
                .fading(slack, 0.1 + slack),
        );
    }
    c.level(-1.0);
    c.stain(
        cue.to,
        160.0 * grip,
        Paint::new(0, 0x0a0612, 0x1a0d28).alpha(0.8 * (1.0 - slack)),
    );
    if s < 0.0 {
        return;
    }
    c.level(2.0);
    c.mark(
        Mark::Splat(2),
        foe + NEARER * 80.0,
        Vec2::splat(190.0 + 90.0 * settle(s * 6.0)),
        1.0,
        GLOOM.dry(0.7).worn(0.05 + way(s, 0.03, 0.35)),
    );
    // what it takes streams across in wisps, each with a pale head
    for i in 0..8 {
        let n = i as f32;
        let start = 0.045 * n;
        let k = way(s, start, start + 0.50);
        if k <= 0.0 || k >= 1.0 {
            continue;
        }
        let bow = Vec3::new(0.0, 150.0 * throw(n + 0.2) + 60.0, 90.0 * throw(n + 0.5));
        let path = |u: f32| {
            let a = foe + Vec3::new(20.0 * throw(n), 50.0 * throw(n + 0.7), 0.0);
            let mid = foe.lerp(hang, 0.5) + bow;
            a.lerp(mid, u).lerp(mid.lerp(hang, u), u)
                + UP * 13.0 * (u * 17.0 - t * 12.0 + n).sin() * (1.0 - u)
        };
        let head = smooth(k);
        let tail = (head - 0.30).max(0.0);
        c.stroke(
            &trace(tail, head, 18, path),
            25.0 * (1.0 - 0.45 * head),
            sweep,
            GHOST
                .shine(0.45)
                .seed(n)
                .dry(0.45)
                .flow(-t * 300.0)
                .fading(0.7, 0.0),
        );
        let p = path(head);
        c.mark(
            Mark::Puff(i),
            p,
            Vec2::splat(25.0 * (1.0 - 0.4 * head)),
            n,
            GHOST.shine(0.6).dry(0.0),
        );
    }
    c.shine(
        cue.from + Vec3::X * 100.0,
        0x7fe8c8,
        (0.5 + 1.2 * full) * (1.0 - gone),
        280.0,
    );
    c.shine(cue.to, 0x7a4ac0, 1.2 * pulse(s, 0.5), 260.0);
}

// ---------------------------------------------------------------------------
// 烈焰·业火莲: a lotus of fire opens under the foe
// ---------------------------------------------------------------------------

fn karma_lotus(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let bud = settle(way(t, 0.04, 0.26));
    let open = settle(way(t, cue.contact - 0.08, cue.contact + 0.14));
    let gone = way(s, 0.55, 1.15);
    gather(c, hand(cue), t, 0.24, 80.0, FIRE);
    c.level(-3.0);
    c.stain(
        cue.to,
        230.0 * bud,
        Paint::new(0, 0x2a0606, 0x8a1c10).alpha(0.75 * (1.0 - gone)),
    );
    if t > 0.04 {
        // two rows of petals; closed they stand, open they lie outwards
        for (row, count, long, lie) in [(0, 9, 176.0, 1.24), (1, 7, 138.0, 0.72)] {
            let mut turns: Vec<f32> = (0..count)
                .map(|i| TAU * (i as f32 + 0.5 * row as f32) / count as f32 + 0.15)
                .collect();
            turns.sort_by(|a, b| b.sin().total_cmp(&a.sin()));
            for a in turns {
                let out = around(a);
                let lean = 0.12 + (lie - 0.12) * open + 0.05 * (t * 5.0 + a).sin() * open;
                let dir = out * lean.sin() + UP * lean.cos();
                let foot = cue.to + out * 34.0 * (0.5 + 0.5 * open) + UP * 6.0;
                let size = long * bud * (0.94 + 0.1 * dice(a));
                c.level(if a.sin() > 0.0 {
                    -2.0 + 0.5 * row as f32
                } else {
                    1.0 - 0.5 * row as f32
                });
                petal(
                    c,
                    foot,
                    dir,
                    out,
                    size,
                    LOTUS
                        .dry(0.85)
                        .shine(0.12 + 0.35 * pulse(s, 0.35))
                        .seed(a)
                        .worn(way(gone, 0.1 * dice(a), 0.95)),
                );
            }
        }
    }
    if s >= -0.05 {
        for i in 0..12 {
            let n = i as f32;
            let a = TAU * n / 12.0;
            let life = way(s, -0.05 + 0.03 * (i % 4) as f32, 0.55 + 0.35 * dice(n));
            if life >= 1.0 {
                continue;
            }
            let back = a.sin() > 0.0;
            c.level(if back { -1.0 } else { 2.0 });
            let tall = if back { 210.0 } else { 78.0 } + 60.0 * dice(n + 0.4);
            c.flame(
                cue.to + around(a) * (66.0 + 26.0 * life),
                tall,
                50.0,
                t,
                life,
                FIRE.shine(0.3).seed(n),
            );
        }
        c.level(3.0);
        c.flicks(
            cue.to + UP * 40.0,
            s,
            Throw {
                count: 16,
                speed: 620.0,
                scatter: 0.55,
                weight: -120.0,
                life: 1.0,
                size: 6.0,
                ..default()
            },
            EMBER.shine(0.6),
        );
        // single petals burn off and rise
        for i in 0..7 {
            let n = i as f32;
            let k = way(s, 0.10 + 0.05 * n, 0.85 + 0.05 * n);
            if k > 0.0 && k < 1.0 {
                let p = cue.to + around(n * 2.4 + k) * (90.0 + 40.0 * k) + UP * (30.0 + 230.0 * k);
                c.mark(
                    Mark::Petal,
                    p,
                    Vec2::new(38.0, 36.0 * (0.4 + 0.6 * (t * 7.0 + n).sin().abs())),
                    n + 3.0 * k,
                    LOTUS.dry(1.0).shine(0.2).worn(rush(k)),
                );
            }
        }
    }
    c.shine(
        cue.to,
        0xff5a2a,
        0.7 * bud * (1.0 - gone) + 2.0 * pulse(s, 0.4),
        330.0,
    );
}

/// One petal standing at `foot` along `dir`, its hollow turned to `out`.
fn petal(c: &mut Canvas, foot: Vec3, dir: Vec3, out: Vec3, long: f32, paint: Paint) {
    let across = dir.cross(out).normalize_or(Vec3::X);
    // seen from the side it is narrow
    let wide = seen(across).truncate().length().max(0.32) * long * 0.92;
    c.arrow(
        Mark::Petal,
        foot + dir * long * 0.46,
        dir,
        long,
        wide,
        paint,
    );
}

// ---------------------------------------------------------------------------
// 玄冰·冰棘林: rings of ice close in, then a thicket stands and bursts
// ---------------------------------------------------------------------------

fn glacier_crown(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let end = 0.62;
    let gone = way(s, end, end + 0.22);
    c.level(-3.0);
    c.stain(
        cue.to,
        330.0 * settle(way(t, 0.02, 0.35)),
        RIME.alpha(0.8 * (1.0 - way(s, 0.6, 1.05))),
    );
    // hoar runs inwards in thin lines before anything stands
    for i in 0..10 {
        let n = i as f32;
        let k = way(t, 0.0, 0.26);
        let a = TAU * n / 10.0;
        let path = trace(
            (k * 1.4 - 0.5).clamp(0.0, 1.0),
            (k * 1.25).min(1.0),
            10,
            |u| {
                cue.to
                    + around(a + 0.35 * (u * 7.0 + n).sin() * (1.0 - u))
                        * (300.0 * (1.0 - u) + 30.0)
            },
        );
        c.stroke(
            &path,
            9.0,
            sweep,
            ICE.dry(0.7).seed(n).worn(rush(way(t, 0.15, 0.45))),
        );
    }
    // outer ring, middle ring, crown: each higher, each a beat later
    for (i, (at, radius, count, tall, width)) in [
        (0.12, 215.0, 13, 92.0, 38.0),
        (0.26, 148.0, 11, 150.0, 46.0),
        (cue.contact - 0.03, 84.0, 9, 268.0, 58.0),
    ]
    .into_iter()
    .enumerate()
    {
        let up = settle(way(t, at, at + 0.10));
        if up <= 0.0 {
            continue;
        }
        let mut spots: Vec<(f32, f32)> = (0..count)
            .map(|j| {
                let n = i as f32 * 30.0 + j as f32 * 1.7;
                (TAU * (j as f32 + 0.35 * throw(n)) / count as f32, n)
            })
            .collect();
        spots.sort_by(|a, b| b.0.sin().total_cmp(&a.0.sin()));
        for (a, n) in spots {
            let out = around(a);
            let back = a.sin() > 0.0;
            let foot = cue.to + out * radius * (0.88 + 0.24 * dice(n));
            // the near ones stay low, so the one inside is seen
            let high = tall * up * (0.65 + 0.5 * dice(n + 0.2)) * if back { 1.0 } else { 0.42 };
            let lean = if i == 2 { -0.10 } else { 0.22 };
            c.level(if back {
                -2.0 + 0.5 * i as f32
            } else {
                3.0 - 0.5 * i as f32
            });
            c.spike(
                foot,
                foot + UP * high + out * high * lean,
                width * (0.75 + 0.5 * dice(n + 0.4)),
                ICE.shine(0.12 + 0.3 * pulse(s, 0.3)).seed(n).worn(gone),
            );
        }
    }
    if s >= 0.0 {
        c.level(4.0);
        shatter(c, chest(cue.to), s, 14, 760.0, 1.0);
        c.dust(
            cue.to,
            s,
            0.8,
            210.0,
            9,
            RIME.dry(0.3).seed(6.0).alpha(0.65),
        );
        // it breaks
        shatter(c, cue.to + UP * 150.0, s - end, 26, 620.0, 60.0);
        shatter(c, cue.to + UP * 60.0, s - end - 0.03, 18, 760.0, 90.0);
    }
    c.shine(
        cue.to,
        0x9fd0ff,
        0.5 * way(t, 0.1, 0.3) * (1.0 - gone) + 2.2 * pulse(s, 0.4) + pulse(s - end, 0.3),
        360.0,
    );
}

// ---------------------------------------------------------------------------
// 奔雷·九霄狱: bars of lightning come down in a circle, then the sky strikes
// ---------------------------------------------------------------------------

fn thunder_prison(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let gone = way(s, 0.42, 0.75);
    let radius = 158.0;
    c.dusk(0x0a0620, 0.42 * way(t, 0.0, 0.15) * (1.0 - gone));
    // a cloud of ink over the place
    for i in 0..5 {
        let n = i as f32;
        let k = settle(way(t, 0.0, 0.16));
        let at = cue.to + Vec3::new(-170.0 + 85.0 * n, 430.0 + 24.0 * throw(n), -40.0);
        c.level(-2.0);
        c.mark(
            Mark::Puff(i),
            at,
            Vec2::new(230.0, 130.0) * (0.5 + 0.5 * k),
            0.2 * throw(n),
            Paint::new(0x0c0820, 0x2a1f52, 0x6a58a8)
                .alpha(k)
                .worn(0.05 + 0.95 * gone),
        );
    }
    let turn = 0.4;
    for i in 0..7 {
        let n = i as f32;
        let at = 0.06 + 0.034 * n;
        let age = t - at;
        if age < 0.0 {
            continue;
        }
        let a = turn + TAU * n * 3.0 / 7.0;
        let foot = cue.to + around(a) * radius;
        let top = cue.to + around(a) * radius * 0.86 + UP * 400.0;
        let fresh = pulse(age, 0.14);
        let beat = (age / 0.066).floor();
        let thin = 5.5 + 12.0 * fresh + 2.5 * dice(n + beat);
        c.level(if a.sin() > 0.0 { -1.0 } else { 1.0 });
        c.bolt(
            top,
            foot,
            thin * (1.0 - gone),
            26.0,
            n * 4.1 + beat * 0.7,
            THUNDER.shine(0.4).worn(gone),
        );
        c.level(-2.0);
        c.decal(
            Mark::Burst,
            foot,
            92.0 + 50.0 * fresh,
            n,
            THUNDER.dry(0.4).worn(0.25 + 0.6 * (1.0 - fresh) + gone),
        );
    }
    // the circle that ties the bars together
    c.level(-1.0);
    let closed = way(t, 0.05, cue.contact - 0.02);
    c.ring(
        cue.to,
        radius,
        17.0,
        turn,
        TAU * closed,
        even,
        THUNDER.dry(0.55).worn(gone),
    );
    c.ring(
        cue.to,
        radius * 0.80,
        6.0,
        turn + 2.0,
        -TAU * closed,
        even,
        THUNDER.dry(0.4).worn(gone),
    );
    if s >= -0.035 {
        for (i, at) in [-0.035, 0.10, 0.22].into_iter().enumerate() {
            let age = s - at;
            if (0.0..0.13).contains(&age) {
                let n = i as f32;
                let thin = 1.0 - (age / 0.13).powi(2);
                c.level(3.0);
                c.bolt(
                    cue.to + Vec3::new(50.0 * throw(n + 0.4), 520.0, 0.0),
                    chest(cue.to) + Vec3::new(20.0 * throw(n), -60.0 * n, 60.0),
                    (30.0 - 8.0 * n) * thin,
                    54.0,
                    n * 9.0 + (age / 0.05).floor() * 0.6,
                    THUNDER.shine(0.5),
                );
            }
        }
        let s = s.max(0.0);
        c.level(2.0);
        c.mark(
            Mark::Splat(3),
            chest(cue.to) + NEARER * 80.0,
            Vec2::splat(300.0),
            0.2,
            Paint::new(0x120a30, 0x3a248a, 0xb49af0).worn(0.10 + way(s, 0.03, 0.35)),
        );
        c.flicks(
            chest(cue.to),
            s,
            Throw {
                count: 18,
                speed: 1200.0,
                scatter: 0.9,
                life: 0.4,
                size: 6.0,
                ..default()
            },
            THUNDER.shine(0.6),
        );
        c.level(-2.0);
        c.decal(Mark::Cracks, cue.to, 300.0, 0.3, CRACK.worn(gone));
    }
    let glare = pulse(s + 0.035, 0.18) + 0.7 * pulse(s - 0.10, 0.12) + 0.6 * pulse(s - 0.22, 0.12);
    c.shine(
        cue.to,
        0xb8a0ff,
        0.7 * closed * (1.0 - gone) + 3.0 * glare,
        420.0,
    );
}

// ---------------------------------------------------------------------------
// 灵风·千刃岚: crescents of wind cut from every side
// ---------------------------------------------------------------------------

fn blade_storm(c: &mut Canvas, t: f32, cue: &Cue) {
    let foe = chest(cue.to);
    let s = t - cue.contact;
    // three leave the hand in a fan
    for i in 0..3 {
        let n = i as f32;
        let k = way(t, 0.05 + 0.04 * n, cue.contact - 0.05 + 0.05 * n);
        if k > 0.0 && k < 1.0 {
            let a = hand(cue);
            let mid = a.lerp(foe, 0.5) + Vec3::new(0.0, 190.0 * (n - 1.0), 0.0);
            let p = a.lerp(mid, k).lerp(mid.lerp(foe, k), k);
            let dir = (a.lerp(mid, k) - mid.lerp(foe, k)).normalize() * -1.0;
            crescent(
                c,
                p,
                seen(dir).truncate().to_angle(),
                62.0 + 20.0 * k,
                22.0,
                WIND.shine(0.2).dry(0.3).seed(n),
            );
            c.stroke(
                &[p - dir * 150.0, p - dir * 80.0, p - dir * 16.0],
                16.0,
                sweep,
                WIND.dry(0.9).alpha(0.6).seed(n + 0.5).fading(0.7, 0.2),
            );
        }
    }
    // then the air around the foe is full of them: the cuts come in three gusts
    for i in 0..13 {
        let n = i as f32;
        let gust = [0.0, 0.10, 0.21][i % 3];
        let at = gust + 0.012 * (i / 3) as f32 - if i % 3 == 0 { 0.03 } else { 0.0 };
        let age = s - at;
        if !(0.0..0.30).contains(&age) {
            continue;
        }
        let a = TAU * dice(n * 1.31 + 0.2);
        let dir = Vec3::new(a.cos(), a.sin() * 0.75, 0.0);
        let side = Vec3::new(-dir.y, dir.x, 0.0);
        let off = side * 54.0 * throw(n + 0.6) + UP * 46.0 * throw(n + 0.9);
        let long = 175.0 + 90.0 * dice(n + 0.3);
        let k = settle(way(age, 0.0, 0.07));
        let gone = way(age, 0.06, 0.30);
        let front = if i % 4 == 1 { -90.0 } else { 100.0 };
        let p = foe + off + NEARER * front;
        let path = curve(p - dir * long, p + side * 46.0, p + dir * long, 16);
        let to = ((path.len() - 1) as f32 * k) as usize;
        c.level(if front > 0.0 { 2.0 } else { -1.0 });
        c.stroke(
            &path[..=to.max(2)],
            25.0,
            needle,
            SUMI.dry(0.7).alpha(0.6).seed(n + 0.3).worn(0.15 + gone),
        );
        c.stroke(
            &path[..=to.max(2)],
            15.0,
            needle,
            WIND.shine(0.35).dry(0.2).seed(n).worn(gone),
        );
    }
    // and turns
    c.level(-1.0);
    for i in 0..4 {
        let n = i as f32;
        let k = way(
            t,
            cue.contact - 0.12 + 0.05 * n,
            cue.contact + 0.46 + 0.05 * n,
        );
        if k > 0.0 && k < 1.0 {
            c.level(0.0);
            c.ring(
                cue.to + UP * (14.0 + 66.0 * n),
                128.0 + 20.0 * throw(n) + 30.0 * k,
                20.0,
                n * 1.9 + 6.5 * k,
                2.9,
                sweep,
                WIND.dry(0.75)
                    .seed(n)
                    .lean(0.3)
                    .fading(0.4 + 0.6 * k, rush(k)),
            );
        }
    }
    for i in 0..10 {
        let n = i as f32;
        let k = way(s, -0.05 + 0.02 * n, 0.55 + 0.02 * n);
        if k > 0.0 && k < 1.0 {
            let a = n * 2.4 + 5.0 * settle(k);
            let p =
                cue.to + around(a) * (110.0 + 90.0 * k) + UP * (40.0 + 210.0 * dice(n) * k + 40.0);
            c.level(1.0);
            c.mark(
                Mark::Leaf,
                p,
                Vec2::new(38.0, 34.0),
                a * 1.7,
                WOOD.dry(1.0).worn(rush(k)),
            );
        }
    }
    c.level(-2.0);
    c.dust(cue.to, s, 0.6, 150.0, 7, DUST.alpha(0.6).seed(8.0));
    for gust in [0.0, 0.10, 0.21] {
        c.level(3.0);
        c.flicks(
            foe + NEARER * 80.0,
            s - gust,
            Throw {
                count: 6,
                speed: 900.0,
                scatter: 0.8,
                life: 0.28,
                size: 6.0,
                seed: gust * 40.0,
                ..default()
            },
            WIND.shine(0.4),
        );
    }
    c.shine(
        cue.to,
        0xb0f0d0,
        1.4 * (pulse(s, 0.2) + 0.6 * pulse(s - 0.10, 0.2) + 0.6 * pulse(s - 0.21, 0.2)),
        280.0,
    );
}

/// A blade of wind flying along `angle`: a bow with its back to the front.
fn crescent(c: &mut Canvas, at: Vec3, angle: f32, size: f32, width: f32, paint: Paint) {
    let dir = Vec2::from_angle(angle);
    let bow = trace(-1.15, 1.15, 14, |a| {
        let p = dir.rotate(Vec2::new(a.cos() - 0.6, a.sin()) * size);
        at + Vec3::X * p.x + SKY * p.y
    });
    c.stroke(&bow, width, needle, paint.lean(-0.35));
}

// ---------------------------------------------------------------------------
// 崩岳·玄甲山: mountains rise behind the hero, as in a scroll
// ---------------------------------------------------------------------------

fn mountain_aegis(c: &mut Canvas, t: f32, cue: &Cue) {
    let gone = way(t, 1.0, 1.42);
    let base = cue.from;
    // far peaks pale and high, near ones dark and low; the near ones come first
    for (i, (x, high, wide, back, at)) in [
        (-70.0, 450.0, 380.0, 210.0, 0.09),
        (130.0, 350.0, 330.0, 180.0, 0.06),
        (-190.0, 300.0, 300.0, 150.0, 0.02),
        (44.0, 245.0, 300.0, 110.0, 0.0),
    ]
    .into_iter()
    .enumerate()
    {
        // pushed up out of the ground, with one hard stop
        let up = 1.0 - (1.0 - way(t, at, at + 0.15)).powi(4);
        if up <= 0.0 {
            continue;
        }
        let stone = if i < 2 {
            Paint::new(0x33405a, 0x8a969a, 0xe6e0c0).alpha(0.82)
        } else {
            Paint::new(0x16171c, 0x6e6455, 0xd8c49a)
        };
        let high = high * up;
        c.level(-5.0 + i as f32);
        c.mark(
            Mark::Peak,
            base + Vec3::X * x - NEARER * back + SKY * (high * 0.5 - 20.0),
            Vec2::new(if i % 2 == 0 { wide } else { -wide }, high),
            0.0,
            stone.dry(0.95).worn(gone),
        );
    }
    // mist hides their feet
    for i in 0..5 {
        let n = i as f32;
        let k = way(t, 0.08 + 0.03 * n, 0.36 + 0.03 * n);
        let p = base + Vec3::X * (-226.0 + 100.0 * n + 26.0 * t) - NEARER * 90.0
            + SKY * (10.0 + 12.0 * throw(n));
        c.level(-1.5);
        c.stroke(
            &curve(p - Vec3::X * 110.0, p + SKY * 20.0, p + Vec3::X * 110.0, 10),
            42.0,
            needle,
            Paint::new(0x9aa3a2, 0xccd0c6, 0xf4f2e6)
                .dry(0.7)
                .lean(0.4)
                .seed(n)
                .alpha(0.8 * k)
                .worn(gone),
        );
    }
    // plates of stone settle around the feet
    c.level(-1.0);
    let set = settle(way(t, 0.12, 0.30));
    c.stain(
        base,
        200.0 * set,
        Paint::new(0, 0x2a1c10, 0x6a4a28).alpha(0.55 * (1.0 - gone)),
    );
    for i in 0..6 {
        let a = TAU * (i as f32 + 0.1) / 6.0;
        c.ring(
            base,
            154.0 + 60.0 * (1.0 - set),
            30.0,
            a,
            0.86,
            even,
            EARTH.dry(0.45).seed(i as f32).alpha(set).worn(gone),
        );
    }
    c.level(2.0);
    c.dust(base, t - 0.10, 0.75, 190.0, 9, DUST.seed(1.0));
    stones(c, base, t - 0.08, 8, 420.0, 26.0, EARTH.seed(3.0));
    c.shine(base, 0xffcf80, 0.9 * set * (1.0 - gone), 280.0);
}

// ---------------------------------------------------------------------------
// 沧浪·鲸息潮: a shadow glides under the ground; the whale breathes out
// ---------------------------------------------------------------------------

fn whale_breath(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let deep = Paint::new(0x06182c, 0x0f3556, 0x3f7f9f);
    // its back glides under the paving, one beat of the flukes, and is under the foe
    let k = smooth(way(t, 0.0, cue.contact + 0.05));
    let under = way(s, 0.02, 0.36);
    if under < 1.0 {
        let at = cue.from.lerp(cue.to, 0.10 + 0.90 * k);
        let on = way(t, 0.0, 0.10);
        c.level(-3.0);
        c.stain(at, 260.0, deep.alpha(0.62 * on * (1.0 - under)));
        c.level(-2.5);
        c.decal(
            Mark::Whale,
            at,
            430.0,
            0.05 + 0.10 * (t * 15.0).sin() * (1.0 - k),
            deep.dry(0.8).alpha(0.94 * on).worn(under),
        );
        // the surface closes behind it
        for i in 0..3 {
            let n = i as f32;
            let u = way(k, 0.12 + 0.24 * n, 0.55 + 0.24 * n);
            c.level(-2.0);
            c.ring(
                cue.from.lerp(cue.to, 0.10 + 0.27 * n),
                50.0 + 110.0 * settle(u),
                13.0,
                n * 2.0,
                5.4,
                needle,
                WATER.dry(0.6).seed(n).alpha(u * 6.0).worn(u),
            );
        }
        // and curls away on both sides of the head
        for side in [-1.0, 1.0] {
            let nose = at + Vec3::X * 190.0;
            c.stroke(
                &curve(
                    nose,
                    nose + Vec3::new(-50.0, 0.0, side * 70.0),
                    nose + Vec3::new(-230.0, 0.0, side * 150.0),
                    12,
                ),
                24.0,
                thorn,
                WATER
                    .dry(0.55)
                    .lean(0.3 * side)
                    .seed(side)
                    .flow(-t * 500.0)
                    .alpha(on)
                    .worn(under),
            );
        }
    }
    if s < -0.05 {
        return;
    }
    // the breath: a column of water, wide at the top, that falls apart into rain
    let up = settle(way(s, -0.05, 0.10));
    let fall = way(s, 0.24, 0.72);
    let high = 470.0 * up;
    for i in 0..9 {
        let n = i as f32;
        let x = (n - 4.0) / 4.0;
        let front = i % 3 == 0;
        let foot = cue.to + Vec3::new(x * 46.0, 0.0, if front { 60.0 } else { -40.0 });
        let top = foot
            + Vec3::new(
                x * 150.0 * up,
                high * (1.0 - 0.34 * x * x) * (0.88 + 0.2 * dice(n)),
                0.0,
            );
        let over = top + Vec3::new(x * 70.0 + 14.0 * throw(n), -60.0 - 150.0 * fall, 0.0);
        let path = curve(foot, foot.lerp(top, 0.62) - Vec3::X * x * 40.0, top, 12);
        c.level(if front { 2.0 } else { -1.0 });
        let paint = WATER
            .seed(n)
            .dry(if front { 0.72 } else { 0.35 })
            .lean(0.3 * throw(n))
            .flow(t * 1500.0);
        c.stroke(
            &path,
            if front { 40.0 } else { 74.0 },
            |u| 0.75 + 0.35 * u,
            paint
                .alpha(if front { 0.85 } else { 1.0 })
                .fading(way(s, 0.14, 0.50), 0.12 + 0.95 * way(s, 0.10, 0.55)),
        );
        c.level(3.0);
        c.stroke(
            &curve(
                top - Vec3::Y * 18.0,
                top.lerp(over, 0.3) + UP * 40.0,
                over,
                8,
            ),
            42.0,
            thorn,
            WATER
                .seed(n + 9.0)
                .lean(0.4)
                .fading(fall, 0.15 + fall)
                .alpha(up),
        );
    }
    let s0 = s.max(0.0);
    c.level(4.0);
    splash(c, cue.to, s0, 0.85, 31.0);
    // rain
    for i in 0..26 {
        let n = i as f32;
        let start = 0.16 + 0.45 * dice(n);
        let k = way(s, start, start + 0.30);
        if k > 0.0 && k < 1.0 {
            let x = 210.0 * throw(n + 0.3);
            let p = cue.to + Vec3::new(x, 400.0 * (1.0 - k * k), 110.0 * throw(n + 0.6));
            c.stroke(
                &[p + UP * 34.0, p + UP * 15.0, p],
                5.5,
                sweep,
                WATER.dry(0.0).seed(n).alpha(0.9),
            );
        } else if k >= 1.0 && s < start + 0.5 {
            let u = way(s, start + 0.30, start + 0.5);
            let p = cue.to + Vec3::new(210.0 * throw(n + 0.3), 0.0, 110.0 * throw(n + 0.6));
            c.level(-1.0);
            c.ring(
                p,
                5.0 + 22.0 * u,
                4.0,
                0.0,
                TAU,
                even,
                WATER.dry(0.2).worn(u),
            );
            c.level(4.0);
        }
    }
    // and life flows back to the caster
    for i in 0..6 {
        let n = i as f32;
        let start = 0.18 + 0.06 * n;
        let k = way(s, start, start + 0.45);
        if k > 0.0 && k < 1.0 {
            let (a, b) = (chest(cue.to), chest(cue.from));
            let mid =
                a.lerp(b, 0.5) + Vec3::new(0.0, 120.0 + 80.0 * throw(n), 70.0 * throw(n + 0.4));
            let head = smooth(k);
            let path = trace((head - 0.16).max(0.0), head, 10, |u| {
                a.lerp(mid, u).lerp(mid.lerp(b, u), u)
            });
            c.stroke(&path, 13.0, sweep, WATER.shine(0.2).dry(0.2).seed(n));
        }
    }
    c.level(-3.0);
    c.stain(
        cue.to,
        240.0 * up,
        deep.alpha(0.6 * (1.0 - way(s, 0.7, 1.15))),
    );
    c.shine(cue.to, 0x8fdcf4, 1.5 * pulse(s, 0.5), 320.0);
}

// ---------------------------------------------------------------------------
// 青藤·扶桑生: a tree grows behind the hero, blossoms and lets its petals go
// ---------------------------------------------------------------------------

fn world_tree_bloom(c: &mut Canvas, t: f32, cue: &Cue) {
    let root = cue.from + Vec3::X * -30.0 - NEARER * 130.0 + SKY * 16.0;
    let gone = way(t, 1.20, 1.66);
    let bark = Paint::new(0x17110e, 0x4a3a2a, 0xa58a58)
        .dry(0.35)
        .lean(-0.4);
    let grow = |a: f32, b: f32| smooth(way(t, a, b));
    let at = |x: f32, y: f32| Vec3::X * x + SKY * y;
    c.level(-5.0);
    c.wash(
        root + SKY * 270.0,
        Vec2::new(620.0, 460.0),
        Paint::new(0, 0x2a5a2c, 0xe8d880)
            .shine(0.4)
            .alpha(0.40 * way(t, 0.2, 0.5) * (1.0 - gone)),
    );
    let trunk = |u: f32| root + at(34.0 * (u * 2.6).sin() - 10.0 * u, 214.0 * u);
    let up = grow(0.0, 0.24);
    c.level(-4.0);
    if up > 0.05 {
        c.stroke(
            &trace(0.0, up, 16, trunk),
            74.0,
            |u| (1.0 - 0.60 * u) * (1.0 + 0.5 * (1.0 - u * 6.0).max(0.0)),
            bark.seed(1.0).worn(gone),
        );
        for side in [-1.0f32, 1.0] {
            let foot = trunk(0.05);
            c.stroke(
                &curve(
                    foot,
                    foot + at(side * 40.0, -6.0),
                    foot + at(side * 104.0, -26.0),
                    8,
                ),
                30.0,
                thorn,
                bark.seed(2.0 + side).worn(gone),
            );
        }
    }
    // boughs, then bunches of leaves along them
    let boughs = [
        (0.55, -1.0, 175.0, 84.0),
        (0.68, 1.0, 190.0, 70.0),
        (0.84, -1.0, 130.0, 122.0),
        (0.92, 1.0, 120.0, 130.0),
        (1.0, 0.15, 60.0, 130.0),
    ];
    for (i, (u, side, wide, high)) in boughs.into_iter().enumerate() {
        let n = i as f32;
        let k = grow(0.10 + 0.03 * n, 0.32 + 0.03 * n);
        if k <= 0.02 {
            continue;
        }
        let a = trunk(u);
        let b = a + at(side * wide, high);
        let mid = a + at(side * wide * 0.65, high * 0.18);
        let along = |x: f32| a.lerp(mid, x).lerp(mid.lerp(b, x), x);
        c.level(-4.0);
        c.stroke(
            &trace(0.0, k, 12, along),
            30.0,
            |u| 1.0 - 0.75 * u,
            bark.seed(5.0 + n).worn(gone),
        );
        for j in 0..3 {
            let m = n * 5.0 + j as f32;
            let start = 0.20 + 0.03 * n + 0.04 * j as f32;
            // a bunch opens with a small overshoot
            let k = way(t, start, start + 0.20);
            if k <= 0.0 {
                continue;
            }
            let open = settle(k) * (1.0 + 0.14 * (k * PI).sin());
            let p =
                along(0.60 + 0.22 * j as f32) + at(36.0 * throw(m), 26.0 * throw(m + 0.3) + 12.0);
            let size = (150.0 + 50.0 * dice(m + 0.6)) * open;
            // here and there it blossoms
            let leaves = if (i * 5 + j) % 5 == 2 {
                Paint::new(0x4a1c12, 0xd8783a, 0xffe6b0)
            } else {
                Paint::new(0x142a14, 0x4f8a3c, 0xd6e07a)
            };
            c.level(if j == 1 { -3.0 } else { -3.5 });
            c.mark(
                Mark::Dabs,
                p,
                Vec2::new(size * 1.2, size),
                0.4 * throw(m) + 0.05 * (t * 3.0 + m).sin(),
                leaves.seed(m).worn(way(gone, 0.3 * dice(m), 1.0)),
            );
        }
    }
    // the ground answers: grass and a green ring
    c.level(-1.0);
    let ring = settle(way(t, 0.18, 0.60));
    c.ring(
        cue.from,
        150.0 * ring,
        18.0,
        0.6,
        5.7,
        needle,
        WOOD.shine(0.2).dry(0.6).worn(way(t, 0.6, 1.3)),
    );
    for i in 0..18 {
        let n = i as f32;
        let a = TAU * n / 18.0;
        let foot = cue.from + around(a) * (110.0 + 40.0 * dice(n));
        let h = (22.0 + 26.0 * dice(n + 0.4))
            * settle(way(t, 0.22 + 0.01 * n, 0.45 + 0.01 * n))
            * (1.0 - gone);
        c.level(0.0);
        c.stroke(
            &[
                foot,
                foot + UP * h * 0.6 + Vec3::X * 2.0,
                foot + UP * h + Vec3::X * 9.0 * throw(n),
            ],
            9.0,
            thorn,
            WOOD.dry(0.1).seed(n),
        );
    }
    // petals and light fall on the hero
    for i in 0..18 {
        let n = i as f32;
        let k = way(t, 0.42 + 0.035 * n, 1.02 + 0.035 * n);
        if k > 0.0 && k < 1.0 {
            let p = cue.from
                + Vec3::new(
                    -20.0 + 170.0 * throw(n) + 22.0 * (t * 4.0 + n).sin(),
                    400.0 * (1.0 - k) + 6.0,
                    90.0 * throw(n + 0.4),
                );
            let pick = if i % 3 == 0 { WOOD } else { GOLD.shine(0.3) };
            c.level(1.0);
            c.mark(
                if i % 3 == 0 { Mark::Leaf } else { Mark::Petal },
                p,
                Vec2::new(28.0, 28.0 * (0.35 + 0.65 * (t * 7.0 + n).sin().abs())),
                n + 3.0 * t,
                pick.dry(1.0).alpha(k * 9.0).worn(way(k, 0.88, 1.0)),
            );
        }
    }
    c.shine(
        cue.from,
        0xd8f090,
        1.1 * way(t, 0.06, 0.5) * (1.0 - gone),
        320.0,
    );
}

// ---------------------------------------------------------------------------
// 皓月·星河坠: night comes, the river of stars tilts and pours down
// ---------------------------------------------------------------------------

fn starfall(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let night = smooth(way(t, 0.0, 0.30)) * (1.0 - way(s, 0.35, 0.85));
    c.dusk(0x070a22, 0.72 * night);
    // the river: a broad dry band across the sky, stars lying in it
    let middle = cue.from.lerp(cue.to, 0.52) + UP * 390.0 - NEARER * 700.0;
    let tilt = 0.20 + 0.16 * smooth(way(t, 0.3, cue.contact));
    let along = Vec3::new(tilt.cos(), -tilt.sin(), 0.0);
    let across = Vec3::new(tilt.sin(), tilt.cos(), 0.0);
    let river = |u: f32| middle + along * (u - 0.5) * 1500.0 + across * 46.0 * (u * 6.0).sin();
    let flow = smooth(way(t, 0.08, 0.50));
    let ebb = way(s, 0.10, 0.60);
    c.level(-5.0);
    if flow > 0.02 {
        let path = trace(0.0, flow, 30, river);
        c.stroke(
            &path,
            230.0,
            even,
            Paint::new(0x131a4a, 0x2f3f86, 0x8f98cc)
                .dry(0.95)
                .flow(t * 260.0)
                .alpha(0.75)
                .worn(0.18 + ebb),
        );
        c.stroke(
            &path,
            88.0,
            needle,
            Paint::new(0x2a3474, 0x8c93c8, 0xfff6dc)
                .dry(0.9)
                .shine(0.4)
                .seed(2.0)
                .flow(t * 420.0)
                .worn(0.15 + ebb),
        );
    }
    c.level(-4.0);
    for i in 0..34 {
        let n = i as f32;
        let u = dice(n);
        if u > flow {
            continue;
        }
        let p = river(u) + across * 105.0 * throw(n + 0.3);
        let blink = 0.55 + 0.45 * (t * (5.0 + 6.0 * dice(n + 0.6)) + n).sin();
        star(
            c,
            p,
            (7.0 + 15.0 * dice(n + 0.8).powi(3)) * blink,
            MOON.shine(0.8).alpha(1.0 - ebb),
        );
    }
    // single stars come down around the foe, faster and faster
    for i in 0..15 {
        let n = i as f32;
        let land = 0.40 + 0.60 * (n / 15.0).powf(0.75);
        let k = way(t, land - 0.17, land);
        let spot = cue.to + around(n * 2.4 + 0.5) * (90.0 + 130.0 * dice(n + 0.2));
        if i == 14 {
            continue;
        }
        falling_star(c, spot, t, k, land, 15.0, n);
    }
    // the last one is large and hits
    let k = way(t, cue.contact - 0.20, cue.contact);
    falling_star(c, cue.to + UP * 20.0, t, k, cue.contact, 62.0, 50.0);
    if s >= 0.0 {
        let gone = way(s, 0.30, 0.90);
        c.level(-2.0);
        c.decal(
            Mark::Cracks,
            cue.to,
            520.0,
            0.2,
            Paint::new(0x1a1c48, 0x8c93c8, 0xfff6dc)
                .shine(0.5)
                .worn(gone),
        );
        for i in 0..3 {
            let k = way(s, 0.04 * i as f32, 0.42 + 0.10 * i as f32);
            c.ring(
                cue.to,
                70.0 + (250.0 - 40.0 * i as f32) * settle(k),
                34.0 - 8.0 * i as f32,
                i as f32 * 2.2,
                5.9,
                needle,
                MOON.shine(0.4).dry(0.6).seed(i as f32).worn(k),
            );
        }
        // light stands up from the place in tall strokes
        for i in 0..11 {
            let n = i as f32;
            let a = TAU * n / 11.0;
            let k = way(s, -0.02 + 0.01 * n, 0.45 + 0.02 * n);
            if k > 0.0 && k < 1.0 {
                let back = a.sin() > 0.0;
                let foot = cue.to + around(a) * (70.0 + 60.0 * k);
                let h =
                    (if back { 380.0 } else { 130.0 }) * (0.6 + 0.5 * dice(n)) * settle(k * 2.0);
                c.level(if back { -1.0 } else { 2.0 });
                c.stroke(
                    &[foot, foot + UP * h * 0.5, foot + UP * h],
                    26.0 * (1.0 - 0.6 * k),
                    thorn,
                    MOON.shine(0.45).dry(0.5).seed(n).fading(rush(k), k),
                );
            }
        }
        c.level(3.0);
        c.mark(
            Mark::Burst,
            chest(cue.to) - UP * 40.0 + NEARER * 110.0,
            Vec2::splat(330.0 + 240.0 * settle(s * 5.0)),
            0.3,
            MOON.shine(0.5).dry(0.35).worn(0.06 + way(s, 0.02, 0.26)),
        );
        c.flicks(
            cue.to + UP * 50.0,
            s,
            Throw {
                count: 26,
                speed: 1500.0,
                scatter: 0.65,
                life: 0.8,
                size: 8.0,
                ..default()
            },
            MOON.shine(0.6),
        );
        c.dust(
            cue.to,
            s,
            0.9,
            230.0,
            11,
            Paint::new(0x24264e, 0x6a6c98, 0xd8d6c8)
                .seed(7.0)
                .alpha(0.8),
        );
    }
    c.shine(
        cue.to,
        0xfff0c0,
        0.5 * way(t, 0.4, 1.0) * night + 3.0 * pulse(s, 0.5),
        440.0,
    );
    c.shine(cue.from, 0x8c9ae0, 0.5 * night, 300.0);
}

/// Four quick strokes crossing.
fn star(c: &mut Canvas, at: Vec3, size: f32, paint: Paint) {
    for (x, y) in [(1.0, 0.0), (0.0, 1.35)] {
        let d = Vec3::new(x, y, 0.0) * size;
        c.stroke(&[at - d, at, at + d], size * 0.30, needle, paint.dry(0.0));
    }
}

fn falling_star(c: &mut Canvas, spot: Vec3, t: f32, k: f32, land: f32, size: f32, n: f32) {
    let from = spot + Vec3::new(-300.0, 640.0, -20.0);
    if k > 0.0 && k < 1.0 {
        let p = from.lerp(spot, k * k);
        let tail = from.lerp(spot, (k * k - 0.42).max(0.0));
        c.level(1.0);
        c.stroke(
            &[tail, tail.lerp(p, 0.5), p],
            size * 1.9,
            sweep,
            Paint::new(0x151a48, 0x27306a, 0x4a55a0)
                .dry(0.9)
                .seed(n)
                .alpha(0.8)
                .fading(0.8, 0.0),
        );
        c.stroke(
            &[tail, tail.lerp(p, 0.5), p],
            size,
            sweep,
            MOON.shine(0.5)
                .dry(0.3)
                .seed(n)
                .flow(-t * 900.0)
                .fading(0.6, 0.0),
        );
    }
    let age = t - land;
    if size < 40.0 && (0.0..0.30).contains(&age) {
        let u = age / 0.30;
        c.level(-1.0);
        c.ring(
            spot,
            14.0 + 52.0 * settle(u),
            9.0,
            n,
            5.6,
            needle,
            MOON.dry(0.4).seed(n).worn(u),
        );
        c.level(1.0);
        c.flicks(
            spot + UP * 6.0,
            age,
            Throw {
                count: 5,
                speed: 620.0,
                scatter: 0.45,
                life: 0.3,
                size: 5.0,
                seed: n,
                ..default()
            },
            MOON.shine(0.5),
        );
    }
}

// ---------------------------------------------------------------------------
// 幽冥·蚀月劫: a black sun swallows the moon over the foe and drips
// ---------------------------------------------------------------------------

fn eclipse(c: &mut Canvas, t: f32, cue: &Cue) {
    let s = t - cue.contact;
    let gone = way(s, 0.60, 1.0);
    let sun = cue.to + UP * 215.0 + SKY * 30.0 - NEARER * 260.0;
    let r = 124.0;
    let rim = |a: f32, r: f32| sun + facing(a) * r;
    let round = Vec2::splat(r * 2.3);
    c.dusk(0x0a0208, 0.60 * smooth(way(t, 0.0, 0.25)) * (1.0 - gone));
    let rise = settle(way(t, 0.0, 0.16));
    c.level(-4.0);
    c.wash(
        sun,
        Vec2::splat(580.0) * (0.6 + 0.4 * rise),
        Paint::new(0, 0x3a0a18, 0xb8402a)
            .shine(0.3)
            .alpha(0.75 * rise * (1.0 - gone)),
    );
    // the moon first, pale; then the black disc slides over it
    let cover = smooth(way(t, 0.06, cue.contact - 0.02));
    if cover < 1.0 {
        c.level(-3.5);
        c.mark(
            Mark::Moon,
            sun,
            round * rise,
            0.0,
            MOON.dry(0.9).alpha(rise),
        );
    }
    c.level(-3.0);
    c.mark(
        Mark::Moon,
        sun + (Vec3::X * 190.0 + SKY * 90.0) * (1.0 - cover),
        round * 1.01,
        0.0,
        Paint::new(0x07040a, 0x0d0810, 0x1b1020)
            .dry(0.2)
            .alpha(way(t, 0.04, 0.14))
            .worn(gone),
    );
    // corona: ragged red strokes thrown from the rim
    let blaze = settle(way(s, -0.04, 0.10));
    if blaze > 0.0 {
        for i in 0..24 {
            let n = i as f32;
            let a = TAU * (n + 0.4 * throw(n)) / 24.0;
            let long = (40.0 + 115.0 * dice(n + 0.3).powi(2))
                * blaze
                * (0.85 + 0.15 * (t * 11.0 + n).sin());
            c.level(-3.2);
            c.stroke(
                &curve(
                    rim(a, r - 10.0),
                    rim(a, r + long * 0.6),
                    rim(a + long * 0.0034, r + long),
                    8,
                ),
                32.0,
                thorn,
                BLOOD
                    .shine(0.3)
                    .dry(0.45)
                    .seed(n)
                    .flow(t * 160.0)
                    .fading(gone, 0.1 + gone),
            );
        }
        c.level(-2.9);
        c.stroke(
            &trace(0.5, 0.5 + TAU * 0.97 * blaze, 56, |a| rim(a, r + 2.0)),
            19.0,
            |u| 0.35 + 0.65 * (u * PI).sin().max(0.0).powf(0.7),
            Paint::new(0x5a0c14, 0xe0522e, 0xffd9a0)
                .shine(0.4)
                .dry(0.45)
                .worn(gone),
        );
    }
    // it bleeds ink onto the foe
    let pitch = Paint::new(0x07040c, 0x1a0c26, 0x54306c);
    for i in 0..9 {
        let n = i as f32;
        let x = (n - 4.0) * 26.0 + 8.0 * throw(n);
        let start = cue.contact - 0.16 + 0.05 * dice(n);
        let k = rush(way(t, start, start + 0.17)).sqrt();
        if k <= 0.0 {
            continue;
        }
        let front = i % 3 == 1;
        // from the lower rim to the ground, in front of the foe or behind them
        let top = sun + Vec3::X * x - SKY * (r * r - x * x).max(0.0).sqrt() * 0.96
            + if front { NEARER * 330.0 } else { Vec3::ZERO };
        let foot = cue.to + Vec3::new(x * 1.2, 0.0, if front { 46.0 } else { -50.0 });
        let sway = Vec3::X * 14.0 * (n * 2.0).sin();
        c.level(if front { 1.0 } else { -1.0 });
        c.stroke(
            &curve(top, top.lerp(foot, 0.5) + sway, top.lerp(foot, k), 14),
            if front { 17.0 } else { 26.0 } * (1.0 + 0.3 * dice(n)),
            |u| 0.35 + 0.65 * (1.0 - u).powf(2.2) + 0.45 * (u * 7.0 - 6.0).max(0.0),
            pitch
                .dry(0.12)
                .lean(0.3)
                .seed(n)
                .flow(-t * 260.0)
                .fading(way(s, 0.25, 0.65), way(s, 0.40, 0.85)),
        );
        if k >= 1.0 {
            let u = way(t, start + 0.17, start + 0.8);
            c.level(-2.0);
            c.decal(
                Mark::Splat(i),
                foot,
                100.0 + 70.0 * settle(u),
                n,
                pitch.dry(0.4).worn(rush(u)),
            );
        }
    }
    if s >= 0.0 {
        c.level(-2.5);
        c.stain(
            cue.to,
            220.0,
            Paint::new(0, 0x050308, 0x12060f).alpha(0.8 * (1.0 - gone)),
        );
        c.level(3.0);
        c.mark(
            Mark::Splat(0),
            chest(cue.to) + NEARER * 90.0,
            Vec2::splat(250.0 + 130.0 * settle(s * 6.0)),
            2.2,
            GLOOM.dry(0.8).worn(0.04 + way(s, 0.03, 0.40)),
        );
        for i in 0..3 {
            let k = way(s, 0.05 * i as f32, 0.45 + 0.08 * i as f32);
            c.level(-1.0);
            // it draws inwards
            c.ring(
                cue.to,
                240.0 - 170.0 * smooth(k),
                22.0,
                i as f32 * 2.1 + 3.0 * k,
                3.4,
                sweep,
                BLOOD.dry(0.6).seed(i as f32).worn(rush(k)),
            );
        }
        c.level(3.0);
        c.flicks(
            chest(cue.to),
            s,
            Throw {
                count: 14,
                speed: 900.0,
                scatter: 0.8,
                life: 0.5,
                size: 9.0,
                ..default()
            },
            GLOOM,
        );
    }
    c.shine(
        cue.to,
        0xe0402a,
        0.7 * rise * (1.0 - gone) + 1.9 * pulse(s, 0.45),
        340.0,
    );
}

// ---------------------------------------------------------------------------
// 御剑·万剑归宗: swords open like a fan behind the hero, fly, and one comes down
// ---------------------------------------------------------------------------

fn sword_array(c: &mut Canvas, t: f32, cue: &Cue) {
    const SWORDS: usize = 15;
    let s = t - cue.contact;
    let gone = way(s, 0.45, 0.85);
    let hub = cue.from + UP * 150.0 - NEARER * 120.0;
    c.dusk(0x081018, 0.45 * smooth(way(t, 0.05, 0.4)) * (1.0 - gone));
    // seal under the hero
    c.level(-2.0);
    let on = 1.0 - way(t, 0.65, 0.95);
    for (r, w, turn) in [(150.0, 13.0, 1.0), (118.0, 6.0, -1.3)] {
        c.ring(
            cue.from,
            r,
            w,
            turn * t * 1.4,
            TAU * settle(way(t, 0.0, 0.25)) * 0.97,
            even,
            STEEL.dry(0.6).worn(1.0 - on),
        );
    }
    for i in 0..8 {
        let a = around(TAU * i as f32 / 8.0 + t * 1.4);
        let side = Vec3::new(-a.z, 0.0, a.x);
        let k = settle(way(t, 0.05 + 0.02 * i as f32, 0.20 + 0.02 * i as f32)) * on;
        for j in 0..3 {
            let p = cue.from + a * (126.0 + 8.0 * j as f32 - 2.0);
            if (i * 5 + j) % 3 == 0 {
                c.stroke(
                    &[p - side * 17.0 * k, p - side * 10.0 * k, p - side * 3.0],
                    5.0,
                    even,
                    STEEL.dry(0.1).alpha(k),
                );
                c.stroke(
                    &[p + side * 3.0, p + side * 10.0 * k, p + side * 17.0 * k],
                    5.0,
                    even,
                    STEEL.dry(0.1).alpha(k),
                );
            } else {
                c.stroke(
                    &[p - side * 17.0 * k, p, p + side * 17.0 * k],
                    5.0,
                    even,
                    STEEL.dry(0.1).alpha(k),
                );
            }
        }
    }
    for i in 0..SWORDS {
        let n = i as f32;
        let u = n / (SWORDS - 1) as f32;
        let a = PI * (1.12 - 1.24 * u);
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let appear = settle(way(t, 0.03 + 0.012 * n, 0.17 + 0.012 * n));
        let stand = hub + out * (96.0 + 110.0 * appear);
        // the outer ones go first, left and right in turn
        let turn = if i % 2 == 0 {
            n * 0.5
        } else {
            SWORDS as f32 - 0.5 - n * 0.5
        };
        let go = 0.36 + 0.026 * turn;
        let land = go + 0.17;
        let spot = cue.to + around(n * 2.4) * (30.0 + 95.0 * dice(n));
        let front = around(n * 2.4).z > 0.0;
        let aim = (hub + out * 330.0 + Vec3::X * 90.0).lerp(cue.to + UP * 300.0, 0.18);
        let k = way(t, go, land);
        if k <= 0.0 {
            let draw_back = smooth(way(t, go - 0.08, go));
            c.level(-1.0);
            let dir = out
                .lerp((spot + UP * 60.0 - stand).normalize(), draw_back)
                .normalize_or(out);
            c.arrow(
                Mark::Sword,
                stand - dir * 24.0 * draw_back + out * 5.0 * (t * 9.0 + n).sin(),
                dir,
                132.0 * appear,
                52.0,
                STEEL.shine(0.2).dry(1.0).alpha(appear),
            );
        } else if k < 1.0 {
            let e = k * k * (1.6 - 0.6 * k);
            let at = |e: f32| stand.lerp(aim, e).lerp(aim.lerp(spot + UP * 60.0, e), e);
            let (p, q) = (at(e), at((e - 0.02).max(0.0)));
            let dir = (p - q).normalize_or(out);
            c.level(1.0);
            c.stroke(
                &trace((e - 0.40).max(0.0), e, 12, at),
                21.0,
                sweep,
                STEEL.dry(0.6).shine(0.3).seed(n).fading(0.7, 0.05),
            );
            c.arrow(
                Mark::Sword,
                p - dir * 40.0,
                dir,
                132.0,
                50.0,
                STEEL.shine(0.3).dry(1.0),
            );
        } else {
            // they stay in the ground
            let lean = (spot + UP * 60.0 - aim).normalize();
            let shake = 0.10 * (1.0 - way(t, land, land + 0.18)) * ((t - land) * 90.0).sin();
            let dir = (lean + Vec3::X * shake).normalize();
            let sink = way(s, 0.40 + 0.02 * n, 0.70 + 0.02 * n);
            c.level(if front { 2.0 } else { -1.0 });
            c.arrow(
                Mark::Sword,
                spot - dir * 44.0,
                dir,
                132.0,
                50.0,
                STEEL.dry(1.0).worn(sink),
            );
            let age = t - land;
            if age < 0.3 {
                c.level(-2.0);
                c.ring(
                    spot,
                    10.0 + 46.0 * settle(age / 0.3),
                    8.0,
                    n,
                    5.0,
                    needle,
                    DUST.dry(0.5).worn(age / 0.3),
                );
                c.level(3.0);
                c.flicks(
                    spot,
                    age,
                    Throw {
                        count: 4,
                        speed: 560.0,
                        scatter: 0.5,
                        life: 0.25,
                        size: 5.0,
                        seed: n,
                        ..default()
                    },
                    STEEL.shine(0.4),
                );
            }
        }
    }
    // the great sword: a shape in the sky, then a line, then it stands before them
    let form = settle(way(t, 0.46, 0.68));
    if form > 0.0 {
        let drop = rush(way(t, cue.contact - 0.16, cue.contact));
        let tip = cue.to + Vec3::new(-10.0, 540.0 * (1.0 - drop) + 6.0, -36.0);
        let long = 560.0;
        let sink = way(s, 0.42, 0.85);
        if drop > 0.0 {
            c.level(-1.6);
            let dry = way(s, 0.02, 0.35);
            c.stroke(
                &[tip + UP * 860.0, tip + UP * 430.0, tip + UP * 60.0],
                150.0,
                even,
                SUMI.dry(0.95).alpha(0.7).fading(0.35 + dry, 0.1 + dry),
            );
            c.stroke(
                &[tip + UP * 860.0, tip + UP * 430.0, tip + UP * 60.0],
                92.0,
                even,
                STEEL
                    .dry(0.85)
                    .shine(0.3)
                    .flow(t * 1800.0)
                    .fading(0.45 + dry, 0.2 + dry),
            );
        }
        c.level(-1.4);
        c.arrow(
            Mark::Sword,
            tip + UP * long * 0.47,
            -UP,
            long,
            240.0 * form,
            STEEL
                .shine(0.2 + 0.4 * pulse(s, 0.3))
                .dry(1.0)
                .alpha(form)
                .worn(sink),
        );
    }
    if s >= 0.0 {
        c.level(-2.0);
        c.decal(Mark::Cracks, cue.to, 560.0, 0.9, CRACK.worn(gone));
        for i in 0..2 {
            let k = way(s, 0.05 * i as f32, 0.45 + 0.1 * i as f32);
            c.ring(
                cue.to,
                80.0 + 230.0 * settle(k),
                36.0 - 12.0 * i as f32,
                i as f32 * 2.0,
                5.9,
                needle,
                STEEL.shine(0.3).dry(0.7).seed(i as f32).worn(k),
            );
        }
        c.level(3.0);
        c.mark(
            Mark::Burst,
            chest(cue.to) + NEARER * 110.0,
            Vec2::splat(320.0 + 260.0 * settle(s * 5.0)),
            0.9,
            STEEL.shine(0.5).dry(0.4).worn(0.06 + way(s, 0.02, 0.24)),
        );
        c.mark(
            Mark::Splat(1),
            chest(cue.to) + NEARER * 100.0,
            Vec2::splat(330.0),
            1.9,
            SUMI.worn(0.12 + way(s, 0.02, 0.35)),
        );
        c.dust(cue.to, s, 0.85, 230.0, 11, DUST.seed(3.0));
        stones(c, cue.to, s, 12, 760.0, 32.0, EARTH.seed(2.0));
        c.flicks(
            cue.to + UP * 60.0,
            s,
            Throw {
                count: 24,
                speed: 1500.0,
                scatter: 0.6,
                life: 0.6,
                size: 8.0,
                ..default()
            },
            STEEL.shine(0.5),
        );
    }
    c.shine(cue.from, 0xa8e4f0, 0.7 * way(t, 0.05, 0.3) * on, 300.0);
    c.shine(
        cue.to,
        0xc8f0f4,
        0.6 * way(t, 0.5, 0.8) * (1.0 - gone) + 2.6 * pulse(s, 0.4),
        420.0,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::roguelike::skill::{ALL_SKILLS, skill as definition};

    /// Every skill, at every instant, paints numbers, shows something at its contact, and leaves the
    /// canvas small enough for a browser.
    #[test]
    fn every_skill_paints_from_cast_to_end() {
        let (from, to) = (Vec3::new(-400.0, 0.0, 88.0), Vec3::new(300.0, 0.0, 54.0));
        for id in ALL_SKILLS {
            let style = definition(id).vfx;
            let effect = skill(style, from, to);
            let mut most = 0;
            for i in 0..=(effect.life * 60.0) as usize {
                let mut c = Canvas::default();
                (effect.paint)(&mut c, i as f32 / 60.0, &effect.cue);
                most = most.max(c.position.len());
                let bad = c
                    .position
                    .iter()
                    .flatten()
                    .chain(c.uv.iter().flatten())
                    .chain(c.how.iter().flatten())
                    .any(|x| !x.is_finite());
                assert!(!bad, "{style:?} at frame {i}");
            }
            assert!((60..14_000).contains(&most), "{style:?} uses {most} points");
            let mut c = Canvas::default();
            (effect.paint)(&mut c, effect.cue.contact.max(0.2) + 0.001, &effect.cue);
            assert!(
                !c.lights.is_empty(),
                "{style:?} throws no light at its contact"
            );
            assert!(
                effect.life > effect.cue.contact + 0.4,
                "{style:?} ends with its blow"
            );
        }
    }

    #[test]
    fn every_skill_has_its_own_choreography() {
        let styles: std::collections::HashSet<_> = ALL_SKILLS
            .into_iter()
            .map(|id| definition(id).vfx)
            .collect();
        assert_eq!(styles.len(), 20);
    }
}
