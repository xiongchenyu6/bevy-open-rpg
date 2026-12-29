//! The journal: where the journey stands, and every decision of this life, the newest first.

use bevy::prelude::*;

use super::{
    Life,
    layout::{self, Layout, NAMES, Side},
    pieces::{self, BESIDE, Plate, column, row, square},
};
use crate::game::{
    roguelike::{
        CHAPTER_CLEAR_REWARDS, CHAPTERS, RunState, content,
        event::portrait,
        narrative::{NarrativeKind, NarrativeRecord},
    },
    ui::{
        CORAL, GOLD, JADE, ON_PAPER, ON_PAPER_DIM, Tooltip, VIOLET,
        ink::{Brush, Drawn, Kit},
        pieces::{Ground, gain_tag, stamp, tag},
    },
};

pub fn write(
    leaf: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    life: &Life,
    side: Side,
    wait: f32,
) {
    let begun = !life.run.narrative_log.is_empty();
    // where nothing is written yet there is all the more to see
    let written = begun || side == Side::Left;
    let dark = if written {
        pieces::FAINT
    } else {
        pieces::STRONG
    };
    pieces::drawing(leaf, kit, "boat", side, dark);
    if at.single {
        pieces::scrolled(leaf, kit, at, side, 16.0, |page, kit| {
            standing(page, kit, at, life, wait);
            pieces::divide(page, kit);
            chronicle(page, kit, at, life.run, wait);
        });
        return;
    }
    match side {
        Side::Left => {
            leaf.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(at.body * 0.8),
                ..pieces::placed(at.written(side))
            })
            .with_children(|page| standing(page, kit, at, life, wait));
        }
        Side::Right if begun => pieces::scrolled(leaf, kit, at, side, 18.0, |page, kit| {
            chronicle(page, kit, at, life.run, wait);
        }),
        Side::Right => {
            pieces::inscription(leaf, kit, at, side, NOTHING);
        }
    }
}

/// Before the first decision.
const NOTHING: [&str; 2] = ["故事才刚刚开头", "第一笔还没落下"];

/// `第三卷 · 苏州江灯` is the third book and what it is called.
fn volume(chapter: usize) -> (&'static str, &'static str) {
    let title = CHAPTERS[chapter.min(CHAPTERS.len() - 1)].title;
    title.split_once(" · ").unwrap_or(("", title))
}

/// The chapter that is being lived, what is to be done, and what has been done so far.
fn standing(page: &mut ChildSpawnerCommands, kit: &mut Kit, at: &Layout, life: &Life, wait: f32) {
    let run = life.run;
    let (number, name) = volume(run.chapter);
    // more is written below this picture than below the others
    let at = &if at.short {
        at.with_plate(0.74)
    } else {
        at.clone()
    };
    pieces::plate(
        page,
        kit,
        at,
        Plate {
            picture: life.place.clone(),
            // the paintings of places are wide
            part: (Vec2::new(0.19, 0.0), Vec2::new(0.62, 1.0)),
            before: number,
            name,
        },
        wait,
        |_, _, _| {},
    );
    let beat = run.journey_beat();
    page.spawn(column(2.0)).with_children(|now| {
        now.spawn(kit.title(beat.title, NAMES, ON_PAPER));
        pieces::prose(now, kit, beat.objective, at.line(), at.body, ON_PAPER);
    });
    page.spawn(Node {
        flex_wrap: FlexWrap::Wrap,
        row_gap: Val::Px(6.0),
        ..row(24.0)
    })
    .with_children(|figures| {
        let done = [
            ("fight", CORAL, run.fights_won, "打赢的架"),
            ("puzzle", VIOLET, run.route_puzzles_solved, "解开的机关"),
            ("guide", JADE, run.route_contacts_helped, "帮过的乡人"),
        ];
        for (icon, colour, number, about) in done.into_iter().filter(|done| done.2 > 0) {
            tag(
                figures,
                kit,
                Ground::Paper,
                icon,
                colour,
                number.to_string(),
                about,
            );
        }
        let time = on_the_road(run.play_seconds);
        tag(
            figures,
            kit,
            Ground::Paper,
            // two footprints
            "flee",
            GOLD,
            time,
            "在路上的时间",
        );
    });
    if !run.chapter_seals.is_empty() {
        page.spawn(row(10.0)).with_children(|seals| {
            for &chapter in &run.chapter_seals {
                seal(seals, kit, chapter, 46.0);
            }
        });
    }
}

/// The seal of a chapter that is over: `余杭赤火印` shows the two characters of its fire.
fn seal(parent: &mut ChildSpawnerCommands, kit: &Kit, chapter: usize, side: f32) {
    let name = CHAPTER_CLEAR_REWARDS[chapter.min(CHAPTER_CLEAR_REWARDS.len() - 1)].seal;
    let letters: String = name.chars().skip(2).take(2).collect();
    let about = (Interaction::default(), Tooltip(name.into()));
    stamp(parent, kit, &letters, side, about);
}

/// Time as one tells it.
fn on_the_road(seconds: f32) -> String {
    let minutes = (seconds.max(0.0) / 60.0) as u32;
    match (minutes / 60, minutes % 60) {
        (0, 0) => "刚刚出门".into(),
        (0, m) => format!("{m} 分钟"),
        (h, 0) => format!("{h} 小时"),
        (h, m) => format!("{h} 小时 {m} 分"),
    }
}

/// Decisions by chapter, the newest of both first.
fn by_chapter(log: &[NarrativeRecord]) -> Vec<(usize, Vec<&NarrativeRecord>)> {
    let mut chapters: Vec<(usize, Vec<&NarrativeRecord>)> = Vec::new();
    for record in log.iter().rev() {
        match chapters
            .iter_mut()
            .find(|(chapter, _)| *chapter == record.chapter)
        {
            Some((_, records)) => records.push(record),
            None => chapters.push((record.chapter, vec![record])),
        }
    }
    chapters.sort_by_key(|(chapter, _)| std::cmp::Reverse(*chapter));
    chapters
}

fn chronicle(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    run: &RunState,
    wait: f32,
) {
    if run.narrative_log.is_empty() {
        page.spawn(kit.title(NOTHING.join("\n"), layout::CHAPTERS, ON_PAPER_DIM));
        return;
    }
    let mut written = 0;
    for (chapter, records) in by_chapter(&run.narrative_log) {
        // the chapter that is lived already has its name beside the large picture
        if chapter != run.chapter {
            heading(page, kit, at, chapter, run.chapter_seals.contains(&chapter));
        }
        for record in records {
            // what lies below the page needs no brush
            decision(page, kit, at, record, wait + 0.05 * written.min(5) as f32);
            written += 1;
        }
    }
}

fn heading(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    chapter: usize,
    over: bool,
) {
    let (number, name) = volume(chapter);
    page.spawn(column(4.0)).with_children(|top| {
        top.spawn(Node {
            align_items: AlignItems::Baseline,
            ..row(12.0)
        })
        .with_children(|line| {
            line.spawn(kit.title(name, layout::CHAPTERS, ON_PAPER));
            line.spawn(kit.title(number, NAMES, ON_PAPER_DIM));
        });
        if over {
            top.spawn(Node {
                position_type: PositionType::Absolute,
                right: Val::Px(4.0),
                top: Val::Px(-6.0),
                ..default()
            })
            .with_children(|corner| seal(corner, kit, chapter, 46.0));
        }
        pieces::divide(top, kit);
        if over {
            let end = CHAPTER_CLEAR_REWARDS[chapter.min(CHAPTER_CLEAR_REWARDS.len() - 1)].line;
            pieces::prose(top, kit, end, at.line(), at.body, ON_PAPER_DIM);
        }
    });
}

/// What one chose from a list, as one writes it down.
fn sentence(choice: &str) -> String {
    let ends = choice.ends_with(['。', '！', '？', '…', '」', '』', '”', '）']);
    format!(
        "{choice}{}",
        if ends || choice.is_empty() { "" } else { "。" }
    )
}

/// What it was about, what was chosen, and what came of it.
fn decision(
    page: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    record: &NarrativeRecord,
    wait: f32,
) {
    let picture = match record.kind {
        NarrativeKind::Event(index) => format!("events/{index:02}.webp"),
        NarrativeKind::Story(chapter, roll) => portrait(content::story_partner(chapter, roll)),
    };
    let picture = kit.picture(Brush::Blot, kit.assets.load(picture));
    let side = at.body * 4.4;
    let room = at.line() - side - BESIDE;
    page.spawn(Node {
        column_gap: Val::Px(BESIDE),
        ..default()
    })
    .with_children(|line| {
        line.spawn((square(side), picture, Drawn::after(wait, 0.3)));
        line.spawn(Node {
            flex_grow: 1.0,
            flex_basis: Val::Px(0.0),
            ..column(3.0)
        })
        .with_children(|text| {
            text.spawn(kit.title(record.title.clone(), NAMES, ON_PAPER));
            let choice = sentence(&record.choice);
            pieces::prose(text, kit, choice, room, at.body, ON_PAPER);
            text.spawn(Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(16.0),
                row_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|tags| {
                for gain in &record.gains {
                    gain_tag(tags, kit, Ground::Paper, *gain);
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(chapter: usize, title: &str) -> NarrativeRecord {
        NarrativeRecord {
            kind: NarrativeKind::Event(0),
            chapter,
            title: title.into(),
            choice: String::new(),
            gains: Vec::new(),
        }
    }

    #[test]
    fn the_newest_chapter_and_its_newest_decision_come_first() {
        let log = [
            record(0, "a"),
            record(0, "b"),
            record(2, "c"),
            record(1, "d"),
            record(2, "e"),
        ];
        let told: Vec<(usize, String)> = by_chapter(&log)
            .into_iter()
            .map(|(chapter, records)| (chapter, records.iter().map(|r| r.title.as_str()).collect()))
            .collect();
        assert_eq!(told, [(2, "ec".into()), (1, "d".into()), (0, "ba".into())]);
    }

    #[test]
    fn time_on_the_road_is_told_in_words() {
        let told = [12.0, 61.0, 3600.0, 7384.0].map(on_the_road);
        assert_eq!(told, ["刚刚出门", "1 分钟", "1 小时", "2 小时 3 分"]);
    }

    #[test]
    fn every_chapter_has_a_number_and_a_name() {
        for chapter in 0..CHAPTERS.len() {
            let (number, name) = volume(chapter);
            assert!(number.ends_with('卷'), "{number}");
            assert_eq!(name.chars().count(), 4, "{name}");
        }
    }
}
