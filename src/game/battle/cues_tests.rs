use super::super::{
    BattleLesson, BossKind, ENEMIES, EncounterKind, boss_def, feel::HitCue,
    tests::status_test_state,
};
use super::*;
use crate::game::{
    Rng,
    roguelike::skill::SkillId,
    sound::{Cue, tests},
};

/// A fight that has been going on for a frame, waiting for a command.
fn fight(skills: &[SkillId]) -> App {
    let mut app = App::new();
    let mut run = RunState::new(&mut Rng(7));
    run.skills = skills.to_vec();
    let mut state = status_test_state(EncounterKind::Random);
    (state.phase, state.player_action) = (Phase::Menu, None);
    app.insert_resource(state)
        .insert_resource(run)
        .init_resource::<PlayerStats>()
        .init_resource::<BattleFeel>()
        .init_resource::<BattleStreakState>()
        .init_resource::<Sound>()
        .add_systems(Update, listen);
    app.update();
    app
}

/// Lets a frame pass after `change` and tells what was asked for in it.
fn hear(app: &mut App, change: impl FnOnce(&mut BattleState)) -> Vec<Cue> {
    app.world_mut().resource_mut::<Sound>().cues.clear();
    change(&mut app.world_mut().resource_mut::<BattleState>());
    app.update();
    app.world().resource::<Sound>().cues.clone()
}

fn names(cues: &[Cue]) -> Vec<&'static str> {
    let names: Vec<_> = cues.iter().map(|cue| cue.name).collect();
    for name in &names {
        assert!(tests::exists("effect", name), "{name}");
    }
    names
}

fn command(action: PlayerAction) -> impl FnOnce(&mut BattleState) {
    move |state| {
        state.phase = Phase::PlayerActing;
        state.player_action = Some(action);
        state.timer = 0.72;
    }
}

fn enemy_turn(intent: EnemyIntent) -> impl FnOnce(&mut BattleState) {
    move |state| {
        state.phase = Phase::EnemyActing;
        state.player_action = None;
        state.executing_intent = intent;
        let waits = [
            EnemyIntent::Charge,
            EnemyIntent::Gather,
            EnemyIntent::Spread,
        ];
        state.enemy_attacked = !waits.contains(&intent);
        (state.phase_duration, state.timer) = (0.6, 0.6);
    }
}

/// A blow becomes visible this frame.
fn strike(app: &mut App, target: Target, weight: Weight) -> Vec<Cue> {
    hit(app, target, weight, false)
}

fn hit(app: &mut App, target: Target, weight: Weight, kill: bool) -> Vec<Cue> {
    let mut feel = app.world_mut().resource_mut::<BattleFeel>();
    feel.take_fired_impacts();
    feel.queue(HitCue {
        target,
        weight,
        damage: 5,
        kill,
        delay: 0.0,
    });
    // long enough for the freeze of an earlier blow to pass
    feel.advance(0.5);
    hear(app, |_| {})
}

/// The battle's clock goes on without a blow.
fn wait(app: &mut App, seconds: f32) -> Vec<Cue> {
    let mut feel = app.world_mut().resource_mut::<BattleFeel>();
    feel.take_fired_impacts();
    feel.advance(seconds);
    hear(app, |_| {})
}

#[test]
fn a_fight_opens_with_steel_and_the_voice_of_the_enemy() {
    let app = fight(&[]);
    let sound = app.world().resource::<Sound>();
    assert_eq!(names(&sound.cues), ["draw", "roar_ghost"]);
    assert_eq!(sound.fight, Fight::Even);
}

#[test]
fn moving_in_the_menu_ticks_and_a_refused_command_sounds_refused() {
    let mut app = fight(&[]);
    assert_eq!(names(&hear(&mut app, |s| s.menu_index = 1)), ["ui_move"]);
    assert_eq!(names(&hear(&mut app, |s| s.skill_menu = true)), ["page"]);
    assert_eq!(names(&hear(&mut app, |s| s.skill_cursor = 1)), ["ui_move"]);
    let refused = hear(&mut app, |s| s.refused += 1);
    assert_eq!(names(&refused), ["ui_cancel"]);
    let advised = hear(&mut app, |s| s.lesson = Some(BattleLesson::Heavy));
    assert_eq!(names(&advised), Vec::<&str>::new());
}

#[test]
fn the_sword_is_loudest_in_the_air_just_before_it_lands() {
    let mut app = fight(&[]);
    let cues = hear(&mut app, command(PlayerAction::Attack));
    assert_eq!(names(&cues), ["whoosh"]);
    let contact = feel::contact_delay(app.world().resource::<BattleState>(), PlayerAction::Attack);
    assert!(cues[0].lands && (contact - 0.06..contact).contains(&cues[0].delay));
}

#[test]
fn heavier_blows_sound_heavier() {
    let mut app = fight(&[]);
    hear(&mut app, command(PlayerAction::Attack));
    for (weight, name) in [
        (Weight::Normal, "hit_light"),
        (Weight::Heavy, "hit_heavy"),
        (Weight::Crit, "hit_crit"),
    ] {
        let cues = strike(&mut app, Target::Enemy, weight);
        assert_eq!(names(&cues), [name]);
    }
}

#[test]
fn armour_rings_and_a_broken_stance_shatters_on_contact() {
    let mut app = fight(&[]);
    let start = hear(&mut app, |state| {
        command(PlayerAction::Attack)(state);
        state.tactics.breaks += 1;
        state.tactics.last_hit.resisted = true;
    });
    assert_eq!(names(&start), ["broken", "whoosh"]);
    let contact = feel::contact_delay(app.world().resource::<BattleState>(), PlayerAction::Attack);
    assert!((start[0].delay - contact).abs() < 0.001);
    let blow = strike(&mut app, Target::Enemy, Weight::Normal);
    assert_eq!(names(&blow), ["parry"]);
}

#[test]
fn a_spell_lands_in_its_element_and_the_companion_with_a_plain_blow() {
    let mut app = fight(&[SkillId::FrostLance]);
    let cast = hear(&mut app, command(PlayerAction::Spell));
    assert_eq!(names(&cast), ["cast_ice"]);
    let own = strike(&mut app, Target::Enemy, Weight::Heavy);
    assert_eq!(names(&own), ["hit_ice", "hit_heavy"]);
    let companion = strike(&mut app, Target::Enemy, Weight::Normal);
    assert_eq!(names(&companion), ["hit_light"]);
}

#[test]
fn a_spell_of_many_strokes_is_heard_stroke_by_stroke() {
    let mut app = fight(&[SkillId::ThunderPrison]);
    hear(&mut app, |state| {
        command(PlayerAction::Spell)(state);
        state.spell_contact_secs = 0.34;
    });
    for (seconds, heard) in [(0.42, 0), (0.04, 1), (0.08, 0), (0.04, 1), (1.0, 0)] {
        let cues = wait(&mut app, seconds);
        assert_eq!(names(&cues), vec!["hit_thunder"; heard]);
    }
}

#[test]
fn a_hail_of_swords_or_stars_is_heard_from_the_word_on() {
    for (id, name) in [
        (SkillId::SwordArray, "swords"),
        (SkillId::Starfall, "stars"),
    ] {
        let mut app = fight(&[id]);
        let cues = hear(&mut app, command(PlayerAction::Spell));
        assert_eq!(names(&cues), [name]);
        assert_eq!(cues[0].delay, 0.0);
    }
}

#[test]
fn spells_that_protect_or_heal_sound_like_it() {
    for (id, name) in [
        (SkillId::MountainAegis, "shield"),
        (SkillId::WorldTreeBloom, "heal"),
    ] {
        let mut app = fight(&[id]);
        let cues = hear(&mut app, command(PlayerAction::Spell));
        assert_eq!(cues.last().map(|cue| cue.name), Some(name));
    }
}

#[test]
fn a_guarded_blow_rings_and_an_open_one_hurts() {
    let mut app = fight(&[]);
    let open = hear(&mut app, enemy_turn(EnemyIntent::Strike));
    assert_eq!(names(&open), ["cry_ghost", "whoosh"]);
    let hurt = strike(&mut app, Target::Hero, Weight::Heavy);
    assert_eq!(names(&hurt), ["hurt", "hit_heavy"]);

    let mut app = fight(&[]);
    let guarded = hear(&mut app, |state| {
        enemy_turn(EnemyIntent::Heavy)(state);
        state.guarded = true;
    });
    assert_eq!(names(&guarded), ["cry_ghost", "whoosh", "parry"]);
    let through = strike(&mut app, Target::Hero, Weight::Heavy);
    assert_eq!(names(&through), ["hurt"]);
    assert!(through[0].gain < hurt[0].gain);
}

#[test]
fn the_enemys_blow_sounds_like_what_is_seen_of_it() {
    for (kind, heard) in [
        (Some(Assault::Claws), &["claws"][..]),
        (Some(Assault::Fangs), &["bite"]),
        (Some(Assault::Palm), &["hit_wind"]),
        (Some(Assault::Slam(1.0)), &["hit_earth"]),
        (Some(Assault::Curse), &["cast_dark", "souls", "hit_dark"]),
        (
            Some(Assault::Art(SkillId::StormChain)),
            &["cast_thunder", "hit_thunder", "hit_thunder"],
        ),
        (Some(Assault::Blades), &["hit_sword", "hit_sword"]),
        (None, &["hit_sword"]),
    ] {
        let mut sound = Sound::default();
        assault(kind, 0.36, &mut sound);
        assert_eq!(names(&sound.cues), heard);
        assert!(sound.cues.iter().all(|cue| cue.lands));
    }
}

#[test]
fn the_haze_is_breathed_out_and_bites_until_it_is_blown_away() {
    let mut app = fight(&[SkillId::WindSpiral]);
    let mut turn = |change: fn(&mut BattleState)| names(&hear(&mut app, change));
    let risen = turn(|s| {
        enemy_turn(EnemyIntent::Charge)(s);
        (s.boss_phase2, s.miasma) = (true, 2);
    });
    assert_eq!(risen, ["ultimate", "roar_ghost", "haze"]);
    turn(|s| s.phase = Phase::Menu);
    let breathed = turn(|s| {
        enemy_turn(EnemyIntent::Spread)(s);
        s.miasma = 3;
    });
    assert_eq!(breathed, ["poison", "haze"]);
    turn(|s| s.phase = Phase::Menu);
    let thinned = turn(|s| {
        command(PlayerAction::Spell)(s);
        s.miasma = 1;
    });
    assert!(thinned.contains(&"vanish"));
    turn(|s| s.phase = Phase::Menu);
    let broken = turn(|s| {
        enemy_turn(EnemyIntent::Charge)(s);
        s.miasma = 0;
    });
    assert!(broken.contains(&"vanish") && !broken.contains(&"poison"));
}

#[test]
fn an_enemy_that_gathers_strength_is_heard_doing_it() {
    let mut app = fight(&[]);
    let charge = hear(&mut app, enemy_turn(EnemyIntent::Charge));
    assert_eq!(names(&charge), ["roar_ghost", "curse"]);
}

#[test]
fn poison_and_ice_are_heard_when_the_turn_begins() {
    let mut app = fight(&[]);
    hear(&mut app, |s| {
        s.statuses.poison.turns = 2;
        s.statuses.frozen = true;
    });
    let cues = hear(&mut app, |state| {
        enemy_turn(EnemyIntent::Charge)(state);
        state.statuses.poison.turns = 1;
        state.statuses.frozen = false;
    });
    assert_eq!(names(&cues), ["poison", "hit_ice"]);
    // the damage of the poison itself is no blow
    assert!(strike(&mut app, Target::Enemy, Weight::Light).is_empty());
}

#[test]
fn the_music_knows_how_the_fight_stands() {
    let mut app = fight(&[]);
    let mut now = |phase, form, hp| {
        app.world_mut().resource_mut::<PlayerStats>().hp = hp;
        hear(&mut app, |s| (s.phase, s.boss_phase2) = (phase, form));
        app.world().resource::<Sound>().fight
    };
    assert_eq!(now(Phase::EnemyActing, false, 100), Fight::Even);
    assert_eq!(now(Phase::EnemyActing, true, 100), Fight::Serious);
    assert_eq!(now(Phase::Menu, false, 5), Fight::Serious);
    assert_eq!(now(Phase::Won, true, 5), Fight::Over);
    assert_eq!(now(Phase::Lost, true, 0), Fight::Lost);
}

#[test]
fn an_enemy_cries_out_with_the_blow_that_kills_it_and_is_heard_hitting_the_ground() {
    let mut app = fight(&[]);
    hear(&mut app, command(PlayerAction::Attack));
    let last = hit(&mut app, Target::Enemy, Weight::Heavy, true);
    assert_eq!(names(&last), ["cry_ghost", "hit_heavy"]);
    let companion = hit(&mut app, Target::Enemy, Weight::Normal, true);
    assert_eq!(names(&companion), ["hit_light"], "it dies once");
    assert_eq!(names(&wait(&mut app, 0.5)), ["fall"]);
    assert!(wait(&mut app, 0.5).is_empty());
    let won = hear(&mut app, |s| (s.phase, s.timer) = (Phase::Won, CLOSING));
    assert_eq!(names(&won), ["vanish"]);
}

#[test]
fn an_enemy_dies_of_its_wounds_and_the_music_cheers_with_the_mark_of_victory() {
    for (rank, depth, sting) in [
        (FightRank::Normal, 0.8, "victory"),
        (FightRank::Boss, 0.7, "triumph"),
    ] {
        let mut app = fight(&[]);
        app.world_mut().resource_mut::<RunState>().current_fight = Some(rank);
        let cues = hear(&mut app, |s| (s.phase, s.timer) = (Phase::Won, CLOSING));
        assert_eq!(names(&cues), ["vanish", "cry_ghost"]);
        assert_eq!(cues[1].pitch, depth);
        assert_eq!(names(&wait(&mut app, 0.7)), ["fall"]);
        let mut cheers = |timer| {
            hear(&mut app, |s| s.timer = timer);
            app.world_mut().resource_mut::<Sound>().sting.take()
        };
        assert_eq!(
            [CHEER + 0.1, CHEER - 0.01, CHEER - 0.03].map(&mut cheers),
            [None, Some(sting), None]
        );
    }
}

#[test]
fn companions_heal_softly_and_ring_before_the_next_turn() {
    let mut app = fight(&[]);
    let gain = |app: &mut App, hp, mp| {
        let mut stats = app.world_mut().resource_mut::<PlayerStats>();
        (stats.hp, stats.mp) = (stats.hp + hp, stats.mp + mp);
    };
    gain(&mut app, -20, -20);
    hear(&mut app, enemy_turn(EnemyIntent::Strike));
    gain(&mut app, 5, 4);
    let cues = hear(&mut app, |s| s.phase = Phase::Menu);
    assert_eq!(names(&cues), ["heal", "sleeve_bell"]);
    assert!(cues[0].gain < 1.0);
}

#[test]
fn a_talisman_burns_up_and_draws_the_hero_back() {
    let mut app = fight(&[]);
    hear(&mut app, enemy_turn(EnemyIntent::Strike));
    app.world_mut().resource_mut::<RunState>().revive_used = true;
    let cues = hear(&mut app, |s| s.phase = Phase::Menu);
    assert_eq!(names(&cues), ["hit_fire", "breakthrough"]);
}

#[test]
fn the_hero_goes_down_with_the_sword() {
    let mut app = fight(&[]);
    let cues = hear(&mut app, |s| s.phase = Phase::Lost);
    assert_eq!(names(&cues), ["beaten"]);
}

#[test]
fn everything_that_fights_has_a_voice() {
    let bosses = [
        BossKind::MountainFiend,
        BossKind::MoonWraith,
        BossKind::RiverDemon,
        BossKind::MiasmaRoot,
        BossKind::MirrorMinister,
        BossKind::ThunderQilin,
        BossKind::DreamEclipse,
    ];
    let ghosts: Vec<_> = ENEMIES
        .iter()
        .chain(bosses.map(boss_def))
        .map(|def| def.model)
        .filter(|model| voices(model).0 == "roar_ghost")
        .collect();
    assert_eq!(ghosts, ["shadow_swordsman", "moon_wraith"]);
}
