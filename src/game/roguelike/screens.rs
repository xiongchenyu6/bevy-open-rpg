//! Title, post-battle Reward, and Ending screens for the roguelike run.

use crate::game::ui as theme;
use bevy::prelude::*;

use super::super::core::{GameFont, Intent, PlayerStats, Rng};
use super::super::quest::QuestLog;
use super::content;
use super::narrative;
use super::{CHAPTER_COUNT, FightRank, Grade, Relic, RunOutcome, RunState};
use crate::game::state::AppState;

// ---------------------------------------------------------------------------
// Title
// ---------------------------------------------------------------------------

#[derive(Component)]
pub struct TitleUi;

#[derive(Component)]
pub struct StartButton;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct TitleButtonSlot(usize);

#[derive(Resource, Default)]
pub struct TitleMenuState {
    pub has_save: bool,
    pub selected: usize,
}

pub fn title_pointer_input(
    mut intent: ResMut<Intent>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    mut menu: Option<ResMut<TitleMenuState>>,
    mut buttons: Query<
        (
            &Interaction,
            Option<&TitleButtonSlot>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        (With<StartButton>, Changed<Interaction>),
    >,
) {
    let pointer_warm = interactive
        .as_deref()
        .is_none_or(crate::game::InteractiveInputState::pointer_active);
    for (interaction, slot, mut background, mut border) in &mut buttons {
        let hovered = *interaction != Interaction::None;
        if let (Some(slot), Some(menu)) = (slot, menu.as_deref_mut()) {
            if *interaction == Interaction::Pressed
                || (*interaction == Interaction::Hovered && pointer_warm)
            {
                menu.selected = slot.0;
            }
        }
        background.0 = if hovered {
            Color::srgb(0.17, 0.19, 0.16)
        } else {
            theme::SURFACE
        };
        *border = BorderColor::all(if hovered { theme::GOLD } else { theme::EDGE });
        if *interaction == Interaction::Pressed {
            intent.confirm = true;
        }
    }
}

/// Full-screen backdrop image plus a dark letterbox band so overlay text
/// stays readable on any art.
fn spawn_screen_backdrop(
    commands: &mut Commands,
    asset_server: &AssetServer,
    path: &'static str,
    scope: impl Bundle,
) {
    let mut sprite = Sprite::from_image(asset_server.load(path));
    sprite.custom_size = Some(Vec2::new(1280.0, 720.0));
    commands.spawn((sprite, Transform::from_xyz(0.0, 0.0, -10.0), scope));
}

pub fn spawn_title(
    mut commands: Commands,
    font: Res<GameFont>,
    asset_server: Res<AssetServer>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    mut menu: ResMut<TitleMenuState>,
) {
    let scope = || DespawnOnExit(AppState::Title);
    let saved_badge = if interactive.is_some() {
        super::save::load_saved_run().map(|saved| saved.summary_badge())
    } else {
        None
    };
    menu.has_save = saved_badge.is_some();
    menu.selected = 0;

    spawn_screen_backdrop(&mut commands, &asset_server, "ui/title_bg.png", scope());
    commands
        .spawn((
            TitleUi,
            scope(),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::FlexEnd,
                row_gap: Val::Px(14.0),
                padding: UiRect::bottom(Val::Px(38.0)),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent
                .spawn((theme::panel(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(12.0),
                    padding: UiRect::axes(Val::Px(52.0), Val::Px(24.0)),
                    ..default()
                }),))
                .with_children(|panel| {
                    // Eyebrow plaque (pure UI — zero extra asset load on Title!)
                    panel
                        .spawn(theme::pill_box(
                            16.0,
                            4.0,
                            Color::srgba(0.14, 0.12, 0.08, 0.94),
                            theme::GOLD,
                        ))
                        .with_children(|pill| {
                            pill.spawn((
                                Text::new("◆  仙 剑 奇 侠 · 水 墨 轮 回 录  ◆"),
                                font.text_font(13.5),
                                TextColor(theme::GOLD_BRIGHT),
                            ));
                        });

                    // Ceremonial Title Row + Pure-UI Cinnabar Square Chop Seal (`御剑 / 仙印`)
                    panel
                        .spawn(Node {
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(16.0),
                            ..default()
                        })
                        .with_children(|trow| {
                            trow.spawn((
                                Text::new("御剑行 · 轮回"),
                                font.text_font(60.0),
                                TextColor(theme::GOLD_BRIGHT),
                            ));
                            trow.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(7.0), Val::Px(5.0)),
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.48, 0.08, 0.06, 0.92)),
                                BorderColor::all(Color::srgb(0.92, 0.34, 0.26)),
                            ))
                            .with_children(|chop| {
                                chop.spawn((
                                    Text::new("仙剑"),
                                    font.text_font(12.5),
                                    TextColor(Color::srgb(1.0, 0.92, 0.82)),
                                ));
                                chop.spawn((
                                    Text::new("御印"),
                                    font.text_font(12.5),
                                    TextColor(Color::srgb(1.0, 0.92, 0.82)),
                                ));
                            });
                        });
                    panel.spawn((
                        Text::new("一局一世 · 七卷山河 · 仙术法宝 · 红尘织缘"),
                        font.text_font(19.5),
                        TextColor(theme::TEXT),
                    ));
                    panel.spawn(theme::divider());

                    if let Some(badge) = saved_badge {
                        panel
                            .spawn(theme::card_box(
                                Node {
                                    padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(8.0),
                                    border: UiRect::new(
                                        Val::Px(3.5),
                                        Val::Px(1.0),
                                        Val::Px(1.0),
                                        Val::Px(1.0),
                                    ),
                                    ..default()
                                },
                                theme::CARD_BG,
                                theme::JADE,
                            ))
                            .with_children(|save_box| {
                                save_box.spawn((
                                    Text::new(format!("◆ 未竟轮回存档：{badge}")),
                                    font.text_font(16.0),
                                    TextColor(theme::JADE),
                                ));
                            });
                        panel
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(18.0),
                                align_items: AlignItems::Center,
                                margin: UiRect::top(Val::Px(2.0)),
                                ..default()
                            })
                            .with_children(|row| {
                                for (idx, label) in [(0usize, "◆ 继续轮回"), (1usize, "◇ 踏入新世")]
                                {
                                    let active = idx == 0;
                                    row.spawn((
                                        Button,
                                        StartButton,
                                        TitleButtonSlot(idx),
                                        Node {
                                            padding: UiRect::axes(Val::Px(30.0), Val::Px(12.0)),
                                            border: UiRect::all(Val::Px(if active {
                                                2.0
                                            } else {
                                                1.5
                                            })),
                                            border_radius: BorderRadius::all(Val::Px(9.0)),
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
                                            theme::EDGE
                                        }),
                                    ))
                                    .with_children(|button| {
                                        button.spawn((
                                            Text::new(label),
                                            font.text_font(23.0),
                                            TextColor(if active {
                                                theme::GOLD_BRIGHT
                                            } else {
                                                theme::TEXT
                                            }),
                                        ));
                                    });
                                }
                            });
                    } else {
                        panel.spawn((
                            Text::new(
                                "没有枯燥练级，唯有临阵破势、奇遇抉择与同行誓约，书写此世终局。",
                            ),
                            font.text_font(16.5),
                            TextColor(theme::MUTED),
                        ));
                        panel
                            .spawn((
                                Button,
                                StartButton,
                                Node {
                                    padding: UiRect::axes(Val::Px(38.0), Val::Px(13.0)),
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(9.0)),
                                    margin: UiRect::top(Val::Px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(theme::CARD_ACTIVE),
                                BorderColor::all(theme::GOLD),
                            ))
                            .with_children(|button| {
                                button.spawn((
                                    Text::new("◆ 踏入轮回"),
                                    font.text_font(25.0),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                            });
                    }
                    panel.spawn((
                        Text::new("WASD / 方向键移动 · 空格 / 回车确认 · Esc 行囊修行录"),
                        font.text_font(14.0),
                        TextColor(theme::MUTED),
                    ));
                });
        });
}

pub fn title_input(
    mut commands: Commands,
    time: Res<Time>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    mut menu: Option<ResMut<TitleMenuState>>,
    mut intent: ResMut<Intent>,
    mut stats: ResMut<PlayerStats>,
    mut quest: ResMut<QuestLog>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<AppState>>,
    mut buttons: Query<(
        &TitleButtonSlot,
        &mut BackgroundColor,
        &mut BorderColor,
        &Children,
    )>,
    mut labels: Query<&mut TextColor>,
) {
    let horiz_flip = keys.as_deref().is_some_and(|k| {
        k.just_pressed(KeyCode::ArrowLeft)
            || k.just_pressed(KeyCode::KeyA)
            || k.just_pressed(KeyCode::ArrowRight)
            || k.just_pressed(KeyCode::KeyD)
    });
    if let Some(menu) = menu.as_deref_mut()
        && menu.has_save
    {
        if intent.up || intent.down || horiz_flip {
            menu.selected = 1 - (menu.selected % 2);
            intent.up = false;
            intent.down = false;
        }
        for (slot, mut bg, mut border, children) in &mut buttons {
            let active = slot.0 == menu.selected;
            bg.0 = if active {
                Color::srgb(0.17, 0.19, 0.16)
            } else {
                theme::SURFACE
            };
            *border = BorderColor::all(if active { theme::GOLD } else { theme::EDGE });
            for child in children.iter() {
                if let Ok(mut color) = labels.get_mut(child) {
                    color.0 = if active { theme::GOLD } else { theme::TEXT };
                }
            }
        }
    }

    if !intent.confirm {
        return;
    }
    intent.clear();

    let resume_requested = interactive.is_some()
        && menu
            .as_deref()
            .is_some_and(|m| m.has_save && m.selected == 0);
    if resume_requested && let Some(saved) = super::save::load_saved_run() {
        #[cfg(target_arch = "wasm32")]
        if !crate::game::web_runtime::chapter_ready(saved.run.chapter, false) {
            return;
        }
        *stats = saved.stats;
        *rng = saved.rng;
        *quest = QuestLog::default();
        commands.insert_resource(saved.run);
        if let Some(scene) = saved.scene {
            commands.insert_resource(scene);
            next.set(AppState::RunScene);
        } else {
            next.set(AppState::NodeMap);
        }
        return;
    }

    #[cfg(target_arch = "wasm32")]
    if !crate::game::web_runtime::chapter_ready(0, false) {
        return;
    }

    if interactive.is_some() {
        super::save::clear_saved_run();
    }
    commands.remove_resource::<super::scene::RunSceneState>();

    // Fresh hero, fresh fate. Mix wall-clock entropy into the RNG so each
    // desktop launch rolls a different world (capture presets re-seed after
    // this for determinism).
    *stats = PlayerStats::default();
    // Run-mode baseline: a touch sturdier than the levelled campaign's Lv.1,
    // since there is no grinding to fall back on.
    stats.atk += 2;
    stats.def += 1;
    stats.potions += 1;
    *quest = QuestLog::default();
    // Mix real-time entropy into the seed. wasm32-unknown-unknown has no
    // SystemTime, so the web build stirs in Bevy's boot-relative clock
    // (frame-exact press timing) instead of the wall clock.
    #[cfg(target_arch = "wasm32")]
    let wall_nanos = (time.elapsed_secs_f64() * 1.0e9) as u64;
    #[cfg(not(target_arch = "wasm32"))]
    let wall_nanos = {
        let _ = &time;
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as u64)
            .unwrap_or(0)
    };
    rng.0 ^= (wall_nanos << 16) | 1;
    let mut run = RunState::new(&mut rng);
    // 开局技能:御剑·流光保底输出,再随机拓一式(每局起手不同)。
    run.skills.push(super::skill::SkillId::SwordGleam);
    if let Some(id) = super::skill::roll_skill(&run.skills, &mut rng) {
        run.skills.push(id);
    }
    commands.insert_resource(run);
    next.set(AppState::NodeMap);
}

// ---------------------------------------------------------------------------
// Reward (three-choice loot after a won run battle)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub enum RewardOption {
    Relic(Relic),
    Hex(super::hex::HexMark),
    Skill(super::skill::SkillId),
    HealHalf,
    MaxHp(i32),
    Atk(i32),
    Potions(u32),
    Gold(u32),
}

impl RewardOption {
    fn visual_card_parts(
        &self,
    ) -> (
        &'static str,
        &'static str,
        Grade,
        String,
        String,
        String,
        String,
        Color,
    ) {
        match self {
            RewardOption::Relic(r) => {
                let (icon, art) = theme::relic_visuals(*r);
                (
                    art,
                    icon,
                    r.grade(),
                    format!("{} · 法宝", r.grade().name()),
                    format!("【{}】", r.name()),
                    r.desc().to_string(),
                    "常驻护身奇珍".to_string(),
                    r.grade().color(),
                )
            }
            RewardOption::Hex(h) => (
                "ui/cards/card_hex.png",
                "ui/icons/hex.png",
                h.grade(),
                format!("{} · 妖纹", h.grade().name()),
                format!("【{}】", h.name()),
                h.desc().replace(" ◇", "\n◇"),
                "双刃命纹 · 塑造流派".to_string(),
                theme::VIOLET,
            ),
            RewardOption::Skill(id) => {
                let def = super::skill::skill(*id);
                let elem = theme::element_icon_path(def.element);
                (
                    elem,
                    elem,
                    def.grade,
                    format!("{} · 仙术", def.grade.name()),
                    format!("「{}」", def.name()),
                    def.desc().to_string(),
                    format!("消耗灵力 {}", def.cost),
                    def.grade.color(),
                )
            }
            RewardOption::HealHalf => (
                "ui/cards/item_potion.png",
                "ui/icons/health.png",
                Grade::Fine,
                "调息 · 恢复".to_string(),
                "疗伤调息".to_string(),
                "立即回复五成最大气血，稳住伤势。".to_string(),
                "即时恢复 50% 气血".to_string(),
                theme::JADE,
            ),
            RewardOption::MaxHp(n) => (
                "ui/cards/item_tonic.png",
                "ui/icons/health.png",
                Grade::Superior,
                "灵丹 · 固本".to_string(),
                "九转淬体丹".to_string(),
                format!("气血上限永久 +{n}，并同步恢复等量气血。"),
                format!("气血上限 +{n}"),
                Color::srgb(0.96, 0.58, 0.56),
            ),
            RewardOption::Atk(n) => (
                "ui/cards/item_whetstone.png",
                "ui/icons/atk_sword.png",
                Grade::Superior,
                "奇石 · 淬剑".to_string(),
                "太白砺剑石".to_string(),
                format!("星铁打磨剑锋，攻击力永久 +{n}。"),
                format!("剑术攻击 +{n}"),
                theme::GOLD_BRIGHT,
            ),
            RewardOption::Potions(n) => (
                "ui/cards/item_potion.png",
                "ui/icons/item.png",
                Grade::Fine,
                "丹药 · 补给".to_string(),
                "金创灵药".to_string(),
                format!("收入随身行囊，获得疗伤灵药 ×{n}。"),
                format!("灵药 +{n}"),
                theme::JADE,
            ),
            RewardOption::Gold(n) => (
                "ui/cards/item_coin_chest.png",
                "ui/icons/coin.png",
                Grade::Superior,
                "战利 · 盘缠".to_string(),
                "灵珠钱匣".to_string(),
                format!("炼化妖物晶核，换取盘缠铜钱 +{n} 文。"),
                format!("铜钱 +{n} 文"),
                theme::GOLD_BRIGHT,
            ),
        }
    }
}

#[derive(Resource, Default)]
pub struct RewardChoices {
    pub options: Vec<RewardOption>,
    pub selected: usize,
}

#[derive(Component)]
pub(crate) struct RewardCard {
    pub index: usize,
    pub idle_skin: &'static str,
}

#[derive(Component)]
pub(crate) struct RewardCardText(usize);

#[derive(Component)]
pub(crate) struct RewardCardCta(usize);

fn roll_relic_option(
    run: &RunState,
    rng: &mut Rng,
    taken: &[RewardOption],
) -> Option<RewardOption> {
    let owned_or_offered = |r: Relic| {
        run.has_relic(r)
            || taken
                .iter()
                .any(|o| matches!(o, RewardOption::Relic(x) if *x == r))
    };
    let pool: Vec<Relic> = super::ALL_RELICS
        .iter()
        .copied()
        .filter(|r| !owned_or_offered(*r))
        .collect();
    if pool.is_empty() {
        return None;
    }
    // 按品级权重抽取:凡品常见,仙品一局难遇。
    let total: u32 = pool.iter().map(|r| r.grade().weight()).sum();
    let mut roll = rng.range(0, total as i32 - 1) as u32;
    for r in &pool {
        let w = r.grade().weight();
        if roll < w {
            return Some(RewardOption::Relic(*r));
        }
        roll -= w;
    }
    pool.last().copied().map(RewardOption::Relic)
}

fn roll_rewards(run: &RunState, rng: &mut Rng) -> Vec<RewardOption> {
    let elite_or_boss = !matches!(run.current_fight, Some(FightRank::Normal) | None);
    let mut options: Vec<RewardOption> = Vec::new();

    // Slot 1: a relic (guaranteed for elites/bosses, a coin flip otherwise;
    // 星孤纹把普通掉率减半)。
    let relic_chance = if run.hex_relic_drop_halved() {
        0.22
    } else {
        0.45
    };
    if elite_or_boss || rng.chance(relic_chance) {
        if let Some(option) = roll_relic_option(run, rng, &options) {
            options.push(option);
        }
    }
    if options.is_empty() {
        options.push(RewardOption::Atk(3));
    }
    // Elites/bosses may show a second relic.
    if elite_or_boss && rng.chance(0.5) {
        if let Some(option) = roll_relic_option(run, rng, &options) {
            options.push(option);
        }
    }
    // 妖纹槽:约三成战利里混入一枚有代价的随机词条(海克斯)。
    if options.len() < 3 && rng.chance(0.35) {
        if let Some(h) = super::hex::roll_hex(&run.hexes, rng) {
            options.push(RewardOption::Hex(h));
        }
    }
    // 技能槽:约四成战利里可拓一式仙术秘卷。
    if options.len() < 3 && rng.chance(0.40) {
        if let Some(id) = super::skill::roll_skill(&run.skills, rng) {
            options.push(RewardOption::Skill(id));
        }
    }
    // Fill remaining slots with distinct consumable/stat picks.
    let mut fillers: Vec<RewardOption> = vec![
        RewardOption::HealHalf,
        RewardOption::Potions(2),
        RewardOption::MaxHp(12),
        RewardOption::Gold(45),
        RewardOption::Atk(2),
    ];
    while options.len() < 3 && !fillers.is_empty() {
        let index = rng.range(0, fillers.len() as i32 - 1) as usize;
        options.push(fillers.swap_remove(index));
    }
    options
}

pub fn spawn_reward(
    mut commands: Commands,
    font: Res<GameFont>,
    asset_server: Res<AssetServer>,
    run: Option<Res<RunState>>,
    mut choices: ResMut<RewardChoices>,
    mut rng: ResMut<Rng>,
) {
    let Some(run) = run else {
        return;
    };
    choices.options = roll_rewards(&run, &mut rng);
    choices.selected = 0;
    let scope = || DespawnOnExit(AppState::Reward);
    spawn_screen_backdrop(&mut commands, &asset_server, "ui/reward_bg.png", scope());
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            scope(),
        ))
        .with_children(|root| {
            root.spawn(theme::lacquer_panel(
                &asset_server,
                Node {
                    width: Val::Percent(88.0),
                    max_width: Val::Px(1120.0),
                    padding: UiRect::axes(Val::Px(30.0), Val::Px(22.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(14.0),
                    ..default()
                },
            ))
            .with_children(|p| {
                let title = match run.current_fight {
                    Some(FightRank::Boss) => "章末大捷 · 破阵封魔",
                    Some(FightRank::Elite) => "力克强敌 · 斩获奇珍",
                    _ => "剑定风波 · 战后择宝",
                };
                p.spawn(theme::header_plaque(
                    &asset_server,
                    Node {
                        padding: UiRect::axes(Val::Px(26.0), Val::Px(8.0)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    },
                ))
                .with_children(|hdr| {
                    hdr.spawn((
                        ImageNode::new(asset_server.load("ui/icons/seal.png")),
                        Node {
                            width: Val::Px(28.0),
                            height: Val::Px(28.0),
                            ..default()
                        },
                    ));
                    hdr.spawn((
                        Text::new(title),
                        font.text_font(28.0),
                        TextColor(theme::GOLD_BRIGHT),
                    ));
                });
                if matches!(run.current_fight, Some(FightRank::Boss)) {
                    let clear = run.chapter_clear_reward();
                    p.spawn(theme::slot_socket(
                        &asset_server,
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(18.0), Val::Px(9.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(4.0),
                            ..default()
                        },
                        true,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(format!("◆ 获赐章印【{}】 · {}", clear.seal, clear.line)),
                            font.text_font(16.0),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                        b.spawn((
                            Text::new(format!(
                                "境界突破：气血 +{} · 灵力 +{} · 攻击 +{} · 防御 +{}",
                                clear.hp, clear.mp, clear.atk, clear.def
                            )),
                            font.text_font(14.5),
                            TextColor(theme::JADE),
                        ));
                    });
                }
                p.spawn(Node {
                    width: Val::Percent(100.0),
                    column_gap: Val::Px(18.0),
                    ..default()
                })
                .with_children(|row| {
                    for (index, option) in choices.options.iter().enumerate() {
                        let (
                            art_path,
                            icon_path,
                            grade,
                            tag_str,
                            item_title,
                            body_desc,
                            foot_pill,
                            accent,
                        ) = option.visual_card_parts();
                        let active = index == choices.selected;
                        let is_skill = matches!(option, RewardOption::Skill(_));
                        let idle_skin = theme::rarity_card_skin_path(grade);
                        row.spawn((
                            Button,
                            RewardCard { index, idle_skin },
                            theme::rarity_card_frame(
                                &asset_server,
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: Val::Px(0.0),
                                    min_height: Val::Px(338.0),
                                    padding: UiRect::axes(Val::Px(18.0), Val::Px(16.0)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::SpaceBetween,
                                    row_gap: Val::Px(8.0),
                                    ..default()
                                },
                                grade,
                                active,
                            ),
                        ))
                        .with_children(|card| {
                            // Top Rarity + Keycap + Category Header Row
                            card.spawn(Node {
                                width: Val::Percent(100.0),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|top| {
                                top.spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.0),
                                    ..default()
                                })
                                .with_children(|l| {
                                    l.spawn((
                                        ImageNode::new(asset_server.load(icon_path)),
                                        Node {
                                            width: Val::Px(24.0),
                                            height: Val::Px(24.0),
                                            ..default()
                                        },
                                    ));
                                    l.spawn((
                                        Node {
                                            padding: UiRect::axes(Val::Px(5.5), Val::Px(1.5)),
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(4.0)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.05, 0.08, 0.11, 0.80)),
                                        BorderColor::all(theme::EDGE_SUBTLE),
                                    ))
                                    .with_children(|kb| {
                                        kb.spawn((
                                            Text::new(format!("{}", index + 1)),
                                            font.text_font(11.0),
                                            TextColor(theme::GOLD),
                                        ));
                                    });
                                });
                                top.spawn((
                                    Text::new(tag_str),
                                    font.text_font(13.0),
                                    TextColor(accent),
                                ));
                            });

                            // Large 128x128 Hand-Painted Illustration (or Sculpted Elemental Medallion for Spells)
                            if is_skill {
                                card.spawn(theme::slot_socket(
                                    &asset_server,
                                    Node {
                                        width: Val::Px(124.0),
                                        height: Val::Px(124.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    true,
                                ))
                                .with_children(|m| {
                                    m.spawn((
                                        ImageNode::new(asset_server.load(art_path)),
                                        Node {
                                            width: Val::Px(82.0),
                                            height: Val::Px(82.0),
                                            ..default()
                                        },
                                    ));
                                });
                            } else {
                                card.spawn((
                                    ImageNode::new(asset_server.load(art_path)),
                                    Node {
                                        width: Val::Px(128.0),
                                        height: Val::Px(128.0),
                                        ..default()
                                    },
                                ));
                            }

                            // Bold Item Title
                            card.spawn((
                                RewardCardText(index),
                                Text::new(item_title),
                                font.text_font(20.5),
                                TextColor(if active { theme::GOLD_BRIGHT } else { accent }),
                            ));

                            // Effect Description
                            card.spawn((
                                Text::new(body_desc),
                                font.text_font(14.5),
                                TextColor(theme::TEXT),
                            ));

                            // Sculpted Cinnabar CTA Footer Button
                            card.spawn((
                                RewardCardCta(index),
                                theme::cinnabar_button(
                                    &asset_server,
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                ),
                            ))
                            .with_children(|fp| {
                                fp.spawn((
                                    Text::new(format!("◆ {foot_pill}")),
                                    font.text_font(13.5),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                            });
                        });
                    }
                });
                p.spawn((
                    Text::new(
                        "1-3 / ← → 切换奇珍 · 空格 / 回车收入囊中 · 鼠标悬停预览、点击直接选取",
                    ),
                    font.text_font(13.0),
                    TextColor(theme::MUTED),
                ));
            });
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn reward_input(
    mut commands: Commands,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    asset_server: Res<AssetServer>,
    mut intent: ResMut<Intent>,
    mut choices: ResMut<RewardChoices>,
    run: Option<ResMut<RunState>>,
    mut stats: ResMut<PlayerStats>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<AppState>>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    interactions: Query<(&RewardCard, &Interaction), Changed<Interaction>>,
    mut card_skins: ParamSet<(
        Query<(&RewardCard, &mut ImageNode)>,
        Query<(&RewardCardCta, &mut ImageNode)>,
    )>,
    mut labels: Query<(&RewardCardText, &mut TextColor)>,
) {
    let Some(mut run) = run else {
        next.set(AppState::Title);
        return;
    };

    let hover_allowed = interactive.is_none_or(|state| state.pointer_warm_secs > 0.0);
    for (card, interaction) in &interactions {
        if *interaction == Interaction::None {
            continue;
        }
        if *interaction == Interaction::Hovered && !hover_allowed {
            continue;
        }
        choices.selected = card.index;
        if *interaction == Interaction::Pressed {
            intent.confirm = true;
        }
    }
    if let Some(k) = keys.as_deref() {
        for (kc, idx) in [
            (KeyCode::Digit1, 0usize),
            (KeyCode::Digit2, 1),
            (KeyCode::Digit3, 2),
        ] {
            if k.just_pressed(kc) && idx < choices.options.len() {
                choices.selected = idx;
                intent.confirm = true;
            }
        }
    }
    if (intent.left || intent.up) && choices.selected > 0 {
        choices.selected -= 1;
    }
    if (intent.right || intent.down) && choices.selected + 1 < choices.options.len() {
        choices.selected += 1;
    }

    if intent.confirm && !choices.options.is_empty() {
        let picked = choices.options[choices.selected].clone();
        match picked {
            RewardOption::Relic(relic) => {
                narrative::grant_relic(relic, &mut stats, &mut run);
            }
            RewardOption::HealHalf => {
                stats.hp = (stats.hp + stats.max_hp / 2).min(stats.max_hp);
            }
            RewardOption::MaxHp(n) => {
                stats.max_hp += n;
                stats.hp += n;
            }
            RewardOption::Atk(n) => stats.atk += n,
            RewardOption::Potions(n) => stats.potions += n,
            RewardOption::Gold(n) => stats.gold += n,
            RewardOption::Hex(h) => {
                h.on_pickup(&mut stats);
                run.hexes.push(h);
            }
            RewardOption::Skill(id) => run.skills.push(id),
        }

        // Route onwards: boss victories advance the chapter (or end the run).
        let was_boss = matches!(run.current_fight, Some(FightRank::Boss));
        run.current_fight = None;
        if was_boss {
            let clear = *run.chapter_clear_reward();
            run.record_chapter_clear();
            if run.chapter + 1 >= CHAPTER_COUNT {
                // 道心情缘双高解锁隐藏结局。
                run.outcome = Some(if run.daoxin >= 5 && run.qingyuan >= 5 {
                    RunOutcome::VictoryBoth
                } else if run.qingyuan >= run.daoxin {
                    RunOutcome::VictoryLove
                } else {
                    RunOutcome::VictoryResolve
                });
                next.set(AppState::Ending);
            } else {
                // 境界突破 — the story-driven power curve.
                stats.max_hp += clear.hp;
                stats.max_mp += clear.mp;
                stats.atk += clear.atk;
                stats.def += clear.def;
                stats.full_restore();
                run.next_chapter(&mut rng);
                // Fresh chapter: drop the old stage so the hop rebuilds it.
                commands.remove_resource::<super::scene::RunSceneState>();
                next.set(AppState::NodeMap);
            }
        } else {
            // Back to the same map, standing where the fight started.
            next.set(AppState::RunScene);
        }
        commands.remove_resource::<super::RunBattleMods>();
    }
    intent.clear();

    let sel_skin = asset_server.load("ui/skins/card_selected.png");
    let cin_skin = asset_server.load("ui/skins/btn_cinnabar.png");
    let sock_skin = asset_server.load("ui/skins/slot_socket.png");

    for (card, mut img) in &mut card_skins.p0() {
        let selected = card.index == choices.selected;
        img.image = if selected {
            sel_skin.clone()
        } else {
            asset_server.load(card.idle_skin)
        };
    }
    for (cta, mut img) in &mut card_skins.p1() {
        let selected = cta.0 == choices.selected;
        img.image = if selected {
            cin_skin.clone()
        } else {
            sock_skin.clone()
        };
    }
    for (label, mut color) in &mut labels {
        let selected = label.0 == choices.selected;
        let grade_color = choices
            .options
            .get(label.0)
            .map(|option| option.visual_card_parts().7)
            .unwrap_or(theme::TEXT);
        *color = TextColor(if selected {
            theme::GOLD_BRIGHT
        } else {
            grade_color
        });
    }
}

// ---------------------------------------------------------------------------
// Ending
// ---------------------------------------------------------------------------

/// Three actual recorded decisions explain how this hero grew; never fabricate
/// unseen choices or repeat the whole inventory ledger on the ending screen.
fn ending_choice_recap(run: &RunState) -> Vec<String> {
    run.narrative_log
        .iter()
        .rev()
        .take(3)
        .map(|record| {
            let consequence = record
                .receipt
                .lines()
                .filter(|line| line.starts_with("【实得回礼】"))
                .map(|line| line.trim_start_matches("【实得回礼】"))
                .collect::<Vec<_>>()
                .join("；");
            format!(
                "{}：{}
这次选择带来：{}",
                record.title, record.choice, consequence
            )
        })
        .collect()
}

#[derive(Component)]
pub struct EndingRestartButton;

pub fn spawn_ending(
    mut commands: Commands,
    font: Res<GameFont>,
    asset_server: Res<AssetServer>,
    run: Option<Res<RunState>>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(run) = run else {
        next.set(AppState::Title);
        return;
    };
    let (outcome_badge, lines): (&str, &[&str]) = match run.outcome {
        Some(RunOutcome::VictoryLove) => ("情归人间 · 善果", content::ENDING_LOVE),
        Some(RunOutcome::VictoryResolve) => ("孤剑证道 · 破妄", content::ENDING_RESOLVE),
        Some(RunOutcome::VictoryBoth) => ("道情双全 · 圆满", content::ENDING_BOTH),
        _ => ("身陨中道 · 轮回待续", content::ENDING_DEFEAT),
    };
    let scope = || DespawnOnExit(AppState::Ending);
    spawn_screen_backdrop(&mut commands, &asset_server, "ui/ending_bg.png", scope());
    commands
        .spawn((
            scope(),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(Val::Px(64.0)),
                ..default()
            },
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    crate::game::ui_scroll::ScrollPanel,
                    ScrollPosition::default(),
                    theme::lacquer_panel(
                        &asset_server,
                        Node {
                            width: Val::Percent(100.0),
                            max_width: Val::Px(1080.0),
                            max_height: Val::Percent(86.0),
                            overflow: Overflow::scroll_y(),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(12.0),
                            padding: UiRect::axes(Val::Px(40.0), Val::Px(26.0)),
                            ..default()
                        },
                    ),
                ))
                .with_children(|viewport| {
                    viewport
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(14.0),
                            ..default()
                        })
                        .with_children(|panel| {
                            panel
                                .spawn(theme::header_plaque(
                                    &asset_server,
                                    Node {
                                        padding: UiRect::axes(Val::Px(22.0), Val::Px(7.0)),
                                        align_items: AlignItems::Center,
                                        column_gap: Val::Px(12.0),
                                        ..default()
                                    },
                                ))
                                .with_children(|hdr| {
                                    hdr.spawn((
                                        ImageNode::new(asset_server.load("ui/icons/seal.png")),
                                        Node {
                                            width: Val::Px(30.0),
                                            height: Val::Px(30.0),
                                            ..default()
                                        },
                                    ));
                                    hdr.spawn((
                                        Text::new(outcome_badge),
                                        font.text_font(16.0),
                                        TextColor(theme::GOLD_BRIGHT),
                                    ));
                                });

                            if let Some(first) = lines.first() {
                                panel.spawn((
                                    Text::new(*first),
                                    font.text_font(34.0),
                                    TextColor(theme::GOLD_BRIGHT),
                                ));
                            }

                            panel
                                .spawn(theme::card_frame(
                                    &asset_server,
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::axes(Val::Px(24.0), Val::Px(16.0)),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(8.0),
                                        ..default()
                                    },
                                    false,
                                ))
                                .with_children(|story_box| {
                                    for line in lines.iter().skip(1) {
                                        story_box.spawn((
                                            Text::new(*line),
                                            font.text_font(19.0),
                                            TextColor(theme::TEXT),
                                        ));
                                    }
                                    let echoes = run.side_story_echoes(matches!(
                                        run.outcome,
                                        Some(
                                            RunOutcome::VictoryLove
                                                | RunOutcome::VictoryResolve
                                                | RunOutcome::VictoryBoth
                                        )
                                    ));
                                    for echo in echoes {
                                        story_box.spawn((
                                            Text::new(format!("◆ {echo}")),
                                            font.text_font(16.5),
                                            TextColor(theme::VIOLET),
                                        ));
                                    }
                                });

                            panel
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(10.0),
                                    ..default()
                                })
                                .with_children(|strip| {
                                    for (icon, label, val, col) in [
                                        (
                                            "ui/icons/attack.png",
                                            "胜场",
                                            format!("{} 场", run.fights_won),
                                            theme::GOLD_BRIGHT,
                                        ),
                                        (
                                            "ui/icons/relic.png",
                                            "法宝",
                                            format!("{} 件", run.relics.len()),
                                            theme::JADE,
                                        ),
                                        (
                                            "ui/icons/daoxin.png",
                                            "道心",
                                            format!("{}", run.daoxin),
                                            theme::GOLD_BRIGHT,
                                        ),
                                        (
                                            "ui/icons/qingyuan.png",
                                            "情缘",
                                            format!("{}", run.qingyuan),
                                            Color::srgb(0.96, 0.70, 0.82),
                                        ),
                                        (
                                            "ui/icons/seal.png",
                                            "历时",
                                            run.play_time_summary(),
                                            theme::TEXT,
                                        ),
                                    ] {
                                        strip
                                            .spawn(theme::slot_socket(
                                                &asset_server,
                                                Node {
                                                    flex_grow: 1.0,
                                                    flex_basis: Val::Px(0.0),
                                                    padding: UiRect::axes(
                                                        Val::Px(10.0),
                                                        Val::Px(10.0),
                                                    ),
                                                    flex_direction: FlexDirection::Column,
                                                    align_items: AlignItems::Center,
                                                    row_gap: Val::Px(4.0),
                                                    ..default()
                                                },
                                                false,
                                            ))
                                            .with_children(|cell| {
                                                cell.spawn((
                                                    ImageNode::new(asset_server.load(icon)),
                                                    Node {
                                                        width: Val::Px(26.0),
                                                        height: Val::Px(26.0),
                                                        ..default()
                                                    },
                                                ));
                                                cell.spawn((
                                                    Text::new(label),
                                                    font.text_font(12.5),
                                                    TextColor(theme::MUTED),
                                                ));
                                                cell.spawn((
                                                    Text::new(val),
                                                    font.text_font(17.5),
                                                    TextColor(col),
                                                ));
                                            });
                                    }
                                });

                            let recaps = ending_choice_recap(&run);
                            if !recaps.is_empty() {
                                panel
                                    .spawn(Node {
                                        width: Val::Percent(100.0),
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(7.0),
                                        ..default()
                                    })
                                    .with_children(|rlist| {
                                        for recap in recaps {
                                            rlist
                                                .spawn(theme::slot_socket(
                                                    &asset_server,
                                                    Node {
                                                        width: Val::Percent(100.0),
                                                        padding: UiRect::axes(
                                                            Val::Px(14.0),
                                                            Val::Px(9.0),
                                                        ),
                                                        ..default()
                                                    },
                                                    false,
                                                ))
                                                .with_children(|rc| {
                                                    rc.spawn((
                                                        Text::new(recap),
                                                        font.text_font(15.0),
                                                        TextColor(theme::TEXT),
                                                    ));
                                                });
                                        }
                                    });
                            }

                            panel.spawn((
                                Text::new(format!(
                                    "章印：{}   |   {}",
                                    run.chapter_seal_summary(),
                                    run.chapter_vow_archive_summary()
                                )),
                                font.text_font(15.0),
                                TextColor(theme::JADE),
                            ));

                            panel
                                .spawn((
                                    Button,
                                    EndingRestartButton,
                                    theme::cinnabar_button(
                                        &asset_server,
                                        Node {
                                            padding: UiRect::axes(Val::Px(38.0), Val::Px(12.0)),
                                            margin: UiRect::top(Val::Px(4.0)),
                                            ..default()
                                        },
                                    ),
                                ))
                                .with_children(|btn| {
                                    btn.spawn((
                                        Text::new("◆ 再入轮回"),
                                        font.text_font(21.0),
                                        TextColor(theme::GOLD_BRIGHT),
                                    ));
                                });
                        });
                });
            parent.spawn((
                Text::new("↑↓ / 滚轮翻阅命盘 · 空格或点击按钮回到轮回之初"),
                font.text_font(13.5),
                TextColor(theme::MUTED),
                Node {
                    margin: UiRect::top(Val::Px(10.0)),
                    ..default()
                },
            ));
        });
}

pub fn ending_input(
    mut commands: Commands,
    mut intent: ResMut<Intent>,
    mut next: ResMut<NextState<AppState>>,
    restart_buttons: Query<&Interaction, (With<EndingRestartButton>, Changed<Interaction>)>,
) {
    for interaction in &restart_buttons {
        if *interaction == Interaction::Pressed {
            intent.confirm = true;
        }
    }
    if !intent.confirm {
        return;
    }
    intent.clear();
    commands.remove_resource::<RunState>();
    next.set(AppState::Title);
}

#[cfg(test)]
mod ui_tests {
    use super::*;
    #[test]
    fn actual_start_button_hover_does_not_start_but_press_confirms() {
        let mut app = App::new();
        app.insert_resource(Intent::default())
            .add_systems(Update, title_pointer_input);
        let button = app
            .world_mut()
            .spawn((
                Button,
                StartButton,
                Interaction::Hovered,
                BackgroundColor(theme::SURFACE),
                BorderColor::all(theme::EDGE),
            ))
            .id();
        app.update();
        assert!(!app.world().resource::<Intent>().confirm);
        app.world_mut()
            .entity_mut(button)
            .insert(Interaction::Pressed);
        app.update();
        assert!(app.world().resource::<Intent>().confirm);
    }
    #[test]
    fn ending_recap_uses_only_actual_records_and_keeps_three() {
        use super::super::narrative::{NarrativeKind, NarrativeRecord};
        let mut run = RunState::new(&mut Rng::default());
        assert!(ending_choice_recap(&run).is_empty());
        for index in 0..5 {
            run.narrative_log.push(NarrativeRecord {
                kind: NarrativeKind::Event(index),
                chapter: 0,
                title: format!("事件{index}"),
                choice: format!("选择{index}"),
                receipt: format!("【已付代价】钱财 -10 文\n【实得回礼】灵力 +{index}"),
            });
        }
        let recaps = ending_choice_recap(&run);
        assert_eq!(recaps.len(), 3);
        assert!(recaps[0].contains("事件4：选择4"));
        assert!(recaps[0].contains("灵力 +4"));
        assert!(!recaps.join("\n").contains("事件1"));
    }
}
