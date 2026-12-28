//! Headless offscreen capture binary.
//!
//! Renders the real game (via `GamePlugin`) into an offscreen image target and
//! writes one PNG per frame, driven by a deterministic scripted `Intent` so the
//! proof video is reproducible. The update loop is pumped manually (no winit, no
//! ScheduleRunnerPlugin) following Bevy's `externally_driven_headless_renderer`
//! example. Usage:
//!   capture <out_dir> <frame_count> [preset]
//! The preset defaults to `rogue`. `PRESETS` describes them all; an unknown name
//! panics with that list.
//! Environment: CAPTURE_SIZE=960x540, CAPTURE_UI_AUDIT=1 checks visible button bounds,
//! CAPTURE_TOOLTIP=1 rests a pointer on the first element that has a tooltip.

use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        RenderPlugin,
        render_resource::{TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, save_to_disk},
    },
    time::TimeUpdateStrategy,
    window::ExitCondition,
    winit::WinitPlugin,
};
use std::{fmt::Write as _, time::Duration};

use love_rpg::{
    AppState, GamePlugin, Intent,
    game::{
        battle::{EncounterKind, EncounterZone, PendingEncounter},
        explore::MapKind,
        lighting,
        quest::BossKind,
    },
};

/// Every preset with what it shows, next to `route-map-01` to `route-map-15`
/// (`ROUTE_MAP_STAGES`).
const PRESETS: &[(&str, &str)] = &[
    (
        "rogue",
        "title, chapter card, maps, battles, events and rewards",
    ),
    (
        "rogue-audit",
        "accelerated full run; writes run-audit.txt, no frames",
    ),
    ("rogue-ch2", "a run that starts in chapter 2"),
    ("rogue-ch3", "a run that starts in chapter 3"),
    ("rogue-ch4", "a run that starts in chapter 4"),
    ("rogue-ch5", "a run that starts in chapter 5"),
    ("rogue-ch6", "a run that starts in chapter 6"),
    ("rogue-ch7", "a run that starts in chapter 7"),
    ("rogue-place-tour", "walk the revealed first location"),
    (
        "terrain-harness",
        "fixed mixed-terrain scene for seams and blending",
    ),
    ("rogue-atlas", "the world atlas over a chapter-three map"),
    ("rogue-inventory", "the Esc inventory of a young run"),
    (
        "rogue-polish-inventory",
        "all 22 relics, 14 hexes and 20 skills, scrolled",
    ),
    (
        "rogue-boss",
        "boss taunt, then the first boss with its second phase",
    ),
    ("rogue-party-battle", "late battle with the full party"),
    (
        "rogue-tactics",
        "boss windup, guard, riposte and break; writes tactics-trace.csv",
    ),
    (
        "rogue-enemy-motion",
        "water-serpent idle, bite and hit animation",
    ),
    (
        "rogue-cost-proof",
        "a skill priced out of reach by MoonBite is refused",
    ),
    ("rogue-skill", "all 20 skill effects in catalog order"),
    (
        "rogue-status",
        "poison, burn, freeze and stun cast from the battle menu",
    ),
    (
        "rogue-contact",
        "eight skills of different timing, to check hit contact",
    ),
    (
        "rogue-polish-skills",
        "every skill page and Return, by menu input",
    ),
    ("rogue-market", "a market marker"),
    ("rogue-rest", "a rest marker with the late party"),
    ("rogue-guide", "a route contact who offers a local errand"),
    ("rogue-puzzle", "a required route mechanism"),
    ("rogue-puzzle-choice", "the mechanism's choices"),
    ("rogue-puzzle-wrong", "the mechanism after a wrong choice"),
    (
        "rogue-side-fox",
        "paid fox repair, its receipt and the journal",
    ),
    (
        "rogue-side-funds",
        "an unaffordable option, then the free one",
    ),
    ("rogue-side-qin", "the musician's reunion gift for a patron"),
    (
        "rogue-story-reward",
        "chapter-two skill choice and its receipt",
    ),
    ("rogue-story-opening", "the opening story choice"),
    ("rogue-story-south", "the southern old-drum story choice"),
    ("rogue-story-final", "the finale bell-oath story choice"),
    ("rogue-reward", "the loot screen after a boss"),
    ("rogue-ending", "the love ending"),
    ("rogue-ending-defeat", "the defeat ending"),
    (
        "rogue-polish-ending",
        "a full ending with every seal, vow and echo, scrolled",
    ),
];

const R: IVec2 = IVec2::new(1, 0);

const SETTLE: u32 = 24;
const RUN_AUDIT_SEED: u64 = 0xC0FFEE_5EED;

#[derive(Resource, Default)]
struct CaptureBattleDriver {
    in_battle: bool,
    frame: u32,
}

/// 二十式仙术取证:战斗中按固定序列轮放全部独立演出。
#[derive(Resource, Default)]
struct CaptureSkillProof(bool);

/// 状态取证:从正常战斗菜单施放技能并等待真实回合结算。
#[derive(Resource, Default)]
struct CaptureStatusProof {
    enabled: bool,
    step: usize,
    /// Contact proof: move to the next skill after every cast instead of
    /// waiting for a status to stick.
    advance_per_cast: bool,
    cast_confirmed: bool,
}

#[derive(Component)]
struct CaptureSkillLabel;

#[derive(Resource, Default)]
struct CaptureTacticsProof(bool);

#[derive(Resource, Default)]
struct CaptureRogue(bool);

#[derive(Resource, Default)]
struct CaptureInventory(bool);

#[derive(Resource, Default)]
struct CaptureAtlas(bool);

#[derive(Resource, Default)]
struct CaptureRouteMap(bool);

#[derive(Resource, Default)]
struct CaptureStoryProof(bool);

#[derive(Resource, Default)]
struct CaptureCostProof(bool);

#[derive(Resource, Default)]
struct CaptureNarrativeProof {
    enabled: bool,
    recover_funds: bool,
    journal: bool,
}

#[derive(Resource, Default)]
struct CaptureRunAudit(bool);

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| "screenshots/cap".to_string());
    let frames: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(450);
    let preset = args.get(3).map(String::as_str).unwrap_or("rogue");
    assert_known_preset(preset);
    std::fs::create_dir_all(&out).ok();

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .set(RenderPlugin {
                // Ensure shaders are ready for the first rendered frame.
                synchronous_pipeline_compilation: true,
                ..default()
            })
            // We own the update loop, so winit is not needed.
            .disable::<WinitPlugin>(),
    )
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
        1.0 / 30.0,
    )));

    // Allocate the offscreen render target before any system reads it.
    let capture_size = std::env::var("CAPTURE_SIZE")
        .ok()
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some(UVec2::new(w.parse().ok()?, h.parse().ok()?))
        })
        .filter(|s| s.x >= 320 && s.y >= 180)
        .unwrap_or(UVec2::new(1280, 720));
    let mut image = Image::new_target_texture(
        capture_size.x,
        capture_size.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);

    app.add_plugins(GamePlugin);
    app.init_resource::<CaptureBattleDriver>();
    if std::env::var_os("CAPTURE_TOOLTIP").is_some() {
        app.add_systems(
            PreUpdate,
            hover_first_tooltip.after(bevy::ui::UiSystems::Focus),
        );
    }
    app.init_resource::<CaptureSkillProof>();
    app.init_resource::<CaptureTacticsProof>();
    app.init_resource::<CaptureStatusProof>();
    app.init_resource::<CaptureRogue>();
    app.init_resource::<CaptureInventory>();
    app.init_resource::<CaptureAtlas>();
    app.init_resource::<CaptureRouteMap>();
    app.init_resource::<CaptureStoryProof>();
    app.init_resource::<CaptureCostProof>();
    app.init_resource::<CaptureNarrativeProof>();
    app.init_resource::<CaptureRunAudit>();
    app.add_systems(PreUpdate, reveal_route_map_capture);
    app.add_systems(Update, drive_skill_showcase);
    match preset {
        "terrain-harness" => {
            use love_rpg::game::{
                core::{MAP_H, MAP_W},
                explore::Tile,
                roguelike::{RunState, scene::RunSceneState},
            };
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0x7E22_A11;
                RunState::new(&mut rng)
            };
            run.chapter = 5;
            settle_first_meeting(&mut run);
            run.card_shown = true;
            run.accept_journey_task();
            app.world_mut().insert_resource(run);

            let mut tiles = vec![vec![Tile::Path; MAP_W as usize]; MAP_H as usize];
            for row in 0..MAP_H as usize {
                tiles[row][0] = Tile::Wall;
                tiles[row][MAP_W as usize - 1] = Tile::Wall;
            }
            for col in 0..MAP_W as usize {
                tiles[0][col] = Tile::Wall;
                tiles[MAP_H as usize - 1][col] = Tile::Wall;
            }
            for row in 4..8 {
                for col in 9..14 {
                    tiles[row][col] = Tile::Grass;
                }
                for col in 17..22 {
                    tiles[row][col] = Tile::Water;
                }
            }
            for row in 8..12 {
                for col in 9..14 {
                    tiles[row][col] = Tile::Wall;
                }
                for col in 17..22 {
                    tiles[row][col] = Tile::Grass;
                }
            }
            app.world_mut().insert_resource(RunSceneState {
                map: MapKind::SouthernRoad,
                tiles,
                revealed: vec![vec![true; MAP_W as usize]; MAP_H as usize],
                col: 15,
                row: 8,
                facing_left: false,
                markers: Vec::new(),
                portals: Vec::new(),
                flow: Vec::new(),
                hazards: Vec::new(),
                intro_shown: true,
                cooldown: 0.0,
            });
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::RunScene);
        }
        "rogue-place-tour" => {
            prepare_route_map_preset(&mut app, 0);
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
        }
        "rogue" => {
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            // Deterministic-ish start (the title screen still mixes in wall
            // clock; the script is cadence-based, not frame-exact).
            app.world_mut().resource_mut::<love_rpg::game::Rng>().0 = 0xC0FFEE_5EED;
        }
        "rogue-audit" => {
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            app.world_mut().resource_mut::<CaptureRunAudit>().0 = true;
            app.world_mut().resource_mut::<love_rpg::game::Rng>().0 = RUN_AUDIT_SEED;
            *app.world_mut().resource_mut::<TimeUpdateStrategy>() =
                TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(0.16));
        }
        "rogue-ch2" | "rogue-ch3" | "rogue-ch4" | "rogue-ch5" | "rogue-ch6" | "rogue-ch7" => {
            use love_rpg::game::roguelike::RunState;
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let chapter = match preset {
                "rogue-ch2" => 1,
                "rogue-ch3" => 2,
                "rogue-ch4" => 3,
                "rogue-ch5" => 4,
                "rogue-ch6" => 5,
                _ => 6,
            };
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xC0FFEE_5EED ^ (chapter as u64) << 8;
                RunState::new(&mut rng)
            };
            run.chapter = chapter;
            if chapter > 0 {
                settle_first_meeting(&mut run);
            }
            run.card_shown = true;
            app.world_mut().insert_resource(run);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::NodeMap);
        }
        "rogue-atlas" => {
            use love_rpg::game::roguelike::{Relic, RunCampTactic, RunChapterVow, RunState};
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            app.world_mut().resource_mut::<CaptureAtlas>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xA71A_55EE;
                RunState::new(&mut rng)
            };
            run.chapter = 2;
            run.stage = 1;
            run.chapter_seals = vec![0, 1];
            run.record_chapter_vow(0, RunChapterVow::Heart);
            run.record_chapter_vow(1, RunChapterVow::Resolve);
            run.set_camp_tactic(RunCampTactic::SwordGuard);
            run.relics = vec![Relic::KunlunMirror, Relic::SwordSutra, Relic::TortoiseArmor];
            settle_first_meeting(&mut run);
            run.card_shown = true;
            run.accept_journey_task();
            app.world_mut().insert_resource(run);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::NodeMap);
        }
        "rogue-inventory" | "rogue-polish-inventory" => {
            use love_rpg::game::roguelike::{
                Relic, RunState,
                graph::NodeKind,
                scene::{RunSceneState, SceneMarker},
            };
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            app.world_mut().resource_mut::<CaptureInventory>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xC0FFEE_5EED;
                RunState::new(&mut rng)
            };
            run.card_shown = true;
            run.relics = vec![Relic::SwordTassel, Relic::SandalCharm, Relic::PixiuPouch];
            run.hexes = vec![
                love_rpg::game::roguelike::hex::HexMark::DemonPact,
                love_rpg::game::roguelike::hex::HexMark::MistWalk,
            ];
            if preset == "rogue-polish-inventory" {
                run.relics = love_rpg::game::roguelike::ALL_RELICS.to_vec();
                run.hexes = love_rpg::game::roguelike::hex::ALL_HEXES.to_vec();
                run.skills = love_rpg::game::roguelike::skill::ALL_SKILLS.to_vec();
            }
            run.daoxin = 2;
            run.qingyuan = 3;
            run.accept_journey_task();
            app.world_mut().insert_resource(run);
            let mut scene = RunSceneState {
                map: MapKind::Village,
                tiles: Vec::new(),
                revealed: Vec::new(),
                col: -1,
                row: -1,
                facing_left: false,
                markers: vec![SceneMarker {
                    kind: NodeKind::Fight,
                    col: 24,
                    row: 12,
                    cleared: false,
                }],
                portals: Vec::new(),
                flow: Vec::new(),
                hazards: Vec::new(),
                intro_shown: true,
                cooldown: 0.0,
            };
            love_rpg::game::roguelike::scene::seed_flow(&mut scene);
            app.world_mut().insert_resource(scene);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::RunScene);
        }
        "rogue-boss" => {
            use love_rpg::game::roguelike::{
                RunChapterVow, RunState,
                graph::NodeKind,
                scene::{RunSceneState, SceneMarker},
            };
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xB055_F16D;
                RunState::new(&mut rng)
            };
            run.card_shown = true;
            run.accept_journey_task();
            run.record_chapter_vow(run.chapter, RunChapterVow::Heart);
            use love_rpg::game::roguelike::skill::SkillId;
            run.skills = vec![
                SkillId::CinderMeteor,
                SkillId::FrostLance,
                SkillId::SoulLantern,
                SkillId::ThornCage,
            ];
            app.world_mut().insert_resource(run);
            {
                // 相当于打满一章的积累,让取证局能撑到 boss 二阶段。
                let mut stats = app
                    .world_mut()
                    .resource_mut::<love_rpg::game::PlayerStats>();
                stats.atk += 8;
                stats.def += 4;
                stats.max_hp += 80;
                stats.hp = stats.max_hp;
                stats.potions = 6;
            }
            // 单魔门标记:直达对峙台词 → 章 boss 战(取证二阶段变身)。
            let mut scene = RunSceneState {
                map: MapKind::Bamboo,
                tiles: Vec::new(),
                revealed: Vec::new(),
                col: -1,
                row: -1,
                facing_left: false,
                markers: vec![SceneMarker {
                    kind: NodeKind::Boss,
                    col: 15,
                    row: 8,
                    cleared: false,
                }],
                portals: Vec::new(),
                flow: Vec::new(),
                hazards: Vec::new(),
                intro_shown: true,
                cooldown: 0.0,
            };
            love_rpg::game::roguelike::scene::seed_flow(&mut scene);
            app.world_mut().insert_resource(scene);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::RunScene);
        }
        "rogue-tactics" | "rogue-enemy-motion" => {
            use love_rpg::game::roguelike::{FightRank, RunBattleMods, RunState};
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0x7AC71C5;
                RunState::new(&mut rng)
            };
            run.card_shown = true;
            let motion = preset == "rogue-enemy-motion";
            let rank = if motion {
                FightRank::Normal
            } else {
                FightRank::Boss
            };
            run.current_fight = Some(rank);
            app.world_mut().insert_resource(run);
            app.world_mut().insert_resource(RunBattleMods {
                hp_mul: if motion { 12.0 } else { 3.0 },
                atk_mul: 0.8,
                rank,
            });
            app.world_mut().insert_resource(PendingEncounter {
                zone: EncounterZone::Village,
                kind: if motion {
                    EncounterKind::Random
                } else {
                    EncounterKind::Boss(BossKind::MountainFiend)
                },
            });
            {
                let mut stats = app
                    .world_mut()
                    .resource_mut::<love_rpg::game::PlayerStats>();
                stats.max_hp = 140;
                stats.hp = 140;
                stats.atk = 20;
                stats.def = 8;
                stats.max_mp = 40;
                stats.mp = 40;
            }
            app.world_mut().resource_mut::<CaptureTacticsProof>().0 = true;
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::Battle);
        }
        "rogue-cost-proof" => {
            use love_rpg::game::roguelike::{
                RunBattleMods, RunState, hex::HexMark, skill::SkillId,
            };
            prepare_skill_battle(&mut app, vec![SkillId::SwordGleam], 0xC057);
            app.world_mut()
                .resource_mut::<RunState>()
                .hexes
                .push(HexMark::MoonBite);
            {
                let mut stats = app
                    .world_mut()
                    .resource_mut::<love_rpg::game::PlayerStats>();
                stats.max_hp = 80;
                stats.hp = 80;
                stats.max_mp = 20;
                // Enough for the plain price of 4, not for MoonBite's 6.
                stats.mp = 5;
            }
            {
                let mut mods = app.world_mut().resource_mut::<RunBattleMods>();
                mods.hp_mul = 1.0;
                mods.atk_mul = 1.0;
            }
            app.world_mut().resource_mut::<CaptureCostProof>().0 = true;
        }
        "rogue-polish-skills" => {
            prepare_skill_battle(
                &mut app,
                love_rpg::game::roguelike::skill::ALL_SKILLS.to_vec(),
                0x51_111A,
            );
        }
        "rogue-skill" => {
            app.world_mut().resource_mut::<CaptureSkillProof>().0 = true;
            prepare_skill_battle(
                &mut app,
                love_rpg::game::roguelike::skill::ALL_SKILLS.to_vec(),
                0xB055_F16D,
            );
        }
        "rogue-status" => {
            use love_rpg::game::roguelike::skill::SkillId;

            app.world_mut().resource_mut::<CaptureStatusProof>().enabled = true;
            prepare_skill_battle(
                &mut app,
                vec![
                    SkillId::ThornCage,
                    SkillId::CinderMeteor,
                    SkillId::FrostLance,
                    SkillId::ThunderPrison,
                ],
                0x57A7_0505,
            );
        }
        "rogue-contact" => {
            use love_rpg::game::roguelike::skill::SkillId;

            let mut proof = app.world_mut().resource_mut::<CaptureStatusProof>();
            proof.enabled = true;
            proof.advance_per_cast = true;
            prepare_skill_battle(
                &mut app,
                vec![
                    SkillId::Starfall,
                    SkillId::SwordArray,
                    SkillId::SoulLantern,
                    SkillId::BladeStorm,
                    SkillId::SwordGleam,
                    SkillId::CinderMeteor,
                    SkillId::StormChain,
                    SkillId::GlacierCrown,
                ],
                0xC0_47AC7,
            );
        }
        "rogue-market" => {
            use love_rpg::game::roguelike::{
                RunState,
                graph::NodeKind,
                scene::{RunSceneState, SceneMarker},
            };
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xC0FFEE_5EED;
                RunState::new(&mut rng)
            };
            run.card_shown = true; // skip the chapter card, go straight to the stalls
            run.accept_journey_task();
            app.world_mut().insert_resource(run);
            // A hand-built Village stage with a single market marker; the
            // scene spawner fills in hero position and the flow field is
            // recomputed by the driver as it steers.
            let mut scene = RunSceneState {
                map: MapKind::Village,
                tiles: Vec::new(),
                revealed: Vec::new(),
                col: -1,
                row: -1,
                facing_left: false,
                markers: vec![SceneMarker {
                    kind: NodeKind::Market,
                    col: 15,
                    row: 8,
                    cleared: false,
                }],
                portals: Vec::new(),
                flow: Vec::new(),
                hazards: Vec::new(),
                intro_shown: true,
                cooldown: 0.0,
            };
            love_rpg::game::roguelike::scene::seed_flow(&mut scene);
            app.world_mut().insert_resource(scene);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::RunScene);
        }
        "rogue-rest" => {
            use love_rpg::game::roguelike::{
                RunState,
                graph::NodeKind,
                scene::{RunSceneState, SceneMarker},
            };
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xCAFE_F1E0;
                RunState::new(&mut rng)
            };
            run.chapter = 5;
            run.stage = 0;
            settle_first_meeting(&mut run);
            run.card_shown = true;
            run.accept_journey_task();
            app.world_mut().insert_resource(run);
            {
                let mut stats = app
                    .world_mut()
                    .resource_mut::<love_rpg::game::PlayerStats>();
                stats.hp = (stats.max_hp - 30).max(1);
                stats.mp = (stats.max_mp - 12).max(0);
            }
            let mut scene = RunSceneState {
                map: MapKind::SouthernRoad,
                tiles: Vec::new(),
                revealed: Vec::new(),
                col: -1,
                row: -1,
                facing_left: false,
                markers: vec![SceneMarker {
                    kind: NodeKind::Rest,
                    col: 15,
                    row: 8,
                    cleared: false,
                }],
                portals: Vec::new(),
                flow: Vec::new(),
                hazards: Vec::new(),
                intro_shown: true,
                cooldown: 0.0,
            };
            love_rpg::game::roguelike::scene::seed_flow(&mut scene);
            app.world_mut().insert_resource(scene);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::RunScene);
        }
        "rogue-guide" => {
            use love_rpg::game::{
                core::{MAP_H, MAP_W},
                explore::Tile,
                roguelike::{
                    RunState,
                    graph::NodeKind,
                    scene::{RunSceneState, SceneMarker},
                },
            };
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0x51_6EED;
                RunState::new(&mut rng)
            };
            run.chapter = 1;
            run.stage = 1;
            settle_first_meeting(&mut run);
            run.card_shown = true;
            run.accept_journey_task();
            app.world_mut().insert_resource(run);
            let mut tiles = vec![vec![Tile::Path; MAP_W as usize]; MAP_H as usize];
            for row in 0..MAP_H as usize {
                tiles[row][0] = Tile::Wall;
                tiles[row][MAP_W as usize - 1] = Tile::Wall;
            }
            for col in 0..MAP_W as usize {
                tiles[0][col] = Tile::Wall;
                tiles[MAP_H as usize - 1][col] = Tile::Wall;
            }
            let mut scene = RunSceneState {
                map: MapKind::MoonEchoCorridor,
                tiles,
                revealed: Vec::new(),
                col: -1,
                row: -1,
                facing_left: false,
                markers: vec![
                    SceneMarker {
                        kind: NodeKind::Guide,
                        col: 3,
                        row: 1,
                        cleared: false,
                    },
                    SceneMarker {
                        kind: NodeKind::Event,
                        col: 8,
                        row: 1,
                        cleared: false,
                    },
                ],
                portals: Vec::new(),
                flow: Vec::new(),
                hazards: Vec::new(),
                intro_shown: true,
                cooldown: 0.0,
            };
            love_rpg::game::roguelike::scene::seed_flow(&mut scene);
            app.world_mut().insert_resource(scene);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::RunScene);
        }
        "rogue-puzzle" => {
            use love_rpg::game::roguelike::{
                RunState,
                graph::NodeKind,
                scene::{RunSceneState, SceneMarker},
            };
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xC0FFEE_5EED;
                RunState::new(&mut rng)
            };
            run.chapter = 1;
            run.stage = 2;
            settle_first_meeting(&mut run);
            run.card_shown = true;
            run.accept_journey_task();
            app.world_mut().insert_resource(run);
            let mut scene = RunSceneState {
                map: MapKind::MoonEchoCorridor,
                tiles: Vec::new(),
                revealed: Vec::new(),
                col: -1,
                row: -1,
                facing_left: false,
                markers: vec![SceneMarker {
                    kind: NodeKind::Puzzle,
                    col: 15,
                    row: 8,
                    cleared: false,
                }],
                portals: Vec::new(),
                flow: Vec::new(),
                hazards: Vec::new(),
                intro_shown: true,
                cooldown: 0.0,
            };
            love_rpg::game::roguelike::scene::seed_flow(&mut scene);
            app.world_mut().insert_resource(scene);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::RunScene);
        }
        "rogue-puzzle-choice" | "rogue-puzzle-wrong" => {
            use love_rpg::game::roguelike::{RunState, event::RunDialogue, puzzle};
            prepare_story_proof_preset(&mut app, 1, 0, MapKind::MoonEchoCorridor, 0, "机关线索");
            app.world_mut()
                .resource_scope(|world, mut rng: Mut<love_rpg::game::Rng>| {
                    let mut dialogue = world.resource_mut::<RunDialogue>();
                    puzzle::open(&mut dialogue, 0, MapKind::MoonEchoCorridor, &mut rng);
                    dialogue.idx = dialogue.lines.len() - 1;
                });
            if preset == "rogue-puzzle-wrong" {
                app.world_mut()
                    .resource_scope(|world, mut dialogue: Mut<RunDialogue>| {
                        let wrong = (dialogue.puzzle_answer.unwrap() + 1) % 3;
                        world.resource_scope(|world, mut rng: Mut<love_rpg::game::Rng>| {
                            world.resource_scope(|world, mut run: Mut<RunState>| {
                                let mut stats = world.resource_mut::<love_rpg::game::PlayerStats>();
                                puzzle::resolve_choice(
                                    &mut dialogue,
                                    wrong,
                                    &mut stats,
                                    &mut run,
                                    &mut rng,
                                );
                            });
                        });
                    });
            }
        }
        "rogue-side-fox" | "rogue-side-funds" | "rogue-side-qin" | "rogue-story-reward" => {
            use love_rpg::game::roguelike::{RunState, content, event::RunDialogue};
            let (chapter, map) = match preset {
                "rogue-side-fox" | "rogue-side-funds" => (2, MapKind::RiverTown),
                "rogue-side-qin" => (6, MapKind::DreamWaterway),
                _ => (1, MapKind::Cave),
            };
            prepare_story_proof_preset(&mut app, chapter, 0, map, 0, "剧情回礼");
            {
                let mut run = app.world_mut().resource_mut::<RunState>();
                run.fox_stage = 1;
                run.fox_kind = -1;
                run.qin_stage = 1;
                run.qin_kind = 1;
            }
            {
                let mut stats = app
                    .world_mut()
                    .resource_mut::<love_rpg::game::PlayerStats>();
                stats.potions = 1;
                if preset == "rogue-side-funds" {
                    stats.gold = 0;
                }
            }
            {
                let mut d = app.world_mut().resource_mut::<RunDialogue>();
                match preset {
                    "rogue-side-fox" => d.open_event(content::EV_FOX2_COLD),
                    "rogue-side-funds" => d.open_event(content::EV_QIN1),
                    "rogue-side-qin" => d.open_event(content::EV_QIN2),
                    _ => d.open_story(1, 0),
                }
                d.idx = d.lines.len() - 1;
            }
            app.world_mut().insert_resource(CaptureNarrativeProof {
                enabled: true,
                recover_funds: preset == "rogue-side-funds",
                journal: preset == "rogue-side-fox",
            });
        }
        "rogue-story-opening" => {
            prepare_story_proof_preset(&mut app, 0, 0, MapKind::Village, 0, "剧情 · 渡口同行");
        }
        "rogue-story-south" => {
            prepare_story_proof_preset(
                &mut app,
                5,
                2,
                MapKind::ThunderDrumPath,
                1,
                "剧情 · 南疆旧鼓",
            );
        }
        "rogue-story-final" => {
            prepare_story_proof_preset(
                &mut app,
                6,
                9,
                MapKind::DreamWaterway,
                6,
                "剧情 · 终门铃誓",
            );
        }
        "rogue-reward" => {
            use love_rpg::game::roguelike::{FightRank, RunState};
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xBEEF_CAFE;
                RunState::new(&mut rng)
            };
            run.current_fight = Some(FightRank::Boss);
            app.world_mut().insert_resource(run);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::Reward);
        }
        "rogue-ending" | "rogue-ending-defeat" | "rogue-polish-ending" => {
            use love_rpg::game::roguelike::{RunOutcome, RunState};
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0xC0FFEE_5EED;
                RunState::new(&mut rng)
            };
            run.outcome = Some(if preset == "rogue-ending-defeat" {
                RunOutcome::Defeat
            } else {
                RunOutcome::VictoryLove
            });
            run.qingyuan = 7;
            run.daoxin = 3;
            run.fights_won = 12;
            if preset == "rogue-polish-ending" {
                run.chapter = 6;
                run.chapter_seals = (0..7).collect();
                run.fox_stage = 3;
                run.fox_kind = 1;
                run.qin_stage = 2;
                for chapter in 0..7 {
                    run.record_chapter_vow(
                        chapter,
                        love_rpg::game::roguelike::RunChapterVow::Heart,
                    );
                }
            }
            app.world_mut().insert_resource(run);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::Ending);
        }
        "rogue-party-battle" => {
            use love_rpg::game::roguelike::{FightRank, RunState, battle_mods_for};
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0x51_5A11;
                RunState::new(&mut rng)
            };
            run.chapter = 3;
            run.stage = 0;
            settle_first_meeting(&mut run);
            run.card_shown = true;
            run.current_fight = Some(FightRank::Elite);
            run.qingyuan = 6;
            run.daoxin = 5;
            let mods = battle_mods_for(&run, FightRank::Elite);
            app.world_mut().insert_resource(PendingEncounter {
                zone: EncounterZone::FinalSanctum,
                kind: EncounterKind::Random,
            });
            app.world_mut().insert_resource(mods);
            app.world_mut().insert_resource(run);
            {
                let mut stats = app
                    .world_mut()
                    .resource_mut::<love_rpg::game::PlayerStats>();
                stats.atk += 10;
                stats.def += 5;
                stats.max_hp += 60;
                stats.hp = stats.max_hp - 24;
                stats.max_mp += 20;
                stats.mp = stats.max_mp;
                stats.potions = 5;
            }
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::Battle);
        }
        _ => {
            let index = route_map_index(preset).expect("a listed preset without a setup");
            prepare_route_map_preset(&mut app, index);
        }
    }
    app.finish();
    app.cleanup();

    // Camera renders into the offscreen image. `IsDefaultUiCamera` is required so
    // Bevy UI (HUD, dialogue, battle menu) renders to this image-target camera
    // rather than looking for a windowed default UI camera.
    let render_target: RenderTarget = handle.clone().into();
    app.world_mut().spawn((
        Camera2d,
        Projection::from(OrthographicProjection {
            scaling_mode: bevy::camera::ScalingMode::Fixed {
                width: 1280.0,
                height: 720.0,
            },
            ..OrthographicProjection::default_2d()
        }),
        render_target,
        IsDefaultUiCamera,
        lighting::camera_config(),
    ));

    // Warm-up: let the scene spawn and the font load before capturing.
    for _ in 0..SETTLE {
        clear_intent(&mut app);
        app.update();
    }

    if app.world().resource::<CaptureRunAudit>().0 {
        run_full_audit(&mut app, frames, &out, &handle);
        return;
    }

    let mut tactics_trace = String::from(
        "frame,enemy_hp,player_hp,pressure,limit,breaks,counters,heavy,charge,brace,riposte,exposed\n",
    );
    let mut tactics_previous = String::new();
    let mut ui_checks = 0;
    let audit_ui = std::env::var_os("CAPTURE_UI_AUDIT").is_some();
    let motion_image: Option<Handle<Image>> = (preset == "rogue-enemy-motion").then(|| {
        app.world()
            .resource::<AssetServer>()
            .load("actors/water-serpent-motion.png")
    });
    let mut motion_trace = String::from("frame,atlas_index\n");
    let mut motion_seen = std::collections::BTreeSet::new();
    for f in 0..frames {
        set_intent(&mut app, f);
        if motion_image.is_some() && f < 45 {
            clear_intent(&mut app);
        }
        if preset == "rogue-polish-ending" {
            clear_intent(&mut app);
        }
        if preset == "rogue-polish-skills" {
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.clear();
            intent.down = f <= 1 || (20..=25).contains(&f) || (43..=56).contains(&f);
            intent.confirm = f == 2 || f == 75;
        }
        if matches!(preset, "rogue-polish-inventory" | "rogue-polish-ending")
            && (f == 60 || f == 80)
        {
            app.world_mut()
                .write_message(bevy::input::mouse::MouseWheel {
                    unit: bevy::input::mouse::MouseScrollUnit::Line,
                    x: 0.0,
                    y: -40.0,
                    window: Entity::PLACEHOLDER,
                    phase: bevy::input::touch::TouchPhase::Moved,
                });
        }
        let path = format!("{}/frame{:05}.png", out, f);
        app.world_mut()
            .spawn(Screenshot::image(handle.clone()))
            .observe(save_to_disk(path));
        app.update();
        if let Some(image) = &motion_image {
            let mut sprites = app.world_mut().query::<&Sprite>();
            for sprite in sprites.iter(app.world()) {
                if sprite.image == *image {
                    let index = sprite
                        .texture_atlas
                        .as_ref()
                        .expect("serpent motion atlas")
                        .index;
                    motion_seen.insert(index);
                    motion_trace.push_str(&format!("{f},{index}\n"));
                }
            }
        }
        if app.world().resource::<CaptureTacticsProof>().0 {
            let v = app
                .world()
                .resource::<love_rpg::game::battle::BattleAutomationView>();
            let p = app.world().resource::<love_rpg::game::PlayerStats>();
            let values = format!(
                "{},{},{},{},{},{},{},{},{},{},{}",
                v.enemy_hp,
                p.hp,
                v.pressure,
                v.pressure_limit,
                v.breaks,
                v.counters,
                v.enemy_heavy_intent,
                v.enemy_charging,
                v.enemy_bracing,
                v.riposte_ready,
                v.exposed
            );
            if values != tactics_previous {
                tactics_trace.push_str(&format!("{f},{values}\n"));
                tactics_previous = values;
            }
        }
        if audit_ui && f > 4 {
            let mut buttons = app.world_mut().query_filtered::<(
                &ComputedNode,
                &UiGlobalTransform,
                &InheritedVisibility,
            ), With<Button>>();
            for (node, transform, visible) in buttons.iter(app.world()) {
                let size = node.size();
                if !visible.get() || size.min_element() <= 0.0 {
                    continue;
                }
                let min = transform.translation - size * 0.5;
                let max = transform.translation + size * 0.5;
                assert!(
                    min.x >= -1.0
                        && min.y >= -1.0
                        && max.x <= capture_size.x as f32 + 1.0
                        && max.y <= capture_size.y as f32 + 1.0,
                    "visible button outside viewport at frame {f}: {min:?}..{max:?}"
                );
                ui_checks += 1;
            }
        }
    }
    if motion_image.is_some() {
        std::fs::write(format!("{out}/enemy-motion-trace.csv"), motion_trace)
            .expect("write enemy motion trace");
        assert_eq!(
            motion_seen.len(),
            24,
            "motion proof must render all idle/bite/hit frames: {motion_seen:?}"
        );
    }
    if app.world().resource::<CaptureTacticsProof>().0 {
        std::fs::write(format!("{out}/tactics-trace.csv"), &tactics_trace)
            .expect("write tactics trace");
        let view = app
            .world()
            .resource::<love_rpg::game::battle::BattleAutomationView>();
        assert!(
            view.breaks > 0 && view.counters > 0,
            "tactical proof must demonstrate both break and guarded counter"
        );
    }
    if app.world().resource::<CaptureNarrativeProof>().enabled {
        use love_rpg::game::roguelike::{
            RunState, content, narrative::NarrativeKind, skill::SkillId,
        };
        let run = app.world().resource::<RunState>();
        assert_eq!(
            run.narrative_log.len(),
            1,
            "proof must resolve exactly one real choice"
        );
        match preset {
            "rogue-side-fox" => {
                assert_eq!(run.fox_kind, 2);
                assert_eq!(
                    app.world()
                        .resource::<love_rpg::game::PlayerStats>()
                        .potions,
                    0
                );
                assert!(run.has_narrative_receipt(NarrativeKind::Event(content::EV_FOX2_COLD)));
            }
            "rogue-side-funds" => {
                assert_eq!(
                    app.world().resource::<love_rpg::game::PlayerStats>().gold,
                    0
                );
                assert_eq!(run.qin_kind, -1);
            }
            "rogue-side-qin" => assert!(run.skills.contains(&SkillId::SoulLantern)),
            "rogue-story-reward" => assert!(run.skills.contains(&SkillId::MoonHalo)),
            _ => unreachable!(),
        }
        std::fs::write(
            format!("{out}/narrative-proof.txt"),
            run.narrative_summary(),
        )
        .expect("write choice proof");
    }
    if app.world().resource::<CaptureCostProof>().0 {
        let view = app
            .world()
            .resource::<love_rpg::game::battle::BattleAutomationView>();
        let stats = app.world().resource::<love_rpg::game::PlayerStats>();
        assert_eq!(view.spell_cost, 6);
        assert!(view.menu_open, "a refused cast keeps the turn");
        assert_eq!(stats.mp, 5, "rejected spell must not spend mana");
        std::fs::write(
            format!("{out}/cost-proof.txt"),
            "actual_spell_cost=6\nremaining_mp=5\ninsufficient_cast_spends_no_mp=true\n",
        )
        .expect("write cost proof");
    }
    if audit_ui {
        std::fs::write(
            format!("{out}/ui-audit.txt"),
            format!(
                "viewport {}x{}\nvisible button bounds checked {} times\n",
                capture_size.x, capture_size.y, ui_checks
            ),
        )
        .expect("write UI audit");
    }

    // Flush pending async screenshot read-backs / disk writes.
    for _ in 0..12 {
        clear_intent(&mut app);
        app.update();
    }

    println!("[capture] wrote {frames} frames to {out}");
}

fn prepare_skill_battle(
    app: &mut App,
    skills: Vec<love_rpg::game::roguelike::skill::SkillId>,
    seed: u64,
) {
    use love_rpg::game::roguelike::{FightRank, RunBattleMods, RunState};

    let mut run = {
        let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
        rng.0 = seed;
        RunState::new(&mut rng)
    };
    run.card_shown = true;
    run.accept_journey_task();
    run.skills = skills;
    run.current_fight = Some(FightRank::Normal);
    app.world_mut().insert_resource(run);

    let mut stats = app
        .world_mut()
        .resource_mut::<love_rpg::game::PlayerStats>();
    stats.max_hp = 999;
    stats.hp = stats.max_hp;
    stats.max_mp = 999;
    stats.mp = stats.max_mp;

    app.world_mut().insert_resource(RunBattleMods {
        hp_mul: 100.0,
        atk_mul: 0.01,
        rank: FightRank::Normal,
    });
    app.world_mut().insert_resource(PendingEncounter {
        zone: EncounterZone::Bamboo,
        kind: EncounterKind::Random,
    });
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Battle);
}

fn run_full_audit(app: &mut App, max_frames: u32, out: &str, image: &Handle<Image>) {
    use love_rpg::game::{
        Rng,
        roguelike::{
            CHAPTER_COUNT, JOURNEY_ROUTE_STAGES, RunOutcome, RunState, skill::starting_skills,
        },
    };

    let started = std::time::Instant::now();
    let mut visited_stages = Vec::new();
    let mut state_trace = Vec::new();
    let mut previous_state = None;
    let mut movement_inputs = 0u32;
    let mut confirm_inputs = 0u32;
    let mut menu_inputs = 0u32;
    let mut frames_run = 0u32;
    let mut battle_frames = 0u32;
    let mut dialogue_frames = 0u32;
    let mut exploration_frames = 0u32;
    let mut outcome = None;
    let mut play_time = "00:00:00".to_string();
    let mut chapter_times = String::new();
    let mut accepted_tasks = 0usize;
    let mut completed_tasks = 0usize;
    let mut chapter_seals = 0usize;
    let mut fights_won = 0u32;
    let mut story_memories = 0usize;
    let mut route_puzzles = 0u32;
    let mut route_contacts = 0u32;
    let mut camp_scenes = 0usize;
    let mut chapter_vows = 0usize;
    let mut final_chapter = 0usize;
    let mut final_stage = 0usize;
    let mut audit_seed_applied = false;

    for frame in 0..max_frames {
        set_intent(app, frame);
        {
            let intent = app.world().resource::<Intent>();
            movement_inputs += u32::from(intent.move_dir.is_some());
            confirm_inputs += u32::from(intent.confirm);
            menu_inputs += u32::from(intent.up || intent.down || intent.cancel);
        }
        app.update();
        frames_run = frame + 1;

        // Title startup intentionally mixes wall-clock entropy into normal
        // runs. Replace that first RunState before NodeMap spawns so this audit
        // owns both the generated route and every later random draw.
        if !audit_seed_applied && app.world().contains_resource::<RunState>() {
            let run = {
                let mut rng = app.world_mut().resource_mut::<Rng>();
                rng.0 = RUN_AUDIT_SEED;
                let mut run = RunState::new(&mut rng);
                run.skills = starting_skills(&mut rng);
                run
            };
            app.world_mut().insert_resource(run);
            audit_seed_applied = true;
        }

        let state = *app.world().resource::<State<AppState>>().get();
        if state == AppState::Battle {
            battle_frames += 1;
        } else if state == AppState::RunScene {
            if app
                .world()
                .resource::<love_rpg::game::roguelike::event::RunDialogue>()
                .active
            {
                dialogue_frames += 1;
            } else {
                exploration_frames += 1;
            }
        }
        if previous_state != Some(state) {
            state_trace.push(format!("{state:?}@{frame}"));
            previous_state = Some(state);
        }

        if let Some(run) = app.world().get_resource::<RunState>() {
            let stage = (run.chapter, run.stage);
            if !visited_stages.contains(&stage) {
                visited_stages.push(stage);
                println!(
                    "[run-audit] entered chapter {} stage {} ({}/{})",
                    run.chapter + 1,
                    run.stage + 1,
                    visited_stages.len(),
                    JOURNEY_ROUTE_STAGES
                );
            }
            outcome = run.outcome;
            play_time = run.play_time_summary();
            chapter_times = run.chapter_play_time_archive_summary();
            accepted_tasks = run.accepted_journey_tasks.len();
            completed_tasks = run.completed_journey_tasks.len();
            chapter_seals = run.chapter_seals.len();
            fights_won = run.fights_won;
            story_memories = run.seen_story_scenes.len();
            route_puzzles = run.route_puzzles_solved;
            route_contacts = run.route_contacts_helped;
            camp_scenes = run.camp_scenes_seen.len();
            chapter_vows = run.chapter_vows.len();
            final_chapter = run.chapter;
            final_stage = run.stage;
        }

        if state == AppState::Ending && outcome.is_some() {
            break;
        }
    }

    let (hp, max_hp, mp, max_mp, atk, def, potions, gold) = {
        let stats = app.world().resource::<love_rpg::game::PlayerStats>();
        (
            stats.hp,
            stats.max_hp,
            stats.mp,
            stats.max_mp,
            stats.atk,
            stats.def,
            stats.potions,
            stats.gold,
        )
    };
    let victory = matches!(
        outcome,
        Some(RunOutcome::VictoryLove | RunOutcome::VictoryResolve | RunOutcome::VictoryBoth)
    );
    let run = app.world().resource::<RunState>();
    let side_chains_complete = run.fox_stage == 3 && run.qin_stage == 2;
    let chapter_stories_resolved = (0..CHAPTER_COUNT).all(|chapter| {
        run.has_narrative_receipt(love_rpg::game::roguelike::narrative::NarrativeKind::Story(
            chapter, 0,
        ))
    });
    std::fs::write(
        format!("{out}/narrative-journey.txt"),
        run.narrative_summary(),
    )
    .expect("write journey receipts");
    let passed = audit_seed_applied
        && victory
        && visited_stages.len() == JOURNEY_ROUTE_STAGES
        && accepted_tasks == JOURNEY_ROUTE_STAGES
        && completed_tasks == JOURNEY_ROUTE_STAGES
        && chapter_seals == CHAPTER_COUNT
        && side_chains_complete
        && chapter_stories_resolved;
    let status = if passed { "PASS" } else { "FAIL" };
    let outcome_label = outcome
        .map(|value| format!("{value:?}"))
        .unwrap_or_else(|| "None".to_string());
    let mut report = String::new();
    writeln!(report, "run_audit_status={status}").unwrap();
    writeln!(report, "human_runtime_proof=false").unwrap();
    writeln!(report, "seed=0x{RUN_AUDIT_SEED:X}").unwrap();
    writeln!(report, "seed_applied={audit_seed_applied}").unwrap();
    writeln!(report, "max_frames={max_frames}").unwrap();
    writeln!(report, "frames_run={frames_run}").unwrap();
    writeln!(report, "automated_battle_frames={battle_frames}").unwrap();
    writeln!(report, "automated_dialogue_frames={dialogue_frames}").unwrap();
    writeln!(report, "automated_exploration_frames={exploration_frames}").unwrap();
    writeln!(
        report,
        "wall_seconds={:.3}",
        started.elapsed().as_secs_f64()
    )
    .unwrap();
    writeln!(report, "accelerated_play_time={play_time}").unwrap();
    writeln!(report, "outcome={outcome_label}").unwrap();
    writeln!(
        report,
        "final_route={}-{}",
        final_chapter + 1,
        final_stage + 1
    )
    .unwrap();
    writeln!(
        report,
        "visited_stages={}/{}",
        visited_stages.len(),
        JOURNEY_ROUTE_STAGES
    )
    .unwrap();
    writeln!(
        report,
        "accepted_main_tasks={accepted_tasks}/{}",
        JOURNEY_ROUTE_STAGES
    )
    .unwrap();
    writeln!(
        report,
        "completed_main_tasks={completed_tasks}/{}",
        JOURNEY_ROUTE_STAGES
    )
    .unwrap();
    writeln!(report, "chapter_seals={chapter_seals}/{CHAPTER_COUNT}").unwrap();
    writeln!(report, "fights_won={fights_won}").unwrap();
    writeln!(report, "story_memories={story_memories}").unwrap();
    writeln!(report, "route_puzzles={route_puzzles}").unwrap();
    writeln!(report, "route_contacts={route_contacts}").unwrap();
    writeln!(report, "camp_scenes={camp_scenes}").unwrap();
    writeln!(report, "chapter_vows={chapter_vows}").unwrap();
    writeln!(report, "side_chains_complete={side_chains_complete}").unwrap();
    writeln!(report, "fox_resolved={}/3", run.fox_stage).unwrap();
    writeln!(report, "qin_resolved={}/2", run.qin_stage).unwrap();
    writeln!(
        report,
        "chapter_stories_resolved={chapter_stories_resolved}"
    )
    .unwrap();
    writeln!(report, "narrative_receipts={}", run.narrative_log.len()).unwrap();
    if let Some(v) = app
        .world()
        .get_resource::<love_rpg::game::battle::BattleAutomationView>()
    {
        writeln!(report, "final_battle=menu:{} index:{} skills_open:{} cursor:{} enemy_hp:{} heavy:{} momentum:{} spell_cost:{} pressure:{}",
            v.menu_open, v.menu_index, v.skill_menu_open, v.skill_cursor, v.enemy_hp, v.enemy_heavy_intent, v.momentum, v.spell_cost, v.pressure).unwrap();
    }
    writeln!(
        report,
        "final_skills={}",
        run.skills
            .iter()
            .map(|id| {
                let def = love_rpg::game::roguelike::skill::skill(*id);
                format!(
                    "{}:{}",
                    def.name,
                    love_rpg::game::battle::skill_cost(*id, run)
                )
            })
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();

    if let Some(d) = app
        .world()
        .get_resource::<love_rpg::game::roguelike::event::RunDialogue>()
    {
        use love_rpg::game::roguelike::event::DialogueSource;
        let source = match d.source {
            DialogueSource::Plain => "Plain".into(),
            DialogueSource::Event(i) => format!("Event({i})"),
            DialogueSource::Story { chapter, roll } => format!("Story({chapter},{roll})"),
            DialogueSource::Puzzle { index } => format!("Puzzle({index})"),
            DialogueSource::RouteCommission { target } => format!("Commission({})", target.label()),
            DialogueSource::Rest => "Rest".into(),
            DialogueSource::Market => "Market".into(),
        };
        writeln!(report, "final_dialogue=active:{} source:{} resolved:{} selected:{} idx:{}/{} options:{} error:{:?}",
            d.active, source, d.resolved, d.selected, d.idx, d.lines.len(), d.options.len(), d.choice_error).unwrap();
        writeln!(report, "final_dialogue_title={}", d.title).unwrap();
        writeln!(
            report,
            "final_dialogue_line={}",
            d.lines.get(d.idx).map(String::as_str).unwrap_or("")
        )
        .unwrap();
    }
    if let Some(s) = app
        .world()
        .get_resource::<love_rpg::game::roguelike::scene::RunSceneState>()
    {
        writeln!(report, "final_position={},{}", s.col, s.row).unwrap();
        for marker in &s.markers {
            writeln!(
                report,
                "final_marker={},{},{},cleared:{}",
                marker.kind.label(),
                marker.col,
                marker.row,
                marker.cleared
            )
            .unwrap();
        }
    }

    writeln!(report, "movement_inputs={movement_inputs}").unwrap();
    writeln!(report, "confirm_inputs={confirm_inputs}").unwrap();
    writeln!(report, "menu_inputs={menu_inputs}").unwrap();
    writeln!(
        report,
        "final_stats=hp:{hp}/{max_hp},mp:{mp}/{max_mp},atk:{atk},def:{def},potions:{potions},gold:{gold}"
    )
    .unwrap();
    writeln!(report, "chapter_times=").unwrap();
    writeln!(report, "{chapter_times}").unwrap();
    writeln!(report, "state_trace={}", state_trace.join(" -> ")).unwrap();
    writeln!(
        report,
        "note=accelerated automation validates reachability and bookkeeping; it is not a human ten-hour playtest"
    )
    .unwrap();

    let path = format!("{out}/run-audit.txt");
    std::fs::write(&path, &report).expect("write run audit report");
    print!("{report}");
    println!("[run-audit] report: {path}");
    app.world_mut()
        .spawn(Screenshot::image(image.clone()))
        .observe(save_to_disk(format!("{out}/final-frame.png")));
    for _ in 0..12 {
        clear_intent(app);
        app.update();
    }
    if !passed {
        eprintln!("[run-audit] full-run invariants failed");
        std::process::exit(2);
    }
}

/// Chapter and stage that `route-map-01` to `route-map-15` open, one per biome.
const ROUTE_MAP_STAGES: [(usize, usize); 15] = [
    (0, 0), // Village
    (0, 1), // Bamboo
    (0, 3), // Cave
    (0, 2), // MoonEchoCorridor
    (2, 0), // RiverTown
    (2, 1), // RiverReedBed
    (3, 1), // PlagueVillage
    (3, 0), // PlagueShrinePath
    (4, 0), // Capital
    (4, 1), // CapitalMansion
    (4, 2), // MansionMirrorGallery
    (5, 0), // SouthernRoad
    (5, 1), // ThunderDrumPath
    (6, 0), // FinalSanctum
    (6, 1), // DreamWaterway
];

/// Index into `ROUTE_MAP_STAGES` for a `route-map-<number>` name.
fn route_map_index(preset: &str) -> Option<usize> {
    let number: usize = preset.strip_prefix("route-map-")?.parse().ok()?;
    number
        .checked_sub(1)
        .filter(|index| *index < ROUTE_MAP_STAGES.len())
}

fn assert_known_preset(preset: &str) {
    let mut list = String::new();
    for (name, shows) in PRESETS {
        if *name == preset {
            return;
        }
        write!(list, "\n  {name:<24}{shows}").unwrap();
    }
    assert!(
        route_map_index(preset).is_some(),
        "unknown preset {preset:?}; valid presets:{list}\n  route-map-01 to route-map-15, one full map per biome"
    );
}

fn prepare_route_map_preset(app: &mut App, index: usize) {
    let (chapter, stage) = ROUTE_MAP_STAGES[index];
    let mut run = {
        let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
        rng.0 = 0xA71A_5000_0000_0000 ^ ((chapter as u64) << 12) ^ stage as u64;
        love_rpg::game::roguelike::RunState::new(&mut rng)
    };
    run.chapter = chapter;
    run.stage = stage;
    if (chapter, stage) != (0, 0) {
        settle_first_meeting(&mut run);
    }
    run.card_shown = true;
    run.accept_journey_task();
    app.world_mut().insert_resource(run);
    app.world_mut().resource_mut::<CaptureRouteMap>().0 = true;
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::NodeMap);
}

fn prepare_story_proof_preset(
    app: &mut App,
    chapter: usize,
    stage: usize,
    map: MapKind,
    roll: usize,
    title: &str,
) {
    use love_rpg::game::{
        core::{MAP_H, MAP_W},
        roguelike::{RunState, event::RunDialogue, scene::RunSceneState},
    };

    let mut run = {
        let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
        rng.0 = 0x5707_1000_0000_0000 ^ ((chapter as u64) << 12) ^ stage as u64;
        RunState::new(&mut rng)
    };
    run.chapter = chapter;
    run.stage = stage;
    if (chapter, roll) != (0, 0) {
        settle_first_meeting(&mut run);
    }
    run.card_shown = true;
    run.accept_journey_task();
    run.seen_story_scenes.push((chapter, roll));
    app.world_mut().insert_resource(run);
    app.world_mut().resource_mut::<CaptureStoryProof>().0 = true;

    let mut scene = RunSceneState {
        map,
        tiles: Vec::new(),
        revealed: vec![vec![true; MAP_W as usize]; MAP_H as usize],
        col: -1,
        row: -1,
        facing_left: false,
        markers: Vec::new(),
        portals: Vec::new(),
        flow: Vec::new(),
        hazards: Vec::new(),
        intro_shown: true,
        cooldown: 0.0,
    };
    love_rpg::game::roguelike::scene::seed_flow(&mut scene);
    app.world_mut().insert_resource(scene);
    {
        let mut dialogue = app.world_mut().resource_mut::<RunDialogue>();
        dialogue.open_story(chapter, roll);
        dialogue.title = title.to_string();
        dialogue.idx = dialogue.lines.len().saturating_sub(1);
    }
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::RunScene);
}

fn reveal_route_map_capture(
    capture: Res<CaptureRouteMap>,
    scene: Option<ResMut<love_rpg::game::roguelike::scene::RunSceneState>>,
) {
    if !capture.0 {
        return;
    }
    let Some(mut scene) = scene else { return };
    scene.intro_shown = true;
    scene.revealed = vec![
        vec![true; love_rpg::game::core::MAP_W as usize];
        love_rpg::game::core::MAP_H as usize
    ];
}

fn clear_intent(app: &mut App) {
    app.world_mut().resource_mut::<Intent>().clear();
}

fn drive_skill_showcase(
    mut commands: Commands,
    proof: Res<CaptureSkillProof>,
    app_state: Res<State<AppState>>,
    mut frame: Local<u32>,
    assets: Res<love_rpg::game::skill_vfx::SkillVfxAssets>,
    lights: Res<love_rpg::game::lighting::LightingAssets>,
    font: Res<love_rpg::game::core::GameFont>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut label: Query<(&mut Text2d, &mut TextColor), With<CaptureSkillLabel>>,
) {
    if !proof.0 || *app_state.get() != AppState::Battle {
        return;
    }

    let current = *frame;
    *frame += 1;
    const FIRST: u32 = SETTLE + 5;
    const CADENCE: u32 = 43;
    if current < FIRST || !(current - FIRST).is_multiple_of(CADENCE) {
        return;
    }
    let index = ((current - FIRST) / CADENCE) as usize;
    let Some(id) = love_rpg::game::roguelike::skill::ALL_SKILLS
        .get(index)
        .copied()
    else {
        return;
    };
    let definition = love_rpg::game::roguelike::skill::skill(id);
    love_rpg::game::skill_vfx::spawn_skill_vfx(
        &mut commands,
        &mut materials,
        &assets,
        &lights,
        definition.vfx,
        love_rpg::game::battle::HERO_POS + Vec3::new(18.0, 38.0, 2.0),
        love_rpg::game::battle::ENEMY_POS + Vec3::new(0.0, 12.0, 2.1),
    );

    let title = format!("仙术演武  {:02}/20  「{}」", index + 1, definition.name());
    if let Ok((mut text, mut color)) = label.single_mut() {
        text.0 = title;
        *color = TextColor(definition.element.color());
    } else {
        commands.spawn((
            CaptureSkillLabel,
            Text2d::new(title),
            font.text_font(30.0),
            TextColor(definition.element.color()),
            TextLayout::justify(Justify::Center),
            Transform::from_xyz(0.0, 146.0, 6.4),
            DespawnOnExit(AppState::Battle),
        ));
    }
}

/// Write the scripted `Intent` for gameplay frame `f`.
fn set_intent(app: &mut App, f: u32) {
    if app.world().resource::<CaptureRunAudit>().0
        && app
            .world()
            .get_resource::<love_rpg::game::roguelike::RunState>()
            .is_some_and(|run| run.outcome.is_some())
    {
        clear_intent(app);
        return;
    }

    if app.world().resource::<CaptureCostProof>().0 {
        let view = app
            .world()
            .resource::<love_rpg::game::battle::BattleAutomationView>();
        let (menu, cursor) = (view.menu_open, view.menu_index);
        let mut intent = app.world_mut().resource_mut::<Intent>();
        intent.clear();
        if menu && cursor != 2 {
            intent.down = true;
        }
        // Open the skill list, then try to cast its only skill.
        if menu && cursor == 2 && matches!(f, 12 | 36) {
            intent.confirm = true;
        }
        return;
    }

    if app.world().resource::<CaptureNarrativeProof>().enabled {
        let proof = app.world().resource::<CaptureNarrativeProof>();
        let recover_funds = proof.recover_funds;
        let journal = proof.journal;
        let d = app
            .world()
            .resource::<love_rpg::game::roguelike::event::RunDialogue>();
        let advance = d.active && (!d.resolved || d.idx + 1 < d.lines.len());
        let mut intent = app.world_mut().resource_mut::<Intent>();
        intent.clear();
        if recover_funds && f == 90 {
            intent.down = true;
        }
        if f >= 45 && f % 45 == 0 && !(recover_funds && f == 90) && advance {
            intent.confirm = true;
        }
        if journal && f == 240 {
            intent.confirm = true;
        }
        if journal && f == 270 {
            intent.cancel = true;
        }
        return;
    }

    if (app.world().resource::<CaptureRouteMap>().0 && !app.world().resource::<CaptureRogue>().0)
        || app.world().resource::<CaptureStoryProof>().0
    {
        clear_intent(app);
        return;
    }

    let battle = *app.world().resource::<State<AppState>>().get() == AppState::Battle;
    let battle_frame = {
        let mut driver = app.world_mut().resource_mut::<CaptureBattleDriver>();
        if battle {
            if driver.in_battle {
                driver.frame += 1;
            } else {
                driver.in_battle = true;
                driver.frame = 0;
            }
            Some(driver.frame)
        } else {
            driver.in_battle = false;
            driver.frame = 0;
            None
        }
    };

    if app.world().resource::<CaptureTacticsProof>().0 {
        let view = app
            .world()
            .resource::<love_rpg::game::battle::BattleAutomationView>();
        let menu_open = view.menu_open;
        let current = view.menu_index;
        let desired = if view.enemy_heavy_intent {
            1
        } else if view.momentum >= 3 {
            3
        } else {
            0
        };
        let mut intent = app.world_mut().resource_mut::<Intent>();
        intent.clear();
        if menu_open {
            if current != desired {
                intent.down = true;
            } else if f % 12 == 0 {
                intent.confirm = true;
            }
        }
        return;
    }

    if app.world().resource::<CaptureStatusProof>().enabled {
        use love_rpg::game::battle::BattleAutomationView;

        let (menu_open, menu_index, skill_menu_open, skill_cursor, poison, burn, frozen, stunned) = {
            let view = app.world().resource::<BattleAutomationView>();
            (
                view.menu_open,
                view.menu_index,
                view.skill_menu_open,
                view.skill_cursor,
                view.poison_stacks,
                view.burn_turns,
                view.frozen,
                view.stunned,
            )
        };
        let step = {
            let mut proof = app.world_mut().resource_mut::<CaptureStatusProof>();
            if proof.advance_per_cast {
                if proof.cast_confirmed && menu_open && !skill_menu_open {
                    proof.cast_confirmed = false;
                    proof.step += 1;
                }
            } else {
                if proof.step == 0 && poison > 0 {
                    proof.step = 1;
                }
                if proof.step == 1 && burn > 0 {
                    proof.step = 2;
                }
                if proof.step == 2 && frozen {
                    proof.step = 3;
                }
                if proof.step == 3 && stunned {
                    proof.step = 4;
                }
            }
            proof.step
        };
        let skill_count = app
            .world()
            .resource::<love_rpg::game::roguelike::RunState>()
            .skills
            .len();
        let skill_total = app
            .world()
            .resource::<love_rpg::game::roguelike::RunState>()
            .skills
            .len()
            + 1;
        let mut cast_confirmed = false;
        let mut intent = app.world_mut().resource_mut::<Intent>();
        intent.clear();
        if !menu_open || step >= skill_count {
            return;
        }
        if skill_menu_open {
            if skill_cursor == step {
                intent.confirm = true;
                cast_confirmed = true;
            } else {
                let down = (step + skill_total - skill_cursor) % skill_total;
                let up = (skill_cursor + skill_total - step) % skill_total;
                if down <= up {
                    intent.down = true;
                } else {
                    intent.up = true;
                }
            }
        } else if menu_index == 2 {
            intent.confirm = true;
        } else {
            let down = (2 + 6 - menu_index) % 6;
            let up = (menu_index + 6 - 2) % 6;
            if down <= up {
                intent.down = true;
            } else {
                intent.up = true;
            }
        }
        if cast_confirmed {
            app.world_mut()
                .resource_mut::<CaptureStatusProof>()
                .cast_confirmed = true;
        }
        return;
    }

    // 二十式取证由 `drive_skill_showcase` 直接调用真实 VFX 入口。
    if app.world().resource::<CaptureSkillProof>().0 {
        clear_intent(app);
        return;
    }

    // Roguelike run: cadence-driven confirms walk the whole loop (title →
    // chapter card → node picks → battles → rewards → events), with periodic
    // cursor-down presses to vary node/option choices.
    if app.world().resource::<CaptureRogue>().0 {
        let ui_state = *app.world().resource::<State<AppState>>().get();

        if app.world().resource::<CaptureRunAudit>().0 && ui_state == AppState::Battle {
            use love_rpg::game::{
                battle::BattleAutomationView,
                roguelike::{
                    RunState,
                    skill::{self, SkillKind},
                },
            };
            let view = app.world().resource::<BattleAutomationView>();
            let menu_open = view.menu_open;
            let current = view.menu_index;
            let heavy = view.enemy_heavy_intent;
            let bracing = view.enemy_bracing;
            let opportunity = view.riposte_ready || view.exposed;
            let skill_menu = view.skill_menu_open;
            let cursor = view.skill_cursor;
            let momentum = view.momentum;
            let stats = app.world().resource::<love_rpg::game::PlayerStats>();
            let (hp, max_hp, mp, potions) = (stats.hp, stats.max_hp, stats.mp, stats.potions);
            let run = app.world().resource::<RunState>();
            let chosen_skill = run
                .skills
                .iter()
                .enumerate()
                .filter(|(_, id)| {
                    let def = skill::skill(**id);
                    mp >= love_rpg::game::battle::skill_cost(**id, run)
                        && !matches!(def.kind, SkillKind::Ward | SkillKind::Mend)
                })
                .max_by_key(|(_, id)| {
                    let def = skill::skill(**id);
                    def.power
                        + if bracing
                            && matches!(
                                def.kind,
                                SkillKind::Bind | SkillKind::Flurry | SkillKind::Stun
                            )
                        {
                            12
                        } else {
                            0
                        }
                })
                .map(|(index, _)| index);
            let burst_need = run.hex_burst_cost();
            let desired = if potions > 0 && hp * 100 <= max_hp * 45 {
                4
            } else if heavy && !opportunity {
                1
            } else if momentum >= burst_need {
                3
            } else if opportunity {
                0
            } else if chosen_skill.is_some() {
                2
            } else {
                0
            };
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.clear();
            if menu_open {
                if skill_menu {
                    if let Some(index) = chosen_skill {
                        if cursor == index {
                            intent.confirm = true;
                        } else {
                            intent.down = true;
                        }
                    } else {
                        intent.cancel = true;
                    }
                } else if current == desired {
                    intent.confirm = true;
                } else {
                    let down = (desired + 6 - current) % 6;
                    let up = (current + 6 - desired) % 6;
                    if down <= up {
                        intent.down = true;
                    } else {
                        intent.up = true;
                    }
                }
            }
            return;
        }

        // Walkable node scene: steer the hero along the BFS flow field
        // toward the objective; confirms advance any overlay that opens.
        if ui_state == AppState::RunScene && battle_frame.is_none() {
            // The audit proves transitions and bookkeeping, not reading speed.
            // Still resolve every actual dialogue/choice through normal Intent.
            if app.world().resource::<CaptureRunAudit>().0 {
                use love_rpg::game::roguelike::event::{DialogueSource, RunDialogue};
                let action = app
                    .world()
                    .get_resource::<RunDialogue>()
                    .filter(|d| d.active)
                    .map(|d| {
                        let desired = match d.source {
                            DialogueSource::Puzzle { .. } => d.puzzle_answer.unwrap_or(0),
                            DialogueSource::Market => d.options.len().saturating_sub(1),
                            _ => 0,
                        };
                        (
                            !d.resolved && !d.options.is_empty() && d.idx + 1 >= d.lines.len(),
                            d.selected,
                            desired,
                        )
                    });
                if let Some((choosing, selected, desired)) = action {
                    let mut intent = app.world_mut().resource_mut::<Intent>();
                    intent.clear();
                    if !choosing || selected == desired {
                        intent.confirm = true;
                    } else if selected < desired {
                        intent.down = true;
                    } else {
                        intent.up = true;
                    }
                    return;
                }
            }
            if app.world().resource::<CaptureAtlas>().0 {
                use love_rpg::game::roguelike::{
                    atlas_ui::AtlasOpen, event::RunDialogue, scene::RunSceneState,
                };
                if app
                    .world()
                    .get_resource::<RunDialogue>()
                    .is_some_and(|d| d.active)
                {
                    app.world_mut().resource_mut::<RunDialogue>().active = false;
                }
                let mut intent = app.world_mut().resource_mut::<Intent>();
                intent.clear();
                if f < 16 {
                    intent.move_dir = Some(R);
                } else if f == 18 {
                    if let Some(mut scene) = app.world_mut().get_resource_mut::<RunSceneState>() {
                        for (r_idx, row) in scene.revealed.iter_mut().enumerate() {
                            for (c_idx, cell) in row.iter_mut().enumerate() {
                                if c_idx < 24 && (1..15).contains(&r_idx) {
                                    *cell = true;
                                }
                            }
                        }
                    }
                } else if f == 22 {
                    app.world_mut().resource_mut::<AtlasOpen>().0 = true;
                }
                return;
            }
            if app.world().resource::<CaptureInventory>().0 {
                // Walk a little, then open the Esc inventory and hold it.
                let mut intent = app.world_mut().resource_mut::<Intent>();
                intent.clear();
                if f < 40 {
                    intent.move_dir = Some(R);
                } else if f == 46 {
                    intent.cancel = true;
                } else if matches!(f, 58 | 68 | 78) {
                    intent.right = true;
                }
                return;
            }
            {
                use love_rpg::game::roguelike::event::{DialogueSource, RunDialogue};
                let route_tracking_choice =
                    app.world()
                        .get_resource::<RunDialogue>()
                        .is_some_and(|dialogue| {
                            dialogue.active
                                && matches!(dialogue.source, DialogueSource::RouteCommission { .. })
                                && !dialogue.resolved
                                && !dialogue.options.is_empty()
                                && dialogue.idx + 1 >= dialogue.lines.len()
                        });
                if route_tracking_choice {
                    let mut intent = app.world_mut().resource_mut::<Intent>();
                    intent.clear();
                    intent.confirm = true;
                    return;
                }
            }
            {
                use love_rpg::game::roguelike::{
                    event::{DialogueSource, RunDialogue},
                    scene::RunSceneState,
                };
                let choice = app.world().get_resource::<RunDialogue>().and_then(|d| {
                    (d.active && !d.resolved && d.idx + 1 >= d.lines.len())
                        .then(|| {
                            if matches!(d.source, DialogueSource::Puzzle { .. }) {
                                Some((d.selected, d.puzzle_answer.unwrap_or(0)))
                            } else {
                                None
                            }
                        })
                        .flatten()
                });
                if let Some((selected, answer)) = choice {
                    let mut intent = app.world_mut().resource_mut::<Intent>();
                    intent.clear();
                    if selected == answer {
                        intent.confirm = true;
                    } else {
                        intent.down = true;
                    }
                    return;
                }
                let ready = app
                    .world()
                    .get_resource::<RunDialogue>()
                    .is_some_and(|d| !d.active)
                    && app
                        .world()
                        .get_resource::<RunSceneState>()
                        .is_some_and(|s| {
                            s.markers.iter().any(|m| {
                                !m.cleared && (m.col - s.col).abs() + (m.row - s.row).abs() <= 1
                            })
                        });
                if ready {
                    let mut intent = app.world_mut().resource_mut::<Intent>();
                    intent.clear();
                    intent.confirm = true;
                    return;
                }
            }
            use love_rpg::game::core::{MAP_H, MAP_W};
            use love_rpg::game::roguelike::scene::RunSceneState;
            let step = app
                .world()
                .get_resource::<RunSceneState>()
                .and_then(|scene| {
                    if scene.flow.is_empty() {
                        return None;
                    }
                    let mut best: Option<(IVec2, u16)> = None;
                    for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        let (nc, nr) = (scene.col + dc, scene.row + dr);
                        if nc < 0 || nr < 0 || nc >= MAP_W || nr >= MAP_H {
                            continue;
                        }
                        let d = scene.flow[nr as usize][nc as usize];
                        if d == u16::MAX {
                            continue;
                        }
                        if best.is_none_or(|(_, bd)| d < bd) {
                            best = Some((IVec2::new(dc, dr), d));
                        }
                    }
                    best.map(|(dir, _)| dir)
                });
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.clear();
            intent.move_dir = step;
            if f % 18 == 12 {
                intent.confirm = true;
            }
            // Walk option lists downward over time so multi-option overlays
            // (e.g. the market's "leave" entry) always terminate.
            if f % 36 == 0 {
                intent.down = true;
            }
            return;
        }

        let in_reward = ui_state == AppState::Reward;
        let mut intent = app.world_mut().resource_mut::<Intent>();
        intent.clear();
        if let Some(battle_frame) = battle_frame {
            if battle_frame % 14 == 4 {
                intent.confirm = true;
            }
        } else if in_reward {
            // Let the three-choice loot screen breathe: browse, then take.
            if f % 44 == 20 {
                intent.down = true;
            }
            if f % 44 == 42 {
                intent.confirm = true;
            }
        } else if f >= 30 {
            // Hold the title screen for a second, then walk the run.
            if f % 18 == 12 {
                intent.confirm = true;
            }
            if f % 90 == 48 {
                intent.down = true;
            }
        }
    }
}

/// Scenarios that start past the opening have already met Linger: companions
/// join only once that story choice is settled, so settle it the real way.
fn settle_first_meeting(run: &mut love_rpg::game::roguelike::RunState) {
    love_rpg::game::roguelike::event::settle_story(
        0,
        0,
        1,
        &mut love_rpg::game::PlayerStats::default(),
        run,
        &mut love_rpg::game::Rng(1),
    );
}

/// CAPTURE_TOOLTIP=1: there is no pointer offscreen, so rest one on the first
/// element that has a tooltip to prove the panel appears.
fn hover_first_tooltip(mut targets: Query<&mut Interaction, With<love_rpg::game::ui::Tooltip>>) {
    if let Some(mut interaction) = targets.iter_mut().next() {
        *interaction = Interaction::Hovered;
    }
}
