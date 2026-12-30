//! What the hero's commands do, and what they would do.
//!
//! A command and its forecast run through the same rules. The command rolls the dice; the forecast lets them
//! fall badly once and well once on a copy of the fight, so that it never promises what a blow does not keep.

use super::{
    BattleState, EncounterKind, EnemyInstance, EnemyIntent, EnemyTurnResult, FightRank,
    MOMENTUM_MAX, News, PlayerAction, apply_skill_status, begin_enemy_turn, feel::Target,
    mirror_backlash, run_camp_damage_bonus, run_camp_guard_mp_bonus, skill_cost,
    sword_sister_followup, tactics::StrikeKind, thrown_back,
};
use crate::game::{
    core::{PlayerStats, Rng},
    journey::BossKind,
    roguelike::{
        RunState,
        skill::{self, Element, SkillId, SkillKind, SkillStatus},
    },
};

/// Where chance comes from.
pub(super) trait Dice {
    /// A whole number, both ends included.
    fn range(&mut self, lo: i32, hi: i32) -> i32;
    fn chance(&mut self, p: f32) -> bool;
}

impl Dice for Rng {
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        Rng::range(self, lo, hi)
    }

    fn chance(&mut self, p: f32) -> bool {
        Rng::chance(self, p)
    }
}

/// Dice that always fall on the same side, and remember the chance that they decided.
#[derive(Default)]
struct Loaded {
    high: bool,
    odds: Option<f32>,
}

impl Loaded {
    fn new(high: bool) -> Self {
        Self { high, odds: None }
    }
}

impl Dice for Loaded {
    fn range(&mut self, lo: i32, hi: i32) -> i32 {
        if self.high { hi } else { lo }
    }

    fn chance(&mut self, p: f32) -> bool {
        self.odds = Some(p);
        p >= 1.0 || self.high && p > 0.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Attack,
    Guard,
    Art(SkillId),
    GreatArt,
    Elixir,
    Flee,
}

impl Command {
    pub fn action(self) -> PlayerAction {
        match self {
            Self::Attack => PlayerAction::Attack,
            Self::Guard => PlayerAction::Guard,
            Self::Art(_) => PlayerAction::Spell,
            Self::GreatArt => PlayerAction::Combo,
            Self::Elixir => PlayerAction::Item,
            Self::Flee => PlayerAction::Flee,
        }
    }
}

/// Why he cannot do that now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    Spirit,
    Momentum,
    NoElixir,
    /// Nothing for an elixir to heal.
    Whole,
    NoWayOut,
}

pub(super) fn refusal(
    command: Command,
    state: &BattleState,
    stats: &PlayerStats,
    run: &RunState,
) -> Option<Refusal> {
    let (refused, why) = match command {
        Command::Attack | Command::Guard => return None,
        Command::Art(id) => (stats.mp < skill_cost(id, run), Refusal::Spirit),
        Command::GreatArt => (state.momentum < run.hex_burst_cost(), Refusal::Momentum),
        Command::Elixir if stats.potions == 0 => (true, Refusal::NoElixir),
        Command::Elixir => (stats.hp >= stats.max_hp, Refusal::Whole),
        Command::Flee => (
            matches!(state.encounter_kind, EncounterKind::Boss(_)),
            Refusal::NoWayOut,
        ),
    };
    refused.then_some(why)
}

/// What came of a command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Deed {
    /// What his own blow took from the foe.
    pub blow: i32,
    /// What the sword sister took on top.
    pub follow: Option<i32>,
    pub weak: bool,
    pub healed: i32,
    pub restored: i32,
    /// Blood that the blow cost him.
    pub recoil: i32,
    pub away: bool,
}

/// Carries a command out. Whoever calls this has asked for a [`refusal`] before.
pub(super) fn act(
    command: Command,
    state: &mut BattleState,
    stats: &mut PlayerStats,
    run: &RunState,
    dice: &mut impl Dice,
) -> Deed {
    state.news.clear();
    match command {
        Command::Attack => attack(state, stats, run, dice),
        Command::Guard => guard(state, stats, run),
        Command::Art(id) => cast(id, state, stats, run, dice),
        Command::GreatArt => great_art(state, stats, run, dice),
        Command::Elixir => drink(state, stats, run),
        Command::Flee => flee(state, run, dice),
    }
}

/// Weighs a blow against stance, openings and weaknesses, and lets it land. An element that the foe cannot
/// bear blows a layer of its haze away.
pub(super) fn strike(
    state: &mut BattleState,
    raw: i32,
    kind: StrikeKind,
    element: Option<Element>,
) -> i32 {
    let weak = element.is_some_and(|e| state.enemy.weak.contains(&e));
    let damage = state.tactics.hit(raw, kind, state.intent, weak).damage;
    state.enemy.hp -= damage;
    if weak {
        state.miasma = state.miasma.saturating_sub(1);
    }
    damage
}

fn hunter(run: &RunState) -> f32 {
    run.hunter_multiplier(run.current_fight.unwrap_or(FightRank::Normal))
}

fn build_momentum(state: &mut BattleState) {
    state.momentum = (state.momentum + 1).min(MOMENTUM_MAX);
}

fn attack(
    state: &mut BattleState,
    stats: &mut PlayerStats,
    run: &RunState,
    dice: &mut impl Dice,
) -> Deed {
    let edge = run.hex_atk_delta(stats.hp, stats.max_hp);
    let base = (stats.atk + edge - state.enemy.def + dice.range(-2, 3)).max(1);
    let camp = run_camp_damage_bonus(state.run_camp_tactic, PlayerAction::Attack);
    let first = if std::mem::replace(&mut state.hex_first_hit_used, true) {
        1.0
    } else {
        run.hex_first_strike_mul()
    };
    let raw = ((base + camp + run.attack_bonus()) as f32 * hunter(run) * first).round() as i32;
    let blow = strike(state, raw, StrikeKind::Sword, None);
    let (recoil, follow) = if state.tactics.last_hit.parried {
        // the sword sister sees what comes of it
        (thrown_back(state, stats), None)
    } else {
        let recoil = mirror_backlash(state, stats, blow);
        let follow = sword_sister_followup(run, stats, &mut state.enemy, dice);
        (recoil, follow)
    };
    build_momentum(state);
    Deed {
        blow,
        follow,
        recoil,
        ..Default::default()
    }
}

fn guard(state: &mut BattleState, stats: &mut PlayerStats, run: &RunState) -> Deed {
    state.guarding = true;
    state.guard_block = run.hex_guard_block();
    state.tactics.wait();
    let breath = run.guard_mp_restore()
        + run_camp_guard_mp_bonus(state.run_camp_tactic)
        + run.hex_guard_mp_delta();
    if run.hex_guard_momentum() {
        build_momentum(state);
    }
    Deed {
        restored: stats.restore(breath),
        ..Default::default()
    }
}

fn great_art(
    state: &mut BattleState,
    stats: &mut PlayerStats,
    run: &RunState,
    dice: &mut impl Dice,
) -> Deed {
    state.news.push(News::Called("剑气如虹", Target::Hero));
    let base = (stats.atk * 2 - state.enemy.def + dice.range(2, 9)).max(3);
    let camp = run_camp_damage_bonus(state.run_camp_tactic, PlayerAction::Combo);
    let raw = ((base + run.attack_bonus() + run.spell_bonus() + camp) as f32
        * hunter(run)
        * run.resolve_burst_mul())
    .round() as i32;
    let blow = strike(state, raw, StrikeKind::Burst, None);
    state.momentum = 0;
    let before = stats.hp;
    let price = run.hex_burst_self_hurt();
    if price > 0 {
        stats.hp = (stats.hp - price).max(1);
    }
    mirror_backlash(state, stats, blow);
    Deed {
        blow,
        recoil: before - stats.hp,
        follow: sword_sister_followup(run, stats, &mut state.enemy, dice),
        ..Default::default()
    }
}

fn drink(state: &mut BattleState, stats: &mut PlayerStats, run: &RunState) -> Deed {
    stats.potions = stats.potions.saturating_sub(1);
    state.tactics.wait();
    let strength = PlayerStats::POTION_HEAL + run.potion_bonus() + run.hex_potion_delta();
    Deed {
        healed: stats.heal(strength.max(5)),
        ..Default::default()
    }
}

fn flee(state: &mut BattleState, run: &RunState, dice: &mut impl Dice) -> Deed {
    let away = if run.flee_always() {
        state.tell("云袖一拂，人已在十丈之外。");
        true
    } else if dice.chance(0.5) {
        state.tell("你虚晃一剑，抽身走了。");
        true
    } else {
        state.tactics.wait();
        state.tell("没能甩开它。");
        false
    };
    Deed {
        away,
        ..Default::default()
    }
}

/// 「玄冰·霜枪」 is the frost lance among the arts of ice, which its icon says already.
pub(super) fn short_name(id: SkillId) -> &'static str {
    let name = skill::skill(id).name;
    name.rsplit('·').next().unwrap_or(name)
}

fn cast(
    id: SkillId,
    state: &mut BattleState,
    stats: &mut PlayerStats,
    run: &RunState,
    dice: &mut impl Dice,
) -> Deed {
    let def = skill::skill(id);
    state.news.push(News::Called(short_name(id), Target::Hero));
    stats.mp -= skill_cost(id, run);
    let force = def.force(stats) + run.hex_spell_bonus();
    let base = (force + dice.range(-2, 3)).max(1);
    let armour = state.enemy.def;
    let kind = match def.kind {
        SkillKind::Bind | SkillKind::Flurry | SkillKind::Stun => StrikeKind::Breaker,
        _ => StrikeKind::Spell,
    };
    let mut deed = Deed::default();
    let raw = match def.kind {
        SkillKind::Slash | SkillKind::Burst | SkillKind::Drain => (base - armour / 2).max(2),
        SkillKind::Corrode | SkillKind::Bind | SkillKind::Stun => (base - armour / 3).max(2),
        SkillKind::Flurry => (0..dice.range(2, 3))
            .map(|_| (base - armour / 2 + dice.range(-1, 2)).max(1))
            .sum(),
        SkillKind::Execute => {
            let dying = state.enemy.hp * 10 < state.enemy.max_hp * 3;
            (base - armour / 2).max(2) * if dying { 2 } else { 1 }
        }
        SkillKind::Ward | SkillKind::Mend => 0,
    };
    match def.kind {
        SkillKind::Ward => {
            state.tactics.wait();
            state.player_shield = state.player_shield.max(base);
        }
        SkillKind::Mend => {
            state.tactics.wait();
            deed.healed = stats.heal(base);
        }
        _ => {
            // bonuses count once a cast, however often it hits
            let camp = run_camp_damage_bonus(state.run_camp_tactic, PlayerAction::Spell);
            let raw = ((raw + run.spell_bonus() + camp) as f32 * hunter(run)).round() as i32;
            deed.weak = state.enemy.weak.contains(&def.element);
            deed.blow = strike(state, raw, kind, Some(def.element));
        }
    }
    match def.kind {
        SkillKind::Bind => state.enemy.def = (state.enemy.def - 3).max(0),
        SkillKind::Drain => deed.healed = stats.heal(deed.blow / 2),
        _ => {}
    }
    if state.enemy.hp > 0
        && let Some(status) = def.affliction(stats)
    {
        apply_skill_status(state, status, dice);
    }
    build_momentum(state);
    deed.recoil = mirror_backlash(state, stats, deed.blow);
    if deed.blow > 0 {
        deed.follow = sword_sister_followup(run, stats, &mut state.enemy, dice);
    }
    deed
}

/// A boss that has lost half its health takes on its true form instead of striking.
pub(super) fn changes_form(state: &BattleState) -> Option<BossKind> {
    match state.encounter_kind {
        EncounterKind::Boss(boss)
            if !state.boss_phase2 && state.enemy.hp * 2 <= state.enemy.max_hp =>
        {
            Some(boss)
        }
        _ => None,
    }
}

/// The foe's move, softened by all that the hero wears and has done.
pub(super) fn foe_turn(
    state: &mut BattleState,
    stats: &mut PlayerStats,
    run: &RunState,
    dice: &mut impl Dice,
) -> EnemyTurnResult {
    begin_enemy_turn(
        state,
        stats,
        dice,
        run.incoming_reduction(),
        run.strong_hit_guard(),
        run.guard_keep_pct(),
        run.hex_enemy_first_hit_bonus(),
    )
}

/// What the foe's next move will do to the hero.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Answer {
    /// It does not strike.
    #[default]
    Nothing,
    /// It would, but will not get to it.
    Prevented,
    /// Health it takes from him, at least and at most.
    Blow(i32, i32),
}

/// The foe's next move against the hero as he stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Reply {
    pub answer: Answer,
    /// What the haze takes from him on top of it.
    pub haze: i32,
    /// The move that follows it, unless the foe falls or changes before.
    pub then: Option<EnemyIntent>,
}

pub(super) fn reply(state: &BattleState, stats: &PlayerStats, run: &RunState) -> Reply {
    if state.enemy.hp <= 0 {
        return Reply {
            answer: Answer::Prevented,
            ..Default::default()
        };
    }
    if changes_form(state).is_some() {
        return Reply::default();
    }
    let throw = |high| {
        let (mut state, mut stats) = (state.clone(), stats.clone());
        let turn = foe_turn(&mut state, &mut stats, run, &mut Loaded::new(high));
        let blow = turn.attack.map(|attack| attack.damage);
        (blow, turn.miasma_damage, state.intent)
    };
    let held = state.tactics.broken || state.statuses.frozen || state.statuses.stunned;
    let ((least, haze, then), (most, ..)) = (throw(false), throw(true));
    let answer = match (least, most) {
        (Some(least), Some(most)) => Answer::Blow(least, most),
        _ if held || state.intent.strikes() => Answer::Prevented,
        _ => Answer::Nothing,
    };
    Reply {
        answer,
        haze,
        then: Some(then),
    }
}

/// What a command would do to both sides if it were given now. Pairs are with bad dice and with good ones.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Forecast {
    pub blow: (i32, i32),
    /// What the sword sister adds.
    pub follow: Option<(i32, i32)>,
    /// How much of the foe's stance it takes, and whether that is the rest of it.
    pub pressure: u8,
    pub breaks: bool,
    pub weak: bool,
    /// Half as strong again: a counter, or a foe that stands open.
    pub stronger: bool,
    /// The foe's armour turns half of it away, or it flies too high.
    pub resisted: bool,
    /// The sword does nothing but come back.
    pub parried: bool,
    /// The foe falls, however the dice fall.
    pub fells: bool,
    pub healed: (i32, i32),
    pub restored: i32,
    /// Spirit that it takes.
    pub cost: i32,
    pub shield: i32,
    pub recoil: (i32, i32),
    /// What it leaves on the foe.
    pub affliction: Option<SkillStatus>,
    /// The chance that decides whether it works.
    pub odds: Option<f32>,
    /// Layers of the haze that it drives away.
    pub clears: u8,
    /// What the foe does next, with the hero as the command leaves him.
    pub answer: Answer,
    /// What the haze takes from him then, at least and at most.
    pub haze: (i32, i32),
    /// The foe's move after that.
    pub then: Option<EnemyIntent>,
}

pub(super) fn foresee(
    command: Command,
    state: &BattleState,
    stats: &PlayerStats,
    run: &RunState,
) -> Forecast {
    let throw = |high| {
        let (mut state, mut stats) = (state.clone(), stats.clone());
        let mut dice = Loaded::new(high);
        let deed = act(command, &mut state, &mut stats, run, &mut dice);
        (deed, state, stats, dice.odds)
    };
    let (bad, after, left, odds) = throw(false);
    let (good, after_good, left_good, _) = throw(true);
    let hit = after.tactics.last_hit;
    let next = reply(&after, &left, run);
    let lucky = reply(&after_good, &left_good, run);
    let answer = match (next.answer, lucky.answer) {
        _ if bad.away => Answer::Nothing,
        // a better throw makes a better ward
        (Answer::Blow(a, b), Answer::Blow(c, d)) => Answer::Blow(a.min(c), b.max(d)),
        // what only luck prevents is not promised
        (sure, _) => sure,
    };
    Forecast {
        blow: (bad.blow, good.blow),
        // she meets the foe as the command leaves it; with good dice there may be nobody left to strike
        follow: bad.follow.zip(sword_sister_followup(
            run,
            stats,
            &mut EnemyInstance {
                hp: after.enemy.max_hp,
                ..after.enemy.clone()
            },
            &mut Loaded::new(true),
        )),
        pressure: after
            .tactics
            .pressure
            .saturating_sub(state.tactics.pressure),
        breaks: hit.broke,
        weak: bad.weak,
        stronger: hit.counter || hit.exposed,
        resisted: hit.resisted,
        parried: hit.parried,
        fells: after.enemy.hp <= 0,
        healed: (bad.healed, good.healed),
        restored: bad.restored,
        cost: (stats.mp - left.mp).max(0),
        shield: after.player_shield - state.player_shield,
        recoil: (bad.recoil, good.recoil),
        affliction: match command {
            Command::Art(id) => skill::skill(id).affliction(stats),
            _ => None,
        },
        odds,
        // with its stance the foe loses its hold on all of it
        clears: if hit.broke {
            state.miasma
        } else {
            state.miasma - after.miasma
        },
        answer,
        haze: if bad.away {
            (0, 0)
        } else {
            (next.haze.min(lucky.haze), next.haze.max(lucky.haze))
        },
        then: next.then.filter(|_| !bad.away),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        battle::{
            Phase, RunCampTactic, TimedDamageStatus,
            tests::{run_with_linger, status_test_state},
        },
        roguelike::{ALL_RELICS, hex::ALL_HEXES, skill::ALL_SKILLS},
    };

    const INTENTS: [EnemyIntent; 11] = [
        EnemyIntent::Charge,
        EnemyIntent::Brace,
        EnemyIntent::Special,
        EnemyIntent::Strike,
        EnemyIntent::Heavy,
        EnemyIntent::Gather,
        EnemyIntent::Drain,
        EnemyIntent::Spread,
        EnemyIntent::Crush,
        EnemyIntent::Parry,
        EnemyIntent::Soar,
    ];
    const BOSSES: [BossKind; 7] = [
        BossKind::MountainFiend,
        BossKind::MoonWraith,
        BossKind::RiverDemon,
        BossKind::MiasmaRoot,
        BossKind::MirrorMinister,
        BossKind::ThunderQilin,
        BossKind::DreamEclipse,
    ];

    fn one_of<T: Copy>(all: &[T], dice: &mut Rng) -> T {
        all[dice.range(0, all.len() as i32 - 1) as usize]
    }

    /// Any fight at any moment, with anything that he may carry.
    fn some_fight(dice: &mut Rng) -> (BattleState, PlayerStats, RunState) {
        let boss = dice.chance(0.5).then(|| one_of(&BOSSES, dice));
        let mut state = status_test_state(boss.map_or(EncounterKind::Random, EncounterKind::Boss));
        state.phase = Phase::Menu;
        state.intent = one_of(&INTENTS, dice);
        if boss.is_none() && state.intent == EnemyIntent::Special {
            state.intent = EnemyIntent::Heavy;
        }
        state.enemy_turns = dice.range(0, 6) as u32;
        state.enemy.max_hp = dice.range(40, 300);
        state.enemy.hp = dice.range(1, state.enemy.max_hp);
        state.enemy.atk = dice.range(8, 60);
        state.enemy.def = dice.range(0, 18);
        state.enemy.weak = [0, 0].map(|_| skill::skill(one_of(&ALL_SKILLS, dice)).element);
        state.boss_phase2 = boss.is_some() && dice.chance(0.6);
        if state.boss_phase2 {
            state.miasma = dice.range(0, 5) as u8;
        }
        state.eclipse_heart = dice.chance(0.5);
        state.tactics.pressure = dice.range(0, state.tactics.limit as i32 - 1) as u8;
        state.tactics.riposte = dice.chance(0.2);
        state.tactics.exposed = dice.chance(0.2);
        state.momentum = dice.range(0, 3) as u32;
        state.player_shield = dice.range(0, 12);
        state.run_camp_tactic = [
            None,
            Some(RunCampTactic::Breath),
            Some(RunCampTactic::SwordGuard),
            Some(RunCampTactic::LingerWard),
            Some(RunCampTactic::SpiritFocus),
        ][dice.range(0, 4) as usize];
        if dice.chance(0.3) {
            state.statuses.poison = TimedDamageStatus {
                damage: dice.range(2, 6),
                turns: 2,
                stacks: dice.range(1, 3) as u8,
            };
        }
        let mut run = run_with_linger();
        run.chapter = dice.range(0, 6) as usize;
        run.daoxin = dice.range(0, 12);
        run.qingyuan = dice.range(0, 12);
        run.relics = (0..3).map(|_| one_of(&ALL_RELICS, dice)).collect();
        run.hexes = (0..2).map(|_| one_of(&ALL_HEXES, dice)).collect();
        run.current_fight = Some(if boss.is_some() {
            FightRank::Boss
        } else {
            FightRank::Elite
        });
        let mut stats = PlayerStats::default();
        (stats.max_hp, stats.max_mp) = (dice.range(80, 200), dice.range(20, 60));
        (stats.hp, stats.mp) = (dice.range(1, stats.max_hp), dice.range(0, stats.max_mp));
        (stats.atk, stats.def) = (dice.range(12, 40), dice.range(4, 20));
        (state, stats, run)
    }

    fn some_command(dice: &mut Rng) -> Command {
        match dice.range(0, 9) {
            0 | 1 => Command::Attack,
            2 => Command::Guard,
            3 => Command::GreatArt,
            4 => Command::Elixir,
            5 => Command::Flee,
            _ => Command::Art(one_of(&ALL_SKILLS, dice)),
        }
    }

    fn assert_within(what: &str, value: i32, (least, most): (i32, i32), seen: &str) {
        assert!(
            (least..=most).contains(&value),
            "{what} {value} is not within {least}..={most}: {seen}"
        );
    }

    #[test]
    fn what_a_command_really_does_is_what_was_foretold() {
        let mut dice = Rng(0x5EED);
        let (mut blows, mut answers) = (0, 0);
        for _ in 0..4000 {
            let (state, stats, run) = some_fight(&mut dice);
            let command = some_command(&mut dice);
            if refusal(command, &state, &stats, &run).is_some() {
                continue;
            }
            let told = foresee(command, &state, &stats, &run);
            for _ in 0..6 {
                let (mut state, mut stats) = (state.clone(), stats.clone());
                let (pressure, shield) = (state.tactics.pressure, state.player_shield);
                let (mp, miasma) = (stats.mp, state.miasma);
                let deed = act(command, &mut state, &mut stats, &run, &mut dice);
                let seen = format!("{command:?} {told:?}");
                assert_within("blow", deed.blow, told.blow, &seen);
                if let Some(follow) = deed.follow {
                    assert_within("follow", follow, told.follow.expect(&seen), &seen);
                }
                assert_within("healed", deed.healed, told.healed, &seen);
                assert_within("recoil", deed.recoil, told.recoil, &seen);
                assert_eq!(deed.restored - told.cost, stats.mp - mp, "{seen}");
                assert_eq!(deed.weak, told.weak, "{seen}");
                assert_eq!(state.tactics.last_hit.broke, told.breaks, "{seen}");
                assert_eq!(
                    state.tactics.pressure,
                    pressure + told.pressure,
                    "{command:?} {told:?}"
                );
                if !told.breaks {
                    assert_eq!(miasma - state.miasma, told.clears, "{seen}");
                }
                assert!(state.player_shield - shield >= told.shield, "{seen}");
                assert!(!told.fells || state.enemy.hp <= 0, "{seen}");
                blows += u32::from(deed.blow > 0);
                if deed.away || state.enemy.hp <= 0 || changes_form(&state).is_some() {
                    continue;
                }
                let turn = foe_turn(&mut state, &mut stats, &run, &mut dice);
                assert_within("haze", turn.miasma_damage, told.haze, &seen);
                if let Some(attack) = turn.attack {
                    let Answer::Blow(least, most) = told.answer else {
                        panic!("nobody foretold {}: {seen}", attack.damage);
                    };
                    assert_within("answer", attack.damage, (least, most), &seen);
                    answers += 1;
                }
            }
        }
        assert!(blows > 5000 && answers > 5000, "{blows} {answers}");
    }

    #[test]
    fn the_sign_over_its_head_says_what_the_blow_will_take() {
        let mut dice = Rng(77);
        for _ in 0..4000 {
            let (mut state, mut stats, run) = some_fight(&mut dice);
            let Reply {
                answer: told,
                haze,
                then,
            } = reply(&state, &stats, &run);
            if changes_form(&state).is_some() {
                assert_eq!(told, Answer::Nothing);
                continue;
            }
            let turn = foe_turn(&mut state, &mut stats, &run, &mut dice);
            assert_eq!(turn.miasma_damage, haze);
            assert_eq!(then, Some(state.intent));
            match (turn.attack, told) {
                (Some(attack), Answer::Blow(least, most)) => {
                    assert_within("blow", attack.damage, (least, most), "standing");
                }
                (None, Answer::Nothing | Answer::Prevented) => {}
                (real, told) => panic!("{real:?} but {told:?}"),
            }
        }
    }

    fn plain() -> (BattleState, PlayerStats, RunState) {
        let mut state = status_test_state(EncounterKind::Random);
        state.phase = Phase::Menu;
        (state, PlayerStats::default(), RunState::new(&mut Rng(1)))
    }

    #[test]
    fn a_guard_takes_the_edge_off_a_heavy_blow() {
        let (mut state, stats, run) = plain();
        state.intent = EnemyIntent::Heavy;
        state.enemy.atk = 20;
        let Answer::Blow(_, most) = foresee(Command::Guard, &state, &stats, &run).answer else {
            panic!("a guard does not stop it");
        };
        let Answer::Blow(least, _) = foresee(Command::Attack, &state, &stats, &run).answer else {
            panic!("an attack does not stop it");
        };
        assert!(most * 2 < least, "{most} {least}");
    }

    #[test]
    fn what_only_luck_prevents_is_not_promised() {
        let (state, stats, run) = plain();
        let told = foresee(Command::Art(SkillId::FrostLance), &state, &stats, &run);
        assert!(told.odds.is_some());
        assert!(matches!(told.answer, Answer::Blow(..)));
    }

    #[test]
    fn a_broken_stance_costs_the_foe_its_turn() {
        let (mut state, stats, run) = plain();
        state.tactics.pressure = state.tactics.limit - 1;
        let told = foresee(Command::Attack, &state, &stats, &run);
        assert!(told.breaks);
        assert_eq!((told.pressure, told.answer), (1, Answer::Prevented));
    }

    #[test]
    fn wind_thins_the_haze_and_a_broken_stance_clears_it() {
        let (mut state, mut stats, run) = plain();
        state.enemy.weak = [Element::Fire, Element::Wind];
        state.miasma = 3;
        stats.mp = 20;
        let told = |command, state: &BattleState| {
            let told = foresee(command, state, &stats, &run);
            (told.clears, told.haze)
        };
        let wind = Command::Art(SkillId::BladeStorm);
        assert_eq!(told(Command::Guard, &state), (0, (9, 9)));
        assert_eq!(told(wind, &state), (1, (6, 6)));
        state.intent = EnemyIntent::Spread;
        assert_eq!(told(wind, &state), (1, (9, 9)));
        state.tactics.pressure = state.tactics.limit - 1;
        assert_eq!(told(Command::Attack, &state), (3, (0, 0)));
    }

    #[test]
    fn he_is_told_what_he_lacks() {
        let (mut state, mut stats, run) = plain();
        (stats.mp, stats.potions) = (0, 0);
        let why = |command, state: &BattleState| refusal(command, state, &stats, &run);
        assert_eq!(why(Command::Attack, &state), None);
        assert_eq!(why(Command::Guard, &state), None);
        assert_eq!(
            why(Command::Art(SkillId::MoonHalo), &state),
            Some(Refusal::Spirit)
        );
        assert_eq!(why(Command::GreatArt, &state), Some(Refusal::Momentum));
        assert_eq!(why(Command::Elixir, &state), Some(Refusal::NoElixir));
        let full = PlayerStats::default();
        let why_not = refusal(Command::Elixir, &state, &full, &run);
        assert_eq!(why_not, Some(Refusal::Whole));
        assert_eq!(why(Command::Flee, &state), None);
        state.encounter_kind = EncounterKind::Boss(BossKind::RiverDemon);
        assert_eq!(why(Command::Flee, &state), Some(Refusal::NoWayOut));
    }
}
