//! 二十式仙术谱。
//!
//! 旧版用十种颜色乘十种形态凑出一百个技能，名字和画面都高度重复。
//! 现在只保留二十个手工编排的技能：结算规则仍然数据驱动，但每一式
//! 都有独立名称、数值、状态与 [`VfxStyle`]。

use super::super::core::{PlayerStats, Rng};
use super::Grade;
use bevy::prelude::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Fire,
    Ice,
    Thunder,
    Wind,
    Earth,
    Water,
    Wood,
    Light,
    Dark,
    Sword,
}

impl Element {
    pub const ALL: [Self; 10] = [
        Self::Fire,
        Self::Ice,
        Self::Thunder,
        Self::Wind,
        Self::Earth,
        Self::Water,
        Self::Wood,
        Self::Light,
        Self::Dark,
        Self::Sword,
    ];

    pub fn color(self) -> Color {
        match self {
            Element::Fire => Color::srgb(1.0, 0.28, 0.08),
            Element::Ice => Color::srgb(0.40, 0.88, 1.0),
            Element::Thunder => Color::srgb(0.56, 0.48, 1.0),
            Element::Wind => Color::srgb(0.42, 1.0, 0.72),
            Element::Earth => Color::srgb(0.92, 0.62, 0.24),
            Element::Water => Color::srgb(0.16, 0.64, 1.0),
            Element::Wood => Color::srgb(0.36, 0.92, 0.38),
            Element::Light => Color::srgb(1.0, 0.90, 0.44),
            Element::Dark => Color::srgb(0.76, 0.24, 0.92),
            Element::Sword => Color::srgb(0.86, 0.95, 1.0),
        }
    }
}

/// 战斗结算形态。视觉表现由 [`VfxStyle`] 单独决定。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillKind {
    Slash,
    Burst,
    Corrode,
    Bind,
    Drain,
    Flurry,
    Ward,
    Mend,
    Stun,
    Execute,
}

/// What a skill leaves on the foe. `damage` is a turn's, in the list of skills in percent of the hero's
/// attack; [`SkillDef::affliction`] turns it into points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SkillStatus {
    Burn { damage: i32, turns: u8 },
    Poison { damage: i32, turns: u8 },
    Freeze { chance: f32 },
    Stun { chance: f32 },
}

/// 二十套独立的技能演出脚本。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VfxStyle {
    SwordGleam,
    CinderMeteor,
    FrostLance,
    StormChain,
    WindSpiral,
    EarthRift,
    TidalDragon,
    ThornCage,
    MoonHalo,
    SoulLantern,
    KarmaLotus,
    GlacierCrown,
    ThunderPrison,
    BladeStorm,
    MountainAegis,
    WhaleBreath,
    WorldTreeBloom,
    Starfall,
    Eclipse,
    SwordArray,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkillId {
    SwordGleam,
    CinderMeteor,
    FrostLance,
    StormChain,
    WindSpiral,
    EarthRift,
    TidalDragon,
    ThornCage,
    MoonHalo,
    SoulLantern,
    KarmaLotus,
    GlacierCrown,
    ThunderPrison,
    BladeStorm,
    MountainAegis,
    WhaleBreath,
    WorldTreeBloom,
    Starfall,
    Eclipse,
    SwordArray,
}

pub const ALL_SKILLS: [SkillId; 20] = [
    SkillId::SwordGleam,
    SkillId::CinderMeteor,
    SkillId::FrostLance,
    SkillId::StormChain,
    SkillId::WindSpiral,
    SkillId::EarthRift,
    SkillId::TidalDragon,
    SkillId::ThornCage,
    SkillId::MoonHalo,
    SkillId::SoulLantern,
    SkillId::KarmaLotus,
    SkillId::GlacierCrown,
    SkillId::ThunderPrison,
    SkillId::BladeStorm,
    SkillId::MountainAegis,
    SkillId::WhaleBreath,
    SkillId::WorldTreeBloom,
    SkillId::Starfall,
    SkillId::Eclipse,
    SkillId::SwordArray,
];

pub const SKILL_COUNT: usize = ALL_SKILLS.len();

#[derive(Clone, Copy, Debug)]
pub struct SkillDef {
    pub name: &'static str,
    pub element: Element,
    pub kind: SkillKind,
    pub status: Option<SkillStatus>,
    pub vfx: VfxStyle,
    /// In percent of the hero's attack; for what protects him, of his full vigour. So a skill is worth its
    /// spirit at every point of the journey, and its description stays true.
    pub power: i32,
    pub cost: i32,
    pub grade: Grade,
}

#[allow(clippy::too_many_arguments)]
const fn def(
    name: &'static str,
    element: Element,
    kind: SkillKind,
    status: Option<SkillStatus>,
    vfx: VfxStyle,
    power: i32,
    cost: i32,
    grade: Grade,
) -> SkillDef {
    SkillDef {
        name,
        element,
        kind,
        status,
        vfx,
        power,
        cost,
        grade,
    }
}

pub fn skill(id: SkillId) -> SkillDef {
    match id {
        SkillId::SwordGleam => def(
            "御剑·流光",
            Element::Sword,
            SkillKind::Slash,
            None,
            VfxStyle::SwordGleam,
            120,
            4,
            Grade::Fine,
        ),
        SkillId::CinderMeteor => def(
            "烈焰·陨星",
            Element::Fire,
            SkillKind::Burst,
            Some(SkillStatus::Burn {
                damage: 33,
                turns: 3,
            }),
            VfxStyle::CinderMeteor,
            165,
            8,
            Grade::Epic,
        ),
        SkillId::FrostLance => def(
            "玄冰·霜枪",
            Element::Ice,
            SkillKind::Stun,
            Some(SkillStatus::Freeze { chance: 0.55 }),
            VfxStyle::FrostLance,
            90,
            6,
            Grade::Epic,
        ),
        SkillId::StormChain => def(
            "奔雷·天链",
            Element::Thunder,
            SkillKind::Flurry,
            None,
            VfxStyle::StormChain,
            75,
            7,
            Grade::Superior,
        ),
        SkillId::WindSpiral => def(
            "灵风·回岚",
            Element::Wind,
            SkillKind::Mend,
            None,
            VfxStyle::WindSpiral,
            25,
            5,
            Grade::Common,
        ),
        SkillId::EarthRift => def(
            "崩岳·地脉",
            Element::Earth,
            SkillKind::Bind,
            None,
            VfxStyle::EarthRift,
            100,
            5,
            Grade::Fine,
        ),
        SkillId::TidalDragon => def(
            "沧浪·龙吟",
            Element::Water,
            SkillKind::Execute,
            None,
            VfxStyle::TidalDragon,
            135,
            7,
            Grade::Epic,
        ),
        SkillId::ThornCage => def(
            "青藤·森罗缚",
            Element::Wood,
            SkillKind::Bind,
            Some(SkillStatus::Poison {
                damage: 18,
                turns: 3,
            }),
            VfxStyle::ThornCage,
            80,
            5,
            Grade::Superior,
        ),
        SkillId::MoonHalo => def(
            "皓月·清辉轮",
            Element::Light,
            SkillKind::Ward,
            None,
            VfxStyle::MoonHalo,
            28,
            5,
            Grade::Fine,
        ),
        SkillId::SoulLantern => def(
            "幽冥·噬魂灯",
            Element::Dark,
            SkillKind::Drain,
            None,
            VfxStyle::SoulLantern,
            105,
            6,
            Grade::Superior,
        ),
        SkillId::KarmaLotus => def(
            "烈焰·业火莲",
            Element::Fire,
            SkillKind::Corrode,
            Some(SkillStatus::Burn {
                damage: 28,
                turns: 4,
            }),
            VfxStyle::KarmaLotus,
            85,
            6,
            Grade::Superior,
        ),
        SkillId::GlacierCrown => def(
            "玄冰·冰棘林",
            Element::Ice,
            SkillKind::Burst,
            Some(SkillStatus::Freeze { chance: 0.35 }),
            VfxStyle::GlacierCrown,
            155,
            8,
            Grade::Epic,
        ),
        SkillId::ThunderPrison => def(
            "奔雷·九霄狱",
            Element::Thunder,
            SkillKind::Stun,
            Some(SkillStatus::Stun { chance: 0.60 }),
            VfxStyle::ThunderPrison,
            100,
            7,
            Grade::Epic,
        ),
        SkillId::BladeStorm => def(
            "灵风·千刃岚",
            Element::Wind,
            SkillKind::Flurry,
            None,
            VfxStyle::BladeStorm,
            65,
            6,
            Grade::Superior,
        ),
        SkillId::MountainAegis => def(
            "崩岳·玄甲山",
            Element::Earth,
            SkillKind::Ward,
            None,
            VfxStyle::MountainAegis,
            35,
            6,
            Grade::Fine,
        ),
        SkillId::WhaleBreath => def(
            "沧浪·鲸息潮",
            Element::Water,
            SkillKind::Drain,
            None,
            VfxStyle::WhaleBreath,
            130,
            7,
            Grade::Superior,
        ),
        SkillId::WorldTreeBloom => def(
            "青藤·扶桑生",
            Element::Wood,
            SkillKind::Mend,
            None,
            VfxStyle::WorldTreeBloom,
            34,
            6,
            Grade::Common,
        ),
        SkillId::Starfall => def(
            "皓月·星河坠",
            Element::Light,
            SkillKind::Burst,
            None,
            VfxStyle::Starfall,
            245,
            10,
            Grade::Celestial,
        ),
        SkillId::Eclipse => def(
            "幽冥·蚀月劫",
            Element::Dark,
            SkillKind::Corrode,
            Some(SkillStatus::Poison {
                damage: 33,
                turns: 3,
            }),
            VfxStyle::Eclipse,
            95,
            8,
            Grade::Epic,
        ),
        SkillId::SwordArray => def(
            "御剑·万剑归宗",
            Element::Sword,
            SkillKind::Execute,
            None,
            VfxStyle::SwordArray,
            180,
            9,
            Grade::Celestial,
        ),
    }
}

impl SkillDef {
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Whether it protects the hero instead of hurting the foe.
    pub fn protects(&self) -> bool {
        matches!(self.kind, SkillKind::Ward | SkillKind::Mend)
    }

    /// What it does in the hands of this hero, before the foe's armour.
    pub fn force(&self, stats: &PlayerStats) -> i32 {
        share(self.source(stats), self.power)
    }

    /// What its force is a share of.
    fn source(&self, stats: &PlayerStats) -> i32 {
        if self.protects() {
            stats.max_hp
        } else {
            stats.atk
        }
    }

    /// What it leaves on the foe in the hands of this hero, in points.
    pub fn affliction(&self, stats: &PlayerStats) -> Option<SkillStatus> {
        self.status.map(|status| match status {
            SkillStatus::Burn { damage, turns } => SkillStatus::Burn {
                damage: share(stats.atk, damage),
                turns,
            },
            SkillStatus::Poison { damage, turns } => SkillStatus::Poison {
                damage: share(stats.atk, damage),
                turns,
            },
            other => other,
        })
    }

    /// What it does, for a hero nobody knows yet.
    pub fn desc(&self) -> String {
        let of = if self.protects() {
            "气血上限"
        } else {
            "攻击"
        };
        self.tell(|part| format!("{of} {part}% 的"))
    }

    /// What it does in the hands of this hero.
    pub fn deed(&self, stats: &PlayerStats) -> String {
        let of = self.source(stats);
        self.tell(|part| format!(" {} 点", share(of, part)))
    }

    fn tell(&self, amount: impl Fn(i32) -> String) -> String {
        let force = amount(self.power);
        let deed = match self.kind {
            SkillKind::Slash => format!("斩出{force}伤害"),
            SkillKind::Burst => format!("轰出{force}重伤"),
            SkillKind::Corrode | SkillKind::Stun => format!("造成{force}伤害"),
            SkillKind::Bind => format!("造成{force}伤害，削去 3 点防御"),
            SkillKind::Drain => format!("造成{force}伤害，吸回一半化作气血"),
            SkillKind::Flurry => format!("连斩两三下，每下{force}伤害"),
            SkillKind::Ward => format!("结起护罩，替你挡下{force}伤害"),
            SkillKind::Mend => format!("回复{force}气血"),
            SkillKind::Execute => format!("造成{force}伤害，敌人气血不足三成时翻倍"),
        };
        let each = |part| amount(part).trim_end_matches(" 的").to_string();
        let percent = |chance: f32| (chance * 100.0).round() as i32;
        let after = match self.status {
            Some(SkillStatus::Burn { damage, turns }) => {
                format!("，再灼烧 {turns} 回合，每回合{}", each(damage))
            }
            Some(SkillStatus::Poison { damage, turns }) => {
                format!("，并下毒 {turns} 回合，每回合{}，可叠三层", each(damage))
            }
            Some(SkillStatus::Freeze { chance }) => {
                format!("，有 {}% 的机会冻住敌人，对首领减半", percent(chance))
            }
            Some(SkillStatus::Stun { chance }) => {
                format!("，有 {}% 的机会镇住敌人，对首领减半", percent(chance))
            }
            None => String::new(),
        };
        deed + &after
    }
}

fn share(of: i32, percent: i32) -> i32 {
    (of * percent + 50) / 100
}

/// 从未习得的技能里按品级权重抽取一式。
pub fn roll_skill(known: &[SkillId], rng: &mut Rng) -> Option<SkillId> {
    let pool: Vec<SkillId> = ALL_SKILLS
        .iter()
        .copied()
        .filter(|id| !known.contains(id))
        .collect();
    if pool.is_empty() {
        return None;
    }
    let total: u32 = pool.iter().map(|id| skill(*id).grade.weight()).sum();
    let mut roll = rng.range(0, total as i32 - 1) as u32;
    for id in &pool {
        let weight = skill(*id).grade.weight();
        if roll < weight {
            return Some(*id);
        }
        roll -= weight;
    }
    pool.last().copied()
}

/// 开局技能：御剑·流光保底输出，再随机拓一式(每局起手不同)。
pub fn starting_skills(rng: &mut Rng) -> Vec<SkillId> {
    let mut skills = vec![SkillId::SwordGleam];
    skills.extend(roll_skill(&skills, rng));
    skills
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_curated_skills_are_distinct_and_sane() {
        let mut names = std::collections::HashSet::new();
        let mut styles = std::collections::HashSet::new();
        let mut grades = std::collections::HashSet::new();
        for id in ALL_SKILLS {
            let definition = skill(id);
            assert!(names.insert(definition.name()), "duplicate skill name");
            assert!(styles.insert(definition.vfx), "duplicate VFX style");
            assert!(definition.power >= 1 && definition.cost >= 2);
            grades.insert(definition.grade.name());
        }
        assert_eq!(names.len(), SKILL_COUNT);
        assert_eq!(styles.len(), SKILL_COUNT);
        assert_eq!(grades.len(), 5);
    }

    #[test]
    fn roll_skill_is_unique_until_exhausted() {
        let mut rng = super::super::super::core::Rng::default();
        let mut known = Vec::new();
        for _ in 0..SKILL_COUNT {
            let id = roll_skill(&known, &mut rng).expect("pool not empty");
            assert!(!known.contains(&id));
            known.push(id);
        }
        assert!(roll_skill(&known, &mut rng).is_none());
    }

    #[test]
    fn a_run_starts_with_the_sword_gleam_and_one_other_skill() {
        let mut rng = Rng::default();
        for _ in 0..100 {
            let skills = starting_skills(&mut rng);
            assert_eq!(skills.len(), 2);
            assert_eq!(skills[0], SkillId::SwordGleam);
            assert_ne!(skills[1], SkillId::SwordGleam);
        }
    }
}
