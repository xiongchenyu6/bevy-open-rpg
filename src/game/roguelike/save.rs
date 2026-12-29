//! Lightweight, zero-dependency mid-run checkpoint persistence (御剑行 · 轮回存档).
//!
//! Saves and restores `PlayerStats`, `Rng`, `RunState`, and the active
//! `RunSceneState` (including terrain, fog memory, cleared markers, and hero
//! tile) so players can close the desktop window or refresh the browser mid-run
//! and seamlessly resume from the Title screen (`继续轮回`).
//!
//! Permadeath is preserved: entering `AppState::Ending` (victory or defeat)
//! deletes the active checkpoint. Headless tests and `capture` runs do not
//! carry `InteractiveInputState` and never read or write user save slots.

use bevy::prelude::*;
#[cfg(target_arch = "wasm32")]
use js_sys::wasm_bindgen::JsCast;

use super::super::battle::BattleLesson;
use super::super::core::{MAP_H, MAP_W, PlayerStats, Rng};
use super::super::journey::{BossKind, MapKind};
use super::event::RunDialogue;
use super::graph::NodeKind;
use super::grid::{MapData, Tile};
use super::hex::ALL_HEXES;
use super::narrative::{NarrativeKind, NarrativeRecord};
use super::scene::{RunSceneState, SceneMarker};
use super::skill::{ALL_SKILLS, SkillId};
use super::{
    ALL_RELICS, CHAPTER_COUNT, RunCampTactic, RunChapterVow, RunRouteCommission, RunState,
};

const SAVE_HEADER: &str = "LOVE_RPG_SAVE_V2";
#[cfg(target_arch = "wasm32")]
const WEB_STORAGE_KEY: &str = "love-rpg-run-v2";

pub struct SavedRun {
    pub stats: PlayerStats,
    pub rng: Rng,
    pub run: RunState,
    pub scene: Option<RunSceneState>,
}

impl SavedRun {
    /// Human-readable summary shown on the Title `继续轮回` button.
    pub fn summary_badge(&self) -> String {
        let beat = self.run.journey_beat();
        format!(
            "{} · {}（气血 {}/{} · 法宝 {} · 仙术 {}）",
            self.run.chapter_def().title,
            beat.place,
            self.stats.hp.max(0),
            self.stats.max_hp,
            self.run.relics.len(),
            self.run.skills.len(),
        )
    }
}

const ALL_MAPS: [MapKind; 16] = [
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
    MapKind::Village,
];

fn map_to_id(map: MapKind) -> usize {
    ALL_MAPS[..15].iter().position(|&m| m == map).unwrap_or(0)
}

fn id_to_map(id: usize) -> Option<MapKind> {
    ALL_MAPS.get(id).copied()
}

const ALL_BOSSES: [BossKind; 7] = [
    BossKind::MountainFiend,
    BossKind::MoonWraith,
    BossKind::RiverDemon,
    BossKind::MiasmaRoot,
    BossKind::MirrorMinister,
    BossKind::ThunderQilin,
    BossKind::DreamEclipse,
];

fn boss_to_id(boss: BossKind) -> usize {
    ALL_BOSSES.iter().position(|&b| b == boss).unwrap_or(0)
}

fn id_to_boss(id: usize) -> Option<BossKind> {
    ALL_BOSSES.get(id).copied()
}

const ALL_NODES: [NodeKind; 11] = [
    NodeKind::Fight,
    NodeKind::Elite,
    NodeKind::Event,
    NodeKind::Story,
    NodeKind::Rest,
    NodeKind::Market,
    NodeKind::Puzzle,
    NodeKind::Boss,
    NodeKind::Chest,
    NodeKind::Spring,
    NodeKind::Guide,
];

fn node_to_id(node: NodeKind) -> usize {
    ALL_NODES.iter().position(|&n| n == node).unwrap_or(0)
}

fn id_to_node(id: usize) -> Option<NodeKind> {
    ALL_NODES.get(id).copied()
}

const ALL_TACTICS: [RunCampTactic; 4] = [
    RunCampTactic::Breath,
    RunCampTactic::SwordGuard,
    RunCampTactic::LingerWard,
    RunCampTactic::SpiritFocus,
];

fn tactic_to_id(tactic: RunCampTactic) -> usize {
    ALL_TACTICS.iter().position(|&t| t == tactic).unwrap_or(0)
}

fn id_to_tactic(id: usize) -> Option<RunCampTactic> {
    ALL_TACTICS.get(id).copied()
}

const ALL_VOWS: [RunChapterVow; 3] = [
    RunChapterVow::Heart,
    RunChapterVow::Resolve,
    RunChapterVow::Twin,
];

fn vow_to_id(vow: RunChapterVow) -> usize {
    ALL_VOWS.iter().position(|&v| v == vow).unwrap_or(0)
}

fn id_to_vow(id: usize) -> Option<RunChapterVow> {
    ALL_VOWS.get(id).copied()
}

const ALL_LESSONS: [BattleLesson; 4] = [
    BattleLesson::Charge,
    BattleLesson::Heavy,
    BattleLesson::Counter,
    BattleLesson::Break,
];

fn lesson_to_id(lesson: BattleLesson) -> usize {
    ALL_LESSONS.iter().position(|&l| l == lesson).unwrap_or(0)
}

fn id_to_lesson(id: usize) -> Option<BattleLesson> {
    ALL_LESSONS.get(id).copied()
}

fn tile_to_char(tile: Tile) -> char {
    match tile {
        Tile::Path => '.',
        Tile::Grass => ',',
        Tile::Wall => '#',
        Tile::Structure => 'S',
        Tile::Bridge => '=',
        Tile::Water => '~',
        Tile::Npc => 'N',
        Tile::Portal => '>',
    }
}

fn char_to_tile(ch: char) -> Tile {
    match ch {
        ',' => Tile::Grass,
        '#' => Tile::Wall,
        'S' => Tile::Structure,
        '=' => Tile::Bridge,
        '~' => Tile::Water,
        'N' => Tile::Npc,
        '>' => Tile::Portal,
        _ => Tile::Path,
    }
}

fn escape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn unescape_field(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn join_usize(items: &[usize]) -> String {
    items
        .iter()
        .map(usize::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_usize_list(s: &str) -> Vec<usize> {
    if s.trim().is_empty() {
        return Vec::new();
    }
    s.split(',')
        .filter_map(|part| part.trim().parse::<usize>().ok())
        .collect()
}

fn join_pairs(items: &[(usize, usize)]) -> String {
    items
        .iter()
        .map(|(a, b)| format!("{a}:{b}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_pairs(s: &str) -> Vec<(usize, usize)> {
    if s.trim().is_empty() {
        return Vec::new();
    }
    s.split(',')
        .filter_map(|part| {
            let (a, b) = part.trim().split_once(':')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .collect()
}

fn join_i32_pairs(items: &[(i32, i32)]) -> String {
    items
        .iter()
        .map(|(a, b)| format!("{a}:{b}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_i32_pairs(s: &str) -> Vec<(i32, i32)> {
    if s.trim().is_empty() {
        return Vec::new();
    }
    s.split(',')
        .filter_map(|part| {
            let (a, b) = part.trim().split_once(':')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .collect()
}

pub fn serialize_run(
    stats: &PlayerStats,
    rng: &Rng,
    run: &RunState,
    scene: Option<&RunSceneState>,
) -> String {
    let mut lines = Vec::with_capacity(48);
    lines.push(SAVE_HEADER.to_string());
    lines.push(format!("name={}", escape_field(&stats.name)));
    lines.push(format!(
        "stats={},{},{},{},{},{},{},{}",
        stats.hp,
        stats.max_hp,
        stats.mp,
        stats.max_mp,
        stats.atk,
        stats.def,
        stats.potions,
        stats.gold
    ));
    lines.push(format!("rng={}", rng.0));
    lines.push(format!("chapter={}", run.chapter));
    lines.push(format!("stage={}", run.stage));
    lines.push(format!("play_seconds={:.3}", run.play_seconds));
    lines.push(format!(
        "chapter_play_seconds={}",
        run.chapter_play_seconds
            .iter()
            .map(|v| format!("{v:.3}"))
            .collect::<Vec<_>>()
            .join(",")
    ));
    lines.push(format!(
        "last_map={}",
        run.last_map
            .map(|m| map_to_id(m).to_string())
            .unwrap_or_else(|| "none".into())
    ));
    lines.push(format!("boss={}", boss_to_id(run.boss)));
    let relic_ids: Vec<usize> = run
        .relics
        .iter()
        .filter_map(|r| ALL_RELICS.iter().position(|x| x == r))
        .collect();
    lines.push(format!("relics={}", join_usize(&relic_ids)));
    let hex_ids: Vec<usize> = run
        .hexes
        .iter()
        .filter_map(|h| ALL_HEXES.iter().position(|x| x == h))
        .collect();
    lines.push(format!("hexes={}", join_usize(&hex_ids)));
    let skill_ids: Vec<usize> = run
        .skills
        .iter()
        .filter_map(|s| ALL_SKILLS.iter().position(|x| x == s))
        .collect();
    lines.push(format!("skills={}", join_usize(&skill_ids)));
    lines.push(format!("daoxin={}", run.daoxin));
    lines.push(format!("qingyuan={}", run.qingyuan));
    lines.push(format!("card_shown={}", u8::from(run.card_shown)));
    lines.push(format!("seen_events={}", join_usize(&run.seen_events)));
    lines.push(format!(
        "seen_story_scenes={}",
        join_pairs(&run.seen_story_scenes)
    ));
    lines.push(format!(
        "accepted_tasks={}",
        join_pairs(&run.accepted_journey_tasks)
    ));
    lines.push(format!(
        "completed_tasks={}",
        join_pairs(&run.completed_journey_tasks)
    ));
    lines.push(format!("chapter_seals={}", join_usize(&run.chapter_seals)));
    lines.push(format!(
        "active_commission={}",
        run.active_route_commission
            .map(|c| format!("{}:{}:{}", c.chapter, c.stage, node_to_id(c.target)))
            .unwrap_or_else(|| "none".into())
    ));
    lines.push(format!(
        "completed_commissions={}",
        join_pairs(&run.completed_route_commissions)
    ));
    let vow_pairs: Vec<(usize, usize)> = run
        .chapter_vows
        .iter()
        .map(|&(ch, vow)| (ch, vow_to_id(vow)))
        .collect();
    lines.push(format!("chapter_vows={}", join_pairs(&vow_pairs)));
    lines.push(format!("camp_scenes={}", join_pairs(&run.camp_scenes_seen)));
    lines.push(format!(
        "active_tactic={}",
        run.active_camp_tactic
            .map(|t| tactic_to_id(t).to_string())
            .unwrap_or_else(|| "none".into())
    ));
    lines.push(format!("contacts_helped={}", run.route_contacts_helped));
    lines.push(format!("puzzles_solved={}", run.route_puzzles_solved));
    lines.push(format!("fights_won={}", run.fights_won));
    let lesson_ids: Vec<usize> = run
        .battle_lessons_seen
        .iter()
        .map(|&l| lesson_to_id(l))
        .collect();
    lines.push(format!("lessons={}", join_usize(&lesson_ids)));
    lines.push(format!("puzzle_mistakes={}", run.puzzle_mistakes));
    lines.push(format!("revive_used={}", u8::from(run.revive_used)));
    lines.push(format!(
        "chains={},{},{},{}",
        run.fox_stage, run.fox_kind, run.qin_stage, run.qin_kind
    ));

    for rec in &run.narrative_log {
        let kind_tag = match rec.kind {
            NarrativeKind::Event(idx) => format!("E:{idx}"),
            NarrativeKind::Story(ch, idx) => format!("S:{ch}:{idx}"),
        };
        lines.push(format!(
            "log={}\t{}\t{}\t{}\t{}",
            kind_tag,
            rec.chapter,
            escape_field(&rec.title),
            escape_field(&rec.choice),
            escape_field(&rec.receipt)
        ));
    }

    if let Some(scene) = scene
        && scene.tiles.len() == MAP_H as usize
        && scene.tiles.iter().all(|row| row.len() == MAP_W as usize)
    {
        lines.push(format!(
            "scene_meta={},{},{},{},{},{}",
            map_to_id(scene.map),
            scene.col,
            scene.row,
            u8::from(scene.facing_left),
            u8::from(scene.intro_shown),
            u8::from(scene.mimic_awake)
        ));
        let mut tile_str = String::with_capacity((MAP_W * MAP_H) as usize);
        for row in &scene.tiles {
            for &tile in row {
                tile_str.push(tile_to_char(tile));
            }
        }
        lines.push(format!("scene_tiles={tile_str}"));
        if scene.revealed.len() == MAP_H as usize
            && scene.revealed.iter().all(|row| row.len() == MAP_W as usize)
        {
            let mut rev_str = String::with_capacity((MAP_W * MAP_H) as usize);
            for row in &scene.revealed {
                for &cell in row {
                    rev_str.push(if cell { '1' } else { '0' });
                }
            }
            lines.push(format!("scene_revealed={rev_str}"));
        }
        let marker_str = scene
            .markers
            .iter()
            .map(|m| {
                format!(
                    "{}:{}:{}:{}",
                    node_to_id(m.kind),
                    m.col,
                    m.row,
                    u8::from(m.cleared)
                )
            })
            .collect::<Vec<_>>()
            .join(",");
        lines.push(format!("scene_markers={marker_str}"));
        lines.push(format!("scene_portals={}", join_i32_pairs(&scene.portals)));
        lines.push(format!("scene_hazards={}", join_i32_pairs(&scene.hazards)));
    }

    lines.join("\n")
}

pub fn deserialize_run(raw: &str) -> Option<SavedRun> {
    let mut iter = raw.lines();
    if iter.next()?.trim() != SAVE_HEADER {
        return None;
    }

    let mut stats = PlayerStats::default();
    let mut rng = Rng::default();
    let mut run = RunState::new(&mut Rng(0x517C_C1B7_2722_0A95));
    run.skills.clear();

    let mut scene_meta: Option<(MapKind, i32, i32, bool, bool, bool)> = None;
    let mut scene_tiles: Option<Vec<Vec<Tile>>> = None;
    let mut scene_revealed: Vec<Vec<bool>> = Vec::new();
    let mut scene_markers: Vec<SceneMarker> = Vec::new();
    let mut scene_portals: Vec<(i32, i32)> = Vec::new();
    let mut scene_hazards: Vec<(i32, i32)> = Vec::new();

    for line in iter {
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        match key {
            "name" => stats.name = unescape_field(val),
            "stats" => {
                let parts: Vec<&str> = val.split(',').collect();
                if parts.len() != 8 {
                    return None;
                }
                stats.hp = parts[0].parse().ok()?;
                stats.max_hp = parts[1].parse().ok()?;
                stats.mp = parts[2].parse().ok()?;
                stats.max_mp = parts[3].parse().ok()?;
                stats.atk = parts[4].parse().ok()?;
                stats.def = parts[5].parse().ok()?;
                stats.potions = parts[6].parse().ok()?;
                stats.gold = parts[7].parse().ok()?;
            }
            "rng" => {
                let seed = val.parse::<u64>().ok()?;
                rng = Rng(if seed == 0 { 1 } else { seed });
            }
            "chapter" => {
                let ch = val.parse::<usize>().ok()?;
                if ch >= CHAPTER_COUNT {
                    return None;
                }
                run.chapter = ch;
            }
            "stage" => run.stage = val.parse().ok()?,
            "play_seconds" => run.play_seconds = val.parse().unwrap_or(0.0),
            "chapter_play_seconds" => {
                for (idx, part) in val.split(',').enumerate().take(CHAPTER_COUNT) {
                    run.chapter_play_seconds[idx] = part.parse().unwrap_or(0.0);
                }
            }
            "last_map" => {
                run.last_map = if val == "none" {
                    None
                } else {
                    val.parse::<usize>().ok().and_then(id_to_map)
                };
            }
            "boss" => {
                run.boss = val.parse::<usize>().ok().and_then(id_to_boss)?;
            }
            "relics" => {
                run.relics = parse_usize_list(val)
                    .into_iter()
                    .filter_map(|id| ALL_RELICS.get(id).copied())
                    .collect();
            }
            "hexes" => {
                run.hexes = parse_usize_list(val)
                    .into_iter()
                    .filter_map(|id| ALL_HEXES.get(id).copied())
                    .collect();
            }
            "skills" => {
                run.skills = parse_usize_list(val)
                    .into_iter()
                    .filter_map(|id| ALL_SKILLS.get(id).copied())
                    .collect();
            }
            "daoxin" => run.daoxin = val.parse().unwrap_or(0),
            "qingyuan" => run.qingyuan = val.parse().unwrap_or(0),
            "card_shown" => run.card_shown = val == "1",
            "seen_events" => run.seen_events = parse_usize_list(val),
            "seen_story_scenes" => run.seen_story_scenes = parse_pairs(val),
            "accepted_tasks" => run.accepted_journey_tasks = parse_pairs(val),
            "completed_tasks" => run.completed_journey_tasks = parse_pairs(val),
            "chapter_seals" => run.chapter_seals = parse_usize_list(val),
            "active_commission" => {
                run.active_route_commission = if val == "none" {
                    None
                } else {
                    let parts: Vec<&str> = val.split(':').collect();
                    if parts.len() == 3 {
                        Some(RunRouteCommission {
                            chapter: parts[0].parse().ok()?,
                            stage: parts[1].parse().ok()?,
                            target: id_to_node(parts[2].parse().ok()?)?,
                        })
                    } else {
                        None
                    }
                };
            }
            "completed_commissions" => run.completed_route_commissions = parse_pairs(val),
            "chapter_vows" => {
                run.chapter_vows = parse_pairs(val)
                    .into_iter()
                    .filter_map(|(ch, vow_id)| Some((ch, id_to_vow(vow_id)?)))
                    .collect();
            }
            "camp_scenes" => run.camp_scenes_seen = parse_pairs(val),
            "active_tactic" => {
                run.active_camp_tactic = if val == "none" {
                    None
                } else {
                    val.parse::<usize>().ok().and_then(id_to_tactic)
                };
            }
            "contacts_helped" => run.route_contacts_helped = val.parse().unwrap_or(0),
            "puzzles_solved" => run.route_puzzles_solved = val.parse().unwrap_or(0),
            "fights_won" => run.fights_won = val.parse().unwrap_or(0),
            "lessons" => {
                run.battle_lessons_seen = parse_usize_list(val)
                    .into_iter()
                    .filter_map(id_to_lesson)
                    .collect();
            }
            "puzzle_mistakes" => run.puzzle_mistakes = val.parse().unwrap_or(0),
            "revive_used" => run.revive_used = val == "1",
            "chains" => {
                let parts: Vec<&str> = val.split(',').collect();
                if parts.len() == 4 {
                    run.fox_stage = parts[0].parse().unwrap_or(0);
                    run.fox_kind = parts[1].parse().unwrap_or(0);
                    run.qin_stage = parts[2].parse().unwrap_or(0);
                    run.qin_kind = parts[3].parse().unwrap_or(0);
                }
            }
            "log" => {
                let cols: Vec<&str> = val.splitn(5, '\t').collect();
                if cols.len() == 5 {
                    let kind = if let Some(rest) = cols[0].strip_prefix("E:") {
                        NarrativeKind::Event(rest.parse().ok()?)
                    } else if let Some(rest) = cols[0].strip_prefix("S:") {
                        let (ch, idx) = rest.split_once(':')?;
                        NarrativeKind::Story(ch.parse().ok()?, idx.parse().ok()?)
                    } else {
                        continue;
                    };
                    run.narrative_log.push(NarrativeRecord {
                        kind,
                        chapter: cols[1].parse().unwrap_or(0),
                        title: unescape_field(cols[2]),
                        choice: unescape_field(cols[3]),
                        receipt: unescape_field(cols[4]),
                    });
                }
            }
            "scene_meta" => {
                let parts: Vec<&str> = val.split(',').collect();
                if parts.len() == 6 {
                    scene_meta = Some((
                        id_to_map(parts[0].parse().ok()?)?,
                        parts[1].parse().ok()?,
                        parts[2].parse().ok()?,
                        parts[3] == "1",
                        parts[4] == "1",
                        parts[5] == "1",
                    ));
                }
            }
            "scene_tiles" => {
                let chars: Vec<char> = val.chars().collect();
                if chars.len() == (MAP_W * MAP_H) as usize {
                    let mut rows = Vec::with_capacity(MAP_H as usize);
                    for r in 0..MAP_H as usize {
                        let start = r * MAP_W as usize;
                        let row = chars[start..start + MAP_W as usize]
                            .iter()
                            .copied()
                            .map(char_to_tile)
                            .collect();
                        rows.push(row);
                    }
                    scene_tiles = Some(rows);
                }
            }
            "scene_revealed" => {
                let chars: Vec<char> = val.chars().collect();
                if chars.len() == (MAP_W * MAP_H) as usize {
                    let mut rows = Vec::with_capacity(MAP_H as usize);
                    for r in 0..MAP_H as usize {
                        let start = r * MAP_W as usize;
                        let row = chars[start..start + MAP_W as usize]
                            .iter()
                            .map(|&c| c == '1')
                            .collect();
                        rows.push(row);
                    }
                    scene_revealed = rows;
                }
            }
            "scene_markers" => {
                if !val.trim().is_empty() {
                    for item in val.split(',') {
                        let p: Vec<&str> = item.split(':').collect();
                        if p.len() == 4
                            && let (Some(kind), Ok(col), Ok(row)) = (
                                p[0].parse().ok().and_then(id_to_node),
                                p[1].parse(),
                                p[2].parse(),
                            )
                        {
                            scene_markers.push(SceneMarker {
                                kind,
                                col,
                                row,
                                cleared: p[3] == "1",
                            });
                        }
                    }
                }
            }
            "scene_portals" => scene_portals = parse_i32_pairs(val),
            "scene_hazards" => scene_hazards = parse_i32_pairs(val),
            _ => {}
        }
    }

    if stats.hp <= 0 || stats.max_hp <= 0 || run.stage >= run.stage_count() {
        return None;
    }
    if run.skills.is_empty() {
        run.skills.push(SkillId::SwordGleam);
    }

    let scene =
        if let (Some((map_kind, col, row, facing_left, intro_shown, mimic_awake)), Some(tiles)) =
            (scene_meta, scene_tiles)
        {
            let mut s = RunSceneState {
                map: map_kind,
                tiles: tiles.clone(),
                revealed: scene_revealed,
                col,
                row,
                facing_left,
                markers: scene_markers,
                portals: scene_portals,
                hazards: scene_hazards,
                intro_shown,
                mimic_awake,
                ..default()
            };
            let map = MapData::generated(map_kind, tiles);
            super::scene::recompute_flow(&mut s, &map);
            Some(s)
        } else {
            None
        };

    Some(SavedRun {
        stats,
        rng,
        run,
        scene,
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn native_save_path() -> Option<std::path::PathBuf> {
    if let Ok(override_path) = std::env::var("LOVE_RPG_SAVE_PATH") {
        let trimmed = override_path.trim();
        if trimmed.is_empty() || trimmed == "0" || trimmed.eq_ignore_ascii_case("off") {
            return None;
        }
        return Some(std::path::PathBuf::from(trimmed));
    }
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.trim().is_empty()
    {
        return Some(
            std::path::PathBuf::from(xdg)
                .join("love-rpg")
                .join("run_save_v2.txt"),
        );
    }
    let home = std::env::var("HOME").ok()?;
    if home.trim().is_empty() {
        return None;
    }
    Some(
        std::path::PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("love-rpg")
            .join("run_save_v2.txt"),
    )
}

pub fn write_saved_run(
    stats: &PlayerStats,
    rng: &Rng,
    run: &RunState,
    scene: Option<&RunSceneState>,
) {
    let payload = serialize_run(stats, rng, run, scene);
    #[cfg(not(target_arch = "wasm32"))]
    {
        let Some(path) = native_save_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, payload);
    }
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(storage) = js_sys::Reflect::get(&window, &"localStorage".into())
            && !storage.is_null()
            && !storage.is_undefined()
            && let Ok(set_fn) = js_sys::Reflect::get(&storage, &"setItem".into())
            && let Some(func) = set_fn.dyn_ref::<js_sys::Function>()
        {
            let _ = func.call2(&storage, &WEB_STORAGE_KEY.into(), &payload.into());
        }
    }
}

pub fn load_saved_run() -> Option<SavedRun> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = native_save_path()?;
        let raw = std::fs::read_to_string(path).ok()?;
        deserialize_run(&raw)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let window = web_sys::window()?;
        let storage = js_sys::Reflect::get(&window, &"localStorage".into()).ok()?;
        if storage.is_null() || storage.is_undefined() {
            return None;
        }
        let get_fn = js_sys::Reflect::get(&storage, &"getItem".into()).ok()?;
        let func = get_fn.dyn_ref::<js_sys::Function>()?;
        let val = func.call1(&storage, &WEB_STORAGE_KEY.into()).ok()?;
        let raw = val.as_string()?;
        deserialize_run(&raw)
    }
}

pub fn clear_saved_run() {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(path) = native_save_path() {
            let _ = std::fs::remove_file(path);
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(storage) = js_sys::Reflect::get(&window, &"localStorage".into())
            && !storage.is_null()
            && !storage.is_undefined()
            && let Ok(rm_fn) = js_sys::Reflect::get(&storage, &"removeItem".into())
            && let Some(func) = rm_fn.dyn_ref::<js_sys::Function>()
        {
            let _ = func.call1(&storage, &WEB_STORAGE_KEY.into());
        }
    }
}

fn checkpoint_fingerprint(stats: &PlayerStats, run: &RunState, scene: &RunSceneState) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    mix(run.chapter as u64);
    mix(run.stage as u64);
    mix(stats.hp as u64);
    mix(stats.max_hp as u64);
    mix(stats.mp as u64);
    mix(stats.max_mp as u64);
    mix(stats.atk as u64);
    mix(stats.def as u64);
    mix(stats.potions as u64);
    mix(stats.gold as u64);
    mix(run.daoxin as u64);
    mix(run.qingyuan as u64);
    mix(run.relics.len() as u64);
    mix(run.skills.len() as u64);
    mix(run.hexes.len() as u64);
    mix(run.fights_won as u64);
    mix(run.route_contacts_helped as u64);
    mix(run.route_puzzles_solved as u64);
    mix(u64::from(run.is_route_commission_active()));
    mix(u64::from(run.card_shown));
    mix(scene.col as u64);
    mix(scene.row as u64);
    mix(u64::from(scene.intro_shown));
    mix(u64::from(scene.mimic_awake));
    let mut cleared_bits = 0u64;
    for (idx, m) in scene.markers.iter().enumerate().take(32) {
        if m.cleared {
            cleared_bits |= 1u64 << idx;
        }
    }
    mix(cleared_bits);
    h
}

pub fn autosave_run_checkpoint(
    time: Res<Time>,
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    dialogue: Res<RunDialogue>,
    stats: Res<PlayerStats>,
    rng: Res<Rng>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    mut last_saved: Local<(u64, f32)>,
) {
    if interactive.is_none() || dialogue.active {
        return;
    }
    let (Some(run), Some(scene)) = (run, scene) else {
        return;
    };
    if stats.hp <= 0 || run.outcome.is_some() {
        return;
    }
    last_saved.1 = (last_saved.1 - time.delta_secs()).max(0.0);
    let fp = checkpoint_fingerprint(&stats, &run, &scene);
    if fp != last_saved.0 && last_saved.1 <= 0.0 {
        write_saved_run(&stats, &rng, &run, Some(&scene));
        last_saved.0 = fp;
        last_saved.1 = 0.6;
    }
}

pub fn clear_checkpoint_on_ending(interactive: Option<Res<crate::game::InteractiveInputState>>) {
    if interactive.is_some() {
        clear_saved_run();
    }
}

#[cfg(test)]
mod tests {
    use super::super::Relic;
    use super::super::hex::HexMark;
    use super::*;

    #[test]
    fn round_trip_preserves_run_stats_and_scene_state() {
        let mut rng = Rng(0x1234_5678_9ABC_DEF0);
        let mut stats = PlayerStats::default();
        stats.hp = 64;
        stats.max_hp = 96;
        stats.mp = 18;
        stats.max_mp = 28;
        stats.atk = 21;
        stats.def = 8;
        stats.potions = 5;
        stats.gold = 145;

        let mut run = RunState::new(&mut rng);
        run.chapter = 1;
        run.stage = 2;
        run.daoxin = 3;
        run.qingyuan = 5;
        run.card_shown = true;
        run.relics = vec![Relic::SwordTassel, Relic::PeachHairpin];
        run.hexes = vec![HexMark::BloodRage];
        run.skills = vec![SkillId::SwordGleam, SkillId::GlacierCrown];
        run.seen_story_scenes.push((0, 0));
        run.narrative_log.push(NarrativeRecord {
            kind: NarrativeKind::Story(0, 0),
            chapter: 0,
            title: "雨夜相逢".into(),
            choice: "撑伞相护".into(),
            receipt: "情缘 +2\n已结伴同行".into(),
        });
        run.active_route_commission = Some(RunRouteCommission {
            chapter: 1,
            stage: 2,
            target: NodeKind::Market,
        });
        run.active_camp_tactic = Some(RunCampTactic::LingerWard);

        let tiles = MapData::build(MapKind::RiverTown).tiles;
        let mut revealed = vec![vec![false; MAP_W as usize]; MAP_H as usize];
        revealed[6][8] = true;
        let scene = RunSceneState {
            map: MapKind::RiverTown,
            tiles,
            revealed,
            col: 8,
            row: 6,
            facing_left: true,
            markers: vec![
                SceneMarker {
                    kind: NodeKind::Story,
                    col: 9,
                    row: 6,
                    cleared: true,
                },
                SceneMarker {
                    kind: NodeKind::Market,
                    col: 12,
                    row: 5,
                    cleared: false,
                },
            ],
            portals: vec![(27, 8)],
            flow: Vec::new(),
            hazards: vec![(14, 7)],
            intro_shown: true,
            ..default()
        };

        let encoded = serialize_run(&stats, &rng, &run, Some(&scene));
        let restored = deserialize_run(&encoded).expect("valid round-trip save");
        assert_eq!(restored.stats.hp, 64);
        assert_eq!(restored.stats.max_hp, 96);
        assert_eq!(restored.stats.gold, 145);
        assert_eq!(restored.rng.0, rng.0);
        assert_eq!(restored.run.chapter, 1);
        assert_eq!(restored.run.stage, 2);
        assert_eq!(restored.run.daoxin, 3);
        assert_eq!(restored.run.qingyuan, 5);
        assert_eq!(restored.run.relics, run.relics);
        assert_eq!(restored.run.hexes, run.hexes);
        assert_eq!(restored.run.skills, run.skills);
        assert_eq!(restored.run.narrative_log.len(), 1);
        assert!(restored.run.narrative_log[0].receipt.contains("已结伴同行"));
        assert!(restored.run.is_route_commission_active());
        assert_eq!(
            restored.run.active_camp_tactic,
            Some(RunCampTactic::LingerWard)
        );
        let restored_scene = restored.scene.expect("scene restored");
        assert_eq!(restored_scene.map, MapKind::RiverTown);
        assert_eq!((restored_scene.col, restored_scene.row), (8, 6));
        assert!(restored_scene.facing_left);
        assert!(restored_scene.revealed[6][8]);
        assert!(restored_scene.markers[0].cleared);
        assert!(!restored_scene.markers[1].cleared);
        assert_eq!(restored_scene.portals, vec![(27, 8)]);
    }

    #[test]
    fn a_save_without_skills_loads_with_a_castable_one() {
        let mut rng = Rng(7);
        let mut run = RunState::new(&mut rng);
        run.skills.clear();
        let raw = serialize_run(&PlayerStats::default(), &rng, &run, None);
        let restored = deserialize_run(&raw).expect("valid save");
        assert_eq!(restored.run.skills, vec![SkillId::SwordGleam]);
    }
}
