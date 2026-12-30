//! The stance of a foe: what shakes it, what breaks it, and the openings of one round that come of it.
use super::EnemyIntent;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StrikeKind {
    Sword,
    Spell,
    Breaker,
    Burst,
}

#[derive(Default, Clone, Copy, Debug)]
pub(super) struct Hit {
    pub damage: i32,
    pub broke: bool,
    pub counter: bool,
    /// The foe stood open.
    pub exposed: bool,
    pub resisted: bool,
    /// The sword met a blade that had waited for it.
    pub parried: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Tactics {
    pub pressure: u8,
    pub limit: u8,
    pub broken: bool,
    pub exposed: bool,
    pub riposte: bool,
    pub last_hit: Hit,
    pub breaks: u32,
    pub counters: u32,
    pub interrupts: u32,
}

impl Tactics {
    /// `limit` is the pressure under which the stance breaks.
    pub fn new(limit: u8) -> Self {
        Self {
            pressure: 0,
            limit,
            broken: false,
            exposed: false,
            riposte: false,
            last_hit: Hit::default(),
            breaks: 0,
            counters: 0,
            interrupts: 0,
        }
    }

    pub fn hit(&mut self, raw: i32, kind: StrikeKind, intent: EnemyIntent, weak: bool) -> Hit {
        let counter = std::mem::take(&mut self.riposte);
        let fallen = std::mem::take(&mut self.exposed);
        let plain = kind == StrikeKind::Sword && !counter && !fallen;
        let parried = plain && intent == EnemyIntent::Parry;
        let resisted = plain && matches!(intent, EnemyIntent::Brace | EnemyIntent::Soar);
        // who swings as wide as that covers nothing
        let exposed = fallen || intent == EnemyIntent::Crush;
        let damage = if parried {
            0
        } else if counter || exposed {
            (raw * 3 / 2).max(1)
        } else if resisted {
            (raw / 2).max(1)
        } else {
            raw
        };
        let damage = if weak { damage * 5 / 4 } else { damage };
        let pressure = if fallen || resisted || parried {
            0
        } else {
            (match kind {
                StrikeKind::Sword => 1,
                StrikeKind::Spell => 2,
                StrikeKind::Breaker => 3,
                StrikeKind::Burst => 3,
            }) + if counter { 3 } else { 0 }
                + if weak { 1 } else { 0 }
        };
        self.pressure = self.pressure.saturating_add(pressure).min(self.limit);
        let broke = self.pressure >= self.limit && !self.broken;
        if broke {
            self.broken = true;
            self.breaks += 1;
        }
        self.last_hit = Hit {
            damage,
            broke,
            counter,
            exposed,
            resisted,
            parried,
        };
        self.last_hit
    }

    pub fn wait(&mut self) {
        // A player can spend the free opening healing, but cannot bank bonuses forever.
        self.riposte = false;
        self.exposed = false;
        self.last_hit = Hit::default();
    }

    pub fn cancel_action(&mut self, intent: EnemyIntent) -> bool {
        if !self.broken {
            return false;
        }
        self.broken = false;
        self.pressure = 0;
        self.exposed = true;
        if matches!(
            intent,
            EnemyIntent::Charge | EnemyIntent::Heavy | EnemyIntent::Special
        ) {
            self.interrupts += 1;
        }
        true
    }

    pub fn successful_guard(&mut self, intent: EnemyIntent) {
        if intent.heavy() {
            self.riposte = true;
            self.counters += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brace_resists_swords_but_not_breaking_magic() {
        let mut t = Tactics::new(7);
        assert_eq!(
            t.hit(20, StrikeKind::Sword, EnemyIntent::Brace, false)
                .damage,
            10
        );
        assert_eq!(t.pressure, 0);
        assert_eq!(
            t.hit(20, StrikeKind::Breaker, EnemyIntent::Brace, false)
                .damage,
            20
        );
        assert_eq!(t.pressure, 3);
    }
    #[test]
    fn break_cancels_once_and_followup_cannot_chain_breaks() {
        let mut t = Tactics::new(6);
        for _ in 0..6 {
            t.hit(10, StrikeKind::Sword, EnemyIntent::Strike, false);
        }
        assert!(t.cancel_action(EnemyIntent::Heavy));
        assert!(!t.cancel_action(EnemyIntent::Heavy));
        assert_eq!(
            t.hit(10, StrikeKind::Sword, EnemyIntent::Strike, false)
                .damage,
            15
        );
        assert_eq!(t.pressure, 0);
        assert_eq!(
            t.hit(10, StrikeKind::Sword, EnemyIntent::Strike, false)
                .damage,
            10
        );
        assert_eq!(t.pressure, 1);
    }
    #[test]
    fn heavy_guard_creates_one_counter_and_waiting_expires_it() {
        let mut t = Tactics::new(6);
        t.successful_guard(EnemyIntent::Strike);
        assert!(!t.riposte);
        t.successful_guard(EnemyIntent::Heavy);
        assert_eq!(
            t.hit(20, StrikeKind::Sword, EnemyIntent::Strike, false)
                .damage,
            30
        );
        assert_eq!(t.pressure, 4);
        assert!(!t.riposte);
        t.successful_guard(EnemyIntent::Special);
        t.wait();
        assert!(!t.riposte);
    }
    #[test]
    fn a_weak_element_hurts_more_and_shakes_the_stance() {
        let mut t = Tactics::new(6);
        let hit = t.hit(20, StrikeKind::Spell, EnemyIntent::Strike, true);
        assert_eq!((hit.damage, t.pressure), (25, 3));
    }
    #[test]
    fn a_waiting_blade_throws_the_sword_back_and_lets_arts_pass() {
        let mut t = Tactics::new(6);
        let sword = t.hit(20, StrikeKind::Sword, EnemyIntent::Parry, false);
        assert_eq!((sword.damage, sword.parried, t.pressure), (0, true, 0));
        let art = t.hit(20, StrikeKind::Spell, EnemyIntent::Parry, false);
        assert_eq!((art.damage, art.parried, t.pressure), (20, false, 2));
        t.riposte = true;
        let counter = t.hit(20, StrikeKind::Sword, EnemyIntent::Parry, false);
        assert_eq!((counter.damage, counter.parried), (30, false));
    }
    #[test]
    fn who_swings_wide_stands_open_and_who_flies_is_hard_to_reach() {
        let mut t = Tactics::new(6);
        let open = t.hit(20, StrikeKind::Sword, EnemyIntent::Crush, false);
        assert_eq!((open.damage, open.exposed, t.pressure), (30, true, 1));
        let high = t.hit(20, StrikeKind::Sword, EnemyIntent::Soar, false);
        assert_eq!((high.damage, high.resisted, t.pressure), (10, true, 1));
    }
}
