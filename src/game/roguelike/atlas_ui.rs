//! Live Overworld Xuanji Minimap (`灵识罗盘`) and Interactive 7-Chapter World Atlas (`山河舆图 · 七卷行迹`).
use super::{
    CHAPTER_COUNT, CHAPTERS, JOURNEY_ROUTE_STAGES, RunState,
    event::RunDialogue,
    graph::NodeKind,
    inventory_ui::InventoryTab,
    scene::{InventoryOpen, RunSceneState},
};
use crate::game::{
    core::{GameFont, Intent, MAP_H, MAP_W},
    explore::Tile,
    state::AppState,
    ui as theme,
};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const CELL_PX: usize = 6;
const TEX_W: usize = MAP_W as usize * CELL_PX;
const TEX_H: usize = MAP_H as usize * CELL_PX;

#[derive(Resource, Default)]
pub struct AtlasOpen(pub bool);

#[derive(Resource, Default, Clone)]
pub struct MinimapImage(pub Handle<Image>);

#[derive(Component)]
pub struct AtlasUi;

#[derive(Component)]
pub struct HudMinimapButton;

#[derive(Component, Clone, Copy)]
pub struct HudQuickTabButton(pub usize);

#[derive(Component)]
pub struct CloseAtlasButton;

fn put_px(buf: &mut [u8], x: usize, y: usize, rgba: [u8; 4]) {
    if x < TEX_W && y < TEX_H {
        let i = (y * TEX_W + x) * 4;
        buf[i..i + 4].copy_from_slice(&rgba);
    }
}

fn fill_cell(buf: &mut [u8], col: i32, row: i32, fill: [u8; 4], edge: [u8; 4]) {
    if col < 0 || col >= MAP_W || row < 0 || row >= MAP_H {
        return;
    }
    let x0 = col as usize * CELL_PX;
    let y0 = row as usize * CELL_PX;
    for dy in 0..CELL_PX {
        for dx in 0..CELL_PX {
            let is_edge = dx == CELL_PX - 1 || dy == CELL_PX - 1;
            put_px(buf, x0 + dx, y0 + dy, if is_edge { edge } else { fill });
        }
    }
}

fn draw_diamond_icon(buf: &mut [u8], col: i32, row: i32, core: [u8; 4], rim: [u8; 4]) {
    if col < 0 || col >= MAP_W || row < 0 || row >= MAP_H {
        return;
    }
    let cx = col as usize * CELL_PX + CELL_PX / 2;
    let cy = row as usize * CELL_PX + CELL_PX / 2;
    for sy in -2i32..=2 {
        for sx in -2i32..=2 {
            let manhattan = sx.abs() + sy.abs();
            if manhattan <= 2 {
                let px = (cx as i32 + sx) as usize;
                let py = (cy as i32 + sy) as usize;
                put_px(buf, px, py, if manhattan == 2 { rim } else { core });
            }
        }
    }
}

fn is_cell_revealed(scene: &RunSceneState, col: i32, row: i32) -> bool {
    if col < 0 || row < 0 {
        return false;
    }
    scene
        .revealed
        .get(row as usize)
        .and_then(|r| r.get(col as usize))
        .copied()
        .unwrap_or(false)
}

fn cell_tile(scene: &RunSceneState, col: i32, row: i32) -> Tile {
    if col < 0 || row < 0 {
        return Tile::Path;
    }
    scene
        .tiles
        .get(row as usize)
        .and_then(|r| r.get(col as usize))
        .copied()
        .unwrap_or(Tile::Path)
}

pub fn paint_cartography(image: &mut Image, scene: &RunSceneState, pulse: f32) {
    let Some(buf) = image.data.as_mut() else {
        return;
    };
    let expected = TEX_W * TEX_H * 4;
    if buf.len() != expected {
        return;
    }

    for row in 0..MAP_H {
        for col in 0..MAP_W {
            if !is_cell_revealed(scene, col, row) {
                fill_cell(buf, col, row, [10, 18, 26, 255], [14, 24, 34, 255]);
                continue;
            }
            let tile = cell_tile(scene, col, row);
            let (fill, edge) = match tile {
                Tile::Path | Tile::Npc | Tile::Portal => ([62, 79, 90, 255], [48, 63, 73, 255]),
                Tile::Grass => ([39, 72, 56, 255], [30, 58, 44, 255]),
                Tile::Bridge => ([124, 92, 58, 255], [96, 68, 42, 255]),
                Tile::Water => ([22, 74, 102, 255], [18, 58, 84, 255]),
                Tile::Wall => ([23, 35, 45, 255], [38, 52, 64, 255]),
                Tile::Structure => ([46, 40, 36, 255], [88, 72, 48, 255]),
            };
            fill_cell(buf, col, row, fill, edge);
        }
    }

    // Miasma hazards (violet rune dots on revealed cells)
    for &(hc, hr) in &scene.hazards {
        if is_cell_revealed(scene, hc, hr) {
            draw_diamond_icon(buf, hc, hr, [186, 98, 240, 255], [82, 28, 118, 255]);
        }
    }

    // Portals (spirit gates)
    let all_req_cleared = scene.markers.iter().all(|m| m.cleared || m.kind.optional());
    for &(pc, pr) in &scene.portals {
        let core = if all_req_cleared {
            [92, 248, 228, 255]
        } else {
            [68, 152, 168, 255]
        };
        draw_diamond_icon(buf, pc, pr, core, [14, 42, 52, 255]);
    }

    // Active / visible markers
    for m in &scene.markers {
        if m.cleared {
            continue;
        }
        let visible = !m.kind.optional() || is_cell_revealed(scene, m.col, m.row);
        if !visible {
            continue;
        }
        let core = match m.kind {
            NodeKind::Boss | NodeKind::Elite => [255, 88, 76, 255],
            NodeKind::Fight => [245, 142, 78, 255],
            NodeKind::Market | NodeKind::Chest => [255, 216, 88, 255],
            NodeKind::Rest | NodeKind::Spring => [96, 238, 158, 255],
            NodeKind::Story => [250, 152, 198, 255],
            NodeKind::Puzzle => [198, 146, 255, 255],
            _ => [112, 214, 255, 255],
        };
        draw_diamond_icon(buf, m.col, m.row, core, [16, 20, 26, 255]);
    }

    // Hero beacon (pulsing warm gold-ivory crosshair)
    if scene.col >= 0 && scene.row >= 0 {
        let glow = (((pulse * 4.0).sin() * 0.5 + 0.5) * 35.0) as u8;
        draw_diamond_icon(
            buf,
            scene.col,
            scene.row,
            [255, 250, 220u8.saturating_add(glow.min(35)), 255],
            [196, 128, 28, 255],
        );
    }
}

pub fn create_minimap_handle(images: &mut Assets<Image>, scene: &RunSceneState) -> Handle<Image> {
    let mut img = Image::new_fill(
        Extent3d {
            width: TEX_W as u32,
            height: TEX_H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[10, 18, 26, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::nearest();
    paint_cartography(&mut img, scene, 0.0);
    images.add(img)
}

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

pub fn update_minimap_texture(
    time: Res<Time>,
    scene: Option<Res<RunSceneState>>,
    minimap: Option<Res<MinimapImage>>,
    mut images: ResMut<Assets<Image>>,
) {
    let (Some(scene), Some(minimap)) = (scene, minimap) else {
        return;
    };
    if let Some(mut img) = images.get_mut(&minimap.0) {
        paint_cartography(&mut img, &scene, time.elapsed_secs());
    }
}

pub fn exploration_percent(scene: &RunSceneState) -> u32 {
    let total: usize = scene.revealed.iter().map(Vec::len).sum();
    if total == 0 {
        return 0;
    }
    let shown: usize = scene
        .revealed
        .iter()
        .flat_map(|row| row.iter())
        .filter(|&&r| r)
        .count();
    ((shown * 100) / total).min(100) as u32
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn interact(
    mut commands: Commands,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    assets: Res<AssetServer>,
    font: Res<GameFont>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    minimap: Option<Res<MinimapImage>>,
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
            let map_handle = minimap.map(|m| m.0.clone()).unwrap_or_default();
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
    let map_handle = minimap.map(|m| m.0.clone()).unwrap_or_default();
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
    let exp_pct = exploration_percent(scene);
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
                                        "总行程 第 {route_step}/{JOURNEY_ROUTE_STAGES} 驿 · 本境探明 {exp_pct}%"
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

                                for (ch_idx, ch_def) in CHAPTERS.iter().enumerate().take(CHAPTER_COUNT)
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
                                            Text::new("上北下南 · 左西右东"),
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
                                        frame.spawn((
                                            ImageNode::new(map_handle),
                                            Node {
                                                width: Val::Percent(92.0),
                                                max_width: Val::Px(468.0),
                                                aspect_ratio: Some(TEX_W as f32 / TEX_H as f32),
                                                ..default()
                                            },
                                        ));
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
                                        spawn_legend_chip(
                                            leg,
                                            font,
                                            Color::srgb(0.73, 0.38, 0.94),
                                            "瘴毒",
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
