//! Where the parts of the battle screen are, for every shape of screen. Units of the interface, from the
//! upper left corner. The interface keeps to the edges; [`super::super::formation`] puts the people into the
//! room that is left.

use std::ops::Range;

use bevy::prelude::*;

use crate::game::ui::Canvas;

/// How the screen is held.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::battle) enum Shape {
    /// A monitor, or a tablet lying down.
    Wide,
    /// A phone lying down: the thumbs reach the two lower corners.
    Low,
    /// A phone held upright.
    Tall,
}

impl Shape {
    pub fn of(canvas: &Canvas) -> Self {
        let size = canvas.0;
        if size.x < size.y {
            Self::Tall
        } else if size.y < 640.0 {
            Self::Low
        } else {
            Self::Wide
        }
    }
}

/// The two plates are as high as the hero's is on the map.
const PLATE: f32 = 116.0;
/// Space between the screen's edge and what lies along it.
const MARGIN: f32 = 12.0;

#[derive(Clone, Debug, PartialEq)]
pub(in crate::game::battle) struct Layout {
    pub shape: Shape,
    pub hero: Rect,
    /// Portraits of up to three companions, square, with room for a number beneath.
    pub friends: [Rect; 3],
    pub foe: Rect,
    /// The one line that tells what happened.
    pub news: Rect,
    /// Attack, guard, arts, great art, elixir, flee.
    pub commands: [Rect; 6],
    /// What the chosen command will do.
    pub outlook: Rect,
    /// A scrap of paper for the first lessons.
    pub note: Rect,
}

impl Layout {
    /// Everything that can be on screen at the same moment while the arts are closed.
    pub fn parts(&self) -> Vec<Rect> {
        [self.hero, self.foe, self.news, self.outlook]
            .into_iter()
            .chain(self.friends)
            .chain(self.commands)
            .collect()
    }
}

/// The learned arts, which take the place of the commands while they are open.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::game::battle) struct ArtLayout {
    pub arts: Vec<Rect>,
    pub outlook: Rect,
    /// Closes them again.
    pub back: Rect,
}

impl ArtLayout {
    /// What is there instead of the commands.
    pub fn parts(&self) -> Vec<Rect> {
        let arts = self.arts.iter().copied();
        arts.chain([self.outlook, self.back]).collect()
    }
}

/// Whether two pieces lie on each other.
pub(in crate::game::battle) fn meet(a: Rect, b: Rect) -> bool {
    let both = a.intersect(b);
    both.width() > 0.5 && both.height() > 0.5
}

/// The place closest to `point` for the middle of a piece of this size where it touches nothing. Where two are
/// equally close, the upper one is better.
pub(in crate::game::battle) fn nearest_free(
    point: Vec2,
    size: Vec2,
    screen: Rect,
    taken: &[Rect],
) -> Option<Vec2> {
    const STEP: f32 = 8.0;
    let free = |middle: &Vec2| {
        let piece = Rect::from_center_size(*middle, size);
        screen.contains(piece.min)
            && screen.contains(piece.max)
            && !taken.iter().any(|other| meet(*other, piece))
    };
    (0..60).find_map(|ring| {
        let steps = (ring * 6).max(1);
        (0..steps)
            .map(|step| {
                // from straight above to both sides in turn
                let turn = (step as f32 * 0.5).ceil() / steps as f32
                    * if step % 2 == 0 { -1.0 } else { 1.0 };
                let angle = (turn - 0.25) * std::f32::consts::TAU;
                point + Vec2::from_angle(angle) * ring as f32 * STEP
            })
            .find(free)
    })
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, x + w, y + h)
}

/// Pieces of these widths side by side from `x`, their middles at `y`.
fn row<const N: usize>(mut x: f32, y: f32, sizes: [f32; N], gap: f32) -> [Rect; N] {
    sizes.map(|size| {
        let piece = rect(x, y - size * 0.5, size, size);
        x += size + gap;
        piece
    })
}

pub(in crate::game::battle) fn layout(canvas: &Canvas) -> Layout {
    let Vec2 { x: w, y: h } = canvas.0;
    let shape = Shape::of(canvas);
    // as wide as `hud::vitals` draws it
    let own = if canvas.narrow() { 280.0 } else { 449.0 };
    let hero = rect(MARGIN, 10.0, own, PLATE);
    let friend = |x: f32, y: f32, size: f32| {
        [0.0, 1.0, 2.0].map(|i| rect(x + (size + 8.0) * i, y, size, size + 20.0))
    };
    match shape {
        Shape::Wide => {
            let foe = own.min(w - own - 3.0 * MARGIN);
            let left = w * 0.5 - 271.0;
            let line = h - 14.0 - 44.0;
            let [attack, guard, arts, great] = row(left, line, [88.0; 4], 10.0);
            let [elixir, flee] = row(left + 404.0, line + 6.0, [64.0; 2], 10.0);
            // beside the first commands, or above them where the screen is narrow
            let note = if left > 316.0 {
                rect(left - 306.0, h - 104.0, 290.0, 90.0)
            } else {
                rect(w * 0.5 - 145.0, h - 258.0, 290.0, 90.0)
            };
            // beside the hero's plate, or under it where the screen is narrow
            let friends = if own + foe + 276.0 < w {
                friend(own + MARGIN + 18.0, 14.0, 68.0)
            } else {
                friend(24.0, 132.0, 52.0)
            };
            Layout {
                shape,
                hero,
                friends,
                foe: rect(w - MARGIN - foe, 10.0, foe, PLATE),
                news: rect(w * 0.5 - 310.0, 136.0, 620.0, 36.0),
                commands: [attack, guard, arts, great, elixir, flee],
                outlook: rect(w * 0.5 - 290.0, h - 164.0, 580.0, 52.0),
                note,
            }
        }
        Shape::Low => {
            let foe = (w - own - 3.0 * MARGIN).min(364.0);
            let line = h - 12.0 - 36.0;
            let left = w - 14.0 - 4.0 * 72.0 - 3.0 * 8.0;
            let [attack, guard, arts, great] = row(left, line, [72.0; 4], 8.0);
            let [elixir, flee] = row(14.0, line + 4.0, [64.0; 2], 8.0);
            // a small phone has no room between the plates
            let between = own + foe + 215.0 < w;
            let (friends, news) = if between {
                (
                    friend(own + MARGIN + 9.0, 14.0, 52.0),
                    rect(w * 0.5 - 280.0, 126.0, 560.0, 32.0),
                )
            } else {
                (
                    friend(24.0, 130.0, 52.0),
                    rect(212.0, 126.0, (w - 226.0).min(560.0), 32.0),
                )
            };
            Layout {
                shape,
                hero,
                friends,
                foe: rect(w - MARGIN - foe, 10.0, foe, 108.0),
                news,
                commands: [attack, guard, arts, great, elixir, flee],
                outlook: rect(162.0, h - 68.0, left - 174.0, 54.0),
                note: rect(w * 0.5 - 145.0, h - 152.0, 290.0, 78.0),
            }
        }
        Shape::Tall => {
            let line = h - 12.0 - 40.0;
            let left = w * 0.5 - 226.5;
            let [attack, guard, arts, great] = row(left, line, [76.0; 4], 5.0);
            let [elixir, flee] = row(left + 324.0, line + 6.0, [62.0; 2], 5.0);
            let friends = if w < 640.0 { w - 180.0 } else { own + 24.0 };
            Layout {
                shape,
                hero,
                friends: friend(friends, 18.0, 52.0),
                foe: rect(w - MARGIN - 456.0, 130.0, 456.0, 108.0),
                news: rect(w * 0.5 - 234.0, 242.0, 468.0, 32.0),
                commands: [attack, guard, arts, great, elixir, flee],
                outlook: rect(left, line - 40.0 - 74.0, 453.0, 64.0),
                note: rect(left + 6.0, line - 40.0 - 160.0, 300.0, 78.0),
            }
        }
    }
}

/// How many slips lie open at once.
pub(in crate::game::battle) const MOST: usize = 8;

/// Those of `count` arts that lie open together with the one at `cursor`. Where he knows more than there is room
/// for, the last slip turns the page.
pub(in crate::game::battle) fn page(cursor: usize, count: usize) -> Range<usize> {
    if count <= MOST {
        return 0..count;
    }
    let each = MOST - 1;
    let first = cursor / each * each;
    first..(first + each).min(count)
}

pub(in crate::game::battle) fn art_layout(canvas: &Canvas, count: usize) -> ArtLayout {
    let Vec2 { x: w, y: h } = canvas.0;
    let count = count.clamp(1, MOST);
    match Shape::of(canvas) {
        Shape::Wide => {
            let gap = 8.0;
            let room = (w - 2.0 * (MARGIN + 60.0 + 12.0)) / count as f32 - gap;
            let size = Vec2::new(room.min(104.0), 104.0);
            let arts = slips(w * 0.5, h - 12.0, size, gap, count, MOST);
            let left = arts[0].min.x;
            ArtLayout {
                arts,
                outlook: rect(w * 0.5 - 320.0, h - 206.0, 640.0, 72.0),
                back: rect(left - 72.0, h - 94.0, 60.0, 60.0),
            }
        }
        Shape::Low => {
            let (size, gap) = (Vec2::new(62.0, 78.0), 6.0);
            let long = |n: usize| n as f32 * (size.x + gap) - gap;
            let middle = w - 14.0 - long(count) * 0.5;
            let arts = slips(middle, h - 12.0, size, gap, count, MOST);
            ArtLayout {
                outlook: rect(82.0, h - 84.0, w - 14.0 - long(MOST) - 92.0, 72.0),
                back: rect(14.0, h - 78.0, 60.0, 60.0),
                arts,
            }
        }
        Shape::Tall => {
            // an older phone has little height to spare
            let (slip, strip) = if h < 960.0 {
                (64.0, 66.0)
            } else {
                (80.0, 76.0)
            };
            let size = Vec2::new(108.0, slip);
            let arts = slips(w * 0.5, h - 12.0, size, 8.0, count, MOST / 2);
            let top = arts[0].min.y - 8.0;
            let left = w * 0.5 - 228.0;
            ArtLayout {
                arts,
                outlook: rect(left, top - strip, 388.0, strip),
                back: rect(left + 396.0, top - 62.0, 60.0, 60.0),
            }
        }
    }
}

/// Slips of paper side by side around `middle`, standing on `bottom`, never more than `most` in a row. The
/// first row is the upper one.
fn slips(middle: f32, bottom: f32, size: Vec2, gap: f32, count: usize, most: usize) -> Vec<Rect> {
    let rows = count.div_ceil(most);
    (0..count)
        .map(|i| {
            let (row, column) = (i / most, i % most);
            let here = if rows > 1 { most } else { count };
            let left = middle - (here as f32 * (size.x + gap) - gap) * 0.5;
            rect(
                left + column as f32 * (size.x + gap),
                bottom - size.y - (rows - 1 - row) as f32 * (size.y + gap),
                size.x,
                size.y,
            )
        })
        .collect()
}

#[cfg(test)]
pub(in crate::game::battle) mod tests {
    use super::*;

    /// The four shapes that count, and what other people hold in their hands.
    pub fn canvases() -> Vec<Canvas> {
        [
            (1280.0, 720.0),
            (480.0, 1040.0),
            (1040.0, 480.0),
            (1024.0, 768.0),
            (834.0, 1194.0),
            (1706.0, 720.0),
            (854.0, 480.0),
            (480.0, 854.0),
        ]
        .map(|(x, y)| Canvas(Vec2::new(x, y)))
        .into()
    }

    #[test]
    fn nothing_overlaps_or_leaves_the_screen() {
        for canvas in canvases() {
            let screen = Rect::from_corners(Vec2::ZERO, canvas.0);
            let at = layout(&canvas);
            for arts in [None, Some(1), Some(4), Some(5), Some(8), Some(20)] {
                let parts = match arts.map(|count| art_layout(&canvas, count)) {
                    None => at.parts(),
                    Some(open) => [at.hero, at.foe, at.news]
                        .into_iter()
                        .chain(at.friends)
                        .chain(open.parts())
                        .collect(),
                };
                for (i, a) in parts.iter().enumerate() {
                    assert!(
                        screen.contains(a.min) && screen.contains(a.max),
                        "{a:?} leaves {:?}",
                        canvas.0
                    );
                    for b in &parts[i + 1..] {
                        assert!(
                            !meet(*a, *b),
                            "{a:?} and {b:?} at {:?}, arts {arts:?}",
                            canvas.0
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_art_lies_on_one_page() {
        for count in [1, 8, 9, 14, 15, 20] {
            let mut open = Vec::new();
            while open.len() < count {
                let page = page(open.len(), count);
                assert_eq!(page.start, open.len());
                assert!(page.len() + usize::from(count > MOST) <= MOST);
                assert!(page.clone().all(|art| super::page(art, count) == page));
                open.extend(page);
            }
            assert_eq!(open.len(), count);
        }
    }

    #[test]
    fn a_new_piece_goes_to_the_nearest_free_place() {
        let screen = Rect::new(0.0, 0.0, 400.0, 400.0);
        let (point, size) = (Vec2::splat(200.0), Vec2::new(60.0, 40.0));
        assert_eq!(nearest_free(point, size, screen, &[]), Some(point));
        let taken = [Rect::from_center_size(point, size)];
        let beside = nearest_free(point, size, screen, &taken).unwrap();
        assert!(!meet(taken[0], Rect::from_center_size(beside, size)));
        assert!(
            beside.y < point.y && beside.distance(point) < 60.0,
            "{beside}"
        );
        assert_eq!(nearest_free(point, size, screen, &[screen]), None);
    }

    #[test]
    fn a_finger_hits_every_command_and_art_without_touching_the_edge() {
        for canvas in canvases() {
            let screen = Rect::from_corners(Vec2::ZERO, canvas.0).inflate(-MARGIN);
            let arts = art_layout(&canvas, 8);
            for piece in layout(&canvas)
                .commands
                .iter()
                .chain(&arts.arts)
                .chain([&arts.back])
            {
                assert!(piece.width().min(piece.height()) >= 60.0, "{piece:?}");
                assert!(
                    screen.contains(piece.min) && screen.contains(piece.max),
                    "{piece:?} is at the edge of {:?}",
                    canvas.0
                );
            }
        }
    }

    #[test]
    fn an_upright_phone_shows_four_arts_in_a_row() {
        let arts = art_layout(&Canvas(Vec2::new(480.0, 1040.0)), 8).arts;
        let first = arts.iter().filter(|a| a.min.y == arts[0].min.y).count();
        assert_eq!((first, arts.len()), (4, 8));
    }
}
