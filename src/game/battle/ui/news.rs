//! The one line at the top that tells what the picture cannot: a sentence that dries after a while, or the name
//! of a blow, called out while it is struck.

use std::collections::VecDeque;

use bevy::prelude::*;

use super::{
    super::{BattleState, News, Phase, feel::Target},
    Late, around, at,
    layout::layout,
};
use crate::game::{
    state::AppState,
    ui::{
        Canvas, GOLD_BRIGHT, INK, TEXT, VERMILION,
        ink::{Brush, Drawn, Drying, Kit},
    },
};

/// What is still to be told, one after the other.
#[derive(Resource, Default)]
pub(super) struct Herald {
    lines: VecDeque<News>,
    /// Seconds that the present line stays.
    left: f32,
    phase: Option<Phase>,
}

#[derive(Component)]
pub(super) struct Told;

/// Seconds it takes to read a line.
fn reading(news: &News) -> f32 {
    match news {
        News::Told(line) => 1.3 + 0.10 * line.chars().count() as f32,
        News::Called(..) => 1.0,
    }
}

pub(super) fn hush(mut herald: ResMut<Herald>) {
    *herald = Herald::default();
}

/// Takes over what is new. Once the hero acts, nobody wants to hear the rest of the old.
pub(super) fn listen(mut state: ResMut<BattleState>, mut herald: ResMut<Herald>) {
    if herald.phase == Some(Phase::Menu) && state.phase != Phase::Menu {
        herald.lines.clear();
        herald.left = 0.0;
    }
    if herald.phase != Some(state.phase) {
        herald.phase = Some(state.phase);
    }
    if state.news.is_empty() {
        return;
    }
    for news in std::mem::take(&mut state.news) {
        if matches!(news, News::Called(..)) {
            // it is called at this moment or never
            herald.lines.clear();
            herald.left = 0.0;
        }
        herald.lines.push_back(news);
    }
}

/// Writes the lines, never two at once.
pub(super) fn tell(
    time: Res<Time>,
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    mut herald: ResMut<Herald>,
    told: Query<(Entity, Has<Drying>), With<Told>>,
) {
    if let Some((line, drying)) = told.iter().next() {
        herald.left -= time.delta_secs();
        if herald.left <= 0.0 && !drying {
            commands.entity(line).insert(Drying::within(0.14));
        }
        return;
    }
    let Some(news) = herald.lines.pop_front() else {
        return;
    };
    herald.left = reading(&news);
    let place = layout(&canvas).news;
    let ground = match news {
        News::Called(_, Target::Enemy) => VERMILION,
        _ => INK.with_alpha(0.84),
    };
    let paint = kit.paint(Brush::Stroke, ground);
    commands
        .spawn((
            Told,
            DespawnOnExit(AppState::Battle),
            GlobalZIndex(7),
            Node {
                justify_content: JustifyContent::Center,
                ..at(place)
            },
        ))
        .with_children(|line| {
            // the ground is as long as the words, with a dry end
            line.spawn(Node {
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|patch| {
                patch.spawn((
                    paint,
                    Drawn::after(0.0, 0.18),
                    Node {
                        left: Val::Px(-30.0),
                        right: Val::Px(-46.0),
                        ..around(4.0)
                    },
                ));
                let mut words = match &news {
                    News::Told(line) => patch.spawn(kit.words(line.clone(), 21.0, TEXT)),
                    News::Called(name, Target::Hero) => {
                        patch.spawn(kit.title(*name, 40.0, GOLD_BRIGHT))
                    }
                    News::Called(name, Target::Enemy) => patch.spawn(kit.title(*name, 40.0, TEXT)),
                };
                words.insert((TextLayout::no_wrap(), Late(0.10), Visibility::Hidden));
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::battle::{EncounterKind, tests::status_test_state};

    fn heard(state: &mut BattleState, herald: Herald) -> Herald {
        let mut app = App::new();
        app.insert_resource(state.clone())
            .insert_resource(herald)
            .add_systems(Update, listen);
        app.update();
        *state = app.world_mut().remove_resource().unwrap();
        app.world_mut().remove_resource().unwrap()
    }

    #[test]
    fn sentences_wait_for_each_other_and_a_call_for_nobody() {
        let mut state = status_test_state(EncounterKind::Random);
        state.phase = Phase::Menu;
        state.tell("一");
        state.tell("二");
        let herald = heard(&mut state, Herald::default());
        assert_eq!(herald.lines.len(), 2);
        assert!(state.news.is_empty());
        state.news.push(News::Called("流光", Target::Hero));
        let herald = heard(&mut state, herald);
        assert_eq!(herald.lines, [News::Called("流光", Target::Hero)]);
    }

    #[test]
    fn nobody_listens_to_old_news_once_the_hero_acts() {
        let mut state = status_test_state(EncounterKind::Random);
        state.phase = Phase::Menu;
        state.tell("一");
        let mut herald = heard(&mut state, Herald::default());
        herald.left = 2.0;
        state.phase = Phase::PlayerActing;
        let herald = heard(&mut state, herald);
        assert!(herald.lines.is_empty() && herald.left == 0.0);
    }

    #[test]
    fn a_longer_sentence_stays_longer() {
        let told = |line: &str| reading(&News::Told(line.into()));
        assert!(told("它冻得动弹不得。") < told("你照应过的人送了药，还说了它的习性。"));
        assert!(told("它冻得动弹不得。") > 1.5);
    }
}
