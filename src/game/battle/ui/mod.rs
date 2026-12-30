//! The battle screen. The fight is the picture; the interface keeps to the edges and withdraws while something
//! happens.
//!
//! - [`sides`]: who fights, and how they are
//! - [`intent`]: what the foe will do next, over its head
//! - [`commands`]: what the hero can do, and what would come of it
//! - [`news`]: the one line that tells what the picture cannot
//! - [`moments`]: a boss steps up, a fight is won or lost
//! - [`numbers`]: what every blow takes
//!
//! All of it only reads [`BattleState`]; [`commands::point`] turns presses into the [`Intent`] that the rules
//! answer to.
//!
//! [`Intent`]: crate::game::Intent

pub(super) mod commands;
pub(super) mod intent;
pub(super) mod layout;
pub(super) mod moments;
mod news;
pub(super) mod numbers;
mod sides;

use bevy::{prelude::*, ui::UiSystems};

use super::{
    BattleState, Phase,
    rules::{self, Command, Forecast, Refusal, Reply},
};
use crate::game::{
    core::PlayerStats, roguelike::RunState, roguelike::skill::Element, state::AppState,
    ui::pieces::skill_picture, world::WorldSet,
};

/// What would come of the chosen command, and what the foe is about to do. Worked out while the hero chooses.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
struct Foresight {
    chosen: Option<Command>,
    refusal: Option<Refusal>,
    forecast: Forecast,
    /// The foe's move against the hero as he stands now.
    reply: Reply,
}

impl Foresight {
    /// What is to be expected if the hero does what he has chosen, or nothing where he cannot do it.
    fn coming(&self) -> Forecast {
        if self.chosen.is_some() && self.refusal.is_none() {
            self.forecast
        } else {
            Forecast {
                answer: self.reply.answer,
                haze: (self.reply.haze, self.reply.haze),
                then: self.reply.then,
                ..default()
            }
        }
    }
}

/// Whatever may turn up in the middle of a fight is loaded before, so that it is there at once.
#[derive(Resource)]
struct Larder(#[allow(dead_code)] Vec<Handle<Image>>);

fn stock_up(mut commands: Commands, assets: Res<AssetServer>, run: Res<RunState>) {
    const SIGNS: [&str; 23] = [
        "combo", "charge", "heavy", "curse", "drain", "health", "miasma", "spirit", "defence",
        "counter", "drop", "broken", "poison", "burn", "freeze", "stun", "coin", "resolve", "boss",
        "camp", "crush", "parry", "soar",
    ];
    let elements = Element::ALL.map(|element| nature(element).0);
    let icons = SIGNS
        .into_iter()
        .chain(elements)
        .chain(commands::MENU.map(|(_, icon)| icon))
        .map(|icon| format!("ui/icons/{icon}.webp"));
    let arts = run.skills.iter().map(|id| skill_picture(*id));
    commands.insert_resource(Larder(
        icons.chain(arts).map(|path| assets.load(path)).collect(),
    ));
}

fn look_ahead(
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    run: Res<RunState>,
    mut ahead: ResMut<Foresight>,
) {
    let mut now = Foresight::default();
    if state.phase == Phase::Menu {
        now.reply = rules::reply(&state, &stats, &run);
        if let Some(command) = state.chosen(&run) {
            now.chosen = Some(command);
            now.refusal = rules::refusal(command, &state, &stats, &run);
            now.forecast = rules::foresee(command, &state, &stats, &run);
        }
    }
    ahead.set_if_neq(now);
}

/// A node that takes up this part of the screen.
fn at(rect: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(rect.min.x),
        top: Val::Px(rect.min.y),
        width: Val::Px(rect.width()),
        height: Val::Px(rect.height()),
        ..default()
    }
}

/// Fills its parent and `more` around it.
fn around(more: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(-more),
        right: Val::Px(-more),
        top: Val::Px(-more),
        bottom: Val::Px(-more),
        ..default()
    }
}

/// The haze of the miasma, on whatever tells of it.
const HAZE: Color = Color::srgb(0.74, 0.80, 0.42);

/// The colour before anything is painted with it.
fn hollow(colour: Color) -> Color {
    colour.with_alpha(0.0)
}

/// Icon and word of an element.
pub(super) fn nature(element: Element) -> (&'static str, &'static str) {
    match element {
        Element::Sword => ("elem_sword", "剑"),
        Element::Fire => ("elem_fire", "火"),
        Element::Ice => ("elem_ice", "冰"),
        Element::Thunder => ("elem_thunder", "雷"),
        Element::Wind => ("elem_wind", "风"),
        Element::Earth => ("elem_earth", "土"),
        Element::Water => ("elem_water", "水"),
        Element::Wood => ("elem_wood", "木"),
        Element::Light => ("elem_light", "光"),
        Element::Dark => ("elem_dark", "暗"),
    }
}

/// How a piece carries itself: it eases to its size and height, and a restless one breathes.
#[derive(Component, Clone, Copy, Debug)]
struct Bearing {
    scale: f32,
    lift: f32,
    breath: f32,
    now: Vec2,
}

impl Bearing {
    const REST: Self = Self {
        scale: 1.0,
        lift: 0.0,
        breath: 0.0,
        now: Vec2::new(1.0, 0.0),
    };

    /// Comes from this size and height.
    fn from(scale: f32, lift: f32) -> Self {
        Self {
            now: Vec2::new(scale, lift),
            ..Self::REST
        }
    }

    fn breathing(self, breath: f32) -> Self {
        Self { breath, ..self }
    }
}

fn carry(time: Res<Time>, mut pieces: Query<(&mut Bearing, &mut UiTransform)>) {
    let by = 1.0 - (-time.delta_secs() * 16.0).exp();
    let breath = (time.elapsed_secs() * 4.4).sin();
    for (mut bearing, mut form) in &mut pieces {
        let goal = Vec2::new(bearing.scale, bearing.lift);
        if bearing.now.distance(goal) > 0.001 {
            let next = bearing.now.lerp(goal, by);
            bearing.now = next;
        }
        let scale = Vec2::splat(bearing.now.x * (1.0 + bearing.breath * breath));
        let translation = Val2::px(0.0, -bearing.now.y);
        if form.scale != scale || form.translation != translation {
            (form.scale, form.translation) = (scale, translation);
        }
    }
}

/// Is not seen for so many seconds, until the brush has passed.
#[derive(Component)]
struct Late(f32);

fn reveal(
    time: Res<Time>,
    mut commands: Commands,
    mut pieces: Query<(Entity, &mut Late, &mut Visibility)>,
) {
    for (entity, mut late, mut visibility) in &mut pieces {
        late.0 -= time.delta_secs();
        if late.0 <= 0.0 {
            *visibility = Visibility::Inherited;
            commands.entity(entity).remove::<Late>();
        }
    }
}

pub(super) struct BattleUiPlugin;

impl Plugin for BattleUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Foresight>()
            .init_resource::<news::Herald>()
            .add_systems(
                OnEnter(AppState::Battle),
                (stock_up, news::hush, moments::wait_for_all),
            )
            .add_systems(
                Update,
                (
                    look_ahead,
                    (
                        sides::stand,
                        sides::update,
                        sides::cloud,
                        sides::update_foe,
                        sides::mark,
                        sides::afflict,
                        sides::befriend,
                        sides::leave,
                    )
                        .chain(),
                    (
                        commands::set_out,
                        commands::mark,
                        commands::foretell,
                        commands::refuse,
                        commands::teach,
                    )
                        .chain(),
                    (
                        moments::wash,
                        moments::enter,
                        moments::close,
                        moments::swoop,
                    )
                        .chain(),
                    intent::announce.run_if(moments::introduced),
                    (news::listen, news::tell.run_if(moments::introduced)).chain(),
                    (numbers::land, numbers::count).chain(),
                    (carry, reveal),
                )
                    .chain()
                    .after(WorldSet::Act)
                    .run_if(in_state(AppState::Battle)),
            )
            .add_systems(
                PostUpdate,
                (intent::follow, numbers::rise)
                    .before(UiSystems::Layout)
                    .run_if(in_state(AppState::Battle)),
            );
    }
}
