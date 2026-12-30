//! Conversations: what is being said, what can be answered, and what an answer does.

use bevy::prelude::*;

use super::super::core::{Intent, PlayerStats, Rng};
use super::super::journey::Companion;
use super::commission;
use super::content::{self, Effect, Outcome};
use super::graph::NodeKind;
use super::narrative::{self, Cost, Gain, NarrativeKind, NarrativeRecord, Terms};
use super::page::{self, Choice, Page};
use super::skill::SkillId;
use super::staging::Shot;
use super::{RunCampTactic, RunChapterVow, RunState};
use crate::game::{journey::MapKind, ui::pieces::relic_picture};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DialogueSource {
    #[default]
    Plain,
    /// The number of one of [`content::EVENTS`].
    Event(usize),
    /// Story scene in the current chapter’s authored sequence.
    Story {
        chapter: usize,
        roll: usize,
    },
    Rest,
    Market,
    /// A local asks for something.
    Errand {
        map: MapKind,
        target: NodeKind,
    },
}

#[derive(Resource, Clone, Default)]
pub struct RunDialogue {
    pub active: bool,
    pub title: String,
    pub pages: Vec<Page>,
    pub idx: usize,
    /// Offered with the last page.
    pub choices: Vec<Choice>,
    /// None at first where a press too many would cost something.
    pub selected: Option<usize>,
    pub source: DialogueSource,
    /// Nothing is left to choose; the remaining pages only have to be read.
    pub resolved: bool,
    /// The picture of what this is about, shown while nobody speaks.
    pub scene: Option<String>,
    /// The words that open a stage: while nobody speaks, the camera shows what they tell about.
    pub opens: bool,
    /// The boss attacks when this is over.
    pub boss_battle_after: bool,
    /// The reward for the boss follows when this is over.
    pub reward_after: bool,
    /// The errand that is done once this is resolved.
    pub pending_commission: Option<(MapKind, NodeKind)>,
    /// Why the last answer was not accepted.
    pub refusal: Option<String>,
    /// A key pressed to read on must not pick an answer as well.
    pub choice_guard_secs: f32,
    /// How the camera shows it, once it is chosen.
    pub shot: Option<Shot>,
}

/// A line below the words.
#[derive(Clone, Debug, PartialEq)]
pub enum Aside {
    Refusal(String),
    About(&'static str),
}

pub fn portrait(face: &str) -> String {
    format!("faces/{face}.webp")
}

impl RunDialogue {
    /// Something that is only told.
    pub fn tell(&mut self, title: &str, pages: Vec<Page>, scene: Option<String>) {
        *self = Self {
            active: true,
            title: title.into(),
            pages,
            resolved: true,
            scene,
            ..default()
        };
    }

    /// How a stage begins.
    pub fn open(&mut self, title: &str, pages: Vec<Page>) {
        self.tell(title, pages, None);
        self.opens = true;
    }

    fn ask(&mut self, title: &str, pages: Vec<Page>, choices: Vec<Choice>, source: DialogueSource) {
        *self = Self {
            active: true,
            title: title.into(),
            pages,
            choices,
            selected: Some(0),
            source,
            ..default()
        };
    }

    /// The answers offer what they will give: spirit, where the hero has the art already.
    pub fn heed_known_arts(&mut self, run: &RunState) {
        for choice in &mut self.choices {
            let gains = std::mem::take(&mut choice.terms.gains).into_iter();
            choice.terms.gains = narrative::summed(gains.map(|gain| match gain {
                Gain::Skill(id) if run.skills.contains(&id) => Gain::MaxMp(narrative::KNOWN_ART),
                gain => gain,
            }));
        }
    }

    pub fn open_errand(&mut self, map: MapKind, target: NodeKind, run: &RunState) {
        let reward = narrative::promise(commission::reward(map));
        let [taken, refused] = commission::answers(run, target);
        let choices = vec![
            Choice::new(
                taken,
                Terms {
                    gains: reward.into_iter().chain([Gain::Favour(1)]).collect(),
                    ..default()
                },
            ),
            Choice::new(refused, Terms::default()),
        ];
        self.ask(
            commission::guide_name(run, map),
            commission::request(run, map, target),
            choices,
            DialogueSource::Errand { map, target },
        );
    }

    pub fn open_event(&mut self, id: usize, run: &RunState) {
        let event = content::event(id);
        let choices = event
            .options
            .iter()
            .enumerate()
            .map(|(pick, option)| {
                let success = Outcome {
                    effect: gift(id, pick, run).unwrap_or(option.success.effect),
                    ..option.success
                };
                let terms = narrative::terms(
                    option.cost,
                    &success,
                    option.chance,
                    option.failure.as_ref(),
                );
                let note = match (id, pick) {
                    (content::EV_FOX2_COLD, 0) => Some("也许她还肯再信你一次"),
                    (content::EV_QIN1, 0) => Some("她会记得这份盘缠"),
                    (content::EV_QIN1, 1) => Some("她会记得有人听完了"),
                    _ => None,
                };
                Choice::new(option.label, Terms { note, ..terms })
            })
            .collect();
        self.ask(
            event.title,
            page::pages(event.lines),
            choices,
            DialogueSource::Event(id),
        );
        self.scene = Some(format!("events/{id:02}.webp"));
    }

    pub fn open_story(&mut self, chapter: usize, roll: usize) {
        let scene = content::pick_story(chapter, roll);
        let choices = scene
            .options
            .iter()
            .map(|o| Choice::new(o.label, narrative::terms(o.cost, &o.outcome, 1.0, None)))
            .collect();
        let mut pages = page::pages(scene.lines);
        pages.push(Page::new(scene.prompt));
        self.ask(
            scene.title,
            pages,
            choices,
            DialogueSource::Story { chapter, roll },
        );
    }

    pub fn open_rest(&mut self, run: &RunState) {
        let choices = run
            .available_camp_tactics()
            .into_iter()
            .map(|tactic| {
                let (label, card) = camp_card(tactic, run);
                let (effects, daoxin, qingyuan) = camp_care(tactic, run);
                let gains = effects
                    .into_iter()
                    .flat_map(narrative::promise)
                    .chain((daoxin > 0).then_some(Gain::Resolve(daoxin)))
                    .chain((qingyuan > 0).then_some(Gain::Bond(qingyuan)))
                    .chain([Gain::Tactic(tactic)])
                    .collect();
                Choice {
                    card: Some(card_picture(card)),
                    about: Some(tactic.battle_line()),
                    ..Choice::new(label, Terms { gains, ..default() })
                }
            })
            .collect();
        let pages = page::pages(run.camp_lines());
        self.ask("营地", pages, choices, DialogueSource::Rest);
    }

    pub fn open_market(&mut self, run: &RunState) {
        self.ask(
            "货摊",
            vec![Page::new(content::market_intro(run.chapter, run.stage))],
            on_the_stall(run),
            DialogueSource::Market,
        );
        self.selected = None;
        // the seller stays beside the words, also while it is told what becomes of the goods
        self.scene = Some(portrait("merchant"));
    }

    /// What stands below the words: why the last answer was not accepted, or else what the chosen card is good for.
    pub fn aside(&self) -> Option<Aside> {
        if let Some(reason) = &self.refusal {
            return Some(Aside::Refusal(reason.clone()));
        }
        if !self.in_choice() {
            return None;
        }
        let about = match self.selected {
            Some(index) => self.choices.get(index)?.about,
            None => Some("挑中一样，再按一下便买下"),
        };
        about.map(Aside::About)
    }

    /// The overlay is waiting for an answer (every page read, unresolved).
    pub fn in_choice(&self) -> bool {
        !self.resolved && self.idx + 1 >= self.pages.len() && !self.choices.is_empty()
    }

    pub fn page(&self) -> Option<&Page> {
        self.pages.get(self.idx)
    }

    /// Shows the answer's consequences; only reading is left.
    fn conclude(&mut self, pages: Vec<Page>, stats: &mut PlayerStats, run: &mut RunState) {
        self.pages.extend(pages);
        if let Some((map, kind)) = self.pending_commission.take() {
            self.pages.extend(commission::thanks(stats, run, map, kind));
        }
        self.resolved = true;
        self.choices.clear();
        self.idx += 1;
    }
}

/// The zither player's farewell gift depends on how they first met.
fn gift(event: usize, pick: usize, run: &RunState) -> Option<Effect> {
    ((event, pick) == (content::EV_QIN2, 0)).then_some(if run.qin_kind > 0 {
        Effect::Bundle(&[
            Effect::LearnSkill(SkillId::SoulLantern),
            Effect::GainMaxMp(6),
        ])
    } else {
        Effect::Bundle(&[
            Effect::LearnSkill(SkillId::MoonHalo),
            Effect::RestoreMpPct(25),
        ])
    })
}

fn camp_card(tactic: RunCampTactic, run: &RunState) -> (&'static str, &'static str) {
    match tactic {
        RunCampTactic::Breath => ("调息养神", "camp_breath"),
        RunCampTactic::SwordGuard if run.party_companions().contains(&Companion::SwordSister) => {
            ("月衡试招", "camp_sword")
        }
        RunCampTactic::SwordGuard => ("对火练剑", "camp_sword"),
        RunCampTactic::LingerWard => ("灵儿护念", "camp_lotus"),
        RunCampTactic::SpiritFocus => ("南瑶凝灵", "camp_drum"),
    }
}

/// What a night does: effects, 道心, 情缘. Growth comes only from the first night at a camp.
fn camp_care(tactic: RunCampTactic, run: &RunState) -> (Vec<Effect>, i32, i32) {
    let rest = run.rest_multiplier();
    let first = !run.camp_scenes_seen.contains(&run.camp_scene_id());
    match tactic {
        RunCampTactic::Breath => (
            vec![Effect::HealPct(50 * rest), Effect::RestoreMpPct(30)],
            0,
            0,
        ),
        RunCampTactic::SwordGuard => {
            let mut effects = vec![Effect::HealPct(10 * rest)];
            effects.extend(first.then_some(Effect::GainAtk(1)));
            (effects, 0, 0)
        }
        RunCampTactic::LingerWard => (vec![Effect::HealPct(30 * rest)], 0, first as i32),
        RunCampTactic::SpiritFocus => (vec![Effect::RestoreMpPct(60)], first as i32, 0),
    }
}

/// How a night of rest went at each camp.
fn quiet_night(run: &RunState) -> &'static str {
    match (run.chapter, run.stage) {
        (0, 3) => "火上温着一壶水，你们一人一口传着喝。话越说越少，呼吸越来越匀。",
        (1, 0) => "你靠着行囊打了个盹。醒来时身上多了一件外衣，火也有人添过了。",
        (1, 3) => "灵儿搭着你的脉，说慢些，再慢些。谁的眼皮一沉，另一个就摇一下铃。",
        (2, 1) => "谁也没有催谁。鞋底烤干了，伤口重新裹过，你们才一个个站起来。",
        (2, 3) => "你们轮流守着火。绳子一直没有解，谁一动，另一个就醒。",
        (3, 2) => "火上温着一壶水，你们和那汉子一人一口传着喝。谁都没说话，呼吸却慢慢匀了。",
        (3, 3) => "你背靠着温热的炉砖打了个盹。醒来时身上多了一件外衣，祠堂里的咳声也轻了。",
        (5, 0) => "灵儿也把手掌贴在地上，贴着贴着就睡着了。你没有叫她。",
        (5, 3) => "你也跟着数。数到第几下记不清了，只知道手脚都暖了过来。",
        (6, 0) => "墙缝里的日头一寸一寸挪过去。再站起来时，手脚都是热的。",
        (6, 2) => "谁也没往水帘那边看。一壶水一人一口传着喝，喝完，呼吸都匀了。",
        (6, 5) => "你靠着行囊，睡一阵醒一阵。每回睁眼，都听见有人低声数着：四个。",
        (6, 7) => "灵儿搭着你的脉，说慢些，再慢些。数到后来，她自己先睡着了。",
        _ => "你们轮流守着火，闭眼调匀呼吸。再站起来时，手脚都是热的。",
    }
}

/// How the night went. The same practice is told in other words the next time.
fn camp_night(tactic: RunCampTactic, run: &RunState) -> &'static str {
    let nights: &[&str] = match tactic {
        RunCampTactic::Breath => return quiet_night(run),
        RunCampTactic::SwordGuard if run.party_companions().contains(&Companion::SwordSister) => &[
            "林月衡不说话，只拿剑鞘点你的破绽。点到第十下，你终于挡住了一次。",
            "林月衡隔着火同你拆了三十招。收剑时她看看自己的袖口，那儿多了一道口子：「这一剑，算你的。」",
            "这回是林月衡先退了半步。她把剑收进鞘里，什么也没说，往你碗里多添了一勺汤。",
        ],
        RunCampTactic::SwordGuard => &[
            "你把火光当作对手，一招一招拆下去。添了三回柴，剑路还在眼前走。",
            "你对着飞起来的火星出剑。起先一颗也碰不着，收剑的时候，点中了两颗。",
        ],
        RunCampTactic::LingerWard => &[
            "灵儿把灵息拢成一只小小的灯罩，轻轻罩在你身上。她的手停得比平时久了一点。",
            "灵儿让你摊开手，在掌心画了一道符。画完了，她没有马上松开。",
            "灵儿靠着你的肩膀，念一段祖母教的口诀。念到后来，声音轻得只有你听得见。",
        ],
        RunCampTactic::SpiritFocus => &[
            "南瑶用鼓槌一下一下敲着膝头，敲到后来，每个人的呼吸都合上了拍子。",
            "南瑶哼起一支寨子里的调子，哼完了才说：「小时候睡不着，我爹就哼这个。」",
            "南瑶把鼓放在当中，叫每个人都把手按在鼓面上。没有人敲，鼓自己轻轻地应着。",
        ],
    };
    nights[run.camp_scenes_seen.len().saturating_sub(1) % nights.len()]
}

pub fn run_dialogue_input(
    mut dialogue: ResMut<RunDialogue>,
    mut intent: ResMut<Intent>,
    mut stats: ResMut<PlayerStats>,
    run: Option<ResMut<RunState>>,
    mut rng: ResMut<Rng>,
    time: Option<Res<Time>>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
) {
    if !dialogue.active {
        return;
    }
    let Some(mut run) = run else {
        dialogue.active = false;
        return;
    };
    if let Some(time) = time {
        dialogue.choice_guard_secs = (dialogue.choice_guard_secs - time.delta_secs()).max(0.0);
    }

    if dialogue.in_choice() {
        let step = (intent.down || intent.right) as i32 - (intent.up || intent.left) as i32;
        let count = dialogue.choices.len() as i32;
        let next = match dialogue.selected {
            Some(index) => index as i32 + step,
            None if step > 0 => 0,
            None => count - 1,
        };
        if step != 0 && (0..count).contains(&next) {
            dialogue.selected = Some(next as usize);
            dialogue.refusal = None;
            dialogue.choice_guard_secs = 0.0;
        }
        if intent.confirm
            && dialogue.choice_guard_secs <= 0.0
            && let Some(pick) = dialogue.selected
        {
            resolve_choice(&mut dialogue, pick, &mut stats, &mut run, &mut rng);
        }
    } else if intent.confirm {
        if dialogue.idx + 1 < dialogue.pages.len() {
            dialogue.idx += 1;
            if interactive.is_some() && dialogue.in_choice() {
                dialogue.choice_guard_secs = 0.24;
            }
        } else {
            dialogue.active = false;
        }
    }
    // Dialogue swallows all input while open.
    intent.clear();
}

/// Settles a story choice through the real resolver without the dialogue UI.
/// Harnesses and tests that start a run mid-journey use it for the first
/// meeting, because companions only join once that choice is resolved.
pub fn settle_story(
    chapter: usize,
    roll: usize,
    pick: usize,
    stats: &mut PlayerStats,
    run: &mut RunState,
    rng: &mut Rng,
) {
    let mut dialogue = RunDialogue::default();
    dialogue.open_story(chapter, roll);
    resolve_choice(&mut dialogue, pick, stats, run, rng);
}

pub(crate) fn resolve_choice(
    dialogue: &mut RunDialogue,
    pick: usize,
    stats: &mut PlayerStats,
    run: &mut RunState,
    rng: &mut Rng,
) {
    match dialogue.source {
        DialogueSource::Plain => {}
        DialogueSource::Event(id) => {
            let option = &content::event(id).options[pick];
            settle(
                dialogue,
                NarrativeKind::Event(id),
                pick,
                option.cost,
                stats,
                run,
                rng,
                |run, rng| {
                    let lucky = rng.chance(option.chance);
                    let mut outcome = match option.failure {
                        Some(failure) if !lucky => failure,
                        _ => option.success,
                    };
                    if let Some(effect) = gift(id, pick, run) {
                        outcome.effect = effect;
                    }
                    (outcome, lucky)
                },
            );
        }
        DialogueSource::Story { chapter, roll } => {
            let option = &content::pick_story(chapter, roll).options[pick];
            settle(
                dialogue,
                NarrativeKind::Story(chapter, roll),
                pick,
                option.cost,
                stats,
                run,
                rng,
                |_, _| (option.outcome, true),
            );
        }
        DialogueSource::Rest => {
            let tactic = run
                .available_camp_tactics()
                .get(pick)
                .copied()
                .unwrap_or(RunCampTactic::Breath);
            let (effects, daoxin, qingyuan) = camp_care(tactic, run);
            run.record_camp_scene();
            run.set_camp_tactic(tactic);
            let mut gains = Vec::new();
            for effect in effects {
                gains.extend(narrative::apply_effect(effect, stats, run, rng));
            }
            run.daoxin += daoxin;
            run.qingyuan += qingyuan;
            gains.extend((daoxin > 0).then_some(Gain::Resolve(daoxin)));
            gains.extend((qingyuan > 0).then_some(Gain::Bond(qingyuan)));
            gains.push(Gain::Tactic(tactic));
            let night = Page::new(camp_night(tactic, run)).with(gains);
            dialogue.conclude(vec![night], stats, run);
        }
        DialogueSource::Market => trade(dialogue, pick, stats, run, rng),
        DialogueSource::Errand { map, target } => {
            let accepted = pick == 0;
            if accepted {
                run.accept_route_commission(target);
            }
            let parting = commission::parting(run, map, accepted);
            dialogue.conclude(vec![parting], stats, run);
        }
    }
}

fn card_picture(card: &str) -> String {
    format!("ui/cards/{card}.webp")
}

fn on_the_stall(run: &RunState) -> Vec<Choice> {
    let wares = content::wares(run).into_iter().map(|ware| {
        let (picture, gains) = match ware.kind {
            content::WareKind::Plain(card) => (card_picture(card), narrative::promise(ware.effect)),
            // its card bears its name
            content::WareKind::Treasure(relic) => (relic_picture(relic), Vec::new()),
        };
        Choice {
            card: Some(picture),
            about: Some(ware.about),
            ..Choice::new(
                ware.name,
                Terms {
                    cost: Cost::Gold(ware.price).gain(),
                    gains,
                    ..default()
                },
            )
        }
    });
    wares
        .chain([Choice::new("告辞", Terms::default())])
        .collect()
}

/// The stall stays open until the hero says goodbye.
fn trade(
    dialogue: &mut RunDialogue,
    pick: usize,
    stats: &mut PlayerStats,
    run: &mut RunState,
    rng: &mut Rng,
) {
    let Some(ware) = content::wares(run).get(pick).copied() else {
        let goodbye = Page::new(content::market_goodbye(run.chapter, run.stage));
        dialogue.conclude(vec![goodbye], stats, run);
        return;
    };
    match Cost::Gold(ware.price).pay(stats) {
        Err(reason) => dialogue.refusal = Some(reason),
        Ok(paid) => {
            let mut gains: Vec<Gain> = paid.into_iter().collect();
            gains.extend(narrative::apply_effect(ware.effect, stats, run, rng));
            dialogue.refusal = None;
            dialogue.pages.push(Page::new(ware.sold).with(gains));
            dialogue.idx = dialogue.pages.len() - 1;
            dialogue.choices = on_the_stall(run);
            if dialogue.choices[pick].label != ware.name {
                // something else lies there now
                dialogue.selected = None;
            }
        }
    }
}

/// Pays for a story's or an event's answer, does what it promises and writes it down, once.
#[allow(clippy::too_many_arguments)]
fn settle(
    dialogue: &mut RunDialogue,
    kind: NarrativeKind,
    pick: usize,
    cost: Cost,
    stats: &mut PlayerStats,
    run: &mut RunState,
    rng: &mut Rng,
    decide: impl FnOnce(&RunState, &mut Rng) -> (Outcome, bool),
) {
    if run.has_settled(kind) {
        let past = Page::new("这件事早已有了结果，你只是又想起了一遍。");
        dialogue.conclude(vec![past], stats, run);
        return;
    }
    let paid = match cost.pay(stats) {
        Ok(paid) => paid,
        Err(reason) => {
            dialogue.refusal = Some(reason);
            return;
        }
    };
    dialogue.refusal = None;
    let (outcome, lucky) = decide(run, rng);
    let mut told = page::pages(outcome.lines);
    if kind == NarrativeKind::Event(content::EV_QIN2) && pick == 0 {
        told.push(Page::new(if run.qin_kind > 0 {
            "@qin_player 摸出一页曲谱，是托人记下来的：「靠你给的盘缠，我把他们一路带到了城墙下。这支引魂的曲子，你收好。」"
        } else {
            "@qin_player 捉住你的手按在弦上，教了一遍指法：「那回你安安静静听完的曲子，就是凝成月轮的灵诀。」"
        }));
    }
    if kind == NarrativeKind::Event(content::EV_FOX_MARSH) {
        told.push(Page::new(if run.fox_kind > 0 {
            "白狐在那头等着，等最后一个人也过来了，才把尾巴一甩，钻进草里。"
        } else {
            "那头的草动了动。白影拖着一条腿，已经走远了。"
        }));
    }
    let mut gains: Vec<Gain> = paid.into_iter().collect();
    gains.extend(narrative::apply_outcome(&outcome, stats, run, rng));
    let title = match kind {
        NarrativeKind::Event(id) => {
            run.resolve_chain(id, pick, lucky);
            if id == content::EV_FOX2_COLD && run.fox_kind == 2 {
                told.push(Page::new(
                    "@fox_spirit=阿狸 她走出几步，又回过头来：「我叫阿狸。下回见了，别只站着看。」",
                ));
            }
            content::event(id).title
        }
        NarrativeKind::Story(chapter, roll) => {
            let vow = RunChapterVow::from_scores(outcome.daoxin, outcome.qingyuan);
            if run.record_chapter_vow(chapter, vow) {
                gains.push(Gain::Vow(vow));
            }
            content::pick_story(chapter, roll).title
        }
    };
    run.narrative_log.push(NarrativeRecord {
        kind,
        chapter: run.chapter,
        title: title.into(),
        choice: dialogue.choices[pick].label.clone(),
        gains: gains.clone(),
    });
    if let Some(last) = told.last_mut() {
        last.gains = gains;
    }
    dialogue.conclude(told, stats, run);
}

#[cfg(test)]
#[path = "narrative_tests.rs"]
mod narrative_tests;

#[cfg(test)]
mod tests {
    use super::super::super::core::{PlayerStats, Rng};
    use super::*;

    fn setup() -> (RunDialogue, PlayerStats, RunState, Rng) {
        let mut rng = Rng::default();
        let run = RunState::new(&mut rng);
        (RunDialogue::default(), PlayerStats::default(), run, rng)
    }

    fn gained(dialogue: &RunDialogue, gain: Gain) -> bool {
        dialogue.pages.iter().any(|page| page.gains.contains(&gain))
    }

    #[test]
    fn first_meeting_joins_linger_only_after_either_resolved_choice() {
        for pick in 0..content::pick_story(0, 0).options.len() {
            let (mut dialogue, mut stats, mut run, mut rng) = setup();
            assert!(run.party_companions().is_empty());
            dialogue.open_story(0, 0);
            assert!(
                run.party_companions().is_empty(),
                "Opening dialogue is not meeting her"
            );
            assert!(!run.has_settled(NarrativeKind::Story(0, 0)));
            resolve_choice(&mut dialogue, pick, &mut stats, &mut run, &mut rng);
            assert!(dialogue.resolved);
            assert!(run.has_settled(NarrativeKind::Story(0, 0)));
            assert_eq!(run.party_companions(), &[Companion::Linger]);
        }
    }

    #[test]
    fn cancellation_without_confirmation_does_not_resolve_first_meeting() {
        let (mut dialogue, stats, run, rng) = setup();
        dialogue.open_story(0, 0);
        dialogue.idx = dialogue.pages.len() - 1;
        let mut app = App::new();
        app.insert_resource(dialogue)
            .insert_resource(run)
            .insert_resource(rng)
            .insert_resource(stats)
            .insert_resource(Intent {
                cancel: true,
                ..default()
            })
            .add_systems(Update, run_dialogue_input);
        app.update();
        assert!(
            app.world()
                .resource::<RunState>()
                .party_companions()
                .is_empty()
        );
        assert!(!app.world().resource::<RunDialogue>().resolved);
        assert!(!app.world().resource::<Intent>().cancel);
    }

    #[test]
    fn an_accepted_errand_is_on_the_list() {
        let (mut dialogue, mut stats, mut run, mut rng) = setup();
        dialogue.open_errand(MapKind::Village, NodeKind::Event, &run);
        assert!(dialogue.choices[0].terms.gains.contains(&Gain::Favour(1)));
        resolve_choice(&mut dialogue, 0, &mut stats, &mut run, &mut rng);
        assert!(run.errand_taken().is_some());
        assert!(dialogue.resolved);
        assert_eq!(dialogue.page().unwrap().who.as_ref().unwrap().1, "采药婶");
    }

    #[test]
    fn asking_the_way_accepts_nothing() {
        let (mut dialogue, mut stats, mut run, mut rng) = setup();
        dialogue.open_errand(MapKind::Village, NodeKind::Event, &run);
        resolve_choice(&mut dialogue, 1, &mut stats, &mut run, &mut rng);
        assert!(run.errand_taken().is_none());
    }

    #[test]
    fn story_choice_records_current_chapter_vow() {
        let (mut dialogue, mut stats, mut run, mut rng) = setup();
        dialogue.open_story(0, 0);
        resolve_choice(&mut dialogue, 0, &mut stats, &mut run, &mut rng);
        assert_eq!(run.current_chapter_vow(), Some(RunChapterVow::Heart));
        assert!(gained(&dialogue, Gain::Vow(RunChapterVow::Heart)));
    }

    #[test]
    fn rest_choice_records_camp_scene_and_next_battle_tactic() {
        let (mut dialogue, mut stats, mut run, mut rng) = setup();
        settle_story(0, 0, 1, &mut PlayerStats::default(), &mut run, &mut rng);
        run.stage = 3;
        stats.hp = 40;
        dialogue.open_rest(&run);
        let pick = dialogue
            .choices
            .iter()
            .position(|choice| choice.label.contains("灵儿护念"))
            .expect("Linger is there");
        let promised = dialogue.choices[pick].terms.gains.clone();
        resolve_choice(&mut dialogue, pick, &mut stats, &mut run, &mut rng);
        assert_eq!(run.active_camp_tactic, Some(RunCampTactic::LingerWard));
        assert_eq!(run.qingyuan, 1);
        assert_eq!(run.camp_scenes_seen.len(), 1);
        assert!(stats.hp > 40);
        for gain in [Gain::Bond(1), Gain::Tactic(RunCampTactic::LingerWard)] {
            assert!(promised.contains(&gain) && gained(&dialogue, gain));
        }
    }

    #[test]
    fn late_rest_unlocks_spirit_focus_tactic() {
        let (mut dialogue, mut stats, mut run, mut rng) = setup();
        settle_story(0, 0, 0, &mut PlayerStats::default(), &mut run, &mut rng);
        run.chapter = 5;
        stats.mp = 1;
        dialogue.open_rest(&run);
        let pick = dialogue
            .choices
            .iter()
            .position(|choice| choice.label.contains("南瑶凝灵"))
            .expect("Nanyao is there");
        resolve_choice(&mut dialogue, pick, &mut stats, &mut run, &mut rng);
        assert_eq!(run.active_camp_tactic, Some(RunCampTactic::SpiritFocus));
        assert_eq!(run.daoxin, 1);
        assert!(stats.mp > 1);
    }

    #[test]
    fn a_ware_too_dear_leaves_the_stall_open_and_the_purse_alone() {
        let (mut dialogue, mut stats, mut run, mut rng) = setup();
        stats.gold = 10;
        dialogue.open_market(&run);
        let pages = dialogue.pages.len();
        resolve_choice(&mut dialogue, 0, &mut stats, &mut run, &mut rng);
        assert_eq!((stats.gold, dialogue.pages.len()), (10, pages));
        assert_eq!(dialogue.refusal.as_deref(), Some("还差 30 文。"));
        assert!(!dialogue.resolved);
    }
}
