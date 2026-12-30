//! Ink and paper: the colours, the canvas and the pieces every screen is made of.
pub mod ink;
pub mod pieces;
#[cfg(test)]
pub mod trial;
pub mod unroll;
pub mod vista;

use std::borrow::Cow;

use bevy::prelude::*;

pub const INK: Color = Color::srgb(0.071, 0.094, 0.102);
pub const PAPER: Color = Color::srgb(0.918, 0.875, 0.776);
/// The paper of the painted scrolls.
pub const SCROLL_PAPER: Color = Color::srgb(0.905, 0.846, 0.712);
pub const PAPER_DIM: Color = Color::srgb(0.804, 0.745, 0.624);
pub const VERMILION: Color = Color::srgb(0.710, 0.196, 0.165);
/// Text on paper, and its quiet version.
pub const ON_PAPER: Color = Color::srgb(0.165, 0.141, 0.125);
pub const ON_PAPER_DIM: Color = Color::srgb(0.478, 0.416, 0.333);
pub const GOLD: Color = Color::srgb(0.851, 0.718, 0.416);
pub const GOLD_BRIGHT: Color = Color::srgb(0.98, 0.90, 0.66);
pub const EDGE: Color = Color::srgba(0.72, 0.60, 0.38, 0.52);
pub const TEXT: Color = Color::srgb(0.945, 0.910, 0.839);
pub const MUTED: Color = Color::srgb(0.663, 0.655, 0.584);
pub const HEALTH: Color = Color::srgb(0.82, 0.29, 0.28);
pub const SPIRIT: Color = Color::srgb(0.24, 0.68, 0.78);
pub const JADE: Color = Color::srgb(0.498, 0.722, 0.643);
pub const CORAL: Color = Color::srgb(0.94, 0.52, 0.44);
pub const VIOLET: Color = Color::srgb(0.82, 0.62, 0.98);

/// A screen that follows a fight or another screen takes no presses for this many seconds: they were
/// meant for what was there before.
pub const NOT_YET: f32 = 0.25;

/// The screen in the units the interface is laid out in: at least 480 on its short side, and
/// 1280 by 720 or more on a desktop.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Canvas(pub Vec2);

impl Default for Canvas {
    fn default() -> Self {
        Self(Vec2::new(1280.0, 720.0))
    }
}

impl Canvas {
    /// Units and scale for a screen of this many pixels. Text never gets smaller than on a phone
    /// held in the hand.
    pub(crate) fn fit(screen: Vec2) -> (Self, f32) {
        let desktop = (screen.x / 1280.0).min(screen.y / 720.0);
        let handheld = (screen.min_element() / 480.0).min(1.0);
        let scale = desktop.max(handheld).max(0.1);
        (Self(screen / scale), scale)
    }

    /// Things that stand side by side on a desktop go below each other.
    pub fn narrow(&self) -> bool {
        self.0.x < 800.0
    }

    /// Hardly room above a dialogue.
    pub fn short(&self) -> bool {
        self.0.y < 600.0
    }
}

pub fn scale_to_viewport(
    cameras: Query<&Camera, With<Camera2d>>,
    mut scale: ResMut<UiScale>,
    mut canvas: ResMut<Canvas>,
) {
    if let Some(size) = cameras.iter().find_map(Camera::logical_viewport_size) {
        let (fit, by) = Canvas::fit(size);
        if scale.0 != by {
            scale.0 = by;
        }
        canvas.set_if_neq(fit);
    }
}

/// Explains an icon-only element while the pointer rests on it or it is held
/// down (a press is how touch screens ask). Needs an `Interaction` on the node.
#[derive(Component)]
pub struct Tooltip(pub Cow<'static, str>);

#[derive(Component)]
pub struct TooltipPanel;

#[derive(Component)]
pub struct TooltipText;

/// Shows the one shared slip of paper next to whichever element asks for it.
pub fn show_tooltips(
    mut commands: Commands,
    font: Option<Res<super::core::GameFont>>,
    canvas: Res<Canvas>,
    hand: Option<Res<super::InteractiveInputState>>,
    targets: Query<(
        &Interaction,
        &Tooltip,
        &ComputedNode,
        &UiGlobalTransform,
        &InheritedVisibility,
    )>,
    buttons: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<Button>>,
    mut panels: Query<(&mut Node, &mut Visibility, &ComputedNode), With<TooltipPanel>>,
    mut texts: Query<&mut Text, With<TooltipText>>,
) {
    let Some(font) = font else { return };
    let Ok((mut node, mut visibility, slip)) = panels.single_mut() else {
        commands
            .spawn((
                TooltipPanel,
                Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    max_width: Val::Px(340.0),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(PAPER),
                BoxShadow::new(
                    INK.with_alpha(0.6),
                    Val::ZERO,
                    Val::Px(3.0),
                    Val::ZERO,
                    Val::Px(12.0),
                ),
                GlobalZIndex(200),
                Visibility::Hidden,
            ))
            .with_child((
                TooltipText,
                Text::new(""),
                font.text_font(18.0),
                TextColor(ON_PAPER),
            ));
        return;
    };
    let asks = hand.is_none_or(|hand| hand.asks());
    let asking = targets.iter().find(|(interaction, tooltip, _, _, seen)| {
        asks && **interaction != Interaction::None && !tooltip.0.is_empty() && seen.get()
    });
    let Some((_, tooltip, computed, transform, _)) = asking else {
        *visibility = Visibility::Hidden;
        return;
    };
    // measured in the last frame, so a new text settles within one
    let size = slip.size() * slip.inverse_scale_factor();
    let area = |node: &ComputedNode, at: &UiGlobalTransform| {
        let unit = node.inverse_scale_factor();
        Rect::from_center_size(at.translation * unit, node.size() * unit)
    };
    let about = area(computed, transform);
    let others: Vec<Rect> = buttons
        .iter()
        .filter(|(node, _, seen)| seen.get() && node.size() != Vec2::ZERO)
        .map(|(node, at, _)| area(node, at))
        // neither what is explained nor what it is a part of
        .filter(|other| !other.contains(about.center()))
        .collect();
    let at = beside(about, size, canvas.0, &others);
    (node.left, node.top) = (Val::Px(at.x), Val::Px(at.y));
    *visibility = Visibility::Visible;
    if let Ok(mut text) = texts.single_mut()
        && text.0 != tooltip.0
    {
        text.0 = tooltip.0.clone().into_owned();
    }
}

/// Where a slip of `size` explains `about`: below it, or else above or at its sides, wherever it stays on the
/// canvas and covers the fewest of the `others`.
fn beside(about: Rect, size: Vec2, canvas: Vec2, others: &[Rect]) -> Vec2 {
    const GAP: f32 = 8.0;
    let edge = (canvas - size - GAP).max(Vec2::splat(GAP));
    let mid = about.center() - size * 0.5;
    let (low, high) = (about.min - size - GAP, about.max + GAP);
    [
        Vec2::new(mid.x, high.y),
        Vec2::new(mid.x, low.y),
        Vec2::new(low.x, mid.y),
        Vec2::new(high.x, mid.y),
    ]
    .map(|at| {
        let at = at.clamp(Vec2::splat(GAP), edge);
        let slip = Rect::from_corners(at, at + size);
        let covers = |other: &Rect| !slip.intersect(*other).is_empty();
        let hides = others.iter().filter(|other| covers(other)).count();
        (covers(&about), hides, at)
    })
    .into_iter()
    .min_by_key(|(itself, hides, _)| (*itself, *hides))
    .map_or(mid, |(_, _, at)| at)
}

/// Width at which centred Chinese words of `size` break into lines of about the same length, `most` wide at the
/// longest: no lone word is left for the last line.
pub fn even(words: &str, size: f32, most: f32) -> f32 {
    let widest = (most / size).floor().max(1.0) as usize;
    let few = rows(words, widest).len();
    let row = (1..=widest).find(|row| rows(words, *row).len() == few);
    ((row.unwrap_or(widest) as f32 + 0.5) * size).min(most)
}

/// Marks that close, and the others.
const CLOSING: &str = "，。、；：！？…」』）》";
const MARKS: &str = "，。、；：！？…」』）》「『（《—";

/// Width for words that are read from the left: `most`, or a little less when a line would begin with a dash or a
/// lone word would be left for the last one. The dash weighs more.
pub fn full(words: &str, size: f32, most: f32) -> f32 {
    let letters: Vec<char> = words.chars().collect();
    let widest = (most / size).floor().max(1.0) as usize;
    let begins_well = |row: &usize| {
        let ends = rows(words, *row).into_iter().scan(0, |end, long| {
            *end += long;
            Some(*end)
        });
        ends.into_iter().all(|at| letters.get(at) != Some(&'—'))
    };
    let ends_well = |row: &usize| {
        let rows = rows(words, *row);
        let last = letters.len() - rows.last().unwrap_or(&0);
        let left = letters[last..].iter().filter(|c| !MARKS.contains(**c));
        rows.len() == 1 || left.count() > 2
    };
    let narrower = || (widest * 3 / 4..=widest).rev().filter(begins_well);
    match narrower().find(ends_well).or_else(|| narrower().next()) {
        Some(row) if row < widest => (row as f32 + 0.5) * size,
        _ => most,
    }
}

/// How many lines [`full`] makes of them.
pub fn lines(words: &str, size: f32, most: f32) -> usize {
    rows(words, (full(words, size, most) / size) as usize).len()
}

/// How many letters stand in each line where `most` fit. No line begins with a mark that closes, and none ends with
/// one that opens. A dash may begin one.
fn rows(words: &str, most: usize) -> Vec<usize> {
    let words: Vec<char> = words.chars().collect();
    let parts = |at: usize| {
        at == words.len() || !CLOSING.contains(words[at]) && !"「『（《".contains(words[at - 1])
    };
    let (mut from, mut rows) = (0, Vec::new());
    while from < words.len() {
        let end = (from + most).min(words.len());
        let to = (from + 1..=end).rev().find(|at| parts(*at)).unwrap_or(end);
        rows.push(to - from);
        from = to;
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_word_is_left_alone_on_the_last_line() {
        const AIM: &str = "药船叫雾卷回了水月洞天。水路走不得，翻过十里坡去找人。";
        let broken = |size: f32, most: f32| rows(AIM, (even(AIM, size, most) / size) as usize);
        assert_eq!(rows(AIM, 13), [13, 12, 2], "as wide as it can get");
        assert_eq!(broken(16.0, 13.5 * 16.0), [9, 9, 9]);
        assert_eq!(broken(16.0, 232.0), [14, 13]);
        assert_eq!(broken(14.0, 164.0), [9, 9, 9]);
        assert_eq!(
            rows("他说，好。「走吧」", 2),
            [1, 2, 2, 2, 2],
            "marks stay with their words"
        );
    }

    #[test]
    fn a_dash_stays_with_its_words() {
        const ASKED: &str = "水门总得关上。灵儿把袖子卷了起来，你——";
        assert_eq!(rows(ASKED, 18), [18, 2]);
        let row = (full(ASKED, 23.0, 18.5 * 23.0) / 23.0) as usize;
        assert_eq!(rows(ASKED, row), [14, 6], "marks are no words");
        let room = 40.0 * 23.0;
        assert_eq!(full(ASKED, 23.0, room), room, "one line needs no less");
        assert_eq!(
            [room, room * 0.4].map(|most| lines(ASKED, 23.0, most)),
            [1, 2]
        );
        const SHORT: &str = "灯纸只剩最后两张，你——";
        let row = (full(SHORT, 23.0, 11.5 * 23.0) / 23.0) as usize;
        assert_eq!(rows(SHORT, row), [9, 3], "a lone word is the lesser evil");
    }

    #[test]
    fn a_hint_never_covers_the_button_beside_what_it_explains() {
        let canvas = Vec2::new(1280.0, 720.0);
        let slip = Vec2::new(200.0, 40.0);
        let column: Vec<Rect> = (0..4)
            .map(|i| {
                Rect::new(
                    1130.0,
                    160.0 + 80.0 * i as f32,
                    1260.0,
                    224.0 + 80.0 * i as f32,
                )
            })
            .collect();
        let row: Vec<Rect> = (0..5)
            .map(|i| {
                Rect::new(
                    400.0 + 90.0 * i as f32,
                    630.0,
                    480.0 + 90.0 * i as f32,
                    710.0,
                )
            })
            .collect();
        for buttons in [column, row] {
            for (i, about) in buttons.iter().enumerate() {
                let mut others = buttons.clone();
                others.remove(i);
                let at = beside(*about, slip, canvas, &others);
                let slip = Rect::from_corners(at, at + slip);
                assert!(Rect::from_corners(Vec2::ZERO, canvas).union(slip).max == canvas);
                assert!(
                    buttons.iter().all(|b| slip.intersect(*b).is_empty()),
                    "{i}: {slip:?}"
                );
            }
        }
    }

    #[test]
    fn centred_words_leave_no_lone_word_for_the_last_line() {
        for count in 20..80 {
            let words = "字".repeat(count);
            let row = (even(&words, 21.0, 560.0) / 21.0).floor() as usize;
            let last = count % row;
            assert!(
                count <= row || last == 0 || last * 2 >= row,
                "{count}: {row}, {last}"
            );
        }
    }

    #[test]
    fn the_interface_stays_readable_on_every_screen() {
        for (screen, dpi) in [
            (Vec2::new(1280.0, 720.0), 1.0),
            (Vec2::new(1920.0, 1080.0), 1.0),
            (Vec2::new(1024.0, 768.0), 1.0),
            (Vec2::new(844.0, 390.0), 3.0),
            (Vec2::new(390.0, 844.0), 3.0),
            (Vec2::new(360.0, 640.0), 2.0),
        ] {
            let (canvas, scale) = Canvas::fit(screen);
            // the smallest text is 18 units, a finger needs 44 pixels and gets 60 units
            assert!(18.0 * scale >= 13.0, "{screen} at {dpi}: {scale}");
            assert!(60.0 * scale >= 44.0, "{screen}: {scale}");
            assert!(canvas.0.min_element() >= 479.9, "{screen}: {canvas:?}");
        }
    }
}
