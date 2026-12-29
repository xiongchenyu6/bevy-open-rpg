//! Errands for the locals who stand by the road: what they know, what they ask, how they thank.

use super::{
    RunState,
    content::Effect,
    graph::NodeKind,
    narrative::{self, Gain},
    page::Page,
    scene::RunSceneState,
    stages::guide_actor,
};
use crate::game::{
    core::{PlayerStats, Rng},
    journey::MapKind,
};

/// What this local knows about the way ahead.
fn clue(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => {
            "「村里夜路不是没人走，只是人人都绕着湿脚印走。你们跟着干的地方下脚。」"
        }
        MapKind::Bamboo => "「风向变了。竹叶倒伏的地方多半藏着东西，你们看叶子，别看路。」",
        MapKind::Cave | MapKind::MoonEchoCorridor => {
            "「这里的灵阵听脚步认人。走稳些，别让妖气先替你们报了名。」"
        }
        MapKind::RiverTown | MapKind::RiverReedBed => {
            "「江灯要是逆水走，就是水底有人牵着线。先看灯影，再看路。」"
        }
        MapKind::PlagueVillage => "「哪家的灯忽明忽暗，哪家的水就碰不得。药路跟水脉，要一起查。」",
        MapKind::PlagueShrinePath => "「听着铃。铃声一停，瘴火就会贴着石阶往上爬。」",
        MapKind::Capital | MapKind::CapitalMansion => {
            "「京城的明处问不到实话。府门的影子，比正门更会说话。」"
        }
        MapKind::MansionMirrorGallery => "「镜廊里别只信眼睛。脚下没有回声的那一条，才是假路。」",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => {
            "「风、云、誓，雷鼓有三声。抢在鼓前头走的人，没有一个不迷路。」"
        }
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            "「旧梦不会拦人。它只把你最舍不得的那一刻，放在路中间。」"
        }
    }
}

/// The most pressing thing left to do here.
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

fn says(map: MapKind, text: &str) -> Page {
    Page::new(format!("@{} {text}", guide_actor(map)))
}

/// The local knows something and asks for something.
pub fn request(map: MapKind, target: NodeKind) -> Vec<Page> {
    let ask = match target {
        NodeKind::Puzzle => {
            "「前头那处老机关，没有人敢动。你若能解开，后来的人就能平平安安地过去。」"
        }
        NodeKind::Story => "「前面有个人心里压着事，没人肯听他说完。你去陪他坐一坐，可好？」",
        NodeKind::Event => "「路上出了件怪事，我走不开。劳你去看一眼，是真是假，总要有个人知道。」",
        NodeKind::Rest => "「看你们也累了。前头有处避风的火堆，替我添把柴，也歇一歇脚。」",
        _ => "「前头摆摊的是我老相识，好些天没他的信了。替我去看看，买不买东西都随你。」",
    };
    vec![says(map, clue(map)), says(map, ask)]
}

/// What the local says when there is nothing to ask for, or no need to ask again.
pub fn small_talk(run: &RunState, map: MapKind) -> Vec<Page> {
    let then = if run.is_route_commission_completed() {
        "「多亏了你们。往后这一路，乡亲们都会替你们留心。」"
    } else if run.is_route_commission_active() {
        "「那件事，还要劳你费心。」"
    } else {
        "「能托的事都托过了。路上当心。」"
    };
    vec![says(map, clue(map)), says(map, then)]
}

pub fn parting(map: MapKind, accepted: bool) -> Page {
    says(
        map,
        if accepted {
            "「那就拜托了。办妥了不必回来找我，消息传得比脚快，谢礼也不会短了你的。」"
        } else {
            "「不碍事，路就在那头。哪天改了主意，再来找我。」"
        },
    )
}

pub fn reward(map: MapKind) -> Effect {
    match map {
        MapKind::Village | MapKind::Bamboo | MapKind::Cave | MapKind::MoonEchoCorridor => {
            Effect::HealPct(12)
        }
        MapKind::RiverTown | MapKind::RiverReedBed => Effect::GainGold(25),
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => Effect::GainPotions(1),
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            Effect::GainGold(35)
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => Effect::RestoreMpPct(25),
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            Effect::Bundle(&[Effect::HealPct(8), Effect::RestoreMpPct(20)])
        }
    }
}

fn thanks_line(map: MapKind) -> &'static str {
    match map {
        MapKind::Village | MapKind::Bamboo | MapKind::Cave | MapKind::MoonEchoCorridor => {
            "「事情我都听说了。别动，我替你把伤口重新包一包。」"
        }
        MapKind::RiverTown | MapKind::RiverReedBed => {
            "「办得漂亮！这几个船钱你拿着，过江的时候别走空路。」"
        }
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => {
            "「村里能拿得出手的，只剩这瓶药了。你收着，别推。」"
        }
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            "「我没见过你，你也没见过我。这点银子，算是你捡的。」"
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => {
            "「山听见了。站定，我替你把乱掉的灵息敲回鼓点上。」"
        }
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            "「梦里也有人记着你的好。带上这一点光，前面更暗。」"
        }
    }
}

/// Settles the errand if this was what it asked for. An errand is rewarded once.
pub fn thanks(
    stats: &mut PlayerStats,
    run: &mut RunState,
    map: MapKind,
    kind: NodeKind,
) -> Option<Page> {
    if !run.complete_route_commission(kind) {
        return None;
    }
    // nothing an errand gives is left to chance
    let mut gains = narrative::apply_effect(reward(map), stats, run, &mut Rng::default());
    gains.push(Gain::Favour(1));
    Some(says(map, thanks_line(map)).with(gains))
}
