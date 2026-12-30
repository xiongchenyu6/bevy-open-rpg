//! Moments when the picture belongs to one thing: it goes to other ground, a boss steps up, a fight is won or lost.

use bevy::{prelude::*, text::LineHeight};

use super::{
    super::{
        BattleState, EncounterKind, Phase,
        arena::{Arena, Sight},
    },
    Bearing, Late, around,
};
use crate::game::{
    core::Intent,
    state::AppState,
    ui::{
        Canvas, INK, PAPER, TEXT, VERMILION,
        ink::{Brush, Drawn, Drying, Kit},
        pieces::{self, Ground},
    },
    world::{Bones, Person},
};

/// Ink over the screen that has been opening for so many seconds.
#[derive(Component)]
pub(super) struct Wash(f32);

/// Seconds until it is gone.
const OPENS: f32 = 0.6;

/// Where nobody walked over to the ground of the fight, the picture comes out of ink.
pub(super) fn wash(
    time: Res<Time>,
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    arena: Option<Res<Arena>>,
    mut washes: Query<(Entity, &mut Wash)>,
) {
    for (entity, mut wash) in &mut washes {
        wash.0 += time.delta_secs();
        if wash.0 >= OPENS {
            commands.entity(entity).despawn();
        }
    }
    if arena.is_some_and(|arena| arena.is_added() && !arena.afoot) {
        // they stand in the lower half
        let from = canvas.0 * Vec2::new(0.5, 0.6);
        commands.spawn((
            Wash(0.0),
            kit.cover(INK, from, canvas.0),
            Drawn::after(0.0, OPENS),
            DespawnOnExit(AppState::Battle),
            GlobalZIndex(60),
        ));
    }
}

/// Waits until everybody stands there, for so many seconds already.
#[derive(Component)]
pub(super) struct Awaited(f32);

/// The name of a boss, written large between the two.
#[derive(Component)]
pub(in crate::game::battle) struct Entrance {
    age: f32,
}

/// Seconds that a name stays, and how long one waits at most for everybody to be there.
const STAY: f32 = 1.35;
const PATIENCE: f32 = 4.0;

pub(super) fn wait_for_all(mut commands: Commands) {
    commands.spawn((Awaited(0.0), DespawnOnExit(AppState::Battle)));
}

/// While a boss is stepping up nothing else is said, and its next move is not shown yet.
pub(super) fn introduced(
    awaited: Query<(), With<Awaited>>,
    entrances: Query<(), (With<Entrance>, Without<Drying>)>,
) -> bool {
    awaited.is_empty() && entrances.is_empty()
}

/// Names a boss once everybody stands there. Any press sends the name away.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn enter(
    time: Res<Time>,
    mut commands: Commands,
    mut kit: Kit,
    sight: Sight,
    intent: Res<Intent>,
    state: Res<BattleState>,
    undressed: Query<(), (With<Person>, Without<Bones>)>,
    mut awaited: Query<(Entity, &mut Awaited)>,
    mut entrances: Query<(Entity, &mut Entrance), Without<Drying>>,
) {
    for (entity, mut entrance) in &mut entrances {
        entrance.age += time.delta_secs();
        let pressed = intent.confirm || intent.cancel;
        if entrance.age > STAY || pressed || state.phase != Phase::Menu {
            commands.entity(entity).insert(Drying::within(0.25));
        }
    }
    for (entity, mut awaited) in &mut awaited {
        awaited.0 += time.delta_secs();
        let boss = matches!(state.encounter_kind, EncounterKind::Boss(_));
        let room = sight.between().filter(|_| undressed.is_empty());
        if boss && room.is_none() && awaited.0 < PATIENCE {
            continue;
        }
        commands.entity(entity).despawn();
        if let Some(room) = room.filter(|_| boss) {
            proclaim(&mut commands, &mut kit, room, &state.enemy.name);
        }
    }
}

/// Writes a name downwards, as on a hanging scroll, and puts the seal of the great ones beside it.
fn proclaim(commands: &mut Commands, kit: &mut Kit, room: Rect, name: &str) {
    let count = name.chars().count() as f32;
    // the ground needs a little more than the letters
    let long = count + 0.8;
    let letter = (room.height() / long).min(room.width() * 0.36);
    let size = Vec2::new(letter * 1.46, letter * long);
    let ground = kit.paint(Brush::Dab, INK.with_alpha(0.90));
    let written = |i: f32| 0.14 + 0.09 * i;
    commands
        .spawn((
            Entrance { age: 0.0 },
            DespawnOnExit(AppState::Battle),
            GlobalZIndex(20),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..super::at(Rect::from_center_size(room.center(), size))
            },
        ))
        .with_children(|column| {
            // the brush comes down from above
            column.spawn((
                ground,
                Drawn::after(0.0, 0.30),
                UiTransform::from_rotation(Rot2::degrees(90.0)),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px((size.x - size.y) * 0.5),
                    top: Val::Px((size.y - size.x) * 0.5),
                    width: Val::Px(size.y),
                    height: Val::Px(size.x),
                    ..default()
                },
            ));
            for (i, sign) in name.chars().enumerate() {
                let wait = written(i as f32);
                column.spawn((
                    kit.title(sign, letter, TEXT),
                    LineHeight::RelativeToFont(1.0),
                    TextLayout::no_wrap(),
                    Late(wait),
                    Visibility::Hidden,
                    Swoop {
                        age: -wait,
                        from: 1.5,
                    },
                    UiTransform::default(),
                ));
            }
            let side = letter * 0.52;
            let wait = written(count) + 0.08;
            column
                .spawn((
                    ImageNode::new(kit.assets.load("ui/paper/seal.webp")),
                    Late(wait),
                    Visibility::Hidden,
                    Swoop {
                        age: -wait,
                        from: 2.2,
                    },
                    UiTransform::from_rotation(Rot2::degrees(-4.0)),
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Percent(100.0),
                        bottom: Val::Px(letter * 0.30),
                        margin: UiRect::right(Val::Px(-letter * 0.12)),
                        width: Val::Px(side),
                        height: Val::Px(side),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .with_child(kit.icon("boss", side * 0.70, PAPER));
        });
}

/// Comes down onto the paper from closer to the eye.
#[derive(Component)]
pub(super) struct Swoop {
    age: f32,
    from: f32,
}

const DOWN: f32 = 0.13;

/// Seconds from the victory until its mark begins to come down, and until it lies on the paper.
const RAISED: f32 = 0.12;
pub(in crate::game::battle) const STAMPED: f32 = RAISED + DOWN;

pub(super) fn swoop(time: Res<Time>, mut pieces: Query<(&mut Swoop, &mut UiTransform)>) {
    for (mut piece, mut form) in &mut pieces {
        if piece.age < DOWN {
            piece.age += time.delta_secs();
            let down = EaseFunction::QuadraticIn.sample_clamped(piece.age / DOWN);
            form.scale = Vec2::splat(piece.from + (1.0 - piece.from) * down);
        }
    }
}

#[derive(Component)]
pub(super) struct Triumph;

/// Rings the victory with one stroke, and shows what it brought.
pub(super) fn close(
    mut commands: Commands,
    mut kit: Kit,
    sight: Sight,
    canvas: Res<Canvas>,
    state: Res<BattleState>,
    there: Query<(), With<Triumph>>,
) {
    if state.phase != Phase::Won || !there.is_empty() {
        return;
    }
    /// Below the ring, for what the victory brought.
    const SPOILS: f32 = 52.0;
    let room = sight
        .after()
        .unwrap_or(Rect::from_corners(Vec2::ZERO, canvas.0));
    let round = (room.width().min(room.height() - SPOILS) * 0.86).min(230.0);
    let middle = room.center() - Vec2::Y * SPOILS * 0.5;
    let ring = kit.paint(Brush::Enso, VERMILION);
    commands
        .spawn((
            Triumph,
            DespawnOnExit(AppState::Battle),
            GlobalZIndex(20),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..super::at(Rect::from_center_size(middle, Vec2::splat(round)))
            },
        ))
        .with_children(|mark| {
            // a drop of ink that spreads to the ring
            mark.spawn((
                BackgroundColor(INK.with_alpha(0.86)),
                Swoop {
                    age: 0.0,
                    from: 0.1,
                },
                UiTransform::from_scale(Vec2::splat(0.1)),
                Node {
                    border_radius: BorderRadius::MAX,
                    ..around(-round * 0.09)
                },
            ));
            mark.spawn((ring, Drawn::after(0.03, 0.28), around(0.0)));
            mark.spawn((
                kit.title("胜", round * 0.60, TEXT),
                TextLayout::no_wrap(),
                Late(RAISED),
                Visibility::Hidden,
                Swoop {
                    age: -RAISED,
                    from: 1.6,
                },
                UiTransform::default(),
            ));
            if !state.spoils.is_empty() {
                spoils(mark, &mut kit, &state);
            }
        });
}

fn spoils(mark: &mut ChildSpawnerCommands, kit: &mut Kit, state: &BattleState) {
    let paint = kit.paint(Brush::Stroke, INK.with_alpha(0.86));
    mark.spawn((
        Bearing::from(1.0, -18.0),
        UiTransform::default(),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(100.0),
            margin: UiRect::top(Val::Px(6.0)),
            padding: UiRect::axes(Val::Px(30.0), Val::Px(8.0)),
            column_gap: Val::Px(20.0),
            ..default()
        },
    ))
    .with_children(|spoils| {
        spoils.spawn((
            paint,
            Drawn::after(0.12, 0.2),
            Node {
                right: Val::Px(-20.0),
                ..around(0.0)
            },
        ));
        spoils
            .spawn((
                Late(0.20),
                Visibility::Hidden,
                Node {
                    column_gap: Val::Px(20.0),
                    ..default()
                },
            ))
            .with_children(|gains| {
                for gain in &state.spoils {
                    pieces::gain_tag(gains, kit, Ground::Ink, *gain);
                }
            });
    });
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn nothing_else_is_said_while_a_boss_steps_up() {
        let mut world = World::new();
        let quiet = |world: &mut World| world.run_system_once(introduced).unwrap();
        assert!(quiet(&mut world));
        let wait = world.spawn(Awaited(0.0)).id();
        assert!(!quiet(&mut world));
        world.despawn(wait);
        let name = world.spawn(Entrance { age: 0.0 }).id();
        assert!(!quiet(&mut world));
        world.entity_mut(name).insert(Drying::within(0.2));
        assert!(quiet(&mut world), "a name that is going holds nobody up");
    }

    #[test]
    fn a_letter_lands_on_the_paper_and_stays() {
        let mut world = World::new();
        let mut time = Time::<()>::default();
        time.advance_by(std::time::Duration::from_millis(50));
        world.insert_resource(time);
        let letter = world
            .spawn((
                Swoop {
                    age: -0.05,
                    from: 1.5,
                },
                UiTransform::default(),
            ))
            .id();
        let mut scale = || {
            world.run_system_once(swoop).unwrap();
            world.get::<UiTransform>(letter).unwrap().scale.x
        };
        let way: Vec<f32> = (0..5).map(|_| scale()).collect();
        assert!(way.is_sorted_by(|a, b| a >= b), "{way:?}");
        assert_eq!((way[0], way[4]), (1.5, 1.0));
    }
}
