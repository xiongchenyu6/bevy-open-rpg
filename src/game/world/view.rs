//! The camera of a location: always at the painter's angle, gliding after its subject.

use bevy::{camera::ScalingMode, core_pipeline::tonemapping::Tonemapping, prelude::*};

use super::{Place, WorldSet, painting::Scenery, place::Frame};

/// Metres visible from top to bottom at zoom 1.
pub const HEIGHT: f32 = 8.6;
const DISTANCE: f32 = 100.0;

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
    /// Offset in picture metres, for impacts.
    pub shake: Vec2,
    /// Below 1 is closer, at once: the punch of a blow.
    pub punch: f32,
    at: Vec2,
    speed: Vec2,
    zoom_now: f32,
}

impl Default for PlaceCamera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            zoom: 1.0,
            covered: 0.0,
            cut: true,
            shake: Vec2::ZERO,
            punch: 1.0,
            at: Vec2::ZERO,
            speed: Vec2::ZERO,
            zoom_now: 1.0,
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
    (painting / 2.0 - half - 0.4).max(Vec2::ZERO)
}

/// The lowest the camera may look when it shows `half` and this share of that is covered from below.
fn lowest(painting: Vec2, half: Vec2, covered: f32) -> f32 {
    -room(painting + Vec2::Y * covered * 4.0 * half.y, half).y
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
fn spring(at: &mut Vec2, speed: &mut Vec2, goal: Vec2, time: f32, dt: f32) {
    let omega = 2.0 / time;
    let x = omega * dt;
    let decay = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
    let change = *at - goal;
    let temp = (*speed + omega * change) * dt;
    *speed = (*speed - omega * temp) * decay;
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
        c.zoom_now = if c.cut {
            c.zoom
        } else {
            c.zoom_now + (c.zoom - c.zoom_now) * (1.0 - (-3.2 * dt).exp())
        };
        let half = Vec2::new(height * aspect, height) / (2.0 * c.zoom_now);
        let room = room(frame.size, half);
        let low = Vec2::new(-room.x, lowest(frame.size, half, c.covered));
        let goal = frame.plane(c.target).clamp(low, room);
        if c.cut {
            (c.at, c.speed, c.cut) = (goal, Vec2::ZERO, false);
        } else {
            let (mut at, mut speed) = (c.at, c.speed);
            spring(&mut at, &mut speed, goal, 0.42, dt);
            // it glides back from behind what covered the screen
            let low = Vec2::new(low.x, low.y.min(c.at.y));
            (c.at, c.speed) = (at.clamp(low, room), speed);
        }
        let plane = c.at + c.shake;
        transform.translation =
            frame.centre + frame.right * plane.x + frame.up * plane.y - frame.view * DISTANCE;
        transform.rotation = frame.rotation();
        if let Projection::Orthographic(p) = &mut *projection {
            p.scaling_mode = ScalingMode::FixedVertical {
                viewport_height: height / c.zoom_now * c.punch,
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
        assert_eq!(lowest(painting, half, 0.0), -room(painting, half).y);
        // a third of the seven metres is covered
        let middle = lowest(painting, half, 1.0 / 3.0);
        let edge_of_the_text = middle - half.y + 7.0 / 3.0;
        assert!((edge_of_the_text - (0.4 - 12.0)).abs() < 1e-4);
    }

    #[test]
    fn the_camera_settles_without_overshoot_at_any_frame_rate() {
        for fps in [15.0, 60.0, 240.0] {
            let (mut at, mut speed) = (Vec2::ZERO, Vec2::ZERO);
            for _ in 0..(fps * 2.0) as usize {
                spring(&mut at, &mut speed, Vec2::X, 0.42, 1.0 / fps);
                assert!(at.x < 1.02, "{fps} fps overshoots to {}", at.x);
            }
            assert!((at.x - 1.0).abs() < 0.01, "{fps} fps ends at {}", at.x);
        }
    }
}
