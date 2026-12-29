//! Ink and paper: the colours, the canvas and the pieces every screen is made of.
pub mod ink;
pub mod pieces;
#[cfg(test)]
pub mod trial;
pub mod unroll;
pub mod vista;

use std::borrow::Cow;

use bevy::prelude::*;

pub const INK: Color = Color::srgb(0.071, 0.094, 0.102);
pub const PAPER: Color = Color::srgb(0.918, 0.875, 0.776);
/// The paper of the painted scrolls.
pub const SCROLL_PAPER: Color = Color::srgb(0.905, 0.846, 0.712);
pub const PAPER_DIM: Color = Color::srgb(0.804, 0.745, 0.624);
pub const VERMILION: Color = Color::srgb(0.710, 0.196, 0.165);
/// Text on paper, and its quiet version.
pub const ON_PAPER: Color = Color::srgb(0.165, 0.141, 0.125);
pub const ON_PAPER_DIM: Color = Color::srgb(0.478, 0.416, 0.333);
pub const GOLD: Color = Color::srgb(0.851, 0.718, 0.416);
pub const GOLD_BRIGHT: Color = Color::srgb(0.98, 0.90, 0.66);
pub const EDGE: Color = Color::srgba(0.72, 0.60, 0.38, 0.52);
pub const TEXT: Color = Color::srgb(0.945, 0.910, 0.839);
pub const MUTED: Color = Color::srgb(0.663, 0.655, 0.584);
pub const HEALTH: Color = Color::srgb(0.82, 0.29, 0.28);
pub const SPIRIT: Color = Color::srgb(0.24, 0.68, 0.78);
pub const JADE: Color = Color::srgb(0.498, 0.722, 0.643);
pub const CORAL: Color = Color::srgb(0.94, 0.52, 0.44);
pub const VIOLET: Color = Color::srgb(0.82, 0.62, 0.98);

/// A screen that follows a fight or another screen takes no presses for this many seconds: they were
/// meant for what was there before.
pub const NOT_YET: f32 = 0.25;

/// The screen in the units the interface is laid out in: at least 480 on its short side, and
/// 1280 by 720 or more on a desktop.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Canvas(pub Vec2);

impl Default for Canvas {
    fn default() -> Self {
        Self(Vec2::new(1280.0, 720.0))
    }
}

impl Canvas {
    /// Units and scale for a screen of this many pixels. Text never gets smaller than on a phone
    /// held in the hand.
    pub(crate) fn fit(screen: Vec2) -> (Self, f32) {
        let desktop = (screen.x / 1280.0).min(screen.y / 720.0);
        let handheld = (screen.min_element() / 480.0).min(1.0);
        let scale = desktop.max(handheld).max(0.1);
        (Self(screen / scale), scale)
    }

    /// Things that stand side by side on a desktop go below each other.
    pub fn narrow(&self) -> bool {
        self.0.x < 800.0
    }

    /// Hardly room above a dialogue.
    pub fn short(&self) -> bool {
        self.0.y < 600.0
    }
}

pub fn scale_to_viewport(
    cameras: Query<&Camera, With<Camera2d>>,
    mut scale: ResMut<UiScale>,
    mut canvas: ResMut<Canvas>,
) {
    if let Some(size) = cameras.iter().find_map(Camera::logical_viewport_size) {
        let (fit, by) = Canvas::fit(size);
        if scale.0 != by {
            scale.0 = by;
        }
        canvas.set_if_neq(fit);
    }
}

/// Explains an icon-only element while the pointer rests on it or it is held
/// down (a press is how touch screens ask). Needs an `Interaction` on the node.
#[derive(Component)]
pub struct Tooltip(pub Cow<'static, str>);

#[derive(Component)]
pub struct TooltipPanel;

#[derive(Component)]
pub struct TooltipText;

/// Shows the one shared slip of paper next to whichever element asks for it.
pub fn show_tooltips(
    mut commands: Commands,
    font: Option<Res<super::core::GameFont>>,
    canvas: Res<Canvas>,
    targets: Query<(
        &Interaction,
        &Tooltip,
        &ComputedNode,
        &UiGlobalTransform,
        &InheritedVisibility,
    )>,
    mut panels: Query<(&mut Node, &mut Visibility, &ComputedNode), With<TooltipPanel>>,
    mut texts: Query<&mut Text, With<TooltipText>>,
) {
    let Some(font) = font else { return };
    let Ok((mut node, mut visibility, slip)) = panels.single_mut() else {
        commands
            .spawn((
                TooltipPanel,
                Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    max_width: Val::Px(340.0),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(PAPER),
                BoxShadow::new(
                    INK.with_alpha(0.6),
                    Val::ZERO,
                    Val::Px(3.0),
                    Val::ZERO,
                    Val::Px(12.0),
                ),
                GlobalZIndex(200),
                Visibility::Hidden,
            ))
            .with_child((
                TooltipText,
                Text::new(""),
                font.text_font(18.0),
                TextColor(ON_PAPER),
            ));
        return;
    };
    let asking = targets.iter().find(|(interaction, tooltip, _, _, seen)| {
        **interaction != Interaction::None && !tooltip.0.is_empty() && seen.get()
    });
    let Some((_, tooltip, computed, transform, _)) = asking else {
        *visibility = Visibility::Hidden;
        return;
    };
    // measured in the last frame, so a new text settles within one
    let size = slip.size() * slip.inverse_scale_factor();
    let half = computed.size() * 0.5;
    let low = (transform.translation - half) * computed.inverse_scale_factor();
    let high = (transform.translation + half) * computed.inverse_scale_factor();
    let edge = canvas.0 - size - 8.0;
    node.left = Val::Px(((low.x + high.x - size.x) * 0.5).clamp(8.0, edge.x.max(8.0)));
    node.top = Val::Px(if high.y + 8.0 > edge.y {
        (low.y - size.y - 8.0).max(8.0)
    } else {
        high.y + 8.0
    });
    *visibility = Visibility::Visible;
    if let Ok(mut text) = texts.single_mut()
        && text.0 != tooltip.0
    {
        text.0 = tooltip.0.clone().into_owned();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_interface_stays_readable_on_every_screen() {
        for (screen, dpi) in [
            (Vec2::new(1280.0, 720.0), 1.0),
            (Vec2::new(1920.0, 1080.0), 1.0),
            (Vec2::new(1024.0, 768.0), 1.0),
            (Vec2::new(844.0, 390.0), 3.0),
            (Vec2::new(390.0, 844.0), 3.0),
            (Vec2::new(360.0, 640.0), 2.0),
        ] {
            let (canvas, scale) = Canvas::fit(screen);
            // the smallest text is 18 units, a finger needs 44 pixels and gets 60 units
            assert!(18.0 * scale >= 13.0, "{screen} at {dpi}: {scale}");
            assert!(60.0 * scale >= 44.0, "{screen}: {scale}");
            assert!(canvas.0.min_element() >= 479.9, "{screen}: {canvas:?}");
        }
    }
}
