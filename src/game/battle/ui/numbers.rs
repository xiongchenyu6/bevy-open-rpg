//! What every blow takes, written into the air next to whom it hits.

use bevy::prelude::*;

use super::{
    super::{
        BattleFeel, BattleState, Phase, arena::Sight, feel, feel::BattleStreakState, feel::Target,
    },
    HAZE,
    layout::{layout, nearest_free},
};
use crate::game::{
    core::PlayerStats,
    state::AppState,
    ui::{
        Canvas, GOLD, PAPER,
        ink::Kit,
        pieces::{self, Edge},
    },
};

/// What a number is about, which decides how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::game::battle) enum Kind {
    /// The hero's sword.
    Blow,
    Art,
    /// A blow of an element that the foe cannot bear.
    Weak,
    /// A counter, or a blow at a foe that stands open.
    Crit,
    /// The sword sister's.
    Follow,
    /// A blow that armour or a guard has softened.
    Guarded,
    /// The hero is hurt.
    Wound,
    Heal,
    Spirit,
    Poison,
    Burn,
    /// The haze that he breathes in.
    Miasma,
    /// The foe's stance gives way.
    Break,
}

impl Kind {
    fn colour(self) -> Color {
        match self {
            Self::Blow => PAPER,
            Self::Art => Color::srgb(0.62, 0.90, 0.98),
            Self::Weak | Self::Crit | Self::Break => Color::srgb(1.0, 0.80, 0.34),
            Self::Follow => Color::srgb(0.80, 0.84, 1.0),
            Self::Guarded => Color::srgb(0.70, 0.74, 0.74),
            Self::Wound => Color::srgb(0.98, 0.38, 0.30),
            Self::Heal => Color::srgb(0.56, 0.90, 0.58),
            Self::Spirit => Color::srgb(0.42, 0.80, 0.94),
            Self::Poison => Color::srgb(0.72, 0.88, 0.34),
            Self::Burn => Color::srgb(1.0, 0.58, 0.24),
            Self::Miasma => HAZE,
        }
    }

    fn text(self, amount: i32) -> String {
        match self {
            Self::Break => "破".into(),
            Self::Guarded if amount == 0 => "挡".into(),
            Self::Heal | Self::Spirit => format!("{amount:+}").replace('-', "−"),
            _ => amount.to_string(),
        }
    }

    /// Height of the letters: a heavy blow is written with a larger brush. `share` is what it takes of
    /// everything that the one it hits has.
    fn size(self, share: f32) -> f32 {
        let weight = (share / 0.35).clamp(0.0, 1.0).sqrt();
        match self {
            Self::Break => 78.0,
            Self::Crit => 52.0 + 24.0 * weight,
            Self::Weak => 46.0 + 24.0 * weight,
            Self::Blow | Self::Art | Self::Wound => 38.0 + 30.0 * weight,
            Self::Follow | Self::Guarded => 34.0 + 14.0 * weight,
            Self::Heal | Self::Spirit | Self::Poison | Self::Burn | Self::Miasma => 34.0,
        }
    }

    fn life(self) -> f32 {
        match self {
            Self::Crit | Self::Weak | Self::Break => 1.15,
            _ => 0.95,
        }
    }
}

/// A number that waits for its blow.
#[derive(Component, Clone, Copy, Debug)]
pub(in crate::game::battle) struct Due {
    on: Target,
    kind: Kind,
    amount: i32,
    wait: f32,
}

/// Writes a number once the blow lands, `wait` seconds of the fight from now.
pub(in crate::game::battle) fn write(
    commands: &mut Commands,
    on: Target,
    kind: Kind,
    amount: i32,
    wait: f32,
) {
    if amount != 0 || kind == Kind::Guarded {
        let due = Due {
            on,
            kind,
            amount,
            wait,
        };
        commands.spawn((due, DespawnOnExit(AppState::Battle)));
    }
}

/// How far a number climbs.
const RISE: f32 = 30.0;

#[derive(Component)]
pub(super) struct Number {
    kind: Kind,
    age: f32,
    /// Everything it passes on its way up.
    room: Rect,
}

/// Width and height of brush letters.
fn extent(text: &str, size: f32) -> Vec2 {
    let ems = text.chars().map(|c| if c.is_ascii() { 0.52 } else { 1.0 });
    Vec2::new(ems.sum::<f32>() * size + 8.0, size * 1.1)
}

/// Writes the numbers whose blows land now, none on top of another.
#[allow(clippy::too_many_arguments)]
pub(super) fn land(
    mut commands: Commands,
    time: Res<Time>,
    kit: Kit,
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    canvas: Res<Canvas>,
    sight: Sight,
    mut due: Query<(Entity, &mut Due)>,
    numbers: Query<&Number>,
) {
    let screen = Rect::from_corners(Vec2::ZERO, canvas.0).inflate(-4.0);
    let mut taken: Vec<Rect> = numbers.iter().map(|number| number.room).collect();
    taken.extend(layout(&canvas).parts());
    for (entity, mut due) in &mut due {
        if due.wait > feel::CONTACT_EPSILON_SECS {
            due.wait -= feel.dt();
            continue;
        }
        let Some(figure) = sight.figure(due.on) else {
            // nobody stands there yet; where nobody ever will, it is not written
            due.wait -= time.delta_secs();
            if due.wait < -8.0 {
                commands.entity(entity).despawn();
            }
            continue;
        };
        let whole = match due.on {
            Target::Hero => stats.max_hp,
            Target::Enemy => state.enemy.max_hp,
        };
        let text = due.kind.text(due.amount);
        let size = due.kind.size(due.amount.abs() as f32 / whole.max(1) as f32);
        let own = extent(&text, size) + Vec2::Y * RISE;
        // beside the head, on the side that the blow came from
        let side = if due.on == Target::Hero { 1.0 } else { -1.0 };
        let point = Vec2::new(
            figure.center().x + side * figure.width() * 0.22,
            figure.min.y - own.y * 0.2,
        );
        let middle = nearest_free(point, own, screen, &taken).unwrap_or(point);
        let room = Rect::from_center_size(middle, own);
        taken.push(room);
        commands.entity(entity).despawn();
        commands
            .spawn((
                Number {
                    kind: due.kind,
                    age: 0.0,
                    room,
                },
                DespawnOnExit(AppState::Battle),
                GlobalZIndex(8),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(room.min.x),
                    top: Val::Px(room.max.y - own.y + RISE),
                    width: Val::Px(own.x),
                    height: Val::Px(own.y - RISE),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                UiTransform::from_scale(Vec2::ZERO),
            ))
            .with_children(|number| {
                pieces::edged(number, &kit, text, size, due.kind.colour(), ());
            });
    }
}

/// How large a number is `age` seconds after its blow: it jumps out and settles.
fn pop(kind: Kind, age: f32) -> f32 {
    let most = match kind {
        Kind::Crit | Kind::Break => 1.55,
        Kind::Weak => 1.42,
        Kind::Heal | Kind::Spirit => 1.08,
        _ => 1.28,
    };
    let out = (age / 0.07).clamp(0.0, 1.0);
    let back = EaseFunction::CubicOut.sample_clamped((age - 0.07) / 0.18);
    (0.35 + (most - 0.35) * out) + (1.0 - most) * back
}

/// Lets the numbers climb and dry away.
pub(super) fn rise(
    time: Res<Time>,
    mut commands: Commands,
    mut numbers: Query<(Entity, &mut Number, &mut UiTransform)>,
    inside: Query<&Children>,
    mut letters: Query<(&mut TextColor, Has<Edge>)>,
) {
    for (entity, mut number, mut form) in &mut numbers {
        number.age += time.delta_secs();
        let (age, life) = (number.age, number.kind.life());
        if age >= life {
            commands.entity(entity).despawn();
            continue;
        }
        let up = EaseFunction::QuarticOut.sample_clamped(age / 0.7) * RISE;
        *form = UiTransform {
            translation: Val2::px(0.0, -up),
            scale: Vec2::splat(pop(number.kind, age)),
            rotation: if number.kind == Kind::Break {
                Rot2::degrees(-7.0)
            } else {
                Rot2::IDENTITY
            },
        };
        let left = ((life - age) / 0.24).clamp(0.0, 1.0);
        if left < 1.0 {
            for letter in inside.iter_descendants(entity) {
                if let Ok((mut colour, edge)) = letters.get_mut(letter) {
                    // several edges lie on each other and would outlast the letter
                    colour.0.set_alpha(if edge { left.powi(3) } else { left });
                }
            }
        }
    }
}

/// How many blows have landed one after the other.
#[derive(Component)]
pub(super) struct Streak(u32);

/// Fewer are nothing to count.
const WORTH_COUNTING: u32 = 3;

fn worth_counting(hits: u32, phase: Phase) -> bool {
    hits >= WORTH_COUNTING && phase != Phase::Menu
}

/// Counts the blows next to the foe's head while they fall.
pub(super) fn count(
    mut commands: Commands,
    kit: Kit,
    streak: Res<BattleStreakState>,
    state: Res<BattleState>,
    sight: Sight,
    mut shown: Query<(Entity, &Streak, &mut Node, &mut UiTransform)>,
) {
    const SIZE: Vec2 = Vec2::new(112.0, 60.0);
    let hits = streak.streak_hits;
    let at = sight
        .berth(SIZE)
        .filter(|_| worth_counting(hits, state.phase));
    let mut there = false;
    for (entity, counted, mut node, mut form) in &mut shown {
        let Some(at) = at.filter(|_| counted.0 == hits) else {
            commands.entity(entity).despawn();
            continue;
        };
        there = true;
        node.left = Val::Px(at.x - SIZE.x * 0.5);
        node.top = Val::Px(at.y - SIZE.y * 0.5);
        form.scale = Vec2::splat(1.0 + 0.45 * streak.pop_secs / feel::STREAK_POP_SECS);
    }
    let Some(at) = at.filter(|_| !there) else {
        return;
    };
    commands
        .spawn((
            Streak(hits),
            DespawnOnExit(AppState::Battle),
            GlobalZIndex(7),
            Node {
                align_items: AlignItems::Baseline,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(4.0),
                ..super::at(Rect::from_center_size(at, SIZE))
            },
            UiTransform::from_rotation(Rot2::degrees(-5.0)),
        ))
        .with_children(|row| {
            let colour = if hits >= 6 { Kind::Crit.colour() } else { GOLD };
            pieces::edged(row, &kit, hits.to_string(), 50.0, colour, ());
            pieces::edged(row, &kit, "连", 32.0, colour, ());
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heavier_blow_is_written_larger() {
        for kind in [Kind::Blow, Kind::Art, Kind::Weak, Kind::Crit, Kind::Wound] {
            assert!(kind.size(0.05) < kind.size(0.20), "{kind:?}");
        }
        assert!(Kind::Crit.size(0.1) > Kind::Blow.size(0.1));
    }

    #[test]
    fn a_number_says_whether_something_is_won_or_lost() {
        assert_eq!(Kind::Heal.text(12), "+12");
        assert_eq!(Kind::Spirit.text(-3), "−3");
        assert_eq!(Kind::Blow.text(18), "18");
        assert_eq!(Kind::Guarded.text(0), "挡");
    }

    #[test]
    fn a_number_jumps_out_and_settles() {
        for kind in [Kind::Blow, Kind::Crit, Kind::Heal] {
            assert!(pop(kind, 0.0) < 0.5);
            assert!(pop(kind, 0.07) > 1.0);
            assert!((pop(kind, 0.4) - 1.0).abs() < 0.001);
        }
    }

    #[test]
    fn only_a_row_of_blows_is_counted_and_only_while_they_fall() {
        assert!(!worth_counting(2, Phase::PlayerActing));
        assert!(worth_counting(3, Phase::PlayerActing));
        assert!(!worth_counting(5, Phase::Menu));
    }
}
