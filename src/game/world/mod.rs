//! Painted locations and the 3D people in them.
//!
//! - [`place`]: the location file (picture frame, ground, lamps, named spots)
//! - [`ground`]: movement and paths on the walkable ground
//! - [`painting`]: the picture, its water, wind, shadows and lamps
//! - [`rain`]: rain over the picture
//! - [`fire`]: tongues and sparks over the painted flames
//! - [`marks`]: what people leave on the ground
//! - [`people`]: models, ink outline, light from the painting, animation
//! - [`view`]: the camera

use bevy::prelude::*;

mod fire;
pub mod ground;
mod marks;
pub mod painting;
pub mod people;
pub mod place;
mod rain;
pub mod view;

pub use people::{Bones, Gaze, Held, Motion, Person, PersonLook};
pub use place::{Anchor, Place, Seat, map_of, world};
pub use view::PlaceCamera;

/// Runs while a location is on screen, in this order.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum WorldSet {
    /// Gameplay moves people.
    Act,
    /// Models follow, camera follows, light follows.
    Show,
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<Place>()
            .init_asset_loader::<place::PlaceLoader>()
            .configure_sets(Update, (WorldSet::Act, WorldSet::Show).chain())
            .add_plugins((
                painting::PaintingPlugin,
                fire::FirePlugin,
                marks::MarksPlugin,
                people::PeoplePlugin,
                rain::RainPlugin,
                view::ViewPlugin,
            ));
    }
}
