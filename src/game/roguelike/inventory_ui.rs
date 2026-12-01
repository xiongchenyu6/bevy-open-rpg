//! Graphical 4-tab Xianxia RPG Codex (`行囊 · 修行录`) and party showcase stage.
use super::{
    CHAPTER_COUNT, Relic, RunState,
    event::RunDialogue,
    scene::{InventoryOpen, InventoryUi},
    skill,
};
use crate::game::{
    animation::{self, AnimationAssets, AnimationClip},
    core::{GameFont, Intent, PlayerStats},
    quest::Companion,
    state::AppState,
    ui as theme,
};
use bevy::prelude::*;

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct InventoryTab(pub usize);

#[derive(Component)]
pub struct Panel;

#[derive(Component)]
pub struct ShowcaseCard;

#[derive(Component)]
pub struct DesktopHint;

#[derive(Component)]
pub struct Font(pub f32);

#[derive(Component, Clone, Copy)]
pub struct TabButton(pub usize);

#[derive(Component, Clone, Copy)]
pub struct TabLabel(pub usize);

#[derive(Component, Clone, Copy)]
pub struct TabSection(pub usize);

#[derive(Component)]
pub struct CloseInventoryButton;

#[derive(Component)]
pub struct HudBagButton;

pub fn text_font(font: &GameFont, size: f32) -> impl Bundle {
    (font.text_font(size), Font(size))
}

fn relic_icon_path(relic: Relic) -> &'static str {
    let d = relic.desc();
    if d.contains("攻") || d.contains("剑") || d.contains("雷伤") || d.contains("首领伤害")
    {
        "ui/icons/atk_sword.png"
    } else if d.contains("伤害 -") || d.contains("复活") || d.contains("攻击 -") {
        "ui/icons/def_shield.png"
    } else if d.contains("钱财") {
        "ui/icons/coin.png"
    } else if d.contains("情缘") {
        "ui/icons/qingyuan.png"
    } else if d.contains("道心") {
        "ui/icons/daoxin.png"
    } else {
        "ui/icons/relic.png"
    }
}

fn companion_badge_info(c: Companion) -> (&'static str, &'static str, &'static str) {
    match c {
        Companion::Linger => (
            "npcs/ai_linger_companion.png",
            "赵灵儿",
            "灵息护心 · 回合回血",
        ),
        Companion::SwordSister => ("npcs/ai_sword_sister.png", "林月衡", "剑意追击 · 协战补剑"),
        Companion::SpiritWitch => (
            "npcs/ai_nanyao_companion.png",
            "南瑶",
            "巫鼓引灵 · 仙术减耗",
        ),
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn interact(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    inventory: Res<InventoryOpen>,
    dialogue: Res<RunDialogue>,
    mut intent: ResMut<Intent>,
    mut tab: ResMut<InventoryTab>,
    bag_buttons: Query<&Interaction, (With<HudBagButton>, Changed<Interaction>)>,
    close_buttons: Query<&Interaction, (With<CloseInventoryButton>, Changed<Interaction>)>,
    tab_buttons: Query<(&TabButton, &Interaction), Changed<Interaction>>,
    mut tab_styles: Query<(&TabButton, &mut BackgroundColor, &mut BorderColor)>,
    mut tab_labels: Query<(&TabLabel, &mut TextColor)>,
    mut sections: Query<(&TabSection, &mut Node)>,
    mut scroll_panels: Query<&mut ScrollPosition, With<crate::game::ui_scroll::ScrollPanel>>,
) {
    if !inventory.0 && !dialogue.active {
        for interaction in &bag_buttons {
            if *interaction == Interaction::Pressed {
                intent.cancel = true;
            }
        }
        return;
    }
    if !inventory.0 {
        return;
    }

    for interaction in &close_buttons {
        if *interaction == Interaction::Pressed {
            intent.cancel = true;
            return;
        }
    }

    let prev = tab.0;
    for (btn, interaction) in &tab_buttons {
        if *interaction == Interaction::Pressed {
            tab.0 = btn.0.min(3);
        }
    }

    if intent.left {
        tab.0 = (tab.0 + 3) % 4;
    } else if intent.right {
        tab.0 = (tab.0 + 1) % 4;
    } else if let Some(k) = keys.as_deref() {
        if k.just_pressed(KeyCode::Digit1) {
            tab.0 = 0;
        } else if k.just_pressed(KeyCode::Digit2) {
            tab.0 = 1;
        } else if k.just_pressed(KeyCode::Digit3) {
            tab.0 = 2;
        } else if k.just_pressed(KeyCode::Digit4) {
            tab.0 = 3;
        }
    }
    intent.left = false;
    intent.right = false;

    if tab.0 != prev {
        for mut pos in &mut scroll_panels {
            pos.y = 0.0;
        }
    }

    for (btn, mut bg, mut border) in &mut tab_styles {
        let active = btn.0 == tab.0;
        bg.0 = if active {
            theme::CARD_ACTIVE
        } else {
            theme::CARD_BG
        };
        *border = BorderColor::all(if active {
            theme::GOLD
        } else {
            theme::EDGE_SUBTLE
        });
    }
    for (lbl, mut color) in &mut tab_labels {
        color.0 = if lbl.0 == tab.0 {
            theme::GOLD_BRIGHT
        } else {
            theme::MUTED
        };
    }
    for (sec, mut node) in &mut sections {
        node.display = if sec.0 == tab.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
}

#[allow(clippy::type_complexity)]
pub fn layout(
    cameras: Query<&Camera, With<Camera2d>>,
    scale: Res<UiScale>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<Panel>>,
        Query<&mut Node, With<ShowcaseCard>>,
    )>,
    mut hints: Query<&mut Visibility, With<DesktopHint>>,
    mut fonts: Query<(&Font, &mut TextFont), With<Text>>,
) {
    let Some(size) = cameras.iter().find_map(Camera::logical_viewport_size) else {
        return;
    };
    let compact = size.x <= 900.0;
    let portrait = size.y > size.x;
    for mut hint in &mut hints {
        *hint = if compact {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    for (base, mut font) in &mut fonts {
        font.font_size = if compact {
            base.0.clamp(13.0, 21.0) / scale.0.max(0.1)
        } else {
            base.0
        }
        .into();
    }
    for mut showcase in &mut nodes.p1() {
        showcase.display = if compact || portrait {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut node in &mut nodes.p0() {
        node.left = if compact && portrait {
            Val::Percent(4.0)
        } else {
            Val::Auto
        };
        node.right = Val::Percent(if compact && portrait {
            4.0
        } else if compact {
            6.0
        } else {
            4.5
        });
        node.width = if compact && portrait {
            Val::Auto
        } else {
            Val::Percent(if compact { 64.0 } else { 52.0 })
        };
        node.bottom = Val::Percent(if compact && !portrait {
            16.0
        } else if compact {
            10.0
        } else {
            8.0
        });
    }
}

fn spawn_vital_row(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    font: &GameFont,
    icon: &'static str,
    title: &'static str,
    cur: i32,
    max: i32,
    fill_color: Color,
) {
    let pct = (cur.max(0) as f32 / max.max(1) as f32 * 100.0).clamp(0.0, 100.0);
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                ImageNode::new(assets.load(icon)),
                Node {
                    width: Val::Px(22.0),
                    height: Val::Px(22.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            row.spawn((
                Text::new(title),
                text_font(font, 15.5),
                TextColor(theme::TEXT),
                Node {
                    width: Val::Px(38.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            row.spawn(theme::bar_track(Val::Percent(100.0), 12.0))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            width: Val::Percent(pct),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(Val::Px(99.0)),
                            ..default()
                        },
                        BackgroundColor(fill_color),
                    ));
                });
            row.spawn((
                Text::new(format!("{}/{}", cur.max(0), max)),
                text_font(font, 15.5),
                TextColor(theme::GOLD_BRIGHT),
                Node {
                    width: Val::Px(68.0),
                    justify_content: JustifyContent::FlexEnd,
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        });
}

fn spawn_stat_card(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    font: &GameFont,
    icon: &'static str,
    label: &'static str,
    value: String,
    accent: Color,
) {
    parent
        .spawn(theme::card_box(
            Node {
                width: Val::Percent(48.5),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(9.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            theme::CARD_BG,
            theme::EDGE_SUBTLE,
        ))
        .with_children(|card| {
            card.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    ImageNode::new(assets.load(icon)),
                    Node {
                        width: Val::Px(26.0),
                        height: Val::Px(26.0),
                        ..default()
                    },
                ));
                left.spawn((
                    Text::new(label),
                    text_font(font, 15.0),
                    TextColor(theme::MUTED),
                ));
            });
            card.spawn((Text::new(value), text_font(font, 19.0), TextColor(accent)));
        });
}

#[allow(clippy::too_many_arguments)]
fn spawn_affinity_track(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    font: &GameFont,
    icon: &'static str,
    title: &'static str,
    points: i32,
    accent: Color,
    tier4_desc: &'static str,
    tier7_desc: &'static str,
) {
    parent
        .spawn(theme::card_box(
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
            theme::CARD_BG,
            theme::EDGE_SUBTLE,
        ))
        .with_children(|card| {
            card.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        ImageNode::new(assets.load(icon)),
                        Node {
                            width: Val::Px(24.0),
                            height: Val::Px(24.0),
                            ..default()
                        },
                    ));
                    left.spawn((Text::new(title), text_font(font, 16.5), TextColor(accent)));
                });

                // 7 visual pip segments
                hdr.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|pips| {
                    for step in 0..7 {
                        let lit = points > step;
                        pips.spawn((
                            Node {
                                width: Val::Px(if step == 3 || step == 6 { 22.0 } else { 16.0 }),
                                height: Val::Px(9.0),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(if lit {
                                accent
                            } else {
                                Color::srgba(0.04, 0.06, 0.08, 0.9)
                            }),
                            BorderColor::all(if lit {
                                theme::GOLD_BRIGHT
                            } else {
                                theme::EDGE_SUBTLE
                            }),
                        ));
                    }
                    pips.spawn((
                        Text::new(format!(" {points}")),
                        text_font(font, 15.0),
                        TextColor(accent),
                    ));
                });
            });

            // Milestone unlock pills
            card.spawn(Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|row| {
                for (need, desc) in [(4, tier4_desc), (7, tier7_desc)] {
                    let unlocked = points >= need;
                    row.spawn(theme::pill_box(
                        9.0,
                        3.0,
                        if unlocked {
                            Color::srgba(0.14, 0.22, 0.18, 0.95)
                        } else {
                            Color::srgba(0.04, 0.06, 0.08, 0.85)
                        },
                        if unlocked { accent } else { theme::EDGE_SUBTLE },
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            Text::new(format!(
                                "{} {}阶 · {}",
                                if unlocked { "◆" } else { "◇" },
                                need,
                                desc
                            )),
                            text_font(font, 13.0),
                            TextColor(if unlocked { accent } else { theme::MUTED }),
                        ));
                    });
                }
            });
        });
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_codex(
    commands: &mut Commands,
    assets: &AssetServer,
    anims: &AnimationAssets,
    font: &GameFont,
    stats: &PlayerStats,
    run: &RunState,
    task_status: String,
    cam: Vec3,
    active_tab: usize,
) {
    let tab_idx = active_tab.min(3);

    // 1. World-space deep midnight backdrop + Astral Moon-Wheel Stage + Hero & Party Companions
    commands.spawn((
        InventoryUi,
        Sprite::from_color(
            Color::srgba(0.012, 0.024, 0.042, 0.96),
            Vec2::new(2600.0, 1500.0),
        ),
        Transform::from_xyz(cam.x, cam.y, 40.0),
        DespawnOnExit(AppState::RunScene),
    ));

    let stage_x = cam.x - 245.0;
    let stage_y = cam.y + 38.0;
    commands.spawn((
        InventoryUi,
        Sprite {
            image: assets.load("ui/char_stage_halo.png"),
            custom_size: Some(Vec2::splat(340.0)),
            ..default()
        },
        Transform::from_xyz(stage_x, stage_y, 44.0),
        DespawnOnExit(AppState::RunScene),
    ));

    let party = run.party_companions();
    let companion_offsets = [(-92.0, -8.0, 48.5), (92.0, -8.0, 48.6), (0.0, 26.0, 47.8)];
    for (slot, companion) in party.iter().copied().enumerate() {
        let (dx, dy, z) = companion_offsets[slot.min(2)];
        let ent = animation::spawn_animated_sprite(
            commands,
            anims,
            AnimationClip::CompanionIdle(companion),
            Vec3::new(stage_x + dx, stage_y + dy, z),
            Vec2::splat(176.0),
            AppState::RunScene,
        );
        commands.entity(ent).insert(InventoryUi);
    }

    let doll = animation::spawn_animated_sprite(
        commands,
        anims,
        AnimationClip::HeroIdle,
        Vec3::new(stage_x, stage_y - 4.0, 50.0),
        Vec2::splat(228.0),
        AppState::RunScene,
    );
    commands.entity(doll).insert(InventoryUi);

    // 2. Left-Bottom Party & 7-Chapter Seal Showcase Card
    commands
        .spawn((
            InventoryUi,
            ShowcaseCard,
            DespawnOnExit(AppState::RunScene),
            theme::panel(Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(4.5),
                bottom: Val::Percent(8.0),
                width: Val::Percent(36.5),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            }),
            GlobalZIndex(80),
        ))
        .with_children(|left| {
            // Hero identity row
            left.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|id| {
                    id.spawn((
                        ImageNode::new(assets.load("npcs/ai_hero.png")),
                        Node {
                            width: Val::Px(40.0),
                            height: Val::Px(40.0),
                            ..default()
                        },
                    ));
                    id.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|txt| {
                        txt.spawn((
                            Text::new(stats.name.clone()),
                            text_font(font, 20.0),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                        txt.spawn((
                            Text::new("余杭剑侠 · 执剑问心"),
                            text_font(font, 12.5),
                            TextColor(theme::MUTED),
                        ));
                    });
                });

                let camp_text = run
                    .active_camp_tactic
                    .map(|t| format!("营策 · {}", t.name()))
                    .unwrap_or_else(|| "营策 · 待整备".into());
                row.spawn(theme::pill_box(
                    10.0,
                    3.5,
                    if run.active_camp_tactic.is_some() {
                        Color::srgba(0.10, 0.26, 0.22, 0.95)
                    } else {
                        theme::CARD_BG
                    },
                    if run.active_camp_tactic.is_some() {
                        theme::JADE
                    } else {
                        theme::EDGE_SUBTLE
                    },
                ))
                .with_children(|pill| {
                    pill.spawn((
                        Text::new(camp_text),
                        text_font(font, 13.0),
                        TextColor(if run.active_camp_tactic.is_some() {
                            theme::JADE
                        } else {
                            theme::MUTED
                        }),
                    ));
                });
            });

            left.spawn(theme::divider());

            // Companion roster chips
            left.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|roster| {
                if party.is_empty() {
                    roster.spawn((
                        Text::new("同行伙伴：暂未结伴（推进主线「缘」节点结识同伴协战）"),
                        text_font(font, 13.5),
                        TextColor(theme::MUTED),
                    ));
                } else {
                    for c in party {
                        let (portrait, name, role) = companion_badge_info(*c);
                        roster
                            .spawn(theme::card_box(
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    ..default()
                                },
                                theme::CARD_BG,
                                theme::EDGE_SUBTLE,
                            ))
                            .with_children(|crow| {
                                crow.spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(8.0),
                                    ..default()
                                })
                                .with_children(|cl| {
                                    cl.spawn((
                                        ImageNode::new(assets.load(portrait)),
                                        Node {
                                            width: Val::Px(26.0),
                                            height: Val::Px(26.0),
                                            ..default()
                                        },
                                    ));
                                    cl.spawn((
                                        Text::new(name),
                                        text_font(font, 15.0),
                                        TextColor(theme::TEXT),
                                    ));
                                });
                                crow.spawn((
                                    Text::new(role),
                                    text_font(font, 13.0),
                                    TextColor(theme::JADE),
                                ));
                            });
                    }
                }
            });

            // 7-Chapter Cinnabar Seal Rack
            left.spawn(Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                margin: UiRect::top(Val::Px(2.0)),
                ..default()
            })
            .with_children(|seals| {
                seals.spawn((
                    Text::new("七卷章印"),
                    text_font(font, 13.5),
                    TextColor(theme::GOLD),
                ));
                seals
                    .spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(5.0),
                        ..default()
                    })
                    .with_children(|rack| {
                        let numerals = ["一", "二", "三", "四", "五", "六", "终"];
                        for (idx, num) in numerals.iter().enumerate().take(CHAPTER_COUNT) {
                            let earned = run.chapter_seals.contains(&idx);
                            rack.spawn(theme::card_box(
                                Node {
                                    width: Val::Px(28.0),
                                    height: Val::Px(28.0),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                if earned {
                                    Color::srgba(0.42, 0.12, 0.12, 0.96)
                                } else {
                                    Color::srgba(0.05, 0.07, 0.09, 0.85)
                                },
                                if earned {
                                    theme::GOLD_BRIGHT
                                } else {
                                    theme::EDGE_SUBTLE
                                },
                            ))
                            .with_children(|cell| {
                                cell.spawn((
                                    Text::new(*num),
                                    text_font(font, 13.0),
                                    TextColor(if earned {
                                        theme::GOLD_BRIGHT
                                    } else {
                                        theme::MUTED
                                    }),
                                ));
                            });
                        }
                    });
            });
        });

    // 3. Right 4-Tab Graphical RPG Codex Panel
    commands
        .spawn((
            InventoryUi,
            Panel,
            DespawnOnExit(AppState::RunScene),
            theme::panel(Node {
                position_type: PositionType::Absolute,
                right: Val::Percent(4.5),
                top: Val::Percent(6.0),
                bottom: Val::Percent(8.0),
                width: Val::Percent(52.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                padding: UiRect::new(Val::Px(24.0), Val::Px(24.0), Val::Px(20.0), Val::Px(18.0)),
                ..default()
            }),
            GlobalZIndex(80),
        ))
        .with_children(|right| {
            // Top Title + Close Button Row
            right
                .spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    })
                    .with_children(|tl| {
                        tl.spawn((
                            ImageNode::new(assets.load("ui/icons/bag.png")),
                            Node {
                                width: Val::Px(30.0),
                                height: Val::Px(30.0),
                                ..default()
                            },
                        ));
                        tl.spawn((
                            Text::new("行囊 · 修行录"),
                            text_font(font, 26.0),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                    });

                    hdr.spawn((
                        Button,
                        CloseInventoryButton,
                        theme::card_box(
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            theme::CARD_BG,
                            theme::EDGE,
                        ),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new("× 关闭"),
                            text_font(font, 14.5),
                            TextColor(theme::TEXT),
                        ));
                    });
                });

            // Clickable 4-Tab Navigation Bar
            let tab_titles = [
                "1 修行总览".to_string(),
                format!("2 仙术 ({}/{})", run.skills.len(), skill::SKILL_COUNT),
                format!("3 法宝·妖纹 ({})", run.relics.len() + run.hexes.len()),
                format!("4 缘忆 ({})", run.narrative_log.len()),
            ];
            right
                .spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|bar| {
                    for (idx, label) in tab_titles.iter().enumerate() {
                        let active = idx == tab_idx;
                        bar.spawn((
                            Button,
                            TabButton(idx),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(8.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.5)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BackgroundColor(if active {
                                theme::CARD_ACTIVE
                            } else {
                                theme::CARD_BG
                            }),
                            BorderColor::all(if active {
                                theme::GOLD
                            } else {
                                theme::EDGE_SUBTLE
                            }),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                TabLabel(idx),
                                Text::new(label.clone()),
                                text_font(font, 14.5),
                                TextColor(if active {
                                    theme::GOLD_BRIGHT
                                } else {
                                    theme::MUTED
                                }),
                            ));
                        });
                    }
                });

            right.spawn(theme::divider());

            // Scrollable Tab Viewport
            right
                .spawn((
                    crate::game::ui_scroll::ScrollPanel,
                    ScrollPosition::default(),
                    Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        overflow: Overflow::scroll_y(),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                ))
                .with_children(|scroll| {
                    // ==================== TAB 0: 修行总览 ====================
                    scroll
                        .spawn((
                            TabSection(0),
                            Node {
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(7.5),
                                padding: UiRect::bottom(Val::Px(12.0)),
                                display: if tab_idx == 0 {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                ..default()
                            },
                        ))
                        .with_children(|sec| {
                            // Current Chapter & Objective Banner Card
                            sec.spawn(theme::card_box(
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(4.0),
                                    border: UiRect::new(
                                        Val::Px(3.5),
                                        Val::Px(1.0),
                                        Val::Px(1.0),
                                        Val::Px(1.0),
                                    ),
                                    ..default()
                                },
                                theme::CARD_BG,
                                theme::GOLD,
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(format!(
                                        "{} · {}（第 {}/{} 幕）",
                                        run.chapter_def().title,
                                        run.journey_beat().place,
                                        run.stage + 1,
                                        run.stage_count()
                                    )),
                                    text_font(font, 16.5),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                                b.spawn((
                                    Text::new(run.journey_beat().objective),
                                    text_font(font, 14.5),
                                    TextColor(theme::TEXT),
                                ));
                                b.spawn((
                                    Text::new(task_status.clone()),
                                    text_font(font, 13.0),
                                    TextColor(theme::JADE),
                                ));
                            });

                            // HP & MP Graphical Bars Card
                            sec.spawn(theme::card_box(
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(9.0),
                                    ..default()
                                },
                                theme::CARD_BG,
                                theme::EDGE_SUBTLE,
                            ))
                            .with_children(|vitals| {
                                spawn_vital_row(
                                    vitals,
                                    assets,
                                    font,
                                    "ui/icons/health.png",
                                    "气血",
                                    stats.hp,
                                    stats.max_hp,
                                    theme::HEALTH,
                                );
                                spawn_vital_row(
                                    vitals,
                                    assets,
                                    font,
                                    "ui/icons/spirit.png",
                                    "灵力",
                                    stats.mp,
                                    stats.max_mp,
                                    theme::SPIRIT,
                                );
                            });

                            // 2x2 Graphical Stat Grid
                            sec.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_wrap: FlexWrap::Wrap,
                                justify_content: JustifyContent::SpaceBetween,
                                row_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|grid| {
                                spawn_stat_card(
                                    grid,
                                    assets,
                                    font,
                                    "ui/icons/atk_sword.png",
                                    "剑术攻击",
                                    format!("{}", stats.atk),
                                    Color::srgb(0.98, 0.72, 0.62),
                                );
                                spawn_stat_card(
                                    grid,
                                    assets,
                                    font,
                                    "ui/icons/def_shield.png",
                                    "护体防御",
                                    format!("{}", stats.def),
                                    theme::JADE,
                                );
                                spawn_stat_card(
                                    grid,
                                    assets,
                                    font,
                                    "ui/icons/item.png",
                                    "随身灵药",
                                    format!("×{}", stats.potions),
                                    Color::srgb(0.68, 0.94, 0.76),
                                );
                                spawn_stat_card(
                                    grid,
                                    assets,
                                    font,
                                    "ui/icons/coin.png",
                                    "盘缠铜钱",
                                    format!("{} 文", stats.gold),
                                    theme::GOLD_BRIGHT,
                                );
                            });

                            // DaoXin & QingYuan 7-Pip Milestone Cards
                            spawn_affinity_track(
                                sec,
                                assets,
                                font,
                                "ui/icons/daoxin.png",
                                "道心修为",
                                run.daoxin,
                                theme::GOLD_BRIGHT,
                                "绝技威力 +30%",
                                "御守减伤 85% · 回灵+",
                            );
                            spawn_affinity_track(
                                sec,
                                assets,
                                font,
                                "ui/icons/qingyuan.png",
                                "红尘情缘",
                                run.qingyuan,
                                Color::srgb(0.96, 0.68, 0.80),
                                "敌回合后灵息回血",
                                "开战凝成灵息护罩",
                            );
                        });

                    // ==================== TAB 1: 仙术秘卷 ====================
                    scroll
                        .spawn((
                            TabSection(1),
                            Node {
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::bottom(Val::Px(18.0)),
                                display: if tab_idx == 1 {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                ..default()
                            },
                        ))
                        .with_children(|sec| {
                            if run.skills.is_empty() {
                                sec.spawn((
                                    Text::new("尚未拓印仙术秘卷。奇遇与战后择宝皆可习得新式。"),
                                    text_font(font, 15.5),
                                    TextColor(theme::MUTED),
                                ));
                            } else {
                                let mut sorted = run.skills.clone();
                                sorted.sort_by_key(|id| std::cmp::Reverse(skill::skill(*id).grade));
                                for id in sorted {
                                    let def = skill::skill(id);
                                    let grade_col = def.grade.color();
                                    let cost = crate::game::battle::skill_cost(id, run);
                                    sec.spawn(theme::card_box(
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(12.0),
                                            border: UiRect::all(Val::Px(1.5)),
                                            ..default()
                                        },
                                        theme::CARD_BG,
                                        grade_col.with_alpha(0.65),
                                    ))
                                    .with_children(|card| {
                                        card.spawn((
                                            ImageNode::new(assets.load(theme::element_icon_path(
                                                def.element,
                                            ))),
                                            Node {
                                                width: Val::Px(42.0),
                                                height: Val::Px(42.0),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                        ));
                                        card.spawn(Node {
                                            flex_direction: FlexDirection::Column,
                                            flex_grow: 1.0,
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        })
                                        .with_children(|body| {
                                            body.spawn(Node {
                                                width: Val::Percent(100.0),
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            })
                                            .with_children(|top| {
                                                top.spawn(Node {
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(8.0),
                                                    ..default()
                                                })
                                                .with_children(|tl| {
                                                    tl.spawn(theme::pill_box(
                                                        8.0,
                                                        2.0,
                                                        Color::srgba(0.06, 0.09, 0.12, 0.95),
                                                        grade_col,
                                                    ))
                                                    .with_children(|p| {
                                                        p.spawn((
                                                            Text::new(def.grade.name()),
                                                            text_font(font, 12.5),
                                                            TextColor(grade_col),
                                                        ));
                                                    });
                                                    tl.spawn((
                                                        Text::new(format!("「{}」", def.name())),
                                                        text_font(font, 17.5),
                                                        TextColor(grade_col),
                                                    ));
                                                });

                                                top.spawn(theme::pill_box(
                                                    9.0,
                                                    2.5,
                                                    Color::srgba(0.06, 0.18, 0.24, 0.95),
                                                    theme::SPIRIT,
                                                ))
                                                .with_children(|mp| {
                                                    mp.spawn((
                                                        ImageNode::new(
                                                            assets.load("ui/icons/spirit.png"),
                                                        ),
                                                        Node {
                                                            width: Val::Px(14.0),
                                                            height: Val::Px(14.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    mp.spawn((
                                                        Text::new(format!("灵 {cost}")),
                                                        text_font(font, 13.0),
                                                        TextColor(Color::srgb(0.68, 0.92, 1.0)),
                                                    ));
                                                });
                                            });

                                            body.spawn((
                                                Text::new(def.desc()),
                                                text_font(font, 14.5),
                                                TextColor(theme::TEXT),
                                            ));
                                        });
                                    });
                                }
                            }
                        });

                    // ==================== TAB 2: 法宝 · 妖纹 ====================
                    scroll
                        .spawn((
                            TabSection(2),
                            Node {
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::bottom(Val::Px(18.0)),
                                display: if tab_idx == 2 {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                ..default()
                            },
                        ))
                        .with_children(|sec| {
                            sec.spawn((
                                Text::new(format!("随身法宝（{} 件）", run.relics.len())),
                                text_font(font, 17.0),
                                TextColor(theme::GOLD_BRIGHT),
                            ));
                            if run.relics.is_empty() {
                                sec.spawn(theme::card_box(
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                    theme::CARD_BG,
                                    theme::EDGE_SUBTLE,
                                ))
                                .with_children(|empty| {
                                    empty.spawn((
                                        ImageNode::new(assets.load("ui/icons/relic.png")),
                                        Node {
                                            width: Val::Px(32.0),
                                            height: Val::Px(32.0),
                                            ..default()
                                        },
                                    ));
                                    empty.spawn((
                                        Text::new("囊中尚无法宝 · 击败精英/首领或探索宝箱即可获赐仙家奇珍"),
                                        text_font(font, 14.5),
                                        TextColor(theme::MUTED),
                                    ));
                                });
                            } else {
                                let mut sorted = run.relics.clone();
                                sorted.sort_by_key(|r| std::cmp::Reverse(r.grade()));
                                for r in sorted {
                                    let gcol = r.grade().color();
                                    sec.spawn(theme::card_box(
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(12.0),
                                            border: UiRect::all(Val::Px(1.5)),
                                            ..default()
                                        },
                                        theme::CARD_BG,
                                        gcol.with_alpha(0.62),
                                    ))
                                    .with_children(|card| {
                                        card.spawn((
                                            ImageNode::new(assets.load(relic_icon_path(r))),
                                            Node {
                                                width: Val::Px(38.0),
                                                height: Val::Px(38.0),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                        ));
                                        card.spawn(Node {
                                            flex_direction: FlexDirection::Column,
                                            flex_grow: 1.0,
                                            row_gap: Val::Px(3.0),
                                            ..default()
                                        })
                                        .with_children(|body| {
                                            body.spawn(Node {
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                ..default()
                                            })
                                            .with_children(|top| {
                                                top.spawn(theme::pill_box(
                                                    8.0,
                                                    2.0,
                                                    Color::srgba(0.06, 0.09, 0.12, 0.95),
                                                    gcol,
                                                ))
                                                .with_children(|p| {
                                                    p.spawn((
                                                        Text::new(r.grade().name()),
                                                        text_font(font, 12.5),
                                                        TextColor(gcol),
                                                    ));
                                                });
                                                top.spawn((
                                                    Text::new(r.name()),
                                                    text_font(font, 17.0),
                                                    TextColor(gcol),
                                                ));
                                            });
                                            body.spawn((
                                                Text::new(r.desc()),
                                                text_font(font, 14.5),
                                                TextColor(theme::TEXT),
                                            ));
                                        });
                                    });
                                }
                            }

                            sec.spawn((
                                Text::new(format!("命途妖纹（{} 枚）", run.hexes.len())),
                                text_font(font, 17.0),
                                TextColor(theme::VIOLET),
                                Node {
                                    margin: UiRect::top(Val::Px(6.0)),
                                    ..default()
                                },
                            ));
                            if run.hexes.is_empty() {
                                sec.spawn(theme::card_box(
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                    theme::CARD_BG,
                                    theme::EDGE_SUBTLE,
                                ))
                                .with_children(|empty| {
                                    empty.spawn((
                                        ImageNode::new(assets.load("ui/icons/hex.png")),
                                        Node {
                                            width: Val::Px(30.0),
                                            height: Val::Px(30.0),
                                            ..default()
                                        },
                                    ));
                                    empty.spawn((
                                        Text::new("尚未沾染妖纹 · 妖纹兼具霸道增益与代价，可塑独特流派"),
                                        text_font(font, 14.5),
                                        TextColor(theme::MUTED),
                                    ));
                                });
                            } else {
                                let mut sorted = run.hexes.clone();
                                sorted.sort_by_key(|h| std::cmp::Reverse(h.grade()));
                                for h in sorted {
                                    let hcol = h.grade().color();
                                    sec.spawn(theme::card_box(
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(12.0),
                                            border: UiRect::all(Val::Px(1.5)),
                                            ..default()
                                        },
                                        Color::srgba(0.08, 0.05, 0.12, 0.94),
                                        theme::VIOLET.with_alpha(0.62),
                                    ))
                                    .with_children(|card| {
                                        card.spawn((
                                            ImageNode::new(assets.load("ui/icons/hex.png")),
                                            Node {
                                                width: Val::Px(38.0),
                                                height: Val::Px(38.0),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                        ));
                                        card.spawn(Node {
                                            flex_direction: FlexDirection::Column,
                                            flex_grow: 1.0,
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        })
                                        .with_children(|body| {
                                            body.spawn(Node {
                                                align_items: AlignItems::Center,
                                                column_gap: Val::Px(8.0),
                                                ..default()
                                            })
                                            .with_children(|top| {
                                                top.spawn(theme::pill_box(
                                                    8.0,
                                                    2.0,
                                                    Color::srgba(0.14, 0.08, 0.22, 0.95),
                                                    hcol,
                                                ))
                                                .with_children(|p| {
                                                    p.spawn((
                                                        Text::new(h.grade().name()),
                                                        text_font(font, 12.5),
                                                        TextColor(hcol),
                                                    ));
                                                });
                                                top.spawn((
                                                    Text::new(h.name()),
                                                    text_font(font, 17.0),
                                                    TextColor(theme::VIOLET),
                                                ));
                                            });
                                            body.spawn((
                                                Text::new(h.desc().replace(" ◇", "   ◇")),
                                                text_font(font, 14.5),
                                                TextColor(theme::TEXT),
                                            ));
                                        });
                                    });
                                }
                            }
                        });

                    // ==================== TAB 3: 缘忆 · 行纪 ====================
                    scroll
                        .spawn((
                            TabSection(3),
                            Node {
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
                                padding: UiRect::bottom(Val::Px(18.0)),
                                display: if tab_idx == 3 {
                                    Display::Flex
                                } else {
                                    Display::None
                                },
                                ..default()
                            },
                        ))
                        .with_children(|sec| {
                            // Summary Ledger Strip
                            sec.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_wrap: FlexWrap::Wrap,
                                justify_content: JustifyContent::SpaceBetween,
                                row_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|grid| {
                                spawn_stat_card(
                                    grid,
                                    assets,
                                    font,
                                    "ui/icons/attack.png",
                                    "已胜战局",
                                    format!("{} 场", run.fights_won),
                                    theme::GOLD_BRIGHT,
                                );
                                spawn_stat_card(
                                    grid,
                                    assets,
                                    font,
                                    "ui/icons/elem_light.png",
                                    "破除机关",
                                    format!("{} 处", run.route_puzzles_solved),
                                    theme::JADE,
                                );
                                spawn_stat_card(
                                    grid,
                                    assets,
                                    font,
                                    "ui/icons/story.png",
                                    "路途照应",
                                    format!("{} 次", run.route_contacts_helped),
                                    Color::srgb(0.68, 0.88, 1.0),
                                );
                                spawn_stat_card(
                                    grid,
                                    assets,
                                    font,
                                    "ui/icons/seal.png",
                                    "此世历时",
                                    run.play_time_summary(),
                                    theme::TEXT,
                                );
                            });

                            sec.spawn((
                                Text::new(run.chapter_vow_archive_summary()),
                                text_font(font, 14.0),
                                TextColor(theme::VIOLET),
                            ));

                            sec.spawn((
                                Text::new("缘事簿 · 此世抉择与因果"),
                                text_font(font, 17.0),
                                TextColor(theme::GOLD_BRIGHT),
                                Node {
                                    margin: UiRect::top(Val::Px(4.0)),
                                    ..default()
                                },
                            ));

                            if run.narrative_log.is_empty() {
                                sec.spawn((
                                    Text::new("此世尚未落笔抉择，踏访「缘」与「遇」节点即可织就因果。"),
                                    text_font(font, 14.5),
                                    TextColor(theme::MUTED),
                                ));
                            } else {
                                for rec in run.narrative_log.iter().rev() {
                                    let clean_receipt = rec
                                        .receipt
                                        .replace("【实得回礼】", "回礼：")
                                        .replace("【已付代价】", "代价：");
                                    sec.spawn(theme::card_box(
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        },
                                        theme::CARD_BG,
                                        theme::EDGE_SUBTLE,
                                    ))
                                    .with_children(|card| {
                                        card.spawn(Node {
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(8.0),
                                            ..default()
                                        })
                                        .with_children(|hdr| {
                                            hdr.spawn(theme::pill_box(
                                                8.0,
                                                2.0,
                                                Color::srgba(0.14, 0.18, 0.22, 0.95),
                                                theme::GOLD,
                                            ))
                                            .with_children(|p| {
                                                p.spawn((
                                                    Text::new(format!("第{}卷", rec.chapter + 1)),
                                                    text_font(font, 12.0),
                                                    TextColor(theme::GOLD),
                                                ));
                                            });
                                            hdr.spawn((
                                                Text::new(rec.title.clone()),
                                                text_font(font, 16.0),
                                                TextColor(theme::GOLD_BRIGHT),
                                            ));
                                        });
                                        card.spawn((
                                            Text::new(format!("◆ 抉择：{}", rec.choice)),
                                            text_font(font, 14.5),
                                            TextColor(theme::TEXT),
                                        ));
                                        if !clean_receipt.trim().is_empty() {
                                            card.spawn((
                                                Text::new(clean_receipt),
                                                text_font(font, 13.5),
                                                TextColor(theme::JADE),
                                            ));
                                        }
                                    });
                                }
                            }
                        });
                });
        });

    // 4. Bottom hint strip
    commands.spawn((
        InventoryUi,
        DespawnOnExit(AppState::RunScene),
        DesktopHint,
        Text::new("← → / 1-4 切换页签 · ↑ ↓ / 滚轮翻阅 · 点击页签或 Esc 关闭"),
        text_font(font, 13.5),
        TextColor(theme::MUTED),
        theme::panel(Node {
            position_type: PositionType::Absolute,
            right: Val::Percent(4.5),
            bottom: Val::Percent(2.2),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
            ..default()
        }),
        GlobalZIndex(81),
    ));
}
