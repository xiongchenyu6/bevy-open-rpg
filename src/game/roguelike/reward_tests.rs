use std::{collections::HashSet, mem::discriminant};

use super::super::{ALL_RELICS, CHAPTER_COUNT, CHAPTERS, hex::ALL_HEXES, skill::ALL_SKILLS};
use super::*;
use crate::game::ui::trial::{self, SHAPES, click, enter, point, press, state, strike, wait};

fn journey(rank: FightRank, chapter: usize) -> RunState {
    let mut run = RunState::new(&mut Rng::default());
    run.chapter = chapter;
    run.stage = CHAPTERS[chapter].depth - 1;
    run.current_fight = Some(rank);
    run
}

/// The first frame after a fight, with these offers.
fn after_fight(screen: Vec2, run: RunState, options: &[RewardOption]) -> App {
    let mut app = trial::app(screen);
    app.add_plugins(RewardPlugin)
        .insert_resource(PlayerStats::default())
        .insert_resource(Rng::default())
        .insert_resource(run);
    enter(&mut app, AppState::Reward);
    app.world_mut().resource_mut::<RewardChoices>().options = options.to_vec();
    app
}

const GOLD: RewardOption = RewardOption::Gold(45);
const OFFERS: [RewardOption; 3] = [RewardOption::Atk(2), GOLD, RewardOption::Potions(2)];

fn offered() -> App {
    let run = journey(FightRank::Normal, 0);
    let mut app = after_fight(SHAPES[0], run, &OFFERS);
    wait(&mut app, 0.7);
    app
}

fn chosen(app: &App) -> Option<usize> {
    app.world().resource::<RewardChoices>().selected
}

fn gold(app: &App) -> u32 {
    app.world().resource::<PlayerStats>().gold
}

fn is_taken(app: &App) -> bool {
    app.world().contains_resource::<Taken>()
}

#[test]
fn every_offer_fits_on_every_screen() {
    let relics = ALL_RELICS.map(RewardOption::Relic);
    let marks = ALL_HEXES.map(RewardOption::Hex);
    let arts = ALL_SKILLS.map(RewardOption::Skill);
    let goods = [
        RewardOption::HealHalf,
        RewardOption::MaxHp(120),
        RewardOption::Gold(45_000),
        RewardOption::Atk(120),
        RewardOption::Potions(12),
    ];
    let mixed = [relics[0], marks[0], arts[0]];
    let kinds: [&[RewardOption]; 5] = [&relics, &marks, &arts, &goods, &mixed];
    for screen in SHAPES {
        let run = journey(FightRank::Normal, 0);
        let mut app = after_fight(screen, run, &OFFERS);
        let mut stats = app.world_mut().resource_mut::<PlayerStats>();
        (stats.hp, stats.max_hp) = (4_321, 9_999);
        (stats.mp, stats.max_mp) = (888, 999);
        (stats.potions, stats.gold) = (99, 123_456);
        for options in kinds.iter().flat_map(|kind| kind.chunks(3)) {
            app.world_mut().resource_mut::<RewardChoices>().options = options.to_vec();
            wait(&mut app, 0.7);
            trial::assert_fits(&mut app, &format!("{options:?}"));
        }
    }
}

#[test]
fn every_chapter_that_is_done_fits_on_every_screen() {
    for screen in SHAPES {
        for chapter in 0..CHAPTER_COUNT {
            let run = journey(FightRank::Boss, chapter);
            let mut app = after_fight(screen, run, &OFFERS);
            wait(&mut app, 0.7);
            trial::assert_fits(&mut app, &format!("the end of chapter {chapter}"));
        }
    }
}

#[test]
fn arrows_stay_among_the_offers_and_pointing_previews() {
    let mut app = offered();
    press(&mut app, |keys| keys.left = true);
    assert_eq!(chosen(&app), Some(0));
    for expected in [1, 2, 2].map(Some) {
        press(&mut app, |keys| keys.right = true);
        assert_eq!(chosen(&app), expected);
    }
    point(&mut app, |offer: &Offer| offer.0 == 1);
    assert_eq!((chosen(&app), is_taken(&app)), (Some(1), false));
}

#[test]
fn one_press_takes_what_is_pressed_and_nothing_else() {
    let mut app = offered();
    let before = gold(&app);
    click(&mut app, |offer: &Offer| offer.0 == 1);
    assert_eq!(gold(&app), before + 45);
    for _ in 0..3 {
        press(&mut app, |keys| keys.confirm = true);
        press(&mut app, |keys| keys.right = true);
    }
    assert_eq!((gold(&app), chosen(&app)), (before + 45, Some(1)));
}

#[test]
fn a_digit_takes_its_offer() {
    let mut app = offered();
    let before = gold(&app);
    strike(&mut app, KeyCode::Digit2);
    assert_eq!(gold(&app), before + 45);
}

#[test]
fn the_press_that_ended_the_fight_takes_nothing() {
    let run = journey(FightRank::Normal, 0);
    let mut app = after_fight(SHAPES[0], run, &OFFERS);
    press(&mut app, |keys| keys.confirm = true);
    wait(&mut app, 0.5);
    assert!(!is_taken(&app));
}

#[test]
fn the_answer_is_seen_and_does_not_hold_the_player_up() {
    let mut app = offered();
    press(&mut app, |keys| keys.confirm = true);
    wait(&mut app, 0.4);
    assert_eq!(state(&app), AppState::Reward);
    wait(&mut app, 0.3);
    assert_eq!(state(&app), AppState::RunScene);
    assert!(!is_taken(&app), "the next reward could not be taken");
}

#[test]
fn a_finger_brings_a_scroll_forward_before_it_takes_it() {
    let mut app = offered();
    app.insert_resource(InteractiveInputState::of_a_finger());
    app.world_mut().resource_mut::<RewardChoices>().selected = None;
    for taken in [false, true] {
        click(&mut app, |offer: &Offer| offer.0 == 1);
        assert_eq!((chosen(&app), is_taken(&app)), (Some(1), taken));
    }
}

#[test]
fn a_boss_leads_to_the_next_chapter_and_heals() {
    let mut stats = PlayerStats { hp: 1, ..default() };
    let mut run = journey(FightRank::Boss, 0);
    let to = settle(GOLD, &mut stats, &mut run, &mut Rng::default());
    assert_eq!((to, run.chapter, run.stage), (AppState::NodeMap, 1, 0));
    assert_eq!(stats.hp, stats.max_hp);
    assert_eq!(run.chapter_seals, [0]);
}

#[test]
fn the_heart_decides_how_the_last_chapter_ends() {
    for (resolve, bond, outcome) in [
        (20, 23, RunOutcome::VictoryBoth),
        (19, 31, RunOutcome::VictoryLove),
        (12, 12, RunOutcome::VictoryLove),
        (31, 19, RunOutcome::VictoryResolve),
    ] {
        let mut run = journey(FightRank::Boss, CHAPTER_COUNT - 1);
        (run.daoxin, run.qingyuan) = (resolve, bond);
        end_journey(&mut run);
        assert_eq!((run.outcome, run.current_fight), (Some(outcome), None));
        assert_eq!(run.chapter_seals, [CHAPTER_COUNT - 1]);
    }
}

#[test]
fn everything_taken_changes_what_it_promises() {
    let mut rng = Rng::default();
    let mut run = journey(FightRank::Normal, 0);
    let before = PlayerStats::default();
    let mut stats = PlayerStats {
        hp: 10,
        ..default()
    };
    for option in [
        RewardOption::HealHalf,
        RewardOption::MaxHp(12),
        RewardOption::Atk(2),
        RewardOption::Potions(2),
        GOLD,
        RewardOption::Relic(ALL_RELICS[0]),
        RewardOption::Hex(HexMark::GaleStep),
        RewardOption::Skill(ALL_SKILLS[3]),
    ] {
        if let Some(gain) = option.card(&stats).gain {
            assert!(!gain.amount().is_empty(), "{option:?} says nothing");
        }
        run.current_fight = Some(FightRank::Normal);
        assert_eq!(
            settle(option, &mut stats, &mut run, &mut rng),
            AppState::RunScene
        );
        assert_eq!(run.current_fight, None);
    }
    assert!(stats.hp >= 10 + before.max_hp / 2 + 12);
    assert_eq!(stats.potions, before.potions + 2);
    assert_eq!(stats.gold, before.gold + 45);
    assert!(run.has_relic(ALL_RELICS[0]));
    assert_eq!(run.hexes, [HexMark::GaleStep]);
    assert!(run.skills.contains(&ALL_SKILLS[3]));
}

#[test]
fn the_three_offers_are_of_three_kinds_and_a_hard_fight_brings_a_relic() {
    for seed in 1..400 {
        for rank in [FightRank::Normal, FightRank::Elite, FightRank::Boss] {
            for hp in [20, 87] {
                let stats = PlayerStats {
                    hp,
                    max_hp: 88,
                    ..default()
                };
                let offers = roll_rewards(&journey(rank, 0), &stats, &mut Rng(seed));
                let kinds: HashSet<_> = offers.iter().map(discriminant).collect();
                assert_eq!((offers.len(), kinds.len()), (3, 3), "{offers:?}");
                let relic = matches!(offers[0], RewardOption::Relic(_));
                assert!(relic || rank == FightRank::Normal, "{offers:?}");
                let healing = offers.contains(&RewardOption::HealHalf);
                assert!(
                    !healing || hp == 20 && rank != FightRank::Boss,
                    "{hp} {offers:?}"
                );
            }
        }
    }
}
