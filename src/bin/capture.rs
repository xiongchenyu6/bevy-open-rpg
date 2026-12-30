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
//! Environment: CAPTURE_SIZE=960x540, CAPTURE_UI_AUDIT=1 checks the bounds of visible buttons,
//! CAPTURE_TOOLTIP=1 rests a pointer on the first element that has a tooltip, other words on the
//! first whose tooltip has them.
//! CAPTURE_TOUCH="118:640,420 150-190:900,300" taps and holds the ground at these frames.
//! CAPTURE_TIMES=1 prints how long the graphics card worked on each pass of a frame.

use bevy::{
    camera::RenderTarget,
    ecs::entity::EntityHashMap,
    input::touch::{TouchInput, TouchPhase},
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
        journey::BossKind,
        roguelike::{
            RunOutcome, RunState,
            book::{Page, Reading},
            graph::NodeKind,
            scene::{RunSceneState, SceneMarker, Target},
        },
        world::{
            Bones, Person, Place, PlaceCamera, map_of,
            painting::{Pointed, Scenery},
        },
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
        "stage",
        "one stage, CAPTURE_STAGE=0..40, played by the autopilot",
    ),
    (
        "rogue-audit",
        "accelerated full run; writes run-audit.txt, and every word of its story to told.txt; no frames",
    ),
    ("rogue-ch2", "a run that starts in chapter 2"),
    ("rogue-ch3", "a run that starts in chapter 3"),
    ("rogue-ch4", "a run that starts in chapter 4"),
    ("rogue-ch5", "a run that starts in chapter 5"),
    ("rogue-ch6", "a run that starts in chapter 6"),
    ("rogue-ch7", "a run that starts in chapter 7"),
    ("rogue-place-tour", "walk the revealed first location"),
    (
        "rogue-atlas",
        "the journey's scroll in chapter three, or at CAPTURE_STAGE=0..40",
    ),
    ("rogue-atlas-first", "the journey's scroll at the first inn"),
    ("rogue-atlas-middle", "the journey's scroll in chapter four"),
    ("rogue-atlas-last", "the journey's scroll at the last gate"),
    (
        "rogue-atlas-roll",
        "the scroll rolled back to an earlier chapter, then to its end",
    ),
    (
        "rogue-atlas-here",
        "from the journey to the map of the present place and back",
    ),
    (
        "rogue-inventory",
        "the bag of a young run, opened with Esc, page by page",
    ),
    (
        "rogue-polish-inventory",
        "the bag with everything there is and large numbers: marks scrolled, treasures, arts",
    ),
    ("rogue-book-hero", "the bag late in a run: the hero"),
    (
        "rogue-book-treasures",
        "the bag late in a run: twelve treasures",
    ),
    ("rogue-book-arts", "the bag late in a run: eight arts"),
    (
        "rogue-book-journal",
        "the bag late in a run: twenty decisions",
    ),
    (
        "rogue-book-first-hero",
        "the bag in the first minutes: the hero",
    ),
    (
        "rogue-book-first-treasures",
        "the bag in the first minutes: no treasure yet",
    ),
    (
        "rogue-book-first-arts",
        "the bag in the first minutes: no art yet",
    ),
    (
        "rogue-book-first-journal",
        "the bag in the first minutes: nothing decided yet",
    ),
    (
        "rogue-book",
        "the bag opens at 20, turns its pages at 50, 75, 100 and 125, closes at 150",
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
        "rogue-cost-proof",
        "a skill priced out of reach by MoonBite is refused",
    ),
    (
        "rogue-skill",
        "casts all 20 skills, or CAPTURE_SKILL=<1..20>,...; keeps only the frames of each cast, as s<skill>_<frame>.png; \
         CAPTURE_STAGE=<chapter>.<stage> fights in another location",
    ),
    (
        "rogue-foe",
        "the blows of one foe, CAPTURE_FOE=<its model in assets/people>; the hero only swings the sword. CAPTURE_SECOND_FORM=1: his first blow brings a boss to its second form",
    ),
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
    (
        "battle",
        "a whole fight; CAPTURE_FOE=<its model in assets/people>, CAPTURE_PARTY=<0..3> and CAPTURE_STAGE=<chapter>.<stage> \
         say who meets where, here and in every other battle-* preset; CAPTURE_BARE=1 leaves out the interface, CAPTURE_KEYS=1 plays with the keyboard",
    ),
    (
        "battle-menu",
        "the first turn with each command chosen in turn",
    ),
    (
        "battle-arts",
        "eight arts with little spirit, each chosen in turn",
    ),
    (
        "battle-pages",
        "all twenty arts, rolled up and on three pages",
    ),
    (
        "battle-intents",
        "brace, charge, heavy blow, strike and gathering",
    ),
    ("battle-drain", "drain, charge and heavy blow"),
    (
        "battle-special",
        "a boss announces and strikes its own blow",
    ),
    (
        "battle-break",
        "a stance one mark before breaking, broken, and the next blow",
    ),
    ("battle-great", "momentum fills up, the great art is given"),
    ("battle-ills", "poison, fire, ice and thunder on one foe"),
    ("battle-wounded", "a hero with little life left"),
    ("battle-boss", "a boss enters"),
    ("battle-change", "a boss at half its life"),
    (
        "battle-haze",
        "the root of the miasma in its second form: the haze thickens, bites and is blown thinner",
    ),
    ("battle-won", "the last blow and the victory"),
    ("battle-lost", "a defeat"),
    (
        "battle-lessons",
        "the first fight of a run with its lessons",
    ),
    ("rogue-market", "a market marker"),
    ("rogue-rest", "a rest marker with the late party"),
    ("rogue-guide", "a route contact who offers a local errand"),
    (
        "rogue-puzzle",
        "a mechanism on the road, CAPTURE_PAGE=0.. of its parts already lit",
    ),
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
    (
        "rogue-told-card",
        "a chapter's card. This and the next ones: at CAPTURE_STAGE=0..40, on CAPTURE_PAGE=0..",
    ),
    (
        "rogue-told-opening",
        "the words that open a stage; at frame 60 a companion speaks",
    ),
    ("rogue-told-story", "the story of a stage"),
    (
        "rogue-told-answer",
        "what is said to the answer CAPTURE_PAGE=0.. to that, page by page, and who comes with it",
    ),
    ("rogue-told-event", "whom or what one meets on a stage"),
    (
        "rogue-told-answered",
        "what comes of the answer CAPTURE_PAGE=0.. to that: who stays, and who goes how",
    ),
    ("rogue-told-riddle", "the clues of a mechanism"),
    (
        "rogue-told-solved",
        "the last right touch at a mechanism, or with CAPTURE_PAGE=1.. only a touch at that part",
    ),
    ("rogue-told-market", "a merchant"),
    (
        "rogue-folk",
        "everybody who stands at CAPTURE_STAGE=0..40, one picture each, CAPTURE_ZOOM=1.9 times as close as on the road",
    ),
    (
        "rogue-walk",
        "the full party walks through CAPTURE_WALK=x:y,x:y at CAPTURE_STAGE=0..40, without enemies",
    ),
    (
        "rogue-told-boss",
        "what is said before the fight with a boss",
    ),
    (
        "rogue-told-after",
        "what becomes of a boss; without CAPTURE_PAGE from the moment it begins",
    ),
    ("rogue-told-cord", "the red cord is taken along"),
    (
        "rogue-told-road",
        "the stage as one walks through it; CAPTURE_PAGE=1 at the closed way on",
    ),
    (
        "rogue-told-night",
        "a camp; at frame 40 the night is spent in the way of answer CAPTURE_PAGE",
    ),
    ("rogue-title", "the title before the first journey"),
    (
        "rogue-title-bygone",
        "the title for whoever has a journey from before the story was told anew",
    ),
    (
        "rogue-title-saved",
        "the title with a journey to go on with",
    ),
    (
        "rogue-title-sure",
        "a saved journey about to be given up for a new one",
    ),
    ("rogue-reward", "what a beaten boss leaves"),
    ("rogue-reward-relic", "three relics after a fight"),
    ("rogue-reward-mark", "three demon marks after a fight"),
    ("rogue-reward-art", "three arts after a fight"),
    ("rogue-reward-goods", "plain goods after a fight"),
    (
        "rogue-reward-taken",
        "one of each kind; the middle one is taken at frame 60",
    ),
    ("rogue-ending", "the love ending"),
    ("rogue-ending-resolve", "the ending of the lone sword"),
    ("rogue-ending-both", "the ending of love and resolve"),
    ("rogue-ending-defeat", "a lost fight"),
    (
        "rogue-polish-ending",
        "the ending of a life with everything in it; frame 40 shows all, 80 turns the page",
    ),
];

/// Presets that open their screen at frame 0 and leave it alone but for these presses.
fn presses(preset: &str) -> Option<&'static [(u32, KeyCode)]> {
    Some(match preset {
        "rogue-told-opening" => &[(60, KeyCode::Enter)],
        "rogue-told-answer" => &[
            (180, KeyCode::Enter),
            (330, KeyCode::Enter),
            (480, KeyCode::Enter),
        ],
        "rogue-told-night" => &[(40, KeyCode::Enter)],
        "rogue-title-sure" => &[(30, KeyCode::ArrowDown), (36, KeyCode::Enter)],
        "rogue-reward-taken" => &[(40, KeyCode::ArrowRight), (60, KeyCode::Enter)],
        "rogue-polish-ending" => &[(40, KeyCode::Enter), (80, KeyCode::Enter)],
        _ if ["rogue-title", "rogue-reward", "rogue-ending", "rogue-told"]
            .iter()
            .any(|screen| preset.starts_with(screen)) =>
        {
            &[]
        }
        _ => return None,
    })
}

const R: IVec2 = IVec2::new(1, 0);

const SETTLE: u32 = 24;
const RUN_AUDIT_SEED: u64 = 0x00C0_FFEE_5EED;

#[derive(Resource, Default)]
struct CaptureBattleDriver {
    in_battle: bool,
    frame: u32,
}

/// 状态取证：从正常战斗菜单施放技能并等待真实回合结算。
#[derive(Resource, Default)]
struct CaptureStatusProof {
    enabled: bool,
    step: usize,
    /// Contact proof: move to the next skill after every cast instead of
    /// waiting for a status to stick.
    advance_per_cast: bool,
    cast_confirmed: bool,
    /// Numbers of the skills to cast; frames between the casts are not kept.
    only_casts: Vec<usize>,
    since_cast: u32,
}

/// A foe strikes, the hero answers with the sword.
#[derive(Resource, Default)]
struct CaptureFoeProof {
    on: bool,
    blows: u32,
}

#[derive(Resource, Default)]
struct CaptureTacticsProof(bool);

#[derive(Resource, Default)]
struct CaptureRogue(bool);

/// What is done with the bag, and at which frame.
#[derive(Resource, Default)]
struct CaptureBook(Vec<(u32, BookStep)>);

#[derive(Clone, Copy)]
enum BookStep {
    /// Opens it or puts it away.
    Bag,
    Turn(Page),
    /// Lines of the mouse wheel.
    Wheel(f32),
}

/// Fingers on the glass, from CAPTURE_TOUCH. The script does not walk then.
#[derive(Resource, Default)]
struct CaptureTouch(Vec<Finger>);

#[derive(Clone, Copy)]
struct Finger {
    first: u32,
    last: u32,
    at: Vec2,
}

impl CaptureTouch {
    fn from_env() -> Self {
        let finger = |text: &str| {
            let (when, at) = text.split_once(':')?;
            let (first, last) = when.split_once('-').unwrap_or((when, when));
            let (x, y) = at.split_once(',')?;
            Some(Finger {
                first: first.parse().ok()?,
                last: last.parse().ok()?,
                at: Vec2::new(x.parse().ok()?, y.parse().ok()?),
            })
        };
        let text = std::env::var("CAPTURE_TOUCH").unwrap_or_default();
        Self(
            text.split_whitespace()
                .map(|t| finger(t).unwrap_or_else(|| panic!("CAPTURE_TOUCH: {t}")))
                .collect(),
        )
    }

    fn touch(app: &mut App, frame: u32) {
        let fingers = app.world().resource::<Self>().0.clone();
        for (id, finger) in (0..).zip(fingers) {
            let phase = if frame == finger.first {
                TouchPhase::Started
            } else if frame == finger.last + 1 {
                TouchPhase::Ended
            } else {
                continue;
            };
            app.world_mut().write_message(TouchInput {
                phase,
                position: finger.at,
                window: Entity::PLACEHOLDER,
                force: None,
                id,
            });
        }
    }
}

/// Everybody at the stage, in the order they are looked at.
#[derive(Resource, Default)]
struct CaptureFolk {
    all: Vec<(Entity, String)>,
    frame: usize,
}

impl CaptureFolk {
    /// Frames the camera stays with one of them; the last is kept.
    const EACH: usize = 8;

    /// Counts a frame, and names the one whose picture is to be taken in it.
    fn next(&mut self) -> Option<String> {
        self.frame += 1;
        let (_, name) = self.all.get(self.frame / Self::EACH)?;
        (self.frame % Self::EACH == Self::EACH - 1).then(|| name.clone())
    }
}

/// The largest roll of what a stage can hold.
fn everybody_at(run: &mut RunState) -> Vec<SceneMarker> {
    use love_rpg::game::{
        Rng,
        roguelike::{scene::stage_markers, stages::stage_at},
    };
    let stage = stage_at(run.chapter, run.stage);
    let rolls = (1..60).map(|seed| stage_markers(run, stage, &mut Rng(seed)));
    rolls.max_by_key(Vec::len).unwrap_or_default()
}

/// Points of the map to walk to, the next one last.
#[derive(Resource)]
struct CaptureWalk(Vec<Vec2>);

fn map_point(text: &str) -> Vec2 {
    let (x, y) = text.split_once(':').expect("CAPTURE_WALK=x:y,x:y");
    Vec2::new(x.parse().expect("x"), y.parse().expect("y"))
}

/// Sets off for the next point after a short rest at the last.
fn walk_through(
    mut walk: ResMut<CaptureWalk>,
    mut rested: Local<u32>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    scene: Option<ResMut<RunSceneState>>,
) {
    const REST: u32 = 18;
    let (Some(scenery), Some(mut scene)) = (scenery, scene) else {
        return;
    };
    let stands = scene.placed && scene.route.is_empty() && scene.velocity == Vec2::ZERO;
    *rested = if stands { *rested + 1 } else { 0 };
    if let Some(place) = places.get(&scenery.place).filter(|_| *rested > REST)
        && let Some(to) = walk.0.pop()
    {
        scene.go(place, to, None);
    }
}

/// Keeps the camera on one after the other, instead of on the hero.
fn look_at_everybody(
    mut folk: ResMut<CaptureFolk>,
    people: Query<(Entity, &Person, &Transform)>,
    mut cameras: Query<&mut PlaceCamera>,
) {
    if folk.all.is_empty() {
        let mut all: Vec<_> = people.iter().collect();
        all.sort_by(|a, b| a.2.translation.x.total_cmp(&b.2.translation.x));
        let named = all.into_iter().enumerate().map(|(i, (entity, who, at))| {
            let at = map_of(at.translation);
            (
                entity,
                format!("{i:02}-{}-{:.1},{:.1}", who.model, at.x, at.y),
            )
        });
        folk.all = named.collect();
        folk.frame = 0;
    }
    let zoom = std::env::var("CAPTURE_ZOOM").map_or(1.9, |n| n.parse().expect("CAPTURE_ZOOM"));
    let now = folk.all.get(folk.frame / CaptureFolk::EACH);
    let Some((_, _, at)) = now.and_then(|(entity, _)| people.get(*entity).ok()) else {
        return;
    };
    for mut camera in &mut cameras {
        (camera.target, camera.zoom) = (at.translation + Vec3::Y * 0.9, zoom);
        (camera.covered, camera.cut) = (0.0, true);
    }
}

/// CAPTURE_TIMES=1: the middle and the shortest time of every pass, in milliseconds.
fn print_times(app: &App) {
    use bevy::diagnostic::DiagnosticsStore;
    let mut lines = Vec::new();
    for kept in app.world().resource::<DiagnosticsStore>().iter() {
        let path = kept.path().as_str();
        let mut took: Vec<f64> = kept.values().copied().collect();
        if !path.ends_with("elapsed_gpu") || took.is_empty() {
            continue;
        }
        took.sort_by(f64::total_cmp);
        lines.push((path.to_string(), took[took.len() / 2], took[0]));
    }
    lines.sort_by(|a, b| b.1.total_cmp(&a.1));
    let all = lines
        .iter()
        .fold((0.0, 0.0), |all, line| (all.0 + line.1, all.1 + line.2));
    println!(
        "[times] {:7.3} ms, at best {:7.3}  everything",
        all.0, all.1
    );
    for (path, middle, best) in lines {
        println!("[times] {middle:7.3} ms, at best {best:7.3}  {path}");
    }
}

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

/// What the scripted player does in a fight. The last step is repeated.
#[derive(Resource)]
struct FightScript {
    steps: Vec<Step>,
    at: usize,
    /// Frames they have looked at what they chose.
    looked: u32,
}

#[derive(Clone, Copy, Debug)]
enum Step {
    /// Chooses a command and looks at it for so many frames.
    Look(usize, u32),
    Give(usize),
    /// The same with an art.
    LookAt(usize, u32),
    Cast(usize),
}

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
    if std::env::var_os("CAPTURE_BARE").is_some() {
        app.add_systems(
            PostUpdate,
            hide_interface.before(bevy::ui::UiSystems::Layout),
        );
    }
    if std::env::var_os("CAPTURE_TOOLTIP").is_some() {
        app.add_systems(
            PreUpdate,
            hover_first_tooltip.after(bevy::ui::UiSystems::Focus),
        );
    }
    let times = std::env::var_os("CAPTURE_TIMES").is_some();
    if times {
        app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    }
    app.init_resource::<CaptureTacticsProof>();
    app.init_resource::<CaptureStatusProof>();
    app.init_resource::<CaptureFolk>();
    app.init_resource::<CaptureFoeProof>();
    app.init_resource::<CaptureRogue>();
    app.init_resource::<CaptureBook>();
    app.insert_resource(CaptureTouch::from_env());
    app.init_resource::<CaptureAtlas>();
    app.init_resource::<CaptureRouteMap>();
    app.init_resource::<CaptureStoryProof>();
    app.init_resource::<CaptureCostProof>();
    app.init_resource::<CaptureNarrativeProof>();
    app.init_resource::<CaptureRunAudit>();
    app.add_systems(PreUpdate, reveal_route_map_capture);
    match preset {
        "stage" => {
            let stage = asked_stage().unwrap_or(0);
            let (chapter, left) = place_in_journey(stage);
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            begin_run(&mut app, 0xA71A_5000 ^ stage as u64, chapter, left);
            app.world_mut()
                .resource_mut::<NextState<AppState>>()
                .set(AppState::NodeMap);
        }
        "rogue-place-tour" => {
            prepare_route_map_preset(&mut app, 0);
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
        }
        "rogue" => {
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            // Deterministic-ish start (the title screen still mixes in wall
            // clock; the script is cadence-based, not frame-exact).
            app.world_mut().resource_mut::<love_rpg::game::Rng>().0 = 0x00C0_FFEE_5EED;
        }
        "rogue-audit" => {
            app.world_mut().resource_mut::<CaptureRogue>().0 = true;
            app.world_mut().resource_mut::<CaptureRunAudit>().0 = true;
            app.world_mut()
                .insert_resource(love_rpg::game::roguelike::cast::Unseen);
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
                rng.0 = 0x00C0_FFEE_5EED ^ (chapter as u64) << 8;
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
            let (chapter, stage) = asked_stage().map_or((2, 1), place_in_journey);
            open_atlas(&mut app, chapter, stage);
        }
        "rogue-atlas-first" => open_atlas(&mut app, 0, 0),
        "rogue-atlas-middle" | "rogue-atlas-roll" => open_atlas(&mut app, 3, 3),
        "rogue-atlas-last" => open_atlas(&mut app, 6, 10),
        "rogue-atlas-here" => open_atlas(&mut app, 2, 1),
        "rogue-inventory" | "rogue-polish-inventory" => {
            use love_rpg::game::roguelike::{ALL_RELICS, Relic, hex, skill};
            let full = preset == "rogue-polish-inventory";
            app.world_mut().resource_mut::<CaptureBook>().0 = if full {
                vec![
                    (46, BookStep::Bag),
                    (60, BookStep::Wheel(-40.0)),
                    (80, BookStep::Wheel(-40.0)),
                    (86, BookStep::Turn(Page::Treasures)),
                    (94, BookStep::Turn(Page::Arts)),
                ]
            } else {
                vec![
                    (46, BookStep::Bag),
                    (58, BookStep::Turn(Page::Treasures)),
                    (68, BookStep::Turn(Page::Arts)),
                    (78, BookStep::Turn(Page::Journal)),
                ]
            };
            let run = &mut open_stage(
                &mut app,
                0x00C0_FFEE_5EED,
                0,
                0,
                &[(NodeKind::Fight, "fight1", 0)],
            );
            run.relics = vec![Relic::SwordTassel, Relic::SandalCharm, Relic::PixiuPouch];
            run.hexes = vec![hex::HexMark::DemonPact, hex::HexMark::MistWalk];
            run.daoxin = 2;
            run.qingyuan = 3;
            if full {
                run.relics = ALL_RELICS.to_vec();
                run.hexes = hex::ALL_HEXES.to_vec();
                run.skills = skill::ALL_SKILLS.to_vec();
                (run.daoxin, run.qingyuan) = (38, 41);
                let mut stats = app
                    .world_mut()
                    .resource_mut::<love_rpg::game::PlayerStats>();
                (stats.hp, stats.max_hp) = (1352, 1486);
                (stats.mp, stats.max_mp) = (118, 218);
                (stats.atk, stats.def) = (127, 148);
                (stats.potions, stats.gold) = (23, 12840);
            }
        }
        "rogue-book"
        | "rogue-book-hero"
        | "rogue-book-treasures"
        | "rogue-book-arts"
        | "rogue-book-journal"
        | "rogue-book-first-hero"
        | "rogue-book-first-treasures"
        | "rogue-book-first-arts"
        | "rogue-book-first-journal" => {
            let page = match preset.rsplit('-').next() {
                Some("treasures") => Page::Treasures,
                Some("arts") => Page::Arts,
                Some("journal") => Page::Journal,
                _ => Page::Hero,
            };
            app.world_mut().resource_mut::<Reading>().page = page;
            let mut steps = vec![(20, BookStep::Bag)];
            if preset == "rogue-book" {
                steps.extend([
                    (50, BookStep::Turn(Page::Treasures)),
                    (75, BookStep::Turn(Page::Arts)),
                    (100, BookStep::Turn(Page::Journal)),
                    (125, BookStep::Turn(Page::Hero)),
                    (150, BookStep::Bag),
                ]);
            }
            app.world_mut().resource_mut::<CaptureBook>().0 = steps;
            if preset.contains("first") {
                open_stage(&mut app, 0xB00C, 0, 0, &[]).play_seconds = 140.0;
            } else {
                live_long(&mut app);
            }
        }
        "rogue-boss" => {
            use love_rpg::game::roguelike::{RunChapterVow, skill::SkillId};
            let run = &mut open_stage(&mut app, 0xB055_F16D, 0, 4, &[(NodeKind::Boss, "boss", 0)]);
            run.record_chapter_vow(0, RunChapterVow::Heart);
            run.skills = vec![
                SkillId::CinderMeteor,
                SkillId::FrostLance,
                SkillId::SoulLantern,
                SkillId::ThornCage,
            ];
            // about what a chapter gives, so the fight reaches the second phase
            let mut stats = app
                .world_mut()
                .resource_mut::<love_rpg::game::PlayerStats>();
            stats.atk += 8;
            stats.def += 4;
            stats.max_hp += 80;
            stats.hp = stats.max_hp;
            stats.potions = 6;
        }
        "rogue-tactics" => {
            use love_rpg::game::roguelike::{FightRank, RunBattleMods, RunState};
            let mut run = {
                let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
                rng.0 = 0x7AC71C5;
                RunState::new(&mut rng)
            };
            run.card_shown = true;
            let rank = FightRank::Boss;
            run.current_fight = Some(rank);
            app.world_mut().insert_resource(run);
            app.world_mut().insert_resource(RunBattleMods {
                hp_mul: 3.0,
                atk_mul: 0.8,
                rank,
            });
            app.world_mut().insert_resource(PendingEncounter {
                zone: EncounterZone::Village,
                kind: EncounterKind::Boss(BossKind::MountainFiend),
                foe: 0,
                opening: default(),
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
            let wanted = std::env::var("CAPTURE_SKILL").unwrap_or_default();
            let mut order: Vec<usize> = wanted.split(',').filter_map(|n| n.parse().ok()).collect();
            if order.is_empty() {
                order = (1..=love_rpg::game::roguelike::skill::SKILL_COUNT).collect();
            }
            let skills = order
                .iter()
                .map(|n| love_rpg::game::roguelike::skill::ALL_SKILLS[n - 1])
                .collect();
            let mut proof = app.world_mut().resource_mut::<CaptureStatusProof>();
            proof.enabled = true;
            proof.advance_per_cast = true;
            proof.only_casts = order;
            prepare_skill_battle(&mut app, skills, 0xB055_F16D);
        }
        "rogue-foe" => {
            use love_rpg::game::{PlayerStats, roguelike::RunBattleMods};
            prepare_skill_battle(&mut app, vec![], 0xF0E);
            app.world_mut().resource_mut::<RunBattleMods>().atk_mul = 1.0;
            let mut stats = app.world_mut().resource_mut::<PlayerStats>();
            (stats.max_hp, stats.hp) = (200, 200);
            if std::env::var_os("CAPTURE_SECOND_FORM").is_some() {
                (stats.max_hp, stats.hp, stats.atk) = (999, 999, 30_000);
            }
            app.world_mut().resource_mut::<CaptureFoeProof>().on = true;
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
        _ if preset.starts_with("battle") => prepare_fight(&mut app, preset),
        "rogue-market" => {
            open_stage(
                &mut app,
                0x00C0_FFEE_5EED,
                0,
                0,
                &[(NodeKind::Market, "market", 0)],
            );
        }
        "rogue-rest" => {
            open_stage(&mut app, 0xCAFE_F1E0, 5, 0, &[(NodeKind::Rest, "rest", 0)]);
            let mut stats = app
                .world_mut()
                .resource_mut::<love_rpg::game::PlayerStats>();
            stats.hp = (stats.max_hp - 30).max(1);
            stats.mp = (stats.max_mp - 12).max(0);
        }
        "rogue-folk" => {
            use love_rpg::game::world::WorldSet;

            let (chapter, stage) = place_in_journey(asked_stage().unwrap_or(0));
            let mut run = open_stage(&mut app, 0x701D, chapter, stage, &[]);
            run.boss = run.chapter_def().bosses[0];
            let everything = everybody_at(&mut run);
            app.world_mut().resource_mut::<RunSceneState>().markers = everything;
            app.add_systems(
                Update,
                look_at_everybody
                    .after(WorldSet::Act)
                    .before(WorldSet::Show),
            );
        }
        "rogue-walk" => {
            let (chapter, stage) = place_in_journey(asked_stage().unwrap_or(0));
            let mut run = open_stage(&mut app, 0x701D, chapter, stage, &[]);
            let mut everybody = everybody_at(&mut run);
            everybody
                .retain(|m| !matches!(m.kind, NodeKind::Fight | NodeKind::Elite | NodeKind::Boss));
            app.world_mut().resource_mut::<RunSceneState>().markers = everybody;
            let stops = std::env::var("CAPTURE_WALK").unwrap_or_default();
            app.insert_resource(CaptureWalk(stops.split(',').rev().map(map_point).collect()));
            app.add_systems(
                Update,
                walk_through.before(love_rpg::game::world::WorldSet::Act),
            );
        }
        "rogue-guide" => {
            open_stage(
                &mut app,
                0x51_6EED,
                1,
                1,
                &[(NodeKind::Guide, "guide", 0), (NodeKind::Event, "event", 2)],
            );
        }
        "rogue-puzzle" => {
            open_stage(
                &mut app,
                0x00C0_FFEE_5EED,
                0,
                2,
                &[(NodeKind::Puzzle, "puzzle1", 0)],
            );
            let mut scene = app.world_mut().resource_mut::<RunSceneState>();
            scene.touched = (0..asked_page()).collect();
            scene.markers[0].content = usize::from(asked_page() > 0);
        }
        "rogue-side-fox" | "rogue-side-funds" | "rogue-side-qin" | "rogue-story-reward" => {
            use love_rpg::game::roguelike::{RunState, content, event::RunDialogue};
            let chapter = match preset {
                "rogue-side-fox" | "rogue-side-funds" => 2,
                "rogue-side-qin" => 6,
                _ => 1,
            };
            prepare_story_proof_preset(&mut app, chapter, 0, 0);
            {
                let mut run = app.world_mut().resource_mut::<RunState>();
                // only the choice shown here is to be counted
                run.narrative_log.clear();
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
            app.world_mut()
                .resource_scope(|world, mut d: Mut<RunDialogue>| {
                    let run = world.resource::<RunState>();
                    match preset {
                        "rogue-side-fox" => d.open_event(content::EV_FOX2_COLD, run),
                        "rogue-side-funds" => d.open_event(content::EV_QIN1, run),
                        "rogue-side-qin" => d.open_event(content::EV_QIN2, run),
                        _ => d.open_story(1, 0),
                    }
                    d.idx = d.pages.len() - 1;
                });
            app.world_mut().insert_resource(CaptureNarrativeProof {
                enabled: true,
                recover_funds: preset == "rogue-side-funds",
                journal: preset == "rogue-side-fox",
            });
        }
        "rogue-story-opening" => {
            prepare_story_proof_preset(&mut app, 0, 0, 0);
        }
        "rogue-story-south" => {
            prepare_story_proof_preset(&mut app, 5, 2, 1);
        }
        "rogue-story-final" => {
            prepare_story_proof_preset(&mut app, 6, 9, 6);
        }
        _ if presses(preset).is_some() => {}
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
                foe: love_rpg::game::battle::roll_foe(
                    EncounterZone::FinalSanctum,
                    None,
                    &mut love_rpg::game::Rng(1),
                ),
                opening: default(),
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
    ));

    // Warm-up: let the scene spawn and the font load before capturing.
    for _ in 0..SETTLE {
        clear_intent(&mut app);
        app.update();
    }
    // nobody can fight before the location is there
    if *app.world().resource::<State<AppState>>().get() == AppState::Battle {
        let begun = std::time::Instant::now();
        let scenery = |app: &App| {
            let scenery = app.world().get_resource::<Scenery>();
            scenery.map_or((String::new(), false), |s| (s.name.clone(), s.ready))
        };
        while let (name, false) = scenery(&app) {
            assert!(
                begun.elapsed().as_secs() < 60,
                "assets/places/{name} does not load"
            );
            std::thread::sleep(Duration::from_millis(5));
            clear_intent(&mut app);
            app.update();
        }
        // these show how a fight begins
        let settle = if preset.starts_with("battle") {
            0
        } else {
            SETTLE
        };
        for _ in 0..settle {
            clear_intent(&mut app);
            app.update();
        }
    }

    if preset == "rogue-folk" {
        let begun = std::time::Instant::now();
        let mut people = app.world_mut().query::<(&Person, Has<Bones>)>();
        let mut calm = 0;
        // skins come after bodies
        while calm < 40 {
            assert!(begun.elapsed().as_secs() < 120, "nobody comes");
            std::thread::sleep(Duration::from_millis(10));
            app.update();
            let mut all = people.iter(app.world()).peekable();
            let here = all.peek().is_some() && all.all(|(_, dressed)| dressed);
            calm = if here { calm + 1 } else { 0 };
        }
        app.world_mut().resource_mut::<CaptureFolk>().frame = 0;
    }

    if app.world().resource::<CaptureRunAudit>().0 {
        run_full_audit(&mut app, frames, &out, &handle);
        return;
    }
    let presses = presses(preset);
    if presses.is_some() {
        open_screen(&mut app, preset);
        app.world_mut().resource_mut::<CaptureRogue>().0 = false;
    }

    let mut tactics_trace = String::from(
        "frame,enemy_hp,player_hp,pressure,limit,breaks,counters,heavy,charge,brace,riposte,exposed\n",
    );
    let mut tactics_previous = String::new();
    let mut ui_checks = 0;
    let mut button_places = EntityHashMap::default();
    let audit_ui = std::env::var_os("CAPTURE_UI_AUDIT").is_some();
    for f in 0..frames {
        set_intent(&mut app, f);
        CaptureTouch::touch(&mut app, f);
        for (_, key) in presses.unwrap_or(&[]).iter().filter(|(at, _)| *at == f) {
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.confirm = *key == KeyCode::Enter;
            intent.down = *key == KeyCode::ArrowDown;
            intent.right = *key == KeyCode::ArrowRight;
        }
        if preset == "rogue-polish-skills" {
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.clear();
            intent.down = f <= 1 || (20..=25).contains(&f) || (43..=56).contains(&f);
            intent.confirm = f == 2 || f == 75;
        }
        if preset == "rogue-atlas-roll" && (f == 60 || f == 100) {
            turn_wheel(&mut app, if f == 60 { 60.0 } else { -60.0 });
        }
        if preset == "rogue-atlas-here" {
            // the first thing here is settled already, and every find has been made
            if f == 20 {
                let mut scene = app.world_mut().resource_mut::<RunSceneState>();
                for (i, marker) in scene.markers.iter_mut().enumerate() {
                    marker.cleared |= i == 0 || marker.kind.optional();
                }
            }
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.confirm = f == 60;
            intent.down = matches!(f, 90 | 96);
            // back to the journey, and out of the atlas
            intent.cancel = matches!(f, 130 | 170);
        }
        let folk = app.world_mut().resource_mut::<CaptureFolk>().next();
        let mut proof = app.world_mut().resource_mut::<CaptureStatusProof>();
        let path = if preset == "rogue-folk" {
            folk.map(|name| format!("{out}/{name}.png"))
        } else if proof.only_casts.is_empty() {
            Some(format!("{out}/frame{f:05}.png"))
        } else {
            // two seconds from the frame of the command
            let n = proof.since_cast;
            proof.since_cast = if proof.cast_confirmed { n + 1 } else { 0 };
            let skill = proof.only_casts.get(proof.step);
            skill
                .filter(|_| proof.cast_confirmed && n < 60)
                .map(|skill| format!("{out}/s{skill:02}_{n:03}.png"))
        };
        if let Some(path) = path {
            app.world_mut()
                .spawn(Screenshot::image(handle.clone()))
                .observe(save_to_disk(path));
        }
        app.update();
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
                Entity,
                &ComputedNode,
                &UiGlobalTransform,
                &InheritedVisibility,
            ), With<Button>>();
            let mut places = EntityHashMap::default();
            for (button, node, transform, visible) in buttons.iter(app.world()) {
                let (scale, _, centre) = transform.to_scale_angle_translation();
                let size = node.size() * scale.abs();
                if !visible.get() || size.min_element() <= 0.0 {
                    continue;
                }
                let place = Rect::from_center_size(centre, size);
                places.insert(button, place);
                // one that still moves may come from beyond the screen
                if button_places.get(&button) != Some(&place) {
                    continue;
                }
                let screen = Rect::from_corners(Vec2::ZERO, capture_size.as_vec2()).inflate(1.0);
                assert!(
                    screen.contains(place.min) && screen.contains(place.max),
                    "visible button outside viewport at frame {f}: {place:?}"
                );
                ui_checks += 1;
            }
            button_places = places;
        }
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
                assert!(run.has_settled(NarrativeKind::Event(content::EV_FOX2_COLD)));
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

    // the last pictures are still on their way back from the graphics card
    let begun = std::time::Instant::now();
    while begun.elapsed().as_secs() < 60 {
        clear_intent(&mut app);
        app.update();
        let mut waiting = app.world_mut().query::<&Screenshot>();
        if waiting.iter(app.world()).next().is_none() {
            break;
        }
    }

    if times {
        print_times(&app);
    }
    println!("[capture] wrote {frames} frames to {out}");
}

/// A run that stands at a stage, with the story up to there settled.
fn begin_run(app: &mut App, seed: u64, chapter: usize, stage: usize) {
    use love_rpg::game::roguelike::JOURNEY_MARKER_PLANS;
    let mut run = {
        let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
        rng.0 = seed;
        RunState::new(&mut rng)
    };
    run.chapter = chapter;
    run.stage = stage;
    if (chapter, stage) != (0, 0) {
        settle_first_meeting(&mut run);
    }
    let before = JOURNEY_MARKER_PLANS[chapter][..stage].iter();
    let before = before
        .filter(|plan| plan.contains(&NodeKind::Story))
        .count();
    run.seen_story_scenes = (0..before).map(|roll| (chapter, roll)).collect();
    // the fox and the zither player are met three times and twice
    let past = |there: (usize, usize)| u8::from((chapter, stage) > there);
    run.fox_stage = past((0, 1)) + past((2, 0)) + past((6, 1));
    run.qin_stage = past((2, 1)) + past((6, 2));
    run.fox_kind = i8::from(run.fox_stage > 0);
    run.qin_kind = i8::from(run.qin_stage > 0);
    run.card_shown = true;
    run.accept_journey_task();
    app.world_mut().insert_resource(run);
}

/// The stage of the journey that the environment asks for.
fn asked_stage() -> Option<usize> {
    std::env::var("CAPTURE_STAGE").ok()?.parse().ok()
}

/// Chapter and stage of the `n`th stage of the journey.
fn place_in_journey(n: usize) -> (usize, usize) {
    let mut left = n;
    for (chapter, def) in love_rpg::game::roguelike::CHAPTERS.iter().enumerate() {
        if left < def.depth {
            return (chapter, left);
        }
        left -= def.depth;
    }
    panic!("the journey has no stage {n}")
}

/// Turns the mouse wheel by this many notches; towards the player is negative.
fn turn_wheel(app: &mut App, notches: f32) {
    use bevy::input::{mouse, touch::TouchPhase};
    app.world_mut().write_message(mouse::MouseWheel {
        unit: mouse::MouseScrollUnit::Line,
        x: 0.0,
        y: notches,
        window: Entity::PLACEHOLDER,
        phase: TouchPhase::Moved,
    });
}

/// A stage of the journey with every chapter before it settled.
fn open_atlas(app: &mut App, chapter: usize, stage: usize) {
    app.world_mut().resource_mut::<CaptureRogue>().0 = true;
    app.world_mut().resource_mut::<CaptureAtlas>().0 = true;
    begin_run(app, 0xA71A_55EE, chapter, stage);
    app.world_mut().resource_mut::<RunState>().chapter_seals = (0..chapter).collect();
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::NodeMap);
}

/// Opens a stage that holds exactly these markers, past its intro.
fn open_stage<'a>(
    app: &'a mut App,
    seed: u64,
    chapter: usize,
    stage: usize,
    markers: &[(NodeKind, &str, usize)],
) -> Mut<'a, RunState> {
    app.world_mut().resource_mut::<CaptureRogue>().0 = true;
    begin_run(app, seed, chapter, stage);
    let map = app.world().resource::<RunState>().journey_map();
    let markers = markers
        .iter()
        .map(|(kind, spot, content)| SceneMarker::new(*kind, spot, *content))
        .collect();
    let mut scene = RunSceneState::new(map, markers);
    scene.intro_shown = true;
    app.world_mut().insert_resource(scene);
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::RunScene);
    app.world_mut().resource_mut::<RunState>()
}

/// Walks a stage up to the first word of what is told there, and turns to the page that is asked for.
fn open_told(app: &mut App, what: &str) {
    use love_rpg::game::{
        Rng,
        roguelike::{event::RunDialogue, scene::stage_markers, stages::stage_at},
    };
    let (kind, usual) = match what {
        "card" | "opening" => (NodeKind::Guide, 5),
        "event" | "answered" => (NodeKind::Event, 26),
        "answer" => (NodeKind::Story, 0),
        "riddle" | "solved" => (NodeKind::Puzzle, 33),
        "market" => (NodeKind::Market, 0),
        "boss" | "after" => (NodeKind::Boss, 4),
        "cord" => (NodeKind::Elite, 37),
        "night" => (NodeKind::Rest, 25),
        _ => (NodeKind::Story, 3),
    };
    let (chapter, stage) = place_in_journey(asked_stage().unwrap_or(usual));
    let mut run = open_stage(app, 0x701D, chapter, stage, &[]);
    run.card_shown = what != "card";
    run.boss = run.chapter_def().bosses[0];
    let mut markers = stage_markers(&mut run, stage_at(chapter, stage), &mut Rng(7));
    if !matches!(what, "card" | "opening" | "road") {
        markers.retain(|marker| marker.kind == kind);
    }
    for marker in &mut markers {
        marker.cleared = matches!(what, "after" | "cord");
    }
    let mut scene = app.world_mut().resource_mut::<RunSceneState>();
    scene.intro_shown = !matches!(what, "card" | "opening");
    scene.markers = markers;
    if what == "road" {
        for _ in 0..200 {
            app.update();
        }
        if asked_page() == 1 {
            let mut scene = app.world_mut().resource_mut::<RunSceneState>();
            scene.at = scene.exit.map(|(at, _)| at);
        }
        return;
    }
    let begun = std::time::Instant::now();
    for f in 0.. {
        if app.world().resource::<RunDialogue>().active {
            break;
        }
        assert!(begun.elapsed().as_secs() < 120, "nothing is told there");
        clear_intent(app);
        walk_on(app);
        // whoever only stands there does not answer first
        app.world_mut()
            .resource_mut::<RunSceneState>()
            .bystanders
            .clear();
        app.world_mut().resource_mut::<Intent>().confirm = f % 18 == 12;
        app.update();
    }
    clear_intent(app);
    if what == "solved" {
        return solve(app);
    }
    if matches!(what, "after" | "cord") {
        stand_before(app, 0);
        app.world_mut().resource_mut::<RunDialogue>().shot = None;
    }
    if matches!(what, "card" | "opening" | "after" | "cord") {
        // the curtain with the stage's name goes, and the companions catch up
        let filmed = what == "after" && std::env::var_os("CAPTURE_PAGE").is_none();
        for _ in 0..if filmed { 45 } else { 240 } {
            app.update();
        }
    }
    let page = asked_page();
    let mut dialogue = app.world_mut().resource_mut::<RunDialogue>();
    if matches!(what, "answered" | "answer") {
        (dialogue.idx, dialogue.selected) = (dialogue.pages.len() - 1, Some(page));
        for f in 0.. {
            let dialogue = app.world().resource::<RunDialogue>();
            if !dialogue.active || what == "answer" && dialogue.resolved {
                break;
            }
            app.world_mut().resource_mut::<Intent>().confirm = f % 18 == 12;
            app.update();
        }
        return clear_intent(app);
    }
    if what == "night" {
        (dialogue.idx, dialogue.selected) = (dialogue.pages.len() - 1, Some(page));
        return;
    }
    dialogue.idx = page.min(dialogue.pages.len() - 1);
}

/// Touches the parts of the mechanism in their order, or only the one that is asked for. Its clues have just been read.
fn solve(app: &mut App) {
    use love_rpg::game::roguelike::{event::RunDialogue, puzzle};
    app.world_mut().resource_mut::<RunDialogue>().active = false;
    let answer = puzzle::riddle(app.world().resource::<RunSceneState>().map).answer;
    let parts = asked_page()
        .checked_sub(1)
        .map_or(answer.to_vec(), |part| vec![part]);
    for part in parts {
        // the companions catch up
        for f in 0..120 {
            let mut scene = app.world_mut().resource_mut::<RunSceneState>();
            scene.at = Some(scene.parts[part]);
            app.world_mut().resource_mut::<Intent>().confirm = f == 119;
            app.update();
            clear_intent(app);
        }
    }
}

fn asked_page() -> usize {
    std::env::var("CAPTURE_PAGE").map_or(0, |n| n.parse().expect("a page"))
}

/// Puts the hero where the fight for this marker begins.
fn stand_before(app: &mut App, marker: usize) {
    app.world_mut()
        .resource_scope(|world, mut scene: Mut<RunSceneState>| {
            let places = world.resource::<Assets<Place>>();
            let place = places.get(&world.resource::<Scenery>().place);
            let ground = &place.expect("the place is there").ground;
            let foe = &scene.markers[marker];
            let near = foe.at + Vec2::from_angle(foe.facing) * 2.0;
            let at = ground.nearest_open(near, 0.35).unwrap_or(near);
            (scene.at, scene.facing) = (Some(at), (foe.at - at).to_angle());
        });
}

/// Brings a title, a reward or an ending to its first frame, by the way a player gets there.
fn open_screen(app: &mut App, preset: &str) {
    use love_rpg::game::{
        PlayerStats,
        roguelike::{
            CHAPTERS, Relic,
            hex::HexMark,
            reward::{RewardChoices, RewardOption as Offer},
            skill::SkillId,
            title::{Menu, Stand},
        },
    };
    if let Some(what) = preset.strip_prefix("rogue-told-") {
        return open_told(app, what);
    }
    if preset.starts_with("rogue-title") {
        if preset == "rogue-title-bygone" {
            app.world_mut().resource_mut::<Menu>().bygone = true;
        } else if preset != "rogue-title" {
            begin_run(app, 0x717E, 5, 2);
            let run = app.world_mut().remove_resource::<RunState>().unwrap();
            app.world_mut().resource_mut::<Menu>().saved = Some(Stand::of(&run));
        }
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::Title);
        return;
    }
    let ending = preset.contains("ending");
    if ending {
        open_stage(
            app,
            0xE4D,
            6,
            CHAPTERS[6].depth - 1,
            &[(NodeKind::Boss, "boss", 0)],
        );
    } else if preset == "rogue-reward" {
        open_stage(app, 0xB055_F16D, 0, 4, &[(NodeKind::Boss, "boss", 0)]);
    } else {
        open_stage(app, 0xF16D, 3, 1, &[(NodeKind::Fight, "fight1", 0)]);
    }
    let mut stats = app.world_mut().resource_mut::<PlayerStats>();
    stats.max_hp = 128;
    stats.gold = 236;
    if preset == "rogue-ending-defeat" {
        (stats.hp, stats.def, stats.atk) = (1, 0, 1);
        live(app, false);
        play_until(app, AppState::Ending);
        return;
    }
    (stats.hp, stats.atk) = (87, 9999);
    if ending {
        live(app, preset == "rogue-polish-ending");
        let mut run = app.world_mut().resource_mut::<RunState>();
        (run.daoxin, run.qingyuan) = match preset {
            "rogue-ending-resolve" => (34, 14),
            "rogue-ending-both" => (25, 27),
            _ => (13, 36),
        };
        play_until(app, AppState::Ending);
        clear_intent(app);
        return;
    }
    play_until(app, AppState::Reward);
    let offers = match preset {
        "rogue-reward-relic" => vec![
            Offer::Relic(Relic::YinYangMirror),
            Offer::Relic(Relic::SandalCharm),
            Offer::Relic(Relic::HeavenScroll),
        ],
        "rogue-reward-mark" => vec![
            Offer::Hex(HexMark::LoneStar),
            Offer::Hex(HexMark::GreedSpring),
            Offer::Hex(HexMark::StoneHeart),
        ],
        "rogue-reward-art" => vec![
            Offer::Skill(SkillId::CinderMeteor),
            Offer::Skill(SkillId::ThornCage),
            Offer::Skill(SkillId::SoulLantern),
        ],
        "rogue-reward-goods" => vec![Offer::HealHalf, Offer::MaxHp(12), Offer::Gold(45)],
        "rogue-reward-taken" => vec![
            Offer::Relic(Relic::KunlunMirror),
            Offer::Hex(HexMark::BloodRage),
            Offer::Skill(SkillId::ThunderPrison),
        ],
        _ => vec![],
    };
    if !offers.is_empty() {
        app.world_mut().resource_mut::<RewardChoices>().options = offers;
    }
    clear_intent(app);
}

/// A life to look back on; `full` leaves nothing out.
fn live(app: &mut App, full: bool) {
    use love_rpg::game::{PlayerStats, Rng, roguelike::event::settle_story};
    app.world_mut().resource_scope(|_, mut run: Mut<RunState>| {
        run.play_seconds = 5040.0;
        run.fights_won = 23;
        run.route_contacts_helped = 9;
        run.route_puzzles_solved = 6;
        for chapter in 1..7 {
            let mut stats = PlayerStats {
                gold: 999,
                potions: 9,
                ..default()
            };
            settle_story(
                chapter,
                0,
                usize::from(chapter % 2 == 0),
                &mut stats,
                &mut run,
                &mut Rng(chapter as u64 + 1),
            );
        }
        run.fox_stage = 3;
        run.fox_kind = 2;
        if full {
            run.qin_stage = 2;
            run.play_seconds = 12.7 * 3600.0;
            run.fights_won = 128;
            run.falls = 3;
            run.route_contacts_helped = 34;
            run.route_puzzles_solved = 12;
        }
    });
}

/// Walks, fights and takes until the game arrives there.
fn play_until(app: &mut App, there: AppState) {
    for f in 0..4000 {
        let state = *app.world().resource::<State<AppState>>().get();
        if state == there {
            return;
        }
        clear_intent(app);
        let ready = match state {
            AppState::RunScene => {
                walk_on(app);
                f % 18 == 12
            }
            AppState::Battle => {
                app.world()
                    .resource::<love_rpg::game::battle::BattleAutomationView>()
                    .menu_open
            }
            _ => f % 10 == 0,
        };
        app.world_mut().resource_mut::<Intent>().confirm = ready;
        app.update();
    }
    panic!("never got to {there:?}");
}

/// Whoever stands by the way and has not been asked yet.
fn guide(scene: &RunSceneState, curious: bool) -> Option<(Vec2, Option<Target>)> {
    let mut markers = scene.markers.iter();
    let waits = |m: &SceneMarker| curious && m.kind == NodeKind::Guide && !m.cleared;
    let target = Target::Marker(markers.position(waits)?);
    Some((scene.position_of(target), Some(target)))
}

/// Sends the hero to the nearest thing left to do, by the same walking a click starts. Right after a
/// fight that a preset has set up there is no scene to walk in yet.
fn walk_on(app: &mut App) {
    if !app.world().resource::<CaptureTouch>().0.is_empty() {
        return;
    }
    // the whole journey is walked by somebody who asks everybody on the way
    let curious = app.world().resource::<CaptureRunAudit>().0;
    app.world_mut()
        .try_resource_scope(|world, mut scene: Mut<RunSceneState>| {
            let Some(place) = world
                .get_resource::<Scenery>()
                .and_then(|s| world.resource::<Assets<Place>>().get(&s.place))
            else {
                return;
            };
            if scene.placed
                && scene.route.is_empty()
                && let Some((to, errand)) = guide(&scene, curious).or_else(|| scene.next_goal())
                && scene.go(place, to, errand)
            {
                let at = place.stand(to);
                world.write_message(Pointed(at));
            }
        });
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
    if let Some(at) = wanted_stage() {
        (run.chapter, run.stage) = at;
    }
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
    let (kind, foe) = wanted_foe("stone_guardian");
    app.world_mut().insert_resource(PendingEncounter {
        zone: EncounterZone::Bamboo,
        kind,
        foe,
        opening: default(),
    });
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Battle);
}

/// Everything there is to know about a fight that a preset shows.
struct Fight {
    foe: &'static str,
    party: usize,
    hp: (i32, i32),
    mp: (i32, i32),
    /// The foe's life and strength, as multiples of its own.
    life: f32,
    force: f32,
    /// His first blow is this strong, whatever he can do otherwise.
    first: Option<i32>,
    /// Numbers of the arts he knows.
    arts: Vec<usize>,
    steps: Vec<Step>,
}

fn fight_of(preset: &str) -> Fight {
    use Step::{Cast, Give, Look, LookAt};
    let plain = Fight {
        foe: "stone_guardian",
        party: 1,
        hp: (96, 120),
        mp: (30, 40),
        life: 3.0,
        force: 0.8,
        first: None,
        arts: vec![1, 2, 3, 6],
        steps: vec![Look(0, 40), Give(0)],
    };
    match preset {
        "battle" => Fight {
            party: 3,
            steps: vec![
                Look(0, 40),
                Give(0),
                Look(1, 20),
                Give(1),
                LookAt(1, 20),
                Cast(1),
                Look(3, 20),
                Give(3),
                Give(4),
                Give(0),
            ],
            ..plain
        },
        "battle-menu" => Fight {
            steps: (0..6).map(|i| Look(i, 24)).collect(),
            ..plain
        },
        "battle-arts" => Fight {
            mp: (12, 40),
            arts: vec![1, 2, 3, 4, 5, 6, 9, 10],
            steps: (0..8).map(|i| LookAt(i, 24)).collect(),
            ..plain
        },
        "battle-pages" => Fight {
            arts: (1..=20).collect(),
            steps: vec![Look(2, 24), LookAt(0, 40), LookAt(7, 40), LookAt(14, 40)],
            ..plain
        },
        "battle-intents" => Fight {
            steps: vec![Look(0, 30), Give(1)],
            ..plain
        },
        "battle-drain" => Fight {
            foe: "lotus_spirit",
            steps: vec![Look(0, 30), Give(1)],
            ..plain
        },
        "battle-special" => Fight {
            foe: "mountain_fiend",
            steps: vec![Look(0, 30), Give(1)],
            ..plain
        },
        "battle-break" => Fight {
            foe: "blood_mantis",
            steps: vec![
                Give(0),
                Give(0),
                Give(0),
                Give(0),
                Give(0),
                Look(0, 45),
                Give(0),
                Look(0, 45),
                Give(0),
            ],
            ..plain
        },
        "battle-great" => Fight {
            steps: vec![Give(0), Give(0), Give(0), Look(3, 45), Give(3), Look(0, 60)],
            ..plain
        },
        "battle-ills" => Fight {
            mp: (900, 900),
            life: 40.0,
            arts: vec![8, 2, 3, 13],
            steps: vec![
                Cast(0),
                Cast(1),
                Cast(2),
                Cast(2),
                Cast(2),
                Cast(3),
                Cast(3),
                Cast(3),
            ],
            ..plain
        },
        "battle-wounded" => Fight {
            hp: (22, 120),
            ..plain
        },
        "battle-boss" => Fight {
            foe: "mountain_fiend",
            steps: vec![Look(0, 200)],
            ..plain
        },
        "battle-change" => Fight {
            foe: "mountain_fiend",
            life: 0.6,
            ..plain
        },
        "battle-haze" => Fight {
            foe: "miasma_root",
            hp: (150, 160),
            mp: (60, 60),
            life: 1.0,
            force: 1.0,
            first: Some(300),
            arts: vec![1, 2, 14, 9],
            steps: vec![
                Give(0),
                Look(0, 40),
                Give(1),
                LookAt(2, 45),
                Cast(2),
                Look(1, 40),
                Give(1),
            ],
            ..plain
        },
        "battle-won" => Fight {
            life: 0.01,
            steps: vec![Look(0, 20), Give(0)],
            ..plain
        },
        "battle-lost" => Fight {
            hp: (3, 120),
            foe: "blood_mantis",
            steps: vec![Look(0, 20), Give(0)],
            ..plain
        },
        "battle-lessons" => Fight {
            party: 0,
            steps: vec![
                Look(0, 45),
                Give(0),
                Look(1, 45),
                Give(1),
                Look(0, 45),
                Give(0),
            ],
            ..plain
        },
        _ => panic!("{preset} has no fight"),
    }
}

/// What the hero can do with a sword in these fights.
const ATTACK: i32 = 20;

fn prepare_fight(app: &mut App, preset: &str) {
    use love_rpg::game::{
        battle::BattleLesson,
        roguelike::{FightRank, RunBattleMods, skill::ALL_SKILLS},
    };
    let fight = fight_of(preset);
    let wanted = |name: &str| std::env::var(name).ok();
    let (kind, foe) = wanted_foe(fight.foe);
    let party = wanted("CAPTURE_PARTY").map_or(fight.party, |n| n.parse().expect("0 to 3"));
    // the companions join one after the other
    let (chapter, stage) = wanted_stage().unwrap_or([(0, 0), (0, 1), (3, 0), (5, 1)][party]);
    let mut run = {
        let mut rng = app.world_mut().resource_mut::<love_rpg::game::Rng>();
        rng.0 = 0xF1_6417;
        RunState::new(&mut rng)
    };
    (run.chapter, run.stage) = (chapter, stage);
    if party > 0 {
        settle_first_meeting(&mut run);
    }
    assert_eq!(
        run.party_companions().len(),
        party,
        "chapter {} has another party",
        chapter + 1
    );
    run.card_shown = true;
    run.skills = fight.arts.iter().map(|n| ALL_SKILLS[n - 1]).collect();
    if preset != "battle-lessons" {
        run.fights_won = 3;
        run.battle_lessons_seen = vec![
            BattleLesson::Charge,
            BattleLesson::Heavy,
            BattleLesson::Counter,
            BattleLesson::Break,
        ];
    }
    let rank = if matches!(kind, EncounterKind::Boss(_)) {
        FightRank::Boss
    } else if wanted("CAPTURE_ELITE").is_some() {
        FightRank::Elite
    } else {
        FightRank::Normal
    };
    run.current_fight = Some(rank);
    app.world_mut().insert_resource(run);
    app.world_mut().insert_resource(RunBattleMods {
        hp_mul: fight.life,
        atk_mul: fight.force,
        rank,
    });
    app.world_mut().insert_resource(PendingEncounter {
        zone: EncounterZone::Village,
        kind,
        foe,
        opening: default(),
    });
    let mut stats = app
        .world_mut()
        .resource_mut::<love_rpg::game::PlayerStats>();
    (stats.hp, stats.max_hp) = fight.hp;
    (stats.mp, stats.max_mp) = fight.mp;
    (stats.atk, stats.def, stats.potions) = (fight.first.unwrap_or(ATTACK), 8, 3);
    if wanted("CAPTURE_KEYS").is_some() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::ArrowRight);
        app.world_mut().insert_resource(keys);
    }
    app.world_mut().insert_resource(FightScript {
        steps: fight.steps,
        at: 0,
        looked: 0,
    });
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::Battle);
}

/// The scripted player's next press.
fn play_fight(app: &mut App, mut script: FightScript) {
    let view = app
        .world()
        .resource::<love_rpg::game::battle::BattleAutomationView>();
    let (menu, command) = (view.menu_open, view.menu_index);
    let art = view.skill_menu_open.then_some(view.skill_cursor);
    let mut intent = app.world_mut().resource_mut::<Intent>();
    intent.clear();
    let mut done = false;
    if menu {
        let (wanted, there, wait) = match script.steps[script.at] {
            Step::Look(i, frames) => (i, command, Some(frames)),
            Step::Give(i) => (i, command, None),
            Step::LookAt(i, frames) if art.is_some() => (i, art.unwrap(), Some(frames)),
            Step::Cast(i) if art.is_some() => (i, art.unwrap(), None),
            // the arts have to be opened first
            Step::LookAt(..) | Step::Cast(_) => {
                (intent.down, intent.confirm) = (command != 2, command == 2);
                (0, 0, Some(u32::MAX))
            }
        };
        if there != wanted {
            intent.down = true;
        } else if let Some(frames) = wait {
            script.looked += 1;
            done = script.looked >= frames;
        } else {
            intent.confirm = true;
            done = true;
        }
    }
    if done {
        script.at = (script.at + 1).min(script.steps.len() - 1);
        script.looked = 0;
    } else if !menu && script.at > 0 {
        let mut stats = app
            .world_mut()
            .resource_mut::<love_rpg::game::PlayerStats>();
        stats.atk = stats.atk.min(ATTACK);
    }
    app.world_mut().insert_resource(script);
}

/// CAPTURE_BARE=1: only the location and what happens in it.
fn hide_interface(mut roots: Query<&mut Node, Without<ChildOf>>) {
    for mut node in &mut roots {
        node.display = Display::None;
    }
}

/// CAPTURE_FOE=<model in assets/people>, an ordinary enemy or a boss; `usual` without it.
fn wanted_foe(usual: &str) -> (EncounterKind, usize) {
    use love_rpg::game::{
        battle::{boss_person, foe_person},
        roguelike::CHAPTERS,
    };
    let model = std::env::var("CAPTURE_FOE").unwrap_or(usual.into());
    let mut bosses = CHAPTERS.iter().flat_map(|chapter| chapter.bosses);
    if let Some(boss) = bosses.find(|boss| boss_person(**boss).model == model) {
        return (EncounterKind::Boss(*boss), 0);
    }
    let foe = (0..9).find(|&foe| foe_person(foe).model == model);
    let foe = foe.unwrap_or_else(|| panic!("CAPTURE_FOE={model} is no enemy"));
    (EncounterKind::Random, foe)
}

/// CAPTURE_STAGE=<chapter>.<stage>, both counted from 1.
fn wanted_stage() -> Option<(usize, usize)> {
    let place = std::env::var("CAPTURE_STAGE").ok()?;
    let from_one = |n: &str| n.parse::<usize>().ok()?.checked_sub(1);
    let at = place
        .split_once('.')
        .and_then(|(chapter, stage)| from_one(chapter).zip(from_one(stage)));
    Some(at.unwrap_or_else(|| {
        panic!("CAPTURE_STAGE={place} is not <chapter>.<stage>, both counted from 1")
    }))
}

/// Takes down what the player of the scripted journey is told, in the order it is told.
#[derive(Default)]
struct Listener {
    told: String,
    state: AppState,
    stage: Option<(usize, usize)>,
    way_open: bool,
    /// Title and page of what is being told.
    page: Option<(String, usize)>,
    /// The answer under the finger while there is one to give.
    answer: Option<String>,
}

impl Listener {
    fn listen(&mut self, world: &World) {
        use love_rpg::game::{
            battle::{boss_face, foe_name},
            roguelike::{
                CHAPTERS, content, event::RunDialogue, narrative::in_words, page::name_of,
            },
        };
        let Some(run) = world.get_resource::<RunState>() else {
            return;
        };
        let told = &mut self.told;
        let state = *world.resource::<State<AppState>>().get();
        let arrived = std::mem::replace(&mut self.state, state) != state;
        let stage = (run.chapter, run.stage);
        if state == AppState::RunScene && self.stage != Some(stage) {
            let beat = run.journey_beat();
            let before: usize = CHAPTERS[..run.chapter].iter().map(|c| c.depth).sum();
            if run.stage == 0 {
                writeln!(told, "\n# {}", run.chapter_def().title).unwrap();
            }
            let number = before + run.stage + 1;
            writeln!(told, "\n## {number} {}（{}）\n", beat.title, beat.place).unwrap();
            writeln!(told, "目标：{}", beat.objective).unwrap();
            (self.stage, self.way_open) = (Some(stage), false);
        }
        if arrived && state == AppState::Battle {
            let foe = world.get_resource::<PendingEncounter>();
            let foe = foe.map_or("", |foe| match foe.kind {
                EncounterKind::Boss(boss) => name_of(boss_face(boss)),
                EncounterKind::Random => foe_name(foe.foe),
            });
            writeln!(told, "\n[一战：{foe}]").unwrap();
        }
        if arrived && state == AppState::Reward && run.is_boss_stage() {
            let clear = run.chapter_clear_reward();
            writeln!(told, "\n[{}]{}", clear.seal, clear.line).unwrap();
        }
        if arrived && state == AppState::Ending {
            let ending = match run.outcome {
                Some(RunOutcome::VictoryLove) => &content::ENDING_LOVE,
                Some(RunOutcome::VictoryResolve) => &content::ENDING_RESOLVE,
                Some(RunOutcome::VictoryBoth) => &content::ENDING_BOTH,
                _ => &content::ENDING_DEFEAT,
            };
            writeln!(told, "\n# 结局 · {}[{}]\n", ending.name, ending.seal).unwrap();
            for line in ending.lines.iter().chain(&run.side_story_echoes()) {
                writeln!(told, "{line}\n").unwrap();
            }
        }
        let dialogue = world.resource::<RunDialogue>();
        let choosing = dialogue.active && dialogue.in_choice();
        let page = dialogue
            .active
            .then(|| (dialogue.title.clone(), dialogue.idx));
        // a stall goes on asking after something is bought
        let answered = !choosing || page != self.page;
        if answered && let Some(answer) = self.answer.take() {
            writeln!(told, "\n选了：{answer}\n").unwrap();
        }
        if page != self.page
            && let Some((title, _)) = &page
        {
            if self.page.as_ref().is_none_or(|(last, _)| last != title) {
                writeln!(told, "\n### {title}\n").unwrap();
            }
            if let Some(page) = dialogue.page() {
                let who = page.who.as_ref().map(|(_, name)| format!("{name}："));
                writeln!(told, "{}{}", who.unwrap_or_default(), page.text).unwrap();
                if !page.gains.is_empty() {
                    writeln!(told, "[{}]", in_words(&page.gains)).unwrap();
                }
            }
        }
        self.page = page;
        if choosing && self.answer.is_none() {
            for choice in &dialogue.choices {
                let terms = &choice.terms;
                let mut words = Vec::from_iter(terms.cost.iter().map(|cost| cost.text()));
                words.extend((!terms.gains.is_empty()).then(|| in_words(&terms.gains)));
                if let Some((chance, otherwise)) = &terms.risk {
                    words.push(format!("{chance}% 能成"));
                    words.extend(
                        (!otherwise.is_empty()).then(|| format!("不然{}", in_words(otherwise))),
                    );
                }
                words.extend(terms.note.map(String::from));
                write!(told, "- {}", choice.label).unwrap();
                if !words.is_empty() {
                    write!(told, "（{}）", words.join("；")).unwrap();
                }
                told.push('\n');
            }
        }
        if choosing {
            let answer = dialogue
                .selected
                .and_then(|index| dialogue.choices.get(index));
            self.answer = answer.map(|choice| choice.label.to_string());
        }
        let scene = world.get_resource::<RunSceneState>();
        if state == AppState::RunScene
            && !self.way_open
            && !dialogue.active
            && scene.is_some_and(|scene| scene.placed && scene.gate_open())
            && let Some(way) = &run.journey_beat().way
        {
            self.way_open = true;
            writeln!(told, "\n路开了：{}", way.open).unwrap();
        }
    }
}

fn run_full_audit(app: &mut App, max_frames: u32, out: &str, image: &Handle<Image>) {
    use love_rpg::game::{
        Rng,
        roguelike::{CHAPTER_COUNT, JOURNEY_ROUTE_STAGES, skill::starting_skills},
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
    let mut listener = Listener::default();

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

        listener.listen(app.world());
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
        run.has_settled(love_rpg::game::roguelike::narrative::NarrativeKind::Story(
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
            DialogueSource::Errand { target, .. } => format!("Errand({})", target.label()),
            DialogueSource::Rest => "Rest".into(),
            DialogueSource::Market => "Market".into(),
        };
        writeln!(report, "final_dialogue=active:{} source:{} resolved:{} selected:{:?} idx:{}/{} options:{} error:{:?}",
            d.active, source, d.resolved, d.selected, d.idx, d.pages.len(), d.choices.len(), d.refusal).unwrap();
        writeln!(report, "final_dialogue_title={}", d.title).unwrap();
        writeln!(
            report,
            "final_dialogue_line={}",
            d.page().map_or("", |page| page.text.as_str())
        )
        .unwrap();
    }
    if let Some(s) = app
        .world()
        .get_resource::<love_rpg::game::roguelike::scene::RunSceneState>()
    {
        writeln!(report, "final_position={:?}", s.at).unwrap();
        for marker in &s.markers {
            writeln!(
                report,
                "final_marker={},{},cleared:{}",
                marker.kind.label(),
                marker.at,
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

    std::fs::write(format!("{out}/told.txt"), &listener.told).expect("write the story");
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
    begin_run(
        app,
        0xA71A_5000_0000_0000 ^ ((chapter as u64) << 12) ^ stage as u64,
        chapter,
        stage,
    );
    app.world_mut().resource_mut::<CaptureRouteMap>().0 = true;
    app.world_mut()
        .resource_mut::<NextState<AppState>>()
        .set(AppState::NodeMap);
}

fn prepare_story_proof_preset(app: &mut App, chapter: usize, stage: usize, roll: usize) {
    use love_rpg::game::roguelike::event::RunDialogue;
    open_stage(
        app,
        0x5707_1000_0000_0000 ^ ((chapter as u64) << 12) ^ stage as u64,
        chapter,
        stage,
        &[],
    )
    .seen_story_scenes
    .push((chapter, roll));
    app.world_mut().resource_mut::<CaptureRogue>().0 = false;
    app.world_mut().resource_mut::<CaptureStoryProof>().0 = true;
    let mut dialogue = app.world_mut().resource_mut::<RunDialogue>();
    dialogue.open_story(chapter, roll);
    dialogue.idx = dialogue.pages.len().saturating_sub(1);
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
}

fn clear_intent(app: &mut App) {
    app.world_mut().resource_mut::<Intent>().clear();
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

    if let Some(script) = app.world_mut().remove_resource::<FightScript>() {
        play_fight(app, script);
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
        let advance = d.active && (!d.resolved || d.idx + 1 < d.pages.len());
        let mut intent = app.world_mut().resource_mut::<Intent>();
        intent.clear();
        if recover_funds && f == 90 {
            intent.down = true;
        }
        if f >= 45 && f.is_multiple_of(45) && !(recover_funds && f == 90) && advance {
            intent.confirm = true;
        }
        if journal && f == 240 {
            intent.confirm = true;
        }
        if journal && f == 270 {
            intent.cancel = true;
        }
        if journal && f == 290 {
            // the journal is the last page, one before the first
            intent.left = true;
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
            } else if f.is_multiple_of(12) {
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
                let down = (step + skill_count - skill_cursor) % skill_count;
                let up = (skill_cursor + skill_count - step) % skill_count;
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

    if app.world().resource::<CaptureFoeProof>().on {
        let menu_open = app
            .world()
            .resource::<love_rpg::game::battle::BattleAutomationView>()
            .menu_open;
        let strike = menu_open && f.is_multiple_of(12);
        let mut proof = app.world_mut().resource_mut::<CaptureFoeProof>();
        proof.blows += strike as u32;
        if proof.blows == 2 {
            let mut stats = app
                .world_mut()
                .resource_mut::<love_rpg::game::PlayerStats>();
            stats.atk = stats.atk.min(16);
        }
        let mut intent = app.world_mut().resource_mut::<Intent>();
        intent.clear();
        intent.confirm = strike;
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
                            DialogueSource::Market => d.choices.len().saturating_sub(1),
                            _ => 0,
                        };
                        (d.in_choice(), d.selected, desired)
                    });
                if let Some((choosing, selected, desired)) = action {
                    let mut intent = app.world_mut().resource_mut::<Intent>();
                    intent.clear();
                    if !choosing || selected == Some(desired) {
                        intent.confirm = true;
                    } else if selected.is_some_and(|index| index < desired) {
                        intent.down = true;
                    } else {
                        intent.up = true;
                    }
                    return;
                }
            }
            if app.world().resource::<CaptureAtlas>().0 {
                use love_rpg::game::roguelike::{
                    atlas::{Atlas, View},
                    event::RunDialogue,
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
                } else if f == 22 {
                    app.world_mut().resource_mut::<Atlas>().open(View::Journey);
                }
                return;
            }
            if !app.world().resource::<CaptureBook>().0.is_empty() {
                let steps = &app.world().resource::<CaptureBook>().0;
                let step = steps.iter().find(|(at, _)| *at == f).map(|(_, step)| *step);
                let mut intent = app.world_mut().resource_mut::<Intent>();
                intent.clear();
                intent.move_dir = (f < 16).then_some(R);
                match step {
                    Some(BookStep::Bag) => intent.cancel = true,
                    Some(BookStep::Turn(page)) => {
                        app.world_mut().resource_mut::<Reading>().page = page;
                    }
                    Some(BookStep::Wheel(lines)) => turn_wheel(app, lines),
                    None => {}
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
                                && matches!(dialogue.source, DialogueSource::Errand { .. })
                                && dialogue.in_choice()
                        });
                if route_tracking_choice {
                    let mut intent = app.world_mut().resource_mut::<Intent>();
                    intent.clear();
                    intent.confirm = true;
                    return;
                }
            }
            walk_on(app);
            let mut intent = app.world_mut().resource_mut::<Intent>();
            intent.clear();
            if f % 18 == 12 {
                intent.confirm = true;
            }
            // Walk option lists downward over time so multi-option overlays
            // (e.g. the market's "leave" entry) always terminate.
            if f.is_multiple_of(36) {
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

/// CAPTURE_TOOLTIP: there is no pointer offscreen, so rest one on the first visible element that has
/// a tooltip (with these words, unless it is 1) to prove the slip of paper appears.
fn hover_first_tooltip(
    mut targets: Query<(
        &mut Interaction,
        &love_rpg::game::ui::Tooltip,
        &InheritedVisibility,
    )>,
) {
    let words = std::env::var("CAPTURE_TOOLTIP").unwrap_or_default();
    let mut found = targets.iter_mut().filter(|(_, tooltip, visible)| {
        visible.get() && (words == "1" || tooltip.0.contains(&words))
    });
    if let Some((mut interaction, ..)) = found.next() {
        *interaction = Interaction::Hovered;
    }
}

/// A run in its sixth chapter: twelve treasures, eight arts, four marks, everybody along, and
/// twenty decisions.
fn live_long(app: &mut App) {
    use love_rpg::game::roguelike::{Relic, RunCampTactic, hex::HexMark, skill::SkillId};
    let run = &mut open_stage(app, 0xB00C, 5, 1, &[]);
    run.relics = vec![
        Relic::SwordTassel,
        Relic::JadeVial,
        Relic::TortoiseArmor,
        Relic::SpiritPendant,
        Relic::ThunderDrum,
        Relic::PeachHairpin,
        Relic::StarSand,
        Relic::KunlunMirror,
        Relic::HeavenScroll,
        Relic::DrunkenBrew,
        Relic::SoulLantern,
        Relic::ChixiaoCore,
    ];
    run.skills = vec![
        SkillId::SwordGleam,
        SkillId::FrostLance,
        SkillId::StormChain,
        SkillId::TidalDragon,
        SkillId::MoonHalo,
        SkillId::KarmaLotus,
        SkillId::Starfall,
        SkillId::SwordArray,
    ];
    run.hexes = vec![
        HexMark::DemonPact,
        HexMark::MistWalk,
        HexMark::MoonBite,
        HexMark::Vinegrip,
    ];
    run.set_camp_tactic(RunCampTactic::LingerWard);
    run.narrative_log = decisions();
    run.chapter_seals = (0..5).collect();
    (run.daoxin, run.qingyuan) = (5, 6);
    run.fights_won = 63;
    run.route_puzzles_solved = 17;
    run.route_contacts_helped = 21;
    run.play_seconds = 3.0 * 3600.0 + 12.0 * 60.0;
    let mut stats = app
        .world_mut()
        .resource_mut::<love_rpg::game::PlayerStats>();
    (stats.hp, stats.max_hp) = (163, 212);
    (stats.mp, stats.max_mp) = (41, 66);
    (stats.atk, stats.def) = (47, 21);
    (stats.potions, stats.gold) = (4, 386);
}

/// Twenty decisions as a run writes them down.
fn decisions() -> Vec<love_rpg::game::roguelike::narrative::NarrativeRecord> {
    use NarrativeKind::{Event, Story};
    use love_rpg::game::roguelike::{
        Relic, content,
        narrative::{Gain, NarrativeKind, NarrativeRecord, promise},
    };
    [
        (0, Story(0, 0), 1),
        (0, Event(22), 0),
        (0, Story(0, 1), 1),
        (0, Event(5), 0),
        (0, Story(0, 2), 0),
        (1, Story(1, 0), 0),
        (1, Event(12), 1),
        (1, Story(1, 1), 0),
        (1, Event(8), 0),
        (2, Story(2, 0), 0),
        (2, Event(23), 0),
        (2, Event(27), 0),
        (2, Event(10), 0),
        (3, Story(3, 0), 1),
        (3, Event(7), 0),
        (3, Story(3, 1), 0),
        (4, Story(4, 0), 0),
        (4, Event(20), 0),
        (4, Event(17), 1),
        (4, Story(4, 1), 1),
    ]
    .into_iter()
    .map(|(chapter, kind, pick)| {
        let (title, choice, outcome) = match kind {
            Event(index) => {
                let event = content::event(index);
                let option = &event.options[pick.min(event.options.len() - 1)];
                (event.title, option.label, option.success)
            }
            Story(chapter, roll) => {
                let scene = content::pick_story(chapter, roll);
                let option = &scene.options[pick.min(scene.options.len() - 1)];
                (scene.title, option.label, option.outcome)
            }
        };
        let mut gains = promise(outcome.effect);
        for gain in &mut gains {
            if *gain == Gain::AnyRelic {
                *gain = Gain::Relic(Relic::SoulLantern);
            }
        }
        gains.extend((outcome.daoxin != 0).then_some(Gain::Resolve(outcome.daoxin)));
        gains.extend((outcome.qingyuan != 0).then_some(Gain::Bond(outcome.qingyuan)));
        NarrativeRecord {
            kind,
            chapter,
            title: title.into(),
            choice: choice.into(),
            gains,
        }
    })
    .collect()
}
