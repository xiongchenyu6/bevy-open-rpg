use bevy::prelude::*;
mod acts;
mod arena;
#[cfg(test)]
mod body_tests;
mod cues;
mod feel;
mod formation;
mod impact_post;
mod moves;
mod posts;
mod rules;
#[cfg(test)]
mod sim_tests;
mod tactics;
mod ui;
pub(crate) use feel::BattleFeel;
use feel::{Contact, Target};
use rules::{Command, Deed, Dice};
use tactics::Tactics;
use ui::numbers::{self, Kind};

use super::core::{Intent, PlayerStats, Rng};
use super::journey::{BossKind, Companion};
use super::roguelike::{
    FightRank, RunBattleMods, RunCampTactic, RunChapterVow, RunOutcome, RunState,
};
use super::roguelike::{
    cast::{Unseen, close_place},
    narrative::Gain,
    scene::RunSceneState,
    skill::{self, Element, SkillStatus},
};
use super::state::AppState;
use super::vfx::{
    self, blows,
    status::{self, MIASMA_MAX, StatusBurstKind, StatusVfxState},
};
use super::world::{Person, WorldSet};
pub(in crate::game) use arena::stance;
pub(in crate::game) use moves::weapon_of;

// ---------------------------------------------------------------------------
// Data
// ---------------------------------------------------------------------------

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncounterZone {
    Village,
    Bamboo,
    Cave,
    RiverTown,
    PlagueVillage,
    Capital,
    SouthernRoad,
    FinalSanctum,
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingEncounter {
    pub zone: EncounterZone,
    pub kind: EncounterKind,
    /// Which ordinary enemy it is.
    pub foe: usize,
    pub opening: Opening,
}

/// How the two sides met on the map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Opening {
    #[default]
    Even,
    /// The enemy had not noticed the party.
    Ambush,
    /// The enemy ran the party down.
    Caught,
    /// A chest came to life. It bites only somebody who did not expect it.
    Chest { bites: bool },
}

/// What the way the sides met does to the start. Returns the hero's momentum.
fn open_fight(opening: Opening, enemy: &mut EnemyInstance, stats: &mut PlayerStats) -> u32 {
    match opening {
        Opening::Even | Opening::Chest { bites: false } => 0,
        Opening::Ambush => {
            let hurt = (enemy.max_hp * 12 / 100).max(1);
            enemy.hp = (enemy.hp - hurt).max(1);
            1
        }
        Opening::Caught | Opening::Chest { bites: true } => {
            stats.hp -= (stats.max_hp * 6 / 100).max(1).min(stats.hp - 1);
            0
        }
    }
}

/// An ordinary enemy of the zone, not the same one twice in a row if there is a choice.
pub fn roll_foe(zone: EncounterZone, previous: Option<usize>, rng: &mut Rng) -> usize {
    let pool = encounter_pool(zone);
    let fresh: Vec<usize> = pool
        .iter()
        .copied()
        .filter(|index| Some(*index) != previous)
        .collect();
    let pool = if fresh.is_empty() { pool } else { &fresh };
    pool[rng.range(0, pool.len() as i32 - 1) as usize]
}

pub fn foe_name(foe: usize) -> &'static str {
    ENEMIES[foe].name
}

fn creature(def: &EnemyDef) -> Person {
    let own = matches!(
        def.model,
        "water_serpent"
            | "cave_bat"
            | "fire_wisp"
            | "thunder_roc"
            | "moss_turtle"
            | "river_demon"
            | "thunder_qilin"
    );
    Person {
        model: def.model,
        moves: if own { def.model } else { "human" },
        girth: def.girth,
    }
}

/// How much larger somebody is than the model they are made from. The last of all looks down on everybody.
pub fn stature(model: &str) -> f32 {
    if model == DREAM_ECLIPSE_BOSS.model {
        1.5
    } else {
        1.0
    }
}

/// On the road as in the fight.
fn grow(mut people: Query<(&Person, &mut Transform), Added<Person>>) {
    for (person, mut transform) in &mut people {
        let size = Vec3::splat(stature(person.model));
        if transform.scale != size {
            transform.scale = size;
        }
    }
}

/// The enemy as it stands on the map.
pub fn foe_person(foe: usize) -> Person {
    creature(&ENEMIES[foe])
}

pub fn boss_person(boss: BossKind) -> Person {
    creature(boss_def(boss))
}

/// Model and portrait of a boss.
pub fn boss_face(boss: BossKind) -> &'static str {
    boss_def(boss).model
}

fn boss_def(boss: BossKind) -> &'static EnemyDef {
    match boss {
        BossKind::MountainFiend => &MOUNTAIN_FIEND_BOSS,
        BossKind::MoonWraith => &MOON_WRAITH_BOSS,
        BossKind::RiverDemon => &RIVER_DEMON_BOSS,
        BossKind::MiasmaRoot => &MIASMA_ROOT_BOSS,
        BossKind::MirrorMinister => &MIRROR_MINISTER_BOSS,
        BossKind::ThunderQilin => &THUNDER_QILIN_BOSS,
        BossKind::DreamEclipse => &DREAM_ECLIPSE_BOSS,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncounterKind {
    Random,
    Boss(BossKind),
}

struct EnemyDef {
    name: &'static str,
    max_hp: i32,
    atk: i32,
    def: i32,
    /// What it does, over and over.
    moves: &'static [EnemyIntent],
    /// What people tell who have met one.
    habit: &'static str,
    /// Model in `assets/people`.
    model: &'static str,
    /// Elements that hurt it most and shake its stance.
    weak: [Element; 2],
    /// Pressure under which its stance breaks.
    stance: u8,
    /// Metres from its middle to its side.
    girth: f32,
    /// 击败后掉落的文钱(另有固定底数)。
    gold: u32,
}

const ENEMIES: [EnemyDef; 9] = [
    EnemyDef {
        name: "碧水妖蛇",
        moves: &[
            EnemyIntent::Charge,
            EnemyIntent::Heavy,
            EnemyIntent::Strike,
            EnemyIntent::Drain,
        ],
        habit: "先盘起身子蓄一回力，再咬下来。那一口才重",
        max_hp: 38,
        atk: 12,
        def: 3,
        model: "water_serpent",
        weak: [Element::Thunder, Element::Ice],
        stance: 6,
        girth: 0.7,
        gold: 6,
    },
    EnemyDef {
        name: "苔甲石卫",
        moves: &[EnemyIntent::Brace, EnemyIntent::Crush, EnemyIntent::Strike],
        habit: "举臂慢，砸下来却挡不住。它抡臂的时候，浑身都是破绽",
        max_hp: 52,
        atk: 15,
        def: 5,
        model: "stone_guardian",
        weak: [Element::Wood, Element::Water],
        stance: 7,
        girth: 0.55,
        gold: 9,
    },
    EnemyDef {
        name: "洞翼夜魇",
        moves: &[
            EnemyIntent::Drain,
            EnemyIntent::Soar,
            EnemyIntent::Heavy,
            EnemyIntent::Drain,
            EnemyIntent::Strike,
        ],
        habit: "靠吸人灵力活着。吸饱了就飞高，再扑下来",
        max_hp: 46,
        atk: 18,
        def: 4,
        model: "cave_bat",
        weak: [Element::Light, Element::Fire],
        stance: 6,
        girth: 0.45,
        gold: 11,
    },
    EnemyDef {
        name: "火魄灯灵",
        moves: &[
            EnemyIntent::Strike,
            EnemyIntent::Heavy,
            EnemyIntent::Gather,
            EnemyIntent::Heavy,
        ],
        habit: "忽明忽暗，不必蓄力：一亮就是重的",
        max_hp: 36,
        atk: 20,
        def: 2,
        model: "fire_wisp",
        weak: [Element::Water, Element::Ice],
        stance: 6,
        girth: 0.4,
        gold: 10,
    },
    EnemyDef {
        name: "雷羽妖鹏",
        moves: &[EnemyIntent::Soar, EnemyIntent::Heavy, EnemyIntent::Strike],
        habit: "先腾空，再俯冲。它在天上的时候，剑只够得着一半",
        max_hp: 58,
        atk: 21,
        def: 4,
        model: "thunder_roc",
        weak: [Element::Earth, Element::Ice],
        stance: 6,
        girth: 0.7,
        gold: 14,
    },
    EnemyDef {
        name: "血刃螳妖",
        moves: &[
            EnemyIntent::Strike,
            EnemyIntent::Charge,
            EnemyIntent::Heavy,
            EnemyIntent::Heavy,
        ],
        habit: "两把刀，重的一来就是连着两下",
        max_hp: 62,
        atk: 23,
        def: 5,
        model: "blood_mantis",
        weak: [Element::Fire, Element::Wind],
        stance: 6,
        girth: 0.5,
        gold: 15,
    },
    EnemyDef {
        name: "影面剑魇",
        moves: &[EnemyIntent::Parry, EnemyIntent::Heavy, EnemyIntent::Drain],
        habit: "架着剑等人先动手，递过去的剑招会原样还回来",
        max_hp: 68,
        atk: 25,
        def: 6,
        model: "shadow_swordsman",
        weak: [Element::Light, Element::Thunder],
        stance: 6,
        girth: 0.4,
        gold: 17,
    },
    EnemyDef {
        name: "苍苔灵龟",
        moves: &[
            EnemyIntent::Brace,
            EnemyIntent::Charge,
            EnemyIntent::Heavy,
            EnemyIntent::Gather,
        ],
        habit: "壳硬，气也长，缩一会儿就养回一口血",
        max_hp: 74,
        atk: 18,
        def: 8,
        model: "moss_turtle",
        weak: [Element::Wind, Element::Fire],
        stance: 7,
        girth: 0.8,
        gold: 16,
    },
    EnemyDef {
        name: "莲华水魅",
        moves: &[
            EnemyIntent::Drain,
            EnemyIntent::Gather,
            EnemyIntent::Drain,
            EnemyIntent::Charge,
            EnemyIntent::Heavy,
        ],
        habit: "一口一口喝你的灵力，喝够了才动手",
        max_hp: 44,
        atk: 17,
        def: 3,
        model: "lotus_spirit",
        weak: [Element::Fire, Element::Dark],
        stance: 6,
        girth: 0.45,
        gold: 12,
    },
];

const VILLAGE_ENCOUNTERS: [usize; 3] = [0, 1, 3];
const BAMBOO_ENCOUNTERS: [usize; 4] = [4, 5, 6, 7];
const CAVE_ENCOUNTERS: [usize; 4] = [2, 6, 7, 8];
const RIVER_TOWN_ENCOUNTERS: [usize; 4] = [0, 3, 5, 8];
const PLAGUE_VILLAGE_ENCOUNTERS: [usize; 4] = [1, 3, 5, 7];
const CAPITAL_ENCOUNTERS: [usize; 4] = [4, 5, 6, 8];
const SOUTHERN_ROAD_ENCOUNTERS: [usize; 4] = [2, 4, 6, 7];
const FINAL_SANCTUM_ENCOUNTERS: [usize; 4] = [0, 2, 6, 8];

const MOUNTAIN_FIEND_BOSS: EnemyDef = EnemyDef {
    name: "赤鬼山妖",
    moves: &[
        EnemyIntent::Charge,
        EnemyIntent::Special,
        EnemyIntent::Strike,
    ],
    habit: "嘴馋，气也粗：它一鼓腮，碎石妖火就要来了",
    max_hp: 126,
    atk: 16,
    def: 6,
    model: "mountain_fiend",
    weak: [Element::Water, Element::Wood],
    stance: 8,
    girth: 0.75,
    gold: 26,
};

const MOON_WRAITH_BOSS: EnemyDef = EnemyDef {
    name: "月魄妖",
    moves: &[
        EnemyIntent::Charge,
        EnemyIntent::Special,
        EnemyIntent::Drain,
    ],
    habit: "不吵也不凶，挨着人坐一会儿，那人的灵力就没了",
    max_hp: 220,
    atk: 27,
    def: 7,
    model: "moon_wraith",
    weak: [Element::Light, Element::Earth],
    stance: 8,
    girth: 0.5,
    gold: 30,
};

const RIVER_DEMON_BOSS: EnemyDef = EnemyDef {
    name: "河魇蛟",
    moves: &[
        EnemyIntent::Charge,
        EnemyIntent::Special,
        EnemyIntent::Strike,
    ],
    habit: "它盘起身子的时候，浪已经在路上了",
    max_hp: 275,
    atk: 33,
    def: 8,
    model: "river_demon",
    weak: [Element::Thunder, Element::Ice],
    stance: 9,
    girth: 1.3,
    gold: 41,
};

const MIASMA_ROOT_BOSS: EnemyDef = EnemyDef {
    name: "瘴母根",
    moves: &[
        EnemyIntent::Charge,
        EnemyIntent::Special,
        EnemyIntent::Strike,
    ],
    habit: "它自己不走，让瘴气替它走。瘴气怕风，也怕火",
    max_hp: 440,
    atk: 50,
    def: 10,
    model: "miasma_root",
    weak: [Element::Fire, Element::Wind],
    stance: 9,
    girth: 0.75,
    gold: 52,
};

const MIRROR_MINISTER_BOSS: EnemyDef = EnemyDef {
    name: "照影国师",
    moves: &[
        EnemyIntent::Charge,
        EnemyIntent::Special,
        EnemyIntent::Brace,
    ],
    habit: "他举镜护身时，剑招只伤得了一半，仙术照旧",
    max_hp: 560,
    atk: 54,
    def: 12,
    model: "mirror_minister",
    weak: [Element::Earth, Element::Dark],
    stance: 10,
    girth: 0.5,
    gold: 66,
};

const THUNDER_QILIN_BOSS: EnemyDef = EnemyDef {
    name: "雷麟",
    moves: &[
        EnemyIntent::Charge,
        EnemyIntent::Special,
        EnemyIntent::Strike,
    ],
    habit: "它先昂头，雷才落。昂头的工夫，是唯一的空当",
    max_hp: 600,
    atk: 60,
    def: 13,
    model: "thunder_qilin",
    weak: [Element::Earth, Element::Wood],
    stance: 12,
    girth: 0.9,
    gold: 80,
};

const DREAM_ECLIPSE_BOSS: EnemyDef = EnemyDef {
    name: "宿命水影",
    moves: &[
        EnemyIntent::Charge,
        EnemyIntent::Special,
        EnemyIntent::Strike,
    ],
    habit: "没有自己的脸，招也是借来的",
    max_hp: 800,
    atk: 64,
    def: 15,
    model: "dream_eclipse",
    weak: [Element::Light, Element::Sword],
    stance: 12,
    girth: 1.1,
    gold: 95,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Menu,
    PlayerActing,
    EnemyActing,
    Won,
    Lost,
    Fled,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PlayerAction {
    Attack,
    Guard,
    Spell,
    Combo,
    Item,
    Flee,
}

/// 敌人下一手的预告(杀戮尖塔式意图):回合开始就亮出来，
/// 玩家据此决定是抢输出还是御守卸力。
/// One-time contextual battle reminders, preserved throughout the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleLesson {
    Charge,
    Heavy,
    Counter,
    Break,
    Haze,
    Crush,
    Parry,
    Soar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EnemyIntent {
    Charge,
    Brace,
    Special,
    /// 普通攻击。
    Strike,
    /// 蓄力重击(约 1.8×)——御守的最佳时机。
    Heavy,
    /// 凝气：不攻击，回血并提升防御——抢输出的最佳时机。
    Gather,
    /// 摄灵：较轻的一击，但吸走灵力。
    Drain,
    /// 吐瘴：不攻击，瘴气浓一层，此后每回合蚀去气血。
    Spread,
    /// 破守：御守挡不住的一砸；抡起来的时候门户大开。
    Crush,
    /// 架剑：自己不动手，把递过来的剑招还回去。
    Parry,
    /// 腾空：不攻击，剑招只够得着一半，下一手是俯冲。
    Soar,
}

impl EnemyIntent {
    /// Whether the hero is hit.
    fn strikes(self) -> bool {
        !matches!(
            self,
            Self::Charge | Self::Gather | Self::Spread | Self::Parry | Self::Soar
        )
    }

    /// Whether it had better be met with a guard, which turns it into a counter.
    fn heavy(self) -> bool {
        matches!(self, Self::Heavy | Self::Special)
    }
}

/// 气势上限：攻击/仙术各叠 1 层，满层可施展绝技·剑气爆发。
const MOMENTUM_MAX: u32 = 3;
/// An announced blow taken without a guard is what loses fights.
const HEAVY_FORCE: f32 = 2.8;
const SPECIAL_FORCE: f32 = 1.7;
/// A blow that no guard softens, for which it leaves itself open.
const CRUSH_FORCE: f32 = 1.7;
/// What a sword gets back from a blade that has waited for it.
const PARRY_FORCE: f32 = 1.2;
/// Health that each layer of the haze takes every round, guard or not.
const MIASMA_BITE: i32 = 3;
/// Health that the root draws from each layer when it breathes out more.
const MIASMA_FEED: i32 = 4;
/// How thick it stands when the root takes on its second form.
const MIASMA_START: u8 = 2;

/// What sets an elite apart from others of its kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Affix {
    Fierce,
    Scaled,
    Bloodthirsty,
}

#[derive(Clone, Debug)]
struct EnemyInstance {
    name: String,
    affix: Option<Affix>,
    /// Portrait in `assets/faces`.
    face: &'static str,
    habit: &'static str,
    moves: Vec<EnemyIntent>,
    weak: [Element; 2],
    hp: i32,
    max_hp: i32,
    atk: i32,
    def: i32,
    gold: u32,
}

/// What the picture cannot say, for the line at the top of the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
enum News {
    /// A sentence as a storyteller would put it.
    Told(String),
    /// The name of a blow, called out while it is struck.
    Called(&'static str, Target),
}

#[derive(Resource, Clone)]
struct BattleState {
    enemy: EnemyInstance,
    encounter_kind: EncounterKind,
    phase: Phase,
    timer: f32,
    enemy_turns: u32,
    tactics: Tactics,
    executing_intent: EnemyIntent,
    enemy_attacked: bool,
    phase_duration: f32,
    menu_index: usize,
    player_action: Option<PlayerAction>,
    /// What the companion's extra blow takes, of all that this action took.
    followup: i32,
    /// Seconds from the cast to the visible landing of the spell being played.
    spell_contact_secs: f32,
    intent: EnemyIntent,
    guarding: bool,
    /// The blow now landing meets a guard.
    guarded: bool,
    /// Damage a guard takes away on top of its share.
    guard_block: i32,
    momentum: u32,
    /// Boss 半血后的真身阶段：变身宣言 + 专属强化机制。
    boss_phase2: bool,
    /// Finite shared pool for Gather, phase regeneration, and signature healing.
    boss_heal_remaining: i32,
    /// 瘴母根吐出的瘴气有几层。
    miasma: u8,
    /// 终章水影的分歧：true = 以情乱心(情缘压道心的一世)。
    eclipse_heart: bool,
    /// 雷引纹：本战的玩家首次攻击已经打出。
    hex_first_hit_used: bool,
    /// 二十式仙术秘卷子菜单：打开状态与光标(页由光标推出)。
    skill_menu: bool,
    skill_cursor: usize,
    /// 「护」形态结成的护罩，先于气血抵伤。
    player_shield: i32,
    /// 中毒/灼烧/冰冻/震慑的统一状态结算。
    statuses: EnemyStatuses,
    /// Said since the interface last listened.
    news: Vec<News>,
    /// Companions who have just done something for the hero.
    helped: Vec<Companion>,
    /// What a beginner may need to know this turn.
    lesson: Option<BattleLesson>,
    /// How often he asked for something that he cannot do.
    refused: u32,
    /// What the victory brought at once.
    spoils: Vec<Gain>,
    run_camp_tactic: Option<RunCampTactic>,
}

impl BattleState {
    fn tell(&mut self, line: impl Into<String>) {
        self.news.push(News::Told(line.into()));
    }

    /// The command that is chosen; `None` while that is the list of arts, still closed.
    fn chosen(&self, run: &RunState) -> Option<Command> {
        Some(match (self.skill_menu, self.menu_index) {
            (true, _) => Command::Art(*run.skills.get(self.skill_cursor)?),
            (_, 0) => Command::Attack,
            (_, 1) => Command::Guard,
            (_, ARTS) => return None,
            (_, 3) => Command::GreatArt,
            (_, 4) => Command::Elixir,
            _ => Command::Flee,
        })
    }
}

/// Attack, guard, arts, great art, elixir, flee.
const COMMANDS: usize = 6;
/// The one that opens the learned arts.
const ARTS: usize = 2;

/// Read-only battle state for deterministic traversal and accessibility
/// drivers. Inputs still pass through the normal command menu.
#[derive(Resource, Default)]
pub struct BattleAutomationView {
    pub menu_open: bool,
    pub menu_index: usize,
    pub skill_menu_open: bool,
    pub skill_cursor: usize,
    pub enemy_hp: i32,
    pub enemy_max_hp: i32,
    pub enemy_heavy_intent: bool,
    pub enemy_charging: bool,
    pub enemy_bracing: bool,
    pub pressure: u8,
    pub pressure_limit: u8,
    pub riposte_ready: bool,
    pub exposed: bool,
    pub breaks: u32,
    pub counters: u32,
    /// Cheapest learned skill at its current price; 0 before any is learned.
    pub spell_cost: i32,
    pub momentum: u32,
    pub poison_stacks: u8,
    pub burn_turns: u8,
    pub frozen: bool,
    pub stunned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EnemyAttackResult {
    damage: i32,
    strong: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct TimedDamageStatus {
    damage: i32,
    turns: u8,
    stacks: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct EnemyStatuses {
    poison: TimedDamageStatus,
    burn: TimedDamageStatus,
    frozen: bool,
    stunned: bool,
    control_immunity: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct EnemyTurnResult {
    attack: Option<EnemyAttackResult>,
    poison_damage: i32,
    /// What the haze took from the party.
    miasma_damage: i32,
    burn_damage: i32,
    control: Option<StatusBurstKind>,
    /// Spirit that the hero loses.
    drained: i32,
    /// Health that the foe wins back.
    healed: i32,
}

pub const ENEMY_POS: Vec3 = Vec3::new(300.0, 72.0, 1.0);
pub const HERO_POS: Vec3 = Vec3::new(-400.0, 52.0, 1.0);
pub struct BattlePlugin;

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((impact_post::BattleImpactPostPlugin, ui::BattleUiPlugin))
            .init_resource::<BattleAutomationView>()
            .init_resource::<BattleFeel>()
            .init_resource::<feel::BattleStreakState>()
            .add_systems(
                OnEnter(AppState::Battle),
                (
                    feel::reset,
                    arena::open,
                    vfx::hang_sheet.run_if(not(resource_exists::<Unseen>)),
                    spawn_battle,
                ),
            )
            .add_systems(
                OnExit(AppState::Battle),
                (feel::reset, arena::close, close_place),
            )
            .add_systems(
                Update,
                (
                    grow.before(WorldSet::Show),
                    acts::fall.after(acts::perform).in_set(WorldSet::Act),
                    acts::ruffle.run_if(in_state(AppState::Battle)),
                ),
            )
            .add_systems(OnExit(AppState::Reward), (arena::close, close_place))
            .add_systems(OnExit(AppState::Ending), (arena::close, close_place))
            .add_systems(
                Update,
                (
                    ui::commands::point,
                    feel::advance,
                    battle_input,
                    battle_tick,
                    feel::observe,
                    arena::line_up,
                    ApplyDeferred,
                    arena::regroup,
                    acts::perform,
                    cues::listen,
                    spawn_contact_impact_juice,
                    sync_status_vfx_state,
                    feel::shake_camera,
                    battle_lessons,
                    sync_battle_automation_view,
                )
                    .chain()
                    .in_set(WorldSet::Act)
                    .run_if(in_state(AppState::Battle)),
            )
            .add_systems(
                Update,
                (arena::glue, arena::hold_sheet, arena::shine)
                    .chain()
                    .after(WorldSet::Show)
                    .run_if(in_state(AppState::Battle)),
            )
            .add_systems(
                PostUpdate,
                acts::follow_blades
                    .in_set(vfx::Painting)
                    .after(vfx::play)
                    .before(vfx::show),
            );
    }
}

// ---------------------------------------------------------------------------
// Setup
// ---------------------------------------------------------------------------

fn spawn_battle(
    mut commands: Commands,
    mut rng: ResMut<Rng>,
    mut stats: ResMut<PlayerStats>,
    mut vfx_status: ResMut<StatusVfxState>,
    encounter: Option<Res<PendingEncounter>>,
    mut run: ResMut<RunState>,
    mods: Option<Res<RunBattleMods>>,
) {
    *vfx_status = StatusVfxState::default();
    let kind = encounter
        .as_ref()
        .map(|encounter| encounter.kind)
        .unwrap_or(EncounterKind::Random);
    let opening = encounter
        .as_ref()
        .map(|encounter| encounter.opening)
        .unwrap_or_default();
    let def = match kind {
        EncounterKind::Random => &ENEMIES[encounter.as_ref().map_or(0, |encounter| encounter.foe)],
        EncounterKind::Boss(boss) => boss_def(boss),
    };
    let mut enemy = scaled_enemy(def, mods.as_deref(), &mut rng);
    let zone = encounter.as_ref().map(|encounter| encounter.zone);
    if kind == EncounterKind::Random && zone == Some(EncounterZone::PlagueVillage) {
        taint(&mut enemy.moves);
    }

    let run_camp_tactic = run.take_camp_tactic();
    let mut lines: Vec<String> = Vec::new();
    match opening {
        Opening::Ambush => lines.push("趁它还没察觉，你先给了它一剑。".into()),
        Opening::Caught => lines.push("没能甩开它，先挨了一下。".into()),
        Opening::Chest { .. } => lines.push("箱盖自己张开，露出两排牙。".into()),
        // a boss needs no announcement
        Opening::Even if matches!(kind, EncounterKind::Boss(_)) => {}
        Opening::Even => lines.push(format!("{}拦住了去路。", enemy.name)),
    }
    let mut say = |line: &str| lines.push(line.into());
    if let Some(vow) = apply_run_chapter_vow_to_boss(&run, kind, &mut enemy) {
        say(vow.boss_line());
    }
    let (hp, mp) = (stats.hp, stats.mp);
    if apply_run_route_guidance_to_boss(&run, kind, &mut stats, &mut enemy) {
        say("你照应过的人送了药，还说了它的习性。");
    }

    let known = familiar(run.lost_here, enemy.max_hp);
    if known > 0 {
        enemy.hp -= known;
        say("它的路数你早看熟了，一上来就抢到了先手。");
    }

    let rested = stats.hp;
    let momentum = open_fight(opening, &mut enemy, &mut stats);
    let wound = rested - stats.hp;
    let ambushed = enemy.max_hp - enemy.hp;

    // Relic effects that trigger at battle start.
    let strike = run.opening_strike();
    if strike > 0 {
        enemy.hp = (enemy.hp - strike).max(1);
        say("雷泽鼓一响，惊雷劈在它身上。");
    }
    let debuff = run.enemy_atk_debuff();
    if debuff > 0 {
        enemy.atk = (enemy.atk - debuff).max(1);
        say("阴阳镜一晃，它的力气弱了几分。");
    }
    stats.heal(run.battle_start_heal() + run.bond_shield());
    stats.mp = (stats.mp - run.hex_battle_start_mp_loss()).max(0);
    if let Some(tactic) = run_camp_tactic {
        stats.heal(run_camp_start_heal_amount(tactic));
        stats.restore(run_camp_start_mana_amount(tactic));
    }
    for (on, kind, amount) in [
        (Target::Enemy, Kind::Blow, ambushed),
        (Target::Enemy, Kind::Art, strike),
        (Target::Hero, Kind::Wound, wound),
        (Target::Hero, Kind::Heal, stats.hp + wound - hp),
        (Target::Hero, Kind::Spirit, stats.mp - mp),
    ] {
        numbers::write(&mut commands, on, kind, amount, 0.0);
    }

    let boss_heal_budget = if matches!(kind, EncounterKind::Boss(_)) {
        enemy.max_hp / 4
    } else {
        0
    };
    commands.insert_resource(BattleState {
        news: lines.into_iter().map(News::Told).collect(),
        helped: Vec::new(),
        lesson: None,
        refused: 0,
        spoils: Vec::new(),
        encounter_kind: kind,
        phase: Phase::Menu,
        timer: 0.0,
        enemy_turns: 0,
        tactics: Tactics::new(def.stance),
        executing_intent: EnemyIntent::Strike,
        enemy_attacked: false,
        phase_duration: 0.8,
        menu_index: 0,
        player_action: None,
        followup: 0,
        spell_contact_secs: feel::BASIC_SPELL_CONTACT_SECS,
        intent: enemy.moves[0],
        guarding: false,
        guarded: false,
        guard_block: 0,
        boss_phase2: false,
        boss_heal_remaining: boss_heal_budget,
        miasma: 0,
        eclipse_heart: false,
        hex_first_hit_used: false,
        skill_menu: false,
        skill_cursor: 0,
        player_shield: 0,
        statuses: EnemyStatuses::default(),
        momentum,
        run_camp_tactic,
        enemy,
    });
}

/// What was vowed in this chapter weighs on its boss.
fn apply_run_chapter_vow_to_boss(
    run: &RunState,
    kind: EncounterKind,
    enemy: &mut EnemyInstance,
) -> Option<RunChapterVow> {
    if !matches!(kind, EncounterKind::Boss(_)) {
        return None;
    }
    let vow = run.current_chapter_vow()?;
    let hp_mul = vow.boss_hp_multiplier();
    let atk_mul = vow.boss_atk_multiplier();
    if hp_mul < 1.0 {
        enemy.max_hp = ((enemy.max_hp as f32 * hp_mul).round() as i32).max(1);
        enemy.hp = enemy.hp.min(enemy.max_hp);
    }
    if atk_mul < 1.0 {
        enemy.atk = ((enemy.atk as f32 * atk_mul).round() as i32).max(1);
    }
    Some(vow)
}

/// Whether locals whom the party helped on the way come to help against the boss.
fn apply_run_route_guidance_to_boss(
    run: &RunState,
    kind: EncounterKind,
    stats: &mut PlayerStats,
    enemy: &mut EnemyInstance,
) -> bool {
    if !matches!(kind, EncounterKind::Boss(_)) || run.route_boss_preparation_rank() == 0 {
        return false;
    }

    let hp_mul = run.route_boss_hp_multiplier();
    let atk_mul = run.route_boss_atk_multiplier();
    if hp_mul < 1.0 {
        enemy.max_hp = ((enemy.max_hp as f32 * hp_mul).round() as i32).max(1);
        enemy.hp = enemy.hp.min(enemy.max_hp);
    }
    if atk_mul < 1.0 {
        enemy.atk = ((enemy.atk as f32 * atk_mul).round() as i32).max(1);
    }

    let (hp_pct, mp) = run.route_boss_restore();
    if hp_pct > 0 {
        stats.heal((stats.max_hp * hp_pct / 100).max(1));
    }
    stats.restore(mp);
    true
}

pub fn encounter_pool(zone: EncounterZone) -> &'static [usize] {
    match zone {
        EncounterZone::Village => &VILLAGE_ENCOUNTERS[..],
        EncounterZone::Bamboo => &BAMBOO_ENCOUNTERS[..],
        EncounterZone::Cave => &CAVE_ENCOUNTERS[..],
        EncounterZone::RiverTown => &RIVER_TOWN_ENCOUNTERS[..],
        EncounterZone::PlagueVillage => &PLAGUE_VILLAGE_ENCOUNTERS[..],
        EncounterZone::Capital => &CAPITAL_ENCOUNTERS[..],
        EncounterZone::SouthernRoad => &SOUTHERN_ROAD_ENCOUNTERS[..],
        EncounterZone::FinalSanctum => &FINAL_SANCTUM_ENCOUNTERS[..],
    }
}

/// Shared encounter construction: renderer and simulations use identical scaling/affixes.
fn scaled_enemy(def: &EnemyDef, mods: Option<&RunBattleMods>, rng: &mut Rng) -> EnemyInstance {
    let mut enemy = EnemyInstance {
        name: def.name.into(),
        affix: None,
        face: def.model,
        habit: def.habit,
        moves: def.moves.to_vec(),
        weak: def.weak,
        hp: def.max_hp,
        max_hp: def.max_hp,
        atk: def.atk,
        def: def.def,
        gold: def.gold,
    };

    // Roguelike run: scale enemies by chapter/elite/boss multipliers, and
    // give elites a random affix so repeat fights feel different.
    if let Some(mods) = mods {
        enemy.max_hp = (enemy.max_hp as f32 * mods.hp_mul).round() as i32;
        enemy.hp = enemy.max_hp;
        enemy.atk = (enemy.atk as f32 * mods.atk_mul).round() as i32;
        if mods.rank == FightRank::Elite {
            enemy.affix = Some(match rng.range(0, 2) {
                0 => {
                    enemy.atk = (enemy.atk as f32 * 1.25).round() as i32;
                    Affix::Fierce
                }
                1 => {
                    enemy.def += 3;
                    Affix::Scaled
                }
                _ => {
                    enemy.max_hp = (enemy.max_hp as f32 * 1.25).round() as i32;
                    enemy.hp = enemy.max_hp;
                    Affix::Bloodthirsty
                }
            });
        }
    }

    enemy
}

/// In the plague land every creature breathes haze where elsewhere it would only snap or draw breath.
fn taint(moves: &mut [EnemyIntent]) {
    let light = |m: &&mut EnemyIntent| matches!(m, EnemyIntent::Gather | EnemyIntent::Strike);
    if let Some(breath) = moves.iter_mut().find(light) {
        *breath = EnemyIntent::Spread;
    }
}

// ---------------------------------------------------------------------------
// Input (player's turn only)
// ---------------------------------------------------------------------------

fn battle_input(
    mut commands: Commands,
    intent: Res<Intent>,
    mut state: ResMut<BattleState>,
    mut stats: ResMut<PlayerStats>,
    mut rng: ResMut<Rng>,
    run: Res<RunState>,
) {
    if state.phase != Phase::Menu {
        return;
    }
    let way = i32::from(intent.right || intent.down) - i32::from(intent.left || intent.up);
    let step = |at: usize, count: usize| (at as i32 + way).rem_euclid(count.max(1) as i32) as usize;
    if state.skill_menu {
        state.skill_cursor = step(state.skill_cursor, run.skills.len());
        if intent.cancel {
            state.skill_menu = false;
            return;
        }
    } else {
        state.menu_index = step(state.menu_index, COMMANDS);
    }
    if !intent.confirm {
        return;
    }
    let Some(command) = state.chosen(&run) else {
        state.skill_menu = !run.skills.is_empty();
        state.refused += u32::from(run.skills.is_empty());
        return;
    };
    if rules::refusal(command, &state, &stats, &run).is_some() {
        state.refused += 1;
        return;
    }
    let deed = rules::act(command, &mut state, &mut stats, &run, &mut *rng);
    state.skill_menu = false;
    state.lesson = None;
    if deed.away {
        state.phase = Phase::Fled;
        state.phase_duration = CLOSING;
        state.timer = CLOSING;
        state.player_action = Some(PlayerAction::Flee);
        return;
    }
    if let Command::Art(id) = command {
        state.spell_contact_secs = vfx::contact_secs(skill::skill(id).vfx);
    }
    start_player_acting(&mut state, command.action(), deed.follow);
    show_deed(&mut commands, &state, command, &deed);
}

/// Puts into the picture what a command did.
fn show_deed(commands: &mut Commands, state: &BattleState, command: Command, deed: &Deed) {
    let contact = Contact::of(state, command.action());
    let hit = state.tactics.last_hit;
    match command {
        Command::Guard => {
            commands.spawn(blows::guard());
        }
        Command::Elixir => {
            commands.spawn(blows::blessing(vfx::skills::JADE, 0.0));
        }
        Command::GreatArt => {
            commands.spawn(blows::ultimate(contact.delay));
        }
        Command::Art(id) => {
            commands.spawn(vfx::skills::skill(
                skill::skill(id).vfx,
                blows::Site::hero_feet(),
                blows::Site::foe_feet(),
            ));
        }
        Command::Attack | Command::Flee => {}
    }
    let kind = match command {
        _ if contact.crit => Kind::Crit,
        _ if hit.resisted || hit.parried => Kind::Guarded,
        _ if deed.weak => Kind::Weak,
        Command::GreatArt => Kind::Crit,
        Command::Art(_) => Kind::Art,
        _ => Kind::Blow,
    };
    if deed.blow > 0 || hit.parried {
        numbers::write(commands, Target::Enemy, kind, deed.blow, contact.delay);
    }
    if hit.broke {
        numbers::write(commands, Target::Enemy, Kind::Break, 1, contact.delay);
    }
    if let Some(extra) = deed.follow {
        let delay = contact.followup().delay;
        commands.spawn(blows::cut(delay, -0.55, 330.0, vfx::skills::MOON));
        numbers::write(commands, Target::Enemy, Kind::Follow, extra, delay);
    }
    for (kind, amount) in [
        (Kind::Wound, deed.recoil),
        (Kind::Heal, deed.healed),
        (Kind::Spirit, deed.restored),
    ] {
        numbers::write(commands, Target::Hero, kind, amount, contact.delay);
    }
}

/// What a beginner needs to know now, one thing in a turn and each once in a run.
fn battle_lessons(mut state: ResMut<BattleState>, mut run: ResMut<RunState>) {
    if state.phase != Phase::Menu || state.lesson.is_some() {
        return;
    }
    let now = [
        (state.miasma > 0, BattleLesson::Haze),
        (state.tactics.riposte, BattleLesson::Counter),
        (state.tactics.exposed, BattleLesson::Break),
        (state.intent.heavy(), BattleLesson::Heavy),
        (state.intent == EnemyIntent::Charge, BattleLesson::Charge),
        (state.intent == EnemyIntent::Crush, BattleLesson::Crush),
        (state.intent == EnemyIntent::Parry, BattleLesson::Parry),
        (state.intent == EnemyIntent::Soar, BattleLesson::Soar),
    ];
    let new = now
        .into_iter()
        .find(|(holds, lesson)| *holds && !run.battle_lessons_seen.contains(lesson));
    if let Some((_, lesson)) = new {
        run.battle_lessons_seen.push(lesson);
        state.lesson = Some(lesson);
    }
}

fn sync_battle_automation_view(
    state: Res<BattleState>,
    run: Res<RunState>,
    mut view: ResMut<BattleAutomationView>,
) {
    *view = BattleAutomationView {
        menu_open: state.phase == Phase::Menu,
        menu_index: state.menu_index,
        skill_menu_open: state.skill_menu,
        skill_cursor: state.skill_cursor,
        enemy_hp: state.enemy.hp.max(0),
        enemy_max_hp: state.enemy.max_hp,
        enemy_heavy_intent: state.intent.heavy(),
        enemy_charging: state.intent == EnemyIntent::Charge,
        enemy_bracing: state.intent == EnemyIntent::Brace,
        pressure: state.tactics.pressure,
        pressure_limit: state.tactics.limit,
        riposte_ready: state.tactics.riposte,
        exposed: state.tactics.exposed,
        breaks: state.tactics.breaks,
        counters: state.tactics.counters,
        spell_cost: run
            .skills
            .iter()
            .map(|id| skill_cost(*id, &run))
            .min()
            .unwrap_or(0),
        momentum: state.momentum,
        poison_stacks: state.statuses.poison.stacks,
        burn_turns: state.statuses.burn.turns,
        frozen: state.statuses.frozen,
        stunned: state.statuses.stunned,
    };
}

/// Time a spell's target keeps reacting after the landing before the turn moves on.
const SPELL_SETTLE_SECS: f32 = 0.40;
/// The same after a companion's extra blow: the foe sets off when she is almost back.
const FOLLOWUP_SETTLE_SECS: f32 = 0.38;

fn action_duration(action: PlayerAction) -> f32 {
    match action {
        PlayerAction::Attack => 0.97,
        PlayerAction::Guard => 0.32,
        PlayerAction::Spell => 0.88,
        PlayerAction::Combo => 1.16,
        PlayerAction::Item => 0.40,
        PlayerAction::Flee => 0.45,
    }
}

fn start_player_acting(state: &mut BattleState, action: PlayerAction, followup: Option<i32>) {
    state.phase = Phase::PlayerActing;
    state.phase_duration = action_duration(action);
    if action == PlayerAction::Spell {
        // Long choreographies land late; the turn waits for the hit to settle.
        state.phase_duration = state
            .phase_duration
            .max(state.spell_contact_secs + SPELL_SETTLE_SECS);
    }
    state.followup = followup.unwrap_or(0);
    if state.followup > 0 {
        let lands = Contact::of(state, action).followup().delay;
        state.phase_duration = state.phase_duration.max(lands + FOLLOWUP_SETTLE_SECS);
    }
    state.timer = state.phase_duration;
    state.player_action = Some(action);
    state.helped.clear();
}

// ---------------------------------------------------------------------------
// Phase machine for timed (non-menu) phases
// ---------------------------------------------------------------------------

/// Seconds between the end of a fight and the next screen.
const CLOSING: f32 = 1.0;
/// Whoever presses after this goes on at once.
const SEEN: f32 = 0.25;

fn battle_tick(
    mut commands: Commands,
    feel: Res<BattleFeel>,
    intent: Res<Intent>,
    mut state: ResMut<BattleState>,
    mut stats: ResMut<PlayerStats>,
    encounter: Option<Res<PendingEncounter>>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<AppState>>,
    mut run: ResMut<RunState>,
    mut scene: Option<ResMut<RunSceneState>>,
) {
    if state.phase == Phase::Menu {
        return;
    }

    // Hit-stop freezes the phase clock, so actors hold on the contact frame.
    state.timer -= feel.dt();
    let over = matches!(state.phase, Phase::Won | Phase::Lost | Phase::Fled);
    if over && (intent.confirm || intent.cancel) && state.timer < CLOSING - SEEN {
        state.timer = 0.0;
    }
    if state.timer > 0.0 {
        return;
    }

    match state.phase {
        Phase::PlayerActing if state.enemy.hp <= 0 => {
            // Gold and what the relics take from the fallen; the Reward screen does the rest.
            let boss = matches!(
                encounter.as_ref().map(|encounter| encounter.kind),
                Some(EncounterKind::Boss(_))
            );
            run.fights_won += 1;
            run.lost_here = 0;
            let gold = ((battle_gold_reward(state.enemy.gold, boss) as f32
                * run.gold_multiplier()
                * run.hex_gold_mul())
            .round() as u32)
                + run.hex_win_gold();
            stats.gold += gold;
            let before = stats.hp;
            // he sheathes the sword and breathes out
            let quarter = stats.max_mp / 4;
            let breath = stats.restore(quarter);
            stats.heal(run.hex_kill_heal());
            let burn = run.hex_battle_end_hp_loss();
            if burn > 0 {
                stats.hp = (stats.hp - burn).max(1);
            }
            stats.heal(run.on_kill_heal());
            let mana = breath + stats.restore(run.on_kill_mana());
            state.spoils = [
                Gain::Gold(gold as i32),
                Gain::Hp(stats.hp - before),
                Gain::Mp(mana),
            ]
            .into_iter()
            .filter(|gain| !matches!(gain, Gain::Hp(0) | Gain::Mp(0)))
            .collect();
            state.phase = Phase::Won;
            state.timer = CLOSING;
        }
        Phase::PlayerActing => {
            // Boss 半血：先声夺人的变身回合(不出手),再入真身机制。
            if let Some(boss) = rules::changes_form(&state) {
                state.boss_phase2 = true;
                // 终章水影读你这一世的道心与情缘，决定用哪种方式压垮你。
                state.eclipse_heart = run.heart_leads();
                let heart = state.eclipse_heart;
                let cry = boss_phase2_transform(boss, &mut state.enemy, heart);
                state.tell(cry);
                if boss == BossKind::MiasmaRoot {
                    state.miasma = MIASMA_START;
                }
                state.enemy_turns += 1;
                state.intent = EnemyIntent::Strike;
                state.intent = next_intent(&state);
                state.guarding = false;
                state.tactics.wait();
                state.executing_intent = EnemyIntent::Gather;
                state.enemy_attacked = false;
                state.phase = Phase::EnemyActing;
                state.phase_duration = 0.72;
                state.timer = state.phase_duration;
                state.player_action = None;
                return;
            }
            let turn = rules::foe_turn(&mut state, &mut stats, &run, &mut *rng);
            show_foe_turn(&mut commands, &state, turn);
        }
        Phase::EnemyActing if state.enemy.hp <= 0 && stats.hp > 0 => {
            state.phase = Phase::PlayerActing;
            state.timer = 0.0;
            state.player_action = None;
        }
        Phase::EnemyActing if stats.hp <= 0 => {
            // 檀木符：一次原地复活。
            if run.try_revive() {
                stats.hp = stats.max_hp / 2;
                state.tell("檀木符烧成了灰，把你拉回人间。");
                numbers::write(&mut commands, Target::Hero, Kind::Heal, stats.hp, 0.0);
                state.phase = Phase::Menu;
                state.player_action = None;
                return;
            }
            stats.hp = 0;
            state.tell("眼前的颜色，一点点褪去了……");
            state.phase = Phase::Lost;
            state.timer = CLOSING;
        }
        Phase::EnemyActing => {
            let regen = stats.heal(run.bond_regen() + run.hex_enemy_turn_regen());
            let healed = companion_support(&run, &mut stats);
            let restored = spirit_witch_support(&run, &mut stats);
            if healed.is_some() {
                state.helped.push(Companion::Linger);
                commands.spawn(blows::blessing(vfx::skills::WATER, 0.0));
            }
            if restored.is_some() {
                state.helped.push(Companion::SpiritWitch);
                commands.spawn(blows::blessing(vfx::skills::WOOD, 0.3));
            }
            for (kind, amount) in [
                (Kind::Heal, regen + healed.unwrap_or(0)),
                (Kind::Spirit, restored.unwrap_or(0)),
            ] {
                numbers::write(&mut commands, Target::Hero, kind, amount, 0.0);
            }
            state.phase = Phase::Menu;
            state.player_action = None;
        }
        Phase::Won => {
            commands.remove_resource::<PendingEncounter>();
            if let Some(scene) = scene.as_deref_mut() {
                scene.finish_battle(true);
            }
            next.set(run.after_victory());
        }
        Phase::Fled => {
            commands.remove_resource::<PendingEncounter>();
            if let Some(scene) = scene.as_deref_mut() {
                scene.finish_battle(false);
            }
            run.current_fight = None;
            commands.remove_resource::<RunBattleMods>();
            next.set(AppState::RunScene);
        }
        Phase::Lost => {
            commands.remove_resource::<PendingEncounter>();
            if let Some(scene) = scene.as_deref_mut() {
                scene.finish_battle(false);
            }
            run.felled = felled(&state);
            run.outcome = Some(RunOutcome::Defeat);
            run.current_fight = None;
            commands.remove_resource::<RunBattleMods>();
            next.set(AppState::Ending);
        }
        Phase::Menu => {}
    }
}

/// Health that a foe loses at once to somebody who has fallen before it more than once: a tenth for every
/// further fall, up to three.
fn familiar(falls: u32, max_hp: i32) -> i32 {
    max_hp * falls.saturating_sub(1).min(3) as i32 / 10
}

/// Who brought the hero down and what helps against it.
fn felled(state: &BattleState) -> String {
    let hint = match state.executing_intent {
        _ if !state.enemy_attacked && state.miasma > 0 => "瘴气守不住，得用仙术吹薄。",
        EnemyIntent::Heavy | EnemyIntent::Special => "重手先御守，守住了还能反击。",
        EnemyIntent::Crush => "它抡臂的时候别守，抢着打。",
        _ => "气血见底了，先喝口灵药。",
    };
    let [one, other] = state.enemy.weak.map(|element| ui::nature(element).1);
    format!(
        "这回倒在{}手下。{hint}它怕{one}，也怕{other}。",
        state.enemy.name
    )
}

/// Puts into the picture what the foe's turn did.
fn show_foe_turn(commands: &mut Commands, state: &BattleState, turn: EnemyTurnResult) {
    let contact = state.phase_duration * feel::ENEMY_CONTACT_FRACTION;
    for (burst, kind, amount) in [
        (StatusBurstKind::Poison, Kind::Poison, turn.poison_damage),
        (StatusBurstKind::Burn, Kind::Burn, turn.burn_damage),
    ] {
        if amount > 0 {
            commands.spawn(status::burst(burst));
            numbers::write(commands, Target::Enemy, kind, amount, 0.0);
        }
    }
    if turn.miasma_damage > 0 {
        commands.spawn(status::choke(contact));
        let bite = turn.miasma_damage;
        numbers::write(commands, Target::Hero, Kind::Miasma, bite, contact);
    }
    if let Some(control) = turn.control {
        commands.spawn(status::burst(control));
    }
    if let Some(attack) = turn.attack {
        let kind = if state.guarded || attack.damage == 0 {
            Kind::Guarded
        } else {
            Kind::Wound
        };
        numbers::write(commands, Target::Hero, kind, attack.damage, contact);
    }
    for (on, kind, amount) in [
        (Target::Hero, Kind::Spirit, -turn.drained),
        (Target::Enemy, Kind::Heal, turn.healed),
    ] {
        numbers::write(commands, on, kind, amount, contact);
    }
}

/// What Linger heals after each move of the enemy: more the closer the two are.
pub fn linger_heal(run: &RunState) -> i32 {
    5 + run.qingyuan.max(0) / 3
}

/// What Nanyao's bell gives back after each move of the enemy.
pub const BELL_MANA: i32 = 4;

fn companion_support(run: &RunState, stats: &mut PlayerStats) -> Option<i32> {
    if !run.party_companions().contains(&Companion::Linger) || stats.hp >= stats.max_hp {
        return None;
    }
    Some(stats.heal(linger_heal(run)))
}

fn spirit_witch_support(run: &RunState, stats: &mut PlayerStats) -> Option<i32> {
    if !run.party_companions().contains(&Companion::SpiritWitch) || stats.mp >= stats.max_mp {
        return None;
    }
    Some(stats.restore(BELL_MANA))
}

fn battle_gold_reward(enemy_gold: u32, boss: bool) -> u32 {
    enemy_gold + if boss { 40 } else { 6 }
}

pub fn run_camp_damage_bonus(tactic: Option<RunCampTactic>, action: PlayerAction) -> i32 {
    match (tactic, action) {
        (Some(RunCampTactic::Breath), PlayerAction::Attack | PlayerAction::Spell) => 1,
        (Some(RunCampTactic::Breath), PlayerAction::Combo) => 2,
        (Some(RunCampTactic::SwordGuard), PlayerAction::Attack) => 3,
        (Some(RunCampTactic::SwordGuard), PlayerAction::Combo) => 4,
        (Some(RunCampTactic::SpiritFocus), PlayerAction::Spell) => 3,
        (Some(RunCampTactic::SpiritFocus), PlayerAction::Combo) => 4,
        _ => 0,
    }
}

pub fn run_camp_start_heal_amount(tactic: RunCampTactic) -> i32 {
    match tactic {
        RunCampTactic::Breath => 8,
        RunCampTactic::LingerWard => 10,
        RunCampTactic::SwordGuard | RunCampTactic::SpiritFocus => 0,
    }
}

pub fn run_camp_start_mana_amount(tactic: RunCampTactic) -> i32 {
    match tactic {
        RunCampTactic::Breath => 4,
        RunCampTactic::SpiritFocus => 8,
        RunCampTactic::SwordGuard | RunCampTactic::LingerWard => 0,
    }
}

fn run_camp_guard_mp_bonus(tactic: Option<RunCampTactic>) -> i32 {
    match tactic {
        Some(RunCampTactic::SpiritFocus) => 2,
        _ => 0,
    }
}

fn sword_sister_followup(
    run: &RunState,
    stats: &PlayerStats,
    enemy: &mut EnemyInstance,
    dice: &mut impl Dice,
) -> Option<i32> {
    if !run.party_companions().contains(&Companion::SwordSister) || enemy.hp <= 0 {
        return None;
    }

    let dmg = (stats.atk / 2 + 1 + run.daoxin.max(0) / 4 + dice.range(0, 4) - enemy.def / 2).max(2);
    enemy.hp -= dmg;
    Some(dmg)
}

fn apply_skill_status(state: &mut BattleState, status: SkillStatus, dice: &mut impl Dice) {
    let shaken_off = state.statuses.control_immunity > 0
        && matches!(state.encounter_kind, EncounterKind::Boss(_));
    // a boss is not so easily held
    let steadfast = if matches!(state.encounter_kind, EncounterKind::Boss(_)) {
        0.5
    } else {
        1.0
    };
    match status {
        SkillStatus::Poison { damage, turns } => {
            let poison = &mut state.statuses.poison;
            poison.damage = poison.damage.max(damage);
            poison.stacks = (poison.stacks + 1).min(3);
            poison.turns = turns.max(poison.turns);
        }
        SkillStatus::Burn { damage, turns } => {
            let burn = &mut state.statuses.burn;
            if burn.turns > 0 {
                burn.damage = (burn.damage + damage).min(damage * 4);
                burn.turns = burn.turns.saturating_add(turns).min(5);
            } else {
                burn.damage = damage;
                burn.turns = turns.min(5);
                burn.stacks = 1;
            }
        }
        SkillStatus::Freeze { .. } if shaken_off => state.tell("它早有防备，冻不住第二次。"),
        SkillStatus::Freeze { chance } if dice.chance(chance * steadfast) => {
            state.statuses.frozen = true;
        }
        SkillStatus::Freeze { .. } => state.tell("寒气散了，没能冻住它。"),
        SkillStatus::Stun { .. } if shaken_off => state.tell("它早有防备，震不住第二次。"),
        SkillStatus::Stun { chance } if dice.chance(chance * steadfast) => {
            state.statuses.stunned = true;
        }
        SkillStatus::Stun { .. } => state.tell("雷光散尽，它还站得稳。"),
    }
}

fn begin_enemy_turn(
    state: &mut BattleState,
    stats: &mut PlayerStats,
    dice: &mut impl Dice,
    relic_guard: i32,
    strong_guard: i32,
    guard_keep: i32,
    enemy_first_bonus: i32,
) -> EnemyTurnResult {
    let turn_index = state.enemy_turns;
    state.news.clear();
    state.executing_intent = state.intent;
    state.enemy_attacked = false;
    state.enemy_turns += 1;
    let guarding = state.guarding;
    state.guarding = false;
    state.guarded = guarding;
    state.phase = Phase::EnemyActing;
    state.player_action = None;

    // 中毒先于敌方行动结算，因此致死时可以直接阻止这一手。
    let poison_damage = tick_poison(state);
    if state.enemy.hp <= 0 {
        state.tell("毒发了，它没能再出手。");
        state.intent = EnemyIntent::Strike;
        state.intent = next_intent(state);
        last(state, 0.34);
        return EnemyTurnResult {
            poison_damage,
            ..default()
        };
    }

    // 冰冻与震慑都跳过行动；灼烧仍在这个回合结束时结算。
    let control = if state.statuses.frozen {
        state.statuses.frozen = false;
        Some(StatusBurstKind::Freeze)
    } else if state.statuses.stunned {
        state.statuses.stunned = false;
        Some(StatusBurstKind::Stun)
    } else {
        None
    };
    if let Some(control) = control {
        if matches!(state.encounter_kind, EncounterKind::Boss(_)) {
            state.statuses.control_immunity = 1;
        }
        state.tell(if control == StatusBurstKind::Freeze {
            "它冻得动弹不得。"
        } else {
            "它被雷震得动弹不得。"
        });
        let miasma_damage = miasma_bite(state, stats);
        let burn_damage = tick_burn(state);
        state.intent = EnemyIntent::Strike;
        state.intent = next_intent(state);
        last(state, 0.34);
        return EnemyTurnResult {
            poison_damage,
            burn_damage,
            miasma_damage,
            control: Some(control),
            ..default()
        };
    }

    if state.tactics.cancel_action(state.intent) {
        let cleared = std::mem::take(&mut state.miasma) > 0;
        state.tell(if cleared {
            "架势散了，瘴气也跟着散了。"
        } else {
            "架势散了，它这一手落了空。"
        });
        let burn_damage = tick_burn(state);
        age_control_immunity(state);
        state.intent = EnemyIntent::Strike;
        state.intent = next_intent(state);
        last(state, 0.42);
        return EnemyTurnResult {
            poison_damage,
            burn_damage,
            ..default()
        };
    }

    if let EncounterKind::Boss(boss) = state.encounter_kind
        && let Some(mut turn) = begin_boss_special_turn(
            boss,
            state,
            stats,
            dice,
            guarding,
            guard_keep,
            relic_guard,
            strong_guard,
        )
    {
        state.enemy_attacked = true;
        if guarding {
            state.tactics.successful_guard(EnemyIntent::Special);
            state.momentum = (state.momentum + 1).min(MOMENTUM_MAX);
        }
        turn.poison_damage = poison_damage;
        turn.miasma_damage = miasma_bite(state, stats);
        turn.burn_damage = tick_burn(state);
        age_control_immunity(state);
        state.intent = EnemyIntent::Strike;
        state.intent = next_intent(state);
        last(state, 0.72);
        return turn;
    }

    let intent = state.intent;
    let mut drained = 0;
    let mut healed = 0;
    let (dmg, strong) = if intent == EnemyIntent::Gather {
        // 凝气回合不攻击；首领回复消耗本战有限的再生余力。
        let requested = (state.enemy.max_hp / 12).max(3);
        healed = heal_enemy(state, requested);
        (0, false)
    } else if intent == EnemyIntent::Spread {
        state.miasma = (state.miasma + 1).min(MIASMA_MAX);
        healed = heal_enemy(state, i32::from(state.miasma) * MIASMA_FEED);
        (0, false)
    } else if !intent.strikes() {
        (0, false)
    } else {
        // no guard holds against that
        let guarding = guarding && intent != EnemyIntent::Crush;
        state.guarded = guarding;
        let (mult, strong) = match intent {
            EnemyIntent::Heavy => (HEAVY_FORCE, true),
            EnemyIntent::Crush => (CRUSH_FORCE, true),
            EnemyIntent::Drain => (0.7, false),
            EnemyIntent::Brace => (0.65, false),
            _ => (1.0, false),
        };
        state.enemy_attacked = true;
        if intent == EnemyIntent::Brace {
            state.tactics.pressure = state.tactics.pressure.saturating_sub(1);
        }
        let first_bonus = if turn_index == 0 {
            enemy_first_bonus
        } else {
            0
        };
        let raw = ((state.enemy.atk as f32 * mult) as i32 + first_bonus - stats.def
            + dice.range(-2, 4))
        .max(1);
        let camp_blocked = run_camp_guard_block(state.run_camp_tactic, raw);
        let strong_cut = if strong { strong_guard } else { 0 };
        let mut dmg = (raw - camp_blocked - relic_guard - strong_cut).max(0);
        if guarding {
            dmg = (dmg * guard_keep / 100 - state.guard_block).max(0);
        }
        if guarding && strong {
            state.tactics.successful_guard(intent);
            state.momentum = (state.momentum + 1).min(MOMENTUM_MAX);
        }
        if intent == EnemyIntent::Drain && !guarding {
            drained = 3.min(stats.mp);
        }
        (dmg, strong)
    };
    let dmg = absorb_with_shield(state, dmg);
    stats.hp -= dmg;
    stats.mp -= drained;
    if state.boss_phase2 {
        match state.encounter_kind {
            EncounterKind::Boss(BossKind::MiasmaRoot) => healed += heal_enemy(state, 6),
            EncounterKind::Boss(BossKind::DreamEclipse) if state.eclipse_heart => {
                healed += heal_enemy(state, 4);
            }
            EncounterKind::Boss(BossKind::MoonWraith) if dmg > 0 => {
                let more = 2.min(stats.mp);
                stats.mp -= more;
                drained += more;
            }
            _ => {}
        }
    }
    let miasma_damage = miasma_bite(state, stats);
    let burn_damage = tick_burn(state);
    age_control_immunity(state);
    state.intent = next_intent(state);
    let secs = match state.executing_intent {
        _ if !state.enemy_attacked => 0.34,
        EnemyIntent::Heavy => 1.10,
        EnemyIntent::Special | EnemyIntent::Drain => 0.72,
        _ => 0.92,
    };
    last(state, secs);
    EnemyTurnResult {
        attack: state.enemy_attacked.then_some(EnemyAttackResult {
            damage: dmg,
            strong,
        }),
        poison_damage,
        miasma_damage,
        burn_damage,
        control: None,
        drained,
        healed,
    }
}

/// How long the phase that just began takes.
fn last(state: &mut BattleState, secs: f32) {
    state.phase_duration = secs;
    state.timer = secs;
}

/// The haze eats at him every round, guard and ward or not. Returns what it took.
fn miasma_bite(state: &BattleState, stats: &mut PlayerStats) -> i32 {
    let bite = MIASMA_BITE * i32::from(state.miasma);
    stats.hp -= bite;
    bite
}

fn tick_poison(state: &mut BattleState) -> i32 {
    let poison = &mut state.statuses.poison;
    if poison.turns == 0 || poison.damage <= 0 || poison.stacks == 0 {
        return 0;
    }
    let raw = poison.damage * poison.stacks as i32;
    let damage = if matches!(state.encounter_kind, EncounterKind::Boss(_)) {
        raw.min((state.enemy.max_hp * 8 / 100).max(1))
    } else {
        raw
    };
    state.enemy.hp -= damage;
    poison.turns -= 1;
    if poison.turns == 0 {
        *poison = TimedDamageStatus::default();
    }
    damage
}

fn tick_burn(state: &mut BattleState) -> i32 {
    let burn = &mut state.statuses.burn;
    if burn.turns == 0 || burn.damage <= 0 {
        return 0;
    }
    let damage = burn.damage;
    state.enemy.hp -= damage;
    burn.turns -= 1;
    if burn.turns == 0 {
        *burn = TimedDamageStatus::default();
    }
    damage
}

fn age_control_immunity(state: &mut BattleState) {
    if state.statuses.control_immunity > 0 && !state.statuses.frozen {
        state.statuses.control_immunity -= 1;
    }
}

/// Boss healing cannot create an endless damage/regeneration equilibrium.
fn heal_enemy(state: &mut BattleState, requested: i32) -> i32 {
    if state.enemy.hp <= 0 {
        return 0;
    }
    let mut heal = requested
        .max(0)
        .min((state.enemy.max_hp - state.enemy.hp).max(0));
    if matches!(state.encounter_kind, EncounterKind::Boss(_)) {
        heal = heal.min(state.boss_heal_remaining.max(0));
        state.boss_heal_remaining -= heal;
    }
    state.enemy.hp += heal;
    heal
}

/// 「护」形态的护罩：先于气血抵挡伤害，返回剩余伤害。
fn absorb_with_shield(state: &mut BattleState, dmg: i32) -> i32 {
    if state.player_shield <= 0 || dmg <= 0 {
        return dmg;
    }
    let absorbed = state.player_shield.min(dmg);
    state.player_shield -= absorbed;
    dmg - absorbed
}

/// Its next move. A great blow falls only after what leads up to it; whoever is kept from that strikes plainly.
fn next_intent(state: &BattleState) -> EnemyIntent {
    let moves = &state.enemy.moves;
    let turn = state.enemy_turns as usize + moves.len();
    let (before, next) = (moves[(turn - 1) % moves.len()], moves[turn % moves.len()]);
    if next.heavy() && state.intent != before {
        EnemyIntent::Strike
    } else {
        next
    }
}

#[allow(clippy::too_many_arguments)]
fn begin_boss_special_turn(
    boss: BossKind,
    state: &mut BattleState,
    stats: &mut PlayerStats,
    dice: &mut impl Dice,
    guarding: bool,
    guard_keep: i32,
    relic_guard: i32,
    strong_guard: i32,
) -> Option<EnemyTurnResult> {
    if state.intent != EnemyIntent::Special {
        return None;
    }
    let (raw, name, mp_drain, enemy_heal) = boss_special_attack(boss, state, stats, dice);
    state.news.push(News::Called(name, Target::Enemy));
    let raw = (raw as f32 * SPECIAL_FORCE) as i32;
    let camp_blocked = run_camp_guard_block(state.run_camp_tactic, raw);
    let mut dmg = (raw - camp_blocked - relic_guard - strong_guard).max(0);
    if guarding {
        dmg = (dmg * guard_keep / 100 - state.guard_block).max(0);
    }
    let dmg = absorb_with_shield(state, dmg);
    stats.hp -= dmg;
    let drained = mp_drain.min(stats.mp);
    stats.mp -= drained;
    Some(EnemyTurnResult {
        attack: Some(EnemyAttackResult {
            damage: dmg,
            strong: true,
        }),
        drained,
        healed: heal_enemy(state, enemy_heal),
        ..default()
    })
}

/// What a sword gets back from a blade that has waited for it. Nobody dies of his own blow.
fn thrown_back(state: &BattleState, stats: &mut PlayerStats) -> i32 {
    let blow = ((state.enemy.atk as f32 * PARRY_FORCE) as i32 - stats.def).max(1);
    let before = stats.hp;
    stats.hp = (stats.hp - blow).max(1);
    before - stats.hp
}

/// 照影国师二阶段：玩家武力攻击被镜界照回两成。返回反噬的气血。
fn mirror_backlash(state: &BattleState, stats: &mut PlayerStats, dmg: i32) -> i32 {
    if dmg <= 0
        || !state.boss_phase2
        || state.encounter_kind != EncounterKind::Boss(BossKind::MirrorMinister)
    {
        return 0;
    }
    let before = stats.hp;
    stats.hp = (stats.hp - (dmg / 5).max(1)).max(1);
    before - stats.hp
}

/// Boss 二阶段变身：属性与招式的调整，返回它喊的那一句。每个 boss 的真身机制不同。
fn boss_phase2_transform(
    boss: BossKind,
    enemy: &mut EnemyInstance,
    eclipse_heart: bool,
) -> &'static str {
    use EnemyIntent::{Charge, Special, Spread};
    match boss {
        BossKind::MiasmaRoot => enemy.moves = vec![Charge, Special, Spread],
        // one after the other, without a breath between them
        BossKind::ThunderQilin | BossKind::DreamEclipse => enemy.moves = vec![Charge, Special],
        _ => {}
    }
    match boss {
        BossKind::MountainFiend => {
            enemy.atk += 3;
            "「一身饭菜味……本王今晚就拿你下饭！」"
        }
        BossKind::MoonWraith => {
            enemy.atk += 2;
            "「你不过来……那我过去。」"
        }
        BossKind::RiverDemon => {
            enemy.atk += 6;
            enemy.def = (enemy.def - 2).max(0);
            "「推船……不记得！我只记得饿！」"
        }
        BossKind::MiasmaRoot => "「吸吧，吸吧……这雾里全是我的根。」",
        BossKind::MirrorMinister => "「看看镜子里的你，剑正指着谁？」",
        BossKind::ThunderQilin => {
            enemy.atk += 3;
            "雷麟昂首长鸣，雷一道接一道落下来。"
        }
        BossKind::DreamEclipse if eclipse_heart => "「逍遥哥哥，别打了……」",
        BossKind::DreamEclipse => {
            enemy.atk += 2;
            "「收剑吧……回去，把盘子端完。」"
        }
    }
}

/// Raw damage of a boss's own blow, what it is called, the spirit it takes and the health it gives the boss.
fn boss_special_attack(
    boss: BossKind,
    state: &BattleState,
    stats: &PlayerStats,
    dice: &mut impl Dice,
) -> (i32, &'static str, i32, i32) {
    let atk = state.enemy.atk;
    match boss {
        BossKind::MountainFiend => (
            (atk + 5 - stats.def / 2 + dice.range(0, 4)).max(2),
            "碎石妖火",
            0,
            0,
        ),
        BossKind::MoonWraith => (
            (atk + 5 - stats.def / 2 + dice.range(0, 4)).max(2),
            "月影噬灵",
            3,
            0,
        ),
        BossKind::RiverDemon => (
            (atk + 7 - stats.def / 2 + dice.range(0, 5)).max(3),
            "逆浪压船",
            0,
            0,
        ),
        BossKind::MiasmaRoot => (
            (atk + 4 - stats.def / 3 + dice.range(0, 4)).max(2),
            "瘴雨藤影",
            2,
            0,
        ),
        BossKind::MirrorMinister => (
            (atk + 6 - stats.def / 2 + dice.range(0, 5)).max(3),
            "开镜反照",
            4,
            0,
        ),
        BossKind::ThunderQilin => (
            (atk + 14 - stats.def / 2 + dice.range(1, 6)).max(4),
            "雷踏九霄",
            0,
            0,
        ),
        BossKind::DreamEclipse => (
            (atk + 7 - stats.def / 2 + dice.range(0, 6)).max(4),
            "旧梦潮声",
            3,
            10,
        ),
    }
}

pub fn run_camp_guard_block(tactic: Option<RunCampTactic>, remaining_damage: i32) -> i32 {
    let block = match tactic {
        Some(RunCampTactic::Breath) => 1,
        Some(RunCampTactic::SwordGuard) => 1,
        Some(RunCampTactic::LingerWard) => 3,
        Some(RunCampTactic::SpiritFocus) | None => 0,
    };
    block.min(remaining_damage.saturating_sub(1))
}

/// Marks and dust of every blow on the frame it lands.
fn spawn_contact_impact_juice(
    mut commands: Commands,
    mut feel: ResMut<BattleFeel>,
    mut streak: ResMut<feel::BattleStreakState>,
    mut shock: ResMut<impact_post::Shock>,
    strides: Res<vfx::Strides>,
    state: Res<BattleState>,
) {
    use vfx::skills::{BLOOD, GOLD, STEEL};
    for impact in feel.take_fired_impacts() {
        let heavy = impact.weight >= feel::Weight::Heavy;
        let (at, side, paint) = match impact.target {
            Target::Enemy => {
                streak.register_hit();
                let paint = if heavy { GOLD } else { STEEL };
                (blows::Site::foe_feet(), 1.0, paint)
            }
            Target::Hero => {
                let paint = if state.guarded { STEEL } else { BLOOD };
                (blows::Site::hero_feet(), -1.0, paint)
            }
        };
        if heavy || impact.kill {
            shock.strike(
                strides.site(at),
                impact.kill || impact.weight == feel::Weight::Crit,
            );
        }
        // the haze hurts without a blow
        if impact.target == Target::Hero
            && state.phase == Phase::EnemyActing
            && !state.enemy_attacked
        {
            continue;
        }
        // spells, the ultimate and afflictions leave marks of their own
        let sword = state.phase != Phase::EnemyActing
            && !matches!(
                state.player_action,
                Some(PlayerAction::Spell | PlayerAction::Combo)
            );
        if impact.target == Target::Hero || sword || impact.kill {
            commands.spawn(blows::impact(blows::Hit {
                at,
                side,
                force: if sword || impact.target == Target::Hero {
                    impact.weight.reaction()
                } else {
                    0.5
                },
                kill: impact.kill,
                paint,
            }));
        }
    }
}

fn sync_status_vfx_state(
    state: Res<BattleState>,
    feel: Res<BattleFeel>,
    mut vfx: ResMut<StatusVfxState>,
) {
    // no affliction outlasts the blow that fells the foe
    let felled = state.enemy.hp + feel.pending_damage(Target::Enemy) <= 0;
    *vfx = if felled {
        StatusVfxState::default()
    } else {
        StatusVfxState {
            poison_stacks: state.statuses.poison.stacks,
            burn_turns: state.statuses.burn.turns,
            frozen: state.statuses.frozen,
            stunned: state.statuses.stunned,
            miasma: state.miasma,
        }
    };
}

// ---------------------------------------------------------------------------
// 二十式仙术秘卷：逐招结算与独立特效
// ---------------------------------------------------------------------------

pub fn skill_cost(id: skill::SkillId, run: &RunState) -> i32 {
    (skill::skill(id).cost + run.spell_cost_delta() + run.hex_spell_cost_delta()).max(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::roguelike::RunChapterVow;
    use crate::game::roguelike::graph::NodeKind;

    pub(super) fn foe(name: &str, max_hp: i32, atk: i32, def: i32) -> EnemyInstance {
        use EnemyIntent::{Charge, Heavy, Strike};
        EnemyInstance {
            affix: None,
            face: "hero",
            habit: "",
            moves: vec![Strike, Charge, Heavy, Strike],
            weak: [Element::Dark; 2],
            name: name.into(),
            hp: max_hp,
            max_hp,
            atk,
            def,
            gold: 0,
        }
    }

    pub(super) fn status_test_state(encounter_kind: EncounterKind) -> BattleState {
        let mut enemy = foe("试炼妖", 100, 8, 2);
        if let EncounterKind::Boss(boss) = encounter_kind {
            enemy.moves = boss_def(boss).moves.to_vec();
        }
        BattleState {
            enemy,
            encounter_kind,
            phase: Phase::PlayerActing,
            timer: 0.0,
            enemy_turns: 0,
            tactics: Tactics::new(8),
            executing_intent: EnemyIntent::Strike,
            enemy_attacked: false,
            phase_duration: 0.8,
            menu_index: 0,
            player_action: Some(PlayerAction::Spell),
            followup: 0,
            spell_contact_secs: feel::BASIC_SPELL_CONTACT_SECS,
            intent: EnemyIntent::Strike,
            guarding: false,
            guarded: false,
            guard_block: 0,
            momentum: 0,
            boss_phase2: false,
            boss_heal_remaining: 25,
            miasma: 0,
            eclipse_heart: false,
            hex_first_hit_used: false,
            skill_menu: false,
            skill_cursor: 0,
            player_shield: 0,
            statuses: EnemyStatuses::default(),
            news: Vec::new(),
            helped: Vec::new(),
            lesson: None,
            refused: 0,
            spoils: Vec::new(),
            run_camp_tactic: None,
        }
    }

    fn told(state: &BattleState) -> String {
        state
            .news
            .iter()
            .map(|news| match news {
                News::Told(line) => line.as_str(),
                News::Called(name, _) => name,
            })
            .collect()
    }

    #[test]
    fn poison_stacks_to_three_and_refreshes_duration() {
        let mut state = status_test_state(EncounterKind::Random);
        let mut rng = Rng::default();
        for _ in 0..4 {
            apply_skill_status(
                &mut state,
                SkillStatus::Poison {
                    damage: 3,
                    turns: 3,
                },
                &mut rng,
            );
        }
        assert_eq!(state.statuses.poison.damage, 3);
        assert_eq!(state.statuses.poison.stacks, 3);
        assert_eq!(state.statuses.poison.turns, 3);
    }

    #[test]
    fn lethal_poison_prevents_the_enemy_action_and_burn_tick() {
        let mut state = status_test_state(EncounterKind::Random);
        state.enemy.hp = 5;
        state.statuses.poison = TimedDamageStatus {
            damage: 5,
            turns: 2,
            stacks: 1,
        };
        state.statuses.burn = TimedDamageStatus {
            damage: 4,
            turns: 2,
            stacks: 1,
        };
        let mut stats = PlayerStats::default();
        let hp_before = stats.hp;
        let mut rng = Rng::default();

        let turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);

        assert_eq!(turn.poison_damage, 5);
        assert_eq!(turn.burn_damage, 0);
        assert!(turn.attack.is_none());
        assert_eq!(stats.hp, hp_before);
        assert!(told(&state).contains("没能再出手"));
    }

    #[test]
    fn burn_resolves_after_the_enemy_action() {
        let mut state = status_test_state(EncounterKind::Random);
        state.statuses.burn = TimedDamageStatus {
            damage: 4,
            turns: 2,
            stacks: 1,
        };
        let enemy_before = state.enemy.hp;
        let mut stats = PlayerStats::default();
        let player_before = stats.hp;
        let mut rng = Rng::default();

        let turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);

        assert!(turn.attack.is_some());
        assert!(stats.hp < player_before);
        assert_eq!(turn.burn_damage, 4);
        assert_eq!(state.enemy.hp, enemy_before - 4);
    }

    #[test]
    fn boss_gains_one_turn_of_control_immunity_after_thawing() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::MountainFiend));
        let mut stats = PlayerStats::default();
        let mut rng = Rng::default();
        // certain, although a boss halves it
        apply_skill_status(&mut state, SkillStatus::Freeze { chance: 2.0 }, &mut rng);
        assert!(state.statuses.frozen);

        let frozen_turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        assert_eq!(frozen_turn.control, Some(StatusBurstKind::Freeze));
        assert_eq!(state.statuses.control_immunity, 1);

        apply_skill_status(&mut state, SkillStatus::Freeze { chance: 2.0 }, &mut rng);
        assert!(told(&state).contains("早有防备"));
        assert!(!state.statuses.frozen);

        state.phase = Phase::PlayerActing;
        let _ = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        assert_eq!(state.statuses.control_immunity, 0);
        apply_skill_status(&mut state, SkillStatus::Freeze { chance: 2.0 }, &mut rng);
        assert!(state.statuses.frozen);
    }

    #[test]
    fn spell_turn_outlasts_the_landing_of_a_long_choreography() {
        let mut state = status_test_state(EncounterKind::Random);
        state.spell_contact_secs = vfx::contact_secs(skill::VfxStyle::Starfall);
        start_player_acting(&mut state, PlayerAction::Spell, None);
        assert!(state.phase_duration >= state.spell_contact_secs + SPELL_SETTLE_SECS);

        state.spell_contact_secs = vfx::contact_secs(skill::VfxStyle::StormChain);
        start_player_acting(&mut state, PlayerAction::Spell, None);
        assert_eq!(state.phase_duration, action_duration(PlayerAction::Spell));
    }

    /// A run past the first meeting, so Linger travels along.
    pub(super) fn run_with_linger() -> RunState {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        crate::game::roguelike::event::settle_story(
            0,
            0,
            1,
            &mut PlayerStats::default(),
            &mut run,
            &mut rng,
        );
        run.qingyuan = 0;
        run.daoxin = 0;
        run
    }

    fn trial_enemy() -> EnemyInstance {
        foe("试炼妖", 40, 1, 4)
    }

    #[test]
    fn linger_heals_only_after_joining_the_party() {
        let mut stats = PlayerStats::default();
        stats.hp = stats.max_hp - 10;
        let alone = RunState::new(&mut Rng::default());
        assert_eq!(companion_support(&alone, &mut stats), None);

        let joined = run_with_linger();
        assert_eq!(companion_support(&joined, &mut stats), Some(5));
        assert_eq!(stats.hp, stats.max_hp - 5);
    }

    #[test]
    fn linger_heals_more_with_affection_and_never_past_full_health() {
        let mut stats = PlayerStats::default();
        stats.hp = stats.max_hp - 20;
        let mut run = run_with_linger();
        run.qingyuan = 6;
        assert_eq!(companion_support(&run, &mut stats), Some(7));

        stats.hp = stats.max_hp - 3;
        assert_eq!(companion_support(&run, &mut stats), Some(3));
        assert_eq!(companion_support(&run, &mut stats), None);
    }

    #[test]
    fn spirit_witch_restores_mana_from_the_southern_chapter_on() {
        let mut stats = PlayerStats::default();
        stats.mp = stats.max_mp - 6;
        let mut run = run_with_linger();
        assert_eq!(spirit_witch_support(&run, &mut stats), None);

        run.chapter = 5;
        assert_eq!(spirit_witch_support(&run, &mut stats), Some(4));
        assert_eq!(spirit_witch_support(&run, &mut stats), Some(2));
        assert_eq!(spirit_witch_support(&run, &mut stats), None);
    }

    #[test]
    fn sword_sister_follows_up_only_after_joining_and_only_on_the_living() {
        let stats = PlayerStats::default();
        let mut rng = Rng::default();
        let mut run = run_with_linger();
        let mut enemy = trial_enemy();
        assert_eq!(
            sword_sister_followup(&run, &stats, &mut enemy, &mut rng),
            None
        );
        assert_eq!(enemy.hp, 40);

        run.chapter = 3;
        let dmg = sword_sister_followup(&run, &stats, &mut enemy, &mut rng)
            .expect("joined sword sister should follow up");
        assert!(dmg >= 2);
        assert_eq!(enemy.hp, 40 - dmg);

        enemy.hp = 0;
        assert_eq!(
            sword_sister_followup(&run, &stats, &mut enemy, &mut rng),
            None
        );
    }

    #[test]
    fn sword_sister_followup_scales_with_resolve() {
        let stats = PlayerStats::default();
        let mut run = run_with_linger();
        run.chapter = 3;
        let base =
            sword_sister_followup(&run, &stats, &mut trial_enemy(), &mut Rng::default()).unwrap();
        run.daoxin = 8;
        let resolved =
            sword_sister_followup(&run, &stats, &mut trial_enemy(), &mut Rng::default()).unwrap();
        assert_eq!(resolved, base + 2);
    }

    #[test]
    fn chapter_vow_weakens_matching_run_boss_opening() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        run.record_chapter_vow(0, RunChapterVow::Heart);
        let mut enemy = foe("赤鬼山妖", 100, 30, 6);
        let vow = apply_run_chapter_vow_to_boss(
            &run,
            EncounterKind::Boss(BossKind::MountainFiend),
            &mut enemy,
        );
        assert_eq!(vow, Some(RunChapterVow::Heart));
        assert_eq!((enemy.max_hp, enemy.atk), (100, 27));

        run.next_chapter(&mut rng);
        run.record_chapter_vow(1, RunChapterVow::Resolve);
        let mut boss = foe("月魄妖", 100, 30, 7);
        apply_run_chapter_vow_to_boss(&run, EncounterKind::Boss(BossKind::MoonWraith), &mut boss);
        assert_eq!((boss.hp, boss.max_hp, boss.atk), (92, 92, 30));

        let mut random = foe("路边妖", 100, 30, 4);
        let vow = apply_run_chapter_vow_to_boss(&run, EncounterKind::Random, &mut random);
        assert_eq!(vow, None);
        assert_eq!((random.max_hp, random.atk), (100, 30));
    }

    #[test]
    fn run_route_guidance_prepares_chapter_boss_opening() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        assert!(run.accept_route_commission(NodeKind::Story));
        assert!(run.complete_route_commission(NodeKind::Story));
        run.stage = 1;
        assert!(run.accept_route_commission(NodeKind::Event));
        assert!(run.complete_route_commission(NodeKind::Event));
        run.stage = run.stage_count() - 1;

        let mut stats = PlayerStats {
            hp: 40,
            max_hp: 100,
            mp: 3,
            max_mp: 20,
            ..Default::default()
        };
        let mut enemy = foe("赤鬼山妖", 100, 50, 6);
        assert!(apply_run_route_guidance_to_boss(
            &run,
            EncounterKind::Boss(BossKind::MountainFiend),
            &mut stats,
            &mut enemy,
        ));
        assert_eq!((enemy.hp, enemy.max_hp, enemy.atk), (100, 100, 48));
        assert_eq!((stats.hp, stats.mp), (48, 7));

        run.stage = 2;
        assert!(run.accept_route_commission(NodeKind::Rest));
        assert!(run.complete_route_commission(NodeKind::Rest));
        run.stage = run.stage_count() - 1;
        let mut stats = PlayerStats {
            hp: 40,
            max_hp: 100,
            mp: 3,
            max_mp: 20,
            ..Default::default()
        };
        let mut enemy = foe("赤鬼山妖", 100, 50, 6);
        assert!(apply_run_route_guidance_to_boss(
            &run,
            EncounterKind::Boss(BossKind::MountainFiend),
            &mut stats,
            &mut enemy,
        ));
        assert_eq!((enemy.hp, enemy.max_hp, enemy.atk), (96, 96, 46));
        assert_eq!((stats.hp, stats.mp), (52, 11));

        let mut random_enemy = foe("路边妖", 100, 50, 4);
        assert!(!apply_run_route_guidance_to_boss(
            &run,
            EncounterKind::Random,
            &mut stats,
            &mut random_enemy,
        ));
        assert_eq!((random_enemy.max_hp, random_enemy.atk), (100, 50));
    }

    #[test]
    fn every_boss_has_its_own_def() {
        for (boss, name, max_hp) in [
            (BossKind::MountainFiend, "赤鬼山妖", 126),
            (BossKind::MoonWraith, "月魄妖", 220),
            (BossKind::RiverDemon, "河魇蛟", 275),
            (BossKind::MiasmaRoot, "瘴母根", 440),
            (BossKind::MirrorMinister, "照影国师", 560),
            (BossKind::ThunderQilin, "雷麟", 600),
            (BossKind::DreamEclipse, "宿命水影", 800),
        ] {
            assert_eq!((boss_def(boss).name, boss_def(boss).max_hp), (name, max_hp));
        }
    }

    /// What it does in its first `turns` turns if nobody stops it.
    fn course(moves: &[EnemyIntent], turns: u32) -> Vec<EnemyIntent> {
        let mut state = status_test_state(EncounterKind::Random);
        state.enemy.moves = moves.to_vec();
        state.intent = moves[0];
        let mut course = vec![state.intent];
        for turn in 1..turns {
            state.enemy_turns = turn;
            state.intent = next_intent(&state);
            course.push(state.intent);
        }
        course
    }

    #[test]
    fn no_two_creatures_fight_alike() {
        let courses: Vec<_> = ENEMIES.iter().map(|foe| course(foe.moves, 12)).collect();
        for (i, one) in courses.iter().enumerate() {
            assert!(
                ENEMIES[i].habit.chars().count() <= 32,
                "{}",
                ENEMIES[i].name
            );
            // each can hurt, and none of them does nothing but wait for it
            assert!(one.iter().filter(|intent| intent.strikes()).count() >= 6);
            for (j, other) in courses.iter().enumerate().skip(i + 1) {
                assert_ne!(one, other, "{} {}", ENEMIES[i].name, ENEMIES[j].name);
            }
        }
    }

    #[test]
    fn a_great_blow_does_not_fall_when_what_leads_up_to_it_was_stopped() {
        for foe in &ENEMIES {
            for (i, intent) in foe.moves.iter().enumerate() {
                let before = foe.moves[(i + foe.moves.len() - 1) % foe.moves.len()];
                if !intent.heavy() || before == EnemyIntent::Strike {
                    continue;
                }
                let mut state = status_test_state(EncounterKind::Random);
                state.enemy.moves = foe.moves.to_vec();
                state.enemy_turns = (foe.moves.len() + i - 1) as u32;
                state.intent = before;
                state.tactics.broken = true;
                let mut stats = PlayerStats::default();
                begin_enemy_turn(&mut state, &mut stats, &mut Rng(1), 0, 0, 35, 0);
                assert_eq!(state.intent, EnemyIntent::Strike, "{}", foe.name);
            }
        }
    }

    #[test]
    fn in_the_plague_land_every_creature_breathes_haze() {
        for foe in ENEMIES {
            let mut moves = foe.moves.to_vec();
            taint(&mut moves);
            let breaths = moves.iter().filter(|m| **m == EnemyIntent::Spread);
            let expected = usize::from(
                encounter_pool(EncounterZone::PlagueVillage)
                    .iter()
                    .any(|index| ENEMIES[*index].name == foe.name),
            );
            assert!(breaths.count() >= expected, "{}", foe.name);
        }
    }

    #[test]
    fn who_has_fallen_twice_begins_ahead() {
        let ahead = [0, 1, 2, 3, 4, 9].map(|falls| familiar(falls, 200));
        assert_eq!(ahead, [0, 0, 20, 40, 60, 60]);
    }

    #[test]
    fn a_defeat_names_the_foe_and_what_helps() {
        let mut state = status_test_state(EncounterKind::Random);
        (state.enemy_attacked, state.executing_intent) = (true, EnemyIntent::Heavy);
        state.enemy.weak = [Element::Water, Element::Ice];
        let words = felled(&state);
        assert!(
            words.contains("试炼妖") && words.contains("御守"),
            "{words}"
        );
        assert!(words.ends_with("它怕水，也怕冰。"), "{words}");
        state.executing_intent = EnemyIntent::Crush;
        assert!(felled(&state).contains("别守"));
    }

    #[test]
    fn a_guard_keeps_the_spirit_but_does_not_stop_a_crushing_blow() {
        let hurt = |intent, guarding| {
            let mut state = status_test_state(EncounterKind::Random);
            (state.intent, state.guarding, state.enemy.atk) = (intent, guarding, 30);
            let mut stats = PlayerStats::default();
            let turn = begin_enemy_turn(&mut state, &mut stats, &mut Rng(3), 0, 0, 35, 0);
            (
                turn.attack.unwrap().damage,
                turn.drained,
                state.tactics.riposte,
            )
        };
        assert_eq!(hurt(EnemyIntent::Drain, false).1, 3);
        assert_eq!(hurt(EnemyIntent::Drain, true).1, 0);
        assert_eq!(
            hurt(EnemyIntent::Crush, true),
            hurt(EnemyIntent::Crush, false)
        );
        assert!(!hurt(EnemyIntent::Crush, true).2);
        assert!(hurt(EnemyIntent::Heavy, true).2);
    }

    #[test]
    fn run_camp_tactics_adjust_next_battle_numbers() {
        assert_eq!(
            run_camp_damage_bonus(Some(RunCampTactic::SwordGuard), PlayerAction::Attack),
            3
        );
        assert_eq!(
            run_camp_damage_bonus(Some(RunCampTactic::SpiritFocus), PlayerAction::Spell),
            3
        );
        assert_eq!(
            run_camp_damage_bonus(Some(RunCampTactic::LingerWard), PlayerAction::Spell),
            0
        );
        assert_eq!(run_camp_guard_block(Some(RunCampTactic::LingerWard), 9), 3);
        assert_eq!(run_camp_guard_block(Some(RunCampTactic::Breath), 1), 0);
        assert_eq!(run_camp_start_heal_amount(RunCampTactic::LingerWard), 10);
        assert_eq!(run_camp_start_mana_amount(RunCampTactic::SpiritFocus), 8);
        assert_eq!(run_camp_guard_mp_bonus(Some(RunCampTactic::SpiritFocus)), 2);
    }

    #[test]
    fn battle_gold_reward_scales_for_bosses() {
        assert_eq!(battle_gold_reward(6, false), 12);
        assert_eq!(battle_gold_reward(30, true), 70);
    }

    #[test]
    fn enemy_turn_reports_damage_for_visual_feedback() {
        let mut state = status_test_state(EncounterKind::Random);
        let mut stats = PlayerStats::default();
        let before = stats.hp;
        let mut rng = Rng::default();

        let turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        let attack = turn.attack.expect("normal strike should attack");

        assert!(attack.damage > 0);
        assert!(!attack.strong);
        assert_eq!(stats.hp, before - attack.damage);
        assert!(matches!(state.phase, Phase::EnemyActing));
        // the picture and the number say it all
        assert_eq!(told(&state), "");
    }

    #[test]
    fn advertised_boss_signature_uses_its_signature_move() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::MoonWraith));
        state.intent = EnemyIntent::Special;
        let mut stats = PlayerStats {
            mp: 10,
            ..default()
        };
        let before_hp = stats.hp;
        let mut rng = Rng::default();

        let turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        let attack = turn.attack.expect("boss special should attack");

        assert!(attack.strong);
        assert_eq!(told(&state), "月影噬灵");
        assert_eq!((turn.drained, stats.mp), (3, 7));
        assert_eq!(stats.hp, before_hp - attack.damage);
        assert_eq!(state.enemy_turns, 1);
    }

    #[test]
    fn one_lesson_at_a_time_and_each_only_once() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::MiasmaRoot));
        state.phase = Phase::Menu;
        (state.miasma, state.intent) = (2, EnemyIntent::Heavy);
        let mut app = App::new();
        app.insert_resource(state)
            .insert_resource(RunState::new(&mut Rng::default()))
            .add_systems(Update, battle_lessons);
        let mut taught = || {
            app.update();
            app.update();
            let mut state = app.world_mut().resource_mut::<BattleState>();
            state.lesson.take()
        };
        assert_eq!(taught(), Some(BattleLesson::Haze));
        assert_eq!(taught(), Some(BattleLesson::Heavy));
        assert_eq!(taught(), None);
    }

    #[test]
    fn miasma_bites_through_a_guard_until_wind_thins_it_or_the_stance_breaks() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::MiasmaRoot));
        state.boss_phase2 = true;
        state.enemy.weak = [Element::Fire, Element::Wind];
        let mut stats = PlayerStats::default();
        let mut rng = Rng::default();
        let mut turn = |state: &mut BattleState, stats: &mut PlayerStats| {
            state.guarding = true;
            begin_enemy_turn(state, stats, &mut rng, 0, 0, 35, 0).miasma_damage
        };
        for layers in 1..=2 {
            state.intent = EnemyIntent::Spread;
            let before = stats.hp;
            assert_eq!(turn(&mut state, &mut stats), layers * MIASMA_BITE);
            assert_eq!(before - stats.hp, layers * MIASMA_BITE);
        }
        for element in [Element::Ice, Element::Wind] {
            rules::strike(&mut state, 5, tactics::StrikeKind::Spell, Some(element));
        }
        assert_eq!(state.miasma, 1);
        state.tactics.broken = true;
        assert_eq!(turn(&mut state, &mut stats), 0);
        assert_eq!(state.miasma, 0);
    }

    #[test]
    fn dream_eclipse_special_heals_boss() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::DreamEclipse));
        state.enemy.hp = 60;
        state.intent = EnemyIntent::Special;
        let mut stats = PlayerStats::default();
        let mut rng = Rng::default();

        let turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        let attack = turn.attack.expect("boss special should attack");

        assert!(attack.strong);
        assert_eq!(told(&state), "旧梦潮声");
        assert_eq!((turn.healed, state.enemy.hp), (10, 70));
    }

    /// Everything that the fight can say outside of a conversation, one sentence each.
    #[test]
    fn a_boss_that_changes_says_one_short_line() {
        for boss in [
            BossKind::MountainFiend,
            BossKind::MoonWraith,
            BossKind::RiverDemon,
            BossKind::MiasmaRoot,
            BossKind::MirrorMinister,
            BossKind::ThunderQilin,
            BossKind::DreamEclipse,
        ] {
            for heart in [false, true] {
                let mut enemy = foe("妖", 100, 10, 5);
                let cry = boss_phase2_transform(boss, &mut enemy, heart);
                assert!(cry.chars().count() <= 26, "{cry}");
                assert!(!cry.contains(['【', '】', '+', '%']), "{cry}");
            }
        }
    }
}
