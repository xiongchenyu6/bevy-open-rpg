//! The great moments of the story as paintings. One lies over the stage and behind the words while the
//! lines are read that name it (see [`super::page`]).

use bevy::prelude::*;

use super::{dialogue_ui, event::RunDialogue};
use crate::game::ui::{
    Canvas, INK,
    ink::{Kit, Paint},
    vista::{Canvases, Scene, Vista, settled},
};

/// A painting of `assets/plates`, and what lives in it.
pub struct Plate {
    pub name: &'static str,
    /// Where the eye rests first and where it goes from there, in parts of the width. An upright screen
    /// shows a third of a painting at a time.
    eye: [f32; 2],
    /// From where to where one has to see it, in parts of the height. On a flat screen the eye rises from
    /// the hands to the faces.
    tall: [f32; 2],
    /// How far down a flat screen may cut hair off in the end, so that every face is whole.
    brow: Option<f32>,
    rain: f32,
    lamps: f32,
    /// Middle and reach of the water in which one sees people, in parts of the picture.
    water: Option<[Vec2; 2]>,
}

const fn plate(name: &'static str, eye: [f32; 2], tall: [f32; 2]) -> Plate {
    Plate {
        name,
        eye,
        tall,
        brow: None,
        rain: 0.0,
        lamps: 0.6,
        water: None,
    }
}

pub const PLATES: [Plate; 8] = [
    Plate {
        rain: 1.0,
        ..plate("meeting", [0.24, 0.58], [0.04, 0.65])
    },
    Plate {
        brow: Some(0.15),
        water: Some([Vec2::new(0.50, 0.49), Vec2::new(0.40, 0.44)]),
        ..plate("basin", [0.39, 0.72], [0.12, 0.70])
    },
    Plate {
        brow: Some(0.14),
        ..plate("lanterns", [0.34, 0.56], [0.08, 0.69])
    },
    plate("bowl", [0.64, 0.28], [0.03, 0.64]),
    plate("mirror", [0.24, 0.62], [0.06, 0.66]),
    plate("bonfire", [0.26, 0.68], [0.13, 0.73]),
    plate("noodles", [0.48, 0.37], [0.05, 0.66]),
    plate("gate", [0.21, 0.70], [0.11, 0.70]),
];

/// Width of a painting in heights.
const WIDE: f32 = 1792.0 / 1024.0;
/// How much of a painting is seen at once where it fits; the rest is room to drift.
const SEEN: f32 = 0.94;
/// Seconds that the ink takes to close and to open, and the eye to go its way.
const CLOSES: f32 = 0.30;
const OPENS: f32 = 0.90;
const WANDERS: f32 = 9.0;

/// Holds the painting, and the ink that comes before and after it.
#[derive(Component, Default)]
pub struct Easel {
    shown: Option<(&'static Plate, Canvases)>,
    ink: Flow,
    /// Since the painting can be seen.
    secs: f32,
}

/// Ink over the whole screen, how far it has closed or opened.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Flow {
    #[default]
    Dry,
    /// At 1 it waits for the painting.
    Closing(f32),
    Opening(f32),
}

#[derive(Component)]
pub struct Painting;

#[derive(Component)]
pub struct Ink;

pub fn spawn(commands: &mut Commands, scope: impl Bundle) {
    // over everything but the words
    commands.spawn((Easel::default(), scope, whole(), GlobalZIndex(39)));
}

fn whole() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    }
}

/// The painting melts into the ink under the words.
fn melts() -> impl Bundle {
    let ends = [INK.with_alpha(0.0), INK].map(ColorStop::auto);
    (
        BackgroundGradient::from(LinearGradient::to_bottom(ends.to_vec())),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(12.0),
            bottom: Val::ZERO,
            ..default()
        },
    )
}

/// The painting that belongs to the words on the screen.
fn asked(dialogue: &RunDialogue) -> Option<&'static Plate> {
    let page = dialogue.page().filter(|_| dialogue.active)?;
    let name = page.plate.as_deref()?;
    PLATES.iter().find(|plate| plate.name == name)
}

/// The size of a painting on the screen. It ends a little below the ragged edge of the ink for the words.
fn sheet(canvas: &Canvas) -> Vec2 {
    canvas.0 * Vec2::new(1.0, 1.0 - dialogue_ui::covered(canvas) * 0.9)
}

/// The part of a painting that is on the sheet, and how much of its height lies above the ink.
fn part(canvas: &Canvas) -> (Vec2, f32) {
    let sheet = sheet(canvas);
    let wide = sheet.x / sheet.y;
    let part = Vec2::new((wide / WIDE).min(1.0), (WIDE / wide).min(1.0)) * SEEN;
    (part, part.y * dialogue_ui::above(canvas) / sheet.y)
}

/// From where to where one has to see it on this screen.
fn reach(plate: &Plate, canvas: &Canvas) -> [f32; 2] {
    let [top, foot] = plate.tall;
    let brow = plate.brow.filter(|_| canvas.short());
    [brow.unwrap_or(top), foot]
}

/// How the painting lies there after so many seconds.
fn scene(plate: &Plate, canvas: &Canvas, secs: f32) -> Scene {
    let (part, clear) = part(canvas);
    let gone = EaseFunction::SineInOut.sample_clamped(secs / WANDERS);
    let [top, foot] = reach(plate, canvas);
    let low = foot - clear;
    let high = if low > top {
        low.lerp(top, gone)
    } else {
        (low + top) * 0.5
    };
    let [body, reach] = plate.water.unwrap_or([Vec2::ZERO, Vec2::splat(0.001)]);
    let corner = Vec2::new(plate.eye[0].lerp(plate.eye[1], gone) - part.x * 0.5, high);
    Scene {
        keep: (corner / (1.0 - part)).clamp(Vec2::ZERO, Vec2::ONE),
        body,
        reach,
        gaze: Vec2::ZERO,
        seen: SEEN,
        shore: 0.0,
        shade: 0.0,
        mist: 0.0,
        lamps: plate.lamps,
        lanterns: 0.0,
        rain: plate.rain,
        wind: 0.0,
        water: f32::from(plate.water.is_some()),
        strands: [Vec4::ZERO; 2],
    }
}

/// Ink closes over what is seen and opens again on what the words tell of, as soon as that is there.
#[allow(clippy::too_many_arguments)]
pub fn change(
    mut commands: Commands,
    mut kit: Kit,
    mut vistas: ResMut<Assets<Vista>>,
    mut images: ResMut<Assets<Image>>,
    canvas: Res<Canvas>,
    dialogue: Res<RunDialogue>,
    mut easels: Query<(Entity, &mut Easel)>,
    paintings: Query<Entity, With<Painting>>,
    inks: Query<Entity, With<Ink>>,
) {
    let Ok((root, mut easel)) = easels.single_mut() else {
        return;
    };
    match easel.ink {
        Flow::Dry => {
            let next = asked(&dialogue);
            let shown = easel.shown.as_ref().map(|(plate, _)| plate.name);
            if next.map(|plate| plate.name) == shown {
                return;
            }
            easel.shown = next.map(|plate| {
                let file = format!("plates/{}.webp", plate.name);
                (plate, Canvases::load(&kit.assets, &file))
            });
            easel.ink = Flow::Closing(0.0);
            let closing = kit.flood(INK, 0.0);
            commands.entity(root).with_child((Ink, closing, whole()));
        }
        Flow::Closing(1.0..) => {
            let mut from = canvas.0 * 0.5;
            if let Some((plate, art)) = &easel.shown {
                let mut files = art.files().into_iter();
                if !files.all(|file| settled(&kit.assets, file)) {
                    return;
                }
                art.smooth(&mut images);
                from = Vec2::new(canvas.0.x, dialogue_ui::above(&canvas)) * 0.5;
                let painting = vistas.add(art.show(scene(plate, &canvas, 0.0)));
                commands.entity(root).with_child((
                    Painting,
                    whole(),
                    BackgroundColor(INK),
                    children![(MaterialNode(painting), whole(), children![melts()])],
                ));
            }
            for old in paintings.iter().chain(&inks) {
                commands.entity(old).despawn();
            }
            easel.secs = 0.0;
            easel.ink = Flow::Opening(0.0);
            let opening = kit.cover(INK, from, canvas.0);
            commands.entity(root).with_child((Ink, opening));
        }
        Flow::Opening(1.0..) => {
            for ink in &inks {
                commands.entity(ink).despawn();
            }
            easel.ink = Flow::Dry;
        }
        _ => {}
    }
}

/// The ink runs, and the eye wanders over the painting.
pub fn live(
    time: Res<Time>,
    canvas: Res<Canvas>,
    mut paints: ResMut<Assets<Paint>>,
    mut vistas: ResMut<Assets<Vista>>,
    mut easels: Query<&mut Easel>,
    inks: Query<&MaterialNode<Paint>, With<Ink>>,
    mut paintings: Query<(&MaterialNode<Vista>, &mut Node)>,
) {
    let Ok(mut easel) = easels.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let far = match &mut easel.ink {
        Flow::Dry => None,
        Flow::Closing(far) => {
            *far += dt / CLOSES;
            Some(*far)
        }
        Flow::Opening(far) => {
            *far += dt / OPENS;
            Some(*far)
        }
    };
    for (ink, far) in inks.iter().zip(far) {
        if let Some(mut paint) = paints.get_mut(&ink.0) {
            paint.spread(EaseFunction::QuadraticIn.sample_clamped(far));
        }
    }
    easel.secs += dt;
    let Some((plate, _)) = &easel.shown else {
        return;
    };
    for (painting, mut node) in &mut paintings {
        node.height = Val::Px(sheet(&canvas).y);
        if let Some(mut vista) = vistas.get_mut(&painting.0) {
            vista.scene = scene(plate, &canvas, easel.secs);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::page::pages;
    use super::*;
    use crate::game::ui::trial::{self, SHAPES};

    fn count<C: Component>(app: &mut App) -> usize {
        let mut all = app.world_mut().query::<&C>();
        all.iter(app.world()).count()
    }

    /// Lets the ink close and open, however long the painting takes to arrive.
    fn let_the_ink_dry(app: &mut App) {
        app.update();
        for _ in 0..2000 {
            if count::<Ink>(app) == 0 {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
            trial::wait(app, 0.1);
        }
        panic!("the ink never opens");
    }

    #[test]
    fn a_painting_comes_with_its_words_and_goes_with_them() {
        let mut app = trial::app(SHAPES[0]);
        let mut dialogue = RunDialogue::default();
        let told = [
            "雨停了。",
            "#gate 门开着。",
            "#gate @linger 「走吧。」",
            "天亮了。",
        ];
        dialogue.tell("终门", pages(told), None);
        app.insert_resource(dialogue)
            .add_systems(Update, (change, live).chain());
        spawn(&mut app.world_mut().commands(), ());
        for paintings in [0, 1, 1, 0] {
            let_the_ink_dry(&mut app);
            assert_eq!(count::<Painting>(&mut app), paintings);
            app.world_mut().resource_mut::<RunDialogue>().idx += 1;
        }
    }

    #[test]
    fn what_matters_in_a_painting_is_on_every_screen() {
        for (plate, screen) in PLATES.iter().flat_map(|p| SHAPES.map(|s| (p, s))) {
            let canvas = Canvas(screen);
            let ((part, clear), [top, foot]) = (part(&canvas), reach(plate, &canvas));
            for (eye, secs) in plate.eye.into_iter().zip([0.0, WANDERS]) {
                let corner = (1.0 - part) * scene(plate, &canvas, secs).keep;
                let across = (eye - corner.x) / part.x;
                assert!((0.2..0.8).contains(&across), "{} on {screen}", plate.name);
                let (heads, hands) = (corner.y <= top + 0.01, corner.y + clear >= foot - 0.01);
                let first = secs == 0.0;
                let risen = canvas.short() && if first { hands } else { heads };
                assert!(heads && hands || risen, "{} on {screen}", plate.name);
            }
        }
    }
}
