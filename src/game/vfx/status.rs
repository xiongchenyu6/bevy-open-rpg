//! What poison, fire, ice and thunder do to someone turn after turn.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{Cue, Effect, Host, blows::Site, canvas::*, skills::*};

/// The miasma has no more layers than this.
pub const MIASMA_MAX: u8 = 5;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatusVfxState {
    pub poison_stacks: u8,
    pub burn_turns: u8,
    pub frozen: bool,
    pub stunned: bool,
    /// Layers of haze over the hero's side.
    pub miasma: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusBurstKind {
    Poison,
    Burn,
    Freeze,
    Stun,
    Resist,
}

/// A lasting affliction on screen.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Aura {
    Poison,
    Burn,
    Freeze,
    Stun,
    /// One layer of the haze.
    Miasma(u8),
}

pub(super) fn follow(
    mut commands: Commands,
    status: Res<StatusVfxState>,
    mut shown: Query<(Entity, &Aura, &mut Effect)>,
) {
    let on_the_foe = [
        (Aura::Poison, status.poison_stacks > 0),
        (Aura::Burn, status.burn_turns > 0),
        (Aura::Freeze, status.frozen),
        (Aura::Stun, status.stunned),
    ];
    let layers = (0..MIASMA_MAX).map(|layer| (Aura::Miasma(layer), status.miasma > layer));
    for (kind, on) in on_the_foe.into_iter().chain(layers) {
        let there = shown.iter_mut().find(|(_, k, _)| **k == kind);
        match (there, on) {
            (Some((entity, _, mut effect)), false) => {
                effect.leave();
                commands.entity(entity).remove::<Aura>();
            }
            (None, true) => {
                let lasting = |paint: fn(&mut Canvas, f32, &Cue)| {
                    Effect::new(Site::foe(0.0), f32::INFINITY, paint).staying_with(Host::Foe)
                };
                let aura = match kind {
                    Aura::Poison => lasting(poisoned),
                    Aura::Burn => lasting(burning),
                    Aura::Freeze => lasting(frozen),
                    Aura::Stun => lasting(stunned),
                    Aura::Miasma(layer) => Effect::new(
                        Site::hero(0.0),
                        f32::INFINITY,
                        move |c: &mut Canvas, t: f32, cue: &Cue| haze(c, t, cue, layer),
                    ),
                };
                commands.spawn((kind, aura));
            }
            _ => {}
        }
    }
}

/// `t` turned into a number of the current round and how far that round is, for things that repeat.
fn round(t: f32, every: f32, offset: f32) -> (f32, f32) {
    let x = t / every + offset;
    (x.floor(), x.fract())
}

fn poisoned(c: &mut Canvas, t: f32, cue: &Cue) {
    let on = way(t, 0.3, 0.9);
    c.stain(cue.to, 120.0, VENOM_MIST.alpha(0.40 * on));
    for i in 0..6 {
        let (n, k) = round(t, 2.4, i as f32 / 6.0);
        let seed = n * 7.7 + i as f32;
        let at = cue.to
            + around(TAU * (i as f32 / 6.0 + 0.1 * dice(seed))) * 70.0
            + UP * (14.0 + 50.0 * k);
        let size = 46.0 + 44.0 * k;
        c.mark(
            Mark::Puff(i),
            at,
            Vec2::new(size * 1.3, size),
            0.6 * throw(seed),
            VENOM_MIST
                .seed(seed)
                .alpha(0.55 * on * (k * 5.0).min(1.0))
                .worn(0.25 + 0.75 * k),
        );
    }
    for i in 0..4 {
        let (n, k) = round(t, 1.5, i as f32 * 0.27);
        let seed = n * 3.3 + i as f32;
        let at = cue.to + around(TAU * dice(seed)) * 55.0 + UP * (10.0 + 150.0 * k);
        let up = UP * 9.0 + Vec3::X * 5.0 * (k * 9.0 + seed).sin();
        c.stroke(
            &[at - up, at, at + up],
            7.0 * (1.0 - k),
            needle,
            VENOM.dry(0.0).alpha(on),
        );
    }
}

fn burning(c: &mut Canvas, t: f32, cue: &Cue) {
    let on = way(t, 0.3, 0.9);
    for i in 0..7 {
        let (n, k) = round(t, 0.85, i as f32 / 7.0);
        let seed = n * 5.1 + i as f32;
        let a = TAU * (i as f32 / 7.0) + 0.5 * throw(seed);
        let foot = cue.to + around(a) * (46.0 + 16.0 * dice(seed + 0.3)) + UP * 4.0;
        c.flame(
            foot,
            (56.0 + 44.0 * dice(seed + 0.5)) * on,
            22.0,
            t,
            k,
            FIRE.seed(seed),
        );
    }
    let (n, k) = round(t, 0.8, 0.0);
    c.flicks(
        cue.to + UP * 50.0,
        k * 0.8,
        Throw {
            count: 4,
            speed: 160.0,
            scatter: 0.5,
            weight: -60.0,
            life: 0.8,
            size: 4.0,
            seed: n,
            ..default()
        },
        EMBER,
    );
    let flicker = 0.75 + 0.25 * (t * 17.0).sin() * (t * 7.3).sin();
    c.shine(cue.to, 0xff7a2a, 0.9 * on * flicker, 210.0);
}

fn frozen(c: &mut Canvas, t: f32, cue: &Cue) {
    let grow = settle(way(t, 0.1, 0.45));
    c.stain(cue.to, 130.0 * grow, RIME.alpha(0.6));
    ice_ring(c, cue.to, 58.0, 9, 96.0 * grow, 30.0, 3.0, ICE);
    let (_, k) = round(t, 2.6, 0.0);
    let glint = (k * 3.0 - 1.0).clamp(0.0, 1.0);
    let at = cue.to + Vec3::new(-34.0 + 60.0 * glint, 70.0 + 60.0 * glint, 70.0);
    c.stroke(
        &[
            at - Vec3::new(9.0, 14.0, 0.0),
            at,
            at + Vec3::new(9.0, 14.0, 0.0),
        ],
        5.0,
        needle,
        ICE.alpha((glint * PI).sin()).dry(0.0),
    );
    c.shine(cue.to, 0x8fc8ff, 0.35 * grow, 180.0);
}

fn stunned(c: &mut Canvas, t: f32, cue: &Cue) {
    let on = way(t, 0.2, 0.5);
    let head = cue.to + UP * 292.0;
    for i in 0..3 {
        let a = t * 4.2 + i as f32 * TAU / 3.0;
        c.ring(
            head,
            52.0 + 5.0 * (t * 3.0 + i as f32).sin(),
            8.0,
            a,
            1.5,
            sweep,
            THUNDER.alpha(on).dry(0.3).seed(i as f32),
        );
    }
    let (n, k) = round(t, 0.55, 0.0);
    if k < 0.35 {
        let a = around(TAU * dice(n)) * 50.0;
        let b = around(TAU * dice(n + 0.4)) * 40.0;
        c.stroke(
            &jagged(head + a, cue.to + b + UP * 150.0, 26.0, n),
            4.0,
            even,
            THUNDER.dry(0.0).alpha(on * (1.0 - k / 0.35)),
        );
    }
}

/// A layer of the miasma: banks of it creep from the root over the ground, thickest around the hero, each
/// layer higher and wider than the one below.
fn haze(c: &mut Canvas, t: f32, cue: &Cue, layer: u8) {
    let n = layer as f32;
    let on = settle(way(t, 0.0, 1.1));
    let (root, hero) = (cue.from, cue.to);
    c.stain(
        hero.lerp(root, 0.12),
        150.0 + 26.0 * n,
        MIASMA.seed(n).alpha(0.26 * on),
    );
    for i in 0..6 {
        // from the root to well past the hero, slowly, then again
        let (round, k) = round(t, 7.0 + 0.9 * n, (i as f32 + 0.37 * n) / 6.0);
        let seed = round * 4.3 + i as f32 * 1.7 + n * 11.0;
        let along = root.lerp(hero, 0.18 + 1.12 * k);
        let aside = NEARER * (120.0 * throw(seed) - 14.0 * n);
        let at = along + aside + UP * (16.0 + 30.0 * n + 8.0 * (t * 0.9 + seed).sin());
        let there = (k * 5.0).min(1.0) * ((1.0 - k) * 4.0).min(1.0);
        let size = 74.0 + 34.0 * k + 12.0 * n;
        c.mark(
            Mark::Puff(i),
            at,
            Vec2::new(size * 2.3, size),
            0.16 * throw(seed + 0.5),
            MIASMA
                .seed(seed)
                .alpha(0.46 * on * there)
                .worn(0.18 + 0.5 * (1.0 - there)),
        );
    }
}

/// The haze closes around the hero and is breathed in.
pub fn choke(contact: f32) -> Effect {
    Effect::new(Site::hero(contact), contact + 0.9, |c, t, cue| {
        let age = t - cue.contact;
        if age < 0.0 {
            return;
        }
        let k = settle(way(age, 0.0, 0.55));
        let gone = way(age, 0.45, 0.9);
        for i in 0..7 {
            let seed = i as f32;
            let from = around(TAU * seed / 7.0) * 130.0 + UP * 20.0;
            let into = UP * (105.0 + 60.0 * dice(seed)) + around(TAU * dice(seed + 0.4)) * 18.0;
            let size = 74.0 - 26.0 * k;
            c.mark(
                Mark::Puff(i),
                cue.to + from.lerp(into, k),
                Vec2::new(size * 1.4, size),
                0.9 * throw(seed),
                MIASMA
                    .seed(seed)
                    .alpha(0.7 * way(age, 0.0, 0.12) * (1.0 - gone))
                    .worn(0.2 + 0.7 * gone),
            );
        }
    })
    .staying_with(Host::Hero)
}

/// The moment an affliction bites.
pub fn burst(kind: StatusBurstKind) -> Effect {
    let cue = Site::foe(0.0);
    let bite = match kind {
        StatusBurstKind::Poison => Effect::new(cue, 0.75, |c, t, cue| {
            let chest = cue.to + UP * 130.0 + NEARER * 90.0;
            let k = t / 0.75;
            c.level(-1.0);
            c.mark(
                Mark::Splat(1),
                chest - NEARER * 180.0,
                Vec2::splat(190.0 + 130.0 * settle(k * 2.0)),
                0.4,
                VENOM.seed(1.0).worn(k),
            );
            c.level(1.0);
            c.dust(cue.to, t, 0.7, 105.0, 7, VENOM_MIST.alpha(0.8));
            c.flicks(
                chest,
                t,
                Throw {
                    count: 9,
                    speed: 620.0,
                    scatter: 0.7,
                    ..default()
                },
                VENOM,
            );
        }),
        StatusBurstKind::Burn => Effect::new(cue, 0.7, |c, t, cue| {
            for i in 0..11 {
                let a = TAU * i as f32 / 11.0;
                let life = way(t, 0.02 * (i % 4) as f32, 0.45 + 0.2 * dice(i as f32));
                let tall = 130.0 + 90.0 * dice(i as f32 + 0.5);
                c.flame(
                    cue.to + around(a) * 52.0,
                    tall,
                    44.0,
                    t,
                    life,
                    FIRE.seed(i as f32),
                );
            }
            c.flicks(
                cue.to + UP * 90.0,
                t,
                Throw {
                    count: 14,
                    speed: 700.0,
                    scatter: 0.6,
                    weight: 300.0,
                    life: 0.65,
                    size: 6.0,
                    ..default()
                },
                EMBER,
            );
            c.shine(cue.to, 0xff7a2a, 2.4 * (1.0 - t / 0.7), 300.0);
        }),
        StatusBurstKind::Freeze => Effect::new(cue, 0.7, |c, t, cue| {
            let k = t / 0.7;
            c.stain(cue.to, 170.0 * settle(k * 3.0), RIME.alpha(0.8 * (1.0 - k)));
            ice_ring(
                c,
                cue.to,
                72.0,
                11,
                150.0 * settle(t / 0.12),
                34.0,
                1.0,
                ICE.worn(way(t, 0.32, 0.68)),
            );
            shatter(c, cue.to + UP * 120.0, t - 0.10, 12, 620.0, 2.0);
            c.shine(cue.to, 0x9fd0ff, 1.6 * (1.0 - k), 260.0);
        }),
        StatusBurstKind::Stun => Effect::new(cue, 0.6, |c, t, cue| {
            for i in 0..3 {
                let hit = 0.07 * i as f32;
                let age = t - hit;
                if (0.0..0.24).contains(&age) {
                    let foot = cue.to + around(TAU * (0.1 + i as f32 * 0.37)) * 46.0;
                    c.bolt(
                        foot + UP * 420.0 + Vec3::X * 60.0 * throw(i as f32),
                        foot,
                        12.0 * (1.0 - age / 0.24),
                        52.0,
                        i as f32 + (age * 24.0).floor() * 0.31,
                        THUNDER,
                    );
                }
            }
            c.shine(cue.to, 0xb8a0ff, 2.6 * (1.0 - t / 0.6), 300.0);
        }),
        StatusBurstKind::Resist => Effect::new(cue, 0.55, |c, t, cue| {
            let k = t / 0.55;
            for i in 0..3 {
                let a = TAU * i as f32 / 3.0 + 1.6 * settle(k);
                for up in [40.0, 130.0, 220.0] {
                    c.ring(
                        cue.to + UP * up,
                        92.0 - 18.0 * settle(k),
                        15.0,
                        a + up * 0.01,
                        1.5,
                        sweep,
                        STEEL.seed(i as f32 + up).fading(0.3 + 0.7 * k, k * k),
                    );
                }
            }
        }),
    };
    bite.staying_with(Host::Foe)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn an_affliction_that_ends_fades_instead_of_vanishing() {
        let mut world = World::new();
        world.insert_resource(StatusVfxState {
            burn_turns: 1,
            ..default()
        });
        world.run_system_once(follow).unwrap();
        world.insert_resource(StatusVfxState::default());
        world.run_system_once(follow).unwrap();
        let mut left = world.query::<(&Effect, Has<Aura>)>();
        let (fire, lasting) = left.single(&world).expect("the fire is still there");
        assert!(fire.leaving && fire.life.is_finite() && !lasting);
    }
}
