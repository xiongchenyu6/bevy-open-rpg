//! Where everything lies: the scroll on the screen, and the journey on its paper.
//!
//! A long scroll is read from right to left, the way painted ones are. On a screen that stands
//! upright it is a hanging one, read downwards. `along` is the distance from the beginning.

use bevy::prelude::*;

use super::super::CHAPTERS;
use crate::game::ui::Canvas;

/// Every stage of the journey in order: chapter and stage.
pub fn stages() -> impl Iterator<Item = (usize, usize)> {
    CHAPTERS
        .iter()
        .enumerate()
        .flat_map(|(chapter, def)| (0..def.depth).map(move |stage| (chapter, stage)))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub upright: bool,
    /// The scroll's silk, without the rollers at its ends.
    pub silk: Rect,
    pub paper: Rect,
    /// Thickness and length of a roller beside the silk; of one above and below it, thickness and by
    /// how much it is longer than the silk is wide.
    pub roller: Vec2,
    /// Size of a place's picture, and of the one where the party is.
    pub place: Vec2,
    pub here: Vec2,
    /// Size of the letters: a place, the one where the party is, a chapter.
    pub letters: [f32; 3],
    /// Room before the first chapter, for a chapter's name, for a place, and after the last one.
    lead: f32,
    head: f32,
    step: f32,
    tail: f32,
    /// How far across the paper the places lie, by turns.
    rows: [f32; 2],
}

impl Plan {
    pub fn new(canvas: Canvas) -> Self {
        let Vec2 { x: w, y: h } = canvas.0;
        if canvas.narrow() {
            // the knobs of the rollers stand out on both sides
            let across = (w - 70.0).min(470.0).round();
            let silk = Rect::from_corners(
                Vec2::new(((w - across) * 0.5).round(), 42.0),
                Vec2::new(((w + across) * 0.5).round(), (h - 42.0).round()),
            );
            return Self {
                upright: true,
                silk,
                paper: Rect::from_corners(
                    silk.min + Vec2::new(12.0, 126.0),
                    silk.max - Vec2::new(12.0, 108.0),
                ),
                roller: Vec2::new(40.0, 70.0),
                place: Vec2::new(162.0, 102.0),
                here: Vec2::new(206.0, 130.0),
                letters: [25.0, 31.0, 44.0],
                lead: 130.0,
                head: 236.0,
                step: 148.0,
                tail: 250.0,
                rows: [0.27, 0.73],
            };
        }
        let short = canvas.short();
        let high = (h - if short { 6.0 } else { 14.0 }).min(720.0);
        // the rollers stand out above and below the silk
        let scale = high / 751.0;
        let roller = Vec2::new((140.0 * scale).round(), high);
        let top = (h - high) * 0.5;
        // whole units, else a gap shows between the pieces that lie side by side
        let silk = Rect::new(
            4.0 + roller.x,
            (top + 8.0 * scale).round(),
            w - 4.0 - roller.x,
            (top + 714.0 * scale).round(),
        );
        let (above, below) = if short { (32.0, 74.0) } else { (66.0, 96.0) };
        let paper = Rect::new(
            silk.min.x,
            silk.min.y + above,
            silk.max.x,
            silk.max.y - below,
        );
        let part = Self {
            upright: false,
            silk,
            paper,
            roller,
            place: Vec2::new(158.0, 100.0),
            here: Vec2::new(230.0, 146.0),
            letters: [26.0, 36.0, 52.0],
            lead: 330.0,
            head: 186.0,
            step: 152.0,
            tail: 340.0,
            rows: [0.70, 0.28],
        };
        if short {
            Self {
                place: Vec2::new(118.0, 75.0),
                here: Vec2::new(164.0, 104.0),
                letters: [21.0, 28.0, 38.0],
                lead: 250.0,
                head: 146.0,
                step: 122.0,
                tail: 272.0,
                ..part
            }
        } else {
            part
        }
    }

    /// From one place to the next.
    pub fn step(&self) -> f32 {
        self.step
    }

    /// Length of the whole painting, and how much of it shows at a time.
    pub fn length(&self) -> f32 {
        self.begins(CHAPTERS.len()) + self.tail
    }

    pub fn window(&self) -> f32 {
        if self.upright {
            self.paper.height()
        } else {
            self.paper.width()
        }
    }

    /// Width of the paper across the way.
    pub fn breadth(&self) -> f32 {
        if self.upright {
            self.paper.width()
        } else {
            self.paper.height()
        }
    }

    /// Size of the painting.
    pub fn size(&self) -> Vec2 {
        if self.upright {
            Vec2::new(self.breadth(), self.length())
        } else {
            Vec2::new(self.length(), self.breadth())
        }
    }

    /// A point of the painting, from its upper left corner.
    pub fn point(&self, along: f32, across: f32) -> Vec2 {
        if self.upright {
            Vec2::new(across, along)
        } else {
            Vec2::new(self.length() - along, across)
        }
    }

    /// Height of what can be pressed: a finger needs more than a pointer.
    pub fn press(&self) -> f32 {
        if self.upright || self.paper.height() < 400.0 {
            60.0
        } else {
            50.0
        }
    }

    /// Where a chapter begins.
    pub fn begins(&self, chapter: usize) -> f32 {
        let before = &CHAPTERS[..chapter];
        self.lead
            + before
                .iter()
                .map(|def| self.head + def.depth as f32 * self.step)
                .sum::<f32>()
    }

    /// The country along the way, in pictures that run into each other: one for every chapter, and
    /// two for the long last one. Also by how much a picture overlaps the next, as a part of it.
    pub fn country(&self, index: usize) -> (Rect, f32) {
        let lap = self.step * 0.7237;
        let last = CHAPTERS.len() - 1;
        let half = self.begins(last) + self.head + self.step * 5.0;
        let from = if index > last {
            half
        } else {
            self.begins(index)
        } - lap;
        let to = match index {
            i if i < last => self.begins(i + 1) + lap,
            i if i == last => half + lap,
            _ => self.length(),
        };
        let ends = [self.point(from, 0.0), self.point(to, self.breadth())];
        (
            Rect::from_corners(ends[0], ends[1]),
            lap * 2.0 / (to - from),
        )
    }

    /// The part of such a picture that is shown: a low scroll leaves out some sky and water.
    pub fn cut(&self) -> Rect {
        if !self.upright && self.breadth() < 400.0 {
            Rect::new(0.0, 0.08, 1.0, 0.92)
        } else {
            Rect::new(0.0, 0.0, 1.0, 1.0)
        }
    }

    /// The middle of the room for a chapter's name.
    pub fn heading(&self, chapter: usize) -> f32 {
        self.begins(chapter) + self.head * 0.5
    }

    pub fn along(&self, (chapter, stage): (usize, usize)) -> f32 {
        // nobody paints at equal distances
        let drift = ((chapter * 7 + stage * 5) % 9) as f32 / 8.0 - 0.5;
        self.begins(chapter) + self.head + self.step * (stage as f32 + 0.5 + drift * 0.16)
    }

    /// The middle of a place's picture; the one where the party is keeps clear of the edges.
    pub fn spot(&self, (chapter, stage): (usize, usize), here: bool) -> Vec2 {
        let drift = ((chapter * 5 + stage * 7) % 11) as f32 / 10.0 - 0.5;
        let size = if here { self.ring() } else { self.place };
        let half = 4.0 + if self.upright { size.x } else { size.y } * 0.5;
        let across = (self.rows[stage % 2] + drift * 0.07) * self.breadth();
        self.point(
            self.along((chapter, stage)),
            across.clamp(half, self.breadth() - half),
        )
    }

    /// The ring around the present place.
    pub fn ring(&self) -> Vec2 {
        self.here * Vec2::new(1.26, 1.40)
    }

    /// The way from one place to the next, as a curve.
    pub fn way(&self, from: Vec2, to: Vec2) -> [Vec2; 4] {
        let ahead = to - from;
        // past the name of a chapter it keeps clear of what is written there and of the last name
        let far = if self.upright { ahead.y } else { -ahead.x };
        if far > self.step * 1.5 {
            let (first, second) = if self.upright {
                let aside = self.breadth() * 0.60;
                (Vec2::new(0.0, far * 0.36), Vec2::new(aside, -far * 0.26))
            } else {
                let low = self.breadth() * 0.33;
                (
                    Vec2::new(-self.step * 0.15, low),
                    Vec2::new(self.step * 0.5, low),
                )
            };
            return [from, from + first, to + second, to];
        }
        // it leaves and arrives along the paper, and never runs straight
        let (reach, bend) = if self.upright {
            (Vec2::new(0.0, ahead.y * 0.55), Vec2::new(26.0, 0.0))
        } else {
            (Vec2::new(ahead.x * 0.55, 0.0), Vec2::new(0.0, 22.0))
        };
        let across = if self.upright { ahead.x } else { ahead.y };
        let bend = if across.abs() < self.breadth() * 0.2 {
            bend
        } else {
            Vec2::ZERO
        };
        [from, from + reach + bend, to - reach - bend, to]
    }

    /// How far the painting is rolled on when `along` is in the middle of the paper. Near the
    /// beginning it shows all of it instead.
    pub fn centred(&self, along: f32) -> f32 {
        let at = along - self.window() * 0.5;
        if at < self.window() * 0.15 {
            0.0
        } else {
            at.min(self.furthest())
        }
    }

    /// The end of the painting is in sight.
    pub fn furthest(&self) -> f32 {
        (self.length() - self.window()).max(0.0)
    }
}
