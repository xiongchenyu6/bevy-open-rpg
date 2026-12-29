use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
mod enemy_animation;
mod feel;
mod impact_post;
#[cfg(test)]
mod sim_tests;
mod tactics;
mod ui;
pub(crate) use feel::BattleFeel;
use feel::{Contact, Target};
pub(crate) use impact_post::BattleOpticalState;
use tactics::{EnemyStyle, StrikeKind, Tactics};

use super::animation::{self, AnimationAssets, AnimationClip, AnimationSystems, SpriteAnimation};
use super::core::{GameFont, Intent, PlayerStats, Rng};
use super::journey::{BossKind, Companion};
use super::lighting::{self, LightingAssets};
use super::motion::{self, MotionId, MotionState2d};
use super::roguelike::scene::RunSceneState;
use super::roguelike::{FightRank, RunBattleMods, RunCampTactic, RunOutcome, RunState};
use super::skill_vfx::{self, SkillVfxAssets, StatusBurstKind, StatusVfxState};
use super::state::AppState;
use super::world::Person;

const COMPANION_BATTLE_SIZE: f32 = 212.0;

const MENU: [&str; 6] = ["攻击", "御守", "仙术", "绝技", "物品", "逃跑"];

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
}

/// What the way the sides met does to the start. Returns the hero's momentum.
fn open_fight(
    opening: Opening,
    enemy: &mut EnemyInstance,
    stats: &mut PlayerStats,
    message: &mut String,
) -> u32 {
    match opening {
        Opening::Even => 0,
        Opening::Ambush => {
            let hurt = (enemy.max_hp * 12 / 100).max(1);
            enemy.hp = (enemy.hp - hurt).max(1);
            message.push_str(&format!(
                "\n【先手】趁它尚未察觉，先伤它 {hurt} 点，并攒下 1 层气势。"
            ));
            1
        }
        Opening::Caught => {
            let hurt = (stats.max_hp * 6 / 100).max(1).min(stats.hp - 1);
            stats.hp -= hurt;
            message.push_str(&format!("\n【遭袭】被它追上，先挨了一下，气血 -{hurt}。"));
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

/// The enemy as it stands on the map.
pub fn foe_person(foe: usize) -> Person {
    creature(&ENEMIES[foe])
}

pub fn boss_person(boss: BossKind) -> Person {
    creature(boss_def(boss))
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
    image: &'static str,
    /// Model in `assets/people`.
    model: &'static str,
    /// Metres from its middle to its side.
    girth: f32,
    size: f32,
    light: [f32; 4],
    /// 击败后掉落的文钱(另有固定底数)。
    gold: u32,
}

#[derive(Clone, Copy)]
struct BattleBackdrop {
    light: Color,
}

const ENEMIES: [EnemyDef; 9] = [
    EnemyDef {
        name: "碧水妖蛇",
        max_hp: 38,
        atk: 12,
        def: 3,
        image: "creatures/ai_water_serpent.png",
        model: "water_serpent",
        girth: 0.7,
        size: 210.0,
        light: [0.34, 0.74, 1.0, 0.28],
        gold: 6,
    },
    EnemyDef {
        name: "苔甲石卫",
        max_hp: 52,
        atk: 15,
        def: 5,
        image: "creatures/ai_stone_guardian.png",
        model: "stone_guardian",
        girth: 0.55,
        size: 214.0,
        light: [0.48, 1.0, 0.56, 0.24],
        gold: 9,
    },
    EnemyDef {
        name: "洞翼夜魇",
        max_hp: 46,
        atk: 18,
        def: 4,
        image: "creatures/ai_cave_bat.png",
        model: "cave_bat",
        girth: 0.45,
        size: 210.0,
        light: [0.72, 0.46, 1.0, 0.24],
        gold: 11,
    },
    EnemyDef {
        name: "火魄灯灵",
        max_hp: 36,
        atk: 20,
        def: 2,
        image: "creatures/ai_fire_wisp.png",
        model: "fire_wisp",
        girth: 0.4,
        size: 196.0,
        light: [1.0, 0.45, 0.12, 0.36],
        gold: 10,
    },
    EnemyDef {
        name: "雷羽妖鹏",
        max_hp: 58,
        atk: 21,
        def: 4,
        image: "creatures/ai_thunder_roc.png",
        model: "thunder_roc",
        girth: 0.7,
        size: 230.0,
        light: [0.45, 0.82, 1.0, 0.34],
        gold: 14,
    },
    EnemyDef {
        name: "血刃螳妖",
        max_hp: 62,
        atk: 23,
        def: 5,
        image: "creatures/ai_blood_mantis.png",
        model: "blood_mantis",
        girth: 0.5,
        size: 218.0,
        light: [1.0, 0.18, 0.14, 0.28],
        gold: 15,
    },
    EnemyDef {
        name: "影面剑魇",
        max_hp: 68,
        atk: 25,
        def: 6,
        image: "creatures/ai_shadow_swordsman.png",
        model: "shadow_swordsman",
        girth: 0.4,
        size: 226.0,
        light: [0.72, 0.56, 1.0, 0.30],
        gold: 17,
    },
    EnemyDef {
        name: "苍苔灵龟",
        max_hp: 74,
        atk: 18,
        def: 8,
        image: "creatures/ai_moss_turtle.png",
        model: "moss_turtle",
        girth: 0.8,
        size: 222.0,
        light: [0.46, 1.0, 0.62, 0.26],
        gold: 16,
    },
    EnemyDef {
        name: "莲华水魅",
        max_hp: 44,
        atk: 17,
        def: 3,
        image: "creatures/ai_lotus_spirit.png",
        model: "lotus_spirit",
        girth: 0.45,
        size: 206.0,
        light: [1.0, 0.56, 0.82, 0.30],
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
    max_hp: 112,
    atk: 23,
    def: 6,
    image: "creatures/boss_mountain_fiend.png",
    model: "mountain_fiend",
    girth: 0.75,
    size: 280.0,
    light: [1.0, 0.34, 0.16, 0.40],
    gold: 26,
};

const MOON_WRAITH_BOSS: EnemyDef = EnemyDef {
    name: "月魄妖",
    max_hp: 128,
    atk: 26,
    def: 7,
    image: "creatures/boss_moon_wraith.png",
    model: "moon_wraith",
    girth: 0.5,
    size: 286.0,
    light: [0.95, 0.55, 1.0, 0.42],
    gold: 30,
};

const RIVER_DEMON_BOSS: EnemyDef = EnemyDef {
    name: "河魇蛟",
    max_hp: 156,
    atk: 29,
    def: 8,
    image: "creatures/boss_river_demon.png",
    model: "river_demon",
    girth: 1.3,
    size: 292.0,
    light: [0.30, 0.82, 1.0, 0.46],
    gold: 41,
};

const MIASMA_ROOT_BOSS: EnemyDef = EnemyDef {
    name: "瘴母根",
    max_hp: 184,
    atk: 32,
    def: 10,
    image: "creatures/boss_miasma_root.png",
    model: "miasma_root",
    girth: 0.75,
    size: 300.0,
    light: [0.50, 0.90, 0.42, 0.44],
    gold: 52,
};

const MIRROR_MINISTER_BOSS: EnemyDef = EnemyDef {
    name: "照影国师",
    max_hp: 216,
    atk: 35,
    def: 12,
    image: "creatures/boss_mirror_minister.png",
    model: "mirror_minister",
    girth: 0.5,
    size: 290.0,
    light: [0.72, 0.62, 1.0, 0.48],
    gold: 66,
};

const THUNDER_QILIN_BOSS: EnemyDef = EnemyDef {
    name: "雷麟",
    max_hp: 252,
    atk: 39,
    def: 13,
    image: "creatures/boss_thunder_qilin.png",
    model: "thunder_qilin",
    girth: 0.9,
    size: 296.0,
    light: [0.52, 0.88, 1.0, 0.52],
    gold: 80,
};

const DREAM_ECLIPSE_BOSS: EnemyDef = EnemyDef {
    name: "宿命水影",
    max_hp: 288,
    atk: 43,
    def: 15,
    image: "creatures/boss_dream_eclipse.png",
    model: "dream_eclipse",
    girth: 0.75,
    size: 300.0,
    light: [0.46, 0.78, 1.0, 0.56],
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
enum PlayerAction {
    Attack,
    Guard,
    Spell,
    Combo,
    Item,
    Flee,
}

/// 敌人下一手的预告(杀戮尖塔式意图):回合开始就亮出来,
/// 玩家据此决定是抢输出还是御守卸力。
/// One-time contextual battle reminders, preserved throughout the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleLesson {
    Charge,
    Heavy,
    Counter,
    Break,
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
    /// 凝气:不攻击,回血并提升防御——抢输出的最佳时机。
    Gather,
    /// 摄灵:较轻的一击,但吸走灵力。
    Drain,
}

impl EnemyIntent {
    fn describe(self) -> &'static str {
        match self {
            EnemyIntent::Charge => "蓄力 · 下手强袭；现在施压可打断",
            EnemyIntent::Brace => "架甲反击 · 普攻减半；仙术可穿透",
            EnemyIntent::Special => "秘法将至 · 御守反击 / 破势打断",
            EnemyIntent::Strike => "意图:张爪欲击",
            EnemyIntent::Heavy => "重击将至 · 御守反击或击破架势",
            EnemyIntent::Gather => "凝气回息 · 恢复气血，这回合不攻击",
            EnemyIntent::Drain => "意图:虚影缠绕,欲摄灵力",
        }
    }
}

/// 气势上限:攻击/仙术各叠 1 层,满层可施展绝技·剑气爆发。
const MOMENTUM_MAX: u32 = 3;
/// 御守回合回复的灵力。
const GUARD_MP_RESTORE: i32 = 4;

struct EnemyInstance {
    name: String,
    hp: i32,
    max_hp: i32,
    atk: i32,
    def: i32,
    gold: u32,
}

#[derive(Resource)]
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
    /// Seconds from the cast to the visible landing of the spell being played.
    spell_contact_secs: f32,
    intent: EnemyIntent,
    guarding: bool,
    momentum: u32,
    /// Boss 半血后的真身阶段:变身宣言 + 专属强化机制。
    boss_phase2: bool,
    /// Finite shared pool for Gather, phase regeneration, and signature healing.
    boss_heal_remaining: i32,
    /// 终章水影的分歧:true = 以情乱心(情缘压道心的一世)。
    eclipse_heart: bool,
    /// 雷引纹:本战的玩家首次攻击已经打出。
    hex_first_hit_used: bool,
    /// 二十式仙术秘卷子菜单:打开状态与光标(页由光标推出)。
    skill_menu: bool,
    skill_cursor: usize,
    /// 「护」形态结成的护罩,先于气血抵伤。
    player_shield: i32,
    /// 中毒/灼烧/冰冻/震慑的统一状态结算。
    statuses: EnemyStatuses,
    message: String,
    run_camp_tactic: Option<RunCampTactic>,
}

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

// ---------------------------------------------------------------------------
// Components
// ---------------------------------------------------------------------------

#[derive(Component)]
struct BattleHero;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleCompanionKind {
    Linger,
    SwordSister,
    SpiritWitch,
}

impl BattleCompanionKind {
    fn to_companion(self) -> Companion {
        match self {
            Self::Linger => Companion::Linger,
            Self::SwordSister => Companion::SwordSister,
            Self::SpiritWitch => Companion::SpiritWitch,
        }
    }
}

#[derive(Component)]
struct BattleCompanion {
    kind: BattleCompanionKind,
    origin: Vec3,
    age: f32,
}

#[derive(Component)]
struct BattleEnemy;

#[derive(Component)]
struct BattleEnemyMotion {
    origin: Vec3,
    age: f32,
}

#[derive(Component)]
struct BattleEffect {
    age: f32,
    duration: f32,
    start_scale: f32,
    end_scale: f32,
    spin: f32,
    /// Authored sprite alpha, captured on the first visible frame.
    alpha: Option<f32>,
}

impl BattleEffect {
    fn new(duration: f32, start_scale: f32, end_scale: f32, spin: f32) -> Self {
        Self {
            age: 0.0,
            duration,
            start_scale,
            end_scale,
            spin,
            alpha: None,
        }
    }

    /// Stays hidden and frozen until `delay` battle-seconds have passed, so
    /// an impact appears on the contact frame instead of at the command.
    fn after(mut self, delay: f32) -> (Self, Visibility) {
        self.age = -delay;
        (self, delayed_visibility(delay))
    }
}

fn delayed_visibility(delay: f32) -> Visibility {
    if delay > 0.0 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    }
}

#[derive(Component)]
struct FloatingCombatText {
    age: f32,
    duration: f32,
    velocity: Vec2,
    gravity: f32,
    color: Color,
    /// Extra scale on the first frames; bigger for critical numbers.
    pop: f32,
}

/// One floating battle label. `delay` hides it until the visible contact.
struct FloatText {
    label: String,
    pos: Vec3,
    color: Color,
    velocity: Vec2,
    size: f32,
    delay: f32,
    pop: f32,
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
    freeze_immunity: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct EnemyTurnResult {
    attack: Option<EnemyAttackResult>,
    poison_damage: i32,
    burn_damage: i32,
    control: Option<StatusBurstKind>,
}

pub const ENEMY_POS: Vec3 = Vec3::new(300.0, 72.0, 1.0);
pub const HERO_POS: Vec3 = Vec3::new(-400.0, 52.0, 1.0);
const LINGER_POS: Vec3 = Vec3::new(HERO_POS.x + 130.0, HERO_POS.y + 8.0, 0.9);
const SWORD_SISTER_POS: Vec3 = Vec3::new(HERO_POS.x + 245.0, HERO_POS.y - 6.0, 0.92);
const SPIRIT_WITCH_POS: Vec3 = Vec3::new(HERO_POS.x + 340.0, HERO_POS.y + 16.0, 0.88);

fn spawn_battle_companion_sprite(
    commands: &mut Commands,
    anims: &AnimationAssets,
    asset_server: &AssetServer,
    companion: Companion,
    position: Vec3,
) -> Entity {
    let actor = animation::spawn_animated_sprite(
        commands,
        anims,
        AnimationClip::CompanionIdle(companion),
        position,
        Vec2::splat(COMPANION_BATTLE_SIZE),
        AppState::Battle,
    );
    let shadow_y = position.y - 88.0;
    let shadow = super::ui::contact_shadow(
        commands,
        asset_server,
        Vec3::new(position.x, shadow_y, 0.65),
        96.0,
        AppState::Battle,
    );
    commands
        .entity(shadow)
        .insert(super::ui::ShadowAnchor::grounded(
            actor,
            Vec2::new(0.0, -88.0),
            shadow_y,
        ));
    actor
}

pub struct BattlePlugin;

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(impact_post::BattleImpactPostPlugin)
            .init_resource::<BattleAutomationView>()
            .init_resource::<BattleFeel>()
            .init_resource::<feel::BattleStreakState>()
            .insert_resource(feel::BattleLanguage::detect_runtime())
            .add_systems(OnEnter(AppState::Battle), (feel::reset, spawn_battle))
            .add_systems(
                OnExit(AppState::Battle),
                (feel::reset, feel::clear_sprite_hit_flashes),
            )
            .add_systems(
                Update,
                (
                    ui::menu_pointer_input,
                    feel::advance,
                    battle_input,
                    battle_tick,
                    feel::observe,
                    spawn_contact_impact_juice,
                    sync_status_vfx_state,
                    update_tactical_feedback,
                    update_battle_animations,
                    feel::tick_sprite_hit_flashes,
                    update_battle_effects,
                    animate_battle_rain,
                    update_floating_combat_text,
                    feel::shake_camera,
                    battle_lessons,
                    ui::update,
                    ui::update_sensory_hud,
                    sync_battle_automation_view,
                )
                    .chain()
                    .before(AnimationSystems)
                    .run_if(in_state(AppState::Battle)),
            );
    }
}

// ---------------------------------------------------------------------------
// Setup
// ---------------------------------------------------------------------------

fn spawn_battle(
    mut commands: Commands,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
    font: Res<GameFont>,
    asset_server: Res<AssetServer>,
    lights: Res<LightingAssets>,
    anims: Res<AnimationAssets>,
    mut rng: ResMut<Rng>,
    mut stats: ResMut<PlayerStats>,
    mut vfx_status: ResMut<StatusVfxState>,
    encounter: Option<Res<PendingEncounter>>,
    mut run: ResMut<RunState>,
    mods: Option<Res<RunBattleMods>>,
) {
    *vfx_status = StatusVfxState::default();
    let zone = encounter
        .as_ref()
        .map(|encounter| encounter.zone)
        .unwrap_or(EncounterZone::Village);
    let kind = encounter
        .as_ref()
        .map(|encounter| encounter.kind)
        .unwrap_or(EncounterKind::Random);
    let teaching_opening = matches!(kind, EncounterKind::Random)
        && run.fights_won == 0
        && !run.battle_lessons_seen.contains(&BattleLesson::Charge);
    let opening = encounter
        .as_ref()
        .map(|encounter| encounter.opening)
        .unwrap_or_default();
    let def = match kind {
        EncounterKind::Random => &ENEMIES[encounter.as_ref().map_or(0, |encounter| encounter.foe)],
        EncounterKind::Boss(boss) => boss_def(boss),
    };
    let mut enemy = scaled_enemy(def, mods.as_deref(), &mut rng);

    let run_camp_tactic = run.take_camp_tactic();
    let mut message = format!("一只 {} 拦住了去路！", enemy.name);
    apply_run_chapter_vow_to_boss(&run, kind, &mut enemy, &mut message);
    apply_run_route_guidance_to_boss(&run, kind, &mut stats, &mut enemy, &mut message);

    let momentum = open_fight(opening, &mut enemy, &mut stats, &mut message);

    // Relic effects that trigger at battle start.
    let strike = run.opening_strike();
    if strike > 0 {
        enemy.hp = (enemy.hp - strike).max(1);
        message.push_str(&format!(
            "\n【雷泽鼓】开战惊雷落下,敌人受了 {strike} 点伤！"
        ));
    }
    let debuff = run.enemy_atk_debuff();
    if debuff > 0 {
        enemy.atk = (enemy.atk - debuff).max(1);
        message.push_str(&format!("\n【阴阳镜】镜光一晃,敌人攻势弱了 {debuff} 分。"));
    }
    let start_heal = run.battle_start_heal();
    if start_heal > 0 && stats.hp < stats.max_hp {
        let healed = start_heal.min(stats.max_hp - stats.hp);
        stats.hp += healed;
        message.push_str(&format!("\n【息壤袋】土息养身,回复 {healed} 点气血。"));
    }
    let shield = run.bond_shield();
    if shield > 0 && stats.hp < stats.max_hp {
        let healed = shield.min(stats.max_hp - stats.hp);
        stats.hp += healed;
        message.push_str(&format!(
            "\n【情缘·灵息罩】灵儿抢先布下灵息,回复 {healed} 点气血。"
        ));
    }
    let tithe_mp = run.hex_battle_start_mp_loss();
    if tithe_mp > 0 {
        stats.mp = (stats.mp - tithe_mp).max(0);
        message.push_str(&format!("\n【血偿纹】妖血索价,先失 {tithe_mp} 点灵力。"));
    }
    if let Some(tactic) = run_camp_tactic {
        message.push_str(&format!(
            "\n【营策】{}生效：{}",
            tactic.name(),
            tactic.battle_line()
        ));
        if let Some(healed) = apply_run_camp_start_heal(tactic, &mut stats) {
            message.push_str(&format!("\n【营策】火边余息护身,回复 {healed} 点气血。"));
        }
        if let Some(restored) = apply_run_camp_start_mana(tactic, &mut stats) {
            message.push_str(&format!("\n【营策】灵纹回稳,回复 {restored} 点灵力。"));
        }
    }

    let boss_heal_budget = if matches!(kind, EncounterKind::Boss(_)) {
        enemy.max_hp / 4
    } else {
        0
    };
    commands.insert_resource(BattleState {
        message,
        enemy,
        encounter_kind: kind,
        phase: Phase::Menu,
        timer: 0.0,
        enemy_turns: 0,
        tactics: Tactics::new(enemy_style(def), matches!(kind, EncounterKind::Boss(_))),
        executing_intent: EnemyIntent::Strike,
        enemy_attacked: false,
        phase_duration: 0.8,
        menu_index: 0,
        player_action: None,
        spell_contact_secs: feel::BASIC_SPELL_CONTACT_SECS,
        intent: if teaching_opening {
            EnemyIntent::Charge
        } else {
            initial_intent(def, kind)
        },
        guarding: false,
        boss_phase2: false,
        boss_heal_remaining: boss_heal_budget,
        eclipse_heart: false,
        hex_first_hit_used: false,
        skill_menu: false,
        skill_cursor: 0,
        player_shield: 0,
        statuses: EnemyStatuses::default(),
        momentum,
        run_camp_tactic,
    });

    let rainy_night = (run.chapter == 0 && run.stage <= 1)
        || run.chapter == 3
        || zone == EncounterZone::PlagueVillage;
    spawn_battle_backdrop(&mut commands, &asset_server, &lights, zone, rainy_night);

    // A single painted body keeps edges intact during breathing and recoil.
    lighting::spawn_light(
        &mut commands,
        &lights,
        Vec3::new(ENEMY_POS.x, ENEMY_POS.y - 2.0, 0.5),
        360.0,
        Color::srgba(def.light[0], def.light[1], def.light[2], def.light[3]),
        AppState::Battle,
    );
    let authored_sprite = enemy_animation::sprite_for(def, &asset_server, &mut atlas_layouts);
    let animated = authored_sprite.is_some();
    let mut sprite = authored_sprite.unwrap_or_else(|| Sprite {
        image: asset_server.load(enemy_primary_image(def)),
        custom_size: Some(Vec2::splat(enemy_primary_size(def))),
        ..default()
    });
    sprite.color = enemy_primary_color(Phase::Menu, feel::Pose::REST);
    let enemy_initial_motion = if matches!(kind, EncounterKind::Boss(_)) {
        MotionId::BossEntranceRoar
    } else {
        MotionId::IdleCombat
    };
    let mut enemy_motion = MotionState2d::new(enemy_initial_motion, -1.0);
    enemy_motion.set_base(MotionId::IdleCombat);
    let enemy_entity = commands
        .spawn((
            BattleEnemy,
            sprite,
            BattleEnemyMotion {
                origin: ENEMY_POS,
                age: rng.range(0, 100) as f32 * 0.07,
            },
            enemy_motion,
            Transform::from_translation(ENEMY_POS),
            DespawnOnExit(AppState::Battle),
        ))
        .id();
    if animated {
        commands
            .entity(enemy_entity)
            .insert(enemy_animation::EnemyAtlas);
    }

    // Player sprite
    lighting::spawn_light(
        &mut commands,
        &lights,
        Vec3::new(HERO_POS.x, HERO_POS.y, 0.5),
        300.0,
        Color::srgba(1.0, 0.84, 0.44, 0.26),
        AppState::Battle,
    );
    let hero = animation::spawn_animated_sprite(
        &mut commands,
        &anims,
        AnimationClip::HeroIdle,
        HERO_POS,
        Vec2::splat(220.0),
        AppState::Battle,
    );
    commands
        .entity(hero)
        .insert((BattleHero, MotionState2d::new(MotionId::IdleCombat, 1.0)));
    let hero_ground_y = HERO_POS.y - 92.0;
    let shadow = super::ui::contact_shadow(
        &mut commands,
        &asset_server,
        Vec3::new(HERO_POS.x, hero_ground_y, 0.65),
        104.0,
        AppState::Battle,
    );
    commands
        .entity(shadow)
        .insert(super::ui::ShadowAnchor::grounded(
            hero,
            Vec2::new(0.0, -92.0),
            hero_ground_y,
        ));
    let enemy_ground_y = ENEMY_POS.y - def.size * 0.40;
    let enemy_shadow = super::ui::contact_shadow(
        &mut commands,
        &asset_server,
        Vec3::new(ENEMY_POS.x, enemy_ground_y, 0.65),
        def.size * 0.58,
        AppState::Battle,
    );
    commands
        .entity(enemy_shadow)
        .insert(super::ui::ShadowAnchor::grounded(
            enemy_entity,
            Vec2::new(0.0, -def.size * 0.40),
            enemy_ground_y,
        ));

    let party = run.party_companions();
    if party.contains(&Companion::Linger) {
        lighting::spawn_light(
            &mut commands,
            &lights,
            Vec3::new(LINGER_POS.x, LINGER_POS.y, 0.5),
            250.0,
            Color::srgba(0.72, 0.92, 1.0, 0.24),
            AppState::Battle,
        );
        let companion = spawn_battle_companion_sprite(
            &mut commands,
            &anims,
            &asset_server,
            Companion::Linger,
            LINGER_POS,
        );
        commands.entity(companion).insert((
            BattleCompanion {
                kind: BattleCompanionKind::Linger,
                origin: LINGER_POS,
                age: 0.0,
            },
            MotionState2d::new(MotionId::IdleCombat, 1.0),
        ));
    }

    if party.contains(&Companion::SwordSister) {
        lighting::spawn_light(
            &mut commands,
            &lights,
            Vec3::new(SWORD_SISTER_POS.x, SWORD_SISTER_POS.y, 0.5),
            250.0,
            Color::srgba(1.0, 0.58, 0.36, 0.24),
            AppState::Battle,
        );
        let companion = spawn_battle_companion_sprite(
            &mut commands,
            &anims,
            &asset_server,
            Companion::SwordSister,
            SWORD_SISTER_POS,
        );
        commands.entity(companion).insert((
            BattleCompanion {
                kind: BattleCompanionKind::SwordSister,
                origin: SWORD_SISTER_POS,
                age: 0.0,
            },
            MotionState2d::new(MotionId::IdleCombat, 1.0),
        ));
    }

    if party.contains(&Companion::SpiritWitch) {
        lighting::spawn_light(
            &mut commands,
            &lights,
            Vec3::new(SPIRIT_WITCH_POS.x, SPIRIT_WITCH_POS.y, 0.5),
            255.0,
            Color::srgba(0.48, 1.0, 0.62, 0.23),
            AppState::Battle,
        );
        let companion = spawn_battle_companion_sprite(
            &mut commands,
            &anims,
            &asset_server,
            Companion::SpiritWitch,
            SPIRIT_WITCH_POS,
        );
        commands.entity(companion).insert((
            BattleCompanion {
                kind: BattleCompanionKind::SpiritWitch,
                origin: SPIRIT_WITCH_POS,
                age: 0.0,
            },
            MotionState2d::new(MotionId::IdleCombat, 1.0),
        ));
    }

    ui::spawn(&mut commands, &font, &asset_server);
}

fn apply_run_chapter_vow_to_boss(
    run: &RunState,
    kind: EncounterKind,
    enemy: &mut EnemyInstance,
    message: &mut String,
) {
    if !matches!(kind, EncounterKind::Boss(_)) {
        return;
    }
    let Some(vow) = run.current_chapter_vow() else {
        return;
    };
    let hp_mul = vow.boss_hp_multiplier();
    let atk_mul = vow.boss_atk_multiplier();
    if hp_mul < 1.0 {
        enemy.max_hp = ((enemy.max_hp as f32 * hp_mul).round() as i32).max(1);
        enemy.hp = enemy.hp.min(enemy.max_hp);
    }
    if atk_mul < 1.0 {
        enemy.atk = ((enemy.atk as f32 * atk_mul).round() as i32).max(1);
    }
    message.push_str(&format!("\n【本卷誓记·{}】{}", vow.name(), vow.boss_line()));
}

fn apply_run_route_guidance_to_boss(
    run: &RunState,
    kind: EncounterKind,
    stats: &mut PlayerStats,
    enemy: &mut EnemyInstance,
    message: &mut String,
) {
    if !matches!(kind, EncounterKind::Boss(_)) {
        return;
    }
    if run.route_boss_preparation_rank() == 0 {
        return;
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
    let heal = if hp_pct > 0 && stats.hp < stats.max_hp {
        let amount = (stats.max_hp * hp_pct / 100).max(1);
        let healed = amount.min(stats.max_hp - stats.hp);
        stats.hp += healed;
        healed
    } else {
        0
    };
    let restored = if mp > 0 && stats.mp < stats.max_mp {
        let restored = mp.min(stats.max_mp - stats.mp);
        stats.mp += restored;
        restored
    } else {
        0
    };

    let mut line = format!(
        "\n【本卷路人照应·{}】{}",
        run.route_boss_preparation_label(),
        run.route_boss_preparation_summary()
    );
    if heal > 0 || restored > 0 {
        line.push_str(&format!("；开战前补给 气血 +{heal} 灵力 +{restored}。"));
    } else {
        line.push('。');
    }
    message.push_str(&line);
}

fn encounter_pool(zone: EncounterZone) -> &'static [usize] {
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

#[derive(Component)]
struct BattleRainStreak {
    speed: f32,
}

fn spawn_battle_backdrop(
    commands: &mut Commands,
    asset_server: &AssetServer,
    lights: &LightingAssets,
    zone: EncounterZone,
    rainy_night: bool,
) {
    let backdrop = battle_backdrop(zone);
    let tint = if rainy_night {
        Color::srgb(0.42, 0.50, 0.70)
    } else {
        Color::WHITE
    };
    commands.spawn((
        Sprite {
            image: asset_server.load(battle_background_path(zone)),
            color: tint,
            custom_size: Some(Vec2::new(1280.0, 720.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -3.0),
        DespawnOnExit(AppState::Battle),
    ));
    lighting::spawn_light(
        commands,
        lights,
        Vec3::new(-100.0, 60.0, -1.8),
        720.0,
        if rainy_night {
            Color::srgba(0.36, 0.56, 0.94, 0.24)
        } else {
            backdrop.light
        },
        AppState::Battle,
    );
    if rainy_night {
        // Warm glow on the village roadside lantern & falling night rain streaks
        lighting::spawn_light(
            commands,
            lights,
            Vec3::new(560.0, 148.0, -1.6),
            310.0,
            Color::srgba(1.0, 0.68, 0.26, 0.34),
            AppState::Battle,
        );
        let rain_img = asset_server.load("effects/rain-streak.png");
        for i in 0..32 {
            let x = -620.0 + (i as f32 * 137.0).rem_euclid(1240.0);
            let y = -340.0 + (i as f32 * 89.0).rem_euclid(680.0);
            commands.spawn((
                BattleRainStreak {
                    speed: 520.0 + (i % 5) as f32 * 48.0,
                },
                Sprite {
                    image: rain_img.clone(),
                    color: Color::srgba(0.76, 0.86, 1.0, 0.28 + (i % 3) as f32 * 0.06),
                    custom_size: Some(Vec2::new(3.0, 44.0 + (i % 4) as f32 * 10.0)),
                    ..default()
                },
                Transform::from_xyz(x, y, 3.2).with_rotation(Quat::from_rotation_z(-0.24)),
                DespawnOnExit(AppState::Battle),
            ));
        }
    }
}

fn animate_battle_rain(time: Res<Time>, mut rain: Query<(&BattleRainStreak, &mut Transform)>) {
    let dt = time.delta_secs();
    for (drop, mut tf) in &mut rain {
        tf.translation.x -= drop.speed * 0.24 * dt;
        tf.translation.y -= drop.speed * dt;
        if tf.translation.y < -390.0 {
            tf.translation.y += 780.0;
        }
        if tf.translation.x < -660.0 {
            tf.translation.x += 1320.0;
        }
    }
}

fn battle_background_path(zone: EncounterZone) -> &'static str {
    match zone {
        EncounterZone::Village => "backgrounds/battle-village.png",
        EncounterZone::Bamboo => "backgrounds/battle-bamboo.png",
        EncounterZone::Cave => "backgrounds/battle-cave.png",
        EncounterZone::RiverTown => "backgrounds/battle-river.png",
        EncounterZone::PlagueVillage => "backgrounds/battle-plague.png",
        EncounterZone::Capital => "backgrounds/battle-capital.png",
        EncounterZone::SouthernRoad => "backgrounds/battle-southern.png",
        EncounterZone::FinalSanctum => "backgrounds/battle-dream.png",
    }
}

/// Shared encounter construction: renderer and simulations use identical scaling/affixes.
fn scaled_enemy(def: &EnemyDef, mods: Option<&RunBattleMods>, rng: &mut Rng) -> EnemyInstance {
    let mut enemy = EnemyInstance {
        name: def.name.into(),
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
            let affix = match rng.range(0, 2) {
                0 => {
                    enemy.atk = (enemy.atk as f32 * 1.25).round() as i32;
                    "狂暴"
                }
                1 => {
                    enemy.def += 3;
                    "坚鳞"
                }
                _ => {
                    enemy.max_hp = (enemy.max_hp as f32 * 1.25).round() as i32;
                    enemy.hp = enemy.max_hp;
                    "嗜血"
                }
            };
            enemy.name = format!("精英 · {affix} · {}", enemy.name);
        }
    }

    enemy
}

fn enemy_style(def: &EnemyDef) -> EnemyStyle {
    match def.image {
        "creatures/ai_stone_guardian.png" | "creatures/ai_moss_turtle.png" => EnemyStyle::Armored,
        "creatures/ai_cave_bat.png" | "creatures/ai_shadow_swordsman.png" => EnemyStyle::Trickster,
        "creatures/ai_fire_wisp.png"
        | "creatures/ai_lotus_spirit.png"
        | "creatures/ai_water_serpent.png" => EnemyStyle::Spirit,
        _ => EnemyStyle::Assault,
    }
}

fn initial_intent(def: &EnemyDef, kind: EncounterKind) -> EnemyIntent {
    if matches!(kind, EncounterKind::Boss(_)) {
        EnemyIntent::Charge
    } else {
        enemy_style(def).intent(0)
    }
}

fn tactical_damage(state: &mut BattleState, damage: i32, kind: StrikeKind) -> i32 {
    state.tactics.hit(damage, kind, state.intent).damage
}

fn battle_backdrop(zone: EncounterZone) -> BattleBackdrop {
    match zone {
        EncounterZone::Village => BattleBackdrop {
            light: Color::srgba(0.82, 0.96, 0.54, 0.20),
        },
        EncounterZone::Bamboo => BattleBackdrop {
            light: Color::srgba(0.54, 1.0, 0.52, 0.22),
        },
        EncounterZone::Cave => BattleBackdrop {
            light: Color::srgba(0.52, 0.72, 1.0, 0.28),
        },
        EncounterZone::RiverTown => BattleBackdrop {
            light: Color::srgba(0.42, 0.82, 1.0, 0.26),
        },
        EncounterZone::PlagueVillage => BattleBackdrop {
            light: Color::srgba(0.62, 0.96, 0.42, 0.22),
        },
        EncounterZone::Capital => BattleBackdrop {
            light: Color::srgba(0.64, 0.72, 1.0, 0.24),
        },
        EncounterZone::SouthernRoad => BattleBackdrop {
            light: Color::srgba(0.72, 1.0, 0.48, 0.24),
        },
        EncounterZone::FinalSanctum => BattleBackdrop {
            light: Color::srgba(0.52, 0.68, 1.0, 0.32),
        },
    }
}

// ---------------------------------------------------------------------------
// Input (player's turn only)
// ---------------------------------------------------------------------------

fn battle_input(
    mut commands: Commands,
    intent: Res<Intent>,
    font: Res<GameFont>,
    anims: Res<AnimationAssets>,
    lights: Res<LightingAssets>,
    vfx_assets: Res<SkillVfxAssets>,
    mut color_materials: ResMut<Assets<ColorMaterial>>,
    mut state: ResMut<BattleState>,
    mut stats: ResMut<PlayerStats>,
    mut rng: ResMut<Rng>,
    run: Res<RunState>,
) {
    if state.phase != Phase::Menu {
        return;
    }

    // 二十式仙术秘卷子菜单:2列×3行空间导航(↑↓按列走,←→跨列切)且保持全槽可达。
    if state.skill_menu {
        let skills = &run.skills;
        let total = skills.len() + 1; // 末位是「返回」
        if intent.left || intent.right {
            let page = if state.skill_cursor < skills.len() {
                state.skill_cursor / 5
            } else {
                skills.len().saturating_sub(1) / 5
            };
            let slot = if state.skill_cursor >= skills.len() {
                5
            } else {
                state.skill_cursor % 5
            };
            let peer_slot = (slot + 3) % 6;
            let candidate = if peer_slot == 5 {
                skills.len()
            } else {
                page * 5 + peer_slot
            };
            state.skill_cursor = if candidate < skills.len() || peer_slot == 5 {
                candidate
            } else {
                skills.len()
            };
        }
        if intent.up {
            state.skill_cursor = (state.skill_cursor + total - 1) % total;
        }
        if intent.down {
            state.skill_cursor = (state.skill_cursor + 1) % total;
        }
        if intent.cancel {
            state.skill_menu = false;
            return;
        }
        if !intent.confirm {
            return;
        }
        if state.skill_cursor >= skills.len() {
            state.skill_menu = false;
            return;
        }
        let id = skills[state.skill_cursor];
        let cast = cast_skill(
            &mut commands,
            &font,
            &lights,
            &vfx_assets,
            &mut color_materials,
            &mut state,
            &mut stats,
            &run,
            &mut rng,
            id,
        );
        // 灵力不足也退回主菜单,不困在技谱里。
        state.skill_menu = false;
        if cast {
            start_player_acting(&mut state, PlayerAction::Spell);
        }
        return;
    }

    let relic_attack = run.attack_bonus();
    let relic_spell = run.spell_bonus();
    let relic_potion = run.potion_bonus();
    let relic_flee = run.flee_always();
    let hunter_mul = run.hunter_multiplier(run.current_fight.unwrap_or(FightRank::Normal));
    let run_camp_tactic = state.run_camp_tactic;

    // 2×3 列优先网格(左列 0/1/2,右列 3/4/5):←→横向切对列,↑↓沿列上下走并顺滑衔接全部6格。
    if intent.left || intent.right {
        state.menu_index = (state.menu_index + 3) % MENU.len();
    }
    if intent.up {
        state.menu_index = (state.menu_index + MENU.len() - 1) % MENU.len();
    }
    if intent.down {
        state.menu_index = (state.menu_index + 1) % MENU.len();
    }

    if !intent.confirm {
        return;
    }

    match state.menu_index {
        0 => {
            // 攻击
            let hex_atk = run.hex_atk_delta(stats.hp, stats.max_hp);
            let base = (stats.atk + hex_atk - state.enemy.def + rng.range(-2, 3)).max(1);
            let run_camp_damage = run_camp_damage_bonus(run_camp_tactic, PlayerAction::Attack);
            let first_mul = if !state.hex_first_hit_used {
                run.hex_first_strike_mul()
            } else {
                1.0
            };
            state.hex_first_hit_used = true;
            let dmg = (((base + run_camp_damage + relic_attack) as f32) * hunter_mul * first_mul)
                .round() as i32;
            let heavy_slash =
                state.tactics.riposte || state.tactics.broken || state.tactics.exposed;
            let dmg = tactical_damage(&mut state, dmg, StrikeKind::Sword);
            state.enemy.hp -= dmg;
            state.message = format!(
                "李逍遥 挥剑而上，对 {} 造成 {} 点伤害！",
                state.enemy.name, dmg
            );
            if first_mul > 1.0 {
                state.message.push_str("\n【雷引纹】首击引雷,伤害加半!");
            }
            if relic_attack > 0 {
                state
                    .message
                    .push_str(&format!("\n【青锋剑穗】剑势更利,伤害 +{relic_attack}。"));
            }
            append_run_camp_damage_line(&mut state.message, run_camp_tactic, run_camp_damage);
            if let Some(line) = mirror_backlash(&state, &mut stats, dmg) {
                state.message.push_str(&line);
            }
            let contact = Contact::of(&state, PlayerAction::Attack);
            skill_vfx::spawn_melee_vfx(
                &mut commands,
                &vfx_assets,
                &lights,
                ENEMY_POS,
                contact.delay,
                heavy_slash,
            );
            spawn_weapon_hit(&mut commands, &anims, &lights, ENEMY_POS, contact.delay);
            spawn_damage_text(
                &mut commands,
                &font,
                ENEMY_POS + Vec3::new(96.0, 72.0, 0.0),
                dmg,
                contact,
            );
            if let Some(extra) = sword_sister_followup(&run, &stats, &mut state.enemy, &mut rng) {
                state
                    .message
                    .push_str(&format!("\n林月衡 补上一剑，追加 {extra} 点伤害！"));
                let followup = contact.followup();
                spawn_sword_sister_followup(&mut commands, &anims, &lights, followup.delay);
                spawn_damage_text(
                    &mut commands,
                    &font,
                    ENEMY_POS + Vec3::new(144.0, 46.0, 0.0),
                    extra,
                    followup,
                );
            }
            state.momentum = (state.momentum + 1).min(MOMENTUM_MAX);
            start_player_acting(&mut state, PlayerAction::Attack);
        }
        1 => {
            // 御守:本回合卸去大半来势,顺势回灵。
            state.guarding = true;
            let restore = run.guard_mp_restore();
            let run_camp_restore = run_camp_guard_mp_bonus(run_camp_tactic);
            let hex_mp = run.hex_guard_mp_delta();
            let total_restore = (restore + run_camp_restore + hex_mp).max(0);
            let before_mp = stats.mp;
            stats.mp = (stats.mp + total_restore).min(stats.max_mp);
            let restored = stats.mp - before_mp;
            if run.hex_guard_momentum() {
                state.momentum = (state.momentum + 1).min(MOMENTUM_MAX);
            }
            state.message = format!("李逍遥 剑交左手,凝神御守——气随息回,恢复 {restored} 点灵力。");
            if restore > GUARD_MP_RESTORE {
                state
                    .message
                    .push_str("\n【道心·御守精进】身形如渊渟岳峙。");
            }
            if run_camp_restore > 0 {
                state.message.push_str(&format!(
                    "\n【营策】{}加持御守；本次实际恢复 {restored} 点灵力。",
                    run_camp_tactic.map(RunCampTactic::name).unwrap_or("凝灵")
                ));
            }
            start_player_acting(&mut state, PlayerAction::Guard);
            skill_vfx::spawn_guard_vfx(&mut commands, &vfx_assets, &lights, HERO_POS);
            spawn_guard_halo(&mut commands, &lights);
        }
        2 => {
            // 仙术:展开已习得的秘卷。
            state.skill_menu = true;
            state.skill_cursor = 0;
        }
        3 => {
            // 绝技·剑气爆发:气势够层时的一锤定音(妖契纹只需 2 层)。
            let burst_need = run.hex_burst_cost();
            if state.momentum < burst_need {
                state.message = format!(
                    "气势未足({}/{burst_need})——连续攻击或施术蓄满气势,方可施展绝技。",
                    state.momentum
                );
            } else {
                let base = (stats.atk * 2 - state.enemy.def + rng.range(2, 9)).max(3);
                let burst_mul = run.resolve_burst_mul();
                let run_camp_damage = run_camp_damage_bonus(run_camp_tactic, PlayerAction::Combo);
                let dmg = (((base + relic_attack + relic_spell + run_camp_damage) as f32)
                    * hunter_mul
                    * burst_mul)
                    .round() as i32;
                let dmg = tactical_damage(&mut state, dmg, StrikeKind::Burst);
                state.enemy.hp -= dmg;
                state.momentum = 0;
                state.message =
                    format!("李逍遥 气势鼎盛,施展绝技·剑气爆发!剑光如潮水倾泻,造成 {dmg} 点伤害!");
                if burst_mul > 1.0 {
                    state.message.push_str("\n【道心·剑意如磐】绝技威力更盛!");
                }
                append_run_camp_damage_line(&mut state.message, run_camp_tactic, run_camp_damage);
                let self_hurt = run.hex_burst_self_hurt();
                if self_hurt > 0 {
                    stats.hp = (stats.hp - self_hurt).max(1);
                    state
                        .message
                        .push_str(&format!("\n【妖契纹】剑气反啮,自伤 {self_hurt} 点。"));
                }
                if let Some(line) = mirror_backlash(&state, &mut stats, dmg) {
                    state.message.push_str(&line);
                }
                let contact = Contact::of(&state, PlayerAction::Combo);
                skill_vfx::spawn_ultimate_burst_vfx(
                    &mut commands,
                    &vfx_assets,
                    &lights,
                    HERO_POS,
                    ENEMY_POS,
                    contact.delay,
                );
                spawn_combo_impact(&mut commands, &anims, &lights, contact.delay);
                spawn_damage_text(
                    &mut commands,
                    &font,
                    ENEMY_POS + Vec3::new(118.0, 84.0, 0.0),
                    dmg,
                    contact,
                );
                start_player_acting(&mut state, PlayerAction::Combo);
            }
        }
        4 => {
            // 物品：药水
            if stats.potions == 0 {
                state.message = "药水已经用完了！".into();
            } else {
                stats.potions -= 1;
                let before = stats.hp;
                let hex_potion = run.hex_potion_delta();
                stats.hp = (stats.hp
                    + (PlayerStats::POTION_HEAL + relic_potion + hex_potion).max(5))
                .min(stats.max_hp);
                let healed = stats.hp - before;
                state.message = format!("李逍遥 饮下药水，恢复了 {} 点气血。", healed);
                spawn_heal_text(
                    &mut commands,
                    &font,
                    HERO_POS + Vec3::new(10.0, 100.0, 0.0),
                    healed,
                );
                start_player_acting(&mut state, PlayerAction::Item);
            }
        }
        _ => {
            // 逃跑(首领战避无可避)
            if run.current_fight == Some(FightRank::Boss) {
                state.message = "此战避无可避——首领拦住了所有退路！".into();
                return;
            }
            if relic_flee || rng.chance(0.5) {
                state.message = if relic_flee {
                    "【云袖】袖里乾坤一转，李逍遥 从容抽身而去。".into()
                } else {
                    "李逍遥 觑得空隙，抽身逃走了……".into()
                };
                state.phase = Phase::Fled;
                state.timer = 1.4;
                state.player_action = Some(PlayerAction::Flee);
            } else {
                state.message = "逃跑失败，妖兽紧追不舍！".into();
                start_player_acting(&mut state, PlayerAction::Flee);
            }
        }
    }
}

fn battle_lessons(mut state: ResMut<BattleState>, mut run: ResMut<RunState>) {
    if state.phase != Phase::Menu {
        return;
    }
    let lesson = if state.tactics.riposte {
        Some((
            BattleLesson::Counter,
            "反击已就绪：现在攻击，伤害 +50%；调息或吃药会放弃机会。",
        ))
    } else if state.tactics.exposed {
        Some((
            BattleLesson::Break,
            "架势已破：下一次进攻伤害 +50%，抓住这次追击。",
        ))
    } else if matches!(state.intent, EnemyIntent::Heavy | EnemyIntent::Special) {
        Some((BattleLesson::Heavy, "重击将至：选择御守可卸力并准备反击。"))
    } else if state.intent == EnemyIntent::Charge {
        Some((
            BattleLesson::Charge,
            "敌人正在蓄力：这一回合不会攻击，可以挥剑施压；下一回合留意御守。",
        ))
    } else {
        None
    };
    if let Some((lesson, line)) = lesson {
        if !run.battle_lessons_seen.contains(&lesson) {
            run.battle_lessons_seen.push(lesson);
            state.message.push_str(&format!("\n【战斗提示】{line}"));
        }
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
        enemy_heavy_intent: matches!(state.intent, EnemyIntent::Heavy | EnemyIntent::Special),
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

fn action_duration(action: PlayerAction) -> f32 {
    match action {
        PlayerAction::Attack => 0.72,
        PlayerAction::Guard => 0.32,
        PlayerAction::Spell => 0.88,
        PlayerAction::Combo => 0.92,
        PlayerAction::Item => 0.40,
        PlayerAction::Flee => 0.45,
    }
}

fn start_player_acting(state: &mut BattleState, action: PlayerAction) {
    state.phase = Phase::PlayerActing;
    state.phase_duration = action_duration(action);
    if action == PlayerAction::Spell {
        // Long choreographies land late; the turn waits for the hit to settle.
        state.phase_duration = state
            .phase_duration
            .max(state.spell_contact_secs + SPELL_SETTLE_SECS);
    }
    state.timer = state.phase_duration;
    state.player_action = Some(action);
    if matches!(
        action,
        PlayerAction::Guard | PlayerAction::Item | PlayerAction::Flee
    ) {
        state.tactics.wait();
    }
    if !state.tactics.notice.is_empty() {
        state.message.push('\n');
        state
            .message
            .push_str(&std::mem::take(&mut state.tactics.notice));
    }
}

fn spawn_combo_impact(
    commands: &mut Commands,
    anims: &AnimationAssets,
    lights: &LightingAssets,
    delay: f32,
) {
    let duration = AnimationClip::SkillImpact.duration() + 0.34;
    let mut sprite = anims.sprite(AnimationClip::SkillImpact, Vec2::splat(360.0));
    sprite.color = Color::srgba(0.96, 0.84, 1.0, 0.98);

    commands.spawn((
        sprite,
        SpriteAnimation::once(AnimationClip::SkillImpact).delayed(delay),
        BattleEffect::new(duration, 0.82, 1.38, 0.72).after(delay),
        Transform::from_xyz(ENEMY_POS.x, ENEMY_POS.y + 4.0, 2.9),
        DespawnOnExit(AppState::Battle),
    ));

    let flash = lighting::spawn_light(
        commands,
        lights,
        Vec3::new(ENEMY_POS.x, ENEMY_POS.y + 4.0, 2.1),
        410.0,
        Color::srgba(0.78, 0.54, 1.0, 0.62),
        AppState::Battle,
    );
    commands
        .entity(flash)
        .insert(BattleEffect::new(0.42, 0.34, 1.18, 0.0).after(delay));
}

fn spawn_sword_sister_followup(
    commands: &mut Commands,
    anims: &AnimationAssets,
    lights: &LightingAssets,
    delay: f32,
) {
    let mut sprite = anims.sprite(AnimationClip::SkillImpact, Vec2::splat(205.0));
    sprite.color = Color::srgba(1.0, 0.36, 0.25, 0.90);
    commands.spawn((
        sprite,
        SpriteAnimation::once(AnimationClip::SkillImpact).delayed(delay),
        BattleEffect::new(0.34, 0.46, 1.08, 1.15).after(delay),
        Transform::from_xyz(ENEMY_POS.x - 22.0, ENEMY_POS.y + 24.0, 2.85),
        DespawnOnExit(AppState::Battle),
    ));

    let flash = lighting::spawn_light(
        commands,
        lights,
        Vec3::new(ENEMY_POS.x - 22.0, ENEMY_POS.y + 24.0, 2.0),
        250.0,
        Color::srgba(1.0, 0.28, 0.18, 0.44),
        AppState::Battle,
    );
    commands
        .entity(flash)
        .insert(BattleEffect::new(0.28, 0.28, 0.90, 0.0).after(delay));
}

fn spawn_linger_support_aura(
    commands: &mut Commands,
    anims: &AnimationAssets,
    lights: &LightingAssets,
) {
    let mut sprite = anims.sprite(AnimationClip::SkillImpact, Vec2::splat(205.0));
    sprite.color = Color::srgba(0.46, 0.92, 1.0, 0.74);
    commands.spawn((
        sprite,
        SpriteAnimation::once(AnimationClip::SkillImpact),
        BattleEffect::new(0.52, 0.42, 1.05, -0.55),
        Transform::from_xyz(HERO_POS.x + 58.0, HERO_POS.y + 82.0, 2.7),
        DespawnOnExit(AppState::Battle),
    ));

    let flash = lighting::spawn_light(
        commands,
        lights,
        Vec3::new(HERO_POS.x + 58.0, HERO_POS.y + 82.0, 2.0),
        260.0,
        Color::srgba(0.38, 0.92, 1.0, 0.42),
        AppState::Battle,
    );
    commands
        .entity(flash)
        .insert(BattleEffect::new(0.42, 0.28, 0.96, 0.0));
}

fn spawn_spirit_witch_support_aura(
    commands: &mut Commands,
    anims: &AnimationAssets,
    lights: &LightingAssets,
) {
    let mut sprite = anims.sprite(AnimationClip::SkillImpact, Vec2::splat(185.0));
    sprite.color = Color::srgba(0.42, 1.0, 0.58, 0.68);
    commands.spawn((
        sprite,
        SpriteAnimation::once(AnimationClip::SkillImpact),
        BattleEffect::new(0.36, 0.34, 0.92, -0.72),
        Transform::from_xyz(HERO_POS.x + 68.0, HERO_POS.y + 82.0, 2.7),
        DespawnOnExit(AppState::Battle),
    ));

    let flash = lighting::spawn_light(
        commands,
        lights,
        Vec3::new(HERO_POS.x + 68.0, HERO_POS.y + 82.0, 2.0),
        210.0,
        Color::srgba(0.34, 1.0, 0.56, 0.36),
        AppState::Battle,
    );
    commands
        .entity(flash)
        .insert(BattleEffect::new(0.30, 0.24, 0.76, 0.0));
}

fn spawn_guard_halo(commands: &mut Commands, lights: &LightingAssets) {
    for (size, y, alpha) in [
        (Vec2::new(150.0, 190.0), 8.0, 0.18),
        (Vec2::new(170.0, 24.0), -85.0, 0.35),
    ] {
        commands.spawn((
            Sprite {
                image: lights.orb.clone(),
                color: Color::srgba(0.72, 0.90, 1.0, alpha),
                custom_size: Some(size),
                ..default()
            },
            BattleEffect::new(0.95, 0.70, 1.10, 0.0),
            Transform::from_xyz(HERO_POS.x, HERO_POS.y + y, 2.2),
            DespawnOnExit(AppState::Battle),
        ));
    }
}

fn spawn_weapon_hit(
    commands: &mut Commands,
    anims: &AnimationAssets,
    lights: &LightingAssets,
    pos: Vec3,
    delay: f32,
) {
    let mut sprite = anims.sprite(AnimationClip::SkillImpact, Vec2::splat(145.0));
    sprite.color = Color::srgba(1.0, 0.94, 0.64, 0.78);
    commands.spawn((
        sprite,
        SpriteAnimation::once(AnimationClip::SkillImpact).delayed(delay),
        BattleEffect::new(0.34, 0.45, 0.86, -0.9).after(delay),
        Transform::from_xyz(pos.x, pos.y + 8.0, 2.7),
        DespawnOnExit(AppState::Battle),
    ));

    let flash = lighting::spawn_light(
        commands,
        lights,
        Vec3::new(pos.x, pos.y + 8.0, 2.0),
        180.0,
        Color::srgba(1.0, 0.78, 0.28, 0.34),
        AppState::Battle,
    );
    commands
        .entity(flash)
        .insert(BattleEffect::new(0.24, 0.30, 0.72, 0.0).after(delay));
}

fn spawn_enemy_strike_impact(
    commands: &mut Commands,
    anims: &AnimationAssets,
    lights: &LightingAssets,
    strong: bool,
    delay: f32,
) {
    let size = if strong { 230.0 } else { 175.0 };
    let mut sprite = anims.sprite(AnimationClip::SkillImpact, Vec2::splat(size));
    sprite.color = if strong {
        Color::srgba(1.0, 0.30, 0.18, 0.88)
    } else {
        Color::srgba(1.0, 0.55, 0.32, 0.76)
    };
    commands.spawn((
        sprite,
        SpriteAnimation::once(AnimationClip::SkillImpact).delayed(delay),
        BattleEffect::new(0.38, 0.50, 1.0, 0.82).after(delay),
        Transform::from_xyz(HERO_POS.x + 22.0, HERO_POS.y + 58.0, 2.75),
        DespawnOnExit(AppState::Battle),
    ));

    let flash = lighting::spawn_light(
        commands,
        lights,
        Vec3::new(HERO_POS.x + 22.0, HERO_POS.y + 58.0, 2.0),
        if strong { 300.0 } else { 220.0 },
        if strong {
            Color::srgba(1.0, 0.22, 0.12, 0.46)
        } else {
            Color::srgba(1.0, 0.50, 0.22, 0.34)
        },
        AppState::Battle,
    );
    commands
        .entity(flash)
        .insert(BattleEffect::new(0.30, 0.32, 0.94, 0.0).after(delay));
}

const DAMAGE_POP: f32 = 0.45;
const CRIT_POP: f32 = 0.95;

/// Deterministic fan scatter in `[-1.0, 1.0]` so stacked damage numbers spread cleanly.
fn damage_fan_scatter(amount: i32, pos: Vec3, crit: bool) -> f32 {
    let seed = (amount as u32).wrapping_mul(2_654_435_761)
        ^ (pos.x.to_bits().rotate_left(7))
        ^ (pos.y.to_bits().rotate_right(5))
        ^ if crit { 0x9E37_79B9 } else { 0 };
    ((seed >> 24) as f32 / 255.0) * 2.0 - 1.0
}

/// Damage number shown at `contact`: ballistic crit-pop with fan scatter,
/// gravity arc, overshoot pop scale, and late snap-fade.
fn spawn_damage_text(
    commands: &mut Commands,
    font: &GameFont,
    pos: Vec3,
    amount: i32,
    contact: Contact,
) {
    let fan = damage_fan_scatter(amount, pos, contact.crit);
    let scatter_pos = pos + Vec3::new(fan * 18.0, 6.0, 0.0);
    let text = if contact.crit {
        FloatText {
            label: format!("{amount}!"),
            pos: scatter_pos,
            color: Color::srgb(1.0, 0.88, 0.32),
            velocity: Vec2::new(14.0 + fan * 56.0, 158.0),
            size: 52.0,
            delay: contact.delay,
            pop: CRIT_POP,
        }
    } else {
        FloatText {
            label: format!("-{amount}"),
            pos: scatter_pos,
            color: Color::srgb(1.0, 0.44, 0.32),
            velocity: Vec2::new(10.0 + fan * 42.0, 144.0),
            size: 36.0,
            delay: contact.delay,
            pop: DAMAGE_POP,
        }
    };
    spawn_floating_combat_text(commands, font, text);
}

fn spawn_heal_text(commands: &mut Commands, font: &GameFont, pos: Vec3, amount: i32) {
    spawn_floating_combat_text(
        commands,
        font,
        FloatText {
            label: format!("+{amount}"),
            pos,
            color: Color::srgb(0.48, 1.0, 0.62),
            velocity: Vec2::new(-4.0, 70.0),
            size: 30.0,
            delay: 0.0,
            pop: 0.0,
        },
    );
}

fn spawn_floating_combat_text(commands: &mut Commands, font: &GameFont, text: FloatText) {
    let gravity = if text.pop > 0.0 {
        225.0 + text.pop * 55.0
    } else {
        0.0
    };
    commands.spawn((
        FloatingCombatText {
            age: -text.delay,
            duration: 0.96,
            velocity: text.velocity,
            gravity,
            color: text.color,
            pop: text.pop,
        },
        Text2d::new(text.label),
        font.text_font(text.size),
        TextColor(text.color),
        Text2dShadow {
            offset: Vec2::new(2.0, -2.0),
            color: Color::srgba(0.04, 0.02, 0.02, 0.85),
        },
        Transform::from_xyz(text.pos.x, text.pos.y, 4.2),
        delayed_visibility(text.delay),
        DespawnOnExit(AppState::Battle),
    ));
}

// ---------------------------------------------------------------------------
// Phase machine for timed (non-menu) phases
// ---------------------------------------------------------------------------

fn battle_tick(
    mut commands: Commands,
    feel: Res<BattleFeel>,
    font: Res<GameFont>,
    anims: Res<AnimationAssets>,
    lights: Res<LightingAssets>,
    vfx_assets: Res<SkillVfxAssets>,
    mut color_materials: ResMut<Assets<ColorMaterial>>,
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
    if state.timer > 0.0 {
        return;
    }

    match state.phase {
        Phase::PlayerActing => {
            if state.enemy.hp <= 0 {
                let boss = matches!(
                    encounter.as_ref().map(|encounter| encounter.kind),
                    Some(EncounterKind::Boss(_))
                );
                // Gold and relic heals here; the Reward screen (via Phase::Won)
                // does the rest.
                run.fights_won += 1;
                let gold = ((battle_gold_reward(state.enemy.gold, boss) as f32
                    * run.gold_multiplier()
                    * run.hex_gold_mul())
                .round() as u32)
                    + run.hex_win_gold();
                stats.gold += gold;
                state.message = format!("{} 被击败了！拾得 {} 文钱。", state.enemy.name, gold);
                let tithe = run.hex_kill_heal();
                if tithe > 0 && stats.hp < stats.max_hp {
                    let healed = tithe.min(stats.max_hp - stats.hp);
                    stats.hp += healed;
                    state
                        .message
                        .push_str(&format!("\n【血偿纹】饮下妖血,回复 {healed} 点气血。"));
                }
                let burn = run.hex_battle_end_hp_loss();
                if burn > 0 {
                    stats.hp = (stats.hp - burn).max(1);
                    state
                        .message
                        .push_str(&format!("\n【燃魂纹】魂火灼身,失去 {burn} 点气血。"));
                }
                let heal = run.on_kill_heal();
                if heal > 0 && stats.hp < stats.max_hp {
                    let healed = heal.min(stats.max_hp - stats.hp);
                    stats.hp += healed;
                    state
                        .message
                        .push_str(&format!("\n【嗜血珠】吸纳妖气，回复 {healed} 点气血。"));
                }
                let mana = run.on_kill_mana();
                if mana > 0 && stats.mp < stats.max_mp {
                    let restored = mana.min(stats.max_mp - stats.mp);
                    stats.mp += restored;
                    state
                        .message
                        .push_str(&format!("\n【引魂灯】灯芯一亮，回复 {restored} 点灵力。"));
                }
                state.phase = Phase::Won;
                state.timer = 1.2;
            } else {
                // Boss 半血:先声夺人的变身回合(不出手),再入真身机制。
                if let EncounterKind::Boss(boss) = state.encounter_kind
                    && !state.boss_phase2
                    && state.enemy.hp * 2 <= state.enemy.max_hp
                {
                    state.boss_phase2 = true;
                    // 终章水影读你这一世的道心与情缘,决定用哪种方式压垮你。
                    state.eclipse_heart = run.qingyuan > run.daoxin;
                    let heart = state.eclipse_heart;
                    state.message = boss_phase2_transform(boss, &mut state.enemy, heart);
                    state.enemy_turns += 1;
                    state.intent = EnemyIntent::Strike;
                    state.intent = next_intent(&state, &mut rng);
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
                let turn = begin_enemy_turn(
                    &mut state,
                    &mut stats,
                    &mut rng,
                    run.incoming_reduction(),
                    run.strong_hit_guard(),
                    run.guard_keep_pct(),
                    run.hex_enemy_first_hit_bonus(),
                );
                spawn_enemy_turn_result_vfx(
                    &mut commands,
                    &font,
                    &anims,
                    &lights,
                    &vfx_assets,
                    &mut color_materials,
                    turn,
                    state.phase_duration * feel::ENEMY_CONTACT_FRACTION,
                );
            }
        }
        Phase::EnemyActing => {
            if state.enemy.hp <= 0 && stats.hp > 0 {
                state.phase = Phase::PlayerActing;
                state.timer = 0.0;
                state.player_action = None;
                return;
            }
            if stats.hp <= 0 {
                // 檀木符:一次原地复活。
                if run.try_revive() {
                    stats.hp = stats.max_hp / 2;
                    state.message =
                        "【檀木符】符纸燃尽,一缕暖意把你从鬼门关拽了回来!\n你的回合，请选择行动。"
                            .into();
                    state.phase = Phase::Menu;
                    state.player_action = None;
                    return;
                }
                stats.hp = 0;
                state.message = "李逍遥 力竭倒地……此世轮回，到此为止。".into();
                state.phase = Phase::Lost;
                state.timer = 1.6;
            } else {
                let regen = run.bond_regen() + run.hex_enemy_turn_regen();
                if regen > 0 && stats.hp > 0 && stats.hp < stats.max_hp {
                    let healed = regen.min(stats.max_hp - stats.hp);
                    stats.hp += healed;
                    spawn_heal_text(
                        &mut commands,
                        &font,
                        HERO_POS + Vec3::new(-24.0, 96.0, 0.0),
                        healed,
                    );
                }
                let heal = companion_support(&run, &mut stats);
                let restored = spirit_witch_support(&run, &mut stats);
                state.message.push('\n');
                state
                    .message
                    .push_str(&party_support_message(heal, restored));
                if let Some(heal) = heal {
                    spawn_linger_support_aura(&mut commands, &anims, &lights);
                    spawn_heal_text(
                        &mut commands,
                        &font,
                        HERO_POS + Vec3::new(12.0, 106.0, 0.0),
                        heal,
                    );
                }
                if let Some(restored) = restored {
                    spawn_spirit_witch_support_aura(&mut commands, &anims, &lights);
                    spawn_heal_text(
                        &mut commands,
                        &font,
                        HERO_POS + Vec3::new(74.0, 88.0, 0.0),
                        restored,
                    );
                }
                state.phase = Phase::Menu;
                state.player_action = None;
            }
        }
        Phase::Won => {
            commands.remove_resource::<PendingEncounter>();
            if let Some(scene) = scene.as_deref_mut() {
                scene.finish_battle(true);
            }
            next.set(AppState::Reward);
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
            run.outcome = Some(RunOutcome::Defeat);
            run.current_fight = None;
            commands.remove_resource::<RunBattleMods>();
            next.set(AppState::Ending);
        }
        Phase::Menu => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_enemy_turn_result_vfx(
    commands: &mut Commands,
    font: &GameFont,
    anims: &AnimationAssets,
    lights: &LightingAssets,
    vfx_assets: &SkillVfxAssets,
    color_materials: &mut Assets<ColorMaterial>,
    result: EnemyTurnResult,
    contact_delay: f32,
) {
    if result.poison_damage > 0 {
        skill_vfx::spawn_status_burst(
            commands,
            color_materials,
            vfx_assets,
            lights,
            StatusBurstKind::Poison,
            ENEMY_POS + Vec3::new(0.0, 12.0, 2.7),
        );
        spawn_floating_combat_text(
            commands,
            font,
            FloatText {
                label: format!("毒 -{}", result.poison_damage),
                pos: ENEMY_POS + Vec3::new(82.0, 98.0, 0.0),
                color: Color::srgb(0.56, 1.0, 0.22),
                velocity: Vec2::new(8.0, 84.0),
                size: 31.0,
                delay: 0.0,
                pop: DAMAGE_POP,
            },
        );
    }
    if result.burn_damage > 0 {
        skill_vfx::spawn_status_burst(
            commands,
            color_materials,
            vfx_assets,
            lights,
            StatusBurstKind::Burn,
            ENEMY_POS + Vec3::new(0.0, 12.0, 2.7),
        );
        spawn_floating_combat_text(
            commands,
            font,
            FloatText {
                label: format!("火 -{}", result.burn_damage),
                pos: ENEMY_POS + Vec3::new(118.0, 72.0, 0.0),
                color: Color::srgb(1.0, 0.48, 0.10),
                velocity: Vec2::new(-5.0, 88.0),
                size: 31.0,
                delay: 0.0,
                pop: DAMAGE_POP,
            },
        );
    }
    if let Some(control) = result.control {
        skill_vfx::spawn_status_burst(
            commands,
            color_materials,
            vfx_assets,
            lights,
            control,
            ENEMY_POS + Vec3::new(0.0, 12.0, 2.7),
        );
    }
    if let Some(attack) = result.attack
        && attack.damage > 0
    {
        spawn_enemy_strike_impact(commands, anims, lights, attack.strong, contact_delay);
        spawn_damage_text(
            commands,
            font,
            HERO_POS + Vec3::new(34.0, 116.0, 0.0),
            attack.damage,
            Contact::at(contact_delay),
        );
    }
}

fn companion_support(run: &RunState, stats: &mut PlayerStats) -> Option<i32> {
    if !run.party_companions().contains(&Companion::Linger) || stats.hp >= stats.max_hp {
        return None;
    }

    let heal = (5 + run.qingyuan.max(0) / 3).min(stats.max_hp - stats.hp);
    stats.hp += heal;
    Some(heal)
}

fn spirit_witch_support(run: &RunState, stats: &mut PlayerStats) -> Option<i32> {
    if !run.party_companions().contains(&Companion::SpiritWitch) || stats.mp >= stats.max_mp {
        return None;
    }

    let restore = 4.min(stats.max_mp - stats.mp);
    stats.mp += restore;
    Some(restore)
}

fn party_support_message(heal: Option<i32>, restored: Option<i32>) -> String {
    match (heal, restored) {
        (Some(heal), Some(restored)) => format!(
            "赵灵儿 以灵息护住你，恢复 {heal} 点气血。\n南瑶 叩响袖中铜铃，回稳 {restored} 点灵力。\n你的回合，请选择行动。"
        ),
        (Some(heal), None) => {
            format!("赵灵儿 以灵息护住你，恢复 {heal} 点气血。\n你的回合，请选择行动。")
        }
        (None, Some(restored)) => {
            format!("南瑶 叩响袖中铜铃，回稳 {restored} 点灵力。\n你的回合，请选择行动。")
        }
        (None, None) => "你的回合，请选择行动。".into(),
    }
}

fn battle_gold_reward(enemy_gold: u32, boss: bool) -> u32 {
    enemy_gold + if boss { 40 } else { 6 }
}

fn run_camp_damage_bonus(tactic: Option<RunCampTactic>, action: PlayerAction) -> i32 {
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

fn run_camp_start_heal_amount(tactic: RunCampTactic) -> i32 {
    match tactic {
        RunCampTactic::Breath => 8,
        RunCampTactic::LingerWard => 10,
        RunCampTactic::SwordGuard | RunCampTactic::SpiritFocus => 0,
    }
}

fn run_camp_start_mana_amount(tactic: RunCampTactic) -> i32 {
    match tactic {
        RunCampTactic::Breath => 4,
        RunCampTactic::SpiritFocus => 8,
        RunCampTactic::SwordGuard | RunCampTactic::LingerWard => 0,
    }
}

fn apply_run_camp_start_heal(tactic: RunCampTactic, stats: &mut PlayerStats) -> Option<i32> {
    let amount = run_camp_start_heal_amount(tactic);
    if amount <= 0 || stats.hp >= stats.max_hp {
        return None;
    }
    let healed = amount.min(stats.max_hp - stats.hp);
    stats.hp += healed;
    Some(healed)
}

fn apply_run_camp_start_mana(tactic: RunCampTactic, stats: &mut PlayerStats) -> Option<i32> {
    let amount = run_camp_start_mana_amount(tactic);
    if amount <= 0 || stats.mp >= stats.max_mp {
        return None;
    }
    let restored = amount.min(stats.max_mp - stats.mp);
    stats.mp += restored;
    Some(restored)
}

fn run_camp_guard_mp_bonus(tactic: Option<RunCampTactic>) -> i32 {
    match tactic {
        Some(RunCampTactic::SpiritFocus) => 2,
        _ => 0,
    }
}

fn append_run_camp_damage_line(message: &mut String, tactic: Option<RunCampTactic>, damage: i32) {
    if damage <= 0 {
        return;
    }

    if let Some(tactic) = tactic {
        message.push_str(&format!(
            "\n【营策】{}追加 {damage} 点威力。",
            tactic.name()
        ));
    }
}

fn sword_sister_followup(
    run: &RunState,
    stats: &PlayerStats,
    enemy: &mut EnemyInstance,
    rng: &mut Rng,
) -> Option<i32> {
    if !run.party_companions().contains(&Companion::SwordSister) || enemy.hp <= 0 {
        return None;
    }

    let dmg = (stats.atk / 2 + 1 + run.daoxin.max(0) / 4 + rng.range(0, 4) - enemy.def / 2).max(2);
    enemy.hp -= dmg;
    Some(dmg)
}

fn apply_skill_status(state: &mut BattleState, status: SkillStatus, rng: &mut Rng) -> String {
    match status {
        SkillStatus::Poison { damage, turns } => {
            let poison = &mut state.statuses.poison;
            poison.damage = poison.damage.max(damage);
            poison.stacks = (poison.stacks + 1).min(3);
            poison.turns = turns.max(poison.turns);
            format!(
                "\n【中毒】毒息缠身:每层 {} 点,当前 {} 层,持续 {} 回合。",
                poison.damage, poison.stacks, poison.turns
            )
        }
        SkillStatus::Burn { damage, turns } => {
            let burn = &mut state.statuses.burn;
            if burn.turns > 0 {
                burn.damage = (burn.damage + damage).min(24);
                burn.turns = burn.turns.saturating_add(turns).min(5);
            } else {
                burn.damage = damage;
                burn.turns = turns.min(5);
                burn.stacks = 1;
            }
            format!(
                "\n【灼烧】妖火附体:行动后 {} 点,持续 {} 回合。",
                burn.damage, burn.turns
            )
        }
        SkillStatus::Freeze { chance } => {
            if state.statuses.freeze_immunity > 0
                && matches!(state.encounter_kind, EncounterKind::Boss(_))
            {
                "\n【抗冻】首领震碎寒意,本回合不会再次被冻结。".to_string()
            } else if rng.chance(chance) {
                state.statuses.frozen = true;
                "\n【冰冻】寒晶封住妖物,下一次行动将被跳过。".to_string()
            } else {
                "\n寒晶掠过,妖物没有被完全冻住。".to_string()
            }
        }
        SkillStatus::Stun { chance } => {
            if rng.chance(chance) {
                state.statuses.stunned = true;
                "\n【震慑】雷意锁住妖物,下一次行动将被跳过。".to_string()
            } else {
                "\n雷光散去,妖物勉强稳住了身形。".to_string()
            }
        }
    }
}

fn begin_enemy_turn(
    state: &mut BattleState,
    stats: &mut PlayerStats,
    rng: &mut Rng,
    relic_guard: i32,
    strong_guard: i32,
    guard_keep: i32,
    enemy_first_bonus: i32,
) -> EnemyTurnResult {
    let turn_index = state.enemy_turns;
    state.executing_intent = state.intent;
    state.enemy_attacked = false;
    state.enemy_turns += 1;
    let guarding = state.guarding;
    state.guarding = false;

    // 中毒先于敌方行动结算,因此致死时可以直接阻止这一手。
    let poison_damage = tick_poison(state);
    let poison_note = (poison_damage > 0)
        .then(|| format!("【中毒】毒息在行动前发作,造成 {poison_damage} 点伤害。"));
    if state.enemy.hp <= 0 {
        state.message = format!(
            "{}\n{} 毒发倒下,未能出手。",
            poison_note.as_deref().unwrap_or("【中毒】"),
            state.enemy.name
        );
        state.intent = EnemyIntent::Strike;
        state.intent = next_intent(state, rng);
        state.phase = Phase::EnemyActing;
        state.phase_duration = 0.34;
        state.timer = state.phase_duration;
        state.player_action = None;
        return EnemyTurnResult {
            poison_damage,
            ..default()
        };
    }

    // 冰冻与震慑都跳过行动;灼烧仍在这个回合结束时结算。
    let control = if state.statuses.frozen {
        state.statuses.frozen = false;
        if matches!(state.encounter_kind, EncounterKind::Boss(_)) {
            state.statuses.freeze_immunity = 1;
        }
        Some(StatusBurstKind::Freeze)
    } else if state.statuses.stunned {
        state.statuses.stunned = false;
        Some(StatusBurstKind::Stun)
    } else {
        None
    };
    if let Some(control) = control {
        let label = if control == StatusBurstKind::Freeze {
            "冰封碎裂"
        } else {
            "雷意震慑"
        };
        state.message = poison_note.unwrap_or_default();
        if !state.message.is_empty() {
            state.message.push('\n');
        }
        state.message.push_str(&format!(
            "{} 被{label}困住,这一回合动弹不得!",
            state.enemy.name
        ));
        let burn_damage = tick_burn(state);
        if control == StatusBurstKind::Stun {
            age_freeze_immunity(state);
        }
        state.intent = EnemyIntent::Strike;
        state.intent = next_intent(state, rng);
        state.phase = Phase::EnemyActing;
        state.phase_duration = 0.34;
        state.timer = state.phase_duration;
        state.player_action = None;
        return EnemyTurnResult {
            poison_damage,
            burn_damage,
            control: Some(control),
            ..default()
        };
    }

    if state.tactics.cancel_action(state.intent) {
        state.message = format!(
            "【破势】{} 架势崩解，预告的行动被打断！下一击可追击。",
            state.enemy.name
        );
        prepend_status_note(&mut state.message, poison_note.as_deref());
        let burn_damage = tick_burn(state);
        age_freeze_immunity(state);
        state.intent = EnemyIntent::Strike;
        state.intent = next_intent(state, rng);
        state.phase = Phase::EnemyActing;
        state.phase_duration = 0.42;
        state.timer = state.phase_duration;
        state.player_action = None;
        return EnemyTurnResult {
            poison_damage,
            burn_damage,
            ..default()
        };
    }

    if let EncounterKind::Boss(boss) = state.encounter_kind {
        if let Some(result) = begin_boss_special_turn(
            boss,
            turn_index,
            state,
            stats,
            rng,
            guarding,
            guard_keep,
            relic_guard,
            strong_guard,
        ) {
            state.enemy_attacked = true;
            if guarding {
                state.tactics.successful_guard(EnemyIntent::Special);
                state.momentum = (state.momentum + 1).min(MOMENTUM_MAX);
                state
                    .message
                    .push_str("\n【借势】御守秘法，反击已就绪，气势 +1。");
            }
            prepend_status_note(&mut state.message, poison_note.as_deref());
            let burn_damage = tick_burn(state);
            age_freeze_immunity(state);
            state.intent = EnemyIntent::Strike;
            state.intent = next_intent(state, rng);
            return EnemyTurnResult {
                attack: Some(result),
                poison_damage,
                burn_damage,
                control: None,
            };
        }
    }

    let intent = state.intent;
    let (dmg, strong) = if intent == EnemyIntent::Charge {
        state.message = format!(
            "{} 蓄势未发；下一手将释放{}，现在可以施压打断！",
            state.enemy.name,
            if matches!(state.encounter_kind, EncounterKind::Boss(_)) {
                "秘法"
            } else {
                "重击"
            }
        );
        (0, false)
    } else if intent == EnemyIntent::Gather {
        // 凝气回合不攻击；首领回复消耗本战有限的再生余力。
        let requested = (state.enemy.max_hp / 12).max(3);
        let heal = heal_enemy(state, requested);
        state.message = format!(
            "{} 凝气回息,恢复 {heal} 点气血,重新稳住了呼吸。",
            state.enemy.name
        );
        if guarding {
            state.message.push_str("\n御守落空——妖物这一手并未出击。");
        }
        (0, false)
    } else {
        let (mult, strong) = match intent {
            EnemyIntent::Heavy => (1.8, true),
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
            + rng.range(-2, 4))
        .max(1);
        let camp_blocked = run_camp_guard_block(state.run_camp_tactic, raw);
        let strong_cut = if strong { strong_guard } else { 0 };
        let mut dmg = (raw - camp_blocked - relic_guard - strong_cut).max(0);
        let mut guard_note = String::new();
        if guarding {
            let absorbed = dmg - dmg * guard_keep / 100;
            dmg -= absorbed;
            guard_note = format!("\n李逍遥 御守卸力,挡下 {absorbed} 点伤害!");
        }
        if guarding && strong {
            state.tactics.successful_guard(intent);
            state.momentum = (state.momentum + 1).min(MOMENTUM_MAX);
            guard_note.push_str("\n【借势】重击被卸开，反击已就绪，气势 +1。");
        }
        state.message = match intent {
            EnemyIntent::Brace => format!(
                "{} 架甲反击，造成 {dmg} 点伤害，并回稳 1 点架势。",
                state.enemy.name
            ),
            EnemyIntent::Heavy => format!(
                "{} 蓄力已足,一记重击轰然落下!造成 {dmg} 点伤害!",
                state.enemy.name
            ),
            EnemyIntent::Drain => {
                let drained = 3.min(stats.mp);
                stats.mp -= drained;
                format!(
                    "{} 虚影缠身,造成 {dmg} 点伤害,并摄走 {drained} 点灵力!",
                    state.enemy.name
                )
            }
            _ => format!(
                "{} 张牙舞爪，对 李逍遥 造成 {dmg} 点伤害！",
                state.enemy.name
            ),
        };
        append_run_camp_guard_line(&mut state.message, state.run_camp_tactic, camp_blocked);
        append_relic_guard_line(&mut state.message, relic_guard);
        state.message.push_str(&guard_note);
        (dmg, strong)
    };
    let dmg = absorb_with_shield(state, dmg);
    stats.hp -= dmg;
    if state.boss_phase2 {
        match state.encounter_kind {
            EncounterKind::Boss(BossKind::MiasmaRoot) => {
                let heal = heal_enemy(state, 6);
                if heal > 0 {
                    state
                        .message
                        .push_str(&format!("\n根须自大地汲取生机,回复 {heal} 点气血。"));
                }
            }
            EncounterKind::Boss(BossKind::DreamEclipse) if state.eclipse_heart => {
                let heal = heal_enemy(state, 4);
                if heal > 0 {
                    state
                        .message
                        .push_str(&format!("\n旧梦潮水抚过伤口,水影回复 {heal} 点气血。"));
                }
            }
            EncounterKind::Boss(BossKind::MoonWraith) if dmg > 0 => {
                let drained = 2.min(stats.mp);
                if drained > 0 {
                    stats.mp -= drained;
                    state
                        .message
                        .push_str(&format!("\n月魄真形拂过,又摄走 {drained} 点灵力。"));
                }
            }
            _ => {}
        }
    }
    prepend_status_note(&mut state.message, poison_note.as_deref());
    let burn_damage = tick_burn(state);
    age_freeze_immunity(state);
    state.intent = next_intent(state, rng);
    state.phase = Phase::EnemyActing;
    state.phase_duration = if state.enemy_attacked { 0.60 } else { 0.34 };
    state.timer = state.phase_duration;
    state.player_action = None;
    EnemyTurnResult {
        attack: state.enemy_attacked.then_some(EnemyAttackResult {
            damage: dmg,
            strong,
        }),
        poison_damage,
        burn_damage,
        control: None,
    }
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
    state.message.push_str(&format!(
        "\n【灼烧】妖火在行动后爆燃,造成 {damage} 点伤害。"
    ));
    if burn.turns == 0 {
        *burn = TimedDamageStatus::default();
    }
    damage
}

fn prepend_status_note(message: &mut String, note: Option<&str>) {
    let Some(note) = note else {
        return;
    };
    *message = format!("{note}\n{message}");
}

fn age_freeze_immunity(state: &mut BattleState) {
    if state.statuses.freeze_immunity > 0 && !state.statuses.frozen {
        state.statuses.freeze_immunity -= 1;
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

/// 「护」形态的护罩:先于气血抵挡伤害,返回剩余伤害。
fn absorb_with_shield(state: &mut BattleState, dmg: i32) -> i32 {
    if state.player_shield <= 0 || dmg <= 0 {
        return dmg;
    }
    let absorbed = state.player_shield.min(dmg);
    state.player_shield -= absorbed;
    state
        .message
        .push_str(&format!("\n灵光护罩挡下 {absorbed} 点伤害。"));
    dmg - absorbed
}

/// 掷下一回合的意图;首领每逢秘法回合提前亮出重击预警,
/// 二阶段真身还会扭曲意图池(雷麟连环蓄力、月魄嗜灵)。
fn next_intent(state: &BattleState, _rng: &mut Rng) -> EnemyIntent {
    if state.intent == EnemyIntent::Charge {
        return if matches!(state.encounter_kind, EncounterKind::Boss(_)) {
            EnemyIntent::Special
        } else {
            EnemyIntent::Heavy
        };
    }
    if let EncounterKind::Boss(boss) = state.encounter_kind {
        if state.enemy_turns % boss_special_cadence(boss, state.boss_phase2) == 0 {
            return EnemyIntent::Charge;
        }
        return match (boss, state.boss_phase2, state.enemy_turns % 3) {
            (BossKind::MoonWraith, _, _) => EnemyIntent::Drain,
            (BossKind::MiasmaRoot, true, _) if state.boss_heal_remaining > 0 => EnemyIntent::Gather,
            (BossKind::MirrorMinister, _, 2) => EnemyIntent::Brace,
            (BossKind::DreamEclipse, true, _) if state.eclipse_heart => EnemyIntent::Drain,
            (_, _, _) => EnemyIntent::Strike,
        };
    }
    state.tactics.style.intent(state.enemy_turns)
}

/// 首领秘法节奏:默认每三回合;宿命水影二阶段加速到每两回合。
fn boss_special_cadence(boss: BossKind, phase2: bool) -> u32 {
    if phase2 && boss == BossKind::DreamEclipse {
        2
    } else {
        3
    }
}

fn begin_boss_special_turn(
    boss: BossKind,
    _turn_index: u32,
    state: &mut BattleState,
    stats: &mut PlayerStats,
    rng: &mut Rng,
    guarding: bool,
    guard_keep: i32,
    relic_guard: i32,
    strong_guard: i32,
) -> Option<EnemyAttackResult> {
    if state.intent != EnemyIntent::Special {
        return None;
    }

    let (raw, message, mp_drain, enemy_heal) = boss_special_attack(boss, state, stats, rng);
    let camp_blocked = run_camp_guard_block(state.run_camp_tactic, raw);
    let mut dmg = (raw - camp_blocked - relic_guard - strong_guard).max(0);
    let mut guard_note = String::new();
    if guarding {
        let absorbed = dmg - dmg * guard_keep / 100;
        dmg -= absorbed;
        guard_note = format!("\n李逍遥 御守卸力,挡下 {absorbed} 点伤害!");
    }
    state.message = message.to_string();
    let dmg = absorb_with_shield(state, dmg);
    let shield_note = state
        .message
        .strip_prefix(message)
        .unwrap_or("")
        .to_string();
    stats.hp -= dmg;
    if mp_drain > 0 {
        stats.mp = (stats.mp - mp_drain).max(0);
    }
    let enemy_heal = heal_enemy(state, enemy_heal);

    state.message = format!("{message}造成 {dmg} 点伤害！{shield_note}");
    append_relic_guard_line(&mut state.message, relic_guard + strong_guard);
    append_run_camp_guard_line(&mut state.message, state.run_camp_tactic, camp_blocked);
    state.message.push_str(&guard_note);
    if mp_drain > 0 {
        state
            .message
            .push_str(&format!("\n【首领】灵力被扰乱，失去 {mp_drain} 点灵力。"));
    }
    if enemy_heal > 0 {
        state.message.push_str(&format!(
            "\n【首领】{} 回稳 {enemy_heal} 点气血。",
            state.enemy.name
        ));
    }

    state.phase = Phase::EnemyActing;
    state.phase_duration = 0.72;
    state.timer = state.phase_duration;
    state.player_action = None;
    Some(EnemyAttackResult {
        damage: dmg,
        strong: true,
    })
}

/// 照影国师二阶段:玩家武力攻击被镜界照回两成。
fn mirror_backlash(state: &BattleState, stats: &mut PlayerStats, dmg: i32) -> Option<String> {
    if dmg <= 0 {
        return None;
    }
    if !state.boss_phase2
        || state.encounter_kind != EncounterKind::Boss(BossKind::MirrorMinister)
        || dmg <= 0
    {
        return None;
    }
    let backlash = (dmg / 5).max(1);
    stats.hp = (stats.hp - backlash).max(1);
    Some(format!(
        "\n【镜界】剑影被铜镜照回,你受到 {backlash} 点反噬。"
    ))
}

/// Boss 二阶段变身:属性调整 + 宣言文案。每个 boss 的真身机制不同,
/// 与 `next_intent` / `mirror_backlash` / 秘术节奏配合。
fn boss_phase2_transform(boss: BossKind, enemy: &mut EnemyInstance, eclipse_heart: bool) -> String {
    match boss {
        BossKind::MountainFiend => {
            enemy.atk += 3;
            format!(
                "{} 扯断身上赤绳,山火般的妖气沿石阶炸开!\n(攻击提升,秘法回合会重踏地脉)",
                enemy.name
            )
        }
        BossKind::MoonWraith => {
            enemy.atk += 2;
            format!(
                "{} 仰首长啸,月轮倒悬——妖身化作半透明的月魄真形!\n(攻击提升,此后招招摄取灵力)",
                enemy.name
            )
        }
        BossKind::RiverDemon => {
            enemy.atk += 6;
            enemy.def = (enemy.def - 2).max(0);
            format!(
                "{} 怒啸破浪,鳞甲尽张——狂化之下攻势滔天,破绽亦现!\n(攻击大幅提升,防御下降)",
                enemy.name
            )
        }
        BossKind::MiasmaRoot => format!(
            "{} 的根须疯长,扎入大地深处汲取生机!\n(地脉回复总量有限；耗尽后根须失去再生之力)",
            enemy.name
        ),
        BossKind::MirrorMinister => format!(
            "{} 袖中铜镜升空,镜界铺展——你的剑影会被照回来!\n(攻击将遭镜光反噬)",
            enemy.name
        ),
        BossKind::ThunderQilin => {
            enemy.atk += 3;
            format!(
                "{} 踏出雷劫连环的第一步,周身电弧不熄!\n(蓄力重击将接连不断——看准御守!)",
                enemy.name
            )
        }
        BossKind::DreamEclipse => {
            if eclipse_heart {
                format!(
                    "{} 水面一晃,竟化作灵儿的眉眼:「逍遥哥哥,别打了……」\n(以情乱心:招招摄灵,水影以有限余力自愈——稳住心神,耗尽它的旧梦)",
                    enemy.name
                )
            } else {
                enemy.atk += 2;
                format!(
                    "{} 举起一柄与你一模一样的剑,剑势如渊:「你的道,不过如此。」\n(以剑势压人:蓄力重击连绵不绝,秘法更密)",
                    enemy.name
                )
            }
        }
    }
}

fn boss_special_attack(
    boss: BossKind,
    state: &BattleState,
    stats: &PlayerStats,
    rng: &mut Rng,
) -> (i32, &'static str, i32, i32) {
    match boss {
        BossKind::MountainFiend => (
            (state.enemy.atk + 5 - stats.def / 2 + rng.range(0, 4)).max(2),
            "赤鬼山妖 重踏破庙石阶，碎石与妖火一并砸下，",
            0,
            0,
        ),
        BossKind::MoonWraith => (
            (state.enemy.atk + 5 - stats.def / 2 + rng.range(0, 4)).max(2),
            "月魄妖 施展月影噬灵，冷光穿过护体灵息，",
            3,
            0,
        ),
        BossKind::RiverDemon => (
            (state.enemy.atk + 7 - stats.def / 2 + rng.range(0, 5)).max(3),
            "河魇蛟 掀起逆浪压船，水势卷向众人，",
            0,
            0,
        ),
        BossKind::MiasmaRoot => (
            (state.enemy.atk + 4 - stats.def / 3 + rng.range(0, 4)).max(2),
            "瘴母根 喷出瘴雨毒雾，藤影从脚下缠上来，",
            2,
            0,
        ),
        BossKind::MirrorMinister => (
            (state.enemy.atk + 6 - stats.def / 2 + rng.range(0, 5)).max(3),
            "照影国师 开镜反照，剑影与心影同时刺回，",
            4,
            0,
        ),
        BossKind::ThunderQilin => (
            (state.enemy.atk + 9 - stats.def / 2 + rng.range(1, 6)).max(4),
            "雷麟 踏碎雷图腾，电光沿地脉炸开，",
            0,
            0,
        ),
        BossKind::DreamEclipse => (
            (state.enemy.atk + 7 - stats.def / 2 + rng.range(0, 6)).max(4),
            "宿命水影 拨动旧梦潮声，水光倒卷成刃，",
            3,
            10,
        ),
    }
}

fn run_camp_guard_block(tactic: Option<RunCampTactic>, remaining_damage: i32) -> i32 {
    let block = match tactic {
        Some(RunCampTactic::Breath) => 1,
        Some(RunCampTactic::SwordGuard) => 1,
        Some(RunCampTactic::LingerWard) => 3,
        Some(RunCampTactic::SpiritFocus) | None => 0,
    };
    block.min(remaining_damage.saturating_sub(1))
}

fn append_run_camp_guard_line(message: &mut String, tactic: Option<RunCampTactic>, blocked: i32) {
    if blocked <= 0 {
        return;
    }

    if let Some(tactic) = tactic {
        message.push_str(&format!(
            "\n【营策】{}挡下 {blocked} 点伤害。",
            tactic.name()
        ));
    }
}

fn append_relic_guard_line(message: &mut String, blocked: i32) {
    if blocked <= 0 {
        return;
    }
    message.push_str(&format!("\n【龟灵甲】护住要害，减免 {blocked} 点伤害。"));
}

fn update_tactical_feedback(
    mut commands: Commands,
    font: Res<GameFont>,
    state: Res<BattleState>,
    mut seen: Local<(u32, u32)>,
) {
    if state.tactics.breaks < seen.0 || state.tactics.counters < seen.1 {
        *seen = (0, 0);
    }
    if state.tactics.breaks > seen.0 {
        spawn_floating_combat_text(
            &mut commands,
            &font,
            FloatText {
                label: "破势！".into(),
                pos: ENEMY_POS + Vec3::new(-32.0, 100.0, 3.0),
                color: super::ui::GOLD,
                velocity: Vec2::new(0.0, 55.0),
                size: 38.0,
                delay: state
                    .player_action
                    .map_or(0.0, |action| feel::contact_delay(&state, action)),
                pop: CRIT_POP,
            },
        );
    }
    if state.tactics.counters > seen.1 {
        spawn_floating_combat_text(
            &mut commands,
            &font,
            FloatText {
                label: "反击就绪".into(),
                pos: HERO_POS + Vec3::new(0.0, 80.0, 3.0),
                color: super::ui::GOLD,
                velocity: Vec2::new(0.0, 45.0),
                size: 26.0,
                delay: 0.0,
                pop: 0.0,
            },
        );
    }
    *seen = (state.tactics.breaks, state.tactics.counters);
}

/// Spawns directional 2D razor hit-sparks, impact flash star, tapered slash arc
/// smears, crit cross-glint, kill finisher ring, knockback dust, 75ms sprite
/// hit-flash, and pitch-escalated contact audio on exact contact frames drained
/// from `BattleFeel`.
fn spawn_contact_impact_juice(
    mut commands: Commands,
    mut feel: ResMut<BattleFeel>,
    mut streak: ResMut<feel::BattleStreakState>,
    enemy_q: Query<Entity, With<BattleEnemy>>,
    hero_q: Query<Entity, With<BattleHero>>,
) {
    for impact in feel.take_fired_impacts() {
        let is_crit = impact.weight == feel::Weight::Crit;
        let is_heavy = impact.weight >= feel::Weight::Heavy;
        match impact.target {
            Target::Enemy => {
                let (_hits, pitch_speed) = streak.register_hit();
                feel::dispatch_contact_sfx(impact, pitch_speed);
                if let Ok(enemy_entity) = enemy_q.single() {
                    feel::queue_sprite_hit_flash(&mut commands, enemy_entity, is_crit);
                }
            }
            Target::Hero => {
                feel::dispatch_contact_sfx(impact, 1.0);
                if let Ok(hero_entity) = hero_q.single() {
                    feel::queue_sprite_hit_flash(&mut commands, hero_entity, is_crit);
                }
            }
        }
        let (origin, feet, dir, facing, accent) = match impact.target {
            Target::Enemy => (
                ENEMY_POS + Vec3::new(-14.0, 20.0, 0.0),
                ENEMY_POS + Vec3::new(0.0, -72.0, 0.0),
                Vec2::new(1.0, 0.28),
                1.0,
                match impact.weight {
                    feel::Weight::Crit => Color::srgba(1.0, 0.86, 0.28, 0.96),
                    feel::Weight::Heavy => Color::srgba(1.0, 0.56, 0.24, 0.94),
                    _ => Color::srgba(0.76, 0.94, 1.0, 0.92),
                },
            ),
            Target::Hero => (
                HERO_POS + Vec3::new(14.0, 26.0, 0.0),
                HERO_POS + Vec3::new(0.0, -84.0, 0.0),
                Vec2::new(-1.0, 0.24),
                -1.0,
                match impact.weight {
                    feel::Weight::Crit | feel::Weight::Heavy => Color::srgba(1.0, 0.34, 0.22, 0.96),
                    _ => Color::srgba(1.0, 0.64, 0.36, 0.92),
                },
            ),
        };
        let spark_count = match impact.weight {
            feel::Weight::Light => 5,
            feel::Weight::Normal => 8,
            feel::Weight::Heavy => 11,
            feel::Weight::Crit => 14,
        };
        motion::spawn_hit_sparks(
            &mut commands,
            origin,
            dir,
            spark_count,
            accent,
            is_crit,
            AppState::Battle,
        );
        motion::spawn_impact_flash_star(
            &mut commands,
            origin,
            if is_crit {
                122.0
            } else if is_heavy {
                96.0
            } else {
                72.0
            },
            accent,
            AppState::Battle,
        );
        if impact.weight >= feel::Weight::Normal {
            motion::spawn_slash_arc_smear(
                &mut commands,
                origin,
                facing,
                if is_crit { 112.0 } else { 88.0 },
                accent,
                is_heavy,
                AppState::Battle,
            );
            motion::spawn_dust_puffs(
                &mut commands,
                feet,
                -dir,
                if is_heavy { 5 } else { 3 },
                Color::srgba(0.84, 0.78, 0.68, 0.56),
                AppState::Battle,
            );
        }
        if is_crit {
            motion::spawn_crit_cross_glint(&mut commands, origin, accent, AppState::Battle);
        }
        if impact.kill {
            motion::spawn_kill_finisher_ring(&mut commands, origin, accent, AppState::Battle);
        }
    }
}

fn select_hero_motion(
    state: &BattleState,
    stats: &PlayerStats,
    pose: feel::Pose,
    hit_stopped: bool,
    combo_step: u32,
) -> MotionId {
    if state.phase == Phase::Lost {
        return MotionId::DefeatCollapse;
    }
    if state.phase == Phase::Won {
        return MotionId::VictoryFlourish;
    }
    if pose.hurt > 0.0 {
        if hit_stopped {
            return MotionId::HitstopFreeze;
        }
        if state.guarding || state.tactics.riposte {
            return MotionId::GuardImpact;
        }
        return if pose.recoil > 22.0 {
            MotionId::HitstunHeavy
        } else {
            MotionId::HitstunFront
        };
    }
    if state.phase == Phase::PlayerActing {
        return match state.player_action {
            Some(PlayerAction::Attack) => {
                if state.tactics.last_hit.counter {
                    MotionId::CounterRiposte
                } else if state.tactics.last_hit.broke {
                    MotionId::BreakerStrike
                } else if state.tactics.last_hit.exposed {
                    MotionId::PursuitFinisher
                } else {
                    match combo_step % 3 {
                        0 => MotionId::SlashCombo1,
                        1 => MotionId::SlashCombo2,
                        _ => MotionId::SlashCombo3,
                    }
                }
            }
            Some(PlayerAction::Combo) => MotionId::DualCoopSlash,
            Some(PlayerAction::Spell) => {
                if state.spell_contact_secs <= 0.01 {
                    MotionId::CastWardShield
                } else {
                    MotionId::CastBolt
                }
            }
            Some(PlayerAction::Guard) => MotionId::GuardBrace,
            Some(PlayerAction::Item) => MotionId::UsePotion,
            Some(PlayerAction::Flee) => MotionId::FleeDash,
            None => MotionId::IdleCombat,
        };
    }
    if state.guarding {
        MotionId::GuardBrace
    } else if state.tactics.riposte {
        MotionId::ParryReady
    } else if stats.hp * 10 <= stats.max_hp.max(1) * 3 {
        MotionId::IdleInjured
    } else {
        MotionId::IdleCombat
    }
}

fn select_enemy_motion(
    state: &BattleState,
    pose: feel::Pose,
    hit_stopped: bool,
    phase2_just_shifted: bool,
) -> MotionId {
    if state.phase == Phase::Won || state.enemy.hp <= 0 {
        return MotionId::EnemyDissolve;
    }
    if phase2_just_shifted {
        return MotionId::BossPhaseShift;
    }
    if pose.hurt > 0.0 {
        if hit_stopped {
            return MotionId::HitstopFreeze;
        }
        if state.tactics.broken {
            return MotionId::EnemyStaggerCollapse;
        }
        return if pose.recoil > 22.0 {
            MotionId::HitstunHeavy
        } else {
            MotionId::HitstunFront
        };
    }
    if state.phase == Phase::EnemyActing && state.enemy_attacked {
        return match state.executing_intent {
            EnemyIntent::Special => MotionId::EnemySpecialUnleash,
            EnemyIntent::Heavy | EnemyIntent::Strike => MotionId::EnemyLungeBite,
            EnemyIntent::Drain => MotionId::EnemyDrainHex,
            EnemyIntent::Brace => MotionId::EnemyIronBrace,
            EnemyIntent::Charge => MotionId::BossTelegraph,
            EnemyIntent::Gather => MotionId::GatherQi,
        };
    }
    if state.tactics.broken {
        return MotionId::EnemyStaggerCollapse;
    }
    if state.statuses.frozen {
        return MotionId::AilmentFrozen;
    }
    if state.statuses.stunned {
        return MotionId::AilmentFeared;
    }
    if state.statuses.burn.turns > 0 {
        return MotionId::AilmentBurning;
    }
    if state.statuses.poison.turns > 0 {
        return MotionId::AilmentPoisoned;
    }
    if state.tactics.exposed {
        return MotionId::AilmentVulnerable;
    }
    match state.intent {
        EnemyIntent::Charge => {
            if matches!(state.encounter_kind, EncounterKind::Boss(_)) {
                MotionId::BossTelegraph
            } else {
                MotionId::EnemyHeavyWindup
            }
        }
        EnemyIntent::Special | EnemyIntent::Heavy => MotionId::EnemyHeavyWindup,
        EnemyIntent::Brace => MotionId::EnemyIronBrace,
        EnemyIntent::Gather => MotionId::GatherQi,
        EnemyIntent::Drain => MotionId::ChannelSpell,
        EnemyIntent::Strike => {
            if state.boss_phase2 {
                MotionId::EnemyEnragePulse
            } else {
                MotionId::IdleCombat
            }
        }
    }
}

fn select_companion_motion(
    kind: BattleCompanionKind,
    phase: Phase,
    action: Option<PlayerAction>,
) -> MotionId {
    match phase {
        Phase::Won => MotionId::EmoteCheer,
        Phase::EnemyActing => MotionId::EmoteGuardAlly,
        Phase::PlayerActing => match (kind, action) {
            (
                BattleCompanionKind::Linger,
                Some(PlayerAction::Combo | PlayerAction::Spell | PlayerAction::Item),
            ) => MotionId::EmoteHealAssist,
            (
                BattleCompanionKind::SwordSister,
                Some(PlayerAction::Attack | PlayerAction::Spell | PlayerAction::Combo),
            ) => MotionId::EmoteFollowupReady,
            (BattleCompanionKind::SpiritWitch, Some(PlayerAction::Spell | PlayerAction::Combo)) => {
                MotionId::CastBuffAura
            }
            _ => MotionId::IdleCombat,
        },
        _ => MotionId::IdleCombat,
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_battle_animations(
    mut commands: Commands,
    time: Res<Time>,
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    anims: Res<AnimationAssets>,
    mut combo_step: Local<u32>,
    mut last_phase: Local<Option<Phase>>,
    mut seen_phase2: Local<bool>,
    mut hero: Query<
        (
            &mut Sprite,
            &mut SpriteAnimation,
            &mut Transform,
            Option<&mut MotionState2d>,
        ),
        (
            With<BattleHero>,
            Without<BattleCompanion>,
            Without<BattleEnemy>,
        ),
    >,
    mut companions: Query<
        (
            &mut BattleCompanion,
            &mut Transform,
            &mut Sprite,
            &mut SpriteAnimation,
            Option<&mut MotionState2d>,
        ),
        (
            With<BattleCompanion>,
            Without<BattleHero>,
            Without<BattleEnemy>,
        ),
    >,
    mut enemy: Query<
        (
            &mut Transform,
            &mut BattleEnemyMotion,
            &mut Sprite,
            Option<&enemy_animation::EnemyAtlas>,
            Option<&mut MotionState2d>,
        ),
        (
            With<BattleEnemy>,
            Without<BattleHero>,
            Without<BattleCompanion>,
        ),
    >,
) {
    let real_dt = time.delta_secs().max(0.0);
    let battle_dt = feel.dt();
    let hit_stopped = feel.is_hit_stopped();
    let phase_entered = *last_phase != Some(state.phase);
    if phase_entered && state.phase == Phase::PlayerActing {
        *combo_step = combo_step.wrapping_add(1);
        if matches!(
            state.player_action,
            Some(PlayerAction::Attack | PlayerAction::Combo)
        ) {
            motion::spawn_dust_puffs(
                &mut commands,
                HERO_POS + Vec3::new(-18.0, -86.0, 0.0),
                Vec2::X,
                4,
                Color::srgba(0.86, 0.82, 0.72, 0.52),
                AppState::Battle,
            );
        }
    }
    *last_phase = Some(state.phase);

    if !state.boss_phase2 {
        *seen_phase2 = false;
    }
    let phase2_just_shifted = state.boss_phase2 && !*seen_phase2;
    if phase2_just_shifted {
        *seen_phase2 = true;
    }

    if let Ok((mut sprite, mut animation, mut transform, mut motion_state)) = hero.single_mut() {
        // Anticipation coil, explosive eased dash to the contact frame, planted impact hold,
        // and athletic backstep hop — with atlas keyframes locked 1:1 to `phase_progress` so
        // the hero never slides backward in Idle pose or re-raises his sword after landing.
        let acting = state.phase == Phase::PlayerActing;
        let attacking = acting
            && matches!(
                state.player_action,
                Some(PlayerAction::Attack | PlayerAction::Combo)
            );
        let p = phase_progress(state.timer, state.phase_duration.max(0.001));
        if attacking {
            animation::set_phase_frame(
                &anims,
                &mut sprite,
                &mut animation,
                AnimationClip::HeroAttack,
                hero_attack_frame(p),
            );
        } else {
            animation::set_clip(&anims, &mut sprite, &mut animation, AnimationClip::HeroIdle);
        }
        let step = if attacking { hero_attack_step(p) } else { 0.0 };
        let hop_y = if attacking { hero_attack_hop_y(p) } else { 0.0 };
        // Struck only on the enemy's contact frame, pushed away from it.
        let pose = feel.pose(Target::Hero);
        let m_pose = if let Some(ms) = motion_state.as_deref_mut() {
            let desired = select_hero_motion(&state, &stats, pose, hit_stopped, *combo_step);
            ms.set_base(MotionId::IdleCombat);
            if desired == MotionId::HitstopFreeze || phase_entered || desired.meta().looping {
                ms.force(desired);
            } else {
                ms.request(desired);
            }
            let dt = if desired == MotionId::HitstopFreeze {
                real_dt
            } else {
                battle_dt
            };
            ms.advance(dt)
        } else {
            motion::Pose2d::IDENTITY
        };
        let scale_x = pose.squash.x * m_pose.scale.x;
        let scale_y = pose.squash.y * m_pose.scale.y;
        let foot_fix_y = (scale_y - 1.0) * 92.0;
        transform.translation.x =
            HERO_POS.x + step - pose.recoil * 0.8 + pose.tremor.x + m_pose.offset.x * 0.65;
        transform.translation.y =
            HERO_POS.y + hop_y + foot_fix_y + pose.tremor.y + m_pose.offset.y * 0.65;
        transform.rotation = Quat::from_rotation_z(m_pose.rotation);
        transform.scale = Vec3::new(scale_x, scale_y, 1.0);
        let base_color = if pose.hurt > 0.0 && state.tactics.riposte {
            Color::srgb(1.0, 0.94, 0.72)
        } else {
            hit_tint(pose, 1.0)
        };
        sprite.color = motion::blend_pose_tint(base_color, m_pose.tint_flash);
    }

    for (mut companion, mut transform, mut sprite, mut animation, mut motion_state) in
        &mut companions
    {
        companion.age += battle_dt;
        let visual_phase = if (state.phase == Phase::EnemyActing && !state.enemy_attacked)
            || (state.phase == Phase::PlayerActing && state.tactics.last_hit.damage == 0)
        {
            Phase::Menu
        } else {
            state.phase
        };
        let phase_p = phase_progress(state.timer, state.phase_duration.max(0.001));
        let motion_timer = state.timer / state.phase_duration.max(0.001)
            * if visual_phase == Phase::EnemyActing {
                0.9
            } else {
                0.8
            };
        let (offset, scale, tint) = companion_motion(
            companion.kind,
            visual_phase,
            state.player_action,
            motion_timer,
            companion.age,
        );
        let desired_motion =
            select_companion_motion(companion.kind, visual_phase, state.player_action);
        let c_id = companion.kind.to_companion();
        if visual_phase == Phase::PlayerActing && desired_motion != MotionId::IdleCombat {
            animation::set_phase_frame(
                &anims,
                &mut sprite,
                &mut animation,
                AnimationClip::CompanionAction(c_id),
                companion_action_frame(phase_p),
            );
        } else if visual_phase == Phase::EnemyActing {
            // Hold defensive crouch-guard frame 0 instead of swinging offensively when attacked!
            animation::set_phase_frame(
                &anims,
                &mut sprite,
                &mut animation,
                AnimationClip::CompanionAction(c_id),
                0,
            );
        } else {
            animation::set_clip(
                &anims,
                &mut sprite,
                &mut animation,
                AnimationClip::CompanionIdle(c_id),
            );
        }
        let m_pose = if let Some(ms) = motion_state.as_deref_mut() {
            ms.set_base(MotionId::IdleCombat);
            if desired_motion.meta().looping {
                ms.force(desired_motion);
            } else {
                ms.request(desired_motion);
            }
            ms.advance(battle_dt)
        } else {
            motion::Pose2d::IDENTITY
        };

        let scale_x = scale * m_pose.scale.x;
        let scale_y = scale * m_pose.scale.y;
        let foot_fix_y = (scale_y - 1.0) * 88.0;
        transform.translation.x = companion.origin.x + offset.x + m_pose.offset.x * 0.55;
        transform.translation.y =
            companion.origin.y + offset.y + foot_fix_y + m_pose.offset.y * 0.55;
        transform.rotation = Quat::from_rotation_z(m_pose.rotation * 0.75);
        transform.scale = Vec3::new(scale_x, scale_y, 1.0);
        sprite.color = motion::blend_pose_tint(tint, m_pose.tint_flash);
    }

    if let Ok((mut transform, mut motion_comp, mut sprite, atlas, mut motion_state)) =
        enemy.single_mut()
    {
        motion_comp.age += battle_dt;
        let breath = (motion_comp.age * 2.0).sin();
        let non_attack_coil = state.phase == Phase::EnemyActing && !state.enemy_attacked;
        let visual_phase = if non_attack_coil {
            Phase::Menu
        } else {
            state.phase
        };
        let p = phase_progress(state.timer, state.phase_duration.max(0.001));
        let (x, y, scale) = enemy_phase_motion(visual_phase, p);
        let coil_pulse = if non_attack_coil {
            (std::f32::consts::PI * p).sin()
        } else {
            0.0
        };
        // The hit reaction starts on the visible contact, never at the command.
        let pose = feel.pose(Target::Enemy);
        let m_pose = if let Some(ms) = motion_state.as_deref_mut() {
            let desired = select_enemy_motion(&state, pose, hit_stopped, phase2_just_shifted);
            ms.set_base(MotionId::IdleCombat);
            if desired == MotionId::HitstopFreeze
                || phase2_just_shifted
                || desired == MotionId::EnemyDissolve
                || desired.meta().looping
            {
                ms.force(desired);
            } else {
                ms.request(desired);
            }
            let dt = if desired == MotionId::HitstopFreeze {
                real_dt
            } else {
                battle_dt
            };
            ms.advance(dt)
        } else {
            motion::Pose2d::IDENTITY
        };
        let scale_x = (scale + coil_pulse * 0.05) * pose.squash.x * m_pose.scale.x;
        let scale_y = (scale + breath * 0.008 - coil_pulse * 0.06) * pose.squash.y * m_pose.scale.y;
        let foot_fix_y = (scale_y - 1.0) * 90.0;
        transform.translation.x =
            motion_comp.origin.x + x + pose.recoil + pose.tremor.x + m_pose.offset.x * 0.75;
        transform.translation.y = motion_comp.origin.y
            + y
            + foot_fix_y
            + pose.recoil * 0.15
            + pose.tremor.y
            + m_pose.offset.y * 0.75;
        transform.rotation = Quat::from_rotation_z(m_pose.rotation * 0.85);
        transform.scale = Vec3::new(scale_x, scale_y, 1.0);
        let base_color = enemy_primary_color(state.phase, pose);
        sprite.color = motion::blend_pose_tint(base_color, m_pose.tint_flash);
        if atlas.is_some() {
            enemy_animation::update(
                &mut sprite,
                &state,
                motion_comp.age,
                feel.reaction_progress(Target::Enemy),
            );
        }
    }
}

/// Hero sword step: anticipation coil, cubic ease-out dash to the contact frame,
/// planted `弓步` impact hold, then smoothstep athletic backstep recovery.
fn hero_attack_step(p: f32) -> f32 {
    let reach = ENEMY_POS.x - HERO_POS.x - 120.0;
    let contact = feel::ATTACK_CONTACT_FRACTION;
    if p < 0.11 {
        -16.0 * (std::f32::consts::FRAC_PI_2 * (p / 0.11)).sin()
    } else if p < contact {
        let t = (p - 0.11) / (contact - 0.11);
        let ease = 1.0 - (1.0 - t).powi(3);
        -16.0 + (reach + 16.0) * ease
    } else if p < 0.62 {
        reach
    } else {
        let t = ((p - 0.62) / 0.38).clamp(0.0, 1.0);
        let smooth = t * t * (3.0 - 2.0 * t);
        reach * (1.0 - smooth)
    }
}

fn hero_attack_hop_y(p: f32) -> f32 {
    let contact = feel::ATTACK_CONTACT_FRACTION;
    if (0.11..contact).contains(&p) {
        let t = (p - 0.11) / (contact - 0.11);
        12.0 * (std::f32::consts::PI * t).sin()
    } else if p >= 0.62 {
        let t = ((p - 0.62) / 0.38).clamp(0.0, 1.0);
        16.0 * (std::f32::consts::PI * t).sin()
    } else {
        0.0
    }
}

fn hero_attack_frame(p: f32) -> usize {
    if p < 0.05 {
        0
    } else if p < 0.12 {
        1
    } else if p < 0.23 {
        2
    } else if p < 0.35 {
        3
    } else if p < 0.54 {
        4
    } else if p < 0.66 {
        5
    } else if p < 0.85 {
        6
    } else {
        7
    }
}

fn companion_action_frame(p: f32) -> usize {
    if p < 0.08 {
        0
    } else if p < 0.17 {
        1
    } else if p < 0.27 {
        2
    } else if p < 0.42 {
        3
    } else if p < 0.60 {
        4
    } else if p < 0.75 {
        5
    } else if p < 0.90 {
        6
    } else {
        7
    }
}

/// Brightness pop on the contact frame, then a red tint that fades with the
/// recoil. Channels above 1.0 brighten the sprite's own texture.
fn hit_tint(pose: feel::Pose, alpha: f32) -> Color {
    let flash = pose.flash * 1.6;
    let hurt = pose.hurt * (1.0 - pose.flash) * 0.38;
    Color::srgba(1.0 + flash, 1.0 + flash - hurt, 1.0 + flash - hurt, alpha)
}

fn enemy_primary_image(def: &EnemyDef) -> &'static str {
    def.image
}

fn enemy_primary_size(def: &EnemyDef) -> f32 {
    def.size
}

/// Enemy body motion for its own turn: a coiled pull-back, an explosive pounce
/// across the arena peaking on `ENEMY_CONTACT_FRACTION`, then an eased retreat.
fn enemy_phase_motion(phase: Phase, p: f32) -> (f32, f32, f32) {
    match phase {
        Phase::EnemyActing => {
            let contact = feel::ENEMY_CONTACT_FRACTION;
            let lunge = if p < 0.20 {
                -0.18 * (std::f32::consts::PI * p / 0.20).sin()
            } else if p < contact {
                1.0 - (1.0 - (p - 0.20) / (contact - 0.20)).powi(3)
            } else {
                let back = (p - contact) / (1.0 - contact);
                1.0 - back * back * (3.0 - 2.0 * back)
            };
            let arc_y = if lunge > 0.0 {
                (12.0 * (std::f32::consts::PI * lunge.clamp(0.0, 1.0)).sin()).max(0.0)
            } else {
                4.0 * lunge
            };
            (-165.0 * lunge, arc_y, 1.0 + 0.08 * lunge)
        }
        Phase::Won => (0.0, -10.0, 0.93),
        Phase::Menu | Phase::PlayerActing | Phase::Lost | Phase::Fled => (0.0, 0.0, 1.0),
    }
}

fn companion_motion(
    kind: BattleCompanionKind,
    phase: Phase,
    action: Option<PlayerAction>,
    timer: f32,
    age: f32,
) -> (Vec2, f32, Color) {
    let idle = (age * 2.4 + companion_phase_offset(kind)).sin();
    // Keep resting boots planted cleanly on the arena floor (no mid-air sine-wave levitation!).
    let mut offset = Vec2::ZERO;
    let mut scale = 1.0 + idle * 0.006;
    let mut color = companion_tint(kind, 0.0);

    match phase {
        Phase::PlayerActing => {
            let p = phase_progress(timer, 0.8);
            let pulse = (std::f32::consts::PI * p).sin();
            match (kind, action) {
                (
                    BattleCompanionKind::SwordSister,
                    Some(PlayerAction::Attack | PlayerAction::Spell),
                ) => {
                    offset.x += 126.0 * pulse;
                    offset.y += 16.0 * pulse;
                    scale += 0.055 * pulse;
                    color = companion_tint(kind, pulse);
                }
                (BattleCompanionKind::SwordSister, Some(PlayerAction::Combo)) => {
                    offset.x += 138.0 * pulse;
                    offset.y += 18.0 * pulse;
                    scale += 0.062 * pulse;
                    color = companion_tint(kind, pulse);
                }
                (BattleCompanionKind::Linger, Some(PlayerAction::Combo)) => {
                    offset.x += 22.0 * pulse;
                    offset.y += 24.0 * pulse;
                    scale += 0.050 * pulse;
                    color = companion_tint(kind, pulse);
                }
                (BattleCompanionKind::Linger, Some(PlayerAction::Spell | PlayerAction::Item)) => {
                    offset.x += 14.0 * pulse;
                    offset.y += 18.0 * pulse;
                    scale += 0.040 * pulse;
                    color = companion_tint(kind, pulse);
                }
                (
                    BattleCompanionKind::SpiritWitch,
                    Some(PlayerAction::Spell | PlayerAction::Combo),
                ) => {
                    offset.x += 48.0 * pulse;
                    offset.y += 28.0 * pulse;
                    scale += 0.048 * pulse;
                    color = companion_tint(kind, pulse);
                }
                _ => {}
            }
        }
        Phase::EnemyActing => {
            let p = phase_progress(timer, 0.9);
            let brace = (std::f32::consts::PI * p).sin();
            offset.x -= 8.0 * brace;
            offset.y -= 2.0 * brace;
            scale -= 0.015 * brace;
        }
        Phase::Menu | Phase::Won | Phase::Lost | Phase::Fled => {}
    }

    (offset, scale.max(0.86), color)
}

fn companion_tint(kind: BattleCompanionKind, pulse: f32) -> Color {
    match kind {
        BattleCompanionKind::Linger => Color::srgba(1.0 - pulse * 0.10, 1.0, 1.0, 1.0),
        BattleCompanionKind::SwordSister => {
            Color::srgba(1.0, 1.0 - pulse * 0.08, 1.0 - pulse * 0.14, 1.0)
        }
        BattleCompanionKind::SpiritWitch => {
            Color::srgba(1.0 - pulse * 0.18, 1.0, 1.0 - pulse * 0.10, 1.0)
        }
    }
}

fn companion_phase_offset(kind: BattleCompanionKind) -> f32 {
    match kind {
        BattleCompanionKind::Linger => 0.7,
        BattleCompanionKind::SwordSister => 1.4,
        BattleCompanionKind::SpiritWitch => 2.1,
    }
}

fn phase_progress(timer: f32, duration: f32) -> f32 {
    (1.0 - timer / duration).clamp(0.0, 1.0)
}

fn enemy_primary_color(phase: Phase, pose: feel::Pose) -> Color {
    match phase {
        Phase::Won => Color::srgba(0.70, 0.78, 0.92, 0.34),
        _ if pose.flash > 0.0 || pose.hurt > 0.0 => hit_tint(pose, 0.98),
        Phase::EnemyActing => Color::srgba(1.0, 0.96, 0.86, 1.0),
        _ => Color::srgba(1.0, 1.0, 1.0, 0.98),
    }
}

fn update_battle_effects(
    feel: Res<BattleFeel>,
    mut commands: Commands,
    mut effects: Query<(
        Entity,
        &mut BattleEffect,
        &mut Sprite,
        &mut Transform,
        &mut Visibility,
    )>,
) {
    let dt = feel.dt();
    for (entity, mut effect, mut sprite, mut transform, mut visibility) in &mut effects {
        effect.age += dt;
        if effect.age < -feel::CONTACT_EPSILON_SECS {
            continue;
        }
        effect.age = effect.age.max(0.0);
        visibility.set_if_neq(Visibility::Inherited);
        let p = (effect.age / effect.duration).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - p).powi(3);

        transform.scale = Vec3::splat(effect.start_scale.lerp(effect.end_scale, eased));
        if effect.spin != 0.0 {
            transform.rotate_z(effect.spin * dt);
        }

        // Fade from the authored alpha; multiplying the live value every
        // frame made effects vanish sooner at higher frame rates.
        let base = *effect.alpha.get_or_insert(sprite.color.alpha());
        let fade = if p < 0.68 {
            1.0
        } else {
            1.0 - ((p - 0.68) / 0.32).clamp(0.0, 1.0)
        };
        sprite.color.set_alpha(base * fade);

        if effect.age >= effect.duration {
            commands.entity(entity).despawn();
        }
    }
}

fn update_floating_combat_text(
    feel: Res<BattleFeel>,
    mut commands: Commands,
    mut texts: Query<(
        Entity,
        &mut FloatingCombatText,
        &mut Transform,
        &mut TextColor,
        &mut Text2dShadow,
        &mut Visibility,
    )>,
) {
    let dt = feel.dt();
    for (entity, mut floating, mut transform, mut color, mut shadow, mut visibility) in &mut texts {
        floating.age += dt;
        if floating.age < -feel::CONTACT_EPSILON_SECS {
            continue;
        }
        floating.age = floating.age.max(0.0);
        visibility.set_if_neq(Visibility::Inherited);
        floating.velocity.y -= floating.gravity * dt;
        transform.translation.x += floating.velocity.x * dt;
        transform.translation.y += floating.velocity.y * dt;
        transform.scale = Vec3::splat(float_text_scale(floating.pop, floating.age));

        let p = (floating.age / floating.duration).clamp(0.0, 1.0);
        let fade = float_text_alpha(p);
        *color = TextColor(floating.color.with_alpha(floating.color.alpha() * fade));
        shadow.color.set_alpha(0.85 * fade);

        if floating.age >= floating.duration {
            commands.entity(entity).despawn();
        }
    }
}

/// Ballistic overshoot pop: snaps past `1.0 + pop * 1.18` in 45ms, then
/// settles elastically back to `1.0` within 0.22s.
fn float_text_scale(pop: f32, age: f32) -> f32 {
    if pop <= 0.0 {
        return 1.0;
    }
    let age = age.max(0.0);
    if age < 0.045 {
        let u = age / 0.045;
        1.0 + pop * 1.18 * (1.0 - (1.0 - u).powi(3))
    } else if age < 0.22 {
        let u = (age - 0.045) / 0.175;
        let settle = (1.0 - u).powi(2);
        let rebound = (u * std::f32::consts::PI * 1.5).cos();
        (1.0 + pop * 1.18 * settle * (0.78 + 0.22 * rebound)).max(0.92)
    } else {
        1.0
    }
}

/// Late snap-fade: damage numbers remain fully crisp through 72% of their arc,
/// then snap cleanly out in the final 28%.
fn float_text_alpha(progress: f32) -> f32 {
    let p = progress.clamp(0.0, 1.0);
    if p <= 0.72 {
        1.0
    } else if p >= 1.0 {
        0.0
    } else {
        let u = (p - 0.72) / 0.28;
        (1.0 - u * u).clamp(0.0, 1.0)
    }
}

// ---------------------------------------------------------------------------
// UI refresh
// ---------------------------------------------------------------------------

fn sync_status_vfx_state(state: Res<BattleState>, mut vfx: ResMut<StatusVfxState>) {
    *vfx = StatusVfxState {
        poison_stacks: state.statuses.poison.stacks,
        burn_turns: state.statuses.burn.turns,
        frozen: state.statuses.frozen,
        stunned: state.statuses.stunned,
    };
}

// ---------------------------------------------------------------------------
// 二十式仙术秘卷:逐招结算与独立特效
// ---------------------------------------------------------------------------

use super::roguelike::skill::{self, SkillKind, SkillStatus};

/// Preserve the first three chapters; practiced skills grow from chapter four.
pub fn skill_mastery_bonus(run: &RunState) -> i32 {
    let chapter = run.chapter.min(6);
    chapter.saturating_sub(2) as i32 * 2 + chapter.saturating_sub(4) as i32 * 2
}

pub fn skill_cost(id: skill::SkillId, run: &RunState) -> i32 {
    (skill::skill(id).cost + run.spell_cost_delta() + run.hex_spell_cost_delta()).max(2)
}

/// Apply offensive bonuses once per cast, including multi-hit skills.
fn skill_hit_damage(state: &mut BattleState, run: &RunState, raw: i32, kind: StrikeKind) -> i32 {
    let camp = run_camp_damage_bonus(state.run_camp_tactic, PlayerAction::Spell);
    let multiplier = run.hunter_multiplier(run.current_fight.unwrap_or(FightRank::Normal));
    let damage = ((raw + run.spell_bonus() + camp) as f32 * multiplier).round() as i32;
    tactical_damage(state, damage, kind)
}

fn spawn_skill_damage_text(
    commands: &mut Commands,
    font: &GameFont,
    state: &BattleState,
    amount: i32,
) {
    spawn_damage_text(
        commands,
        font,
        ENEMY_POS + Vec3::new(104.0, 76.0, 0.0),
        amount,
        Contact::of(&state, PlayerAction::Spell),
    );
}

/// 施放一式技能:扣灵、结算、叠气势。返回 false 表示灵力不足未施放。
#[allow(clippy::too_many_arguments)]
fn cast_skill(
    commands: &mut Commands,
    font: &GameFont,
    lights: &LightingAssets,
    vfx_assets: &SkillVfxAssets,
    color_materials: &mut Assets<ColorMaterial>,
    state: &mut BattleState,
    stats: &mut PlayerStats,
    run: &super::roguelike::RunState,
    rng: &mut Rng,
    id: skill::SkillId,
) -> bool {
    let def = skill::skill(id);
    let cost = skill_cost(id, run);
    if stats.mp < cost {
        state.message = format!("灵力不足,施展不出「{}」(需 {cost} 灵)。", def.name());
        return false;
    }
    stats.mp -= cost;
    state.spell_contact_secs = skill_vfx::contact_secs(def.vfx);
    let hex_spell = run.hex_spell_bonus();
    let base = (def.power + skill_mastery_bonus(run) + hex_spell + rng.range(-2, 3)).max(1);
    let name = def.name();
    let strike_kind = if matches!(
        def.kind,
        SkillKind::Bind | SkillKind::Flurry | SkillKind::Stun
    ) {
        StrikeKind::Breaker
    } else {
        StrikeKind::Spell
    };
    let before_hp = state.enemy.hp;
    match def.kind {
        SkillKind::Slash | SkillKind::Burst => {
            let dmg = (base - state.enemy.def / 2).max(2);
            let dmg = skill_hit_damage(state, run, dmg, strike_kind);
            state.enemy.hp -= dmg;
            state.message = format!("「{name}」剑气迸发,造成 {dmg} 点元素伤害!");
            spawn_skill_damage_text(commands, font, state, dmg);
        }
        SkillKind::Corrode => {
            let dmg = (base - state.enemy.def / 3).max(2);
            let dmg = skill_hit_damage(state, run, dmg, strike_kind);
            state.enemy.hp -= dmg;
            state.message = format!("「{name}」蚀入妖躯,造成 {dmg} 点伤害!");
            spawn_skill_damage_text(commands, font, state, dmg);
        }
        SkillKind::Bind => {
            let dmg = (base - state.enemy.def / 3).max(2);
            let dmg = skill_hit_damage(state, run, dmg, strike_kind);
            state.enemy.hp -= dmg;
            state.enemy.def = (state.enemy.def - 3).max(0);
            state.message = format!("「{name}」缠住妖物,造成 {dmg} 点伤害并削去 3 点防御!");
            spawn_skill_damage_text(commands, font, state, dmg);
        }
        SkillKind::Drain => {
            let dmg = (base - state.enemy.def / 2).max(2);
            let dmg = skill_hit_damage(state, run, dmg, strike_kind);
            state.enemy.hp -= dmg;
            let heal = (dmg / 2).min(stats.max_hp - stats.hp).max(0);
            stats.hp += heal;
            state.message = format!("「{name}」摄取精魄,造成 {dmg} 点伤害,吸回 {heal} 点气血!");
            spawn_skill_damage_text(commands, font, state, dmg);
            if heal > 0 {
                spawn_heal_text(commands, font, HERO_POS + Vec3::new(10.0, 100.0, 0.0), heal);
            }
        }
        SkillKind::Flurry => {
            let hits = rng.range(2, 3);
            let mut total = 0;
            for _ in 0..hits {
                total += (base - state.enemy.def / 2 + rng.range(-1, 2)).max(1);
            }
            let total = skill_hit_damage(state, run, total, strike_kind);
            state.enemy.hp -= total;
            state.message = format!("「{name}」连绵 {hits} 段,共造成 {total} 点伤害!");
            spawn_skill_damage_text(commands, font, state, total);
        }
        SkillKind::Ward => {
            state.tactics.wait();
            state.player_shield = state.player_shield.max(base);
            state.message = format!("「{name}」结成 {base} 点灵光护罩,先于气血抵伤。");
        }
        SkillKind::Mend => {
            state.tactics.wait();
            let heal = base.min(stats.max_hp - stats.hp).max(0);
            stats.hp += heal;
            state.message = format!("「{name}」灵息回环,恢复 {heal} 点气血。");
            if heal > 0 {
                spawn_heal_text(commands, font, HERO_POS + Vec3::new(10.0, 100.0, 0.0), heal);
            }
        }
        SkillKind::Stun => {
            let dmg = (base - state.enemy.def / 3).max(2);
            let dmg = skill_hit_damage(state, run, dmg, strike_kind);
            state.enemy.hp -= dmg;
            state.message = format!("「{name}」轰然震荡,造成 {dmg} 点伤害!");
            spawn_skill_damage_text(commands, font, state, dmg);
        }
        SkillKind::Execute => {
            let low = state.enemy.hp * 10 < state.enemy.max_hp * 3;
            let mut dmg = (base - state.enemy.def / 2).max(2);
            if low {
                dmg *= 2;
            }
            let dmg = skill_hit_damage(state, run, dmg, strike_kind);
            state.enemy.hp -= dmg;
            state.message = if low {
                format!("「{name}」诛机已现——{dmg} 点致命一击!")
            } else {
                format!("「{name}」落下,造成 {dmg} 点伤害。")
            };
            spawn_skill_damage_text(commands, font, state, dmg);
        }
    }
    if !matches!(def.kind, SkillKind::Ward | SkillKind::Mend) {
        let camp_damage = run_camp_damage_bonus(state.run_camp_tactic, PlayerAction::Spell);
        append_run_camp_damage_line(&mut state.message, state.run_camp_tactic, camp_damage);
        let bonus = run.spell_bonus();
        if bonus > 0 {
            state
                .message
                .push_str(&format!("\n【御剑心诀】法宝助术，伤害 +{bonus}。"));
        }
    }
    if state.enemy.hp > 0
        && let Some(status) = def.status
    {
        let status_line = apply_skill_status(state, status, rng);
        state.message.push_str(&status_line);
    }
    skill_vfx::spawn_skill_vfx(
        commands,
        color_materials,
        vfx_assets,
        lights,
        def.vfx,
        HERO_POS + Vec3::new(18.0, 38.0, 2.4),
        ENEMY_POS + Vec3::new(0.0, 12.0, 2.5),
    );
    state.momentum = (state.momentum + 1).min(MOMENTUM_MAX);
    if let Some(line) = mirror_backlash(state, stats, (before_hp - state.enemy.hp).max(0)) {
        state.message.push_str(&line);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::roguelike::RunChapterVow;
    use crate::game::roguelike::graph::NodeKind;

    pub(super) fn status_test_state(encounter_kind: EncounterKind) -> BattleState {
        BattleState {
            enemy: EnemyInstance {
                name: "试炼妖".into(),
                hp: 100,
                max_hp: 100,
                atk: 8,
                def: 2,
                gold: 0,
            },
            encounter_kind,
            phase: Phase::PlayerActing,
            timer: 0.0,
            enemy_turns: 0,
            tactics: Tactics::new(
                EnemyStyle::Assault,
                matches!(encounter_kind, EncounterKind::Boss(_)),
            ),
            executing_intent: EnemyIntent::Strike,
            enemy_attacked: false,
            phase_duration: 0.8,
            menu_index: 0,
            player_action: Some(PlayerAction::Spell),
            spell_contact_secs: feel::BASIC_SPELL_CONTACT_SECS,
            intent: EnemyIntent::Strike,
            guarding: false,
            momentum: 0,
            boss_phase2: false,
            boss_heal_remaining: 25,
            eclipse_heart: false,
            hex_first_hit_used: false,
            skill_menu: false,
            skill_cursor: 0,
            player_shield: 0,
            statuses: EnemyStatuses::default(),
            message: String::new(),
            run_camp_tactic: None,
        }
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
        assert!(state.message.contains("未能出手"));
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
        assert!(state.message.contains("行动后爆燃"));
    }

    #[test]
    fn boss_gains_one_turn_of_freeze_immunity_after_thawing() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::MountainFiend));
        let mut stats = PlayerStats::default();
        let mut rng = Rng::default();
        apply_skill_status(&mut state, SkillStatus::Freeze { chance: 1.0 }, &mut rng);
        assert!(state.statuses.frozen);

        let frozen_turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        assert_eq!(frozen_turn.control, Some(StatusBurstKind::Freeze));
        assert_eq!(state.statuses.freeze_immunity, 1);

        let resisted =
            apply_skill_status(&mut state, SkillStatus::Freeze { chance: 1.0 }, &mut rng);
        assert!(resisted.contains("抗冻"));
        assert!(!state.statuses.frozen);

        state.phase = Phase::PlayerActing;
        let _ = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        assert_eq!(state.statuses.freeze_immunity, 0);
        apply_skill_status(&mut state, SkillStatus::Freeze { chance: 1.0 }, &mut rng);
        assert!(state.statuses.frozen);
    }

    #[test]
    fn spell_turn_outlasts_the_landing_of_a_long_choreography() {
        let mut state = status_test_state(EncounterKind::Random);
        state.spell_contact_secs = skill_vfx::contact_secs(skill::VfxStyle::Starfall);
        start_player_acting(&mut state, PlayerAction::Spell);
        assert!(state.phase_duration >= state.spell_contact_secs + SPELL_SETTLE_SECS);

        state.spell_contact_secs = skill_vfx::contact_secs(skill::VfxStyle::StormChain);
        start_player_acting(&mut state, PlayerAction::Spell);
        assert_eq!(state.phase_duration, action_duration(PlayerAction::Spell));
    }

    /// A run past the first meeting, so Linger travels along.
    fn run_with_linger() -> RunState {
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
        EnemyInstance {
            name: "试炼妖".into(),
            hp: 40,
            max_hp: 40,
            atk: 1,
            def: 4,
            gold: 0,
        }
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
    fn support_message_names_who_helped() {
        let both = party_support_message(Some(5), Some(4));
        assert!(both.contains("赵灵儿") && both.contains("恢复 5 点气血"));
        assert!(both.contains("南瑶 叩响袖中铜铃，回稳 4 点灵力"));
        let witch = party_support_message(None, Some(2));
        assert!(!witch.contains("赵灵儿"));
        assert!(witch.contains("南瑶 叩响袖中铜铃，回稳 2 点灵力"));
        assert_eq!(party_support_message(None, None), "你的回合，请选择行动。");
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
        let mut enemy = EnemyInstance {
            name: "赤鬼山妖".into(),
            hp: 100,
            max_hp: 100,
            atk: 30,
            def: 6,
            gold: 0,
        };
        let mut message = "一只赤鬼山妖拦住了去路！".to_string();

        apply_run_chapter_vow_to_boss(
            &run,
            EncounterKind::Boss(BossKind::MountainFiend),
            &mut enemy,
            &mut message,
        );

        assert_eq!(enemy.max_hp, 100);
        assert_eq!(enemy.atk, 27);
        assert!(message.contains("本卷誓记·护心誓"));

        run.next_chapter(&mut rng);
        run.record_chapter_vow(1, RunChapterVow::Resolve);
        let mut boss = EnemyInstance {
            name: "月魄妖".into(),
            hp: 100,
            max_hp: 100,
            atk: 30,
            def: 7,
            gold: 0,
        };
        let mut boss_message = String::new();
        apply_run_chapter_vow_to_boss(
            &run,
            EncounterKind::Boss(BossKind::MoonWraith),
            &mut boss,
            &mut boss_message,
        );
        assert_eq!(boss.max_hp, 92);
        assert_eq!(boss.hp, 92);
        assert_eq!(boss.atk, 30);

        let mut random = EnemyInstance {
            name: "路边妖".into(),
            hp: 100,
            max_hp: 100,
            atk: 30,
            def: 4,
            gold: 0,
        };
        apply_run_chapter_vow_to_boss(&run, EncounterKind::Random, &mut random, &mut boss_message);
        assert_eq!(random.max_hp, 100);
        assert_eq!(random.atk, 30);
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
        let mut enemy = EnemyInstance {
            name: "赤鬼山妖".into(),
            hp: 100,
            max_hp: 100,
            atk: 50,
            def: 6,
            gold: 0,
        };
        let mut message = "一只 赤鬼山妖 拦住了去路！".to_string();

        apply_run_route_guidance_to_boss(
            &run,
            EncounterKind::Boss(BossKind::MountainFiend),
            &mut stats,
            &mut enemy,
            &mut message,
        );

        assert_eq!(enemy.max_hp, 100);
        assert_eq!(enemy.hp, 100);
        assert_eq!(enemy.atk, 48);
        assert_eq!(stats.hp, 48);
        assert_eq!(stats.mp, 7);
        assert!(message.contains("本卷路人照应·乡路照应"));
        assert!(message.contains("气血 +8 灵力 +4"));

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
        let mut enemy = EnemyInstance {
            name: "赤鬼山妖".into(),
            hp: 100,
            max_hp: 100,
            atk: 50,
            def: 6,
            gold: 0,
        };
        let mut message = String::new();

        apply_run_route_guidance_to_boss(
            &run,
            EncounterKind::Boss(BossKind::MountainFiend),
            &mut stats,
            &mut enemy,
            &mut message,
        );

        assert_eq!(enemy.max_hp, 96);
        assert_eq!(enemy.hp, 96);
        assert_eq!(enemy.atk, 46);
        assert_eq!(stats.hp, 52);
        assert_eq!(stats.mp, 11);
        assert!(message.contains("本卷路人照应·熟路照应"));
        assert!(message.contains("首领气血-4% 攻势-8%"));

        let mut random_enemy = EnemyInstance {
            name: "路边妖".into(),
            hp: 100,
            max_hp: 100,
            atk: 50,
            def: 4,
            gold: 0,
        };
        let mut random_message = String::new();
        apply_run_route_guidance_to_boss(
            &run,
            EncounterKind::Random,
            &mut stats,
            &mut random_enemy,
            &mut random_message,
        );
        assert_eq!(random_enemy.max_hp, 100);
        assert_eq!(random_enemy.atk, 50);
        assert!(random_message.is_empty());
    }

    #[test]
    fn every_boss_has_its_own_def() {
        for (boss, name, max_hp) in [
            (BossKind::MountainFiend, "赤鬼山妖", 112),
            (BossKind::MoonWraith, "月魄妖", 128),
            (BossKind::RiverDemon, "河魇蛟", 156),
            (BossKind::MiasmaRoot, "瘴母根", 184),
            (BossKind::MirrorMinister, "照影国师", 216),
            (BossKind::ThunderQilin, "雷麟", 252),
            (BossKind::DreamEclipse, "宿命水影", 288),
        ] {
            assert_eq!((boss_def(boss).name, boss_def(boss).max_hp), (name, max_hp));
        }
    }

    #[test]
    fn chapter_bosses_use_distinct_generated_cutouts() {
        let bosses = [
            &MOUNTAIN_FIEND_BOSS,
            &MOON_WRAITH_BOSS,
            &RIVER_DEMON_BOSS,
            &MIASMA_ROOT_BOSS,
            &MIRROR_MINISTER_BOSS,
            &THUNDER_QILIN_BOSS,
            &DREAM_ECLIPSE_BOSS,
        ];

        for (index, boss) in bosses.iter().enumerate() {
            assert!(boss.image.starts_with("creatures/boss_"));
            for previous in &bosses[..index] {
                assert_ne!(boss.image, previous.image);
            }
        }
    }

    #[test]
    fn generated_enemy_cutouts_are_primary_battle_visuals() {
        let enemy = &ENEMIES[0];
        assert_eq!(enemy_primary_image(enemy), "creatures/ai_water_serpent.png");
        assert_eq!(enemy_primary_size(enemy), enemy.size);
        let primary_alpha = enemy_primary_color(Phase::Menu, feel::Pose::REST)
            .to_srgba()
            .alpha;
        assert!(primary_alpha > 0.9);
    }

    #[test]
    fn battle_environments_are_distinct_and_shipped_for_every_encounter_zone() {
        let zones = [
            EncounterZone::Village,
            EncounterZone::Bamboo,
            EncounterZone::Cave,
            EncounterZone::RiverTown,
            EncounterZone::PlagueVillage,
            EncounterZone::Capital,
            EncounterZone::SouthernRoad,
            EncounterZone::FinalSanctum,
        ];
        let paths: std::collections::HashSet<_> =
            zones.iter().map(|z| battle_background_path(*z)).collect();
        assert_eq!(paths.len(), zones.len());
        for path in paths {
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("assets")
                    .join(path)
                    .exists(),
                "missing battlefield {path}"
            );
        }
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
        let mut state = BattleState {
            enemy: EnemyInstance {
                name: "碧水妖蛇".to_string(),
                hp: 30,
                max_hp: 60,
                atk: 12,
                def: 3,
                gold: 6,
            },
            encounter_kind: EncounterKind::Random,
            phase: Phase::PlayerActing,
            timer: 0.0,
            enemy_turns: 0,
            tactics: Tactics::new(EnemyStyle::Assault, false),
            executing_intent: EnemyIntent::Strike,
            enemy_attacked: false,
            phase_duration: 0.8,
            menu_index: 0,
            player_action: Some(PlayerAction::Attack),
            spell_contact_secs: feel::BASIC_SPELL_CONTACT_SECS,
            intent: EnemyIntent::Strike,
            guarding: false,
            boss_phase2: false,
            boss_heal_remaining: 25,
            eclipse_heart: false,
            hex_first_hit_used: false,
            skill_menu: false,
            skill_cursor: 0,
            player_shield: 0,
            statuses: EnemyStatuses::default(),
            momentum: 0,
            message: String::new(),
            run_camp_tactic: None,
        };
        let mut stats = PlayerStats::default();
        let before = stats.hp;
        let mut rng = Rng::default();

        let turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        let attack = turn.attack.expect("normal strike should attack");

        assert!(attack.damage > 0);
        assert!(!attack.strong);
        assert_eq!(stats.hp, before - attack.damage);
        assert!(matches!(state.phase, Phase::EnemyActing));
        assert!(state.message.contains("造成"));
    }

    #[test]
    fn advertised_boss_signature_uses_its_signature_move() {
        let mut state = BattleState {
            enemy: EnemyInstance {
                name: "月魄妖".to_string(),
                hp: 128,
                max_hp: 128,
                atk: 26,
                def: 7,
                gold: 30,
            },
            encounter_kind: EncounterKind::Boss(BossKind::MoonWraith),
            phase: Phase::PlayerActing,
            timer: 0.0,
            enemy_turns: 0,
            tactics: Tactics::new(EnemyStyle::Assault, false),
            executing_intent: EnemyIntent::Special,
            enemy_attacked: false,
            phase_duration: 0.8,
            menu_index: 0,
            player_action: Some(PlayerAction::Attack),
            spell_contact_secs: feel::BASIC_SPELL_CONTACT_SECS,
            intent: EnemyIntent::Special,
            guarding: false,
            boss_phase2: false,
            boss_heal_remaining: 25,
            eclipse_heart: false,
            hex_first_hit_used: false,
            skill_menu: false,
            skill_cursor: 0,
            player_shield: 0,
            statuses: EnemyStatuses::default(),
            momentum: 0,
            message: String::new(),
            run_camp_tactic: None,
        };
        let mut stats = PlayerStats::default();
        stats.mp = 10;
        let before_hp = stats.hp;
        let mut rng = Rng::default();

        let turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        let attack = turn.attack.expect("boss special should attack");

        assert!(attack.strong);
        assert!(state.message.contains("月影噬灵"));
        assert!(state.message.contains("失去 3 点灵力"));
        assert_eq!(stats.mp, 7);
        assert_eq!(stats.hp, before_hp - attack.damage);
        assert_eq!(state.enemy_turns, 1);
    }

    #[test]
    fn dream_eclipse_special_heals_boss() {
        let mut state = BattleState {
            enemy: EnemyInstance {
                name: "宿命水影".to_string(),
                hp: 120,
                max_hp: 288,
                atk: 43,
                def: 15,
                gold: 95,
            },
            encounter_kind: EncounterKind::Boss(BossKind::DreamEclipse),
            phase: Phase::PlayerActing,
            timer: 0.0,
            enemy_turns: 0,
            tactics: Tactics::new(EnemyStyle::Assault, false),
            executing_intent: EnemyIntent::Special,
            enemy_attacked: false,
            phase_duration: 0.8,
            menu_index: 0,
            player_action: Some(PlayerAction::Attack),
            spell_contact_secs: feel::BASIC_SPELL_CONTACT_SECS,
            intent: EnemyIntent::Special,
            guarding: false,
            boss_phase2: false,
            boss_heal_remaining: 25,
            eclipse_heart: false,
            hex_first_hit_used: false,
            skill_menu: false,
            skill_cursor: 0,
            player_shield: 0,
            statuses: EnemyStatuses::default(),
            momentum: 0,
            message: String::new(),
            run_camp_tactic: None,
        };
        let mut stats = PlayerStats::default();
        let mut rng = Rng::default();

        let turn = begin_enemy_turn(&mut state, &mut stats, &mut rng, 0, 0, 35, 0);
        let attack = turn.attack.expect("boss special should attack");

        assert!(attack.strong);
        assert!(state.message.contains("旧梦潮声"));
        assert!(state.message.contains("回稳 10 点气血"));
        assert_eq!(state.enemy.hp, 130);
    }

    #[test]
    fn sword_sister_motion_lunges_for_followup_window() {
        let (offset, scale, color) = companion_motion(
            BattleCompanionKind::SwordSister,
            Phase::PlayerActing,
            Some(PlayerAction::Attack),
            0.4,
            0.0,
        );

        assert!(offset.x > 30.0);
        assert!(offset.y > 13.0);
        assert!(scale > 1.04);
        assert!(color.to_srgba().blue < 0.90);
    }

    #[test]
    fn linger_motion_joins_combo_cast() {
        let (offset, scale, color) = companion_motion(
            BattleCompanionKind::Linger,
            Phase::PlayerActing,
            Some(PlayerAction::Combo),
            0.4,
            0.0,
        );

        assert!(offset.x > 17.0);
        assert!(offset.y > 20.0);
        assert!(scale > 1.04);
        assert!(color.to_srgba().red < 0.92);
    }

    #[test]
    fn spirit_witch_motion_joins_spell_and_combo_casts() {
        let (offset, scale, color) = companion_motion(
            BattleCompanionKind::SpiritWitch,
            Phase::PlayerActing,
            Some(PlayerAction::Combo),
            0.4,
            0.0,
        );

        assert!(offset.x > 11.0);
        assert!(offset.y > 27.0);
        assert!(scale > 1.04);
        assert!(color.to_srgba().red < 0.86);
    }

    #[test]
    fn hero_attack_step_and_frame_stay_phase_locked_across_contact_and_hop() {
        let reach = ENEMY_POS.x - HERO_POS.x - 120.0;
        assert!(hero_attack_step(0.08) < -8.0);
        assert_eq!(hero_attack_frame(0.08), 1);
        assert!((hero_attack_step(feel::ATTACK_CONTACT_FRACTION) - reach).abs() < 1.0);
        assert_eq!(hero_attack_frame(feel::ATTACK_CONTACT_FRACTION), 3);
        assert!((hero_attack_step(0.45) - reach).abs() < 1.0);
        assert_eq!(hero_attack_frame(0.45), 4);
        assert!(hero_attack_hop_y(0.80) > 10.0);
        assert_eq!(hero_attack_frame(0.80), 6);
    }

    #[test]
    fn companion_idle_stays_grounded_without_sine_levitation() {
        for kind in [
            BattleCompanionKind::Linger,
            BattleCompanionKind::SwordSister,
            BattleCompanionKind::SpiritWitch,
        ] {
            let (offset, scale, _) = companion_motion(kind, Phase::Menu, None, 0.8, 1.3);
            assert_eq!(offset, Vec2::ZERO);
            assert!((0.99..=1.01).contains(&scale));
        }
    }

    #[test]
    fn enemy_phase_motion_coils_before_full_arena_pounce() {
        let (coil_x, _, _) = enemy_phase_motion(Phase::EnemyActing, 0.10);
        let (strike_x, strike_y, strike_scale) =
            enemy_phase_motion(Phase::EnemyActing, feel::ENEMY_CONTACT_FRACTION);
        assert!(
            coil_x > 15.0,
            "enemy should pull back before pouncing: {coil_x}"
        );
        assert!(
            strike_x < -150.0,
            "enemy should lunge across arena: {strike_x}"
        );
        assert!(strike_y >= 0.0);
        assert!(strike_scale > 1.05);
    }

    #[test]
    fn ballistic_crit_pop_overshoots_then_settles_with_late_snap_fade() {
        let start = float_text_scale(CRIT_POP, 0.0);
        let peak = float_text_scale(CRIT_POP, 0.045);
        let settled = float_text_scale(CRIT_POP, 0.25);
        assert!(peak > 1.0 + CRIT_POP, "crit pop should overshoot: {peak}");
        assert!(peak > start);
        assert!((settled - 1.0).abs() < 1e-5);
        assert_eq!(float_text_scale(0.0, 0.045), 1.0);
        // Late snap-fade stays fully legible until 72% of flight then drops quickly.
        assert_eq!(float_text_alpha(0.0), 1.0);
        assert_eq!(float_text_alpha(0.70), 1.0);
        assert!(float_text_alpha(0.90) < 0.65);
        assert_eq!(float_text_alpha(1.0), 0.0);
        // Fan scatter produces distinct lateral velocities across hits.
        let a = damage_fan_scatter(24, ENEMY_POS, false);
        let b = damage_fan_scatter(39, ENEMY_POS, true);
        assert!((-1.0..=1.0).contains(&a) && (-1.0..=1.0).contains(&b));
        assert_ne!(a, b);
    }

    #[test]
    fn battle_motion_selection_covers_charge_stagger_and_ailments() {
        let mut state = status_test_state(EncounterKind::Boss(BossKind::MoonWraith));
        state.intent = EnemyIntent::Charge;
        assert_eq!(
            select_enemy_motion(&state, feel::Pose::REST, false, false),
            MotionId::BossTelegraph
        );
        state.statuses.burn.turns = 2;
        assert_eq!(
            select_enemy_motion(&state, feel::Pose::REST, false, false),
            MotionId::AilmentBurning
        );
        state.statuses.frozen = true;
        assert_eq!(
            select_enemy_motion(&state, feel::Pose::REST, false, false),
            MotionId::AilmentFrozen
        );
        state.tactics.broken = true;
        assert_eq!(
            select_enemy_motion(&state, feel::Pose::REST, false, false),
            MotionId::EnemyStaggerCollapse
        );
        assert_eq!(
            select_enemy_motion(&state, feel::Pose::REST, false, true),
            MotionId::BossPhaseShift
        );
    }
}
