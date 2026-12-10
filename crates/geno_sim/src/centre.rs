//! ROLE:    the edge of the centre of a shoot tip: which cells make the restraint signal (CLV3)
//!          that keeps the relay (WUS) to its domain. Read by `rules::finish`.
//! INVARIANTS: with `restraint_inner` and `restraint_dual` at zero, a cell makes the restraint as
//!          it always has (as far as it is skin and told by the relay), to the bit.
//!
//! In the real tip CLV3 is made by the stem cells of the central zone, in all three layers, not
//! by the skin alone; WUS, which moves up from the organising centre, switches CLV3 on there. And
//! WUS reads as a threshold: at a low dose it switches CLV3 on, at a high dose it switches it off
//! (Perales et al. 2016), so the organising centre, where WUS is richest, makes none, and the
//! cells around it, where WUS fades, make the most. The restraint is then made at the edge of the
//! relay, where it has to stop, rather than over it.
//! PROTOTYPE (2026-12-09), off in the default genome; on the card too since 2026-12-10, except
//! `restraint_inner`, which stays on the judge.

use crate::params::Params;

/// Restraint a cell makes per unit of its volume, from how far the relay tells it (`told`, from
/// 0 to 1) and how far it is skin (`skin`, from 0 to 1): as told, less where told the most as far
/// as `restraint_dual` says, in the skin and, as far as `restraint_inner` says, under it.
///
/// The products keep the order of the rule this one widens, so that off it gives the same bits.
#[inline]
pub fn makes_restraint(p: &Params, told: f32, skin: f32) -> f32 {
    p.restraint_made * told * (1.0 - p.restraint_dual * told) * (skin + p.restraint_inner * (1.0 - skin))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_only_the_told_skin_makes_it() {
        let p = Params::default();
        assert_eq!(makes_restraint(&p, 0.5, 1.0), p.restraint_made * 0.5);
        assert_eq!(makes_restraint(&p, 0.5, 0.0), 0.0);
        assert_eq!(makes_restraint(&p, 0.3, 0.7), p.restraint_made * 0.3 * 0.7);
    }

    #[test]
    fn inner_cells_make_it_too_as_far_as_restraint_inner_says() {
        let p = Params {
            restraint_inner: 1.0,
            ..Params::default()
        };
        assert_eq!(makes_restraint(&p, 0.5, 0.0), makes_restraint(&p, 0.5, 1.0));
    }

    #[test]
    fn where_the_relay_is_richest_it_makes_less_than_at_its_edge() {
        let p = Params {
            restraint_dual: 1.0,
            ..Params::default()
        };
        assert!(makes_restraint(&p, 0.9, 1.0) < makes_restraint(&p, 0.5, 1.0));
        assert_eq!(makes_restraint(&p, 1.0, 1.0), 0.0);
        assert_eq!(makes_restraint(&p, 0.0, 1.0), 0.0);
    }
}
