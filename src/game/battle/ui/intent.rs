//! What the foe will do next, hanging over its head.

use bevy::prelude::*;

use super::{
    super::{BattleState, EnemyIntent, Phase, arena::Sight, rules::Answer},
    Bearing, Foresight, HAZE, Late, around,
};
use crate::game::{
    state::AppState,
    ui::{
        CORAL, GOLD, INK, JADE, PAPER, SPIRIT, TEXT, Tooltip, VERMILION, VIOLET,
        ink::{Brush, Drawn, Drying, Kit},
    },
};

/// The sign over its head, and what it says: the move, what it takes from the hero as he stands, and what it
/// takes if he does what he has chosen.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(super) struct Omen {
    intent: EnemyIntent,
    answer: Answer,
    eased: Answer,
}

/// What the sign takes of the screen.
pub(in crate::game::battle) const SIZE: Vec2 = Vec2::new(138.0, 60.0);

impl Omen {
    fn icon(self) -> (&'static str, Color) {
        match self.intent {
            EnemyIntent::Strike => ("combo", CORAL),
            EnemyIntent::Charge => ("charge", GOLD),
            EnemyIntent::Heavy => ("heavy", PAPER),
            EnemyIntent::Special => ("curse", PAPER),
            EnemyIntent::Drain => ("drain", VIOLET),
            EnemyIntent::Brace => ("guard", SPIRIT),
            EnemyIntent::Gather => ("health", JADE),
            EnemyIntent::Spread => ("miasma", HAZE),
        }
    }

    fn about(self) -> &'static str {
        match self.intent {
            EnemyIntent::Strike => "它要扑上来打你",
            EnemyIntent::Charge => "它在蓄力，这回合不动手，下回合必是狠狠一击",
            EnemyIntent::Heavy => "它蓄足了力，这一下很重。御守能卸去大半，还能借力反击",
            EnemyIntent::Special => "它要使出绝招了。御守能卸去大半，打散架势能叫它落空",
            EnemyIntent::Drain => "它要缠住你，伤你的同时吸走灵力",
            EnemyIntent::Brace => "它护着要害出手：剑招只伤得了它一半，仙术照旧",
            EnemyIntent::Gather => "它要歇一口气，恢复一些气血，不会动手",
            EnemyIntent::Spread => "它要吐出瘴气：雾再浓一层，它还借此养回气血",
        }
    }

    /// Whether it is worth being afraid of.
    fn dangerous(self) -> bool {
        self.intent.heavy() && !self.averted()
    }

    /// Whether the chosen command keeps the foe from doing it.
    fn averted(self) -> bool {
        self.eased == Answer::Prevented
            || matches!(self.answer, Answer::Blow(..)) && self.eased == Answer::Nothing
    }
}

/// `4–9`, or `4` where it is certain.
pub(super) fn range(least: i32, most: i32) -> String {
    if least == most {
        least.to_string()
    } else {
        format!("{least}–{most}")
    }
}

/// Hangs the sign up while the hero thinks, and rewrites it when he thinks of something else.
pub(super) fn announce(
    mut commands: Commands,
    mut kit: Kit,
    state: Res<BattleState>,
    ahead: Res<Foresight>,
    mut signs: Query<(Entity, &mut Omen, &mut Bearing), Without<Drying>>,
) {
    if state.phase != Phase::Menu {
        for (sign, ..) in &signs {
            commands.entity(sign).insert(Drying::within(0.2));
        }
        return;
    }
    let now = Omen {
        intent: state.intent,
        answer: ahead.answer,
        eased: ahead.coming().answer,
    };
    let new = signs.is_empty();
    let sign = if let Some((sign, mut shown, mut bearing)) = signs.iter_mut().next() {
        if *shown == now {
            return;
        }
        *shown = now;
        bearing.breath = breath(now);
        commands.entity(sign).despawn_related::<Children>();
        sign
    } else {
        commands
            .spawn((
                now,
                Bearing::from(0.7, 0.0).breathing(breath(now)),
                UiTransform::default(),
                DespawnOnExit(AppState::Battle),
                Interaction::default(),
                GlobalZIndex(3),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(SIZE.x),
                    height: Val::Px(SIZE.y),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    display: Display::None,
                    ..default()
                },
            ))
            .id()
    };
    commands
        .entity(sign)
        .insert(Tooltip(now.about().into()))
        .with_children(|sign| write(sign, &mut kit, now, new));
}

fn breath(omen: Omen) -> f32 {
    if omen.dangerous() { 0.05 } else { 0.0 }
}

fn write(sign: &mut ChildSpawnerCommands, kit: &mut Kit, omen: Omen, new: bool) {
    let averted = omen.averted();
    let ground = kit.paint(
        Brush::Dab,
        if omen.dangerous() {
            VERMILION
        } else {
            INK.with_alpha(0.88)
        },
    );
    let number = match (omen.answer, omen.eased) {
        (_, Answer::Blow(least, most)) => Some((least, most, omen.eased != omen.answer)),
        (Answer::Blow(least, most), _) => Some((least, most, false)),
        _ => None,
    };
    // an icon alone needs less ground
    let side = if number.is_some() { 0.0 } else { 26.0 };
    let mut patch = sign.spawn((
        ground,
        Node {
            left: Val::Px(side),
            right: Val::Px(side),
            ..around(0.0)
        },
    ));
    if new {
        patch.insert(Drawn::after(0.1, 0.25));
    }
    let (icon, colour) = omen.icon();
    let faded = |colour: Color| {
        if averted {
            colour.with_alpha(0.45)
        } else {
            colour
        }
    };
    let mut said = sign.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: Val::Px(6.0),
        ..default()
    });
    if new {
        said.insert((Late(0.24), Visibility::Hidden));
    }
    said.with_children(|said| {
        said.spawn(kit.icon(icon, 42.0, faded(colour)));
        if let Some((least, most, eased)) = number {
            let colour = if eased {
                Color::srgb(0.66, 0.93, 0.80)
            } else {
                TEXT
            };
            said.spawn((
                kit.title(range(least, most), 34.0, faded(colour)),
                TextLayout::no_wrap(),
            ));
        }
    });
    if averted {
        // struck out
        let line = kit.paint(Brush::Stroke, GOLD);
        sign.spawn((
            line,
            Drawn::after(0.0, 0.16),
            UiTransform::from_rotation(Rot2::degrees(-9.0)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(6.0),
                right: Val::Px(-10.0),
                top: Val::Px(SIZE.y * 0.5 - 6.0),
                height: Val::Px(12.0),
                ..default()
            },
        ));
    }
}

/// Keeps the sign at the foe's head while the camera moves.
pub(super) fn follow(sight: Sight, mut signs: Query<&mut Node, With<Omen>>) {
    let at = sight.berth(SIZE);
    for mut node in &mut signs {
        let Some(at) = at else {
            node.display = Display::None;
            continue;
        };
        let corner = at - SIZE * 0.5;
        node.display = Display::Flex;
        (node.left, node.top) = (Val::Px(corner.x), Val::Px(corner.y));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn omen(intent: EnemyIntent, answer: Answer, eased: Answer) -> Omen {
        Omen {
            intent,
            answer,
            eased,
        }
    }

    #[test]
    fn a_heavy_blow_is_dangerous_until_it_is_averted() {
        let blow = Answer::Blow(20, 26);
        assert!(omen(EnemyIntent::Heavy, blow, blow).dangerous());
        assert!(omen(EnemyIntent::Special, blow, Answer::Blow(4, 6)).dangerous());
        assert!(!omen(EnemyIntent::Heavy, blow, Answer::Prevented).dangerous());
        assert!(!omen(EnemyIntent::Strike, blow, blow).dangerous());
    }

    #[test]
    fn only_a_blow_that_does_not_come_is_struck_out() {
        let blow = Answer::Blow(3, 9);
        assert!(omen(EnemyIntent::Strike, blow, Answer::Nothing).averted());
        assert!(omen(EnemyIntent::Charge, Answer::Nothing, Answer::Prevented).averted());
        assert!(!omen(EnemyIntent::Charge, Answer::Nothing, Answer::Nothing).averted());
        assert!(!omen(EnemyIntent::Strike, blow, Answer::Blow(1, 2)).averted());
    }

    #[test]
    fn a_range_is_written_once_where_it_is_certain() {
        assert_eq!(range(4, 9), "4–9");
        assert_eq!(range(7, 7), "7");
    }
}
