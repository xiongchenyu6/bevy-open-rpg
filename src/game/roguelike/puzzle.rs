//! The mechanism of a location: touch its parts in the right order.

use crate::game::{
    core::{PlayerStats, Rng},
    journey::MapKind,
};

use super::{
    RunState,
    content::{Effect, Outcome},
    narrative::{self, Gain},
};

/// The location's spots at which the parts stand, as many of them as the riddle has parts.
pub const PARTS: [&str; 4] = ["puzzle1", "puzzle2", "puzzle3", "puzzle4"];

/// What the light of a part does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Light {
    /// Comes on at a right touch, and goes out with the others at a wrong one.
    Kindled,
    /// Is painted shining and shines brighter after a right touch. A wrong one goes dark for a moment, and where there
    /// is an order all of them do.
    Answering,
    /// Is painted burning; the right one goes out.
    PutOut,
    /// The same, and a wrong one goes out for a moment and is back by itself.
    Relit,
}

pub struct Riddle {
    pub title: &'static str,
    /// Read when the first part is reached.
    pub clues: &'static [&'static str],
    /// Its card, beside the clues.
    pub picture: &'static str,
    pub parts: &'static [&'static str],
    /// What touching a part is called.
    pub verb: &'static str,
    /// Parts to touch, in order.
    pub answer: &'static [usize],
    pub light: Light,
    /// Said at the first mistake, and what helps at every further one.
    pub hints: [&'static str; 2],
    pub solved: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Right so far.
    Held,
    /// Wrong: every part has gone out again.
    Broken,
    Solved,
}

pub fn riddle(map: MapKind) -> Riddle {
    match map {
        MapKind::Cave => Riddle {
            title: "月满潮生",
            clues: &[
                "地上嵌着四块月盘，弯的、半圆的、将圆的、正圆的，踩上去都微微一沉。",
                "@linger 「潮水是跟着月亮走的。」灵儿看着最弯的那一块，「月亮不圆，潮怎么会满呢？」",
            ],
            picture: "mechanism",
            parts: &["弯弯的月盘", "半圆的月盘", "将圆的月盘", "正圆的月盘"],
            verb: "踏上",
            answer: &[3],
            light: Light::Kindled,
            hints: [
                "月盘往下一沉，又弹了回来。",
                "月盘往下一沉，又弹了回来。缺了一块的月亮，潮水不认。",
            ],
            solved: "月盘沉下去半寸，四面的泉眼一齐涌了上来。",
        },
        MapKind::MoonEchoCorridor => Riddle {
            title: "月洞晶石",
            clues: &[
                "三枚晶石立在浅水边，分别映着朔月、半月与满月。",
                "@linger 蹲下来看水里的影子：「月亮是一点一点圆起来的。它们认的，大概也是这个次序。」",
            ],
            picture: "mechanism",
            parts: &["朔月晶石", "半月晶石", "满月晶石"],
            verb: "触碰",
            answer: &[0, 1, 2],
            light: Light::Answering,
            hints: [
                "三枚晶石一齐暗了一下。次序不对。",
                "三枚晶石一齐暗了一下。月光该是一点一点亮起来的，先碰最暗的那枚。",
            ],
            solved: "月光由暗转明，三枚晶石接成一条水线，直通洞门。门里的石轮低低地转了半圈。",
        },
        MapKind::RiverReedBed => Riddle {
            title: "逆水河灯",
            clues: &[
                "三盏大河灯立在石座上，火苗都歪着。两盏歪向下游，一盏歪向上游，跟在它后头的白灯全倒着漂。",
                "@linger 伸手挡了挡，火苗还是歪着：「不是风。领头的灯错了一盏，后头的魂就都跟着错。只扶那一盏，别碰好的。」",
            ],
            picture: "riddle_12",
            parts: &["上游的河灯", "中间的河灯", "下游的河灯"],
            verb: "扶正",
            answer: &[1],
            light: Light::Answering,
            hints: [
                "火苗矮下去一截，又歪着冒了上来。这一盏本来就没有错。",
                "火苗矮下去一截，又歪着冒了上来。逆着水的，是中间那盏。",
            ],
            solved: "中间那盏灯的火苗转回下游，水上的白灯都跟着掉了头。有几盏停在岸边，灯里的脸睁开了眼。灯座底下压着一小把铜钱，是船家留给扶灯人的。",
        },
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => Riddle {
            title: "清瘴三铃",
            clues: &[
                "井边、村门、祠堂各悬着一口铜铃，铃绳上系着老医留下的布条。",
                "布条上写着：「先断来处，再闭门户，末护人息。」",
            ],
            picture: "riddle_19",
            parts: &["井边的铃", "村门的铃", "祠堂的铃"],
            verb: "敲响",
            answer: &[0, 1, 2],
            light: Light::Kindled,
            hints: [
                "铃声闷在铃里，没有传出去。次序不对。",
                "铃声闷在铃里，没有传出去。瘴气从井里来，病人睡在祠堂里。",
            ],
            solved: "三声铃响过，井里翻起一串红泡，几条根须贴着井壁缩了回去，往水脉深处逃了。祠堂里的咳声渐渐平下来。",
        },
        MapKind::MansionMirrorGallery => Riddle {
            title: "照影镜轴",
            clues: &[
                "三面铜镜立在池边，镜前各点着一支蜡烛。两支照得石板发黄，一支照得石板发青。",
                "@yueheng 「发青的那支，我伸手试过了，不烫。」",
            ],
            picture: "riddle_23",
            parts: &["左镜", "正中的镜子", "右镜"],
            verb: "转动",
            answer: &[1],
            light: Light::PutOut,
            hints: [
                "镜子纹丝不动，镜前的烛火烤得手背发烫。",
                "镜子纹丝不动。看石板上的光，找发青的那一支。",
            ],
            solved: "镜子转过去，发青的火灭了。镜背刻着一行小字：「进来的是人，出去的是影。」",
        },
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => Riddle {
            title: "风云誓鼓",
            clues: &[
                "三面石鼓分别刻着风纹、云纹与掌印。",
                "@nanyao 按住鼓槌：「风起云聚，云聚雷生，雷过誓成。誓言不能抢在雷声前面。」",
            ],
            picture: "riddle_29",
            parts: &["风鼓", "云鼓", "誓鼓"],
            verb: "击响",
            answer: &[0, 1, 2],
            light: Light::Kindled,
            hints: [
                "鼓面闷响一声，散了。次序不对。",
                "鼓面闷响一声，散了。先是风，再是云，最后才轮到誓。",
            ],
            solved: "三声鼓响一路滚上坡顶。鼓声散尽，山上才传回一声长鸣，像是在应。",
        },
        _ => Riddle {
            title: "旧梦魂灯",
            clues: &[
                "石台边立着三盏魂灯。一盏是条带篷的小船，船影在晃；一盏是本翻开的书，书页自己在动；还有一盏是盆静水，上头悬着颗冷珠，水里的你没有呼吸。",
                "@linger 「人记得的事，都是活的。只有水影想把人留在原处。」",
            ],
            picture: "riddle_34",
            parts: &["小船灯", "书页灯", "冷珠灯"],
            verb: "熄灭",
            answer: &[2],
            light: Light::Relit,
            hints: [
                "灯灭了一下，又自己亮起来，灯影照旧在动。",
                "灯灭了一下，又自己亮起来。三盏灯里，有两盏的影子在动。",
            ],
            solved: "冷珠暗了下去，水里的人也沉了。剩下的两盏照着台阶，稳稳的。",
        },
    }
}

/// Touches `part`. `touched` holds the parts that are lit.
pub fn touch(riddle: &Riddle, touched: &mut Vec<usize>, part: usize) -> Step {
    if riddle.answer.get(touched.len()) != Some(&part) {
        touched.clear();
        return Step::Broken;
    }
    touched.push(part);
    if touched.len() == riddle.answer.len() {
        Step::Solved
    } else {
        Step::Held
    }
}

/// What a solved mechanism gives.
fn reward(map: MapKind) -> Outcome {
    let (effect, daoxin, qingyuan) = match map {
        MapKind::Cave => (Effect::HealPct(20), 0, 0),
        MapKind::MoonEchoCorridor => (Effect::GainMaxMp(3), 0, 0),
        MapKind::RiverReedBed => (Effect::GainGold(18), 0, 0),
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => (Effect::GainPotions(1), 0, 0),
        MapKind::MansionMirrorGallery => (Effect::None, 1, 0),
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => (Effect::GainAtk(1), 0, 0),
        _ => (Effect::HealPct(10), 0, 1),
    };
    Outcome {
        lines: &[],
        effect,
        daoxin,
        qingyuan,
    }
}

pub fn grant_reward(
    stats: &mut PlayerStats,
    run: &mut RunState,
    rng: &mut Rng,
    map: MapKind,
) -> Vec<Gain> {
    run.record_route_puzzle();
    narrative::apply_outcome(&reward(map), stats, run, rng)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAPS: [MapKind; 7] = [
        MapKind::Cave,
        MapKind::MoonEchoCorridor,
        MapKind::RiverReedBed,
        MapKind::PlagueShrinePath,
        MapKind::MansionMirrorGallery,
        MapKind::ThunderDrumPath,
        MapKind::DreamWaterway,
    ];

    #[test]
    fn the_right_order_solves_every_riddle() {
        for map in MAPS {
            let (riddle, mut touched) = (riddle(map), Vec::new());
            assert!(riddle.parts.len() <= PARTS.len());
            for (n, part) in riddle.answer.iter().enumerate() {
                let last = n + 1 == riddle.answer.len();
                let step = touch(&riddle, &mut touched, *part);
                assert_eq!(
                    step,
                    if last { Step::Solved } else { Step::Held },
                    "{}",
                    riddle.title
                );
            }
        }
    }

    #[test]
    fn a_wrong_part_puts_the_others_out() {
        let riddle = riddle(MapKind::MoonEchoCorridor);
        let mut touched = Vec::new();
        assert_eq!(touch(&riddle, &mut touched, 0), Step::Held);
        assert_eq!(touch(&riddle, &mut touched, 2), Step::Broken);
        assert!(touched.is_empty());
    }
}
