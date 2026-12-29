//! The three-part mechanism of a location: touch its parts in the right order.
//!
//! Part n stands at the location's anchor `puzzle<n+1>`.

use crate::game::{PlayerStats, journey::MapKind};

use super::RunState;

pub const PARTS: [&str; 3] = ["puzzle1", "puzzle2", "puzzle3"];

pub struct Riddle {
    pub title: &'static str,
    /// Read when the first part is reached.
    pub clues: &'static [&'static str],
    pub parts: [&'static str; 3],
    /// What touching a part is called.
    pub verb: &'static str,
    /// Parts to touch, in order.
    pub answer: &'static [usize],
    /// Shown after a mistake.
    pub hint: &'static str,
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
        MapKind::MoonEchoCorridor => Riddle {
            title: "月洞晶石",
            clues: &[
                "三枚晶石立在浅水边，分别映着朔月、半月与满月。",
                "石座上刻着一行小字：「月从无到有，水从静到明。」",
            ],
            parts: ["朔月晶石", "半月晶石", "满月晶石"],
            verb: "触碰",
            answer: &[0, 1, 2],
            hint: "月光应当渐渐变亮，先从最暗的晶石开始。",
            solved: "月光由暗转明，晶石之间接成一条完整的水线。",
        },
        MapKind::RiverReedBed => Riddle {
            title: "逆水河灯",
            clues: &[
                "三盏河灯里，只有一盏把影子投向上游。",
                "船夫说过：「别把所有灯都转过来，只替走反的那一盏认路。」",
            ],
            parts: ["上游的河灯", "中间的河灯", "下游的河灯"],
            verb: "扶正",
            answer: &[1],
            hint: "看灯影。中间那盏逆着水流。",
            solved: "中间的灯影转回下游，三点微光连出安全的渡路。",
        },
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => Riddle {
            title: "清瘴三铃",
            clues: &[
                "井边、村门、祠堂各悬着一口铜铃，铃绳上系着老医留下的布条。",
                "布条上写着：「先断来处，再闭门户，末护人息。」",
            ],
            parts: ["井铃", "门铃", "堂铃"],
            verb: "敲响",
            answer: &[0, 1, 2],
            hint: "瘴气从井里来，病人睡在祠堂里。",
            solved: "井底的瘴气收回根须，门外的雾也退了，祠堂里的咳声渐渐平下来。",
        },
        MapKind::MansionMirrorGallery => Riddle {
            title: "照影镜轴",
            clues: &[
                "三面镜子前各点着一支蜡烛，左右两面的火焰随你呼吸摇动。",
                "正中的火焰一动不动。林月衡说：「镜子照的该是眼前之物，不是藏起来的画。」",
            ],
            parts: ["左镜", "正中的镜子", "右镜"],
            verb: "转动",
            answer: &[1],
            hint: "真实的烛火会随气流摆动。",
            solved: "正中的假影碎开，镜轴后露出通向内院的石阶。",
        },
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => Riddle {
            title: "风云誓鼓",
            clues: &[
                "三面石鼓分别刻着风纹、云纹与掌印。",
                "南瑶按住鼓槌：「风起云聚，云聚雷生，雷过誓成。誓言不能抢在雷声前面。」",
            ],
            parts: ["风鼓", "云鼓", "誓鼓"],
            verb: "击响",
            answer: &[0, 1, 2],
            hint: "从风起开始，云聚之后再敲誓鼓。",
            solved: "三声鼓响顺着雷路传开，守鼓人的旧名重新亮起。",
        },
        _ => Riddle {
            title: "旧梦魂灯",
            clues: &[
                "一盏灯映着流水的渡口，一盏映着翻动的书页，还有一盏映着没有呼吸的你。",
                "灵儿说：「回忆会变，只有水影想把人永远留在原处。」",
            ],
            parts: ["渡口的灯", "书页的灯", "倒影的灯"],
            verb: "熄灭",
            answer: &[2],
            hint: "留意哪个影子没有生命的动静。",
            solved: "没有呼吸的倒影沉入水中，其余两盏灯为活着的人照出前路。",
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

pub fn grant_reward(stats: &mut PlayerStats, run: &mut RunState, map: MapKind) -> String {
    run.record_route_puzzle();
    match map {
        MapKind::MoonEchoCorridor => {
            stats.max_mp += 3;
            stats.mp += 3;
            "【机关回响】月华入脉，灵力上限 +3。".to_string()
        }
        MapKind::RiverReedBed => {
            stats.gold += 18;
            "【机关回响】河灯带来渡钱，钱财 +18。".to_string()
        }
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => {
            stats.potions += 1;
            format!("【机关回响】铃心落下一瓶清瘴药。药水 x{}", stats.potions)
        }
        MapKind::MansionMirrorGallery => {
            run.daoxin += 1;
            "【机关回响】镜影退散，道心 +1。".to_string()
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => {
            stats.atk += 1;
            "【机关回响】雷鼓淬剑，攻击 +1。".to_string()
        }
        _ => {
            run.qingyuan += 1;
            let before = stats.hp;
            stats.hp = (stats.hp + (stats.max_hp / 10).max(1)).min(stats.max_hp);
            format!(
                "【机关回响】旧梦灯暖了一瞬，情缘 +1，气血 +{}。",
                stats.hp - before
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAPS: [MapKind; 6] = [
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
