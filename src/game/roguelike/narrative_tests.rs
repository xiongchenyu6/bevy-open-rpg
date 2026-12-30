//! Exercise production choice resolution, not a second reward model.
use super::super::narrative::{Cost, Gain, NarrativeKind, apply_effect, in_words};
use super::super::{CHAPTERS, JOURNEY_MARKER_PLANS, Relic, content::WareKind, skill::SkillId};
use super::*;

fn setup() -> (RunDialogue, PlayerStats, RunState, Rng) {
    let mut rng = Rng(42);
    let run = RunState::new(&mut rng);
    let stats = PlayerStats {
        hp: 40,
        mp: 2,
        gold: 100,
        potions: 3,
        ..default()
    };
    (RunDialogue::default(), stats, run, rng)
}

#[test]
fn narrative_paid_options_charge_on_success_and_failure() {
    // every price an event asks
    let contracts = [
        (2, 1, 25),
        (4, 0, 50),
        (7, 0, 20),
        (10, 0, 10),
        (12, 0, 30),
        (content::EV_FOX3_COLD, 1, 40),
        (content::EV_QIN1, 0, 20),
    ];
    for (index, pick, fee) in contracts {
        assert_eq!(content::event(index).options[pick].cost, Cost::Gold(fee));
        for seed in 1..=64 {
            let (mut d, mut stats, mut run, _) = setup();
            let mut rng = Rng(seed);
            let mut predictor = Rng(seed);
            let option = &content::event(index).options[pick];
            let outcome = if predictor.chance(option.chance) {
                option.success
            } else {
                option.failure.unwrap_or(option.success)
            };
            let gain = match outcome.effect {
                Effect::GainGold(n) => n,
                _ => 0,
            };
            d.open_event(index, &run);
            resolve_choice(&mut d, pick, &mut stats, &mut run, &mut rng);
            assert!(d.resolved);
            assert_eq!(stats.gold, 100 - fee + gain, "event {index}, seed {seed}");
            let paid = Gain::Gold(-(fee as i32));
            assert!(d.pages.iter().any(|page| page.gains.contains(&paid)));
        }
    }
}

#[test]
fn narrative_unaffordable_choices_do_not_change_progress_or_rng() {
    for (index, pick) in [(4, 0), (content::EV_FOX1, 0), (content::EV_QIN1, 0)] {
        let (mut d, mut stats, mut run, mut rng) = setup();
        stats.gold = 0;
        stats.potions = 0;
        d.open_event(index, &run);
        let before = rng.0;
        resolve_choice(&mut d, pick, &mut stats, &mut run, &mut rng);
        assert!(!d.resolved);
        assert!(d.refusal.is_some());
        assert_eq!(rng.0, before);
        assert_eq!(stats.gold, 0);
        assert_eq!(stats.potions, 0);
        assert_eq!(run.fox_stage, 0);
        assert_eq!(run.qin_stage, 0);
        assert!(run.narrative_log.is_empty());
        assert_eq!((run.qingyuan, run.daoxin), (0, 0));
        // The free alternative remains usable after rejection.
        resolve_choice(&mut d, 1, &mut stats, &mut run, &mut rng);
        assert!(d.resolved);
        assert!(d.refusal.is_none());
    }
}

#[test]
fn a_second_chance_with_the_fox_changes_its_last_meeting() {
    let (mut d, mut stats, mut run, mut rng) = setup();
    d.open_event(content::EV_FOX1, &run);
    resolve_choice(&mut d, 1, &mut stats, &mut run, &mut rng);
    run.chapter = 2;
    assert_eq!(run.side_story(), Some(content::EV_FOX2_COLD));
    d.open_event(content::EV_FOX2_COLD, &run);
    let before = stats.potions;
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    assert_eq!(stats.potions, before - 1);
    assert_eq!(run.fox_kind, 2);
    run.chapter = 6;
    assert_eq!(run.side_story(), Some(content::EV_FOX3_WARM));
    d.open_event(content::EV_FOX3_WARM, &run);
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    assert!(run.has_relic(Relic::BreathSoil));
    assert_eq!(run.fox_stage, 3);
    assert!(run.side_story_echoes().iter().any(|s| s.contains("补上了")));
}

#[test]
fn narrative_qin_patron_and_listener_receive_different_reunion_skills() {
    for (first, expected) in [(0, SkillId::SoulLantern), (1, SkillId::MoonHalo)] {
        let (mut d, mut stats, mut run, mut rng) = setup();
        run.chapter = 2;
        d.open_event(content::EV_QIN1, &run);
        resolve_choice(&mut d, first, &mut stats, &mut run, &mut rng);
        assert_eq!(stats.gold, if first == 0 { 80 } else { 100 });
        run.chapter = 6;
        assert_eq!(run.side_story(), Some(content::EV_QIN2));
        d.open_event(content::EV_QIN2, &run);
        assert!(d.choices[0].terms.gains.contains(&Gain::Skill(expected)));
        resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
        assert!(run.skills.contains(&expected));
        assert_eq!(run.qin_stage, 2);
        assert!(
            run.side_story_echoes()
                .iter()
                .any(|s| s.contains("雾真的散了"))
        );
    }
}

#[test]
fn narrative_replayed_scene_and_event_never_pay_twice_or_charge_twice() {
    let (mut d, mut stats, mut run, mut rng) = setup();
    d.open_story(0, 0);
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    let first = (stats.max_hp, stats.potions, run.qingyuan, rng.0);
    d.open_story(0, 0);
    resolve_choice(&mut d, 1, &mut stats, &mut run, &mut rng);
    assert_eq!((stats.max_hp, stats.potions, run.qingyuan, rng.0), first);
    d.open_event(content::EV_QIN1, &run);
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    let first = (stats.gold, stats.max_mp, run.qingyuan, rng.0);
    d.open_event(content::EV_QIN1, &run);
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    assert_eq!((stats.gold, stats.max_mp, run.qingyuan, rng.0), first);
    assert_eq!(run.narrative_log.len(), 2);
    assert!(run.has_settled(NarrativeKind::Story(0, 0)));
}

#[test]
fn what_is_told_is_what_was_really_gained() {
    let (_, mut stats, mut run, mut rng) = setup();
    stats.hp = stats.max_hp;
    stats.mp = stats.max_mp;
    let full = [
        (Effect::HealPct(30), Gain::Hp(0)),
        (Effect::RestoreMpPct(30), Gain::Mp(0)),
    ];
    for (effect, gain) in full {
        let real = apply_effect(effect, &mut stats, &mut run, &mut rng);
        assert_eq!(real, [gain]);
        assert_eq!(gain.amount(), "已满");
    }
    run.skills.push(SkillId::MoonHalo);
    let mp = stats.max_mp;
    apply_effect(
        Effect::LearnSkill(SkillId::MoonHalo),
        &mut stats,
        &mut run,
        &mut rng,
    );
    assert_eq!(stats.max_mp, mp + 2);
    assert_eq!(run.skills.len(), 1);
    apply_effect(
        Effect::Relic(Relic::SpiritPendant),
        &mut stats,
        &mut run,
        &mut rng,
    );
    let gold = stats.gold;
    let second = apply_effect(
        Effect::Relic(Relic::SpiritPendant),
        &mut stats,
        &mut run,
        &mut rng,
    );
    assert_eq!(stats.gold, gold + 40);
    assert_eq!(run.relics.len(), 1);
    assert_eq!(second, [Gain::Gold(40)]);
}

#[test]
fn narrative_blood_cost_requires_health_and_never_grants_free_attack() {
    let (mut d, mut stats, mut run, mut rng) = setup();
    stats.hp = 1;
    d.open_event(15, &run);
    let atk = stats.atk;
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    assert_eq!(stats.atk, atk);
    assert_eq!(stats.hp, 1);
    assert!(!d.resolved);
    stats.hp = stats.max_hp;
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    assert_eq!(stats.hp, stats.max_hp - (stats.max_hp * 12 / 100).max(1));
    assert_eq!(stats.atk, atk + 2);
}

#[test]
fn narrative_local_commission_waits_for_affordable_resolved_choice() {
    let (mut d, mut stats, mut run, mut rng) = setup();
    stats.gold = 0;
    run.accept_route_commission(NodeKind::Event);
    d.open_event(12, &run);
    d.pending_commission = Some((MapKind::RiverTown, NodeKind::Event));
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    assert!(!run.is_route_commission_completed());
    assert!(d.pending_commission.is_some());
    resolve_choice(&mut d, 1, &mut stats, &mut run, &mut rng);
    assert!(run.is_route_commission_completed());
    assert_eq!(stats.gold, 25);
    assert_eq!(run.route_contacts_helped, 1);
}

#[test]
fn narrative_market_commission_completes_only_after_goodbye() {
    let (mut d, mut stats, mut run, mut rng) = setup();
    run.accept_route_commission(NodeKind::Market);
    d.open_market(&run);
    d.pending_commission = Some((MapKind::Capital, NodeKind::Market));
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    assert!(!run.is_route_commission_completed());
    assert_eq!(stats.gold, 60);
    resolve_choice(&mut d, 3, &mut stats, &mut run, &mut rng);
    assert!(run.is_route_commission_completed());
    assert_eq!(stats.gold, 95);
    assert!(d.resolved);
}

#[test]
fn a_press_too_many_at_a_stall_neither_buys_nor_leaves() {
    let (mut stall, stats, run, rng) = setup();
    stall.open_market(&run);
    let mut app = App::new();
    app.insert_resource(stall)
        .insert_resource(stats)
        .insert_resource(run)
        .insert_resource(rng)
        .init_resource::<Intent>()
        .add_systems(Update, run_dialogue_input);
    let mut press = |key: fn(&mut Intent)| {
        key(&mut app.world_mut().resource_mut::<Intent>());
        app.update();
        let (stall, stats) = (
            app.world().resource::<RunDialogue>(),
            app.world().resource::<PlayerStats>(),
        );
        (stall.selected, stall.resolved, stats.gold)
    };
    let confirm = |intent: &mut Intent| intent.confirm = true;
    assert_eq!(press(confirm), (None, false, 100));
    assert_eq!(press(|intent| intent.right = true), (Some(0), false, 100));
    assert_eq!(press(confirm), (Some(0), false, 60));
    for _ in 0..3 {
        press(|intent| intent.right = true);
    }
    assert_eq!(press(confirm), (Some(3), true, 60));
}

#[test]
fn a_treasure_is_sold_once_and_makes_room_for_something_plain() {
    let (mut d, mut stats, mut run, mut rng) = setup();
    (run.chapter, run.stage, stats.gold) = (1, 2, 200);
    d.open_market(&run);
    let labels = |d: &RunDialogue| {
        d.choices
            .iter()
            .map(|c| c.label.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(&d), ["灵药", "定神香", "灵犀佩", "告辞"]);
    resolve_choice(&mut d, 2, &mut stats, &mut run, &mut rng);
    assert!(run.has_relic(Relic::SpiritPendant));
    assert_eq!(stats.gold, 80);
    assert_eq!(labels(&d), ["灵药", "定神香", "淬体丹", "告辞"]);
}

#[test]
fn every_stall_has_its_own_goods_and_nobody_sells_what_is_given() {
    let mut run = RunState::new(&mut Rng(3));
    let mut treasures = Vec::new();
    for (chapter, plans) in JOURNEY_MARKER_PLANS.iter().enumerate() {
        for (stage, plan) in plans.iter().enumerate() {
            if !plan.contains(&NodeKind::Market) {
                continue;
            }
            (run.chapter, run.stage) = (chapter, stage);
            let wares = content::wares(&run);
            for (i, ware) in wares.iter().enumerate() {
                assert!(wares[..i].iter().all(|other| other.kind != ware.kind));
                if let WareKind::Treasure(relic) = ware.kind {
                    assert_eq!(relic.giver(), None, "{} is handed over", relic.name());
                    assert!(!treasures.contains(&relic), "{} twice", relic.name());
                    treasures.push(relic);
                }
            }
        }
    }
    assert_eq!(treasures.len(), 7);
}

fn promised(d: &RunDialogue, pick: usize) -> String {
    in_words(&d.choices[pick].terms.gains)
}

fn cost(cost: Cost) -> String {
    in_words(&cost.gain().into_iter().collect::<Vec<_>>())
}

#[test]
#[ignore = "every choice with its terms and its real result, for review; writes choices.csv"]
fn narrative_reward_audit() {
    let mut rows = vec!["kind,chapter,title,choice,cost,preview,result".to_string()];
    let quote = |s: String| format!("\"{}\"", s.replace('"', "\"\"").replace('\n', " / "));
    for chapter in 0..super::super::CHAPTER_COUNT {
        for roll in 0..content::story_count(chapter) {
            for pick in 0..2 {
                let (mut d, mut stats, mut run, mut rng) = setup();
                run.chapter = chapter;
                d.open_story(chapter, roll);
                let preview = promised(&d, pick);
                let option = content::pick_story(chapter, roll).options[pick];
                resolve_choice(&mut d, pick, &mut stats, &mut run, &mut rng);
                assert!(d.resolved);
                let record = run.narrative_log.last().unwrap();
                rows.push(format!(
                    "story,{},{},{},{},{},{}",
                    chapter + 1,
                    quote(record.title.clone()),
                    quote(record.choice.clone()),
                    quote(cost(option.cost)),
                    quote(preview),
                    quote(narrative::in_words(&record.gains))
                ));
            }
        }
    }
    for event in &content::EVENTS {
        for pick in 0..2 {
            let (mut d, mut stats, mut run, mut rng) = setup();
            if event.id == content::EV_QIN2 {
                run.qin_kind = 1;
            }
            d.open_event(event.id, &run);
            let preview = promised(&d, pick);
            resolve_choice(&mut d, pick, &mut stats, &mut run, &mut rng);
            assert!(d.resolved);
            let record = run.narrative_log.last().unwrap();
            rows.push(format!(
                "event,1,{},{},{},{},{}",
                quote(record.title.clone()),
                quote(record.choice.clone()),
                quote(cost(event.options[pick].cost)),
                quote(preview),
                quote(narrative::in_words(&record.gains))
            ));
        }
    }
    let path = crate::game::core::write_table("choices.csv", &(rows.join("\n") + "\n"));
    eprintln!("{} choices saved to {path}", rows.len() - 1);
}

#[test]
fn a_known_art_is_offered_as_what_it_gives() {
    let mut rng = Rng(1);
    let mut run = RunState::new(&mut rng);
    let mut d = RunDialogue::default();
    d.open_story(1, 0);
    let taught = |d: &RunDialogue| {
        let mut gains = d.choices.iter().flat_map(|choice| &choice.terms.gains);
        gains.any(|gain| matches!(gain, Gain::Skill(_)))
    };
    let spirit = |d: &RunDialogue| -> i32 {
        let gains = d.choices[0].terms.gains.iter();
        gains
            .filter_map(|gain| match gain {
                Gain::MaxMp(n) => Some(*n),
                _ => None,
            })
            .sum()
    };
    assert!(taught(&d));
    d.heed_known_arts(&run);
    assert!(taught(&d), "nobody knows it yet");
    let before = spirit(&d);
    run.skills = super::super::skill::ALL_SKILLS.to_vec();
    d.heed_known_arts(&run);
    assert!(!taught(&d));
    assert_eq!(spirit(&d), before + narrative::KNOWN_ART);
}

#[test]
fn spirit_from_an_art_and_from_the_deed_is_one_sum() {
    let (mut d, mut stats, mut run, mut rng) = setup();
    run.skills = super::super::skill::ALL_SKILLS.to_vec();
    d.open_story(5, 0);
    d.heed_known_arts(&run);
    let sums = |gains: &[Gain]| gains.iter().filter(|g| matches!(g, Gain::MaxMp(_))).count();
    assert_eq!(sums(&d.choices[0].terms.gains), 1);
    let before = stats.max_mp;
    resolve_choice(&mut d, 0, &mut stats, &mut run, &mut rng);
    let told = d.pages.iter().flat_map(|page| &page.gains).copied();
    let told: Vec<Gain> = told.filter(|g| matches!(g, Gain::MaxMp(_))).collect();
    assert_eq!(told, [Gain::MaxMp(stats.max_mp - before)]);
}

/// Whoever hands something over does not hand over what the hero has found somewhere else.
#[test]
fn a_present_is_not_found_before_it_is_given() {
    let given = |effect| match effect {
        Effect::Relic(relic) => Some(relic),
        _ => None,
    };
    for (chapter, def) in CHAPTERS.iter().enumerate() {
        for roll in 0..def.depth {
            let options = content::pick_story(chapter, roll).options.iter();
            for relic in options.filter_map(|o| given(o.outcome.effect)) {
                assert_eq!(relic.giver(), Some(chapter), "{}", relic.name());
            }
        }
    }
    for option in content::EVENTS.iter().flat_map(|event| event.options) {
        if let Some(relic) = given(option.success.effect) {
            assert!(relic.giver().is_some(), "{}", relic.name());
        }
    }
    let mut rng = Rng(3);
    let mut run = RunState::new(&mut rng);
    let mut stats = PlayerStats::default();
    while !matches!(
        narrative::grant_random_relic(&mut stats, &mut run, &mut rng),
        Gain::Gold(_)
    ) {}
    assert!(run.relics.iter().all(|relic| relic.giver().is_none()));
    run.chapter = CHAPTERS.len() - 1;
    let late = run.unfound_relics();
    assert!(late.contains(&Relic::SoulLantern) && !late.contains(&Relic::BreathSoil));
}
