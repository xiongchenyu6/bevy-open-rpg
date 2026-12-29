//! Errands for the locals a stage's guide speaks for: offer, target, thanks.

use super::{RunState, event::RunDialogue, graph::NodeKind, scene::RunSceneState};
use crate::game::{core::PlayerStats, journey::MapKind};

pub fn route_contact_name(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => "采药婶",
        MapKind::Bamboo => "竹林斥候",
        MapKind::Cave | MapKind::MoonEchoCorridor => "洞天守阵人",
        MapKind::RiverTown | MapKind::RiverReedBed => "夜渡货郎",
        MapKind::PlagueVillage => "疫村长者",
        MapKind::PlagueShrinePath => "荒寺守铃人",
        MapKind::Capital | MapKind::CapitalMansion => "京城暗使",
        MapKind::MansionMirrorGallery => "府中线人",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => "南疆鼓使",
        MapKind::FinalSanctum | MapKind::DreamWaterway => "旧梦引路人",
    }
}

fn route_contact_clue(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => "村里夜路不是没人走，只是人人都绕着湿脚印走。",
        MapKind::Bamboo => "十里坡风向变了，竹叶倒伏的地方多半藏着妖踪。",
        MapKind::Cave | MapKind::MoonEchoCorridor => "洞天灵阵听脚步声认人，别让妖气先替你报到。",
        MapKind::RiverTown | MapKind::RiverReedBed => {
            "江灯若逆水走，说明水底有人牵线，先看灯影再看路。"
        }
        MapKind::PlagueVillage => "病屋灯火忽明忽暗，药路和水脉要一起查。",
        MapKind::PlagueShrinePath => "荒寺铃声若停，瘴火便会贴着石阶往上爬。",
        MapKind::Capital | MapKind::CapitalMansion => {
            "京城明处问不到实话，府门影子比正门更会说话。"
        }
        MapKind::MansionMirrorGallery => "镜廊里别只信眼睛，脚下没有回声的倒影才是假路。",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => {
            "南疆雷鼓分风、云、誓三声，抢在鼓前走的人都会迷路。"
        }
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            "旧梦不会拦人，只会把最舍不得的那一刻放在路中间。"
        }
    }
}

pub fn route_commission_target(scene: &RunSceneState) -> Option<NodeKind> {
    const PRIORITY: [NodeKind; 5] = [
        NodeKind::Puzzle,
        NodeKind::Story,
        NodeKind::Event,
        NodeKind::Rest,
        NodeKind::Market,
    ];
    PRIORITY.into_iter().find(|kind| {
        scene
            .markers
            .iter()
            .any(|marker| !marker.cleared && marker.kind == *kind)
    })
}

fn route_commission_reward_preview(map: MapKind) -> &'static str {
    match map {
        MapKind::Village | MapKind::Bamboo | MapKind::Cave | MapKind::MoonEchoCorridor => {
            "包扎伤处，回复气血上限的12%（不超过缺损气血）"
        }
        MapKind::RiverTown | MapKind::RiverReedBed => "渡船盘缠25文",
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => "应急药水1瓶",
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            "线索酬银35文"
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => "调息回复8点灵力（不超过缺损灵力）",
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            "回复气血上限的8%及6点灵力（不超过各自缺损）"
        }
    }
}

fn route_commission_reason(target: NodeKind) -> &'static str {
    match target {
        NodeKind::Puzzle => "解开路上的机关，让后来的人也能安全通过",
        NodeKind::Story => "听完当地人的心事，并作出你的回应",
        NodeKind::Event => "查明路上的异事，并作出你的选择",
        NodeKind::Rest => "在营地安顿队伍，选好下一战的营策",
        NodeKind::Market => "拜访集市了解补给，再向摊主告辞；不强求购买",
        _ => "查明前路情况",
    }
}

pub fn route_contact_dialogue(
    run: &RunState,
    map: MapKind,
    target: Option<NodeKind>,
) -> (String, Vec<String>, &'static str) {
    let beat = run.journey_beat();
    let name = route_contact_name(map);
    let title = format!("路人委托 · {name}");
    let mut lines = vec![
        format!("{name}在「{}」附近拦住你，递来一条地方线索。", beat.place),
        format!("「{}」", route_contact_clue(map)),
        format!(
            "【乡人托付】{}（{}）",
            beat.title,
            run.route_commission_receipt(),
        ),
    ];
    if let Some(target) = target {
        lines.push(format!(
            "【委托目标】{}：{}。",
            target.label(),
            route_commission_reason(target)
        ));
    } else {
        lines.push("【委托目标】这一路能托付的事已经差不多了，只剩一句地方提醒。".to_string());
    }
    lines.push(format!(
        "【约定酬谢】{}。办妥后发放；委托不挡主线界门。",
        route_commission_reward_preview(map)
    ));
    lines.push("【路况照应】每份回执还会改善本卷路况，并助你准备章末首领战。".into());
    if run.is_route_commission_completed() {
        lines.push("【已回执】这份委托已经办妥，酬谢已交付，不会再次发放。".into());
    } else if run.is_route_commission_active() {
        lines.push(format!(
            "【已接取】{}；办妥后自动回执。",
            run.route_commission_state_label()
        ));
    } else {
        lines.push("暂不接取也无妨；之后回到此处仍可领取。".into());
    }
    (title, lines, route_contact_asset(map))
}

fn grant_route_commission_reward(
    stats: &mut PlayerStats,
    map: MapKind,
    target: NodeKind,
) -> String {
    let target = target.label();
    match map {
        MapKind::Village | MapKind::Bamboo | MapKind::Cave | MapKind::MoonEchoCorridor => {
            let heal = (stats.max_hp * 12 / 100).max(1);
            let before = stats.hp;
            stats.hp = (stats.hp + heal).min(stats.max_hp);
            let healed = stats.hp - before;
            format!("【路人委托回执】{target} 已处理，对方替你包扎伤处，实际恢复 {healed} 点气血。")
        }
        MapKind::RiverTown | MapKind::RiverReedBed => {
            stats.gold += 25;
            format!("【路人委托回执】{target} 已处理，对方塞来一把船钱，钱财 +25。")
        }
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => {
            stats.potions += 1;
            format!(
                "【路人委托回执】{target} 已处理，对方分出一瓶应急药水。药水 x{}",
                stats.potions
            )
        }
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            stats.gold += 35;
            format!("【路人委托回执】{target} 已处理，线人留下封口银，钱财 +35。")
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => {
            let gain = 8;
            let before = stats.mp;
            stats.mp = (stats.mp + gain).min(stats.max_mp);
            let restored = stats.mp - before;
            format!("【路人委托回执】{target} 已处理，鼓使替你稳住灵息，实际回复灵力 {restored}。")
        }
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            let heal = (stats.max_hp * 8 / 100).max(1);
            let mp = 6;
            let before_hp = stats.hp;
            let before_mp = stats.mp;
            stats.hp = (stats.hp + heal).min(stats.max_hp);
            stats.mp = (stats.mp + mp).min(stats.max_mp);
            let healed = stats.hp - before_hp;
            let restored = stats.mp - before_mp;
            format!(
                "【路人委托回执】{target} 已处理，旧梦微光护住心神，实际回复气血 {healed},灵力 {restored}。"
            )
        }
    }
}

fn route_commission_completion_line(
    stats: &mut PlayerStats,
    run: &mut RunState,
    map: MapKind,
    kind: NodeKind,
) -> Option<String> {
    if run.complete_route_commission(kind) {
        Some(grant_route_commission_reward(stats, map, kind))
    } else {
        None
    }
}

fn push_route_commission_completion_feedback(
    lines: &mut Vec<String>,
    stats: &mut PlayerStats,
    run: &mut RunState,
    map: MapKind,
    kind: NodeKind,
) {
    if let Some(line) = route_commission_completion_line(stats, run, map, kind) {
        lines.push(line);
        lines.push(format!("【路况照应】{}", run.route_guidance_summary()));
        lines.push(format!(
            "【乡路回音】已助乡人 {} 处（路人回声 {}）",
            run.route_contacts_helped, run.route_contacts_helped
        ));
    }
}

/// Taking the pending receipt makes repeated settlement harmless.
pub fn settle_route_commission(
    dialogue: &mut RunDialogue,
    stats: &mut PlayerStats,
    run: &mut RunState,
) {
    if let Some((map, kind)) = dialogue.pending_commission.take() {
        push_route_commission_completion_feedback(&mut dialogue.lines, stats, run, map, kind);
    }
}

fn route_contact_asset(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => "npcs/ai_herb_healer.png",
        MapKind::Bamboo => "npcs/ai_bamboo_scout.png",
        MapKind::Cave | MapKind::MoonEchoCorridor => "npcs/ai_cave_priestess.png",
        MapKind::RiverTown | MapKind::RiverReedBed => "npcs/ai_wandering_merchant.png",
        MapKind::PlagueVillage => "npcs/ai_plague_elder.png",
        MapKind::PlagueShrinePath => "npcs/ai_shrine_keeper.png",
        MapKind::Capital | MapKind::CapitalMansion => "npcs/ai_capital_envoy.png",
        MapKind::MansionMirrorGallery => "npcs/ai_mansion_spy.png",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => "npcs/ai_tribal_chief.png",
        MapKind::FinalSanctum | MapKind::DreamWaterway => "npcs/ai_final_oracle.png",
    }
}
