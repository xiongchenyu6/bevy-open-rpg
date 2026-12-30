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
    /// Its move after this one, if he does what he has chosen.
    then: Option<EnemyIntent>,
}

/// What the sign takes of the screen, with the move after this one that hangs out of its lower corner so far.
pub(in crate::game::battle) const SIZE: Vec2 = Vec2::new(138.0 + NEXT.x, 60.0 + NEXT.y);
const NEXT: Vec2 = Vec2::new(12.0, 15.0);

/// Icon of a move, its colour, its name and what it means.
fn sign_of(intent: EnemyIntent) -> (&'static str, Color, &'static str, &'static str) {
    match intent {
        EnemyIntent::Strike => ("combo", CORAL, "扑击", "它要扑上来打你"),
        EnemyIntent::Charge => (
            "charge",
            GOLD,
            "蓄力",
            "它在蓄力，这回合不动手，下回合必是狠狠一击",
        ),
        EnemyIntent::Heavy => (
            "heavy",
            PAPER,
            "重击",
            "这一下很重。御守能卸去大半，还能借力反击",
        ),
        EnemyIntent::Special => (
            "curse",
            PAPER,
            "绝招",
            "它要使出绝招了。御守能卸去大半，打散架势能叫它落空",
        ),
        EnemyIntent::Drain => (
            "drain",
            VIOLET,
            "摄灵",
            "它要缠住你，伤你的同时吸走灵力。御守守得住灵力",
        ),
        EnemyIntent::Brace => (
            "guard",
            SPIRIT,
            "护身",
            "它护着要害出手：剑招只伤得了它一半，仙术照旧",
        ),
        EnemyIntent::Gather => (
            "health",
            JADE,
            "歇气",
            "它要歇一口气，恢复一些气血，不会动手",
        ),
        EnemyIntent::Spread => (
            "miasma",
            HAZE,
            "吐瘴",
            "它要吐出瘴气：雾再浓一层，它还借此养回气血",
        ),
        EnemyIntent::Crush => (
            "crush",
            PAPER,
            "破守",
            "它抡圆了砸下来，御守挡不住。可它这时浑身是破绽：这一手多伤一半",
        ),
        EnemyIntent::Parry => (
            "parry",
            SPIRIT,
            "架剑",
            "它架着剑等你先动手：剑招会原样还到你身上，仙术和绝技不会",
        ),
        EnemyIntent::Soar => (
            "soar",
            GOLD,
            "腾空",
            "它飞在半空：剑招只够得着它一半，仙术照旧。下一手是俯冲",
        ),
    }
}

impl Omen {
    /// Whether it is worth being afraid of.
    fn dangerous(self) -> bool {
        (self.intent.heavy() || self.intent == EnemyIntent::Crush) && !self.averted()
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
        answer: ahead.reply.answer,
        eased: ahead.coming().answer,
        then: ahead.coming().then,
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
                    padding: UiRect {
                        right: Val::Px(NEXT.x),
                        bottom: Val::Px(NEXT.y),
                        ..default()
                    },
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
        .insert(Tooltip(about(now).into()))
        .with_children(|sign| write(sign, &mut kit, now, new));
}

/// What the sign means, and what comes after it.
fn about(omen: Omen) -> String {
    let mut words = sign_of(omen.intent).3.to_string();
    if let Some(then) = omen.then {
        words += &format!("\n再下一手：{}", sign_of(then).2);
    }
    words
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
            right: Val::Px(side + NEXT.x),
            bottom: Val::Px(NEXT.y),
            ..around(0.0)
        },
    ));
    if new {
        patch.insert(Drawn::after(0.1, 0.25));
    }
    let (icon, colour, ..) = sign_of(omen.intent);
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
    if let Some(then) = omen.then {
        let ground = kit.paint(Brush::Dab, INK.with_alpha(0.72));
        let (icon, colour, ..) = sign_of(then);
        let mut next = sign.spawn((
            ground,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(side),
                bottom: Val::ZERO,
                width: Val::Px(38.0),
                height: Val::Px(32.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
        ));
        if new {
            next.insert((Late(0.34), Visibility::Hidden));
        }
        next.with_child(kit.icon(icon, 22.0, colour.with_alpha(0.9)));
    }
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
                right: Val::Px(NEXT.x - 10.0),
                top: Val::Px((SIZE.y - NEXT.y) * 0.5 - 6.0),
                height: Val::Px(12.0),
                ..default()
            },
        ));
    }
}

/// Keeps the sign at the foe's head while the camera moves.
pub(super) fn follow(sight: Sight, mut signs: Query<&mut Node, With<Omen>>) {
    let at = sight.berth(SIZE, None);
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
            then: None,
        }
    }

    #[test]
    fn a_heavy_blow_is_dangerous_until_it_is_averted() {
        let blow = Answer::Blow(20, 26);
        assert!(omen(EnemyIntent::Heavy, blow, blow).dangerous());
        assert!(omen(EnemyIntent::Special, blow, Answer::Blow(4, 6)).dangerous());
        assert!(!omen(EnemyIntent::Heavy, blow, Answer::Prevented).dangerous());
        assert!(!omen(EnemyIntent::Strike, blow, blow).dangerous());
        assert!(omen(EnemyIntent::Crush, blow, blow).dangerous());
    }

    #[test]
    fn the_sign_tells_what_comes_after_it() {
        let blow = Answer::Blow(20, 26);
        let last = omen(EnemyIntent::Heavy, blow, blow);
        assert!(!about(last).contains('\n'));
        let first = Omen {
            then: Some(EnemyIntent::Heavy),
            ..last
        };
        assert!(about(first).ends_with("再下一手：重击"));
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
