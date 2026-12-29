//! Where the book lies and where its pages are written on, for every shape of screen.

use bevy::prelude::*;

use super::Page;
use crate::game::ui::Canvas;

/// `ui/paper/book.webp` and the paper of its two pages; they meet at the fold.
pub const BOOK: Vec2 = Vec2::new(1536.0, 1119.0);
const FOLD: f32 = 777.0;
const LEFT: Rect = area(55.0, 30.0, FOLD, 1085.0);
const RIGHT: Rect = area(FOLD, 27.0, 1498.0, 1081.0);

const fn area(left: f32, top: f32, right: f32, bottom: f32) -> Rect {
    Rect {
        min: Vec2::new(left, top),
        max: Vec2::new(right, bottom),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    /// This half of the picture of the book.
    pub fn half(self) -> Rect {
        match self {
            Self::Left => area(0.0, 0.0, FOLD, BOOK.y),
            Self::Right => area(FOLD, 0.0, BOOK.x, BOOK.y),
        }
    }

    /// The paper in it.
    pub fn paper(self) -> Rect {
        match self {
            Self::Left => LEFT,
            Self::Right => RIGHT,
        }
    }
}

/// Four letters and a seal are as high as the picture they stand beside.
const LETTERS: f32 = 5.3;

/// All other writing comes in few sizes that the pages share, because every new size of letters
/// costs a browser a moment. In brush letters: names and headings, and the names of chapters.
pub const NAMES: f32 = 28.0;
pub const CHAPTERS: f32 = 36.0;
/// Numbers, and the sentence that says what something does.
pub const TELLING: f32 = 21.0;

/// How far a bookmark stays under the paper, and how far it is pulled out when it is chosen.
pub const TUCKED: f32 = 46.0;
pub const PULLED: f32 = 14.0;

/// From the edge of the paper to the writing.
#[derive(Clone, Copy, Debug)]
struct Margins {
    outside: f32,
    fold: f32,
    above: f32,
    below: f32,
}

/// All in the units of the interface; what lies in the book is measured from its corner.
#[derive(Clone, Debug)]
pub struct Layout {
    screen: Vec2,
    /// One sheet at a time instead of two pages.
    pub single: bool,
    /// The pages are as low as a phone that lies on its side.
    pub short: bool,
    pub lies: Rect,
    /// Side of the large picture that opens a page.
    pub plate: f32,
    /// Size of the brush letters beside it.
    pub letters: f32,
    /// Size of the text to read.
    pub body: f32,
    /// Length and breadth of a bookmark.
    pub ribbon: Vec2,
    margins: Margins,
}

impl Layout {
    pub fn of(canvas: &Canvas) -> Self {
        let screen = canvas.0;
        // on a tablet that stands, two pages side by side would hardly hold a line of writing
        let single = canvas.narrow() || screen.x < screen.y.min(1000.0);
        if single {
            let ribbon = Vec2::new(TUCKED + 132.0, 78.0);
            let above = 40.0;
            let size = Vec2::new(
                (screen.x - 16.0).min(640.0),
                screen.y - above - (ribbon.x - TUCKED) - 8.0,
            );
            let corner = Vec2::new((screen.x - size.x) * 0.5, above);
            let plate = (size.x * 0.54).min(screen.y * 0.27);
            return Self {
                screen,
                single,
                short: false,
                lies: Rect::from_corners(corner, corner + size),
                plate,
                letters: (plate / LETTERS).round(),
                body: 19.0,
                ribbon,
                margins: Margins {
                    outside: 30.0,
                    fold: 30.0,
                    above: 34.0,
                    below: 36.0,
                },
            };
        }
        let short = canvas.short();
        let ribbon = Vec2::new(TUCKED + 136.0, if short { 66.0 } else { 62.0 });
        let out = 118.0;
        let (edge, above, widest) = if short {
            (8.0, 6.0, 2.0)
        } else {
            (22.0, 26.0, 1.62)
        };
        let mut size = Vec2::new(screen.x - out - edge * 2.0, screen.y - above * 2.0);
        size.x = size.x.min(size.y * widest);
        size.y = size.y.min(size.x / 1.3);
        let corner = Vec2::new(screen.x - out - size.x, screen.y - size.y) * 0.5;
        let mut at = Self {
            screen,
            single,
            short,
            lies: Rect::from_corners(corner, corner + size),
            plate: 0.0,
            letters: 0.0,
            body: 18.0,
            ribbon,
            margins: if short {
                Margins {
                    outside: 26.0,
                    fold: 26.0,
                    above: 18.0,
                    below: 16.0,
                }
            } else {
                Margins {
                    outside: 44.0,
                    fold: 38.0,
                    above: 34.0,
                    below: 32.0,
                }
            },
        };
        let page = at.written(Side::Left).size();
        // the longest of the single lines has seventeen characters
        if !short && page.x > 19.0 * 17.4 {
            at.body = 19.0;
        }
        // a smaller line of writing goes along with the name
        at.plate = (page.y * 0.58).min((page.x - NAMES) / (1.0 + 1.44 / LETTERS));
        at.letters = (at.plate / LETTERS).round();
        at
    }

    /// The same with a smaller picture and name.
    pub fn with_plate(&self, share: f32) -> Self {
        Self {
            plate: self.plate * share,
            letters: (self.letters * share).round(),
            ..self.clone()
        }
    }

    /// The pages that lie open.
    pub fn sides(&self) -> &'static [Side] {
        if self.single {
            &[Side::Right]
        } else {
            &[Side::Left, Side::Right]
        }
    }

    /// How much smaller than in the picture the cloth around the pages is drawn.
    pub fn cloth(&self) -> f32 {
        let half = Vec2::new(self.lies.width() * 0.5, self.lies.height());
        (half / Side::Left.half().size()).min_element().min(1.0)
    }

    /// One half of the book.
    pub fn half(&self, side: Side) -> Rect {
        let Vec2 { x: w, y: h } = self.lies.size();
        match side {
            Side::Left => area(0.0, 0.0, w * 0.5, h),
            Side::Right => area(w * 0.5, 0.0, w, h),
        }
    }

    /// The paper of a page.
    pub fn leaf(&self, side: Side) -> Rect {
        if self.single {
            return Rect::from_corners(Vec2::ZERO, self.lies.size());
        }
        let (half, picture, paper, s) = (self.half(side), side.half(), side.paper(), self.cloth());
        Rect::from_corners(
            half.min + (paper.min - picture.min) * s,
            half.max - (picture.max - paper.max) * s,
        )
    }

    /// The part of a page that is written on, from the corner of its paper.
    pub fn written(&self, side: Side) -> Rect {
        let paper = self.leaf(side).size();
        let Margins {
            outside,
            fold,
            above,
            below,
        } = self.margins;
        let (left, right) = match side {
            Side::Left => (outside, fold),
            Side::Right => (fold, outside),
        };
        area(left, above, paper.x - right, paper.y - below)
    }

    /// Width of a line that goes over the whole page. Both sides are alike.
    pub fn line(&self) -> f32 {
        self.written(Side::Right).width()
    }

    /// A bookmark that is pulled out; it comes from under the paper.
    pub fn bookmark(&self, page: Page) -> Rect {
        let i = page as usize as f32;
        let Vec2 { x: long, y: broad } = self.ribbon;
        let (corner, size) = if self.single {
            let step = self.lies.width() * 0.25;
            (
                Vec2::new(step * (i + 0.5) - broad * 0.5, self.lies.height() - TUCKED),
                Vec2::new(broad, long),
            )
        } else {
            let first = self.lies.height() * 0.17;
            let step = ((self.lies.height() - first - broad) / 3.0 - 4.0).min(broad + 22.0);
            (
                Vec2::new(self.leaf(Side::Right).max.x - TUCKED, first + step * i),
                Vec2::new(long, broad),
            )
        };
        Rect::from_corners(corner, corner + size)
    }

    /// The seal that puts the book away: on the upper corner of the paper, as far as the screen goes.
    pub fn seal(&self) -> Rect {
        const SIDE: f32 = 60.0;
        let paper = self.leaf(Side::Right);
        let corner = Vec2::new(paper.max.x + 6.0, paper.min.y - 6.0);
        let edge = SIDE * 0.5 + 2.0;
        let centre = corner.clamp(
            Vec2::splat(edge) - self.lies.min,
            self.screen - edge - self.lies.min,
        );
        Rect::from_center_size(centre, Vec2::splat(SIDE))
    }
}
