//! What choices cost and give, and the journal of this life's decisions.
use super::content::{Effect, Outcome};
use super::{Relic, RunCampTactic, RunChapterVow, RunState, skill, skill::SkillId};
use crate::game::core::{PlayerStats, Rng};

/// One thing that changes hands. The interface shows its icon and amount, the journal its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gain {
    Hp(i32),
    HpPct(i32),
    MaxHp(i32),
    Mp(i32),
    MpPct(i32),
    MaxMp(i32),
    Atk(i32),
    Def(i32),
    Gold(i32),
    Potions(i32),
    /// 道心: grows with firm decisions.
    Resolve(i32),
    /// 情缘: grows with care for the companions.
    Bond(i32),
    /// Locals who tell the party what lies ahead.
    Favour(i32),
    Skill(SkillId),
    Relic(Relic),
    AnyRelic,
    Vow(RunChapterVow),
    Tactic(RunCampTactic),
}

impl Gain {
    pub fn icon(self) -> &'static str {
        match self {
            Self::Hp(_) | Self::HpPct(_) | Self::MaxHp(_) => "health",
            Self::Mp(_) | Self::MpPct(_) | Self::MaxMp(_) => "spirit",
            Self::Atk(_) => "attack",
            Self::Def(_) => "defence",
            Self::Gold(_) => "coin",
            Self::Potions(_) => "item",
            Self::Resolve(_) => "resolve",
            Self::Bond(_) => "bond",
            Self::Favour(_) => "guide",
            Self::Skill(_) => "spell",
            Self::Relic(_) | Self::AnyRelic => "relic",
            Self::Vow(_) => "story",
            Self::Tactic(_) => "camp",
        }
    }

    /// What it is called.
    pub fn name(self) -> &'static str {
        match self {
            Self::Hp(_) | Self::HpPct(_) => "气血",
            Self::MaxHp(_) => "气血上限",
            Self::Mp(_) | Self::MpPct(_) => "灵力",
            Self::MaxMp(_) => "灵力上限",
            Self::Atk(_) => "攻击",
            Self::Def(_) => "防御",
            Self::Gold(_) => "铜钱",
            Self::Potions(_) => "灵药",
            Self::Resolve(_) => "道心",
            Self::Bond(_) => "情缘",
            Self::Favour(_) => "沿途照应",
            Self::Skill(_) => "仙术",
            Self::Relic(_) | Self::AnyRelic => "法宝",
            Self::Vow(_) => "誓约",
            Self::Tactic(_) => "营策",
        }
    }

    /// What stands next to the icon.
    pub fn amount(self) -> String {
        match self {
            Self::Hp(0) | Self::Mp(0) => "已满".into(),
            Self::Hp(n) | Self::Mp(n) | Self::Atk(n) | Self::Def(n) | Self::Gold(n) => {
                format!("{n:+}")
            }
            Self::Potions(n) | Self::Resolve(n) | Self::Bond(n) | Self::Favour(n) => {
                format!("{n:+}")
            }
            Self::MaxHp(n) | Self::MaxMp(n) => format!("上限 {n:+}"),
            Self::HpPct(n) | Self::MpPct(n) => format!("{n:+}%"),
            Self::Skill(id) => skill::skill(id).name.into(),
            Self::Relic(relic) => relic.name().into(),
            Self::AnyRelic => "一件法宝".into(),
            Self::Vow(vow) => vow.name().into(),
            Self::Tactic(tactic) => tactic.name().into(),
        }
    }

    /// What it does, for whoever asks.
    pub fn about(self) -> String {
        match self {
            Self::Resolve(_) => {
                "道心：拿定主意，不回头。到 4，绝技重三成；到 7，御守挡得更牢，回灵也更多".into()
            }
            Self::Bond(_) => {
                "情缘：与同伴的情分。越深，灵儿每回合替你疗的伤越多；到 7，一开战她就先替你疗一次"
                    .into()
            }
            Self::Favour(_) => {
                "沿途照应：这一卷里，妖物更难察觉你；攒到 2 次、3 次，卷末的大敌也会弱几分".into()
            }
            Self::Skill(id) => {
                let def = skill::skill(id);
                format!("{}：{}，耗灵力 {}", def.name, def.desc(), def.cost)
            }
            Self::Relic(relic) => format!("{}：{}", relic.name(), relic.desc()),
            Self::AnyRelic => "一件还没有的法宝；都有了则换成 50 文".into(),
            Self::Vow(vow) => format!("{}：{}", vow.name(), vow.record_line()),
            Self::Tactic(tactic) => {
                format!("{}，只管下一战：{}", tactic.name(), tactic.battle_line())
            }
            Self::Potions(_) => "灵药：战斗中喝下，回 40 点气血".into(),
            Self::Atk(_) => "攻击：出剑、仙术与绝技的伤害都随它长".into(),
            Self::Def(_) => "防御：越高，受击时伤得越轻".into(),
            _ => self.text(),
        }
    }

    pub fn text(self) -> String {
        match self {
            Self::MaxHp(n) | Self::MaxMp(n) => format!("{} {n:+}", self.name()),
            _ => format!("{} {}", self.name(), self.amount()),
        }
    }

    pub fn is_loss(self) -> bool {
        matches!(
            self,
            Self::Hp(n) | Self::HpPct(n) | Self::Mp(n) | Self::Gold(n) | Self::Potions(n) if n < 0
        )
    }
}

/// What spirit comes from two sources is told as one sum.
pub fn summed(gains: impl IntoIterator<Item = Gain>) -> Vec<Gain> {
    let mut sum: Vec<Gain> = Vec::new();
    for gain in gains {
        let known = sum.iter_mut().find_map(|had| match (had, gain) {
            (Gain::MaxMp(a), Gain::MaxMp(b)) | (Gain::Mp(a), Gain::Mp(b)) => Some((a, b)),
            _ => None,
        });
        match known {
            Some((had, more)) => *had += more,
            None => sum.push(gain),
        }
    }
    sum
}

/// `gains` in words.
pub fn in_words(gains: &[Gain]) -> String {
    gains
        .iter()
        .map(|g| g.text())
        .collect::<Vec<_>>()
        .join("；")
}

/// What an option asks for and offers, before it is taken.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Terms {
    pub cost: Option<Gain>,
    pub gains: Vec<Gain>,
    /// Chance of success in percent, and what happens otherwise.
    pub risk: Option<(i32, Vec<Gain>)>,
    /// What else will come of it.
    pub note: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cost {
    Free,
    Gold(u32),
    Potion(u32),
    HealthPct(i32),
}

impl Cost {
    pub fn gain(self) -> Option<Gain> {
        match self {
            Self::Free => None,
            Self::Gold(n) => Some(Gain::Gold(-(n as i32))),
            Self::Potion(n) => Some(Gain::Potions(-(n as i32))),
            Self::HealthPct(n) => Some(Gain::HpPct(-n)),
        }
    }

    /// Validate before mutating anything. Rejected choices consume no RNG,
    /// relationship progress, or reward, and leave the choice open.
    pub fn pay(self, stats: &mut PlayerStats) -> Result<Option<Gain>, String> {
        Ok(match self {
            Self::Free => None,
            Self::Gold(n) => {
                if !stats.spend_gold(n) {
                    return Err(format!("还差 {} 文。", n - stats.gold));
                }
                self.gain()
            }
            Self::Potion(n) => {
                if stats.potions < n {
                    return Err(format!("还差 {} 瓶灵药。", n - stats.potions));
                }
                stats.potions -= n;
                self.gain()
            }
            Self::HealthPct(pct) => {
                let n = (stats.max_hp * pct / 100).max(1);
                if stats.hp <= n {
                    return Err(format!("气血要在 {} 以上才撑得住。", n));
                }
                stats.hp -= n;
                Some(Gain::Hp(-n))
            }
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NarrativeKind {
    Event(usize),
    Story(usize, usize),
}

#[derive(Clone, Debug)]
pub struct NarrativeRecord {
    pub kind: NarrativeKind,
    pub chapter: usize,
    pub title: String,
    pub choice: String,
    pub gains: Vec<Gain>,
}

/// Spirit for an art that is taught a second time.
pub const KNOWN_ART: i32 = 2;

/// What an effect promises.
pub fn promise(effect: Effect) -> Vec<Gain> {
    vec![match effect {
        Effect::None => return vec![],
        Effect::Bundle(effects) => return effects.iter().flat_map(|e| promise(*e)).collect(),
        Effect::HealPct(n) => Gain::HpPct(n),
        Effect::RestoreMpPct(n) => Gain::MpPct(n),
        Effect::DamagePct(n) => Gain::HpPct(-n),
        Effect::GainPotions(n) => Gain::Potions(n as i32),
        Effect::GainGold(n) => Gain::Gold(n as i32),
        Effect::LoseGold(n) => Gain::Gold(-(n as i32)),
        Effect::GainAtk(n) => Gain::Atk(n),
        Effect::GainDef(n) => Gain::Def(n),
        Effect::GainMaxHp(n) => Gain::MaxHp(n),
        Effect::GainMaxMp(n) => Gain::MaxMp(n),
        Effect::RandomRelic => Gain::AnyRelic,
        Effect::Relic(relic) => Gain::Relic(relic),
        Effect::LearnSkill(id) => Gain::Skill(id),
    }]
}

/// How a choice moves the hero's heart.
fn heart(outcome: &Outcome) -> impl Iterator<Item = Gain> {
    [
        (outcome.daoxin != 0).then_some(Gain::Resolve(outcome.daoxin)),
        (outcome.qingyuan != 0).then_some(Gain::Bond(outcome.qingyuan)),
    ]
    .into_iter()
    .flatten()
}

pub fn terms(cost: Cost, outcome: &Outcome, chance: f32, failure: Option<&Outcome>) -> Terms {
    Terms {
        cost: cost.gain(),
        gains: promise(outcome.effect)
            .into_iter()
            .chain(heart(outcome))
            .collect(),
        risk: failure.map(|f| ((chance * 100.0).round() as i32, promise(f.effect))),
        note: None,
    }
}

impl RunState {
    pub fn has_settled(&self, kind: NarrativeKind) -> bool {
        self.narrative_log.iter().any(|r| r.kind == kind)
    }

    pub fn narrative_summary(&self) -> String {
        if self.narrative_log.is_empty() {
            return "尚未作过选择".into();
        }
        self.narrative_log
            .iter()
            .map(|record| {
                format!(
                    "卷{} · {}\n选择：{}\n{}",
                    record.chapter + 1,
                    record.title,
                    record.choice,
                    in_words(&record.gains)
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// Chain completion means a paid and resolved choice, not merely seeing
    /// an event. The repaired fox relationship changes its final encounter.
    pub fn resolve_chain(&mut self, index: usize, pick: usize, success: bool) {
        use super::content::*;
        match index {
            EV_FOX1 => {
                self.fox_stage = 1;
                self.fox_kind = if pick == 0 { 1 } else { -1 };
            }
            EV_FOX2_WARM => self.fox_stage = 2,
            EV_FOX2_COLD => {
                self.fox_stage = 2;
                if pick == 0 && success {
                    self.fox_kind = 2;
                }
            }
            EV_FOX3_WARM | EV_FOX3_COLD => self.fox_stage = 3,
            EV_QIN1 => {
                self.qin_stage = 1;
                self.qin_kind = if pick == 0 { 1 } else { -1 };
            }
            EV_QIN2 => self.qin_stage = 2,
            _ => {}
        }
    }

    /// What became of those whose stories crossed the journey, told when it has ended well.
    pub fn side_story_echoes(&self) -> Vec<&'static str> {
        let mut echoes = Vec::new();
        match (self.fox_stage, self.fox_kind) {
            (3, 2) => echoes.push("十里坡没给的那瓶药，你在渡口补上了。阿狸收下了。"),
            (3, k) if k > 0 => echoes.push("十里坡的一瓶灵药，阿狸还了你一路。"),
            (3, _) => echoes.push("那只白狐的腿后来好没好，你没有问过。"),
            (s, k) if s > 0 && k > 0 => echoes.push("你救过的那只白狐，还在什么地方记着你。"),
            (s, _) if s > 0 => echoes.push("十里坡那只白狐望了你很久，你没有停。"),
            _ => {}
        }
        if self.qin_stage >= 2 {
            echoes.push("你去告诉苏弦，雾真的散了，她弹得很像。她笑了笑，背起琴，又上了路。");
        } else if self.qin_stage == 1 {
            echoes.push("赤水渡那支曲子，你只听过上半阕。");
        }
        echoes
    }
}

pub fn apply_outcome(
    outcome: &Outcome,
    stats: &mut PlayerStats,
    run: &mut RunState,
    rng: &mut Rng,
) -> Vec<Gain> {
    run.daoxin += outcome.daoxin;
    run.qingyuan += outcome.qingyuan;
    let mut gains = apply_effect(outcome.effect, stats, run, rng);
    gains.extend(heart(outcome));
    gains
}

/// Does what an effect promises and says what really changed.
pub fn apply_effect(
    effect: Effect,
    stats: &mut PlayerStats,
    run: &mut RunState,
    rng: &mut Rng,
) -> Vec<Gain> {
    let (hp, mp, gold) = (stats.hp, stats.mp, stats.gold);
    vec![match effect {
        Effect::None => return vec![],
        Effect::Bundle(effects) => {
            let gains = effects.iter();
            return summed(gains.flat_map(|effect| apply_effect(*effect, stats, run, rng)));
        }
        Effect::HealPct(pct) => {
            stats.hp = (hp + (stats.max_hp * pct / 100).max(1)).min(stats.max_hp);
            Gain::Hp(stats.hp - hp)
        }
        Effect::RestoreMpPct(pct) => {
            stats.mp = (mp + (stats.max_mp * pct / 100).max(1)).min(stats.max_mp);
            Gain::Mp(stats.mp - mp)
        }
        Effect::DamagePct(pct) => {
            stats.hp = (hp - (stats.max_hp * pct / 100).max(1)).max(1);
            Gain::Hp(stats.hp - hp)
        }
        Effect::GainPotions(n) => {
            stats.potions += n;
            Gain::Potions(n as i32)
        }
        Effect::GainGold(n) => {
            stats.gold += n;
            Gain::Gold(n as i32)
        }
        Effect::LoseGold(n) => {
            stats.gold = gold.saturating_sub(n);
            Gain::Gold(stats.gold as i32 - gold as i32)
        }
        Effect::GainAtk(n) => {
            stats.atk += n;
            Gain::Atk(n)
        }
        Effect::GainDef(n) => {
            stats.def += n;
            Gain::Def(n)
        }
        Effect::GainMaxHp(n) => {
            stats.max_hp += n;
            stats.hp += n;
            Gain::MaxHp(n)
        }
        Effect::GainMaxMp(n) => {
            stats.max_mp += n;
            stats.mp += n;
            Gain::MaxMp(n)
        }
        Effect::RandomRelic => grant_random_relic(stats, run, rng),
        Effect::Relic(relic) => grant_relic(relic, stats, run),
        Effect::LearnSkill(id) if run.skills.contains(&id) => {
            stats.max_mp += KNOWN_ART;
            stats.mp = (mp + KNOWN_ART + (stats.max_mp / 4).max(1)).min(stats.max_mp);
            return vec![Gain::MaxMp(KNOWN_ART), Gain::Mp(stats.mp - mp)];
        }
        Effect::LearnSkill(id) => {
            run.skills.push(id);
            Gain::Skill(id)
        }
    }]
}

/// Grant a relic that is found by chance, or gold when there is none left.
pub fn grant_random_relic(stats: &mut PlayerStats, run: &mut RunState, rng: &mut Rng) -> Gain {
    let unfound = run.unfound_relics();
    if unfound.is_empty() {
        stats.gold += 50;
        return Gain::Gold(50);
    }
    let relic = unfound[rng.range(0, unfound.len() as i32 - 1) as usize];
    grant_relic(relic, stats, run)
}

/// Add a relic and apply its pick-up effects; a second one is worth 40 coins.
pub fn grant_relic(relic: Relic, stats: &mut PlayerStats, run: &mut RunState) -> Gain {
    if run.has_relic(relic) {
        stats.gold += 40;
        return Gain::Gold(40);
    }
    run.relics.push(relic);
    match relic {
        Relic::PeachHairpin => {
            run.qingyuan += 2;
            stats.max_hp += 15;
            stats.hp += 15;
        }
        Relic::HeavenScroll => {
            run.daoxin += 2;
            stats.max_mp += 10;
            stats.mp += 10;
        }
        Relic::StarSand => {
            stats.max_mp += 12;
            stats.mp += 12;
        }
        Relic::GinsengRoot => {
            stats.max_hp += 20;
            stats.hp += 20;
        }
        _ => {}
    }
    Gain::Relic(relic)
}
