//! Narrative & event content for the roguelike run: chapter cards, story
//! scenes, the random-event pool, rest options, and endings.
//!
//! All text is original xianxia-flavoured writing for this project. Story
//! choices push the 道心 / 情缘 counters that pick the final ending.

use super::narrative::Cost;
use super::{Relic, skill::SkillId};

// ---------------------------------------------------------------------------
// Effects an option can apply
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Effect {
    None,
    /// Heal percentage of max hp.
    HealPct(i32),
    /// Lose percentage of max hp, never lethal.
    DamagePct(i32),
    GainPotions(u32),
    GainGold(u32),
    LoseGold(u32),
    GainAtk(i32),
    GainDef(i32),
    GainMaxHp(i32),
    GainMaxMp(i32),
    /// Grant a random relic the player does not own yet.
    RandomRelic,
    Relic(Relic),
    LearnSkill(SkillId),
    RestoreMpPct(i32),
    /// Authored rewards can include resources and a build-defining gift.
    Bundle(&'static [Effect]),
}

#[derive(Clone, Copy)]
pub struct Outcome {
    pub lines: &'static [&'static str],
    pub effect: Effect,
    pub daoxin: i32,
    pub qingyuan: i32,
}

#[derive(Clone, Copy)]
pub struct EventOption {
    pub label: &'static str,
    pub cost: Cost,
    /// Probability the option succeeds; `failure` is used otherwise.
    pub chance: f32,
    pub success: Outcome,
    pub failure: Option<Outcome>,
}

#[derive(Clone, Copy)]
pub struct RandomEvent {
    pub title: &'static str,
    pub lines: &'static [&'static str],
    pub options: &'static [EventOption],
}

// ---------------------------------------------------------------------------
// Chapter cards (shown once when a chapter map opens)
// ---------------------------------------------------------------------------

pub const CHAPTER_CARDS: [&[&str]; 7] = [
    &[
        "【第一卷 · 余杭夜雨】",
        "余杭临水，吃的是渡船和药货的饭。李逍遥是婶婶带大的，白天在客栈跑堂，夜里在后院练剑，最远只到过十里坡。",
        "这夜落雨，送药的船过了时辰还没靠岸。有人说上游起了黑雾，两岸的狗叫了一阵，忽然都不叫了。",
        "婶婶留着门等他们，灶上的水已经烧开了第三遍。后院临水的石阶上，有什么东西爬了上来。",
    ],
    &[
        "【第二卷 · 水月洞天】",
        "天快亮时，药船载着救回来的人回了余杭。船上空着三个位子。",
        "你和灵儿没有上船。铜环断了，石门叩不开，底下的人却等不得。她说，药圃里有一口泉盆，和水月洞天是同一眼泉，拿断环照一照，就知道洞里还有没有别的路。",
        "只是近来没人敢靠近那口盆。水里会有人喊你的名字，用的全是熟人的声音。",
    ],
    &[
        "【第三卷 · 苏州江灯】",
        "那三个船工在婶婶的灶边睡了两天两夜。你把阵盘背面的漕印拓在纸上，和灵儿搭了北去的船。",
        "越往北，水越浑。船上的人越来越不爱搭话，一问起药船，就低头去解缆绳。",
        "到苏州那天夜里，满江都是河灯。灯早放完了，岸上的人却没有一个肯走，都盯着水面看。",
    ],
    &[
        "【第四卷 · 白河疫雨】",
        "医札是白河一个老医写的，求人快些送药。药在路上沉了，等药的人还不知道。",
        "老船夫的儿子身上那些黑斑，苏州的大夫没有一个认得。认得这病的，只有写信的那个人。",
        "白河的雨下了一个月还没停。你们揣着医札上路，越往前走，路边的新坟越密。",
    ],
    &[
        "【第五卷 · 京华镜影】",
        "符是镇水的，沉下去的井，水怎么反倒染了疫？老医描了一份留在白河，原符由你们带着上路。",
        "一路上，城门口都贴着皇榜，说疫祸是河妖所为。国师搬进了尚书府，谁也不见。只有告状的人进得去，出来却都说是自己告错了。",
        "林月衡不肯直接上京。药船是在扬州装的货，她要先找到装船的人，再去敲国师的门。",
    ],
    &[
        "【第六卷 · 南疆雷誓】",
        "照影国师的密图上，画着一条进南疆的山路。带疫的黑水一路被雷赶着走，雷就是从这条路的尽头引出去的。",
        "图角盖着守鼓族的印。守鼓族世代守着一头雷麟，从不放外人进山，这枚印怎么会到了京城，只有他们自己说得清。",
        "你们带着图一路南下。越往南走，晴天里的雷声越密。",
    ],
    &[
        "【终卷 · 心渊照影】",
        "六条水路的尽头，是南诏旧王城。守鼓族的老人说，三百年前，城里的人夜夜拜水里的月亮，拜着拜着，水里就有了东西。圣姑筑起女娲灵台，拿一道红线把它拦在了水门后头。",
        "如今水门开了。那东西没有自己的脸，只会学别人的声音。黑水流到哪里，它就喊到哪里；浅滩上那一声，泉水里那一声，都是它。",
        "你们约好，四个人进去，四个人出来。灵儿认路，月衡断后，南瑶击鼓，关门的事交给你。路上有谁喊名字，先看看身边的人。",
    ],
];

// ---------------------------------------------------------------------------
// Story scenes — the fixed 「缘」 node in each chapter
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct StoryOption {
    pub label: &'static str,
    pub cost: Cost,
    pub outcome: Outcome,
}

#[derive(Clone, Copy)]
pub struct StoryScene {
    pub title: &'static str,
    pub lines: &'static [&'static str],
    pub prompt: &'static str,
    pub options: &'static [StoryOption],
}

pub const STORY_SCENES: [StoryScene; 7] = [
    StoryScene {
        title: "后院来客",
        lines: &[
            "脚印到墙根就没了。一个你没见过的少女跪在雨里，正替一名船工扎紧伤口，头发湿透了，贴在脸上。",
            "@linger=送药的少女 「搭把手，按住这里。」等血止住了，她才抬起头，「我叫赵灵儿，从竹篱药圃送药来的。船上的人，我只拖回来这一个。」",
            "@linger 她从船工脚上抹下一点黑泥，在指间捻开：「这泥是水月洞天的。雾把船卷回那边去了。我认得路，可雾里那些东西，我打不过。」",
            "你摸了摸腰间的剑。练了这些年，还从来没有人指望过它。",
            "@linger 她从腰间解下一枚寻路铃，系到你腕上：「雾里看不见人，就听铃声。借你的，平安回来再还我。」",
        ],
        prompt: "船工低低哼了一声，抓着你的衣角不放。你先——",
        options: &[
            StoryOption {
                label: "扶他靠墙坐稳，喊婶婶拿姜汤来。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "婶婶一句话没问，先塞给你一碗热姜汤，看着你喝完，才蹲下去剪船工的湿衣裳。",
                        "@linger 灵儿分给你一瓶灵药，拨了拨腰间剩下的那枚铃：「响一声，就是我在。走吧，过了桥就是十里坡。」",
                    ],
                    effect: Effect::Bundle(&[Effect::GainMaxHp(8), Effect::GainPotions(1)]),
                    daoxin: 0,
                    qingyuan: 2,
                },
            },
            StoryOption {
                label: "用剑尖挑一点黑泥，看个究竟。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "剑尖刚碰到那串脚印，黑泥就往后缩了缩，像是怕疼。剑身轻轻一震，一股凉意顺着手腕爬了上来。",
                        "@linger 灵儿看看泥，又看看你的剑：「它怕这个。」她把备用的灵药塞进你手里，「走吧，过了桥就是十里坡。」",
                    ],
                    effect: Effect::Bundle(&[
                        Effect::GainAtk(1),
                        Effect::GainMaxMp(4),
                        Effect::GainPotions(1),
                    ]),
                    daoxin: 2,
                    qingyuan: 0,
                },
            },
        ],
    },
    StoryScene {
        title: "泉心辨影",
        lines: &[
            "泉盆里的水清得见底。你把那截断环浸下去，上头的黑鳞印像墨一样化开了。水面映出你和灵儿，灵儿身后，还站着一个灵儿。",
            "@linger=水里的影子 「逍遥哥哥，你站那么远做什么？」",
            "@linger 灵儿的耳朵一下子红了：「我几时这么叫过你。」她按住腰间的铃，声音低下来：「祖母守了一辈子泉，她说水里的东西喊你，别应。应一声，它就记住你了。」",
            "水面忽然鼓了起来，一只手从里头伸出，攥住了她搭在盆沿上的手腕。",
        ],
        prompt: "她的指尖一点点往水里沉，你——",
        options: &[
            StoryOption {
                label: "抓住她另一只手，先把人拉回来。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "你使劲一拽，那只手也跟着被拖出了水面。它一离水就散了，溅了你们一身。",
                        "@linger 灵儿的手冷得像冰。她在你掌心画了一弯月亮，教你跟着它的圆缺换气：「这一式叫清辉轮。你总爱抢在前头，好歹有个遮挡。」",
                        "水静下来，盆底的阵纹慢慢转开，映出一道往下走的石阶。",
                        "@linger 「是月回廊底下的暗阶，得从小港坐船去。到了那边要是走散，我摇铃，你也摇。别的声音，一个都别信。」",
                    ],
                    effect: Effect::Bundle(&[
                        Effect::LearnSkill(SkillId::MoonHalo),
                        Effect::GainMaxMp(4),
                    ]),
                    daoxin: 0,
                    qingyuan: 2,
                },
            },
            StoryOption {
                label: "闭眼听水声，一剑斩向假影。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "两个声音都在喊你，只有一个带着水响。你闭着眼朝那边一剑斩下，影子碎成了一盆薄冰。",
                        "@linger 灵儿揉着手腕，从盆里捞起一片冰，上头的花纹根根像枪尖：「照这个纹路运气，水也能成枪。这一式就叫霜枪。」",
                        "水静下来，盆底的阵纹慢慢转开，映出一道往下走的石阶。",
                        "@linger 「是月回廊底下的暗阶，得从小港坐船去。到了那边要是走散，我摇铃，你也摇。别的声音，一个都别信。」",
                    ],
                    effect: Effect::Bundle(&[
                        Effect::LearnSkill(SkillId::FrostLance),
                        Effect::GainMaxMp(4),
                    ]),
                    daoxin: 2,
                    qingyuan: 0,
                },
            },
        ],
    },
    StoryScene {
        title: "船夫守灯",
        lines: &[
            "草棚外的木台上，老船夫守着一盏旧河灯，灯就搁在手边的木箱上。你递上拓来的漕印，他只瞟了一眼。",
            "@boatman 「药船上的印。这个月走了四条，一条也没回来，都说叫河魇拖走了。我儿子在赤水渡撑船，不信邪，划着小船去找，三天了。」",
            "@boatman 老人拿手替灯挡着风：「他走前把灯留给我，说灯亮着，人就还在。你看，还亮着。」",
        ],
        prompt: "火苗又矮了一截，你——",
        options: &[
            StoryOption {
                label: "添油挡风，陪老人守住这盏灯。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "你添上油，灵儿把袖子拢过去围住灯。火苗缩了缩，忽然往上一蹿。木台底下漂来一枚泡得发黑的渡符。",
                        "@boatman 老船夫一把捞起来：「是他船头上的！」他舀了两碗热鱼汤，又把攒的船钱全塞给你：「替我把他带回来。」",
                    ],
                    effect: Effect::Bundle(&[Effect::HealPct(25), Effect::GainGold(30)]),
                    daoxin: 0,
                    qingyuan: 2,
                },
            },
            StoryOption {
                label: "借灯一用，提到台边往雾里照。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "灯影贴着水面拉成一条细线，直指江心。线的尽头，一截黑鳞尾巴一摆，沉了下去。",
                        "@linger 灵儿盯着那圈水纹：「它借的是潮水的力，你的剑也借得。」她托着你的手腕，把剑势慢慢走了一遍。",
                        "@boatman 老船夫接回灯，灯还亮着：「那是江心。要下江心，先过赤水渡。」",
                    ],
                    effect: Effect::LearnSkill(SkillId::TidalDragon),
                    daoxin: 2,
                    qingyuan: 0,
                },
            },
        ],
    },
    StoryScene {
        title: "最后一副药",
        lines: &[
            "病屋门口，一位母亲朝着门里跪着。她的孩子烧了两天，眼睛一直没睁开过。",
            "@old_doctor 老医接过医札，认出是自己写的，慢慢折好：「那就是没有药了。炉上还剩最后一副。」他忽然捉住你的手腕，「你这伤口，怎么是黑的？」",
            "@old_doctor 「黑水进了血。这碗药你不喝，今晚就得躺进去。」",
            "灵儿看着你，没有说话——她知道你听得见孩子的呼吸声。",
        ],
        prompt: "药只有一碗，给谁？",
        options: &[
            StoryOption {
                label: "给孩子。这点伤，我扛得住。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "孩子出了一身汗，烧退了。那位母亲朝你磕了三个头，你没敢受全。",
                        "@old_doctor 老医把刀在灯火上燎过，剜开你的伤口放黑血：「不喝药，就得挨这一刀。忍着，我教你一道青藤诀，往后伤口自己会长拢。」",
                        "@villager_f=孩子的母亲 孩子的母亲塞来两瓶灵药：「治不了疫，治刀口还行。家里就剩这个了。」",
                    ],
                    effect: Effect::Bundle(&[
                        Effect::DamagePct(15),
                        Effect::GainPotions(2),
                        Effect::LearnSkill(SkillId::WorldTreeBloom),
                    ]),
                    daoxin: 0,
                    qingyuan: 2,
                },
            },
            StoryOption {
                label: "自己喝下。病根不除，救谁都是空话。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "药力化开，腕上的黑气退了下去。那位母亲没有看你，只把药渣倒回锅里，又添了一瓢水。",
                        "@old_doctor 「二煎的药淡，吊得住他三天。」老医蘸着药汁画了一道藤纹，「拿这个去缚那病根。三天之内，给我个结果。」",
                    ],
                    effect: Effect::Bundle(&[
                        Effect::HealPct(30),
                        Effect::LearnSkill(SkillId::ThornCage),
                    ]),
                    daoxin: 2,
                    qingyuan: 0,
                },
            },
        ],
    },
    SCENE_PALACE,
    StoryScene {
        title: "雷泽问愿",
        lines: &[
            "雷泽深处立着四根铜柱，一根只剩半截。铁链拖了一地，当中的铜盘空着，什么也没有锁住。",
            "@yueheng 林月衡用剑尖挑起链头：「断口往外翻，是它自己挣开的。」",
            "铜盘边压着一张许愿笺，褪得发白，上头写着「愿阿爹平安归家」。翻过来是一张借据：借阵三年，盖着国师的印。",
            "@nanyao 南瑶看了很久：「是我写的。挂在那棵榕树上，他上山的时候摘走了。」她把笺折好，收进怀里，「那年我七岁，背面的字还不认得。」",
        ],
        prompt: "话音未落，断链里窜出一串细雷，你——",
        options: &[
            StoryOption {
                label: "抢上一步，替众人挡在前面。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "@linger 雷打在肩上，没有想的那么疼。回头一看，灵儿的手正按在你背上：「又逞强。」",
                        "@nanyao 南瑶在你肩头重重一按：「脚跟踩实，把雷送进地里。守鼓人都是这么站的。」",
                        "@nanyao 雷散了，南瑶往山上走：「去旧寨。当年是谁点的头，祭司知道。」",
                    ],
                    effect: Effect::Bundle(&[
                        Effect::GainMaxMp(4),
                        Effect::LearnSkill(SkillId::MountainAegis),
                    ]),
                    daoxin: 0,
                    qingyuan: 2,
                },
            },
            StoryOption {
                label: "拔剑去引，把散雷收到剑上。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "你以剑引雷，剑身多了一道细密的雷纹。",
                        "@nanyao 南瑶看着那道纹：「别硬接。雷往哪里走，剑就往哪里让。」",
                        "@nanyao 雷散了，南瑶往山上走：「去旧寨。当年是谁点的头，祭司知道。」",
                    ],
                    effect: Effect::Bundle(&[
                        Effect::GainMaxMp(4),
                        Effect::LearnSkill(SkillId::StormChain),
                    ]),
                    daoxin: 2,
                    qingyuan: 0,
                },
            },
        ],
    },
    StoryScene {
        title: "心渊拒梦",
        lines: &[
            "碑旁的水面浮出你走过的地方：渡口、祠堂、雷泽。每一处都亮着灯，该在的人一个不少。",
            "@dream_eclipse=水影 水里的声音谁都像，又谁都不像：「逍遥，把剑放下。在我这里，没有人淹死，也没有人生病。」",
            "你腕上的寻路铃轻轻响了一声。",
        ],
        prompt: "水面离你的鞋尖只剩一寸，你——",
        options: &[
            StoryOption {
                label: "摇响寻路铃，等身边的人应你。",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "@linger 身后立刻有另一枚铃应了。灵儿把你往回拉了一步：「我在这儿。」月衡和南瑶也靠过来，谁也不往水里看。",
                        "水里的灯一盏盏灭了。它还没有学会铃声。",
                    ],
                    effect: Effect::Bundle(&[Effect::HealPct(30), Effect::RestoreMpPct(30)]),
                    daoxin: 0,
                    qingyuan: 3,
                },
            },
            StoryOption {
                label: "拔剑指住水面：「浅滩上喊我的，也是你。」",
                cost: Cost::Free,
                outcome: Outcome {
                    lines: &[
                        "水面晃了晃。那些灯一齐转了过来，像许多只眼睛。",
                        "你横剑站在水边，等她们三个都走过去，才收剑跟上。",
                    ],
                    effect: Effect::Bundle(&[Effect::GainAtk(2), Effect::RestoreMpPct(30)]),
                    daoxin: 3,
                    qingyuan: 0,
                },
            },
        ],
    },
];

// Additional story scenes follow each chapter opening in authored order.
// Randomness belongs to encounters, never to causal main-story sequencing.

const SCENE_SHOAL: StoryScene = StoryScene {
    title: "浅汀留鞋",
    lines: &[
        "亮灯的正是药船，搁在沙上，药箱一只没少。船边整整齐齐摆着六双草鞋，鞋尖都朝着水。人是自己脱了鞋，一步步走进月光里的。",
        "@linger 鞋底沾着细碎的晶尘。灵儿捻起一点：「是洞天里的月光晶，被水冲出来的。有东西把它撒成一条路，引人往里走。」",
        "@aunt=水面上的声音 话音未落，水面上传来婶婶的声音：「逍遥，水不凉，过来呀。」灵儿的手立刻攥住了你的袖子。",
    ],
    prompt: "婶婶从来只会喊你离水远些。那声音又唤了一遍，你——",
    options: &[
        StoryOption {
            label: "摇响寻路铃，把还听得见的人先叫回来。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "铃声贴着水面传出去。过了很久，礁石后有人哑着嗓子应了一声，是个抱着断桨的小船工。",
                    "你们把他背上岸。他说其余五个全进了洞，走的时候都在笑。灵儿用他剩下的药替你们理顺了气血。",
                ],
                effect: Effect::HealPct(25),
                daoxin: 0,
                qingyuan: 2,
            },
        },
        StoryOption {
            label: "捂住耳朵，顺着晶尘去找那声音的源头。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "你数着步子往前走，到第三块月晶前，婶婶的声音忽然断了。晶石背面贴着一片漆黑的鳞。",
                    "你用剑尖把它挑进水里。礁石后缩着个小船工，耳朵里塞着草团，说其余五个都笑着进了洞。你照样掐了两团草，揣进怀里。",
                ],
                effect: Effect::GainDef(2),
                daoxin: 2,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_VOW: StoryScene = StoryScene {
    title: "洞天灵誓",
    lines: &[
        "石台上的灵阵只剩一线光。五个船工睡在台边，呼吸轻得几乎听不见。光暗一分，他们的气就弱一分。",
        "@linger 灵儿把掌心按上阵纹，光却没有变亮。她读着石台边的刻字：「此阵不认修为，只认真话。守阵的人，要在这里许一个做得到的诺。」",
        "@linger 她想了想，先开了口：「我想把他们一个不少地送回家。」光亮了一分。她转头看着你，等你说下去。",
    ],
    prompt: "你把手也按了上去——",
    options: &[
        StoryOption {
            label: "「我送你们到家，也送你到家。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "@linger 灵阵嗡地一声亮起来，连洞顶的水珠都泛着光。灵儿低头去看阵纹，看了好一会儿才说：「记住了，不许赖。」",
                    "@villager_m=年长的船工 船工们一个接一个醒来。最年长的那位把贴身藏着的一瓶灵药塞给你，又把人数了两遍：「还差三个。他们不肯睡，被拖到底下去了。」",
                ],
                effect: Effect::GainPotions(1),
                daoxin: 0,
                qingyuan: 2,
            },
        },
        StoryOption {
            label: "「不查清是谁把他们引来的，我不收剑。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "阵光顺着你的手臂爬上剑身，稳稳地停在剑锋上。石壁深处有什么东西退了回去。",
                    "船工们醒来时，你还站在阵前。灵儿说，方才那道光一次都没有晃过。",
                    "@villager_m=年长的船工 最年长的那位把人数了两遍：「还差三个。他们不肯睡，被拖到底下去了。」",
                ],
                effect: Effect::GainAtk(2),
                daoxin: 2,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_STAIR: StoryScene = StoryScene {
    title: "半枚足印",
    lines: &[
        "暗阶贴着湿石壁往下，每一级都留着半枚足印，只有脚尖，没有脚跟。",
        "@linger 灵儿蹲下来看：「他是被拎着走的，脚跟一直没沾地。这一路都在拿脚尖勾石阶，想停下来。」",
        "足印到供台前就断了，旁边刻着三道歪歪的划痕。还没找到的，正好是三个人。石阶底下哗啦一响，有东西上了岸。",
    ],
    prompt: "湿漉漉的脚步一级一级近了，你——",
    options: &[
        StoryOption {
            label: "陪她绕到供台后面，先把人找出来。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "供台后头有道石缝，里面早挤着三个人，用一截缆绳把彼此捆在一起。你们刚藏进去，那脚步就在供台前停了停，又慢慢下去了。",
                    "@villager_m=船工 「不敢睡。谁一睡着，就会自己站起来往水里走，替它搬桶。一桶一桶的黑水，全装上了漕船。」",
                    "@linger 灵儿一边解绳子一边掉眼泪：「找齐了，一个不少。」你只管盯着外头的水，装作没有看见。",
                    "有一个摸出半壶药酒，说是船上剩下的最后一点好东西，非要你先喝。",
                ],
                effect: Effect::HealPct(25),
                daoxin: 0,
                qingyuan: 2,
            },
        },
        StoryOption {
            label: "让她去找人，你守住阶口。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "那东西扑上来两回，两回都被你逼下石阶。第三回它没有露面，只在你背后用灵儿的声音喊疼。你没有回头，直到听见铃响。",
                    "@linger 灵儿从供台后的石缝里领出三个船工，三个人还捆在同一截缆绳上：「找齐了，一个不少。」",
                    "@villager_m=船工 「不敢解。谁一睡着，就会自己站起来往水里走，替它搬桶。一桶一桶的黑水，全装上了漕船。」",
                    "灵儿见你的袖子碎成了条，没说话，拿解下来的缆绳替你把小臂一圈圈缠结实了。",
                ],
                effect: Effect::GainDef(2),
                daoxin: 2,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_WELL: StoryScene = StoryScene {
    title: "井绳未动",
    lines: &[
        "白河旧井边，老村正独自坐着，面前摆着一本名册。井绳是干的，村里已经七天没有人敢打水了。",
        "@plague_elder=老村正 「上月来了个穿官靴的人，抱着一只贴着镇水符的木匣，说沉进井里，水就清了。是我点的头。」他一页页翻着名册，「这上头划掉的，都是信我的人。」",
        "他把名册推给你，慢慢站起来，眼睛却一直看着井口。灵儿不动声色地挪了一步，站到了他与井之间。",
    ],
    prompt: "你接过名册——",
    options: &[
        StoryOption {
            label: "扶他坐下：「活着的人，还等着你带他们喝上干净水。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "老人捂着脸哭了很久。哭完他找来一卷旧图，井下有几条水脉，哪一条通向哪里，他记得清清楚楚。",
                    "灵儿照着图辨出了瘴气的来路，又教你照水脉的走法运气，一口气比从前长了一截。临走时老人提起笔，在名册上写下今天的日子。这一天，一个名字也没有划掉。",
                ],
                effect: Effect::GainMaxMp(8),
                daoxin: 0,
                qingyuan: 2,
            },
        },
        StoryOption {
            label: "留下三十文买药，请他把那人的样貌与符样都写下来。",
            cost: Cost::Gold(30),
            outcome: Outcome {
                lines: &[
                    "@plague_elder=老村正 他写得很慢，写完按上手印：「拿去京城。要问罪，连我一起问。」",
                    "@plague_elder=老村正 他又提起身边那盏引魂灯：「这几天夜里都是它陪着我。你们要去的地方更黑，带上吧。」",
                ],
                effect: Effect::Relic(Relic::SoulLantern),
                daoxin: 2,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_GALLERY: StoryScene = StoryScene {
    title: "镜中同行",
    lines: &[
        "月衡闪身进了库房，片刻后夹着一本账册出来，朝你们点了点头，一句话也没说。",
        "门边靠着几面没上架的铜镜。最外头那面里，也有一个月衡，正用拳头一下一下捶着镜面，听不见声音。",
        "@linger 灵儿拉住你：「先别过去。站在外头的，不一定就是真的。」",
    ],
    prompt: "两个月衡都看着你。你——",
    options: &[
        StoryOption {
            label: "问她一件只有你们知道的事。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "@hero 「白河村外，你拦下我们，头一句说的是什么？」",
                    "@yueheng 镜里的那个停了手，嘴唇动了动。你认得那口型：「站住，药呢？」",
                    "站在你面前的那个还在笑。你反手一剑，她散成一地碎光，账册落在地上。",
                    "@yueheng 月衡从镜子里跌出来，先抢过账册揣进怀里，再把灵药分了你一半：「下回我要是答不上来，你就动手，别犹豫。」",
                ],
                effect: Effect::GainPotions(1),
                daoxin: 0,
                qingyuan: 2,
            },
        },
        StoryOption {
            label: "不问。看她的衣襟往哪边掩。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "活人的衣襟往右掩，死人的才往左。站在你面前的这个月衡，掩反了。你的剑先到了，她散成一地碎光，只剩账册落在地上。",
                    "@yueheng 月衡从镜子里跨出来，拾起账册，先低头理了理自己的衣襟：「往左掩？呸，晦气。」",
                ],
                effect: Effect::GainAtk(2),
                daoxin: 2,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_LANTERNS: StoryScene = StoryScene {
    title: "渡岸祈灯",
    lines: &[
        "水边点着一片小河灯，都是替没回来的船工放的。草席边有个小女孩，灯纸折了拆、拆了折，怎么也立不住。",
        "@lantern_girl=小女孩 「娘在屋里哭，我不吵她。」她把揉皱的灯纸抹平，「爷爷在苏州渡口守着爹的灯。我也折一盏，爹就认得回家的路了。」",
        "@linger 灵儿挨着她坐下，三两下折出一片花瓣，抬头看你：「缺一双手。」",
    ],
    prompt: "灯纸只剩最后两张，你——",
    options: &[
        StoryOption {
            label: "坐下来一起折，把两盏灯并排放进水里。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "两盏灯挨着漂出去，绕过那条半沉的船，一直漂到看不见的地方，也没有分开。",
                    "@lantern_girl=小女孩 小女孩看着灯走远，掰下半块米糕给你们：「灯挨着灯，人就不会走散。」",
                ],
                effect: Effect::HealPct(20),
                daoxin: 0,
                qingyuan: 2,
            },
        },
        StoryOption {
            label: "单放一盏不写名字的灯，祭水里回不来的人。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "灯上没写字。它漂过那条半沉的船，晃了晃，没有灭。",
                    "小女孩折好了给爹的那盏，端端正正摆在最前头。你把剑横在膝上，替她守着水边。",
                ],
                effect: Effect::GainMaxHp(10),
                daoxin: 2,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_PALACE: StoryScene = StoryScene {
    title: "夜市问帖",
    lines: &[
        "码头上的船工都看灯去了，只剩一个运货人守着半车坛子。月衡把从白河带来的那道镇水符递到他眼前，他手一抖，赶紧把一张货帖塞进袖口。",
        "@yueheng 「这道符，是从疫井底下找来的。符上的印，你的货帖上也有。」",
        "@villager_m=运货人 「我只管搬，坛子里装什么，从来不许问。」他往灯市那头瞟了一眼，声音压得更低，「问过的那个，第二天回来，连自己媳妇都不认得了。」",
    ],
    prompt: "他攥紧袖口，脚已经往船边挪。你——",
    options: &[
        StoryOption {
            label: "「你的名字，我们一个字也不提。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "@villager_m=运货人 他站了半晌，把货帖抽出来塞给你：「货是替京城尚书府运的，账都记在他家库房里。夜里去，走侧门。」",
                    "@villager_m=运货人 「这个也带上。」他从怀里摸出一面阴阳镜，「是多问了一句的那个留给我的。他说揣着它，邪气不敢近身。那天他偏偏没带。」",
                ],
                effect: Effect::Relic(Relic::YinYangMirror),
                daoxin: 0,
                qingyuan: 2,
            },
        },
        StoryOption {
            label: "「不用你开口。账册收在哪儿，画给我看。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "他蹲下来，把货帖翻个面，用指甲划出一扇侧门、一道长廊、一间库房。正面写着收货的人家：京城尚书府。他往你手里一推，像推开一块烧红的炭。",
                    "@yueheng 月衡看过那几道划痕，把一卷御剑心诀拍进你怀里：「进京这一路，你把它背熟。真到了里头，我未必顾得上你。」",
                ],
                effect: Effect::Relic(Relic::SwordSutra),
                daoxin: 2,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_BONFIRE: StoryScene = StoryScene {
    title: "篝火共舞",
    lines: &[
        "篝火烧得比人还高，鼓楼里的鼓一声赶着一声。祭司迎上来，先看南瑶，再看你们。",
        "@tribal_woman=祭司 「鼓不停，山里的东西就不敢近火。先跳一支。」她把酒碗塞进你手里，「在火前跳过舞的人，我不对他说谎。」",
        "灵儿已经被拉进火光里，笑着朝你伸出手。南瑶站在长鼓边上，鼓槌就在手边，她没有拿。",
    ],
    prompt: "鼓点催了三巡，你——",
    options: &[
        StoryOption {
            label: "踏进火光，握住那只手。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "你舞得笨拙，她笑得直不起腰。火星往天上飞，像一场倒着下的雨。",
                    "@tribal_woman=祭司 一支舞跳完，祭司望向南瑶：「十三年前来了个穿官靴的，要借雷麟的雷去赶黑水，说好三年就还。点头的是我师父，印是从你爹手里要走的。」",
                    "@tribal_woman=祭司 「后来雷收不住，劈死了人。印是谁的，就算在谁头上。你爹一句也没争，自己上了坡顶，去守那道锁。」",
                    "@yueheng 「又是官靴。」林月衡按住剑，「白河那口井，也是这么来的。」",
                    "@nanyao 南瑶拿起鼓槌，在长鼓上重重敲了一声：「走，上祭台。」",
                ],
                effect: Effect::HealPct(30),
                daoxin: 0,
                qingyuan: 3,
            },
        },
        StoryOption {
            label: "静坐火外，以剑击节为她伴奏。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "剑鸣与鼓点相和，火光里的身影旋得更轻快了。",
                    "@tribal_woman=祭司 祭司看看你，又看看剑：「也算跳过了。」",
                    "@tribal_woman=祭司 她转向南瑶：「十三年前来了个穿官靴的，要借雷麟的雷去赶黑水，说好三年就还。点头的是我师父，印是从你爹手里要走的。」",
                    "@tribal_woman=祭司 「后来雷收不住，劈死了人。印是谁的，就算在谁头上。你爹一句也没争，自己上了坡顶，去守那道锁。」",
                    "@yueheng 「又是官靴。」林月衡按住剑，「白河那口井，也是这么来的。」",
                    "@nanyao 南瑶拿起鼓槌，在长鼓上重重敲了一声：「走，上祭台。」",
                ],
                effect: Effect::GainAtk(2),
                daoxin: 2,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_DRUM_OATH: StoryScene = StoryScene {
    title: "守鼓旧债",
    lines: &[
        "祭台后的石壁上刻着历代守鼓人，戴着牛角冠，有的击鼓，有的吹芦笙。最末一个被人凿掉了，只剩他手边那面鼓还亮着。",
        "@nanyao 南瑶用指腹慢慢描过凿痕：「他们凿掉了我爹。没有人敢凿那面鼓。」",
        "@nanyao 远处雷声压下来。她没有回头：「旧债落到我手里，你说该认，还是该断？」",
    ],
    prompt: "你把手按在那面鼓上——",
    options: &[
        StoryOption {
            label: "「认。不过不是你一个人还，是我们四个。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "南瑶终于转身，把一截褪色鼓绳系在你的剑穗旁。",
                    "雷滚到头顶，响了很久，没有落下来。",
                ],
                effect: Effect::GainMaxMp(8),
                daoxin: 0,
                qingyuan: 3,
            },
        },
        StoryOption {
            label: "「断。断之前，先把他刻回去。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "你把剑尖抵在凿痕上，她说一句，你刻一笔：眉毛粗，抿着嘴，不爱笑。石粉和着雨水，从她指缝里流下去。",
                    "@nanyao 刻完最后一笔，南瑶在那面鼓上轻轻敲了一下：「爹，鼓我接着了。」",
                ],
                effect: Effect::GainDef(2),
                daoxin: 3,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_CORRIDOR: StoryScene = StoryScene {
    title: "旧梦回廊",
    lines: &[
        "水帘里映着你和灵儿初见的那一夜：客栈的后院，跪在雨里的少女，她递过来的寻路铃。连雨声都是那时候的。",
        "@linger=梦中的灵儿 帘子那边的灵儿抬起头，朝你招手：「这次，别走那么快。」",
        "水帘中间开着两扇门。左边透出暖红的光，写着「留」；右边一片白光，写着「行」。",
    ],
    prompt: "你伸手去推——",
    options: &[
        StoryOption {
            label: "「行」。她人就在你身后，用不着跟影子道别。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "你从水帘前走过去。那句「别走那么快」又响了一遍，声音小了许多。",
                    "真正的灵儿跟在后面，故意把脚步踩得很响，好让你听见。你握剑的手稳了下来。",
                ],
                effect: Effect::GainAtk(2),
                daoxin: 3,
                qingyuan: 0,
            },
        },
        StoryOption {
            label: "「留」。就一会儿，把那一夜的雨听完。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "雨下得很慢。她替船工扎好布条，把手在裙边擦了擦，又蹲下去，把淋湿的药一包包摊开。这些小事，你差点都忘了。",
                    "出来时，真正的灵儿等在廊下，也不问，只扯住了你的袖子。",
                ],
                effect: Effect::HealPct(35),
                daoxin: 0,
                qingyuan: 3,
            },
        },
    ],
};

const SCENE_DREAM_INN: StoryScene = StoryScene {
    title: "客栈热面",
    lines: &[
        "回梦客栈的灶火正旺。婶婶端着一碗面走到院里，好像你只是出门打了一壶酒。",
        "@aunt 她把碗往你手里一塞：「臭小子，走那么久，还知道回来？趁热吃。」",
        "姜丝切得细细的，热气扑了一脸。院外的河平得像一面镜子，一点水声也没有。",
    ],
    prompt: "你端着那碗面——",
    options: &[
        StoryOption {
            label: "在台阶上坐下，把面吃完。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "面底下卧着两个蛋。婶婶站在旁边数落你，从七岁那年打翻酱缸，一直数到今天。",
                    "你把空碗递过去，说，我会回来的。她伸手来接，手指却从碗边穿了过去。",
                ],
                effect: Effect::HealPct(30),
                daoxin: 0,
                qingyuan: 3,
            },
        },
        StoryOption {
            label: "把面递回去：「给我留着。等路走完，我自己回来吃。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "@aunt 婶婶瞪了你一眼，拿碟子把碗扣上：「谁稀罕给你留。」",
                    "你走出好几步才发觉，手里还攥着那双筷子。",
                ],
                effect: Effect::GainMaxHp(10),
                daoxin: 3,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_WISH_LAMPS: StoryScene = StoryScene {
    title: "万灯记人",
    lines: &[
        "铜灯树下摆满了小灯。你一走近，灯里就有人说话：老船夫问渡口那盏灯还亮不亮，白河的孩子问雨停了没有。",
        "@linger 灵儿蹲下去听了听：「他们人都在外头，好好的。是水把他们说过的话存了下来。」",
        "@dream_eclipse=水影 最边上一盏没有火苗的灯也开了口：「你一路替别人走，替别人拔剑。没有他们，你还剩什么？」",
    ],
    prompt: "满地的灯都静下来等你，你——",
    options: &[
        StoryOption {
            label: "坐下来，把他们的话一句句听完。",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "有谢你的，有骂你多管闲事的，还有问你吃了没有的。听到最后，你倒笑了。",
                    "@linger 灵儿把省下来的两瓶药塞给你：「走吧。这些话，让他们当面跟你说去。」",
                ],
                effect: Effect::GainPotions(2),
                daoxin: 0,
                qingyuan: 3,
            },
        },
        StoryOption {
            label: "「剩一把剑。够关你的门了。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "那盏灯哑了。你从它旁边走过去，满地的火苗都往两边让了让。",
                    "@yueheng 月衡跟上来，低声说了一句：「痛快。」",
                ],
                effect: Effect::GainDef(2),
                daoxin: 3,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_SPIRIT_ALTAR: StoryScene = StoryScene {
    title: "灵台共守",
    lines: &[
        "女娲像隔着灵台，正对着阵纹灭掉的那一段。",
        "@linger 灵儿从火堆边的石碑那里转回来：「碑上说，拿一个人的血把缺口填满，水门就能关。可有一行字，给磨平了。」",
        "@nanyao 南瑶哼了一声：「水磨掉的。它巴不得来的只有一个人。」",
    ],
    prompt: "水门总得关上。灵儿把袖子卷了起来，你——",
    options: &[
        StoryOption {
            label: "按住她的手：「要守一起守。不拿你一个人去换。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "四个人的手都按在女娲像的石座上。光顺着阵纹淌过去，一直淌到缺口边上才停。",
                    "@linger 灵儿看着自己干干净净的手腕：「它认我们了。可还差一根线，把四个人连起来。」",
                ],
                effect: Effect::GainMaxMp(10),
                daoxin: 0,
                qingyuan: 3,
            },
        },
        StoryOption {
            label: "退开一步：「你来定。你定了，我替你守着退路。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "@linger 灵儿看了你很久，把袖子放了下来：「它给的这条路，我不走。」",
                    "她用指尖的光去补那道缺口，补到最后还差一笔。那一笔是一根线，要四个人牵着。",
                ],
                effect: Effect::GainAtk(2),
                daoxin: 3,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_SWORD_MIRROR: StoryScene = StoryScene {
    title: "断镜并肩",
    lines: &[
        "石门还开着半扇，旁边的断镜里，门却已经关死了。门外只剩林月衡一个人。",
        "@yueheng 她看见自己的倒影，淡淡道：「镜子说总得留一个人断后。它倒很懂我。」",
        "脚下一震，石门又合上了三寸。",
    ],
    prompt: "林月衡抬剑走向石门，你——",
    options: &[
        StoryOption {
            label: "和她一起出剑，斩在镜子上：「断后也没说只准一个人。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "两剑落在镜心，又添了两道裂纹。碎片里照出来的，是四个人。",
                    "@yueheng 林月衡收剑时笑了一声：「这次算你抢了我的差事。」",
                ],
                effect: Effect::HealPct(35),
                daoxin: 0,
                qingyuan: 3,
            },
        },
        StoryOption {
            label: "把她推到前面去：「你带她们走，今天我断后。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "@yueheng 林月衡拿剑鞘重重敲了一下你的肩：「别逞强。门关上了，我可推不开。」",
                    "镜子里，守在门外的人换成了你。你冲他点了点头。",
                ],
                effect: Effect::GainDef(3),
                daoxin: 3,
                qingyuan: 0,
            },
        },
    ],
};

const SCENE_LAST_BELL: StoryScene = StoryScene {
    title: "终门铃誓",
    lines: &[
        "天蛇祭阶走到头，门里的水影模仿寻路铃连响三声，一声比一声像。它到底还是学会了。",
        "你和灵儿一起摇铃。两枚真铃一呼一应，门边的铜钟也跟着嗡嗡地响。",
        "@linger 铃声停了，灵儿还攥着铃，只问了一句：「进去以后，还一起回来吗？」",
    ],
    prompt: "白光照在四个人脸上，你——",
    options: &[
        StoryOption {
            label: "伸出手：「一个都不少。回来再听婶婶骂我。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "四只手叠到一起，腕上的红绳也挨着。南瑶嫌你手心全是汗，却没有先松开。",
                    "门里忽然静了。铃声它学得会，这个它学不会。",
                ],
                effect: Effect::HealPct(40),
                daoxin: 0,
                qingyuan: 3,
            },
        },
        StoryOption {
            label: "拔剑：「不许愿。进去，关门，出来。」",
            cost: Cost::Free,
            outcome: Outcome {
                lines: &[
                    "林月衡第一个点头，南瑶敲响半声战鼓，灵儿把铃重新系紧。",
                    "你说完了，门里静了半晌。那假铃没有再响第四声。",
                ],
                effect: Effect::GainAtk(3),
                daoxin: 3,
                qingyuan: 0,
            },
        },
    ],
};

/// Extra 「缘」 scenes in chronological order after the primary scene.
pub const STORY_EXTRA: [&[StoryScene]; 7] = [
    &[SCENE_SHOAL, SCENE_VOW],
    &[SCENE_STAIR],
    &[SCENE_LANTERNS],
    &[SCENE_WELL],
    &[SCENE_GALLERY],
    &[SCENE_BONFIRE, SCENE_DRUM_OATH],
    &[
        SCENE_CORRIDOR,
        SCENE_SPIRIT_ALTAR,
        SCENE_WISH_LAMPS,
        SCENE_DREAM_INN,
        SCENE_SWORD_MIRROR,
        SCENE_LAST_BELL,
    ],
];

/// Number of story scenes available to a chapter's 「缘」 node.
pub fn story_count(chapter: usize) -> usize {
    let chapter = chapter.min(STORY_EXTRA.len() - 1);
    1 + STORY_EXTRA[chapter].len()
}

/// Roll index 0 → the primary scene, 1.. → extras.
pub fn pick_story(chapter: usize, roll: usize) -> &'static StoryScene {
    let chapter = chapter.min(STORY_EXTRA.len() - 1);
    if roll == 0 {
        &STORY_SCENES[chapter]
    } else {
        &STORY_EXTRA[chapter][(roll - 1).min(STORY_EXTRA[chapter].len() - 1)]
    }
}

// ---------------------------------------------------------------------------
// Random events (「遇」 nodes) — drawn from this pool with the run RNG
// ---------------------------------------------------------------------------

pub const EVENTS: [RandomEvent; 29] = [
    RandomEvent {
        title: "山间酒肆",
        lines: &[
            "@fox_spirit=老板娘 半山腰竟有一间酒肆，老板娘笑吟吟地招呼：「客官，来碗醉仙酿？」",
            "酒香醇厚，可这荒山野岭的酒肆，总透着几分古怪。",
        ],
        options: &[
            EventOption {
                label: "豪饮三碗",
                cost: Cost::Gold(30),
                chance: 0.65,
                success: Outcome {
                    lines: &["@fox_spirit=老板娘 酒入愁肠，百脉俱畅！老板娘还多送了你一坛。"],
                    effect: Effect::HealPct(40),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["酒里有蒙汗药！你挣扎着逃出，酒肆化作一缕青烟。"],
                    effect: Effect::DamagePct(15),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "只讨碗水，道谢离开",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@fox_spirit=老板娘 老板娘眼中闪过一丝赞许：「小郎君心定，送你一句：前路莫贪。」",
                    ],
                    effect: Effect::None,
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "断镜里的人",
        lines: &[
            "石门旁立着一面断镜，裂成许多片。每一片里都有一个你：有的还端着盘子，有的头发已经白了。",
            "最底下那一片里的你背对着你，正在练剑。",
        ],
        options: &[
            EventOption {
                label: "照着他的样子，学那一剑",
                cost: Cost::Free,
                chance: 0.6,
                success: Outcome {
                    lines: &["你跟着他慢慢比画。他把那一剑又使了一次，好让你看清。"],
                    effect: Effect::GainAtk(3),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["你跟得太急。他猛地转过身来，剑尖从镜子里探出，挑破了你的虎口。"],
                    effect: Effect::DamagePct(20),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "不照镜子，蹲下去看看那些小灯",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &["灯座底下压着一瓶药，瓶口的布条扎得很紧。不知是谁留给后来人的。"],
                    effect: Effect::GainPotions(1),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "落难货郎",
        lines: &[
            "沙地上拖着一道湿印，从水边一直拖到晒鱼架前。架子底下散着几只布包，没有人去捡。",
            "@villager_m=落难货郎 「别、别靠水站！」他往后缩了一步，一只手死死按着怀里的小木匣，「货没了不打紧，这里头是给闺女的嫁妆……」",
        ],
        options: &[
            EventOption {
                label: "敲开一户亮灯的人家，托他们收留一晚",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "门开了条缝，又赶紧开大，把人让了进去。他回身塞给你一串铜钱，门闩一落，才听见他在里头长长出了一口气。",
                    ],
                    effect: Effect::GainGold(60),
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: None,
            },
            EventOption {
                label: "买下他剩下的灵药",
                cost: Cost::Gold(25),
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@villager_m=落难货郎 「厚道人！」他把布包底翻了个遍，两瓶灵药都塞给了你，「泡过水的是塞子，药没事。」",
                    ],
                    effect: Effect::GainPotions(2),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "古镜残光",
        lines: &[
            "满廊的镜子都照得出你，只有地上这面碎镜照不出。裂纹后头站着个白发道人，正隔着铜面，慢慢朝你伸出一只手掌。",
            "他掌心盖着一方朱印，和镇水符上的一模一样。",
        ],
        options: &[
            EventOption {
                label: "以掌相抵，接他一式",
                cost: Cost::Free,
                chance: 0.55,
                success: Outcome {
                    lines: &[
                        "掌心一热，你连退三步才站稳。低头看，自己手上也多了一方朱印，片刻便淡了，筋骨却结实了几分。",
                    ],
                    effect: Effect::GainMaxHp(14),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["掌力重得像整面墙压过来。你倒飞出去，后背撞上石地，半天没喘过气。"],
                    effect: Effect::DamagePct(25),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "整衣，朝镜中人一拜",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "道人怔了怔，像是许久没有人朝他行过礼。一缕清气没入你眉心，他又说了句什么，隔着镜子，听不见。",
                    ],
                    effect: Effect::GainMaxMp(8),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "没人看的摊子",
        lines: &[
            "离告示牌几步远，地上铺着一块布，摆满了看不出用处的旧货。摊前没有人，只有一口木箱搁在布角。",
            "@tanuki=狸猫摊主 你刚弯下腰，箱盖顶起一条缝，露出一顶草帽、半张毛脸。一只爪子伸出来，按住一件蒙布的东西：「五十文。不问来路。」",
        ],
        options: &[
            EventOption {
                label: "掏钱赌一把",
                cost: Cost::Gold(50),
                chance: 0.5,
                success: Outcome {
                    lines: &["@tanuki=狸猫摊主 揭开布——竟真是件法宝！狸猫嘟囔：「亏本了亏本了……」"],
                    effect: Effect::RandomRelic,
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["布底下是半块砖，砖上还画着一道符。再去掀那口木箱，里头已经空了。"],
                    effect: Effect::None,
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "拈起一颗「夜明珠」，对着灯看",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@tanuki=狸猫摊主 灯下一照，是颗风干的鱼眼睛。狸猫讪讪地把它拢到一边，数给你三十文：「验货的工钱。别嚷，砸我招牌。」",
                    ],
                    effect: Effect::GainGold(30),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "溺水的萤火",
        lines: &[
            "芦苇边的浅水里，一点萤光正往下沉。是只萤灯小妖，翅膀湿透了，扑腾一下，又暗一分。",
        ],
        options: &[
            EventOption {
                label: "下水捞它",
                cost: Cost::Free,
                chance: 0.75,
                success: Outcome {
                    lines: &["小妖抖干翅膀，绕着你转了三圈，把一粒暖融融的光种埋进你掌心。"],
                    effect: Effect::GainMaxHp(10),
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: Some(Outcome {
                    lines: &[
                        "水比看上去深。你呛了好几口才把它托上岸。小妖贴了贴你的脸，一声不响。",
                    ],
                    effect: Effect::DamagePct(10),
                    daoxin: 0,
                    qingyuan: 1,
                }),
            },
            EventOption {
                label: "把剑鞘伸过去",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "小妖攀着剑鞘爬上岸，趴在你手背上歇了口气。那点萤光是暖的，顺着胳膊一直走到心口。",
                    ],
                    effect: Effect::HealPct(15),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "无名棋局",
        lines: &[
            "山亭石桌上摆着一盘残棋，对面坐着个看不清面目的白衣人。",
            "@final_oracle=白衣人 「试棋先付四十文。能破此局，我传你一手剑招；破不了，也没有退钱的规矩。」",
        ],
        options: &[
            EventOption {
                label: "落子",
                cost: Cost::Gold(40),
                chance: 0.5,
                success: Outcome {
                    lines: &[
                        "@final_oracle=白衣人 你一子破局！白衣人抚掌：「妙。」指尖点上你的剑脊。",
                    ],
                    effect: Effect::GainAtk(2),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["三手之后满盘皆输。白衣人笑着收走了你的钱袋子一角。"],
                    effect: Effect::None,
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "掀不动这浑水，绕亭而过",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &["@final_oracle=白衣人 身后传来一声轻笑：「知进退，也算一种棋力。」"],
                    effect: Effect::GainDef(1),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "佛前香火",
        lines: &[
            "玉佛座前的石印裂成几瓣，缝里透着绿光。最长的一道直指山下，山下是黑水镇。",
            "佛座边上却干干净净，三只铜盏擦得发亮，底下压着一张字条：「添香一炷，护你一程。」",
        ],
        options: &[
            EventOption {
                label: "添二十文香火钱，点一炷香",
                cost: Cost::Gold(20),
                chance: 1.0,
                success: Outcome {
                    lines: &["香烟笔直升起。夜里赶路，你总觉得脚下的石子都被人悄悄捡走了。"],
                    effect: Effect::GainDef(2),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
            EventOption {
                label: "翻找铜盏底下的香火钱",
                cost: Cost::Free,
                chance: 0.4,
                success: Outcome {
                    lines: &["盏底果然压着一串前人留下的香火钱。你揣进怀里，总觉得玉佛在看你。"],
                    effect: Effect::GainGold(70),
                    daoxin: -1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["绿火忽地从印缝里窜出来，燎着了你的袖子。你往后一退，铜盏滚了一地。"],
                    effect: Effect::DamagePct(15),
                    daoxin: -1,
                    qingyuan: 0,
                }),
            },
        ],
    },
    RandomEvent {
        title: "灵泉眼",
        lines: &[
            "石碑旁有一口圆石盆，盆里的水半明半暗，像盛着半个月亮，闻着有淡淡的药香。",
            "碑上刻着八个字：「一人一瓢，多取者噬。」",
        ],
        options: &[
            EventOption {
                label: "依言取一瓢饮",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &["泉水一入喉，伤口就痒起来，是在长肉。"],
                    effect: Effect::HealPct(35),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
            EventOption {
                label: "灌满所有水囊",
                cost: Cost::Free,
                chance: 0.45,
                success: Outcome {
                    lines: &["水面晃了晃，没有发作。两只水囊沉甸甸的，够当两瓶灵药用。"],
                    effect: Effect::GainPotions(2),
                    daoxin: -1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["囊里的水忽然黑了，冒出一股冷雾，咬得你两手生疼。你丢下水囊就退。"],
                    effect: Effect::DamagePct(20),
                    daoxin: -1,
                    qingyuan: 0,
                }),
            },
        ],
    },
    RandomEvent {
        title: "煮不热的汤",
        lines: &[
            "镖车翻在桥头，箭插了一地。老镖头守着车，眼睛却盯着那堆火。",
            "@escort 「怪事。柴添了三回，汤还是凉的。」他用下巴指了指桥，「你们也往南？桥上有人放冷箭，我的镖就折在这儿。」",
        ],
        options: &[
            EventOption {
                label: "「我去看看箭从哪儿来。」",
                cost: Cost::Free,
                chance: 0.55,
                success: Outcome {
                    lines: &[
                        "石缝里塞着一张弩和一袋钱，放箭的人早不见了。袋口上贴着尚书府的封条。",
                    ],
                    effect: Effect::GainGold(80),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["你才踏上桥板，两支冷箭一前一后到了。前一支你躲开了。"],
                    effect: Effect::DamagePct(20),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "「我帮您把东西归拢归拢。」",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@escort 你把散在路边的包袱一件件拾回车旁。老镖头摸出一包金创药扔给你：「汤是喝不成了。这个管用。」",
                    ],
                    effect: Effect::HealPct(15),
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "老蛟说书",
        lines: &[
            "一圈木桩围着块白石碑，碑上贴着船家的渡符，边角被浪打湿了。你伸手去按，礁石边的水忽然往上一拱，一头老蛟把下巴搁上岸，背上还驮着半座塌亭子。",
            "@old_dragon 「按牢些，船家就指着它认路。」老蛟朝洞口努努嘴，「洞里那个小的，从前最爱替人推船。船家怕夜里撞着它，给它下巴上挂了盏灯。」",
            "@old_dragon 「后来岸上来了几双官靴，拿铁链拴住它，一船一船地喂，就喂成了这样。」它打了个哈欠，「想往下听，十文。不给也行，上来陪我兜一圈。」",
        ],
        options: &[
            EventOption {
                label: "付十文，坐下听它说完",
                cost: Cost::Gold(10),
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@old_dragon 老蛟说，那小的推完船就趴在船头讨糖糕，讨着了，还给它送半块来。说完好一会儿没出声，抖下一片老鳞给你：「贴在伤口上，管用。」",
                    ],
                    effect: Effect::HealPct(20),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
            EventOption {
                label: "跳上蛟背，陪它兜一圈",
                cost: Cost::Free,
                chance: 0.55,
                success: Outcome {
                    lines: &[
                        "@old_dragon 老蛟绕着礁石三沉三浮，把你甩回石碑边上，喝了声彩：「好胆色！赏！」一只泡得发硬的钱袋砸进你怀里。",
                    ],
                    effect: Effect::GainGold(55),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &[
                        "才绕过半圈，一个浪头就把你拍进江里，呛得七荤八素。老蛟笑得亭子直晃。",
                    ],
                    effect: Effect::DamagePct(15),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
        ],
    },
    RandomEvent {
        title: "山神庙求签",
        lines: &[
            "小小山神庙，签筒擦得锃亮。庙祝是个打瞌睡的老猴儿，尾巴卷着蒲扇。",
            "@old_monkey 「求签十文，灵不灵看缘分。」它眼也不睁地说。",
        ],
        options: &[
            EventOption {
                label: "诚心求一签",
                cost: Cost::Gold(10),
                chance: 0.6,
                success: Outcome {
                    lines: &[
                        "@old_monkey 上上签：「剑下留情，身后有灯。」老猴儿难得睁眼：「好签，沾点仙气去。」",
                    ],
                    effect: Effect::GainMaxMp(6),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &[
                        "@old_monkey 下下签：「前路见血。」老猴儿把十文钱退给你一半：「签凶，半价。」",
                    ],
                    effect: Effect::GainGold(5),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "不求签，给山神像掸掸灰",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@old_monkey 老猴儿的蒲扇停了停：「比求签的强。」它从供桌下摸出一枚野果丹递给你。",
                    ],
                    effect: Effect::GainPotions(1),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "「仙丹」贩子",
        lines: &[
            "@villager_m=仙丹小贩 桌边的小贩左右看看，神神秘秘地掀开一角布：「九转还魂丹！吃一粒，多活十年。三十文！」",
            "丹药红得发亮，香气扑鼻——香得有点像糖炒山楂。",
        ],
        options: &[
            EventOption {
                label: "将信将疑买一粒",
                cost: Cost::Gold(30),
                chance: 0.35,
                success: Outcome {
                    lines: &["竟真有药力！暖流走遍四肢百骸——虽然多半没有十年，三五天是有的。"],
                    effect: Effect::GainMaxHp(12),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["……就是糖炒山楂。还挺好吃。"],
                    effect: Effect::None,
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "拆穿他：「山楂就说山楂。」",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@villager_m=仙丹小贩 小贩讪讪一笑，当场改口：「祖传山楂丸，五文一串。」说完自己也乐了，硬塞给你两串。",
                    ],
                    effect: Effect::HealPct(10),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "迷路的书生",
        lines: &[
            "书生抱着一摞书在岔路口打转，已经把同一棵歪脖子树路过了四回。",
            "@scholar 「在下进京赶考……敢问侠士，哪条路向北？」他的干粮早吃完了。",
        ],
        options: &[
            EventOption {
                label: "分他干粮，送他一程",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &["书生千恩万谢，临别写了一幅字相赠：「侠之大者」。字真不错。"],
                    effect: Effect::None,
                    daoxin: 1,
                    qingyuan: 1,
                },
                failure: None,
            },
            EventOption {
                label: "指个方向，顺便请教兵法韬略",
                cost: Cost::Free,
                chance: 0.7,
                success: Outcome {
                    lines: &["书生眼睛一亮，就着树影讲了半个时辰的攻守之道，竟颇有见地。"],
                    effect: Effect::GainDef(2),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["书生讲得兴起，从孙子讲到棋谱，天黑了才放你走。"],
                    effect: Effect::None,
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
        ],
    },
    RandomEvent {
        title: "雨夜狐宅",
        lines: &[
            "@fox_spirit=狐妇人 暴雨夜，荒山里竟有座亮着灯的宅子。开门的妇人狐眼微挑：「借宿？」",
            "@fox_spirit=狐妇人 「饭菜管够，只一条规矩——天亮前，莫回头看厨房。」",
        ],
        options: &[
            EventOption {
                label: "守规矩，吃饱睡好",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &["一夜无梦。晨起宅子已化雾散去，你躺在干爽的草坡上，怀里多了个食盒。"],
                    effect: Effect::HealPct(30),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
            EventOption {
                label: "半夜偏要回头看一眼",
                cost: Cost::Free,
                chance: 0.5,
                success: Outcome {
                    lines: &[
                        "@fox_spirit=狐妇人 厨房里，九条雪白的尾巴正在颠勺。狐妇人叹气：「罢了，看都看了，搭把手。」",
                        "你帮忙烧了半夜火，学了一手药膳。",
                    ],
                    effect: Effect::GainMaxHp(10),
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: Some(Outcome {
                    lines: &[
                        "@fox_spirit=狐妇人 「说了莫回头。」宅子连人带床把你请了出去，暴雨浇了个透心凉。",
                    ],
                    effect: Effect::DamagePct(15),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
        ],
    },
    RandomEvent {
        title: "没点的灯",
        lines: &[
            "满地的小灯都亮着，只有最边上那盏还是黑的。这回你看清了，灯座上刻着三个字：李逍遥。",
            "灯油添得满满的，灯芯也是新剪的，好像就等着你来。",
        ],
        options: &[
            EventOption {
                label: "刺破手指，自己把它点上",
                cost: Cost::HealthPct(12),
                chance: 1.0,
                success: Outcome {
                    lines: &["血滴下去，灯芯自己燃了起来，火苗又细又直。剑在鞘里轻轻响了一声。"],
                    effect: Effect::GainAtk(2),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
            EventOption {
                label: "揣进怀里带走：「我的灯，不点在这儿。」",
                cost: Cost::Free,
                chance: 0.45,
                success: Outcome {
                    lines: &["灯贴着心口，过了一会儿，竟暖了起来。"],
                    effect: Effect::GainMaxHp(14),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["灯刚拿起来，满地的火苗就朝你扑来。你护着头滚出去，衣角还在冒烟。"],
                    effect: Effect::DamagePct(20),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
        ],
    },
    RandomEvent {
        title: "岩蜂酿蜜",
        lines: &[
            "峭壁上垂着一巢金红色的岩蜜，蜂群嗡鸣如雷，蜜香隔着十步都闻得到。",
            "崖下有蜂螫落的野兽白骨——但也有前人搭到一半的采蜜木架。",
        ],
        options: &[
            EventOption {
                label: "借木架攀上去取蜜",
                cost: Cost::Free,
                chance: 0.6,
                success: Outcome {
                    lines: &["得手！岩蜜入口，伤处的钝痛竟一点点化开了。"],
                    effect: Effect::HealPct(40),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["蜂群炸了窝！你抱头滚下木架，肿着半边脸落荒而逃。"],
                    effect: Effect::DamagePct(20),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "在崖下拾些落蜜便走",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &["石缝里的落蜜混着草屑，味道差些，胜在安稳。"],
                    effect: Effect::HealPct(15),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "影壁旁的轿子",
        lines: &[
            "影壁旁停着三顶轿子。火盆还烧着，桌上的茶还温，轿夫却一个都不见。离你最近的那顶，轿帘轻轻动了一下。",
        ],
        options: &[
            EventOption {
                label: "掀开轿帘",
                cost: Cost::Free,
                chance: 0.6,
                success: Outcome {
                    lines: &[
                        "里头坐着个穿官服的人，一动不动。你伸手去探鼻息，指尖碰到的却是冰凉的铜。那身官服，是穿在一面镜子上的。",
                        "给轿夫的赏钱，还压在靴子底下。",
                    ],
                    effect: Effect::GainGold(60),
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &[
                        "里头的人没有抬头，只从袖子里伸出一只手攥住你。那手冰得像刚从井里捞上来，你挣开时，腕上已是五道青印。",
                    ],
                    effect: Effect::DamagePct(15),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "先蹲下，看看帘子底下",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "帘下露着一双官靴，雪白的厚底上没有一点泥，像是一步路也没走过。你屏着气退开，记住了：往后见着穿官靴的，先看靴底。",
                    ],
                    effect: Effect::GainDef(1),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "古战场遗骸",
        lines: &[
            "荒草掩着一片古战场，断戟锈甲间，尚有几具无人收敛的骸骨。",
            "一柄断刀插在土里，刀柄上系着褪色的红绳——像是谁的定情之物。",
        ],
        options: &[
            EventOption {
                label: "收敛骸骨，立冢焚香",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "三座小冢立起时，荒草间的阴风忽然停了。",
                        "夜里你梦见一队卸甲的兵，朝你抱拳而去。",
                    ],
                    effect: Effect::GainDef(1),
                    daoxin: 2,
                    qingyuan: 0,
                },
                failure: None,
            },
            EventOption {
                label: "翻检遗物，寻些还能用的",
                cost: Cost::Free,
                chance: 0.65,
                success: Outcome {
                    lines: &[
                        "锈甲下压着一只未曾腐烂的军囊，里头是半袋军饷。",
                        "你把红绳断刀留在了原地。",
                    ],
                    effect: Effect::GainGold(65),
                    daoxin: -1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["指尖刚触到军囊，锈甲哗啦一声塌了，惊起满地磷火燎了你一下。"],
                    effect: Effect::DamagePct(10),
                    daoxin: -1,
                    qingyuan: 0,
                }),
            },
        ],
    },
    RandomEvent {
        title: "药船靠岸",
        lines: &[
            "@villager_m=船工 桌边站着个船工，衣裳是干的，正往碗里倒酒：「今天水路顺，药早早就送到了，人也一个没少。来，喝一碗！」",
            "你认得他。那一夜，灵儿就是在这院子里替他包的伤口。",
        ],
        options: &[
            EventOption {
                label: "接过碗，陪他喝一碗",
                cost: Cost::Free,
                chance: 0.6,
                success: Outcome {
                    lines: &[
                        "酒是热的。他说起船上那些人，谁刚娶了媳妇，谁又赌输了钱。你都记下了，好回去当面再问一遍。",
                    ],
                    effect: Effect::HealPct(25),
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: Some(Outcome {
                    lines: &[
                        "酒一入口是冰的，呛进喉咙的全是河水。等你咳完，钱袋松了口，铜钱滚到地上，一枚枚化成了水。",
                    ],
                    effect: Effect::LoseGold(25),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "指着院里：「那这串湿足迹，是谁踩的？」",
                cost: Cost::Free,
                chance: 0.6,
                success: Outcome {
                    lines: &[
                        "@villager_m=船工 他低头看了很久，把酒碗倒扣在桌上：「……是我的。那晚有个姑娘把我拖上了岸。」他摸出一瓶药来，「她给的，我没用完。」",
                    ],
                    effect: Effect::GainPotions(1),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &[
                        "他抬起头，还在笑，水却从袖口里淌了出来。你退开时，半边身子都是冰的。",
                    ],
                    effect: Effect::DamagePct(10),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
        ],
    },
    RandomEvent {
        title: "悬赏皇榜",
        lines: &[
            "告示牌上新贴了一张皇榜，浆糊还没干。上头写着：白河疫祸，皆河妖所为；斩得妖首者，按头计赏。",
            "@guard=守榜军士 「昨天有人提了个脑袋来领赏，说是妖。」军士看着别处，「我瞧着，像个打鱼的。」",
        ],
        options: &[
            EventOption {
                label: "撕了这张榜",
                cost: Cost::Free,
                chance: 0.7,
                success: Outcome {
                    lines: &[
                        "军士按着刀看了你半天，转过身去，只当没看见。",
                        "走出半条街，一个提渔网的妇人追上来，往你手里塞了一串铜钱，扭头就走。",
                    ],
                    effect: Effect::GainGold(40),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &[
                        "才撕下一半，旁边布棚底下扑出两个等着领赏的汉子。榜是撕了，你胳膊上也挨了一刀。",
                    ],
                    effect: Effect::DamagePct(15),
                    daoxin: 1,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "拿出镇水符，和榜尾的印对一对",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "两方印一模一样，都是国师的。往井里送符的，和悬赏捉妖的，是同一只手。",
                    ],
                    effect: Effect::GainDef(1),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    RandomEvent {
        title: "虎口樵夫",
        lines: &[
            "林中传来呼救——一只吊睛白虎把樵夫逼上了树，树干已经开始咔咔作响。",
            "怪的是，白虎并不扑咬，只围着树打转，喉咙里呜呜作声，似有冤屈。",
        ],
        options: &[
            EventOption {
                label: "拔剑逼退白虎",
                cost: Cost::Free,
                chance: 0.75,
                success: Outcome {
                    lines: &[
                        "白虎与你对峙片刻，竟衔起树下一只被夹伤的虎崽，一瘸一拐地走了。",
                        "@villager_m=樵夫 樵夫下树后面红耳赤：「那夹子……是俺下的。」",
                    ],
                    effect: Effect::GainGold(30),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &[
                        "白虎虚晃一爪，劲风扫过肩头，火辣辣地疼——但它终究只是护崽，并未下死手。",
                    ],
                    effect: Effect::DamagePct(10),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "先看清再动手——顺着虎的目光找",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "你在草丛里找到被兽夹夹住的虎崽，撬开铁夹。白虎伏低了头，樵夫在树上大气不敢出。",
                        "母虎衔崽离去前，回头长啸一声，山鸣谷应。",
                    ],
                    effect: Effect::GainAtk(1),
                    daoxin: 1,
                    qingyuan: 1,
                },
                failure: None,
            },
        ],
    },
    // --- 链式奇遇(不入随机池，由 RunState::draw_chain_or_event 按进度触发) ---
    // 22 EV_FOX1 · 白狐初遇(第一卷)
    RandomEvent {
        title: "雪尾白狐",
        lines: &[
            "雨声里夹着细弱的呜咽。水洼边架着一只捕兽的竹笼，笼门落下来，压住了一只雪尾白狐的后腿，血顺着竹条往下淌。",
            "它不挣扎，只拿琥珀色的眼睛望着你。",
        ],
        options: &[
            EventOption {
                label: "抬起笼门，拿一瓶灵药替它裹伤",
                cost: Cost::Potion(1),
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "灵儿替它理顺了尾巴上的毛。白狐舔了舔你的手背，一瘸一拐地走进竹林，回头望了三次。",
                    ],
                    effect: Effect::None,
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: None,
            },
            EventOption {
                label: "绕过去，赶路要紧",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "你绕了过去。呜咽声渐渐弱了。灵儿落在后面，好一会儿才跟上来，什么也没说。",
                    ],
                    effect: Effect::None,
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    // 23 EV_FOX2_WARM · 白衣回礼(苏州起，救过)
    RandomEvent {
        title: "白衣回礼",
        lines: &[
            "雾里先看见一把红伞，撑开了搁在地上。伞边站着一位白衣女子，见了你，眉眼一弯，发间一对白耳朵抖了抖。",
            "@fox_spirit=阿狸 「恩公不认得我了？十里坡那只竹笼，可疼了我好几天。」她摊开手，掌心是一枚暖玉。",
        ],
        options: &[
            EventOption {
                label: "收下暖玉",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "玉一沾手就化了，热气顺着胳膊走遍全身，伤口也不疼了。",
                        "@fox_spirit=阿狸 她笑着退进雾里：「这是小的。第三回见面，再还你一桩大的。」",
                    ],
                    effect: Effect::HealPct(40),
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: None,
            },
            EventOption {
                label: "「举手之劳，不必挂怀。」",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@fox_spirit=阿狸 她怔了怔，把玉收回袖里：「那就先欠着。欠着好，欠着才有下回。」",
                        "雾一合，人就不见了。红伞还搁在原处，伞柄是温的。",
                    ],
                    effect: Effect::None,
                    daoxin: 0,
                    qingyuan: 2,
                },
                failure: None,
            },
        ],
    },
    // 24 EV_FOX2_COLD · 白影避走(苏州起，未救)
    RandomEvent {
        title: "雾中旧识",
        lines: &[
            "雾里搁着一把撑开的红伞。伞边站着一位白衣女子，一条腿不敢着力。她先看见了你，往雾里退了半步。",
            "你见过这双琥珀色的眼睛。十里坡的雨里，它也这样望着你。",
        ],
        options: &[
            EventOption {
                label: "放下一瓶灵药，退开几步",
                cost: Cost::Potion(1),
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@fox_spirit=白衣女子 她盯着那只瓶子看了很久，才弯腰拾起来：「晚了些。不过，我收下了。」",
                    ],
                    effect: Effect::None,
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: None,
            },
            EventOption {
                label: "由她去",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "你收回目光，转身走开。身后有极轻的脚步声，一瘸一拐，跟了十几步，停下了。",
                    ],
                    effect: Effect::None,
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    // 25 EV_FOX3_WARM · 狐仙赠丹(南疆起，善缘)
    RandomEvent {
        title: "阿狸还礼",
        lines: &[
            "小洲上的老树开满白花，树下站着一个白衣女子，银发间立着一对狐耳。看见你们，她先笑了。",
            "@fox_spirit=阿狸 「恩公还认得阿狸么？那瓶药救回的，不只是一条腿。」她摊开手，一边是装药的息壤袋，一边是虎啸符，「前面的水我过不去，你挑一样带着。」",
        ],
        options: &[
            EventOption {
                label: "收下息壤袋",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "药袋贴身，温暖的药香护住伤处。",
                        "@fox_spirit=阿狸 「去吧。」她退回树下，「等你们出来，我还在这儿。」",
                    ],
                    effect: Effect::Relic(Relic::BreathSoil),
                    daoxin: 0,
                    qingyuan: 2,
                },
                failure: None,
            },
            EventOption {
                label: "收下虎啸符，把药留给更用得着的人",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "她把虎啸符系在你的剑柄上，打了个很难看的结。",
                        "@fox_spirit=阿狸 「手还使不惯。」她有些不好意思，「符是真管用，能替你挡一挡。」",
                    ],
                    effect: Effect::Relic(Relic::TigerTalisman),
                    daoxin: 0,
                    qingyuan: 2,
                },
                failure: None,
            },
        ],
    },
    // 26 EV_FOX3_COLD · 妖狐拦路(南疆起，未和解)
    RandomEvent {
        title: "白狐旧账",
        lines: &[
            "小洲的老树底下站着一个白衣女子，一条腿使不上力。那双琥珀色的眼睛，你认得。",
            "@fox_spirit=白衣女子 「十里坡上，你看了我一眼，就走了。渡口那回，也是。」她说得很慢，「这一路上，你有没有哪一次，肯回一回头？」",
        ],
        options: &[
            EventOption {
                label: "按住剑柄：「要算账，就在这里算。」",
                cost: Cost::Free,
                chance: 0.6,
                success: Outcome {
                    lines: &[
                        "她的爪子三次到你喉前，三次都被剑格开。第四次，她自己停了。",
                        "@fox_spirit=白衣女子 「剑练得不错。」她退回树下，「可惜只练了剑。」",
                    ],
                    effect: Effect::None,
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: Some(Outcome {
                    lines: &["妖风撕开了你的肩。你退回石堤上，她站在树下看着，没有追过来。"],
                    effect: Effect::DamagePct(15),
                    daoxin: 0,
                    qingyuan: 0,
                }),
            },
            EventOption {
                label: "解下四十文，赔那条腿的药钱",
                cost: Cost::Gold(40),
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@fox_spirit=白衣女子 她掂了掂，全扔进了水里：「俗物。」尾巴却垂了下来。",
                    ],
                    effect: Effect::None,
                    daoxin: 0,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    // 27 EV_QIN1 · 盲女琴师(苏州至京城)
    RandomEvent {
        title: "盲女琴师",
        lines: &[
            "柳树下的青石上横着一张旧琴，弹琴的是位盲女，眼上蒙着白纱。琴声一起，水上那些白灯就漂得慢了。",
            "@qin_player 「脚步这么重，是带剑的客人吧。」她没有停手，「我叫苏弦。坐，这支曲子不长。」",
        ],
        options: &[
            EventOption {
                label: "放下二十文盘缠，坐下听曲",
                cost: Cost::Gold(20),
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "一曲听完，你才发觉自己把呼吸放得很慢，灵息也跟着稳了。",
                        "@qin_player 「盘缠我替他们收下了，跟着我走的有十几张嘴。」她把手按在弦上，「这曲子只弹了上半阕。下半阕，等再见面时弹给你听。」",
                    ],
                    effect: Effect::GainMaxMp(4),
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: None,
            },
            EventOption {
                label: "静静听完，不出一声",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "@qin_player 琴声停了，她朝你的方向点点头：「多数人听到一半就走，你听完了。下半阕我欠着，再见面时弹。」",
                    ],
                    effect: Effect::None,
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
    // 28 EV_QIN2 · 旧曲重逢(心渊外，已听过琴)
    RandomEvent {
        title: "旧曲重逢",
        lines: &[
            "小洲上弹的，正是渡口那支曲子。你们刚走过木桥，琴声就停了，苏弦站在亭子外头，侧耳听着你们的脚步。",
            "@qin_player 「我听见你的铃了。」她眼上蒙着白纱，朝你笑了笑，「逃难的人歇在城墙外头，我自己进来的。水里那东西也学人说话，可它总差着半个音，骗不了弹琴的。」",
            "@qin_player 「那支曲子还有下半阕，叫《雾散》。坐一会儿？」",
        ],
        options: &[
            EventOption {
                label: "坐到她身边，问她这一路是怎么走的",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "她不说，只弹给你听。曲子里有山，有雾，有一个背着剑往南走的人。弹到最后，连廊下的水声都轻了。",
                        "@qin_player 「等雾真散了，你再来告诉我，我弹得像不像。」",
                    ],
                    effect: Effect::GainMaxMp(6),
                    daoxin: 0,
                    qingyuan: 1,
                },
                failure: None,
            },
            EventOption {
                label: "安安静静听完，起身告辞",
                cost: Cost::Free,
                chance: 1.0,
                success: Outcome {
                    lines: &[
                        "最后一个音落下，亭子里静了好一会儿。你走过木桥，身后琴声又起，一直送你到廊下。",
                    ],
                    effect: Effect::HealPct(30),
                    daoxin: 1,
                    qingyuan: 0,
                },
                failure: None,
            },
        ],
    },
];

/// 章末决战前的对峙台词(踏入魔门先礼后兵，再入战斗)。
pub fn boss_taunt(
    boss: super::super::journey::BossKind,
    heart_over_resolve: bool,
) -> (&'static str, &'static [&'static str]) {
    use super::super::journey::BossKind;
    match boss {
        BossKind::MountainFiend => (
            "决战 · 赤鬼山妖",
            &[
                "赤皮獠牙的巨妖堵在殿前，脚下的石板还冒着烟。那枚大铜环断成了两截，扔在它身后的石阶边。",
                "@mountain_fiend 「哪来的跑堂小子，一身饭菜味，也敢上山跟本王讨东西？」",
                "@linger 灵儿看着那两截铜环，声音低了下去：「断了……这下门叩不开了。」",
                "@hero 你往她身前一站，拔出剑来：「断了也得还。饭没带，剑带了。」",
            ],
        ),
        BossKind::MoonWraith => (
            "决战 · 月魄妖",
            &[
                "圆坛上站着个高大的女人，像是早就在等你们。银冠弯得像两道月牙，紫袍上一片压着一片，全是蛇鳞。",
                "@moon_wraith 它一开口，却是婶婶的声音：「逍遥，水不凉，过来呀。」",
                "@linger 铃声急急地响起来：「逍遥哥哥，听这边！」",
                "@hero 你笑了一声，拔剑出鞘：「我婶婶喊我，从来只有三个字：臭小子。」",
            ],
        ),
        BossKind::RiverDemon => (
            "决战 · 河魇蛟",
            &[
                "石台上拖着一截断了的铁链。黑鳞巨蛟盘在当中，听见脚步，慢慢抬起头来。它下巴底下挂着一盏旧船灯，还亮着。",
                "@river_demon 「盖了漕印的船，都是送来喂我的。收了这么些年，头一回有人上门来讨。」",
                "@hero 你把剑横过来，看着那盏灯：「灯还亮着。从前你是替人推船的。」",
                "@river_demon 它愣了一愣，蛟尾扫过石桩，铁链一齐绷直：「推船？不记得了。」",
            ],
        ),
        BossKind::MiasmaRoot => (
            "决战 · 瘴母根",
            &[
                "殿心的石印和荒寺里那道一模一样，只是缝里爬满了红根。站在上头的东西胸口空着，一团红光在里面一鼓一鼓，像在喘气。",
                "@miasma_root 「渴……一口井不够……一个镇子，也不够……」",
                "@linger 灵儿指向潭边，根须底下压着一只木匣，匣上的镇水符还没烂：「老村正沉进井里的，就是它。」",
                "@hero 你想起病屋门口跪着的那位母亲。「烧了你，井水就能喝了。」剑锋燃起一线青芒。",
            ],
        ),
        BossKind::MirrorMinister => (
            "决战 · 照影国师",
            &[
                "石莲的花心里立着一个戴金冠的人，脸上一张青铜鬼面。四面都是镜子，没有一面照出他来。",
                "@mirror_minister 「人会病，会老，会变心。影子不会。」他抬了抬袖子，「这府里上下，我都替他们换了好的。」",
                "@hero 「白河那口井里的符，是你送的？」",
                "@mirror_minister 「一口井，照得见一村人。等天下的水连成一片，就用不着一个一个地换了。」",
                "四面的铜镜一齐亮了。每一面里都站着一个你，先你一步拔出了剑。",
                "@hero 「那就一面一面砸。」",
            ],
        ),
        BossKind::ThunderQilin => (
            "决战 · 雷麟",
            &[
                "雷麟听见脚步，往外踏了一步。石轮上的光猛地一亮，又把它拽了回去。",
                "@thunder_qilin 「又来借雷？上一个说借三年。守鼓的陪我数到第四年，后头的，是我自己数的。」",
                "@nanyao 南瑶半晌没说话，把那张笺翻过来，借据朝着它：「这次不借。是来还的。」",
                "@thunder_qilin 它低下头，角上的雷越聚越亮：「锁一动，雷就收不住。接得下来，再说还。」",
                "@hero 你反手把剑插进石缝，任雷光沿剑身入地：「来。」",
            ],
        ),
        BossKind::DreamEclipse if heart_over_resolve => (
            "决战 · 宿命水影",
            &[
                "石台当中站着那个影子，头上生着鹿角，脸上是一张白骨面具。你来时的每一步，都映在它的袍子里。",
                "@dream_eclipse=水影 面具底下传出来的，却是灵儿的声音：「逍遥哥哥，留下来陪我，好不好？」",
                "你身边响起一声铃。灵儿就站在那里，你腕上的铃应了她。",
                "@hero 「你不是她。」你握紧剑柄，「让开。」",
            ],
        ),
        BossKind::DreamEclipse => (
            "决战 · 宿命水影",
            &[
                "石台当中站着那个影子，头上生着鹿角，脸上是一张白骨面具。你来时的每一步，都映在它的袍子里。",
                "@dream_eclipse=水影 面具底下传出来的，却是你自己的声音：「你本来一辈子都在客栈里端盘子。是我在浅滩上喊了你一声，你才有今天。」",
                "@hero 「那这一声，我今天还给你。」你拔出剑来。",
            ],
        ),
    }
}

/// 链式奇遇的固定下标(EVENTS 尾部；不进入随机池)。
pub const CHAIN_START: usize = 22;
pub const EV_FOX1: usize = 22;
pub const EV_FOX2_WARM: usize = 23;
pub const EV_FOX2_COLD: usize = 24;
pub const EV_FOX3_WARM: usize = 25;
pub const EV_FOX3_COLD: usize = 26;
pub const EV_QIN1: usize = 27;
pub const EV_QIN2: usize = 28;

/// Which companion a story is about when nobody else tells it.
pub fn story_partner(chapter: usize, roll: usize) -> &'static str {
    match (chapter, roll) {
        (4, 1) | (6, 5) => "yueheng",
        (5, 0) | (5, 2) => "nanyao",
        _ => "linger",
    }
}

// ---------------------------------------------------------------------------
// Market node (「市」) — priced picks resolved in code
// ---------------------------------------------------------------------------

/// What the seller says here. It is the same man wherever there is something to sell.
pub fn market_intro(chapter: usize, stage: usize) -> &'static str {
    match (chapter, stage) {
        (0, 0) => {
            "@merchant=摊主 「你家婶婶翻了半天，一样也没买。」他瞧见你腰间的剑，「这么晚了，还带着它出门？」"
        }
        (1, 2) => {
            "@merchant=摊主 「别问我怎么进来的，我也不问你们怎么进来的。」他拍了拍药瓶，「洞里潮，都拿蜡封过了。」"
        }
        (2, 0) => "@merchant=摊主 「雾大，船都不开。」他把货往干处挪了挪，「闲着也是闲着，看看？」",
        (2, 2) => {
            "@merchant=摊主 「货我不往岸上搬。」他朝身后的船努努嘴，「灯都倒着走了，真要跑，省得收摊。」"
        }
        (4, 0) => "@merchant=摊主 「今晚灯市，家家涨价，就我不涨。」他朝你们挤挤眼，「老主顾了。」",
        (4, 3) => {
            "@merchant=摊主 「射的不是我。」他掸掸衣襟上的土，又眯眼瞧瞧日头，「怪了，我摆了这半天摊，它倒越爬越高。」"
        }
        (5, 0) => {
            "@merchant=摊主 「翻了三座山才到这儿。」他一边捶腿一边摆货，「别还价，还价我就哭。」"
        }
        (6, 3) => {
            "@merchant=摊主 「水里有人喊？没听见。」他拍拍自己的耳朵，「耳朵背，才做得成这趟买卖。」"
        }
        (6, 7) => {
            "@merchant=摊主 「最后一摊了。」他把剩下的货全摆了出来，「前头再没有人做买卖，我也不往前走了。」"
        }
        _ => "@merchant=摊主 「前头不太平，缺什么趁早备上。」",
    }
}

/// What a stall sells: picture, name, price, what it does.
pub const WARES: [(&str, &str, u32, Effect); 3] = [
    ("potion", "灵药", 40, Effect::GainPotions(1)),
    ("tonic", "淬体丹", 70, Effect::GainMaxHp(12)),
    ("whetstone", "砺剑石", 60, Effect::GainAtk(2)),
];

/// What the seller says once it is bought.
pub const SOLD: [&str; 3] = [
    "@merchant=摊主 摊主麻利地包好一瓶灵药：「路上当心，别磕着。」",
    "丹丸入腹，筋骨微微发热，像刚在日头下走了一段远路。",
    "你借了摊主半瓢水，蹲在摊边把剑磨了一遍。提起来一照，刃口里看得见自己的眉毛。",
];

pub const MARKET_GOODBYE: &str =
    "@merchant=摊主 「慢走，看着点脚下。」他把布角抻平，又把那几只瓶子数了一遍。";

// ---------------------------------------------------------------------------
// Endings
// ---------------------------------------------------------------------------

/// How a life ends.
pub struct Ending {
    pub name: &'static str,
    /// The letters of its seal.
    pub seal: &'static str,
    pub picture: &'static str,
    pub lines: &'static [&'static str],
}

pub const ENDING_LOVE: Ending = Ending {
    name: "铃归渡口",
    seal: "情归人间",
    picture: "ui/ending/love.webp",
    lines: &[
        "宿命水影溃散时，你没有去看它沉没，而是转身向山下跑。",
        "渡口的灯还亮着。你与灵儿并肩走到灯下，腕上的铃应着江风轻响——",
        "心渊模仿的告别铃已经消散，两枚真正的寻路铃仍一呼一应。",
        "「回来啦？」「回来了。这次，带你看真正的月亮。」",
        "林月衡带白河医札回乡复诊，南瑶返回南疆守鼓。你和灵儿把药船名册交给婶婶，补完这一夜救人的约定。",
        "后来余杭的孩子都说，雾散那晚，渡口有两个影子并肩踏月而行。",
    ],
};

pub const ENDING_RESOLVE: Ending = Ending {
    name: "剑照心渊",
    seal: "孤剑证道",
    picture: "ui/ending/resolve.webp",
    lines: &[
        "水影沉没，心渊澄明。你把木剑插在渊口，像立了一块无字碑。",
        "千百执念自剑身流过，再无一丝能撼动你的剑心。",
        "下山时，四人各自报了平安。林月衡回白河护药路，南瑶回族中修锁阵，灵儿带泉水样本回药圃复查。",
        "你把借来的寻路铃还给灵儿，谢她一路照应。你们各有要守的地方，没有谁被独自留在心渊。",
        "此后江湖传闻：有位无名剑客，斩妖不留名，过村不饮酒，只在每年雾起之夜，回余杭替婶婶守一晚渡口。",
    ],
};

pub const ENDING_BOTH: Ending = Ending {
    name: "执剑逐月",
    seal: "道情双全",
    picture: "ui/ending/both.webp",
    lines: &[
        "水影散尽，心渊里升起一轮从未有人见过的月亮。",
        "你没有留在山上，也没有收起剑——道心与情缘，原来从不必二选其一。",
        "你与灵儿并肩走回渡口：一手牵她，一手仗剑，再难的路也不必独走。",
        "林月衡回白河护送药船，南瑶回南疆重修祭道。四人留下约定，哪一地再起水患，便循证物上的印记相会。",
        "多年后，南疆到余杭的山道太平无事。夜里赶路的人说，总有一对剑侣踏月而行：剑光为灯，铃声为路。",
    ],
};

pub const ENDING_DEFEAT: Ending = Ending {
    name: "未竟之誓",
    seal: "铃声未断",
    picture: "ui/ending/defeat.webp",
    lines: &[
        "黑暗像溪水，漫过来，又慢慢退了下去。",
        "剑还立在雨里。不知是谁系了盏灯，等你回来。",
    ],
};
