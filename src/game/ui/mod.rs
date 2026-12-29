//! Ink and paper: the colours, the canvas and the pieces every screen is made of.
pub mod ink;
pub mod pieces;
#[cfg(test)]
pub mod trial;
pub mod unroll;
pub mod vista;

use std::borrow::Cow;

use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::VisualBox;

pub const INK: Color = Color::srgb(0.071, 0.094, 0.102);
pub const PAPER: Color = Color::srgb(0.918, 0.875, 0.776);
/// The paper of the painted scrolls.
pub const SCROLL_PAPER: Color = Color::srgb(0.905, 0.846, 0.712);
pub const PAPER_DIM: Color = Color::srgb(0.804, 0.745, 0.624);
pub const VERMILION: Color = Color::srgb(0.710, 0.196, 0.165);
/// Text on paper, and its quiet version.
pub const ON_PAPER: Color = Color::srgb(0.165, 0.141, 0.125);
pub const ON_PAPER_DIM: Color = Color::srgb(0.478, 0.416, 0.333);
pub const SURFACE: Color = Color::srgba(0.068, 0.098, 0.122, 0.95);
pub const CARD_BG: Color = Color::srgba(0.052, 0.080, 0.104, 0.94);
pub const CARD_ACTIVE: Color = Color::srgba(0.145, 0.168, 0.142, 0.97);
pub const GOLD: Color = Color::srgb(0.851, 0.718, 0.416);
pub const GOLD_BRIGHT: Color = Color::srgb(0.98, 0.90, 0.66);
pub const EDGE: Color = Color::srgba(0.72, 0.60, 0.38, 0.52);
pub const EDGE_SUBTLE: Color = Color::srgba(0.55, 0.50, 0.36, 0.28);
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
    fn fit(screen: Vec2) -> (Self, f32) {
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

pub fn sliced_image(image: Handle<Image>, border_px: f32) -> ImageNode {
    ImageNode {
        image,
        color: Color::WHITE,
        image_mode: NodeImageMode::Sliced(TextureSlicer {
            border: BorderRect::all(border_px),
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: 1.0,
        }),
        visual_box: VisualBox::BorderBox,
        ..default()
    }
}

/// Skeuomorphic 9-slice carved jade-lacquer panel with 3D brass Huiwen corners.
/// Use on all in-run screens (`RunScene`, `Battle`, `Reward`, `Ending`) where `ReadGate` is open.
pub fn lacquer_panel(assets: &AssetServer, node: Node) -> impl Bundle {
    (
        node,
        sliced_image(assets.load("ui/skins/panel_lacquer.png"), 28.0),
        BoxShadow(vec![ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.62),
            x_offset: Val::Px(0.0),
            y_offset: Val::Px(10.0),
            spread_radius: Val::Px(2.0),
            blur_radius: Val::Px(28.0),
        }]),
    )
}

/// 9-slice RPG card container (`card_idle.png` or `card_selected.png`).
pub fn card_frame(assets: &AssetServer, node: Node, selected: bool) -> impl Bundle {
    let path = if selected {
        "ui/skins/card_selected.png"
    } else {
        "ui/skins/card_idle.png"
    };
    (node, sliced_image(assets.load(path), 24.0))
}

pub fn rarity_card_skin_path(grade: super::roguelike::Grade) -> &'static str {
    use super::roguelike::Grade;
    match grade {
        Grade::Common => "ui/skins/card_rarity_common.png",
        Grade::Fine => "ui/skins/card_rarity_fine.png",
        Grade::Superior => "ui/skins/card_rarity_superior.png",
        Grade::Epic => "ui/skins/card_rarity_epic.png",
        Grade::Celestial => "ui/skins/card_rarity_celestial.png",
    }
}

/// 9-slice rarity-colored RPG card container (`凡/良/上/极/仙` filigree border, or `card_selected.png` when focused).
pub fn rarity_card_frame(
    assets: &AssetServer,
    node: Node,
    grade: super::roguelike::Grade,
    selected: bool,
) -> impl Bundle {
    let path = if selected {
        "ui/skins/card_selected.png"
    } else {
        rarity_card_skin_path(grade)
    };
    (node, sliced_image(assets.load(path), 24.0))
}

/// 9-slice ornate Xuanji compass minimap bezel (`frame_minimap.png`).
pub fn minimap_frame(assets: &AssetServer, node: Node) -> impl Bundle {
    (
        node,
        sliced_image(assets.load("ui/skins/frame_minimap.png"), 18.0),
        BoxShadow(vec![ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.58),
            x_offset: Val::Px(0.0),
            y_offset: Val::Px(6.0),
            spread_radius: Val::Px(1.0),
            blur_radius: Val::Px(18.0),
        }]),
    )
}

/// 9-slice recessed square item/equipment socket (`slot_socket.png` or `card_selected.png`).
pub fn slot_socket(assets: &AssetServer, node: Node, selected: bool) -> impl Bundle {
    let (path, border) = if selected {
        ("ui/skins/card_selected.png", 24.0)
    } else {
        ("ui/skins/slot_socket.png", 18.0)
    };
    (node, sliced_image(assets.load(path), border))
}

/// 9-slice sculpted cinnabar-lacquer primary action button (`btn_cinnabar.png`).
pub fn cinnabar_button(assets: &AssetServer, node: Node) -> impl Bundle {
    (
        node,
        sliced_image(assets.load("ui/skins/btn_cinnabar.png"), 18.0),
    )
}

/// 9-slice ebony & gold sign-board header plaque (`plaque_header.png`).
pub fn header_plaque(assets: &AssetServer, node: Node) -> impl Bundle {
    (
        node,
        sliced_image(assets.load("ui/skins/plaque_header.png"), 20.0),
    )
}

pub fn panel(mut node: Node) -> impl Bundle {
    node.border = UiRect::all(Val::Px(1.5));
    node.border_radius = BorderRadius::all(Val::Px(12.0));
    (
        node,
        BackgroundColor(INK),
        BorderColor::all(EDGE),
        BoxShadow(vec![ShadowStyle {
            color: Color::srgba(0.0, 0.0, 0.0, 0.52),
            x_offset: Val::Px(0.0),
            y_offset: Val::Px(8.0),
            spread_radius: Val::Px(1.0),
            blur_radius: Val::Px(24.0),
        }]),
    )
}

pub fn card_box(mut node: Node, bg: Color, border: Color) -> impl Bundle {
    if node.border == UiRect::DEFAULT {
        node.border = UiRect::all(Val::Px(1.0));
    }
    if node.border_radius == BorderRadius::DEFAULT {
        node.border_radius = BorderRadius::all(Val::Px(8.0));
    }
    (node, BackgroundColor(bg), BorderColor::all(border))
}

pub fn pill_box(pad_x: f32, pad_y: f32, bg: Color, border: Color) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(Val::Px(pad_x), Val::Px(pad_y)),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(99.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(5.0),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(bg),
        BorderColor::all(border),
    )
}

pub fn divider() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(1.0),
            margin: UiRect::vertical(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.76, 0.64, 0.40, 0.24)),
    )
}

pub fn element_icon_path(element: super::roguelike::skill::Element) -> &'static str {
    use super::roguelike::skill::Element;
    match element {
        Element::Sword => "ui/icons/elem_sword.png",
        Element::Fire => "ui/icons/elem_fire.png",
        Element::Ice => "ui/icons/elem_ice.png",
        Element::Thunder => "ui/icons/elem_thunder.png",
        Element::Wind => "ui/icons/elem_wind.png",
        Element::Earth => "ui/icons/elem_earth.png",
        Element::Water => "ui/icons/elem_water.png",
        Element::Wood => "ui/icons/elem_wood.png",
        Element::Light => "ui/icons/elem_light.png",
        Element::Dark => "ui/icons/elem_dark.png",
    }
}

/// Returns `(slot_icon_path, painted_card_art_path)` tailored to each specific `Relic`.
pub fn relic_visuals(relic: super::roguelike::Relic) -> (&'static str, &'static str) {
    use super::roguelike::Relic;
    match relic {
        Relic::SwordTassel | Relic::ChixiaoCore => {
            ("ui/icons/atk_sword.png", "ui/cards/relic_blade.png")
        }
        Relic::TortoiseArmor | Relic::VajraPestle | Relic::CloudSleeves => {
            ("ui/icons/def_shield.png", "ui/cards/relic_armor.png")
        }
        Relic::KunlunMirror | Relic::YinYangMirror | Relic::StarSand | Relic::BloodBead => {
            ("ui/icons/relic_mirror.png", "ui/cards/relic_mirror_orb.png")
        }
        Relic::SandalCharm | Relic::TigerTalisman | Relic::ThunderDrum | Relic::SoulLantern => (
            "ui/icons/relic_bell.png",
            "ui/cards/relic_talisman_bell.png",
        ),
        Relic::SwordSutra | Relic::HeavenScroll => (
            "ui/icons/relic_scroll.png",
            "ui/cards/relic_sutra_scroll.png",
        ),
        Relic::JadeVial | Relic::DrunkenBrew | Relic::GinsengRoot => {
            ("ui/icons/relic_gourd.png", "ui/cards/relic_gourd_brew.png")
        }
        Relic::PeachHairpin => ("ui/icons/qingyuan.png", "ui/cards/relic_gourd_brew.png"),
        Relic::PixiuPouch => ("ui/icons/coin.png", "ui/cards/item_coin_chest.png"),
        Relic::SpiritPendant | Relic::BreathSoil => {
            ("ui/icons/relic.png", "ui/cards/card_relic.png")
        }
    }
}

/// Sculpted 9-slice bronze-rimmed vital gauge trough (`bar_frame.png`).
pub fn sculpted_bar_track(assets: &AssetServer, width: Val, height: f32) -> impl Bundle {
    (
        Node {
            width,
            height: Val::Px(height.max(8.0)),
            padding: UiRect::axes(Val::Px(2.5), Val::Px(2.0)),
            overflow: Overflow::clip(),
            ..default()
        },
        sliced_image(assets.load("ui/skins/bar_frame.png"), 8.0),
    )
}

/// Glossy 3D liquid-crystal bar fill (`bar_fill_hp.png` / `bar_fill_mp.png` / `bar_fill_gold.png`).
pub fn glossy_bar_fill(assets: &AssetServer, path: &'static str) -> impl Bundle {
    glossy_bar_fill_pct(assets, path, 100.0)
}

/// Glossy 3D liquid-crystal bar fill initialized to a specific width percentage.
pub fn glossy_bar_fill_pct(assets: &AssetServer, path: &'static str, pct: f32) -> impl Bundle {
    (
        Node {
            width: Val::Percent(pct.clamp(0.0, 100.0)),
            height: Val::Percent(100.0),
            ..default()
        },
        ImageNode {
            image: assets.load(path),
            color: Color::WHITE,
            image_mode: NodeImageMode::Stretch,
            visual_box: VisualBox::BorderBox,
            ..default()
        },
    )
}

pub fn bar_track(width: Val, height: f32) -> impl Bundle {
    (
        Node {
            width,
            height: Val::Px(height),
            border: UiRect::all(Val::Px(1.0)),
            border_radius: BorderRadius::all(Val::Px(height * 0.5)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.035, 0.05, 0.95)),
        BorderColor::all(Color::srgba(0.62, 0.56, 0.40, 0.32)),
    )
}

pub fn bar_fill(color: Color) -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            border_radius: BorderRadius::all(Val::Px(99.0)),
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
