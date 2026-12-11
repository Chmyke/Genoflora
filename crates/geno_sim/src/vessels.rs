//! ROLE:    the local rules of the vessels: how a cell becomes part of a vessel, and how sugar
//!          passes between two cells. Read by `rules::interact` and `rules::finish`.
//! INVARIANTS: with every parameter of the vessels at zero, nothing here changes a cell (the judge
//!          stays bit for bit what it was).
//!
//! A vessel is not drawn: it is an identity a cell takes on where much auxin flows through it,
//! and a cell that has taken it carries more auxin pumps, so more auxin flows through it, and
//! less through its neighbours (canalisation: Sachs 1969, Mitchison 1980; in the real plant
//! auxin flowing through a cell switches on MONOPTEROS, then ATHB8, which commits it to the
//! vessel and raises its PIN1, Scarpella et al. 2006, Donner et al. 2009). The identity follows
//! the flow both ways: the domains that announce a vessel start broad and narrow as the cells in
//! the middle drain their neighbours, and only then do cells commit (Scarpella et al. 2006).
//! Measured 2026-12-09 on the bench: an identity that only rose froze the broad domain (stem
//! 0.48 to 0.69 vessel at its widest).
//!
//! Sugar passes from cell to cell through the pores of their walls, slowly, toward the poorer
//! one; between two cells of a vessel it passes fast, because sieve tubes are open to each other
//! and the sugar a cell holds draws water in, which pushes the sap toward where sugar is used
//! (pressure flow, Münch 1930). Both read as an exchange that levels the two concentrations.
//! PROTOTYPE (2026-12-09), judge only until adopted, off in the default genome.

use crate::params::Params;

/// New vessel identity of a cell of youth `youth` that holds `vein` (0 to 1) and through which
/// `flow` auxin flows (a concentration per step, the length of `Gathered::flux` over the volume):
/// toward `called(flow)`, up or down, as far as the cell is still competent (`vein_competent`).
#[inline]
pub fn becomes(p: &Params, vein: f32, flow: f32, youth: f32) -> f32 {
    vein + p.vein_rate * vein_competent(p, youth) * (called(p, flow) - vein)
}

/// The vessel identity a flow of auxin `flow` calls for: `flow / (vein_half + flow)`, or, as
/// far as `vein_steep` says, a switch `flow^n / (vein_half^n + flow^n)` with `n = vein_steep`.
/// A cell commits to the vessel through a switch: auxin flowing through it switches on
/// MONOPTEROS, which switches on ATHB8, which feeds back on both (Donner et al. 2009, Scarpella et
/// al. 2006). Models of canalisation lay narrow veins only when the answer to the flow grows
/// faster than the flow; one that saturates lays broad ones (Feugier et al. 2005). Measured
/// 2026-12-11 on the card (bench seedling, 24000 steps): with the answer that saturates, most
/// cells with some flow become vessels, in patches, their touching pairs as squarely along the
/// plant as any four cells of the tissue (0.58 to 0.60 against 0.57).
/// PROTOTYPE (2026-12-11), judge and card, off in the default genome.
#[inline]
pub fn called(p: &Params, flow: f32) -> f32 {
    if p.vein_steep > 0.0 {
        let (f, h) = (flow.powf(p.vein_steep), p.vein_half.powf(p.vein_steep));
        f / (h + f).max(f32::MIN_POSITIVE)
    } else {
        flow / (p.vein_half + flow).max(f32::MIN_POSITIVE)
    }
}

/// How far a cell of youth `youth` can still take on or lose the vessel identity: 1 at full
/// youth, `1 - vein_young` once mature. Strands are laid in the young tissue under a tip, as
/// procambium, where the auxin drained from the tip runs in narrow files, and the mature stem
/// keeps the strands it inherits; mature cells take the identity on only after a wound (Sachs
/// 1981, Scarpella et al. 2006: the vascular pattern is set while the tissue is young; Esau 1965:
/// procambium differentiates just behind the apex). Measured 2026-12-11 on the card (bench
/// seedling, 24000 steps): vessels made by every cell, mature or not, lie as patches, their
/// touching pairs as squarely along the plant as any four cells of the tissue (0.58 to 0.60
/// against 0.57), because the mature stem, which makes most of the auxin a little everywhere
/// (`production`), carries a flow spread over its whole section.
/// PROTOTYPE (2026-12-11), judge and card, off in the default genome.
#[inline]
pub fn vein_competent(p: &Params, youth: f32) -> f32 {
    1.0 - p.vein_young + p.vein_young * youth
}

/// How many times its auxin pumps a cell of vessel identity `vein` carries.
#[inline]
pub fn pumps(p: &Params, vein: f32) -> f32 {
    1.0 + p.vein_pumps * vein
}

/// How many times more auxin a cell of vessel identity `vein` holds than an ordinary cell next to
/// it once the auxin that leaks between them has settled: the cells that announce a vessel carry
/// more of the carriers that take auxin in (LAX2 in the vessels of seedlings, Péret et al. 2012),
/// so they hold auxin richer than their neighbours, whose pumps turn toward the richer cell
/// (`rules::pulls`) and feed it. Measured 2026-12-09 on the bench, before this rule: the auxin of
/// the stem flows down spread over its whole section (no cell of the stem carries a strong flow),
/// and a cell that drains grows poorer, so its neighbours turn their pumps away from it.
#[inline]
pub fn takes(p: &Params, vein: f32) -> f32 {
    1.0 + p.vein_takes * vein
}

/// How many times more sugar, as a concentration, a cell of vessel identity `vein` holds than an
/// ordinary cell next to it once the sugar passing between them has settled: the companion cells
/// of the phloem take sucrose up against its gradient (the SUC2 carrier, Gottwald et al. 2000,
/// Srivastava et al. 2008), so the sap of a sieve tube is many times richer than the cells around
/// it, and the pressure that drives it is built where it is loaded. Measured 2026-12-11 on the
/// card (bench seedling, 24000 steps): with vessels that only pass sugar faster, the whole plant
/// holds 0.05 to 0.06 of sugar, the root a gradient down to none at its tip, which is short: the
/// growing tissue along the way takes it all out of the stream.
/// PROTOTYPE (2026-12-11), off in the default genome.
#[inline]
pub fn loads(p: &Params, vein: f32) -> f32 {
    1.0 + p.vein_loads * vein
}

/// Share of the way to levelling their sugar that two cells of vessel identity `a` and `b` go in
/// one step: through any wall, and fast where both belong to a vessel.
#[inline]
pub fn sugar_passes(p: &Params, a: f32, b: f32) -> f32 {
    p.sugar_spread + sap_passes(p, a, b)
}

/// The part of `sugar_passes` that flows inside a vessel, between two of its cells.
#[inline]
pub fn sap_passes(p: &Params, a: f32, b: f32) -> f32 {
    p.sugar_flow * a.min(b)
}

/// How many more times, within one step, the sap moves along the vessels (`rules::sap_moves`,
/// run by the engine before the step). In the real plant the sap of a sieve tube flows as a
/// whole, pushed by pressure, about a metre an hour (Knoblauch et al. 2016), crossing thousands
/// of cells in the time a cell grows a little; in the model a cell only trades with its
/// neighbours, and the share traded must stay small for the trade to settle, so sugar moved no
/// further than one cell a step (measured 2026-12-11: the root tip of the bench seedling held
/// none). Rounds restricted to the vessels let the sap outrun growth while each round stays a
/// local, settled trade; walls and growth still act once a step.
/// PROTOTYPE (2026-12-11), off in the default genome.
#[inline]
pub fn rounds(p: &Params) -> usize {
    p.sap_rounds.max(0.0) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on() -> Params {
        Params {
            vein_rate: 0.1,
            vein_half: 1.0,
            vein_pumps: 2.0,
            vein_takes: 1.0,
            sugar_spread: 0.01,
            sugar_flow: 0.2,
            ..Params::default()
        }
    }

    #[test]
    fn a_cell_becomes_a_vessel_where_auxin_flows_and_goes_back_where_it_stops() {
        let p = on();
        assert_eq!(becomes(&p, 0.0, 0.0, 1.0), 0.0);
        let rich = becomes(&p, 0.0, 9.0, 1.0);
        assert!((rich - 0.09).abs() < 1e-6, "{rich}");
        assert!(becomes(&p, 0.0, 1.0, 1.0) < rich);
        // No flow left: the identity fades.
        assert!((becomes(&p, 0.7, 0.0, 1.0) - 0.63).abs() < 1e-6);
        // Youth plays no part unless `vein_young` says so.
        assert_eq!(becomes(&p, 0.7, 0.0, 0.0), becomes(&p, 0.7, 0.0, 1.0));
    }

    #[test]
    fn a_steep_answer_makes_a_vessel_only_of_a_strong_flow() {
        let steep = Params {
            vein_steep: 4.0,
            ..on()
        };
        // At the half flow both answers give one half.
        assert!((called(&steep, 1.0) - 0.5).abs() < 1e-6);
        assert!((called(&on(), 1.0) - 0.5).abs() < 1e-6);
        // Below it, the switch answers far less; above it, far more.
        assert!((called(&steep, 0.5) - 1.0 / 17.0).abs() < 1e-6);
        assert!((called(&on(), 0.5) - 1.0 / 3.0).abs() < 1e-6);
        assert!((called(&steep, 2.0) - 16.0 / 17.0).abs() < 1e-6);
        assert_eq!(called(&steep, 0.0), 0.0);
    }

    #[test]
    fn a_mature_cell_keeps_the_vessel_identity_it_has_as_far_as_vein_young_says() {
        let p = Params {
            vein_young: 1.0,
            ..on()
        };
        // Mature: no flow makes it a vessel, no lack of flow unmakes it.
        assert_eq!(becomes(&p, 0.0, 9.0, 0.0), 0.0);
        assert_eq!(becomes(&p, 0.7, 0.0, 0.0), 0.7);
        // Young: as before.
        assert!((becomes(&p, 0.0, 9.0, 1.0) - 0.09).abs() < 1e-6);
        // Half way.
        let half = Params {
            vein_young: 0.5,
            ..on()
        };
        assert!((becomes(&half, 0.0, 9.0, 0.0) - 0.045).abs() < 1e-6);
    }

    #[test]
    fn a_vessel_carries_more_pumps_and_passes_sugar_fast_only_to_a_vessel() {
        let p = on();
        assert_eq!(pumps(&p, 0.0), 1.0);
        assert_eq!(pumps(&p, 1.0), 3.0);
        assert_eq!(takes(&p, 0.5), 1.5);
        assert_eq!(sugar_passes(&p, 1.0, 0.0), 0.01);
        assert!((sugar_passes(&p, 1.0, 1.0) - 0.21).abs() < 1e-6);
    }

    #[test]
    fn everything_is_still_when_the_vessels_are_off() {
        let p = Params::default();
        assert_eq!(becomes(&p, 0.3, 5.0, 0.0), 0.3);
        assert_eq!(pumps(&p, 1.0), 1.0);
        assert_eq!(takes(&p, 1.0), 1.0);
        assert_eq!(loads(&p, 1.0), 1.0);
        assert_eq!(rounds(&p), 0);
        assert_eq!(sap_passes(&p, 1.0, 1.0), 0.0);
        assert_eq!(sugar_passes(&p, 1.0, 1.0), 0.0);
    }
}
