//! The hero and those who travel with him.

use bevy::prelude::*;

use super::{
    Life,
    layout::{Layout, NAMES, Side, TELLING},
    pieces::{self, BESIDE, Plate, column, row, square},
};
use crate::game::{
    battle::{
        BELL_MANA, PlayerAction, linger_heal, run_camp_damage_bonus, run_camp_guard_block,
        run_camp_start_heal_amount, run_camp_start_mana_amount,
    },
    core::PlayerStats,
    journey::Companion,
    roguelike::{HEART_STEPS, RunCampTactic, RunState, hex::HexMark},
    ui::{
        CORAL, GOLD, HEALTH, JADE, ON_PAPER, ON_PAPER_DIM, SPIRIT, Tooltip,
        ink::{Brush, Drawn, Kit},
        pieces::{Ground, hex_picture, stamp},
    },
};

const PAPER: Ground = Ground::Paper;

pub fn write(
    leaf: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    life: &Life,
    side: Side,
    wait: f32,
) {
    let alone = life.run.party_companions().is_empty() && life.run.hexes.is_empty();
    let dark = if alone && side == Side::Right && !at.single {
        pieces::CLEAR
    } else {
        pieces::FAINT
    };
    pieces::drawing(leaf, kit, "bamboo", side, dark);
    if at.single {
        pieces::scrolled(leaf, kit, at, side, 16.0, |page, kit| {
            portrait(page, kit, at, life, wait);
            company(page, kit, at, life, wait);
        });
        return;
    }
    match side {
        Side::Left => {
            leaf.spawn(Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..pieces::placed(at.written(side))
            })
            .with_children(|page| portrait(page, kit, at, life, wait));
        }
        Side::Right => pieces::scrolled(leaf, kit, at, side, 14.0, |page, kit| {
            company(page, kit, at, life, wait);
        }),
    }
}

/// Face and name, how he is, and what he carries.
fn portrait(page: &mut ChildSpawnerCommands, kit: &mut Kit, at: &Layout, life: &Life, wait: f32) {
    let stats = life.stats;
    pieces::plate(
        page,
        kit,
        at,
        Plate {
            picture: kit.assets.load("faces/hero.webp"),
            part: pieces::WHOLE,
            before: "",
            name: &stats.name,
        },
        wait,
        |names, kit, side| {
            let about = Tooltip("御剑而行，不问归期".into());
            stamp(names, kit, "御剑", side, (Interaction::default(), about));
        },
    );
    pieces::prose(
        page,
        kit,
        on_the_way(life.run.chapter),
        at.line(),
        at.body,
        ON_PAPER_DIM,
    );
    let gauges = [
        Gauge {
            icon: "health",
            colour: HEALTH,
            now: stats.hp,
            max: stats.max_hp,
            about: "气血：耗尽时，此行便到此为止",
        },
        Gauge {
            icon: "spirit",
            colour: SPIRIT,
            now: stats.mp,
            max: stats.max_mp,
            about: "灵力：施展仙术时消耗，御守能养回来",
        },
    ];
    let digits = gauges.iter().map(|gauge| gauge.number().len()).max();
    page.spawn(column(4.0)).with_children(|page| {
        for (i, line) in gauges.into_iter().enumerate() {
            gauge(page, kit, at, line, digits, wait + 0.05 * i as f32);
        }
    });
    let facts = facts_of(stats, life.run);
    let long: f32 = facts.iter().map(|fact| fact.width(at) + 10.0).sum();
    // two by two where they are too long for one line
    let width = if long > at.line() {
        Val::Percent(50.0)
    } else {
        Val::Auto
    };
    page.spawn(Node {
        justify_content: JustifyContent::SpaceBetween,
        flex_wrap: FlexWrap::Wrap,
        ..default()
    })
    .with_children(|page| {
        for fact in facts {
            show(page, kit, at, fact, width);
        }
    });
}

/// Who he is by now.
fn on_the_way(chapter: usize) -> &'static str {
    match chapter {
        0 => "余杭的店小二，白天跑堂，夜里练剑。",
        1 => "离家第一程，婶婶给的干粮还没吃完。",
        2 => "在船上睡惯了，听见水声反倒踏实。",
        3 => "草药的名字，如今认得比招式还多。",
        4 => "京城的镜子太多，他只信自己的剑。",
        5 => "一路走到南疆，剑上又多了几道缺口。",
        _ => "路快走完了，还没想好回去先说什么。",
    }
}

struct Gauge {
    icon: &'static str,
    colour: Color,
    now: i32,
    max: i32,
    about: &'static str,
}

impl Gauge {
    fn number(&self) -> String {
        format!("{}/{}", self.now, self.max)
    }
}

/// A stroke as long as what is left; the numbers beside all of them have room for `digits`.
fn gauge(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    gauge: Gauge,
    digits: Option<usize>,
    wait: f32,
) {
    let full = (gauge.now as f32 / gauge.max.max(1) as f32).clamp(0.0, 1.0);
    let bar = kit.gauge(gauge.colour, full);
    parent
        .spawn((
            row(10.0),
            Interaction::default(),
            Tooltip(gauge.about.into()),
        ))
        .with_children(|line| {
            line.spawn(kit.icon(gauge.icon, at.body * 1.5, PAPER.tint(gauge.colour)));
            line.spawn((
                bar,
                Drawn::after(wait, 0.3),
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(at.body * 1.25),
                    ..default()
                },
            ));
            line.spawn((
                kit.words(gauge.number(), TELLING, ON_PAPER),
                TextLayout::no_wrap(),
                Node {
                    min_width: Val::Px(TELLING * 0.6 * digits.unwrap_or(0) as f32),
                    ..default()
                },
            ));
        });
}

/// A number with its icon, and what treasures and marks add to it.
struct Fact {
    icon: &'static str,
    colour: Color,
    number: i32,
    more: i32,
    about: String,
}

impl Fact {
    /// About as wide as it is on paper.
    fn width(&self, at: &Layout) -> f32 {
        let letters = |text: String, size: f32| text.len() as f32 * size * 0.56;
        let more = match self.more {
            0 => 0.0,
            more => 6.0 + letters(format!("{more:+}"), at.body),
        };
        at.body * 1.4 + 6.0 + letters(self.number.to_string(), TELLING) + more
    }
}

fn facts_of(stats: &PlayerStats, run: &RunState) -> [Fact; 4] {
    let strike = run.attack_bonus() + run.hex_atk_delta(stats.hp, stats.max_hp);
    let shelter = run.incoming_reduction();
    let sip = (PlayerStats::POTION_HEAL + run.potion_bonus() + run.hex_potion_delta()).max(5);
    let also = |more: i32, what: &str| match more {
        0 => String::new(),
        n if n > 0 => format!("；随身之物又让{what}多 {n} 点"),
        n => format!("；身上的妖纹却让{what}少 {} 点", -n),
    };
    [
        Fact {
            icon: "attack",
            colour: GOLD,
            number: stats.atk,
            more: strike,
            about: format!("攻击：每一剑的分量{}", also(strike, "出剑")),
        },
        Fact {
            icon: "defence",
            colour: JADE,
            number: stats.def,
            more: shelter,
            about: format!("防御：受击时先抵去的伤害{}", also(shelter, "你抵去的")),
        },
        Fact {
            icon: "item",
            colour: JADE,
            number: stats.potions as i32,
            more: 0,
            about: format!("灵药：战斗中饮下一瓶，回复 {sip} 点气血"),
        },
        Fact {
            icon: "coin",
            colour: GOLD,
            number: stats.gold as i32,
            more: 0,
            about: "铜钱：集市上用得着".into(),
        },
    ]
}

fn show(parent: &mut ChildSpawnerCommands, kit: &Kit, at: &Layout, fact: Fact, width: Val) {
    parent
        .spawn((
            Node { width, ..row(6.0) },
            Interaction::default(),
            Tooltip(fact.about.into()),
        ))
        .with_children(|tag| {
            tag.spawn(kit.icon(fact.icon, at.body * 1.4, PAPER.tint(fact.colour)));
            tag.spawn(kit.words(fact.number.to_string(), TELLING, ON_PAPER));
            if fact.more != 0 {
                let colour = PAPER.tint(if fact.more > 0 { JADE } else { CORAL });
                tag.spawn(kit.words(format!("{:+}", fact.more), at.body, colour));
            }
        });
}

/// Companions, heart, the plan made at the last fire, and the marks of demons.
fn company(page: &mut ChildSpawnerCommands, kit: &mut Kit, at: &Layout, life: &Life, wait: f32) {
    let run = life.run;
    let companions = run.party_companions();
    pieces::section(page, kit, at, "同行", !at.single, |part, kit, room| {
        if companions.is_empty() {
            pieces::prose(
                part,
                kit,
                "此刻与你同行的，只有自己的影子。",
                room,
                at.body,
                ON_PAPER,
            );
        }
        for (i, companion) in companions.iter().enumerate() {
            let (face, name, deed) = introduce(*companion, run);
            entry(
                part,
                kit,
                at,
                room,
                (format!("faces/{face}.webp"), name),
                wait + 0.05 * i as f32,
                |text, kit, room| {
                    pieces::prose(text, kit, deed, room, at.body, ON_PAPER);
                },
            );
        }
    });
    let alone = companions.is_empty();
    pieces::section(page, kit, at, "本心", false, |part, kit, room| {
        heart(
            part,
            kit,
            at,
            room,
            ("resolve", "道心", JADE),
            run.daoxin,
            resolve_line(run.daoxin),
        );
        let rose = Color::srgb(0.86, 0.42, 0.46);
        heart(
            part,
            kit,
            at,
            room,
            ("bond", "情缘", rose),
            run.qingyuan,
            bond_line(run.qingyuan, alone),
        );
    });
    if let Some(tactic) = run.active_camp_tactic {
        pieces::section(page, kit, at, "营火", false, |part, kit, room| {
            let (picture, plan) = plan(tactic);
            let picture = format!("ui/cards/{picture}.webp");
            entry(
                part,
                kit,
                at,
                room,
                (picture, tactic.name()),
                wait,
                |text, kit, room| {
                    pieces::prose(text, kit, plan, room, at.body, ON_PAPER);
                },
            );
        });
    }
    if !run.hexes.is_empty() {
        pieces::section(page, kit, at, "妖纹", false, |part, kit, room| {
            for (i, mark) in run.hexes.iter().enumerate() {
                // what lies below the page needs no brush
                bear(part, kit, at, room, *mark, wait + 0.05 * i.min(3) as f32);
            }
        });
    }
}

/// A picture with a name in brush letters and what is written below it.
fn entry(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    room: f32,
    (picture, name): (String, &str),
    wait: f32,
    below: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit, f32),
) {
    let picture = kit.picture(Brush::Blot, kit.assets.load(picture));
    let side = at.body * 3.6;
    parent.spawn(row(BESIDE)).with_children(|line| {
        line.spawn((square(side), picture, Drawn::after(wait, 0.3)));
        line.spawn(Node {
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            ..column(2.0)
        })
        .with_children(|text| {
            text.spawn(kit.title(name, NAMES, ON_PAPER));
            below(text, kit, room - side - BESIDE);
        });
    });
}

fn bear(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    room: f32,
    mark: HexMark,
    wait: f32,
) {
    entry(
        parent,
        kit,
        at,
        room,
        (hex_picture(mark), mark.name()),
        wait,
        |text, kit, room| {
            for (line, colour) in [(mark.gives(), JADE), (mark.takes(), CORAL)] {
                let colour = colour.mix(&ON_PAPER, 0.5);
                pieces::prose(text, kit, line, room, at.body, colour);
            }
        },
    );
}

/// Face, name and what a companion does in a fight.
fn introduce(companion: Companion, run: &RunState) -> (&'static str, &'static str, String) {
    match companion {
        Companion::Linger => {
            let heal = linger_heal(run) + run.bond_regen();
            (
                "linger",
                "赵灵儿",
                format!("敌人出手后，她为你疗伤 {heal} 点。"),
            )
        }
        Companion::SwordSister => (
            "yueheng",
            "林月衡",
            "你出剑或使出绝技，她都跟上一剑。".into(),
        ),
        Companion::SpiritWitch => (
            "nanyao",
            "南瑶",
            format!("敌人出手后，她为你回灵 {BELL_MANA} 点。"),
        ),
    }
}

/// Picture and effect of what was planned at the fire.
fn plan(tactic: RunCampTactic) -> (&'static str, String) {
    let heal = run_camp_start_heal_amount(tactic);
    let mana = run_camp_start_mana_amount(tactic);
    let more = |action| run_camp_damage_bonus(Some(tactic), action);
    match tactic {
        RunCampTactic::Breath => (
            "camp_breath",
            format!("下一战开场，回复 {heal} 点气血与 {mana} 点灵力。"),
        ),
        RunCampTactic::SwordGuard => {
            let (blow, burst) = (more(PlayerAction::Attack), more(PlayerAction::Combo));
            (
                "camp_sword",
                format!("下一战出剑多伤 {blow} 点，绝技多伤 {burst} 点。"),
            )
        }
        RunCampTactic::LingerWard => {
            let less = run_camp_guard_block(Some(tactic), i32::MAX);
            (
                "camp_lotus",
                format!("下一战开场回复 {heal} 点气血，每次受击少受 {less} 点伤害。"),
            )
        }
        RunCampTactic::SpiritFocus => {
            let art = more(PlayerAction::Spell);
            (
                "camp_drum",
                format!("下一战开场回复 {mana} 点灵力，仙术多伤 {art} 点。"),
            )
        }
    }
}

/// How far the heart has come: a dot for each step up to the last one that changes something,
/// larger ones where it does, and what that is.
fn heart(
    parent: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    room: f32,
    (icon, name, colour): (&str, &str, Color),
    value: i32,
    line: String,
) {
    let ink = PAPER.tint(colour);
    let last = HEART_STEPS[HEART_STEPS.len() - 1];
    parent.spawn(column(4.0)).with_children(|part| {
        // on a slim page the dots go below the name
        part.spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            ..row(16.0)
        })
        .with_children(|line| {
            line.spawn(row(8.0)).with_children(|line| {
                line.spawn(kit.icon(icon, 28.0, ink));
                line.spawn((kit.title(name, NAMES, ON_PAPER), TextLayout::no_wrap()));
            });
            line.spawn(row(4.0)).with_children(|dots| {
                for dot in 1..=last {
                    let size = if HEART_STEPS.contains(&dot) {
                        21.0
                    } else {
                        14.0
                    };
                    let there = if dot <= value { 1.0 } else { 0.20 };
                    dots.spawn((
                        ImageNode::new(kit.assets.load("ui/ink/dot.webp"))
                            .with_color(ink.with_alpha(there)),
                        square(size),
                    ));
                }
                dots.spawn((
                    kit.words(value.to_string(), at.body, ON_PAPER_DIM),
                    Node {
                        margin: UiRect::left(Val::Px(4.0)),
                        ..default()
                    },
                ));
            });
        });
        pieces::prose(part, kit, line, room, at.body, ON_PAPER);
    });
}

/// What firmness has brought, and what it will bring next.
fn resolve_line(daoxin: i32) -> String {
    let [first, second] = HEART_STEPS;
    if daoxin < first {
        format!("再坚定 {} 分，绝技的威力便添三成。", first - daoxin)
    } else if daoxin < second {
        format!(
            "绝技的威力已添三成。再坚定 {} 分，御守时只受两成伤害，还多回复 2 点灵力。",
            second - daoxin
        )
    } else {
        "绝技的威力添了三成；御守时只受两成伤害，还回复 6 点灵力。".into()
    }
}

/// What affection has brought, and what it will bring next.
fn bond_line(qingyuan: i32, alone: bool) -> String {
    let [first, second] = HEART_STEPS;
    if alone {
        "等有人与你同行，这份心意才有去处。".into()
    } else if qingyuan < first {
        format!(
            "再亲近 {} 分，灵儿每次为你疗伤会多 2 点。",
            first - qingyuan
        )
    } else if qingyuan < second {
        format!(
            "灵儿每次疗伤已多 2 点。再亲近 {} 分，一开战她便先为你疗伤 8 点。",
            second - qingyuan
        )
    } else {
        "一开战，灵儿便先为你疗伤 8 点；此后每次疗伤都多 2 点。".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        core::Rng,
        roguelike::narrative::{NarrativeKind, NarrativeRecord},
    };

    #[test]
    fn the_heart_tells_the_next_step_and_what_it_already_brought() {
        assert!(resolve_line(0).contains("再坚定 4 分"));
        assert!(resolve_line(4).contains("再坚定 3 分"));
        assert!(!resolve_line(7).contains("再坚定"));
        assert!(bond_line(1, false).contains("再亲近 3 分"));
        assert!(bond_line(6, false).contains("再亲近 1 分"));
        assert!(!bond_line(20, false).contains("再亲近"));
        assert!(!bond_line(3, true).contains("灵儿"));
    }

    /// The sentences name numbers that the fight decides.
    #[test]
    fn the_heart_promises_what_a_fight_keeps() {
        let mut run = RunState::new(&mut Rng::default());
        run.daoxin = HEART_STEPS[0];
        assert_eq!(run.resolve_burst_mul(), 1.3);
        run.daoxin = HEART_STEPS[1];
        assert_eq!((run.guard_keep_pct(), run.guard_mp_restore()), (20, 6));
        run.narrative_log.push(NarrativeRecord {
            kind: NarrativeKind::Story(0, 0),
            chapter: 0,
            title: String::new(),
            choice: String::new(),
            gains: Vec::new(),
        });
        run.qingyuan = HEART_STEPS[1];
        assert_eq!((run.bond_regen(), run.bond_shield()), (2, 8));
        let (_, _, deed) = introduce(Companion::Linger, &run);
        assert!(
            deed.contains(&(linger_heal(&run) + 2).to_string()),
            "{deed}"
        );
    }
}
