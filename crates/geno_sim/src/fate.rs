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
//! PROTOTYPE (2026-12-09), judge only until adopted, off in the default genome.

use crate::params::Params;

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
