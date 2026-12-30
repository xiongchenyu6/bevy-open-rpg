//! The camera of a location: always at the painter's angle, gliding after its subject.

use bevy::{
    camera::ScalingMode, core_pipeline::tonemapping::Tonemapping, math::VectorSpace, prelude::*,
};

use super::{Place, WorldSet, painting::Scenery, place::Frame};

/// Metres visible from top to bottom at zoom 1.
pub const HEIGHT: f32 = 8.6;
/// Seconds the camera takes to come to a new target.
pub const GLIDE: f32 = 0.42;
const DISTANCE: f32 = 100.0;
/// Metres at the rim of a painting that are never shown.
const RIM: f32 = 0.4;

#[derive(Component, Debug, Clone)]
pub struct PlaceCamera {
    /// World point to keep in view.
    pub target: Vec3,
    /// Above 1 is closer.
    pub zoom: f32,
    /// Share of the screen, from below, that something covers. The painting may end behind it.
    pub covered: f32,
    /// Jump instead of gliding on the next frame.
    pub cut: bool,
    /// Seconds it takes to come to a new target.
    pub glide: f32,
    /// Offset in picture metres, for impacts.
    pub shake: Vec2,
    /// Below 1 is closer, at once: the punch of a blow.
    pub punch: f32,
    at: Vec2,
    speed: Vec2,
    /// Logarithm of the zoom right now, and how fast it changes.
    depth: f32,
    depth_speed: f32,
}

impl Default for PlaceCamera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            zoom: 1.0,
            covered: 0.0,
            cut: true,
            glide: GLIDE,
            shake: Vec2::ZERO,
            punch: 1.0,
            at: Vec2::ZERO,
            speed: Vec2::ZERO,
            depth: 0.0,
            depth_speed: 0.0,
        }
    }
}

/// Camera components for a location. The caller adds the render target where there is no window.
pub fn camera() -> impl Bundle {
    (
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: HEIGHT,
            },
            near: 0.1,
            far: 260.0,
            ..OrthographicProjection::default_3d()
        }),
        Tonemapping::None,
        Msaa::Sample4,
        PlaceCamera::default(),
    )
}

/// Metres visible from top to bottom at zoom 1. A tall window sees the same width as a wide one, not a
/// keyhole.
pub fn height_of(aspect: f32) -> f32 {
    HEIGHT * (1.25 / aspect).max(1.0)
}

/// How far from the middle of a painting of this size the camera may look, when it shows `half` of a picture
/// to each side.
pub fn room(painting: Vec2, half: Vec2) -> Vec2 {
    (painting / 2.0 - half - RIM).max(Vec2::ZERO)
}

/// Between which points of the picture the camera may look when it shows `half` to each side and this share of
/// the screen is covered from below, where the painting may end.
fn bounds(painting: Vec2, half: Vec2, covered: f32) -> (Vec2, Vec2) {
    let high = painting / 2.0 - half - RIM;
    let low = -high - Vec2::Y * covered * 2.0 * half.y;
    // a painting that does not fill the screen stays in its middle
    let middle = (low + high) / 2.0;
    (low.min(middle), high.max(middle))
}

/// The share of the screen that has to be covered from below when the camera looks at this height of the
/// picture and shows `half` to each side.
pub fn ends(painting: Vec2, half: Vec2, height: f32) -> f32 {
    ((RIM - painting.y / 2.0 - (height - half.y)) / (2.0 * half.y)).max(0.0)
}

/// The point nearest to `goal` that the camera may look at when it shows `half` to each side and this share of
/// the screen is covered from below.
pub fn within(painting: Vec2, half: Vec2, covered: f32, goal: Vec2) -> Vec2 {
    let (low, high) = bounds(painting, half, covered);
    goal.clamp(low, high)
}

/// The smallest zoom at which the painting still fills what is not covered of the screen.
pub fn farthest(painting: Vec2, aspect: f32, covered: f32) -> f32 {
    let shown = Vec2::new(aspect, 1.0 - covered) * height_of(aspect);
    (shown / (painting - 2.0 * RIM)).max_element()
}

/// Metres the camera shows from top to bottom right now.
pub fn visible_height(projection: &Projection) -> f32 {
    match projection {
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical { viewport_height },
            ..
        }) => *viewport_height,
        _ => HEIGHT,
    }
}

/// From the location to the interface that is drawn over it.
pub struct Lens {
    frame: Frame,
    eye: Vec2,
    middle: Vec2,
    /// Interface units to a metre of the picture.
    pub metre: f32,
}

impl Lens {
    pub fn new(
        frame: Frame,
        camera: &Camera,
        eye: &Transform,
        projection: &Projection,
        scale: &UiScale,
    ) -> Option<Self> {
        let size = camera.logical_viewport_size()? / scale.0;
        Some(Self {
            frame,
            eye: frame.plane(eye.translation),
            middle: size * 0.5,
            metre: size.y / visible_height(projection),
        })
    }

    /// Where a point of the location is on the screen, from the upper left corner.
    pub fn spot(&self, point: Vec3) -> Vec2 {
        let away = (self.frame.plane(point) - self.eye) * self.metre;
        self.middle + Vec2::new(away.x, -away.y)
    }
}

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            follow
                .in_set(WorldSet::Show)
                .run_if(resource_exists::<Scenery>),
        );
    }
}

/// Critically damped spring: reaches the goal in about `time` seconds without overshooting.
fn spring<V: VectorSpace<Scalar = f32>>(at: &mut V, speed: &mut V, goal: V, time: f32, dt: f32) {
    let omega = 2.0 / time;
    let x = omega * dt;
    let decay = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
    let change = *at - goal;
    let temp = (*speed + change * omega) * dt;
    *speed = (*speed - temp * omega) * decay;
    *at = goal + (change + temp) * decay;
}

fn follow(
    time: Res<Time>,
    scenery: Res<Scenery>,
    places: Res<Assets<Place>>,
    mut cameras: Query<(&mut PlaceCamera, &mut Transform, &mut Projection, &Camera)>,
) {
    let Some(place) = places.get(&scenery.place) else {
        return;
    };
    let frame = place.frame;
    for (mut c, mut transform, mut projection, camera) in &mut cameras {
        let aspect = camera
            .logical_viewport_size()
            .map_or(16.0 / 9.0, |s| s.x / s.y.max(1.0));
        let height = height_of(aspect);
        let dt = time.delta_secs().min(0.05);
        let (mut depth, mut depth_speed) = (c.zoom.ln(), 0.0);
        if !c.cut {
            (depth, depth_speed) = (c.depth, c.depth_speed);
            spring(&mut depth, &mut depth_speed, c.zoom.ln(), c.glide, dt);
        }
        (c.depth, c.depth_speed) = (depth, depth_speed);
        let zoom = depth.exp();
        let half = Vec2::new(height * aspect, height) / (2.0 * zoom);
        let (low, high) = bounds(frame.size, half, c.covered);
        let goal = frame.plane(c.target).clamp(low, high);
        if c.cut {
            (c.at, c.speed, c.cut) = (goal, Vec2::ZERO, false);
        } else {
            let (mut at, mut speed) = (c.at, c.speed);
            spring(&mut at, &mut speed, goal, c.glide, dt);
            // it glides back from behind what covered the screen
            let low = Vec2::new(low.x, low.y.min(c.at.y));
            (c.at, c.speed) = (at.clamp(low, high), speed);
        }
        let plane = c.at + c.shake;
        transform.translation =
            frame.centre + frame.right * plane.x + frame.up * plane.y - frame.view * DISTANCE;
        transform.rotation = frame.rotation();
        if let Projection::Orthographic(p) = &mut *projection {
            p.scaling_mode = ScalingMode::FixedVertical {
                viewport_height: height / zoom * c.punch,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somebody_at_the_lower_edge_is_seen_above_what_covers_the_screen() {
        let (painting, half) = (Vec2::new(30.0, 24.0), Vec2::new(6.0, 3.5));
        let room = room(painting, half);
        assert_eq!(bounds(painting, half, 0.0), (-room, room));
        // a third of the seven metres is covered
        let (low, _) = bounds(painting, half, 1.0 / 3.0);
        let edge_of_the_text = low.y - half.y + 7.0 / 3.0;
        assert!((edge_of_the_text - (RIM - 12.0)).abs() < 1e-4);
    }

    #[test]
    fn from_the_farthest_the_painting_still_fills_every_screen() {
        let painting = Vec2::new(48.0, 30.0);
        for (aspect, covered) in [(16.0 / 9.0, 0.29), (390.0 / 844.0, 0.3), (21.0 / 9.0, 0.2)] {
            let half = Vec2::new(aspect, 1.0) * height_of(aspect)
                / (2.0 * farthest(painting, aspect, covered));
            let (low, high) = bounds(painting, half, covered);
            assert!(high.y + half.y <= painting.y / 2.0, "above, {aspect}");
            assert!(high.x + half.x <= painting.x / 2.0, "beside, {aspect}");
            let edge_of_the_text = low.y - half.y + covered * 2.0 * half.y;
            assert!(edge_of_the_text >= -painting.y / 2.0, "below, {aspect}");
        }
    }

    #[test]
    fn the_camera_settles_without_overshoot_at_any_frame_rate() {
        for fps in [15.0, 60.0, 240.0] {
            let (mut at, mut speed) = (Vec2::ZERO, Vec2::ZERO);
            for _ in 0..(fps * 2.0) as usize {
                spring(&mut at, &mut speed, Vec2::X, GLIDE, 1.0 / fps);
                assert!(at.x < 1.02, "{fps} fps overshoots to {}", at.x);
            }
            assert!((at.x - 1.0).abs() < 0.01, "{fps} fps ends at {}", at.x);
        }
    }
}
