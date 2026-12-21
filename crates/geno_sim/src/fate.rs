//! ROLE:    the commitment of a cell that leaves the meristem: how far it can still be called
//!          young. Read by `rules::finish`.
//! INVARIANTS: with `commit_steep` at zero, nothing here changes a cell (the judge stays bit for
//!          bit what it was).
//!
//! A cell of the meristem keeps itself meristematic: the genes that make it so (STM, KNOX, WUS
//! downstream of cytokinin) hold their own expression up, and the genes of the differentiating
//! cell switch them off for good (AS1 and AS2 recruit Polycomb, which silences KNOX, Lodha et al.
//! 2013). So meristem identity is a switch with memory, not a dial: a cell that has fallen out of
//! it does not come back to it when the signals of the tip reach it again (a stem cell does not
//! turn into a meristem because it hears cytokinin), and one that is in it stays in it under
//! signals that would not have put it there.
//! Here the switch reads youth itself: a cell is called young only as far as it is still
//! meristematic, a steep function of its youth (`competence`). Above the half, the cell holds; below
//! it, what calls it young no longer reaches it and it matures all the way.
//! PROTOTYPE (2026-12-09), off in the default genome; on the card too since 2026-12-10.

use crate::params::Params;

/// New meristem identity of a cell that holds `meristem` (0 to 1) and that the signals of the
/// meristem call as `called` (0 to 1: auxin, relay, a new organ; not sugar): toward a steep
/// function of what calls it plus what it calls itself (`identity_self`), half at `commit_half`,
/// as steep as `commit_steep` (in proportion when it is zero), at `identity_rate` per step.
///
/// The switch of `competence` read youth itself, so anything that slowed a cell down pushed it
/// toward commitment: measured 2026-12-10 (lots « fontaine de la racine », « cotylédons »), a
/// root whose sugar runs out between the seed reserve and photosynthesis falls under the half
/// and never comes back, on most seeds, while in the real plant a starved root meristem only
/// stops and keeps its identity, and sugar wakes it within hours (Xiong et al. 2013). Identity
/// and activity are apart in the real plant: the stem cell niche of a root is held by the
/// PLETHORA genes, which follow the auxin maximum slowly and keep the cells meristematic
/// (Aida et al. 2004, Galinha et al. 2007), whatever their division does. Calling itself, the
/// identity holds under signals too weak to set it up (memory), and falls for good once they
/// stay too weak.
/// A cell whose meristem genes are being silenced (`silenced`, 0 to 1: a new organ, see
/// `Params::bud_leaves`) is called down to `1 - silenced` of that.
/// The identity calls itself only as far as `memory` lets it (0 to 1, `memory` below).
#[inline]
pub fn identity(p: &Params, meristem: f32, called: f32, silenced: f32, memory: f32) -> f32 {
    switch(p, meristem, called, silenced, memory, p.identity_rate)
}

/// How far the meristem identity of a cell can call itself, from 0 to 1, from the pole it
/// belongs to (`shoot`, `Cell::shoot`), the cytokinin it hears (`ck`, `rules::ck_heard`) and
/// the auxin it hears (`auxin`, 0 to 1). At the shoot's pole the identity is STM's, which holds
/// itself through cytokinin as far as `identity_ck` says; at the root's it is PLETHORA's, which
/// follows auxin as far as `identity_auxin` says (Aida et al. 2004, Galinha et al. 2007). Both
/// off: 1, the cell's own memory, as before.
#[inline]
pub fn memory(p: &Params, shoot: f32, ck: f32, auxin: f32) -> f32 {
    1.0 - shoot * p.identity_ck * (1.0 - ck) - (1.0 - shoot) * p.identity_auxin * (1.0 - auxin)
}

/// New organ identity of a cell that holds `organ` (0 to 1, `Cell::organ`) and answers auxin as
/// a new organ as far as `bud` says: the same switch with memory as the meristem's, called by
/// `bud`, at `bud_organ` per step. Where the auxin of a flank peaks, MONOPTEROS switches on AS1
/// in the founder cells, and AS1 with AS2 keeps itself on and KNOX off, for good, through
/// Polycomb (Byrne et al. 2000; Lodha et al. 2013): once the call has passed the half, the cell
/// stays an organ when the auxin peak has moved on; a weak call never makes one.
#[inline]
pub fn founds(p: &Params, organ: f32, bud: f32) -> f32 {
    switch(p, organ, bud, 0.0, 1.0, p.bud_organ)
}

/// A fate switch with memory: toward a steep function of what calls it plus what it calls itself
/// (`identity_self`, as far as `memory` lets it), half at `commit_half`, as steep as
/// `commit_steep` (in proportion when it is zero), held down to `1 - silenced` of that, at
/// `rate` per step.
#[inline]
fn switch(p: &Params, state: f32, called: f32, silenced: f32, memory: f32, rate: f32) -> f32 {
    let drive = (called + p.identity_self * memory * state).min(1.0);
    let target = if p.commit_steep > 0.0 {
        let d = drive.max(0.0).powf(p.commit_steep);
        d / (p.commit_half.powf(p.commit_steep) + d)
    } else {
        drive
    } * (1.0 - silenced);
    state + rate * (target - state)
}

/// How far a cell as young as `youth` can still be called young, from 0 to 1: 1 while the switch
/// is off, else a steep function of youth, half at `commit_half`, as steep as `commit_steep`.
#[inline]
pub fn competence(p: &Params, youth: f32) -> f32 {
    if p.commit_steep > 0.0 {
        let y = youth.max(0.0).powf(p.commit_steep);
        y / (p.commit_half.powf(p.commit_steep) + y)
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_holds_under_weak_signals_and_falls_for_good_without_them() {
        let p = Params {
            commit_half: 0.3,
            commit_steep: 4.0,
            identity_rate: 0.1,
            identity_self: 0.4,
            ..Params::default()
        };
        let settle = |mut m: f32, called: f32| {
            for _ in 0..2000 {
                m = identity(&p, m, called, 0.0, 1.0);
            }
            m
        };
        // A weak call keeps a meristematic cell so, but does not make a mature one meristematic.
        assert!(settle(1.0, 0.1) > 0.5, "{}", settle(1.0, 0.1));
        assert!(settle(0.0, 0.1) < 0.1, "{}", settle(0.0, 0.1));
        // No call at all: it falls, and stays fallen when a weak call comes back.
        let fallen = settle(1.0, 0.0);
        assert!(fallen < 0.01, "{fallen}");
        assert!(settle(fallen, 0.1) < 0.1);
        // A strong call sets it up.
        assert!(settle(0.0, 0.6) > 0.9);
        // Off: nothing moves.
        assert_eq!(identity(&Params::default(), 0.4, 1.0, 0.0, 1.0), 0.4);
        // Silenced by a new organ, a meristematic cell falls under the same strong call.
        let mut m = 1.0;
        for _ in 0..2000 {
            m = identity(&p, m, 1.0, 0.9, 1.0);
        }
        assert!(m < 0.11, "{m}");
    }

    #[test]
    fn each_pole_holds_its_identity_by_its_own_signal() {
        let p = Params {
            identity_ck: 1.0,
            identity_auxin: 1.0,
            ..Params::default()
        };
        // Off, the memory is the cell's own, whatever it hears.
        assert_eq!(memory(&Params::default(), 1.0, 0.0, 0.0), 1.0);
        assert_eq!(memory(&Params::default(), 0.0, 0.0, 0.0), 1.0);
        // At the shoot's pole, by cytokinin alone; at the root's, by auxin alone.
        assert_eq!(memory(&p, 1.0, 0.7, 0.0), 0.7);
        assert_eq!(memory(&p, 1.0, 0.0, 1.0), 0.0);
        assert!((memory(&p, 0.0, 0.0, 0.4) - 0.4).abs() < 1e-6);
        assert_eq!(memory(&p, 0.0, 1.0, 0.0), 0.0);
        // Each as far as its own setting says.
        let half = Params {
            identity_ck: 0.5,
            ..p
        };
        assert_eq!(memory(&half, 1.0, 0.0, 0.0), 0.5);
    }

    #[test]
    fn the_identity_holds_itself_only_where_cytokinin_is_heard_as_far_as_identity_ck_says() {
        let p = Params {
            commit_half: 0.3,
            commit_steep: 4.0,
            identity_rate: 0.1,
            identity_self: 0.6,
            identity_ck: 1.0,
            ..Params::default()
        };
        // A meristematic cell under no call but its own, hearing `heard` of cytokinin.
        let settle = |p: &Params, heard: f32| {
            let mut m = 1.0;
            for _ in 0..2000 {
                m = identity(p, m, 0.0, 0.0, memory(p, 1.0, heard, 0.0));
            }
            m
        };
        // Hearing it in full, the memory holds as before; hearing none, it falls for good.
        let full = settle(
            &Params {
                identity_ck: 0.0,
                ..p
            },
            0.0,
        );
        assert!(full > 0.9, "{full}");
        assert_eq!(settle(&p, 1.0), full);
        assert!(settle(&p, 0.0) < 0.01, "{}", settle(&p, 0.0));
        // Hearing little, it falls too: the memory is a loop with the cytokinin around it.
        assert!(settle(&p, 0.3) < 0.01, "{}", settle(&p, 0.3));
        // At half strength, only half of the memory needs the cytokinin.
        let half = Params {
            identity_ck: 0.5,
            ..p
        };
        assert!(settle(&half, 0.0) < 0.01);
        assert!(settle(&half, 1.0) > 0.9);
    }

    #[test]
    fn a_strong_organ_call_founds_an_organ_for_good_and_a_weak_one_never_does() {
        let p = Params {
            commit_half: 0.3,
            commit_steep: 4.0,
            identity_self: 0.6,
            bud_organ: 0.05,
            ..Params::default()
        };
        // `bud` held at `call` for `on` steps, then gone for 3000 steps.
        let after = |call: f32, on: u32| {
            let mut o = 0.0;
            for _ in 0..on {
                o = founds(&p, o, call);
            }
            for _ in 0..3000 {
                o = founds(&p, o, 0.0);
            }
            o
        };
        // A peak that has passed the half for a while leaves an organ that holds by itself.
        assert!(after(0.45, 400) > 0.9, "{}", after(0.45, 400));
        // A weak call, however long, leaves nothing (with this memory, under about 0.4 of the half).
        assert!(after(0.1, 3000) < 0.1, "{}", after(0.1, 3000));
        // Held long enough a bit above that, it founds one.
        assert!(after(0.15, 3000) > 0.9, "{}", after(0.15, 3000));
        // A strong call too short to found it leaves nothing either.
        assert!(after(0.45, 5) < 0.01, "{}", after(0.45, 5));
        // Off: nothing ever moves.
        let off = Params { bud_organ: 0.0, ..p };
        assert_eq!(founds(&off, 0.0, 1.0), 0.0);
        assert_eq!(founds(&off, 0.7, 0.0), 0.7);
    }

    #[test]
    fn off_every_cell_stays_fully_competent() {
        let p = Params::default();
        assert_eq!(competence(&p, 0.0), 1.0);
        assert_eq!(competence(&p, 0.3), 1.0);
    }

    #[test]
    fn a_cell_below_the_half_has_lost_most_of_its_competence() {
        let p = Params {
            commit_half: 0.3,
            commit_steep: 4.0,
            ..Params::default()
        };
        assert_eq!(competence(&p, 0.0), 0.0);
        assert!((competence(&p, 0.3) - 0.5).abs() < 1e-6);
        assert!(competence(&p, 0.1) < 0.02);
        assert!(competence(&p, 0.9) > 0.98);
    }

    /// The point of the rule: under the same call, a cell that is still young keeps itself young
    /// and a cell that has matured stays mature (two states, the history decides).
    #[test]
    fn under_the_same_call_a_young_cell_holds_and_a_mature_one_does_not_come_back() {
        let p = Params {
            commit_half: 0.3,
            commit_steep: 4.0,
            youth_rate: 0.01,
            ..Params::default()
        };
        let settle = |mut youth: f32| {
            for _ in 0..5000 {
                youth += p.youth_rate * (0.7 * competence(&p, youth) - youth);
            }
            youth
        };
        assert!(settle(1.0) > 0.6, "{}", settle(1.0));
        assert!(settle(0.15) < 0.01, "{}", settle(0.15));
    }
}
