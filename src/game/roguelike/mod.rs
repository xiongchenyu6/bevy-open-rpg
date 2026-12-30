//! Roguelike run mode (御剑行).
//!
//! One "run" is: Title → authored chapter journey beats on generated maps →
//! battles / events / story scenes / rests → chapter boss → next chapter →
//! final boss → ending. No experience or levels: all growth comes from 法宝
//! (relics), 丹药 (consumables), stat boons, and per-chapter breakthroughs.
//!
//! [`RunState`] holds the run and exists from the title screen to the ending.

use bevy::prelude::*;

pub mod atlas;
pub mod book;
pub mod cast;
pub mod commission;
pub mod content;
pub mod dialogue_ui;
pub mod ending;
pub mod event;
mod gate;
pub mod graph;
pub mod hex;
pub mod hud;
pub mod narrative;
pub mod page;
pub mod plate;
pub mod puzzle;
pub mod reward;
pub mod save;
pub mod scene;
pub mod skill;
pub mod stages;
pub mod staging;
mod standing;
pub mod title;
#[cfg(test)]
mod web_files;

use super::battle::{EncounterKind, EncounterZone};
use super::core::{PlayerStats, Rng};
use super::journey::{BossKind, Companion, MapKind};
use super::state::AppState;
use graph::NodeKind;

// ---------------------------------------------------------------------------
// Relics (法宝) — persistent passive items collected during a run
// ---------------------------------------------------------------------------

/// 品级：法宝与妖纹的稀有度。决定掉落权重与 UI 用色。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Grade {
    /// 凡品(白):随处可得的实用小物。
    Common,
    /// 良品(绿):有明确战力的常备之选。
    Fine,
    /// 上品(蓝):足以改变打法的利器。
    Superior,
    /// 极品(紫):一件成型的核心。
    Epic,
    /// 仙品(金):一局难遇的传说。
    Celestial,
}

impl Grade {
    pub fn name(self) -> &'static str {
        match self {
            Grade::Common => "凡品",
            Grade::Fine => "良品",
            Grade::Superior => "上品",
            Grade::Epic => "极品",
            Grade::Celestial => "仙品",
        }
    }

    /// UI 用色(白/绿/蓝/紫/金)。
    pub fn color(self) -> bevy::prelude::Color {
        use bevy::prelude::Color;
        match self {
            Grade::Common => Color::srgb(0.90, 0.90, 0.92),
            Grade::Fine => Color::srgb(0.55, 0.95, 0.55),
            Grade::Superior => Color::srgb(0.48, 0.76, 1.0),
            Grade::Epic => Color::srgb(0.85, 0.55, 1.0),
            Grade::Celestial => Color::srgb(1.0, 0.84, 0.35),
        }
    }

    /// 掉落权重：品级越高越难遇。
    pub fn weight(self) -> u32 {
        match self {
            Grade::Common => 40,
            Grade::Fine => 30,
            Grade::Superior => 20,
            Grade::Epic => 8,
            Grade::Celestial => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relic {
    SwordTassel,   // 青锋剑穗：普攻伤害 +5
    SwordSutra,    // 御剑心诀：仙术伤害 +9
    JadeVial,      // 玉清瓶：药水回复 +25
    SpiritPendant, // 灵犀佩：仙术耗蓝 -2
    TortoiseArmor, // 龟灵甲：受到的伤害 -3
    CloudSleeves,  // 云袖：逃跑必定成功
    SandalCharm,   // 檀木符：阵亡时原地复活一次(半血)
    BloodBead,     // 嗜血珠：击杀敌人回复 12 点气血
    ThunderDrum,   // 雷泽鼓：开战即对敌造成 15 点雷伤
    PixiuPouch,    // 貔貅囊：战利钱财 +50%
    KunlunMirror,  // 昆仑镜：对精英与首领伤害 +25%
    PeachHairpin,  // 桃木钗：拾取时情缘 +2、气血上限 +15
    HeavenScroll,  // 无字天书：拾取时道心 +2、术法上限 +10
    DrunkenBrew,   // 醉仙酿：休息时回复翻倍
    ChixiaoCore,   // 赤霄剑胆：普攻伤害 +4(可与剑穗叠加)
    StarSand,      // 星辰砂：仙术伤害 +5,拾取时术法上限 +12
    VajraPestle,   // 韦陀杵：受到的伤害 -2(可与龟灵甲叠加)
    BreathSoil,    // 息壤袋：每场战斗开始回复 10 点气血
    YinYangMirror, // 阴阳镜：开战时敌人攻击 -3
    SoulLantern,   // 引魂灯：击杀敌人回复 4 点灵力
    GinsengRoot,   // 千年参：拾取时气血上限 +20
    TigerTalisman, // 虎啸符：敌人凶猛强击的伤害额外 -5
}

pub const ALL_RELICS: [Relic; 22] = [
    Relic::SwordTassel,
    Relic::SwordSutra,
    Relic::JadeVial,
    Relic::SpiritPendant,
    Relic::TortoiseArmor,
    Relic::CloudSleeves,
    Relic::SandalCharm,
    Relic::BloodBead,
    Relic::ThunderDrum,
    Relic::PixiuPouch,
    Relic::KunlunMirror,
    Relic::PeachHairpin,
    Relic::HeavenScroll,
    Relic::DrunkenBrew,
    Relic::ChixiaoCore,
    Relic::StarSand,
    Relic::VajraPestle,
    Relic::BreathSoil,
    Relic::YinYangMirror,
    Relic::SoulLantern,
    Relic::GinsengRoot,
    Relic::TigerTalisman,
];

impl Relic {
    /// The chapter in which somebody hands it over by name.
    pub fn giver(self) -> Option<usize> {
        match self {
            Relic::SoulLantern => Some(3),
            Relic::YinYangMirror | Relic::SwordSutra => Some(4),
            Relic::BreathSoil | Relic::TigerTalisman => Some(6),
            _ => None,
        }
    }

    /// 法宝品级。
    pub fn grade(self) -> Grade {
        match self {
            Relic::JadeVial | Relic::DrunkenBrew | Relic::GinsengRoot => Grade::Common,
            Relic::SwordTassel
            | Relic::ChixiaoCore
            | Relic::VajraPestle
            | Relic::SpiritPendant
            | Relic::BreathSoil
            | Relic::SoulLantern => Grade::Fine,
            Relic::SwordSutra
            | Relic::TortoiseArmor
            | Relic::BloodBead
            | Relic::StarSand
            | Relic::YinYangMirror
            | Relic::TigerTalisman
            | Relic::PeachHairpin
            | Relic::HeavenScroll => Grade::Superior,
            Relic::ThunderDrum | Relic::PixiuPouch | Relic::KunlunMirror | Relic::CloudSleeves => {
                Grade::Epic
            }
            Relic::SandalCharm => Grade::Celestial,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Relic::SwordTassel => "青锋剑穗",
            Relic::SwordSutra => "御剑心诀",
            Relic::JadeVial => "玉清瓶",
            Relic::SpiritPendant => "灵犀佩",
            Relic::TortoiseArmor => "龟灵甲",
            Relic::CloudSleeves => "云袖",
            Relic::SandalCharm => "檀木符",
            Relic::BloodBead => "嗜血珠",
            Relic::ThunderDrum => "雷泽鼓",
            Relic::PixiuPouch => "貔貅囊",
            Relic::KunlunMirror => "昆仑镜",
            Relic::PeachHairpin => "桃木钗",
            Relic::HeavenScroll => "无字天书",
            Relic::DrunkenBrew => "醉仙酿",
            Relic::ChixiaoCore => "赤霄剑胆",
            Relic::StarSand => "星辰砂",
            Relic::VajraPestle => "韦陀杵",
            Relic::BreathSoil => "息壤袋",
            Relic::YinYangMirror => "阴阳镜",
            Relic::SoulLantern => "引魂灯",
            Relic::GinsengRoot => "千年参",
            Relic::TigerTalisman => "虎啸符",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Relic::SwordTassel => "出剑与绝技，多伤敌 5 点",
            Relic::SwordSutra => "仙术与绝技，多伤敌 9 点",
            Relic::JadeVial => "灵药多回复 25 点气血",
            Relic::SpiritPendant => "每次施法少耗 2 点灵力",
            Relic::TortoiseArmor => "每次受击少受 3 点伤害",
            Relic::CloudSleeves => "除非面对大敌，想走就走得脱",
            Relic::SandalCharm => "倒下时以一半气血复生，只此一次",
            Relic::BloodBead => "每斩一敌，回复 12 点气血",
            Relic::ThunderDrum => "一开战，便以惊雷伤敌 15 点",
            Relic::PixiuPouch => "战利钱财多得五成",
            Relic::KunlunMirror => "对强敌与大敌，伤害多出四分之一",
            Relic::PeachHairpin => "情缘加 2，气血上限加 15",
            Relic::HeavenScroll => "道心加 2，灵力上限加 10",
            Relic::DrunkenBrew => "歇脚时回复的气血翻倍",
            Relic::ChixiaoCore => "出剑与绝技，多伤敌 4 点",
            Relic::StarSand => "仙术与绝技，多伤敌 5 点；灵力上限加 12",
            Relic::VajraPestle => "每次受击少受 2 点伤害",
            Relic::BreathSoil => "开战时回复 10 点气血",
            Relic::YinYangMirror => "一开战，便削去敌人 3 点攻击",
            Relic::SoulLantern => "每斩一敌，回复 4 点灵力",
            Relic::GinsengRoot => "气血上限加 20",
            Relic::TigerTalisman => "挨重击与绝招时，再少受 5 点伤害",
        }
    }
}

// ---------------------------------------------------------------------------
// Chapters
// ---------------------------------------------------------------------------

/// Seven PAL-like story arcs: village, moon cave, river, plague, capital,
/// southern thunder, and finale.
pub const CHAPTER_COUNT: usize = 7;
/// Authored route length target for a long-form run.
pub const JOURNEY_ROUTE_STAGES: usize = 41;
const RUN_PARTY_SOLO: [Companion; 0] = [];
const RUN_PARTY_LINGER: [Companion; 1] = [Companion::Linger];
const RUN_PARTY_SWORD: [Companion; 2] = [Companion::Linger, Companion::SwordSister];
const RUN_PARTY_FULL: [Companion; 3] = [
    Companion::Linger,
    Companion::SwordSister,
    Companion::SpiritWitch,
];

pub struct ChapterDef {
    pub title: &'static str,
    /// Walkable tile maps this chapter's nodes play out on.
    pub maps: &'static [MapKind],
    /// Encounter pools for normal / elite fights in this chapter.
    pub zones: &'static [EncounterZone],
    /// Boss candidates — one is rolled per run (randomness across runs).
    pub bosses: &'static [BossKind],
    /// Stat multipliers applied to non-boss enemies in this chapter.
    pub enemy_hp_mul: f32,
    pub enemy_atk_mul: f32,
    /// Number of random layers between the entry layer and the boss
    /// (story layer + rest layer are added on top of this).
    pub depth: usize,
}

pub struct JourneyBeat {
    pub title: &'static str,
    pub place: &'static str,
    pub objective: &'static str,
    /// No way leads on from a boss.
    pub way: Option<Way>,
}

/// What is said at the way on.
pub struct Way {
    /// While something is left to do.
    pub shut: &'static str,
    /// When everything is done: where to, and why.
    pub open: &'static str,
}

pub const CHAPTERS: [ChapterDef; CHAPTER_COUNT] = [
    ChapterDef {
        title: "第一卷 · 余杭夜雨",
        maps: &[
            MapKind::Village,
            MapKind::Bamboo,
            MapKind::Cave,
            MapKind::MoonEchoCorridor,
        ],
        zones: &[EncounterZone::Village, EncounterZone::Bamboo],
        bosses: &[BossKind::MountainFiend],
        enemy_hp_mul: 1.35,
        enemy_atk_mul: 0.70,
        depth: 5,
    },
    ChapterDef {
        title: "第二卷 · 水月洞天",
        maps: &[
            MapKind::Village,
            MapKind::Cave,
            MapKind::MoonEchoCorridor,
            MapKind::RiverTown,
        ],
        zones: &[EncounterZone::Village, EncounterZone::Cave],
        bosses: &[BossKind::MoonWraith],
        enemy_hp_mul: 1.50,
        enemy_atk_mul: 0.85,
        depth: 5,
    },
    ChapterDef {
        title: "第三卷 · 苏州江灯",
        maps: &[MapKind::RiverTown, MapKind::RiverReedBed],
        zones: &[EncounterZone::RiverTown],
        bosses: &[BossKind::RiverDemon],
        enemy_hp_mul: 1.65,
        enemy_atk_mul: 1.00,
        depth: 5,
    },
    ChapterDef {
        title: "第四卷 · 白河疫雨",
        maps: &[
            MapKind::PlagueVillage,
            MapKind::PlagueShrinePath,
            MapKind::RiverReedBed,
        ],
        zones: &[EncounterZone::PlagueVillage, EncounterZone::RiverTown],
        bosses: &[BossKind::MiasmaRoot],
        enemy_hp_mul: 1.85,
        enemy_atk_mul: 1.15,
        depth: 5,
    },
    ChapterDef {
        title: "第五卷 · 京华镜影",
        maps: &[
            MapKind::Capital,
            MapKind::CapitalMansion,
            MapKind::MansionMirrorGallery,
        ],
        zones: &[EncounterZone::Capital],
        bosses: &[BossKind::MirrorMinister],
        enemy_hp_mul: 2.05,
        enemy_atk_mul: 1.30,
        depth: 5,
    },
    ChapterDef {
        title: "第六卷 · 南疆雷誓",
        maps: &[MapKind::SouthernRoad, MapKind::ThunderDrumPath],
        zones: &[EncounterZone::SouthernRoad],
        bosses: &[BossKind::ThunderQilin],
        enemy_hp_mul: 2.25,
        enemy_atk_mul: 1.40,
        depth: 5,
    },
    ChapterDef {
        title: "终卷 · 心渊照影",
        maps: &[MapKind::FinalSanctum, MapKind::DreamWaterway],
        zones: &[EncounterZone::FinalSanctum],
        bosses: &[BossKind::DreamEclipse],
        enemy_hp_mul: 2.50,
        enemy_atk_mul: 1.55,
        depth: 11,
    },
];

pub const JOURNEY_MAPS: [&[MapKind]; CHAPTER_COUNT] = [
    &[
        MapKind::Village,
        MapKind::Bamboo,
        MapKind::MoonEchoCorridor,
        MapKind::Cave,
        MapKind::MoonEchoCorridor,
    ],
    &[
        MapKind::Village,
        MapKind::RiverTown,
        MapKind::MoonEchoCorridor,
        MapKind::Cave,
        MapKind::MoonEchoCorridor,
    ],
    &[
        MapKind::RiverTown,
        MapKind::RiverReedBed,
        MapKind::RiverTown,
        MapKind::RiverReedBed,
        MapKind::RiverTown,
    ],
    &[
        MapKind::PlagueVillage,
        MapKind::PlagueShrinePath,
        MapKind::PlagueVillage,
        MapKind::PlagueShrinePath,
        MapKind::PlagueVillage,
    ],
    &[
        MapKind::Capital,
        MapKind::CapitalMansion,
        MapKind::MansionMirrorGallery,
        MapKind::CapitalMansion,
        MapKind::MansionMirrorGallery,
    ],
    &[
        MapKind::SouthernRoad,
        MapKind::ThunderDrumPath,
        MapKind::SouthernRoad,
        MapKind::ThunderDrumPath,
        MapKind::SouthernRoad,
    ],
    &[
        MapKind::FinalSanctum,
        MapKind::DreamWaterway,
        MapKind::FinalSanctum,
        MapKind::DreamWaterway,
        MapKind::FinalSanctum,
        MapKind::DreamWaterway,
        MapKind::FinalSanctum,
        MapKind::DreamWaterway,
        MapKind::FinalSanctum,
        MapKind::DreamWaterway,
        MapKind::FinalSanctum,
    ],
];

pub struct JourneyIntro {
    pub scene_line: &'static str,
    pub party_line: &'static str,
}

pub const JOURNEY_BEATS: [&[JourneyBeat]; CHAPTER_COUNT] = [
    &[
        JourneyBeat {
            title: "客栈夜雨",
            place: "余杭客栈后院",
            objective: "后院有动静。墙根是谁，水边又是什么，去看个明白。",
            way: Some(Way {
                shut: "院里的事还没了，这一走，婶婶要骂的。",
                open: "过了桥，就是十里坡。",
            }),
        },
        JourneyBeat {
            title: "十里坡旧道",
            place: "竹影山路",
            objective: "药船叫雾卷回了水月洞天。水路走不得，翻过十里坡去找人。",
            way: Some(Way {
                shut: "雨还大，坡上也没看完，急不得。",
                open: "翻过坡去，找那条船。",
            }),
        },
        JourneyBeat {
            title: "仙汀问影",
            place: "水月洞天外汀",
            objective: "找到药船和船上的人，点亮三枚月晶。汀上的事一件不落，洞门才会开。",
            way: Some(Way {
                shut: "门缝里有光，却推不开。汀上的事还没完。",
                open: "洞门开了，进去找人。",
            }),
        },
        JourneyBeat {
            title: "洞天灵誓",
            place: "水月洞天",
            objective: "五个船工笑着走进了洞天。找到他们，把人带出来。",
            way: Some(Way {
                shut: "洞里还不太平，丢下他们走不得。",
                open: "底下还有三个人，往里走。",
            }),
        },
        JourneyBeat {
            title: "破庙妖门",
            place: "山梁后的破庙",
            objective: "从赤鬼山妖手里夺回石门的铜环，底下还有三个人等着。",
            way: None,
        },
    ],
    &[
        JourneyBeat {
            title: "药圃晨雾",
            place: "竹篱药圃",
            objective: "用药圃里的泉水照一照断环，再把药田里的妖物赶走。",
            way: Some(Way {
                shut: "药圃里的事还没完，灵儿迈不开步子。",
                open: "往小港去，得找一条船。",
            }),
        },
        JourneyBeat {
            title: "渔港风灯",
            place: "余杭小港",
            objective: "去月回廊只剩水路。清开栈桥，找一条肯出港的船。",
            way: Some(Way {
                shut: "船家还不敢解缆，先把港里的事料理干净。",
                open: "栈桥清开了，上船。",
            }),
        },
        JourneyBeat {
            title: "月回暗阶",
            place: "月回廊下层",
            objective: "沿暗阶往下，找回那三个船工，赶走断阶下的妖物。",
            way: Some(Way {
                shut: "石阶上下还有地方没看过。进了洞，再回头就难了。",
                open: "石拱通着洞天，先送人出去上船，再回来等潮。",
            }),
        },
        JourneyBeat {
            title: "灵泉归潮",
            place: "洞天回湾",
            objective: "清掉水边的妖物，看看石碑旁的泉眼，再唤醒潮水。样样办妥，深门才开。",
            way: Some(Way {
                shut: "湾里的事还没办完，深门这会儿推不开。",
                open: "潮满了，深门要开了。",
            }),
        },
        JourneyBeat {
            title: "月影妖门",
            place: "洞天深门",
            objective: "那个学人说话的东西出来了。截住它，别让它再喊走一个人。",
            way: None,
        },
    ],
    &[
        JourneyBeat {
            title: "江岸迷雾",
            place: "苏州渡口",
            objective: "找船家认漕印，问运黑水的漕船去了哪里，河灯为什么倒着走。",
            way: Some(Way {
                shut: "雾这么大，先别急着上船。渡口还有人没问过。",
                open: "往赤水渡去，找他儿子。",
            }),
        },
        JourneyBeat {
            title: "赤水渡魂",
            place: "赤水渡",
            objective: "扶正引错路的大河灯，送亡魂过渡，留住还活着的人。",
            way: Some(Way {
                shut: "水还红着。这会儿开船，等于给河里送人。",
                open: "灯都顺了，撑船过江。",
            }),
        },
        JourneyBeat {
            title: "河灯逆流",
            place: "芦苇浅湾",
            objective: "去半沉的船边斩了拽船的妖，看看岸上的灯是谁点的。",
            way: Some(Way {
                shut: "就这么走了，岸上那些人今晚还是睡不着。",
                open: "水流顺了，往江心去。",
            }),
        },
        JourneyBeat {
            title: "江心伏潮",
            place: "苏州江心",
            objective: "登上江心礁，找到进蛟巢的路，弄清洞口铁链是谁拴的。",
            way: Some(Way {
                shut: "进了洞，可就没有歇脚的地方了。先把礁上看完。",
                open: "过了栈桥，就是蛟巢。",
            }),
        },
        JourneyBeat {
            title: "江雾妖门",
            place: "黑鳞漩口",
            objective: "斗倒河魇蛟，赶在药船沉下去之前，把舱里的人救出来。",
            way: None,
        },
    ],
    &[
        JourneyBeat {
            title: "白河药路",
            place: "白河村外",
            objective: "把医札交到老医手里，除掉堵住村路的妖物。",
            way: Some(Way {
                shut: "病人还等着，村里也不太平，这时候走不得。",
                open: "老医说，瘴气是从山上荒寺下来的。上山。",
            }),
        },
        JourneyBeat {
            title: "玉佛荒阶",
            place: "荒寺石阶",
            objective: "登上荒寺石阶，看看玉佛前的石印出了什么事。",
            way: Some(Way {
                shut: "寺里还不清净。就这么下山，它会跟着来。",
                open: "裂缝直指黑水镇，下山。",
            }),
        },
        JourneyBeat {
            title: "黑水残镇",
            place: "黑水镇水街",
            objective: "沿板桥穿过水街，除掉钟亭前的妖物，接出困在楼上的人。",
            way: Some(Way {
                shut: "楼上的人还没都接下来，不能就这么走。",
                open: "楼上的人都下来了，回白河。",
            }),
        },
        JourneyBeat {
            title: "旧井三铃",
            place: "白河旧井",
            objective: "敲响井边、村门、祠堂的三口铜铃，问清是谁动过这口井。",
            way: Some(Way {
                shut: "再往下就是水脉，黑得看不见底。先把村里安顿好。",
                open: "根须逃进水脉深处了，追。",
            }),
        },
        JourneyBeat {
            title: "疫火妖门",
            place: "瘴根深潭",
            objective: "烧断瘴母根，还白河村和黑水镇一口干净的水。",
            way: None,
        },
    ],
    &[
        JourneyBeat {
            title: "扬州夜市",
            place: "灯市暗巷",
            objective: "去码头找给药船装货的人，问清这批货是替谁运的。",
            way: Some(Way {
                shut: "灯还没散，话也没问完，上京不急这一晚。",
                open: "账在尚书府库房，上京。",
            }),
        },
        JourneyBeat {
            title: "尚书府影",
            place: "京城府门",
            objective: "避开正门，从柏树后的侧门潜进尚书府。",
            way: Some(Way {
                shut: "门前还有眼睛盯着，这会儿推不得门。",
                open: "侧门漏着青光，进去。",
            }),
        },
        JourneyBeat {
            title: "锁妖镜廊",
            place: "镜阵偏院",
            objective: "穿过镜廊，去库房取账册，再寻路出去。",
            way: Some(Way {
                shut: "跨出月洞门，又回到了廊里。它还不肯放人。",
                open: "账册拿到了，找路出去。",
            }),
        },
        JourneyBeat {
            title: "京畿追缉",
            place: "城郊栈道",
            objective: "带着账册往南走，闯过桥那头的埋伏。",
            way: Some(Way {
                shut: "怀里揣着账册，别往桥上硬冲。先把这头看清楚。",
                open: "过了桥，一直往南走。",
            }),
        },
        JourneyBeat {
            title: "照影妖门",
            place: "镜阵中庭",
            objective: "找到照影国师，打碎他的镜阵。",
            way: None,
        },
    ],
    &[
        JourneyBeat {
            title: "苗岭驿路",
            place: "南疆前哨",
            objective: "赶走前哨外拦路的妖物。进雷泽之前，趁早歇脚备药。",
            way: Some(Way {
                shut: "前头还有妖物拦着。再往前就是雷泽，没有地方歇脚，先在这里备齐了再走。",
                open: "跟着南瑶，进雷泽。",
            }),
        },
        JourneyBeat {
            title: "南诏鼓道",
            place: "百越灵道",
            objective: "沿石板路穿过雷泽，去看看当年锁雷麟的铜柱。",
            way: Some(Way {
                shut: "南瑶还不肯走。她等了十三年，不差这一会儿。",
                open: "去旧寨，问祭司。",
            }),
        },
        JourneyBeat {
            title: "灵蛇旧寨",
            place: "苗岭旧寨",
            objective: "赶走闯进寨子的妖物，到火边问祭司，锁麟阵是谁借出去的。",
            way: Some(Way {
                shut: "鼓楼里的鼓还没停，寨里的人都看着你们。这会儿走不得。",
                open: "上祭台，敲响那三面鼓。",
            }),
        },
        JourneyBeat {
            title: "雷鼓祭台",
            place: "雷鼓祭台",
            objective: "赶走祭台上的妖物，陪南瑶看看石壁，敲响三面石鼓，上坡的路才开。",
            way: Some(Way {
                shut: "坡顶的雷一阵紧过一阵。台上的事没做完，上去也是挨劈。",
                open: "鼓响齐了，上坡顶。",
            }),
        },
        JourneyBeat {
            title: "雷麟断锁",
            place: "灵道终坡",
            objective: "上坡顶，接下雷麟的雷，打碎困住它的石轮。",
            way: None,
        },
    ],
    &[
        JourneyBeat {
            title: "南诏残垣",
            place: "王城旧墙",
            objective: "穿过旧城门，去关上放黑水的水门。水边有人喊你，先别应。",
            way: Some(Way {
                shut: "城门里暗沉沉的。外头这片水不干净，先别把后背留给它。",
                open: "穿过城门，往里走。",
            }),
        },
        JourneyBeat {
            title: "拜月水殿",
            place: "黑水祭台",
            objective: "沿石堤越过月坛，走进亮着灯的水殿。",
            way: Some(Way {
                shut: "身后的水还没静。先看清是什么跟着你们。",
                open: "水殿亮着灯，进去看看。",
            }),
        },
        JourneyBeat {
            title: "回梦水道",
            place: "旧梦归潮",
            objective: "穿过水帘长廊。廊下有两扇门，想清楚再推。",
            way: Some(Way {
                shut: "白光的门推不动。水道还没打算放你们走。",
                open: "白光的门开了。",
            }),
        },
        JourneyBeat {
            title: "女娲灵台",
            place: "心渊外台",
            objective: "三盏魂灯，熄掉不该亮的那盏。再看看阵纹缺了什么。",
            way: Some(Way {
                shut: "灵台上的事还没弄明白，走了也得回来。",
                open: "牌坊那头有灯，过去看看。",
            }),
        },
        JourneyBeat {
            title: "旧宫灯引",
            place: "王城旧宫",
            objective: "顺着亮起来的宫灯往里走，去灯树下听听是谁在说话。",
            way: Some(Way {
                shut: "石门开着半扇。宫里的事还没完，先别出去。",
                open: "石门开着，往里走。",
            }),
        },
        JourneyBeat {
            title: "鳞潮将合",
            place: "黑水鳞湾",
            objective: "鳞潮合拢之前，再闯一次水帘长廊。",
            way: Some(Way {
                shut: "鳞光还在水上打转，这会儿走不得。",
                open: "趁鳞潮没合拢，快走。",
            }),
        },
        JourneyBeat {
            title: "梦里客栈",
            place: "回梦客栈",
            objective: "婶婶在院子里等你。过桥之前，把没说完的话说完。",
            way: Some(Way {
                shut: "桥就在那边。可院子里还有人等着你，走不脱。",
                open: "过桥去，别回头。",
            }),
        },
        JourneyBeat {
            title: "圣姑残阵",
            place: "圣姑旧阵",
            objective: "赶走占住阵心的妖物，把断开的护命线取下来。",
            way: Some(Way {
                shut: "红绳还没系上。前头的声音，空着手挡不住。",
                open: "红绳系上了，去石门。",
            }),
        },
        JourneyBeat {
            title: "众愿照心",
            place: "心渊回廊",
            objective: "石门正在合拢。赶在它关死之前，四个人一起过去。",
            way: Some(Way {
                shut: "石门又合上几寸。人没到齐，谁也不许先过去。",
                open: "四个人都到了，过门。",
            }),
        },
        JourneyBeat {
            title: "天蛇祭阶",
            place: "终门祭阶",
            objective: "走完三段祭阶，到终门前去。",
            way: Some(Way {
                shut: "祭阶上还有东西跟着，不能把它带进门去。",
                open: "门开了，一起进去。",
            }),
        },
        JourneyBeat {
            title: "心渊终门",
            place: "水门石台",
            objective: "斩散水影，关上水门。",
            way: None,
        },
    ],
];

pub const JOURNEY_MARKER_PLANS: [&[&[NodeKind]]; CHAPTER_COUNT] = [
    &[
        &[NodeKind::Story, NodeKind::Market, NodeKind::Fight],
        &[NodeKind::Fight, NodeKind::Event, NodeKind::Rest],
        &[NodeKind::Story, NodeKind::Event, NodeKind::Fight],
        &[NodeKind::Story, NodeKind::Rest, NodeKind::Elite],
        &[NodeKind::Boss],
    ],
    &[
        &[NodeKind::Story, NodeKind::Rest, NodeKind::Fight],
        &[NodeKind::Elite, NodeKind::Event, NodeKind::Fight],
        &[NodeKind::Market, NodeKind::Story, NodeKind::Elite],
        &[NodeKind::Fight, NodeKind::Rest, NodeKind::Event],
        &[NodeKind::Boss],
    ],
    &[
        &[NodeKind::Story, NodeKind::Market, NodeKind::Event],
        &[NodeKind::Rest, NodeKind::Fight, NodeKind::Event],
        &[NodeKind::Market, NodeKind::Story, NodeKind::Elite],
        &[NodeKind::Fight, NodeKind::Rest, NodeKind::Event],
        &[NodeKind::Boss],
    ],
    &[
        &[NodeKind::Story, NodeKind::Fight, NodeKind::Elite],
        &[NodeKind::Fight, NodeKind::Fight, NodeKind::Event],
        &[NodeKind::Elite, NodeKind::Fight, NodeKind::Rest],
        &[NodeKind::Story, NodeKind::Rest, NodeKind::Fight],
        &[NodeKind::Boss],
    ],
    &[
        &[NodeKind::Market, NodeKind::Story, NodeKind::Event],
        &[NodeKind::Fight, NodeKind::Event, NodeKind::Elite],
        &[NodeKind::Story, NodeKind::Elite, NodeKind::Event],
        &[NodeKind::Fight, NodeKind::Market, NodeKind::Event],
        &[NodeKind::Boss],
    ],
    &[
        &[NodeKind::Rest, NodeKind::Fight, NodeKind::Market],
        &[
            NodeKind::Fight,
            NodeKind::Elite,
            NodeKind::Event,
            NodeKind::Story,
        ],
        &[NodeKind::Story, NodeKind::Fight, NodeKind::Elite],
        &[NodeKind::Rest, NodeKind::Elite, NodeKind::Story],
        &[NodeKind::Boss],
    ],
    &[
        &[NodeKind::Story, NodeKind::Fight, NodeKind::Rest],
        &[NodeKind::Elite, NodeKind::Event, NodeKind::Fight],
        &[NodeKind::Story, NodeKind::Event, NodeKind::Rest],
        &[NodeKind::Story, NodeKind::Market, NodeKind::Elite],
        &[NodeKind::Story, NodeKind::Fight, NodeKind::Event],
        &[NodeKind::Elite, NodeKind::Rest, NodeKind::Fight],
        &[NodeKind::Story, NodeKind::Event, NodeKind::Fight],
        &[NodeKind::Market, NodeKind::Elite, NodeKind::Rest],
        &[NodeKind::Fight, NodeKind::Story, NodeKind::Event],
        &[NodeKind::Elite, NodeKind::Fight, NodeKind::Story],
        &[NodeKind::Boss],
    ],
];

pub const JOURNEY_INTROS: [&[JourneyIntro]; CHAPTER_COUNT] = [
    &[
        JourneyIntro {
            scene_line: "雨来得急，客人撂下筷子都进了屋。你出来收那两桌碗，却见石板上多了一串黑脚印，从水边的石阶一路印到墙根，雨冲不掉。",
            party_line: "@aunt 「臭小子，别愣着，去看看是谁。河沿上滑，离水远着点，听见没有？」",
        },
        JourneyIntro {
            scene_line: "雨把竹梢压得很低。婶婶塞进你怀里的两个馒头还是热的，客栈的灯也还看得见。再往前，就是你没走过的路了。",
            party_line: "@linger:hurt 「前头横着一排脚印，三个趾头，比脸盆还大。雨还没填满，它刚过去。」",
        },
        JourneyIntro {
            scene_line: "雨停了，月亮正圆。对面沙洲上亮着一盏灯，你喊了几声，没有人应。远处的洞门漏出一线光，像有人隔着门缝往外看。",
            party_line: "@linger:sad 「那扇门夜里从来不开。今晚是谁开的？」",
        },
        JourneyIntro {
            scene_line: "石阶下面全是水。正中的石台上伏着一团黑影，遮去了大半的光。台边横着几个人，一动不动。",
            party_line: "@hero:firm 「五个，一个没少。先把台上那东西赶下来。」",
        },
        JourneyIntro {
            scene_line: "石台后头的拱门通到底下，尽头是一道推不动的石门，该挂铜环的地方只剩两个豁口。一串三趾的焦脚印从门边拐出来，翻过山梁，进了这座破庙。塌了顶的偏殿里悬着一团烧红的漩涡，山里人管它叫妖门。",
            party_line: "@linger:firm 「和十里坡上的脚印一个模样。环要拿回来，我说过的，一个不少。」",
        },
    ],
    &[
        JourneyIntro {
            scene_line: "天刚亮，茅屋前的火还没熄。几畦药被踩得稀烂，一串大脚印从篱笆的缺口一直通到路上。",
            party_line: "@linger:sad 「三年才养成的白芍……不说了，先去泉盆。还有三个人没找到呢。」",
        },
        JourneyIntro {
            scene_line: "走到小港，天擦黑了。家家点起灯，却没有一条船出港。三根缆绳绷得笔直，一头拴在桩上，一头扎进水里，底下有东西在拽。",
            party_line: "@hero:glad 「拽得这么凶，总不会是鱼吧。走，上栈桥看看，今晚说什么也得弄到一条船。」",
        },
        JourneyIntro {
            scene_line: "船家把你们送上岸，死活不肯再往里走。石阶穿过几重残破的月门，一路落到水中的圆坛。坛后就是深门，门扇像一只眼睛，幽幽地泛着紫光。",
            party_line: "@linger:sad 「盆底映出来的就是这里。剩下那三个人，多半是从这条阶上被带下去的。」",
        },
        JourneyIntro {
            scene_line: "又回到救醒船工的那座灵阵前。泉水漫到石圈脚下，就不肯再涨了，满洞都是青绿的光。",
            party_line: "@hero:firm 「人都送上船了。可那扇门不关，明晚它还会喊别人。它要等潮涨，咱们就先把潮喊起来。」",
        },
        JourneyIntro {
            scene_line: "船已经走了，货摊也空了，只把灯留给你们。门上那只眼睛像烧着了一样，紫光漫过石阶，连水里的月亮都变了颜色。",
            party_line: "@linger:firm 「铃我攥着呢。待会儿不管听见谁喊你，你只听铃。」",
        },
    ],
    &[
        JourneyIntro {
            scene_line: "天刚蒙蒙亮，雾还没散。昨夜放出去的河灯没有走远，正从江心倒着漂回来，一盏接一盏，进了桥洞。",
            party_line: "@linger 「阵盘背面那枚漕印，就是苏州盖的。找个船家问问吧，运黑水的是哪条船。」",
        },
        JourneyIntro {
            scene_line: "黄昏赶到赤水渡，老船夫的儿子就是从这里下的水。江水红得像生了锈，水面浮满惨白的河灯，凑近了看，每盏里都映着一张脸。",
            party_line: "@linger:hurt 「有几张脸还在喘气。河魇把活人的魂也勾来了，这些灯不能一概送走。」",
        },
        JourneyIntro {
            scene_line: "船撑出去没多远，又被水流拽了回来，横在渡口边的芦苇湾里。天黑透了，水也不红了，河灯有了暖色，却又掉头往上游走。",
            party_line: "@hero:firm 「灯都扶正了，船还往回走。拽它的东西就在这湾里。不把它收拾了，谁也过不了江。」",
        },
        JourneyIntro {
            scene_line: "水流总算顺了。第二天过了晌午，船停在石堤外头，再近就得碎。你们踩着石板上了江心礁，礁石边横着几条撞碎的船。再往前，就是黑沉沉的洞口。",
            party_line: "@hero 「洞口还挂着铁链。妖怪可不会自己打铁，这地方有人来过。」",
        },
        JourneyIntro {
            scene_line: "穿过蛟巢的水洞，外头是一座荒了的石台，柱子断了大半。三只火盆却还烧着，炭是新添的。台下江水卷成一口大漩，船家管它叫妖门。",
            party_line: "@hero:hurt 「药船断成两截了。你听，漩口上那半截里头，有人在敲。」",
        },
    ],
    &[
        JourneyIntro {
            scene_line: "白河村外，雨打得门楼直响。守药路的红衣剑客林月衡横剑一拦：药船迟了半个月，等来的是两张生面孔。",
            party_line: "@yueheng:firm 「站住，药呢？……船沉了，就剩这封医札？行，老医在祠堂边上那间草屋，门开着，拿给他看。路上这些脏东西，归我。」",
        },
        JourneyIntro {
            scene_line: "老医说，这一带的瘴气，全靠山上荒寺里一道石印压着。爬到半山，雨就落在脚底下了。石阶尽头坐着一尊玉佛，左边的火是金的，右边的火是绿的。",
            party_line: "@yueheng 「上回我送大夫打这儿过，右边那盆也还是金的。走，上去看看。」",
        },
        JourneyIntro {
            scene_line: "裂缝指的地方是黑水镇。比人还粗的树根爬过屋顶，皮底下一道一道发红。满街的门都钉着木板，水声却在街角一遍遍敲门。",
            party_line: "@hero 「楼上亮着灯，里头还有人。咱们走板桥过去，脚下留神，这水沾不得。」",
        },
        JourneyIntro {
            scene_line: "钟亭前的妖物一除，镇上的人敲响了钟，下了一个月的雨这才停了。夕阳底下，接回来的人都进了祠堂，只有村里那口旧井，没有一个人肯靠近。",
            party_line: "@linger 「病人身上的，镇上那些树根里的，是同一股气味。根子就在这口井下面。」",
        },
        JourneyIntro {
            scene_line: "沿着水脉走到天黑，尽头是一口红潭。潭边一棵老树，肚子里烧着一团火，根须一直爬进塌了的旧殿。",
            party_line: "@yueheng:firm 「就是它了。这回大的归你，旁边伸过来的，归我。」",
        },
    ],
    &[
        JourneyIntro {
            scene_line: "桥那头灯楼亮得像白天，人声隔着水也听得清。唯独一条巷子没有挂灯，墙上却亮着一排大大小小的铜镜。",
            party_line: "@yueheng 「灯留着回头再看。送去白河的药船，是在桥那头的码头装的货。当时搬货的人，总有一个还在。」",
        },
        JourneyIntro {
            scene_line: "尚书府前两口铜缸，一口盛着满月，一口盛着弯月。你抬头看了看，天上只有一个月亮。",
            party_line: "@yueheng:firm 「符上落款的国师，就住在这府里。别往正门看。侧门在柏树后头，门缝里漏着青光的那扇。」",
        },
        JourneyIntro {
            scene_line: "侧门外还是半夜，门里却是黄昏。曲廊绕着一池绿水，隔几步便立着一面铜镜。你们走过去了，镜里的人才跟上来。",
            party_line: "@linger:sad 「要是看见另一个我，别急着答应。先听铃声。」",
        },
        JourneyIntro {
            scene_line: "出了月洞门，脚下就是城郊的栈道，前头桥板上扎着几支箭。天该黑了，日头却比方才还高了一截。",
            party_line: "@yueheng:firm 「我等的那船药，账册上记的是水。哪一天，送进哪一口井，一笔不漏。水头在南边，咱们往南走。」",
        },
        JourneyIntro {
            scene_line: "你们下了桥，日头忽然灭了，像有人吹熄一盏灯。眼前竟是尚书府的中庭，一圈铜镜围着一朵石莲，火盆里烧着绿火。",
            party_line: "@yueheng:hurt 「难怪汤煮不热，时辰倒着走。从进那道侧门起，我们就没出过镜子。」",
        },
    ],
    &[
        JourneyIntro {
            scene_line: "追着黑水的来路，你们照国师的密图找到了苗岭。天刚亮，云还沉在山脚下，守鼓人南瑶把你们拦在前哨的木门外。",
            party_line: "@nanyao 「图上这枚印是守鼓人的，上一任守鼓人是我爹。十三年前他上山守雷麟，再没下来。路我来带，印的事，我也要问个明白。」",
        },
        JourneyIntro {
            scene_line: "百越灵道两侧挂着旧符，每走一步，鼓声就从脚底往心口撞。",
            party_line: "@nanyao 「踩石板，别下水。前面那圈铜柱是锁麟阵的头一道锁，雷纹还亮着，谁也别伸手摸。还有一道锁，在坡顶。」",
        },
        JourneyIntro {
            scene_line: "寨门上的符绳断成两截，檐下的铃乱响，山里的妖物已经进来了。寨里的人守着篝火没有走，桌上的酒也还没撤。",
            party_line: "@nanyao:sad 「这道门我十三年没进过了。没人赶我，也没人肯提我爹。」",
        },
        JourneyIntro {
            scene_line: "雷鼓祭台悬在断崖边上，云海就在脚下翻涌。风、云、誓三面石鼓各占一角，鼓面的刻纹泛着紫光。",
            party_line: "@nanyao:firm 「上头就是第二道锁。三面鼓没有响齐，谁上去，雷就劈谁。」",
        },
        JourneyIntro {
            scene_line: "雷在脚下的云里窜。盘龙柱围着一座大石轮，轮边散着几截断链，雷麟站在轮心，一动不动。",
            party_line: "@linger:sad 「它在疼。铁链早就断了，困住它的是那座石轮。轮子碎了，就没有雷去赶黑水了。」",
        },
    ],
    &[
        JourneyIntro {
            scene_line: "南诏旧王城一半泡在浅水里，城墙被日头晒得发白。城门两边的砖上，密密地刻满了名字。",
            party_line: "@linger:sad 「笔迹都不一样，有些还是新刻的。谁应了水里那个声音，它就学会谁，墙上就多一个名字。」",
        },
        JourneyIntro {
            scene_line: "穿过城门，日头忽然没了。拜月水殿没有风，黑水却自己起纹，把灯影拖成细长的蛇。",
            party_line: "@hero:hurt 「都别往水里看。我刚看了一眼，里头那个我，先眨的眼。」",
        },
        JourneyIntro {
            scene_line: "水殿里还是半夜，后门外却又成了傍晚。长廊没有墙，挂的全是水帘。小洲那边，有人在弹琴。",
            party_line: "@nanyao 「这水专挑人记得最牢的事给人看。看可以，别伸手。」",
        },
        JourneyIntro {
            scene_line: "白光的门外，是女娲灵台。月亮快落了，水里那一个却一动也不动。台上的阵纹只亮着大半圈，朝着你们的这一段是灭的。",
            party_line: "@linger:sad 「祖母教我守泉，画的就是这种阵。可她画的，是一整圈。」",
        },
        JourneyIntro {
            scene_line: "出了牌坊，天却刚擦黑。眼前是一座旧宫，宫灯一盏接一盏自己亮了，从脚边一直亮到回廊下的石门。",
            party_line: "@yueheng 「这些灯是给我们点的。它知道我们要来，连走哪条路都知道。」",
        },
        JourneyIntro {
            scene_line: "石门后头，又是那条水道。花还在，桥还在，水却黑了。一层细鳞从水底浮上来，一起一伏，像个活物。",
            party_line: "@nanyao:firm 「桥我数过，没有走错。是它把路拧回来了。」",
        },
        JourneyIntro {
            scene_line: "廊门后头，竟是余杭客栈的后院。太阳斜斜地照着，石板都晒干了，只有那晚的湿足迹还没有干。",
            party_line: "@hero:sad 「酒坛还堆在墙根，板车也没人推回去。都是那天我该干的活。」",
        },
        JourneyIntro {
            scene_line: "过了桥，又是灵台。天边烧着最后一线红，阵纹也成了红的。围着阵心的红绳断了半圈，断头垂在石头上。",
            party_line: "@nanyao 「上回天黑，没认出来。这是圣姑的护命线，当年拦住它的就是这一根。一人系一截，四个人走到门前，阵就全了。」",
        },
        JourneyIntro {
            scene_line: "牌坊那头，旧宫已经入夜，满地都是小灯。回廊下的石门只剩半扇还开着，正一点一点合拢，门缝里漏出白光。",
            party_line: "@linger:firm 「红绳都系好了？那就快走，趁门还开着。」",
        },
        JourneyIntro {
            scene_line: "石门后头就是祭阶，分作三段，水从石蛇口里往下落。最上头的终门里全是白光，门边悬着两口铜钟。",
            party_line: "@yueheng:glad 「照旧，我走最后。放心，这回我会跟上来。」",
        },
        JourneyIntro {
            scene_line: "白光散开，眼前是一片望不到边的静水。客栈的屋顶、渡口的船、发白的城墙都浮在水上，当中一座石台，台后就是水门。",
            party_line: "@hero:firm 「走过的地方，它都搬来了。走，去把门关上。」",
        },
    ],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChapterClearReward {
    pub seal: &'static str,
    /// Told where the boss fell.
    pub after: &'static [&'static str],
    /// The same in a line, above the reward and in the journal.
    pub line: &'static str,
    pub hp: i32,
    pub mp: i32,
    pub atk: i32,
    pub def: i32,
}

/// Chapter boss clears award a visible 章印 plus uneven breakthrough growth, so
/// chapter endings read like story milestones instead of generic loot.
pub const CHAPTER_CLEAR_REWARDS: [ChapterClearReward; CHAPTER_COUNT] = [
    ChapterClearReward {
        seal: "余杭赤火印",
        after: &[
            "赤鬼倒在石阶前。偏殿里那团红漩没了人喂，一圈比一圈转得慢。",
            "@linger:sad 捡起两截铜环，对着火光看断口：「这不是烧出来的。」断口上有一片黑印，像鱼鳞，怎么也擦不掉。",
            "@linger 「药圃的泉水，照得出它从哪儿来。」她把断环包好，望了望山下，「先送他们上船。天快亮了。」",
        ],
        line: "铜环讨了回来，断成两截，断口上一片黑鳞似的印子。底下还有三个人，没有上来。",
        hp: 16,
        mp: 2,
        atk: 4,
        def: 2,
    },
    ChapterClearReward {
        seal: "水月灵誓印",
        after: &[
            "月影散成一滩清水。门上那只眼睛慢慢闭上了。",
            "@linger:sad 还攥着铃，过了好一会儿才问：「要是它也喊你臭小子呢？」",
            "@hero:glad 「那就问它灶上留了什么菜。它答不上来的。」",
            "水里躺着一面阵盘，背面烙着苏州漕印。黑水是坐漕船走的。",
        ],
        line: "深门合上了。船上的人一个不少，都回了岸上。运走黑水的，是苏州来的漕船。",
        hp: 18,
        mp: 2,
        atk: 4,
        def: 2,
    },
    ChapterClearReward {
        seal: "苏州河灯印",
        after: &[
            "黑蛟沉下去之前，一头把漩口那半截船顶回了石台边。它下巴底下那盏灯，在水里亮了很久才灭。",
            "@boatman_young 最后一个出来的，正是在余杭小港送过你们的那个船工，手里攥着半截桨不肯撒：「今儿初几了？我爹还在渡口等着呢。」",
            "@linger:hurt 替他挽起湿袖子，手停住了：「逍遥哥哥，你来看。」那条胳膊上，全是黑斑。",
            "药箱底下压着一封白河来的医札，写的正是这种病。",
        ],
        line: "江心的人都救了出来，芦苇湾那个小丫头等回了爹。老船夫也等回了儿子，只是他胳膊上的黑斑，和白河来的医札上写的一样。",
        hp: 20,
        mp: 3,
        atk: 5,
        def: 2,
    },
    ChapterClearReward {
        seal: "白河清瘴印",
        after: &[
            "树肚子里的火灭了。脚边那几条红根松开了石印，再也不动了。潭水翻了几个泡，慢慢清了，照得见人影。",
            "压在底下的那只木匣，这才拿得出来。抹掉符上的泥，落款清清楚楚：当朝国师。",
            "@yueheng:firm 拿拇指抹过那个落款，把符收进怀里：「这人在京城。我去问他。」",
            "@hero:firm 「我们去问他。」",
        ],
        line: "母根断了，井水清了。病屋里那个孩子能下地了，老医的方子也连夜送去了苏州。",
        hp: 22,
        mp: 3,
        atk: 5,
        def: 3,
    },
    ChapterClearReward {
        seal: "京华破镜印",
        after: &[
            "鬼面落地，后头没有脸，只有一面镜子。镜子裂开，四面的铜镜跟着一齐碎了。",
            "关在镜里的人一个个走出来。有个搬货的汉子一边走，一边念着自己媳妇的名字，怕忘了。",
            "走在最后的是个白发道人。他摊开手，掌心那方朱印正一点点淡下去。",
            "@taoist 「十三年前，我往水里照了一眼。上岸的，就不是我了。」",
            "案上摊着一张密图，一路画进南疆，图角盖着守鼓族的印。",
        ],
        line: "镜阵碎了。来尚书府门口领人的，从半夜排到天亮。",
        hp: 24,
        mp: 3,
        atk: 6,
        def: 3,
    },
    ChapterClearReward {
        seal: "南疆雷誓印",
        after: &[
            "石轮咔的一声，从中间裂开一道缝。光还亮着，却再也拽不住它。雷麟抬起蹄子，迈过轮边，停了停，又迈了一步。",
            "@nanyao:sad 把许愿笺压在断链底下，蹲了一会儿：「还清了。爹，回家吧。」",
            "雷声往远处去了。密图叫雷光照过，现出六条水路，全汇到一个地方：南诏王城底下的心渊。",
        ],
        line: "雷麟走了，那张许愿笺留在了断链底下。运黑水的六条水路，头尾都查清了。",
        hp: 26,
        mp: 3,
        atk: 6,
        def: 4,
    },
    ChapterClearReward {
        seal: "心渊照影印",
        after: &[
            "#gate 水影散了，门却还开着，光一圈一圈往外漾。四个人腕上的红绳忽然绷直，一截接着一截，连成了一圈。",
            "#gate @linger 「碑上要的是一个人。」她把红绳攥紧，「我们来了四个。」",
            "#gate 南瑶抡起鼓槌，在门框上重重敲了一声。门里学来的那些声音，一下子全乱了。",
            "门一寸一寸往回合。只剩一道缝的时候，里头还有人喊你，是婶婶的声音：「臭小子。」",
            "@hero 「灶上留了什么菜？」",
            "里头没有人答。你把最后一道缝推上了。",
        ],
        line: "水门合上了，六条水路里的黑水一点点清了。旧城墙上的名字一个接一个淡下去，水里再没有人喊你。",
        hp: 0,
        mp: 0,
        atk: 0,
        def: 0,
    },
];

// ---------------------------------------------------------------------------
// Run state
// ---------------------------------------------------------------------------

/// Why the current battle started — decides what the Reward screen offers and
/// where control returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FightRank {
    Normal,
    Elite,
    Boss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunRouteCommission {
    pub chapter: usize,
    pub stage: usize,
    pub target: NodeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunCampTactic {
    Breath,
    SwordGuard,
    LingerWard,
    SpiritFocus,
}

impl RunCampTactic {
    pub fn name(self) -> &'static str {
        match self {
            RunCampTactic::Breath => "调息",
            RunCampTactic::SwordGuard => "试剑",
            RunCampTactic::LingerWard => "灵护",
            RunCampTactic::SpiritFocus => "凝灵",
        }
    }

    pub fn battle_line(self) -> &'static str {
        match self {
            RunCampTactic::Breath => {
                "开场回 8 点气血、4 点灵力；出手伤害多 1 点，受击少受 1 点伤。"
            }
            RunCampTactic::SwordGuard => "出剑伤害多 3 点，绝技多 4 点；受击少受 1 点伤。",
            RunCampTactic::LingerWard => "开场回 10 点气血；每次受击少受 3 点伤。",
            RunCampTactic::SpiritFocus => {
                "开场回 8 点灵力；仙术伤害多 3 点，绝技多 4 点；御守多回 2 点灵力。"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunChapterVow {
    Heart,
    Resolve,
    Twin,
}

impl RunChapterVow {
    pub fn from_scores(daoxin: i32, qingyuan: i32) -> Self {
        if qingyuan > daoxin {
            Self::Heart
        } else if daoxin > qingyuan {
            Self::Resolve
        } else {
            Self::Twin
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Heart => "护心誓",
            Self::Resolve => "破势誓",
            Self::Twin => "同心誓",
        }
    }

    pub fn record_line(self) -> &'static str {
        match self {
            Self::Heart => "这一卷的大敌，攻势减一成。",
            Self::Resolve => "这一卷的大敌，气血减去近一成。",
            Self::Twin => "这一卷的大敌，攻势与气血各减半成。",
        }
    }

    pub fn boss_line(self) -> &'static str {
        match self {
            Self::Heart => "你记着要护的人，它的攻势弱了一成。",
            Self::Resolve => "你认准了这一剑，它的气血先折去近一成。",
            Self::Twin => "剑和人你都没放下，它攻势与气血各折半成。",
        }
    }

    pub fn boss_hp_multiplier(self) -> f32 {
        match self {
            Self::Heart => 1.0,
            Self::Resolve => 0.92,
            Self::Twin => 0.95,
        }
    }

    pub fn boss_atk_multiplier(self) -> f32 {
        match self {
            Self::Heart => 0.90,
            Self::Resolve => 1.0,
            Self::Twin => 0.95,
        }
    }
}

/// How the run ended; consumed by the Ending screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunOutcome {
    Defeat,
    VictoryLove,    // 情缘 ending
    VictoryResolve, // 道心 ending
    VictoryBoth,    // 道心情缘双全的隐藏结局
}

/// At these values 道心 and 情缘 bring something new to a fight.
pub const HEART_STEPS: [i32; 2] = [4, 7];

/// The whole roguelike run. Present ⇔ a run is active.
#[derive(Resource)]
pub struct RunState {
    pub chapter: usize,
    /// Map index within the chapter: 0..depth-1 are normal stages, the last
    /// stage is the boss map.
    pub stage: usize,
    /// Active play time measured by the real run states. Large frame gaps are
    /// clamped by the tracking system so suspended-window time is not counted.
    pub play_seconds: f32,
    pub chapter_play_seconds: [f32; CHAPTER_COUNT],
    /// Map used for the previous stage (avoid immediate repeats).
    pub last_map: Option<MapKind>,
    /// Boss rolled for this chapter.
    pub boss: BossKind,
    pub relics: Vec<Relic>,
    /// Ending counters, pushed by story/event choices.
    pub daoxin: i32,
    pub qingyuan: i32,
    /// Rank of the fight currently in progress (set when entering Battle).
    pub current_fight: Option<FightRank>,
    /// The chapter card has been shown for the current chapter.
    pub card_shown: bool,
    /// Everybody wears a piece of the red cord.
    pub cord_taken: bool,
    /// Event-pool indices already drawn this run (no repeats until exhausted).
    pub seen_events: Vec<usize>,
    /// Chapter/story indices already viewed this run. Required story nodes draw
    /// from unseen entries first so one playthrough does not repeat a scene.
    pub seen_story_scenes: Vec<(usize, usize)>,
    /// Resolved choices and what came of them; none can be settled twice.
    pub narrative_log: Vec<narrative::NarrativeRecord>,
    /// Route stages whose main task contract has been explicitly signed.
    pub accepted_journey_tasks: Vec<(usize, usize)>,
    /// Route stages whose signed main task has been turned in at the gate.
    pub completed_journey_tasks: Vec<(usize, usize)>,
    /// Chapter boss seals earned this run, indexed by chapter.
    pub chapter_seals: Vec<usize>,
    /// Optional per-stage local errand currently signed from a Guide marker.
    pub active_route_commission: Option<RunRouteCommission>,
    /// Local guide errands that were completed and rewarded.
    pub completed_route_commissions: Vec<(usize, usize)>,
    /// One story vow recorded by each chapter's 「缘」 choice.
    pub chapter_vows: Vec<(usize, RunChapterVow)>,
    /// Current route-stage rests seen. Used to make camp scenes count in long-run
    /// progress rather than behave like anonymous heal wells.
    pub camp_scenes_seen: Vec<(usize, usize)>,
    /// One prepared camp tactic for the next battle.
    pub active_camp_tactic: Option<RunCampTactic>,
    /// Optional route NPCs / small errands helped during this run.
    pub route_contacts_helped: u32,
    /// Required route mechanisms solved during this run.
    pub route_puzzles_solved: u32,
    /// Set when the run ends; read by the Ending screen.
    pub outcome: Option<RunOutcome>,
    /// Totals for the ending screen.
    pub fights_won: u32,
    /// Lost fights, each of which he was sent back to.
    pub falls: u32,
    /// How many of them since his last victory.
    pub lost_here: u32,
    /// What brought him down the last time, and what helps against it. Only for the picture after it.
    pub felled: String,
    pub battle_lessons_seen: Vec<crate::game::battle::BattleLesson>,
    /// The last ordinary enemy met.
    pub last_foe: Option<usize>,
    pub puzzle_mistakes: u32,
    /// One-shot revive from 檀木符 has been consumed.
    pub revive_used: bool,
    /// 白狐三遇链：0 未遇，1/2/3 已推进到第几遇。
    /// 妖纹(海克斯):战利里随机出现的有代价词条，可叠加成 build。
    pub hexes: Vec<hex::HexMark>,
    /// 已习得的二十式仙术，战斗「仙术」子菜单从这里列出。
    pub skills: Vec<skill::SkillId>,
    pub fox_stage: u8,
    /// 白狐链善恶记号：+1 救过，-1 无视(初遇选择写入)。
    pub fox_kind: i8,
    /// 盲女琴师链：0 未遇，1 听过曲，2 已重逢。
    pub qin_stage: u8,
    /// Paid patron (+1) or quiet listener (-1); shapes the reunion gift.
    pub qin_kind: i8,
}

impl RunState {
    /// What can be found by chance: not what somebody on the way ahead has to give.
    pub fn unfound_relics(&self) -> Vec<Relic> {
        let mut found = ALL_RELICS.to_vec();
        found.retain(|relic| {
            let passed = relic.giver().is_none_or(|chapter| chapter < self.chapter);
            passed && !self.has_relic(*relic)
        });
        found
    }

    pub fn new(rng: &mut Rng) -> Self {
        let chapter = 0;
        let def = &CHAPTERS[chapter];
        let boss = def.bosses[rng.range(0, def.bosses.len() as i32 - 1) as usize];
        Self {
            chapter,
            stage: 0,
            play_seconds: 0.0,
            chapter_play_seconds: [0.0; CHAPTER_COUNT],
            last_map: None,
            boss,
            relics: Vec::new(),
            daoxin: 0,
            qingyuan: 0,
            current_fight: None,
            card_shown: false,
            cord_taken: false,
            seen_events: Vec::new(),
            seen_story_scenes: Vec::new(),
            narrative_log: Vec::new(),
            accepted_journey_tasks: Vec::new(),
            completed_journey_tasks: Vec::new(),
            chapter_seals: Vec::new(),
            active_route_commission: None,
            completed_route_commissions: Vec::new(),
            chapter_vows: Vec::new(),
            camp_scenes_seen: Vec::new(),
            active_camp_tactic: None,
            route_contacts_helped: 0,
            route_puzzles_solved: 0,
            outcome: None,
            fights_won: 0,
            falls: 0,
            lost_here: 0,
            felled: String::new(),
            battle_lessons_seen: Vec::new(),
            last_foe: None,
            puzzle_mistakes: 0,
            revive_used: false,
            hexes: Vec::new(),
            skills: Vec::new(),
            fox_stage: 0,
            fox_kind: 0,
            qin_stage: 0,
            qin_kind: 0,
        }
    }

    /// A bell rings and he stands before the lost fight again, whole.
    pub fn rise(&mut self, stats: &mut PlayerStats) {
        self.falls += 1;
        self.lost_here += 1;
        stats.full_restore();
        stats.potions = stats.potions.max(2);
    }

    /// Advance to the next chapter.
    pub fn next_chapter(&mut self, rng: &mut Rng) {
        self.chapter += 1;
        let def = &CHAPTERS[self.chapter];
        self.boss = def.bosses[rng.range(0, def.bosses.len() as i32 - 1) as usize];
        self.stage = 0;
        self.last_map = None;
        self.card_shown = false;
    }

    /// Total maps in the current chapter (the last one is the boss map).
    pub fn stage_count(&self) -> usize {
        self.chapter_def().depth
    }

    pub fn is_boss_stage(&self) -> bool {
        self.stage + 1 >= self.stage_count()
    }

    pub fn chapter_def(&self) -> &'static ChapterDef {
        &CHAPTERS[self.chapter]
    }

    pub fn journey_beat(&self) -> &'static JourneyBeat {
        let chapter = self.chapter.min(JOURNEY_BEATS.len() - 1);
        let beats = JOURNEY_BEATS[chapter];
        &beats[self.stage.min(beats.len() - 1)]
    }

    pub fn record_play_time(&mut self, seconds: f32) {
        if !seconds.is_finite() || seconds <= 0.0 {
            return;
        }
        self.play_seconds += seconds;
        let chapter = self.chapter.min(CHAPTER_COUNT - 1);
        self.chapter_play_seconds[chapter] += seconds;
    }

    pub fn play_time_summary(&self) -> String {
        format_play_time(self.play_seconds)
    }

    pub fn chapter_play_time_archive_summary(&self) -> String {
        let parts = self
            .chapter_play_seconds
            .iter()
            .enumerate()
            .map(|(chapter, seconds)| format!("卷{} {}", chapter + 1, format_play_time(*seconds)))
            .collect::<Vec<_>>();
        parts
            .chunks(4)
            .map(|chunk| chunk.join(" · "))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn record_route_contact(&mut self) {
        self.route_contacts_helped += 1;
    }

    pub fn route_commission_id(&self) -> (usize, usize) {
        (self.chapter, self.stage)
    }

    /// What the errand taken on this stage asks for.
    pub fn errand_taken(&self) -> Option<NodeKind> {
        self.active_route_commission
            .filter(|c| (c.chapter, c.stage) == self.route_commission_id())
            .map(|commission| commission.target)
    }

    pub fn is_route_commission_completed(&self) -> bool {
        self.completed_route_commissions
            .contains(&self.route_commission_id())
    }

    pub fn accept_route_commission(&mut self, target: NodeKind) -> bool {
        if self.is_route_commission_completed() {
            return false;
        }
        let commission = RunRouteCommission {
            chapter: self.chapter,
            stage: self.stage,
            target,
        };
        if self.active_route_commission == Some(commission) {
            false
        } else {
            self.active_route_commission = Some(commission);
            true
        }
    }

    pub fn complete_route_commission(&mut self, kind: NodeKind) -> bool {
        let Some(commission) = self.active_route_commission else {
            return false;
        };
        if (commission.chapter, commission.stage) != self.route_commission_id()
            || commission.target != kind
            || self
                .completed_route_commissions
                .contains(&self.route_commission_id())
        {
            return false;
        }
        self.completed_route_commissions
            .push(self.route_commission_id());
        self.active_route_commission = None;
        self.record_route_contact();
        true
    }

    pub fn chapter_route_contacts(&self) -> usize {
        self.completed_route_commissions
            .iter()
            .filter(|(chapter, _)| *chapter == self.chapter)
            .count()
    }

    pub fn route_guidance_rank(&self) -> usize {
        self.chapter_route_contacts().min(3)
    }

    pub fn route_guidance_multiplier(&self) -> f32 {
        match self.route_guidance_rank() {
            0 => 1.0,
            1 => 0.92,
            2 => 0.84,
            _ => 0.76,
        }
    }

    /// How much of an enemy's sight reaches the party, 0..1.
    pub fn stealth(&self) -> f32 {
        self.route_guidance_multiplier()
            * if self.has_hex(hex::HexMark::MistWalk) {
                0.5
            } else {
                1.0
            }
    }

    pub fn route_boss_preparation_rank(&self) -> usize {
        match self.chapter_route_contacts() {
            0 | 1 => 0,
            2 => 1,
            _ => 2,
        }
    }

    pub fn route_boss_hp_multiplier(&self) -> f32 {
        match self.route_boss_preparation_rank() {
            0 | 1 => 1.0,
            _ => 0.96,
        }
    }

    pub fn route_boss_atk_multiplier(&self) -> f32 {
        match self.route_boss_preparation_rank() {
            0 => 1.0,
            1 => 0.96,
            _ => 0.92,
        }
    }

    pub fn route_boss_restore(&self) -> (i32, i32) {
        match self.route_boss_preparation_rank() {
            0 => (0, 0),
            1 => (8, 4),
            _ => (12, 8),
        }
    }

    pub fn record_route_puzzle(&mut self) {
        self.route_puzzles_solved += 1;
    }

    pub fn record_chapter_vow(&mut self, chapter: usize, vow: RunChapterVow) -> bool {
        if self
            .chapter_vows
            .iter()
            .any(|(recorded, _)| *recorded == chapter)
        {
            false
        } else {
            self.chapter_vows.push((chapter, vow));
            true
        }
    }

    pub fn chapter_vow(&self, chapter: usize) -> Option<RunChapterVow> {
        self.chapter_vows
            .iter()
            .find_map(|(recorded, vow)| (*recorded == chapter).then_some(*vow))
    }

    pub fn current_chapter_vow(&self) -> Option<RunChapterVow> {
        self.chapter_vow(self.chapter)
    }

    pub fn journey_task_id(&self) -> (usize, usize) {
        (self.chapter, self.stage)
    }

    pub fn is_journey_task_accepted(&self) -> bool {
        self.accepted_journey_tasks
            .iter()
            .any(|task| *task == self.journey_task_id())
    }

    pub fn is_journey_task_completed(&self) -> bool {
        self.completed_journey_tasks
            .iter()
            .any(|task| *task == self.journey_task_id())
    }

    pub fn accept_journey_task(&mut self) -> bool {
        let task = self.journey_task_id();
        if self.accepted_journey_tasks.contains(&task) {
            false
        } else {
            self.accepted_journey_tasks.push(task);
            true
        }
    }

    pub fn complete_journey_task(&mut self) -> bool {
        let task = self.journey_task_id();
        if !self.accepted_journey_tasks.contains(&task) {
            self.accepted_journey_tasks.push(task);
        }
        if self.completed_journey_tasks.contains(&task) {
            false
        } else {
            self.completed_journey_tasks.push(task);
            true
        }
    }

    pub fn chapter_clear_reward(&self) -> &'static ChapterClearReward {
        &CHAPTER_CLEAR_REWARDS[self.chapter.min(CHAPTER_CLEAR_REWARDS.len() - 1)]
    }

    /// Which of the two the hero leans to. The last enemy and the ending both ask.
    pub fn heart_leads(&self) -> bool {
        self.qingyuan >= self.daoxin
    }

    /// Where a won fight leads. What becomes of a boss is told before anything is handed out.
    pub fn after_victory(&self) -> AppState {
        match self.current_fight {
            Some(FightRank::Boss) => AppState::RunScene,
            _ => AppState::Reward,
        }
    }

    pub fn record_chapter_clear(&mut self) -> bool {
        // The seal is what the last stage of a chapter gives. Keep both ledgers atomic so
        // chapter transitions cannot leave the main task permanently open.
        self.complete_journey_task();
        let chapter = self.chapter.min(CHAPTER_CLEAR_REWARDS.len() - 1);
        if self.chapter_seals.contains(&chapter) {
            false
        } else {
            self.chapter_seals.push(chapter);
            true
        }
    }

    pub fn camp_scene_id(&self) -> (usize, usize) {
        (self.chapter, self.stage)
    }

    pub fn record_camp_scene(&mut self) -> bool {
        let scene = self.camp_scene_id();
        if self.camp_scenes_seen.contains(&scene) {
            false
        } else {
            self.camp_scenes_seen.push(scene);
            true
        }
    }

    pub fn set_camp_tactic(&mut self, tactic: RunCampTactic) {
        self.active_camp_tactic = Some(tactic);
    }

    pub fn take_camp_tactic(&mut self) -> Option<RunCampTactic> {
        self.active_camp_tactic.take()
    }

    pub fn available_camp_tactics(&self) -> Vec<RunCampTactic> {
        let mut tactics = vec![RunCampTactic::Breath, RunCampTactic::SwordGuard];
        if self.party_companions().contains(&Companion::Linger) {
            tactics.push(RunCampTactic::LingerWard);
        }
        if self.party_companions().contains(&Companion::SpiritWitch) {
            tactics.push(RunCampTactic::SpiritFocus);
        }
        tactics
    }

    /// What one sees at this fire, and what a companion says there.
    pub fn camp_lines(&self) -> [&'static str; 2] {
        match (self.chapter, self.stage) {
            (0, 1) => [
                "雨敲着茅棚，火堆把湿透的衣摆烘出白汽。隔着竹子，还看得见客栈的灯。",
                "@linger:glad 「这个时辰，你平日在做什么？」听说是收碗，灵儿往火里添了根柴，「那今晚的碗，谁收？」",
            ],
            (0, 3) => [
                "守阵人在水边生了一堆火。水珠从洞顶落下来，隔很久才响一声，满洞都听得见。",
                "@linger 望着水中间那座石台：「小时候跟祖母来，她只许我坐在这儿，不许过去。」她把你的湿袖子扯到火边，「别动，一会儿就干。」",
            ],
            (1, 0) => [
                "茅屋前的火还旺着。守火的村妇往旁边挪了挪，给你们让出半截圆木。",
                "@linger 往你手心里放了两片叶子：「左边这片止血，右边这片要命。祖母只教了我一遍。你记住了？」",
            ],
            (1, 3) => [
                "守阵人那堆火还没熄。绿光从水底透上来，一明一暗，像整座洞天在喘气。",
                "@linger:sad 「进那道门之前，你先答应我一件事。」灵儿没有抬头，「别一个人挡在前头。」",
            ],
            (2, 1) => [
                "水是红的，灯是白的。草棚下一堆小小的火，照不出几步远。",
                "@linger:sad 「每一盏白灯，都是一个还没回家的人。」灵儿把柴往上架了架，「我们多坐一会儿，让他们也暖暖。」",
            ],
            (2, 3) => [
                "浪头拍着礁石，守水的木楼吱呀作响。楼下那堆火背着风，烧得倒稳。",
                "@linger 「你会水吗？」你说会一点。灵儿想了想，把绳子的另一头系在了你腰上。",
            ],
            (3, 2) => [
                "草棚里坐着个刚逃出来的汉子，见你们来，往火盆边让了让。谁都没说话。板缝底下，黑水一下一下舔着桩子。",
                "@yueheng 把干粮掰开，大的那半递给了他，才回头看你的鞋：「脱了，烤干再走。在这种地方，脚要紧。」",
            ],
            (3, 3) if self.fox_kind > 0 => [
                "祠堂前的药炉熄了，砖还是温的。炉台边多了一小捆草药，扎药的绳子上缠着两根白毛。",
                "@linger:glad 把白毛绕在指头上，看了一会儿，笑了：「十里坡那位，还记着你呢。」",
            ],
            (3, 3) => [
                "祠堂前的药炉熄了，砖还是温的。你们靠着炉子坐下，窗纸里透出灯光，咳声一阵有，一阵没有。",
                "@yueheng:sad 擦着剑，忽然说：「那船药，我等了半个月。往后再有船来，我自己押。」",
            ],
            (5, 0) => [
                "前哨的木门边生着一堆火，旁边横着两段圆木。你们坐下来，从鞋里倒出半把沙土。",
                "@nanyao 「进了山，先听。」南瑶把手掌贴在地上，「山不说话的时候，你们也别说话。」",
            ],
            (5, 3) => [
                "雨打得纸幡啪啪地响，祭台上的紫光一圈一圈亮着。火苗每听见一声雷，就矮一矮。",
                "@nanyao:sad 「小时候一打雷，我爹就让我数鼓。」南瑶把铜铃埋进火堆边的灰里，「数到一百，雷就走远了。今天我数到三百了。」",
            ],
            (6, 0) => [
                "断墙替你们挡住了风。四个人的影子投在晒得发白的砖上，像是这城里还住着人。",
                "@linger 把自己那份饭团掰下一半，搁在墙角：「住这儿的人，也该吃饭了。」",
            ],
            (6, 2) => [
                "回廊的墙是一面面落下来的水。水帘后头也生着一堆火，也坐着四个人。",
                "@yueheng 「别过去。」林月衡拉住你，朝水帘后头抬了抬下巴，「那边那个我，笑得太多了。」",
            ],
            (6, 5) => [
                "水面浮起一层细鳞，又沉下去。火光照不到的地方，有什么在慢慢翻身。",
                "@nanyao:firm 「它在数我们有几个人。」南瑶听着水声，把手里的铃按住了，「让它数。四个，一个不少。」",
            ],
            (6, 7) => [
                "牌楼那头红成一片，石台上只剩这一堆火。前头的路，从这里已经看得见了。",
                "@linger:glad 「婶婶那碗面，我也想吃。要真的。」灵儿抱着膝盖望着火，「你呢？」你说，想睡觉。她笑了：「那就吃完再睡。」",
            ],
            _ => ["火堆旁让出一小块干地。", "你们坐下来，把鞋烤干。"],
        }
    }

    pub fn party_companions(&self) -> &'static [Companion] {
        // A drawn or merely entered story is not a meeting: only a resolved choice joins her.
        if !self.has_settled(narrative::NarrativeKind::Story(0, 0)) {
            return &RUN_PARTY_SOLO;
        }
        match self.chapter {
            0..=2 => &RUN_PARTY_LINGER,
            3 | 4 => &RUN_PARTY_SWORD,
            _ => &RUN_PARTY_FULL,
        }
    }

    pub fn journey_marker_plan(&self) -> &'static [NodeKind] {
        let chapter = self.chapter.min(JOURNEY_MARKER_PLANS.len() - 1);
        let plans = JOURNEY_MARKER_PLANS[chapter];
        plans[self.stage.min(plans.len() - 1)]
    }

    pub fn journey_intro(&self) -> &'static JourneyIntro {
        let chapter = self.chapter.min(JOURNEY_INTROS.len() - 1);
        let intros = JOURNEY_INTROS[chapter];
        &intros[self.stage.min(intros.len() - 1)]
    }

    pub fn journey_map(&self) -> MapKind {
        let chapter = self.chapter.min(JOURNEY_MAPS.len() - 1);
        let maps = JOURNEY_MAPS[chapter];
        maps[self.stage.min(maps.len() - 1)]
    }

    pub fn has_relic(&self, relic: Relic) -> bool {
        self.relics.contains(&relic)
    }

    /// Pick the authored route map for this stage. Its topology blueprint and
    /// terrain profile both follow the journey beat.
    pub fn roll_map(&mut self) -> MapKind {
        let pick = self.journey_map();
        self.last_map = Some(pick);
        pick
    }

    /// The side story whose next meeting is due, if any.
    pub fn side_story(&self) -> Option<usize> {
        use content as c;
        let warm = self.fox_kind > 0;
        match (self.fox_stage, self.chapter) {
            (0, 0) => return Some(c::EV_FOX1),
            (1, 2..) => {
                return Some(if warm {
                    c::EV_FOX2_WARM
                } else {
                    c::EV_FOX2_COLD
                });
            }
            (2, 6..) => {
                return Some(if warm {
                    c::EV_FOX3_WARM
                } else {
                    c::EV_FOX3_COLD
                });
            }
            _ => {}
        }
        match (self.qin_stage, self.chapter) {
            (0, 2..=4) => Some(c::EV_QIN1),
            (1, 6..) => Some(c::EV_QIN2),
            _ => None,
        }
    }

    pub fn see_event(&mut self, index: usize) {
        if !self.seen_events.contains(&index) {
            self.seen_events.push(index);
        }
    }

    /// The chapter's next story, in the order of the stages they belong to.
    pub fn draw_story(&mut self) -> usize {
        let chapter = self.chapter.min(CHAPTER_COUNT - 1);
        let count = content::story_count(chapter);
        let index = (0..count)
            .find(|index| !self.seen_story_scenes.contains(&(chapter, *index)))
            .unwrap_or(count - 1);
        if !self.seen_story_scenes.contains(&(chapter, index)) {
            self.seen_story_scenes.push((chapter, index));
        }
        index
    }

    // --- 妖纹(海克斯)聚合查询：战斗与地图钩子从这里读效果 ---

    pub fn has_hex(&self, h: hex::HexMark) -> bool {
        self.hexes.contains(&h)
    }

    /// 攻击加成合计(磐心-2 / 燃魂+3 / 星孤：法宝<3 时+6 / 血怒：半血下+5)。
    pub fn hex_atk_delta(&self, hp: i32, max_hp: i32) -> i32 {
        use hex::HexMark as H;
        let mut d = 0;
        if self.has_hex(H::StoneHeart) {
            d -= 2;
        }
        if self.has_hex(H::SoulBurn) {
            d += 3;
        }
        if self.has_hex(H::LoneStar) && self.relics.len() < 3 {
            d += 6;
        }
        if self.has_hex(H::BloodRage) && hp * 2 < max_hp {
            d += 5;
        }
        d
    }

    /// 仙术伤害加成(蚀月+6 / 燃魂+3)。
    pub fn hex_spell_bonus(&self) -> i32 {
        use hex::HexMark as H;
        let mut d = 0;
        if self.has_hex(H::MoonBite) {
            d += 6;
        }
        if self.has_hex(H::SoulBurn) {
            d += 3;
        }
        d
    }

    /// 仙术费用增量(蚀月+2)。
    pub fn hex_spell_cost_delta(&self) -> i32 {
        if self.has_hex(hex::HexMark::MoonBite) {
            2
        } else {
            0
        }
    }

    /// 绝技所需气势(妖契 2,否则默认 3)。
    pub fn hex_burst_cost(&self) -> u32 {
        if self.has_hex(hex::HexMark::DemonPact) {
            2
        } else {
            3
        }
    }

    /// 绝技后的自伤(妖契 4)。
    pub fn hex_burst_self_hurt(&self) -> i32 {
        if self.has_hex(hex::HexMark::DemonPact) {
            4
        } else {
            0
        }
    }

    /// 御守追加减免(磐心 8)。
    pub fn hex_guard_block(&self) -> i32 {
        if self.has_hex(hex::HexMark::StoneHeart) {
            8
        } else {
            0
        }
    }

    /// 御守回灵增减(疾风 -2)。
    pub fn hex_guard_mp_delta(&self) -> i32 {
        if self.has_hex(hex::HexMark::GaleStep) {
            -2
        } else {
            0
        }
    }

    /// 御守是否叠气势(疾风)。
    pub fn hex_guard_momentum(&self) -> bool {
        self.has_hex(hex::HexMark::GaleStep)
    }

    /// 每战首次攻击的伤害倍率(雷引 1.5)。
    pub fn hex_first_strike_mul(&self) -> f32 {
        if self.has_hex(hex::HexMark::ThunderBrand) {
            1.5
        } else {
            1.0
        }
    }

    /// 敌人本战首击附加伤害(雷引 3)。
    pub fn hex_enemy_first_hit_bonus(&self) -> i32 {
        if self.has_hex(hex::HexMark::ThunderBrand) {
            3
        } else {
            0
        }
    }

    /// 击杀回血(血偿 6)。
    pub fn hex_kill_heal(&self) -> i32 {
        if self.has_hex(hex::HexMark::BloodTithe) {
            6
        } else {
            0
        }
    }

    /// 开战失灵(血偿 2)。
    pub fn hex_battle_start_mp_loss(&self) -> i32 {
        if self.has_hex(hex::HexMark::BloodTithe) {
            2
        } else {
            0
        }
    }

    /// 敌人回合后的回血(韧藤 2)。
    pub fn hex_enemy_turn_regen(&self) -> i32 {
        if self.has_hex(hex::HexMark::Vinegrip) {
            2
        } else {
            0
        }
    }

    /// 药水回复增减(韧藤 -10)。
    pub fn hex_potion_delta(&self) -> i32 {
        if self.has_hex(hex::HexMark::Vinegrip) {
            -10
        } else {
            0
        }
    }

    /// 战斗结束的失血(燃魂 4)。
    pub fn hex_battle_end_hp_loss(&self) -> i32 {
        if self.has_hex(hex::HexMark::SoulBurn) {
            4
        } else {
            0
        }
    }

    /// 每胜一场的额外钱财(贪泉 18)。
    pub fn hex_win_gold(&self) -> u32 {
        if self.has_hex(hex::HexMark::GreedSpring) {
            18
        } else {
            0
        }
    }

    /// 战利钱财倍率(雾行 ×0.7)。
    pub fn hex_gold_mul(&self) -> f32 {
        if self.has_hex(hex::HexMark::MistWalk) {
            0.7
        } else {
            1.0
        }
    }

    /// 每程入图的失血(贪泉 3)。
    pub fn hex_stage_hp_loss(&self) -> i32 {
        if self.has_hex(hex::HexMark::GreedSpring) {
            3
        } else {
            0
        }
    }

    /// 法宝掉率是否减半(星孤)。
    pub fn hex_relic_drop_halved(&self) -> bool {
        self.has_hex(hex::HexMark::LoneStar)
    }

    /// 被妖物追上也不失先机(断因)。
    pub fn hex_never_caught(&self) -> bool {
        self.has_hex(hex::HexMark::SeveredFate)
    }

    /// 灵泉治疗是否减半(断因)。
    pub fn hex_spring_halved(&self) -> bool {
        self.has_hex(hex::HexMark::SeveredFate)
    }

    // --- 道心/情缘里程碑：剧情计数直接反哺战斗 ---

    /// 情缘≥4:灵儿灵息缠身，敌人每回合行动后为你回血。
    pub fn bond_regen(&self) -> i32 {
        if self.qingyuan >= HEART_STEPS[0] && self.party_companions().contains(&Companion::Linger) {
            2
        } else {
            0
        }
    }

    /// 情缘≥7:开战灵儿先布灵息护罩(开战回血)。
    pub fn bond_shield(&self) -> i32 {
        if self.qingyuan >= HEART_STEPS[1] && self.party_companions().contains(&Companion::Linger) {
            8
        } else {
            0
        }
    }

    /// 道心≥4:绝技·剑气爆发威力 ×1.3。
    pub fn resolve_burst_mul(&self) -> f32 {
        if self.daoxin >= HEART_STEPS[0] {
            1.3
        } else {
            1.0
        }
    }

    /// 御守卸力后保留的伤害百分比：道心≥7 时 35%→20%。
    pub fn guard_keep_pct(&self) -> i32 {
        if self.daoxin >= HEART_STEPS[1] {
            20
        } else {
            35
        }
    }

    /// 道心≥7:御守回灵 4→6。
    pub fn guard_mp_restore(&self) -> i32 {
        if self.daoxin >= HEART_STEPS[1] { 6 } else { 4 }
    }

    // --- relic-driven battle modifiers, summed over owned relics ---

    fn sum_relics(&self, f: impl Fn(Relic) -> i32) -> i32 {
        self.relics.iter().copied().map(f).sum()
    }

    pub fn attack_bonus(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::SwordTassel => 5,
            Relic::ChixiaoCore => 4,
            _ => 0,
        })
    }

    pub fn spell_bonus(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::SwordSutra => 9,
            Relic::StarSand => 5,
            _ => 0,
        })
    }

    pub fn spell_cost_delta(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::SpiritPendant => -2,
            _ => 0,
        })
    }

    pub fn potion_bonus(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::JadeVial => 25,
            _ => 0,
        })
    }

    pub fn incoming_reduction(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::TortoiseArmor => 3,
            Relic::VajraPestle => 2,
            _ => 0,
        })
    }

    /// Extra reduction that only applies to an enemy's凶猛强击.
    pub fn strong_hit_guard(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::TigerTalisman => 5,
            _ => 0,
        })
    }

    pub fn flee_always(&self) -> bool {
        self.has_relic(Relic::CloudSleeves)
    }

    pub fn on_kill_heal(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::BloodBead => 12,
            _ => 0,
        })
    }

    pub fn on_kill_mana(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::SoulLantern => 4,
            _ => 0,
        })
    }

    pub fn opening_strike(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::ThunderDrum => 15,
            _ => 0,
        })
    }

    /// Heal applied to the player at the start of every battle.
    pub fn battle_start_heal(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::BreathSoil => 10,
            _ => 0,
        })
    }

    /// Flat debuff applied to the enemy's attack at spawn.
    pub fn enemy_atk_debuff(&self) -> i32 {
        self.sum_relics(|r| match r {
            Relic::YinYangMirror => 3,
            _ => 0,
        })
    }

    pub fn gold_multiplier(&self) -> f32 {
        if self.has_relic(Relic::PixiuPouch) {
            1.5
        } else {
            1.0
        }
    }

    /// Extra damage multiplier vs elites and bosses.
    pub fn hunter_multiplier(&self, rank: FightRank) -> f32 {
        if rank != FightRank::Normal && self.has_relic(Relic::KunlunMirror) {
            1.25
        } else {
            1.0
        }
    }

    pub fn rest_multiplier(&self) -> i32 {
        if self.has_relic(Relic::DrunkenBrew) {
            2
        } else {
            1
        }
    }

    /// 檀木符 revive, if available. Returns true and consumes it.
    pub fn try_revive(&mut self) -> bool {
        if self.has_relic(Relic::SandalCharm) && !self.revive_used {
            self.revive_used = true;
            true
        } else {
            false
        }
    }
}

/// Stat multipliers for the battle being entered (normal/elite scaling).
/// Inserted next to `PendingEncounter` by the node map; read by
/// `spawn_battle`.
#[derive(Resource, Clone, Copy)]
pub struct RunBattleMods {
    pub hp_mul: f32,
    pub atk_mul: f32,
    pub rank: FightRank,
}

/// Build the encounter parameters for a node fight and remember its rank.
pub fn battle_mods_for(run: &RunState, rank: FightRank) -> RunBattleMods {
    let def = run.chapter_def();
    match rank {
        // Each boss belongs to one chapter; its own numbers are made for the hero who gets there.
        FightRank::Boss => RunBattleMods {
            hp_mul: 1.0,
            atk_mul: 1.0,
            rank,
        },
        FightRank::Elite => RunBattleMods {
            hp_mul: def.enemy_hp_mul * 1.40,
            atk_mul: def.enemy_atk_mul * 1.15,
            rank,
        },
        FightRank::Normal => RunBattleMods {
            hp_mul: def.enemy_hp_mul,
            atk_mul: def.enemy_atk_mul,
            rank,
        },
    }
}

/// Encounter kind for a node.
pub fn encounter_kind_for(run: &RunState, kind: NodeKind) -> EncounterKind {
    match kind {
        NodeKind::Boss => EncounterKind::Boss(run.boss),
        _ => EncounterKind::Random,
    }
}

fn format_play_time(seconds: f32) -> String {
    let total = seconds.max(0.0).round() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

fn track_run_play_time(
    time: Res<Time>,
    state: Res<State<AppState>>,
    run: Option<ResMut<RunState>>,
) {
    let Some(mut run) = run else { return };
    if matches!(
        state.get(),
        AppState::NodeMap | AppState::RunScene | AppState::Battle | AppState::Reward
    ) {
        run.record_play_time(time.delta_secs().min(0.25));
    }
}

// ---------------------------------------------------------------------------
// Plugin
// ---------------------------------------------------------------------------

pub struct RoguelikePlugin;

impl Plugin for RoguelikePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((hud::HudPlugin, atlas::AtlasPlugin))
            .add_plugins((
                title::TitlePlugin,
                reward::RewardPlugin,
                ending::EndingPlugin,
            ))
            .add_message::<scene::Notice>()
            .add_message::<scene::Happening>()
            .init_resource::<event::RunDialogue>()
            .init_resource::<book::InventoryOpen>()
            .init_resource::<book::Reading>()
            .add_systems(Update, track_run_play_time)
            // `NodeMap` is a zero-frame hop: it rolls the next stage's map
            // and markers into `RunSceneState`, then enters the scene.
            .add_systems(
                Update,
                scene::advance_stage.run_if(in_state(AppState::NodeMap)),
            )
            .add_systems(
                OnEnter(AppState::RunScene),
                (atlas::close, cast::open_place, ApplyDeferred, hud::spawn).chain(),
            )
            .add_systems(OnExit(AppState::RunScene), cast::close_place)
            .add_systems(
                Update,
                (
                    (
                        dialogue_ui::pointer_input,
                        event::run_dialogue_input,
                        scene::place_stage,
                        scene::open_journey_intro.run_if(hud::curtain_up),
                        scene::take_cord,
                        scene::end_chapter,
                        atlas::roll,
                        atlas::interact,
                        book::interact,
                        book::toggle,
                    )
                        .chain(),
                    (scene::point, scene::walk, scene::watch)
                        .chain()
                        .run_if(hud::curtain_up),
                    (
                        cast::enter,
                        ApplyDeferred,
                        cast::follow_hero,
                        cast::turn_up,
                        cast::animate_others,
                        cast::go_free,
                        cast::make_room,
                        (cast::look_up, cast::come_over).chain(),
                        cast::light_parts,
                        cast::drown,
                        cast::put_out,
                        staging::frame_scene,
                        gate::close,
                    )
                        .chain(),
                    (
                        hud::reshape,
                        hud::update,
                        hud::move_dots,
                        hud::point_out,
                        hud::speak,
                        hud::lift_veil,
                        dialogue_ui::update,
                        dialogue_ui::animate,
                        plate::change,
                        plate::live,
                        book::write,
                        ApplyDeferred,
                        book::play,
                        book::cover_edges,
                    )
                        .chain(),
                    (
                        atlas::show,
                        atlas::unroll,
                        atlas::draw,
                        atlas::swell,
                        atlas::grow,
                        atlas::write,
                        atlas::look,
                    )
                        .chain(),
                    save::autosave_run_checkpoint,
                )
                    .chain()
                    .in_set(super::world::WorldSet::Act)
                    .run_if(in_state(AppState::RunScene)),
            )
            .add_systems(
                Update,
                (cast::see_off, cast::come_to_light).in_set(super::world::WorldSet::Act),
            )
            .add_systems(OnEnter(AppState::Ending), save::settle_on_ending);
    }
}

#[cfg(test)]
mod tests {
    use super::super::core::Rng;
    use super::*;

    #[test]
    fn high_affinity_without_a_meeting_cannot_summon_linger_support() {
        let mut rng = Rng(12345);
        let mut run = RunState::new(&mut rng);
        let mut stats = crate::game::core::PlayerStats::default();
        run.qingyuan = 10;
        run.stage = 1;
        assert_eq!(run.bond_regen(), 0);
        assert_eq!(run.bond_shield(), 0);
        let mut dialogue = event::RunDialogue::default();
        dialogue.open_story(0, 0);
        event::resolve_choice(&mut dialogue, 0, &mut stats, &mut run, &mut rng);
        assert_eq!(run.bond_regen(), 2);
        assert_eq!(run.bond_shield(), 8);
    }

    #[test]
    fn party_requires_a_resolved_first_meeting_and_not_stage_or_story_draws() {
        let mut rng = Rng(12345);
        let mut run = RunState::new(&mut rng);
        let mut stats = crate::game::core::PlayerStats::default();
        run.seen_story_scenes.push((0, 0));
        run.stage = 1;
        assert!(run.party_companions().is_empty());
        assert!(
            !run.available_camp_tactics()
                .contains(&RunCampTactic::LingerWard)
        );
        let mut dialogue = event::RunDialogue::default();
        dialogue.open_story(0, 0);
        assert!(run.party_companions().is_empty());
        event::resolve_choice(&mut dialogue, 0, &mut stats, &mut run, &mut rng);
        assert_eq!(run.party_companions(), &[Companion::Linger]);
        assert!(
            run.available_camp_tactics()
                .contains(&RunCampTactic::LingerWard)
        );
        run.chapter = 3;
        assert_eq!(run.party_companions(), &RUN_PARTY_SWORD);
        run.chapter = 5;
        assert_eq!(run.party_companions(), &RUN_PARTY_FULL);
        assert!(JOURNEY_INTROS[3][0].scene_line.contains("剑客林月衡"));
        assert!(JOURNEY_INTROS[5][0].scene_line.contains("守鼓人南瑶"));
        assert!(
            !JOURNEY_INTROS[2]
                .iter()
                .any(|intro| intro.party_line.starts_with("林月衡"))
        );
    }

    #[test]
    fn journey_beats_match_chapter_depths() {
        assert_eq!(JOURNEY_BEATS.len(), CHAPTER_COUNT);
        assert_eq!(JOURNEY_MARKER_PLANS.len(), CHAPTER_COUNT);
        assert_eq!(JOURNEY_INTROS.len(), CHAPTER_COUNT);
        assert_eq!(JOURNEY_MAPS.len(), CHAPTER_COUNT);
        assert_eq!(CHAPTER_CLEAR_REWARDS.len(), CHAPTER_COUNT);
        assert_eq!(content::CHAPTER_CARDS.len(), CHAPTER_COUNT);
        assert_eq!(content::STORY_SCENES.len(), CHAPTER_COUNT);
        assert_eq!(content::STORY_EXTRA.len(), CHAPTER_COUNT);
        assert_eq!(CHAPTER_COUNT, 7);
        assert_eq!(CHAPTERS[0].bosses, &[BossKind::MountainFiend]);
        assert_eq!(CHAPTERS[6].bosses, &[BossKind::DreamEclipse]);
        assert_eq!(CHAPTER_CLEAR_REWARDS[0].seal, "余杭赤火印");
        assert_eq!(CHAPTER_CLEAR_REWARDS[6].seal, "心渊照影印");
        assert_eq!(CHAPTER_CLEAR_REWARDS[6].hp, 0);
        let total_stages: usize = CHAPTERS.iter().map(|chapter| chapter.depth).sum();
        assert_eq!(total_stages, JOURNEY_ROUTE_STAGES);
        let mut unique_maps = Vec::new();
        for (chapter, beats) in JOURNEY_BEATS.iter().enumerate() {
            assert_eq!(
                beats.len(),
                CHAPTERS[chapter].depth,
                "{} should have one journey beat per map stage",
                CHAPTERS[chapter].title
            );
            let intros = JOURNEY_INTROS[chapter];
            assert_eq!(
                intros.len(),
                CHAPTERS[chapter].depth,
                "{} should have one authored intro per map stage",
                CHAPTERS[chapter].title
            );
            let route_maps = JOURNEY_MAPS[chapter];
            assert_eq!(
                route_maps.len(),
                CHAPTERS[chapter].depth,
                "{} should have one authored map kind per route beat",
                CHAPTERS[chapter].title
            );
            for (stage, map) in route_maps.iter().copied().enumerate() {
                assert!(
                    CHAPTERS[chapter].maps.contains(&map),
                    "{} stage {} uses a map outside the chapter pool: {:?}",
                    CHAPTERS[chapter].title,
                    stage + 1,
                    map
                );
                if stage > 0 {
                    assert_ne!(
                        route_maps[stage - 1],
                        map,
                        "{} stages {} and {} should not reuse the same map back-to-back",
                        CHAPTERS[chapter].title,
                        stage,
                        stage + 1
                    );
                }
                if !unique_maps.contains(&map) {
                    unique_maps.push(map);
                }
            }
            let plans = JOURNEY_MARKER_PLANS[chapter];
            assert_eq!(
                plans.len(),
                CHAPTERS[chapter].depth,
                "{} should have one marker plan per map stage",
                CHAPTERS[chapter].title
            );
            for (stage, plan) in plans.iter().enumerate() {
                if stage + 1 == CHAPTERS[chapter].depth {
                    assert_eq!(*plan, &[NodeKind::Boss]);
                } else {
                    assert!(
                        plan.len() >= 3,
                        "{} stage {} needs enough required content",
                        CHAPTERS[chapter].title,
                        stage + 1
                    );
                    assert!(!plan.contains(&NodeKind::Boss));
                    assert!(plan.iter().all(|kind| !kind.optional()));
                }
            }
            for (stage, beat) in beats.iter().enumerate() {
                let last = stage + 1 == beats.len();
                assert_eq!(beat.way.is_none(), last, "the way on from {}", beat.title);
            }
        }
        assert_eq!(unique_maps.len(), 15);
    }

    #[test]
    fn story_content_capacity_covers_required_story_nodes() {
        for chapter in 0..CHAPTER_COUNT {
            let required = JOURNEY_MARKER_PLANS[chapter]
                .iter()
                .flat_map(|plan| plan.iter().copied())
                .filter(|kind| *kind == NodeKind::Story)
                .count();
            let available = content::story_count(chapter);
            assert!(
                required > 0,
                "{} needs a planned story node instead of a random fallback",
                CHAPTERS[chapter].title
            );
            assert!(
                available >= required,
                "{} requires {required} story nodes but only has {available} authored scenes",
                CHAPTERS[chapter].title
            );
        }
    }

    #[test]
    fn story_content_draws_do_not_repeat_before_chapter_pool_exhausts() {
        for (chapter, def) in CHAPTERS.iter().enumerate() {
            let mut rng = Rng(0x5707_1E5E_ED00_0001 ^ chapter as u64);
            let mut run = RunState::new(&mut rng);
            run.chapter = chapter;
            let count = content::story_count(chapter);
            let mut drawn = Vec::new();
            for _ in 0..count {
                let index = run.draw_story();
                assert!(index < count);
                assert!(
                    !drawn.contains(&index),
                    "{} repeated story scene {index} before exhausting its pool",
                    def.title
                );
                drawn.push(index);
            }
            assert_eq!(run.seen_story_scenes.len(), count);

            let repeated = run.draw_story();
            assert!(repeated < count);
            assert_eq!(
                run.seen_story_scenes.len(),
                count,
                "{} must retain its story history after exhaustion",
                def.title
            );
        }
    }

    #[test]
    fn story_content_chronology_is_independent_of_seed_and_preserves_finale_setup() {
        for seed in 1..=64 {
            let mut rng = Rng(seed);
            let mut run = RunState::new(&mut rng);
            for chapter in 0..CHAPTER_COUNT {
                run.chapter = chapter;
                let count = content::story_count(chapter);
                for expected in 0..count {
                    assert_eq!(run.draw_story(), expected);
                }
                assert_eq!(run.draw_story(), count - 1);
                let seen = run.seen_story_scenes.iter();
                assert_eq!(seen.filter(|(at, _)| *at == chapter).count(), count);
            }
        }
        let final_scene = content::pick_story(6, content::story_count(6) - 1);
        // The third bell is the water shade's imitation, not a rule of fate.
        assert!(final_scene.lines[0].contains("学着寻路铃"));
        // Scenes sit in the order of the stages they take place at.
        assert!(content::pick_story(6, 2).lines[0].contains("灵台"));
        assert!(content::pick_story(6, 4).lines[0].contains("回梦客栈"));
        assert!(content::pick_story(6, 5).lines[0].contains("断镜"));
    }

    #[test]
    fn story_content_all_scenes_have_choices_and_resolved_outcomes() {
        for (chapter, def) in CHAPTERS.iter().enumerate() {
            for index in 0..content::story_count(chapter) {
                let scene = content::pick_story(chapter, index);
                assert!(
                    scene.lines.len() >= 3,
                    "{} story {index} needs a complete setup",
                    def.title
                );
                assert!(!scene.prompt.is_empty());
                assert!(scene.options.len() >= 2);
                for option in scene.options {
                    assert!(!option.label.is_empty());
                    assert!(
                        !option.outcome.lines.is_empty(),
                        "{} story {index} has an unresolved option",
                        def.title
                    );
                }
            }
        }
    }

    #[test]
    fn story_content_portraits_match_scene_speakers() {
        assert_eq!(content::story_partner(5, 2), "nanyao");
        assert_eq!(content::story_partner(6, 5), "yueheng");
        assert_eq!(content::story_partner(6, 6), "linger");
    }

    #[test]
    fn the_party_and_the_plan_follow_the_journey() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        assert_eq!(run.journey_beat().title, "客栈夜雨");
        assert_eq!(run.journey_map(), MapKind::Village);
        assert_eq!(run.party_companions(), &[]);
        assert_eq!(
            run.available_camp_tactics(),
            vec![RunCampTactic::Breath, RunCampTactic::SwordGuard]
        );
        assert_eq!(
            run.journey_marker_plan(),
            &[NodeKind::Story, NodeKind::Market, NodeKind::Fight]
        );

        event::settle_story(
            0,
            0,
            0,
            &mut crate::game::core::PlayerStats::default(),
            &mut run,
            &mut rng,
        );
        run.stage = 3;
        assert_eq!(run.journey_beat().title, "洞天灵誓");
        assert_eq!(run.journey_map(), MapKind::Cave);
        assert_eq!(run.party_companions(), &[Companion::Linger]);
        assert!(
            run.available_camp_tactics()
                .contains(&RunCampTactic::LingerWard)
        );
        assert_eq!(
            run.journey_marker_plan(),
            &[NodeKind::Story, NodeKind::Rest, NodeKind::Elite]
        );

        run.chapter = CHAPTER_COUNT - 1;
        run.stage = run.stage_count() - 1;
        assert_eq!(run.journey_beat().title, "心渊终门");
        assert_eq!(run.journey_map(), MapKind::FinalSanctum);
        assert_eq!(
            run.party_companions(),
            &[
                Companion::Linger,
                Companion::SwordSister,
                Companion::SpiritWitch
            ]
        );
        assert!(
            run.available_camp_tactics()
                .contains(&RunCampTactic::SpiritFocus)
        );
        assert_eq!(run.journey_marker_plan(), &[NodeKind::Boss]);
    }

    #[test]
    fn a_favour_is_taken_up_and_settled_once() {
        let mut run = RunState::new(&mut Rng::default());
        assert_eq!(run.errand_taken(), None);
        assert!(run.accept_route_commission(NodeKind::Story));
        assert!(!run.accept_route_commission(NodeKind::Story));
        assert!(run.errand_taken().is_some());
        assert!(!run.complete_route_commission(NodeKind::Rest));
        assert!(run.complete_route_commission(NodeKind::Story));
        assert!(!run.complete_route_commission(NodeKind::Story));
        assert!(run.is_route_commission_completed());
        assert_eq!(run.route_contacts_helped, 1);
    }

    #[test]
    fn a_camp_is_used_once_and_its_tactic_is_spent() {
        let mut run = RunState::new(&mut Rng::default());
        assert!(run.record_camp_scene());
        assert!(!run.record_camp_scene());
        run.set_camp_tactic(RunCampTactic::SwordGuard);
        assert_eq!(run.take_camp_tactic(), Some(RunCampTactic::SwordGuard));
        assert_eq!(run.active_camp_tactic, None);
    }

    #[test]
    fn a_stage_and_its_chapter_are_settled_once() {
        let mut run = RunState::new(&mut Rng::default());
        assert!(run.accept_journey_task());
        assert!(!run.accept_journey_task());
        assert!(run.complete_journey_task());
        assert!(!run.complete_journey_task());
        assert!(run.is_journey_task_completed());
        assert!(run.record_chapter_clear());
        assert!(!run.record_chapter_clear());
        assert_eq!(run.chapter_clear_reward().seal, "余杭赤火印");
        assert_eq!(run.chapter_seals, vec![0]);
    }

    #[test]
    fn chapter_clear_archives_unclaimed_boss_task_once() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        run.stage = run.stage_count() - 1;

        assert!(!run.is_journey_task_accepted());
        assert!(!run.is_journey_task_completed());
        assert!(run.record_chapter_clear());
        assert!(run.is_journey_task_accepted());
        assert!(run.is_journey_task_completed());
        assert_eq!(run.accepted_journey_tasks.len(), 1);
        assert_eq!(run.completed_journey_tasks.len(), 1);
        assert!(!run.record_chapter_clear());
        assert_eq!(run.accepted_journey_tasks.len(), 1);
        assert_eq!(run.completed_journey_tasks.len(), 1);
    }

    #[test]
    fn run_play_time_tracks_total_and_chapter_ledgers() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        run.record_play_time(65.0);
        run.record_play_time(f32::NAN);
        run.record_play_time(-10.0);
        run.chapter = 1;
        run.record_play_time(3600.0);

        assert_eq!(run.play_time_summary(), "01:01:05");
        let archive = run.chapter_play_time_archive_summary();
        assert!(archive.contains("卷1 00:01:05"));
        assert!(archive.contains("卷2 01:00:00"));
        assert!(archive.contains('\n'));
    }

    #[test]
    fn chapter_vows_record_story_choices_and_archive_counts() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);

        assert_eq!(run.current_chapter_vow(), None);
        assert!(run.record_chapter_vow(0, RunChapterVow::Heart));
        assert!(!run.record_chapter_vow(0, RunChapterVow::Resolve));
        assert_eq!(run.current_chapter_vow(), Some(RunChapterVow::Heart));
        assert_eq!(RunChapterVow::Heart.boss_atk_multiplier(), 0.90);
        assert_eq!(RunChapterVow::Resolve.boss_hp_multiplier(), 0.92);

        run.next_chapter(&mut rng);
        assert_eq!(run.current_chapter_vow(), None);
        assert!(run.record_chapter_vow(1, RunChapterVow::Resolve));
        assert_eq!(run.chapter_vow(0), Some(RunChapterVow::Heart));
        assert_eq!(run.chapter_vow(1), Some(RunChapterVow::Resolve));
        assert_eq!(RunChapterVow::from_scores(2, 2), RunChapterVow::Twin);
    }

    #[test]
    fn favours_make_the_party_harder_to_notice() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);

        assert_eq!(run.chapter_route_contacts(), 0);
        assert!((run.stealth() - 1.0).abs() < 0.0001);

        assert!(run.accept_route_commission(NodeKind::Story));
        assert!(run.complete_route_commission(NodeKind::Story));
        assert_eq!(run.chapter_route_contacts(), 1);
        assert!((run.stealth() - 0.92).abs() < 0.0001);

        run.stage = 1;
        assert!(run.accept_route_commission(NodeKind::Event));
        assert!(run.complete_route_commission(NodeKind::Event));
        assert_eq!(run.chapter_route_contacts(), 2);
        assert!((run.stealth() - 0.84).abs() < 0.0001);

        run.stage = 2;
        assert!(run.accept_route_commission(NodeKind::Rest));
        assert!(run.complete_route_commission(NodeKind::Rest));
        assert_eq!(run.chapter_route_contacts(), 3);
        assert!((run.stealth() - 0.76).abs() < 0.0001);

        run.next_chapter(&mut rng);
        assert_eq!(run.chapter_route_contacts(), 0);
        assert!((run.stealth() - 1.0).abs() < 0.0001);
    }

    #[test]
    fn favours_soften_the_fight_at_the_end_of_a_chapter() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);

        assert_eq!(run.route_boss_preparation_rank(), 0);
        assert_eq!(run.route_boss_hp_multiplier(), 1.0);
        assert_eq!(run.route_boss_atk_multiplier(), 1.0);
        assert_eq!(run.route_boss_restore(), (0, 0));

        assert!(run.accept_route_commission(NodeKind::Story));
        assert!(run.complete_route_commission(NodeKind::Story));
        assert_eq!(run.route_boss_preparation_rank(), 0);

        run.stage = 1;
        assert!(run.accept_route_commission(NodeKind::Event));
        assert!(run.complete_route_commission(NodeKind::Event));
        assert_eq!(run.route_boss_preparation_rank(), 1);
        assert_eq!(run.route_boss_hp_multiplier(), 1.0);
        assert_eq!(run.route_boss_atk_multiplier(), 0.96);
        assert_eq!(run.route_boss_restore(), (8, 4));

        run.stage = 2;
        assert!(run.accept_route_commission(NodeKind::Rest));
        assert!(run.complete_route_commission(NodeKind::Rest));
        assert_eq!(run.route_boss_preparation_rank(), 2);
        assert_eq!(run.route_boss_hp_multiplier(), 0.96);
        assert_eq!(run.route_boss_atk_multiplier(), 0.92);
        assert_eq!(run.route_boss_restore(), (12, 8));

        run.next_chapter(&mut rng);
        assert_eq!(run.route_boss_preparation_rank(), 0);
    }

    #[test]
    fn fox_chain_advances_only_after_resolved_choices() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        assert_eq!(run.side_story(), Some(content::EV_FOX1));
        assert_eq!(run.fox_stage, 0);
        run.resolve_chain(content::EV_FOX1, 0, true);
        run.chapter = 2;
        assert_eq!(run.side_story(), Some(content::EV_FOX2_WARM));
        assert_eq!(run.fox_stage, 1);
        run.resolve_chain(content::EV_FOX2_WARM, 0, true);
        run.chapter = 6;
        assert_eq!(run.side_story(), Some(content::EV_FOX3_WARM));
        run.resolve_chain(content::EV_FOX3_WARM, 0, true);
        assert_eq!(run.fox_stage, 3);
        assert_eq!(run.side_story(), None);
    }

    /// 妖纹抽取不重复，效果聚合正确叠加。
    #[test]
    fn hexes_roll_unique_and_aggregate() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        for _ in 0..hex::ALL_HEXES.len() {
            let h = hex::roll_hex(&run.hexes, &mut rng).expect("pool not empty");
            assert!(!run.hexes.contains(&h), "no duplicates");
            run.hexes.push(h);
        }
        assert!(hex::roll_hex(&run.hexes, &mut rng).is_none());
        // 全部持有时的聚合：磐心-2 + 燃魂+3 + 星孤(法宝<3)+6 + 血怒(半血)+5。
        assert_eq!(run.hex_atk_delta(10, 100), 12);
        assert_eq!(run.hex_burst_cost(), 2);
        assert_eq!(run.stealth(), 0.5);
        assert!(run.hex_never_caught());
    }

    #[test]
    fn fox_chain_cold_branch() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        run.resolve_chain(content::EV_FOX1, 1, true);
        run.chapter = 2;
        assert_eq!(run.side_story(), Some(content::EV_FOX2_COLD));
        run.resolve_chain(content::EV_FOX2_COLD, 1, true);
        run.chapter = 6;
        assert_eq!(run.side_story(), Some(content::EV_FOX3_COLD));
    }
}
