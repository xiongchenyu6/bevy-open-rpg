//! Skeuomorphic 4-tab Xianxia RPG Equipment Bag, Spell Card Wall & Cultivation Codex (`行囊 · 修行录`).
use super::{
    CHAPTER_COUNT, Grade, Relic, RunState,
    event::RunDialogue,
    hex::HexMark,
    hud::task_line,
    scene::RunSceneState,
    skill::{self, SkillId},
};
use crate::game::{
    core::{GameFont, Intent, PlayerStats},
    journey::Companion,
    state::AppState,
    ui as theme,
};
use bevy::prelude::*;

/// Whether the bag is open.
#[derive(Resource, Default)]
pub struct InventoryOpen(pub bool);

#[derive(Component)]
pub struct InventoryUi;

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct InventoryTab(pub usize);

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct BagFilter(pub u8);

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

#[derive(Component, Clone, Copy)]
pub struct BagFilterPill(pub u8);

#[derive(Component, Clone, Copy)]
pub struct BagFilterLabel(pub u8);

#[derive(Component, Clone, Copy)]
pub struct BagSlotCell {
    pub category: u8,
}

#[derive(Component)]
pub struct CloseInventoryButton;

#[derive(Component)]
pub struct HudBagButton;

#[derive(Component, Clone)]
pub struct SpellTile {
    pub name: String,
    pub grade_name: &'static str,
    pub grade_col: Color,
    pub cost: i32,
    pub icon_path: &'static str,
    pub idle_skin: &'static str,
    pub desc: String,
}

#[derive(Component)]
pub struct SpellInspectIcon;

#[derive(Component)]
pub struct SpellInspectTitle;

#[derive(Component)]
pub struct SpellInspectMeta;

#[derive(Component)]
pub struct SpellInspectDesc;

#[derive(Component, Clone)]
pub struct BagSlotTile {
    pub art_path: &'static str,
    pub idle_skin: &'static str,
    pub title: String,
    pub tag: String,
    pub tag_col: Color,
    pub desc: String,
}

#[derive(Component)]
pub struct BagInspectArt;

#[derive(Component)]
pub struct BagInspectTitle;

#[derive(Component)]
pub struct BagInspectTag;

#[derive(Component)]
pub struct BagInspectDesc;

pub fn text_font(font: &GameFont, size: f32) -> impl Bundle {
    (font.text_font(size), Font(size))
}

fn companion_badge_info(c: Companion) -> (&'static str, &'static str, &'static str) {
    match c {
        Companion::Linger => ("npcs/ai_linger_companion.png", "赵灵儿", "灵息回血"),
        Companion::SwordSister => ("npcs/ai_sword_sister.png", "林月衡", "协战追剑"),
        Companion::SpiritWitch => ("npcs/ai_nanyao_companion.png", "南瑶", "巫鼓减耗"),
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn interact(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    assets: Res<AssetServer>,
    inventory: Res<InventoryOpen>,
    dialogue: Res<RunDialogue>,
    mut intent: ResMut<Intent>,
    mut tab: ResMut<InventoryTab>,
    mut filter: ResMut<BagFilter>,
    bag_buttons: Query<&Interaction, (With<HudBagButton>, Changed<Interaction>)>,
    close_buttons: Query<&Interaction, (With<CloseInventoryButton>, Changed<Interaction>)>,
    tab_buttons: Query<(&TabButton, &Interaction), Changed<Interaction>>,
    filter_pills: Query<(&BagFilterPill, &Interaction), Changed<Interaction>>,
    mut node_sets: ParamSet<(
        Query<(&TabSection, &mut Node)>,
        Query<(&BagSlotCell, &mut Node)>,
    )>,
    mut scroll_panels: Query<&mut ScrollPosition, With<crate::game::ui_scroll::ScrollPanel>>,
    mut image_sets: ParamSet<(
        Query<(&TabButton, &mut ImageNode)>,
        Query<(&SpellTile, &Interaction, &mut ImageNode), Changed<Interaction>>,
        Query<&mut ImageNode, With<SpellInspectIcon>>,
        Query<(&BagSlotTile, &Interaction, &mut ImageNode), Changed<Interaction>>,
        Query<&mut ImageNode, With<BagInspectArt>>,
        Query<(&BagFilterPill, &mut ImageNode)>,
    )>,
    mut text_sets: ParamSet<(
        Query<(&TabLabel, &mut TextColor)>,
        Query<(&mut Text, &mut TextColor), With<SpellInspectTitle>>,
        Query<&mut Text, With<SpellInspectMeta>>,
        Query<&mut Text, With<SpellInspectDesc>>,
        Query<(&mut Text, &mut TextColor), With<BagInspectTitle>>,
        Query<(&mut Text, &mut TextColor), With<BagInspectTag>>,
        Query<&mut Text, With<BagInspectDesc>>,
        Query<(&BagFilterLabel, &mut TextColor)>,
    )>,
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

    let prev_filter = filter.0;
    for (pill, interaction) in &filter_pills {
        if *interaction == Interaction::Pressed {
            filter.0 = pill.0.min(3);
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

    if tab.0 != prev || filter.0 != prev_filter {
        for mut pos in &mut scroll_panels {
            pos.y = 0.0;
        }
    }

    let sel_skin = assets.load("ui/skins/card_selected.png");
    let socket_skin = assets.load("ui/skins/slot_socket.png");

    for (btn, mut img) in &mut image_sets.p0() {
        img.image = if btn.0 == tab.0 {
            sel_skin.clone()
        } else {
            socket_skin.clone()
        };
    }
    for (lbl, mut color) in &mut text_sets.p0() {
        color.0 = if lbl.0 == tab.0 {
            theme::GOLD_BRIGHT
        } else {
            theme::MUTED
        };
    }
    for (pill, mut img) in &mut image_sets.p5() {
        img.image = if pill.0 == filter.0 {
            sel_skin.clone()
        } else {
            socket_skin.clone()
        };
    }
    for (flbl, mut color) in &mut text_sets.p7() {
        color.0 = if flbl.0 == filter.0 {
            theme::GOLD_BRIGHT
        } else {
            theme::MUTED
        };
    }

    for (sec, mut node) in &mut node_sets.p0() {
        node.display = if sec.0 == tab.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
    for (cell, mut node) in &mut node_sets.p1() {
        let visible = filter.0 == 0 || cell.category == filter.0;
        node.display = if visible {
            Display::Flex
        } else {
            Display::None
        };
    }

    // Live Spell Card Inspector on hover/click (preserving 5-tier rarity frame when idle!)
    let mut picked_spell: Option<SpellTile> = None;
    for (tile, interaction, mut img) in &mut image_sets.p1() {
        if *interaction != Interaction::None {
            img.image = sel_skin.clone();
            picked_spell = Some(tile.clone());
        } else {
            img.image = assets.load(tile.idle_skin);
        }
    }
    if let Some(spell) = picked_spell {
        if let Ok(mut icon) = image_sets.p2().single_mut() {
            icon.image = assets.load(spell.icon_path);
        }
        if let Ok((mut t, mut c)) = text_sets.p1().single_mut() {
            t.0 = format!("「{}」", spell.name);
            c.0 = spell.grade_col;
        }
        if let Ok(mut m) = text_sets.p2().single_mut() {
            m.0 = format!("{}秘卷 · 消耗灵力 {}", spell.grade_name, spell.cost);
        }
        if let Ok(mut d) = text_sets.p3().single_mut() {
            d.0 = spell.desc;
        }
    }

    // Live Bag Slot Inspector on hover/click (preserving rarity frame when idle!)
    let mut picked_bag: Option<BagSlotTile> = None;
    for (tile, interaction, mut img) in &mut image_sets.p3() {
        if *interaction != Interaction::None {
            img.image = sel_skin.clone();
            picked_bag = Some(tile.clone());
        } else {
            img.image = assets.load(tile.idle_skin);
        }
    }
    if let Some(bag) = picked_bag {
        if let Ok(mut art) = image_sets.p4().single_mut() {
            art.image = assets.load(bag.art_path);
        }
        if let Ok((mut t, mut c)) = text_sets.p4().single_mut() {
            t.0 = bag.title;
            c.0 = bag.tag_col;
        }
        if let Ok((mut tg, mut tc)) = text_sets.p5().single_mut() {
            tg.0 = bag.tag;
            tc.0 = bag.tag_col;
        }
        if let Ok(mut d) = text_sets.p6().single_mut() {
            d.0 = bag.desc;
        }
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
            Val::Percent(if compact { 64.0 } else { 52.5 })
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

#[allow(clippy::too_many_arguments)]
fn spawn_vital_row(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    font: &GameFont,
    icon: &'static str,
    title: &'static str,
    cur: i32,
    max: i32,
    fill_skin: &'static str,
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
            row.spawn(theme::sculpted_bar_track(assets, Val::Percent(100.0), 14.0))
                .with_children(|track| {
                    track.spawn(theme::glossy_bar_fill_pct(assets, fill_skin, pct));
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
        .spawn(theme::card_frame(
            assets,
            Node {
                width: Val::Percent(48.6),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            false,
        ))
        .with_children(|card| {
            card.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.0),
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    ImageNode::new(assets.load(icon)),
                    Node {
                        width: Val::Px(32.0),
                        height: Val::Px(32.0),
                        ..default()
                    },
                ));
                left.spawn((
                    Text::new(label),
                    text_font(font, 15.0),
                    TextColor(theme::TEXT),
                ));
            });
            card.spawn((Text::new(value), text_font(font, 21.0), TextColor(accent)));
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
                            width: Val::Px(26.0),
                            height: Val::Px(26.0),
                            ..default()
                        },
                    ));
                    left.spawn((Text::new(title), text_font(font, 16.5), TextColor(accent)));
                });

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
                                height: Val::Px(10.0),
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
                        text_font(font, 15.5),
                        TextColor(accent),
                    ));
                });
            });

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
                    row.spawn(theme::slot_socket(
                        assets,
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(3.5)),
                            ..default()
                        },
                        unlocked,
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

enum BagEntry {
    Potions(u32),
    Coins(u32),
    RelicItem(Relic),
    HexItem(HexMark),
}

fn build_bag_entries(stats: &PlayerStats, run: &RunState) -> Vec<BagEntry> {
    let mut entries = vec![
        BagEntry::Potions(stats.potions),
        BagEntry::Coins(stats.gold),
    ];
    let mut relics = run.relics.clone();
    relics.sort_by_key(|r| std::cmp::Reverse(r.grade()));
    for r in relics {
        entries.push(BagEntry::RelicItem(r));
    }
    let mut hexes = run.hexes.clone();
    hexes.sort_by_key(|h| std::cmp::Reverse(h.grade()));
    for h in hexes {
        entries.push(BagEntry::HexItem(h));
    }
    entries
}

fn bag_entry_meta(
    entry: &BagEntry,
) -> (
    &'static str,
    &'static str,
    &'static str,
    u8,
    String,
    String,
    String,
    Color,
    String,
) {
    match *entry {
        BagEntry::Potions(count) => (
            "ui/cards/item_potion.png",
            "ui/cards/item_potion.png",
            theme::rarity_card_skin_path(Grade::Fine),
            3,
            "金创灵药".into(),
            format!("×{count}"),
            "随身丹药".into(),
            Color::srgb(0.66, 0.95, 0.78),
            format!("当前随身携带 {count} 瓶灵药。临阵饮用可立复气血，配合玉清瓶更添奇效。"),
        ),
        BagEntry::Coins(gold) => (
            "ui/cards/item_coin_chest.png",
            "ui/cards/item_coin_chest.png",
            theme::rarity_card_skin_path(Grade::Superior),
            3,
            "盘缠钱匣".into(),
            format!("{gold}文"),
            "行囊资财".into(),
            theme::GOLD_BRIGHT,
            format!(
                "当前盘缠铜钱共 {gold} 文。可于各处市井奇珍货铺购置灵药、九转淬体丹与太白砺剑石。"
            ),
        ),
        BagEntry::RelicItem(r) => {
            let (icon_path, art_path) = theme::relic_visuals(r);
            (
                icon_path,
                art_path,
                theme::rarity_card_skin_path(r.grade()),
                1,
                r.name().into(),
                r.grade().name().into(),
                format!("{}法宝", r.grade().name()),
                r.grade().color(),
                r.desc().into(),
            )
        }
        BagEntry::HexItem(h) => (
            "ui/icons/hex.png",
            "ui/cards/card_hex.png",
            theme::rarity_card_skin_path(h.grade()),
            2,
            h.name().into(),
            h.grade().name().into(),
            format!("{}妖纹", h.grade().name()),
            theme::VIOLET,
            h.desc().replace(" ◇", "  ◇"),
        ),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn toggle(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut intent: ResMut<Intent>,
    mut inventory: ResMut<InventoryOpen>,
    tab: Res<InventoryTab>,
    dialogue: Res<RunDialogue>,
    font: Res<GameFont>,
    stats: Res<PlayerStats>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    open_ui: Query<Entity, With<InventoryUi>>,
) {
    if !intent.cancel || dialogue.active {
        return;
    }
    intent.cancel = false;
    let (Some(run), Some(scene)) = (run, scene) else {
        return;
    };
    inventory.0 = !inventory.0;
    if inventory.0 {
        spawn_codex(
            &mut commands,
            &assets,
            &font,
            &stats,
            &run,
            task_line(&run, &scene),
            tab.0,
        );
    } else {
        for entity in &open_ui {
            commands.entity(entity).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_codex(
    commands: &mut Commands,
    assets: &AssetServer,
    font: &GameFont,
    stats: &PlayerStats,
    run: &RunState,
    task_status: String,
    active_tab: usize,
) {
    commands.insert_resource(BagFilter(0));
    let tab_idx = active_tab.min(3);

    // 1. The party stands on the left, in the place itself; the pages darken only their own side
    commands.spawn((
        InventoryUi,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundGradient::from(LinearGradient::to_right(vec![
            ColorStop::percent(Color::srgba(0.01, 0.02, 0.035, 0.12), 0.0),
            ColorStop::percent(Color::srgba(0.01, 0.02, 0.035, 0.30), 34.0),
            ColorStop::percent(Color::srgba(0.01, 0.02, 0.035, 0.90), 52.0),
            ColorStop::percent(Color::srgba(0.01, 0.02, 0.035, 0.94), 100.0),
        ])),
        GlobalZIndex(20),
        DespawnOnExit(AppState::RunScene),
    ));

    let party = run.party_companions();
    let mut top_relics = run.relics.clone();
    top_relics.sort_by_key(|r| std::cmp::Reverse(r.grade()));

    // 2. Left-Bottom RPG Equipment Quick-Sockets, Party Strip & 7-Chapter Seal Rack
    commands
        .spawn((
            InventoryUi,
            ShowcaseCard,
            DespawnOnExit(AppState::RunScene),
            theme::lacquer_panel(
                assets,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(4.2),
                    bottom: Val::Percent(8.0),
                    width: Val::Percent(37.2),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
            ),
            GlobalZIndex(80),
        ))
        .with_children(|left| {
            // Hero Identity + Active Camp Tactic Plaque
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
                    id.spawn(theme::slot_socket(
                        assets,
                        Node {
                            width: Val::Px(42.0),
                            height: Val::Px(42.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        true,
                    ))
                    .with_children(|s| {
                        s.spawn((
                            ImageNode::new(assets.load("npcs/ai_hero.png")),
                            Node {
                                width: Val::Px(34.0),
                                height: Val::Px(34.0),
                                ..default()
                            },
                        ));
                    });
                    id.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(1.0),
                        ..default()
                    })
                    .with_children(|txt| {
                        txt.spawn((
                            Text::new(stats.name.clone()),
                            text_font(font, 19.0),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                        txt.spawn((
                            Text::new("执剑行者 · 佩宝四槽"),
                            text_font(font, 12.0),
                            TextColor(theme::MUTED),
                        ));
                    });
                });

                let camp_text = run
                    .active_camp_tactic
                    .map(|t| format!("营策 · {}", t.name()))
                    .unwrap_or_else(|| "营策 · 待整备".into());
                row.spawn(theme::header_plaque(
                    assets,
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                        ..default()
                    },
                ))
                .with_children(|pill| {
                    pill.spawn((
                        Text::new(camp_text),
                        text_font(font, 12.5),
                        TextColor(if run.active_camp_tactic.is_some() {
                            theme::JADE
                        } else {
                            theme::MUTED
                        }),
                    ));
                });
            });

            // 4 Square RPG Equipped Treasure Quick-Sockets
            left.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|eq_bar| {
                for slot_i in 0..4 {
                    let relic = top_relics.get(slot_i).copied();
                    eq_bar
                        .spawn(theme::slot_socket(
                            assets,
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                height: Val::Px(62.0),
                                padding: UiRect::all(Val::Px(5.0)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                row_gap: Val::Px(3.0),
                                ..default()
                            },
                            relic.is_some(),
                        ))
                        .with_children(|cell| {
                            if let Some(r) = relic {
                                let (r_icon, _) = theme::relic_visuals(r);
                                cell.spawn((
                                    ImageNode::new(assets.load(r_icon)),
                                    Node {
                                        width: Val::Px(28.0),
                                        height: Val::Px(28.0),
                                        ..default()
                                    },
                                ));
                                cell.spawn((
                                    Text::new(r.name()),
                                    text_font(font, 11.5),
                                    TextColor(r.grade().color()),
                                ));
                            } else {
                                cell.spawn((
                                    ImageNode {
                                        image: assets.load("ui/icons/relic.png"),
                                        color: Color::srgba(0.55, 0.55, 0.55, 0.28),
                                        ..default()
                                    },
                                    Node {
                                        width: Val::Px(24.0),
                                        height: Val::Px(24.0),
                                        ..default()
                                    },
                                ));
                                cell.spawn((
                                    Text::new("法宝槽"),
                                    text_font(font, 11.0),
                                    TextColor(Color::srgba(0.55, 0.62, 0.66, 0.55)),
                                ));
                            }
                        });
                }
            });

            // Compact Party Companion Chips Row
            left.spawn(Node {
                width: Val::Percent(100.0),
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|roster| {
                if party.is_empty() {
                    roster.spawn((
                        Text::new("同行伙伴：推进「缘」节点结识同伴协战"),
                        text_font(font, 12.5),
                        TextColor(theme::MUTED),
                    ));
                } else {
                    for c in party {
                        let (portrait, name, role) = companion_badge_info(*c);
                        roster
                            .spawn(theme::slot_socket(
                                assets,
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                },
                                false,
                            ))
                            .with_children(|crow| {
                                crow.spawn((
                                    ImageNode::new(assets.load(portrait)),
                                    Node {
                                        width: Val::Px(24.0),
                                        height: Val::Px(24.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                                crow.spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                })
                                .with_children(|ct| {
                                    ct.spawn((
                                        Text::new(name),
                                        text_font(font, 13.0),
                                        TextColor(theme::TEXT),
                                    ));
                                    ct.spawn((
                                        Text::new(role),
                                        text_font(font, 11.0),
                                        TextColor(theme::JADE),
                                    ));
                                });
                            });
                    }
                }
            });

            // 7-Chapter Cinnabar Seal Rack
            left.spawn(Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|seals| {
                seals.spawn((
                    Text::new("七卷章印"),
                    text_font(font, 13.0),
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
                            let cell_bundle = if earned {
                                theme::cinnabar_button(
                                    assets,
                                    Node {
                                        width: Val::Px(28.0),
                                        height: Val::Px(28.0),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                )
                            } else {
                                theme::cinnabar_button(
                                    assets,
                                    Node {
                                        width: Val::Px(28.0),
                                        height: Val::Px(28.0),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    },
                                )
                            };
                            let ent = rack.spawn(cell_bundle).id();
                            if !earned {
                                rack.commands().entity(ent).insert(theme::sliced_image(
                                    assets.load("ui/skins/slot_socket.png"),
                                    14.0,
                                ));
                            }
                            rack.commands().entity(ent).with_children(|cell| {
                                cell.spawn((
                                    Text::new(*num),
                                    text_font(font, 12.5),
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

    // 3. Right 4-Tab Graphical RPG Codex & Bag Panel
    commands
        .spawn((
            InventoryUi,
            Panel,
            DespawnOnExit(AppState::RunScene),
            theme::lacquer_panel(
                assets,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Percent(4.5),
                    top: Val::Percent(5.5),
                    bottom: Val::Percent(8.0),
                    width: Val::Percent(52.5),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    padding: UiRect::new(Val::Px(24.0), Val::Px(24.0), Val::Px(18.0), Val::Px(18.0)),
                    ..default()
                },
            ),
            GlobalZIndex(80),
        ))
        .with_children(|right| {
            // Top Sign-Board Title + Sculpted Cinnabar Close Button
            right
                .spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|hdr| {
                    hdr.spawn(theme::header_plaque(
                        assets,
                        Node {
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(6.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            ..default()
                        },
                    ))
                    .with_children(|tl| {
                        tl.spawn((
                            ImageNode::new(assets.load("ui/icons/bag.png")),
                            Node {
                                width: Val::Px(26.0),
                                height: Val::Px(26.0),
                                ..default()
                            },
                        ));
                        tl.spawn((
                            Text::new("行囊 · 修行录"),
                            text_font(font, 23.0),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                    });

                    hdr.spawn((
                        Button,
                        CloseInventoryButton,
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
                            Text::new("× 收起"),
                            text_font(font, 14.5),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                    });
                });

            // Clickable 4-Tab Sculpted Icon Bar
            let tab_defs: [(&str, String); 4] = [
                ("ui/icons/daoxin.png", "1 命盘".to_string()),
                (
                    "ui/icons/elem_sword.png",
                    format!("2 仙术 ({}/{})", run.skills.len(), skill::SKILL_COUNT),
                ),
                (
                    "ui/icons/bag.png",
                    format!("3 行囊 ({})", 2 + run.relics.len() + run.hexes.len()),
                ),
                (
                    "ui/icons/story.png",
                    format!("4 缘忆 ({})", run.narrative_log.len()),
                ),
            ];
            right
                .spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|bar| {
                    for (idx, (icon_path, label)) in tab_defs.iter().enumerate() {
                        let active = idx == tab_idx;
                        bar.spawn((
                            Button,
                            TabButton(idx),
                            theme::slot_socket(
                                assets,
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    padding: UiRect::axes(Val::Px(8.0), Val::Px(8.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                },
                                active,
                            ),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                ImageNode::new(assets.load(*icon_path)),
                                Node {
                                    width: Val::Px(18.0),
                                    height: Val::Px(18.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                            ));
                            btn.spawn((
                                TabLabel(idx),
                                Text::new(label.clone()),
                                text_font(font, 14.0),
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
                    // ==================== TAB 0: 命盘属性 ====================
                    scroll
                        .spawn((
                            TabSection(0),
                            Node {
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(8.0),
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
                            sec.spawn(theme::slot_socket(
                                assets,
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(4.0),
                                    ..default()
                                },
                                false,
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
                                    text_font(font, 16.0),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                                b.spawn((
                                    Text::new(run.journey_beat().objective),
                                    text_font(font, 14.0),
                                    TextColor(theme::TEXT),
                                ));
                                b.spawn((
                                    Text::new(task_status.clone()),
                                    text_font(font, 12.5),
                                    TextColor(theme::JADE),
                                ));
                            });

                            sec.spawn(theme::card_frame(
                                assets,
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(11.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(9.0),
                                    ..default()
                                },
                                false,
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
                                    "ui/skins/bar_fill_hp.png",
                                );
                                spawn_vital_row(
                                    vitals,
                                    assets,
                                    font,
                                    "ui/icons/spirit.png",
                                    "灵力",
                                    stats.mp,
                                    stats.max_mp,
                                    "ui/skins/bar_fill_mp.png",
                                );
                            });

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

                            // Build Synergy Resonance Dashboard (`流派共鸣总览`)
                            let syn_atk =
                                run.attack_bonus() + run.hex_atk_delta(stats.hp, stats.max_hp);
                            let syn_spell = run.spell_bonus() + run.hex_spell_bonus();
                            let syn_cost = run.spell_cost_delta() + run.hex_spell_cost_delta();
                            let syn_red = run.incoming_reduction();
                            let syn_boss = if run.has_relic(Relic::KunlunMirror) {
                                "首领+25%"
                            } else {
                                "首领常驻"
                            };
                            sec.spawn(theme::card_frame(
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
                            .with_children(|syn| {
                                syn.spawn((
                                    Text::new("◆ 流派共鸣总览（法宝 · 妖纹 · 心境合算）"),
                                    text_font(font, 14.5),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                                syn.spawn(Node {
                                    width: Val::Percent(100.0),
                                    flex_wrap: FlexWrap::Wrap,
                                    column_gap: Val::Px(6.0),
                                    row_gap: Val::Px(5.0),
                                    ..default()
                                })
                                .with_children(|chips| {
                                    let items = [
                                        (
                                            format!("普攻 {:+}", syn_atk),
                                            if syn_atk > 0 {
                                                theme::GOLD_BRIGHT
                                            } else {
                                                theme::MUTED
                                            },
                                        ),
                                        (
                                            format!("仙术 {:+}", syn_spell),
                                            if syn_spell > 0 {
                                                Color::srgb(0.68, 0.90, 1.0)
                                            } else {
                                                theme::MUTED
                                            },
                                        ),
                                        (
                                            format!("耗灵 {:+}", syn_cost),
                                            if syn_cost < 0 {
                                                theme::JADE
                                            } else if syn_cost > 0 {
                                                theme::VIOLET
                                            } else {
                                                theme::MUTED
                                            },
                                        ),
                                        (
                                            format!("减伤 -{}", syn_red),
                                            if syn_red > 0 {
                                                theme::JADE
                                            } else {
                                                theme::MUTED
                                            },
                                        ),
                                        (
                                            format!(
                                                "{syn_boss} · 绝技{}气",
                                                run.hex_burst_cost()
                                            ),
                                            theme::GOLD,
                                        ),
                                    ];
                                    for (txt, col) in items {
                                        chips
                                            .spawn(theme::slot_socket(
                                                assets,
                                                Node {
                                                    padding: UiRect::axes(
                                                        Val::Px(8.5),
                                                        Val::Px(3.5),
                                                    ),
                                                    ..default()
                                                },
                                                false,
                                            ))
                                            .with_children(|c| {
                                                c.spawn((
                                                    Text::new(txt),
                                                    text_font(font, 12.5),
                                                    TextColor(col),
                                                ));
                                            });
                                    }
                                });
                            });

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

                    // ==================== TAB 1: 3-COLUMN SPELL CARD WALL ====================
                    scroll
                        .spawn((
                            TabSection(1),
                            Node {
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(10.0),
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
                            let mut sorted: Vec<SkillId> = run.skills.clone();
                            sorted.sort_by_key(|id| std::cmp::Reverse(skill::skill(*id).grade));

                            let (init_icon, init_title, init_col, init_meta, init_desc) =
                                if let Some(&first_id) = sorted.first() {
                                    let def = skill::skill(first_id);
                                    let cost = crate::game::battle::skill_cost(first_id, run);
                                    (
                                        theme::element_icon_path(def.element),
                                        format!("「{}」", def.name()),
                                        def.grade.color(),
                                        format!("{}秘卷 · 消耗灵力 {cost}", def.grade.name()),
                                        def.desc().to_string(),
                                    )
                                } else {
                                    (
                                        "ui/icons/elem_sword.png",
                                        "「御剑初式」".to_string(),
                                        theme::GOLD_BRIGHT,
                                        "基础剑诀 · 探索奇遇与战后择宝可拓印 20 式仙术秘卷".to_string(),
                                        "悬停或点击下方仙术卡牌，可在此检视元素属性、灵力消耗与招式神通。".to_string(),
                                    )
                                };

                            // Top Featured Spell Inspector Plaque
                            sec.spawn(theme::card_frame(
                                assets,
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(14.0),
                                    ..default()
                                },
                                true,
                            ))
                            .with_children(|insp| {
                                insp.spawn(theme::slot_socket(
                                    assets,
                                    Node {
                                        width: Val::Px(68.0),
                                        height: Val::Px(68.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                    false,
                                ))
                                .with_children(|box_icon| {
                                    box_icon.spawn((
                                        SpellInspectIcon,
                                        ImageNode::new(assets.load(init_icon)),
                                        Node {
                                            width: Val::Px(48.0),
                                            height: Val::Px(48.0),
                                            ..default()
                                        },
                                    ));
                                });

                                insp.spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    flex_grow: 1.0,
                                    row_gap: Val::Px(4.0),
                                    ..default()
                                })
                                .with_children(|info| {
                                    info.spawn(Node {
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|top| {
                                        top.spawn((
                                            SpellInspectTitle,
                                            Text::new(init_title),
                                            text_font(font, 18.5),
                                            TextColor(init_col),
                                        ));
                                        top.spawn((
                                            SpellInspectMeta,
                                            Text::new(init_meta),
                                            text_font(font, 13.5),
                                            TextColor(Color::srgb(0.66, 0.90, 1.0)),
                                        ));
                                    });
                                    info.spawn((
                                        SpellInspectDesc,
                                        Text::new(init_desc),
                                        text_font(font, 14.0),
                                        TextColor(theme::TEXT),
                                    ));
                                });
                            });

                            // 3-Column Vertical Spell Trading Card Wall
                            sec.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(10.0),
                                row_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|wall| {
                                if sorted.is_empty() {
                                    for empty_i in 0..3 {
                                        wall.spawn(theme::slot_socket(
                                            assets,
                                            Node {
                                                width: Val::Percent(31.4),
                                                height: Val::Px(136.0),
                                                padding: UiRect::all(Val::Px(10.0)),
                                                flex_direction: FlexDirection::Column,
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                row_gap: Val::Px(8.0),
                                                ..default()
                                            },
                                            false,
                                        ))
                                        .with_children(|slot| {
                                            slot.spawn((
                                                ImageNode {
                                                    image: assets.load("ui/icons/elem_sword.png"),
                                                    color: Color::srgba(0.5, 0.6, 0.65, 0.28),
                                                    ..default()
                                                },
                                                Node {
                                                    width: Val::Px(42.0),
                                                    height: Val::Px(42.0),
                                                    ..default()
                                                },
                                            ));
                                            slot.spawn((
                                                Text::new(format!("待悟剑诀 · 槽{}", empty_i + 1)),
                                                text_font(font, 13.0),
                                                TextColor(theme::MUTED),
                                            ));
                                        });
                                    }
                                } else {
                                    for (idx, id) in sorted.iter().copied().enumerate() {
                                        let def = skill::skill(id);
                                        let gcol = def.grade.color();
                                        let cost = crate::game::battle::skill_cost(id, run);
                                        let elem_icon = theme::element_icon_path(def.element);
                                        let r_skin = theme::rarity_card_skin_path(def.grade);
                                        let card_node = Node {
                                            width: Val::Percent(31.4),
                                            min_height: Val::Px(138.0),
                                            padding: UiRect::axes(Val::Px(10.0), Val::Px(10.0)),
                                            flex_direction: FlexDirection::Column,
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::SpaceBetween,
                                            row_gap: Val::Px(6.0),
                                            ..default()
                                        };
                                        wall.spawn((
                                            Interaction::default(),
                                            SpellTile {
                                                name: def.name().to_string(),
                                                grade_name: def.grade.name(),
                                                grade_col: gcol,
                                                cost,
                                                icon_path: elem_icon,
                                                idle_skin: r_skin,
                                                desc: def.desc().to_string(),
                                            },
                                            theme::rarity_card_frame(
                                                assets,
                                                card_node,
                                                def.grade,
                                                idx == 0,
                                            ),
                                        ))
                                        .with_children(|card| {
                                            // Top row: Rarity + MP Orb
                                            card.spawn(Node {
                                                width: Val::Percent(100.0),
                                                justify_content: JustifyContent::SpaceBetween,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            })
                                            .with_children(|top| {
                                                top.spawn((
                                                    Text::new(def.grade.name()),
                                                    text_font(font, 12.0),
                                                    TextColor(gcol),
                                                ));
                                                top.spawn(Node {
                                                    align_items: AlignItems::Center,
                                                    column_gap: Val::Px(3.0),
                                                    ..default()
                                                })
                                                .with_children(|mp| {
                                                    mp.spawn((
                                                        ImageNode::new(
                                                            assets.load("ui/icons/spirit.png"),
                                                        ),
                                                        Node {
                                                            width: Val::Px(13.0),
                                                            height: Val::Px(13.0),
                                                            ..default()
                                                        },
                                                    ));
                                                    mp.spawn((
                                                        Text::new(format!("{cost}")),
                                                        text_font(font, 12.5),
                                                        TextColor(Color::srgb(0.68, 0.92, 1.0)),
                                                    ));
                                                });
                                            });

                                            // Center Elemental Crest
                                            card.spawn((
                                                ImageNode::new(assets.load(elem_icon)),
                                                Node {
                                                    width: Val::Px(48.0),
                                                    height: Val::Px(48.0),
                                                    ..default()
                                                },
                                            ));

                                            // Spell Name
                                            card.spawn((
                                                Text::new(def.name()),
                                                text_font(font, 15.0),
                                                TextColor(gcol),
                                            ));
                                        });
                                    }
                                }
                            });
                        });

                    // ==================== TAB 2: 4-COLUMN RPG BAG SLOT GRID ====================
                    scroll
                        .spawn((
                            TabSection(2),
                            Node {
                                width: Val::Percent(100.0),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(10.0),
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
                            let entries = build_bag_entries(stats, run);
                            let default_idx = if entries.len() > 2 { 2 } else { 0 };
                            let (
                                _,
                                init_art,
                                _,
                                _,
                                init_title,
                                _,
                                init_tag,
                                init_col,
                                init_desc,
                            ) = bag_entry_meta(&entries[default_idx]);

                            // Top Hand-Painted Item / Treasure Inspector
                            sec.spawn(theme::card_frame(
                                assets,
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(14.0),
                                    ..default()
                                },
                                true,
                            ))
                            .with_children(|insp| {
                                insp.spawn((
                                    BagInspectArt,
                                    ImageNode::new(assets.load(init_art)),
                                    Node {
                                        width: Val::Px(92.0),
                                        height: Val::Px(92.0),
                                        flex_shrink: 0.0,
                                        ..default()
                                    },
                                ));
                                insp.spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    flex_grow: 1.0,
                                    row_gap: Val::Px(5.0),
                                    ..default()
                                })
                                .with_children(|info| {
                                    info.spawn(Node {
                                        width: Val::Percent(100.0),
                                        justify_content: JustifyContent::SpaceBetween,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    })
                                    .with_children(|top| {
                                        top.spawn((
                                            BagInspectTitle,
                                            Text::new(init_title),
                                            text_font(font, 19.0),
                                            TextColor(init_col),
                                        ));
                                        top.spawn((
                                            BagInspectTag,
                                            Text::new(init_tag),
                                            text_font(font, 13.0),
                                            TextColor(init_col),
                                        ));
                                    });
                                    info.spawn((
                                        BagInspectDesc,
                                        Text::new(init_desc),
                                        text_font(font, 14.0),
                                        TextColor(theme::TEXT),
                                    ));
                                });
                            });

                            // Clickable 4-Category Bag Filter Bar (`全部 / 法宝 / 妖纹 / 资财`)
                            let filter_defs: [(u8, String); 4] = [
                                (0, format!("全部 ({})", entries.len())),
                                (1, format!("仙家法宝 ({})", run.relics.len())),
                                (2, format!("命途妖纹 ({})", run.hexes.len())),
                                (3, "丹药资财 (2)".to_string()),
                            ];
                            sec.spawn(Node {
                                width: Val::Percent(100.0),
                                column_gap: Val::Px(7.0),
                                ..default()
                            })
                            .with_children(|fbar| {
                                for (cat_id, label) in filter_defs {
                                    let active = cat_id == 0;
                                    fbar.spawn((
                                        Interaction::default(),
                                        BagFilterPill(cat_id),
                                        theme::slot_socket(
                                            assets,
                                            Node {
                                                flex_grow: 1.0,
                                                flex_basis: Val::Px(0.0),
                                                padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            active,
                                        ),
                                    ))
                                    .with_children(|pill| {
                                        pill.spawn((
                                            BagFilterLabel(cat_id),
                                            Text::new(label),
                                            text_font(font, 12.5),
                                            TextColor(if active {
                                                theme::GOLD_BRIGHT
                                            } else {
                                                theme::MUTED
                                            }),
                                        ));
                                    });
                                }
                            });

                            // 4-Column Square RPG Bag Sockets (minimum 12 slots = 3 full rows of 4!)
                            let total_slots = entries.len().max(12).div_ceil(4) * 4;
                            sec.spawn(Node {
                                width: Val::Percent(100.0),
                                flex_direction: FlexDirection::Row,
                                flex_wrap: FlexWrap::Wrap,
                                column_gap: Val::Px(9.0),
                                row_gap: Val::Px(9.0),
                                ..default()
                            })
                            .with_children(|bag_grid| {
                                for slot_idx in 0..total_slots {
                                    if let Some(entry) = entries.get(slot_idx) {
                                        let (
                                            slot_icon,
                                            art_path,
                                            idle_skin,
                                            category,
                                            title,
                                            corner_tag,
                                            full_tag,
                                            accent,
                                            desc,
                                        ) = bag_entry_meta(entry);
                                        let skin_path = if slot_idx == default_idx {
                                            "ui/skins/card_selected.png"
                                        } else {
                                            idle_skin
                                        };
                                        bag_grid
                                            .spawn((
                                                Interaction::default(),
                                                BagSlotCell { category },
                                                BagSlotTile {
                                                    art_path,
                                                    idle_skin,
                                                    title: title.clone(),
                                                    tag: full_tag,
                                                    tag_col: accent,
                                                    desc,
                                                },
                                                (
                                                    theme::sliced_image(
                                                        assets.load(skin_path),
                                                        24.0,
                                                    ),
                                                    Node {
                                                        width: Val::Percent(23.3),
                                                        height: Val::Px(96.0),
                                                        padding: UiRect::all(Val::Px(8.0)),
                                                        flex_direction: FlexDirection::Column,
                                                        align_items: AlignItems::Center,
                                                        justify_content:
                                                            JustifyContent::SpaceBetween,
                                                        ..default()
                                                    },
                                                ),
                                            ))
                                            .with_children(|cell| {
                                                cell.spawn(Node {
                                                    width: Val::Percent(100.0),
                                                    justify_content: JustifyContent::FlexEnd,
                                                    ..default()
                                                })
                                                .with_children(|top| {
                                                    top.spawn((
                                                        Text::new(corner_tag),
                                                        text_font(font, 11.5),
                                                        TextColor(accent),
                                                    ));
                                                });

                                                cell.spawn((
                                                    ImageNode::new(assets.load(slot_icon)),
                                                    Node {
                                                        width: Val::Px(42.0),
                                                        height: Val::Px(42.0),
                                                        ..default()
                                                    },
                                                ));

                                                cell.spawn((
                                                    Text::new(title),
                                                    text_font(font, 12.5),
                                                    TextColor(accent),
                                                ));
                                            });
                                    } else {
                                        bag_grid
                                            .spawn((
                                                BagSlotCell { category: 99 },
                                                theme::slot_socket(
                                                    assets,
                                                    Node {
                                                        width: Val::Percent(23.3),
                                                        height: Val::Px(96.0),
                                                        align_items: AlignItems::Center,
                                                        justify_content: JustifyContent::Center,
                                                        ..default()
                                                    },
                                                    false,
                                                ),
                                            ))
                                            .with_children(|empty| {
                                                empty.spawn((
                                                    Text::new("◇"),
                                                    text_font(font, 14.0),
                                                    TextColor(Color::srgba(0.45, 0.52, 0.56, 0.30)),
                                                ));
                                            });
                                    }
                                }
                            });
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

                            if run.narrative_log.is_empty() {
                                sec.spawn(theme::slot_socket(
                                    assets,
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                                        ..default()
                                    },
                                    false,
                                ))
                                .with_children(|empty| {
                                    empty.spawn((
                                        Text::new("此世尚未落笔抉择 · 踏访「缘」与「遇」节点即可织就因果回响"),
                                        text_font(font, 14.0),
                                        TextColor(theme::MUTED),
                                    ));
                                });
                            } else {
                                for rec in run.narrative_log.iter().rev() {
                                    let clean_receipt = rec
                                        .receipt
                                        .replace("【实得回礼】", "回礼：")
                                        .replace("【已付代价】", "代价：");
                                    sec.spawn(theme::card_frame(
                                        assets,
                                        Node {
                                            width: Val::Percent(100.0),
                                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                                            flex_direction: FlexDirection::Column,
                                            row_gap: Val::Px(4.0),
                                            ..default()
                                        },
                                        false,
                                    ))
                                    .with_children(|card| {
                                        card.spawn(Node {
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(8.0),
                                            ..default()
                                        })
                                        .with_children(|hdr| {
                                            hdr.spawn((
                                                Text::new(format!("【第{}卷】", rec.chapter + 1)),
                                                text_font(font, 13.0),
                                                TextColor(theme::GOLD),
                                            ));
                                            hdr.spawn((
                                                Text::new(rec.title.clone()),
                                                text_font(font, 16.0),
                                                TextColor(theme::GOLD_BRIGHT),
                                            ));
                                        });
                                        card.spawn((
                                            Text::new(format!("◆ {}", rec.choice)),
                                            text_font(font, 14.5),
                                            TextColor(theme::TEXT),
                                        ));
                                        if !clean_receipt.trim().is_empty() {
                                            card.spawn((
                                                Text::new(clean_receipt),
                                                text_font(font, 13.0),
                                                TextColor(theme::JADE),
                                            ));
                                        }
                                    });
                                }
                            }
                        });
                });
        });

    // 4. Bottom hint plaque
    commands.spawn((
        InventoryUi,
        DespawnOnExit(AppState::RunScene),
        DesktopHint,
        Text::new("← → / 1-4 切换页签 · 悬停卡牌检视详情 · 滚轮翻阅 · Esc 关闭"),
        text_font(font, 13.0),
        TextColor(theme::MUTED),
        theme::header_plaque(
            assets,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Percent(4.5),
                bottom: Val::Percent(2.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(5.0)),
                ..default()
            },
        ),
        GlobalZIndex(81),
    ));
}
