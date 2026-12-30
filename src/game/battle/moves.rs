//! How everyone fights: the clips they strike with, how they get to the other and what they hold.

use super::EnemyIntent;
use crate::game::{
    roguelike::skill::SkillId,
    vfx::blows::Assault,
    world::{Person, people::Held},
};

/// A clip and the second in it at which it strikes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Blow {
    pub clip: &'static str,
    pub strike: f32,
    /// Metres from their feet to where it strikes: the furthest that hand, blade or head gets.
    pub reach: f32,
}

/// Something done on the spot.
pub(super) const fn beat(clip: &'static str, strike: f32) -> Blow {
    blow(clip, strike, 0.0)
}

const fn blow(clip: &'static str, strike: f32, reach: f32) -> Blow {
    Blow {
        clip,
        strike,
        reach,
    }
}

/// How somebody gets to the one they strike.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Approach {
    /// Crouches, leaps so many metres high and comes down before the other.
    Leap(f32),
    /// Draws the whole body back and shoots forward over the ground.
    Lunge,
    /// Rises and comes down on the other from above.
    Swoop,
    /// Goes up in ink and takes shape again before the other.
    Shade,
}

/// How someone fights.
#[derive(Debug)]
pub(super) struct Moves {
    pub ready: &'static str,
    pub strike: [Blow; 3],
    pub heavy: Blow,
    /// Thrown from where they stand.
    pub cast: Blow,
    pub charge: &'static str,
    /// Waits like this while a heavy blow is announced.
    pub poised: &'static str,
    /// How a boss stands in its true form, if not as before.
    pub true_form: Option<&'static str>,
    pub guard: &'static str,
    /// The pose in that clip in which they wait behind their guard. The guard of a beast goes round by itself.
    pub braced: Option<(f32, f32)>,
    pub hurt: &'static str,
    /// Hurt by a heavy blow.
    pub struck: &'static str,
    /// Out of balance.
    pub reeling: &'static str,
    /// Off the feet by a heavy blow, or toppling over; the body strikes the ground.
    pub thrown: Blow,
    pub topple: Blow,
    /// Clip of a run, and the metres a second it is made for.
    pub run: (&'static str, f32),
    pub approach: Approach,
    /// Clips of pushing off and of the hop back home, for who has some, with the second at which they leave the
    /// ground and at which they are down again. The others walk home.
    pub push: Option<Blow>,
    pub hop: Option<Blow>,
}

const SWORD: Moves = Moves {
    ready: "sword_ready",
    strike: [
        blow("slash_a", 0.24, 0.95),
        blow("slash_b", 0.24, 0.95),
        blow("stab", 0.30, 0.80),
    ],
    heavy: blow("heavy_slash", 0.52, 0.95),
    cast: beat("cast_in", 0.50),
    charge: "power_up",
    poised: "sword_ready",
    true_form: None,
    guard: "guard",
    braced: Some((0.28, 0.56)),
    hurt: "hit",
    struck: "hit_head",
    reeling: "dizzy",
    thrown: beat("fall_c", 0.60),
    topple: beat("fall_b", 1.06),
    run: ("run", 4.4),
    approach: Approach::Leap(0.38),
    push: Some(beat("jump", 0.30)),
    hop: Some(beat("dodge", 0.55)),
};
/// Upright, the blade before her face; she cuts in one long turning leap.
const MOON_SWORD: Moves = Moves {
    ready: "staff_ready",
    poised: "staff_ready",
    strike: [blow("slash_c", 0.54, 0.95); 3],
    heavy: blow("slash_c", 0.54, 0.95),
    run: ("run_light", 3.12),
    ..SWORD
};
/// Stands with the chest to whoever looks on: with the hero's stance one saw a hood from behind.
const SHADOW_SWORD: Moves = Moves {
    ready: "sword_low",
    poised: "sword_low",
    guard: "parry",
    braced: None,
    strike: [
        blow("slash_b", 0.24, 0.95),
        blow("slash_c", 0.54, 0.95),
        blow("slash_a", 0.24, 0.95),
    ],
    ..SWORD
};
const STAFF: Moves = Moves {
    ready: "staff_ready",
    poised: "staff_ready",
    strike: [blow("swing", 0.50, 1.0); 3],
    run: ("run_light", 3.12),
    ..SWORD
};
const SPIRIT: Moves = Moves {
    ready: "idle_easy",
    poised: "idle_easy",
    strike: [blow("blast", 0.15, 0.95); 3],
    ..STAFF
};
/// Draws itself up, so that one sees its face from above, and rears with both fists before a heavy blow.
const BRUTE: Moves = Moves {
    ready: "loom",
    poised: "rear",
    strike: [
        blow("claw", 0.60, 0.85),
        blow("slam", 0.70, 0.65),
        blow("claw", 0.60, 0.85),
    ],
    heavy: blow("pound", 1.04, 0.40),
    cast: beat("roar", 1.10),
    charge: "roar",
    guard: "bulwark",
    braced: None,
    approach: Approach::Leap(0.55),
    push: None,
    hop: None,
    ..SWORD
};
/// A mantis: both arms are blades, which it holds out before it.
const TALONS: Moves = Moves {
    ready: "cast_hold",
    strike: [
        blow("dual_cross", 0.60, 1.20),
        blow("claw", 0.60, 0.85),
        blow("dual_cross", 0.60, 1.20),
    ],
    heavy: blow("spin_kick", 0.60, 1.20),
    guard: SWORD.guard,
    braced: SWORD.braced,
    hop: SWORD.hop,
    ..BRUTE
};
const WRAITH: Moves = Moves {
    ready: "float",
    poised: "float",
    strike: [
        blow("blast", 0.15, 0.95),
        blow("throw", 0.36, 1.10),
        blow("blast", 0.15, 0.95),
    ],
    heavy: blow("slam", 0.70, 0.65),
    approach: Approach::Shade,
    push: None,
    hop: None,
    ..SPIRIT
};
/// The last one of all has claws, but comes and goes like a reflection. It waits with folded arms, until it has to
/// open them. Its reach is that of a body half as large again.
const ECLIPSE: Moves = Moves {
    ready: "fold_arms",
    poised: "cast_hold",
    true_form: Some("cast_hold"),
    strike: [
        blow("claw", 0.60, 1.28),
        blow("slam", 0.70, 0.98),
        blow("claw", 0.60, 1.28),
    ],
    heavy: blow("pound", 1.04, 0.60),
    cast: beat("burst", 1.10),
    approach: Approach::Shade,
    ..BRUTE
};
/// A creature with a skeleton and clips of its own: how fast its run is made for, the second in its fall at which
/// the body hits the ground, and how far its two strikes and the heavy one reach.
const fn beast(pace: f32, lands: f32, approach: Approach, reach: [f32; 3]) -> Moves {
    let [bite, claw, heavy] = reach;
    Moves {
        ready: "ready",
        strike: [
            blow("strike", 0.42, bite),
            blow("strike_b", 0.42, claw),
            blow("strike", 0.42, bite),
        ],
        heavy: blow("heavy", 0.72, heavy),
        cast: beat("cast", 0.80),
        charge: "charge",
        poised: "charge",
        true_form: None,
        guard: "guard",
        braced: None,
        hurt: "hit",
        struck: "hit",
        reeling: "stagger",
        thrown: beat("fall", lands),
        topple: beat("fall", lands),
        run: ("run", pace),
        approach,
        push: None,
        hop: None,
    }
}
/// It hardly leaves its place: its neck comes out of the coil and reaches across.
const SERPENT: Moves = Moves {
    run: ("creep", 1.4),
    ..beast(4.4, 0.93, Approach::Lunge, [3.38, 3.31, 3.34])
};
const BAT: Moves = beast(5.0, 0.67, Approach::Swoop, [0.6, 0.6, 0.7]);
const WISP: Moves = beast(4.0, 0.70, Approach::Swoop, [0.9, 0.6, 0.8]);
const ROC: Moves = beast(5.0, 1.03, Approach::Swoop, [0.8, 1.0, 0.9]);
const TURTLE: Moves = beast(1.8, 1.13, Approach::Leap(0.45), [1.2, 0.9, 1.0]);
const DRAGON: Moves = beast(3.0, 1.00, Approach::Lunge, [1.9, 1.5, 2.2]);
const QILIN: Moves = beast(6.0, 1.10, Approach::Lunge, [1.6, 1.2, 1.4]);

pub(super) fn moves_of(person: &Person) -> &'static Moves {
    match person.model {
        "hero" => &SWORD,
        "yueheng" => &MOON_SWORD,
        "shadow_swordsman" => &SHADOW_SWORD,
        "nanyao" => &STAFF,
        "linger" => &SPIRIT,
        "stone_guardian" | "mountain_fiend" | "miasma_root" => &BRUTE,
        "dream_eclipse" => &ECLIPSE,
        "blood_mantis" => &TALONS,
        "water_serpent" => &SERPENT,
        "cave_bat" => &BAT,
        "fire_wisp" => &WISP,
        "thunder_roc" => &ROC,
        "moss_turtle" => &TURTLE,
        "river_demon" => &DRAGON,
        "thunder_qilin" => &QILIN,
        _ => &WRAITH,
    }
}

/// What somebody fights with.
pub fn weapon_of(model: &str) -> Option<Held> {
    held_by(model).map(Held::new)
}

/// The name of what someone holds in the right hand.
pub(super) fn held_by(model: &str) -> Option<&'static str> {
    Some(match model {
        "hero" => "sword_hero",
        "yueheng" => "sword_moon",
        "shadow_swordsman" => "sword_blood",
        "nanyao" => "staff_witch",
        _ => return None,
    })
}

/// A blade in the axes of the hand's bone: from the guard to the tip, in metres along z.
pub(super) fn blade_of(model: &str) -> Option<f32> {
    Some(match model {
        "hero" => 0.915,
        "yueheng" => 0.875,
        "shadow_swordsman" => 1.055,
        "nanyao" => 1.049,
        _ => return None,
    })
}

/// What the foe's blow looks like where it lands: it follows what was announced, and for a common strike
/// the move it is struck with. A drawn blade speaks for itself.
pub(super) fn assault_of(intent: EnemyIntent, foe: &str, clip: &str) -> Option<Assault> {
    match intent {
        EnemyIntent::Special => {
            return Some(match foe {
                // 碎石妖火
                "mountain_fiend" => Assault::Art(SkillId::CinderMeteor),
                // 逆浪压船
                "river_demon" => Assault::Art(SkillId::TidalDragon),
                // 瘴雨藤影
                "miasma_root" => Assault::Art(SkillId::ThornCage),
                // 开镜反照
                "mirror_minister" => Assault::Art(SkillId::BladeStorm),
                // 雷踏九霄
                "thunder_qilin" => Assault::Art(SkillId::ThunderPrison),
                // 旧梦潮声
                "dream_eclipse" => Assault::Art(SkillId::WhaleBreath),
                // 月影噬灵
                _ => Assault::Curse,
            });
        }
        EnemyIntent::Drain => return Some(Assault::Curse),
        EnemyIntent::Heavy | EnemyIntent::Crush => return Some(Assault::Slam(1.0)),
        EnemyIntent::Charge
        | EnemyIntent::Gather
        | EnemyIntent::Spread
        | EnemyIntent::Parry
        | EnemyIntent::Soar => return None,
        EnemyIntent::Strike | EnemyIntent::Brace => {}
    }
    match (foe, clip) {
        (_, "slash_a" | "slash_b" | "slash_c") => None,
        (_, "slam") => Some(Assault::Slam(0.6)),
        (_, "dual_cross") => Some(Assault::Blades),
        (_, "blast" | "throw") => Some(Assault::Palm),
        ("water_serpent", _)
        | ("cave_bat" | "fire_wisp" | "moss_turtle" | "river_demon", "strike") => {
            Some(Assault::Fangs)
        }
        // shell and paw come down together; the antlers ram
        ("moss_turtle", _) | ("thunder_qilin", "strike") => Some(Assault::Slam(0.6)),
        _ => Some(Assault::Claws),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        battle::{ENEMIES, acts::tests::foes, boss_def, creature},
        journey::BossKind,
    };

    #[test]
    fn a_common_strike_looks_like_the_move_it_is_struck_with() {
        let looks = |def| {
            let foe = creature(def);
            moves_of(&foe)
                .strike
                .map(|blow| assault_of(EnemyIntent::Strike, foe.model, blow.clip))
        };
        let common = |model: &str| looks(ENEMIES.iter().find(|e| e.model == model).unwrap());
        assert_eq!(common("shadow_swordsman"), [None; 3]);
        assert_eq!(common("water_serpent"), [Some(Assault::Fangs); 3]);
        assert_eq!(common("blood_mantis")[0], Some(Assault::Blades));
        assert_eq!(common("stone_guardian")[0], Some(Assault::Claws));
        assert_eq!(common("stone_guardian")[1], Some(Assault::Slam(0.6)));
        assert_eq!(
            looks(boss_def(BossKind::MoonWraith))[1],
            Some(Assault::Palm)
        );
        assert_eq!(
            looks(boss_def(BossKind::ThunderQilin))[1],
            Some(Assault::Claws)
        );
    }

    #[test]
    fn a_boss_throws_the_art_its_name_tells_of() {
        let special = |foe| assault_of(EnemyIntent::Special, foe, "cast");
        let art = |id| Some(Assault::Art(id));
        assert_eq!(special("river_demon"), art(SkillId::TidalDragon));
        assert_eq!(special("thunder_qilin"), art(SkillId::ThunderPrison));
        assert_eq!(special("moon_wraith"), Some(Assault::Curse));
        let drain = assault_of(EnemyIntent::Drain, "dream_eclipse", "cast");
        assert_eq!(drain, Some(Assault::Curse));
    }

    /// Who strikes together must not look alike.
    #[test]
    fn the_hero_and_the_sword_sister_share_neither_stance_nor_cut() {
        let [hero, sister] = ["hero", "yueheng"].map(|model| moves_of(&Person::human(model)));
        assert_ne!(hero.ready, sister.ready);
        for cut in sister.strike {
            assert!(!hero.strike.contains(&cut) && cut != hero.heavy);
        }
    }

    /// Only what flies or has no body of its own may move without touching the ground.
    #[test]
    fn whoever_has_feet_uses_them() {
        for def in foes() {
            let floats = matches!(
                def.model,
                "cave_bat"
                    | "fire_wisp"
                    | "thunder_roc"
                    | "lotus_spirit"
                    | "moon_wraith"
                    | "mirror_minister"
                    | "dream_eclipse"
            );
            let approach = moves_of(&creature(def)).approach;
            let on_feet = matches!(approach, Approach::Leap(_) | Approach::Lunge);
            assert_eq!(on_feet, !floats, "{}", def.model);
        }
    }
}
