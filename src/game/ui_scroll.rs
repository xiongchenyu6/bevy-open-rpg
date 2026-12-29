//! Texts longer than their window: wheel, finger, mouse and keys move them.
use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
    window::PrimaryWindow,
};

/// A node that clips its content and lets it be moved up and down.
#[derive(Component)]
#[require(ScrollPosition, Glide)]
pub struct ScrollPanel;

/// Where a panel is on its way to.
#[derive(Component, Default)]
pub struct Glide {
    goal: f32,
    /// Speed of the finger that holds it, in units per second.
    speed: f32,
    held: bool,
    /// It runs on after a finger, slower than after a key.
    thrown: bool,
}

/// How quickly the way that is left gets shorter.
const FOLLOW: f32 = 16.0;
const RUN_ON: f32 = 4.5;

pub struct UiScrollPlugin;

impl Plugin for UiScrollPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, scroll_panels);
    }
}

/// How far a finger or the held mouse has moved since the last frame, if one is down.
fn drag(
    touches: &Touches,
    mouse: &ButtonInput<MouseButton>,
    window: Option<&Window>,
    last: &mut Option<Vec2>,
) -> Option<f32> {
    if let Some(touch) = touches.iter().next() {
        return Some(touch.delta().y);
    }
    let cursor = window
        .and_then(Window::cursor_position)
        .filter(|_| mouse.pressed(MouseButton::Left));
    let before = std::mem::replace(last, cursor);
    cursor.map(|now| now.y - before.unwrap_or(now).y)
}

#[allow(clippy::too_many_arguments)]
fn scroll_panels(
    time: Res<Time>,
    mut wheel: MessageReader<MouseWheel>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mut cursor: Local<Option<Vec2>>,
    mut panels: Query<(&mut ScrollPosition, &mut Glide, &ComputedNode), With<ScrollPanel>>,
) {
    let unit = scale.0.max(0.1);
    let dragged = drag(&touches, &mouse, windows.single().ok(), &mut cursor).map(|y| y / unit);
    let turned: f32 = wheel
        .read()
        .map(|event| match event.unit {
            MouseScrollUnit::Line => event.y * 64.0,
            MouseScrollUnit::Pixel => event.y / unit,
        })
        .sum();
    let dt = time.delta_secs();
    for (mut position, mut glide, node) in &mut panels {
        let window = node.size().y * node.inverse_scale_factor();
        let range = (node.content_size().y * node.inverse_scale_factor() - window).max(0.0);
        if let Some(y) = dragged {
            let speed = -y / dt.max(0.001);
            glide.speed = if glide.held {
                glide.speed.lerp(speed, 0.35)
            } else {
                0.0
            };
            glide.held = true;
            glide.goal = (position.y - y).clamp(0.0, range);
            position.y = glide.goal;
            continue;
        }
        if std::mem::take(&mut glide.held) {
            glide.thrown = true;
            glide.goal = position.y + glide.speed / RUN_ON;
        }
        let steps = [
            (KeyCode::PageDown, window * 0.8),
            (KeyCode::PageUp, -window * 0.8),
            (KeyCode::ArrowDown, 96.0),
            (KeyCode::KeyS, 96.0),
            (KeyCode::ArrowUp, -96.0),
            (KeyCode::KeyW, -96.0),
            (KeyCode::Home, -f32::MAX),
            (KeyCode::End, f32::MAX),
        ];
        let asked = steps
            .iter()
            .filter(|(key, _)| keys.just_pressed(*key))
            .map(|(_, way)| *way)
            .sum::<f32>()
            - turned;
        if asked != 0.0 {
            glide.thrown = false;
            glide.goal += asked;
        }
        glide.goal = glide.goal.clamp(0.0, range);
        let pace = if glide.thrown { RUN_ON } else { FOLLOW };
        let left = glide.goal - position.y;
        if left.abs() > 0.3 {
            position.y += left * (1.0 - (-pace * dt).exp());
        } else if left != 0.0 {
            position.y = glide.goal;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput, NativeKey},
        touch::{TouchInput, TouchPhase},
    };

    use super::*;

    /// A window of 100 on a text of 500.
    fn panel() -> App {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(16));
        app.add_plugins(InputPlugin)
            .init_resource::<UiScale>()
            .insert_resource(time)
            .add_systems(Update, scroll_panels);
        app.world_mut().spawn((
            ScrollPanel,
            ComputedNode {
                size: Vec2::splat(100.0),
                content_size: Vec2::new(100.0, 500.0),
                ..default()
            },
        ));
        app
    }

    fn at(app: &mut App) -> f32 {
        let mut panels = app.world_mut().query::<&ScrollPosition>();
        panels.single(app.world()).unwrap().y
    }

    fn settle(app: &mut App) -> f32 {
        for _ in 0..200 {
            app.update();
        }
        at(app)
    }

    fn turn_wheel(app: &mut App, lines: f32) {
        app.world_mut().write_message(MouseWheel {
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y: lines,
            window: Entity::PLACEHOLDER,
            phase: TouchPhase::Moved,
        });
    }

    fn touch(app: &mut App, phase: TouchPhase, y: f32) {
        app.world_mut().write_message(TouchInput {
            phase,
            position: Vec2::new(50.0, y),
            window: Entity::PLACEHOLDER,
            force: None,
            id: 0,
        });
        app.update();
    }

    #[test]
    fn the_wheel_moves_a_text_as_far_as_it_goes() {
        let mut app = panel();
        turn_wheel(&mut app, -1.0);
        app.update();
        let first = at(&mut app);
        assert!(first > 0.0 && first < 64.0, "it glides, {first}");
        assert_eq!(settle(&mut app), 64.0);
        turn_wheel(&mut app, -100.0);
        assert_eq!(settle(&mut app), 400.0);
        turn_wheel(&mut app, 100.0);
        assert_eq!(settle(&mut app), 0.0);
    }

    #[test]
    fn a_finger_takes_the_text_along_and_lets_it_run_on() {
        let mut app = panel();
        touch(&mut app, TouchPhase::Started, 90.0);
        for y in [80.0, 70.0, 60.0, 50.0] {
            touch(&mut app, TouchPhase::Moved, y);
        }
        assert_eq!(at(&mut app), 40.0);
        touch(&mut app, TouchPhase::Ended, 50.0);
        assert!(settle(&mut app) > 60.0);
    }

    #[test]
    fn keys_reach_both_ends() {
        let mut app = panel();
        for (key, there) in [
            (KeyCode::ArrowDown, 96.0),
            (KeyCode::End, 400.0),
            (KeyCode::PageUp, 320.0),
            (KeyCode::Home, 0.0),
        ] {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                app.world_mut().write_message(KeyboardInput {
                    key_code: key,
                    logical_key: Key::Unidentified(NativeKey::Unidentified),
                    state,
                    text: None,
                    repeat: false,
                    window: Entity::PLACEHOLDER,
                });
                app.update();
            }
            assert_eq!(settle(&mut app), there, "{key:?}");
        }
    }
}
