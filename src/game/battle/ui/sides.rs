//! Who fights, and how they are: the hero's plate as the map shows it, the foe's facing it, and the companions.

use bevy::prelude::*;

use super::{
    super::{
        Affix, BattleFeel, BattleState, CLOSING, EncounterKind, EnemyStatuses, MIASMA_BITE,
        MOMENTUM_MAX, Phase, feel::Target, rules::Answer,
    },
    Bearing, Foresight, HAZE, around, at, hollow,
    intent::range,
    layout::{Layout, layout},
    nature,
};
use crate::game::{
    core::PlayerStats,
    journey::{BossKind, Companion},
    roguelike::{
        RunCampTactic, RunState,
        cast::companion_model,
        event::portrait,
        hud::{self, Plate, Ring, Vital},
        page::name_of,
        skill::Element,
    },
    state::AppState,
    ui::{
        Canvas, GOLD, HEALTH, INK, JADE, PAPER, SPIRIT, TEXT, Tooltip, VERMILION,
        ink::{After, Brush, Drawn, Drying, Facing, Foreseen, Kit, Level, Tone},
        pieces,
    },
};

/// Everything that stays on screen for the whole fight.
#[derive(Component)]
pub(super) struct Plates;

/// What stands in the third row of the hero's plate.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sign {
    /// One of the drops of ink that fill with his momentum.
    Drop(u32),
    /// The ward that takes blows before he does.
    Ward,
    /// The foe's own force, ready to be given back.
    Counter,
}

#[derive(Component)]
pub(super) struct WardNumber;

/// The haze around the hero: how many layers are shown.
#[derive(Component)]
pub(super) struct Haze(u8);

#[derive(Component)]
pub(super) struct HazeNumber;

/// Health of the foe: the gauge, and the number beside it.
#[derive(Component)]
pub(super) struct FoeHealth;

#[derive(Component)]
pub(super) struct FoeFace;

/// One of the marks for how much the foe's stance has taken, the first next to its face.
#[derive(Component)]
pub(super) struct Mark(u8);

/// All of the marks, and what stands there instead while the foe is open.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Stance {
    Holds,
    Open,
}

#[derive(Component)]
pub(super) struct Afflictions(EnemyStatuses);

#[derive(Component)]
pub(super) struct Friend {
    who: Companion,
    /// What she adds this turn, if she does anything.
    adds: Option<String>,
}

/// Where a companion's number is written.
#[derive(Component)]
pub(super) struct Word;

fn scope() -> impl Bundle {
    (Plates, DespawnOnExit(AppState::Battle))
}

/// Nobody can do anything any more.
fn over(state: &BattleState) -> bool {
    matches!(state.phase, Phase::Won | Phase::Lost | Phase::Fled)
}

/// Puts the two sides on the screen, and again when it is held another way.
pub(super) fn stand(
    mut commands: Commands,
    mut kit: Kit,
    canvas: Res<Canvas>,
    state: Res<BattleState>,
    run: Res<RunState>,
    plates: Query<Entity, With<Plates>>,
) {
    if over(&state) || !plates.is_empty() && !canvas.is_changed() {
        return;
    }
    for plate in &plates {
        commands.entity(plate).despawn();
    }
    let layout = layout(&canvas);
    hero(&mut commands, &mut kit, &canvas, &state);
    foe(&mut commands, &mut kit, &layout, &state);
    let party = run.party_companions();
    if let Some(last) = party.len().checked_sub(1) {
        beside(
            &mut commands,
            &mut kit,
            layout.friends[0],
            layout.friends[last],
        );
    }
    for (i, who) in party.iter().enumerate() {
        friend(&mut commands, &mut kit, layout.friends[i], *who, i);
    }
}

/// The ink that the companions' portraits stand on, from the first to the last.
fn beside(commands: &mut Commands, kit: &mut Kit, first: Rect, last: Rect) {
    let ground = kit.paint(Brush::Dab, INK.with_alpha(0.66));
    let room = Rect::from_corners(
        first.min - Vec2::new(24.0, 6.0),
        last.max + Vec2::new(34.0, 2.0),
    );
    commands.spawn((scope(), ground, Drawn::after(0.05, 0.35), at(room)));
}

/// When the fight is over and the last blow has been counted, the end belongs to the picture alone.
pub(super) fn leave(
    mut commands: Commands,
    state: Res<BattleState>,
    plates: Query<Entity, (With<Plates>, Without<Drying>)>,
) {
    const COUNTED: f32 = 0.35;
    if over(&state) && state.timer < CLOSING - COUNTED {
        for plate in &plates {
            commands.entity(plate).insert(Drying::within(0.25));
        }
    }
}

fn hero(commands: &mut Commands, kit: &mut Kit, canvas: &Canvas, state: &BattleState) {
    hud::vitals(commands, kit, canvas.narrow(), scope(), |row, kit| {
        row.spawn((
            Interaction::default(),
            Tooltip("气势：出剑、施法都会攒，三滴攒满便能使出绝技".into()),
            Node {
                column_gap: Val::Px(2.0),
                ..default()
            },
        ))
        .with_children(|drops| {
            for i in 0..MOMENTUM_MAX {
                drops.spawn((
                    Sign::Drop(i),
                    kit.icon("drop", 27.0, faint(PAPER)),
                    Tone(faint(PAPER)),
                    Bearing::REST,
                    UiTransform::default(),
                ));
            }
        });
        row.spawn((
            Sign::Ward,
            Interaction::default(),
            Tooltip("灵光护身：先替你挨打，散尽了才伤到你".into()),
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(4.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|ward| {
            ward.spawn(kit.icon("guard", 26.0, SPIRIT));
            ward.spawn((WardNumber, kit.words("", 19.0, TEXT)));
        });
        row.spawn((
            Sign::Counter,
            Interaction::default(),
            Tooltip("借到了它的力：下一次出手多伤一半，过了这回合就没了".into()),
            Bearing::REST.breathing(0.10),
            UiTransform::default(),
            Node {
                display: Display::None,
                ..default()
            },
        ))
        .with_child(kit.icon("counter", 29.0, GOLD));
        row.spawn((
            Haze(0),
            Interaction::default(),
            Tooltip("".into()),
            Bearing::REST,
            UiTransform::default(),
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(3.0),
                display: Display::None,
                ..default()
            },
        ))
        .with_children(|haze| {
            haze.spawn(kit.icon("miasma", 29.0, HAZE));
            haze.spawn((HazeNumber, kit.words("", 19.0, TEXT)));
        });
        if let Some(tactic) = state.run_camp_tactic {
            row.spawn((Interaction::default(), Tooltip(last_night(tactic).into())))
                .with_child(kit.icon("camp", 26.0, JADE));
        }
    });
}

/// What the evening at the fire still does for him.
fn last_night(tactic: RunCampTactic) -> &'static str {
    match tactic {
        RunCampTactic::Breath => "昨夜守着火吐纳：出手重一分，挨打轻一分",
        RunCampTactic::SwordGuard => "昨夜拆招到深更：出剑多伤三点，绝技多伤四点",
        RunCampTactic::LingerWard => "灵儿的护念还在：每次挨打少伤三点",
        RunCampTactic::SpiritFocus => "南瑶替你凝过灵纹：仙术多伤三点，御守多回两点灵力",
    }
}

fn faint(colour: Color) -> Color {
    colour.with_alpha(0.22)
}

fn foe(commands: &mut Commands, kit: &mut Kit, layout: &Layout, state: &BattleState) {
    let enemy = &state.enemy;
    let boss = matches!(state.encounter_kind, EncounterKind::Boss(_));
    let own = layout.foe.size();
    let ring = own.y.min(112.0);
    let inset = ring + 8.0;
    // beside the seal on its portrait
    let aside = if rank(state).is_some() { 14.0 } else { 0.0 };
    let ground = kit.paint_facing(Facing::Left, Brush::Stroke, INK.with_alpha(0.78));
    commands
        .spawn((
            scope(),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(4.0),
                padding: UiRect {
                    left: Val::Px(26.0),
                    right: Val::Px(inset),
                    ..default()
                },
                ..at(layout.foe)
            },
        ))
        .with_children(|plate| {
            plate.spawn((
                ground,
                Drawn::after(0.0, 0.35),
                Node {
                    right: Val::Px(inset - 74.0),
                    left: Val::Px(-14.0),
                    ..around(0.0)
                },
            ));
            foe_face(plate, kit, state, ring, boss);
            plate
                .spawn(Node {
                    flex_direction: FlexDirection::RowReverse,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    height: Val::Px(34.0),
                    ..default()
                })
                .with_children(|first| {
                    first.spawn((
                        kit.title(enemy.name.clone(), 30.0, TEXT),
                        TextLayout::no_wrap(),
                    ));
                    first.spawn((
                        Afflictions(EnemyStatuses::default()),
                        Node {
                            flex_direction: FlexDirection::RowReverse,
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                    ));
                });
            plate
                .spawn(Node {
                    flex_direction: FlexDirection::RowReverse,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|second| {
                    let level = enemy.hp as f32 / enemy.max_hp.max(1) as f32;
                    let bar = kit.gauge_facing(Facing::Left, HEALTH, level);
                    second
                        .spawn((
                            FoeHealth,
                            bar,
                            Foreseen::default(),
                            Node {
                                width: Val::Px((own.x - inset - 96.0).min(236.0)),
                                height: Val::Px(20.0),
                                ..default()
                            },
                        ))
                        .with_children(|bar| {
                            if boss {
                                // here it changes its shape
                                bar.spawn((
                                    BackgroundColor(INK),
                                    Node {
                                        width: Val::Px(3.0),
                                        left: Val::Percent(50.0),
                                        top: Val::Px(1.0),
                                        bottom: Val::Px(1.0),
                                        position_type: PositionType::Absolute,
                                        ..default()
                                    },
                                ));
                            }
                        });
                    second.spawn(Node::default()).with_children(|number| {
                        number.spawn(pieces::touch(kit));
                        number.spawn((FoeHealth, kit.words("", 18.0, TEXT), TextLayout::no_wrap()));
                    });
                });
            plate
                .spawn(Node {
                    flex_direction: FlexDirection::RowReverse,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    height: Val::Px(28.0),
                    margin: UiRect::right(Val::Px(aside)),
                    ..default()
                })
                .with_children(|third| {
                    let room = own.x - inset - aside - 26.0 - WEAK_SPOTS;
                    stance(third, kit, state.tactics.limit, room);
                    weak_spots(third, kit, enemy.weak);
                });
        });
}

fn foe_face(
    plate: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    state: &BattleState,
    ring: f32,
    boss: bool,
) {
    let edge = ring * 0.085;
    let ink = kit.paint_facing(
        Facing::Left,
        Brush::Enso,
        if boss { VERMILION } else { PAPER },
    );
    plate
        .spawn((
            FoeFace,
            Interaction::default(),
            Tooltip(format!("{}：{}", state.enemy.name, state.enemy.habit).into()),
            UiTransform::default(),
            Node {
                position_type: PositionType::Absolute,
                right: Val::ZERO,
                top: Val::ZERO,
                width: Val::Px(ring),
                height: Val::Px(ring),
                ..default()
            },
        ))
        .with_children(|face| {
            face.spawn((
                ImageNode::new(kit.assets.load(portrait(state.enemy.face))),
                Node {
                    border_radius: BorderRadius::MAX,
                    ..around(-edge)
                },
            ));
            face.spawn((ink, Drawn::after(0.1, 0.5), around(0.0)));
            if let Some((icon, about)) = rank(state) {
                face.spawn((
                    ImageNode::new(kit.assets.load("ui/paper/seal.webp")),
                    Interaction::default(),
                    Tooltip(about.into()),
                    UiTransform::from_rotation(Rot2::degrees(-6.0)),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(-14.0),
                        bottom: Val::Px(-2.0),
                        width: Val::Px(42.0),
                        height: Val::Px(42.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .with_child(kit.icon(icon, 29.0, PAPER));
            }
        });
}

/// Icon and meaning of the seal on a foe that stands out.
fn rank(state: &BattleState) -> Option<(&'static str, &'static str)> {
    if let EncounterKind::Boss(boss) = state.encounter_kind {
        return Some((
            "boss",
            match boss {
                BossKind::DreamEclipse => "它没有自己的脸。伤到一半，它会换一副样子",
                _ => "此地最难缠的对手。伤到一半，它会使出真本事",
            },
        ));
    }
    Some(match state.enemy.affix? {
        Affix::Fierce => ("attack", "它比同类凶得多：出手重四分之一"),
        Affix::Scaled => ("defence", "它一身硬鳞：每次少伤三点"),
        Affix::Bloodthirsty => ("health", "它吃得太饱：气血多四分之一"),
    })
}

/// How much the strokes that count a stance lean.
const LEAN: f32 = -74.0;

/// One stroke of a tally, `wide` with the space beside it.
pub(super) fn tally(
    row: &mut ChildSpawnerCommands,
    kit: &mut Kit,
    wide: f32,
    colour: Color,
    more: impl Bundle,
) {
    const LONG: f32 = 25.0;
    let thick = (wide * 0.78).clamp(8.0, 12.0);
    let paint = kit.paint_facing(Facing::Left, Brush::Dab, colour);
    row.spawn(Node {
        width: Val::Px(wide),
        height: Val::Px(LONG),
        flex_shrink: 0.0,
        ..default()
    })
    .with_child((
        paint,
        more,
        UiTransform::from_rotation(Rot2::degrees(LEAN)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((wide - LONG) * 0.5),
            top: Val::Px((LONG - thick) * 0.5),
            width: Val::Px(LONG),
            height: Val::Px(thick),
            ..default()
        },
    ));
}

/// The stance fits into `room`, however much the foe can take.
fn stance(row: &mut ChildSpawnerCommands, kit: &mut Kit, limit: u8, room: f32) {
    let wide = (room / limit as f32).min(16.0);
    row.spawn((
        Stance::Holds,
        Interaction::default(),
        Tooltip(
            "架势：出剑添一格，仙术添两格，打中弱点再添一格。\
             填满便散，它这回合动不了，下一击还多伤一半"
                .into(),
        ),
        Node {
            flex_direction: FlexDirection::RowReverse,
            align_items: AlignItems::Center,
            ..default()
        },
    ))
    .with_children(|marks| {
        for i in 0..limit {
            let drawn = Drawn::after(0.25 + 0.03 * i as f32, 0.15);
            let mark = (Mark(i), Tone(faint(PAPER)), drawn);
            tally(marks, kit, wide, faint(PAPER), mark);
        }
    });
    row.spawn((
        Stance::Open,
        Interaction::default(),
        Tooltip("架势散了：它这一手使不出来，你的下一击多伤一半".into()),
        Bearing::REST.breathing(0.10),
        UiTransform::default(),
        Node {
            display: Display::None,
            ..default()
        },
    ))
    .with_child(kit.icon("broken", 32.0, GOLD));
}

/// What they take of the row, with the space before them.
const WEAK_SPOTS: f32 = 98.0;

fn weak_spots(row: &mut ChildSpawnerCommands, kit: &mut Kit, weak: [Element; 2]) {
    let names = weak.map(|element| nature(element).1);
    row.spawn((
        Interaction::default(),
        Tooltip(
            format!(
                "它怕{}和{}：这两路仙术多伤四分之一，也更快打散它的架势",
                names[0], names[1]
            )
            .into(),
        ),
        Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(4.0),
            ..default()
        },
    ))
    .with_children(|weakness| {
        weakness.spawn(pieces::touch(kit));
        weakness.spawn(kit.title("畏", 22.0, PAPER));
        for element in weak {
            weakness.spawn(kit.icon(nature(element).0, 27.0, element.color().mix(&PAPER, 0.25)));
        }
    });
}

fn friend(commands: &mut Commands, kit: &mut Kit, place: Rect, who: Companion, i: usize) {
    let model = companion_model(who);
    let name = name_of(model);
    let about = match who {
        Companion::Linger => format!("{name}：它动过手之后，她替你补回气血"),
        Companion::SwordSister => format!("{name}：你伤到它，她便补上一剑"),
        Companion::SpiritWitch => format!("{name}：每回合摇响铜铃，替你回一点灵力"),
    };
    let edge = place.width() * 0.085;
    let ink = kit.paint(Brush::Enso, hollow(PAPER));
    let (face, ring) = (
        Lit(Color::WHITE, Color::srgb(0.50, 0.52, 0.52)),
        Lit(PAPER, faint(PAPER)),
    );
    commands
        .spawn((
            scope(),
            Friend { who, adds: None },
            Interaction::default(),
            Tooltip(about.into()),
            Node {
                justify_content: JustifyContent::Center,
                ..at(Rect::from_corners(
                    place.min,
                    place.min + Vec2::splat(place.width()),
                ))
            },
        ))
        .with_children(|friend| {
            friend.spawn((
                ImageNode::new(kit.assets.load(portrait(model))).with_color(hollow(face.1)),
                Tone(face.1),
                face,
                After(0.1 + 0.06 * i as f32),
                Node {
                    border_radius: BorderRadius::MAX,
                    ..around(-edge)
                },
            ));
            friend.spawn((
                ink,
                Tone(ring.1),
                ring,
                Drawn::after(0.1 + 0.06 * i as f32, 0.35),
                around(0.0),
            ));
            friend.spawn((
                Word,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Percent(84.0),
                    ..default()
                },
            ));
        });
}

/// The colour of a piece of a companion who will do something, and of one who has nothing to do right now.
#[derive(Component, Clone, Copy)]
pub(super) struct Lit(Color, Color);

fn part(now: i32, max: i32) -> f32 {
    now as f32 / max.max(1) as f32
}

/// Shows how the hero is, and what the chosen command would cost both sides. A blow counts from the moment it
/// lands.
#[allow(clippy::type_complexity)]
pub(super) fn update(
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    ahead: Res<Foresight>,
    mut plate: Plate,
    mut losses: Query<(&mut Foreseen, Option<&Vital>)>,
    mut ward: Query<&mut Text, (With<WardNumber>, Without<Vital>)>,
    mut signs: Query<(&Sign, Option<&mut Tone>, Option<&mut Bearing>, &mut Node), Without<Ring>>,
    leaving: Query<(), (With<Plates>, With<Drying>)>,
) {
    if !leaving.is_empty() {
        return;
    }
    let hp = stats.hp + feel.pending_damage(Target::Hero);
    plate.show(&stats, hp.min(stats.max_hp));

    let forecast = ahead.coming();
    for (mut loss, vital) in &mut losses {
        let ((least, most), max) = match vital {
            Some(Vital::Hp) => {
                let (least, most) = forecast.haze;
                let loss = match forecast.answer {
                    Answer::Blow(few, many) => (few + least, many + most),
                    _ => (least, most),
                };
                (loss, stats.max_hp)
            }
            Some(Vital::Mp) => ((forecast.cost, forecast.cost), stats.max_mp),
            None => {
                let (least, most) = forecast.follow.unwrap_or_default();
                let blow = (forecast.blow.0 + least, forecast.blow.1 + most);
                (blow, state.enemy.max_hp)
            }
        };
        loss.set_if_neq(Foreseen {
            least: part(least, max),
            most: part(most, max),
        });
    }

    for mut text in &mut ward {
        text.set_if_neq(Text(state.player_shield.to_string()));
    }
    let shown = |yes: bool| if yes { Display::Flex } else { Display::None };
    for (sign, tone, bearing, mut node) in &mut signs {
        let display = match sign {
            Sign::Drop(i) => {
                let full = state.momentum > *i;
                let colour = if full { GOLD } else { faint(PAPER) };
                if let (Some(mut tone), Some(mut bearing)) = (tone, bearing)
                    && tone.set_if_neq(Tone(colour))
                    && full
                {
                    // it falls into place
                    bearing.now = Vec2::new(1.7, 6.0);
                }
                Display::Flex
            }
            Sign::Ward => shown(state.player_shield > 0),
            Sign::Counter => shown(state.tactics.riposte && state.phase == Phase::Menu),
        };
        if node.display != display {
            node.display = display;
        }
    }
}

/// Shows how thick the haze is that the hero breathes.
pub(super) fn cloud(
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    mut signs: Query<(&mut Haze, &mut Tooltip, &mut Bearing, &mut Node)>,
    mut numbers: Query<&mut Text, With<HazeNumber>>,
) {
    if feel.pending_damage(Target::Enemy) > 0 {
        return;
    }
    let layers = state.miasma;
    for (mut haze, mut about, mut bearing, mut node) in &mut signs {
        if haze.0 == layers {
            continue;
        }
        if haze.0 < layers {
            // it closes in
            bearing.now = Vec2::new(1.7, 0.0);
        }
        haze.0 = layers;
        about.0 = breathing(layers, state.enemy.weak).into();
        node.display = if layers > 0 {
            Display::Flex
        } else {
            Display::None
        };
        for mut text in &mut numbers {
            text.0 = layers.to_string();
        }
    }
}

/// What the haze does to him, and what helps.
fn breathing(layers: u8, weak: [Element; 2]) -> String {
    let [one, other] = weak.map(|element| nature(element).1);
    format!(
        "瘴气：每回合蚀去你 {} 点气血，御守也挡不住。{one}和{other}能吹薄一层，打散它的架势便散尽",
        MIASMA_BITE * i32::from(layers)
    )
}

/// Shows how the foe is. Its face flinches with it.
pub(super) fn update_foe(
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    mut gauges: Query<&mut Level, With<FoeHealth>>,
    mut numbers: Query<&mut Text, With<FoeHealth>>,
    mut faces: Query<&mut UiTransform, With<FoeFace>>,
) {
    let enemy = &state.enemy;
    let hp = (enemy.hp + feel.pending_damage(Target::Enemy)).clamp(0, enemy.max_hp);
    for mut level in &mut gauges {
        level.set_if_neq(Level(part(hp, enemy.max_hp)));
    }
    for mut text in &mut numbers {
        text.set_if_neq(Text(format!("{hp}/{}", enemy.max_hp)));
    }
    let pose = feel.pose(Target::Enemy);
    let to = Val2::px(
        pose.recoil * 0.16 + pose.tremor.x * 0.5,
        pose.tremor.y * 0.5,
    );
    for mut form in &mut faces {
        if form.translation != to {
            form.translation = to;
        }
    }
}

/// How the marks look: how many are filled, how many the chosen command would fill, and the seconds since they
/// burst.
#[derive(Default)]
pub(super) struct Marks {
    filled: u8,
    breaks: u32,
    burst: Option<f32>,
}

/// Seconds that bursting marks fly.
const BURST: f32 = 0.55;

/// Fills the marks of the foe's stance, and lets them burst when it breaks.
#[allow(clippy::type_complexity)]
pub(super) fn mark(
    time: Res<Time>,
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    ahead: Res<Foresight>,
    mut now: Local<Marks>,
    mut marks: Query<(&Mark, &mut Tone, &mut UiTransform)>,
    mut stances: Query<(&Stance, &mut Node)>,
) {
    let tactics = &state.tactics;
    if tactics.breaks < now.breaks {
        *now = Marks::default();
    }
    if feel.pending_damage(Target::Enemy) == 0 {
        now.filled = tactics.pressure;
        if tactics.breaks > now.breaks {
            now.breaks = tactics.breaks;
            now.burst = Some(0.0);
        }
    }
    if let Some(age) = now.burst.as_mut() {
        *age += time.delta_secs();
        if *age > BURST {
            now.burst = None;
        }
    }
    let open = tactics.broken || tactics.exposed;
    let coming = ahead.coming().pressure;
    let breath = 0.5 + 0.5 * (time.elapsed_secs() * 5.0).sin();
    for (mark, mut tone, mut form) in &mut marks {
        let calm = Rot2::degrees(LEAN);
        let (colour, bearing) = if let Some(age) = now.burst {
            // apart, away from the face
            let t = EaseFunction::CubicOut.sample_clamped(age / BURST);
            let way = Vec2::from_angle(mark.0 as f32 * 2.4 + 1.0) * Vec2::new(46.0, 30.0) * t;
            let bearing = UiTransform {
                translation: Val2::px(way.x, way.y),
                scale: Vec2::splat(1.5 - 0.7 * t),
                rotation: Rot2::degrees(LEAN + 160.0 * t),
            };
            (GOLD.with_alpha(1.0 - t * t), bearing)
        } else if mark.0 < now.filled {
            (GOLD, UiTransform::from_rotation(calm))
        } else if mark.0 < now.filled + coming {
            let colour = faint(PAPER).mix(&GOLD, 0.25 + 0.55 * breath);
            (colour, UiTransform::from_rotation(calm))
        } else {
            (faint(PAPER), UiTransform::from_rotation(calm))
        };
        tone.set_if_neq(Tone(colour));
        form.set_if_neq(bearing);
    }
    for (stance, mut node) in &mut stances {
        let there = match stance {
            Stance::Holds => !open || now.burst.is_some() || now.filled == tactics.limit,
            Stance::Open => open && now.burst.is_none() && now.filled < tactics.limit,
        };
        let display = if there { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

/// What gnaws at the foe, and for how many more turns.
pub(super) fn afflict(
    mut commands: Commands,
    kit: Kit,
    feel: Res<BattleFeel>,
    state: Res<BattleState>,
    mut rows: Query<(Entity, &mut Afflictions)>,
) {
    if feel.pending_damage(Target::Enemy) > 0 {
        return;
    }
    let now = state.statuses;
    for (entity, mut shown) in &mut rows {
        if shown.0 == now {
            continue;
        }
        shown.0 = now;
        commands
            .entity(entity)
            .despawn_related::<Children>()
            .with_children(|row| {
                for (icon, colour, turns, about) in afflictions(&now) {
                    row.spawn((
                        Interaction::default(),
                        Tooltip(about.into()),
                        Bearing::from(1.6, 0.0),
                        UiTransform::default(),
                        Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(2.0),
                            ..default()
                        },
                    ))
                    .with_children(|sign| {
                        sign.spawn(kit.icon(icon, 26.0, colour));
                        if turns > 0 {
                            sign.spawn(kit.words(turns.to_string(), 19.0, TEXT));
                        }
                    });
                }
            });
    }
}

/// Icon, colour, turns and meaning of everything that the foe suffers from.
fn afflictions(now: &EnemyStatuses) -> Vec<(&'static str, Color, u8, String)> {
    let mut all = Vec::new();
    if now.poison.turns > 0 {
        let (each, turns) = (
            now.poison.damage * now.poison.stacks as i32,
            now.poison.turns,
        );
        all.push((
            "poison",
            Color::srgb(0.72, 0.88, 0.34),
            turns,
            format!("中毒：动手前先掉 {each} 点气血，还有 {turns} 回合"),
        ));
    }
    if now.burn.turns > 0 {
        let (each, turns) = (now.burn.damage, now.burn.turns);
        all.push((
            "burn",
            Color::srgb(1.0, 0.58, 0.24),
            turns,
            format!("灼烧：动手之后掉 {each} 点气血，还有 {turns} 回合"),
        ));
    }
    if now.frozen {
        let colour = Element::Ice.color();
        all.push(("freeze", colour, 0, "冻住了：这回合动不了".into()));
    }
    if now.stunned {
        let colour = Element::Thunder.color().mix(&PAPER, 0.3);
        all.push(("stun", colour, 0, "震住了：这回合动不了".into()));
    }
    all
}

/// What a companion adds if the hero does what he has chosen.
fn addition(
    who: Companion,
    state: &BattleState,
    stats: &PlayerStats,
    run: &RunState,
    ahead: &Foresight,
) -> Option<String> {
    let forecast = ahead.coming();
    let struck = matches!(forecast.answer, Answer::Blow(_, most) if most > 0);
    let hurt = struck || forecast.haze.1 > 0;
    match who {
        _ if state.enemy.hp <= 0 => None,
        Companion::Linger if stats.hp < stats.max_hp || hurt => {
            Some(format!("+{}", 5 + run.qingyuan.max(0) / 3))
        }
        Companion::SwordSister => {
            let (least, most) = forecast.follow?;
            Some(range(least, most))
        }
        Companion::SpiritWitch if stats.mp < stats.max_mp => Some("+4".into()),
        _ => None,
    }
}

/// Lights up the companions who will act, with what they will do.
pub(super) fn befriend(
    mut commands: Commands,
    kit: Kit,
    state: Res<BattleState>,
    stats: Res<PlayerStats>,
    run: Res<RunState>,
    ahead: Res<Foresight>,
    mut friends: Query<(&mut Friend, &Children)>,
    mut parts: Query<(&Lit, &mut Tone)>,
    words: Query<Entity, With<Word>>,
) {
    if state.phase != Phase::Menu {
        return;
    }
    for (mut friend, inside) in &mut friends {
        let adds = addition(friend.who, &state, &stats, &run, &ahead);
        for piece in inside.iter() {
            if let Ok((lit, mut tone)) = parts.get_mut(piece) {
                tone.set_if_neq(Tone(if adds.is_some() { lit.0 } else { lit.1 }));
            }
        }
        if friend.adds == adds {
            continue;
        }
        let colour = match friend.who {
            Companion::Linger => Color::srgb(0.56, 0.90, 0.58),
            Companion::SwordSister => Color::srgb(0.80, 0.84, 1.0),
            Companion::SpiritWitch => Color::srgb(0.42, 0.80, 0.94),
        };
        for word in inside.iter().filter_map(|child| words.get(child).ok()) {
            commands
                .entity(word)
                .despawn_related::<Children>()
                .with_children(|word| {
                    if let Some(adds) = &adds {
                        pieces::edged(word, &kit, adds.clone(), 22.0, colour, ());
                    }
                });
        }
        friend.adds = adds;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        battle::{TimedDamageStatus, rules::Command, tests::status_test_state},
        core::Rng,
    };

    #[test]
    fn afflictions_say_how_long_they_last() {
        let statuses = EnemyStatuses {
            poison: TimedDamageStatus {
                damage: 3,
                turns: 2,
                stacks: 2,
            },
            frozen: true,
            ..default()
        };
        let told = afflictions(&statuses);
        assert_eq!(told.len(), 2);
        assert_eq!((told[0].0, told[0].2), ("poison", 2));
        assert!(told[0].3.contains("6 点"), "{}", told[0].3);
        assert_eq!(told[1].0, "freeze");
        assert!(afflictions(&EnemyStatuses::default()).is_empty());
    }

    #[test]
    fn the_haze_says_what_it_takes_and_what_thins_it() {
        let told = breathing(3, [Element::Fire, Element::Wind]);
        for word in ["9 点", "火和风", "架势"] {
            assert!(told.contains(word), "{told}");
        }
    }

    #[test]
    fn companions_say_only_what_they_will_do() {
        let state = status_test_state(EncounterKind::Random);
        let mut stats = PlayerStats::default();
        let run = RunState::new(&mut Rng::default());
        let mut ahead = Foresight {
            chosen: Some(Command::Attack),
            ..default()
        };
        let adds =
            |who, stats: &PlayerStats, ahead: &Foresight| addition(who, &state, stats, &run, ahead);
        assert_eq!(adds(Companion::Linger, &stats, &ahead), None);
        assert_eq!(adds(Companion::SwordSister, &stats, &ahead), None);
        assert_eq!(adds(Companion::SpiritWitch, &stats, &ahead), None);

        ahead.forecast.answer = Answer::Blow(4, 9);
        ahead.forecast.follow = Some((6, 10));
        stats.mp -= 1;
        assert!(adds(Companion::Linger, &stats, &ahead).is_some());
        assert_eq!(
            adds(Companion::SwordSister, &stats, &ahead).as_deref(),
            Some("6–10")
        );
        assert_eq!(
            adds(Companion::SpiritWitch, &stats, &ahead).as_deref(),
            Some("+4")
        );
    }
}
