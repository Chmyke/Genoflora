//! ROLE:    the local rules of sugar: a lit cell makes it, growth pays for it, and it keeps a
//!          young cell young. Read by `rules::finish`; sugar moves between cells by `vessels`.
//! INVARIANTS: with `photo`, `growth_cost` and `tor_young` at zero, nothing here changes a cell
//!          (the judge stays bit for bit what it was).
//!
//! A cell photosynthesises as far as it is lit and has its chloroplasts: the cells of a meristem
//! hold proplastids, which turn into chloroplasts as the cell leaves it, in the light. Growth is
//! paid in sugar (walls, respiration): a cell that has none left stops growing, as a seedling in
//! the dark does once its seed reserve is spent. Sugar wakes the meristem through TOR, but only
//! cells that are still meristematic: it does not turn a mature cell young again (Xiong et al.
//! 2013; Pfeiffer et al. 2016: light is needed too, at the shoot).
//! PROTOTYPE (2026-12-09), off in the default genome; on the card too since 2026-12-10, except
//! `starve_holds` (`pace`), which stays on the judge.

use crate::params::Params;

/// Sugar a cell of `volume` makes in one step, receiving `lit` light, as young as `youth`: as far
/// as it is mature, and a fully young cell `plastid_young` of what a mature one makes.
///
/// A meristem is not free of chloroplasts: the outer layer and the core of a shoot tip hold
/// plastids with thylakoids, only the layer between holds none (Charuvi et al. 2012), and a
/// seedling greens its young organs as soon as light reaches them. Measured 2026-12-10 (probe
/// `root`, `sources`): with sugar made only by mature cells, nothing feeds a seedling between
/// the end of its seed reserve and its first mature green cells, and its root starves to death
/// once cells commit (`fate`); holding a starved cell where it is (`pace`) saves the root but
/// freezes the whole plant young, since without sugar nothing matures and without mature cells
/// no sugar is made.
#[inline]
pub fn made(p: &Params, lit: f32, youth: f32, volume: f32) -> f32 {
    p.photo * lit * (1.0 - (1.0 - p.plastid_young) * youth).max(0.0) * volume
}

/// Share of the growth it wants (`grown`, a volume, in radii cubed) that a cell holding `sugar`
/// can pay for: all of it while sugar costs nothing or the cell holds enough.
#[inline]
pub fn afford(p: &Params, sugar: f32, grown: f32) -> f32 {
    let cost = p.growth_cost * grown;
    if cost > sugar {
        (sugar / cost).max(0.0)
    } else {
        1.0
    }
}

/// Share of its waking that sugar gives a cell holding `ca` auxin by volume: 1 while `tor_auxin`
/// is off, else as far as the cell hears auxin (Li et al. 2017).
#[inline]
pub fn with_auxin(p: &Params, ca: f32) -> f32 {
    let heard = ca.max(0.0) / (p.tor_auxin_half + ca.max(0.0));
    1.0 - p.tor_auxin + p.tor_auxin * heard
}

/// How far the sugar a cell holds keeps it young, from the share `fed` it would at full
/// competence: as far as `tor_young` says, only in proportion to how young the cell already is.
#[inline]
pub fn wakes(p: &Params, fed: f32, youth: f32) -> f32 {
    fed * (1.0 - p.tor_young + p.tor_young * youth)
}

/// Share of the way its hormones call it that the youth of a cell moves in one step, from the
/// share `fill` of TOR its sugar fills (0 to 1): all of it when fed, less as far as `starve_holds`
/// says when starved. A meristem whose sugar runs out does not differentiate: it stops dividing
/// and waits, its cells still meristematic, and sugar wakes it within hours (the root meristem of
/// a seedling whose seed reserve is spent, Xiong et al. 2013). Maturing takes growth and new
/// walls, which a starved cell cannot pay for. Measured 2026-12-10 (probe `sources`, seed 1):
/// between the end of the seed reserve and enough photosynthesis, the root tip holds no sugar
/// (0.00 to 0.01 at step 4000); its youth falls from 1 to 0.03 to 0.14, under the threshold of
/// commitment (`fate::competence`), and the root never comes back.
#[inline]
pub fn pace(p: &Params, fill: f32) -> f32 {
    1.0 - p.starve_holds * (1.0 - fill)
}

/// How strongly the relay is called in a cell that reads cytokinin as `reading` (0 to 1) and
/// holds sugar enough to fill `fed` of TOR (0 to 1): light through cytokinin and sugar through
/// TOR each switch WUS on alone (Pfeiffer et al. 2016), as far as `tor_relay` says; at most 1.
/// As far as `tor_gates` says, sugar gates that call instead: what is called is scaled by `fed`.
#[inline]
pub fn calls(p: &Params, reading: f32, fed: f32) -> f32 {
    let called = if p.tor_relay > 0.0 {
        (reading + p.tor_relay * fed).min(1.0)
    } else {
        reading
    };
    if p.tor_gates > 0.0 {
        called * (1.0 - p.tor_gates + p.tor_gates * fed)
    } else {
        called
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mature_lit_cell_makes_sugar_a_young_or_dark_one_does_not() {
        let p = Params {
            photo: 0.1,
            ..Params::default()
        };
        assert!((made(&p, 1.0, 0.0, 2.0) - 0.2).abs() < 1e-6);
        assert_eq!(made(&p, 0.0, 0.0, 2.0), 0.0);
        assert_eq!(made(&p, 1.0, 1.0, 2.0), 0.0);
        assert_eq!(made(&Params::default(), 1.0, 0.0, 2.0), 0.0);
    }

    #[test]
    fn a_young_lit_cell_makes_as_much_sugar_as_its_plastids_let_it() {
        let p = Params {
            photo: 0.1,
            plastid_young: 0.25,
            ..Params::default()
        };
        assert!((made(&p, 1.0, 1.0, 2.0) - 0.05).abs() < 1e-6);
        assert!((made(&p, 1.0, 0.0, 2.0) - 0.2).abs() < 1e-6);
        assert!((made(&p, 1.0, 0.5, 2.0) - 0.125).abs() < 1e-6);
        assert_eq!(made(&p, 0.0, 1.0, 2.0), 0.0);
    }

    #[test]
    fn growth_stops_where_sugar_runs_out() {
        let p = Params {
            growth_cost: 2.0,
            ..Params::default()
        };
        assert_eq!(afford(&p, 10.0, 1.0), 1.0);
        assert_eq!(afford(&p, 1.0, 1.0), 0.5);
        assert_eq!(afford(&p, 0.0, 1.0), 0.0);
        assert_eq!(afford(&Params::default(), 0.0, 1.0), 1.0);
    }

    #[test]
    fn sugar_calls_the_relay_even_with_no_cytokinin() {
        let p = Params {
            tor_relay: 1.0,
            ..Params::default()
        };
        assert_eq!(calls(&p, 0.0, 0.4), 0.4);
        assert_eq!(calls(&p, 0.8, 0.4), 1.0);
        assert_eq!(calls(&Params::default(), 0.3, 0.9), 0.3);
    }

    /// Pfeiffer et al. 2016: light (through cytokinin) and sugar converge on TOR, and WUS needs
    /// both. Gated, no sugar means no call and no cytokinin means no call.
    #[test]
    fn gated_by_sugar_the_relay_needs_both_cytokinin_and_sugar() {
        let p = Params {
            tor_gates: 1.0,
            ..Params::default()
        };
        assert_eq!(calls(&p, 0.8, 0.0), 0.0);
        assert_eq!(calls(&p, 0.0, 0.9), 0.0);
        assert!((calls(&p, 0.8, 0.5) - 0.4).abs() < 1e-6);
        // Half gated: half of the call stays without sugar.
        let half = Params {
            tor_gates: 0.5,
            ..Params::default()
        };
        assert!((calls(&half, 0.8, 0.0) - 0.4).abs() < 1e-6);
    }

    #[test]
    fn a_starved_cell_holds_its_youth_and_a_fed_one_follows_its_hormones() {
        let p = Params {
            starve_holds: 1.0,
            ..Params::default()
        };
        assert_eq!(pace(&p, 0.0), 0.0);
        assert_eq!(pace(&p, 1.0), 1.0);
        assert_eq!(
            pace(
                &Params {
                    starve_holds: 0.5,
                    ..p
                },
                0.0
            ),
            0.5
        );
        assert_eq!(pace(&Params::default(), 0.0), 1.0);
    }

    #[test]
    fn sugar_keeps_a_young_cell_young_not_a_mature_one() {
        let p = Params {
            tor_young: 1.0,
            ..Params::default()
        };
        assert_eq!(wakes(&p, 0.8, 1.0), 0.8);
        assert_eq!(wakes(&p, 0.8, 0.0), 0.0);
        assert_eq!(wakes(&Params::default(), 0.8, 0.0), 0.8);
    }
}
