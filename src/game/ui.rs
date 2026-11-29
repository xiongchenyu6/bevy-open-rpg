//! Shared visual language: ink surfaces, quiet gold edges and readable type.
use bevy::prelude::*;

pub const INK: Color = Color::srgba(0.035, 0.055, 0.070, 0.96);
pub const SURFACE: Color = Color::srgba(0.065, 0.090, 0.105, 0.94);
pub const GOLD: Color = Color::srgb(0.85, 0.72, 0.46);
pub const EDGE: Color = Color::srgba(0.62, 0.55, 0.38, 0.40);
pub const TEXT: Color = Color::srgb(0.93, 0.91, 0.84);
pub const MUTED: Color = Color::srgb(0.58, 0.66, 0.67);
pub const HEALTH: Color = Color::srgb(0.72, 0.32, 0.29);
pub const SPIRIT: Color = Color::srgb(0.30, 0.65, 0.70);

pub fn scale_to_viewport(cameras: Query<&Camera, With<Camera2d>>, mut scale: ResMut<UiScale>) {
    if let Some(size) = cameras.iter().find_map(Camera::logical_viewport_size) {
        scale.0 = (size.x / 1280.0).min(size.y / 720.0).max(0.1);
    }
}

pub fn panel(mut node: Node) -> impl Bundle {
    node.border = UiRect::all(Val::Px(1.0));
    node.border_radius = BorderRadius::all(Val::Px(10.0));
    (
        node,
        BackgroundColor(INK),
        BorderColor::all(EDGE),
        BoxShadow(vec![ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.35),
            x_offset: Val::Px(0.0),
            y_offset: Val::Px(6.0),
            spread_radius: Val::Px(0.0),
            blur_radius: Val::Px(18.0),
        }]),
    )
}

pub fn bar_track(width: Val, height: f32) -> impl Bundle {
    (
        Node {
            width,
            height: Val::Px(height),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(SURFACE),
    )
}

pub fn bar_fill(color: Color) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            border_radius: BorderRadius::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(color),
    )
}

/// A soft ellipse sits on the ground; it never bobs with a character's torso.
pub fn contact_shadow(
    commands: &mut Commands,
    assets: &AssetServer,
    feet: Vec3,
    width: f32,
    state: super::state::AppState,
) -> Entity {
    commands
        .spawn((
            Sprite {
                image: assets.load("effects/contact_shadow.png"),
                custom_size: Some(Vec2::new(width, width * 0.34)),
                ..default()
            },
            Transform::from_translation(feet),
            DespawnOnExit(state),
        ))
        .id()
}

#[derive(Component)]
pub struct ShadowAnchor {
    pub actor: Entity,
    pub offset: Vec2,
    /// When `Some(y)`, pins the shadow vertically to a side-view arena floor line (`Battle`)
    /// and contracts shadow width as the actor leaps or floats upward.
    /// When `None`, tracks `actor.y + offset.y` directly for top-down overworld maps.
    pub ground_y: Option<f32>,
}

impl ShadowAnchor {
    pub const fn top_down(actor: Entity, offset: Vec2) -> Self {
        Self {
            actor,
            offset,
            ground_y: None,
        }
    }

    pub const fn grounded(actor: Entity, offset: Vec2, ground_y: f32) -> Self {
        Self {
            actor,
            offset,
            ground_y: Some(ground_y),
        }
    }
}

pub fn follow_contact_shadows(
    actors: Query<&Transform, Without<ShadowAnchor>>,
    mut shadows: Query<(&ShadowAnchor, &mut Transform)>,
) {
    for (anchor, mut shadow) in &mut shadows {
        if let Ok(actor) = actors.get(anchor.actor) {
            shadow.translation.x = actor.translation.x + anchor.offset.x;
            if let Some(gy) = anchor.ground_y {
                shadow.translation.y = gy;
                let lift = (actor.translation.y + anchor.offset.y - gy).max(0.0);
                let shrink = 1.0 / (1.0 + lift * 0.009);
                shadow.scale = Vec3::new(shrink, shrink * 0.90 + 0.10, 1.0);
            } else {
                shadow.translation.y = actor.translation.y + anchor.offset.y;
            }
        }
    }
}

/// Explains an icon-only element while the pointer rests on it or it is held
/// down (a press is how touch screens ask). Needs an `Interaction` on the node.
#[derive(Component)]
pub struct Tooltip(pub &'static str);

#[derive(Component)]
pub struct TooltipPanel;

#[derive(Component)]
pub struct TooltipText;

/// Shows the one shared tooltip panel just under whichever element asks for it.
pub fn show_tooltips(
    mut commands: Commands,
    font: Option<Res<super::core::GameFont>>,
    targets: Query<(&Interaction, &Tooltip, &ComputedNode, &UiGlobalTransform)>,
    mut panels: Query<(&mut Node, &mut Visibility), With<TooltipPanel>>,
    mut texts: Query<&mut Text, With<TooltipText>>,
) {
    let Some(font) = font else { return };
    let Ok((mut node, mut visibility)) = panels.single_mut() else {
        commands
            .spawn((
                TooltipPanel,
                panel(Node {
                    position_type: PositionType::Absolute,
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                    max_width: Val::Px(280.0),
                    ..default()
                }),
                GlobalZIndex(200),
                Visibility::Hidden,
            ))
            .with_child((
                TooltipText,
                Text::new(""),
                font.text_font(14.0),
                TextColor(TEXT),
            ));
        return;
    };
    let asking = targets
        .iter()
        .find(|(interaction, ..)| **interaction != Interaction::None);
    let Some((_, tooltip, computed, transform)) = asking else {
        *visibility = Visibility::Hidden;
        return;
    };
    let to_px = computed.inverse_scale_factor();
    let half = computed.size() * 0.5;
    node.left = Val::Px((transform.translation.x - half.x) * to_px);
    node.top = Val::Px((transform.translation.y + half.y) * to_px + 6.0);
    *visibility = Visibility::Visible;
    if let Ok(mut text) = texts.single_mut()
        && text.0 != tooltip.0
    {
        text.0 = tooltip.0.into();
    }
}

/// Darkens the corners of the view so the eye settles on the play area. It
/// sits under every panel and never takes input.
pub fn vignette(assets: &AssetServer, state: super::state::AppState) -> impl Bundle {
    (
        ImageNode::new(assets.load("effects/vignette.png")),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        GlobalZIndex(-1),
        DespawnOnExit(state),
    )
}
