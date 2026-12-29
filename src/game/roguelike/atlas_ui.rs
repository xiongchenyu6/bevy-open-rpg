//! Live Overworld Xuanji Minimap (`灵识罗盘`) and Interactive 7-Chapter World Atlas (`山河舆图 · 七卷行迹`).
use super::{
    CHAPTER_COUNT, CHAPTERS, JOURNEY_ROUTE_STAGES, RunState,
    event::RunDialogue,
    inventory_ui::{InventoryOpen, InventoryTab},
    scene::RunSceneState,
};
use crate::game::{
    core::{GameFont, Intent},
    state::AppState,
    ui as theme,
    world::painting::Scenery,
};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct AtlasOpen(pub bool);

#[derive(Component)]
pub struct AtlasUi;

#[derive(Component)]
pub struct HudMinimapButton;

#[derive(Component, Clone, Copy)]
pub struct HudQuickTabButton(pub usize);

#[derive(Component)]
pub struct CloseAtlasButton;

pub fn cleanup_atlas_on_enter(
    mut atlas: ResMut<AtlasOpen>,
    existing: Query<Entity, With<AtlasUi>>,
    mut commands: Commands,
) {
    atlas.0 = false;
    for e in &existing {
        commands.entity(e).despawn();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn interact(
    mut commands: Commands,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    assets: Res<AssetServer>,
    font: Res<GameFont>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    scenery: Option<Res<Scenery>>,
    inventory: Res<InventoryOpen>,
    dialogue: Res<RunDialogue>,
    mut atlas: ResMut<AtlasOpen>,
    mut tab: ResMut<InventoryTab>,
    mut intent: ResMut<Intent>,
    minimap_btns: Query<&Interaction, (With<HudMinimapButton>, Changed<Interaction>)>,
    quick_tab_btns: Query<(&HudQuickTabButton, &Interaction), Changed<Interaction>>,
    close_btns: Query<&Interaction, (With<CloseAtlasButton>, Changed<Interaction>)>,
    existing_ui: Query<Entity, With<AtlasUi>>,
) {
    let (Some(run), Some(scene)) = (run, scene) else {
        return;
    };

    // Quick-Dock Tab Buttons (`[命盘]`, `[仙术]`, `[行囊]`) open Inventory directly to that tab!
    if !inventory.0 && !dialogue.active && !atlas.0 {
        for (qbtn, interaction) in &quick_tab_btns {
            if *interaction == Interaction::Pressed {
                tab.0 = qbtn.0.min(3);
                intent.cancel = true;
                return;
            }
        }
    }

    if atlas.0 {
        if existing_ui.is_empty() {
            let map_handle = scenery
                .as_ref()
                .map(|s| s.picture.clone())
                .unwrap_or_default();
            spawn_atlas_modal(&mut commands, &assets, &font, &run, &scene, map_handle);
        }
        let close_clicked = close_btns.iter().any(|i| *i == Interaction::Pressed);
        let key_m = keys
            .as_deref()
            .is_some_and(|k| k.just_pressed(KeyCode::KeyM));
        if close_clicked || key_m || intent.cancel {
            atlas.0 = false;
            intent.cancel = false;
            for e in &existing_ui {
                commands.entity(e).despawn();
            }
        } else {
            // Swallow movement/confirm while Atlas is open
            intent.clear();
        }
        return;
    }

    if inventory.0 || dialogue.active {
        return;
    }

    let open_clicked = minimap_btns.iter().any(|i| *i == Interaction::Pressed);
    let key_m = keys
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyM));
    if !open_clicked && !key_m {
        return;
    }

    atlas.0 = true;
    intent.clear();
    let map_handle = scenery
        .as_ref()
        .map(|s| s.picture.clone())
        .unwrap_or_default();
    spawn_atlas_modal(&mut commands, &assets, &font, &run, &scene, map_handle);
}

fn spawn_legend_chip(
    parent: &mut ChildSpawnerCommands,
    font: &GameFont,
    swatch: Color,
    label: &'static str,
) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(5.0),
            ..default()
        })
        .with_children(|c| {
            c.spawn((
                Node {
                    width: Val::Px(10.0),
                    height: Val::Px(10.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(swatch),
                BorderColor::all(theme::GOLD_BRIGHT),
            ));
            c.spawn((
                Text::new(label),
                font.text_font(12.0),
                TextColor(theme::MUTED),
            ));
        });
}

fn spawn_atlas_modal(
    commands: &mut Commands,
    assets: &AssetServer,
    font: &GameFont,
    run: &RunState,
    scene: &RunSceneState,
    map_handle: Handle<Image>,
) {
    let beat = run.journey_beat();
    let route_step: usize = CHAPTERS
        .iter()
        .take(run.chapter.min(CHAPTER_COUNT))
        .map(|c| c.depth)
        .sum::<usize>()
        + run.stage
        + 1;

    commands
        .spawn((
            AtlasUi,
            DespawnOnExit(AppState::RunScene),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.01, 0.02, 0.035, 0.84)),
            GlobalZIndex(85),
        ))
        .with_children(|backdrop| {
            backdrop
                .spawn(theme::lacquer_panel(
                    assets,
                    Node {
                        width: Val::Percent(90.0),
                        max_width: Val::Px(1140.0),
                        max_height: Val::Percent(88.0),
                        padding: UiRect::axes(Val::Px(26.0), Val::Px(20.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                ))
                .with_children(|modal| {
                    // Header Plaque + Progress + Close Button
                    modal
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|hdr| {
                            hdr.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(12.0),
                                ..default()
                            })
                            .with_children(|left| {
                                left.spawn(theme::header_plaque(
                                    assets,
                                    Node {
                                        padding: UiRect::axes(Val::Px(18.0), Val::Px(6.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|pl| {
                                    pl.spawn((
                                        ImageNode::new(assets.load("ui/icons/map_compass.png")),
                                        Node {
                                            width: Val::Px(24.0),
                                            height: Val::Px(24.0),
                                            ..default()
                                        },
                                    ));
                                    pl.spawn((
                                        Text::new("山河舆图 · 七卷行迹"),
                                        font.text_font(22.0),
                                        TextColor(theme::GOLD_BRIGHT),
                                    ));
                                });

                                left.spawn((
                                    Text::new(format!(
                                        "总行程 第 {route_step}/{JOURNEY_ROUTE_STAGES} 驿"
                                    )),
                                    font.text_font(14.0),
                                    TextColor(theme::JADE),
                                ));
                            });

                            hdr.spawn((
                                Button,
                                CloseAtlasButton,
                                theme::cinnabar_button(
                                    assets,
                                    Node {
                                        padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)),
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                ),
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    Text::new("× 收起舆图 (M)"),
                                    font.text_font(14.0),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                            });
                        });

                    modal.spawn(theme::divider());

                    // Main 2-Column Body: Left = 7-Chapter Route Scroll, Right = Tactical Stage Map
                    modal
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            column_gap: Val::Px(18.0),
                            align_items: AlignItems::Stretch,
                            ..default()
                        })
                        .with_children(|body| {
                            // LEFT COLUMN: 7-Chapter Mountain-and-River Timeline
                            body.spawn(Node {
                                width: Val::Percent(37.5),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(6.5),
                                ..default()
                            })
                            .with_children(|chapters_col| {
                                chapters_col.spawn((
                                    Text::new("七卷山河 · 章印与誓约"),
                                    font.text_font(15.5),
                                    TextColor(theme::GOLD),
                                ));

                                for (ch_idx, ch_def) in
                                    CHAPTERS.iter().enumerate().take(CHAPTER_COUNT)
                                {
                                    let is_current = ch_idx == run.chapter;
                                    let cleared = run.chapter_seals.contains(&ch_idx);
                                    let vow_str = run
                                        .chapter_vows
                                        .iter()
                                        .find(|(c, _)| *c == ch_idx)
                                        .map(|(_, v)| v.name())
                                        .unwrap_or(if cleared { "已证道" } else { "未立誓" });

                                    chapters_col
                                        .spawn(theme::card_frame(
                                            assets,
                                            Node {
                                                width: Val::Percent(100.0),
                                                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            is_current,
                                        ))
                                        .with_children(|row| {
                                            row.spawn(Node {
                                                flex_direction: FlexDirection::Column,
                                                row_gap: Val::Px(2.0),
                                                ..default()
                                            })
                                            .with_children(|col| {
                                                col.spawn((
                                                    Text::new(format!(
                                                        "{}{}",
                                                        if is_current { "◆ " } else { "" },
                                                        ch_def.title
                                                    )),
                                                    font.text_font(14.5),
                                                    TextColor(if is_current {
                                                        theme::GOLD_BRIGHT
                                                    } else if cleared {
                                                        theme::TEXT
                                                    } else {
                                                        theme::MUTED
                                                    }),
                                                ));
                                                if is_current {
                                                    col.spawn((
                                                        Text::new(format!(
                                                            "{} · 第 {}/{} 幕",
                                                            beat.place,
                                                            run.stage + 1,
                                                            run.stage_count()
                                                        )),
                                                        font.text_font(12.0),
                                                        TextColor(theme::JADE),
                                                    ));
                                                }
                                            });

                                            row.spawn(theme::slot_socket(
                                                assets,
                                                Node {
                                                    padding: UiRect::axes(
                                                        Val::Px(8.0),
                                                        Val::Px(3.0),
                                                    ),
                                                    ..default()
                                                },
                                                cleared,
                                            ))
                                            .with_children(|badge| {
                                                badge.spawn((
                                                    Text::new(if cleared {
                                                        format!("章印✓ · {vow_str}")
                                                    } else if is_current {
                                                        format!("行进中 · {vow_str}")
                                                    } else {
                                                        "迷雾待启".into()
                                                    }),
                                                    font.text_font(11.5),
                                                    TextColor(if cleared {
                                                        theme::GOLD_BRIGHT
                                                    } else if is_current {
                                                        theme::JADE
                                                    } else {
                                                        theme::MUTED
                                                    }),
                                                ));
                                            });
                                        });
                                }
                            });

                            // RIGHT COLUMN: Large Tactical Stage Map + Legend + Marker Checklist
                            body.spawn(Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(9.0),
                                ..default()
                            })
                            .with_children(|map_col| {
                                map_col
                                    .spawn(Node {
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|mhdr| {
                                        mhdr.spawn((
                                            Text::new(format!(
                                                "本境详图 · {}（{}）",
                                                beat.place, beat.title
                                            )),
                                            font.text_font(16.0),
                                            TextColor(theme::GOLD_BRIGHT),
                                        ));
                                        mhdr.spawn((
                                            Text::new("白点为你 · 绿点为出口"),
                                            font.text_font(12.0),
                                            TextColor(theme::MUTED),
                                        ));
                                    });

                                // Crisp 468x250 Scaled Cartography Canvas inside Ornate Bezel
                                map_col
                                    .spawn(theme::minimap_frame(
                                        assets,
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::all(Val::Px(10.0)),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                    ))
                                    .with_children(|frame| {
                                        frame
                                            .spawn(Node {
                                                width: Val::Percent(96.0),
                                                max_width: Val::Px(500.0),
                                                aspect_ratio: Some(1.6),
                                                ..default()
                                            })
                                            .with_children(|map| {
                                                super::hud::location_map(map, map_handle, 13.0)
                                            });
                                    });

                                // Legend Bar
                                map_col
                                    .spawn(theme::slot_socket(
                                        assets,
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                                            flex_wrap: FlexWrap::Wrap,
                                            justify_content: JustifyContent::SpaceBetween,
                                            column_gap: Val::Px(10.0),
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        },
                                        false,
                                    ))
                                    .with_children(|leg| {
                                        spawn_legend_chip(
                                            leg,
                                            font,
                                            Color::srgb(1.0, 0.96, 0.84),
                                            "李逍遥",
                                        );
                                        spawn_legend_chip(
                                            leg,
                                            font,
                                            Color::srgb(0.36, 0.97, 0.89),
                                            "界门",
                                        );
                                        spawn_legend_chip(
                                            leg,
                                            font,
                                            Color::srgb(1.0, 0.35, 0.30),
                                            "首领/强敌",
                                        );
                                        spawn_legend_chip(
                                            leg,
                                            font,
                                            Color::srgb(1.0, 0.85, 0.35),
                                            "集市/宝箱",
                                        );
                                        spawn_legend_chip(
                                            leg,
                                            font,
                                            Color::srgb(0.38, 0.93, 0.62),
                                            "营火/灵泉",
                                        );
                                        spawn_legend_chip(
                                            leg,
                                            font,
                                            Color::srgb(0.44, 0.84, 1.0),
                                            "织缘/奇遇/机关",
                                        );
                                    });

                                // Current Stage Objective & Landmark Chips
                                map_col
                                    .spawn(theme::card_frame(
                                        assets,
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(6.0),
                                            ..default()
                                        },
                                        false,
                                    ))
                                    .with_children(|box_obj| {
                                        box_obj.spawn((
                                            Text::new(format!("◆ 本幕要务：{}", beat.objective)),
                                            font.text_font(13.5),
                                            TextColor(theme::TEXT),
                                        ));
                                        box_obj
                                            .spawn(Node {
                                                flex_wrap: FlexWrap::Wrap,
                                                column_gap: Val::Px(6.0),
                                                row_gap: Val::Px(4.0),
                                                ..default()
                                            })
                                            .with_children(|chips| {
                                                for m in &scene.markers {
                                                    chips
                                                        .spawn(theme::slot_socket(
                                                            assets,
                                                            Node {
                                                                padding: UiRect::axes(
                                                                    Val::Px(8.0),
                                                                    Val::Px(3.0),
                                                                ),
                                                                ..default()
                                                            },
                                                            m.cleared,
                                                        ))
                                                        .with_children(|c| {
                                                            c.spawn((
                                                                Text::new(format!(
                                                                    "{}{}{}",
                                                                    if m.kind.optional() {
                                                                        "支·"
                                                                    } else {
                                                                        ""
                                                                    },
                                                                    m.kind.label(),
                                                                    if m.cleared {
                                                                        " ✓"
                                                                    } else {
                                                                        ""
                                                                    }
                                                                )),
                                                                font.text_font(12.0),
                                                                TextColor(if m.cleared {
                                                                    theme::GOLD_BRIGHT
                                                                } else if m.kind.optional() {
                                                                    theme::MUTED
                                                                } else {
                                                                    theme::JADE
                                                                }),
                                                            ));
                                                        });
                                                }
                                            });
                                    });
                            });
                        });
                });
        });
}
