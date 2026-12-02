//! Purpose-built RPG interfaces for Merchant Shops, Campfire Tactic Decks,
//! Illustrated Encounter/Mechanism Tomes, and Carved-Lacquer Narrative Scrolls.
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
pub struct HeaderAvatarBox;

#[derive(Component)]
pub struct HeaderAvatarImg;

#[derive(Component)]
pub struct ResourceStrip;

#[derive(Component)]
pub struct DialogueHpFill;

#[derive(Component)]
pub struct DialogueMpFill;

#[derive(Component)]
pub struct PreviewBox;

#[derive(Component)]
pub struct OptionsGrid;

#[derive(Component, Clone, Copy)]
pub struct OptionArt(usize);

#[derive(Component, Clone, Copy)]
pub struct OptionIcon(usize);

#[derive(Component, Clone, Copy)]
pub struct OptionDescNode(usize);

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
    OptionDesc(usize),
    OptionBadge(usize),
}

#[derive(Component, Clone, Copy)]
pub enum Action {
    Continue,
    Option(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModalLayout {
    /// Center-screen 3-card Merchant Shelf (`Market`) or 2–4 card Campfire Deck (`Rest`).
    HorizontalDeck,
    /// Center-screen 2-page Illustrated Encounter / Mechanism Tome (`Event`, `Puzzle`, `Story`, `Commission`).
    EncounterTome,
    /// Bottom-anchored carved lacquer narrative speech box (`!choosing`).
    SpeechScroll,
}

fn active_layout(source: DialogueSource, choosing: bool) -> ModalLayout {
    if !choosing {
        ModalLayout::SpeechScroll
    } else if matches!(source, DialogueSource::Market | DialogueSource::Rest) {
        ModalLayout::HorizontalDeck
    } else {
        ModalLayout::EncounterTome
    }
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
    } else if path.contains("card_mechanism") {
        "秘境阵枢"
    } else if path.contains("card_relic") {
        "奇遇机缘"
    } else if path.contains("camp_") {
        "篝火夜话"
    } else {
        "江湖异闻"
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

fn market_card_meta(index: usize) -> Option<(&'static str, &'static str, &'static str, u32)> {
    match index {
        0 => Some((
            "ui/cards/item_potion.png",
            "金创灵药",
            "随身备药 +1 · 临阵急回气血",
            40,
        )),
        1 => Some((
            "ui/cards/item_tonic.png",
            "九转淬体丹",
            "炼化入脉 · 永久气血上限 +12",
            70,
        )),
        2 => Some((
            "ui/cards/item_whetstone.png",
            "太白砺剑石",
            "星铁开锋 · 永久攻击力 +2",
            60,
        )),
        _ => None,
    }
}

fn camp_card_art(raw: &str) -> &'static str {
    if raw.contains("剑") || raw.contains("试招") {
        "ui/cards/camp_sword.png"
    } else if raw.contains("灵儿") || raw.contains("护念") {
        "ui/cards/camp_lotus.png"
    } else if raw.contains("南瑶") || raw.contains("凝灵") {
        "ui/cards/camp_drum.png"
    } else {
        "ui/cards/camp_breath.png"
    }
}

fn is_exit_option(source: DialogueSource, index: usize) -> bool {
    matches!((source, index), (DialogueSource::Market, 3))
}

fn showcase_illustration(dialogue: &RunDialogue, layout: ModalLayout) -> Option<&'static str> {
    if layout == ModalLayout::HorizontalDeck {
        return None;
    }
    if let Some(portrait) = dialogue.portrait {
        return Some(portrait);
    }
    match dialogue.source {
        DialogueSource::Puzzle { .. } => Some("ui/cards/card_mechanism.png"),
        DialogueSource::Event(_) if layout == ModalLayout::EncounterTome => {
            Some("ui/cards/card_relic.png")
        }
        DialogueSource::Rest => Some("ui/cards/camp_breath.png"),
        _ => None,
    }
}

fn icon_for_option(raw: &str, source: DialogueSource, index: usize) -> &'static str {
    if is_exit_option(source, index)
        || raw.contains("离开")
        || raw.contains("告辞")
        || raw.contains("退")
        || raw.contains("只问")
        || raw.contains("绕")
    {
        "ui/icons/flee.png"
    } else if matches!(source, DialogueSource::Market) {
        match index {
            0 => "ui/icons/item.png",
            1 => "ui/icons/health.png",
            2 => "ui/icons/atk_sword.png",
            _ => "ui/icons/market.png",
        }
    } else if raw.contains("情缘")
        || raw.contains("灵儿")
        || raw.contains("护念")
        || raw.contains("安顿")
    {
        "ui/icons/qingyuan.png"
    } else if raw.contains("道心")
        || raw.contains("誓")
        || raw.contains("问心")
        || raw.contains("南瑶")
    {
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
    accent: Color,
) {
    parent
        .spawn(theme::slot_socket(
            assets,
            Node {
                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                flex_shrink: 0.0,
                ..default()
            },
            false,
        ))
        .with_children(|chip| {
            chip.spawn((
                ImageNode::new(assets.load(icon)),
                Node {
                    width: Val::Px(18.0),
                    height: Val::Px(18.0),
                    ..default()
                },
            ));
            if let Some((_fill_color, is_hp)) = bar_color {
                chip.spawn(theme::sculpted_bar_track(assets, Val::Px(54.0), 9.5))
                    .with_children(|track| {
                        if is_hp {
                            track.spawn((
                                DialogueHpFill,
                                theme::glossy_bar_fill(assets, "ui/skins/bar_fill_hp.png"),
                            ));
                        } else {
                            track.spawn((
                                DialogueMpFill,
                                theme::glossy_bar_fill(assets, "ui/skins/bar_fill_mp.png"),
                            ));
                        }
                    });
            }
            chip.spawn((
                label,
                Text::new(""),
                font.text_font(14.0),
                TextColor(accent),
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
            theme::lacquer_panel(
                assets,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(6.0),
                    right: Val::Percent(6.0),
                    bottom: Val::Px(24.0),
                    max_height: Val::Percent(88.0),
                    overflow: Overflow::scroll_y(),
                    column_gap: Val::Px(22.0),
                    align_items: AlignItems::FlexStart,
                    padding: UiRect::axes(Val::Px(26.0), Val::Px(20.0)),
                    display: Display::None,
                    ..default()
                },
            ),
            GlobalZIndex(50),
        ))
        .with_children(|root| {
            // Left Showcase / Speaker Frame (shown in EncounterTome & SpeechScroll)
            root.spawn((
                PortraitFrame,
                ImageNode::new(assets.load("ui/frame_portrait_card.png")),
                Node {
                    width: Val::Px(156.0),
                    height: Val::Px(190.0),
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
                        width: Val::Px(128.0),
                        height: Val::Px(136.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                card.spawn(theme::header_plaque(
                    assets,
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(3.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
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

            // Main content column (full width in Market/Camp Deck, right page in Tome/Scroll)
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                width: Val::Percent(100.0),
                row_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|column| {
                // Top Sign-Board Header + Coin Purse & Vitals Strip
                column
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(8.0),
                        column_gap: Val::Px(12.0),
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
                                // Compact speaker avatar used when Market/Camp occupies full width
                                left.spawn((
                                    HeaderAvatarBox,
                                    theme::slot_socket(
                                        assets,
                                        Node {
                                            width: Val::Px(46.0),
                                            height: Val::Px(46.0),
                                            padding: UiRect::all(Val::Px(4.0)),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            display: Display::None,
                                            ..default()
                                        },
                                        true,
                                    ),
                                ))
                                .with_children(|av| {
                                    av.spawn((
                                        HeaderAvatarImg,
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(36.0),
                                            height: Val::Px(36.0),
                                            ..default()
                                        },
                                    ));
                                });

                                left.spawn(theme::header_plaque(
                                    assets,
                                    Node {
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|plaque| {
                                    plaque.spawn((
                                        Label::SourceTag,
                                        Text::new(""),
                                        font.text_font(13.0),
                                        TextColor(theme::JADE),
                                    ));
                                    plaque.spawn((
                                        Label::Title,
                                        Text::new(""),
                                        font.text_font(20.0),
                                        TextColor(theme::GOLD_BRIGHT),
                                    ));
                                });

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
                                    column_gap: Val::Px(8.0),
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
                                    "ui/icons/coin.png",
                                    Label::StatGold,
                                    None,
                                    theme::GOLD_BRIGHT,
                                );
                                spawn_mini_vital(
                                    strip,
                                    assets,
                                    font,
                                    "ui/icons/item.png",
                                    Label::StatPotions,
                                    None,
                                    theme::TEXT,
                                );
                                spawn_mini_vital(
                                    strip,
                                    assets,
                                    font,
                                    "ui/icons/health.png",
                                    Label::StatHp,
                                    Some((theme::HEALTH, true)),
                                    theme::TEXT,
                                );
                                spawn_mini_vital(
                                    strip,
                                    assets,
                                    font,
                                    "ui/icons/spirit.png",
                                    Label::StatMp,
                                    Some((theme::SPIRIT, false)),
                                    theme::TEXT,
                                );
                            });
                    });

                column.spawn(theme::divider());

                // Bark / Scene Clues / Narrative Prose
                column.spawn((
                    Label::Line,
                    Text::new(""),
                    font.text_font(21.0),
                    TextColor(theme::TEXT),
                ));

                // Multi-mode Choice Grid:
                // - Market: 3 large vertical painted Merchandise Cards + right-aligned Leave Stall button
                // - Rest: 2–4 horizontal painted Campfire Tactic Cards
                // - Event/Puzzle/Story: 2-column sculpted RPG Decision Tiles
                column
                    .spawn((
                        OptionsGrid,
                        Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(14.0),
                            row_gap: Val::Px(10.0),
                            align_items: AlignItems::Stretch,
                            ..default()
                        },
                    ))
                    .with_children(|grid| {
                        for index in 0..8 {
                            grid.spawn((
                                Button,
                                Action::Option(index),
                                theme::card_frame(
                                    assets,
                                    Node {
                                        width: Val::Percent(48.6),
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(12.0)),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(8.0),
                                        display: Display::None,
                                        ..default()
                                    },
                                    false,
                                ),
                            ))
                            .with_children(|button| {
                                // Large hand-painted illustration (shown on Market & Campfire cards)
                                button.spawn((
                                    OptionArt(index),
                                    ImageNode::new(assets.load("ui/cards/item_potion.png")),
                                    Node {
                                        width: Val::Px(124.0),
                                        height: Val::Px(124.0),
                                        flex_shrink: 0.0,
                                        display: Display::None,
                                        ..default()
                                    },
                                ));

                                // Icon + Option Title Row
                                button
                                    .spawn(Node {
                                        width: Val::Percent(100.0),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        column_gap: Val::Px(8.0),
                                        ..default()
                                    })
                                    .with_children(|title_row| {
                                        title_row
                                            .spawn((
                                                Node {
                                                    padding: UiRect::axes(
                                                        Val::Px(5.0),
                                                        Val::Px(1.5),
                                                    ),
                                                    border: UiRect::all(Val::Px(1.0)),
                                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                                    flex_shrink: 0.0,
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgba(
                                                    0.05, 0.08, 0.11, 0.80,
                                                )),
                                                BorderColor::all(theme::EDGE_SUBTLE),
                                            ))
                                            .with_children(|kb| {
                                                kb.spawn((
                                                    Text::new(format!("{}", index + 1)),
                                                    font.text_font(10.5),
                                                    TextColor(theme::GOLD),
                                                ));
                                            });
                                        title_row.spawn((
                                            OptionIcon(index),
                                            ImageNode::new(assets.load("ui/icons/event.png")),
                                            Node {
                                                width: Val::Px(26.0),
                                                height: Val::Px(26.0),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                        ));
                                        title_row.spawn((
                                            Label::Option(index),
                                            Text::new(""),
                                            font.text_font(18.0),
                                            TextColor(theme::TEXT),
                                        ));
                                    });

                                // Rich Item / Camp Effect Subtitle
                                button.spawn((
                                    OptionDescNode(index),
                                    Label::OptionDesc(index),
                                    Text::new(""),
                                    font.text_font(13.5),
                                    TextColor(theme::MUTED),
                                    Node {
                                        display: Display::None,
                                        ..default()
                                    },
                                ));

                                // Sculpted Cinnabar / Gold CTA Price or Outcome Badge
                                button
                                    .spawn((
                                        OptionBadgeBox(index),
                                        theme::cinnabar_button(
                                            assets,
                                            Node {
                                                width: Val::Percent(100.0),
                                                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                display: Display::None,
                                                ..default()
                                            },
                                        ),
                                    ))
                                    .with_children(|pill| {
                                        pill.spawn((
                                            Label::OptionBadge(index),
                                            Text::new(""),
                                            font.text_font(14.5),
                                            TextColor(theme::GOLD_BRIGHT),
                                        ));
                                    });
                            });
                        }
                    });

                // Consequence / Hint Preview Banner (Event, Puzzle, Story)
                column
                    .spawn((
                        PreviewBox,
                        theme::slot_socket(
                            assets,
                            Node {
                                width: Val::Percent(100.0),
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                display: Display::None,
                                ..default()
                            },
                            false,
                        ),
                    ))
                    .with_children(|pbox| {
                        pbox.spawn((
                            Label::Preview,
                            Text::new(""),
                            font.text_font(15.0),
                            TextColor(theme::JADE),
                        ));
                    });

                // Footer row: Keybind hint + Sculpted Cinnabar Continue button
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
                                theme::cinnabar_button(
                                    assets,
                                    Node {
                                        padding: UiRect::axes(Val::Px(26.0), Val::Px(9.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                ),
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
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut dialogue: ResMut<RunDialogue>,
    mut intent: ResMut<Intent>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    buttons: Query<(&Action, &Interaction), Changed<Interaction>>,
) {
    if !dialogue.active {
        return;
    }
    if dialogue.in_choice()
        && let Some(k) = keys.as_deref()
    {
        for (kc, idx) in [
            (KeyCode::Digit1, 0usize),
            (KeyCode::Digit2, 1),
            (KeyCode::Digit3, 2),
            (KeyCode::Digit4, 3),
        ] {
            if k.just_pressed(kc) && idx < dialogue.options.len() {
                dialogue.selected = idx;
                dialogue.choice_error = None;
                dialogue.choice_guard_secs = 0.0;
                intent.confirm = true;
                return;
            }
        }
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
        | Label::StatPotions
        | Label::OptionDesc(_) => 13.5,
        Label::OptionBadge(_) => 14.5,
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
    mut node_sets: ParamSet<(
        Query<&mut Node, With<DialogueRoot>>,
        Query<&mut Node, With<PortraitFrame>>,
        Query<&mut Node, With<Portrait>>,
        Query<&mut Node, With<HeaderAvatarBox>>,
        Query<&mut Node, With<ResourceStrip>>,
        Query<&mut Node, With<PreviewBox>>,
        Query<(Option<&DialogueHpFill>, Option<&DialogueMpFill>, &mut Node)>,
        Query<(
            Option<&OptionArt>,
            Option<&OptionDescNode>,
            Option<&OptionBadgeBox>,
            Option<&Action>,
            &mut Node,
        )>,
    )>,
    mut image_sets: ParamSet<(
        Query<&mut ImageNode, With<Portrait>>,
        Query<&mut ImageNode, With<HeaderAvatarImg>>,
        Query<(&OptionArt, &mut ImageNode)>,
        Query<(&OptionIcon, &mut ImageNode)>,
        Query<(&OptionBadgeBox, &mut ImageNode)>,
        Query<(&Action, &mut ImageNode), With<Button>>,
    )>,
    mut labels: Query<(&Label, &mut Text, &mut TextColor, &mut TextFont)>,
) {
    let compact_units = cameras.iter().find_map(|camera| {
        let size = camera.physical_viewport_size()?;
        compact_units(size, scale.0, camera.target_scaling_factor().unwrap_or(1.0))
    });
    let choosing = dialogue.active && dialogue.in_choice();
    let layout = active_layout(dialogue.source, choosing);
    let units = compact_units.unwrap_or(1.0);

    if let Ok(mut node) = node_sets.p0().single_mut() {
        node.left = Val::Percent(if compact_units.is_some() {
            4.0
        } else if layout == ModalLayout::HorizontalDeck {
            5.5
        } else {
            6.5
        });
        node.right = node.left;
        node.bottom = match (compact_units.is_some(), layout) {
            (true, _) => Val::Px(18.0 * units),
            (false, ModalLayout::HorizontalDeck) => Val::Percent(9.0),
            (false, ModalLayout::EncounterTome) => Val::Percent(8.0),
            (false, ModalLayout::SpeechScroll) => Val::Px(24.0),
        };
        node.padding = if compact_units.is_some() {
            UiRect::axes(Val::Px(16.0 * units), Val::Px(14.0 * units))
        } else {
            UiRect::axes(Val::Px(26.0), Val::Px(20.0))
        };
        node.column_gap = Val::Px(if compact_units.is_some() {
            12.0 * units
        } else {
            22.0
        });
        node.display = if dialogue.active {
            Display::Flex
        } else {
            Display::None
        };
    }

    let showcase = showcase_illustration(&dialogue, layout);
    if let Ok(mut frame_node) = node_sets.p1().single_mut() {
        let (w, h) = match (compact_units, layout) {
            (Some(u), _) => (94.0 * u, 116.0 * u),
            (None, ModalLayout::EncounterTome) => (182.0, 218.0),
            (None, _) => (148.0, 180.0),
        };
        frame_node.width = Val::Px(w);
        frame_node.height = Val::Px(h);
        frame_node.display = if showcase.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut node) = node_sets.p2().single_mut() {
        let (w, h) = match (compact_units, layout) {
            (Some(u), _) => (74.0 * u, 80.0 * u),
            (None, ModalLayout::EncounterTome) => (150.0, 160.0),
            (None, _) => (120.0, 128.0),
        };
        node.width = Val::Px(w);
        node.height = Val::Px(h);
    }
    if let Ok(mut image) = image_sets.p0().single_mut()
        && let Some(path) = showcase
    {
        let handle = assets.load(path);
        if image.image != handle {
            image.image = handle;
        }
    }

    let header_avatar = if layout == ModalLayout::HorizontalDeck {
        dialogue.portrait.or(match dialogue.source {
            DialogueSource::Rest => Some("ui/icons/camp.png"),
            _ => None,
        })
    } else {
        None
    };
    if let Ok(mut av_box) = node_sets.p3().single_mut() {
        av_box.display = if header_avatar.is_some() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut av_img) = image_sets.p1().single_mut()
        && let Some(path) = header_avatar
    {
        let handle = assets.load(path);
        if av_img.image != handle {
            av_img.image = handle;
        }
    }

    let preview_str = if choosing {
        dialogue.choice_preview(run.as_deref())
    } else {
        String::new()
    };

    if let Ok(mut strip) = node_sets.p4().single_mut() {
        strip.display = if choosing && compact_units.is_none() {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut pbox) = node_sets.p5().single_mut() {
        pbox.display = if choosing && !preview_str.trim().is_empty() {
            Display::Flex
        } else {
            Display::None
        };
    }
    let hp_pct = (stats.hp.max(0) as f32 / stats.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
    let mp_pct = (stats.mp.max(0) as f32 / stats.max_mp.max(1) as f32 * 100.0).clamp(0.0, 100.0);
    for (is_hp, is_mp, mut node) in &mut node_sets.p6() {
        if is_hp.is_some() {
            node.width = Val::Percent(hp_pct);
        } else if is_mp.is_some() {
            node.width = Val::Percent(mp_pct);
        }
    }

    for (art, mut img) in &mut image_sets.p2() {
        let index = art.0;
        let art_path = if !choosing || index >= dialogue.options.len() {
            None
        } else {
            match dialogue.source {
                DialogueSource::Market => market_card_meta(index).map(|(p, ..)| p),
                DialogueSource::Rest => dialogue
                    .options
                    .get(index)
                    .map(|raw| camp_card_art(raw.as_str())),
                _ => None,
            }
        };
        if let Some(path) = art_path {
            let handle = assets.load(path);
            if img.image != handle {
                img.image = handle;
            }
        }
    }

    for (opt_icon, mut img) in &mut image_sets.p3() {
        if let Some(raw) = dialogue.options.get(opt_icon.0) {
            let icon_path = icon_for_option(raw, dialogue.source, opt_icon.0);
            let handle = assets.load(icon_path);
            if img.image != handle {
                img.image = handle;
            }
        }
    }

    for (badge_box, mut img) in &mut image_sets.p4() {
        let index = badge_box.0;
        let market_shortfall = matches!(dialogue.source, DialogueSource::Market)
            && market_card_meta(index).is_some_and(|(.., price)| stats.gold < price);
        let skin = if market_shortfall {
            "ui/skins/slot_socket.png"
        } else if matches!(
            dialogue.source,
            DialogueSource::Market | DialogueSource::Rest
        ) && (index == dialogue.selected
            || matches!(dialogue.source, DialogueSource::Market))
        {
            "ui/skins/btn_cinnabar.png"
        } else {
            "ui/skins/slot_socket.png"
        };
        let handle = assets.load(skin);
        if img.image != handle {
            img.image = handle;
        }
    }

    let idle_card = assets.load("ui/skins/card_idle.png");
    let sel_card = assets.load("ui/skins/card_selected.png");
    let socket_skin = assets.load("ui/skins/slot_socket.png");
    let cinnabar_skin = assets.load("ui/skins/btn_cinnabar.png");

    for (action, mut img) in &mut image_sets.p5() {
        match *action {
            Action::Option(index) => {
                let selected = index == dialogue.selected;
                let is_exit = is_exit_option(dialogue.source, index);
                img.image = if selected {
                    sel_card.clone()
                } else if is_exit {
                    socket_skin.clone()
                } else {
                    idle_card.clone()
                };
            }
            Action::Continue => {
                img.image = cinnabar_skin.clone();
            }
        }
    }

    for (opt_art, opt_desc, opt_badge, opt_action, mut node) in &mut node_sets.p7() {
        if let Some(art) = opt_art {
            let index = art.0;
            let show_art = choosing
                && index < dialogue.options.len()
                && !is_exit_option(dialogue.source, index)
                && matches!(
                    dialogue.source,
                    DialogueSource::Market | DialogueSource::Rest
                );
            if show_art {
                let side = if compact_units.is_some() {
                    76.0 * units
                } else if matches!(dialogue.source, DialogueSource::Rest)
                    && dialogue.options.len() >= 4
                {
                    110.0
                } else {
                    126.0
                };
                node.width = Val::Px(side);
                node.height = Val::Px(side);
                node.display = Display::Flex;
            } else {
                node.display = Display::None;
            }
        } else if let Some(desc_node) = opt_desc {
            let index = desc_node.0;
            let show_desc = choosing
                && index < dialogue.options.len()
                && !is_exit_option(dialogue.source, index)
                && matches!(
                    dialogue.source,
                    DialogueSource::Market | DialogueSource::Rest
                );
            node.display = if show_desc {
                Display::Flex
            } else {
                Display::None
            };
        } else if let Some(badge_box) = opt_badge {
            let index = badge_box.0;
            let raw = dialogue
                .options
                .get(index)
                .map(String::as_str)
                .unwrap_or("");
            let (_, parsed_badge) = split_option_display(raw);
            let is_exit = is_exit_option(dialogue.source, index);
            let show_badge = choosing
                && index < dialogue.options.len()
                && !is_exit
                && (matches!(
                    dialogue.source,
                    DialogueSource::Market | DialogueSource::Rest
                ) || parsed_badge.is_some());
            node.display = if show_badge {
                Display::Flex
            } else {
                Display::None
            };
        } else if let Some(action) = opt_action {
            match *action {
                Action::Option(index) => {
                    let visible = choosing && index < dialogue.options.len();
                    let is_exit = is_exit_option(dialogue.source, index);
                    node.display = if visible {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    if is_exit {
                        node.width = if compact_units.is_some() {
                            Val::Percent(100.0)
                        } else {
                            Val::Px(286.0)
                        };
                        node.flex_grow = 0.0;
                        node.flex_basis = Val::Auto;
                        node.margin = UiRect::left(Val::Auto);
                        node.flex_direction = FlexDirection::Row;
                        node.align_items = AlignItems::Center;
                        node.justify_content = JustifyContent::Center;
                        node.min_height = Val::Px(if compact_units.is_some() {
                            44.0 * units
                        } else {
                            40.0
                        });
                        node.padding = UiRect::axes(Val::Px(18.0 * units), Val::Px(8.0 * units));
                    } else if matches!(dialogue.source, DialogueSource::Market) {
                        node.width = if compact_units.is_some() {
                            Val::Percent(100.0)
                        } else {
                            Val::Percent(31.4)
                        };
                        node.flex_grow = 0.0;
                        node.flex_basis = Val::Auto;
                        node.margin = UiRect::DEFAULT;
                        node.flex_direction = FlexDirection::Column;
                        node.align_items = AlignItems::Center;
                        node.justify_content = JustifyContent::SpaceBetween;
                        node.min_height = Val::Px(if compact_units.is_some() {
                            44.0 * units
                        } else {
                            252.0
                        });
                        node.padding = UiRect::axes(Val::Px(16.0 * units), Val::Px(14.0 * units));
                    } else if matches!(dialogue.source, DialogueSource::Rest) {
                        if compact_units.is_some() {
                            node.width = Val::Percent(48.0);
                            node.flex_grow = 0.0;
                            node.flex_basis = Val::Auto;
                        } else {
                            node.width = Val::Auto;
                            node.flex_grow = 1.0;
                            node.flex_basis = Val::Px(0.0);
                        }
                        node.margin = UiRect::DEFAULT;
                        node.flex_direction = FlexDirection::Column;
                        node.align_items = AlignItems::Center;
                        node.justify_content = JustifyContent::SpaceBetween;
                        node.min_height = Val::Px(if compact_units.is_some() {
                            44.0 * units
                        } else {
                            236.0
                        });
                        node.padding = UiRect::axes(Val::Px(14.0 * units), Val::Px(13.0 * units));
                    } else {
                        node.width = if compact_units.is_some() || dialogue.options.len() <= 1 {
                            Val::Percent(100.0)
                        } else {
                            Val::Percent(48.5)
                        };
                        node.flex_grow = 0.0;
                        node.flex_basis = Val::Auto;
                        node.margin = UiRect::DEFAULT;
                        node.flex_direction = FlexDirection::Column;
                        node.align_items = AlignItems::FlexStart;
                        node.justify_content = JustifyContent::SpaceBetween;
                        node.min_height = Val::Px(if compact_units.is_some() {
                            44.0 * units
                        } else {
                            62.0
                        });
                        node.padding = UiRect::axes(Val::Px(15.0 * units), Val::Px(11.0 * units));
                    }
                }
                Action::Continue => {
                    node.display = if dialogue.active && !choosing {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    node.padding = UiRect::axes(Val::Px(26.0 * units), Val::Px(9.0 * units));
                }
            }
        }
    }

    let (source_name, _, source_fg) = source_tag_style(dialogue.source);
    let speaker_name = showcase.map(speaker_name_for_portrait).unwrap_or("");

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
            Label::StatPotions => format!("灵药 ×{}", stats.potions),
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
                "点击卡牌直接选定"
            } else {
                "1-4 / 方向键切换卡牌 · 空格 / 回车确认 · 鼠标悬停预览、点击选定"
            }
            .into(),
            Label::Hint => if compact_units.is_some() {
                "点击继续"
            } else {
                "空格 / 回车继续 · 点击朱砂印钮翻页"
            }
            .into(),
            Label::Option(index) => {
                let raw = dialogue.options.get(index).cloned().unwrap_or_default();
                let (parsed_main, _) = split_option_display(&raw);
                let main = if matches!(dialogue.source, DialogueSource::Market)
                    && let Some((_, item_title, ..)) = market_card_meta(index)
                {
                    item_title.to_string()
                } else {
                    parsed_main
                };
                let market_shortfall = matches!(dialogue.source, DialogueSource::Market)
                    && market_card_meta(index).is_some_and(|(.., price)| stats.gold < price);
                let prefix = if index == dialogue.selected {
                    "◆ "
                } else {
                    ""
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
                if is_exit_option(dialogue.source, index) {
                    format!("{prefix}{main} ›")
                } else {
                    format!("{prefix}{main}")
                }
            }
            Label::OptionDesc(index) => {
                color.0 = theme::MUTED;
                if matches!(dialogue.source, DialogueSource::Market)
                    && let Some((_, _, desc, _)) = market_card_meta(index)
                {
                    desc.into()
                } else if matches!(dialogue.source, DialogueSource::Rest) {
                    let raw = dialogue.options.get(index).cloned().unwrap_or_default();
                    let (_, badge) = split_option_display(&raw);
                    badge.unwrap_or_default()
                } else {
                    String::new()
                }
            }
            Label::OptionBadge(index) => {
                let raw = dialogue.options.get(index).cloned().unwrap_or_default();
                let (_, parsed_badge) = split_option_display(&raw);
                if matches!(dialogue.source, DialogueSource::Market)
                    && let Some((_, _, _, price)) = market_card_meta(index)
                {
                    let shortfall = stats.gold < price;
                    color.0 = if shortfall {
                        theme::CORAL
                    } else {
                        theme::GOLD_BRIGHT
                    };
                    if shortfall {
                        format!("{price} 文 · 盘缠不足")
                    } else if index == dialogue.selected {
                        format!("◆ {price} 文 · 购入")
                    } else {
                        format!("{price} 文 · 购入")
                    }
                } else if matches!(dialogue.source, DialogueSource::Rest) {
                    color.0 = if index == dialogue.selected {
                        theme::GOLD_BRIGHT
                    } else {
                        theme::JADE
                    };
                    if index == dialogue.selected {
                        "◆ 择定此营策".into()
                    } else {
                        "择定营策".into()
                    }
                } else {
                    color.0 = if index == dialogue.selected {
                        theme::GOLD_BRIGHT
                    } else {
                        theme::JADE
                    };
                    parsed_badge.unwrap_or_default()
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
