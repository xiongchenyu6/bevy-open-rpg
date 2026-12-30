//! Decides what should be heard: music and ambience for the place and the moment, effects for what happens.
//!
//! `web/sound.js` plays it. Native builds have no audio; they keep a record, which the tests read.
//! `tools/sound` makes the files and settles how loud each of them is. A fight's effects are in
//! `battle/cues.rs`.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{
    battle,
    core::PlayerStats,
    journey::BossKind,
    roguelike::{
        FightRank, RunOutcome, RunState,
        atlas::{Atlas, Looking, View},
        book::{InventoryOpen, Reading},
        cast::Cast,
        event::{DialogueSource, RunDialogue},
        graph::NodeKind,
        reward::RewardChoices,
        scene::{Footing, Happening, RunSceneState},
        stages::{STAGES, Stage, stage_at},
        title::Menu,
    },
    state::AppState,
    world::{Bones, Motion, Person, PlaceCamera, map_of},
};

mod ground;
use ground::Surface;

/// An effect to play once. The player picks one of its recordings and varies it a little.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    pub(super) name: &'static str,
    pub(super) gain: f32,
    pub(super) pitch: f32,
    pub(super) pan: f32,
    pub(super) delay: f32,
    pub(super) lands: bool,
}

impl Cue {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            gain: 1.0,
            pitch: 1.0,
            pan: 0.0,
            delay: 0.0,
            lands: false,
        }
    }

    /// Relative to the level the effect was mixed at.
    pub fn gain(&mut self, gain: f32) -> &mut Self {
        self.gain = gain;
        self
    }

    pub fn pitch(&mut self, pitch: f32) -> &mut Self {
        self.pitch = pitch;
        self
    }

    /// -1 is left, 1 is right.
    pub fn pan(&mut self, pan: f32) -> &mut Self {
        self.pan = pan;
        self
    }

    /// Begins this many seconds from now.
    pub fn after(&mut self, seconds: f32) -> &mut Self {
        (self.delay, self.lands) = (seconds.max(0.0), false);
        self
    }

    /// Its loudest moment, not its beginning, comes this many seconds from now.
    pub fn landing(&mut self, seconds: f32) -> &mut Self {
        (self.delay, self.lands) = (seconds.max(0.0), true);
        self
    }
}

/// What goes on until something else is asked for.
#[derive(Clone, Debug, Default, PartialEq)]
struct Scene {
    /// Empty for silence.
    piece: &'static str,
    /// The piece's second layer joins in.
    more: bool,
    ambience: Vec<(&'static str, f32)>,
    /// The room around steps and blows.
    echo: Echo,
    /// Pieces that may be needed soon.
    next: Vec<&'static str>,
    /// Heard through the page of a book that covers the scene.
    veiled: bool,
}

#[derive(Resource, Default)]
pub struct Sound {
    pub(super) cues: Vec<Cue>,
    pub(super) sting: Option<&'static str>,
    scene: Scene,
    pub(super) fight: Fight,
    /// The last effects and short pieces handed over, oldest first.
    #[cfg(not(target_arch = "wasm32"))]
    pub record: std::collections::VecDeque<Cue>,
}

/// How a fight stands, for its music.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Fight {
    #[default]
    Even,
    Serious,
    /// Won or left behind: the place is heard again.
    Over,
    Lost,
}

impl Sound {
    pub fn play(&mut self, name: &'static str) -> &mut Cue {
        self.cues.push(Cue::new(name));
        self.cues.last_mut().expect("just pushed")
    }

    /// A short piece over everything else.
    pub fn sting(&mut self, name: &'static str) {
        self.sting = Some(name);
    }
}

/// Roar and short cry of whoever has this model.
pub fn voices(model: &str) -> (&'static str, &'static str) {
    match model {
        "water_serpent" => ("roar_serpent", "cry_serpent"),
        "stone_guardian" => ("roar_stone", "cry_stone"),
        "cave_bat" => ("roar_bat", "cry_bat"),
        "fire_wisp" => ("roar_wisp", "cry_wisp"),
        "thunder_roc" => ("roar_roc", "cry_roc"),
        "blood_mantis" => ("roar_mantis", "cry_mantis"),
        "moss_turtle" => ("roar_turtle", "cry_turtle"),
        "lotus_spirit" => ("roar_spirit", "cry_spirit"),
        "mountain_fiend" | "river_demon" => ("roar_fiend", "cry_fiend"),
        "miasma_root" => ("roar_miasma", "cry_miasma"),
        "mirror_minister" => ("roar_mirror", "cry_mirror"),
        "thunder_qilin" => ("roar_qilin", "cry_qilin"),
        "dream_eclipse" => ("roar_eclipse", "cry_eclipse"),
        _ => ("roar_ghost", "cry_ghost"),
    }
}

// ---------------------------------------------------------------------------
// Music and ambience
// ---------------------------------------------------------------------------

type Beds = &'static [(&'static str, f32)];

/// Seconds until an echo has died away, and its level: at 1 it carries 7 dB (cave) to 16 dB (open) less than the blow.
type Echo = (f32, f32);
const OPEN: Echo = (0.45, 0.2);
const COURT: Echo = (0.7, 0.5);
const HALL: Echo = (1.9, 0.6);
const CAVE: Echo = (2.8, 0.8);

/// What a location sounds like in dry weather. The palaces of the last chapter remember earlier music.
fn air(place: &str) -> (&'static str, Beds, Echo) {
    match place {
        "yuhang_inn" => ("inn", &[("crickets", 0.5), ("fire", 0.5)], COURT),
        "bamboo_slope" => ("inn", &[("wind", 1.0)], OPEN),
        "herb_garden" => ("inn", &[("crickets", 0.8), ("wind", 0.4)], OPEN),
        "moon_shoal" => ("moon", &[("river", 0.9), ("crickets", 0.6)], OPEN),
        "moon_cave" => ("moon", &[("cave", 1.0), ("river", 0.35)], CAVE),
        "moon_stair" => ("moon", &[("cave", 1.0)], CAVE),
        "harbour" => ("river", &[("harbour", 1.0)], OPEN),
        "ferry" => ("river", &[("river", 1.0)], OPEN),
        "reed_ferry" => ("river", &[("river", 0.8), ("crickets", 0.7)], OPEN),
        "river_islet" => ("river", &[("river", 1.0), ("wind", 0.4)], OPEN),
        "whirlpool" => ("river", &[("river", 1.4)], OPEN),
        "ruined_temple" => ("plague", &[("desolate", 0.8), ("fire", 1.0)], HALL),
        "plague_village" => ("plague", &[("desolate", 1.0)], COURT),
        "buddha_steps" => ("plague", &[("desolate", 0.8), ("fire", 0.8)], COURT),
        "drowned_town" => ("plague", &[("river", 0.8)], COURT),
        "miasma_pool" => ("plague", &[("marsh", 0.5), ("desolate", 0.7)], OPEN),
        "night_market" => ("market", &[("crowd", 1.0), ("fire", 0.6)], COURT),
        "mansion_gate" => ("mirror", &[("crickets", 0.7), ("wind", 0.3)], COURT),
        "mirror_gallery" | "mirror_court" => ("mirror", &[("hall", 1.0)], HALL),
        "plank_road" => ("mirror", &[("wind", 1.0), ("river", 0.4)], OPEN),
        "miao_outpost" => ("tribal", &[("wind", 0.6), ("crickets", 0.6)], OPEN),
        "drum_path" => ("tribal", &[("marsh", 1.0)], OPEN),
        "miao_stockade" => ("tribal", &[("marsh", 0.6), ("fire", 1.0)], OPEN),
        "drum_altar" | "storm_slope" => ("tribal", &[], OPEN),
        "ruined_wall" => ("dream", &[("desolate", 0.7), ("dream", 0.8)], OPEN),
        "water_palace" => ("mirror", &[("river", 0.4), ("dream", 0.8)], HALL),
        "dream_waterway" => ("dream", &[("river", 0.7), ("dream", 1.0)], HALL),
        "nuwa_altar" => ("moon", &[("hall", 0.7), ("dream", 1.0)], HALL),
        "old_palace" => ("sorrow", &[("hall", 0.7), ("fire", 0.7)], HALL),
        "final_steps" => ("title", &[("wind", 0.6), ("dream", 1.0)], OPEN),
        "final_pool" => ("dream", &[("river", 0.4), ("dream", 1.0)], CAVE),
        _ => ("", &[], OPEN),
    }
}

fn storm(stage: &Stage) -> bool {
    stage.mood.rain > 0.7
}

/// The location's own sounds under the stage's weather.
fn ambience(stage: &Stage) -> Vec<(&'static str, f32)> {
    let (_, beds, _) = air(stage.place);
    let wet = stage.mood.rain > 0.0;
    let mut beds: Vec<_> = beds
        .iter()
        .copied()
        // insects are silent in the rain, and it drowns the leaves and the fires
        .filter(|(bed, _)| !(wet && ["crickets", "wind", "fire", "rain"].contains(bed)))
        .collect();
    if storm(stage) {
        beds.push(("storm", 1.0));
    } else if wet {
        beds.push(("rain", 1.0));
    } else if stage.mood.wind > 1.2 {
        beds.push(("wind", 0.8));
    }
    beds
}

/// From the fourth chapter on the same music begins with its drums, brass and strings instead of the plucked ones.
fn fight_piece(run: &RunState) -> &'static str {
    let late = run.chapter >= 3;
    match (run.current_fight, run.boss) {
        (Some(FightRank::Boss), BossKind::DreamEclipse) => "fate",
        (Some(FightRank::Boss), _) if late => "siege",
        (Some(FightRank::Boss), _) => "boss",
        _ if late => "onslaught",
        _ => "battle",
    }
}

fn next_pieces(run: &RunState, scene: Option<&RunSceneState>) -> Vec<&'static str> {
    let mut next = Vec::new();
    for marker in scene.iter().flat_map(|s| &s.markers).filter(|m| !m.cleared) {
        next.extend_from_slice(match marker.kind {
            NodeKind::Boss if run.boss == BossKind::DreamEclipse => &["fate", "triumph"],
            NodeKind::Boss => &["boss", "triumph"],
            NodeKind::Fight | NodeKind::Elite => &["battle", "victory"],
            NodeKind::Market => &["shop"],
            _ => &[],
        });
    }
    if let Some(stage) = STAGES.get(run.chapter).and_then(|c| c.get(run.stage + 1)) {
        next.push(air(stage.place).0);
    }
    next.sort();
    next.dedup();
    next
}

fn compose(
    state: AppState,
    run: Option<&RunState>,
    scene: Option<&RunSceneState>,
    dialogue: &RunDialogue,
    fight: Fight,
) -> Scene {
    let Some(run) = run.filter(|_| state != AppState::Title) else {
        return Scene {
            piece: "title",
            next: vec!["inn"],
            ..default()
        };
    };
    if state == AppState::Ending {
        let lost = matches!(run.outcome, None | Some(RunOutcome::Defeat));
        return Scene {
            piece: if lost { "sorrow" } else { "title" },
            ..default()
        };
    }
    let stage = stage_at(run.chapter, run.stage);
    let (piece, _, echo) = air(stage.place);
    let mut now = Scene {
        piece,
        ambience: ambience(stage),
        echo,
        next: next_pieces(run, scene),
        ..default()
    };
    if state == AppState::Battle {
        match fight {
            Fight::Even | Fight::Serious => now.piece = fight_piece(run),
            Fight::Over => {}
            Fight::Lost => now.piece = "",
        }
        now.more = fight == Fight::Serious;
        if now.more {
            now.next.extend(["defeat", "sorrow"]);
        }
    } else if state == AppState::RunScene && dialogue.active {
        match dialogue.source {
            DialogueSource::Market => now.piece = "shop",
            // the lanterns for the lost, and everything the last chapter takes leave of
            DialogueSource::Story { chapter: 2 | 6, .. } => now.piece = "sorrow",
            DialogueSource::Rest => now.ambience.push(("fire", 1.0)),
            // before a guardian speaks, the music holds its breath
            _ if dialogue.boss_battle_after => now.piece = "",
            _ => {}
        }
    }
    now
}

fn score(
    state: Res<State<AppState>>,
    run: Option<Res<RunState>>,
    scene: Option<Res<RunSceneState>>,
    dialogue: Res<RunDialogue>,
    bag: Res<InventoryOpen>,
    atlas: Res<Atlas>,
    mut sound: ResMut<Sound>,
) {
    let mut now = compose(
        *state.get(),
        run.as_deref(),
        scene.as_deref(),
        &dialogue,
        sound.fight,
    );
    now.veiled = bag.0 || atlas.is_open();
    sound.scene = now;
}

/// Thunder now and then where the sky is right for it.
fn thunder(
    time: Res<Time>,
    state: Res<State<AppState>>,
    run: Option<Res<RunState>>,
    mut wait: Local<f32>,
    mut sound: ResMut<Sound>,
) {
    let there = matches!(state.get(), AppState::RunScene | AppState::Battle);
    if !run.is_some_and(|run| there && storm(stage_at(run.chapter, run.stage))) {
        *wait = 5.0;
        return;
    }
    *wait -= time.delta_secs();
    if *wait <= 0.0 {
        // not from the game's dice: sound must not change what happens
        let chance = (time.elapsed_secs() * 7.31).fract();
        *wait = 11.0 + 14.0 * chance;
        sound
            .play("thunder_far")
            .pan(chance * 1.2 - 0.6)
            .pitch(0.85 + 0.25 * (chance * 5.0).fract());
    }
}

// ---------------------------------------------------------------------------
// Pages, choices, finds
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default, PartialEq)]
struct Talk {
    open: bool,
    line: usize,
    choice: Option<usize>,
    resolved: bool,
    refused: bool,
}

fn talk(dialogue: Res<RunDialogue>, mut was: Local<Talk>, mut sound: ResMut<Sound>) {
    let now = Talk {
        open: dialogue.active,
        line: dialogue.idx,
        choice: dialogue.selected,
        resolved: dialogue.resolved,
        refused: dialogue.refusal.is_some(),
    };
    match (was.open, now.open) {
        (false, true) => {
            sound.play("talk_open");
        }
        (true, false) => {
            sound.play("panel_close").gain(0.6);
        }
        (true, true) if now.refused && !was.refused => {
            sound.play("ui_cancel");
        }
        (true, true) if now.line != was.line => {
            if now.resolved && !was.resolved {
                sound.play("choice");
            } else if dialogue.source != DialogueSource::Market || now.resolved {
                // a purchase is heard as what it costs and brings
                sound.play("page");
            }
        }
        (true, true) if now.choice != was.choice => {
            sound.play("ui_move");
        }
        _ => {}
    }
    *was = now;
}

#[derive(Clone, Copy, PartialEq)]
struct Panels {
    state: AppState,
    bag: bool,
    atlas: Option<View>,
    looking: Option<usize>,
    reading: Reading,
    title: Menu,
    reward: Option<usize>,
}

#[allow(clippy::too_many_arguments)]
fn panels(
    state: Res<State<AppState>>,
    bag: Res<InventoryOpen>,
    atlas: Res<Atlas>,
    looking: Res<Looking>,
    reading: Res<Reading>,
    title: Res<Menu>,
    reward: Res<RewardChoices>,
    mut was: Local<Option<Panels>>,
    mut sound: ResMut<Sound>,
) {
    let now = Panels {
        state: *state.get(),
        bag: bag.0,
        atlas: atlas.view,
        looking: looking.0,
        reading: *reading,
        title: *title,
        reward: reward.selected,
    };
    let Some(was) = was.replace(now).filter(|was| was.state == now.state) else {
        return;
    };
    let open = |p: &Panels| (p.bag, p.atlas.is_some());
    let chosen = |p: &Panels| (p.looking, p.reading, p.title, p.reward);
    if open(&now) != open(&was) {
        let opened = now.bag && !was.bag || now.atlas.is_some() && was.atlas.is_none();
        sound.play(if opened { "panel_open" } else { "panel_close" });
    } else if now.atlas != was.atlas || now.bag && now.reading.page != was.reading.page {
        sound.play("page");
    } else if chosen(&now) != chosen(&was) {
        sound.play("ui_move");
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Belongings {
    gold: u32,
    potions: u32,
    hp: i32,
    strength: i32,
    treasures: usize,
    hexes: usize,
}

/// What the hero gains and pays, wherever it comes from.
fn belongings(
    state: Res<State<AppState>>,
    stats: Res<PlayerStats>,
    run: Option<Res<RunState>>,
    mut was: Local<Option<Belongings>>,
    mut sound: ResMut<Sound>,
) {
    // a defeat is paid for while its screen opens; that belongs to the music
    let now = run
        .filter(|_| !matches!(state.get(), AppState::Title | AppState::Ending))
        .map(|run| Belongings {
            gold: stats.gold,
            potions: stats.potions,
            hp: stats.hp,
            strength: stats.max_hp + stats.max_mp + stats.atk + stats.def,
            treasures: run.relics.len() + run.skills.len(),
            hexes: run.hexes.len(),
        });
    let (Some(was), Some(now)) = (std::mem::replace(&mut *was, now), now) else {
        return;
    };
    if now.gold != was.gold {
        // the spoils of a fight are picked up when the enemy is gone
        let later = if *state.get() == AppState::Battle {
            1.2
        } else {
            0.0
        };
        sound.play("coin").after(later);
    }
    if *state.get() == AppState::Battle {
        return;
    }
    if now.hexes > was.hexes {
        sound.play("curse");
    } else if now.treasures > was.treasures || now.strength > was.strength {
        sound.play("bless");
    } else if (now.hp - was.hp) * 12 > stats.max_hp {
        sound.play("heal").gain(0.8);
    } else if now.potions > was.potions {
        sound.play("token");
    }
    if now.hp < was.hp {
        sound.play("hurt").gain(0.4);
    }
}

fn happenings(
    mut happenings: MessageReader<Happening>,
    scene: Option<Res<RunSceneState>>,
    mut sound: ResMut<Sound>,
) {
    let Some(scene) = scene else { return };
    for happening in happenings.read() {
        match happening {
            Happening::Touched(_) => {
                let lit = scene.touched.len().max(1) as f32;
                sound.play("token").pitch(0.94 + 0.08 * lit);
            }
            Happening::Broke(_) => {
                sound.play("failed");
            }
            Happening::Solved => {
                sound.play("solved").after(0.25);
            }
            Happening::Spotted(marker) => {
                let foe = battle::foe_person(scene.markers[*marker].content);
                sound.play("alert");
                sound.play(voices(foe.model).1).gain(0.6).after(0.35);
            }
            Happening::Opened(_) => {
                sound.play("chest");
            }
            Happening::Drank(_) => {
                sound.play("drink");
            }
            Happening::GateComes => {
                sound.play("gate").gain(0.8);
            }
            Happening::GateGives => {
                sound.play("cast_earth").pitch(0.7).gain(0.45);
            }
            // its gong is heard when stone meets stone
            Happening::GateShuts => {
                sound.play("gate").pitch(0.9);
            }
        }
    }
}

/// A run that ends well ends with the whole theme.
fn end(run: Option<Res<RunState>>, mut sound: ResMut<Sound>) {
    if run.is_none_or(|run| matches!(run.outcome, None | Some(RunOutcome::Defeat))) {
        sound.sting("defeat");
    }
}

// ---------------------------------------------------------------------------
// Steps
// ---------------------------------------------------------------------------

/// Metres above the sole's rest at which a foot counts as lifted, and as set down again.
const LIFTED: f32 = 0.07;
const DOWN: f32 = 0.045;

/// Reports the moment a lifted foot comes down.
fn lands(lifted: &mut bool, height: f32) -> bool {
    let down = *lifted && height < DOWN;
    *lifted = !down && (*lifted || height > LIFTED);
    down
}

/// How firmly a foot comes down: in a run, in a walk or a lunge, or when somebody who stands shifts their weight.
fn tread(motion: &Motion) -> f32 {
    match motion.idle {
        gait if gait.starts_with("run") => 1.0,
        gait if gait.starts_with("walk") || motion.is_busy() => 0.7,
        _ => 0.35,
    }
}

/// Everybody's steps, heard when the foot meets the ground.
fn footsteps(
    people: Query<(Entity, &Person, &Bones, &Motion, &GlobalTransform)>,
    bones: Query<&GlobalTransform>,
    run: Option<Res<RunState>>,
    cast: Option<Res<Cast>>,
    footing: Footing,
    cameras: Query<&PlaceCamera>,
    mut lifted: Local<HashMap<Entity, bool>>,
    mut sound: ResMut<Sound>,
) {
    let (Some(run), Some(cast), Some(place)) = (run, cast, footing.place()) else {
        lifted.clear();
        return;
    };
    let stage = stage_at(run.chapter, run.stage);
    let ear = cameras.iter().next().map_or(Vec3::ZERO, |c| c.target);
    let before = std::mem::take(&mut *lifted);
    for (who, person, skeleton, motion, body) in &people {
        if person.moves != "human" {
            continue;
        }
        let mut steps = Vec::new();
        for name in ["ball_l", "ball_r"] {
            let Some((foot, at)) = skeleton
                .get(name)
                .and_then(|b| Some((b, bones.get(b).ok()?.translation())))
            else {
                continue;
            };
            let mut up = before.get(&foot).copied().unwrap_or(false);
            if lands(&mut up, at.y - body.translation().y) {
                steps.push(at);
            }
            lifted.insert(foot, up);
        }
        // both feet at once are a change of pose, not a step
        let [at] = steps[..] else { continue };
        let offset = place.frame.plane(at) - place.frame.plane(ear);
        let near = 1.0 / (1.0 + (offset.length() / 6.0).powi(2));
        let gain = tread(motion) * near * if who == cast.hero() { 1.0 } else { 0.45 };
        let surface = ground::surface(stage.place, map_of(at));
        let pan = (offset.x / 9.0).clamp(-0.6, 0.6);
        sound.play(surface.step()).gain(gain).pan(pan);
        if stage.mood.rain > 0.0 && surface != Surface::Water {
            sound.play("step_water").gain(gain * 0.4).pan(pan);
        }
    }
}

// ---------------------------------------------------------------------------
// Handing over
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
mod player {
    use super::{Cue, Scene};
    use js_sys::wasm_bindgen::{JsCast, JsValue};

    /// Calls a method of `window.loveSound`. A page without it is a page without sound.
    fn call(method: &str, args: &[JsValue]) {
        let get = |of: &JsValue, key: &str| js_sys::Reflect::get(of, &key.into()).ok();
        let Some(player) = web_sys::window().and_then(|w| get(w.as_ref(), "loveSound")) else {
            return;
        };
        if let Some(method) =
            get(&player, method).and_then(|m| m.dyn_into::<js_sys::Function>().ok())
        {
            let _ = method.apply(&player, &args.iter().collect::<js_sys::Array>());
        }
    }

    pub fn cue(cue: &Cue) {
        call(
            "cue",
            &[
                cue.name.into(),
                cue.gain.into(),
                cue.pitch.into(),
                cue.pan.into(),
                cue.delay.into(),
                cue.lands.into(),
            ],
        );
    }

    pub fn sting(name: &str) {
        call("sting", &[name.into()]);
    }

    pub fn scene(scene: &Scene) {
        let beds: Vec<String> = scene
            .ambience
            .iter()
            .map(|(bed, level)| format!("{bed}={level}"))
            .collect();
        call(
            "scene",
            &[
                scene.piece.into(),
                scene.more.into(),
                beds.join(" ").into(),
                scene.echo.0.into(),
                scene.echo.1.into(),
                scene.next.join(" ").into(),
                scene.veiled.into(),
            ],
        );
    }
}

fn hand_over(mut sound: ResMut<Sound>, mut told: Local<Option<Scene>>) {
    let sound = &mut *sound;
    let cues = std::mem::take(&mut sound.cues);
    let sting = sound.sting.take();
    let changed = told.as_ref() != Some(&sound.scene);
    if changed {
        *told = Some(sound.scene.clone());
    }
    #[cfg(target_arch = "wasm32")]
    {
        if changed {
            player::scene(&sound.scene);
        }
        sting.map(player::sting);
        cues.iter().for_each(player::cue);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        sound
            .record
            .extend(cues.into_iter().chain(sting.map(Cue::new)));
        while sound.record.len() > 256 {
            sound.record.pop_front();
        }
    }
}

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sound>()
            .add_systems(OnExit(AppState::Title), |mut sound: ResMut<Sound>| {
                sound.play("splash_title");
            })
            .add_systems(
                OnTransition {
                    exited: AppState::RunScene,
                    entered: AppState::NodeMap,
                },
                |mut sound: ResMut<Sound>| {
                    sound.play("gate");
                },
            )
            // a guardian has fallen, and the hero has grown by it
            .add_systems(
                OnTransition {
                    exited: AppState::Reward,
                    entered: AppState::NodeMap,
                },
                |mut sound: ResMut<Sound>| {
                    sound.play("breakthrough");
                },
            )
            .add_systems(OnEnter(AppState::Ending), end)
            .add_systems(
                Last,
                (
                    talk, panels, belongings, happenings, footsteps, thunder, score, hand_over,
                )
                    .chain(),
            );
    }
}

#[cfg(test)]
#[path = "sound/tests.rs"]
pub(super) mod tests;
