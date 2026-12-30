use super::super::{CHAPTER_COUNT, CHAPTERS, RunState, content::EVENTS, title::TitlePlugin};
use super::*;
use crate::game::{
    core::{PlayerStats, Rng},
    ui::trial::{self, SHAPES, click, enter, point, press, state, wait},
};

fn record(chapter: usize, title: &str, choice: &str, gains: &[Gain]) -> NarrativeRecord {
    NarrativeRecord {
        kind: NarrativeKind::Event(1),
        chapter,
        title: title.into(),
        choice: choice.into(),
        gains: gains.to_vec(),
    }
}

/// A life in which everything happened that can happen, in the longest words there are.
fn full(outcome: RunOutcome) -> RunState {
    let mut run = RunState::new(&mut Rng::default());
    run.outcome = Some(outcome);
    run.chapter = CHAPTER_COUNT - 1;
    run.stage = CHAPTERS[run.chapter].depth - 1;
    run.play_seconds = 99.8 * 3600.0;
    run.fights_won = 1_234;
    run.route_contacts_helped = 123;
    run.route_puzzles_solved = 123;
    run.felled = "这回倒在照影国师手下。重手先御守，守住了还能反击。它怕土，也怕暗。".into();
    (run.fox_stage, run.fox_kind, run.qin_stage) = (3, 2, 2);
    let mut titles: Vec<&str> = EVENTS.iter().map(|event| event.title).collect();
    let mut choices: Vec<&str> = EVENTS
        .iter()
        .flat_map(|event| event.options.iter().map(|option| option.label))
        .chain(
            content::STORY_SCENES
                .iter()
                .flat_map(|scene| scene.options.iter().map(|option| option.label)),
        )
        .collect();
    for texts in [&mut titles, &mut choices] {
        texts.sort_by_key(|text| std::cmp::Reverse(text.chars().count()));
    }
    run.narrative_log = (0..3)
        .map(|i| record(i, titles[i], choices[i], &[Gain::Resolve(1)]))
        .collect();
    run
}

/// A life that ended before anything happened.
fn empty(outcome: RunOutcome) -> RunState {
    let mut run = RunState::new(&mut Rng::default());
    run.outcome = Some(outcome);
    run
}

fn ended(screen: Vec2, run: RunState) -> App {
    let mut app = trial::app(screen);
    app.add_plugins((EndingPlugin, TitlePlugin))
        .insert_resource(PlayerStats::default())
        .insert_resource(Rng::default())
        .insert_resource(run);
    enter(&mut app, AppState::Ending);
    app
}

fn confirm(app: &mut App) {
    press(app, |keys| keys.confirm = true);
}

const VICTORIES: [RunOutcome; 3] = [
    RunOutcome::VictoryLove,
    RunOutcome::VictoryResolve,
    RunOutcome::VictoryBoth,
];

#[test]
fn every_page_of_every_victory_fits_on_every_screen() {
    for screen in SHAPES {
        for outcome in VICTORIES {
            for run in [full(outcome), empty(outcome)] {
                let mut app = ended(screen, run);
                wait(&mut app, 0.5);
                loop {
                    confirm(&mut app);
                    wait(&mut app, 0.5);
                    let telling = app.world().resource::<Telling>();
                    assert!(telling.secs >= telling.done, "it is not all told");
                    let page = telling.page;
                    trial::assert_fits(&mut app, &format!("page {page} of {outcome:?}"));
                    if page + 1 == app.world().resource::<Telling>().pages {
                        break;
                    }
                    confirm(&mut app);
                }
            }
        }
    }
}

#[test]
fn every_defeat_fits_on_every_screen() {
    for screen in SHAPES {
        for run in [full(RunOutcome::Defeat), empty(RunOutcome::Defeat)] {
            let mut app = ended(screen, run);
            wait(&mut app, 1.5);
            trial::assert_fits(&mut app, "a defeat");
        }
    }
}

#[test]
fn the_first_press_shows_everything_and_the_next_one_goes_on() {
    let mut app = ended(SHAPES[0], full(RunOutcome::VictoryLove));
    wait(&mut app, 0.5);
    confirm(&mut app);
    wait(&mut app, HURRY + 0.1);
    let telling = app.world().resource::<Telling>();
    assert!(telling.secs >= telling.done);
    assert_eq!(state(&app), AppState::Ending);
    confirm(&mut app);
    app.update();
    assert_eq!(state(&app), AppState::Title);
    assert!(!app.world().contains_resource::<RunState>());
}

#[test]
fn on_a_phone_the_page_is_turned_first() {
    let mut app = ended(SHAPES[2], full(RunOutcome::VictoryLove));
    wait(&mut app, 0.5);
    for page in [0, 1] {
        confirm(&mut app);
        wait(&mut app, HURRY + 0.1);
        assert_eq!(app.world().resource::<Telling>().page, page);
        confirm(&mut app);
        app.update();
    }
    assert_eq!(state(&app), AppState::Title);
}

#[test]
fn the_press_that_ended_the_fight_does_not_hurry_the_ending() {
    let mut app = ended(SHAPES[0], full(RunOutcome::VictoryLove));
    confirm(&mut app);
    assert_eq!(app.world().resource::<Telling>().haste, 0.0);
}

#[test]
fn a_defeat_leads_back_to_the_lost_fight_or_to_the_title() {
    let choices: [(fn(&mut App), AppState); 5] = [
        (confirm, AppState::RunScene),
        (|app| press(app, |keys| keys.cancel = true), AppState::Title),
        (
            |app| {
                press(app, |keys| keys.down = true);
                confirm(app);
            },
            AppState::Title,
        ),
        (
            |app| click(app, |choice: &Choice| choice.0 == 1),
            AppState::Title,
        ),
        (
            |app| {
                point(app, |choice: &Choice| choice.0 == 1);
                click(app, |choice: &Choice| choice.0 == 0);
            },
            AppState::RunScene,
        ),
    ];
    for (choose, there) in choices {
        let mut app = ended(SHAPES[0], full(RunOutcome::Defeat));
        wait(&mut app, 0.3);
        choose(&mut app);
        app.update();
        assert_eq!(state(&app), there);
        assert!(!app.world().contains_resource::<Farewell>());
    }
    let mut app = ended(SHAPES[0], full(RunOutcome::Defeat));
    wait(&mut app, 0.3);
    confirm(&mut app);
    let run = app.world().resource::<RunState>();
    assert_eq!(
        (run.outcome, run.fights_won),
        (None, 1_234),
        "the journey goes on"
    );
}

#[test]
fn an_ending_remembers_the_three_decisions_that_weighed_most() {
    let log = [
        record(0, "一", "甲", &[Gain::Gold(5)]),
        record(1, "二", "乙", &[Gain::Resolve(2)]),
        record(1, "三", "丙", &[Gain::Bond(1)]),
        record(2, "四", "丁", &[Gain::Bond(1)]),
        record(3, "五", "戊", &[]),
        record(4, "六", "己", &[Gain::Resolve(1)]),
    ];
    let titles = |log: &[NarrativeRecord]| -> Vec<String> {
        let points = turning_points(log);
        points.iter().map(|record| record.title.clone()).collect()
    };
    assert_eq!(titles(&log), ["二", "四", "六"]);
    assert_eq!(
        titles(&log[..3]),
        ["一", "二", "三"],
        "in the order they were taken"
    );
    assert_eq!(titles(&log[..1]), ["一"]);
    assert!(titles(&[]).is_empty());
}

#[test]
fn time_is_told_the_way_one_says_it() {
    assert_eq!(spent(0.0), "1 分钟");
    assert_eq!(spent(125.0), "2 分钟");
    assert_eq!(spent(7_200.0), "2 小时");
    assert_eq!(spent(5_040.0), "1 小时 24 分");
}

#[test]
fn numbers_are_said_before_their_measure_word() {
    let said = [1, 2, 10, 12, 20, 22, 99, 100].map(counted);
    let expected = ["一", "两", "十", "十二", "二十", "二十二", "九十九", "上百"];
    assert_eq!(said, expected);
}

#[test]
fn a_defeat_says_kindly_how_far_this_life_came() {
    let mut run = empty(RunOutcome::Defeat);
    assert_eq!(kindly(&run), "这一路，你才刚走出客栈，路还长着呢。");
    run.fights_won = 2;
    assert_eq!(kindly(&run), "这一路，你才刚走出客栈，打赢两场恶战。");
    run.stage = 1;
    run.route_contacts_helped = 1;
    let place = run.journey_beat().place;
    assert_eq!(
        kindly(&run),
        format!("这一路，你走到了{place}，打赢两场恶战，帮过一个人。")
    );
}
