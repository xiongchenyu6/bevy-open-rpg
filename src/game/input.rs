//! Keys, mouse and fingers of whoever plays.

use bevy::{
    input::{InputSystems, keyboard::Key},
    prelude::*,
    ui::UiSystems,
};

use super::{core::Intent, roguelike::event::RunDialogue, state::AppState};

/// Marker resource present only in interactive desktop/web sessions (absent in headless tests/audits).
#[derive(Resource, Default)]
pub struct InteractiveInputState {
    pub pointer_warm_secs: f32,
    /// A finger touched the screen last, not a key or the mouse.
    pub finger: bool,
    /// Seconds for which a finger, the mouse button or a key that reads on has been held down.
    held: f32,
    hush: Hush,
}

impl InteractiveInputState {
    /// A finger that rests for longer asks what something is.
    const HOLD: f32 = 0.35;
    /// Whoever holds on for longer while somebody speaks wants to get on.
    const RUSH: f32 = 0.5;

    #[cfg(test)]
    pub fn of_a_finger() -> Self {
        Self {
            finger: true,
            ..default()
        }
    }

    #[cfg(test)]
    pub fn held_for(secs: f32) -> Self {
        Self {
            held: secs,
            ..default()
        }
    }

    pub fn pointer_active(&self) -> bool {
        self.pointer_warm_secs > 0.0
    }

    /// Whether what lies under the pointer should explain itself.
    pub fn asks(&self) -> bool {
        !self.finger || self.held >= Self::HOLD
    }

    /// Whether the words are to run past until there is something to decide.
    pub fn rushes(&self) -> bool {
        self.held >= Self::RUSH
    }
}

/// A press that was meant for what was on the screen before does not count for what is there now. Whoever goes
/// on hammering is given time to see that something has changed.
#[derive(Default)]
struct Hush {
    left: f32,
    /// Seconds since the change.
    since: f32,
}

impl Hush {
    const FIRST: f32 = 0.45;
    const AGAIN: f32 = 0.30;
    const MOST: f32 = 1.5;

    fn begin(&mut self) {
        *self = Self {
            left: Self::FIRST,
            since: 0.0,
        };
    }

    fn pass(&mut self, dt: f32) {
        self.left = (self.left - dt).max(0.0);
        self.since += dt;
    }

    fn swallows(&mut self) -> bool {
        let quiet = self.left > 0.0;
        if quiet && self.since < Self::MOST {
            self.left = self.left.max(Self::AGAIN);
        }
        quiet
    }
}

/// Desktop wiring: a windowed camera plus keyboard → [`Intent`] each frame.
pub struct DesktopInputPlugin;

impl Plugin for DesktopInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InteractiveInputState>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                PreUpdate,
                (
                    (
                        track_pointer_motion,
                        hush_after_a_change,
                        gather_keyboard_intent,
                    )
                        .chain()
                        .after(InputSystems),
                    weigh_presses
                        .after(UiSystems::Focus)
                        .after(gather_keyboard_intent),
                ),
            );
    }
}

fn hush_after_a_change(
    time: Res<Time>,
    state: Res<State<AppState>>,
    dialogue: Res<RunDialogue>,
    mut hand: ResMut<InteractiveInputState>,
    mut was: Local<Option<(AppState, bool)>>,
) {
    hand.hush.pass(time.delta_secs());
    let now = (*state.get(), dialogue.active);
    if was.replace(now).is_some_and(|was| was != now) {
        hand.hush.begin();
        hand.held = 0.0;
    }
}

fn track_pointer_motion(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    mut moved: MessageReader<bevy::window::CursorMoved>,
    mut state: ResMut<InteractiveInputState>,
) {
    let moved = moved.read().count() > 0;
    if touches.any_just_pressed() {
        state.finger = true;
    } else if moved || keys.get_just_pressed().len() > 0 {
        state.finger = false;
    }
    if moved {
        state.pointer_warm_secs = 0.22;
    } else {
        state.pointer_warm_secs = (state.pointer_warm_secs - time.delta_secs()).max(0.0);
    }
}

fn spawn_camera(mut commands: Commands) {
    // Fixed 1280x720 world view scaled to the window, so the game fills any
    // window size instead of floating in a black frame.
    commands.spawn((
        Camera2d,
        Projection::from(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::Fixed {
                width: 1280.0,
                height: 720.0,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

pub(super) fn gather_keyboard_intent(
    keys: Res<ButtonInput<KeyCode>>,
    logical: Res<ButtonInput<Key>>,
    mut hand: ResMut<InteractiveInputState>,
    mut intent: ResMut<Intent>,
) {
    intent.clear();
    // Virtual keyboards upload their own keymap: their physical code can be
    // Escape while their logical symbol is Space. Prefer recognized logical
    // controls so such a press does not also open the inventory.
    let recognized = |key: &Key| match key {
        Key::Space
        | Key::Enter
        | Key::Escape
        | Key::ArrowUp
        | Key::ArrowDown
        | Key::ArrowLeft
        | Key::ArrowRight => true,
        Key::Character(s) => matches!(s.to_ascii_lowercase().as_str(), "w" | "a" | "s" | "d" | " "),
        _ => false,
    };
    let physical = !logical
        .get_pressed()
        .chain(logical.get_just_pressed())
        .any(recognized);
    let held = |code: KeyCode, arrow: Key, letter: &str| {
        (physical && keys.pressed(code))
            || logical.pressed(arrow)
            || logical.pressed(Key::Character(letter.into()))
            || logical.pressed(Key::Character(letter.to_ascii_uppercase().into()))
    };
    let up = held(KeyCode::KeyW, Key::ArrowUp, "w") || (physical && keys.pressed(KeyCode::ArrowUp));
    let down =
        held(KeyCode::KeyS, Key::ArrowDown, "s") || (physical && keys.pressed(KeyCode::ArrowDown));
    let left =
        held(KeyCode::KeyA, Key::ArrowLeft, "a") || (physical && keys.pressed(KeyCode::ArrowLeft));
    let right = held(KeyCode::KeyD, Key::ArrowRight, "d")
        || (physical && keys.pressed(KeyCode::ArrowRight));
    let dir = IVec2::new(right as i32 - left as i32, down as i32 - up as i32);
    intent.move_dir = (dir != IVec2::ZERO).then_some(dir);
    intent.confirm = logical.just_pressed(Key::Space)
        || logical.just_pressed(Key::Enter)
        || logical.just_pressed(Key::Character(" ".into()))
        || (physical && (keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter)));
    if intent.confirm && hand.hush.swallows() {
        intent.confirm = false;
    }
    intent.cancel =
        logical.just_pressed(Key::Escape) || (physical && keys.just_pressed(KeyCode::Escape));
    let edge = |code: KeyCode, arrow: Key, letter: &str| {
        (physical && keys.just_pressed(code))
            || logical.just_pressed(arrow)
            || logical.just_pressed(Key::Character(letter.into()))
            || logical.just_pressed(Key::Character(letter.to_ascii_uppercase().into()))
    };
    intent.up =
        edge(KeyCode::KeyW, Key::ArrowUp, "w") || (physical && keys.just_pressed(KeyCode::ArrowUp));
    intent.down = edge(KeyCode::KeyS, Key::ArrowDown, "s")
        || (physical && keys.just_pressed(KeyCode::ArrowDown));
    intent.left = edge(KeyCode::KeyA, Key::ArrowLeft, "a")
        || (physical && keys.just_pressed(KeyCode::ArrowLeft));
    intent.right = edge(KeyCode::KeyD, Key::ArrowRight, "d")
        || (physical && keys.just_pressed(KeyCode::ArrowRight));
}

/// With a finger a press counts when it lets go: held, it only asks what something is, and drawn away it wants
/// nothing.
fn weigh_presses(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    logical: Res<ButtonInput<Key>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut hand: ResMut<InteractiveInputState>,
    mut nodes: Query<(Entity, &mut Interaction)>,
    mut under: Local<Vec<Entity>>,
    mut done: Local<Vec<Entity>>,
) {
    /// Further than a finger trembles.
    const DRAG: f32 = 16.0;
    for entity in done.drain(..) {
        if let Ok((_, mut node)) = nodes.get_mut(entity) {
            node.set_if_neq(Interaction::None);
        }
    }
    let (down, up) = (touches.any_just_pressed(), touches.any_just_released());
    if down || mouse.just_pressed(MouseButton::Left) {
        under.clear();
        hand.held = 0.0;
        // a touch shorter than a frame is over already
        let waits = down && !up;
        for (entity, mut node) in &mut nodes {
            if *node == Interaction::Pressed && (waits || hand.hush.swallows()) {
                *node = Interaction::Hovered;
                if waits {
                    under.push(entity);
                }
            }
        }
        return;
    }
    if touches.iter().any(|touch| touch.distance().length() > DRAG) || touches.any_just_canceled() {
        under.clear();
    }
    if !up {
        let holds = touches.iter().next().is_some()
            || mouse.pressed(MouseButton::Left)
            || keys.any_pressed([KeyCode::Space, KeyCode::Enter, KeyCode::ControlLeft])
            || logical.any_pressed([Key::Space, Key::Enter, Key::Control]);
        // a long frame says little about the finger
        let more = time.delta_secs().min(0.1);
        hand.held = if holds { hand.held + more } else { 0.0 };
        return;
    }
    if hand.held < InteractiveInputState::HOLD && !under.is_empty() && !hand.hush.swallows() {
        for entity in under.drain(..) {
            if let Ok((_, mut node)) = nodes.get_mut(entity) {
                *node = Interaction::Pressed;
                done.push(entity);
            }
        }
    }
    under.clear();
    hand.held = 0.0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::ui::trial::{self, SHAPES, wait};
    use bevy::input::{
        ButtonState, InputPlugin,
        keyboard::KeyboardInput,
        touch::{TouchInput, TouchPhase},
    };

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(InputPlugin)
            .init_resource::<Intent>()
            .init_resource::<InteractiveInputState>()
            .add_systems(PreUpdate, gather_keyboard_intent.after(InputSystems));
        app
    }
    fn message(app: &mut App, code: KeyCode, logical: Key, state: ButtonState) {
        let window = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: logical,
            state,
            text: None,
            repeat: false,
            window,
        });
    }
    #[test]
    fn virtual_space_on_unrelated_physical_escape_confirms_without_cancelling_same_frame() {
        let mut app = app();
        message(&mut app, KeyCode::Escape, Key::Space, ButtonState::Pressed);
        app.update();
        let intent = app.world().resource::<Intent>();
        assert!(intent.confirm);
        assert!(!intent.cancel);
        app.update();
        assert!(!app.world().resource::<Intent>().confirm);
        message(&mut app, KeyCode::Escape, Key::Space, ButtonState::Released);
        app.update();
        assert!(!app.world().resource::<Intent>().confirm);
    }
    #[test]
    fn logical_enter_escape_and_arrows_work_with_arbitrary_virtual_keycodes() {
        for (logical, expected) in [
            (Key::Enter, "confirm"),
            (Key::Escape, "cancel"),
            (Key::ArrowDown, "down"),
        ] {
            let mut app = app();
            message(&mut app, KeyCode::Digit1, logical, ButtonState::Pressed);
            app.update();
            let intent = app.world().resource::<Intent>();
            assert!(match expected {
                "confirm" => intent.confirm,
                "cancel" => intent.cancel,
                _ => intent.down,
            });
            if expected == "down" {
                assert_eq!(intent.move_dir, Some(IVec2::new(0, 1)));
            }
        }
    }
    #[test]
    fn uppercase_logical_wasd_moves_and_physical_layout_fallback_still_works() {
        for (code, logical) in [
            (KeyCode::Digit1, Key::Character("W".into())),
            (KeyCode::KeyW, Key::Character("z".into())),
        ] {
            let mut app = app();
            message(&mut app, code, logical.clone(), ButtonState::Pressed);
            app.update();
            assert_eq!(
                app.world().resource::<Intent>().move_dir,
                Some(IVec2::new(0, -1))
            );
            assert!(app.world().resource::<Intent>().up);
            app.update();
            assert!(!app.world().resource::<Intent>().up);
            message(&mut app, code, logical, ButtonState::Released);
            app.update();
            assert_eq!(app.world().resource::<Intent>().move_dir, None);
        }
    }
    #[test]
    fn press_and_release_in_one_frame_retains_confirm_edge() {
        let mut app = app();
        message(&mut app, KeyCode::Digit1, Key::Enter, ButtonState::Pressed);
        message(&mut app, KeyCode::Digit1, Key::Enter, ButtonState::Released);
        app.update();
        assert!(app.world().resource::<Intent>().confirm);
        app.update();
        assert!(!app.world().resource::<Intent>().confirm);
    }

    /// A button in the middle of the screen.
    fn touched() -> (App, Entity) {
        let mut app = trial::app(SHAPES[2]);
        app.add_message::<bevy::window::CursorMoved>()
            .init_resource::<RunDialogue>()
            .init_resource::<InteractiveInputState>()
            .add_systems(
                PreUpdate,
                (
                    (
                        track_pointer_motion,
                        hush_after_a_change,
                        gather_keyboard_intent,
                    )
                        .chain()
                        .after(InputSystems),
                    weigh_presses.after(UiSystems::Focus),
                ),
            );
        let all = Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        };
        let button = app.world_mut().spawn((Button, all)).id();
        wait(&mut app, 0.2);
        (app, button)
    }

    fn touch(app: &mut App, phase: TouchPhase, at: Vec2) {
        let mut windows = app.world_mut().query_filtered::<Entity, With<Window>>();
        let window = windows.single(app.world()).unwrap();
        app.world_mut().write_message(TouchInput {
            phase,
            position: at,
            window,
            force: None,
            id: 1,
        });
        app.update();
    }

    fn state(app: &App, button: Entity) -> Interaction {
        *app.world().get::<Interaction>(button).unwrap()
    }

    const MIDDLE: Vec2 = Vec2::new(240.0, 520.0);

    #[test]
    fn a_finger_presses_when_it_lets_go_and_once() {
        let (mut app, button) = touched();
        touch(&mut app, TouchPhase::Started, MIDDLE);
        assert_eq!(state(&app, button), Interaction::Hovered);
        assert!(!app.world().resource::<InteractiveInputState>().asks());
        touch(&mut app, TouchPhase::Ended, MIDDLE);
        assert_eq!(state(&app, button), Interaction::Pressed);
        app.update();
        assert_eq!(state(&app, button), Interaction::None);
    }

    #[test]
    fn a_finger_that_rests_asks_and_does_nothing() {
        let (mut app, button) = touched();
        touch(&mut app, TouchPhase::Started, MIDDLE);
        wait(&mut app, 0.5);
        assert!(app.world().resource::<InteractiveInputState>().asks());
        assert_eq!(state(&app, button), Interaction::Hovered);
        touch(&mut app, TouchPhase::Ended, MIDDLE);
        assert_eq!(state(&app, button), Interaction::None);
    }

    #[test]
    fn whoever_holds_on_wants_to_get_on_until_the_screen_changes() {
        let rushes = |app: &App| app.world().resource::<InteractiveInputState>().rushes();
        let (mut app, _) = touched();
        wait(&mut app, 1.0);
        assert!(!rushes(&app));
        let finger = |app: &mut App, down: bool| {
            let phase = if down {
                TouchPhase::Started
            } else {
                TouchPhase::Ended
            };
            touch(app, phase, MIDDLE);
        };
        let key = |app: &mut App, down: bool| {
            let state = if down {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            };
            message(app, KeyCode::Space, Key::Space, state);
        };
        let mouse = |app: &mut App, down: bool| {
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            if down {
                mouse.press(MouseButton::Left);
            } else {
                mouse.release(MouseButton::Left);
            }
        };
        for hold in [finger, key, mouse as fn(&mut App, bool)] {
            hold(&mut app, true);
            wait(&mut app, 0.4);
            assert!(!rushes(&app));
            wait(&mut app, 0.3);
            assert!(rushes(&app));
            // what comes then is looked at first
            let mut dialogue = app.world_mut().resource_mut::<RunDialogue>();
            dialogue.active = !dialogue.active;
            wait(&mut app, 0.2);
            assert!(!rushes(&app));
            hold(&mut app, false);
            wait(&mut app, 1.0);
            assert!(!rushes(&app));
        }
    }

    #[test]
    fn a_finger_that_is_drawn_away_presses_nothing() {
        let (mut app, button) = touched();
        touch(&mut app, TouchPhase::Started, MIDDLE);
        touch(&mut app, TouchPhase::Moved, MIDDLE + Vec2::Y * 40.0);
        touch(&mut app, TouchPhase::Ended, MIDDLE + Vec2::Y * 40.0);
        assert_eq!(state(&app, button), Interaction::None);
    }

    #[test]
    fn what_was_meant_for_the_last_screen_does_nothing_on_the_next() {
        let (mut app, button) = touched();
        let space = |app: &mut App| {
            for state in [ButtonState::Pressed, ButtonState::Released] {
                message(app, KeyCode::Space, Key::Space, state);
            }
            // before anybody hears it
            app.update();
            app.world().resource::<Intent>().confirm
        };
        assert!(space(&mut app));
        app.world_mut().resource_mut::<RunDialogue>().active = true;
        app.update();
        assert!(!space(&mut app));
        touch(&mut app, TouchPhase::Started, MIDDLE);
        touch(&mut app, TouchPhase::Ended, MIDDLE);
        assert_eq!(state(&app, button), Interaction::None);
        wait(&mut app, 0.5);
        assert!(space(&mut app));
    }

    #[test]
    fn whoever_hammers_is_heard_again_at_last() {
        let mut hush = Hush::default();
        hush.begin();
        let mut heard = 0.0;
        while hush.swallows() {
            hush.pass(0.1);
            heard += 0.1;
        }
        assert!((Hush::MOST..Hush::MOST + 0.5).contains(&heard), "{heard}");
    }
}
