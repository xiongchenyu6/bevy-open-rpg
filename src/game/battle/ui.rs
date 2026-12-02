//! Battle presentation; combat rules and timing stay in the parent module.
use super::*;
use crate::game::ui as theme;

#[derive(Component)]
pub(super) struct EnemyHpFill;
#[derive(Component)]
pub(super) struct EnemyPortraitImg;
#[derive(Component, Clone, Copy)]
pub(super) struct StatusChip(usize);
#[derive(Component, Clone, Copy)]
pub(super) struct StatusChipText(usize);
#[derive(Component)]
pub(super) struct ShieldBadgePanel;
#[derive(Component)]
pub(super) struct ShieldBadgeText;
#[derive(Component, Clone, Copy)]
pub(super) struct CompanionChip(usize);
#[derive(Component)]
pub(super) struct CampBuffChip;
#[derive(Component)]
pub(super) struct CampBuffText;
#[derive(Component)]
pub(super) struct PlayerHpFill;
#[derive(Component)]
pub(super) struct PlayerMpFill;
#[derive(Component)]
pub(super) struct PressureFill;
#[derive(Component)]
pub(super) struct MenuCard(usize);
#[derive(Component)]
pub(super) struct MenuIcon(usize);
#[derive(Component)]
pub(super) struct MenuKeyBadge(usize);
#[derive(Component)]
pub(super) struct DetailIcon;
#[derive(Component, Clone, Copy)]
pub(super) struct MomentumDot(u32);
#[derive(Resource, Default)]
pub(super) struct SkillPage(pub usize);
#[derive(Component)]
pub(super) struct PageControls;
#[derive(Component)]
pub(super) struct PageButton(bool);
#[derive(Component)]
pub(super) struct PageText;
#[derive(Component)]
pub(super) struct MotionBadgePanel;
#[derive(Component)]
pub(super) struct BattleMessageBox;
#[derive(Component)]
pub(super) struct DamageVignetteOverlay;
#[derive(Component)]
pub(super) struct DamageVignetteEdge;
#[derive(Component)]
pub(super) struct ChromaticOverlayRoot;
#[derive(Component)]
pub(super) struct ChromaticEdge(bool);
#[derive(Component)]
pub(super) struct HitStreakBadgeRoot;
#[derive(Component)]
pub(super) struct HitStreakBadgeText;
#[derive(Component, Clone, Copy)]
pub(super) enum BattleLabel {
    Enemy,
    Intent,
    Tactics,
    MotionBadge,
    Party,
    Vitals,
    Momentum,
    Message,
    DetailTitle,
    Detail,
    Hint,
    Command(usize),
}

pub(super) fn spawn(commands: &mut Commands, font: &GameFont, assets: &AssetServer) {
    commands.insert_resource(SkillPage::default());
    let scope = || DespawnOnExit(AppState::Battle);
    commands.spawn(theme::vignette(assets, AppState::Battle));

    // 1. Top Carved-Lacquer Enemy / Boss Plaque (Framed Portrait + Sculpted Bars + Status Badges)
    commands
        .spawn((
            theme::lacquer_panel(
                assets,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(10.0),
                    left: Val::Percent(24.5),
                    right: Val::Percent(24.5),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    ..default()
                },
            ),
            scope(),
        ))
        .with_children(|plaque| {
            plaque
                .spawn(theme::slot_socket(
                    assets,
                    Node {
                        width: Val::Px(52.0),
                        height: Val::Px(52.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        flex_shrink: 0.0,
                        ..default()
                    },
                    true,
                ))
                .with_children(|sock| {
                    sock.spawn((
                        EnemyPortraitImg,
                        ImageNode::new(assets.load("ui/icons/seal.png")),
                        Node {
                            width: Val::Px(42.0),
                            height: Val::Px(42.0),
                            ..default()
                        },
                    ));
                });

            plaque
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    row_gap: Val::Px(4.5),
                    ..default()
                })
                .with_children(|p| {
                    p.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(7.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn((
                                ImageNode::new(assets.load("ui/icons/seal.png")),
                                Node {
                                    width: Val::Px(20.0),
                                    height: Val::Px(20.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                            left.spawn((
                                BattleLabel::Enemy,
                                Text::new(""),
                                font.text_font(18.5),
                                TextColor(theme::GOLD_BRIGHT),
                            ));
                        });

                        hdr.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|right_badges| {
                            let status_defs = [
                                ("ui/icons/status_poison.png", Color::srgb(0.68, 0.96, 0.56)),
                                ("ui/icons/status_burn.png", Color::srgb(1.0, 0.68, 0.42)),
                                ("ui/icons/status_freeze.png", Color::srgb(0.62, 0.90, 1.0)),
                                ("ui/icons/status_stun.png", Color::srgb(1.0, 0.88, 0.46)),
                            ];
                            for (s_idx, (s_icon, s_col)) in status_defs.into_iter().enumerate() {
                                right_badges
                                    .spawn((
                                        StatusChip(s_idx),
                                        theme::slot_socket(
                                            assets,
                                            Node {
                                                padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(3.0),
                                                display: Display::None,
                                                ..default()
                                            },
                                            false,
                                        ),
                                    ))
                                    .with_children(|chip| {
                                        chip.spawn((
                                            ImageNode::new(assets.load(s_icon)),
                                            Node {
                                                width: Val::Px(14.0),
                                                height: Val::Px(14.0),
                                                ..default()
                                            },
                                        ));
                                        chip.spawn((
                                            StatusChipText(s_idx),
                                            Text::new(""),
                                            font.text_font(11.0),
                                            TextColor(s_col),
                                        ));
                                    });
                            }

                            right_badges
                                .spawn((
                                    MotionBadgePanel,
                                    theme::slot_socket(
                                        assets,
                                        Node {
                                            padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)),
                                            display: Display::None,
                                            ..default()
                                        },
                                        true,
                                    ),
                                ))
                                .with_children(|badge| {
                                    badge.spawn((
                                        BattleLabel::MotionBadge,
                                        Text::new(""),
                                        font.text_font(11.5),
                                        TextColor(theme::GOLD_BRIGHT),
                                    ));
                                });
                        });
                    });

                    p.spawn(theme::sculpted_bar_track(assets, Val::Percent(100.0), 12.5))
                        .with_children(|b| {
                            b.spawn((
                                EnemyHpFill,
                                theme::glossy_bar_fill(assets, "ui/skins/bar_fill_hp.png"),
                            ));
                        });

                    p.spawn(theme::sculpted_bar_track(assets, Val::Percent(100.0), 8.0))
                        .with_children(|b| {
                            b.spawn((
                                PressureFill,
                                theme::glossy_bar_fill(assets, "ui/skins/bar_fill_gold.png"),
                            ));
                        });

                    p.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(8.0),
                        ..default()
                    })
                    .with_children(|meta| {
                        meta.spawn((
                            BattleLabel::Intent,
                            Text::new(""),
                            font.text_font(13.0),
                            TextColor(theme::GOLD),
                        ));
                        meta.spawn((
                            BattleLabel::Tactics,
                            Text::new(""),
                            font.text_font(12.0),
                            TextColor(theme::JADE),
                        ));
                    });
                });
        });

    // 2. Auto-Hiding Top-Center Action Toast Plaque (never blocks arena when empty!)
    commands
        .spawn((
            BattleMessageBox,
            theme::header_plaque(
                assets,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(118.0),
                    left: Val::Percent(30.0),
                    right: Val::Percent(30.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(7.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
            ),
            scope(),
        ))
        .with_children(|p| {
            p.spawn((
                BattleLabel::Message,
                Text::new(""),
                font.text_font(14.5),
                TextColor(theme::TEXT),
            ));
        });

    // 3. Bottom-Left Party Vitals, Companion Assist Strip & Momentum Plaque
    commands
        .spawn((
            theme::lacquer_panel(
                assets,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(16.0),
                    left: Val::Px(20.0),
                    width: Val::Px(326.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(13.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
            ),
            scope(),
        ))
        .with_children(|p| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(9.0),
                    ..default()
                })
                .with_children(|left| {
                    left.spawn(theme::slot_socket(
                        assets,
                        Node {
                            width: Val::Px(42.0),
                            height: Val::Px(42.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            flex_shrink: 0.0,
                            ..default()
                        },
                        true,
                    ))
                    .with_children(|av| {
                        av.spawn((
                            ImageNode::new(assets.load("npcs/ai_hero.png")),
                            Node {
                                width: Val::Px(34.0),
                                height: Val::Px(34.0),
                                ..default()
                            },
                        ));
                    });
                    left.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(1.5),
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn((
                            BattleLabel::Party,
                            Text::new(""),
                            font.text_font(16.0),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                        col.spawn((
                            BattleLabel::Vitals,
                            Text::new(""),
                            font.text_font(12.5),
                            TextColor(theme::TEXT),
                        ));
                    });
                });

                hdr.spawn((
                    ShieldBadgePanel,
                    theme::slot_socket(
                        assets,
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(2.5)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            display: Display::None,
                            ..default()
                        },
                        true,
                    ),
                ))
                .with_children(|sh| {
                    sh.spawn((
                        ImageNode::new(assets.load("ui/icons/buff_shield.png")),
                        Node {
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            ..default()
                        },
                    ));
                    sh.spawn((
                        ShieldBadgeText,
                        Text::new(""),
                        font.text_font(11.5),
                        TextColor(Color::srgb(0.66, 0.94, 1.0)),
                    ));
                });
            });

            p.spawn(theme::sculpted_bar_track(assets, Val::Percent(100.0), 12.0))
                .with_children(|b| {
                    b.spawn((
                        PlayerHpFill,
                        theme::glossy_bar_fill(assets, "ui/skins/bar_fill_hp.png"),
                    ));
                });
            p.spawn(theme::sculpted_bar_track(assets, Val::Percent(100.0), 9.0))
                .with_children(|b| {
                    b.spawn((
                        PlayerMpFill,
                        theme::glossy_bar_fill(assets, "ui/skins/bar_fill_mp.png"),
                    ));
                });

            p.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|mrow| {
                mrow.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|orbs| {
                    orbs.spawn((
                        Text::new("气势"),
                        font.text_font(12.5),
                        TextColor(theme::MUTED),
                    ));
                    for idx in 0..MOMENTUM_MAX {
                        orbs.spawn((
                            MomentumDot(idx),
                            Node {
                                width: Val::Px(18.0),
                                height: Val::Px(9.0),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(99.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.05, 0.07, 0.09, 0.9)),
                            BorderColor::all(theme::EDGE_SUBTLE),
                        ));
                    }
                });
                mrow.spawn((
                    BattleLabel::Momentum,
                    Text::new(""),
                    font.text_font(13.0),
                    TextColor(theme::GOLD_BRIGHT),
                ));
            });

            // Mini Companion Assist Portraits & Active Camp Tactic Strip
            p.spawn(Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            })
            .with_children(|assist| {
                let comp_defs = [
                    ("npcs/ai_linger_companion.png", "灵儿"),
                    ("npcs/ai_sword_sister.png", "月衡"),
                    ("npcs/ai_nanyao_companion.png", "南瑶"),
                ];
                for (c_idx, (c_img, c_name)) in comp_defs.into_iter().enumerate() {
                    assist
                        .spawn((
                            CompanionChip(c_idx),
                            theme::slot_socket(
                                assets,
                                Node {
                                    padding: UiRect::axes(Val::Px(6.0), Val::Px(2.5)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(4.0),
                                    display: Display::None,
                                    ..default()
                                },
                                false,
                            ),
                        ))
                        .with_children(|chip| {
                            chip.spawn((
                                ImageNode::new(assets.load(c_img)),
                                Node {
                                    width: Val::Px(16.0),
                                    height: Val::Px(16.0),
                                    ..default()
                                },
                            ));
                            chip.spawn((
                                Text::new(c_name),
                                font.text_font(11.0),
                                TextColor(theme::JADE),
                            ));
                        });
                }

                assist
                    .spawn((
                        CampBuffChip,
                        theme::slot_socket(
                            assets,
                            Node {
                                padding: UiRect::axes(Val::Px(6.5), Val::Px(2.5)),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.0),
                                display: Display::None,
                                ..default()
                            },
                            false,
                        ),
                    ))
                    .with_children(|cchip| {
                        cchip.spawn((
                            ImageNode::new(assets.load("ui/icons/camp.png")),
                            Node {
                                width: Val::Px(14.0),
                                height: Val::Px(14.0),
                                ..default()
                            },
                        ));
                        cchip.spawn((
                            CampBuffText,
                            Text::new(""),
                            font.text_font(11.0),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                    });
            });
        });

    // 4. Bottom-Right Sculpted 2x3 Talisman Command Deck + Compact Skill Preview Strip
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(16.0),
                right: Val::Px(20.0),
                width: Val::Px(468.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(7.0),
                ..default()
            },
            scope(),
        ))
        .with_children(|right_dock| {
            // Sleek Compact Inspector Strip floating directly above the 6 talisman tiles
            right_dock
                .spawn(theme::lacquer_panel(
                    assets,
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(9.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    },
                ))
                .with_children(|insp| {
                    insp.spawn((
                        DetailIcon,
                        ImageNode::new(assets.load("ui/icons/attack.png")),
                        Node {
                            width: Val::Px(32.0),
                            height: Val::Px(32.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ));
                    insp.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn((
                                BattleLabel::DetailTitle,
                                Text::new(""),
                                font.text_font(16.5),
                                TextColor(theme::GOLD_BRIGHT),
                            ));
                            top.spawn((
                                BattleLabel::Hint,
                                Text::new(""),
                                font.text_font(11.5),
                                TextColor(theme::MUTED),
                            ));
                        });
                        col.spawn((
                            BattleLabel::Detail,
                            Text::new(""),
                            font.text_font(13.0),
                            TextColor(theme::TEXT),
                        ));
                    });
                });

            // 2x3 Sculpted 9-Slice Talisman Deck
            right_dock
                .spawn(theme::lacquer_panel(
                    assets,
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Percent(2.8),
                        row_gap: Val::Px(7.0),
                        align_content: AlignContent::FlexStart,
                        ..default()
                    },
                ))
                .with_children(|p| {
                    let icons = ["attack", "guard", "spell", "combo", "item", "flee"];
                    for i in [0usize, 3, 1, 4, 2, 5] {
                        let icon = icons[i];
                        p.spawn((
                            Button,
                            MenuCard(i),
                            theme::card_frame(
                                assets,
                                Node {
                                    width: Val::Percent(48.6),
                                    height: Val::Px(48.0),
                                    padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                false,
                            ),
                        ))
                        .with_children(|b| {
                            b.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn((
                                    MenuIcon(i),
                                    ImageNode::new(assets.load(format!("ui/icons/{icon}.png"))),
                                    Node {
                                        width: Val::Px(28.0),
                                        height: Val::Px(28.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                                left.spawn((
                                    BattleLabel::Command(i),
                                    Text::new(""),
                                    font.text_font(15.0),
                                    TextColor(theme::TEXT),
                                ));
                            });

                            b.spawn((
                                MenuKeyBadge(i),
                                Node {
                                    padding: UiRect::axes(Val::Px(5.5), Val::Px(1.5)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.05, 0.08, 0.11, 0.78)),
                                BorderColor::all(theme::EDGE_SUBTLE),
                            ))
                            .with_children(|kb| {
                                kb.spawn((
                                    Text::new(format!("{}", i + 1)),
                                    font.text_font(10.5),
                                    TextColor(theme::MUTED),
                                ));
                            });
                        });
                    }
                    p.spawn((
                        PageControls,
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Px(20.0),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            display: Display::None,
                            ..default()
                        },
                    ))
                    .with_children(|row| {
                        for (next, label) in [(false, "‹ 上页"), (true, "下页 ›")] {
                            row.spawn((
                                Button,
                                PageButton(next),
                                Node {
                                    padding: UiRect::horizontal(Val::Px(8.0)),
                                    ..default()
                                },
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(label),
                                    font.text_font(13.0),
                                    TextColor(theme::GOLD),
                                ));
                            });
                            if !next {
                                row.spawn((
                                    PageText,
                                    Text::new(""),
                                    font.text_font(12.0),
                                    TextColor(theme::MUTED),
                                ));
                            }
                        }
                    });
                });
        });

    // Full-screen crimson damage flash & low-HP (<35%) heartbeat vignette overlay.
    // Hidden by default and despawned on battle exit; never blocks pointer input.
    commands
        .spawn((
            DamageVignetteOverlay,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border: UiRect::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            GlobalZIndex(40),
            Visibility::Hidden,
            scope(),
        ))
        .with_children(|root| {
            let edges = [
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    height: Val::Px(28.0),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(0.0),
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    height: Val::Px(28.0),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    left: Val::Px(0.0),
                    width: Val::Px(32.0),
                    ..default()
                },
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    right: Val::Px(0.0),
                    width: Val::Px(32.0),
                    ..default()
                },
            ];
            for edge_node in edges {
                root.spawn((DamageVignetteEdge, edge_node, BackgroundColor(Color::NONE)));
            }
        });

    // Brief chromatic RGB split fringe & impact screen flash overlay.
    commands
        .spawn((
            ChromaticOverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(45),
            Visibility::Hidden,
            scope(),
        ))
        .with_children(|root| {
            root.spawn((
                ChromaticEdge(false),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    left: Val::Px(0.0),
                    width: Val::Px(6.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
            root.spawn((
                ChromaticEdge(true),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    right: Val::Px(0.0),
                    width: Val::Px(6.0),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
        });

    // Auto-hiding right-side bilingual Hit-Streak HUD badge (`Visibility::Hidden` below 3 hits).
    commands
        .spawn((
            HitStreakBadgeRoot,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(24.0),
                top: Val::Px(108.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.03, 0.03, 0.88)),
            BorderColor::all(Color::srgba(0.86, 0.68, 0.32, 0.80)),
            UiTransform::default(),
            GlobalZIndex(35),
            Visibility::Hidden,
            scope(),
        ))
        .with_children(|badge| {
            badge.spawn((
                HitStreakBadgeText,
                Text::new(""),
                font.text_font(20.0),
                TextColor(Color::srgb(0.98, 0.92, 0.74)),
            ));
        });
}

pub(super) fn menu_pointer_input(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    mut state: ResMut<BattleState>,
    mut intent: ResMut<Intent>,
    run: Option<Res<RunState>>,
    cards: Query<(&MenuCard, &Interaction), Changed<Interaction>>,
    pages: Query<(&PageButton, &Interaction), Changed<Interaction>>,
    mut page: ResMut<SkillPage>,
) {
    let hover_allowed = interactive
        .as_deref()
        .is_none_or(crate::game::InteractiveInputState::pointer_active);
    if state.phase != Phase::Menu {
        return;
    }
    if let Some(k) = keys.as_deref() {
        let digit_slot = [
            (KeyCode::Digit1, 0usize),
            (KeyCode::Digit2, 1),
            (KeyCode::Digit3, 2),
            (KeyCode::Digit4, 3),
            (KeyCode::Digit5, 4),
            (KeyCode::Digit6, 5),
        ]
        .into_iter()
        .find_map(|(kc, slot)| k.just_pressed(kc).then_some(slot));
        if let Some(slot) = digit_slot {
            if state.skill_menu {
                let count = run.as_ref().map_or(0, |r| r.skills.len());
                let idx = if slot == 5 { count } else { page.0 * 5 + slot };
                if idx < count || slot == 5 {
                    state.skill_cursor = idx;
                    intent.confirm = true;
                    return;
                }
            } else {
                state.menu_index = slot;
                intent.confirm = true;
                return;
            }
        }
    }
    if state.skill_menu {
        let count = run.as_ref().map_or(0, |r| r.skills.len());
        if state.skill_cursor < count {
            page.0 = state.skill_cursor / 5;
        }
        for (button, interaction) in &pages {
            if *interaction == Interaction::Pressed {
                let last = count.saturating_sub(1) / 5;
                page.0 = if button.0 {
                    (page.0 + 1).min(last)
                } else {
                    page.0.saturating_sub(1)
                };
                state.skill_cursor = page.0 * 5;
            }
        }
    }
    for (card, interaction) in &cards {
        if *interaction == Interaction::None {
            continue;
        }
        if *interaction == Interaction::Hovered && !hover_allowed {
            continue;
        }
        if state.skill_menu {
            let count = run.as_ref().map_or(0, |r| r.skills.len());
            let index = if card.0 == 5 {
                count
            } else {
                page.0 * 5 + card.0
            };
            if index >= count && card.0 != 5 {
                continue;
            }
            state.skill_cursor = index;
        } else {
            state.menu_index = card.0;
        }
        if *interaction == Interaction::Pressed {
            intent.confirm = true;
        }
    }
}

fn command_detail(
    state: &BattleState,
    quest: &QuestLog,
    run: Option<&RunState>,
    stats: &PlayerStats,
) -> (String, String) {
    if state.skill_menu {
        if let Some(id) = run.and_then(|r| r.skills.get(state.skill_cursor)) {
            let def = super::super::roguelike::skill::skill(*id);
            let cost = run.map_or(def.cost, |r| skill_cost(*id, r));
            return (
                def.name().into(),
                format!(
                    "{} · 灵力 {}{}\n{}{}",
                    def.grade.name(),
                    cost,
                    run.filter(|run| skill_mastery_bonus(run) > 0)
                        .map(|run| format!(" · 修习威力 +{}", skill_mastery_bonus(run)))
                        .unwrap_or_default(),
                    format!(
                        "{}\n{}",
                        def.desc(),
                        if matches!(
                            def.kind,
                            super::super::roguelike::skill::SkillKind::Ward
                                | super::super::roguelike::skill::SkillKind::Mend
                        ) {
                            "调息类：不施压，会放弃反击/追击机会。"
                        } else if matches!(
                            def.kind,
                            super::super::roguelike::skill::SkillKind::Bind
                                | super::super::roguelike::skill::SkillKind::Flurry
                                | super::super::roguelike::skill::SkillKind::Stun
                        ) {
                            "破甲类：施压 2，可穿透架甲。"
                        } else {
                            "进攻类：施压 1，可穿透架甲。"
                        }
                    ),
                    if stats.mp < cost {
                        "\n灵力不足，先御守调息。"
                    } else {
                        ""
                    }
                ),
            );
        }
        return ("返回指令".into(), "合上秘卷，选择其他行动。".into());
    }
    match state.menu_index {
        0 => (
            "挥剑 · 攻击".into(),
            if state.tactics.riposte {
                "机会已至！下一击伤害 +50%。\n普攻施压 2；反击额外施压 3。".into()
            } else if state.tactics.exposed {
                "破绽已开！下一次进攻伤害 +50%。\n普攻施压 2，趁敌失衡痛击。".into()
            } else if state.intent == EnemyIntent::Brace {
                "敌人架甲：普攻伤害减半，无法施压。\n改用仙术穿透，或御守回灵。".into()
            } else {
                "普攻施压 2，积累气势。\n架势条填满可打断敌人，打开追击机会。".into()
            },
        ),
        1 => (
            "调息 · 御守".into(),
            if matches!(state.intent, EnemyIntent::Heavy | EnemyIntent::Special) {
                "卸去重击，恢复灵力，气势 +1。\n借势反击：下一击 +50%，额外施压 3。".into()
            } else {
                "降低受击伤害，恢复灵力。\n蓄力或凝气回合不会触发反击。".into()
            },
        ),
        2 if run.is_some_and(|r| !r.skills.is_empty()) => (
            "秘卷 · 仙术".into(),
            "仙术穿透架甲，通常施压 1。\n缠缚、连击、震荡类施压 2；疗伤/护罩不施压。".into(),
        ),
        2 => (
            battle_spell_name(quest, run).into(),
            format!(
                "消耗灵力 {}，施放本章仙术。",
                fallback_spell_cost(quest, run)
            ),
        ),
        3 if run.is_some() => (
            "绝技 · 剑气爆发".into(),
            format!(
                "需要气势 {}，释放剑气。\n先用攻击积势，再寻找出手机会。",
                run.map_or(MOMENTUM_MAX, |r| r.hex_burst_cost())
            ),
        ),
        3 => (
            "同心 · 合击".into(),
            if combo_unlocked(quest) {
                format!("消耗灵力 {COMBO_COST}，与同伴共同出招。")
            } else {
                "尚未解锁，继续旅途结识同伴。".into()
            },
        ),
        4 => (
            "补给 · 药水".into(),
            format!("使用一瓶药水恢复气血。\n现有药水 {} 瓶。", stats.potions),
        ),
        _ => (
            "退避 · 逃跑".into(),
            if run.is_some_and(|r| matches!(r.current_fight, Some(FightRank::Boss))) {
                "退路被首领封住，必须迎战。".into()
            } else {
                "逃跑成功率 50%；失败消耗回合，敌人继续出招。".into()
            },
        ),
    }
}

/// Keep the main result and one important consequence visible.
pub(super) fn latest_message(message: &str) -> String {
    let lines: Vec<&str> = message
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    let Some(primary) = lines
        .iter()
        .copied()
        .find(|line| !line.starts_with("【中毒】") && !line.starts_with("【灼烧】"))
        .or_else(|| lines.first().copied())
    else {
        return String::new();
    };
    let consequence = lines
        .iter()
        .filter(|line| **line != primary)
        .rev()
        .find(|line| {
            [
                "战斗提示",
                "破势",
                "反击",
                "护罩挡下",
                "追击",
                "冰封",
                "震慑",
                "倒下",
                "失去",
                "失败",
            ]
            .iter()
            .any(|key| line.contains(key))
        })
        .copied()
        .or_else(|| lines.iter().copied().find(|line| *line != primary));
    let support_note = lines
        .iter()
        .copied()
        .find(|line| line.contains("稳住") || line.contains("回稳"))
        .filter(|line| Some(*line) != consequence);
    let primary_owned = if let Some(note) = support_note {
        format!("{primary}（{}）", note.trim_end_matches('。'))
    } else {
        primary.to_string()
    };
    let shorten = |line: &str| {
        let mut text: String = line.chars().take(66).collect();
        if line.chars().count() > 66 {
            text.push('…');
        }
        text
    };
    let mut result = shorten(&primary_owned);
    if let Some(consequence) = consequence {
        result.push('\n');
        result.push_str(&shorten(consequence));
    }
    result
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update(
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    quest: Res<QuestLog>,
    run: Option<Res<RunState>>,
    mut bars: ParamSet<(
        Query<&mut Node, With<EnemyHpFill>>,
        Query<&mut Node, With<PlayerHpFill>>,
        Query<&mut Node, With<PlayerMpFill>>,
        Query<&mut Node, With<PressureFill>>,
        Query<&mut Node, With<PageControls>>,
        Query<&mut Node, With<MotionBadgePanel>>,
        Query<&mut Node, With<BattleMessageBox>>,
    )>,
    mut extra_nodes: Query<
        (
            Option<&StatusChip>,
            Option<&ShieldBadgePanel>,
            Option<&CompanionChip>,
            Option<&CampBuffChip>,
            Option<&MenuKeyBadge>,
            &mut Node,
        ),
        (
            Without<EnemyHpFill>,
            Without<PlayerHpFill>,
            Without<PlayerMpFill>,
            Without<PressureFill>,
            Without<PageControls>,
            Without<MotionBadgePanel>,
            Without<BattleMessageBox>,
            Without<MenuCard>,
        ),
    >,
    mut labels: Query<(&BattleLabel, &mut Text, &mut TextColor), Without<PageText>>,
    mut extra_texts: Query<
        (
            Option<&StatusChipText>,
            Option<&ShieldBadgeText>,
            Option<&CampBuffText>,
            &mut Text,
        ),
        (Without<BattleLabel>, Without<PageText>),
    >,
    mut page: ResMut<SkillPage>,
    enemy_motion: Query<
        (&MotionState2d, Option<&Sprite>),
        (With<BattleEnemy>, Without<BattleHero>),
    >,
    hero_motion: Query<&MotionState2d, (With<BattleHero>, Without<BattleEnemy>)>,
    mut page_text: Query<
        &mut Text,
        (
            With<PageText>,
            Without<BattleLabel>,
            Without<StatusChipText>,
            Without<ShieldBadgeText>,
            Without<CampBuffText>,
        ),
    >,
    mut icon_queries: ParamSet<(
        Query<(&MenuIcon, &mut ImageNode)>,
        Query<&mut ImageNode, With<DetailIcon>>,
        Query<
            (&MenuCard, &mut ImageNode, &mut Node),
            (
                Without<EnemyHpFill>,
                Without<PlayerHpFill>,
                Without<PlayerMpFill>,
                Without<PressureFill>,
                Without<PageControls>,
                Without<MotionBadgePanel>,
                Without<BattleMessageBox>,
            ),
        >,
        Query<&mut ImageNode, With<EnemyPortraitImg>>,
    )>,
    mut momentum_dots: Query<
        (&MomentumDot, &mut BackgroundColor, &mut BorderColor),
        Without<MenuCard>,
    >,
    assets: Res<AssetServer>,
) {
    // HP falls on the visible contact frame, not when the command resolves.
    let enemy_hp = (state.enemy.hp + feel.pending_damage(Target::Enemy)).min(state.enemy.max_hp);
    let hero_hp = (stats.hp + feel.pending_damage(Target::Hero)).min(stats.max_hp);
    let ratio = |value: i32, max: i32| {
        Val::Percent((value.max(0) as f32 / max.max(1) as f32 * 100.0).clamp(0.0, 100.0))
    };
    if let Ok(mut n) = bars.p0().single_mut() {
        n.width = ratio(enemy_hp, state.enemy.max_hp);
    }
    if let Ok(mut n) = bars.p1().single_mut() {
        n.width = ratio(hero_hp, stats.max_hp);
    }
    if let Ok(mut n) = bars.p2().single_mut() {
        n.width = ratio(stats.mp, stats.max_mp);
    }
    if let Ok(mut n) = bars.p3().single_mut() {
        n.width = ratio(state.tactics.pressure as i32, state.tactics.limit as i32);
    }
    let run = run.as_deref();
    let skills = run.map(|r| r.skills.as_slice()).unwrap_or_default();
    if state.skill_menu && state.skill_cursor < skills.len() {
        page.0 = state.skill_cursor / 5;
    }

    // Sync Enemy Portrait from live BattleEnemy sprite (cropping frame 0 when using a sprite-sheet atlas!)
    if let Ok((_, Some(enemy_spr))) = enemy_motion.single()
        && let Ok(mut portrait_img) = icon_queries.p3().single_mut()
    {
        let want_rect = enemy_spr
            .texture_atlas
            .as_ref()
            .map(|_| Rect::new(0.0, 0.0, 384.0, 384.0));
        if portrait_img.image != enemy_spr.image || portrait_img.rect != want_rect {
            portrait_img.image = enemy_spr.image.clone();
            portrait_img.rect = want_rect;
        }
    }

    // Sync Graphical Status Chips, Shield Chip, Companion Chips, Camp Buff Chip & Keycaps
    let camp_str = if state.camp_bonus.is_some() || state.run_camp_tactic.is_some() {
        Some(battle_camp_summary(state.camp_bonus, state.run_camp_tactic))
    } else {
        None
    };
    let status_active = [
        state.statuses.poison.turns > 0,
        state.statuses.burn.turns > 0,
        state.statuses.frozen,
        state.statuses.stunned,
    ];
    let comp_visible = [
        battle_companion_visible(&quest, run, Companion::Linger),
        battle_companion_visible(&quest, run, Companion::SwordSister),
        battle_companion_visible(&quest, run, Companion::SpiritWitch),
    ];
    for (st_chip, sh_chip, cp_chip, cb_chip, key_badge, mut node) in &mut extra_nodes {
        if let Some(sc) = st_chip {
            node.display = if status_active[sc.0.min(3)] {
                Display::Flex
            } else {
                Display::None
            };
        } else if sh_chip.is_some() {
            node.display = if state.player_shield > 0 {
                Display::Flex
            } else {
                Display::None
            };
        } else if let Some(cc) = cp_chip {
            node.display = if comp_visible[cc.0.min(2)] {
                Display::Flex
            } else {
                Display::None
            };
        } else if cb_chip.is_some() {
            node.display = if camp_str.is_some() {
                Display::Flex
            } else {
                Display::None
            };
        } else if let Some(kb) = key_badge {
            let empty_skill_slot =
                state.skill_menu && kb.0 < 5 && page.0 * 5 + kb.0 >= skills.len();
            node.display = if empty_skill_slot {
                Display::None
            } else {
                Display::Flex
            };
        }
    }
    for (st_txt, sh_txt, cb_txt, mut txt) in &mut extra_texts {
        if let Some(st) = st_txt {
            txt.0 = match st.0 {
                0 => format!("毒×{}", state.statuses.poison.stacks),
                1 => format!("灼{}", state.statuses.burn.turns),
                2 => "冰封".into(),
                _ => "震慑".into(),
            };
        } else if sh_txt.is_some() {
            txt.0 = format!("护罩{}", state.player_shield);
        } else if cb_txt.is_some() {
            txt.0 = camp_str.clone().unwrap_or_default();
        }
    }
    if let Ok(mut node) = bars.p4().single_mut() {
        node.display = if state.skill_menu && skills.len() > 5 {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut text) = page_text.single_mut() {
        text.0 = format!("{} / {}", page.0 + 1, skills.len().div_ceil(5).max(1));
    }
    for (dot, mut bg, mut border) in &mut momentum_dots {
        let lit = dot.0 < state.momentum;
        bg.0 = if lit {
            theme::GOLD_BRIGHT
        } else {
            Color::srgba(0.04, 0.06, 0.08, 0.9)
        };
        *border = BorderColor::all(if lit {
            theme::GOLD_BRIGHT
        } else {
            theme::EDGE_SUBTLE
        });
    }
    for (icon, mut image) in &mut icon_queries.p0() {
        let empty_skill_slot =
            state.skill_menu && icon.0 < 5 && page.0 * 5 + icon.0 >= skills.len();
        image.color = if empty_skill_slot {
            Color::NONE
        } else {
            Color::WHITE
        };
        let path: &'static str = if state.skill_menu {
            if icon.0 == 5 {
                "ui/icons/flee.png"
            } else if let Some(id) = skills.get(page.0 * 5 + icon.0) {
                let def = super::super::roguelike::skill::skill(*id);
                theme::element_icon_path(def.element)
            } else {
                "ui/icons/spell.png"
            }
        } else {
            [
                "ui/icons/attack.png",
                "ui/icons/guard.png",
                "ui/icons/spell.png",
                "ui/icons/combo.png",
                "ui/icons/item.png",
                "ui/icons/flee.png",
            ][icon.0]
        };
        let handle = assets.load(path);
        if image.image != handle {
            image.image = handle;
        }
    }
    let selected_slot = if state.skill_menu {
        if state.skill_cursor >= skills.len() {
            5
        } else {
            state.skill_cursor % 5
        }
    } else {
        state.menu_index
    };
    if let Ok(mut d_icon) = icon_queries.p1().single_mut() {
        let path: &'static str = if state.skill_menu {
            if let Some(id) = skills.get(state.skill_cursor) {
                let def = super::super::roguelike::skill::skill(*id);
                theme::element_icon_path(def.element)
            } else {
                "ui/icons/flee.png"
            }
        } else {
            [
                "ui/icons/attack.png",
                "ui/icons/guard.png",
                "ui/icons/spell.png",
                "ui/icons/combo.png",
                "ui/icons/item.png",
                "ui/icons/flee.png",
            ][state.menu_index.min(5)]
        };
        let handle = assets.load(path);
        if d_icon.image != handle {
            d_icon.image = handle;
        }
    }
    let (title, mut detail) = command_detail(&state, &quest, run, &stats);
    if state.player_shield > 0 {
        detail.push_str(&format!("\n护罩 {}", state.player_shield));
    }
    let mut bonuses = Vec::new();
    if state.bond_bonus.is_some() {
        bonuses.push(battle_bond_summary(state.bond_bonus).to_string());
    }
    if state.blessing.is_some() {
        bonuses.push(battle_blessing_summary(state.blessing).to_string());
    }
    if state.camp_bonus.is_some() || state.run_camp_tactic.is_some() {
        bonuses.push(battle_camp_summary(state.camp_bonus, state.run_camp_tactic));
    }
    if !bonuses.is_empty() {
        detail.push_str(&format!("\n{}", bonuses.join(" · ")));
    }
    let mut badge_parts = Vec::new();
    if let Ok((ms, _)) = enemy_motion.single()
        && let Some(label) = ms.badge_text()
    {
        badge_parts.push(format!("敌势 {label}"));
    }
    if let Ok(ms) = hero_motion.single()
        && let Some(label) = ms.badge_text()
    {
        badge_parts.push(format!("己势 {label}"));
    }
    let motion_badge_text = badge_parts.join("  |  ");
    if let Ok(mut node) = bars.p5().single_mut() {
        node.display = if motion_badge_text.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
    }
    let msg_text = latest_message(&state.message);
    if let Ok(mut msg_box) = bars.p6().single_mut() {
        msg_box.display = if msg_text.trim().is_empty() {
            Display::None
        } else {
            Display::Flex
        };
    }
    let compact_detail = detail
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(2)
        .collect::<Vec<_>>()
        .join(" · ");
    for (label, mut text, mut color) in &mut labels {
        text.0 = match *label {
            BattleLabel::Enemy => format!(
                "{}{}    {}/{}",
                state.enemy.name,
                if state.boss_phase2 { " · 真身" } else { "" },
                enemy_hp.max(0),
                state.enemy.max_hp
            ),
            BattleLabel::Intent => {
                let active_intent = if state.phase == Phase::EnemyActing {
                    state.executing_intent
                } else {
                    state.intent
                };
                *color = TextColor(match active_intent {
                    EnemyIntent::Heavy | EnemyIntent::Special | EnemyIntent::Charge => theme::CORAL,
                    EnemyIntent::Brace | EnemyIntent::Gather => theme::JADE,
                    EnemyIntent::Drain => theme::VIOLET,
                    EnemyIntent::Strike => theme::GOLD_BRIGHT,
                });
                let mut s = if state.phase == Phase::Won {
                    *color = TextColor(theme::GOLD_BRIGHT);
                    "胜利 · 战利结算中".into()
                } else if state.phase == Phase::EnemyActing {
                    if !state.enemy_attacked {
                        "出手被打断或蓄力中 · 下一手见架势预告".into()
                    } else {
                        state.executing_intent.describe().to_string()
                    }
                } else {
                    state.intent.describe().to_string()
                };
                if state.statuses.freeze_immunity > 0 {
                    s.push_str(" · 抗冻");
                }
                s
            }
            BattleLabel::Tactics => {
                if state.tactics.broken {
                    "破势 · 即将打断敌方行动".into()
                } else if state.tactics.riposte {
                    "反击就绪 · 下一击 +50%，额外施压 3".into()
                } else if state.tactics.exposed {
                    "破绽已开 · 下一次进攻伤害 +50%".into()
                } else {
                    format!(
                        "{} · 施压 {}/{}",
                        state.tactics.style.name(),
                        state.tactics.pressure,
                        state.tactics.limit
                    )
                }
            }
            BattleLabel::MotionBadge => motion_badge_text.clone(),
            BattleLabel::Party => battle_party_summary(&quest, run),
            BattleLabel::Vitals => format!(
                "气血 {}/{}   灵力 {}/{}",
                hero_hp.max(0),
                stats.max_hp,
                stats.mp.max(0),
                stats.max_mp
            ),
            BattleLabel::Momentum => format!("灵药 ×{}", stats.potions),
            BattleLabel::Message => msg_text.clone(),
            BattleLabel::DetailTitle => title.clone(),
            BattleLabel::Detail => compact_detail.clone(),
            BattleLabel::Hint => {
                if state.phase == Phase::Menu {
                    "1-6 / 方向键 / 点击".into()
                } else {
                    "演出中…".into()
                }
            }
            BattleLabel::Command(slot) => {
                let selected = state.phase == Phase::Menu && slot == selected_slot;
                let burst_ready = !state.skill_menu
                    && slot == 3
                    && run.is_some_and(|r| state.momentum >= r.hex_burst_cost());
                *color = TextColor(if selected || burst_ready {
                    theme::GOLD_BRIGHT
                } else {
                    theme::TEXT
                });
                if state.skill_menu {
                    if slot == 5 {
                        "返回".into()
                    } else {
                        let index = page.0 * 5 + slot;
                        skills
                            .get(index)
                            .map(|id| {
                                let def = super::super::roguelike::skill::skill(*id);
                                let cost = run.map_or(def.cost, |r| skill_cost(*id, r));
                                if !selected {
                                    *color = TextColor(def.grade.color());
                                }
                                format!("{} · {}", def.name(), cost)
                            })
                            .unwrap_or_else(|| "—".into())
                    }
                } else {
                    match slot {
                        2 => "仙术".into(),
                        3 if run.is_some() => {
                            if burst_ready {
                                "◆ 绝技就绪".into()
                            } else {
                                "绝技".into()
                            }
                        }
                        _ => MENU[slot].into(),
                    }
                }
            }
        };
    }
    let sel_skin = assets.load("ui/skins/card_selected.png");
    let idle_skin = assets.load("ui/skins/card_idle.png");
    let sock_skin = assets.load("ui/skins/slot_socket.png");
    let celestial_skin = assets.load("ui/skins/card_rarity_celestial.png");
    let burst_need = run.map_or(MOMENTUM_MAX, |r| r.hex_burst_cost());
    for (card, mut img, mut node) in &mut icon_queries.p2() {
        node.height = Val::Px(if state.skill_menu { 44.0 } else { 48.0 });
        let empty_skill_slot =
            state.skill_menu && card.0 < 5 && page.0 * 5 + card.0 >= skills.len();
        let selected = state.phase == Phase::Menu && card.0 == selected_slot && !empty_skill_slot;
        img.image = if empty_skill_slot {
            sock_skin.clone()
        } else if selected {
            sel_skin.clone()
        } else if state.skill_menu && card.0 < 5 {
            if let Some(id) = skills.get(page.0 * 5 + card.0) {
                let def = super::super::roguelike::skill::skill(*id);
                assets.load(theme::rarity_card_skin_path(def.grade))
            } else {
                idle_skin.clone()
            }
        } else if !state.skill_menu && card.0 == 3 && run.is_some() && state.momentum >= burst_need
        {
            celestial_skin.clone()
        } else {
            idle_skin.clone()
        };
    }
}

/// Formats bilingual Hit-Streak HUD label and tier colors (`3+` / `10+` / `20+`).
pub(super) fn format_hit_streak_badge(
    streak_hits: u32,
    language: feel::BattleLanguage,
) -> (String, Color, Color) {
    let zh = language == feel::BattleLanguage::Chinese;
    if streak_hits >= 20 {
        (
            if zh {
                format!("连击 x{streak_hits} · 狂潮!")
            } else {
                format!("STREAK x{streak_hits} · UNSTOPPABLE!")
            },
            Color::srgb(1.0, 0.36, 0.16),
            Color::srgba(1.0, 0.30, 0.12, 0.94),
        )
    } else if streak_hits >= 10 {
        (
            if zh {
                format!("连击 x{streak_hits} · 狂热!")
            } else {
                format!("STREAK x{streak_hits} · FRENZY!")
            },
            Color::srgb(1.0, 0.74, 0.22),
            Color::srgba(1.0, 0.66, 0.18, 0.90),
        )
    } else {
        (
            if zh {
                format!("连击 x{streak_hits}")
            } else {
                format!("STREAK x{streak_hits}")
            },
            Color::srgb(0.98, 0.92, 0.74),
            Color::srgba(0.86, 0.68, 0.32, 0.80),
        )
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_sensory_hud(
    feel: Res<BattleFeel>,
    streak: Res<feel::BattleStreakState>,
    language: Res<feel::BattleLanguage>,
    stats: Res<PlayerStats>,
    mut vignette_root: Query<
        (&mut Visibility, &mut BackgroundColor, &mut BorderColor),
        (
            With<DamageVignetteOverlay>,
            Without<DamageVignetteEdge>,
            Without<ChromaticOverlayRoot>,
            Without<ChromaticEdge>,
            Without<HitStreakBadgeRoot>,
        ),
    >,
    mut vignette_edges: Query<
        &mut BackgroundColor,
        (
            With<DamageVignetteEdge>,
            Without<DamageVignetteOverlay>,
            Without<ChromaticOverlayRoot>,
            Without<ChromaticEdge>,
            Without<HitStreakBadgeRoot>,
        ),
    >,
    mut chroma_root: Query<
        (&mut Visibility, &mut BackgroundColor),
        (
            With<ChromaticOverlayRoot>,
            Without<DamageVignetteOverlay>,
            Without<DamageVignetteEdge>,
            Without<ChromaticEdge>,
            Without<HitStreakBadgeRoot>,
        ),
    >,
    mut chroma_edges: Query<
        (&ChromaticEdge, &mut Node, &mut BackgroundColor),
        (
            With<ChromaticEdge>,
            Without<DamageVignetteOverlay>,
            Without<DamageVignetteEdge>,
            Without<ChromaticOverlayRoot>,
            Without<HitStreakBadgeRoot>,
        ),
    >,
    mut streak_root: Query<
        (&mut Visibility, &mut BorderColor, &mut UiTransform),
        (
            With<HitStreakBadgeRoot>,
            Without<DamageVignetteOverlay>,
            Without<ChromaticOverlayRoot>,
        ),
    >,
    mut streak_text: Query<(&mut Text, &mut TextColor), With<HitStreakBadgeText>>,
) {
    let displayed_hp = (stats.hp + feel.pending_damage(Target::Hero)).min(stats.max_hp);
    let low_hp = feel::low_hp_ratio(displayed_hp, stats.max_hp);
    let (crimson, tint) =
        feel::damage_vignette_params(feel.damage_vignette(), low_hp, feel.clock());
    let vig_visible = crimson > 0.005;
    let tint_srgba = tint.to_srgba();
    for (mut vis, mut bg, mut border) in &mut vignette_root {
        *vis = if vig_visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        bg.0 = if vig_visible {
            Color::srgba(
                tint_srgba.red,
                tint_srgba.green,
                tint_srgba.blue,
                (crimson * 0.045).clamp(0.0, 0.06),
            )
        } else {
            Color::NONE
        };
        *border = BorderColor::all(if vig_visible {
            Color::srgba(
                tint_srgba.red,
                tint_srgba.green,
                tint_srgba.blue,
                (crimson * 0.68).clamp(0.0, 0.72),
            )
        } else {
            Color::NONE
        });
    }
    for mut edge_bg in &mut vignette_edges {
        edge_bg.0 = if vig_visible {
            Color::srgba(
                tint_srgba.red,
                tint_srgba.green,
                tint_srgba.blue,
                (crimson * 0.34).clamp(0.0, 0.38),
            )
        } else {
            Color::NONE
        };
    }

    let chroma_norm = (feel::impact_chroma_intensity(feel.chroma_pulse()) / 0.032).clamp(0.0, 1.0);
    let chroma_visible = chroma_norm > 0.005;
    for (mut vis, mut bg) in &mut chroma_root {
        *vis = if chroma_visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        bg.0 = if chroma_visible {
            Color::srgba(1.0, 0.96, 0.92, chroma_norm * 0.12)
        } else {
            Color::NONE
        };
    }
    let fringe_px = 4.0 + chroma_norm * 14.0;
    for (edge, mut node, mut bg) in &mut chroma_edges {
        node.width = Val::Px(fringe_px);
        bg.0 = if chroma_visible {
            if edge.0 {
                Color::srgba(1.0, 0.18, 0.38, chroma_norm * 0.42)
            } else {
                Color::srgba(0.14, 0.88, 1.0, chroma_norm * 0.42)
            }
        } else {
            Color::NONE
        };
    }

    let show_streak = streak.streak_hits >= 3;
    let pop = feel::streak_badge_pop_scale(streak.pop_secs);
    let (label, fg, border_color) = format_hit_streak_badge(streak.streak_hits, *language);
    for (mut vis, mut border, mut ui_tf) in &mut streak_root {
        *vis = if show_streak {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        *border = BorderColor::all(border_color);
        ui_tf.scale = Vec2::splat(pop);
    }
    if show_streak {
        for (mut text, mut color) in &mut streak_text {
            if text.0 != label {
                text.0 = label.clone();
            }
            color.0 = fg;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn battle_notice_keeps_main_result_and_key_consequence_and_bounds_lines() {
        assert_eq!(latest_message("开战\n伤害 12\n\n"), "开战\n伤害 12");
        assert_eq!(
            latest_message("造成 12 点伤害\n护罩挡下 6 点伤害\n法宝伤害 +9"),
            "造成 12 点伤害\n护罩挡下 6 点伤害"
        );
        assert_eq!(latest_message(&"字".repeat(90)).chars().count(), 67);
        assert_eq!(
            latest_message("【中毒】造成 3 点伤害\n敌人造成 10 点伤害\n护罩挡下 6 点伤害"),
            "敌人造成 10 点伤害\n护罩挡下 6 点伤害"
        );
    }

    #[test]
    fn fallback_command_text_includes_hex_and_relic_price_modifiers() {
        let mut state = super::super::tests::status_test_state(EncounterKind::Random);
        state.phase = Phase::Menu;
        state.menu_index = 2;
        let quest = QuestLog::default();
        let stats = PlayerStats::default();
        for (hex, relic, expected) in [
            (false, false, 5),
            (true, false, 7),
            (false, true, 3),
            (true, true, 5),
        ] {
            let mut run = RunState::new(&mut Rng::default());
            if hex {
                run.hexes
                    .push(crate::game::roguelike::hex::HexMark::MoonBite);
            }
            if relic {
                run.relics
                    .push(crate::game::roguelike::Relic::SpiritPendant);
            }
            let (_, text) = command_detail(&state, &quest, Some(&run), &stats);
            assert!(text.contains(&format!("消耗灵力 {expected}，")), "{text}");
        }
    }

    fn pointer_app(skill_count: usize, selected: usize) -> App {
        let mut app = App::new();
        let mut state = super::super::tests::status_test_state(EncounterKind::Random);
        state.phase = Phase::Menu;
        state.skill_menu = true;
        state.skill_cursor = selected;
        let mut run = RunState::new(&mut Rng::default());
        run.skills = vec![crate::game::roguelike::skill::SkillId::SwordGleam; skill_count];
        app.insert_resource(state)
            .insert_resource(run)
            .insert_resource(Intent::default())
            .insert_resource(SkillPage(selected / 5))
            .add_systems(Update, menu_pointer_input);
        app
    }

    #[test]
    fn hovering_return_with_exactly_five_skills_retains_visible_page() {
        let mut app = pointer_app(5, 4);
        let return_card = app
            .world_mut()
            .spawn((MenuCard(5), Interaction::Hovered))
            .id();
        app.update();
        assert_eq!(app.world().resource::<BattleState>().skill_cursor, 5);
        assert_eq!(app.world().resource::<SkillPage>().0, 0);
        assert!(!app.world().resource::<Intent>().confirm);
        // Subsequent frames must retain the page when Return remains selected.
        app.update();
        assert_eq!(app.world().resource::<SkillPage>().0, 0);
        app.world_mut().despawn(return_card);
        app.world_mut().spawn((MenuCard(2), Interaction::Hovered));
        app.update();
        assert_eq!(app.world().resource::<BattleState>().skill_cursor, 2);
    }

    #[test]
    fn hovering_return_retains_first_and_last_skill_pages() {
        for selected in [1, 6] {
            let mut app = pointer_app(7, selected);
            app.world_mut().spawn((MenuCard(5), Interaction::Hovered));
            app.update();
            assert_eq!(app.world().resource::<BattleState>().skill_cursor, 7);
            assert_eq!(app.world().resource::<SkillPage>().0, selected / 5);
            app.update();
            assert_eq!(app.world().resource::<SkillPage>().0, selected / 5);
        }
    }

    #[test]
    fn pointer_next_and_previous_reach_other_skill_pages_and_clamp() {
        let mut app = pointer_app(12, 0);
        let next = app
            .world_mut()
            .spawn((PageButton(true), Interaction::Pressed))
            .id();
        app.update();
        assert_eq!(app.world().resource::<SkillPage>().0, 1);
        assert_eq!(app.world().resource::<BattleState>().skill_cursor, 5);
        assert!(!app.world().resource::<Intent>().confirm);
        app.world_mut().despawn(next);
        let next = app
            .world_mut()
            .spawn((PageButton(true), Interaction::Pressed))
            .id();
        app.update();
        assert_eq!(app.world().resource::<SkillPage>().0, 2);
        assert_eq!(app.world().resource::<BattleState>().skill_cursor, 10);
        app.world_mut().despawn(next);
        let next = app
            .world_mut()
            .spawn((PageButton(true), Interaction::Pressed))
            .id();
        app.update();
        assert_eq!(app.world().resource::<SkillPage>().0, 2);
        app.world_mut().despawn(next);
        app.world_mut()
            .spawn((PageButton(false), Interaction::Pressed));
        app.update();
        assert_eq!(app.world().resource::<SkillPage>().0, 1);
        assert_eq!(app.world().resource::<BattleState>().skill_cursor, 5);
    }

    #[test]
    fn pressing_skill_selects_page_relative_index_and_confirms() {
        let mut app = pointer_app(7, 5);
        app.world_mut().spawn((MenuCard(1), Interaction::Pressed));
        app.update();
        assert_eq!(app.world().resource::<BattleState>().skill_cursor, 6);
        assert_eq!(app.world().resource::<SkillPage>().0, 1);
        assert!(app.world().resource::<Intent>().confirm);
    }

    #[test]
    fn pointer_ignores_unavailable_slots_and_nonmenu_combat_phase() {
        let mut app = pointer_app(7, 5);
        let missing = app
            .world_mut()
            .spawn((MenuCard(4), Interaction::Pressed))
            .id();
        app.update();
        assert_eq!(app.world().resource::<BattleState>().skill_cursor, 5);
        assert!(!app.world().resource::<Intent>().confirm);
        app.world_mut().despawn(missing);
        app.world_mut().resource_mut::<BattleState>().phase = Phase::PlayerActing;
        app.world_mut().spawn((MenuCard(1), Interaction::Pressed));
        app.world_mut()
            .spawn((PageButton(false), Interaction::Pressed));
        app.update();
        assert_eq!(app.world().resource::<BattleState>().skill_cursor, 5);
        assert_eq!(app.world().resource::<SkillPage>().0, 1);
        assert!(!app.world().resource::<Intent>().confirm);
    }

    #[test]
    fn hit_streak_badge_hides_below_three_respects_language_tiers_and_overlays_clear() {
        let mut app = App::new();
        app.insert_resource(BattleFeel::default())
            .insert_resource(feel::BattleStreakState::default())
            .insert_resource(feel::BattleLanguage::Chinese)
            .insert_resource(PlayerStats::default())
            .add_systems(Update, update_sensory_hud);

        let vig = app
            .world_mut()
            .spawn((
                DamageVignetteOverlay,
                Visibility::Visible,
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
            ))
            .id();
        let chroma = app
            .world_mut()
            .spawn((
                ChromaticOverlayRoot,
                Visibility::Visible,
                BackgroundColor(Color::NONE),
            ))
            .id();
        let badge = app
            .world_mut()
            .spawn((
                HitStreakBadgeRoot,
                Visibility::Visible,
                BorderColor::all(Color::NONE),
                UiTransform::default(),
            ))
            .id();
        let badge_text = app
            .world_mut()
            .spawn((HitStreakBadgeText, Text::new(""), TextColor(Color::WHITE)))
            .id();

        // At rest (0 hits, full HP): overlays and streak badge all hide cleanly.
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(vig).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            *app.world().get::<Visibility>(chroma).unwrap(),
            Visibility::Hidden
        );
        assert_eq!(
            *app.world().get::<Visibility>(badge).unwrap(),
            Visibility::Hidden
        );

        // 2 hits still stays hidden; 3rd hit reveals Chinese badge with overshoot pop scale.
        app.world_mut()
            .resource_mut::<feel::BattleStreakState>()
            .register_hit();
        app.world_mut()
            .resource_mut::<feel::BattleStreakState>()
            .register_hit();
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(badge).unwrap(),
            Visibility::Hidden
        );

        app.world_mut()
            .resource_mut::<feel::BattleStreakState>()
            .register_hit();
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(badge).unwrap(),
            Visibility::Visible
        );
        assert_eq!(app.world().get::<Text>(badge_text).unwrap().0, "连击 x3");
        assert!(app.world().get::<UiTransform>(badge).unwrap().scale.x > 1.2);
        let tier1_color = app.world().get::<TextColor>(badge_text).unwrap().0;

        // Switching language to English and reaching 10+ and 20+ hits updates copy & tier colors.
        *app.world_mut().resource_mut::<feel::BattleLanguage>() = feel::BattleLanguage::English;
        app.world_mut()
            .resource_mut::<feel::BattleStreakState>()
            .streak_hits = 12;
        app.update();
        assert_eq!(
            app.world().get::<Text>(badge_text).unwrap().0,
            "STREAK x12 · FRENZY!"
        );
        let tier2_color = app.world().get::<TextColor>(badge_text).unwrap().0;
        assert_ne!(tier1_color, tier2_color);

        app.world_mut()
            .resource_mut::<feel::BattleStreakState>()
            .streak_hits = 22;
        app.update();
        assert_eq!(
            app.world().get::<Text>(badge_text).unwrap().0,
            "STREAK x22 · UNSTOPPABLE!"
        );
        let tier3_color = app.world().get::<TextColor>(badge_text).unwrap().0;
        assert_ne!(tier2_color, tier3_color);

        // Low HP (< 35%) + chromatic pulse show both full-screen overlays.
        app.world_mut().resource_mut::<PlayerStats>().hp = 16;
        app.world_mut()
            .resource_mut::<BattleFeel>()
            .spike_chroma(0.025);
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(vig).unwrap(),
            Visibility::Visible
        );
        assert_eq!(
            *app.world().get::<Visibility>(chroma).unwrap(),
            Visibility::Visible
        );
    }
}
