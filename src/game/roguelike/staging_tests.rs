//! Whoever talks is seen, wherever it happens and whatever the screen is like.

use std::f32::consts::FRAC_PI_4;

use super::super::{
    cast::{SetFree, in_line, way_here},
    graph::NodeKind,
    page::{self, Page},
    scene::stage_markers,
    stages::STAGES,
};
use super::*;
use crate::game::core::Rng;

/// What is said to the hero at such a marker.
fn talk(kind: NodeKind, content: usize, run: &RunState) -> Option<RunDialogue> {
    let mut dialogue = RunDialogue::default();
    match kind {
        NodeKind::Event => dialogue.open_event(content, run),
        NodeKind::Story => dialogue.open_story(run.chapter, content),
        NodeKind::Rest => dialogue.open_rest(run),
        NodeKind::Market => dialogue.open_market(run),
        NodeKind::Guide => dialogue.tell("", vec![Page::new("@linger 「走吧。」")], None),
        NodeKind::Boss => dialogue.tell("", page::pages(["@linger 「小心。」"]), None),
        _ => return None,
    }
    Some(dialogue)
}

/// The same talk while it is read, while it waits for an answer, and when each of the answers has brought its gifts.
fn moments(dialogue: &RunDialogue) -> Vec<RunDialogue> {
    let mut all = vec![dialogue.clone()];
    if !dialogue.choices.is_empty() {
        let mut asks = dialogue.clone();
        asks.idx = asks.pages.len() - 1;
        all.push(asks);
    }
    for choice in &dialogue.choices {
        let mut told = dialogue.clone();
        let gains = choice.terms.gains.clone();
        told.pages.push(Page {
            gains,
            ..Page::new("「多谢。」")
        });
        told.idx = told.pages.len() - 1;
        told.resolved = true;
        told.choices.clear();
        all.push(told);
    }
    all
}

#[test]
fn whoever_talks_is_seen_on_every_screen() {
    let mut hidden = Vec::new();
    let mut told = 0;
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let place = Place::shipped(stage.place);
            let mut run = RunState::new(&mut Rng(7));
            (run.chapter, run.stage) = (chapter, index);
            let markers = stage_markers(&mut run, stage, &mut Rng(7));
            let mut scene = RunSceneState::new(run.journey_map(), markers);
            scene.place(&place);
            for marker in &scene.markers {
                let Some(dialogue) = talk(marker.kind, marker.content, &run) else {
                    continue;
                };
                for turn in 0..8 {
                    let away = Vec2::from_angle(turn as f32 * FRAC_PI_4) * 1.5;
                    let Some(hero) = place.ground.nearest_open(marker.at + away, 0.35) else {
                        continue;
                    };
                    for screen in [(1280.0, 720.0), (844.0, 390.0), (390.0, 844.0)] {
                        let canvas = Canvas::fit(Vec2::from(screen)).0;
                        let mut last = None;
                        for mut now in moments(&dialogue) {
                            now.shot = last;
                            let shot = shot(&place, &[hero, marker.at], &[], &canvas, &now);
                            assert!(last.is_none_or(|last: Shot| last.side == shot.side));
                            last = Some(shot);
                            told += 1;
                            if shot.seen < 0.9 {
                                hidden.push(format!(
                                    "{}.{} {:?} from {turn} on {screen:?}, {:?}: {:.2}",
                                    chapter + 1,
                                    index + 1,
                                    marker.kind,
                                    shot.above,
                                    shot.seen
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(told > 2000, "{told}");
    assert!(
        hidden.is_empty(),
        "{} of {told}:\n{}",
        hidden.len(),
        hidden.join("\n")
    );
}

/// Nobody is pushed into a corner for answers that nobody has asked for yet.
#[test]
fn people_stand_in_the_middle_until_answers_come() {
    let mut aside = Vec::new();
    let mut told = 0;
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let place = Place::shipped(stage.place);
            let mut run = RunState::new(&mut Rng(7));
            (run.chapter, run.stage) = (chapter, index);
            let markers = stage_markers(&mut run, stage, &mut Rng(7));
            let mut scene = RunSceneState::new(run.journey_map(), markers);
            scene.place(&place);
            for marker in &scene.markers {
                let Some(dialogue) = talk(marker.kind, marker.content, &run) else {
                    continue;
                };
                let hero = place.ground.nearest_open(marker.at + Vec2::Y * 1.5, 0.35);
                let pair = [hero.expect("ground to talk on"), marker.at];
                let canvas = Canvas::fit(Vec2::new(1280.0, 720.0)).0;
                let shot = shot(&place, &pair, &[], &canvas, &dialogue);
                if shot.above != Above::Nothing {
                    continue;
                }
                told += 1;
                let across = view::height_of(16.0 / 9.0) * 16.0 / 9.0 / shot.zoom;
                let spot = (outline(&place, &pair).center().x - shot.eye.x) / across + 0.5;
                if !(0.3..0.7).contains(&spot) {
                    aside.push(format!(
                        "{}.{} {} {:?}: {spot:.2}",
                        chapter + 1,
                        index + 1,
                        stage.place,
                        marker.kind
                    ));
                }
            }
        }
    }
    assert!(told > 40, "{told}");
    // where a painting ends, the camera ends too
    assert!(
        aside.len() * 8 < told,
        "{} of {told}:\n{}",
        aside.len(),
        aside.join("\n")
    );
}

/// The creature of the sixth chapter walks out of its ring while that is told, and all of it can be seen.
#[test]
fn a_freed_creature_stays_in_the_picture_until_it_has_looked_back() {
    let stage = &STAGES[5][4];
    let place = Place::shipped(stage.place);
    let mut run = RunState::new(&mut Rng(7));
    (run.chapter, run.stage) = (5, 4);
    let mut scene = RunSceneState::new(
        run.journey_map(),
        stage_markers(&mut run, stage, &mut Rng(7)),
    );
    scene.place(&place);
    let boss = scene.markers.iter().find(|m| m.kind == NodeKind::Boss);
    let ring = boss.expect("a boss").at;
    let dialogue = talk(NodeKind::Boss, 0, &run).unwrap();
    for turn in 0..8 {
        let away = Vec2::from_angle(turn as f32 * FRAC_PI_4) * 2.0;
        let hero = place.ground.nearest_open(ring + away, 0.35).unwrap();
        let party = (1..5).map(|i| hero + away * 0.6 * i as f32);
        let people: Vec<Vec2> = std::iter::once(hero).chain(party).collect();
        let [stops, beyond] = SetFree::new(&place, ring, &people).last_seen(&place);
        assert!(place.ground.fits(stops, 0.5), "no ground from {turn}");
        for screen in [(1280.0, 720.0), (844.0, 390.0), (390.0, 844.0)] {
            let canvas = Canvas::fit(Vec2::from(screen)).0;
            let shot = shot(
                &place,
                &[hero, ring, stops, beyond],
                &[],
                &canvas,
                &dialogue,
            );
            assert!(shot.seen > 0.9, "from {turn} on {screen:?}: {}", shot.seen);
        }
    }
}

/// The words that open a stage are about the party: it is in the picture with everybody who came along.
#[test]
fn the_party_is_seen_when_a_stage_opens() {
    let mut hidden = Vec::new();
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let place = Place::shipped(stage.place);
            let mut scene = RunSceneState::default();
            scene.place(&place);
            let hero = scene.at.expect("a start");
            let way = way_here(&place, hero, scene.facing);
            let party = usize::from((chapter, index) > (0, 0)) + chapter.saturating_sub(2).min(2);
            let people: Vec<Vec2> = (0..party).map(|i| way[in_line(i)]).collect();
            let mut dialogue = RunDialogue::default();
            dialogue.open("", vec![Page::new("@linger 「走吧。」")]);
            for screen in [(1280.0, 720.0), (844.0, 390.0), (390.0, 844.0)] {
                let canvas = Canvas::fit(Vec2::from(screen)).0;
                let all: Vec<Vec2> = std::iter::once(hero).chain(people.clone()).collect();
                let shot = shot(&place, &all, &[], &canvas, &dialogue);
                if shot.seen < 0.9 {
                    hidden.push(format!(
                        "{}.{} {} on {screen:?}: {:.2} from {hero} facing {:.0}",
                        chapter + 1,
                        index + 1,
                        stage.place,
                        shot.seen,
                        scene.facing.to_degrees()
                    ));
                }
            }
        }
    }
    assert!(hidden.is_empty(), "{}", hidden.join("\n"));
}

/// Wherever there is a fire, a full party finds seats that are not each other's, the hero's or the fire's.
#[test]
fn everybody_finds_a_seat_at_every_fire() {
    let party = [
        Companion::Linger,
        Companion::SwordSister,
        Companion::SpiritWitch,
    ];
    let mut fires = 0;
    for (chapter, stages) in STAGES.iter().enumerate() {
        for (index, stage) in stages.iter().enumerate() {
            let place = Place::shipped(stage.place);
            let mut run = RunState::new(&mut Rng(7));
            (run.chapter, run.stage) = (chapter, index);
            let markers = stage_markers(&mut run, stage, &mut Rng(7));
            let mut scene = RunSceneState::new(run.journey_map(), markers);
            scene.place(&place);
            for marker in scene.markers.iter().filter(|m| m.kind == NodeKind::Rest) {
                fires += 1;
                for turn in 0..8 {
                    let away = Vec2::from_angle(turn as f32 * FRAC_PI_4) * 1.5;
                    let hero = place.ground.nearest_open(marker.at + away, 0.35);
                    let hero = hero.expect("ground beside the fire");
                    let camp = Camp {
                        fire: Camp::fire_at(&place, marker.at),
                        seat: hero,
                        chosen: None,
                    };
                    let seats = camp.seats(&place, &[], &party, |_| true);
                    let name = format!("{}.{} from {turn}", chapter + 1, index + 1);
                    for (i, seat) in seats.iter().enumerate() {
                        assert!(seat.distance(camp.fire) > 1.0, "{name}: {i} in the fire");
                        assert!(place.ground.fits(*seat, 0.3), "{name}: {i} on no ground");
                        let others = seats.iter().skip(i + 1).chain([&hero]);
                        let near = others.map(|o| o.distance(*seat)).fold(9.0, f32::min);
                        assert!(near > 0.75, "{name}: {i} has {near:.2} m");
                    }
                }
            }
        }
    }
    assert!(fires >= 12, "{fires}");
}
