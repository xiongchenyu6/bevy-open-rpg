use bevy::prelude::*;

pub mod battle;
pub mod core;
pub mod input;
pub mod journey;
pub mod roguelike;
pub mod sound;
pub mod state;
pub mod ui;
pub mod ui_scroll;
pub mod vfx;
pub mod web_runtime;
pub mod world;

pub use core::{Intent, PlayerStats, Rng};
pub use input::{DesktopInputPlugin, InteractiveInputState};
pub use state::AppState;

use core::GameFont;

/// Core game: state, shared resources, scene plugins. Deliberately does NOT
/// spawn a camera or read input — those differ between the desktop build and
/// the offscreen capture build, which both reuse this plugin.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(world::WorldPlugin)
            .add_plugins(ui_scroll::UiScrollPlugin)
            .add_plugins((
                ui::ink::InkPlugin,
                UiMaterialPlugin::<ui::vista::Vista>::default(),
            ))
            .init_resource::<ui::Canvas>()
            .insert_resource(ClearColor(ui::INK))
            .add_systems(Update, (ui::scale_to_viewport, ui::show_tooltips));

        // Load the font here (AssetServer already exists, since DefaultPlugins
        // is added first) so `GameFont` is present before the initial
        // OnEnter(Title) runs — a Startup system would apply too late.
        let assets = app.world().resource::<AssetServer>().clone();
        app.insert_resource(GameFont::load(&assets))
            .init_state::<AppState>()
            .init_resource::<PlayerStats>()
            .init_resource::<Rng>()
            .init_resource::<Intent>()
            .add_plugins(vfx::VfxPlugin)
            .add_plugins(battle::BattlePlugin)
            .add_plugins(roguelike::RoguelikePlugin)
            .add_plugins(sound::SoundPlugin);
    }
}
