//! What a won fight offers: three scrolls unroll over the place of the fight, one goes into the bag.

use bevy::{prelude::*, text::LineHeight};

use super::{
    ChapterClearReward, FightRank, Relic, RunBattleMods, RunOutcome, RunState,
    cast::OnStage,
    hex::{self, HexMark},
    narrative::{self, Gain},
    scene::RunSceneState,
    skill::{self, SkillId},
};
use crate::game::{
    InteractiveInputState,
    core::{Intent, PlayerStats, Rng},
    state::AppState,
    ui::{
        Canvas, GOLD, HEALTH, INK, JADE, NOT_YET, ON_PAPER, PAPER, SPIRIT, TEXT, Tooltip,
        VERMILION,
        ink::{Brush, Drawn, Kit},
        pieces::{self, Ground, STAMPED},
        unroll::{self, Unroll, Way, node},
    },
    world::{Person, Place, PlaceCamera, WorldSet, painting::Scenery, view},
};

pub struct RewardPlugin;

impl Plugin for RewardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RewardChoices>()
            .add_systems(OnEnter(AppState::Reward), offer)
            .add_systems(
                Update,
                (
                    input,
                    paint,
                    read_vitals,
                    move_scrolls,
                    unroll::move_rollers,
                    pieces::press_seals,
                    go_on,
                )
                    .chain()
                    .in_set(WorldSet::Act)
                    .run_if(in_state(AppState::Reward)),
            )
            .add_systems(OnExit(AppState::Reward), put_away);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RewardOption {
    Relic(Relic),
    Hex(HexMark),
    Skill(SkillId),
    HealHalf,
    MaxHp(i32),
    Atk(i32),
    Potions(u32),
    Gold(u32),
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct RewardChoices {
    pub options: Vec<RewardOption>,
    pub selected: Option<usize>,
    /// Seconds since they are offered.
    secs: f32,
}

/// One has been taken: how long ago, and where the journey goes on.
#[derive(Resource)]
struct Taken {
    secs: f32,
    to: AppState,
}

fn roll_relic(run: &RunState, rng: &mut Rng, taken: &[RewardOption]) -> Option<RewardOption> {
    let mut pool = run.unfound_relics();
    pool.retain(|r| !taken.contains(&RewardOption::Relic(*r)));
    if pool.is_empty() {
        return None;
    }
    // the rarer it is, the seldomer it is found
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

    // a relic for certain after a hard fight, otherwise half the time
    let relic_chance = if run.hex_relic_drop_halved() {
        0.22
    } else {
        0.45
    };
    if (elite_or_boss || rng.chance(relic_chance))
        && let Some(option) = roll_relic(run, rng, &options)
    {
        options.push(option);
    }
    if options.is_empty() {
        options.push(RewardOption::Atk(3));
    }
    if elite_or_boss
        && rng.chance(0.5)
        && let Some(option) = roll_relic(run, rng, &options)
    {
        options.push(option);
    }
    if options.len() < 3
        && rng.chance(0.35)
        && let Some(mark) = hex::roll_hex(&run.hexes, rng)
    {
        options.push(RewardOption::Hex(mark));
    }
    if options.len() < 3
        && rng.chance(0.40)
        && let Some(id) = skill::roll_skill(&run.skills, rng)
    {
        options.push(RewardOption::Skill(id));
    }
    let mut goods = vec![
        RewardOption::HealHalf,
        RewardOption::Potions(2),
        RewardOption::MaxHp(12),
        RewardOption::Gold(45),
        RewardOption::Atk(2),
    ];
    while options.len() < 3 && !goods.is_empty() {
        let index = rng.range(0, goods.len() as i32 - 1) as usize;
        options.push(goods.swap_remove(index));
    }
    options
}

impl ChapterClearReward {
    /// What the hero gains by it. The last chapter gives an ending instead.
    fn gains(&self) -> impl Iterator<Item = Gain> + use<> {
        [
            (self.hp, Gain::MaxHp as fn(i32) -> Gain),
            (self.mp, Gain::MaxMp),
            (self.atk, Gain::Atk),
            (self.def, Gain::Def),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, gain)| gain(n))
    }
}

impl RewardOption {
    fn give(self, stats: &mut PlayerStats, run: &mut RunState) {
        match self {
            Self::Relic(relic) => {
                narrative::grant_relic(relic, stats, run);
            }
            Self::HealHalf => stats.hp = (stats.hp + stats.max_hp / 2).min(stats.max_hp),
            Self::MaxHp(n) => {
                stats.max_hp += n;
                stats.hp += n;
            }
            Self::Atk(n) => stats.atk += n,
            Self::Potions(n) => stats.potions += n,
            Self::Gold(n) => stats.gold += n,
            Self::Hex(mark) => {
                mark.on_pickup(stats);
                run.hexes.push(mark);
            }
            Self::Skill(id) => run.skills.push(id),
        }
    }

    /// What is painted on its scroll and what stands below.
    fn card(self, stats: &PlayerStats) -> Card {
        let goods = |picture: &str, name, about: &str, gain| Card {
            picture: format!("ui/cards/{picture}.webp"),
            name,
            about: about.into(),
            gain: Some(gain),
        };
        let own = |picture, name, about: String| Card {
            picture,
            name,
            about,
            gain: None,
        };
        match self {
            Self::Relic(relic) => own(
                pieces::relic_picture(relic),
                relic.name(),
                relic.desc().into(),
            ),
            Self::Hex(mark) => own(pieces::hex_picture(mark), mark.name(), String::new()),
            Self::Skill(id) => {
                let def = skill::skill(id);
                own(pieces::skill_picture(id), def.name, def.desc())
            }
            Self::HealHalf => goods(
                "camp_breath",
                "疗伤调息",
                "就地坐下，理顺一口气。",
                Gain::Hp((stats.max_hp / 2).min(stats.max_hp - stats.hp)),
            ),
            Self::MaxHp(n) => goods(
                "tonic",
                "九转淬体丹",
                "药力入骨，筋骨更结实。",
                Gain::MaxHp(n),
            ),
            Self::Atk(n) => goods(
                "whetstone",
                "太白砺剑石",
                "磨过这一回，剑锋更利。",
                Gain::Atk(n),
            ),
            Self::Potions(n) => goods(
                "potion",
                "灵药",
                "收进行囊，急时救命。",
                Gain::Potions(n as i32),
            ),
            Self::Gold(n) => goods(
                "coins",
                "一匣铜钱",
                "妖物藏的钱，正好作盘缠。",
                Gain::Gold(n as i32),
            ),
        }
    }

    fn grade(self) -> Option<super::Grade> {
        match self {
            Self::Relic(relic) => Some(relic.grade()),
            Self::Hex(mark) => Some(mark.grade()),
            Self::Skill(id) => Some(skill::skill(id).grade),
            _ => None,
        }
    }
}

struct Card {
    picture: String,
    name: &'static str,
    about: String,
    gain: Option<Gain>,
}

/// So much of each asks for the ending that gives up neither. The stories of a journey hold about fifty together.
const BOTH: i32 = 20;

/// Gives what was chosen and ends the fight for the journey. Returns where it goes on.
pub fn settle(
    option: RewardOption,
    stats: &mut PlayerStats,
    run: &mut RunState,
    rng: &mut Rng,
) -> AppState {
    option.give(stats, run);
    let was_boss = matches!(run.current_fight, Some(FightRank::Boss));
    run.current_fight = None;
    if !was_boss {
        // back to where the fight began
        return AppState::RunScene;
    }
    let clear = *run.chapter_clear_reward();
    run.record_chapter_clear();
    stats.max_hp += clear.hp;
    stats.max_mp += clear.mp;
    stats.atk += clear.atk;
    stats.def += clear.def;
    stats.full_restore();
    run.next_chapter(rng);
    AppState::NodeMap
}

/// After the last boss there is nothing left to need: what the hero has become decides how it ends.
pub fn end_journey(run: &mut RunState) {
    run.current_fight = None;
    run.record_chapter_clear();
    run.outcome = Some(if run.daoxin.min(run.qingyuan) >= BOTH {
        RunOutcome::VictoryBoth
    } else if run.heart_leads() {
        RunOutcome::VictoryLove
    } else {
        RunOutcome::VictoryResolve
    });
}

fn offer(
    run: Option<Res<RunState>>,
    interactive: Option<Res<InteractiveInputState>>,
    mut rng: ResMut<Rng>,
    mut choices: ResMut<RewardChoices>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(run) = run else {
        next.set(AppState::Title);
        return;
    };
    *choices = RewardChoices {
        options: roll_rewards(&run, &mut rng),
        // a finger chooses before it takes
        selected: interactive.is_none_or(|hand| !hand.finger).then_some(0),
        ..default()
    };
}

fn put_away(mut commands: Commands) {
    commands.remove_resource::<Taken>();
}

#[allow(clippy::too_many_arguments)]
fn input(
    time: Res<Time>,
    mut commands: Commands,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    interactive: Option<Res<InteractiveInputState>>,
    mut intent: ResMut<Intent>,
    mut choices: ResMut<RewardChoices>,
    taken: Option<Res<Taken>>,
    run: Option<ResMut<RunState>>,
    mut stats: ResMut<PlayerStats>,
    mut rng: ResMut<Rng>,
    sheets: Query<(&Offer, &Interaction), Changed<Interaction>>,
) {
    choices.secs += time.delta_secs();
    let (Some(mut run), None, true) = (run, taken, choices.secs > NOT_YET) else {
        intent.clear();
        return;
    };
    let count = choices.options.len();
    let before = choices.selected;
    let hover_allowed = interactive
        .as_ref()
        .is_none_or(|hand| hand.pointer_active());
    let finger = interactive.is_some_and(|hand| hand.finger);
    let mut chosen = before;
    for (offer, interaction) in &sheets {
        let pressed = *interaction == Interaction::Pressed;
        if pressed || *interaction == Interaction::Hovered && hover_allowed {
            intent.confirm |= pressed && (!finger || chosen == Some(offer.0));
            chosen = Some(offer.0);
        }
    }
    let digits = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];
    if let Some(index) = keys.and_then(|k| digits.iter().position(|d| k.just_pressed(*d)))
        && index < count
    {
        chosen = Some(index);
        intent.confirm = true;
    }
    let step = i32::from(intent.right || intent.down) - i32::from(intent.left || intent.up);
    if step != 0 && count > 0 {
        let next = chosen.map_or(0, |now| now as i32 + step);
        chosen = Some(next.clamp(0, count as i32 - 1) as usize);
    }
    if chosen != before {
        choices.selected = chosen;
    }
    if intent.confirm
        && let Some(option) = chosen.and_then(|chosen| choices.options.get(chosen))
    {
        let to = settle(*option, &mut stats, &mut run, &mut rng);
        if to == AppState::NodeMap {
            commands.remove_resource::<RunSceneState>();
        }
        commands.remove_resource::<RunBattleMods>();
        commands.insert_resource(Taken { secs: 0.0, to });
    }
    intent.clear();
}

/// Where things are for the size of the screen.
#[derive(Debug)]
struct Layout {
    head: Rect,
    scrolls: Vec<Rect>,
    /// The middle of the hero's party: beside the scrolls or, where there is no room, behind them.
    party: Vec2,
    /// The bag among the buttons of the place.
    bag: Vec2,
    text: f32,
}

/// The camera steps back until the hero's party has room beside the scrolls.
const BESIDE_SCROLLS: f32 = 1.5;
/// Room for the chosen scroll to come forward.
const LIFT: f32 = 14.0;

fn layout(canvas: &Canvas, count: usize, after_boss: bool) -> Layout {
    let Vec2 { x: w, y: h } = canvas.0;
    let (narrow, short) = (canvas.narrow(), canvas.short());
    let beside = if short || w < 1200.0 { 0.0 } else { 212.0 };
    let edge = if narrow { 14.0 } else { 26.0 };
    let head = match (narrow, short, after_boss) {
        (true, _, false) => 88.0,
        (true, _, true) => 176.0,
        (_, true, false) => 48.0,
        (_, true, true) => 84.0,
        (.., false) => 74.0,
        (.., true) => 126.0,
    };
    let foot = if short { 6.0 } else { 14.0 };
    let area = Rect::new(edge + beside, head + LIFT, w - edge, h - foot);
    let count = count.max(1) as f32;
    let gap = if narrow { 10.0 } else { 14.0 };
    let (size, step) = if narrow {
        // one below the other, each with its words beside the picture
        let high = ((area.height() - gap * (count - 1.0)) / count).min(300.0);
        let wide = area.width().min(620.0);
        (Vec2::new(wide, high), Vec2::new(0.0, high + gap))
    } else {
        let wide = ((area.width() - gap * (count - 1.0)) / count).min(344.0);
        let high = area.height().min(640.0);
        (Vec2::new(wide, high), Vec2::new(wide + gap, 0.0))
    };
    let all = size + step * (count - 1.0);
    let begin = area.min
        + (area.size() - all)
            * if narrow {
                vec2(0.5, 0.0)
            } else {
                vec2(0.5, 0.5)
            };
    Layout {
        head: Rect::new(edge, 0.0, w - edge, head),
        scrolls: (0..count as usize)
            .map(|i| Rect::from_corners(begin + step * i as f32, begin + step * i as f32 + size))
            .collect(),
        party: if beside > 0.0 {
            Vec2::new(edge + beside * 0.44, h * 0.62)
        } else {
            canvas.0 * 0.5
        },
        bag: Vec2::new(w - 50.0, h - 48.0),
        text: match (narrow, short) {
            (true, _) => 18.0,
            (_, true) => 17.0,
            _ => 19.0,
        },
    }
}

/// What lies on the paper of a scroll. The picture gets what the words leave, and all three are as long
/// as the one with the most to say needs.
#[derive(Clone, Copy, Debug)]
struct Sheet {
    size: Vec2,
    way: Way,
    paper: Rect,
    /// Wider than high: the words are beside the picture.
    lying: bool,
    picture: f32,
    /// Room for words, their size and that of a name.
    room: f32,
    text: f32,
    name: f32,
}

/// Line of text and of a name in sizes of their letters.
const LINE: f32 = 1.45;
const NAME_LINE: f32 = 1.12;
/// Room between a picture and the words beside it.
const BESIDE: f32 = 14.0;
/// Between a seal of 得 or 失 and what it stands for.
const SIDE: f32 = 8.0;

impl Sheet {
    fn of(size: Vec2, options: &[RewardOption], stats: &PlayerStats, text: f32) -> Self {
        let lying = size.x > size.y;
        let silk = if lying {
            size.y / 1024.0
        } else {
            // slim on a large scroll, for the paper's sake
            (size.y / 1024.0 * 0.78).min(0.46)
        };
        let way = Way::Down { silk };
        let paper = unroll::paper(way, size).inflate(-6.0);
        let Vec2 { x: w, y: h } = paper.size();
        let mut sheet = Self {
            size,
            way,
            paper,
            lying,
            picture: h.min(w * 0.44),
            room: w,
            text,
            name: (size.y * 0.15).min(text * 2.5),
        };
        if lying {
            sheet.room = w - sheet.picture - BESIDE;
        } else {
            let words = options.iter().map(|option| sheet.words(*option, stats));
            let words = words.fold(0.0, f32::max);
            let words = words + sheet.gap() * 1.5;
            sheet.picture = (h - words).min(w);
            // no scroll is longer than what is written on it needs
            let bare = h - sheet.picture - words;
            sheet.size.y -= bare;
            sheet.paper.max.y -= bare;
        }
        sheet
    }

    fn line(&self) -> f32 {
        self.text * LINE
    }

    /// Side of a small seal in the text.
    fn mark(&self) -> f32 {
        self.text * 1.75
    }

    fn gap(&self) -> f32 {
        self.text * 0.4
    }

    /// Where the picture lies on the paper.
    fn shown(&self) -> Rect {
        let free = self.paper.size() - self.picture;
        let corner = if self.lying {
            Vec2::new(0.0, free.y * 0.5)
        } else {
            Vec2::new(free.x * 0.5, 0.0)
        };
        let corner = self.paper.min + corner;
        Rect::from_corners(corner, corner + self.picture)
    }

    /// The lower corner of the picture, clear of the words.
    fn seal(&self) -> Rect {
        let side = (self.picture * 0.46).min(108.0);
        let middle = self.shown().max - side * vec2(0.52, 0.56);
        Rect::from_center_size(middle, Vec2::splat(side))
    }

    /// Height of everything below the picture.
    fn words(&self, option: RewardOption, stats: &PlayerStats) -> f32 {
        let card = option.card(stats);
        let lines = |text: &str, room: f32| pieces::rows(text, self.text, room) * self.line();
        let mut high = self.name * NAME_LINE + self.gap();
        if !card.about.is_empty() {
            high += lines(&card.about, self.room) + self.gap();
        }
        match option {
            RewardOption::Hex(mark) => {
                for text in [mark.gives(), mark.takes()] {
                    let room = self.room - self.mark() - SIDE;
                    high += lines(text, room).max(self.mark()) + self.gap();
                }
            }
            RewardOption::Relic(_) => {}
            _ => high += 28.0 + self.gap(),
        }
        high
    }
}

#[derive(Component)]
struct RewardRoot;

/// The sheet of an offer, to be pointed at and pressed.
#[derive(Component, Clone, Copy)]
struct Offer(usize);

/// The scroll of an offer in its place.
#[derive(Component)]
struct Hanging {
    index: usize,
    /// From here to the bag.
    to_bag: Vec2,
    wait: f32,
    /// How far it is unrolled, how far it has come forward.
    down: f32,
    lift: f32,
    label: Entity,
    /// Where the hero presses his seal when he takes it.
    seal: Rect,
}

#[derive(Component, Clone, Copy, PartialEq)]
enum Vital {
    Hp,
    Mp,
    Potions,
    Gold,
}

#[allow(clippy::too_many_arguments)]
fn paint(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    choices: Res<RewardChoices>,
    taken: Option<Res<Taken>>,
    run: Option<Res<RunState>>,
    stats: Res<PlayerStats>,
    roots: Query<Entity, With<RewardRoot>>,
    mut painted: Local<Option<(Canvas, Vec<RewardOption>)>>,
    scenery: Option<Res<Scenery>>,
    places: Res<Assets<Place>>,
    people: Query<(&Person, &Transform), With<OnStage>>,
    mut cameras: Query<&mut PlaceCamera>,
) {
    let now = (*canvas, choices.options.clone());
    let there = !roots.is_empty();
    // what was taken has changed the journey already, so nothing is painted anew until it goes on
    let (Some(run), None) = (run, taken) else {
        return;
    };
    if there && painted.as_ref() == Some(&now) {
        return;
    }
    let first = !there;
    for root in &roots {
        commands.entity(root).despawn();
    }
    let clear = (run.current_fight == Some(FightRank::Boss)).then(|| run.chapter_clear_reward());
    let at = layout(&canvas, choices.options.len(), clear.is_some());
    commands
        .spawn((
            RewardRoot,
            DespawnOnExit(AppState::Reward),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .with_children(|root| {
            let shade = kit.flood(INK.with_alpha(0.62), if first { 0.0 } else { 1.0 });
            let shade = root
                .spawn((shade, node(Rect::from_corners(Vec2::ZERO, canvas.0))))
                .id();
            if first {
                root.commands()
                    .entity(shade)
                    .insert(Drawn::after(0.0, 0.35));
            }
            // a broad stroke along the upper edge, for the heading
            let band = kit.paint(Brush::Band, INK.with_alpha(0.80));
            let above = Rect::new(
                canvas.0.x * -0.02,
                0.0,
                canvas.0.x * 1.02,
                at.head.max.y + 24.0,
            );
            let turned = UiTransform::from_rotation(Rot2::PI);
            root.spawn((band, node(above), turned, Drawn::after(0.0, 0.32)));
            match clear {
                Some(clear) => write_clear(root, &mut kit, &canvas, &at, clear),
                None => write_head(root, &kit, &canvas, &at),
            }
            let size = at.scrolls.first().map_or(Vec2::ONE, Rect::size);
            let sheet = Sheet::of(size, &choices.options, &stats, at.text);
            for (index, option) in choices.options.iter().enumerate() {
                hang(root, &mut kit, &at, &sheet, index, *option, &stats);
            }
        });
    *painted = Some(now);
    // the hero and who is with him stand beside what he may choose from
    let hero = people.iter().find(|(person, _)| person.model == "hero");
    if let (Some((_, hero)), Some(place)) = (hero, scenery.and_then(|s| places.get(&s.place))) {
        let near = people.iter().map(|(_, stands)| stands.translation);
        let near: Vec<Vec3> = near
            .filter(|at| at.distance(hero.translation) < 2.2)
            .collect();
        let middle = near.iter().sum::<Vec3>() / near.len() as f32 + Vec3::Y * 0.9;
        for mut camera in &mut cameras {
            camera.zoom = BESIDE_SCROLLS;
            let metre = canvas.0.y * camera.zoom / view::HEIGHT;
            let away = (canvas.0 * 0.5 - at.party) / metre;
            camera.target = middle + place.frame.right * away.x - place.frame.up * away.y;
        }
    }
}

fn write_head(root: &mut ChildSpawnerCommands, kit: &Kit, canvas: &Canvas, at: &Layout) {
    let narrow = canvas.narrow();
    let (title, icon, text) = match (narrow, canvas.short()) {
        (true, _) => (38.0, 23.0, 18.0),
        (_, true) => (34.0, 24.0, 19.0),
        _ => (42.0, 26.0, 20.0),
    };
    root.spawn(Node {
        flex_direction: if narrow {
            FlexDirection::Column
        } else {
            FlexDirection::Row
        },
        justify_content: if narrow {
            JustifyContent::Center
        } else {
            JustifyContent::SpaceBetween
        },
        align_items: if narrow {
            AlignItems::Start
        } else {
            AlignItems::Center
        },
        row_gap: Val::Px(2.0),
        ..node(at.head)
    })
    .with_children(|head| {
        head.spawn((kit.title("择一而取", title, PAPER), TextLayout::no_wrap()));
        head.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(if narrow { 18.0 } else { 26.0 }),
            ..default()
        })
        .with_children(|row| {
            for (vital, name, colour, about) in [
                (Vital::Hp, "health", HEALTH, "气血"),
                (Vital::Mp, "spirit", SPIRIT, "灵力"),
                (Vital::Potions, "item", JADE, "行囊里的灵药"),
                (Vital::Gold, "coin", GOLD, "钱财"),
            ] {
                row.spawn((
                    Interaction::default(),
                    Tooltip(about.into()),
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    },
                ))
                .with_children(|tag| {
                    tag.spawn(kit.icon(name, icon, colour));
                    tag.spawn((vital, kit.words("", text, TEXT), TextLayout::no_wrap()));
                });
            }
        });
    });
}

/// A chapter is done: its seal, what the hero has gained by it and where the trail leads.
fn write_clear(
    root: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    canvas: &Canvas,
    at: &Layout,
    clear: &ChapterClearReward,
) {
    let narrow = canvas.narrow();
    let (seal, name, text) = match (narrow, canvas.short()) {
        (true, _) => (84.0, 36.0, 18.0),
        (_, true) => (64.0, 30.0, 17.0),
        _ => (92.0, 42.0, 19.0),
    };
    let letters: String = clear.seal.chars().take(4).collect();
    let line = |kit: &Kit| (kit.words(clear.line, text, TEXT), Node::default());
    root.spawn(Node {
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        row_gap: Val::Px(8.0),
        ..node(at.head)
    })
    .with_children(|head| {
        head.spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(18.0),
            ..default()
        })
        .with_children(|row| {
            pieces::stamp(row, kit, &letters, seal, pieces::pressed_after(0.12));
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                ..default()
            })
            .with_children(|column| {
                column
                    .spawn(Node {
                        flex_wrap: FlexWrap::Wrap,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(if narrow { 14.0 } else { 20.0 }),
                        ..default()
                    })
                    .with_children(|words| {
                        words.spawn((
                            kit.title(clear.seal, name, GOLD),
                            TextLayout::no_wrap(),
                            Node {
                                margin: UiRect::right(Val::Px(if narrow { 60.0 } else { 0.0 })),
                                ..default()
                            },
                        ));
                        for gain in clear.gains() {
                            pieces::gain_tag(words, kit, Ground::Ink, gain);
                        }
                    });
                if !narrow {
                    column.spawn(line(kit));
                }
            });
        });
        if narrow {
            head.spawn(line(kit));
        }
    });
}

fn hang(
    root: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    at: &Layout,
    sheet: &Sheet,
    index: usize,
    option: RewardOption,
    stats: &PlayerStats,
) {
    let area = Rect::from_center_size(at.scrolls[index].center(), sheet.size);
    let wait = 0.06 + 0.07 * index as f32;
    let mut slot = root.spawn((node(area), UiTransform::default()));
    let mut parts = None;
    slot.with_children(|slot| {
        let scroll = unroll::unroll(slot, kit, sheet.way, sheet.size, |window, kit| {
            write_offer(window, kit, sheet, index, option, stats, wait + 0.1)
        });
        parts = Some((scroll, write_label(slot, kit, sheet)));
    });
    let (scroll, label) = parts.expect("the slot was filled");
    slot.insert((
        scroll,
        Hanging {
            index,
            to_bag: at.bag - area.center(),
            wait,
            down: 0.0,
            lift: 0.0,
            label,
            seal: sheet.seal(),
        },
    ));
}

/// What a press does, hanging from the chosen scroll.
fn write_label(slot: &mut ChildSpawnerCommands, kit: &mut Kit, sheet: &Sheet) -> Entity {
    let silk = sheet.paper.min.y;
    let high = (silk * 0.78).clamp(36.0, 46.0);
    let label = Vec2::new(high * 2.7, high);
    let ground = kit.paint(Brush::Dab, VERMILION);
    slot.spawn((
        ground,
        Visibility::Hidden,
        Node {
            left: Val::Px(if sheet.lying {
                sheet.paper.max.x - label.x
            } else {
                (sheet.size.x - label.x) * 0.5
            }),
            top: Val::Px(sheet.size.y - silk * 0.56 - label.y * 0.5),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..node(Rect::from_corners(Vec2::ZERO, label))
        },
    ))
    .with_child(kit.title("收下", high * 0.62, PAPER))
    .id()
}

fn write_offer(
    window: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    sheet: &Sheet,
    index: usize,
    option: RewardOption,
    stats: &PlayerStats,
    wait: f32,
) -> Entity {
    let card = option.card(stats);
    let picture = kit.picture(Brush::Blot, kit.assets.load(card.picture.clone()));
    let edge = sheet.paper.min;
    let column = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(sheet.gap()),
        ..default()
    };
    window
        .spawn((
            Button,
            Offer(index),
            unroll::sheet(kit, sheet.way, sheet.size),
            Node {
                width: Val::Px(sheet.size.x),
                height: Val::Px(sheet.size.y),
                padding: UiRect::axes(Val::Px(edge.x), Val::Px(edge.y)),
                flex_direction: if sheet.lying {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                column_gap: Val::Px(BESIDE),
                ..column.clone()
            },
        ))
        .with_children(|paper| {
            paper.spawn((
                Node {
                    width: Val::Px(sheet.picture),
                    height: Val::Px(sheet.picture),
                    flex_shrink: 0.0,
                    ..default()
                },
                picture,
                Drawn::after(wait, 0.45),
            ));
            paper
                .spawn(Node {
                    width: Val::Px(sheet.room),
                    ..column
                })
                .with_children(|words| write_words(words, kit, sheet, option, &card));
            if let Some(grade) = option.grade() {
                let side = (sheet.picture * 0.21).clamp(34.0, 48.0);
                let at = sheet.shown().min - side * 0.1;
                let corner = Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(at.x),
                    top: Val::Px(at.y),
                    ..default()
                };
                pieces::grade_seal(paper, kit, grade, side, corner);
            }
        })
        .id()
}

/// The name, what it does, and what is special about its kind.
fn write_words(
    words: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    sheet: &Sheet,
    option: RewardOption,
    card: &Card,
) {
    let letters = card.name.chars().count().max(1) as f32;
    words
        .spawn(Node {
            height: Val::Px(sheet.name * NAME_LINE),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_child((
            kit.title(card.name, sheet.name.min(sheet.room / letters), ON_PAPER),
            TextLayout::no_wrap(),
        ));
    if !card.about.is_empty() {
        let about = pieces::phrased(&card.about, sheet.text, sheet.room);
        words.spawn((
            kit.words(about, sheet.text, ON_PAPER),
            LineHeight::RelativeToFont(LINE),
            TextLayout::justify(Justify::Center),
        ));
    }
    match option {
        RewardOption::Hex(mark) => {
            for (word, colour, text) in [("得", GIVES, mark.gives()), ("失", TAKES, mark.takes())]
            {
                write_side(words, kit, sheet, word, colour, text);
            }
        }
        RewardOption::Skill(id) => write_nature(words, kit, id),
        _ => {}
    }
    if let Some(gain) = card.gain {
        pieces::gain_tag(words, kit, Ground::Paper, gain);
    }
}

/// Element and cost of an art.
fn write_nature(words: &mut ChildSpawnerCommands, kit: &Kit, id: SkillId) {
    let def = skill::skill(id);
    let (icon, word) = pieces::nature(def.element);
    words
        .spawn(Node {
            column_gap: Val::Px(22.0),
            ..default()
        })
        .with_children(|tags| {
            let about = format!("{word}系仙术，遇上怕{word}的敌人更有效");
            let colour = def.element.color();
            pieces::tag(tags, kit, Ground::Paper, icon, colour, word, about);
            let about = format!("施展一次，消耗 {} 点灵力", def.cost);
            let cost = def.cost.to_string();
            pieces::tag(tags, kit, Ground::Paper, "spirit", SPIRIT, cost, about);
        });
}

/// Colours of what a mark gives and what it takes.
const GIVES: Color = Color::srgb(0.13, 0.38, 0.33);
const TAKES: Color = VERMILION;

/// One side of a mark: what it gives or what it takes.
fn write_side(
    words: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    sheet: &Sheet,
    word: &str,
    colour: Color,
    text: &str,
) {
    let ground = kit.paint(Brush::Blot, colour);
    let mark = sheet.mark();
    let text = pieces::phrased(text, sheet.text, sheet.room - mark - SIDE);
    words
        .spawn(Node {
            width: Val::Px(sheet.room),
            align_items: AlignItems::Center,
            column_gap: Val::Px(SIDE),
            ..default()
        })
        .with_children(|side| {
            side.spawn((
                ground,
                Node {
                    width: Val::Px(mark),
                    height: Val::Px(mark),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    flex_shrink: 0.0,
                    ..default()
                },
            ))
            .with_child(kit.title(word, mark * 0.7, PAPER));
            side.spawn((
                kit.words(text, sheet.text, ON_PAPER),
                LineHeight::RelativeToFont(LINE),
                Node {
                    flex_shrink: 1.0,
                    ..default()
                },
            ));
        });
}

fn read_vitals(stats: Res<PlayerStats>, mut vitals: Query<(&Vital, &mut Text)>) {
    for (vital, mut text) in &mut vitals {
        let now = match vital {
            Vital::Hp => format!("{}/{}", stats.hp, stats.max_hp),
            Vital::Mp => format!("{}/{}", stats.mp, stats.max_mp),
            Vital::Potions => stats.potions.to_string(),
            Vital::Gold => stats.gold.to_string(),
        };
        if text.0 != now {
            text.0 = now;
        }
    }
}

/// Seconds a scroll takes to unroll.
const UNROLL: f32 = 0.40;
/// The answer to a press: the scroll rolls up once the seal is down, then it flies to the bag.
const ROLLS: (f32, f32) = (0.24, 0.44);
const FLIES: (f32, f32) = (0.42, 0.64);
const OVER: f32 = 0.66;

fn between(at: f32, (from, to): (f32, f32)) -> f32 {
    ((at - from) / (to - from)).clamp(0.0, 1.0)
}

/// How a scroll hangs at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pose {
    down: f32,
    lift: f32,
    seen: f32,
    away: f32,
}

fn pose(down: f32, lift: f32, chosen: bool, taken: Option<f32>) -> Pose {
    let still = Pose {
        down: EaseFunction::CubicOut.sample_clamped(down),
        lift,
        seen: 1.0,
        away: 0.0,
    };
    let Some(at) = taken else { return still };
    let up = |part| 1.0 - EaseFunction::QuadraticInOut.sample_clamped(between(at, part));
    if chosen {
        // it gives a little under the seal
        let dip = (between(at, (STAMPED, STAMPED + 0.12)) * std::f32::consts::PI).sin();
        Pose {
            down: still.down * up(ROLLS),
            lift: lift * (1.0 - 0.5 * dip),
            seen: 1.0 - between(at, (FLIES.1 - 0.06, FLIES.1)),
            away: EaseFunction::QuadraticIn.sample_clamped(between(at, FLIES)),
        }
    } else {
        Pose {
            down: still.down * up((0.02, 0.24)),
            seen: 1.0 - between(at, (0.20, 0.32)),
            ..still
        }
    }
}

fn move_scrolls(
    time: Res<Time>,
    choices: Res<RewardChoices>,
    taken: Option<Res<Taken>>,
    mut slots: Query<(&mut Hanging, &mut Unroll, &mut UiTransform)>,
    mut images: Query<&mut ImageNode>,
    mut seen: Query<&mut Visibility>,
) {
    let dt = time.delta_secs().min(0.05);
    let taken = taken.map(|t| t.secs);
    for (mut slot, mut scroll, mut form) in &mut slots {
        let chosen = choices.selected == Some(slot.index);
        slot.wait -= dt;
        if slot.wait <= 0.0 {
            slot.down = (slot.down + dt / UNROLL).min(1.0);
        }
        let goal = if chosen { 1.0 } else { 0.0 };
        slot.lift += (goal - slot.lift) * (1.0 - (-dt * 16.0).exp());
        let pose = pose(slot.down, slot.lift, chosen, taken);
        if scroll.open != pose.down {
            scroll.open = pose.down;
        }
        let light = 0.70 + 0.30 * slot.lift;
        for part in std::iter::once(scroll.sheet).chain(scroll.rollers.iter().copied()) {
            if let Ok(mut image) = images.get_mut(part) {
                image.color = Color::srgba(light, light, light, pose.seen);
            }
        }
        for (part, shown) in [
            (slot.label, chosen && slot.down >= 1.0 && taken.is_none()),
            (scroll.window, pose.away == 0.0),
        ] {
            if let Ok(mut part) = seen.get_mut(part) {
                part.set_if_neq(if shown {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
        let roll = Vec2::Y * scroll.size.y * 0.5;
        let by = Vec2::Y * -LIFT * pose.lift + (slot.to_bag + roll) * pose.away;
        form.translation = Val2::px(by.x, by.y);
        form.scale = Vec2::splat(1.0 - 0.72 * pose.away);
    }
}

fn go_on(
    time: Res<Time>,
    mut commands: Commands,
    mut kit: Kit,
    choices: Res<RewardChoices>,
    taken: Option<ResMut<Taken>>,
    slots: Query<(&Hanging, &Unroll)>,
    mut next: ResMut<NextState<AppState>>,
) {
    let Some(mut taken) = taken else { return };
    if taken.secs == 0.0
        && let Some((slot, scroll)) = slots
            .iter()
            .find(|(s, _)| choices.selected == Some(s.index))
    {
        commands
            .entity(scroll.sheet)
            .with_children(|sheet| press_seal(sheet, &mut kit, slot.seal));
    }
    taken.secs += time.delta_secs().min(0.05);
    if taken.secs >= OVER {
        next.set(taken.to);
    }
}

/// The hero's own seal on what he takes.
fn press_seal(paper: &mut ChildSpawnerCommands, kit: &mut Kit, at: Rect) {
    pieces::splash(paper, kit, at, Drawn::after(STAMPED, 0.10));
    paper
        .spawn((
            Node {
                justify_content: JustifyContent::Center,
                ..node(at)
            },
            pieces::pressed_after(0.0),
        ))
        .with_children(|place| {
            pieces::stamp(place, kit, "逍遥", at.width(), ());
        });
}

#[cfg(test)]
#[path = "reward_tests.rs"]
mod tests;
