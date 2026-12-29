//! Treasures and arts: every one a painted picture, and one of them told in full.

use bevy::{prelude::*, text::LineHeight};

use super::{
    Action, Life, Page, Reading, Telling,
    layout::{Layout, NAMES, Side, TELLING},
    pieces::{self, Plate, Ring, row, square},
};
use crate::game::{
    battle::skill_cost,
    roguelike::{
        Grade, Relic, RunState,
        skill::{self, Element, SkillId},
    },
    ui::{
        ON_PAPER, ON_PAPER_DIM, SPIRIT, Tooltip,
        ink::{Brush, Drawn, Kit},
        pieces::{Ground, grade_seal, nature, relic_picture, skill_picture},
    },
};

/// One treasure or art.
struct Find {
    picture: String,
    /// The school of an art.
    school: &'static str,
    name: &'static str,
    grade: Grade,
    deed: String,
    lore: &'static str,
    /// Element and price of an art.
    art: Option<(Element, i32)>,
}

impl Find {
    fn relic(relic: Relic) -> Self {
        Self {
            picture: relic_picture(relic),
            school: "",
            name: relic.name(),
            grade: relic.grade(),
            deed: format!("{}。", relic.desc()),
            lore: relic_lore(relic),
            art: None,
        }
    }

    fn art(id: SkillId, life: &Life) -> Self {
        let def = skill::skill(id);
        let (school, name) = def.name.split_once('·').unwrap_or(("", def.name));
        Self {
            picture: skill_picture(id),
            school,
            name,
            grade: def.grade,
            deed: format!("{}。", def.deed(life.stats)),
            lore: art_lore(id),
            art: Some((def.element, skill_cost(id, life.run))),
        }
    }
}

/// What the page shows, the rarest first.
fn finds(life: &Life, page: Page) -> Vec<Find> {
    let mut finds: Vec<Find> = match page {
        Page::Treasures => life.run.relics.iter().map(|r| Find::relic(*r)).collect(),
        Page::Arts => life
            .run
            .skills
            .iter()
            .map(|id| Find::art(*id, life))
            .collect(),
        _ => Vec::new(),
    };
    finds.sort_by_key(|find| std::cmp::Reverse(find.grade));
    finds
}

#[cfg(test)]
pub fn deed(life: &Life, page: Page, index: usize) -> String {
    finds(life, page).remove(index).deed
}

pub fn count(run: &RunState, page: Page) -> usize {
    match page {
        Page::Treasures => run.relics.len(),
        Page::Arts => run.skills.len(),
        _ => 0,
    }
}

/// The picture that is told of.
pub fn looked_at(run: &RunState, reading: &Reading) -> usize {
    let at = match reading.page {
        Page::Treasures => reading.treasure,
        _ => reading.art,
    };
    at.min(count(run, reading.page).saturating_sub(1))
}

/// What the page has for its pictures.
pub fn room(at: &Layout, page: Page) -> Rect {
    let mut area = at.written(Side::Right);
    if at.single {
        // below the large one and what is told about it
        area.min.y += at.plate + if page == Page::Arts { 194.0 } else { 126.0 };
    }
    area
}

/// The arrangement in which pictures get as large as the page allows, with their names if
/// there is any that leaves room for them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grid {
    pub columns: usize,
    /// A picture and its name, with the room around them.
    pub cell: Vec2,
    side: f32,
    /// Size of the names. Where there is no room for them only the large picture has one.
    letters: Option<f32>,
}

impl Grid {
    pub fn of(area: Vec2, count: usize) -> Self {
        let worth = |grid: &Self| (grid.letters.is_some(), grid.side);
        (1..=count.max(1))
            .map(|columns| Self::with(area, count, columns))
            .max_by(|a, b| worth(a).partial_cmp(&worth(b)).expect("sizes are numbers"))
            .expect("one column at least")
    }

    fn with(area: Vec2, count: usize, columns: usize) -> Self {
        const LARGEST: f32 = 164.0;
        // four letters below each other: clear of the next name, and no higher than the picture
        const LETTERS: f32 = 4.3;
        const BROAD: f32 = 1.2;
        let rows = count.div_ceil(columns).max(1);
        let cell = area / Vec2::new(columns as f32, rows as f32);
        let letters = ((cell.y - 12.0) / LETTERS)
            .min((cell.x - 16.0) / (LETTERS + BROAD))
            .min(NAMES);
        let beside = (cell.x - letters * BROAD - 16.0).min(cell.y - 12.0);
        let named = letters >= 17.0 && beside >= 54.0;
        let side = if named {
            beside
        } else {
            cell.min_element() - 12.0
        };
        let side = side.min(LARGEST).floor();
        let letters = named.then_some(letters.floor());
        let high = letters.map_or(0.0, |letters| letters * LETTERS + 12.0);
        Self {
            columns,
            cell: Vec2::new(cell.x, cell.y.min(high.max(side * 1.36))).floor(),
            side,
            letters,
        }
    }
}

pub fn write(
    leaf: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    life: &Life,
    reading: &Reading,
    side: Side,
    wait: f32,
) {
    let empty = count(life.run, reading.page) == 0;
    let (drawing, dark) = (
        match reading.page {
            Page::Treasures => "road",
            _ => "swords",
        },
        if empty { pieces::STRONG } else { pieces::FAINT },
    );
    pieces::drawing(leaf, kit, drawing, side, dark);
    if empty {
        if side == Side::Right {
            pieces::inscription(leaf, kit, at, side, nothing(reading.page));
        }
        return;
    }
    if at.single || side == Side::Left {
        leaf.spawn((
            Telling,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(at.body * 0.8),
                ..pieces::placed(at.written(side))
            },
        ))
        .with_children(|page| tell(page, kit, at, life, reading, wait));
    }
    if side == Side::Right {
        pictures(leaf, kit, at, life, reading, wait);
    }
}

/// What stands on a page before there is anything to show.
fn nothing(page: Page) -> [&'static str; 2] {
    match page {
        Page::Treasures => ["行囊还是空的", "前路还长着呢"],
        _ => ["还没人教过你仙术", "先把手里的剑握稳"],
    }
}

/// The chosen one: large, with name, grade, what it does and what is said about it.
pub fn tell(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    life: &Life,
    reading: &Reading,
    wait: f32,
) {
    let chosen = looked_at(life.run, reading);
    let Some(find) = finds(life, reading.page).into_iter().nth(chosen) else {
        return;
    };
    // a line about its nature needs room too
    let smaller = at.with_plate(0.86);
    let at = if at.short && find.art.is_some() {
        &smaller
    } else {
        at
    };
    pieces::plate(
        page,
        kit,
        at,
        Plate {
            picture: kit.assets.load(find.picture),
            part: pieces::WHOLE,
            before: find.school,
            name: find.name,
        },
        wait,
        |names, kit, side| grade_seal(names, kit, find.grade, side, Node::default()),
    );
    if let Some((element, cost)) = find.art {
        page.spawn(row(26.0)).with_children(|facts| {
            let (icon, word) = nature(element);
            let colour = Ground::Paper.tint(element.color());
            fact(
                facts,
                kit,
                (icon, colour),
                word,
                format!("{word}系仙术，遇上怕{word}的敌人更有效"),
            );
            let colour = Ground::Paper.tint(SPIRIT);
            fact(
                facts,
                kit,
                ("spirit", colour),
                &cost.to_string(),
                format!("施展一次，消耗 {cost} 点灵力"),
            );
        });
    }
    pieces::prose(page, kit, find.deed, at.line(), TELLING, ON_PAPER);
    pieces::prose(page, kit, find.lore, at.line(), at.body, ON_PAPER_DIM);
}

fn fact(
    parent: &mut ChildSpawnerCommands,
    kit: &Kit,
    (icon, colour): (&str, Color),
    word: &str,
    about: String,
) {
    parent
        .spawn((row(7.0), Interaction::default(), Tooltip(about.into())))
        .with_children(|tag| {
            tag.spawn(kit.icon(icon, 30.0, colour));
            tag.spawn(kit.words(word, TELLING, ON_PAPER));
        });
}

fn pictures(
    leaf: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    life: &Life,
    reading: &Reading,
    wait: f32,
) {
    let finds = finds(life, reading.page);
    let room = room(at, reading.page);
    let grid = Grid::of(room.size(), finds.len());
    let chosen = looked_at(life.run, reading);
    leaf.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        align_content: AlignContent::FlexStart,
        ..pieces::placed(room)
    })
    .with_children(|page| {
        for (i, find) in finds.iter().enumerate() {
            let wait = wait + 0.015 * i.min(10) as f32;
            picture(page, kit, grid, find, (i, i == chosen), wait);
        }
    });
}

/// A picture with its name upright beside it, as in an old herbal.
fn picture(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    grid: Grid,
    find: &Find,
    (index, chosen): (usize, bool),
    wait: f32,
) {
    let ring = kit.paint(Brush::Blot, pieces::ring_tone(chosen).0);
    let shown = kit.picture(Brush::Blot, kit.assets.load(find.picture.clone()));
    page.spawn((
        Button,
        Action::LookAt(index),
        Tooltip(format!("{}，{}", find.name, find.grade.name()).into()),
        Node {
            width: Val::Px(grid.cell.x),
            height: Val::Px(grid.cell.y),
            ..row(8.0)
        },
    ))
    .with_children(|cell| {
        cell.spawn(square(grid.side)).with_children(|ground| {
            let around = |out: f32| Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-out),
                right: Val::Px(-out),
                top: Val::Px(-out),
                bottom: Val::Px(-out),
                ..default()
            };
            ground.spawn((Ring(index), ring, pieces::ring_tone(chosen), around(6.0)));
            ground.spawn((shown, Drawn::after(wait, 0.26), around(0.0)));
        });
        let Some(size) = grid.letters else {
            return;
        };
        let name = pieces::upright(find.name);
        let tight = LineHeight::RelativeToFont(1.06);
        if size >= 20.0 {
            cell.spawn((kit.title(name, size, ON_PAPER), tight));
        } else {
            cell.spawn((kit.words(name, size, ON_PAPER), tight));
        }
    });
}

fn relic_lore(relic: Relic) -> &'static str {
    match relic {
        Relic::SwordTassel => "师父说，剑穗可以动，心不可以。",
        Relic::SwordSutra => "页角翻得起了毛，最后一页却是空的。",
        Relic::JadeVial => "柳枝蘸一蘸，滴到哪里，哪里便有春天。",
        Relic::SpiritPendant => "本来是一对，另一枚不知在谁身上。",
        Relic::TortoiseArmor => "老龟蜕下它时，山下的村子还没有名字。",
        Relic::CloudSleeves => "穿它的人早已走远，袖里还留着一阵风。",
        Relic::SandalCharm => "刻符的老僧只说：替你挡一次，只一次。",
        Relic::BloodBead => "握得久了，掌心会听见心跳，不是你的。",
        Relic::ThunderDrum => "鼓皮是雷兽自己留下的，谁也不曾剥过它。",
        Relic::PixiuPouch => "一向只进不出，偏偏对你松了口。",
        Relic::KunlunMirror => "镜里的雪下了一千年，还没有积到镜边。",
        Relic::PeachHairpin => "买的时候没想好送给谁，后来便想好了。",
        Relic::HeavenScroll => "看不懂的人说是白纸，看懂的人不说话。",
        Relic::DrunkenBrew => "坛底还沉着一位仙人没做完的梦。",
        Relic::ChixiaoCore => "剑折过三次，胆还是热的。",
        Relic::StarSand => "夜里打开袋口，不必抬头，低头便是星空。",
        Relic::VajraPestle => "降过魔，也砸过核桃，从没有弯过。",
        Relic::BreathSoil => "一捧会自己长大的土，种什么都活。",
        Relic::YinYangMirror => "一面照生，一面照死，最难照的是中间那道缝。",
        Relic::SoulLantern => "灯一晃，便有谁在雾里找到了路。",
        Relic::GinsengRoot => "挖出来时它叫了一声，至今没有人肯信。",
        Relic::TigerTalisman => "两半合在一处，山林便静上一静。",
    }
}

fn art_lore(id: SkillId) -> &'static str {
    match id {
        SkillId::SwordGleam => "出剑时只见光，收剑时才听见声。",
        SkillId::CinderMeteor => "天外的石头，本来只是路过。",
        SkillId::FrostLance => "枪尖所指，连呼吸都结成了霜。",
        SkillId::StormChain => "云里的锁链一节节落下，没有一节落空。",
        SkillId::WindSpiral => "山风绕身一圈，把疼也带走了。",
        SkillId::EarthRift => "跺一跺脚，山替你把话说完。",
        SkillId::TidalDragon => "水底那一声，是龙在数敌人的心跳。",
        SkillId::ThornCage => "越是挣扎，藤上的花开得越多。",
        SkillId::MoonHalo => "月光也有重量，站进去便知道。",
        SkillId::SoulLantern => "灯油快要尽了，向你借一点。",
        SkillId::KarmaLotus => "花开七瓣，每一瓣都记着一笔账。",
        SkillId::GlacierCrown => "一夜长成的林子，没有一片叶子。",
        SkillId::ThunderPrison => "天上的牢，锁的是地上的妖。",
        SkillId::BladeStorm => "风里藏着一千把刀，只借你三把。",
        SkillId::MountainAegis => "把山披在身上，走路便慢一些。",
        SkillId::WhaleBreath => "鲸换一口气，潮便涨了一回。",
        SkillId::WorldTreeBloom => "日出处的那棵树，分了你一片荫。",
        SkillId::Starfall => "整条银河倒下来，只为问你一句怕不怕。",
        SkillId::Eclipse => "月亮缺了一口，缺口里有毒。",
        SkillId::SwordArray => "天下的剑，都欠这一式一个名字。",
    }
}
