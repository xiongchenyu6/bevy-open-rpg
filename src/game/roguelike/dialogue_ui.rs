//! Pointer and keyboard presentation for authored dialogue decisions.
use super::{
    RunState,
    event::{DialogueSource, RunDialogue},
};
use crate::game::{
    core::{GameFont, Intent, PlayerStats},
    ui as theme,
};
use bevy::prelude::*;

#[derive(Component)]
pub struct DialogueRoot;

#[derive(Component)]
pub struct PortraitFrame;

#[derive(Component)]
pub struct Portrait;

#[derive(Component)]
pub struct ResourceStrip;

#[derive(Component)]
pub struct DialogueHpFill;

#[derive(Component)]
pub struct DialogueMpFill;

#[derive(Component)]
pub struct PreviewBox;

#[derive(Component, Clone, Copy)]
pub struct OptionIcon(usize);

#[derive(Component, Clone, Copy)]
pub struct OptionBadgeBox(usize);

#[derive(Component, Clone, Copy)]
pub enum Label {
    SourceTag,
    Title,
    StepCounter,
    PortraitName,
    StatHp,
    StatMp,
    StatGold,
    StatPotions,
    Line,
    Preview,
    Hint,
    Continue,
    Option(usize),
    OptionBadge(usize),
}

#[derive(Component, Clone, Copy)]
pub enum Action {
    Continue,
    Option(usize),
}

fn speaker_name_for_portrait(path: &str) -> &'static str {
    if path.contains("linger") {
        "赵灵儿"
    } else if path.contains("sword_sister") {
        "林月衡"
    } else if path.contains("nanyao") {
        "南瑶"
    } else if path.contains("merchant") {
        "行脚货郎"
    } else if path.contains("fox") {
        "白狐阿狸"
    } else if path.contains("healer") || path.contains("plague_elder") {
        "济世医者"
    } else if path.contains("monk") || path.contains("shrine") {
        "古祠守人"
    } else if path.contains("envoy") || path.contains("spy") {
        "京华密探"
    } else if path.contains("chief") || path.contains("guide") {
        "引路巡人"
    } else if path.contains("oracle") || path.contains("priestess") {
        "司命灵巫"
    } else if path.contains("hero") {
        "李逍遥"
    } else {
        "江湖人物"
    }
}

fn source_tag_style(source: DialogueSource) -> (&'static str, Color, Color) {
    match source {
        DialogueSource::Rest => (
            "营火歇脚",
            Color::srgba(0.10, 0.28, 0.24, 0.95),
            theme::JADE,
        ),
        DialogueSource::Market => (
            "市井行商",
            Color::srgba(0.30, 0.22, 0.08, 0.95),
            theme::GOLD_BRIGHT,
        ),
        DialogueSource::Story { .. } => (
            "主线织缘",
            Color::srgba(0.28, 0.14, 0.22, 0.95),
            Color::srgb(0.96, 0.72, 0.84),
        ),
        DialogueSource::Event(_) => (
            "江湖奇遇",
            Color::srgba(0.10, 0.22, 0.34, 0.95),
            Color::srgb(0.58, 0.86, 1.0),
        ),
        DialogueSource::Puzzle { .. } => (
            "秘境机关",
            Color::srgba(0.22, 0.12, 0.34, 0.95),
            theme::VIOLET,
        ),
        DialogueSource::RouteCommission { .. } => (
            "路途托付",
            Color::srgba(0.26, 0.20, 0.10, 0.95),
            theme::GOLD,
        ),
        DialogueSource::Plain => (
            "卷章纪事",
            Color::srgba(0.18, 0.15, 0.10, 0.92),
            theme::GOLD,
        ),
    }
}

fn split_option_display(raw: &str) -> (String, Option<String>) {
    if let Some(open) = raw.find('(')
        && let Some(close) = raw.rfind(')')
        && close > open + 1
    {
        let main = raw[..open].trim().to_string();
        let inside = raw[open + 1..close]
            .replace(',', " · ")
            .replace('，', " · ");
        let tail = raw[close + 1..].trim();
        let badge = if tail.is_empty() {
            inside
        } else {
            format!("{inside} {tail}")
        };
        return (main, Some(badge));
    }
    if let Some((left, right)) = raw.split_once(" · ") {
        return (left.trim().to_string(), Some(right.trim().to_string()));
    }
    (raw.to_string(), None)
}

fn icon_for_option(raw: &str, source: DialogueSource) -> &'static str {
    if raw.contains("离开")
        || raw.contains("告辞")
        || raw.contains("退")
        || raw.contains("只问")
        || raw.contains("绕")
    {
        "ui/icons/flee.png"
    } else if raw.contains("情缘")
        || raw.contains("灵儿")
        || raw.contains("护念")
        || raw.contains("安顿")
    {
        "ui/icons/qingyuan.png"
    } else if raw.contains("道心") || raw.contains("誓") || raw.contains("问心") {
        "ui/icons/daoxin.png"
    } else if raw.contains("剑") || raw.contains("攻") || raw.contains("砺") || raw.contains("斩")
    {
        "ui/icons/atk_sword.png"
    } else if raw.contains("守") || raw.contains("防") || raw.contains("盾") {
        "ui/icons/def_shield.png"
    } else if raw.contains("调息") || raw.contains("歇") || raw.contains("营") {
        "ui/icons/camp.png"
    } else if raw.contains("药") || raw.contains("丹") || raw.contains("气血") {
        "ui/icons/item.png"
    } else if raw.contains("灵") || raw.contains("符") || raw.contains("阵") {
        "ui/icons/spirit.png"
    } else if raw.contains("文") || raw.contains("买") || raw.contains("钱") {
        "ui/icons/coin.png"
    } else {
        match source {
            DialogueSource::Rest => "ui/icons/camp.png",
            DialogueSource::Market => "ui/icons/market.png",
            DialogueSource::Story { .. } => "ui/icons/story.png",
            DialogueSource::Puzzle { .. } => "ui/icons/elem_light.png",
            _ => "ui/icons/event.png",
        }
    }
}

fn spawn_mini_vital(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    font: &GameFont,
    icon: &'static str,
    label: Label,
    bar_color: Option<(Color, bool)>,
) {
    parent
        .spawn(theme::pill_box(
            9.0,
            4.0,
            Color::srgba(0.04, 0.07, 0.095, 0.95),
            theme::EDGE_SUBTLE,
        ))
        .with_children(|chip| {
            chip.spawn((
                ImageNode::new(assets.load(icon)),
                Node {
                    width: Val::Px(16.0),
                    height: Val::Px(16.0),
                    ..default()
                },
            ));
            if let Some((fill_color, is_hp)) = bar_color {
                chip.spawn(theme::bar_track(Val::Px(46.0), 7.0))
                    .with_children(|track| {
                        if is_hp {
                            track.spawn((DialogueHpFill, theme::bar_fill(fill_color)));
                        } else {
                            track.spawn((DialogueMpFill, theme::bar_fill(fill_color)));
                        }
                    });
            }
            chip.spawn((
                label,
                Text::new(""),
                font.text_font(13.5),
                TextColor(theme::TEXT),
            ));
        });
}

pub fn spawn(commands: &mut Commands, assets: &AssetServer, font: &GameFont, scope: impl Bundle) {
    commands
        .spawn((
            DialogueRoot,
            crate::game::ui_scroll::ScrollPanel,
            ScrollPosition::default(),
            scope,
            theme::panel(Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(7.0),
                right: Val::Percent(7.0),
                bottom: Val::Px(24.0),
                max_height: Val::Percent(88.0),
                overflow: Overflow::scroll_y(),
                column_gap: Val::Px(20.0),
                align_items: AlignItems::FlexStart,
                padding: UiRect::axes(Val::Px(24.0), Val::Px(20.0)),
                display: Display::None,
                ..default()
            }),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            // Left ornate Xianxia portrait card frame + speaker nameplate
            root.spawn((
                PortraitFrame,
                ImageNode::new(assets.load("ui/frame_portrait_card.png")),
                Node {
                    width: Val::Px(146.0),
                    height: Val::Px(178.0),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::new(
                        Val::Px(10.0),
                        Val::Px(10.0),
                        Val::Px(12.0),
                        Val::Px(10.0),
                    ),
                    ..default()
                },
            ))
            .with_children(|card| {
                card.spawn((
                    Portrait,
                    ImageNode::default(),
                    Node {
                        width: Val::Px(118.0),
                        height: Val::Px(126.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                card.spawn(theme::pill_box(
                    10.0,
                    2.5,
                    Color::srgba(0.06, 0.10, 0.13, 0.94),
                    Color::srgba(0.85, 0.72, 0.44, 0.55),
                ))
                .with_children(|plate| {
                    plate.spawn((
                        Label::PortraitName,
                        Text::new(""),
                        font.text_font(13.5),
                        TextColor(theme::GOLD_BRIGHT),
                    ));
                });
            });

            // Right structured content column
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|column| {
                // Header row: Category Pill + Title + Step Counter on left, Visual Resource Chips on right
                column
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(6.0),
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|header| {
                        header
                            .spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn(theme::pill_box(
                                    10.0,
                                    3.0,
                                    Color::srgba(0.14, 0.22, 0.20, 0.95),
                                    theme::EDGE,
                                ))
                                .with_children(|pill| {
                                    pill.spawn((
                                        Label::SourceTag,
                                        Text::new(""),
                                        font.text_font(13.0),
                                        TextColor(theme::JADE),
                                    ));
                                });
                                left.spawn((
                                    Label::Title,
                                    Text::new(""),
                                    font.text_font(21.0),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                                left.spawn((
                                    Label::StepCounter,
                                    Text::new(""),
                                    font.text_font(13.0),
                                    TextColor(theme::MUTED),
                                ));
                            });

                        header
                            .spawn((
                                ResourceStrip,
                                Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    flex_wrap: FlexWrap::Wrap,
                                    display: Display::None,
                                    ..default()
                                },
                            ))
                            .with_children(|strip| {
                                spawn_mini_vital(
                                    strip,
                                    assets,
                                    font,
                                    "ui/icons/health.png",
                                    Label::StatHp,
                                    Some((theme::HEALTH, true)),
                                );
                                spawn_mini_vital(
                                    strip,
                                    assets,
                                    font,
                                    "ui/icons/spirit.png",
                                    Label::StatMp,
                                    Some((theme::SPIRIT, false)),
                                );
                                spawn_mini_vital(
                                    strip,
                                    assets,
                                    font,
                                    "ui/icons/coin.png",
                                    Label::StatGold,
                                    None,
                                );
                                spawn_mini_vital(
                                    strip,
                                    assets,
                                    font,
                                    "ui/icons/item.png",
                                    Label::StatPotions,
                                    None,
                                );
                            });
                    });

                column.spawn(theme::divider());

                // Main narrative prose
                column.spawn((
                    Label::Line,
                    Text::new(""),
                    font.text_font(20.5),
                    TextColor(theme::TEXT),
                ));

                // Tactical outcome preview card (shown only when choosing & non-empty)
                column
                    .spawn((
                        PreviewBox,
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                            border: UiRect::new(
                                Val::Px(3.0),
                                Val::Px(1.0),
                                Val::Px(1.0),
                                Val::Px(1.0),
                            ),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            display: Display::None,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.085, 0.11, 0.92)),
                        BorderColor::all(Color::srgba(0.46, 0.82, 0.76, 0.48)),
                    ))
                    .with_children(|pbox| {
                        pbox.spawn((
                            Label::Preview,
                            Text::new(""),
                            font.text_font(15.0),
                            TextColor(theme::JADE),
                        ));
                    });

                // Interactive graphical choice cards
                for index in 0..8 {
                    column
                        .spawn((
                            Button,
                            Action::Option(index),
                            Node {
                                width: Val::Percent(100.0),
                                min_height: Val::Px(42.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(12.0),
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(theme::CARD_BG),
                            BorderColor::all(theme::EDGE_SUBTLE),
                        ))
                        .with_children(|button| {
                            button
                                .spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(10.0),
                                    flex_shrink: 1.0,
                                    ..default()
                                })
                                .with_children(|left| {
                                    left.spawn((
                                        OptionIcon(index),
                                        ImageNode::new(assets.load("ui/icons/event.png")),
                                        Node {
                                            width: Val::Px(26.0),
                                            height: Val::Px(26.0),
                                            flex_shrink: 0.0,
                                            ..default()
                                        },
                                    ));
                                    left.spawn((
                                        Label::Option(index),
                                        Text::new(""),
                                        font.text_font(18.0),
                                        TextColor(theme::TEXT),
                                    ));
                                });

                            button
                                .spawn((
                                    OptionBadgeBox(index),
                                    theme::pill_box(
                                        10.0,
                                        3.0,
                                        Color::srgba(0.08, 0.13, 0.16, 0.94),
                                        theme::EDGE_SUBTLE,
                                    ),
                                ))
                                .with_children(|pill| {
                                    pill.spawn((
                                        Label::OptionBadge(index),
                                        Text::new(""),
                                        font.text_font(14.0),
                                        TextColor(theme::JADE),
                                    ));
                                });
                        });
                }

                // Footer row: Continue button + Keybind hint
                column
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        margin: UiRect::top(Val::Px(2.0)),
                        ..default()
                    })
                    .with_children(|footer| {
                        footer.spawn((
                            Label::Hint,
                            Text::new(""),
                            font.text_font(13.0),
                            TextColor(theme::MUTED),
                        ));
                        footer
                            .spawn((
                                Button,
                                Action::Continue,
                                Node {
                                    padding: UiRect::axes(Val::Px(22.0), Val::Px(8.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    ..default()
                                },
                                BackgroundColor(theme::CARD_ACTIVE),
                                BorderColor::all(theme::GOLD),
                            ))
                            .with_children(|button| {
                                button.spawn((
                                    Label::Continue,
                                    Text::new("继续 ›"),
                                    font.text_font(18.0),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                            });
                    });
            });
        });
}

/// Only current visible actions can confirm; pointer leave never changes the
/// keyboard selection, and hovering merely previews rather than committing.
pub fn pointer_input(
    mut dialogue: ResMut<RunDialogue>,
    mut intent: ResMut<Intent>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    buttons: Query<(&Action, &Interaction), Changed<Interaction>>,
) {
    if !dialogue.active {
        return;
    }
    let hover_allowed = interactive.is_none_or(|state| state.pointer_warm_secs > 0.0);
    for (action, interaction) in &buttons {
        if *interaction == Interaction::None {
            continue;
        }
        if *interaction == Interaction::Hovered && !hover_allowed {
            continue;
        }
        match *action {
            Action::Option(index) if dialogue.in_choice() && index < dialogue.options.len() => {
                dialogue.selected = index;
                dialogue.choice_error = None;
                if *interaction == Interaction::Pressed {
                    dialogue.choice_guard_secs = 0.0;
                    intent.confirm = true;
                }
            }
            Action::Continue if !dialogue.in_choice() => {
                if *interaction == Interaction::Pressed {
                    intent.confirm = true;
                }
            }
            _ => {}
        }
    }
}

/// Small screens need readable CSS-sized type and 44px touch targets.
/// Cap and scroll the card so tall choices remain reachable in landscape.
fn compact_units(viewport: UVec2, ui_scale: f32, dpi: f32) -> Option<f32> {
    (viewport.y > viewport.x || viewport.x as f32 / dpi <= 900.0).then(|| 1.0 / ui_scale.max(0.1))
}

fn label_size(label: Label, portrait: Option<f32>) -> f32 {
    let base: f32 = match label {
        Label::Title => 20.0,
        Label::Line => 21.0,
        Label::Preview => 15.0,
        Label::Hint | Label::SourceTag | Label::StepCounter => 13.0,
        Label::PortraitName
        | Label::StatHp
        | Label::StatMp
        | Label::StatGold
        | Label::StatPotions => 13.5,
        Label::OptionBadge(_) => 14.0,
        Label::Continue | Label::Option(_) => 18.0,
    };
    portrait.map_or(base, |units| base.max(16.0) * units)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    dialogue: Res<RunDialogue>,
    run: Option<Res<RunState>>,
    stats: Res<PlayerStats>,
    assets: Res<AssetServer>,
    cameras: Query<&Camera, With<Camera2d>>,
    scale: Res<UiScale>,
    mut layout_nodes: ParamSet<(
        Query<&mut Node, With<DialogueRoot>>,
        Query<&mut Node, With<PortraitFrame>>,
        Query<(&mut ImageNode, &mut Node), With<Portrait>>,
        Query<&mut Node, With<ResourceStrip>>,
        Query<&mut Node, With<PreviewBox>>,
        Query<&mut Node, With<DialogueHpFill>>,
        Query<&mut Node, With<DialogueMpFill>>,
        Query<(&OptionBadgeBox, &mut Node, &mut BorderColor)>,
    )>,
    mut option_icons: Query<(&OptionIcon, &mut ImageNode), Without<Portrait>>,
    mut buttons: Query<
        (&Action, &mut Node, &mut BackgroundColor, &mut BorderColor),
        (
            Without<DialogueRoot>,
            Without<PortraitFrame>,
            Without<Portrait>,
            Without<ResourceStrip>,
            Without<PreviewBox>,
            Without<DialogueHpFill>,
            Without<DialogueMpFill>,
            Without<OptionBadgeBox>,
        ),
    >,
    mut labels: Query<(&Label, &mut Text, &mut TextColor, &mut TextFont)>,
) {
    let compact_units = cameras.iter().find_map(|camera| {
        let size = camera.physical_viewport_size()?;
        compact_units(size, scale.0, camera.target_scaling_factor().unwrap_or(1.0))
    });
    if let Ok(mut node) = layout_nodes.p0().single_mut() {
        let units = compact_units.unwrap_or(1.0);
        node.left = Val::Percent(if compact_units.is_some() { 4.0 } else { 7.0 });
        node.right = node.left;
        node.bottom = Val::Px(if compact_units.is_some() {
            18.0 * units
        } else {
            24.0
        });
        node.padding = if compact_units.is_some() {
            UiRect::axes(Val::Px(16.0 * units), Val::Px(14.0 * units))
        } else {
            UiRect::axes(Val::Px(24.0), Val::Px(20.0))
        };
        node.column_gap = Val::Px(if compact_units.is_some() {
            12.0 * units
        } else {
            20.0
        });
        node.display = if dialogue.active {
            Display::Flex
        } else {
            Display::None
        };
    }

    let has_portrait = dialogue.portrait.is_some();
    if let Ok(mut frame_node) = layout_nodes.p1().single_mut() {
        frame_node.width = Val::Px(compact_units.map_or(146.0, |units| 92.0 * units));
        frame_node.height = Val::Px(compact_units.map_or(178.0, |units| 114.0 * units));
        frame_node.display = if has_portrait {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok((mut image, mut node)) = layout_nodes.p2().single_mut() {
        node.width = Val::Px(compact_units.map_or(118.0, |units| 72.0 * units));
        node.height = Val::Px(compact_units.map_or(126.0, |units| 78.0 * units));
        if let Some(path) = dialogue.portrait
            && dialogue.is_changed()
        {
            image.image = assets.load(path);
        }
    }

    let choosing = dialogue.active && dialogue.in_choice();
    let preview_str = if choosing {
        dialogue.choice_preview(run.as_deref())
    } else {
        String::new()
    };

    if let Ok(mut strip) = layout_nodes.p3().single_mut() {
        strip.display = if choosing && compact_units.is_none() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut pbox) = layout_nodes.p4().single_mut() {
        pbox.display = if choosing && !preview_str.trim().is_empty() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut hp_fill) = layout_nodes.p5().single_mut() {
        let pct = (stats.hp.max(0) as f32 / stats.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
        hp_fill.width = Val::Percent(pct);
    }
    if let Ok(mut mp_fill) = layout_nodes.p6().single_mut() {
        let pct = (stats.mp.max(0) as f32 / stats.max_mp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
        mp_fill.width = Val::Percent(pct);
    }

    for (badge_box, mut node, mut border) in &mut layout_nodes.p7() {
        let index = badge_box.0;
        let raw = dialogue
            .options
            .get(index)
            .map(String::as_str)
            .unwrap_or("");
        let (_, parsed_badge) = split_option_display(raw);
        let market_shortfall = matches!(dialogue.source, DialogueSource::Market)
            && match index {
                0 => stats.gold < 40,
                1 => stats.gold < 70,
                2 => stats.gold < 60,
                _ => false,
            };
        let show_badge = choosing
            && index < dialogue.options.len()
            && (parsed_badge.is_some() || market_shortfall);
        node.display = if show_badge {
            Display::Flex
        } else {
            Display::None
        };
        *border = BorderColor::all(if market_shortfall {
            Color::srgba(0.92, 0.46, 0.38, 0.55)
        } else if index == dialogue.selected {
            theme::GOLD
        } else {
            theme::EDGE_SUBTLE
        });
    }

    for (opt_icon, mut img) in &mut option_icons {
        if let Some(raw) = dialogue.options.get(opt_icon.0) {
            let icon_path = icon_for_option(raw, dialogue.source);
            let handle = assets.load(icon_path);
            if img.image != handle {
                img.image = handle;
            }
        }
    }

    for (action, mut node, mut background, mut border) in &mut buttons {
        let (visible, selected) = match *action {
            Action::Option(index) => (
                choosing && index < dialogue.options.len(),
                index == dialogue.selected,
            ),
            Action::Continue => (dialogue.active && !choosing, true),
        };
        let units = compact_units.unwrap_or(1.0);
        node.min_height = match action {
            Action::Option(_) => Val::Px(if compact_units.is_some() {
                44.0 * units
            } else {
                42.0
            }),
            Action::Continue => Val::Auto,
        };
        node.padding = match action {
            Action::Option(_) => UiRect::axes(
                Val::Px(14.0 * units),
                Val::Px(if compact_units.is_some() {
                    8.0 * units
                } else {
                    7.0
                }),
            ),
            Action::Continue => UiRect::axes(Val::Px(22.0 * units), Val::Px(8.0 * units)),
        };
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        background.0 = if selected {
            theme::CARD_ACTIVE
        } else {
            theme::CARD_BG
        };
        *border = BorderColor::all(if selected {
            theme::GOLD
        } else {
            theme::EDGE_SUBTLE
        });
    }

    let (source_name, _, source_fg) = source_tag_style(dialogue.source);
    let speaker_name = dialogue
        .portrait
        .map(speaker_name_for_portrait)
        .unwrap_or("");

    for (label, mut text, mut color, mut font) in &mut labels {
        font.font_size = label_size(*label, compact_units).into();
        text.0 = match *label {
            Label::SourceTag => {
                color.0 = source_fg;
                source_name.into()
            }
            Label::Title => dialogue.title.clone(),
            Label::StepCounter => {
                if !choosing && dialogue.lines.len() > 1 {
                    format!(
                        "第 {}/{} 段",
                        (dialogue.idx + 1).min(dialogue.lines.len()),
                        dialogue.lines.len()
                    )
                } else {
                    String::new()
                }
            }
            Label::PortraitName => speaker_name.into(),
            Label::StatHp => format!("{}/{}", stats.hp.max(0), stats.max_hp),
            Label::StatMp => format!("{}/{}", stats.mp.max(0), stats.max_mp),
            Label::StatGold => format!("{} 文", stats.gold),
            Label::StatPotions => format!("×{}", stats.potions),
            Label::Line => dialogue
                .lines
                .get(dialogue.idx)
                .cloned()
                .unwrap_or_default(),
            Label::Preview if choosing => {
                color.0 = if dialogue.choice_error.is_some() {
                    theme::CORAL
                } else {
                    theme::JADE
                };
                preview_str.clone()
            }
            Label::Preview => String::new(),
            Label::Continue => "继续 ›".into(),
            Label::Hint if choosing => if compact_units.is_some() {
                "点击选项卡片确认"
            } else {
                "↑ ↓ 选择营策/选项 · 空格 / 回车确认 · 鼠标悬停预览、点击选取"
            }
            .into(),
            Label::Hint => if compact_units.is_some() {
                "点击继续"
            } else {
                "空格 / 回车继续 · 点击按钮翻页"
            }
            .into(),
            Label::Option(index) => {
                let raw = dialogue.options.get(index).cloned().unwrap_or_default();
                let (main, _) = split_option_display(&raw);
                let market_shortfall = matches!(dialogue.source, DialogueSource::Market)
                    && match index {
                        0 => stats.gold < 40,
                        1 => stats.gold < 70,
                        2 => stats.gold < 60,
                        _ => false,
                    };
                let prefix = if index == dialogue.selected {
                    "◆ "
                } else {
                    "◇ "
                };
                color.0 = if index == dialogue.selected {
                    if market_shortfall {
                        theme::CORAL
                    } else {
                        theme::GOLD_BRIGHT
                    }
                } else if market_shortfall {
                    theme::MUTED
                } else {
                    theme::TEXT
                };
                format!("{prefix}{main}")
            }
            Label::OptionBadge(index) => {
                let raw = dialogue.options.get(index).cloned().unwrap_or_default();
                let (_, parsed_badge) = split_option_display(&raw);
                let market_shortfall = matches!(dialogue.source, DialogueSource::Market)
                    && match index {
                        0 => stats.gold < 40,
                        1 => stats.gold < 70,
                        2 => stats.gold < 60,
                        _ => false,
                    };
                color.0 = if market_shortfall {
                    theme::CORAL
                } else if index == dialogue.selected {
                    theme::GOLD_BRIGHT
                } else {
                    theme::JADE
                };
                match (parsed_badge, market_shortfall) {
                    (Some(b), true) => format!("{b} · 钱财不足"),
                    (None, true) => "钱财不足".into(),
                    (Some(b), false) => b,
                    (None, false) => String::new(),
                }
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portrait_text_remains_readable_across_small_viewports_and_dpi_without_changing_landscape() {
        for (size, scale, dpi) in [
            (UVec2::new(720, 1280), 0.5625, 1.0),
            (UVec2::new(360, 800), 0.28125, 1.0),
            (UVec2::new(720, 1280), 0.28125, 2.0),
            (UVec2::new(1688, 780), 0.54, 2.0),
        ] {
            let units = compact_units(size, scale, dpi);
            for label in [
                Label::Title,
                Label::Line,
                Label::Preview,
                Label::Hint,
                Label::Option(0),
                Label::Continue,
            ] {
                assert!(label_size(label, units) * scale * dpi >= 16.0);
            }
            // A 44px touch target retains its logical extent at either DPI.
            assert!((44.0 * units.unwrap() * scale - 44.0).abs() < 0.01);
        }
        let landscape = compact_units(UVec2::new(960, 540), 0.75, 1.0);
        assert!(landscape.is_none());
        assert_eq!(label_size(Label::Line, landscape), 21.0);
        assert_eq!(label_size(Label::Hint, landscape), 13.0);
    }

    #[test]
    fn split_option_extracts_title_and_effect_badge_cleanly() {
        let (title, badge) = split_option_display("调息守夜(回复气血/灵力,备调息)");
        assert_eq!(title, "调息守夜");
        assert_eq!(badge.as_deref(), Some("回复气血/灵力 · 备调息"));
    }

    fn app(choosing: bool) -> App {
        let mut app = App::new();
        let mut dialogue = RunDialogue::default();
        dialogue.open_event(0);
        dialogue.idx = if choosing {
            dialogue.lines.len() - 1
        } else {
            0
        };
        app.insert_resource(dialogue)
            .insert_resource(Intent::default())
            .add_systems(Update, pointer_input);
        app
    }
    #[test]
    fn hover_previews_press_confirms_and_pointer_leave_preserves_keyboard_selection() {
        let mut app = app(true);
        let button = app
            .world_mut()
            .spawn((Button, Action::Option(1), Interaction::Hovered))
            .id();
        app.update();
        assert_eq!(app.world().resource::<RunDialogue>().selected, 1);
        assert!(!app.world().resource::<Intent>().confirm);
        assert!(
            app.world()
                .resource::<RunDialogue>()
                .choice_preview(None)
                .contains("无消耗")
        );
        app.world_mut().entity_mut(button).insert(Interaction::None);
        app.world_mut().resource_mut::<RunDialogue>().selected = 0;
        app.update();
        assert_eq!(app.world().resource::<RunDialogue>().selected, 0);
        app.world_mut()
            .entity_mut(button)
            .insert(Interaction::Pressed);
        app.update();
        assert_eq!(app.world().resource::<RunDialogue>().selected, 1);
        assert!(app.world().resource::<Intent>().confirm);
    }
    #[test]
    fn reading_and_closed_dialogues_ignore_hidden_option_presses() {
        let mut app = app(false);
        app.world_mut()
            .spawn((Button, Action::Option(1), Interaction::Pressed));
        app.update();
        assert!(!app.world().resource::<Intent>().confirm);
        app.world_mut().resource_mut::<RunDialogue>().active = false;
        app.world_mut()
            .spawn((Button, Action::Continue, Interaction::Pressed));
        app.update();
        assert!(!app.world().resource::<Intent>().confirm);
    }
    #[test]
    fn continue_button_works_while_reading_but_cannot_commit_a_choice() {
        let mut app = app(false);
        let button = app
            .world_mut()
            .spawn((Button, Action::Continue, Interaction::Pressed))
            .id();
        app.update();
        assert!(app.world().resource::<Intent>().confirm);
        app.world_mut().resource_mut::<Intent>().clear();
        let last = app.world().resource::<RunDialogue>().lines.len() - 1;
        app.world_mut().resource_mut::<RunDialogue>().idx = last;
        app.world_mut().entity_mut(button).insert(Interaction::None);
        app.update();
        app.world_mut()
            .entity_mut(button)
            .insert(Interaction::Pressed);
        app.update();
        assert!(!app.world().resource::<Intent>().confirm);
    }
}
