//! The 41 stages: where each one happens, in what light, and who is there.

use crate::game::{battle::EncounterZone, core::Rng, journey::MapKind, world::painting::Mood};
use bevy::prelude::{LinearRgba, Vec2};

use super::{CHAPTER_COUNT, RunState, content, graph::NodeKind, scene::SceneMarker};

/// Someone who belongs to a stage without being an objective: spot, model, what they do, and what they say to
/// somebody who stops by. They stand beside whoever the spot belongs to; one who sleeps lies right on it, and
/// speaks when the story has woken them.
pub type Folk = (&'static str, &'static str, &'static str, &'static str);

/// Somebody who comes to light when the story has been answered, and stays: metres from where it is told, model, what
/// they do, and what they say to somebody who stops by.
pub type Found = (Vec2, &'static str, &'static str, &'static str);

/// What the camera shows of a painting: a point of it in hundredths from the upper left corner, and how close.
#[derive(Clone, Copy)]
pub struct Sight {
    pub at: (u8, u8),
    pub zoom: f32,
}

pub struct Stage {
    /// Directory in `assets/places`.
    pub place: &'static str,
    /// What the words that open the stage tell about.
    pub sight: Sight,
    pub mood: Mood,
    /// Who tells the story, when it is not one of the party, and what they do before.
    pub teller: Option<(&'static str, &'static str)>,
    /// What the teller says to somebody who comes back.
    pub adds: Option<&'static str>,
    /// Where the story is told and where the event waits.
    pub story_spot: &'static str,
    pub event_spot: &'static str,
    /// Events that fit the location; one the player has not seen yet comes first. A stage where a side story is
    /// always due has none.
    pub events: &'static [usize],
    /// The enemies of the stage's fights, in their order, where not just any of the region will do.
    pub foes: &'static [usize],
    /// The spot where a light rises when the story has been told.
    pub kindled: Option<&'static str>,
    /// The location's mechanism has to be solved here.
    pub puzzle: bool,
    pub folk: &'static [Folk],
    pub found: &'static [Found],
}

// Enemies that belong to a certain place, by their number in the bestiary.
const SERPENT: usize = 0;
const STONE_GUARD: usize = 1;
const NIGHTMARE: usize = 2;
const THUNDER_ROC: usize = 4;
const MANTIS: usize = 5;
const SWORD_SHADE: usize = 6;
const MAIDEN: usize = 8;

const fn rgb(r: f32, g: f32, b: f32) -> LinearRgba {
    LinearRgba::rgb(r, g, b)
}

const RAIN: Mood = Mood {
    rain: 0.6,
    wind: 1.0,
    key_strength: 0.3,
    ..Mood::NIGHT
};
const DRIZZLE: Mood = Mood {
    rain: 0.35,
    ..Mood::NIGHT
};
const FOG: Mood = Mood {
    key: rgb(0.75, 0.85, 0.95),
    key_strength: 0.3,
    mist: rgb(0.24, 0.32, 0.36),
    mist_density: 0.16,
    mist_top: 1.1,
    wind: 0.4,
    ..Mood::NIGHT
};
const DAWN: Mood = Mood {
    key: rgb(1.0, 0.82, 0.56),
    key_strength: 0.6,
    shade: rgb(0.42, 0.36, 0.50),
    lamp_strength: 0.9,
    mist: rgb(0.42, 0.46, 0.44),
    mist_density: 0.08,
    wind: 0.6,
    ..Mood::NIGHT
};
/// Noon on bleached walls.
const GLARE: Mood = Mood {
    key: rgb(1.0, 0.92, 0.76),
    key_strength: 0.8,
    shade: rgb(0.48, 0.42, 0.54),
    lamp_strength: 0.6,
    mist: rgb(0.52, 0.52, 0.46),
    mist_density: 0.03,
    wind: 0.4,
    ..Mood::NIGHT
};
const CAVE: Mood = Mood {
    wind: 0.0,
    key_strength: 0.35,
    flicker: 0.35,
    ..Mood::NIGHT
};
const FIRE: Mood = Mood {
    key: rgb(1.0, 0.62, 0.34),
    key_strength: 0.35,
    flicker: 0.8,
    lamp_strength: 1.8,
    ..Mood::NIGHT
};
const STORM: Mood = Mood {
    rain: 0.8,
    wind: 1.7,
    key: rgb(0.66, 0.74, 1.0),
    key_strength: 0.5,
    ..Mood::NIGHT
};

const fn lit(picture: &'static str, base: Mood) -> Mood {
    Mood { picture, ..base }
}

const fn at(x: u8, y: u8) -> Sight {
    Sight {
        at: (x, y),
        zoom: 0.45,
    }
}

/// Where the words name things that lie far apart.
const fn afar(x: u8, y: u8) -> Sight {
    Sight {
        at: (x, y),
        zoom: 0.33,
    }
}

const fn stage(place: &'static str, sight: Sight, mood: Mood) -> Stage {
    Stage {
        place,
        sight,
        mood,
        teller: None,
        adds: None,
        story_spot: "story",
        event_spot: "event",
        events: &[],
        foes: &[],
        kindled: None,
        puzzle: false,
        folk: &[],
        found: &[],
    }
}

impl Stage {
    const fn told_by(self, who: &'static str, doing: &'static str) -> Self {
        Self {
            teller: Some((who, doing)),
            ..self
        }
    }
    const fn who_adds(self, line: &'static str) -> Self {
        Self {
            adds: Some(line),
            ..self
        }
    }
    const fn told_at(self, story_spot: &'static str) -> Self {
        Self { story_spot, ..self }
    }
    const fn events(self, events: &'static [usize]) -> Self {
        Self { events, ..self }
    }
    const fn event_at(self, event_spot: &'static str) -> Self {
        Self { event_spot, ..self }
    }
    const fn foes(self, foes: &'static [usize]) -> Self {
        Self { foes, ..self }
    }
    const fn kindles(self, spot: &'static str) -> Self {
        Self {
            kindled: Some(spot),
            ..self
        }
    }
    const fn puzzle(self) -> Self {
        Self {
            puzzle: true,
            ..self
        }
    }
    const fn folk(self, folk: &'static [Folk]) -> Self {
        Self { folk, ..self }
    }
    const fn found(self, found: &'static [Found]) -> Self {
        Self { found, ..self }
    }
}

pub const STAGES: [&[Stage]; CHAPTER_COUNT] = [
    &[
        stage("yuhang_inn", at(50, 52), lit("night", DRIZZLE))
            .told_by("linger", "bind")
            .foes(&[SERPENT])
            .folk(&[
                (
                    "spawn",
                    "aunt",
                    "idle_easy",
                    "@aunt 「灶上给你扣着一碗霉干菜烧肉。谁问都别说，叫客人听见，就轮不到你了。」",
                ),
                (
                    "story",
                    "villager_m",
                    "wounded",
                    "@villager_m=落水的船工 「雾一上来，满船的人都笑了。我耳朵背，没听见笑什么，这才掉下来的。」",
                ),
            ]),
        stage("bamboo_slope", at(30, 38), lit("rain", RAIN)),
        stage("moon_shoal", at(66, 34), lit("moon", Mood::NIGHT))
            .events(&[5])
            .foes(&[MAIDEN])
            .puzzle()
            .found(&[(
                Vec2::new(1.0, 2.0),
                "villager_m",
                "sit",
                "@villager_m=守船的船工 「我不走。他们几个要是回来了，总得有人看着船。」",
            )]),
        // the strong foe stands in the middle of the array
        stage("moon_cave", at(48, 46), lit("vow", CAVE))
            .kindles("elite")
            .foes(&[NIGHTMARE])
            .folk(&[
                (
                    "sleep1",
                    "villager_m",
                    "sleep",
                    "@villager_m=年长的船工 「一、二、三……五个。数到八，咱们才回家。」",
                ),
                (
                    "sleep2",
                    "villager_m",
                    "sleep",
                    "@villager_m=刚醒的船工 「我梦见船靠了岸，媳妇在岸上招手。差一点，我就下船了。」",
                ),
                (
                    "sleep3",
                    "villager_m",
                    "sleep",
                    "@villager_m=刚醒的船工 「满嘴的黑泥味。有水没有？……不是这儿的水。」",
                ),
                (
                    "sleep4",
                    "villager_m",
                    "sleep",
                    "@villager_m=刚醒的船工 「别扶。睡着的时候，都是它替我站的。这回我自己来。」",
                ),
                (
                    "sleep5",
                    "villager_m",
                    "sleep",
                    "@villager_m=刚醒的船工 「船上的药呢？……人要紧，人要紧。药也要紧。」",
                ),
            ]),
        stage("ruined_temple", at(60, 34), lit("ember", FIRE)),
    ],
    &[
        stage(
            "herb_garden",
            at(40, 46),
            lit(
                "dawn",
                Mood {
                    mist_density: 0.35,
                    mist_top: 0.4,
                    ..DAWN
                },
            ),
        )
        .foes(&[STONE_GUARD])
        .folk(&[(
            "rest",
            "villager_f",
            "tend",
            "@villager_f=烧火的嫂子 「粥里搁了白芍须子，苦是苦点。灵儿小时候，一碗能喝到天黑。」",
        )]),
        stage(
            "harbour",
            at(52, 80),
            lit(
                "windlamp",
                Mood {
                    wind: 1.5,
                    ..Mood::NIGHT
                },
            ),
        )
        .events(&[12, 2])
        .foes(&[SERPENT, MAIDEN])
        .folk(&[(
            "exit",
            "boatman_young",
            "idle_easy",
            "@boatman_young=年轻船家 「船能借，命不借。送到石阶底下，我掉头就走，喊我也不回。」",
        )]),
        // the three come out from behind the altar
        stage("moon_stair", at(58, 34), lit("stair", CAVE)).found(&[
            (
                Vec2::new(-2.0, 1.0),
                "villager_m",
                "sit",
                "@villager_m=船工 「这下能睡了吧？」他问完，眼皮已经合上了一半。",
            ),
            (
                Vec2::new(-1.0, 1.0),
                "villager_m",
                "idle_easy",
                "@villager_m=船工 「桶底都烙着印，我没敢细看。看了就得记住，记住了，夜里又要去搬。」",
            ),
            (
                Vec2::new(0.0, 2.0),
                "villager_m",
                "idle",
                "@villager_m=船工 「药圃的小姑娘，我认得你。你六岁那年，偷摘过我船上的莲蓬。」",
            ),
        ]),
        stage("moon_cave", at(50, 46), lit("tide", CAVE))
            .events(&[8])
            .puzzle(),
        stage("moon_stair", at(60, 40), lit("wraith", CAVE)),
    ],
    &[
        stage("ferry", at(60, 72), lit("fog", FOG))
            .told_by("boatman", "idle")
            .who_adds("@boatman 「灯油还剩半壶。省着点，够等到他回来。」"),
        stage("reed_ferry", at(30, 58), lit("souls", FOG)).puzzle(),
        stage("reed_ferry", at(28, 68), lit("lanterns", Mood::NIGHT))
            .told_by("lantern_girl", "sit")
            .who_adds("@lantern_girl 「爷爷说，灯漂到看不见的地方，就是有人接着了。」")
            .foes(&[SERPENT]),
        stage("river_islet", afar(50, 40), lit("tide", FOG))
            .events(&[10])
            .foes(&[MAIDEN]),
        stage("whirlpool", at(66, 46), lit("maw", STORM)),
    ],
    &[
        stage("plague_village", at(38, 62), lit("rain", RAIN))
            .told_by("old_doctor", "idle")
            .who_adds("@old_doctor 「方子我改了十一遍。药不到，改一百遍也是纸。」")
            .folk(&[(
                "story",
                "villager_f",
                "pray",
                "@villager_f=孩子的母亲 「老医说，屋里不许哭。我就在外头跪着，等他喊我一声娘。」",
            )]),
        stage("buddha_steps", at(60, 24), lit("twofires", FIRE)).events(&[7]),
        stage("drowned_town", at(50, 36), lit("blackwater", RAIN)).folk(&[(
            "rest",
            "villager_m",
            "sit",
            "@villager_m=逃出来的人 「水敲门，敲三下，停一停，再敲三下。真人哪有这个耐心。」",
        )]),
        stage("plague_village", at(44, 32), lit("well", DAWN))
            .told_by("plague_elder", "idle")
            .who_adds("@plague_elder 「名册我收着。往后再往上添，添的是满月的孩子。」")
            .told_at("well")
            .puzzle(),
        stage("miasma_pool", at(70, 34), lit("miasma", FIRE)),
    ],
    &[
        stage("night_market", at(68, 30), lit("fair", FIRE))
            .told_by("villager_m", "idle")
            .who_adds(
                "@villager_m=运货人 「你们没见过我，我也没见过你们。」他抬头看天，「……今晚的灯，挺好看。」",
            )
            .events(&[20, 4])
            .folk(&[
                (
                    "guide",
                    "city_lady",
                    "idle_easy",
                    "@city_lady=看灯的妇人 「我家那口子进了一趟尚书府，出来就改吃素了。从前他见了肉，比见了我还亲。」",
                ),
                (
                    "market",
                    "city_man",
                    "talk",
                    "@city_man=讲价的客人 「瓶口缺了一块，便宜两文。……缺口又不是我咬的！」",
                ),
                (
                    "chest",
                    "guard",
                    "idle",
                    "@guard=守灯的军士 「上头叫我看着灯。箱子的事，一个字也没提。」",
                ),
                (
                    "spring",
                    "scholar",
                    "idle_easy",
                    "@scholar=猜灯谜的书生 「九个都猜中了。剩下一个，『照得见众人，照不见自己』，谜底我没敢写。」",
                ),
                (
                    "exit",
                    "monk",
                    "idle",
                    "@monk=过桥的和尚 「贫僧数了三遍。岸上四十七盏灯，水里四十八盏。」",
                ),
            ]),
        stage("mansion_gate", at(52, 38), lit("twomoons", Mood::NIGHT))
            .events(&[17])
            .foes(&[SWORD_SHADE, MANTIS]),
        stage("mirror_gallery", at(30, 56), lit("reflections", CAVE))
            .events(&[3])
            .foes(&[MAIDEN])
            .puzzle(),
        stage("plank_road", at(40, 56), lit("chase", DAWN))
            .events(&[9])
            .foes(&[SWORD_SHADE]),
        stage("mirror_court", at(40, 52), lit("minister", CAVE)),
    ],
    &[
        stage("miao_outpost", at(28, 66), lit("highland", DAWN)).folk(&[(
            "rest",
            "tribal_woman",
            "idle_easy",
            "@tribal_woman=看火的姑娘 「坐呀。火不收钱，收钱的在那头。」",
        )]),
        stage("drum_path", at(70, 56), lit("marsh", FOG)).events(&[content::EV_FOX_MARSH]),
        stage("miao_stockade", at(38, 56), lit("bonfire", FIRE))
            .told_by("tribal_woman", "idle")
            .who_adds("@tribal_woman=祭司 「跟她爹一个样。敲鼓，专拣最重的那一声敲。」")
            .folk(&[
                (
                    "guide",
                    "villager_m",
                    "clap",
                    "@villager_m=拍手的汉子 「别看我，看鼓。我手一停，鼓就急。」",
                ),
                (
                    "story",
                    "villager_f",
                    "sing",
                    "@villager_f=唱歌的女子 「调子是我外婆的，词是我自己编的。编了什么？不告诉外人。」",
                ),
            ]),
        stage("drum_altar", at(46, 56), lit("altar", STORM))
            .foes(&[THUNDER_ROC])
            .puzzle(),
        stage("storm_slope", at(48, 52), lit("thunder", STORM)),
    ],
    &[
        stage("ruined_wall", at(58, 34), lit("bleached", GLARE)).foes(&[SERPENT]),
        stage("water_palace", at(32, 72), lit("black", CAVE)),
        stage("dream_waterway", at(36, 30), lit("memory", FOG)),
        stage("nuwa_altar", at(50, 46), lit("mirror", CAVE)).puzzle(),
        stage("old_palace", at(46, 50), lit("lamps", FIRE)).events(&[1]),
        stage("dream_waterway", at(40, 36), lit("scales", FOG)),
        // nobody has lit the fire in the garden
        stage(
            "yuhang_inn",
            at(50, 42),
            lit(
                "dream",
                Mood {
                    fires: false,
                    ..DAWN
                },
            ),
        )
        .told_by("aunt", "idle")
        .events(&[19])
        .foes(&[SERPENT]),
        stage("nuwa_altar", at(50, 46), lit("lifeline", CAVE)),
        stage("old_palace", at(54, 42), lit("hearts", FIRE))
            .told_at("event")
            .events(&[15])
            .event_at("story"),
        stage("final_steps", at(66, 34), lit("ascent", FOG)),
        stage("final_pool", afar(50, 44), lit("fate", CAVE)),
    ],
];

/// The only animal on the stages that does not fight.
pub const FOX: &str = "white_fox";

pub fn stage_at(chapter: usize, stage: usize) -> &'static Stage {
    let stages = STAGES[chapter.min(CHAPTER_COUNT - 1)];
    &stages[stage.min(stages.len() - 1)]
}

/// Picks one of the stage's own events, unseen ones first.
pub fn pick_event(events: &[usize], seen: &[usize], rng: &mut Rng) -> Option<usize> {
    let fresh: Vec<usize> = events
        .iter()
        .copied()
        .filter(|e| !seen.contains(e))
        .collect();
    let pool = if fresh.is_empty() { events } else { &fresh };
    let last = pool.len().checked_sub(1)?;
    Some(pool[rng.range(0, last as i32) as usize])
}

/// Who is at the event's spot and what they do. Things and places have nobody.
pub fn event_actor(event: usize) -> Option<(&'static str, &'static str)> {
    Some(match event {
        content::EV_FOX1 => (FOX, "trapped"),
        content::EV_FOX_MARSH => (FOX, "idle"),
        content::EV_FOX2_WARM
        | content::EV_FOX2_COLD
        | content::EV_FOX3_WARM
        | content::EV_FOX3_COLD => ("fox_spirit", "idle"),
        2 | 12 | 19 => ("villager_m", "idle"),
        9 => ("escort", "idle"),
        20 => ("guard", "idle"),
        content::EV_QIN1 => ("qin_player", "sit"),
        content::EV_QIN2 => ("qin_player", "idle"),
        _ => return None,
    })
}

/// What somebody who stays says when the hero comes back after their own scene.
pub fn adds(run: &RunState, marker: &SceneMarker) -> Option<&'static str> {
    if goes_away(run, marker) {
        return None;
    }
    match (marker.kind, marker.content) {
        (NodeKind::Story, _) => stage_at(run.chapter, run.stage).adds,
        (NodeKind::Event, 9) => {
            Some("@escort 「押了三十年镖，头一回走到第二天，一看，还是头一天。」")
        }
        (NodeKind::Event, 12) => Some(
            "@villager_m=仙丹小贩 「昨儿有个带刀的买了一粒，今儿又找回来，我还当他要砸摊子。他说，再来两粒。」",
        ),
        (NodeKind::Event, 20) => Some(
            "@guard=守榜军士 「我媳妇也是打鱼人家的闺女。」他背对着你，「要走趁早。我还没回头呢。」",
        ),
        (NodeKind::Event, content::EV_FOX3_WARM) => Some(
            "@fox_spirit=阿狸 「还不走？」她拿尾巴扫了扫石头上的落花，「我多等一会儿，又不疼。」",
        ),
        (NodeKind::Event, content::EV_FOX3_COLD) => Some(
            "@fox_spirit=白衣女子 「……这回倒是肯回头了。」她没有看你，只把那条伤腿往里收了收。",
        ),
        (NodeKind::Event, content::EV_QIN1) => {
            Some("@qin_player 「还没走？脚步停在那儿，琴听得见。」")
        }
        (NodeKind::Event, content::EV_QIN2) => {
            Some("@qin_player 「去吧。里头要是也有琴声，先听听它差不差那半个音。」")
        }
        _ => None,
    }
}

/// Whether somebody is gone once the hero has settled with them: taken in, back into the fog, or never quite there.
pub fn goes_away(run: &RunState, marker: &SceneMarker) -> bool {
    match marker.kind {
        NodeKind::Event => match marker.content {
            content::EV_FOX1 => run.fox_kind > 0,
            2 | 19 | content::EV_FOX2_WARM | content::EV_FOX2_COLD | content::EV_FOX_MARSH => true,
            _ => false,
        },
        // the aunt of the dream
        NodeKind::Story => (run.chapter, marker.content) == (6, 4),
        _ => false,
    }
}

/// Model of the local who hands out errands.
pub fn guide_actor(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => "herb_healer",
        MapKind::Bamboo => "bamboo_scout",
        MapKind::Cave | MapKind::MoonEchoCorridor => "cave_priestess",
        MapKind::RiverTown | MapKind::RiverReedBed => "villager_f",
        MapKind::PlagueVillage => "plague_elder",
        MapKind::PlagueShrinePath => "shrine_keeper",
        MapKind::Capital | MapKind::CapitalMansion => "capital_envoy",
        MapKind::MansionMirrorGallery => "mansion_spy",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => "tribal_chief",
        MapKind::FinalSanctum | MapKind::DreamWaterway => "final_oracle",
    }
}

pub fn map_zone(map: MapKind) -> EncounterZone {
    match map {
        MapKind::Village => EncounterZone::Village,
        MapKind::Bamboo => EncounterZone::Bamboo,
        MapKind::Cave | MapKind::MoonEchoCorridor => EncounterZone::Cave,
        MapKind::RiverTown | MapKind::RiverReedBed => EncounterZone::RiverTown,
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => EncounterZone::PlagueVillage,
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            EncounterZone::Capital
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => EncounterZone::SouthernRoad,
        MapKind::FinalSanctum | MapKind::DreamWaterway => EncounterZone::FinalSanctum,
    }
}

#[cfg(test)]
mod tests {
    use super::super::commission;
    use super::super::content::{EVENTS, pick_story};
    use super::super::scene::stage_markers;
    use super::super::{CHAPTERS, JOURNEY_BEATS, JOURNEY_MAPS, JOURNEY_MARKER_PLANS};
    use super::*;
    use crate::game::battle::encounter_pool;

    /// Everything a side story tells, on every branch of it.
    const ON_THE_SIDE: std::ops::RangeInclusive<usize> = content::EV_FOX1..=content::EV_QIN2;

    /// Chapter and place in it, for every stage of the journey.
    fn journey() -> impl Iterator<Item = (usize, usize)> {
        let chapters = CHAPTERS.iter().enumerate();
        chapters.flat_map(|(chapter, def)| (0..def.depth).map(move |stage| (chapter, stage)))
    }

    /// A text names what is painted where it is told, and what was told before it.
    #[test]
    fn everything_is_told_where_it_belongs() {
        const STORIES: [(usize, &str); 21] = [
            (1, "后院来客"),
            (3, "浅汀留鞋"),
            (4, "洞天灵誓"),
            (6, "泉心辨影"),
            (8, "半枚足印"),
            (11, "船夫守灯"),
            (13, "渡岸祈灯"),
            (16, "最后一副药"),
            (19, "井绳未动"),
            (21, "夜市问帖"),
            (23, "镜中同行"),
            (27, "雷泽问愿"),
            (28, "篝火共舞"),
            (29, "守鼓旧债"),
            (31, "心渊拒梦"),
            (33, "旧梦回廊"),
            (34, "灵台共守"),
            (35, "万灯记人"),
            (37, "客栈热面"),
            (39, "断镜并肩"),
            (40, "终门铃誓"),
        ];
        const SIDE_STORIES: [(usize, usize); 5] = [
            (2, content::EV_FOX1),
            (11, content::EV_FOX2_WARM),
            (12, content::EV_QIN1),
            (32, content::EV_FOX3_WARM),
            (33, content::EV_QIN2),
        ];
        for seed in 1..8 {
            let mut rng = Rng(seed);
            let mut run = RunState::new(&mut rng);
            let (mut stories, mut aside) = (Vec::new(), Vec::new());
            for (number, (chapter, stage)) in journey().enumerate() {
                (run.chapter, run.stage) = (chapter, stage);
                for marker in stage_markers(&mut run, stage_at(chapter, stage), &mut rng) {
                    match marker.kind {
                        NodeKind::Story => {
                            let title = pick_story(chapter, marker.content).title;
                            stories.push((number + 1, title));
                        }
                        NodeKind::Event => {
                            run.see_event(marker.content);
                            run.resolve_chain(marker.content, 0, true);
                            if ON_THE_SIDE.contains(&marker.content) {
                                aside.push((number + 1, marker.content));
                            }
                        }
                        _ => {}
                    }
                }
            }
            assert_eq!(stories, STORIES);
            assert_eq!(aside, SIDE_STORIES);
        }
    }

    #[test]
    fn every_event_has_one_home() {
        let homes = STAGES.iter().flat_map(|stages| stages.iter());
        let mut homes: Vec<usize> = homes.flat_map(|s| s.events).copied().collect();
        homes.extend(ON_THE_SIDE);
        homes.sort();
        let mut events: Vec<usize> = EVENTS.iter().map(|event| event.id).collect();
        events.sort();
        assert_eq!(homes, events);
    }

    #[test]
    fn every_stage_has_a_location_and_what_its_objectives_need() {
        for (chapter, index) in journey() {
            assert_eq!(STAGES[chapter].len(), JOURNEY_BEATS[chapter].len());
            let stage = stage_at(chapter, index);
            let plan = JOURNEY_MARKER_PLANS[chapter][index];
            let has = |kind| plan.contains(&kind);
            assert!(
                stage.events.is_empty() || has(NodeKind::Event),
                "nobody meets the events of {chapter}.{index}"
            );
            assert!(
                stage.teller.is_none() || has(NodeKind::Story),
                "teller of {chapter}.{index}"
            );
            assert!(!(stage.puzzle && has(NodeKind::Boss)));
        }
    }

    /// People are no furniture: whoever is still there when the hero comes back has a word for them, their own.
    #[test]
    fn everybody_who_stays_has_something_to_say() {
        let mut run = RunState::new(&mut Rng(5));
        let mut said: Vec<&str> = Vec::new();
        let mut hear = |who: &str, line: Option<&'static str>| {
            let line = line.unwrap_or_else(|| panic!("{who} is mute"));
            let page = super::super::page::Page::new(line);
            assert_eq!(page.who.map(|(face, _)| face).as_deref(), Some(who));
            assert!(!said.contains(&line), "{line}");
            said.push(line);
        };
        for (chapter, index) in journey() {
            (run.chapter, run.stage) = (chapter, index);
            let stage = stage_at(chapter, index);
            for (_, who, _, says) in stage.folk {
                hear(who, Some(says));
            }
            // Linger comes along
            let Some((teller, _)) = stage.teller.filter(|(who, _)| *who != "linger") else {
                continue;
            };
            let plans = JOURNEY_MARKER_PLANS[chapter][..index].iter();
            let before = plans.filter(|plan| plan.contains(&NodeKind::Story));
            let story = SceneMarker::new(NodeKind::Story, stage.story_spot, before.count());
            if !goes_away(&run, &story) {
                hear(teller, adds(&run, &story));
            }
        }
        for event in EVENTS.iter() {
            let marker = SceneMarker::new(NodeKind::Event, "event", event.id);
            if let Some((who, _)) = event_actor(event.id).filter(|(who, _)| *who != FOX)
                && !goes_away(&run, &marker)
            {
                hear(who, adds(&run, &marker));
            }
        }
    }

    /// Nobody by the road uses the words of somebody else, or words that would do anywhere.
    #[test]
    fn every_errand_is_talked_over_in_words_of_its_own() {
        let mut rng = Rng(5);
        let mut run = RunState::new(&mut rng);
        run.chapter = CHAPTERS.len();
        let mut said = commission::spoken(&run, &commission::ERRANDS);
        for (chapter, index) in journey() {
            (run.chapter, run.stage) = (chapter, index);
            if run.is_boss_stage() {
                continue;
            }
            let markers = stage_markers(&mut run, stage_at(chapter, index), &mut rng);
            let mut errands = commission::ERRANDS.to_vec();
            errands.retain(|kind| markers.iter().any(|marker| marker.kind == *kind));
            for line in commission::spoken(&run, &errands) {
                assert!(!said.contains(&line), "{chapter}.{index} {line}");
                said.push(line);
            }
        }
    }

    #[test]
    fn a_foe_that_is_named_lives_in_its_zone() {
        for (chapter, index) in journey() {
            let stage = stage_at(chapter, index);
            let at_home = encounter_pool(map_zone(JOURNEY_MAPS[chapter][index]));
            for foe in stage.foes {
                assert!(at_home.contains(foe), "foe {foe} at {chapter}.{index}");
            }
        }
    }

    #[test]
    fn an_event_already_seen_waits_until_the_others_are_used_up() {
        let mut rng = Rng(7);
        for _ in 0..20 {
            assert_eq!(pick_event(&[3, 7], &[3], &mut rng), Some(7));
        }
        assert!([Some(3), Some(7)].contains(&pick_event(&[3, 7], &[3, 7], &mut rng)));
        assert_eq!(pick_event(&[], &[], &mut rng), None);
    }
}
