//! The journey is saved while it is walked, so that a closed window or a reloaded page costs nothing: the hero,
//! the dice, what the journey has brought so far, and the place with what is done in it and where he stands.
//!
//! A victory deletes the save. After a defeat it holds the next try, before the lost fight. Tests and captures
//! have no [`InteractiveInputState`](crate::game::InteractiveInputState) and never touch the player's save.

use bevy::prelude::*;
#[cfg(target_arch = "wasm32")]
use js_sys::wasm_bindgen::JsCast;

use super::super::battle::BattleLesson;
use super::super::core::{PlayerStats, Rng};
use super::super::journey::{BossKind, MapKind};
use super::event::RunDialogue;
use super::graph::NodeKind;
use super::hex::ALL_HEXES;
use super::narrative::{Gain, NarrativeKind, NarrativeRecord};
use super::scene::{RunSceneState, SceneMarker, Watch};
use super::skill::{ALL_SKILLS, SkillId};
use super::{
    ALL_RELICS, CHAPTER_COUNT, RunCampTactic, RunChapterVow, RunOutcome, RunRouteCommission,
    RunState,
};

const SAVE_HEADER: &str = "LOVE_RPG_SAVE_V3";
#[cfg(target_arch = "wasm32")]
const WEB_STORAGE_KEY: &str = "love-rpg-run-v3";
/// Where a journey lies that was begun before the story was told anew.
#[cfg(target_arch = "wasm32")]
const BYGONE_KEY: &str = "love-rpg-run-v1";

pub struct SavedRun {
    pub stats: PlayerStats,
    pub rng: Rng,
    pub run: RunState,
    pub scene: Option<RunSceneState>,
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

/// Every kind of gain by its name in a save. The number is an amount or an index.
fn gain_of(name: &str, n: i32) -> Option<Gain> {
    let at = n as usize;
    Some(match name {
        "hp" => Gain::Hp(n),
        "hp%" => Gain::HpPct(n),
        "maxhp" => Gain::MaxHp(n),
        "mp" => Gain::Mp(n),
        "mp%" => Gain::MpPct(n),
        "maxmp" => Gain::MaxMp(n),
        "atk" => Gain::Atk(n),
        "def" => Gain::Def(n),
        "gold" => Gain::Gold(n),
        "potions" => Gain::Potions(n),
        "resolve" => Gain::Resolve(n),
        "bond" => Gain::Bond(n),
        "favour" => Gain::Favour(n),
        "skill" => Gain::Skill(*ALL_SKILLS.get(at)?),
        "relic" => Gain::Relic(*ALL_RELICS.get(at)?),
        "anyrelic" => Gain::AnyRelic,
        "vow" => Gain::Vow(id_to_vow(at)?),
        "tactic" => Gain::Tactic(id_to_tactic(at)?),
        _ => return None,
    })
}

fn write_gain(gain: Gain) -> String {
    let index = |at: Option<usize>| at.unwrap_or(0) as i32;
    let (name, n) = match gain {
        Gain::Hp(n) => ("hp", n),
        Gain::HpPct(n) => ("hp%", n),
        Gain::MaxHp(n) => ("maxhp", n),
        Gain::Mp(n) => ("mp", n),
        Gain::MpPct(n) => ("mp%", n),
        Gain::MaxMp(n) => ("maxmp", n),
        Gain::Atk(n) => ("atk", n),
        Gain::Def(n) => ("def", n),
        Gain::Gold(n) => ("gold", n),
        Gain::Potions(n) => ("potions", n),
        Gain::Resolve(n) => ("resolve", n),
        Gain::Bond(n) => ("bond", n),
        Gain::Favour(n) => ("favour", n),
        Gain::Skill(id) => ("skill", index(ALL_SKILLS.iter().position(|s| *s == id))),
        Gain::Relic(relic) => ("relic", index(ALL_RELICS.iter().position(|r| *r == relic))),
        Gain::AnyRelic => ("anyrelic", 0),
        Gain::Vow(vow) => ("vow", vow_to_id(vow) as i32),
        Gain::Tactic(tactic) => ("tactic", tactic_to_id(tactic) as i32),
    };
    format!("{name}:{n}")
}

fn read_gain(text: &str) -> Option<Gain> {
    let (name, n) = text.split_once(':')?;
    gain_of(name, n.parse().ok()?)
}

const ALL_LESSONS: [BattleLesson; 8] = [
    BattleLesson::Charge,
    BattleLesson::Heavy,
    BattleLesson::Counter,
    BattleLesson::Break,
    BattleLesson::Haze,
    BattleLesson::Crush,
    BattleLesson::Parry,
    BattleLesson::Soar,
];

fn lesson_to_id(lesson: BattleLesson) -> usize {
    ALL_LESSONS.iter().position(|&l| l == lesson).unwrap_or(0)
}

fn id_to_lesson(id: usize) -> Option<BattleLesson> {
    ALL_LESSONS.get(id).copied()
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
    // For the page, which names the place on its button (web/stages.js) before the game runs.
    lines.push(format!("place={}", run.journey_beat().title));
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
    lines.push(format!("cord_taken={}", u8::from(run.cord_taken)));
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
    lines.push(format!("falls={}", run.falls));
    lines.push(format!("lost_here={}", run.lost_here));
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
            rec.gains
                .iter()
                .map(|gain| write_gain(*gain))
                .collect::<Vec<_>>()
                .join(",")
        ));
    }

    if let Some(scene) = scene {
        let at = scene
            .at
            .map_or("-".to_string(), |at| format!("{:.2}/{:.2}", at.x, at.y));
        lines.push(format!(
            "scene_meta={},{at},{:.3},{},{}",
            map_to_id(scene.map),
            scene.facing,
            u8::from(scene.intro_shown),
            u8::from(scene.mimic_awake)
        ));
        let markers: Vec<String> = scene
            .markers
            .iter()
            .map(|m| {
                format!(
                    "{}:{}:{}:{}",
                    node_to_id(m.kind),
                    m.spot,
                    u8::from(m.cleared),
                    m.content
                )
            })
            .collect();
        lines.push(format!("scene_markers={}", markers.join(",")));
        lines.push(format!("scene_found={}", join_usize(&scene.found)));
        lines.push(format!("scene_touched={}", join_usize(&scene.touched)));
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

    let mut scene: Option<RunSceneState> = None;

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
            "cord_taken" => run.cord_taken = val == "1",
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
            "falls" => run.falls = val.parse().unwrap_or(0),
            "lost_here" => run.lost_here = val.parse().unwrap_or(0),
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
                        gains: cols[4].split(',').filter_map(read_gain).collect(),
                    });
                }
            }
            "scene_meta" => {
                let parts: Vec<&str> = val.split(',').collect();
                let [map, at, facing, intro, mimic] = parts[..] else {
                    continue;
                };
                let mut stage = RunSceneState::new(id_to_map(map.parse().ok()?)?, Vec::new());
                stage.at = at
                    .split_once('/')
                    .and_then(|(x, y)| Some(Vec2::new(x.parse().ok()?, y.parse().ok()?)));
                stage.facing = facing.parse().unwrap_or(0.0);
                stage.intro_shown = intro == "1";
                stage.mimic_awake = mimic == "1";
                scene = Some(stage);
            }
            "scene_markers" => {
                let Some(scene) = &mut scene else { continue };
                for item in val.split(',').filter(|item| !item.is_empty()) {
                    let parts: Vec<&str> = item.split(':').collect();
                    let [kind, spot, cleared, content] = parts[..] else {
                        continue;
                    };
                    let kind = id_to_node(kind.parse().ok()?)?;
                    let mut marker = SceneMarker::new(kind, spot, content.parse().ok()?);
                    marker.cleared = cleared == "1";
                    marker.watch = Watch::calm();
                    scene.markers.push(marker);
                }
            }
            "scene_found" => {
                if let Some(scene) = &mut scene {
                    scene.found = parse_usize_list(val);
                }
            }
            "scene_touched" => {
                if let Some(scene) = &mut scene {
                    scene.touched = parse_usize_list(val);
                }
            }
            _ => {}
        }
    }

    if stats.hp <= 0 || stats.max_hp <= 0 || run.stage >= run.stage_count() {
        return None;
    }
    if run.skills.is_empty() {
        run.skills.push(SkillId::SwordGleam);
    }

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
                .join("run_save.txt"),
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
            .join("run_save.txt"),
    )
}

/// Where a journey lies that was begun before the story was told anew.
#[cfg(not(target_arch = "wasm32"))]
fn bygone_path() -> Option<std::path::PathBuf> {
    Some(native_save_path()?.with_file_name("run_save_v1.txt"))
}

/// Calls a method of localStorage, which not every browser has or gives.
#[cfg(target_arch = "wasm32")]
fn web_storage(method: &str, key: &str, value: Option<&str>) -> Option<String> {
    let window = web_sys::window()?;
    let storage = js_sys::Reflect::get(&window, &"localStorage".into()).ok()?;
    let method = js_sys::Reflect::get(&storage, &method.into()).ok()?;
    let method = method.dyn_ref::<js_sys::Function>()?;
    let given = match value {
        Some(value) => method.call2(&storage, &key.into(), &value.into()),
        None => method.call1(&storage, &key.into()),
    };
    given.ok()?.as_string()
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
    web_storage("setItem", WEB_STORAGE_KEY, Some(&payload));
}

pub fn load_saved_run() -> Option<SavedRun> {
    #[cfg(not(target_arch = "wasm32"))]
    let raw = std::fs::read_to_string(native_save_path()?).ok()?;
    #[cfg(target_arch = "wasm32")]
    let raw = web_storage("getItem", WEB_STORAGE_KEY, None)?;
    deserialize_run(&raw)
}

/// Whether a journey is kept that was begun before the story was told anew. Nobody can go on with it.
pub fn has_bygone_run() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        bygone_path().is_some_and(|path| path.exists())
    }
    #[cfg(target_arch = "wasm32")]
    web_storage("getItem", BYGONE_KEY, None).is_some()
}

/// Forgets the journey, and one from before with it.
pub fn clear_saved_run() {
    #[cfg(not(target_arch = "wasm32"))]
    for path in native_save_path().into_iter().chain(bygone_path()) {
        let _ = std::fs::remove_file(path);
    }
    #[cfg(target_arch = "wasm32")]
    for key in [WEB_STORAGE_KEY, BYGONE_KEY] {
        web_storage("removeItem", key, None);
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
    mix(u64::from(run.errand_taken().is_some()));
    mix(u64::from(run.card_shown));
    mix(u64::from(run.cord_taken));
    // a step of two metres is worth saving
    let at = (scene.at.unwrap_or_default() / 2.0).round().as_ivec2();
    mix(at.x as u64);
    mix(at.y as u64);
    mix(scene.touched.len() as u64);
    mix(scene.found.len() as u64);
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
    // a boss is not to be beaten twice, so its end is safe while it is still being told
    if interactive.is_none() || dialogue.active && !dialogue.reward_after {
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

/// A victory ends the journey. After a defeat the next try already waits in the save.
pub fn settle_on_ending(
    interactive: Option<Res<crate::game::InteractiveInputState>>,
    mut stats: ResMut<PlayerStats>,
    rng: Res<Rng>,
    run: Option<ResMut<RunState>>,
    scene: Option<Res<RunSceneState>>,
) {
    let Some(mut run) = run else { return };
    let kept = interactive.is_some();
    if matches!(run.outcome, Some(RunOutcome::Defeat)) {
        run.rise(&mut stats);
        if kept {
            write_saved_run(&stats, &rng, &run, scene.as_deref());
        }
    } else if kept {
        clear_saved_run();
    }
}

#[cfg(test)]
mod tests {
    use super::super::Relic;
    use super::super::hex::HexMark;
    use super::*;

    fn every_gain() -> Vec<Gain> {
        vec![
            Gain::Hp(-7),
            Gain::HpPct(25),
            Gain::MaxHp(8),
            Gain::Mp(4),
            Gain::MpPct(30),
            Gain::MaxMp(4),
            Gain::Atk(1),
            Gain::Def(2),
            Gain::Gold(-40),
            Gain::Potions(1),
            Gain::Resolve(1),
            Gain::Bond(2),
            Gain::Favour(1),
            Gain::Skill(SkillId::GlacierCrown),
            Gain::Relic(Relic::PeachHairpin),
            Gain::AnyRelic,
            Gain::Vow(RunChapterVow::Twin),
            Gain::Tactic(RunCampTactic::SpiritFocus),
        ]
    }

    #[test]
    fn round_trip_preserves_run_stats_and_scene_state() {
        let mut rng = Rng(0x1234_5678_9ABC_DEF0);
        let stats = PlayerStats {
            hp: 64,
            max_hp: 96,
            mp: 18,
            max_mp: 28,
            atk: 21,
            def: 8,
            potions: 5,
            gold: 145,
            ..default()
        };

        let mut run = RunState::new(&mut rng);
        run.chapter = 1;
        run.stage = 2;
        run.daoxin = 3;
        run.qingyuan = 5;
        (run.falls, run.lost_here) = (2, 1);
        run.card_shown = true;
        run.cord_taken = true;
        run.relics = vec![Relic::SwordTassel, Relic::PeachHairpin];
        run.hexes = vec![HexMark::BloodRage];
        run.skills = vec![SkillId::SwordGleam, SkillId::GlacierCrown];
        run.seen_story_scenes.push((0, 0));
        run.narrative_log.push(NarrativeRecord {
            kind: NarrativeKind::Story(0, 0),
            chapter: 0,
            title: "雨夜相逢".into(),
            choice: "撑伞相护".into(),
            gains: every_gain(),
        });
        run.active_route_commission = Some(RunRouteCommission {
            chapter: 1,
            stage: 2,
            target: NodeKind::Market,
        });
        run.active_camp_tactic = Some(RunCampTactic::LingerWard);

        let mut scene = RunSceneState::new(
            MapKind::RiverTown,
            vec![
                SceneMarker::new(NodeKind::Story, "story", 1),
                SceneMarker::new(NodeKind::Fight, "fight1", 5),
            ],
        );
        scene.at = Some(Vec2::new(-3.25, 8.5));
        scene.facing = 1.5;
        scene.intro_shown = true;
        scene.markers[0].cleared = true;
        scene.found = vec![1];
        scene.touched = vec![0, 2];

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
        assert_eq!((restored.run.falls, restored.run.lost_here), (2, 1));
        assert_eq!(restored.run.relics, run.relics);
        assert_eq!(restored.run.hexes, run.hexes);
        assert_eq!(restored.run.skills, run.skills);
        assert_eq!(restored.run.narrative_log.len(), 1);
        assert_eq!(restored.run.narrative_log[0].gains, every_gain());
        assert!(restored.run.errand_taken().is_some());
        assert_eq!(
            restored.run.active_camp_tactic,
            Some(RunCampTactic::LingerWard)
        );
        let restored_scene = restored.scene.expect("scene restored");
        assert_eq!(restored_scene.map, MapKind::RiverTown);
        assert_eq!(restored_scene.at, scene.at);
        assert_eq!(restored_scene.facing, 1.5);
        for marker in &mut scene.markers {
            marker.watch = Watch::calm();
        }
        assert_eq!(restored_scene.markers, scene.markers);
        assert_eq!(restored_scene.found, scene.found);
        assert_eq!(restored_scene.touched, scene.touched);
    }

    /// `journey` in web/stages.js reads these lines.
    #[test]
    fn a_save_tells_the_page_where_the_journey_stands() {
        let mut rng = Rng(7);
        let mut run = RunState::new(&mut rng);
        (run.chapter, run.stage) = (3, 2);
        let raw = serialize_run(&PlayerStats::default(), &rng, &run, None);
        for told in ["chapter=3", "stage=2", "place=黑水残镇"] {
            assert!(raw.lines().any(|line| line == told), "no line {told}");
        }
    }

    #[test]
    fn after_a_defeat_he_stands_up_whole() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut run = RunState::new(&mut Rng(7));
        run.outcome = Some(RunOutcome::Defeat);
        world.insert_resource(run);
        world.insert_resource(Rng(7));
        world.insert_resource(PlayerStats {
            hp: 0,
            mp: 1,
            gold: 100,
            potions: 0,
            ..PlayerStats::default()
        });
        world.run_system_once(settle_on_ending).unwrap();
        let stats = world.resource::<PlayerStats>();
        assert_eq!((stats.hp, stats.mp), (stats.max_hp, stats.max_mp));
        assert_eq!((stats.gold, stats.potions), (100, 2));
        assert_eq!(world.resource::<RunState>().falls, 1);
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
