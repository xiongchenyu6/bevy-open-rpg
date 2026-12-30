//! The fight acted out, second by second: gather, push off, come down, strike, hold, hop home. The rules in
//! [`super`] say who strikes and when it counts; here a blow gets its weight.

use bevy::prelude::*;

use super::{
    BattleFeel, BattleState, EnemyIntent, Phase, PlayerAction,
    arena::{Arena, PX, staged, stance},
    cues,
    feel::{self, FiredImpact, Target, Weight},
    formation::Formation,
    moves::{Approach, Blow, Moves, assault_of, beat, blade_of, moves_of},
    posts::picture_of,
    ui::moments::Entrance,
};
use crate::game::{
    PlayerStats,
    journey::Companion,
    roguelike::{cast::companion_model, scene::turn},
    sound::Sound,
    vfx::{
        self, Effect,
        blows::{self, Edge, Site, Trail},
        canvas::Canvas,
        mirror::Mirror,
    },
    world::{
        Motion, Person, PersonLook, Place,
        painting::Scenery,
        people::{self, Bones},
    },
};

/// Seconds from the victory to the moment the beaten foe begins to vanish, before the fight closes.
pub(super) const PARTING: f32 = 0.45;
/// How much faster than recorded a body falls.
const FALLING: f32 = 1.5;

/// Seconds before and after the blow between which the blade leaves a stroke: before, it is drawn back.
const CUT: f32 = 0.09;
const FOLLOW_THROUGH: f32 = 0.16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Role {
    Hero,
    Foe,
    Ally(Companion),
}

#[derive(Component)]
pub(super) struct Fighter {
    pub role: Role,
    pub at: Vec2,
    pub home: Vec2,
    /// Metres above the ground: where it hangs while it soars, and where it is by now.
    pub keeps: f32,
    pub high: f32,
    pub facing: f32,
    pub act: Option<Act>,
    pub moves: &'static Moves,
    /// Down for good.
    pub fallen: bool,
    /// Seconds since they were beaten.
    pub down: f32,
}

impl Fighter {
    pub fn new(role: Role, moves: &'static Moves, at: Vec2, home: Vec2, facing: f32) -> Self {
        Self {
            role,
            at,
            home,
            keeps: 0.0,
            high: 0.0,
            facing,
            act: None,
            moves,
            fallen: false,
            down: 0.0,
        }
    }

    /// Shows a blow that hurts. The one that kills throws the foe down; the hero may still be called back,
    /// and falls when the fight is lost. Whoever dies of a wound while striking finishes the blow first.
    fn suffer(&mut self, hit: &FiredImpact, guarded: bool, motion: &mut Motion) -> Option<Effect> {
        if hit.kill && self.role == Role::Foe && self.act.is_none() {
            return self.fall(self.way_down(hit.weight), motion);
        }
        if self.fallen || self.act.as_ref().is_some_and(|a| a.clock < a.contact) {
            return None;
        }
        let clip = match hit.weight {
            _ if guarded => self.moves.guard,
            Weight::Light => return None,
            Weight::Heavy | Weight::Crit => self.moves.struck,
            Weight::Normal => self.moves.hurt,
        };
        motion.once(clip, 1.0);
        None
    }

    /// A heavy blow throws them off their feet, after any other they topple.
    fn way_down(&self, weight: Weight) -> Blow {
        if weight >= Weight::Heavy {
            self.moves.thrown
        } else {
            self.moves.topple
        }
    }

    /// Goes down and stays there; the dust rises when the body hits the ground.
    fn fall(&mut self, way: Blow, motion: &mut Motion) -> Option<Effect> {
        if self.fallen {
            return None;
        }
        self.fallen = true;
        motion.end_with(way.clip, FALLING);
        let lands = way.strike / FALLING;
        Some(blows::tumble(match self.role {
            Role::Foe => Site::foe(lands),
            _ => Site::hero(lands),
        }))
    }
}

/// Seconds until the body of somebody felled this moment hits the ground, and its girth, for the ear.
/// `None` while they stand.
pub(super) fn landing(
    fighters: &Query<(&Fighter, &Person)>,
    who: Target,
    weight: Weight,
) -> Option<(f32, f32)> {
    let role = match who {
        Target::Hero => Role::Hero,
        Target::Enemy => Role::Foe,
    };
    match fighters.iter().find(|(f, _)| f.role == role) {
        Some((f, person)) => f
            .fallen
            .then(|| (f.way_down(weight).strike / FALLING, person.girth)),
        None => Some((0.6, 0.5)),
    }
}

// ---------------------------------------------------------------------------
// One blow or gesture
// ---------------------------------------------------------------------------

/// How a part of the way is covered.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pace {
    /// Through the air: nothing speeds them up or slows them down.
    Even,
    /// Shoots forward from rest.
    Rushing,
    /// Runs out.
    Settling,
    /// From rest to rest.
    Soft,
}

impl Pace {
    fn at(self, k: f32) -> f32 {
        match self {
            Self::Even => k,
            Self::Rushing => k * (0.4 + 0.6 * k),
            Self::Settling => 1.0 - (1.0 - k) * (1.0 - k),
            Self::Soft => k * k * (3.0 - 2.0 * k),
        }
    }
}

/// A part of somebody's way through an act.
#[derive(Clone, Copy, Debug)]
struct Leg {
    to: Vec2,
    /// Second of the act at which they are there.
    until: f32,
    pace: Pace,
    /// Metres above the ground at its end, and how much higher they are in the middle of a leap.
    high: f32,
    arc: f32,
    /// How hard their feet strike the ground at its end, pushing off or coming down.
    tread: f32,
    /// Looks where they go and not at the other.
    ahead: bool,
}

impl Leg {
    fn new(to: Vec2, until: f32, pace: Pace) -> Self {
        Self {
            to,
            until,
            pace,
            high: 0.0,
            arc: 0.0,
            tread: 0.0,
            ahead: false,
        }
    }

    /// Through the air in a bow so many metres high.
    fn leap(to: Vec2, until: f32, arc: f32) -> Self {
        Self {
            arc,
            ..Self::new(to, until, Pace::Even)
        }
    }

    fn high(self, high: f32) -> Self {
        Self { high, ..self }
    }

    fn tread(self, tread: f32) -> Self {
        Self { tread, ..self }
    }
}

/// Where somebody is in the middle of an act.
#[derive(Clone, Copy, Debug)]
struct Step {
    at: Vec2,
    high: f32,
    ahead: bool,
}

/// One blow or gesture on the battle's clock.
#[derive(Clone, Debug)]
pub(super) struct Act {
    pub blow: Blow,
    /// Seconds from the start to the blow landing.
    pub contact: f32,
    end: f32,
    from: Vec2,
    /// The way to the other and back home. Who acts from where they stand has none.
    way: Vec<Leg>,
    /// When which clip begins, and how fast it runs.
    clips: Vec<(f32, &'static str, f32)>,
    /// Seconds in which they go up in ink, are gone, and are there again.
    veils: Vec<[f32; 4]>,
    pub clock: f32,
    begun: usize,
}

/// A blow with the whole body.
#[derive(Clone, Copy, Debug)]
struct Strike {
    blow: Blow,
    contact: f32,
    /// When they are home again, if they leap or fly.
    end: f32,
    from: Vec2,
    /// Where to strike from, and where to go afterwards.
    to: Vec2,
    home: Vec2,
    heavy: bool,
}

/// Seconds in which the knees bend before a leap.
const GATHER: f32 = 0.12;
/// Metres they lean into the blow.
const PRESS: f32 = 0.12;

impl Act {
    /// A gesture from where they stand.
    fn gesture(blow: Blow, contact: f32, end: f32, from: Vec2) -> Self {
        let lead = blow.strike.min(contact * 0.7).max(0.01);
        Self {
            blow,
            contact,
            end,
            from,
            way: Vec::new(),
            clips: vec![(contact - lead, blow.clip, blow.strike / lead)],
            veils: Vec::new(),
            clock: 0.0,
            begun: 0,
        }
    }

    /// There, the blow, and back. Whoever has no leap for the way back walks it when the act is over.
    fn strike(moves: &Moves, s: Strike) -> Self {
        let Strike {
            contact,
            end,
            from,
            to,
            home,
            ..
        } = s;
        let dir = (to - from).normalize_or_zero();
        let force = if s.heavy { 1.5 } else { 1.0 };
        let stay = contact + if s.heavy { 0.28 } else { 0.20 };
        let (mut veils, mut clips) = (Vec::new(), Vec::new());
        // the swing may take up the whole way there: drawing back is part of it
        let mut lead = s.blow.strike.min(contact);
        let way = match moves.approach {
            Approach::Leap(high) => {
                if let Some(push) = moves.push.filter(|_| contact - lead > GATHER) {
                    clips.push((0.0, push.clip, push.strike / GATHER));
                }
                let mut way = vec![
                    Leg::new(from - dir * 0.10, GATHER, Pace::Soft).tread(0.5 * force),
                    Leg::leap(to, contact - 0.05, high * force).tread(0.9 * force),
                    Leg::new(to + dir * PRESS, contact + 0.10, Pace::Settling),
                    Leg::new(to + dir * PRESS, stay, Pace::Even),
                ];
                if let Some(hop) = moves.hop {
                    clips.push((stay, hop.clip, hop.strike / (end - stay)));
                    way[3].tread = 0.4;
                    way.push(Leg::leap(home, end, high * 0.8).tread(0.6));
                }
                way
            }
            Approach::Lunge => vec![
                Leg::new(from - dir * 0.30, contact * 0.58, Pace::Soft).tread(0.8 * force),
                Leg::new(to, contact, Pace::Rushing).tread(0.7 * force),
                Leg::new(to + dir * PRESS, contact + 0.10, Pace::Settling),
                Leg::new(to - dir * 0.35, stay + 0.10, Pace::Soft),
            ],
            Approach::Swoop => {
                let up = to.lerp(home, 0.45);
                vec![
                    Leg::new(from - dir * 0.35, contact * 0.40, Pace::Settling).high(0.50 * force),
                    Leg::new(to, contact, Pace::Rushing).tread(0.5 * force),
                    Leg::new(to + dir * 2.0 * PRESS, contact + 0.12, Pace::Settling),
                    Leg::new(up, (contact + 0.12).lerp(end, 0.5), Pace::Soft).high(0.75),
                    Leg::new(home, end, Pace::Soft),
                ]
            }
            Approach::Shade => {
                lead = lead.min(contact - 0.20);
                let (off, back) = (0.16, contact + 0.34);
                veils.push([0.0, off, off + 0.03, contact - 0.10]);
                veils.push([stay, back, back + 0.03, end]);
                vec![
                    Leg::new(from, off, Pace::Even),
                    Leg::new(to, off + 0.02, Pace::Even),
                    Leg::new(to, contact - 0.08, Pace::Even),
                    Leg::new(to + dir * PRESS, contact + 0.10, Pace::Settling),
                    Leg::new(to + dir * PRESS, back, Pace::Even),
                    Leg::new(home, back + 0.02, Pace::Even),
                    Leg::new(home, end, Pace::Even),
                ]
            }
        };
        clips.push((contact - lead, s.blow.clip, s.blow.strike / lead.max(0.01)));
        clips.sort_by(|a, b| a.0.total_cmp(&b.0));
        let end = way.last().map_or(end, |leg| leg.until);
        Self {
            way,
            clips,
            veils,
            ..Self::gesture(s.blow, contact, end, from)
        }
    }

    /// Past the foe in one long turning leap, cutting on the way, down on its other side, and home in a second one.
    /// It takes its own time and may end when the other side is already acting.
    fn pass(moves: &Moves, s: Strike, foe: Vec2) -> Self {
        const FLIGHT: f32 = 0.46;
        const HOLD: f32 = 0.13;
        const HOME: f32 = 0.42;
        let along = s.to - s.from;
        let dir = along.normalize_or_zero();
        // the share of the leap at which the foe is within the blade's reach
        let near = ((foe - s.from).dot(along) / along.length_squared().max(0.01)).clamp(0.4, 0.95);
        let off = (s.contact - FLIGHT * near).max(GATHER);
        let down = off + FLIGHT;
        let end = down + HOLD + HOME;
        let lead = s.blow.strike / 1.6;
        let mut clips = vec![(s.contact - lead, s.blow.clip, 1.6)];
        clips.extend(
            moves
                .hop
                .map(|hop| (down + HOLD, hop.clip, hop.strike / HOME)),
        );
        Self {
            way: vec![
                Leg::new(s.from, off - GATHER, Pace::Even),
                Leg::new(s.from - dir * 0.12, off, Pace::Soft).tread(0.6),
                Leg {
                    ahead: true,
                    ..Leg::leap(s.to, down, 1.05).tread(1.0)
                },
                Leg::new(s.to, down + HOLD, Pace::Even).tread(0.4),
                Leg::leap(s.home, end, 1.0).tread(0.6),
            ],
            clips,
            ..Self::gesture(s.blow, s.contact, end, s.from)
        }
    }

    fn step(&self) -> Option<Step> {
        let mut before = (0.0, self.from, 0.0);
        for leg in &self.way {
            if self.clock < leg.until {
                let k = ((self.clock - before.0) / (leg.until - before.0)).clamp(0.0, 1.0);
                return Some(Step {
                    at: before.1.lerp(leg.to, leg.pace.at(k)),
                    high: before.2.lerp(leg.high, leg.pace.at(k)) + leg.arc * 4.0 * k * (1.0 - k),
                    ahead: leg.ahead,
                });
            }
            before = (leg.until, leg.to, leg.high);
        }
        self.way.last().map(|leg| Step {
            at: leg.to,
            high: leg.high,
            ahead: false,
        })
    }

    /// How much of them has gone up in ink, 0..1.
    fn veil(&self) -> f32 {
        let part = |[off, gone, back, there]: [f32; 4]| {
            let away = ((self.clock - off) / (gone - off)).clamp(0.0, 1.0);
            let again = ((self.clock - back) / (there - back)).clamp(0.0, 1.0);
            away - again
        };
        self.veils
            .iter()
            .map(|veil| part(*veil))
            .fold(0.0, f32::max)
    }

    /// Lets time pass: the clip that begins, and where feet have struck the ground how hard.
    fn advance(&mut self, dt: f32) -> (Option<(&'static str, f32)>, Vec<(Vec2, f32)>) {
        let before = self.clock;
        self.clock += dt;
        let due = self.clips[self.begun..]
            .iter()
            .take_while(|c| c.0 <= self.clock);
        let count = due.count();
        self.begun += count;
        let clip = (count > 0).then(|| {
            let (_, clip, speed) = self.clips[self.begun - 1];
            (clip, speed)
        });
        let trodden = self
            .way
            .iter()
            .filter(|leg| leg.tread > 0.0 && before < leg.until && leg.until <= self.clock);
        (clip, trodden.map(|leg| (leg.to, leg.tread)).collect())
    }

    /// Strikes with the body, not from afar.
    fn is_strike(&self) -> bool {
        !self.way.is_empty()
    }
}

// ---------------------------------------------------------------------------
// Who does what
// ---------------------------------------------------------------------------

/// Where the two stand, and where somebody comes down who leaps past the foe.
#[derive(Clone, Copy, Debug)]
struct Field {
    hero: Vec2,
    foe: Vec2,
    girth: f32,
    flank: Option<Vec2>,
}

/// From the middle of the hero to where a blow meets them.
const HERO_GIRTH: f32 = 0.25;
/// The foe may still be on its way home when the hero's side chooses, so much longer.
const HOMEWARD: f32 = 0.25;

/// Where the hero stands when a common strike lands on the foe, and where the foe stands when its own does.
pub(super) fn strike_from(hero: Vec2, foe: Vec2, person: &Person) -> (Vec2, Vec2) {
    let line = (foe - hero).normalize_or_zero();
    let [his, its] = [&Person::human("hero"), person].map(|who| moves_of(who).strike[0].reach);
    (
        foe - line * (person.girth + his),
        hero + line * (HERO_GIRTH + its),
    )
}

/// The first open spot beyond the foe that the picture shows, a little to the viewer's side if there is a choice.
pub(super) fn flank(
    place: &Place,
    formation: &Formation,
    (hero, foe): (Vec2, Vec2),
    girth: f32,
) -> Option<Vec2> {
    let line = (foe - hero).normalize_or_zero();
    let viewer = place.frame.ground_direction(Vec2::NEG_Y);
    let side = line.perp_dot(viewer).signum();
    let turns = [35.0, 55.0, 20.0, 75.0, -35.0, -55.0, -75.0, 95.0, -95.0];
    turns.into_iter().find_map(|turn: f32| {
        let at = foe + Vec2::from_angle(turn.to_radians() * side).rotate(line) * (girth + 1.05);
        let seen = (picture_of(place, at) - picture_of(place, hero)) * PX;
        let model = companion_model(Companion::SwordSister);
        (place.ground.fits(at, 0.3) && formation.shows(model, seen)).then_some(at)
    })
}

/// What a fighter does in the phase that just began.
fn plan(state: &BattleState, fighter: &Fighter, swings: u32, field: &Field) -> Option<Act> {
    let moves = fighter.moves;
    let end = state.phase_duration;
    let gesture = |blow: Blow, contact: f32| Some(Act::gesture(blow, contact, end, fighter.at));
    let strike = |blow: Blow, contact: f32, target: Vec2, room: f32, heavy: bool| Strike {
        blow,
        contact,
        end,
        from: fighter.at,
        to: target - (target - fighter.home).normalize_or_zero() * room,
        home: fighter.home,
        heavy,
    };
    match (state.phase, fighter.role) {
        (Phase::PlayerActing, Role::Hero) => {
            let action = state.player_action?;
            let contact = feel::contact_delay(state, action);
            let hit = state.tactics.last_hit;
            let on_foe = |blow: Blow, heavy| {
                let room = field.girth + blow.reach;
                let strike = strike(blow, contact, field.foe, room, heavy);
                Some(Act::strike(moves, strike))
            };
            match action {
                PlayerAction::Attack if hit.counter || hit.exposed || hit.broke => {
                    on_foe(moves.heavy, true)
                }
                PlayerAction::Attack => on_foe(moves.strike[swings as usize % 3], false),
                PlayerAction::Combo => on_foe(moves.heavy, true),
                PlayerAction::Spell => gesture(moves.cast, contact.max(0.35)),
                PlayerAction::Guard => gesture(beat(moves.guard, 0.1), 0.1),
                PlayerAction::Item => gesture(beat("drink", 0.42), 0.35),
                PlayerAction::Flee => None,
            }
        }
        (Phase::PlayerActing, Role::Ally(Companion::SwordSister))
            if state.tactics.last_hit.damage > 0 =>
        {
            let action = state.player_action?;
            if !matches!(
                action,
                PlayerAction::Attack | PlayerAction::Spell | PlayerAction::Combo
            ) {
                return None;
            }
            let contact = feel::contact_delay(state, action) + feel::FOLLOWUP_GAP_SECS;
            let blow = moves.strike[swings as usize % 3];
            let room = field.girth + blow.reach;
            Some(match field.flank {
                Some(flank) => {
                    let past = Strike {
                        to: flank,
                        ..strike(blow, contact, field.foe, room, false)
                    };
                    Act::pass(moves, past, field.foe)
                }
                None => {
                    let line = (field.foe - fighter.home).normalize_or_zero();
                    let beside = field.foe - line.perp() * 0.7;
                    let act = Strike {
                        end: contact + 0.50,
                        ..strike(blow, contact, beside, room, false)
                    };
                    Act::strike(moves, act)
                }
            })
        }
        (Phase::Menu, Role::Ally(who)) if state.helped.contains(&who) => {
            Some(Act::gesture(moves.cast, 0.30, 0.6, fighter.at))
        }
        // it takes the sword up and turns it back
        (Phase::PlayerActing, Role::Foe) if state.tactics.last_hit.parried => gesture(
            moves.strike[0],
            feel::contact_delay(state, state.player_action?),
        ),
        (Phase::EnemyActing, Role::Foe) if state.enemy_attacked => {
            let contact = end * feel::ENEMY_CONTACT_FRACTION;
            let on_hero = |blow: Blow, heavy| {
                let room = blow.reach + HERO_GIRTH;
                let strike = Strike {
                    end: end + HOMEWARD,
                    ..strike(blow, contact, field.hero, room, heavy)
                };
                Some(Act::strike(moves, strike))
            };
            match state.executing_intent {
                EnemyIntent::Strike | EnemyIntent::Brace => {
                    on_hero(moves.strike[state.enemy_turns as usize % 3], false)
                }
                EnemyIntent::Heavy | EnemyIntent::Crush => on_hero(moves.heavy, true),
                EnemyIntent::Special | EnemyIntent::Drain => gesture(moves.cast, contact),
                EnemyIntent::Charge
                | EnemyIntent::Gather
                | EnemyIntent::Spread
                | EnemyIntent::Parry
                | EnemyIntent::Soar => None,
            }
        }
        (Phase::EnemyActing, Role::Foe) if state.executing_intent == EnemyIntent::Parry => {
            gesture(beat(moves.guard, 0.2), 0.2)
        }
        (Phase::EnemyActing, Role::Foe)
            if state.enemy.hp > 0 && !state.statuses.frozen && !state.tactics.broken =>
        {
            gesture(beat(moves.charge, 0.2), 0.2)
        }
        _ => None,
    }
}

/// What a fighter does while nothing happens.
fn waiting(state: &BattleState, stats: &PlayerStats, fighter: &Fighter) -> &'static str {
    let moves = fighter.moves;
    match fighter.role {
        Role::Foe if state.tactics.broken || state.statuses.stunned => moves.reeling,
        // it beats its wings on the spot
        Role::Foe if soars(state) => moves.run.0,
        Role::Foe => match state.intent {
            EnemyIntent::Charge | EnemyIntent::Heavy | EnemyIntent::Crush => moves.poised,
            EnemyIntent::Brace | EnemyIntent::Parry => moves.guard,
            _ if state.boss_phase2 => moves.true_form.unwrap_or(moves.ready),
            _ => moves.ready,
        },
        Role::Hero if stats.hp * 10 <= stats.max_hp * 3 && state.phase == Phase::Menu => "tired",
        _ => moves.ready,
    }
}

/// Whether the foe hangs where a sword hardly reaches it. It comes down when its own turn begins, or when it can no
/// longer hold itself up.
fn soars(state: &BattleState) -> bool {
    state.intent == EnemyIntent::Soar
        && matches!(state.phase, Phase::Menu | Phase::PlayerActing)
        && !(state.tactics.broken || state.statuses.stunned || state.statuses.frozen)
}

/// A cheer, then they stand at ease.
fn cheer(role: Role, motion: &mut Motion) {
    (motion.idle, motion.pace) = ("idle", 1.0);
    motion.once(
        if role == Role::Hero {
            "victory"
        } else {
            "cheer"
        },
        1.0,
    );
}

/// Acts the battle out: walking up, striking on the beat of the rules, reacting, falling.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn perform(
    mut commands: Commands,
    mut sound: ResMut<Sound>,
    time: Res<Time>,
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    arena: Option<Res<Arena>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    entrances: Query<(), Added<Entrance>>,
    mut last_phase: Local<Option<Phase>>,
    mut swings: Local<u32>,
    mut fighters: Query<(
        &mut Fighter,
        &Person,
        &mut Motion,
        &mut PersonLook,
        &mut Transform,
    )>,
) {
    let (Some(arena), Some(place)) = (arena, scenery.and_then(|s| places.get(&s.place))) else {
        *last_phase = None;
        return;
    };
    let dt = feel.dt();
    let stand = |role: Role| {
        let (f, person, ..) = fighters.iter().find(|(f, ..)| f.role == role)?;
        Some((f.home, f.at, person.girth))
    };
    let (Some((hero, hero_at, _)), Some((foe, foe_at, girth))) =
        (stand(Role::Hero), stand(Role::Foe))
    else {
        *last_phase = None;
        return;
    };
    let field = Field {
        hero,
        foe,
        girth,
        flank: arena.flank,
    };
    let entered = *last_phase != Some(state.phase);
    *last_phase = Some(state.phase);
    if entered && state.phase == Phase::PlayerActing {
        *swings = swings.wrapping_add(1);
    }
    let hits = feel.fired_impacts();
    let line = (foe - hero).normalize_or_zero();
    let over = matches!(state.phase, Phase::Won | Phase::Lost);
    let fleeing = state.phase == Phase::Fled
        || state.phase == Phase::PlayerActing && state.player_action == Some(PlayerAction::Flee);
    for (mut fighter, person, mut motion, mut look, mut transform) in &mut fighters {
        let fighter = &mut *fighter;
        let is_foe = fighter.role == Role::Foe;
        let target = match fighter.role {
            Role::Hero => Some(Target::Hero),
            Role::Foe => Some(Target::Enemy),
            Role::Ally(_) => None,
        };
        let (forward, other) = if is_foe {
            (-line, hero_at)
        } else {
            (line, foe_at)
        };
        if entered {
            // who is still on the way home from the last phase finishes that first
            if let Some(act) = plan(&state, fighter, *swings, &field) {
                if state.phase == Phase::EnemyActing && is_foe && state.enemy_attacked {
                    let kind = assault_of(state.executing_intent, person.model, act.blow.clip);
                    cues::assault(kind, act.contact - dt, &mut sound);
                    if let Some(kind) = kind {
                        commands.spawn(blows::assault(kind, act.contact));
                    }
                }
                fighter.act = Some(act);
            }
            match (state.phase, fighter.role) {
                (Phase::Won, Role::Foe) | (Phase::Lost, Role::Hero) => {
                    fighter.act = None;
                    if let Some(dust) = fighter.fall(fighter.moves.topple, &mut motion) {
                        commands.spawn(dust);
                    }
                }
                (Phase::Won, _) if fighter.act.is_none() => cheer(fighter.role, &mut motion),
                _ => {}
            }
        }
        if is_foe && !entrances.is_empty() {
            motion.once(fighter.moves.cast.clip, 1.0);
        }
        let guarded = fighter.role == Role::Hero && state.guarded;
        for hit in hits
            .iter()
            .filter(|h| !over && Some(h.target) == target && h.damage > 0)
        {
            if let Some(dust) = fighter.suffer(hit, guarded, &mut motion) {
                commands.spawn(dust);
            }
        }

        fighter.keeps = if is_foe && soars(&state) {
            arena.headroom
        } else {
            0.0
        };
        fighter.high += (fighter.keeps - fighter.high) * (1.0 - (-6.0 * dt).exp());

        // where the act has taken them
        let before = fighter.at;
        let (mut high, mut veil) = (0.0, 0.0);
        let mut facing = stance(&place.frame, forward, is_foe);
        let (run, stride) = fighter.moves.run;
        let mut goal = fighter.home;
        let mut quickest = stride * 1.7;
        if fleeing && !is_foe {
            goal = fighter.at - line * 3.0 * dt / 0.35;
            (facing, quickest) = (-line, 7.5);
        }
        let mut walks = true;
        if let Some(act) = &mut fighter.act {
            let (clip, trodden) = act.advance(dt);
            if let Some((clip, speed)) = clip {
                motion.once(clip, speed);
            }
            for (at, force) in trodden {
                let feet = staged(&arena.sheet(place), place.stand(at));
                commands.spawn(blows::scuff(feet, force));
            }
            // whoever strikes turns to the other
            facing = (other - fighter.at).normalize_or(forward);
            if let Some(step) = act.step() {
                walks = false;
                (fighter.at, high, veil) = (step.at, step.high, act.veil());
                if step.ahead {
                    facing = (fighter.at - before).normalize_or(forward);
                }
            }
            if act.clock >= act.end {
                fighter.act = None;
                if state.phase == Phase::Won && !is_foe {
                    cheer(fighter.role, &mut motion);
                }
            }
        }
        let mut speed = 0.0;
        if walks {
            let way = goal - fighter.at;
            // nobody runs backwards as fast as ahead
            if way.dot(facing) < 0.0 && !fleeing {
                quickest = stride.min(4.0);
            }
            let pace = (way.length() / 0.12).min(quickest.clamp(3.2, 7.5));
            fighter.at += way.normalize_or_zero() * (pace * dt).min(way.length());
            if dt > 0.0 {
                speed = (fighter.at - before).length() / dt;
            }
            // they back off from a blow, but over more than that they look where they run
            if way.length() > 2.4 && fighter.act.is_none() {
                facing = way.normalize();
            }
        }
        let backwards = (fighter.at - before).dot(facing) < 0.0;
        if !over {
            (motion.idle, motion.pace) = if speed > 0.6 {
                let pace = (speed / stride).clamp(0.5, 1.9);
                (run, if backwards { -pace } else { pace })
            } else {
                (waiting(&state, &stats, fighter), 1.0)
            };
            let guards = motion.idle == fighter.moves.guard;
            motion.held = fighter.moves.braced.filter(|_| guards);
        }
        fighter.facing = turn(fighter.facing, facing.to_angle(), 14.0, dt);

        // how the blow shows
        let pose = target.map_or(feel::Pose::REST, |t| feel.pose(t));
        let nudge = line * (pose.recoil / PX) * if is_foe { 1.0 } else { -1.0 };
        let shiver =
            place.frame.right * (pose.tremor.x / PX) + place.frame.up * (pose.tremor.y / PX);
        transform.translation =
            place.stand(fighter.at + nudge) + shiver + Vec3::Y * (high + fighter.high);
        transform.rotation = people::turned(fighter.facing);
        // both hold still on the frame of the blow
        let frozen = is_foe && state.statuses.frozen;
        let striking = fighter.act.as_ref().is_some_and(Act::is_strike);
        motion.frozen =
            feel.is_hit_stopped() && (pose.hurt > 0.0 || striking) || frozen && !fighter.fallen;
        // glazes: how bright each colour makes what it covers
        let (glaze, amount) = if frozen {
            (LinearRgba::rgb(0.75, 1.5, 2.2), 0.65)
        } else if is_foe && state.statuses.burn.turns > 0 {
            (
                LinearRgba::rgb(2.2, 0.55, 0.10),
                0.22 + 0.10 * (time.elapsed_secs() * 9.0).sin(),
            )
        } else if is_foe && state.statuses.poison.turns > 0 {
            (LinearRgba::rgb(0.50, 1.50, 0.25), 0.34)
        } else {
            (LinearRgba::rgb(1.75, 1.4, 1.0), 0.0)
        };
        // and a blow lights it up
        look.flash = glaze * (1.0 + 0.5 * pose.flash);
        look.flash_amount = (pose.flash * 0.5).max(amount);
        if fighter.down == 0.0 {
            look.dissolve = veil;
        }
        if fighter.fallen {
            // nobody has to be able to find a body behind the scenery
            look.hidden = 0.0;
        }
        if state.phase == Phase::Won && is_foe && fighter.down == 0.0 {
            fighter.down = f32::MIN_POSITIVE;
        }
    }
}

/// The robe of the last one opens in its true form, and a blow stirs the water it is made of.
pub(super) fn ruffle(
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    mirror: Option<ResMut<Mirror>>,
) {
    let Some(mut mirror) = mirror else { return };
    mirror.open = state.boss_phase2;
    let hits = feel.fired_impacts();
    if hits.iter().any(|h| h.target == Target::Enemy) {
        mirror.stir();
    }
}

/// A beaten foe falls first, then the wind takes the body. That takes longer than the fight itself.
pub(super) fn fall(
    mut commands: Commands,
    time: Res<Time>,
    mut fighters: Query<(&mut Fighter, &mut PersonLook)>,
) {
    for (mut fighter, mut look) in &mut fighters {
        if fighter.down > 0.0 {
            look.flash = LinearRgba::rgb(0.75, 0.95, 1.15);
            let before = fighter.down;
            fighter.down += time.delta_secs();
            if (before..fighter.down).contains(&PARTING) {
                commands.spawn(blows::parting());
            }
            look.dissolve = ((fighter.down - PARTING) / 0.5).clamp(0.0, 1.0);
        }
    }
}

/// Paints what every swung blade leaves in the air, read from the hand that holds it.
pub(super) fn follow_blades(
    arena: Option<Res<Arena>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    feel: Res<BattleFeel>,
    mut canvas: ResMut<Canvas>,
    mut fighters: Query<(&Fighter, &Person, &Bones, &mut Trail)>,
    hands: Query<&GlobalTransform>,
) {
    use vfx::skills::{BLOOD, GOLD, MOON, STEEL, WOOD};
    let (Some(arena), Some(place)) = (arena, scenery.and_then(|s| places.get(&s.place))) else {
        return;
    };
    let sheet = arena.sheet(place);
    for (fighter, person, bones, mut trail) in &mut fighters {
        let Some(tip) = blade_of(person.model) else {
            continue;
        };
        let Some(hand) = bones.get("hand_r").and_then(|e| hands.get(e).ok()) else {
            continue;
        };
        let act = fighter.act.as_ref();
        let swinging = act.is_some_and(|a| {
            a.is_strike() && (-CUT..FOLLOW_THROUGH).contains(&(a.clock - a.contact))
        });
        let point = |along: f32| {
            let p = hand.transform_point(people::GRIP + Vec3::Z * along);
            staged(&sheet, p)
        };
        trail.advance(
            feel.dt(),
            swinging.then(|| Edge {
                hilt: point(0.12),
                tip: point(tip),
            }),
        );
        let heavy = act.is_some_and(|a| a.blow == fighter.moves.heavy);
        let paint = match (fighter.role, person.model) {
            (Role::Foe, _) => BLOOD,
            (_, "yueheng") => MOON,
            (_, "nanyao") => WOOD,
            _ if heavy => GOLD,
            _ => STEEL,
        };
        canvas.level(1.0);
        trail.paint(
            &mut canvas,
            if heavy { 0.86 } else { 0.66 },
            paint.shine(0.3),
        );
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::game::battle::{
        ENEMIES, EncounterKind, EnemyDef, boss_def, creature, start_player_acting,
        tests::status_test_state,
    };
    use crate::game::journey::BossKind;

    const FAR: Vec2 = Vec2::new(3.6, 0.0);
    const BEHIND: Vec2 = Vec2::new(-0.9, -0.3);
    const TICK: f32 = 1.0 / 120.0;

    fn fighter(role: Role, person: &Person, home: Vec2) -> Fighter {
        Fighter::new(role, moves_of(person), home, home, 0.0)
    }

    fn field(girth: f32) -> Field {
        Field {
            hero: Vec2::ZERO,
            foe: FAR,
            girth,
            flank: Some(FAR + Vec2::new(0.9, -0.9)),
        }
    }

    /// Everyone there is to fight.
    pub fn foes() -> impl Iterator<Item = &'static EnemyDef> {
        let bosses = [
            BossKind::MountainFiend,
            BossKind::MoonWraith,
            BossKind::RiverDemon,
            BossKind::MiasmaRoot,
            BossKind::MirrorMinister,
            BossKind::ThunderQilin,
            BossKind::DreamEclipse,
        ];
        ENEMIES.iter().chain(bosses.map(boss_def))
    }

    #[test]
    fn who_soars_comes_down_for_its_own_turn_and_when_its_stance_breaks() {
        let mut state = status_test_state(EncounterKind::Random);
        (state.phase, state.intent) = (Phase::Menu, EnemyIntent::Soar);
        assert!(soars(&state));
        state.phase = Phase::EnemyActing;
        assert!(!soars(&state));
        state.phase = Phase::PlayerActing;
        assert!(soars(&state));
        state.tactics.broken = true;
        assert!(!soars(&state));
    }

    /// A blow of the hero, and the companion's after it.
    fn blow_of_both(action: PlayerAction) -> (Act, Act) {
        let mut state = status_test_state(EncounterKind::Random);
        state.tactics.last_hit.damage = 9;
        start_player_acting(&mut state, action, Some(4));
        let one = |role, model, home| {
            let fighter = fighter(role, &Person::human(model), home);
            plan(&state, &fighter, 0, &field(0.5)).unwrap()
        };
        let sister = Role::Ally(Companion::SwordSister);
        (
            one(Role::Hero, "hero", Vec2::ZERO),
            one(sister, "yueheng", BEHIND),
        )
    }

    fn at(act: &Act, clock: f32) -> Step {
        Act {
            clock,
            ..act.clone()
        }
        .step()
        .unwrap()
    }

    /// Everybody's blow with the body, with who strikes it, where they stand and whom they strike.
    fn strikes() -> Vec<(String, Act, &'static Moves, Vec2, Vec2)> {
        let mut state = status_test_state(EncounterKind::Random);
        let hero = fighter(Role::Hero, &Person::human("hero"), Vec2::ZERO);
        let mut all = Vec::new();
        for action in [PlayerAction::Attack, PlayerAction::Combo] {
            start_player_acting(&mut state, action, None);
            for swing in 0..3 {
                let act = plan(&state, &hero, swing, &field(0.5)).unwrap();
                let name = format!("hero {}", act.blow.clip);
                all.push((name, act, hero.moves, Vec2::ZERO, FAR));
            }
        }
        state.phase = Phase::EnemyActing;
        state.enemy_attacked = true;
        for def in foes() {
            let foe = fighter(Role::Foe, &creature(def), FAR);
            for (intent, turn, secs) in [
                (EnemyIntent::Strike, 0, 0.92),
                (EnemyIntent::Strike, 1, 0.92),
                (EnemyIntent::Heavy, 0, 1.10),
            ] {
                (state.executing_intent, state.enemy_turns) = (intent, turn);
                state.phase_duration = secs;
                let act = plan(&state, &foe, 0, &field(def.girth)).unwrap();
                all.push((
                    format!("{} {intent:?}", def.model),
                    act,
                    foe.moves,
                    FAR,
                    Vec2::ZERO,
                ));
            }
        }
        all
    }

    #[test]
    fn a_blow_lands_on_the_ground_before_the_target_and_leads_back_home() {
        for (who, act, moves, home, target) in strikes() {
            let there = at(&act, act.contact);
            let gap = there.at.distance(target) - act.blow.reach;
            assert!(there.high < 0.05, "{who} strikes {} m up", there.high);
            assert!((0.1..0.6).contains(&gap), "{who} strikes from {gap} m");
            let end = at(&act, act.end);
            let walks = match moves.approach {
                Approach::Leap(_) => moves.hop.is_none(),
                Approach::Lunge => true,
                _ => false,
            };
            assert!(end.high < 0.01, "{who} hangs in the air");
            assert!(walks || end.at.distance(home) < 0.01, "{who} stays away");
        }
    }

    /// Whoever has feet and goes faster than they carry them is in the air, or is thrown forward by the blow.
    #[test]
    fn nobody_glides() {
        for (who, act, moves, ..) in strikes() {
            for tick in 1..(act.end / TICK) as usize {
                let clock = tick as f32 * TICK;
                let (before, now) = (at(&act, clock - TICK), at(&act, clock));
                let speed = now.at.distance(before.at) / TICK;
                let carried = match moves.approach {
                    Approach::Leap(_) => now.high.max(before.high) > 0.005 || speed < 2.0,
                    // the strike throws the whole body forward
                    Approach::Lunge => clock <= act.contact + TICK || speed < 4.0,
                    Approach::Swoop => speed < 20.0,
                    Approach::Shade => {
                        let mut then = act.clone();
                        then.clock = clock;
                        speed < 2.5 || then.veil() > 0.98
                    }
                };
                assert!(carried, "{who} glides at {speed:.1} m/s, second {clock:.2}");
            }
        }
    }

    #[test]
    fn whoever_goes_up_in_ink_is_whole_when_the_blow_lands_and_at_the_end() {
        for (who, act, ..) in strikes() {
            for clock in [0.0, act.contact - 0.01, act.contact + 0.15, act.end] {
                let mut then = act.clone();
                then.clock = clock;
                assert!(then.veil() < 0.01, "{who} at {clock}");
            }
        }
    }

    #[test]
    fn the_sword_sister_strikes_from_the_other_side_once_the_hero_is_leaving() {
        for action in [PlayerAction::Attack, PlayerAction::Combo] {
            let (hero, sister) = blow_of_both(action);
            assert!(sister.contact - hero.contact > 0.2);
            let (his, hers) = (at(&hero, sister.contact), at(&sister, sister.contact));
            let away = hers.at.distance(FAR);
            assert!(away < 0.5 + sister.blow.reach, "cuts the air at {away} m");
            assert!(his.at.distance(hers.at) > 0.8, "nobody knows who hit");
            // she comes down beyond the foe and is home in the end
            let furthest = (0..200).map(|i| at(&sister, i as f32 * 0.01).at.x);
            assert!(furthest.fold(0.0, f32::max) > FAR.x);
            assert!(at(&sister, sister.end).at.distance(BEHIND) < 0.01);
            // the foe has not reached the hero by then
            assert!(sister.end - hero.end < 0.92 * feel::ENEMY_CONTACT_FRACTION);
        }
    }

    #[test]
    fn every_enemy_acts_on_every_intent() {
        let mut state = status_test_state(EncounterKind::Random);
        state.phase = Phase::EnemyActing;
        state.phase_duration = 0.72;
        state.enemy_attacked = true;
        for def in foes() {
            let foe = fighter(Role::Foe, &creature(def), FAR);
            for intent in [
                EnemyIntent::Strike,
                EnemyIntent::Heavy,
                EnemyIntent::Special,
                EnemyIntent::Drain,
            ] {
                state.executing_intent = intent;
                let act = plan(&state, &foe, 0, &field(def.girth)).unwrap();
                assert!(act.contact < act.end, "{} {intent:?}", def.name);
            }
        }
    }

    /// Clips in a file of `assets/people`, with their seconds.
    fn clips(name: &str) -> HashMap<String, f64> {
        let path = format!("{}/assets/people/{name}.glb", env!("CARGO_MANIFEST_DIR"));
        let file = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let length = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        let glb: serde_json::Value = serde_json::from_slice(&file[20..20 + length]).unwrap();
        let seconds = |clip: &serde_json::Value| {
            let ends = clip["samplers"].as_array().unwrap().iter().map(|s| {
                let times = s["input"].as_u64().unwrap() as usize;
                glb["accessors"][times]["max"][0].as_f64().unwrap()
            });
            ends.fold(0.0, f64::max)
        };
        let clips = glb["animations"].as_array().unwrap().iter();
        clips
            .map(|c| (c["name"].as_str().unwrap().to_string(), seconds(c)))
            .collect()
    }

    #[test]
    fn everyone_has_the_clips_they_fight_with() {
        let party = ["hero", "yueheng", "nanyao", "linger"].map(Person::human);
        for person in party.into_iter().chain(foes().map(creature)) {
            let (moves, clips) = (moves_of(&person), clips(person.moves));
            let has = |clip: &str| {
                *clips
                    .get(clip)
                    .unwrap_or_else(|| panic!("{person:?}: {clip}"))
            };
            for clip in [
                moves.ready,
                moves.true_form.unwrap_or(moves.ready),
                moves.charge,
                moves.poised,
                moves.guard,
                moves.hurt,
                moves.struck,
                moves.reeling,
                moves.run.0,
            ] {
                has(clip);
            }
            let blows = [moves.heavy, moves.cast, moves.thrown, moves.topple];
            let leaps = moves.push.into_iter().chain(moves.hop);
            for blow in moves.strike.into_iter().chain(blows).chain(leaps) {
                assert!(
                    f64::from(blow.strike) < has(blow.clip),
                    "{person:?} {blow:?}"
                );
            }
        }
    }

    #[test]
    fn the_blow_that_kills_throws_the_foe_down_once() {
        let blow = |target| FiredImpact {
            target,
            weight: Weight::Heavy,
            damage: 9,
            kill: true,
        };
        let mut motion = Motion::new("ready");
        let mut foe = fighter(Role::Foe, &Person::human("stone_guardian"), FAR);
        let hit = blow(Target::Enemy);
        assert!(foe.suffer(&hit, false, &mut motion).is_some());
        assert!(foe.fallen);
        assert!(
            foe.suffer(&hit, false, &mut motion).is_none(),
            "falls twice"
        );

        let mut hero = fighter(Role::Hero, &Person::human("hero"), Vec2::ZERO);
        hero.suffer(&blow(Target::Hero), false, &mut motion);
        assert!(!hero.fallen, "a charm may still call the hero back");
    }

    #[test]
    fn a_foe_killed_by_poison_does_not_gather_strength() {
        let mut state = status_test_state(EncounterKind::Random);
        let foe = fighter(Role::Foe, &Person::human("stone_guardian"), FAR);
        state.phase = Phase::EnemyActing;
        assert!(plan(&state, &foe, 0, &field(0.5)).is_some());
        state.enemy.hp = 0;
        assert!(plan(&state, &foe, 0, &field(0.5)).is_none());
    }

    #[test]
    fn a_companion_moves_when_she_has_helped() {
        let mut state = status_test_state(EncounterKind::Random);
        state.phase = Phase::Menu;
        let linger = fighter(
            Role::Ally(Companion::Linger),
            &Person::human("linger"),
            BEHIND,
        );
        assert!(plan(&state, &linger, 0, &field(0.5)).is_none());
        state.helped.push(Companion::Linger);
        assert!(plan(&state, &linger, 0, &field(0.5)).is_some());
    }
}
