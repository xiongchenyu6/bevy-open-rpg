//! What a fight sounds like. A blow is heard on the frame it is seen to land; what leads up to it is timed so
//! that its loudest moment falls on that frame too.

use bevy::prelude::*;

use super::{
    BattleState, CLOSING, EnemyIntent, EnemyStatuses, Phase, PlayerAction, arena,
    feel::{self, BattleFeel, BattleStreakState, ENEMY_CONTACT_FRACTION, Target, Weight},
    ui::moments,
};
use crate::game::{
    PlayerStats,
    roguelike::{
        FightRank, RunState,
        skill::{self, Element, SkillKind, SkillStatus, VfxStyle},
    },
    sound::{Fight, Sound, voices},
    vfx::blows::Assault,
    world::people::Person,
};

/// Where the two sides stand between left and right.
const HERO: f32 = -0.25;
const ENEMY: f32 = 0.25;

/// Seconds that are left of a won fight when the mark of victory comes down and the music cheers.
const CHEER: f32 = CLOSING - moments::STAMPED;

/// When wards and blessings that strike nobody are complete, in seconds.
const WARDED: f32 = 0.35;

/// Heard later, on the battle's own clock: it stands still while a blow holds.
struct Later {
    seconds: f32,
    name: &'static str,
    gain: f32,
    pitch: f32,
}

/// What the fight looked like a frame ago.
pub(super) struct Seen {
    phase: Phase,
    timer: f32,
    menu: usize,
    skills: bool,
    skill: usize,
    refused: u32,
    breaks: u32,
    counters: u32,
    true_form: bool,
    shield: i32,
    statuses: EnemyStatuses,
    miasma: u8,
    hp: i32,
    mp: i32,
    revived: bool,
    /// The action under way has landed its own blow; what follows is a companion's.
    landed: bool,
    /// The enemy has gone down.
    felled: bool,
    /// Further strokes against the enemy.
    later: Vec<Later>,
}

impl Seen {
    fn of(state: &BattleState, stats: &PlayerStats, run: &RunState) -> Self {
        Self {
            phase: state.phase,
            timer: state.timer,
            menu: state.menu_index,
            skills: state.skill_menu,
            skill: state.skill_cursor,
            refused: state.refused,
            breaks: state.tactics.breaks,
            counters: state.tactics.counters,
            true_form: state.boss_phase2,
            shield: state.player_shield,
            statuses: state.statuses,
            miasma: state.miasma,
            hp: stats.hp,
            mp: stats.mp,
            revived: run.revive_used,
            landed: false,
            felled: false,
            later: Vec::new(),
        }
    }
}

/// Strokes of a skill's picture besides the one that lands: seconds from it, loudness and pitch.
fn strokes(style: VfxStyle) -> &'static [(f32, f32, f32)] {
    match style {
        // rings of ice stand up one inside the other, and at last they break
        VfxStyle::GlacierCrown => &[(-0.34, 0.30, 1.30), (-0.20, 0.45, 1.15), (0.62, 0.35, 1.40)],
        VfxStyle::StormChain => &[(0.17, 0.50, 1.10)],
        VfxStyle::ThunderPrison => &[(0.10, 0.45, 1.15), (0.22, 0.40, 0.95)],
        VfxStyle::BladeStorm => &[(0.10, 0.50, 1.15), (0.21, 0.50, 0.95)],
        _ => &[],
    }
}

fn magic(element: Element) -> (&'static str, &'static str) {
    match element {
        Element::Fire => ("cast_fire", "hit_fire"),
        Element::Ice => ("cast_ice", "hit_ice"),
        Element::Thunder => ("cast_thunder", "hit_thunder"),
        Element::Wind => ("cast_wind", "hit_wind"),
        Element::Earth => ("cast_earth", "hit_earth"),
        Element::Water => ("cast_water", "hit_water"),
        Element::Wood => ("cast_wood", "hit_wood"),
        Element::Light => ("cast_radiance", "hit_radiance"),
        Element::Dark => ("cast_dark", "hit_dark"),
        Element::Sword => ("cast_sword", "hit_sword"),
    }
}

/// Runs between the frame's rules and its picture.
pub(super) fn listen(
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    run: Res<RunState>,
    feel: Res<BattleFeel>,
    streak: Res<BattleStreakState>,
    fighters: Query<(&arena::Fighter, &Person)>,
    mut sound: ResMut<Sound>,
    mut seen: Local<Option<Seen>>,
) {
    let mut was = match seen.take() {
        Some(seen) if !state.is_added() => seen,
        _ => {
            sound.play("draw").pan(HERO);
            sound.play(voices(state.enemy.face).0).pan(ENEMY).after(0.4);
            if run.opening_strike() > 0 {
                sound.play("hit_thunder").gain(0.7).pan(ENEMY).after(1.0);
            }
            Seen::of(&state, &stats, &run)
        }
    };
    was.later.retain_mut(|later| {
        later.seconds -= feel.dt();
        if later.seconds <= 0.0 {
            sound
                .play(later.name)
                .gain(later.gain)
                .pitch(later.pitch)
                .pan(ENEMY);
        }
        later.seconds > 0.0
    });
    let guardian = run.current_fight == Some(FightRank::Boss);
    // a phase that begins again has its clock wound up again
    let begins = state.phase != was.phase || state.timer > was.timer;
    if begins {
        was.landed = false;
        match state.phase {
            Phase::PlayerActing => act(&state, &mut was, &run, &feel, &mut sound),
            Phase::EnemyActing => suffer(&state, &was, &feel, &mut sound),
            Phase::Won => {
                // the wind takes the body
                sound.play("vanish").pan(ENEMY).after(arena::PARTING);
            }
            Phase::Lost => {
                let body = arena::landing(&fighters, Target::Hero, Weight::Normal);
                let beaten = sound.play("beaten").pan(HERO);
                beaten.landing(body.map_or(0.0, |(ground, _)| ground));
            }
            Phase::Menu if run.revive_used && !was.revived => {
                // the talisman burns up, and its warmth draws the hero back
                sound.play("hit_fire").gain(0.5).pitch(0.8).pan(HERO);
                sound.play("breakthrough").pan(HERO);
            }
            Phase::Menu => {
                // what the companions do for the hero before the next turn
                if stats.hp > was.hp {
                    sound.play("heal").gain(0.5).pan(HERO);
                }
                if stats.mp > was.mp {
                    sound.play("sleeve_bell").pan(HERO);
                }
            }
            Phase::Fled => {}
        }
    } else if state.phase == Phase::Menu {
        choose(&state, &was, &mut sound);
    } else if state.phase == Phase::Won && was.timer > CHEER && state.timer <= CHEER {
        sound.sting(if guardian { "triumph" } else { "victory" });
    }
    // the enemy falls with the blow that kills it, or when the fight is won if it had to finish its own
    let mut blows = feel.fired_impacts().iter();
    let fatal = blows.find(|blow| blow.kill && blow.target == Target::Enemy);
    let fatal = match state.phase {
        Phase::Won => begins.then_some(Weight::Normal),
        _ => fatal.map(|blow| blow.weight),
    };
    if let Some(weight) = fatal.filter(|_| !was.felled)
        && let Some((ground, girth)) = arena::landing(&fighters, Target::Enemy, weight)
    {
        let (_, cry) = voices(state.enemy.face);
        let (gain, pitch) = if guardian { (1.3, 0.7) } else { (1.0, 0.8) };
        let last = sound.play(cry).gain(gain).pitch(pitch).pan(ENEMY);
        last.after(0.06);
        was.felled = true;
        was.later.push(Later {
            seconds: ground,
            name: "fall",
            gain: 1.0,
            pitch: (1.25 - 0.5 * girth).max(0.7),
        });
    }
    let spell = (state.player_action == Some(PlayerAction::Spell))
        .then(|| run.skills.get(state.skill_cursor))
        .flatten()
        .map(|id| magic(skill::skill(*id).element).1);
    for blow in feel.fired_impacts() {
        let guarded = state.guarded;
        match blow.target {
            // poison and fire that go on burning have been heard when the turn began
            Target::Enemy if state.phase == Phase::EnemyActing => {}
            Target::Enemy => {
                let own = spell.filter(|_| !was.landed);
                if let Some(hit) = own {
                    sound.play(hit).pan(ENEMY);
                }
                let (name, gain) = match blow.weight {
                    // the sword glances off armour
                    _ if state.tactics.last_hit.resisted && !was.landed => ("parry", 0.8),
                    Weight::Light => ("hit_light", 0.6),
                    Weight::Normal => ("hit_light", 1.0),
                    Weight::Heavy => ("hit_heavy", 1.0),
                    Weight::Crit => ("hit_crit", 1.0),
                };
                sound
                    .play(name)
                    .gain(if own.is_some() { gain * 0.6 } else { gain })
                    .pitch(feel::streak_pitch_multiplier(streak.streak_hits + 1))
                    .pan(ENEMY);
                was.landed = true;
            }
            Target::Hero => {
                let gain = match blow.weight {
                    _ if guarded => 0.4,
                    Weight::Light => 0.5,
                    _ => 1.0,
                };
                sound.play("hurt").gain(gain).pan(HERO);
                if blow.weight >= Weight::Heavy && !guarded {
                    sound.play("hit_heavy").gain(0.7).pitch(0.88).pan(HERO);
                }
            }
        }
    }
    let serious = state.boss_phase2
        || run.current_fight == Some(FightRank::Elite)
        || feel::low_hp_ratio(stats.hp, stats.max_hp) > 0.0;
    sound.fight = match state.phase {
        Phase::Won | Phase::Fled => Fight::Over,
        Phase::Lost => Fight::Lost,
        _ if serious => Fight::Serious,
        _ => Fight::Even,
    };
    *seen = Some(Seen {
        landed: was.landed,
        felled: was.felled,
        later: was.later,
        ..Seen::of(&state, &stats, &run)
    });
}

/// Moving about in the command menu.
fn choose(state: &BattleState, was: &Seen, sound: &mut Sound) {
    if state.skill_menu != was.skills {
        sound.play(if state.skill_menu {
            "page"
        } else {
            "ui_cancel"
        });
    } else if (state.menu_index, state.skill_cursor) != (was.menu, was.skill) {
        sound.play("ui_move");
    } else if state.refused > was.refused {
        sound.play("ui_cancel");
    }
}

/// The hero's side begins an action.
fn act(state: &BattleState, was: &mut Seen, run: &RunState, feel: &BattleFeel, sound: &mut Sound) {
    let Some(action) = state.player_action else {
        return;
    };
    let contact = feel::contact_delay(state, action) - feel.dt();
    if state.tactics.breaks > was.breaks {
        sound.play("broken").pan(ENEMY).after(contact);
    }
    if state.miasma < was.miasma {
        // blown at, the haze thins
        sound.play("vanish").gain(0.6).after(contact + 0.2);
    }
    match action {
        PlayerAction::Attack => {
            sound.play("whoosh").pan(HERO * 0.5).landing(contact - 0.04);
            if state.tactics.last_hit.parried {
                sound.play("parry").pan(ENEMY).landing(contact);
            }
        }
        PlayerAction::Guard => {
            sound.play("guard").pan(HERO);
        }
        PlayerAction::Spell => {
            let Some(id) = run.skills.get(state.skill_cursor) else {
                return;
            };
            let spell = skill::skill(*id);
            let (cast, hit) = magic(spell.element);
            let ready = if contact > 0.0 { contact } else { WARDED };
            match spell.vfx {
                // these fill the time from the word to the blow
                VfxStyle::SwordArray => sound.play("swords"),
                VfxStyle::Starfall => sound.play("stars"),
                _ => sound.play(cast).pan(HERO).landing(ready - 0.06),
            };
            for &(at, gain, pitch) in strokes(spell.vfx) {
                was.later.push(Later {
                    seconds: contact + at,
                    name: hit,
                    gain,
                    pitch,
                });
            }
            match spell.kind {
                SkillKind::Ward => {
                    sound.play("shield").pan(HERO).landing(ready);
                }
                SkillKind::Mend => {
                    sound.play("heal").pan(HERO).after(ready);
                }
                SkillKind::Drain => {
                    sound.play("heal").gain(0.5).pan(HERO).after(contact + 0.25);
                }
                _ => {}
            }
            if matches!(spell.status, Some(SkillStatus::Poison { .. })) {
                sound.play("poison").pan(ENEMY).after(contact + 0.15);
            }
        }
        PlayerAction::Combo => {
            sound.play("ultimate").landing(contact);
            for (at, gain, pitch) in [(0.105, 0.6, 1.1), (0.225, 0.9, 0.95)] {
                was.later.push(Later {
                    seconds: contact + at,
                    name: "hit_sword",
                    gain,
                    pitch,
                });
            }
        }
        PlayerAction::Item => {
            sound.play("drink").pan(HERO);
            sound.play("heal").gain(0.8).pan(HERO).after(0.35);
        }
        PlayerAction::Flee => {
            sound.play("flee").pan(HERO);
        }
    }
}

/// The enemy's blow sounds like what is seen of it where it strikes the hero, or like the blade in its hand.
pub(super) fn assault(kind: Option<Assault>, contact: f32, sound: &mut Sound) {
    let mut strike = |name, gain: f32, late: f32| {
        let blow = sound.play(name).gain(gain).pan(HERO);
        blow.landing(contact + late);
    };
    match kind {
        None => strike("hit_sword", 0.6, 0.0),
        Some(Assault::Claws) => strike("claws", 1.0, 0.0),
        Some(Assault::Fangs) => strike("bite", 1.0, 0.0),
        Some(Assault::Palm) => strike("hit_wind", 0.6, 0.0),
        Some(Assault::Slam(force)) => strike("hit_earth", 0.6 * force, 0.0),
        Some(Assault::Blades) => {
            strike("hit_sword", 0.6, 0.0);
            strike("hit_sword", 0.5, 0.07);
        }
        // it gathers, is let go and wails its way across
        Some(Assault::Curse) => {
            sound.play("cast_dark").pan(ENEMY).landing(contact - 0.22);
            sound.play("souls").landing(contact);
            sound.play("hit_dark").gain(0.5).pan(HERO).landing(contact);
        }
        Some(Assault::Art(id)) => {
            let art = skill::skill(id);
            let (cast, hit) = magic(art.element);
            sound.play(cast).pan(ENEMY).landing(contact - 0.06);
            let blow = [(0.0, 0.7, 1.0)];
            for (at, gain, pitch) in blow.iter().chain(strokes(art.vfx)) {
                let blow = sound.play(hit).gain(*gain).pitch(*pitch).pan(HERO);
                blow.landing(contact + at);
            }
        }
    }
}

/// The enemy's turn begins.
fn suffer(state: &BattleState, was: &Seen, feel: &BattleFeel, sound: &mut Sound) {
    let (roar, cry) = voices(state.enemy.face);
    let contact = state.phase_duration * ENEMY_CONTACT_FRACTION - feel.dt();
    let transforms = state.boss_phase2 && !was.true_form;
    let (before, now) = (was.statuses, state.statuses);
    if before.poison.turns > now.poison.turns {
        sound.play("poison").pan(ENEMY);
    }
    if before.burn.turns > now.burn.turns {
        sound.play("hit_fire").gain(0.4).pan(ENEMY);
    }
    if state.miasma < was.miasma {
        // it had its source in a stance that is broken now
        sound.play("vanish").after(0.1);
    } else if state.miasma > 0 && !transforms {
        sound.play("poison").gain(0.7).pan(HERO).after(contact);
    }
    if transforms {
        sound.play("ultimate").landing(contact);
        sound.play(roar).gain(1.3).pan(ENEMY);
        if state.miasma > 0 {
            sound.play("haze").pan(ENEMY).after(contact);
        }
    } else if before.frozen && !now.frozen {
        sound.play("hit_ice").gain(0.6).pan(ENEMY);
    } else if before.stunned && !now.stunned {
        sound.play("hit_thunder").gain(0.4).pan(ENEMY);
    } else if state.enemy_attacked {
        match state.executing_intent {
            EnemyIntent::Special | EnemyIntent::Drain => {
                sound.play(roar).gain(0.8).pan(ENEMY);
            }
            EnemyIntent::Heavy | EnemyIntent::Crush => {
                sound.play(cry).pitch(0.86).pan(ENEMY);
                sound.play("whoosh").pitch(0.8).landing(contact - 0.04);
            }
            _ => {
                sound.play(cry).pan(ENEMY);
                sound.play("whoosh").landing(contact - 0.04);
            }
        }
        if state.guarded {
            sound.play("parry").pan(HERO).landing(contact);
        } else if state.player_shield < was.shield {
            sound
                .play("shield")
                .gain(0.7)
                .pitch(4.0 / 3.0)
                .pan(HERO)
                .landing(contact);
        }
    } else if state.executing_intent == EnemyIntent::Charge {
        sound.play(roar).gain(0.5).pan(ENEMY);
        sound.play("curse").gain(0.6).pan(ENEMY);
    } else if state.executing_intent == EnemyIntent::Soar {
        sound.play(cry).pan(ENEMY);
        sound.play("whoosh").pitch(0.7).pan(ENEMY);
    } else if state.executing_intent == EnemyIntent::Parry {
        sound.play("draw").gain(0.7).pan(ENEMY);
    } else if state.executing_intent == EnemyIntent::Spread {
        sound.play("haze").pan(ENEMY);
    } else if state.executing_intent == EnemyIntent::Gather {
        sound.play("heal").gain(0.6).pitch(0.75).pan(ENEMY);
    }
    if state.tactics.counters > was.counters {
        sound.play("draw").gain(0.6).pan(HERO).after(contact + 0.12);
    }
}

#[cfg(test)]
#[path = "cues_tests.rs"]
mod tests;
