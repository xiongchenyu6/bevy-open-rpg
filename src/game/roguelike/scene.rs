//! Map stages (地图关卡) — the roguelike run IS the map.
//!
//! Each chapter is a chain of real walkable tile maps (authored
//! topology in `grid`). Every normal stage scatters at least three
//! objective markers (battles / events / story / rest / market / mechanisms);
//! once all are cleared the
//! glowing portal tile leads to the next stage. The chapter's final stage is
//! the boss map: a single demon gate. Battles hop out to `AppState::Battle`
//! and return here through the Reward screen.

use bevy::asset::RenderAssetUsages;
use bevy::camera::ScalingMode;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Text2dShadow;

use super::super::animation::{self, AnimationAssets, AnimationClip, SpriteAnimation};
use super::super::battle::{EncounterZone, PendingEncounter};
use super::super::core::{GameFont, Intent, MAP_H, MAP_W, PlayerStats, Rng, TILE, tile_to_world};
use super::super::lighting::{self, LightingAssets};
use super::super::motion::{self, MotionId, MotionState2d};
use super::super::journey::{Companion, MapKind};
use super::event::RunDialogue;
use super::graph::NodeKind;
use super::grid::{GridAssets, MapData, TerrainMaterial, Tile, spawn_terrain_map};
use super::{FightRank, RunState, battle_mods_for, encounter_kind_for};
use super::{dialogue_ui, puzzle};
use crate::game::state::AppState;
use crate::game::ui as theme;

const HERO_SIZE: f32 = 68.0;
const COMPANION_SIZE: f32 = 66.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ArchitectureRole {
    Body,
    Plinth,
    Shadow,
    Light,
    Prop,
}

#[derive(Component, Clone, Copy)]
pub struct SceneArchitecture {
    foot_row: i32,
    top_row: i32,
    left_col: i32,
    right_col: i32,
    walkover: bool,
    role: ArchitectureRole,
}

pub fn update_architecture_depth(
    scene: Option<Res<RunSceneState>>,
    mut buildings: Query<(
        &SceneArchitecture,
        &mut Transform,
        &mut Visibility,
        &mut Sprite,
    )>,
) {
    let Some(scene) = scene else { return };
    for (building, mut transform, mut visibility, mut sprite) in &mut buildings {
        let known = (building.top_row..=building.foot_row).any(|row| {
            (building.left_col..=building.right_col).any(|col| run_fog_known(&scene, col, row))
        });
        *visibility = if known {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        transform.translation.z = match building.role {
            ArchitectureRole::Plinth => 0.6,
            ArchitectureRole::Shadow => 1.0,
            ArchitectureRole::Light => 4.0,
            ArchitectureRole::Prop => 7.2,
            ArchitectureRole::Body => {
                if !building.walkover && scene.row < building.foot_row {
                    12.0
                } else {
                    7.0
                }
            }
        };
        if building.role == ArchitectureRole::Body {
            let covers_hero = !building.walkover
                && scene.row < building.foot_row
                && scene.row >= building.top_row - 5
                && (building.left_col..=building.right_col).contains(&scene.col);
            let alpha = if covers_hero { 0.55 } else { 1.0 };
            if sprite.color.alpha() != alpha {
                sprite.color = sprite.color.with_alpha(alpha);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Resources / components
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct SceneMarker {
    pub kind: NodeKind,
    pub col: i32,
    pub row: i32,
    pub cleared: bool,
}

impl SceneMarker {
    /// Visited guides stop attracting navigation but remain available to talk.
    pub fn is_visitable(&self) -> bool {
        self.kind == NodeKind::Guide || !self.cleared
    }
}

/// The current map stage. Persists across battles (the scene rebuilds from it
/// on re-entry); replaced by `advance_stage` when moving to the next map.
/// Public fields let the capture driver steer the hero along `flow`.
#[derive(Resource, Default)]
pub struct RunSceneState {
    pub map: MapKind,
    /// Procedurally generated terrain for this stage (persists across
    /// battles so the scene rebuilds identically).
    pub tiles: Vec<Vec<Tile>>,
    /// Exploration memory for this generated stage. Current vision clears the
    /// fog; previously visited cells stay dim instead of becoming hidden again.
    pub revealed: Vec<Vec<bool>>,
    /// Hero grid position; col < 0 means "use the map's spawn point".
    pub col: i32,
    pub row: i32,
    pub facing_left: bool,
    pub markers: Vec<SceneMarker>,
    /// Portal tiles of this map (exit to the next stage).
    pub portals: Vec<(i32, i32)>,
    /// Multi-source BFS distance to the nearest active target (uncleared
    /// marker, or the portal once all are cleared). u16::MAX = unreachable.
    pub flow: Vec<Vec<u16>>,
    /// 瘴气毒格:踩上扣血(可反复),绕路与否是玩家的取舍。
    pub hazards: Vec<(i32, i32)>,
    /// One-shot authored route intro for this generated stage.
    pub intro_shown: bool,
    /// The marker whose battle is under way; grass encounters have none.
    /// Never saved: a run resumed from a checkpoint is not in a battle.
    pub battle_marker: Option<usize>,
    /// The stage's chest has shown itself to be a mimic and is still alive.
    pub mimic_awake: bool,
    pub cooldown: f32,
}

impl RunSceneState {
    /// Settle the marker the battle was fought for: a win completes it, a flight
    /// leaves it standing so the player can try again.
    pub fn finish_battle(&mut self, won: bool) {
        let Some(index) = self.battle_marker.take() else {
            return;
        };
        if won {
            self.mimic_awake &= self.markers[index].kind != NodeKind::Chest;
            self.markers[index].cleared = true;
            let map = MapData::generated(self.map, self.tiles.clone());
            recompute_flow(self, &map);
        }
    }
}

#[derive(Resource)]
pub struct RunSceneMap(pub MapData);

#[derive(Component)]
pub struct SceneHero;

#[derive(Component)]
pub struct HeroLight;

#[derive(Component)]
pub struct SceneHazardRing {
    phase: f32,
}

#[derive(Component)]
pub struct SceneRainDrop {
    seed_x: f32,
    seed_y: f32,
    speed: f32,
}

#[derive(Component)]
pub struct SceneRainRipple {
    phase: f32,
    base_alpha: f32,
}

#[derive(Component)]
pub struct RunPartyFollower {
    companion: Companion,
    walk_grace: f32,
}

/// The single fog-of-war layer: one small texture stretched over the map.
#[derive(Component)]
pub struct RunFogOverlay {
    image: Handle<Image>,
    /// Where the clear area is centred, in cell units. It trails the hero so
    /// the fog slides instead of jumping a whole cell per step.
    eye: Vec2,
}

#[derive(Component)]
pub struct RunFoggedEntity {
    col: i32,
    row: i32,
}

#[derive(Component)]
pub struct SceneMarkerVisual(pub usize);

#[derive(Component)]
pub struct SceneMarkerGlyph {
    base_y: f32,
}

/// 章节开卷的全屏过场画,盖在地图之上、章节卡文字之下;
/// 章节卡对话一关就撤下。
#[derive(Component)]
pub struct ChapterArt;

/// 章节过场动画播放状态(16fps 顺播,末帧回卷做呼吸循环)。
#[derive(Component, Default)]
pub struct ChapterArtAnim {
    timer: f32,
    frame: usize,
}

/// 逐帧推进章节过场动画图集。
pub fn animate_chapter_art(
    time: Res<Time>,
    mut anims: Query<(&mut ChapterArtAnim, &mut ImageNode)>,
) {
    for (mut anim, mut node) in &mut anims {
        anim.timer += time.delta_secs();
        if anim.timer < 1.0 / 16.0 {
            continue;
        }
        anim.timer = 0.0;
        anim.frame = (anim.frame + 1) % 32;
        if let Some(atlas) = node.texture_atlas.as_mut() {
            atlas.index = anim.frame;
        }
    }
}

/// 章节卡对话关闭后撤下全屏过场画。
pub fn clear_chapter_art(
    mut commands: Commands,
    dialogue: Res<RunDialogue>,
    art: Query<Entity, With<ChapterArt>>,
) {
    if dialogue.active {
        return;
    }
    for e in &art {
        commands.entity(e).despawn();
    }
}

/// Transient floating text on the map (hazard damage, pickups): rises and
/// fades, then despawns.
#[derive(Component)]
pub struct SceneFloatText {
    age: f32,
}

#[derive(Component)]
pub struct HudHpFill;

#[derive(Component)]
pub struct HudMpFill;

/// One number on the vitals panel; its icon carries the meaning.
#[derive(Component, Clone, Copy)]
pub enum HudStat {
    Hp,
    Mp,
    Atk,
    Def,
    Potions,
    Gold,
}

#[derive(Component)]
pub struct MapHudRoot;

#[derive(Component, Clone, Copy)]
pub(super) enum HudPanel {
    Vitals,
    PartyStrip,
    Chapter,
    MinimapDock,
    Objective,
    Controls,
}
#[derive(Component)]
pub(super) struct HudFont {
    base: f32,
    hint: bool,
}
#[derive(Component)]
pub(super) struct HudPortrait;

#[derive(Component)]
pub struct HudTaskText;

#[derive(Component)]
pub(super) struct HudExplorePctText;

#[derive(Component, Clone, Copy)]
pub(super) struct HudMarkerChip(usize);

#[derive(Component, Clone, Copy)]
pub(super) struct HudMarkerCheck(usize);

#[derive(Component)]
pub(super) struct HudInteractBadge;

#[derive(Component)]
pub(super) struct HudInteractText;

fn hud_marker_icon_path(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Fight => "ui/icons/attack.png",
        NodeKind::Elite => "ui/icons/combo.png",
        NodeKind::Boss => "ui/icons/seal.png",
        NodeKind::Market => "ui/icons/market.png",
        NodeKind::Rest => "ui/icons/camp.png",
        NodeKind::Story => "ui/icons/story.png",
        NodeKind::Puzzle => "ui/icons/elem_light.png",
        _ => "ui/icons/event.png",
    }
}

/// The Esc inventory (行囊/修行录) overlay is open; movement pauses.
#[derive(Resource, Default)]
pub struct InventoryOpen(pub bool);

#[derive(Component)]
pub struct InventoryUi;

fn map_zone(map: MapKind) -> EncounterZone {
    match map {
        MapKind::Village => EncounterZone::Village,
        MapKind::Bamboo => EncounterZone::Bamboo,
        MapKind::Cave | MapKind::MoonEchoCorridor => EncounterZone::Cave,
        MapKind::RiverTown | MapKind::RiverReedBed => EncounterZone::RiverTown,
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => EncounterZone::PlagueVillage,
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            EncounterZone::Capital
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => EncounterZone::SouthernRoad,
        MapKind::FinalSanctum | MapKind::DreamWaterway => EncounterZone::FinalSanctum,
    }
}

fn route_contact_asset(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => "npcs/ai_herb_healer.png",
        MapKind::Bamboo => "npcs/ai_bamboo_scout.png",
        MapKind::Cave | MapKind::MoonEchoCorridor => "npcs/ai_cave_priestess.png",
        MapKind::RiverTown | MapKind::RiverReedBed => "npcs/ai_wandering_merchant.png",
        MapKind::PlagueVillage => "npcs/ai_plague_elder.png",
        MapKind::PlagueShrinePath => "npcs/ai_shrine_keeper.png",
        MapKind::Capital | MapKind::CapitalMansion => "npcs/ai_capital_envoy.png",
        MapKind::MansionMirrorGallery => "npcs/ai_mansion_spy.png",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => "npcs/ai_tribal_chief.png",
        MapKind::FinalSanctum | MapKind::DreamWaterway => "npcs/ai_final_oracle.png",
    }
}

fn route_contact_name(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => "采药婶",
        MapKind::Bamboo => "竹林斥候",
        MapKind::Cave | MapKind::MoonEchoCorridor => "洞天守阵人",
        MapKind::RiverTown | MapKind::RiverReedBed => "夜渡货郎",
        MapKind::PlagueVillage => "疫村长者",
        MapKind::PlagueShrinePath => "荒寺守铃人",
        MapKind::Capital | MapKind::CapitalMansion => "京城暗使",
        MapKind::MansionMirrorGallery => "府中线人",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => "南疆鼓使",
        MapKind::FinalSanctum | MapKind::DreamWaterway => "旧梦引路人",
    }
}

fn route_contact_clue(map: MapKind) -> &'static str {
    match map {
        MapKind::Village => "村里夜路不是没人走,只是人人都绕着湿脚印走。",
        MapKind::Bamboo => "十里坡风向变了,竹叶倒伏的地方多半藏着妖踪。",
        MapKind::Cave | MapKind::MoonEchoCorridor => "洞天灵阵听脚步声认人,别让妖气先替你报到。",
        MapKind::RiverTown | MapKind::RiverReedBed => {
            "江灯若逆水走,说明水底有人牵线,先看灯影再看路。"
        }
        MapKind::PlagueVillage => "病屋灯火忽明忽暗,药路和水脉要一起查。",
        MapKind::PlagueShrinePath => "荒寺铃声若停,瘴火便会贴着石阶往上爬。",
        MapKind::Capital | MapKind::CapitalMansion => "京城明处问不到实话,府门影子比正门更会说话。",
        MapKind::MansionMirrorGallery => "镜廊里别只信眼睛,脚下没有回声的倒影才是假路。",
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => {
            "南疆雷鼓分风、云、誓三声,抢在鼓前走的人都会迷路。"
        }
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            "旧梦不会拦人,只会把最舍不得的那一刻放在路中间。"
        }
    }
}

fn route_commission_target(scene: &RunSceneState) -> Option<NodeKind> {
    const PRIORITY: [NodeKind; 5] = [
        NodeKind::Puzzle,
        NodeKind::Story,
        NodeKind::Event,
        NodeKind::Rest,
        NodeKind::Market,
    ];
    PRIORITY.into_iter().find(|kind| {
        scene
            .markers
            .iter()
            .any(|marker| !marker.cleared && marker.kind == *kind)
    })
}

fn route_commission_reward_preview(map: MapKind) -> &'static str {
    match map {
        MapKind::Village | MapKind::Bamboo | MapKind::Cave | MapKind::MoonEchoCorridor => {
            "包扎伤处，回复气血上限的12%（不超过缺损气血）"
        }
        MapKind::RiverTown | MapKind::RiverReedBed => "渡船盘缠25文",
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => "应急药水1瓶",
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            "线索酬银35文"
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => "调息回复8点灵力（不超过缺损灵力）",
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            "回复气血上限的8%及6点灵力（不超过各自缺损）"
        }
    }
}

fn route_commission_reason(target: NodeKind) -> &'static str {
    match target {
        NodeKind::Puzzle => "破解路上的机关，让后来的人也能安全通过",
        NodeKind::Story => "听完当地人的心事，并作出你的回应",
        NodeKind::Event => "查明路上的异事，并作出你的选择",
        NodeKind::Rest => "在营地安顿队伍，选好下一战的营策",
        NodeKind::Market => "拜访集市了解补给，再向摊主告辞；不强求购买",
        _ => "查明前路情况",
    }
}

fn route_contact_dialogue(
    run: &RunState,
    map: MapKind,
    target: Option<NodeKind>,
) -> (String, Vec<String>, &'static str) {
    let beat = run.journey_beat();
    let name = route_contact_name(map);
    let title = format!("路人委托 · {name}");
    let mut lines = vec![
        format!("{name}在「{}」附近拦住你,递来一条地方线索。", beat.place),
        format!("「{}」", route_contact_clue(map)),
        format!(
            "【乡人托付】{}（{}）",
            beat.title,
            run.route_commission_receipt(),
        ),
    ];
    if let Some(target) = target {
        lines.push(format!(
            "【委托目标】{}：{}。",
            target.label(),
            route_commission_reason(target)
        ));
    } else {
        lines.push("【委托目标】这一路能托付的事已经差不多了,只剩一句地方提醒。".to_string());
    }
    lines.push(format!(
        "【约定酬谢】{}。办妥后发放；委托不挡主线界门。",
        route_commission_reward_preview(map)
    ));
    lines.push("【路况照应】每份回执还会改善本卷路况，并助你准备章末首领战。".into());
    if run.is_route_commission_completed() {
        lines.push("【已回执】这份委托已经办妥，酬谢已交付，不会再次发放。".into());
    } else if run.is_route_commission_active() {
        lines.push(format!(
            "【已接取】{}；办妥后自动回执。",
            run.route_commission_state_label()
        ));
    } else {
        lines.push("暂不接取也无妨；之后回到此处仍可领取。".into());
    }
    (title, lines, route_contact_asset(map))
}

fn grant_route_commission_reward(
    stats: &mut PlayerStats,
    map: MapKind,
    target: NodeKind,
) -> String {
    let target = target.label();
    match map {
        MapKind::Village | MapKind::Bamboo | MapKind::Cave | MapKind::MoonEchoCorridor => {
            let heal = (stats.max_hp * 12 / 100).max(1);
            let before = stats.hp;
            stats.hp = (stats.hp + heal).min(stats.max_hp);
            let healed = stats.hp - before;
            format!("【路人委托回执】{target} 已处理,对方替你包扎伤处,实际恢复 {healed} 点气血。")
        }
        MapKind::RiverTown | MapKind::RiverReedBed => {
            stats.gold += 25;
            format!("【路人委托回执】{target} 已处理,对方塞来一把船钱,钱财 +25。")
        }
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => {
            stats.potions += 1;
            format!(
                "【路人委托回执】{target} 已处理,对方分出一瓶应急药水。药水 x{}",
                stats.potions
            )
        }
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            stats.gold += 35;
            format!("【路人委托回执】{target} 已处理,线人留下封口银,钱财 +35。")
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => {
            let gain = 8;
            let before = stats.mp;
            stats.mp = (stats.mp + gain).min(stats.max_mp);
            let restored = stats.mp - before;
            format!("【路人委托回执】{target} 已处理,鼓使替你稳住灵息,实际回复灵力 {restored}。")
        }
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            let heal = (stats.max_hp * 8 / 100).max(1);
            let mp = 6;
            let before_hp = stats.hp;
            let before_mp = stats.mp;
            stats.hp = (stats.hp + heal).min(stats.max_hp);
            stats.mp = (stats.mp + mp).min(stats.max_mp);
            let healed = stats.hp - before_hp;
            let restored = stats.mp - before_mp;
            format!(
                "【路人委托回执】{target} 已处理,旧梦微光护住心神,实际回复气血 {healed},灵力 {restored}。"
            )
        }
    }
}

fn route_commission_completion_line(
    stats: &mut PlayerStats,
    run: &mut RunState,
    map: MapKind,
    kind: NodeKind,
) -> Option<String> {
    if run.complete_route_commission(kind) {
        Some(grant_route_commission_reward(stats, map, kind))
    } else {
        None
    }
}

fn push_route_commission_completion_feedback(
    lines: &mut Vec<String>,
    stats: &mut PlayerStats,
    run: &mut RunState,
    map: MapKind,
    kind: NodeKind,
) {
    if let Some(line) = route_commission_completion_line(stats, run, map, kind) {
        lines.push(line);
        lines.push(format!("【路况照应】{}", run.route_guidance_summary()));
        lines.push(format!(
            "【乡路回音】已助乡人 {} 处（路人回声 {}）",
            run.route_contacts_helped, run.route_contacts_helped
        ));
    }
}

/// Called only after an event/story/rest choice succeeds or a market visit ends.
fn route_puzzle_enabled(map: MapKind) -> bool {
    matches!(
        map,
        MapKind::MoonEchoCorridor
            | MapKind::RiverReedBed
            | MapKind::PlagueShrinePath
            | MapKind::MansionMirrorGallery
            | MapKind::ThunderDrumPath
            | MapKind::DreamWaterway
    )
}

fn route_puzzle_asset(map: MapKind) -> &'static str {
    match map {
        MapKind::MoonEchoCorridor => "props/ai_cave_crystal.png",
        MapKind::RiverReedBed => "props/ai_spirit_lantern.png",
        MapKind::PlagueShrinePath => "props/ai_shrine_statue.png",
        MapKind::MansionMirrorGallery => "props/ai_spirit_lantern.png",
        MapKind::ThunderDrumPath => "props/ai_bamboo_gate.png",
        MapKind::DreamWaterway => "props/ai_spirit_lantern.png",
        _ => "props/ai_cave_crystal.png",
    }
}

fn grant_route_puzzle_reward(stats: &mut PlayerStats, run: &mut RunState, map: MapKind) -> String {
    run.record_route_puzzle();
    match map {
        MapKind::MoonEchoCorridor => {
            stats.max_mp += 3;
            stats.mp += 3;
            "【机关回响】月华入脉,灵力上限 +3。".to_string()
        }
        MapKind::RiverReedBed => {
            stats.gold += 18;
            "【机关回响】河灯带来渡钱,钱财 +18。".to_string()
        }
        MapKind::PlagueShrinePath => {
            stats.potions += 1;
            format!("【机关回响】铃心落下一瓶清瘴药。药水 x{}", stats.potions)
        }
        MapKind::MansionMirrorGallery => {
            run.daoxin += 1;
            "【机关回响】镜影退散,道心 +1。".to_string()
        }
        MapKind::ThunderDrumPath => {
            stats.atk += 1;
            "【机关回响】雷鼓淬剑,攻击 +1。".to_string()
        }
        MapKind::DreamWaterway => {
            run.qingyuan += 1;
            let heal = (stats.max_hp * 10 / 100).max(1);
            let before = stats.hp;
            stats.hp = (stats.hp + heal).min(stats.max_hp);
            format!(
                "【机关回响】旧梦灯暖了一瞬,情缘 +1,气血 +{}。",
                stats.hp - before
            )
        }
        _ => "【机关回响】道路重新安静下来。".to_string(),
    }
}

const RUN_VISIBLE_RADIUS: f32 = 4.25;
const RUN_SEEN_FOG_ALPHA: f32 = 0.34;
const RUN_UNSEEN_FOG_ALPHA: f32 = 0.78;
/// Fog texels per map cell; linear filtering turns them into soft edges.
const RUN_FOG_TEXELS: usize = 6;
/// Width in cells of the fade between the clear area and the fog.
const RUN_FOG_FEATHER: f32 = 2.45;
/// How quickly the clear area catches up with the hero, per second.
const RUN_FOG_FOLLOW_RATE: f32 = 9.0;
const RUN_FOG_COLOR: [u8; 4] = [8, 12, 18, 0];

fn ensure_run_fog(scene: &mut RunSceneState) {
    let valid = scene.revealed.len() == MAP_H as usize
        && scene.revealed.iter().all(|row| row.len() == MAP_W as usize);
    if !valid {
        scene.revealed = vec![vec![false; MAP_W as usize]; MAP_H as usize];
    }
}

fn run_fog_visible(scene: &RunSceneState, col: i32, row: i32) -> bool {
    if scene.col < 0 || scene.row < 0 {
        return false;
    }
    let dx = (col - scene.col) as f32;
    let dy = (row - scene.row) as f32;
    dx * dx + dy * dy <= RUN_VISIBLE_RADIUS * RUN_VISIBLE_RADIUS
}

fn run_fog_revealed(scene: &RunSceneState, col: i32, row: i32) -> bool {
    if !(0..MAP_W).contains(&col) || !(0..MAP_H).contains(&row) {
        return false;
    }
    scene
        .revealed
        .get(row as usize)
        .and_then(|row| row.get(col as usize))
        .copied()
        .unwrap_or(false)
}

/// Fog opacity at a point given in cell units (cell centres are integers).
/// Remembered and unseen cells are interpolated, and the clear area around
/// `eye` fades out over more than a cell, so no edge follows the grid.
fn run_fog_alpha_at(scene: &RunSceneState, point: Vec2, eye: Vec2) -> f32 {
    let memory = |col: i32, row: i32| {
        let col = col.clamp(0, MAP_W - 1);
        let row = row.clamp(0, MAP_H - 1);
        if run_fog_revealed(scene, col, row) {
            RUN_SEEN_FOG_ALPHA
        } else {
            RUN_UNSEEN_FOG_ALPHA
        }
    };
    let base = point.floor();
    let blend = point - base;
    let blend = blend * blend * (Vec2::splat(3.0) - 2.0 * blend);
    let (col, row) = (base.x as i32, base.y as i32);
    let top = memory(col, row).lerp(memory(col + 1, row), blend.x);
    let bottom = memory(col, row + 1).lerp(memory(col + 1, row + 1), blend.x);
    let remembered = top.lerp(bottom, blend.y);

    // A slow ripple keeps the rim of the clear area from being a perfect circle.
    let ripple =
        0.22 * (point.x * 1.7 + point.y * 0.9).sin() * (point.y * 1.3 - point.x * 0.6).cos();
    let distance = point.distance(eye) + ripple;
    let outside = ((distance - (RUN_VISIBLE_RADIUS - RUN_FOG_FEATHER)) / (RUN_FOG_FEATHER + 0.35))
        .clamp(0.0, 1.0);
    remembered * outside * outside * (3.0 - 2.0 * outside)
}

fn paint_run_fog(image: &mut Image, scene: &RunSceneState, eye: Vec2) {
    let width = MAP_W as usize * RUN_FOG_TEXELS;
    let data = image
        .data
        .as_mut()
        .expect("the fog texture is kept in the main world");
    for (index, texel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let point = Vec2::new((index % width) as f32, (index / width) as f32);
        let cell = (point + Vec2::splat(0.5)) / RUN_FOG_TEXELS as f32 - Vec2::splat(0.5);
        texel[3] = (run_fog_alpha_at(scene, cell, eye) * 255.0).round() as u8;
    }
}

fn run_fog_known(scene: &RunSceneState, col: i32, row: i32) -> bool {
    run_fog_visible(scene, col, row) || run_fog_revealed(scene, col, row)
}

fn run_fog_entity_visibility(scene: &RunSceneState, col: i32, row: i32) -> Visibility {
    if run_fog_known(scene, col, row) {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

fn reveal_run_fog(scene: &mut RunSceneState) -> bool {
    if scene.col < 0 || scene.row < 0 {
        return false;
    }
    ensure_run_fog(scene);
    let mut changed = false;
    let radius2 = RUN_VISIBLE_RADIUS * RUN_VISIBLE_RADIUS;
    let min_col = (scene.col - RUN_VISIBLE_RADIUS.ceil() as i32).max(0);
    let max_col = (scene.col + RUN_VISIBLE_RADIUS.ceil() as i32).min(MAP_W - 1);
    let min_row = (scene.row - RUN_VISIBLE_RADIUS.ceil() as i32).max(0);
    let max_row = (scene.row + RUN_VISIBLE_RADIUS.ceil() as i32).min(MAP_H - 1);

    for row in min_row..=max_row {
        for col in min_col..=max_col {
            let dx = (col - scene.col) as f32;
            let dy = (row - scene.row) as f32;
            if dx * dx + dy * dy > radius2 {
                continue;
            }
            let cell = &mut scene.revealed[row as usize][col as usize];
            if !*cell {
                *cell = true;
                changed = true;
            }
        }
    }
    changed
}

/// An icon and its number; the name of the stat lives in the tooltip.
fn stat_chip(
    row: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    font: &GameFont,
    stat: HudStat,
    icon: &str,
    tip: &'static str,
) {
    row.spawn((
        Node {
            column_gap: Val::Px(5.0),
            align_items: AlignItems::Center,
            ..default()
        },
        Interaction::None,
        theme::Tooltip(tip),
    ))
    .with_children(|chip| {
        chip.spawn((
            ImageNode::new(assets.load(format!("ui/icons/{icon}.png"))),
            Node {
                width: Val::Px(20.0),
                height: Val::Px(20.0),
                ..default()
            },
        ));
        chip.spawn((
            stat,
            Text::new(""),
            HudFont {
                base: 15.0,
                hint: false,
            },
            font.text_font(15.0),
            TextColor(theme::TEXT),
        ));
    });
}

fn spawn_run_fog(commands: &mut Commands, images: &mut Assets<Image>, scene: &RunSceneState) {
    let eye = Vec2::new(scene.col as f32, scene.row as f32);
    let mut image = Image::new_fill(
        Extent3d {
            width: (MAP_W as usize * RUN_FOG_TEXELS) as u32,
            height: (MAP_H as usize * RUN_FOG_TEXELS) as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &RUN_FOG_COLOR,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    paint_run_fog(&mut image, scene, eye);
    let image = images.add(image);
    commands.spawn((
        RunFogOverlay {
            image: image.clone(),
            eye,
        },
        Sprite {
            image,
            custom_size: Some(Vec2::new(MAP_W as f32 * TILE, MAP_H as f32 * TILE)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 18.0),
        DespawnOnExit(AppState::RunScene),
    ));
}

pub fn update_run_fog(
    time: Res<Time>,
    scene: Option<ResMut<RunSceneState>>,
    mut images: ResMut<Assets<Image>>,
    mut overlays: Query<&mut RunFogOverlay>,
    mut fogged: Query<(&RunFoggedEntity, &mut Visibility)>,
) {
    let Some(mut scene) = scene else { return };
    let revealed = reveal_run_fog(&mut scene);
    let hero = Vec2::new(scene.col as f32, scene.row as f32);
    for mut overlay in &mut overlays {
        let gap = hero - overlay.eye;
        if !revealed && gap == Vec2::ZERO {
            continue;
        }
        // Close most of the gap each frame; snap once it is imperceptible.
        let step = 1.0 - (-time.delta_secs() * RUN_FOG_FOLLOW_RATE).exp();
        overlay.eye = if gap.length() < 0.01 {
            hero
        } else {
            overlay.eye + gap * step
        };
        if let Some(mut image) = images.get_mut(&overlay.image) {
            paint_run_fog(&mut image, &scene, overlay.eye);
        }
    }
    for (fogged, mut visibility) in &mut fogged {
        *visibility = run_fog_entity_visibility(&scene, fogged.col, fogged.row);
    }
}

/// Taking the pending receipt makes repeated settlement harmless.
pub(super) fn settle_route_commission(
    dialogue: &mut RunDialogue,
    stats: &mut PlayerStats,
    run: &mut RunState,
) {
    if let Some((map, kind)) = dialogue.pending_commission.take() {
        push_route_commission_completion_feedback(&mut dialogue.lines, stats, run, map, kind);
    }
}

fn stage_has_rain(chapter: usize, stage: usize, map: MapKind) -> bool {
    (chapter == 0 && stage <= 1)
        || chapter == 3
        || matches!(map, MapKind::PlagueVillage | MapKind::PlagueShrinePath)
        || (chapter == 6 && stage == 6)
}

fn shortest_walkable_path(map: &MapData, start: (i32, i32), goal: (i32, i32)) -> Vec<(i32, i32)> {
    if !map.at(start.0, start.1).walkable() || !map.at(goal.0, goal.1).walkable() {
        return Vec::new();
    }
    let mut prev: Vec<Vec<Option<(i32, i32)>>> = vec![vec![None; MAP_W as usize]; MAP_H as usize];
    let mut visited = vec![vec![false; MAP_W as usize]; MAP_H as usize];
    let mut queue = std::collections::VecDeque::from([start]);
    visited[start.1 as usize][start.0 as usize] = true;

    while let Some((c, r)) = queue.pop_front() {
        if (c, r) == goal {
            break;
        }
        for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nc, nr) = (c + dc, r + dr);
            if !(0..MAP_W).contains(&nc) || !(0..MAP_H).contains(&nr) {
                continue;
            }
            if !visited[nr as usize][nc as usize] && map.at(nc, nr).walkable() {
                visited[nr as usize][nc as usize] = true;
                prev[nr as usize][nc as usize] = Some((c, r));
                queue.push_back((nc, nr));
            }
        }
    }

    if !visited[goal.1 as usize][goal.0 as usize] {
        return Vec::new();
    }
    let mut path = Vec::new();
    let mut cur = goal;
    while cur != start {
        path.push(cur);
        let Some(parent) = prev[cur.1 as usize][cur.0 as usize] else {
            break;
        };
        cur = parent;
    }
    path.push(start);
    path.reverse();
    path
}

/// Multi-source BFS over walkable tiles; sources start at distance 0.
fn distance_field(map: &MapData, sources: &[(i32, i32)]) -> Vec<Vec<u16>> {
    let mut dist = vec![vec![u16::MAX; MAP_W as usize]; MAP_H as usize];
    let mut queue = std::collections::VecDeque::new();
    for &(c, r) in sources {
        if c >= 0 && r >= 0 && c < MAP_W && r < MAP_H {
            dist[r as usize][c as usize] = 0;
            queue.push_back((c, r));
        }
    }
    while let Some((c, r)) = queue.pop_front() {
        let d = dist[r as usize][c as usize];
        for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nc, nr) = (c + dc, r + dr);
            if nc < 0 || nr < 0 || nc >= MAP_W || nr >= MAP_H {
                continue;
            }
            if !map.at(nc, nr).walkable() {
                continue;
            }
            if dist[nr as usize][nc as usize] == u16::MAX {
                dist[nr as usize][nc as usize] = d + 1;
                queue.push_back((nc, nr));
            }
        }
    }
    dist
}

/// Recompute the steering field: toward uncleared markers, else the portal.
pub(super) fn recompute_flow(scene: &mut RunSceneState, map: &MapData) {
    let targets: Vec<(i32, i32)> = if scene.markers.iter().any(|m| !m.cleared) {
        scene
            .markers
            .iter()
            .filter(|m| !m.cleared)
            .map(|m| (m.col, m.row))
            .collect()
    } else {
        scene.portals.clone()
    };
    scene.flow = distance_field(map, &targets);
}

/// Build a stage's flow field from scratch (used by capture presets that
/// hand-craft a `RunSceneState`). Nudges markers off unwalkable tiles.
pub fn seed_flow(scene: &mut RunSceneState) {
    if scene.tiles.is_empty() {
        scene.tiles = MapData::build(scene.map).tiles;
    }
    let map = MapData::generated(scene.map, scene.tiles.clone());
    for marker in &mut scene.markers {
        if !map.at(marker.col, marker.row).walkable() {
            'search: for radius in 1..10 {
                for dr in -radius..=radius {
                    for dc in -radius..=radius {
                        if map.at(marker.col + dc, marker.row + dr).walkable() {
                            marker.col += dc;
                            marker.row += dr;
                            break 'search;
                        }
                    }
                }
            }
        }
    }
    recompute_flow(scene, &map);
}

// ---------------------------------------------------------------------------
// Stage generation (runs on the `NodeMap` hop state)
// ---------------------------------------------------------------------------

#[path = "scene_layout.rs"]
mod layout;
#[path = "scene_places.rs"]
mod places;
use layout::generate_stage_tiles;
#[cfg(test)]
use layout::stage_exploration_span;

/// Roll a marker kind for a normal stage.
fn roll_marker_kind(rng: &mut Rng, stage: usize) -> NodeKind {
    let roll = rng.unit();
    if stage >= 1 && roll < 0.14 {
        NodeKind::Elite
    } else if roll < 0.52 {
        NodeKind::Fight
    } else if roll < 0.76 {
        NodeKind::Event
    } else if roll < 0.88 {
        NodeKind::Rest
    } else {
        NodeKind::Market
    }
}

fn is_hud_corner_occluded(col: i32, row: i32) -> bool {
    (col <= 7 && row <= 3)
        || (col >= MAP_W - 8 && row <= 2)
        || (col <= 10 && row >= MAP_H - 3)
        || (col >= MAP_W - 10 && row >= MAP_H - 2)
}

fn try_place_marker_in_pool(
    markers: &mut Vec<SceneMarker>,
    pool: &[(i32, i32)],
    rng: &mut Rng,
    kind: NodeKind,
    min_gap: i32,
) -> bool {
    if pool.is_empty() {
        return false;
    }

    let gaps = [min_gap, min_gap.min(5), 3, 0];
    for gap in gaps {
        for _ in 0..400 {
            let pick = pool[rng.range(0, pool.len() as i32 - 1) as usize];
            let spread = markers
                .iter()
                .all(|m| (m.col - pick.0).abs() + (m.row - pick.1).abs() >= gap);
            if spread {
                markers.push(SceneMarker {
                    kind,
                    col: pick.0,
                    row: pick.1,
                    cleared: false,
                });
                return true;
            }
        }

        if let Some(&(col, row)) = pool.iter().find(|&&(col, row)| {
            markers
                .iter()
                .all(|m| (m.col - col).abs() + (m.row - row).abs() >= gap)
        }) {
            markers.push(SceneMarker {
                kind,
                col,
                row,
                cleared: false,
            });
            return true;
        }
    }

    false
}

fn place_marker(
    markers: &mut Vec<SceneMarker>,
    candidates: &[(i32, i32)],
    rng: &mut Rng,
    kind: NodeKind,
    min_gap: i32,
) -> bool {
    if candidates.is_empty() {
        return false;
    }
    let safe_candidates: Vec<(i32, i32)> = candidates
        .iter()
        .copied()
        .filter(|&(col, row)| !is_hud_corner_occluded(col, row))
        .collect();
    if try_place_marker_in_pool(markers, &safe_candidates, rng, kind, min_gap) {
        return true;
    }
    try_place_marker_in_pool(markers, candidates, rng, kind, min_gap)
}

/// Build the next stage into `RunSceneState` and enter the scene.
pub fn advance_stage(
    mut commands: Commands,
    run: Option<ResMut<RunState>>,
    mut stats: ResMut<PlayerStats>,
    mut rng: ResMut<Rng>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(mut run) = run else {
        next.set(AppState::Title);
        return;
    };
    #[cfg(target_arch = "wasm32")]
    if !crate::game::web_runtime::chapter_ready(run.chapter, true) {
        return;
    }
    // 贪泉纹的代价:每程入图先失血。
    let toll = run.hex_stage_hp_loss();
    if toll > 0 {
        stats.hp = (stats.hp - toll).max(1);
    }
    run.accept_journey_task();
    let map_kind = run.roll_map();
    let layout_variant = run.chapter * 16 + run.stage;
    let mut tiles = generate_stage_tiles(map_kind, layout_variant, &mut rng);

    // A recognizable road entrance is preferable to a random courtyard corner.
    let mut spawn = (1, MAP_H / 2);
    'spawn: for c in 1..MAP_W {
        let mut rows: Vec<i32> = (1..MAP_H - 1).collect();
        // shuffle-ish: random start offset
        let off = rng.range(0, rows.len() as i32 - 1) as usize;
        rows.rotate_left(off);
        for r in rows {
            if tiles[r as usize][c as usize].walkable() {
                spawn = (c, r);
                break 'spawn;
            }
        }
    }
    if tiles[(MAP_H / 2) as usize][2].walkable() {
        spawn = (2, MAP_H / 2);
    }

    let map = MapData::generated(map_kind, tiles.clone());
    let from_spawn = distance_field(&map, &[spawn]);

    // Portal: the farthest reachable tile outside HUD safe-area corners becomes the exit gate
    // (falling back to unrestricted farthest tile only if every reachable tile lies in a corner).
    let mut portal = spawn;
    let mut best_safe_d = 0u16;
    let mut fallback_portal = spawn;
    let mut best_any_d = 0u16;
    for r in 0..MAP_H {
        for c in 0..MAP_W {
            let d = from_spawn[r as usize][c as usize];
            if d == u16::MAX {
                continue;
            }
            if d > best_any_d {
                best_any_d = d;
                fallback_portal = (c, r);
            }
            if !is_hud_corner_occluded(c, r) && d > best_safe_d {
                best_safe_d = d;
                portal = (c, r);
            }
        }
    }
    if best_safe_d == 0 {
        portal = fallback_portal;
    }
    tiles[portal.1 as usize][portal.0 as usize] = Tile::Portal;

    // Marker candidates: reachable, away from both spawn and portal.
    let mut candidates: Vec<(i32, i32)> = Vec::new();
    let architecture = places::landmarks(map_kind, layout_variant);
    for r in 0..MAP_H {
        for c in 0..MAP_W {
            let d = from_spawn[r as usize][c as usize];
            let dp = (c - portal.0).abs() + (r - portal.1).abs();
            if d != u16::MAX
                && d >= 6
                && dp >= 4
                && tiles[r as usize][c as usize].walkable()
                && !architecture
                    .iter()
                    .any(|building| building.overhang_contains(c, r))
            {
                candidates.push((c, r));
            }
        }
    }

    let mut markers: Vec<SceneMarker> = Vec::new();
    if run.is_boss_stage() {
        // Boss map: the gate replaces the portal at the farthest tile.
        tiles[portal.1 as usize][portal.0 as usize] = Tile::Path;
        markers.push(SceneMarker {
            kind: NodeKind::Boss,
            col: portal.0,
            row: portal.1,
            cleared: false,
        });
    } else {
        let planned_markers = run.journey_marker_plan().to_vec();
        for kind in planned_markers.iter().copied() {
            if kind == NodeKind::Boss {
                continue;
            }
            if let Some((col, row)) = places::anchor_tile_for_marker(
                kind,
                map_kind,
                layout_variant,
                &tiles,
                &from_spawn,
                portal,
                &markers,
            ) {
                markers.push(SceneMarker {
                    kind,
                    col,
                    row,
                    cleared: false,
                });
                continue;
            }
            place_marker(&mut markers, &candidates, &mut rng, kind, 8);
        }

        // A small amount of surprise preserves replay variance without
        // overriding the authored journey pacing.
        if markers.len() < 4 && rng.chance(0.30) {
            let kind = roll_marker_kind(&mut rng, run.stage);
            if let Some((col, row)) = places::anchor_tile_for_marker(
                kind,
                map_kind,
                layout_variant,
                &tiles,
                &from_spawn,
                portal,
                &markers,
            ) {
                markers.push(SceneMarker {
                    kind,
                    col,
                    row,
                    cleared: false,
                });
            } else {
                place_marker(&mut markers, &candidates, &mut rng, kind, 6);
            }
        }

        if route_puzzle_enabled(map_kind) {
            place_marker(&mut markers, &candidates, &mut rng, NodeKind::Puzzle, 7);
        }

        // Optional visible route life: one local contact plus loot / spring
        // detours. They add RPG texture and supplies, but never block the gate.
        place_marker(&mut markers, &candidates, &mut rng, NodeKind::Guide, 6);
        for (kind, chance) in [(NodeKind::Chest, 0.55), (NodeKind::Spring, 0.40)] {
            if !rng.chance(chance) {
                continue;
            }
            place_marker(&mut markers, &candidates, &mut rng, kind, 5);
        }
    }

    // The first story must be visible before a newcomer has learned the map,
    // positioned along the approach toward the inn rather than under top-left HUD.
    if run.chapter == 0 && run.stage == 0 {
        if let Some(index) = markers.iter().position(|m| m.kind == NodeKind::Story) {
            let nearby = (6..=10)
                .flat_map(|r| (4..MAP_W - 1).map(move |c| (c, r)))
                .chain((1..MAP_H - 1).flat_map(|r| (1..MAP_W - 1).map(move |c| (c, r))))
                .find(|&(c, r)| {
                    let distance = from_spawn[r as usize][c as usize];
                    (2..=3).contains(&distance)
                        && tiles[r as usize][c as usize].walkable()
                        && !markers.iter().any(|m| (m.col, m.row) == (c, r))
                        && (c, r) != portal
                });
            if let Some((col, row)) = nearby {
                markers[index].col = col;
                markers[index].row = row;
            }
        }
    }

    // 瘴气毒格:少量散布在可达路面上,避开地标门前与交互点,且彼此拉开间距。
    let mut hazards: Vec<(i32, i32)> = Vec::new();
    if !run.is_boss_stage() {
        let want = if run.chapter == 0 && run.stage == 0 {
            2
        } else {
            rng.range(3, 4)
        };
        let mut guard = 0;
        while (hazards.len() as i32) < want && guard < 360 {
            guard += 1;
            let c = rng.range(3, MAP_W - 4);
            let r = rng.range(2, MAP_H - 3);
            let d = from_spawn[r as usize][c as usize];
            if d == u16::MAX || d < 5 {
                continue;
            }
            if tiles[r as usize][c as usize] != Tile::Path {
                continue;
            }
            if (c - portal.0).abs() + (r - portal.1).abs() < 3
                || places::is_landmark_front_anchor(map_kind, layout_variant, c, r)
                || architecture
                    .iter()
                    .any(|building| building.overhang_contains(c, r))
                || markers
                    .iter()
                    .any(|m| (m.col - c).abs() + (m.row - r).abs() <= 2)
                || hazards
                    .iter()
                    .any(|&(hc, hr)| (hc - c).abs() + (hr - r).abs() < 4)
                || is_hud_corner_occluded(c, r)
            {
                continue;
            }
            hazards.push((c, r));
        }
    }

    let portals = if run.is_boss_stage() {
        Vec::new()
    } else {
        vec![portal]
    };
    let mut scene = RunSceneState {
        map: map_kind,
        tiles,
        revealed: Vec::new(),
        col: spawn.0,
        row: spawn.1,
        facing_left: false,
        markers,
        portals,
        flow: Vec::new(),
        hazards,
        ..default()
    };
    let map = MapData::generated(map_kind, scene.tiles.clone());
    recompute_flow(&mut scene, &map);
    commands.insert_resource(scene);
    next.set(AppState::RunScene);
}

// ---------------------------------------------------------------------------
// Scene setup (also re-runs after returning from a battle)
// ---------------------------------------------------------------------------

pub(crate) fn spawn_run_scene(
    mut commands: Commands,
    font: Res<GameFont>,
    assets: Res<GridAssets>,
    anims: Res<AnimationAssets>,
    lights: Res<LightingAssets>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut terrain_materials: ResMut<Assets<TerrainMaterial>>,
    mut images: ResMut<Assets<Image>>,
    run: Option<ResMut<RunState>>,
    scene: Option<ResMut<RunSceneState>>,
    mut dialogue: ResMut<RunDialogue>,
    mut next: ResMut<NextState<AppState>>,
) {
    let (Some(mut run), Some(mut scene)) = (run, scene) else {
        next.set(AppState::Title);
        return;
    };
    let scope = || DespawnOnExit(AppState::RunScene);
    if scene.tiles.is_empty() {
        scene.tiles = MapData::build(scene.map).tiles;
    }
    let map = MapData::generated(scene.map, scene.tiles.clone());

    // Gameplay remains tile-based, but one map-level material samples all
    // terrain in world space and feathers wall/grass/water boundaries.
    spawn_terrain_map(
        &mut commands,
        &mut meshes,
        &mut terrain_materials,
        &mut images,
        &assets,
        &map,
        0.62,
        AppState::RunScene,
    );

    places::spawn(
        &mut commands,
        &asset_server,
        &lights,
        &scene,
        run.chapter * 16 + run.stage,
    );

    let rainy = stage_has_rain(run.chapter, run.stage, scene.map);
    let fill_color = if rainy {
        Color::srgba(0.64, 0.78, 1.0, 0.11)
    } else {
        Color::srgba(0.80, 0.86, 1.0, 0.10)
    };
    // Soft fill lights so the whole map reads clearly.
    for (fx, fy) in [(0.22, 0.28), (0.78, 0.28), (0.22, 0.74), (0.78, 0.74)] {
        let p = tile_to_world((MAP_W as f32 * fx) as i32, (MAP_H as f32 * fy) as i32);
        lighting::spawn_light(
            &mut commands,
            &lights,
            Vec3::new(p.x, p.y, 3.0),
            TILE * 11.0,
            fill_color,
            AppState::RunScene,
        );
    }

    // Hero (fresh stage: start at the map's spawn point).
    if scene.col < 0 {
        let (c, r) = map.spawn();
        scene.col = c;
        scene.row = r;
    }
    scene.cooldown = 0.0;
    ensure_run_fog(&mut scene);
    reveal_run_fog(&mut scene);
    let p = tile_to_world(scene.col, scene.row);
    let hero = animation::spawn_animated_sprite(
        &mut commands,
        &anims,
        AnimationClip::HeroIdle,
        Vec3::new(p.x, p.y, 10.0),
        Vec2::splat(HERO_SIZE),
        AppState::RunScene,
    );
    commands
        .entity(hero)
        .insert((SceneHero, MotionState2d::new(MotionId::IdleCalm, 1.0)));
    let shadow = theme::contact_shadow(
        &mut commands,
        &asset_server,
        Vec3::new(p.x, p.y - 25.0, 8.5),
        42.0,
        AppState::RunScene,
    );
    commands
        .entity(shadow)
        .insert(theme::ShadowAnchor::top_down(hero, Vec2::new(0.0, -25.0)));
    let hero_light = lighting::spawn_light(
        &mut commands,
        &lights,
        Vec3::new(p.x, p.y, 4.0),
        TILE * 3.8,
        Color::srgba(1.0, 0.88, 0.56, 0.20),
        AppState::RunScene,
    );
    commands.entity(hero_light).insert(HeroLight);

    // Markers.
    let layout_variant = run.chapter * 16 + run.stage;
    for (index, marker) in scene.markers.iter().enumerate() {
        if !marker.is_visitable() {
            continue;
        }
        spawn_marker_visual(
            &mut commands,
            &font,
            &lights,
            &asset_server,
            &scene,
            layout_variant,
            index,
            marker,
        );
    }

    // 瘴气毒格:深色毒沼底 + 紫翠符环 + 「瘴」字警示,任何地表下都清晰可辨。
    for (idx, &(c, r)) in scene.hazards.iter().enumerate() {
        let p = tile_to_world(c, r);
        let vis = run_fog_entity_visibility(&scene, c, r);
        commands.spawn((
            Sprite {
                image: asset_server.load("effects/contact_shadow.png"),
                color: Color::srgba(0.12, 0.02, 0.18, 0.84),
                custom_size: Some(Vec2::new(42.0, 30.0)),
                ..default()
            },
            RunFoggedEntity { col: c, row: r },
            vis,
            Transform::from_xyz(p.x, p.y - 2.0, 2.2),
            scope(),
        ));
        commands.spawn((
            SceneHazardRing {
                phase: idx as f32 * 1.37,
            },
            Sprite {
                image: asset_server.load("effects/spell-ring-wide.png"),
                color: Color::srgba(0.70, 0.32, 0.90, 0.68),
                custom_size: Some(Vec2::splat(34.0)),
                ..default()
            },
            RunFoggedEntity { col: c, row: r },
            vis,
            Transform::from_xyz(p.x, p.y, 2.4),
            scope(),
        ));
        commands.spawn((
            Sprite {
                image: lights.orb.clone(),
                color: Color::srgba(0.52, 0.96, 0.74, 0.48),
                custom_size: Some(Vec2::splat(30.0)),
                ..default()
            },
            RunFoggedEntity { col: c, row: r },
            vis,
            Transform::from_xyz(p.x, p.y, 2.5),
            scope(),
        ));
        commands.spawn((
            Text2d::new("瘴"),
            font.text_font(12.0),
            TextColor(Color::srgba(0.95, 0.82, 1.0, 0.92)),
            Text2dShadow {
                offset: Vec2::new(1.0, -1.0),
                color: Color::srgba(0.06, 0.0, 0.10, 0.95),
            },
            RunFoggedEntity { col: c, row: r },
            vis,
            Transform::from_xyz(p.x, p.y + 1.0, 2.6),
            scope(),
        ));
    }

    // The stage exit: a weathered spirit gate (界门) standing over the
    // portal tile, wrapped in teal light.
    for &(c, r) in &scene.portals {
        let p = tile_to_world(c, r);
        commands.spawn((
            Sprite {
                image: asset_server.load("props/ai_spirit_gate.png"),
                custom_size: Some(Vec2::new(86.0, 92.0)),
                ..default()
            },
            RunFoggedEntity { col: c, row: r },
            run_fog_entity_visibility(&scene, c, r),
            Transform::from_xyz(p.x, p.y + 18.0, 9.0),
            scope(),
        ));
        let light = lighting::spawn_light(
            &mut commands,
            &lights,
            Vec3::new(p.x, p.y, 4.0),
            TILE * 3.2,
            Color::srgba(0.45, 0.95, 1.0, 0.42),
            AppState::RunScene,
        );
        commands.entity(light).insert((
            RunFoggedEntity { col: c, row: r },
            run_fog_entity_visibility(&scene, c, r),
        ));
    }

    // Opening stage visual clue: damp muddy footprints leading from the inn
    // courtyard toward the story guest and the lurking demon encounter.
    if run.chapter == 0 && run.stage == 0 {
        let inn_origin = (6..=10)
            .flat_map(|r| (5..=9).map(move |c| (c, r)))
            .find(|&(c, r)| map.at(c, r).walkable())
            .unwrap_or((scene.col, scene.row));
        let mut seen_tracks = std::collections::HashSet::new();
        for kind in [NodeKind::Story, NodeKind::Fight] {
            if let Some(target) = scene.markers.iter().find(|m| m.kind == kind && !m.cleared) {
                let path = shortest_walkable_path(&map, inn_origin, (target.col, target.row));
                for window in path.windows(2) {
                    let (c0, r0) = window[0];
                    let (c1, r1) = window[1];
                    if (c0, r0) == (target.col, target.row) || !seen_tracks.insert((c0, r0)) {
                        continue;
                    }
                    let wp = tile_to_world(c0, r0);
                    let dx = (c1 - c0) as f32;
                    let dy = (r0 - r1) as f32;
                    let angle = dy.atan2(dx) - std::f32::consts::FRAC_PI_2;
                    commands.spawn((
                        Sprite {
                            image: asset_server.load("effects/wet-footprints.png"),
                            color: Color::srgba(0.84, 0.90, 0.96, 0.85),
                            custom_size: Some(Vec2::splat(27.0)),
                            ..default()
                        },
                        RunFoggedEntity { col: c0, row: r0 },
                        run_fog_entity_visibility(&scene, c0, r0),
                        Transform::from_xyz(wp.x, wp.y - 2.0, 0.85)
                            .with_rotation(Quat::from_rotation_z(angle)),
                        scope(),
                    ));
                }
            }
        }
    }

    if rainy {
        let streak_tex = asset_server.load("effects/rain-streak.png");
        for i in 0..38 {
            let sx = ((i * 173 + 29) % 1360) as f32 - 680.0;
            let sy = ((i * 97 + 53) % 680) as f32 - 340.0;
            let speed = 410.0 + ((i * 37) % 150) as f32;
            let alpha = 0.20 + ((i * 19) % 18) as f32 * 0.01;
            let len = 36.0 + ((i * 23) % 16) as f32;
            commands.spawn((
                SceneRainDrop {
                    seed_x: sx,
                    seed_y: sy,
                    speed,
                },
                Sprite {
                    image: streak_tex.clone(),
                    color: Color::srgba(0.76, 0.88, 0.98, alpha),
                    custom_size: Some(Vec2::new(6.0, len)),
                    ..default()
                },
                Transform::from_xyz(p.x + sx, p.y + sy, 16.5)
                    .with_rotation(Quat::from_rotation_z(-0.23)),
                scope(),
            ));
        }
        let ripple_tex = asset_server.load("effects/rain-ripple.png");
        let mut ripple_count = 0usize;
        for step in 0..90 {
            if ripple_count >= 14 {
                break;
            }
            let rc = 2 + ((step * 7 + 3) % (MAP_W - 4) as usize) as i32;
            let rr = 2 + ((step * 5 + 1) % (MAP_H - 4) as usize) as i32;
            let tile = map.at(rc, rr);
            if !matches!(tile, Tile::Path | Tile::Water | Tile::Bridge) {
                continue;
            }
            let rp = tile_to_world(rc, rr);
            let base_alpha = if tile == Tile::Water { 0.42 } else { 0.28 };
            commands.spawn((
                SceneRainRipple {
                    phase: ripple_count as f32 * 0.43,
                    base_alpha,
                },
                Sprite {
                    image: ripple_tex.clone(),
                    color: Color::srgba(0.78, 0.90, 0.98, base_alpha * 0.5),
                    custom_size: Some(Vec2::new(26.0, 16.0)),
                    ..default()
                },
                RunFoggedEntity { col: rc, row: rr },
                run_fog_entity_visibility(&scene, rc, rr),
                Transform::from_xyz(rp.x, rp.y - 3.0, 1.2),
                scope(),
            ));
            ripple_count += 1;
        }
    }

    // Fog of war: unknown cells sit above landmarks and props, while the
    // hero's local light keeps the playable area clear.
    spawn_run_fog(&mut commands, &mut images, &scene);
    let minimap_handle = super::atlas_ui::create_minimap_handle(&mut images, &scene);
    commands.insert_resource(super::atlas_ui::MinimapImage(minimap_handle.clone()));

    commands.spawn(theme::vignette(&asset_server, AppState::RunScene));

    // Compact 9-slice carved-lacquer hero vitals card with sculpted glossy bars.
    commands
        .spawn((
            theme::lacquer_panel(
                &asset_server,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(18.0),
                    left: Val::Px(18.0),
                    width: Val::Px(348.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    column_gap: Val::Px(12.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
            ),
            MapHudRoot,
            HudPanel::Vitals,
            scope(),
        ))
        .with_children(|hud| {
            hud.spawn(theme::slot_socket(
                &asset_server,
                Node {
                    padding: UiRect::all(Val::Px(4.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                true,
            ))
            .with_children(|frame| {
                frame.spawn((
                    HudPortrait,
                    ImageNode::new(asset_server.load("npcs/ai_hero.png")),
                    Node {
                        width: Val::Px(54.0),
                        height: Val::Px(54.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
            });
            hud.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: Val::Px(5.0),
                ..default()
            })
            .with_children(|col| {
                let chips = Node {
                    column_gap: Val::Px(12.0),
                    align_items: AlignItems::Center,
                    ..default()
                };
                col.spawn(chips.clone()).with_children(|row| {
                    stat_chip(row, &asset_server, &font, HudStat::Hp, "health", "气血");
                    stat_chip(row, &asset_server, &font, HudStat::Mp, "spirit", "灵力");
                });
                col.spawn(theme::sculpted_bar_track(
                    &asset_server,
                    Val::Percent(100.0),
                    11.5,
                ))
                .with_children(|b| {
                    b.spawn((
                        HudHpFill,
                        theme::glossy_bar_fill(&asset_server, "ui/skins/bar_fill_hp.png"),
                    ));
                });
                col.spawn(theme::sculpted_bar_track(
                    &asset_server,
                    Val::Percent(100.0),
                    9.5,
                ))
                .with_children(|b| {
                    b.spawn((
                        HudMpFill,
                        theme::glossy_bar_fill(&asset_server, "ui/skins/bar_fill_mp.png"),
                    ));
                });
                col.spawn(chips).with_children(|row| {
                    stat_chip(
                        row,
                        &asset_server,
                        &font,
                        HudStat::Atk,
                        "atk_sword",
                        "攻击力",
                    );
                    stat_chip(
                        row,
                        &asset_server,
                        &font,
                        HudStat::Def,
                        "def_shield",
                        "防御力",
                    );
                    stat_chip(
                        row,
                        &asset_server,
                        &font,
                        HudStat::Potions,
                        "item",
                        "药水:战斗中在「物品」里饮用",
                    );
                    stat_chip(row, &asset_server, &font, HudStat::Gold, "coin", "钱财(文)");
                });
            });
        });

    // Top-Left Party Companion Avatars, Camp Tactic, Vow & Equipped Relic Strip
    let party = run.party_companions();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(130.0),
                left: Val::Px(18.0),
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                ..default()
            },
            MapHudRoot,
            HudPanel::PartyStrip,
            scope(),
        ))
        .with_children(|strip| {
            for comp in party {
                let (p_path, c_name) = match comp {
                    Companion::Linger => ("npcs/ai_linger_companion.png", "灵儿"),
                    Companion::SwordSister => ("npcs/ai_sword_sister.png", "月衡"),
                    Companion::SpiritWitch => ("npcs/ai_nanyao_companion.png", "南瑶"),
                };
                strip
                    .spawn(theme::slot_socket(
                        &asset_server,
                        Node {
                            padding: UiRect::axes(Val::Px(7.0), Val::Px(4.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        },
                        false,
                    ))
                    .with_children(|c| {
                        c.spawn((
                            ImageNode::new(asset_server.load(p_path)),
                            Node {
                                width: Val::Px(22.0),
                                height: Val::Px(22.0),
                                ..default()
                            },
                        ));
                        c.spawn((
                            Text::new(c_name),
                            font.text_font(12.0),
                            TextColor(theme::TEXT),
                        ));
                    });
            }

            if let Some(tactic) = run.active_camp_tactic {
                strip
                    .spawn(theme::slot_socket(
                        &asset_server,
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            ..default()
                        },
                        true,
                    ))
                    .with_children(|t| {
                        t.spawn((
                            ImageNode::new(asset_server.load("ui/icons/camp.png")),
                            Node {
                                width: Val::Px(16.0),
                                height: Val::Px(16.0),
                                ..default()
                            },
                        ));
                        t.spawn((
                            Text::new(format!("营策·{}", tactic.name())),
                            font.text_font(11.5),
                            TextColor(theme::JADE),
                        ));
                    });
            }

            if let Some(vow) = run.current_chapter_vow() {
                strip
                    .spawn(theme::slot_socket(
                        &asset_server,
                        Node {
                            padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(4.0),
                            ..default()
                        },
                        false,
                    ))
                    .with_children(|v| {
                        v.spawn((
                            ImageNode::new(asset_server.load("ui/icons/daoxin.png")),
                            Node {
                                width: Val::Px(16.0),
                                height: Val::Px(16.0),
                                ..default()
                            },
                        ));
                        v.spawn((
                            Text::new(vow.name()),
                            font.text_font(11.5),
                            TextColor(theme::GOLD_BRIGHT),
                        ));
                    });
            }

            let mut top_relics = run.relics.clone();
            top_relics.sort_by_key(|r| std::cmp::Reverse(r.grade()));
            for relic in top_relics.into_iter().take(3) {
                let (r_icon, _) = theme::relic_visuals(relic);
                strip
                    .spawn((
                        Interaction::default(),
                        theme::Tooltip(relic.name()),
                        theme::slot_socket(
                            &asset_server,
                            Node {
                                width: Val::Px(30.0),
                                height: Val::Px(30.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            false,
                        ),
                    ))
                    .with_children(|rc| {
                        rc.spawn((
                            ImageNode::new(asset_server.load(r_icon)),
                            Node {
                                width: Val::Px(20.0),
                                height: Val::Px(20.0),
                                ..default()
                            },
                        ));
                    });
            }
        });

    let beat = run.journey_beat();
    commands
        .spawn((
            theme::lacquer_panel(
                &asset_server,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(18.0),
                    right: Val::Px(18.0),
                    max_width: Val::Percent(44.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(11.0)),
                    column_gap: Val::Px(12.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
            ),
            MapHudRoot,
            HudPanel::Chapter,
            scope(),
        ))
        .with_children(|banner| {
            banner.spawn((
                ImageNode::new(asset_server.load("ui/icons/seal.png")),
                Node {
                    width: Val::Px(28.0),
                    height: Val::Px(28.0),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            banner
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|col| {
                    col.spawn((
                        Text::new(run.chapter_def().title),
                        HudFont {
                            base: 17.5,
                            hint: false,
                        },
                        font.text_font(17.5),
                        TextColor(theme::GOLD_BRIGHT),
                    ));
                    col.spawn((
                        Text::new(format!(
                            "{} · {} · 第 {}/{} 幕",
                            beat.title,
                            beat.place,
                            run.stage + 1,
                            run.stage_count()
                        )),
                        HudFont {
                            base: 12.5,
                            hint: false,
                        },
                        font.text_font(12.5),
                        TextColor(theme::MUTED),
                    ));
                });

            // Sculpted Cinnabar Bag / Codex button
            banner
                .spawn((
                    Button,
                    super::inventory_ui::HudBagButton,
                    theme::cinnabar_button(
                        &asset_server,
                        Node {
                            padding: UiRect::axes(Val::Px(13.0), Val::Px(6.5)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ),
                ))
                .with_children(|bag| {
                    bag.spawn((
                        ImageNode::new(asset_server.load("ui/icons/bag.png")),
                        Node {
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            ..default()
                        },
                    ));
                    bag.spawn((
                        Text::new("行囊"),
                        HudFont {
                            base: 13.0,
                            hint: false,
                        },
                        font.text_font(13.0),
                        TextColor(theme::GOLD_BRIGHT),
                    ));
                });
        });

    // Top-Right Live Xuanji Minimap + 3-Button Quick-Tab Toolbar (`命盘` / `仙术` / `舆图`)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(90.0),
                right: Val::Px(18.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(6.0),
                ..default()
            },
            MapHudRoot,
            HudPanel::MinimapDock,
            scope(),
        ))
        .with_children(|dock| {
            // Clickable Ornate Minimap Frame
            dock.spawn((
                Button,
                super::atlas_ui::HudMinimapButton,
                theme::minimap_frame(
                    &asset_server,
                    Node {
                        padding: UiRect::all(Val::Px(7.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                ),
            ))
            .with_children(|mm| {
                mm.spawn((
                    ImageNode::new(minimap_handle),
                    Node {
                        width: Val::Px(165.0),
                        height: Val::Px(88.0),
                        ..default()
                    },
                ));
                mm.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    padding: UiRect::horizontal(Val::Px(3.0)),
                    ..default()
                })
                .with_children(|meta| {
                    meta.spawn((
                        Text::new("灵识舆图 [M]"),
                        font.text_font(11.0),
                        TextColor(theme::GOLD),
                    ));
                    meta.spawn((
                        HudExplorePctText,
                        Text::new(""),
                        font.text_font(11.0),
                        TextColor(theme::JADE),
                    ));
                });
            });

            // Quick-Access RPG Dock (`命盘` / `仙术` / `舆图`)
            dock.spawn(Node {
                column_gap: Val::Px(5.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|qbar| {
                for (tab_idx, icon_p, lbl) in [
                    (0usize, "ui/icons/daoxin.png", "命盘"),
                    (1usize, "ui/icons/elem_sword.png", "仙术"),
                    (3usize, "ui/icons/story.png", "缘忆"),
                ] {
                    qbar.spawn((
                        Button,
                        super::atlas_ui::HudQuickTabButton(tab_idx),
                        theme::slot_socket(
                            &asset_server,
                            Node {
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.5)),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.0),
                                ..default()
                            },
                            false,
                        ),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            ImageNode::new(asset_server.load(icon_p)),
                            Node {
                                width: Val::Px(15.0),
                                height: Val::Px(15.0),
                                ..default()
                            },
                        ));
                        b.spawn((Text::new(lbl), font.text_font(11.5), TextColor(theme::TEXT)));
                    });
                }
            });
        });

    // Sleek Iconized Objective & Compass Plaque (replaces verbose multi-line text paragraph!)
    commands
        .spawn((
            theme::lacquer_panel(
                &asset_server,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(20.0),
                    left: Val::Px(18.0),
                    max_width: Val::Percent(44.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(11.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                },
            ),
            MapHudRoot,
            HudPanel::Objective,
            scope(),
        ))
        .with_children(|p| {
            p.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|top| {
                top.spawn((
                    ImageNode::new(asset_server.load("ui/icons/story.png")),
                    Node {
                        width: Val::Px(20.0),
                        height: Val::Px(20.0),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ));
                top.spawn((
                    Text::new(beat.objective),
                    HudFont {
                        base: 15.0,
                        hint: false,
                    },
                    font.text_font(15.0),
                    TextColor(theme::GOLD_BRIGHT),
                ));
            });

            // Visual Stage-Node Icon Checklist + Concise Compass Direction
            p.spawn(Node {
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(6.0),
                row_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|row| {
                for (m_idx, marker) in scene.markers.iter().enumerate() {
                    if marker.kind.optional() {
                        continue;
                    }
                    row.spawn((
                        HudMarkerChip(m_idx),
                        theme::slot_socket(
                            &asset_server,
                            Node {
                                padding: UiRect::axes(Val::Px(7.0), Val::Px(3.0)),
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.0),
                                ..default()
                            },
                            marker.cleared,
                        ),
                    ))
                    .with_children(|chip| {
                        chip.spawn((
                            ImageNode::new(asset_server.load(hud_marker_icon_path(marker.kind))),
                            Node {
                                width: Val::Px(15.0),
                                height: Val::Px(15.0),
                                ..default()
                            },
                        ));
                        chip.spawn((
                            HudMarkerCheck(m_idx),
                            Text::new(format!(
                                "{}{}",
                                marker.kind.label(),
                                if marker.cleared { "✓" } else { "" }
                            )),
                            font.text_font(12.0),
                            TextColor(if marker.cleared {
                                theme::GOLD_BRIGHT
                            } else {
                                theme::TEXT
                            }),
                        ));
                    });
                }

                row.spawn((
                    HudTaskText,
                    Text::new(""),
                    HudFont {
                        base: 12.5,
                        hint: false,
                    },
                    font.text_font(12.5),
                    TextColor(theme::JADE),
                ));
            });
        });

    // Bottom-Center Contextual Floating Interaction Badge (lights up beside any interactive marker!)
    commands
        .spawn((
            HudInteractBadge,
            MapHudRoot,
            theme::cinnabar_button(
                &asset_server,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(22.0),
                    left: Val::Percent(40.0),
                    right: Val::Percent(40.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    display: Display::None,
                    ..default()
                },
            ),
            scope(),
        ))
        .with_children(|b| {
            b.spawn((
                HudInteractText,
                Text::new(""),
                font.text_font(15.0),
                TextColor(theme::GOLD_BRIGHT),
            ));
        });

    commands.spawn((
        Text::new("WASD 移动 · 空格 交互 · Esc 行囊"),
        HudFont {
            base: 12.5,
            hint: true,
        },
        font.text_font(12.5),
        TextColor(theme::MUTED),
        theme::header_plaque(
            &asset_server,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(20.0),
                right: Val::Px(18.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)),
                ..default()
            },
        ),
        MapHudRoot,
        HudPanel::Controls,
        scope(),
    ));

    // Dialogue overlay (events/story/rest/market/chapter card resolve here).
    dialogue_ui::spawn(&mut commands, &asset_server, &font, scope());

    // First stage of a chapter: show the chapter card over a full-screen
    // chapter painting.
    if !run.card_shown && run.stage == 0 {
        run.card_shown = true;
        let chapter = run.chapter;
        let card = chapter.min(super::content::CHAPTER_CARDS.len() - 1);
        dialogue.open_plain(
            run.chapter_def().title,
            &super::content::CHAPTER_CARDS[card][1..],
        );
        // 静态过场画兜底(动画图集加载失败时仍有画面)。
        commands.spawn((
            ChapterArt,
            scope(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                ..default()
            },
            {
                let mut img = ImageNode::new(asset_server.load(if card == 0 {
                    "backgrounds/battle-village.png".to_string()
                } else {
                    format!("ui/chapter{}_art.png", card + 1)
                }));
                if card == 0 {
                    img.color = Color::srgb(0.46, 0.56, 0.78);
                }
                img
            },
            GlobalZIndex(40),
        ));
        // The first card precedes the first meeting; its couple animation would reveal it.
        if card > 0 {
            // Wan2.2 i2v 生成的 32 帧过场动画(8×4 图集,640×352/帧,16fps 循环)。
            let layout = layouts.add(TextureAtlasLayout::from_grid(
                UVec2::new(640, 352),
                8,
                4,
                None,
                None,
            ));
            commands.spawn((
                ChapterArt,
                ChapterArtAnim::default(),
                scope(),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    top: Val::Px(0.0),
                    bottom: Val::Px(0.0),
                    ..default()
                },
                ImageNode::from_atlas_image(
                    asset_server.load(format!("ui/anim/chapter{}_sheet.png", card + 1)),
                    TextureAtlas { layout, index: 0 },
                ),
                GlobalZIndex(41),
            ));
        }
    }

    commands.insert_resource(RunSceneMap(map));
}

fn marker_icon_path(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Fight => "ui/icons/attack.png",
        NodeKind::Elite => "ui/icons/combo.png",
        NodeKind::Rest => "ui/icons/camp.png",
        NodeKind::Market => "ui/icons/market.png",
        NodeKind::Story => "ui/icons/story.png",
        NodeKind::Event => "ui/icons/event.png",
        _ => "ui/icons/spell.png",
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_marker_visual(
    commands: &mut Commands,
    font: &GameFont,
    lights: &LightingAssets,
    asset_server: &AssetServer,
    scene: &RunSceneState,
    layout_variant: usize,
    index: usize,
    marker: &SceneMarker,
) {
    let scope = || DespawnOnExit(AppState::RunScene);
    let op = tile_to_world(marker.col, marker.row);
    let fogged = || {
        (
            RunFoggedEntity {
                col: marker.col,
                row: marker.row,
            },
            run_fog_entity_visibility(scene, marker.col, marker.row),
        )
    };

    // Slay-the-Spire-style unknowns: every objective is a mysterious mist
    // light — what it holds (battle / event / story / rest / market) is only
    // revealed on contact. The chapter boss gate is the one visible landmark.
    if marker.kind == NodeKind::Boss {
        commands.spawn((
            SceneMarkerVisual(index),
            Sprite {
                image: asset_server.load("props/ai_spirit_gate.png"),
                color: Color::srgb(1.0, 0.62, 1.0),
                custom_size: Some(Vec2::new(104.0, 112.0)),
                ..default()
            },
            fogged(),
            Transform::from_xyz(op.x, op.y + 22.0, 9.0),
            scope(),
        ));
        let boss_label_y = if marker.row <= 2 {
            op.y - 36.0
        } else {
            op.y + 58.0
        };
        commands.spawn((
            SceneMarkerVisual(index),
            SceneMarkerGlyph {
                base_y: boss_label_y,
            },
            Text2d::new("魔"),
            font.text_font(24.0),
            TextColor(Color::srgb(0.92, 0.72, 1.0)),
            Text2dShadow {
                offset: Vec2::new(1.5, -1.5),
                color: Color::srgba(0.05, 0.02, 0.08, 0.92),
            },
            fogged(),
            Transform::from_xyz(op.x, boss_label_y, 13.5),
            scope(),
        ));
        let light = lighting::spawn_light(
            commands,
            lights,
            Vec3::new(op.x, op.y, 4.0),
            TILE * 3.4,
            Color::srgba(0.80, 0.40, 1.0, 0.52),
            AppState::RunScene,
        );
        commands.entity(light).insert((
            SceneMarkerVisual(index),
            RunFoggedEntity {
                col: marker.col,
                row: marker.row,
            },
            run_fog_entity_visibility(scene, marker.col, marker.row),
        ));
        return;
    }

    if marker.kind == NodeKind::Puzzle {
        commands.spawn((
            SceneMarkerVisual(index),
            Sprite {
                image: asset_server.load(route_puzzle_asset(scene.map)),
                color: Color::srgb(1.0, 0.94, 0.74),
                custom_size: Some(Vec2::new(58.0, 58.0)),
                ..default()
            },
            fogged(),
            Transform::from_xyz(op.x, op.y + 8.0, 9.0),
            scope(),
        ));
        let puzzle_label_y = if marker.row <= 2 {
            op.y - 30.0
        } else {
            op.y + 50.0
        };
        commands.spawn((
            SceneMarkerVisual(index),
            SceneMarkerGlyph {
                base_y: puzzle_label_y,
            },
            Text2d::new("机"),
            font.text_font(23.0),
            TextColor(Color::srgb(0.96, 0.95, 0.70)),
            Text2dShadow {
                offset: Vec2::new(1.5, -1.5),
                color: Color::srgba(0.04, 0.04, 0.07, 0.92),
            },
            fogged(),
            Transform::from_xyz(op.x, puzzle_label_y, 13.5),
            scope(),
        ));
        let light = lighting::spawn_light(
            commands,
            lights,
            Vec3::new(op.x, op.y, 4.0),
            TILE * 3.0,
            Color::srgba(1.0, 0.88, 0.38, 0.44),
            AppState::RunScene,
        );
        commands.entity(light).insert((
            SceneMarkerVisual(index),
            RunFoggedEntity {
                col: marker.col,
                row: marker.row,
            },
            run_fog_entity_visibility(scene, marker.col, marker.row),
        ));
        return;
    }

    if marker.kind == NodeKind::Guide {
        let side_offset = if marker.col >= MAP_W / 2 { 15.0 } else { -15.0 };
        let gx = op.x + side_offset;
        let guide_shadow = theme::contact_shadow(
            commands,
            asset_server,
            Vec3::new(gx, op.y - 12.0, 8.3),
            38.0,
            AppState::RunScene,
        );
        commands
            .entity(guide_shadow)
            .insert((SceneMarkerVisual(index), fogged()));
        commands.spawn((
            SceneMarkerVisual(index),
            Sprite {
                image: asset_server.load(route_contact_asset(scene.map)),
                color: Color::srgb(0.95, 0.94, 0.92),
                custom_size: Some(Vec2::splat(65.0)),
                flip_x: side_offset > 0.0,
                ..default()
            },
            fogged(),
            Transform::from_xyz(gx, op.y + 16.0, 8.9),
            scope(),
        ));
        let guide_label_y = if marker.row <= 2 {
            op.y - 24.0
        } else {
            op.y + 56.0
        };
        commands.spawn((
            SceneMarkerVisual(index),
            SceneMarkerGlyph {
                base_y: guide_label_y,
            },
            Text2d::new("人"),
            font.text_font(22.0),
            TextColor(Color::srgb(1.0, 0.88, 0.56)),
            Text2dShadow {
                offset: Vec2::new(1.5, -1.5),
                color: Color::srgba(0.04, 0.04, 0.07, 0.92),
            },
            fogged(),
            Transform::from_xyz(gx, guide_label_y, 13.5),
            scope(),
        ));
        let light = lighting::spawn_light(
            commands,
            lights,
            Vec3::new(op.x, op.y, 4.0),
            TILE * 2.8,
            Color::srgba(1.0, 0.78, 0.36, 0.42),
            AppState::RunScene,
        );
        commands.entity(light).insert((
            SceneMarkerVisual(index),
            RunFoggedEntity {
                col: marker.col,
                row: marker.row,
            },
            run_fog_entity_visibility(scene, marker.col, marker.row),
        ));
        return;
    }

    // Visible optional loot: chests and springs announce themselves with real
    // prop art — the detour (and the mimic risk) is the player's call.
    if marker.kind.optional() {
        let (image, size, glow) = if marker.kind == NodeKind::Spring {
            (
                "props/ai_spring.png",
                Vec2::new(62.0, 50.0),
                Color::srgba(0.30, 0.95, 0.85, 0.45),
            )
        } else {
            (
                "props/ai_chest.png",
                Vec2::new(52.0, 40.0),
                Color::srgba(1.0, 0.75, 0.30, 0.45),
            )
        };
        commands.spawn((
            SceneMarkerVisual(index),
            Sprite {
                image: asset_server.load(image),
                custom_size: Some(size),
                ..default()
            },
            fogged(),
            Transform::from_xyz(op.x, op.y + 6.0, 9.0),
            scope(),
        ));
        let light = lighting::spawn_light(
            commands,
            lights,
            Vec3::new(op.x, op.y, 4.0),
            TILE * 2.6,
            glow,
            AppState::RunScene,
        );
        commands.entity(light).insert((
            SceneMarkerVisual(index),
            RunFoggedEntity {
                col: marker.col,
                row: marker.row,
            },
            run_fog_entity_visibility(scene, marker.col, marker.row),
        ));
        return;
    }

    let mist = if marker.kind.optional() {
        Color::srgba(0.35, 0.78, 0.75, 0.60)
    } else {
        Color::srgba(0.88, 0.70, 0.35, 0.65)
    };
    let symbol = marker_icon_path(marker.kind);
    let anchored_to_landmark =
        places::is_landmark_front_anchor(scene.map, layout_variant, marker.col, marker.row);
    let icon_size = if anchored_to_landmark { 44.0 } else { 52.0 };
    let label_y = if marker.row <= 2 {
        op.y - 34.0
    } else if anchored_to_landmark {
        op.y + 34.0
    } else {
        op.y + 40.0
    };
    commands.spawn((
        SceneMarkerVisual(index),
        Sprite {
            image: asset_server.load(symbol),
            color: mist.with_alpha(0.90),
            custom_size: Some(Vec2::splat(icon_size)),
            ..default()
        },
        fogged(),
        Transform::from_xyz(op.x, op.y + 2.0, 9.0),
        scope(),
    ));
    commands.spawn((
        SceneMarkerVisual(index),
        SceneMarkerGlyph { base_y: label_y },
        Text2d::new(format!(
            "{} · {}",
            if marker.kind.optional() {
                "可选"
            } else {
                "目标"
            },
            marker.kind.label()
        )),
        font.text_font(15.0),
        TextColor(Color::srgb(0.95, 0.91, 0.80)),
        Text2dShadow {
            offset: Vec2::new(1.5, -1.5),
            color: Color::srgba(0.03, 0.04, 0.07, 0.92),
        },
        fogged(),
        Transform::from_xyz(op.x, label_y, 13.5),
        scope(),
    ));
    let light = lighting::spawn_light(
        commands,
        lights,
        Vec3::new(op.x, op.y, 4.0),
        TILE * 3.0,
        mist,
        AppState::RunScene,
    );
    commands.entity(light).insert((
        SceneMarkerVisual(index),
        RunFoggedEntity {
            col: marker.col,
            row: marker.row,
        },
        run_fog_entity_visibility(scene, marker.col, marker.row),
    ));
}

// ---------------------------------------------------------------------------
// Movement + payload dispatch
// ---------------------------------------------------------------------------

fn mandatory_marker_progress(scene: &RunSceneState) -> (usize, usize) {
    let total = scene.markers.iter().filter(|m| !m.kind.optional()).count();
    let cleared = scene
        .markers
        .iter()
        .filter(|m| !m.kind.optional() && m.cleared)
        .count();
    (cleared, total)
}

fn journey_task_condition(run: &RunState, scene: &RunSceneState) -> String {
    if run.is_journey_task_completed() {
        return "此地已完成，继续前往下一处。".into();
    }
    let (cleared, total) = mandatory_marker_progress(scene);
    if run.is_boss_stage() {
        return "靠近首领门，按空格迎战。".into();
    }
    if cleared >= total {
        return "此地目标已完成，走入青色界门继续。".into();
    }
    let mut counts: Vec<(&'static str, usize)> = Vec::new();
    for marker in scene
        .markers
        .iter()
        .filter(|m| !m.cleared && !m.kind.optional())
    {
        let name = marker.kind.label();
        if let Some((_, count)) = counts.iter_mut().find(|(k, _)| *k == name) {
            *count += 1;
        } else {
            counts.push((name, 1));
        }
    }
    let formatted: Vec<String> = counts
        .into_iter()
        .map(|(name, count)| {
            if count > 1 {
                format!("{name}×{count}")
            } else {
                name.to_string()
            }
        })
        .collect();
    format!("本处线索 {cleared}/{total} · 尚待{}", formatted.join("、"))
}

fn nearby_marker(scene: &RunSceneState) -> Option<usize> {
    scene
        .markers
        .iter()
        .enumerate()
        .filter(|(_, marker)| marker.is_visitable())
        .filter_map(|(index, marker)| {
            let distance = (scene.col - marker.col).abs() + (scene.row - marker.row).abs();
            (distance <= 1).then_some((index, distance))
        })
        .min_by_key(|(_, distance)| *distance)
        .map(|(index, _)| index)
}

fn journey_task_status_line(run: &RunState, scene: &RunSceneState) -> String {
    let action = nearby_marker(scene)
        .map(|index| format!("空格：{}", scene.markers[index].kind.label()))
        .unwrap_or_else(|| {
            let target = scene
                .markers
                .iter()
                .filter(|m| !m.cleared && !m.kind.optional())
                .min_by_key(|m| (m.col - scene.col).abs() + (m.row - scene.row).abs())
                .map(|m| (m.col, m.row, m.kind.label()))
                .or_else(|| scene.portals.first().map(|&(c, r)| (c, r, "界门")));
            target
                .map(|(c, r, name)| {
                    let north_south = match (r - scene.row).signum() {
                        -1 => "北",
                        1 => "南",
                        _ => "",
                    };
                    let east_west = match (c - scene.col).signum() {
                        -1 => "西",
                        1 => "东",
                        _ => "",
                    };
                    format!("{name}在{east_west}{north_south}方 · 靠近后按空格交互")
                })
                .unwrap_or_else(|| "靠近地标后按空格交互".into())
        });
    if let Some(commission) = run
        .active_route_commission
        .filter(|_| run.is_route_commission_active())
    {
        format!(
            "{}\n{action}\n乡人托付：前往{}（办妥自动回执）",
            journey_task_condition(run, scene),
            commission.target.label()
        )
    } else {
        format!("{}\n{action}", journey_task_condition(run, scene))
    }
}

pub fn open_journey_intro(
    run: Option<Res<RunState>>,
    scene: Option<ResMut<RunSceneState>>,
    mut dialogue: ResMut<RunDialogue>,
) {
    let (Some(run), Some(mut scene)) = (run, scene) else {
        return;
    };
    if dialogue.active || scene.intro_shown {
        return;
    };

    scene.intro_shown = true;
    let beat = run.journey_beat();
    let intro = run.journey_intro();
    let portrait = if intro.party_line.starts_with("赵灵儿") {
        Some(super::content::PORTRAIT_LINGER)
    } else if intro.party_line.starts_with("林月衡") {
        Some(super::content::PORTRAIT_SWORD_SISTER)
    } else if intro.party_line.starts_with("南瑶") {
        Some(super::content::PORTRAIT_SPIRIT_WITCH)
    } else if intro.party_line.starts_with("婶婶") {
        Some("npcs/ai_herb_healer.png")
    } else {
        None
    };
    dialogue.open_plain_owned_with_portrait(
        &beat.title,
        vec![
            format!("{}\n\n此行：{}", intro.scene_line, beat.objective),
            intro.party_line.into(),
        ],
        portrait,
    );
}

pub fn run_scene_movement(
    mut commands: Commands,
    time: Res<Time>,
    font: Res<GameFont>,
    mut intent: ResMut<Intent>,
    mut blocked_hint_cooldown: Local<f32>,
    mut stats: ResMut<PlayerStats>,
    scene: Option<ResMut<RunSceneState>>,
    map: Option<Res<RunSceneMap>>,
    run: Option<ResMut<RunState>>,
    mut rng: ResMut<Rng>,
    mut dialogue: ResMut<RunDialogue>,
    inventory: Res<InventoryOpen>,
    atlas: Option<Res<super::atlas_ui::AtlasOpen>>,
    mut next: ResMut<NextState<AppState>>,
    visuals: Query<(Entity, &SceneMarkerVisual)>,
) {
    let (Some(mut scene), Some(map), Some(mut run)) = (scene, map, run) else {
        return;
    };
    *blocked_hint_cooldown = (*blocked_hint_cooldown - time.delta_secs()).max(0.0);
    if let Some(index) = dialogue.puzzle_cleared_after.take() {
        if let Some(marker) = scene.markers.get_mut(index) {
            if marker.kind == NodeKind::Puzzle && !marker.cleared {
                marker.cleared = true;
                for (entity, visual) in &visuals {
                    if visual.0 == index {
                        commands.entity(entity).despawn();
                    }
                }
                let map_kind = scene.map;
                dialogue
                    .lines
                    .push(grant_route_puzzle_reward(&mut stats, &mut run, map_kind));
                dialogue.pending_commission = Some((map_kind, NodeKind::Puzzle));
                settle_route_commission(&mut dialogue, &mut stats, &mut run);
                recompute_flow(&mut scene, &map.0);
            }
        }
    }
    if dialogue.active || inventory.0 || atlas.is_some_and(|a| a.0) {
        return;
    }
    let interact = intent.confirm;
    let target = if interact {
        nearby_marker(&scene)
    } else {
        None
    };
    // 对峙对话刚落幕:魔门之战开场。
    if dialogue.boss_battle_after {
        dialogue.boss_battle_after = false;
        run.current_fight = Some(FightRank::Boss);
        commands.insert_resource(PendingEncounter {
            zone: map_zone(scene.map),
            kind: encounter_kind_for(&run, NodeKind::Boss),
        });
        commands.insert_resource(battle_mods_for(&run, FightRank::Boss));
        next.set(AppState::Battle);
        return;
    }

    scene.cooldown -= time.delta_secs();
    let mut moved = false;
    if let Some(dir) = intent.move_dir.filter(|_| target.is_none()) {
        if scene.cooldown <= 0.0 {
            let (nc, nr) = (scene.col + dir.x, scene.row + dir.y);
            if map.0.at(nc, nr).walkable() {
                scene.col = nc;
                scene.row = nr;
                scene.cooldown = 0.14;
                moved = true;
                if dir.x != 0 {
                    scene.facing_left = dir.x < 0;
                }
            } else {
                scene.cooldown = 0.05;
                if *blocked_hint_cooldown <= 0.0 {
                    let point = tile_to_world(scene.col, scene.row);
                    let hint = if map.0.at(nc, nr) == Tile::Water {
                        "水路不通，请寻找渡桥"
                    } else {
                        "前方有障碍，请沿路绕行"
                    };
                    commands.spawn((
                        SceneFloatText { age: 0.0 },
                        Text2d::new(hint),
                        font.text_font(17.0),
                        TextColor(theme::GOLD),
                        Transform::from_xyz(point.x, point.y + 36.0, 30.0),
                        DespawnOnExit(AppState::RunScene),
                    ));
                    *blocked_hint_cooldown = 1.4;
                }
            }
        }
    }
    intent.clear();
    if !moved && !interact {
        return;
    }

    if let Some(index) = target {
        let kind = scene.markers[index].kind;
        // Navigation records every first visit, including asking a guide for directions.
        // Guide interaction/visuals remain available without attracting the flow again.
        // Fights settle in `finish_battle`, puzzles on the right answer.
        // A mimic the player fled from stays a mimic.
        let chest_roll = if kind == NodeKind::Chest && !scene.mimic_awake {
            rng.unit()
        } else {
            0.0
        };
        let mimic = kind == NodeKind::Chest && chest_roll < 0.20;
        let battle = mimic || matches!(kind, NodeKind::Fight | NodeKind::Elite | NodeKind::Boss);
        if battle {
            scene.battle_marker = Some(index);
            scene.mimic_awake |= mimic;
        } else if kind != NodeKind::Puzzle {
            scene.markers[index].cleared = true;
        }
        if !battle && !matches!(kind, NodeKind::Guide | NodeKind::Puzzle) {
            for (entity, visual) in &visuals {
                if visual.0 == index {
                    commands.entity(entity).despawn();
                }
            }
        }
        recompute_flow(&mut scene, &map.0);

        match kind {
            NodeKind::Boss => {
                // 章末魔门:先礼后兵——对峙台词落幕才拔剑。
                let (title, lines) =
                    super::content::boss_taunt(run.boss, run.qingyuan > run.daoxin);
                dialogue.open_plain(title, lines);
                dialogue.boss_battle_after = true;
            }
            NodeKind::Fight | NodeKind::Elite => {
                let rank = match kind {
                    NodeKind::Elite => FightRank::Elite,
                    _ => FightRank::Normal,
                };
                run.current_fight = Some(rank);
                commands.insert_resource(PendingEncounter {
                    zone: map_zone(scene.map),
                    kind: encounter_kind_for(&run, kind),
                });
                commands.insert_resource(battle_mods_for(&run, rank));
                next.set(AppState::Battle);
            }
            NodeKind::Event => {
                let index = run.draw_chain_or_event(&mut rng);
                dialogue.open_event(index);
                dialogue.pending_commission = Some((scene.map, kind));
            }
            NodeKind::Story => {
                let roll = run.draw_story(&mut rng);
                dialogue.open_story(run.chapter, roll);
                dialogue.pending_commission = Some((scene.map, kind));
            }
            NodeKind::Rest => {
                dialogue.open_rest(&run);
                dialogue.pending_commission = Some((scene.map, kind));
            }
            NodeKind::Market => {
                dialogue.open_market();
                dialogue.pending_commission = Some((scene.map, kind));
            }
            NodeKind::Puzzle => {
                puzzle::open(&mut dialogue, index, scene.map, &mut rng);
            }
            NodeKind::Guide => {
                let target = if run.is_route_commission_active() {
                    run.active_route_commission
                        .map(|commission| commission.target)
                } else {
                    route_commission_target(&scene)
                };
                let (title, lines, portrait) = route_contact_dialogue(&run, scene.map, target);
                if !run.is_route_commission_active() && !run.is_route_commission_completed() {
                    if let Some(target) = target {
                        dialogue.open_route_commission(&title, lines, target, Some(portrait));
                    } else {
                        dialogue.open_plain_owned_with_portrait(&title, lines, Some(portrait));
                    }
                } else {
                    dialogue.open_plain_owned_with_portrait(&title, lines, Some(portrait));
                }
            }
            NodeKind::Chest => {
                if mimic {
                    // 宝箱妖!贪心有价。
                    run.current_fight = Some(FightRank::Elite);
                    commands.insert_resource(PendingEncounter {
                        zone: map_zone(scene.map),
                        kind: encounter_kind_for(&run, NodeKind::Elite),
                    });
                    commands.insert_resource(battle_mods_for(&run, FightRank::Elite));
                    next.set(AppState::Battle);
                } else if chest_roll < 0.35 {
                    let line = super::narrative::grant_random_relic(&mut stats, &mut run, &mut rng);
                    dialogue.open_plain("宝箱", &["箱盖开处灵光扑面——", &line]);
                } else if chest_roll < 0.60 {
                    stats.potions += 1;
                    dialogue.open_plain("宝箱", &["箱中静静躺着一瓶药水。药水 +1。"]);
                } else {
                    let gold = rng.range(30, 80) as u32;
                    stats.gold += gold;
                    dialogue.open_plain("宝箱", &[&format!("箱底散着碎银铜钱,共 {gold} 文。")]);
                }
            }
            NodeKind::Spring => {
                let pct = if run.hex_spring_halved() { 17 } else { 35 };
                let heal = (stats.max_hp * pct / 100)
                    .min(stats.max_hp - stats.hp)
                    .max(0);
                stats.hp += heal;
                dialogue.open_plain(
                    "灵泉",
                    &[&format!("掬一捧灵泉,暖流沿经脉散开——恢复 {heal} 点气血。")],
                );
            }
        }
        return;
    }

    // 瘴气毒格:踩上即中毒掉血(不致死),下次记得绕路。
    if moved
        && !run.hex_hazard_immune()
        && scene
            .hazards
            .iter()
            .any(|&(c, r)| (c, r) == (scene.col, scene.row))
    {
        let hurt = (stats.max_hp * 8 / 100).max(3);
        stats.hp = (stats.hp - hurt).max(1);
        let p = tile_to_world(scene.col, scene.row);
        commands.spawn((
            SceneFloatText { age: 0.0 },
            Text2d::new(format!("瘴毒 -{hurt}")),
            font.text_font(28.0),
            // Pale on a dark edge: purple on the dim map could not be read.
            TextColor(Color::srgb(0.97, 0.86, 1.0)),
            Text2dShadow {
                offset: Vec2::new(2.0, -2.0),
                color: Color::srgba(0.10, 0.0, 0.16, 0.95),
            },
            Transform::from_xyz(p.x, p.y + 30.0, 30.0),
            DespawnOnExit(AppState::RunScene),
        ));
    }

    // Grass rustle: classic random encounters keep every walk risky.
    let grass_base = if run.hex_grass_halved() { 0.04 } else { 0.08 };
    if moved
        && !(run.chapter == 0 && run.stage == 0)
        && map.0.at(scene.col, scene.row) == Tile::Grass
        && rng.chance(run.grass_encounter_chance(grass_base))
    {
        run.current_fight = Some(FightRank::Normal);
        commands.insert_resource(PendingEncounter {
            zone: map_zone(scene.map),
            kind: encounter_kind_for(&run, NodeKind::Fight),
        });
        commands.insert_resource(battle_mods_for(&run, FightRank::Normal));
        next.set(AppState::Battle);
        return;
    }

    // Leaving is a movement decision, with no extra administrative dialogue.
    if moved && map.0.at(scene.col, scene.row) == Tile::Portal {
        if scene.markers.iter().all(|m| m.cleared || m.kind.optional()) {
            run.complete_journey_task();
            run.stage += 1;
            next.set(AppState::NodeMap);
        } else {
            let position = tile_to_world(scene.col, scene.row);
            commands.spawn((
                SceneFloatText { age: 0.0 },
                Text2d::new("仍有金色目标未完成"),
                font.text_font(18.0),
                TextColor(theme::GOLD),
                Transform::from_xyz(position.x, position.y + 34.0, 30.0),
                DespawnOnExit(AppState::RunScene),
            ));
        }
    }
}

/// Glide the hero sprite toward its logical tile and swap between the walk
/// and idle sheets, so movement reads as animation instead of a sliding
/// still image.
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn animate_hero(
    mut commands: Commands,
    time: Res<Time>,
    anims: Res<AnimationAssets>,
    lights: Res<LightingAssets>,
    scene: Option<Res<RunSceneState>>,
    mut dust_timer: Local<f32>,
    mut walk_grace: Local<f32>,
    mut hero: Query<
        (
            &mut Transform,
            &mut Sprite,
            &mut SpriteAnimation,
            Option<&mut MotionState2d>,
        ),
        (With<SceneHero>, Without<HeroLight>),
    >,
    mut hero_lights: Query<&mut Transform, (With<HeroLight>, Without<SceneHero>)>,
) {
    let Some(scene) = scene else { return };
    if scene.col < 0 {
        return;
    }
    let Ok((mut transform, mut sprite, mut animation, mut motion_state)) = hero.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    let target = tile_to_world(scene.col, scene.row);
    let pos = transform.translation.truncate();
    let delta = Vec2::new(target.x, target.y) - pos;
    let distance = delta.length();
    // Match the grid cadence: one tile (40u) per 0.14s cooldown, with a brief stride grace window
    // so consecutive grid steps play all 8 walk frames continuously without 1-frame Idle resets.
    let step = (TILE / 0.14) * dt;
    if distance > step || scene.cooldown > 0.01 {
        *walk_grace = 0.095;
    } else {
        *walk_grace = (*walk_grace - dt).max(0.0);
    }
    let moving = distance > step || *walk_grace > 0.0;
    let move_dir = if distance > f32::EPSILON {
        delta.normalize_or_zero()
    } else if scene.facing_left {
        -Vec2::X
    } else {
        Vec2::X
    };
    if distance > step {
        let next = pos + delta.normalize_or_zero() * step;
        transform.translation.x = next.x;
        transform.translation.y = next.y;
    } else {
        transform.translation.x = target.x;
        transform.translation.y = target.y;
    }
    if moving {
        animation::set_clip(&anims, &mut sprite, &mut animation, AnimationClip::HeroWalk);
    } else {
        animation::set_clip(&anims, &mut sprite, &mut animation, AnimationClip::HeroIdle);
    }
    sprite.flip_x = scene.facing_left;
    if let Some(ms) = motion_state.as_deref_mut() {
        let pose = ms.step_locomotion(moving, move_dir, dt);
        transform.rotation = Quat::from_rotation_z(pose.rotation * 0.7);
        transform.scale = Vec3::new(pose.scale.x, pose.scale.y, 1.0);
        if ms.skid_triggered {
            motion::spawn_soft_dust_puffs(
                &mut commands,
                &lights.orb,
                Vec3::new(transform.translation.x, transform.translation.y - 24.0, 9.2),
                ms.last_move_dir,
                4,
                Color::srgba(0.84, 0.86, 0.90, 0.42),
                AppState::RunScene,
            );
        }
    }
    if moving {
        *dust_timer += dt;
        if *dust_timer >= 0.18 {
            *dust_timer = 0.0;
            motion::spawn_soft_dust_puffs(
                &mut commands,
                &lights.orb,
                Vec3::new(transform.translation.x, transform.translation.y - 24.0, 9.1),
                move_dir,
                2,
                Color::srgba(0.80, 0.84, 0.88, 0.34),
                AppState::RunScene,
            );
        }
    } else {
        *dust_timer = 0.0;
    }
    for mut light_tf in &mut hero_lights {
        light_tf.translation.x = transform.translation.x;
        light_tf.translation.y = transform.translation.y;
    }
}

fn run_companion_tint(companion: Companion, rainy_night: bool, pulse: f32) -> Color {
    if rainy_night {
        // Harmonize robes with cool wet night stone & lantern ambience so pale cloth never glows.
        match companion {
            Companion::Linger => Color::srgba(0.84, 0.87 + pulse * 0.02, 0.93, 1.0),
            Companion::SwordSister => Color::srgba(0.88, 0.85 + pulse * 0.02, 0.89, 1.0),
            Companion::SpiritWitch => Color::srgba(0.83, 0.89 + pulse * 0.02, 0.92, 1.0),
        }
    } else {
        match companion {
            Companion::Linger => Color::srgba(0.95, 0.95 + pulse * 0.02, 0.97, 1.0),
            Companion::SwordSister => Color::srgba(0.97, 0.94 + pulse * 0.02, 0.92, 1.0),
            Companion::SpiritWitch => Color::srgba(0.93, 0.96 + pulse * 0.02, 0.95, 1.0),
        }
    }
}

fn is_dry_follower_tile(scene: &RunSceneState, col: i32, row: i32) -> bool {
    if col < 0 || row < 0 || col >= MAP_W || row >= MAP_H {
        return false;
    }
    let Some(tile_row) = scene.tiles.get(row as usize) else {
        return false;
    };
    let Some(&tile) = tile_row.get(col as usize) else {
        return false;
    };
    matches!(tile, Tile::Path | Tile::Grass | Tile::Bridge | Tile::Portal)
}

#[derive(Default)]
pub struct RunFollowerTrail {
    stage_key: Option<(usize, usize, MapKind)>,
    last_hero: (i32, i32),
    history: Vec<(i32, i32)>,
}

fn seed_follower_trail(scene: &RunSceneState) -> Vec<(i32, i32)> {
    let back_dc = if scene.facing_left { 1 } else { -1 };
    let candidates = [
        (back_dc, 0),
        (back_dc, -1),
        (0, -1),
        (back_dc, 1),
        (0, 1),
        (-back_dc, 0),
    ];
    let mut out = Vec::with_capacity(4);
    for &(dc, dr) in &candidates {
        let c = scene.col + dc;
        let r = scene.row + dr;
        if is_dry_follower_tile(scene, c, r) {
            out.push((c, r));
            if out.len() >= 3 {
                break;
            }
        }
    }
    if out.is_empty() {
        out.push(((scene.col + back_dc).clamp(0, MAP_W - 1), scene.row));
    }
    out
}

fn follower_trail_target(trail: &RunFollowerTrail, scene: &RunSceneState, slot: usize) -> Vec2 {
    let tile = trail.history.get(slot).copied().unwrap_or_else(|| {
        trail
            .history
            .last()
            .copied()
            .unwrap_or((scene.col, scene.row))
    });
    let world = tile_to_world(tile.0, tile.1);
    let slot_f = slot as f32;
    Vec2::new(world.x - slot_f * 4.0, world.y - 2.0 - slot_f * 3.0)
}

fn follower_depth_z(follower_y: f32, hero_y: f32, slot: usize) -> f32 {
    let slot_f = slot as f32;
    if follower_y > hero_y + 2.0 {
        9.82 - slot_f * 0.03
    } else {
        10.18 - slot_f * 0.03
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_run_party_followers(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    anims: Res<AnimationAssets>,
    time: Res<Time>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    mut trail: Local<RunFollowerTrail>,
    mut followers: Query<(
        Entity,
        &mut RunPartyFollower,
        &mut Transform,
        &mut Sprite,
        &mut SpriteAnimation,
        Option<&mut MotionState2d>,
    )>,
) {
    let (Some(run), Some(scene)) = (run, scene) else {
        trail.stage_key = None;
        for (entity, _, _, _, _, _) in &mut followers {
            commands.entity(entity).despawn();
        }
        return;
    };
    if scene.col < 0 {
        return;
    }

    let key = (run.chapter, run.stage, scene.map);
    let hero_tile = (scene.col, scene.row);
    let manhattan_jump =
        (hero_tile.0 - trail.last_hero.0).abs() + (hero_tile.1 - trail.last_hero.1).abs();
    if trail.stage_key != Some(key) || trail.history.is_empty() || manhattan_jump > 2 {
        trail.stage_key = Some(key);
        trail.last_hero = hero_tile;
        trail.history = seed_follower_trail(&scene);
    } else if hero_tile != trail.last_hero {
        let prev = trail.last_hero;
        trail.last_hero = hero_tile;
        trail.history.retain(|&t| t != hero_tile);
        if trail.history.first().copied() != Some(prev) {
            trail.history.insert(0, prev);
        }
        trail.history.truncate(4);
        if trail.history.len() < 3 {
            for t in seed_follower_trail(&scene) {
                if !trail.history.contains(&t) && t != hero_tile {
                    trail.history.push(t);
                }
            }
        }
    }

    let desired = run.party_companions();
    let rainy_night = stage_has_rain(run.chapter, run.stage, scene.map);
    let dt = time.delta_secs();
    let phase = time.elapsed_secs();
    let hero_world = tile_to_world(scene.col, scene.row);
    let step = (TILE / 0.136) * dt;
    let mut present = vec![false; desired.len()];

    for (entity, mut follower, mut transform, mut sprite, mut animation, mut motion_state) in
        &mut followers
    {
        let Some(slot) = desired
            .iter()
            .position(|companion| *companion == follower.companion)
        else {
            commands.entity(entity).despawn();
            continue;
        };

        present[slot] = true;
        let target = follower_trail_target(&trail, &scene, slot);
        let current = transform.translation.truncate();
        let delta = target - current;
        let dist = delta.length();
        if dist > 1.2 || scene.cooldown > 0.01 {
            follower.walk_grace = 0.105;
        } else {
            follower.walk_grace = (follower.walk_grace - dt).max(0.0);
        }
        let gliding = dist > 1.2 || follower.walk_grace > 0.0;
        let move_dir = if dist > 0.5 {
            delta.normalize_or_zero()
        } else if scene.facing_left {
            -Vec2::X
        } else {
            Vec2::X
        };

        let next_xy = if dist > step {
            current + delta.normalize_or_zero() * step
        } else {
            target
        };
        transform.translation.x = next_xy.x;
        transform.translation.y = next_xy.y;
        transform.translation.z = follower_depth_z(next_xy.y, hero_world.y, slot);

        if gliding {
            animation::set_clip(
                &anims,
                &mut sprite,
                &mut animation,
                AnimationClip::CompanionWalk(follower.companion),
            );
        } else {
            animation::set_clip(
                &anims,
                &mut sprite,
                &mut animation,
                AnimationClip::CompanionIdle(follower.companion),
            );
        }

        if delta.x.abs() > 1.5 {
            sprite.flip_x = delta.x < 0.0;
        } else if !gliding {
            sprite.flip_x = scene.facing_left;
        }

        if let Some(ms) = motion_state.as_deref_mut() {
            let pose = ms.step_locomotion(gliding, move_dir, dt);
            transform.rotation = Quat::from_rotation_z(pose.rotation * 0.55);
            transform.scale = Vec3::new(pose.scale.x, pose.scale.y, 1.0);
        }

        let sway = (phase * 2.4 + slot as f32 * 0.8).sin();
        sprite.color = run_companion_tint(follower.companion, rainy_night, sway.abs());
    }

    for (slot, companion) in desired.iter().copied().enumerate() {
        if present.get(slot).copied().unwrap_or(false) {
            continue;
        }
        let target = follower_trail_target(&trail, &scene, slot);
        let spawn_pos = Vec3::new(
            target.x,
            target.y,
            follower_depth_z(target.y, hero_world.y, slot),
        );
        let clip = AnimationClip::CompanionIdle(companion);
        let mut init_sprite = anims.sprite(clip, Vec2::splat(COMPANION_SIZE));
        init_sprite.flip_x = scene.facing_left;
        init_sprite.color = run_companion_tint(companion, rainy_night, 0.0);
        let follower = commands
            .spawn((
                init_sprite,
                SpriteAnimation::new(clip),
                MotionState2d::new(MotionId::IdleCalm, 1.0),
                Transform::from_translation(spawn_pos),
                RunPartyFollower {
                    companion,
                    walk_grace: 0.0,
                },
                DespawnOnExit(AppState::RunScene),
            ))
            .id();
        let shadow = theme::contact_shadow(
            &mut commands,
            &asset_server,
            Vec3::new(spawn_pos.x, spawn_pos.y - 25.0, 8.4),
            42.0,
            AppState::RunScene,
        );
        commands
            .entity(shadow)
            .insert(theme::ShadowAnchor::top_down(
                follower,
                Vec2::new(0.0, -25.0),
            ));
    }
}

/// Rise-and-fade for transient map float text (hazard damage etc.).
pub fn animate_scene_float_text(
    mut commands: Commands,
    time: Res<Time>,
    mut texts: Query<(Entity, &mut SceneFloatText, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut float, mut transform, mut color) in &mut texts {
        float.age += time.delta_secs();
        if float.age >= 1.3 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation.y += 26.0 * time.delta_secs();
        let alpha = (1.0 - float.age / 1.3).clamp(0.0, 1.0);
        color.0 = color.0.with_alpha(alpha);
    }
}

/// Gentle bob on marker glyphs and breathing pulse on miasma hazard rings.
pub fn animate_marker_glyph(
    time: Res<Time>,
    mut glyphs: Query<(&SceneMarkerGlyph, &mut Transform), Without<SceneHazardRing>>,
    mut hazard_rings: Query<(&SceneHazardRing, &mut Transform), Without<SceneMarkerGlyph>>,
) {
    let t = time.elapsed_secs();
    for (glyph, mut transform) in &mut glyphs {
        transform.translation.y = glyph.base_y + (t * 2.4).sin() * 4.0;
    }
    for (ring, mut transform) in &mut hazard_rings {
        let pulse = 1.0 + (t * 2.2 + ring.phase).sin() * 0.07;
        transform.rotation = Quat::from_rotation_z(t * 0.45 + ring.phase);
        transform.scale = Vec3::new(pulse, pulse, 1.0);
    }
}

pub fn animate_scene_atmosphere(
    time: Res<Time>,
    cameras: Query<
        &Transform,
        (
            With<Camera2d>,
            Without<SceneRainDrop>,
            Without<SceneRainRipple>,
        ),
    >,
    mut drops: Query<(&SceneRainDrop, &mut Transform), Without<SceneRainRipple>>,
    mut ripples: Query<(&SceneRainRipple, &mut Transform, &mut Sprite), Without<SceneRainDrop>>,
) {
    let t = time.elapsed_secs();
    let cam = cameras
        .iter()
        .next()
        .map(|tf| tf.translation.truncate())
        .unwrap_or(Vec2::ZERO);
    let span_x = 1360.0;
    let span_y = 680.0;
    for (drop, mut tf) in &mut drops {
        let wx = (drop.seed_x - t * drop.speed * 0.23).rem_euclid(span_x) - span_x * 0.5;
        let wy = (drop.seed_y - t * drop.speed).rem_euclid(span_y) - span_y * 0.5;
        tf.translation.x = cam.x + wx;
        tf.translation.y = cam.y + wy;
    }
    for (ripple, mut tf, mut sprite) in &mut ripples {
        let cycle = (t * 0.85 + ripple.phase).fract();
        let scale = 0.35 + cycle * 0.85;
        let alpha = ripple.base_alpha * (1.0 - cycle) * (cycle * 4.0).min(1.0);
        tf.scale = Vec3::new(scale, scale, 1.0);
        sprite.color = sprite.color.with_alpha(alpha);
    }
}

fn chapter_hud_right_px(
    is_web: bool,
    portrait_units: Option<f32>,
    compact_units: Option<f32>,
    ui_scale: f32,
) -> f32 {
    if let Some(units) = portrait_units {
        14.0 * units
    } else if is_web {
        70.0 / ui_scale.max(0.1)
    } else if let Some(units) = compact_units {
        64.0 * units
    } else {
        18.0
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_run_hud(
    assets: Res<AssetServer>,
    stats: Res<PlayerStats>,
    cameras: Query<&Camera, With<Camera2d>>,
    scale: Res<UiScale>,
    mut fonts: Query<(&HudFont, &mut TextFont)>,
    inventory: Res<InventoryOpen>,
    atlas: Option<Res<super::atlas_ui::AtlasOpen>>,
    dialogue: Res<RunDialogue>,
    mut roots: Query<(&mut Visibility, Option<&HudPanel>), With<MapHudRoot>>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    mut fills: ParamSet<(
        Query<&mut Node, With<HudHpFill>>,
        Query<&mut Node, With<HudMpFill>>,
        Query<(&HudPanel, &mut Node)>,
        Query<&mut Node, With<HudPortrait>>,
        Query<&mut Node, With<HudInteractBadge>>,
        Query<(&HudMarkerChip, &mut ImageNode)>,
    )>,
    mut text_queries: ParamSet<(
        Query<(&HudStat, &mut Text)>,
        Query<&mut Text, With<HudTaskText>>,
        Query<&mut Text, With<HudInteractText>>,
        Query<(&HudMarkerCheck, &mut Text, &mut TextColor)>,
        Query<&mut Text, With<HudExplorePctText>>,
    )>,
) {
    let portrait_units = cameras.iter().find_map(|camera| {
        let size = camera.physical_viewport_size()?;
        (size.y > size.x)
            .then(|| 1.0 / (scale.0 * camera.target_scaling_factor().unwrap_or(1.0)).max(0.1))
    });
    let compact_units = cameras.iter().find_map(|camera| {
        let size = camera.logical_viewport_size()?;
        (size.x <= 900.0).then(|| 1.0 / scale.0.max(0.1))
    });
    for (style, mut font) in &mut fonts {
        font.font_size = compact_units
            .or(portrait_units)
            .map_or(style.base, |units| {
                style.base.max(if style.hint { 12.0 } else { 15.0 }) * units
            })
            .into();
    }
    for (panel, mut node) in &mut fills.p2() {
        node.min_height = Val::Px(0.0);
        if let Some(units) = portrait_units {
            let pad = if matches!(panel, HudPanel::Controls) {
                8.0
            } else {
                10.0
            };
            node.padding = UiRect::all(Val::Px(pad * units));
            node.column_gap = Val::Px(8.0 * units);
            match panel {
                HudPanel::Vitals => {
                    node.width = Val::Percent(46.0);
                    node.max_width = Val::Auto;
                    node.left = Val::Px(14.0 * units);
                    node.top = Val::Px(14.0 * units);
                }
                HudPanel::Chapter => {
                    node.width = Val::Percent(36.0);
                    node.max_width = Val::Percent(36.0);
                    node.right = Val::Px(14.0 * units);
                    node.top = Val::Px(14.0 * units);
                }
                HudPanel::Objective => {
                    node.width = Val::Percent(44.0);
                    node.max_width = Val::Percent(44.0);
                    node.left = Val::Px(14.0 * units);
                    node.bottom = Val::Px(14.0 * units);
                }
                HudPanel::Controls => {
                    node.width = Val::Percent(44.0);
                    node.max_width = Val::Percent(44.0);
                    node.right = Val::Px(14.0 * units);
                    node.bottom = Val::Px(14.0 * units);
                }
                HudPanel::PartyStrip | HudPanel::MinimapDock => {}
            }
        } else {
            // Restore the original layouts after rotating or resizing back to landscape.
            match panel {
                HudPanel::Vitals => {
                    node.width = Val::Px(348.0);
                    node.max_width = Val::Auto;
                    node.left = Val::Px(18.0);
                    node.top = Val::Px(18.0);
                    node.padding = UiRect::all(Val::Px(14.0));
                    node.column_gap = Val::Px(12.0);
                }
                HudPanel::PartyStrip => {
                    node.left = Val::Px(18.0);
                    node.top = Val::Px(130.0);
                }
                HudPanel::Chapter => {
                    node.width = Val::Auto;
                    node.max_width = Val::Percent(42.0);
                    node.right = Val::Px(chapter_hud_right_px(
                        cfg!(target_arch = "wasm32"),
                        portrait_units,
                        compact_units,
                        scale.0,
                    ));
                    node.top = Val::Px(18.0);
                    node.padding = UiRect::axes(Val::Px(18.0), Val::Px(11.0));
                }
                HudPanel::MinimapDock => {
                    node.right = Val::Px(chapter_hud_right_px(
                        cfg!(target_arch = "wasm32"),
                        portrait_units,
                        compact_units,
                        scale.0,
                    ));
                    node.top = Val::Px(90.0);
                }
                HudPanel::Objective => {
                    node.width = Val::Auto;
                    node.max_width = Val::Percent(48.0);
                    node.left = Val::Px(18.0);
                    node.bottom = Val::Px(20.0);
                    node.padding = UiRect::axes(Val::Px(18.0), Val::Px(12.0));
                }
                HudPanel::Controls => {
                    node.width = Val::Auto;
                    node.max_width = Val::Auto;
                    node.right = Val::Px(18.0);
                    node.bottom = Val::Px(20.0);
                    node.padding = UiRect::axes(Val::Px(14.0), Val::Px(8.0));
                }
            }
        }
    }
    if let Some(units) = compact_units {
        for (panel, mut node) in &mut fills.p2() {
            match panel {
                HudPanel::Chapter => {
                    node.right = Val::Px(chapter_hud_right_px(
                        cfg!(target_arch = "wasm32"),
                        portrait_units,
                        compact_units,
                        scale.0,
                    ))
                }
                HudPanel::Objective => {
                    node.bottom = Val::Px(105.0 * units);
                    if portrait_units.is_none() {
                        node.min_height = Val::Px(100.0 * units);
                    }
                    node.max_width = Val::Percent(42.0);
                }
                _ => {}
            }
        }
    }
    if let Ok(mut node) = fills.p3().single_mut() {
        let size = portrait_units.map_or(56.0, |units| 40.0 * units);
        node.width = Val::Px(size);
        node.height = Val::Px(size);
    }
    let atlas_open = atlas.is_some_and(|a| a.0);
    for (mut visibility, panel) in &mut roots {
        let hide_aux = (compact_units.is_some() || portrait_units.is_some())
            && matches!(
                panel,
                Some(HudPanel::Controls | HudPanel::PartyStrip | HudPanel::MinimapDock)
            );
        *visibility = if inventory.0 || dialogue.active || atlas_open || hide_aux {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }

    if let Ok(mut node) = fills.p0().single_mut() {
        node.width = Val::Percent(
            (stats.hp.max(0) as f32 / stats.max_hp.max(1) as f32 * 100.0).clamp(0.0, 100.0),
        );
    }
    if let Ok(mut node) = fills.p1().single_mut() {
        node.width = Val::Percent(
            (stats.mp.max(0) as f32 / stats.max_mp.max(1) as f32 * 100.0).clamp(0.0, 100.0),
        );
    }
    for (stat, mut text) in &mut text_queries.p0() {
        let value = match stat {
            HudStat::Hp => format!("{}/{}", stats.hp.max(0), stats.max_hp),
            HudStat::Mp => format!("{}/{}", stats.mp.max(0), stats.max_mp),
            HudStat::Atk => stats.atk.to_string(),
            HudStat::Def => stats.def.to_string(),
            HudStat::Potions => stats.potions.to_string(),
            HudStat::Gold => stats.gold.to_string(),
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    if let (Some(_run), Some(scene)) = (run.as_deref(), scene.as_deref()) {
        let sel_skin = assets.load("ui/skins/card_selected.png");
        let sock_skin = assets.load("ui/skins/slot_socket.png");
        for (chip, mut img) in &mut fills.p5() {
            let cleared = scene.markers.get(chip.0).is_some_and(|m| m.cleared);
            img.image = if cleared {
                sel_skin.clone()
            } else {
                sock_skin.clone()
            };
        }
        for (chk, mut t, mut col) in &mut text_queries.p3() {
            if let Some(m) = scene.markers.get(chk.0) {
                t.0 = format!("{}{}", m.kind.label(), if m.cleared { "✓" } else { "" });
                col.0 = if m.cleared {
                    theme::GOLD_BRIGHT
                } else {
                    theme::TEXT
                };
            }
        }

        let all_req_cleared = scene.markers.iter().all(|m| m.cleared || m.kind.optional());
        let near_portal = all_req_cleared
            && scene
                .portals
                .iter()
                .any(|&(c, r)| (c - scene.col).abs() + (r - scene.row).abs() <= 1);
        let interact_prompt = nearby_marker(scene)
            .map(|idx| format!("◆ 按 [空格] {}", scene.markers[idx].kind.label()))
            .or_else(|| near_portal.then(|| "◆ 按 [空格] 踏入界门".to_string()));

        if let Ok(mut bnode) = fills.p4().single_mut() {
            bnode.display =
                if interact_prompt.is_some() && !inventory.0 && !dialogue.active && !atlas_open {
                    Display::Flex
                } else {
                    Display::None
                };
        }
        if let Ok(mut epct) = text_queries.p4().single_mut() {
            epct.0 = format!("探明 {}%", super::atlas_ui::exploration_percent(scene));
        }
        if let Ok(mut itext) = text_queries.p2().single_mut() {
            itext.0 = interact_prompt.unwrap_or_default();
        }

        // Concise 1-line compass cue (replaces verbose multi-line paragraph!)
        let compass = {
            let target = scene
                .markers
                .iter()
                .filter(|m| !m.cleared && !m.kind.optional())
                .min_by_key(|m| (m.col - scene.col).abs() + (m.row - scene.row).abs())
                .map(|m| (m.col, m.row, m.kind.label()))
                .or_else(|| scene.portals.first().map(|&(c, r)| (c, r, "界门")));
            target
                .map(|(c, r, name)| {
                    let ns = match (r - scene.row).signum() {
                        -1 => "北",
                        1 => "南",
                        _ => "",
                    };
                    let ew = match (c - scene.col).signum() {
                        -1 => "西",
                        1 => "东",
                        _ => "",
                    };
                    if ew.is_empty() && ns.is_empty() {
                        format!("· {name}就在身侧")
                    } else {
                        format!("· 方位：{ew}{ns}（{name}）")
                    }
                })
                .unwrap_or_default()
        };
        if let Ok(mut text) = text_queries.p1().single_mut() {
            text.0 = compass;
        }
    }
}

// ---------------------------------------------------------------------------
// Camera: zoomed-in follow view while walking
// ---------------------------------------------------------------------------

/// View height in world units while exploring (14 tiles); the camera follows
/// the hero, clamped so the view stays on the bordered map.
const VIEW_HEIGHT: f32 = 560.0;

pub fn zoom_camera_in(
    mut cameras: Query<&mut Projection, With<Camera2d>>,
    mut inventory: ResMut<InventoryOpen>,
) {
    inventory.0 = false;
    for mut projection in &mut cameras {
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            ortho.scaling_mode = ScalingMode::FixedVertical {
                viewport_height: VIEW_HEIGHT,
            };
        }
    }
}

pub fn zoom_camera_out(mut cameras: Query<(&mut Projection, &mut Transform), With<Camera2d>>) {
    for (mut projection, mut transform) in &mut cameras {
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            ortho.scaling_mode = ScalingMode::Fixed {
                width: 1280.0,
                height: 720.0,
            };
        }
        transform.translation.x = 0.0;
        transform.translation.y = 0.0;
    }
}

pub fn camera_follow(
    scene: Option<Res<RunSceneState>>,
    mut cameras: Query<(&Camera, &mut Transform, &mut Projection), With<Camera2d>>,
) {
    let Some(scene) = scene else { return };
    if scene.col < 0 {
        return;
    }
    let target = tile_to_world(scene.col, scene.row);
    // Use the real viewport so tall windows keep the hero in view.
    for (camera, mut transform, mut projection) in &mut cameras {
        let view_height = camera
            .logical_viewport_size()
            .map_or(VIEW_HEIGHT, |size| size.y.clamp(360.0, VIEW_HEIGHT));
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            ortho.scaling_mode = ScalingMode::FixedVertical {
                viewport_height: view_height,
            };
        }
        let aspect = camera
            .logical_viewport_size()
            .map_or(16.0 / 9.0, |size| size.x / size.y.max(1.0));
        let range_x = (MAP_W as f32 * TILE * 0.5 - view_height * aspect * 0.5).max(0.0);
        let range_y = (MAP_H as f32 * TILE * 0.5 - view_height * 0.5).max(0.0);
        let cx = target.x.clamp(-range_x, range_x);
        let cy = target.y.clamp(-range_y, range_y);
        transform.translation.x += (cx - transform.translation.x) * 0.12;
        transform.translation.y += (cy - transform.translation.y) * 0.12;
    }
}

// ---------------------------------------------------------------------------
// Esc inventory (行囊 · 修行录)
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn inventory_toggle(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut intent: ResMut<Intent>,
    mut inventory: ResMut<InventoryOpen>,
    tab: Res<super::inventory_ui::InventoryTab>,
    dialogue: Res<RunDialogue>,
    font: Res<GameFont>,
    anims: Res<AnimationAssets>,
    stats: Res<PlayerStats>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    cameras: Query<&Transform, With<Camera2d>>,
    open_ui: Query<Entity, With<InventoryUi>>,
) {
    if !intent.cancel || dialogue.active {
        return;
    }
    intent.cancel = false;
    let Some(run) = run else { return };

    if inventory.0 {
        for entity in &open_ui {
            commands.entity(entity).despawn();
        }
        inventory.0 = false;
        return;
    }
    inventory.0 = true;

    let cam = cameras
        .iter()
        .next()
        .map(|t| t.translation)
        .unwrap_or(Vec3::ZERO);
    let task_status = scene
        .as_deref()
        .map(|scene| journey_task_status_line(&run, scene))
        .unwrap_or_else(|| run.journey_task_receipt());
    super::inventory_ui::spawn_codex(
        &mut commands,
        &asset_server,
        &anims,
        &font,
        &stats,
        &run,
        task_status,
        cam,
        tab.0,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commission_waits_for_resolution_and_settles_only_once() {
        let mut run = RunState::new(&mut Rng::default());
        let mut stats = PlayerStats::default();
        let before = stats.gold;
        assert!(run.accept_route_commission(NodeKind::Event));
        let mut dialogue = RunDialogue::default();
        dialogue.open_event(0);
        dialogue.pending_commission = Some((MapKind::RiverTown, NodeKind::Event));
        assert_eq!(stats.gold, before);
        assert!(!run.is_route_commission_completed());
        settle_route_commission(&mut dialogue, &mut stats, &mut run);
        assert_eq!(stats.gold, before + 25);
        assert_eq!(run.route_contacts_helped, 1);
        assert!(run.is_route_commission_completed());
        assert!(dialogue.pending_commission.is_none());
        assert!(dialogue.lines.iter().any(|s| s.contains("路况照应")));
        let line_count = dialogue.lines.len();
        settle_route_commission(&mut dialogue, &mut stats, &mut run);
        // Repeated callbacks and even a replayed pending receipt cannot grant again.
        dialogue.pending_commission = Some((MapKind::RiverTown, NodeKind::Event));
        settle_route_commission(&mut dialogue, &mut stats, &mut run);
        assert_eq!(stats.gold, before + 25);
        assert_eq!(run.route_contacts_helped, 1);
        assert_eq!(dialogue.lines.len(), line_count);
    }

    #[test]
    fn wrong_target_does_not_pay_or_complete_accepted_commission() {
        let mut run = RunState::new(&mut Rng::default());
        assert!(run.accept_route_commission(NodeKind::Story));
        let mut stats = PlayerStats::default();
        let before = stats.gold;
        let mut dialogue = RunDialogue::default();
        dialogue.pending_commission = Some((MapKind::Capital, NodeKind::Market));
        settle_route_commission(&mut dialogue, &mut stats, &mut run);
        assert_eq!(stats.gold, before);
        assert!(run.is_route_commission_active());
        assert_eq!(run.route_contacts_helped, 0);
        dialogue.pending_commission = Some((MapKind::Capital, NodeKind::Story));
        settle_route_commission(&mut dialogue, &mut stats, &mut run);
        assert_eq!(stats.gold, before + 35);
    }

    #[test]
    fn commission_recovery_receipts_report_actual_capped_gain() {
        let mut stats = PlayerStats::default();
        stats.hp = stats.max_hp - 1;
        let line = grant_route_commission_reward(&mut stats, MapKind::Bamboo, NodeKind::Puzzle);
        assert_eq!(stats.hp, stats.max_hp);
        assert!(line.contains("实际恢复 1 点气血"));
        stats.mp = stats.max_mp - 2;
        let line =
            grant_route_commission_reward(&mut stats, MapKind::SouthernRoad, NodeKind::Event);
        assert_eq!(stats.mp, stats.max_mp);
        assert!(line.contains("实际回复灵力 2"));
        let line =
            grant_route_commission_reward(&mut stats, MapKind::FinalSanctum, NodeKind::Story);
        assert!(line.contains("气血 0,灵力 0"));
    }

    #[test]
    fn guide_explains_work_payment_and_existing_contract_status() {
        let mut run = RunState::new(&mut Rng::default());
        let (_, offered, _) =
            route_contact_dialogue(&run, MapKind::RiverTown, Some(NodeKind::Market));
        assert!(offered.iter().any(|line| line.contains("不强求购买")));
        assert!(offered.iter().any(|line| line.contains("25文")));
        assert!(offered.iter().any(|line| line.contains("之后回到此处")));
        run.accept_route_commission(NodeKind::Market);
        let (_, accepted, _) =
            route_contact_dialogue(&run, MapKind::RiverTown, Some(NodeKind::Market));
        assert!(accepted.iter().any(|line| line.contains("已接取")));
        run.complete_route_commission(NodeKind::Market);
        let (_, completed, _) = route_contact_dialogue(&run, MapKind::RiverTown, None);
        assert!(completed.iter().any(|line| line.contains("不会再次发放")));
    }

    const ALL_ROUTE_MAPS: [MapKind; 15] = [
        MapKind::Village,
        MapKind::Bamboo,
        MapKind::Cave,
        MapKind::MoonEchoCorridor,
        MapKind::RiverTown,
        MapKind::RiverReedBed,
        MapKind::PlagueVillage,
        MapKind::PlagueShrinePath,
        MapKind::Capital,
        MapKind::CapitalMansion,
        MapKind::MansionMirrorGallery,
        MapKind::SouthernRoad,
        MapKind::ThunderDrumPath,
        MapKind::FinalSanctum,
        MapKind::DreamWaterway,
    ];

    fn blocking_signature(tiles: &[Vec<Tile>]) -> Vec<u8> {
        tiles
            .iter()
            .flatten()
            .map(|tile| match tile {
                Tile::Wall | Tile::Structure => 1,
                Tile::Water => 2,
                _ => 0,
            })
            .collect()
    }

    fn test_scene(markers: Vec<SceneMarker>) -> RunSceneState {
        RunSceneState {
            map: MapKind::Village,
            tiles: Vec::new(),
            revealed: Vec::new(),
            col: 0,
            row: 0,
            facing_left: false,
            markers,
            portals: Vec::new(),
            flow: Vec::new(),
            hazards: Vec::new(),
            intro_shown: false,
            ..default()
        }
    }

    #[test]
    fn visited_guide_remains_talkable_without_trapping_flow_or_portal_navigation() {
        let mut map = MapData::build(MapKind::Village);
        map.tiles = vec![vec![Tile::Wall; MAP_W as usize]; MAP_H as usize];
        // A real walkable corridor makes the BFS distances and downhill direction exact.
        for col in 1..=9 {
            map.tiles[2][col] = Tile::Path;
        }
        let mut scene = test_scene(vec![
            SceneMarker {
                kind: NodeKind::Guide,
                col: 2,
                row: 2,
                cleared: false,
            },
            SceneMarker {
                kind: NodeKind::Story,
                col: 6,
                row: 2,
                cleared: false,
            },
        ]);
        scene.portals = vec![(9, 2)];
        recompute_flow(&mut scene, &map);
        assert_eq!(scene.flow[2][2], 0);
        assert_eq!(scene.flow[2][6], 0);

        scene.markers[0].cleared = true;
        recompute_flow(&mut scene, &map);
        assert!(scene.markers[0].is_visitable());
        assert_eq!(scene.flow, distance_field(&map, &[(6, 2)]));
        assert_eq!(scene.flow[2][2], 4);
        assert!(scene.flow[2][3] < scene.flow[2][2]);

        scene.markers[1].cleared = true;
        recompute_flow(&mut scene, &map);
        assert!(!scene.markers[1].is_visitable());
        assert!(scene.markers[0].is_visitable());
        assert_eq!(scene.flow, distance_field(&map, &[(9, 2)]));
        assert_eq!(scene.flow[2][9], 0);
        assert_eq!(scene.flow[2][2], 7);
        // Returning to the guide preserves portal steering after another conversation.
        scene.markers[0].cleared = true;
        recompute_flow(&mut scene, &map);
        assert_eq!(scene.flow[2][2], 7);
        assert!(scene.flow[2][3] < scene.flow[2][2]);
    }

    #[test]
    fn map_topology_all_biomes_are_connected_spacious_and_distinct() {
        let mut signatures: Vec<(MapKind, Vec<u8>)> = Vec::new();

        for (index, map_kind) in ALL_ROUTE_MAPS.into_iter().enumerate() {
            let mut rng = Rng(0x5EED_CAFE_D00D_BAAD);
            let tiles = generate_stage_tiles(map_kind, index, &mut rng);
            assert_eq!(tiles.len(), MAP_H as usize, "{map_kind:?} height");
            assert!(
                tiles.iter().all(|row| row.len() == MAP_W as usize),
                "{map_kind:?} width"
            );
            assert!(
                tiles[0].iter().all(|tile| *tile == Tile::Wall)
                    && tiles[MAP_H as usize - 1]
                        .iter()
                        .all(|tile| *tile == Tile::Wall),
                "{map_kind:?} must keep a closed border"
            );
            assert!(
                (0..MAP_H as usize).all(|row| tiles[row][0] == Tile::Wall
                    && tiles[row][MAP_W as usize - 1] == Tile::Wall),
                "{map_kind:?} must keep a closed border"
            );

            let walkable = tiles
                .iter()
                .flatten()
                .filter(|tile| tile.walkable())
                .count();
            assert!(
                walkable >= 150,
                "{map_kind:?} has only {walkable} open cells"
            );
            assert!(
                stage_exploration_span(&tiles) >= 24,
                "{map_kind:?} lacks an exploration route"
            );

            let generated = MapData::generated(map_kind, tiles.clone());
            let start = (1..MAP_W - 1)
                .find_map(|col| {
                    (1..MAP_H - 1)
                        .find(|row| generated.at(col, *row).walkable())
                        .map(|row| (col, row))
                })
                .expect("quality-gated map should have a spawn");
            let reachable = distance_field(&generated, &[start])
                .iter()
                .flatten()
                .filter(|distance| **distance != u16::MAX)
                .count();
            assert_eq!(
                reachable, walkable,
                "{map_kind:?} left disconnected walkable pockets"
            );

            let signature = blocking_signature(&tiles);
            for (other_kind, other) in &signatures {
                assert!(
                    signature != *other,
                    "{map_kind:?} duplicated {other_kind:?} topology"
                );
            }
            signatures.push((map_kind, signature));
        }
    }

    #[test]
    fn map_topology_repeated_finale_biomes_get_distinct_variants() {
        for (map_kind, stages) in [
            (MapKind::FinalSanctum, vec![0usize, 2, 4, 6, 8, 10]),
            (MapKind::DreamWaterway, vec![1usize, 3, 5, 7, 9]),
        ] {
            let mut signatures = Vec::new();
            for stage in stages {
                let mut rng = Rng(0xA11C_E5EED);
                let tiles = generate_stage_tiles(map_kind, 6 * 16 + stage, &mut rng);
                let signature = blocking_signature(&tiles);
                assert!(
                    signatures.iter().all(|known| *known != signature),
                    "{map_kind:?} repeated its topology at stage {}",
                    stage + 1
                );
                signatures.push(signature);
            }
        }
    }

    #[test]
    fn map_topology_all_route_stages_fit_required_and_optional_objectives() {
        use crate::game::roguelike::{JOURNEY_MAPS, JOURNEY_MARKER_PLANS};

        for (chapter, maps) in JOURNEY_MAPS.iter().enumerate() {
            for (stage, map_kind) in maps.iter().copied().enumerate() {
                let variant = chapter * 16 + stage;
                let mut rng =
                    Rng(0xF17E_1D5E_5EED_0001 ^ ((chapter as u64) << 12) ^ ((stage as u64) << 4));
                let mut tiles = generate_stage_tiles(map_kind, variant, &mut rng);
                let map = MapData::generated(map_kind, tiles.clone());
                let spawn = (1..MAP_W - 1)
                    .find_map(|col| {
                        (1..MAP_H - 1)
                            .find(|row| map.at(col, *row).walkable())
                            .map(|row| (col, row))
                    })
                    .expect("quality-gated map should have a spawn");
                let from_spawn = distance_field(&map, &[spawn]);
                let portal = (0..MAP_H)
                    .flat_map(|row| (0..MAP_W).map(move |col| (col, row)))
                    .filter(|(col, row)| from_spawn[*row as usize][*col as usize] != u16::MAX)
                    .max_by_key(|(col, row)| from_spawn[*row as usize][*col as usize])
                    .expect("quality-gated map should have a portal target");
                tiles[portal.1 as usize][portal.0 as usize] = Tile::Portal;

                let candidates: Vec<(i32, i32)> = (0..MAP_H)
                    .flat_map(|row| (0..MAP_W).map(move |col| (col, row)))
                    .filter(|(col, row)| {
                        let distance = from_spawn[*row as usize][*col as usize];
                        let portal_distance = (col - portal.0).abs() + (row - portal.1).abs();
                        distance != u16::MAX
                            && distance >= 6
                            && portal_distance >= 4
                            && tiles[*row as usize][*col as usize].walkable()
                    })
                    .collect();
                let mut markers = Vec::new();
                for kind in JOURNEY_MARKER_PLANS[chapter][stage]
                    .iter()
                    .copied()
                    .filter(|kind| *kind != NodeKind::Boss)
                {
                    assert!(
                        place_marker(&mut markers, &candidates, &mut rng, kind, 8),
                        "chapter {} stage {} {:?} dropped required {}",
                        chapter + 1,
                        stage + 1,
                        map_kind,
                        kind.label()
                    );
                }
                if route_puzzle_enabled(map_kind)
                    && !JOURNEY_MARKER_PLANS[chapter][stage].contains(&NodeKind::Boss)
                {
                    assert!(
                        place_marker(&mut markers, &candidates, &mut rng, NodeKind::Puzzle, 7,),
                        "chapter {} stage {} {:?} dropped its mechanism",
                        chapter + 1,
                        stage + 1,
                        map_kind
                    );
                }
                if !JOURNEY_MARKER_PLANS[chapter][stage].contains(&NodeKind::Boss) {
                    assert!(
                        place_marker(&mut markers, &candidates, &mut rng, NodeKind::Guide, 6,),
                        "chapter {} stage {} {:?} dropped its route contact",
                        chapter + 1,
                        stage + 1,
                        map_kind
                    );
                }
            }
        }
    }

    #[test]
    fn journey_task_condition_tracks_only_required_markers() {
        let mut rng = Rng::default();
        let run = RunState::new(&mut rng);
        let scene = test_scene(vec![
            SceneMarker {
                kind: NodeKind::Story,
                col: 1,
                row: 1,
                cleared: true,
            },
            SceneMarker {
                kind: NodeKind::Fight,
                col: 2,
                row: 1,
                cleared: false,
            },
            SceneMarker {
                kind: NodeKind::Puzzle,
                col: 3,
                row: 1,
                cleared: false,
            },
            SceneMarker {
                kind: NodeKind::Chest,
                col: 4,
                row: 1,
                cleared: false,
            },
            SceneMarker {
                kind: NodeKind::Guide,
                col: 5,
                row: 1,
                cleared: false,
            },
        ]);

        assert_eq!(mandatory_marker_progress(&scene), (1, 3));
        assert!(journey_task_condition(&run, &scene).contains("1/3"));
        assert!(journey_task_condition(&run, &scene).contains("遭遇战"));
        assert!(journey_task_status_line(&run, &scene).contains("空格"));
        assert!(!journey_task_status_line(&run, &scene).contains("签收"));
    }

    #[test]
    fn journey_task_condition_reports_gate_ready_and_boss_stage() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        let ready = test_scene(vec![
            SceneMarker {
                kind: NodeKind::Story,
                col: 1,
                row: 1,
                cleared: true,
            },
            SceneMarker {
                kind: NodeKind::Market,
                col: 2,
                row: 1,
                cleared: true,
            },
        ]);
        assert!(journey_task_condition(&run, &ready).contains("界门"));

        run.stage = run.stage_count() - 1;
        let boss = test_scene(vec![SceneMarker {
            kind: NodeKind::Boss,
            col: 1,
            row: 1,
            cleared: false,
        }]);
        assert!(journey_task_condition(&run, &boss).contains("迎战"));
    }

    #[test]
    fn route_puzzle_dialogue_records_required_mechanism_rewards() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        run.stage = 2;
        let mut stats = PlayerStats::default();

        let lines = puzzle::riddle(MapKind::MoonEchoCorridor).clues;
        let reward = grant_route_puzzle_reward(&mut stats, &mut run, MapKind::MoonEchoCorridor);

        assert!(!NodeKind::Puzzle.optional());
        assert!(route_puzzle_enabled(MapKind::MoonEchoCorridor));
        assert!(!route_puzzle_enabled(MapKind::Village));
        assert_eq!(
            route_puzzle_asset(MapKind::MoonEchoCorridor),
            "props/ai_cave_crystal.png"
        );
        assert!(lines.iter().any(|line| line.contains("晶石")));
        assert_eq!(run.route_puzzles_solved, 1);
        assert!(stats.max_mp > PlayerStats::default().max_mp);
        assert!(reward.contains("灵力上限"));
        assert!(run.journey_summary().contains("机关破除：1"));
    }

    #[test]
    fn route_contact_dialogue_tracks_optional_errand_until_target_clears() {
        let mut rng = Rng::default();
        let mut run = RunState::new(&mut rng);
        run.stage = 1;
        let mut stats = PlayerStats {
            hp: 40,
            max_hp: 80,
            ..default()
        };
        let scene = test_scene(vec![
            SceneMarker {
                kind: NodeKind::Event,
                col: 1,
                row: 1,
                cleared: false,
            },
            SceneMarker {
                kind: NodeKind::Puzzle,
                col: 2,
                row: 1,
                cleared: false,
            },
        ]);

        let target = route_commission_target(&scene);
        let (title, lines, portrait) = route_contact_dialogue(&run, MapKind::Bamboo, target);

        assert!(NodeKind::Guide.optional());
        assert_eq!(target, Some(NodeKind::Puzzle));
        assert!(title.contains("竹林斥候"));
        assert!(lines.iter().any(|line| line.contains("十里坡旧道")));
        assert!(lines.iter().any(|line| line.contains("路人签 卷1-02")));
        assert!(lines.iter().any(|line| line.contains("机关")));
        assert_eq!(portrait, "npcs/ai_bamboo_scout.png");
        assert!(run.accept_route_commission(NodeKind::Puzzle));
        assert!(!run.complete_route_commission(NodeKind::Event));
        let reward = route_commission_completion_line(
            &mut stats,
            &mut run,
            MapKind::Bamboo,
            NodeKind::Puzzle,
        )
        .expect("matching target should complete commission");
        assert_eq!(run.route_contacts_helped, 1);
        assert!(stats.hp > 40);
        assert!(reward.contains("路人委托回执"));
        assert!(run.is_route_commission_completed());
        assert!(run.route_guidance_summary().contains("草地遇敌-8%"));
        assert!(run.journey_summary().contains("路人回声：1"));
        assert!(run.journey_summary().contains("路人签：已回执"));
        assert!(run.journey_summary().contains("路况：风声初稳"));
    }

    #[test]
    fn run_fog_reveals_current_vision_and_keeps_memory() {
        let mut scene = test_scene(Vec::new());
        scene.col = 5;
        scene.row = 5;

        assert!(reveal_run_fog(&mut scene));
        assert!(scene.revealed[5][5]);
        assert!(!scene.revealed[0][0]);
        let eye = Vec2::new(5.0, 5.0);
        assert_eq!(run_fog_alpha_at(&scene, eye, eye), 0.0);
        assert_eq!(
            run_fog_alpha_at(&scene, Vec2::ZERO, eye),
            RUN_UNSEEN_FOG_ALPHA
        );
        // The rim fades: neighbouring texels never differ by a whole fog level
        // (the square fog stepped by 0.30 and 0.60).
        let mut previous = 0.0;
        for texel in 0..=(12 * RUN_FOG_TEXELS) {
            let x = 5.0 + texel as f32 / RUN_FOG_TEXELS as f32;
            let alpha = run_fog_alpha_at(&scene, Vec2::new(x, 5.0), eye);
            assert!((alpha - previous).abs() < 0.15, "fog steps at x={x}");
            previous = alpha;
        }
        assert!(matches!(
            run_fog_entity_visibility(&scene, 0, 0),
            Visibility::Hidden
        ));

        scene.col = 10;
        scene.row = 5;
        assert!(reveal_run_fog(&mut scene));
        assert!(scene.revealed[5][5]);
        let eye = Vec2::new(10.0, 5.0);
        let remembered = run_fog_alpha_at(&scene, Vec2::new(2.0, 5.0), eye);
        assert!((remembered - RUN_SEEN_FOG_ALPHA).abs() < 0.02);
        assert_eq!(run_fog_alpha_at(&scene, eye, eye), 0.0);
        assert!(matches!(
            run_fog_entity_visibility(&scene, 5, 5),
            Visibility::Inherited
        ));
    }

    #[test]
    fn market_marker_anchors_to_market_landmark_and_uses_distinct_icons() {
        let kinds = [
            NodeKind::Fight,
            NodeKind::Elite,
            NodeKind::Rest,
            NodeKind::Market,
            NodeKind::Story,
            NodeKind::Event,
        ];
        let mut icons = std::collections::HashSet::new();
        for kind in kinds {
            let icon = marker_icon_path(kind);
            assert!(
                icons.insert(icon),
                "{kind:?} reused another marker's icon: {icon}"
            );
            assert!(
                std::path::Path::new(&format!("assets/{icon}")).exists(),
                "missing icon asset: assets/{icon}"
            );
        }

        for (map, variant) in [
            (MapKind::Village, 0usize),
            (MapKind::RiverTown, 32),
            (MapKind::Capital, 64),
        ] {
            let mut rng = Rng(0xABCD_1234 + variant as u64);
            let tiles = generate_stage_tiles(map, variant, &mut rng);
            let built = MapData::generated(map, tiles.clone());
            let spawn = (2, MAP_H / 2);
            let from_spawn = distance_field(&built, &[spawn]);
            let anchor = places::anchor_tile_for_marker(
                NodeKind::Market,
                map,
                variant,
                &tiles,
                &from_spawn,
                (MAP_W - 2, MAP_H - 2),
                &[],
            )
            .expect("market landmark should expose a walkable front anchor");
            assert!(places::is_landmark_front_anchor(
                map, variant, anchor.0, anchor.1
            ));
        }
    }
    #[test]
    fn hud_safe_area_and_web_chapter_margin_prevent_overlaps() {
        assert!(is_hud_corner_occluded(2, 1));
        assert!(is_hud_corner_occluded(MAP_W - 2, 1));
        assert!(is_hud_corner_occluded(2, MAP_H - 2));
        assert!(is_hud_corner_occluded(MAP_W - 2, MAP_H - 2));
        assert!(!is_hud_corner_occluded(15, 8));

        // Web landscape always leaves >= 70 CSS px on the right for #settings-entry (44px at right:14px).
        for ui_scale in [0.65_f32, 1.0, 1.5] {
            let right_logical = chapter_hud_right_px(true, None, None, ui_scale);
            assert!((right_logical * ui_scale - 70.0).abs() < 0.01);
        }
        assert_eq!(chapter_hud_right_px(false, None, None, 1.0), 18.0);
    }

    #[test]
    fn character_and_landmark_scales_keep_human_to_architecture_proportions() {
        let ratio = COMPANION_SIZE / HERO_SIZE;
        assert!(
            (0.90..=1.0).contains(&ratio),
            "companion/hero ratio out of range: {ratio}"
        );
        let village = places::landmarks(MapKind::Village, 0);
        let inn = village.iter().find(|l| l.asset == "inn").unwrap();
        let market = village.iter().find(|l| l.asset == "market").unwrap();
        assert!(inn.visual_size() >= HERO_SIZE * 4.0);
        assert!(market.visual_size() >= HERO_SIZE * 2.5);
    }

    #[test]
    fn opening_stage_traces_wet_footprints_and_enables_night_rain() {
        assert!(stage_has_rain(0, 0, MapKind::Village));
        assert!(stage_has_rain(3, 1, MapKind::PlagueVillage));
        assert!(!stage_has_rain(4, 0, MapKind::Capital));

        let mut rng = Rng(0xA71A_5000_0000_0000);
        let tiles = generate_stage_tiles(MapKind::Village, 0, &mut rng);
        let map = MapData::generated(MapKind::Village, tiles);
        let path = shortest_walkable_path(&map, (7, 8), (16, 5));
        assert!(path.len() >= 8);
        assert_eq!(path.first().copied(), Some((7, 8)));
        assert_eq!(path.last().copied(), Some((16, 5)));
        for pair in path.windows(2) {
            let manhattan = (pair[0].0 - pair[1].0).abs() + (pair[0].1 - pair[1].1).abs();
            assert_eq!(manhattan, 1);
        }
    }
}

#[cfg(test)]
#[path = "scene_input_tests.rs"]
mod input_tests;

#[cfg(test)]
mod architecture_visibility_tests {
    use super::*;

    #[test]
    fn known_building_edge_reveals_architecture_and_preserves_correct_depth() {
        let mut app = App::new();
        let mut revealed = vec![vec![false; MAP_W as usize]; MAP_H as usize];
        revealed[7][5] = true; // Inn edge visible at spawn; its centre is not.
        app.insert_resource(RunSceneState {
            map: MapKind::Village,
            tiles: Vec::new(),
            revealed,
            col: 2,
            row: 8,
            facing_left: false,
            markers: Vec::new(),
            portals: Vec::new(),
            flow: Vec::new(),
            hazards: Vec::new(),
            intro_shown: true,
            ..default()
        })
        .add_systems(Update, update_architecture_depth);
        let building = SceneArchitecture {
            foot_row: 7,
            top_row: 5,
            left_col: 5,
            right_col: 9,
            walkover: false,
            role: ArchitectureRole::Body,
        };
        let body = app
            .world_mut()
            .spawn((
                building,
                Transform::default(),
                Visibility::Hidden,
                Sprite::default(),
            ))
            .id();
        let shadow = app
            .world_mut()
            .spawn((
                SceneArchitecture {
                    role: ArchitectureRole::Shadow,
                    ..building
                },
                Transform::default(),
                Visibility::Hidden,
                Sprite::default(),
            ))
            .id();
        let light = app
            .world_mut()
            .spawn((
                SceneArchitecture {
                    role: ArchitectureRole::Light,
                    ..building
                },
                Transform::default(),
                Visibility::Hidden,
                Sprite::default(),
            ))
            .id();
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(body).unwrap(),
            Visibility::Inherited
        );
        assert_eq!(
            *app.world().get::<Visibility>(light).unwrap(),
            Visibility::Inherited
        );
        assert_eq!(
            app.world().get::<Transform>(light).unwrap().translation.z,
            4.0
        );
        assert!(app.world().get::<Transform>(body).unwrap().translation.z < 10.0);
        assert_eq!(app.world().get::<Sprite>(body).unwrap().color.alpha(), 1.0);
        app.world_mut().resource_mut::<RunSceneState>().row = 4;
        app.world_mut().resource_mut::<RunSceneState>().col = 7;
        app.update();
        assert!(app.world().get::<Transform>(body).unwrap().translation.z > 10.0);
        assert!(app.world().get::<Transform>(shadow).unwrap().translation.z < 7.0);
        assert!(app.world().get::<Sprite>(body).unwrap().color.alpha() < 1.0);
        {
            let mut scene = app.world_mut().resource_mut::<RunSceneState>();
            scene.col = MAP_W - 2;
            scene.row = MAP_H - 2;
        }
        app.update();
        assert_eq!(app.world().get::<Sprite>(body).unwrap().color.alpha(), 1.0);
        assert_eq!(
            *app.world().get::<Visibility>(body).unwrap(),
            Visibility::Inherited
        );
        app.world_mut().resource_mut::<RunSceneState>().revealed[7][5] = false;
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(body).unwrap(),
            Visibility::Hidden
        );
        app.world_mut().resource_mut::<RunSceneState>().revealed[7][9] = true;
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(body).unwrap(),
            Visibility::Inherited
        );
    }
}
