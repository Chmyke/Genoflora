//! Parameters of the cell rules. Lengths are in units of `r_div`; rates are per step.

/// A cell divides by length once its half-length passes the longest by this share. For a round
/// cell the longest equals the dividing radius: without the margin, the last rounding digit of
/// the half-length would decide, differently on the judge and on the GPU.
pub const LENGTH_MARGIN: f32 = 1.001;

/// A cell divides only while its youth is above this.
pub const YOUNG: f32 = 0.5;

/// Radius factor of a daughter cell: volume is split evenly, so `r / cbrt(2)`.
pub const INV_CBRT2: f32 = 0.793_700_5;

/// Placeholder until the genome provides them: one fixed set of rates shared by every cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    /// Seed of every random draw (division axes, test tissues).
    pub seed: u32,
    /// Radius at which a cell divides.
    pub r_div: f32,
    /// Radius gained per step by a cell saturated with hormone.
    pub growth: f32,
    /// Hormone concentration at which a cell grows at half that speed.
    pub half_sat: f32,
    /// Mobility under compression (overlapping cells push each other apart).
    pub mob_rep: f32,
    /// Mobility under tension (close cells pull each other, tent profile, zero at the reach).
    pub mob_adh: f32,
    /// Adhesion and diffusion range, as a factor of the sum of the two radii.
    pub reach: f32,
    /// Share of the auxin gap with each neighbour closed per step (the gap is in concentration).
    /// Stable while it stays well below one over the number of neighbours.
    pub diffusion: f32,
    /// Share of its auxin a fully polarised cell pumps, per step, to a neighbour lying straight
    /// along its polarity (active transport by the PIN pumps).
    pub polar: f32,
    /// Share of the way the pump polarity moves toward its target per step (how fast the pumps
    /// are moved from one side of the cell to another).
    pub pin_rate: f32,
    /// How far the pumps hold their place by themselves, from 0 to 1. At 0 they sit where the
    /// pulls of the moment say, and spread evenly around the cell once nothing pulls. At 1 they
    /// stay where they are until something pulls them elsewhere, and move as fast as the pull is
    /// strong: a cell puts its pumps back on the side it takes them from (Kleine-Vehn et al.
    /// 2011), which is why a cut piece of stem turned upside down keeps carrying auxin toward its
    /// own base.
    pub pin_hold: f32,
    /// Auxin concentration at which a cell weighs both ways of placing its pumps equally: below,
    /// mostly toward the richer neighbours; above, mostly along the auxin flowing through it.
    pub pin_switch: f32,
    /// How fairly a cell reads which of its neighbours are richer, from 0 to 1. At 0 it adds up
    /// what its neighbours hold, so a cell of the skin, with neighbours on one side only, pumps
    /// inward even when they all hold the same. At 1 it reads only how they differ from one
    /// another (a gradient), so even neighbours pull its pumps nowhere. On (1) in the default genome
    /// since 2026-12-02.
    pub pin_fair: f32,
    /// How steeply the pumps of a cell follow its richer neighbours, per unit of how much more
    /// auxin a neighbour holds than the cell (`rules::steep_pull`). 0: in proportion to what each
    /// neighbour holds. PROTOTYPE (2026-12-09), judge and card since 2026-12-13.
    pub pin_steep: f32,
    /// How much what is pumped toward a cell saturates with the auxin it holds
    /// (`rules::takes_in`). 0: not at all. PROTOTYPE (2026-12-09), judge only until adopted.
    pub pin_sat: f32,
    /// Auxin flow through a cell at which its pumps follow the flow half as much as they can.
    pub flux_half: f32,
    /// How far the pumps of a cell follow only the auxin that leaves it, rather than all that
    /// flows through it, from 0 to 1 (`Gathered::leaving`): a pump is put on a wall as far as auxin
    /// goes out through that wall (Mitchison 1980, Stoma et al. 2008), so the wall auxin comes in
    /// through draws none to the far side. At 0 a cell fed from above pumps down even into a dead
    /// end. PROTOTYPE (2026-12-10), judge and card, off by default.
    pub pin_leaves: f32,
    /// Share of the way to the vessel identity the auxin flowing through it calls for that a cell
    /// goes per step, never down (`vessels::becomes`). 0: no cell becomes a vessel.
    /// PROTOTYPE (2026-12-09), judge only until adopted.
    pub vein_rate: f32,
    /// Auxin flow through a cell (a concentration per step) at which it is called half a vessel.
    pub vein_half: f32,
    /// How many more auxin pumps a cell of a vessel carries, minus one (`vessels::pumps`).
    /// PROTOTYPE (2026-12-09), judge only until adopted.
    pub vein_pumps: f32,
    /// How many times more auxin a cell of a vessel holds than an ordinary neighbour once the
    /// auxin that leaks between them has settled, minus one (`vessels::takes`).
    /// PROTOTYPE (2026-12-09), judge only until adopted.
    pub vein_takes: f32,
    /// Share of the way to levelling their sugar that any two neighbours go per step, through the
    /// pores of their walls (`vessels::sugar_passes`). PROTOTYPE (2026-12-09), judge and card.
    pub sugar_spread: f32,
    /// The same, added between two cells of a vessel (pressure flow). PROTOTYPE (2026-12-09),
    /// judge only until adopted.
    pub sugar_flow: f32,
    /// How many times more sugar a cell of a vessel holds than an ordinary neighbour once the
    /// sugar passing between them has settled, minus one (`vessels::loads`): phloem loading.
    /// PROTOTYPE (2026-12-11), judge and card, off by default.
    pub vein_loads: f32,
    /// How many more rounds, within one step, the sap moves along the vessels
    /// (`vessels::rounds`), a whole number. PROTOTYPE (2026-12-11), judge and card, off by default.
    pub sap_rounds: f32,
    /// How far a mature cell loses the competence to take on or lose the vessel identity
    /// (`vessels::vein_competent`). PROTOTYPE (2026-12-11), judge and card, off by default.
    pub vein_young: f32,
    /// Hill exponent of the vessel identity a flow of auxin calls for (`vessels::called`); 0
    /// keeps the answer that saturates. PROTOTYPE (2026-12-11), judge and card, off by default.
    pub vein_steep: f32,
    /// How far a cell past dividing size makes no more than its cytoplasm, which stops growing
    /// (`rules::cytoplasm`). PROTOTYPE (2026-12-11), judge and card, off by default.
    pub made_cytoplasm: f32,
    /// How strongly the pumps of a cell inside the plant are drawn to the root end of its own
    /// axis (`Cell::axis`, `rules::polarise`). PROTOTYPE (2026-12-11), judge and card, off by
    /// default.
    pub pin_axis: f32,
    /// How fast the axis of a cell follows where its pumps sit (`rules::polarise`). PROTOTYPE
    /// (2026-12-11), judge and card, off by default.
    pub axis_rate: f32,
    /// How strongly the pumps of a skin cell are drawn to the shoot end of its own axis
    /// (`rules::polarise`). PROTOTYPE (2026-12-12), judge and card, off by default.
    pub skin_axis: f32,
    /// How far the pumps of a skin cell keep off its inner wall, as far as the cell is skin: the
    /// pull toward the inside of the tissue leaves their target, the pull along the skin stays
    /// (`rules::polarise`). In a shoot tip the pumps of the skin sit on its side walls and move
    /// auxin within the skin, not into the cells under it (Reinhardt et al. 2003). PROTOTYPE
    /// (2026-12-13), judge and card, off by default.
    pub skin_flat: f32,
    /// How far the heavy grains settled on the lower side of a cell pull its pumps down (0: the
    /// cell does not sense gravity).
    pub gravisense: f32,
    /// How much of its sense of gravity a cell of the skin loses, per unit of how much it is skin
    /// (`rules::skin`, 0.2 to 0.6 on a real skin): 0, every cell senses gravity alike; 5, a cell
    /// that is skin by 0.2 or more senses none. The skin of a plant holds no heavy grains. On (5)
    /// in the default genome since 2026-12-02.
    pub grav_skin: f32,
    /// Auxin concentration at which a cell holds half of its heavy grains: they form where auxin
    /// peaks, like the cap of a root at its auxin maximum (Sabatini et al. 1999). 0: every cell
    /// holds them all.
    pub statolith_half: f32,
    /// Auxin every cell makes per step, per unit of its volume, in the dark.
    pub production: f32,
    /// Auxin a cell makes on top of that, per step, per unit of its volume, in full light (light
    /// feeds the sugars from which auxin is made). Off in the default genome since 2026-12-02: shade
    /// raises auxin making rather than lowers it (Tao et al. 2008), and young tissues make the
    /// most (young_production).
    pub light_production: f32,
    /// Auxin a cell makes on top of that, per step, per unit of its volume, when fully young:
    /// young tissues make the most auxin, and a leaf makes about a hundred times less once it has
    /// grown (Ljung et al. 2001). 0: youth changes nothing.
    pub young_production: f32,
    /// Fraction of hormone lost per step.
    pub decay: f32,
    /// Fraction of its auxin a cell full of it breaks down per step, on top of `decay`: auxin
    /// switches on what puts it away (the GH3 enzymes that bind it to amino acids, Staswick et
    /// al. 2005), so a cell loses it the faster the more it holds. 0: none.
    pub burn: f32,
    /// Auxin concentration at which a cell breaks it down at half that pace.
    pub burn_half: f32,
    /// Cytokinin a cell makes per step, per unit of its volume, in full light (light wakes the
    /// shoot tip through cytokinin, Pfeiffer et al. 2016).
    pub ck_light: f32,
    /// How far the making of cytokinin is kept to the young skin, from 0 (any lit cell makes it)
    /// to 1 (only a lit cell that is skin and young, in proportion to both): the active cytokinin
    /// of a shoot tip is made by LOG4 in its outer layer (Chickarmane et al. 2012), and light acts
    /// on the tip through it (Pfeiffer et al. 2016). PROTOTYPE (2026-12-09), judge and card
    /// (since 2026-12-11), off by default.
    pub ck_skin: f32,
    /// Same as `diffusion`, for cytokinin.
    /// It has no preferred direction.
    pub ck_diffusion: f32,
    /// Fraction of cytokinin lost per step.
    pub ck_decay: f32,
    /// Cytokinin concentration at which its push on growth is half of its maximum.
    pub ck_half: f32,
    /// Auxin concentration that halves the push of cytokinin: where auxin peaks, a cell switches
    /// cytokinin off on its own (AHP6, Besnard et al. 2014). Below it, auxin helps cytokinin
    /// (`auxin_lifts`).
    pub ck_block: f32,
    /// How many times the brakes of a cell that holds no relay raise `ck_half`: how deaf to
    /// cytokinin a cell is before any relay reaches it (0: no brakes, every cell hears alike).
    pub ck_brake: f32,
    /// How much auxin lifts those brakes too, per unit of its concentration: at `1 / auxin_lifts`
    /// it has lifted half of them (in a shoot tip auxin switches off the type-A ARR genes through
    /// MONOPTEROS, Zhao et al. 2010). 0: auxin leaves them.
    pub auxin_lifts: f32,
    /// Relay concentration that lifts half of those brakes.
    pub relay_frees: f32,
    /// How sharply the relay lifts those brakes, as the exponent of the dose: 1, a little relay
    /// lifts a little of them; higher, a cell keeps its brakes until it holds about `relay_frees`,
    /// then drops them all, like a switch (a gene answers what binds it in pairs or more as a
    /// threshold, not in proportion). With brakes that drop at once a cell is either off or on:
    /// the relay holds itself where it is, and nowhere else.
    pub relay_steep: f32,
    /// Relay a cell makes per step, per unit of its volume, when cytokinin calls at its fullest
    /// (cytokinin does not keep a shoot cell young by itself: it switches on a protein, WUS, that
    /// passes from cell to cell and does).
    pub relay_made: f32,
    /// How far making the relay needs the cell to be young, from 0 (any cell that hears
    /// cytokinin makes it) to 1 (in proportion to its youth): a cell that has matured has lost
    /// the competence of the meristem (Gordon et al. 2009). PROTOTYPE (2026-12-09), judge and card.
    pub relay_young: f32,
    /// Sugar a mature cell makes per step, per unit of its volume, in full light (`sugar::made`).
    /// PROTOTYPE (2026-12-09), judge and card, off by default.
    pub photo: f32,
    /// Share of the sugar a mature cell makes that a fully young cell makes in the same light
    /// (`sugar::made`): its plastids. 0: a young cell makes none. PROTOTYPE (2026-12-10), judge
    /// and card.
    pub plastid_young: f32,
    /// Sugar a cell spends per unit of volume it grows (`sugar::afford`). 0: growth is free.
    /// PROTOTYPE (2026-12-09), judge and card, off by default.
    pub growth_cost: f32,
    /// How far the sugar a cell holds keeps it young only in proportion to how young it is
    /// (`sugar::wakes`): 0, any cell; 1, only a meristematic one. PROTOTYPE (2026-12-09).
    pub tor_young: f32,
    /// How far a cell starved of sugar holds its youth where it is instead of letting its
    /// hormones move it (`sugar::pace`): 0, starving changes nothing; 1, a cell with no sugar at
    /// all neither matures nor turns young. PROTOTYPE (2026-12-10), judge only until adopted.
    pub starve_holds: f32,
    /// How strongly the sugar a cell holds calls the relay through TOR, beside cytokinin
    /// (`sugar::calls`). 0: only cytokinin does. PROTOTYPE (2026-12-09), judge and card.
    pub tor_relay: f32,
    /// How far the sugar a cell holds gates the call of cytokinin on the relay instead of adding to
    /// it, from 0 to 1 (`sugar::calls`): light, through cytokinin, and sugar converge on TOR, and
    /// WUS needs both, sugar as energy rather than as a signal of its own (Pfeiffer et al. 2016).
    /// 1: a cell with no sugar makes no relay, however much cytokinin it reads. PROTOTYPE
    /// (2026-12-13), judge and card, off by default.
    pub tor_gates: f32,
    /// Youth at which a cell has lost half its competence to be called young (`fate::competence`).
    /// PROTOTYPE (2026-12-09), judge and card, off by default.
    pub commit_half: f32,
    /// How steep the commitment to mature is (`fate::competence`). 0: no commitment, youth is a
    /// dial any cell can turn back up. PROTOTYPE (2026-12-09), judge and card, off by default.
    pub commit_steep: f32,
    /// Share of the way to the meristem identity its signals call for that a cell goes per step
    /// (`fate::identity`). 0: no identity apart from youth, commitment is read on youth itself
    /// (`fate::competence`). PROTOTYPE (2026-12-10), judge and card, off by default.
    pub identity_rate: f32,
    /// How far the meristem identity of a cell calls itself, beside the signals that call it
    /// (`fate::identity`). PROTOTYPE (2026-12-10).
    pub identity_self: f32,
    /// How far the cells under the skin make the restraint too, told by the relay, as the stem
    /// cells of all three layers make CLV3 (`centre::makes_restraint`). 0: the skin alone.
    /// PROTOTYPE (2026-12-09), judge only until adopted.
    pub restraint_inner: f32,
    /// How far a dose of relay near the full switches the restraint off rather than on (WUS reads
    /// CLV3 as a threshold, Perales et al. 2016; `centre::makes_restraint`). 0: the more relay,
    /// the more restraint. PROTOTYPE (2026-12-09), judge and card, off by default.
    pub restraint_dual: f32,
    /// Repressor a cell makes per step, per unit of its volume, as far as it is skin (`Cell::skin`):
    /// the epidermis of a shoot tip sends a short-range signal that keeps the relay out of the
    /// layers under it, while its cytokinin reaches further, so that WUS is made only in a band
    /// at some depth under the skin (Gruel et al. 2016, whose repressor is still unnamed). 0: none,
    /// the relay is made wherever cytokinin calls. PROTOTYPE (2026-12-13), judge only until adopted.
    pub skin_represses: f32,
    /// Same as `diffusion`, for that repressor.
    pub repress_diffusion: f32,
    /// Fraction of the repressor lost per step: higher than for cytokinin, so that it reaches
    /// less far.
    pub repress_decay: f32,
    /// Repressor concentration at which a cell makes only half of the relay it would.
    pub repress_half: f32,
    /// How fast the wall of a cell hardens as it matures, per step: its stiffness (`Cell::wall`,
    /// 0 soft, 1 rigid) moves toward how far the cell has matured (`1 - youth`). A cell that has
    /// left the meristem stops dividing but goes on stretching, by the water it takes up, past the
    /// length at which a young cell divides, as long as its wall still yields; the wall stiffens
    /// as the cell matures and the stretching stops (Cosgrove 2005; the hypocotyl of a seedling
    /// grows by stretching cells that no longer divide, Gendreau et al. 1997). 0: off, and every
    /// cell stops stretching at `max_half_length`, young or mature.
    /// PROTOTYPE (2026-12-16), judge and card, off by default.
    pub wall_hardens: f32,
    /// Longest half-length a cell that has fully matured may reach while its wall yields, in
    /// units of `r_div` (a young cell divides at `max_half_length` first): a bound of the
    /// neighbour search, which must hold the longest cell, not a target. Read only while
    /// `wall_hardens` is on.
    pub wall_longest: f32,
    /// How far sugar needs auxin to wake a meristematic cell, from 0 (sugar alone wakes it, as
    /// before) to 1 (sugar wakes it only as far as it hears auxin, half at `tor_auxin_half`).
    /// Glucose alone switches TOR on in the root tip, which holds auxin; in the shoot tip it does
    /// so only with auxin, which light raises there (Li et al. 2017): a shoot tip kept in the dark
    /// on its seed reserve stays still while its hypocotyl stretches.
    /// PROTOTYPE (2026-12-16), judge and card, off by default.
    pub tor_auxin: f32,
    /// How far darkness lets a cell stretch along its growth direction with little auxin, from 0
    /// (only auxin lets it, as before) to 1 (in full darkness it stretches as if it held plenty).
    /// In the dark the PIF factors are stable and switch on the genes of cell stretching
    /// directly, with gibberellins and brassinosteroids; light makes phytochrome break them down
    /// (Leivar and Quail 2011). A seedling under the soil stretches its hypocotyl even while its
    /// shoot tip, asleep, makes little auxin.
    /// PROTOTYPE (2026-12-16), judge and card, off by default.
    pub pif_stretch: f32,
    /// How far a cell's move is drawn, every step, toward the mean move its touching neighbours
    /// made at their last step, from 0 (cells slide freely past each other, as before) up to,
    /// but not reaching, 1. Plant cells are glued to their neighbours by the middle lamella and do not slide past
    /// them; a tissue only deforms as a whole. Where it stretches evenly, the mean move of the
    /// neighbours is the cell's own, and nothing is held back; only sliding is (measured
    /// 2026-12-17: the cells of a stretching hypocotyl slide into side-by-side files).
    /// PROTOTYPE (2026-12-17), judge and card, off by default.
    pub slide_drag: f32,
    /// How far the genes of a lateral organ (`Cell::organ`) keep the meristem's identity off,
    /// from 0 (they do nothing, as before) to 1. In cotyledons and leaves AS1 and AS2 keep the
    /// KNOX genes (STM) off for good, a state their daughters keep (Byrne et al. 2000; Lodha et
    /// al. 2013): an organ never turns back into a meristem, whatever signal of the tip reaches
    /// it (measured 2026-12-17: lit cotyledons took the meristem's identity, 0.83, and
    /// proliferated).
    /// PROTOTYPE (2026-12-17), judge and card, off by default.
    pub organ_silences: f32,
    /// Share of the way per step a cell that answers auxin as a new organ (`Cell::bud`) moves
    /// toward being an organ for good (`Cell::organ`, through `fate::founds`): the genes of the
    /// organ (AS1, AS2) are switched on where the auxin of a flank peaks and then hold
    /// themselves on, KNOX off (Byrne et al. 2000; Lodha et al. 2013). Measured 2026-12-19 on the
    /// embryo: the flank outgrowths answer as organs (`bud` 0.1 to 0.46) only while the peak
    /// lasts, keep the meristem's identity (0.64 to 0.85) and grow as branches. 0: no cell ever
    /// becomes an organ but those laid so.
    /// PROTOTYPE (2026-12-19), judge and card, off by default.
    pub bud_organ: f32,
    /// How far the meristem identity of a cell of the shoot's pole (`Cell::shoot`) holds itself
    /// only where the cell hears cytokinin (`fate::memory`), from 0 (a memory of the cell alone,
    /// as before) to 1. STM keeps itself
    /// on through cytokinin: it switches on cytokinin making (IPT7), and cytokinin keeps STM on
    /// (Jasinski et al. 2005, Yanai et al. 2005); a cell that leaves the cytokinin of the tip
    /// loses it. Measured 2026-12-19: the mature stem kept the identity (0.93) and its cells
    /// woke as branches.
    /// PROTOTYPE (2026-12-19), judge and card, off by default.
    pub identity_ck: f32,
    /// How far the meristem identity of a cell of the root's pole holds itself only where the
    /// cell hears auxin (`fate::memory`), from 0 (a memory of the cell alone) to 1: PLETHORA
    /// follows the auxin maximum of the root tip (Aida et al. 2004, Galinha et al. 2007).
    /// Measured 2026-12-19: the root tip hears no cytokinin and kept its identity (0.93) by the
    /// cell's own memory alone.
    /// PROTOTYPE (2026-12-19), judge and card, off by default.
    pub identity_auxin: f32,
    /// What the competence to make the relay (`relay_young`) is read on, from 0 (the cell's
    /// youth: it divides) to 1 (its meristem identity: it is a cell of the meristem, dividing or
    /// not). WUS needs the meristem state, STM, not division (Su et al. 2020): an arrested shoot
    /// tip, buried in the dark, keeps it. Measured 2026-12-21: the buried tip held its identity
    /// (0.93) but lost its youth (0.04), and the relay never came back once in the light.
    /// PROTOTYPE (2026-12-21), judge and card, off by default.
    pub relay_identity: f32,
    /// Cytokinin a meristematic cell makes, per volume and step, as far as it is meristematic:
    /// the other half of that loop (STM switches on IPT7, Yanai et al. 2005). 0: only light
    /// makes cytokinin (`ck_light`).
    /// PROTOTYPE (2026-12-19), judge and card, off by default.
    pub stm_ck: f32,
    /// Auxin a cell holds, by volume, at which sugar wakes it half as far as it could
    /// (`tor_auxin`).
    pub tor_auxin_half: f32,
    /// Same as `diffusion`, for the relay.
    pub relay_diffusion: f32,
    /// Fraction of the relay lost per step.
    pub relay_decay: f32,
    /// Relay concentration that keeps a cell half young.
    pub relay_half: f32,
    /// Restraint signal a cell of the skin makes per step, per unit of its volume, when it holds
    /// plenty of relay (the top cells of a shoot tip, told by the relay, make a small peptide,
    /// CLV3, that goes back down and switches the relay off; 0: none). A cell is skin as far as
    /// its neighbours all lie on one side of it (`rules::skin`: an inner cell makes none).
    pub restraint_made: f32,
    /// Same as `diffusion`, for the restraint signal.
    pub restraint_diffusion: f32,
    /// Fraction of the restraint signal lost per step.
    pub restraint_decay: f32,
    /// Restraint concentration at which a cell makes only half of the relay cytokinin calls for.
    pub restraint_half: f32,
    /// Relative growth per step along the growth direction, for a cell holding just the right
    /// amount of auxin (this growth adds volume, like water taken up).
    pub elong: f32,
    /// Auxin concentration at which that growth reaches half its pace...
    pub e_half: f32,
    /// ...and the one above which it is held back by half.
    pub e_block: f32,
    /// How many times faster a cell grows along its growth direction in full darkness than in
    /// full light, minus one (0: light changes nothing). Light holds the lengthening of a cell
    /// back: a seedling under the soil stretches on its reserves until it reaches the light
    /// (etiolation), then stops stretching and wakes its tip.
    /// PROTOTYPE (2026-11-28), off in the default genome.
    pub dark_stretch: f32,
    /// How much the pressure of its neighbours holds back the growth of a cell: growth stops once
    /// the sum of their overlaps reaches `1 / squeeze_hold` of its radius (0: it grows whatever
    /// presses on it).
    pub squeeze_hold: f32,
    /// Share of the way a cell's youth moves per step toward what its auxin calls for (how fast
    /// cells mature, or turn young again).
    pub youth_rate: f32,
    /// Auxin concentration that keeps a cell half young: more keeps it young, less lets it mature.
    /// The relay keeps a cell young too (`relay_half`), and it is made where cytokinin gathers
    /// while auxin is scarce (`ck_half`, `ck_block`): the two hormones swap roles between the
    /// root tip and the shoot tip.
    pub youth_half: f32,
    /// Reserve the seed cell starts with, as a concentration (0: none). A seed is an embryo packed
    /// with food: its cells live on it before any signal can tell them apart. Nothing makes it
    /// again, and a division shares it, so each round of growth halves what a cell holds: the
    /// embryo is young all over for about as many rounds as `seed_reserve` holds doublings of
    /// `reserve_half`, then its cells fall back on their hormones.
    pub seed_reserve: f32,
    /// How polarised the auxin pumps of the seed are at first, toward its root end, from 0 to 1.
    /// An embryo comes with its top-bottom axis set (its auxin flows toward the root pole before
    /// it germinates), and the daughters of a cell keep its polarity.
    pub seed_polarity: f32,
    /// How far the cells of the seed already lengthen along its root-to-shoot axis, from 0 (a
    /// direction drawn at random) to 1. The cells of an embryo lie in files along its axis and
    /// lengthen along it when it germinates (Gendreau et al. 1997); the daughters of a cell keep
    /// its growth direction. On (1) in the default genome since 2026-12-03, once the stress a cell
    /// feels turns that direction (`stress_align`): alone, it gave a plant whose cells lay across
    /// its stem when the seed lay on its side.
    pub seed_axis: f32,
    /// How the seed lies in the soil: the angle, in degrees, between its root end and the way
    /// heavy things fall (environment). 0: root end down; 90: the seed lies on its side.
    pub seed_tilt: f32,
    /// Whether the seed holds an organised embryo (`embryo::lay`) rather than one round cell: 0
    /// for the round seed, above 0 for the embryo. A seed comes from the mother plant with its
    /// embryo already made: root, hypocotyl, two cotyledons, both tips and a vessel strand.
    /// Sizes below are in laid cell diameters (`embryo::CELL` dividing radii each), chosen for
    /// the card, never copied from a species.
    pub embryo: f32,
    /// Length of the embryonic root (radicle), root tip included.
    pub embryo_root: f32,
    /// Length of the hypocotyl, shoot tip included.
    pub embryo_hypocotyl: f32,
    /// Radius of the embryo's axis (radicle and hypocotyl).
    pub embryo_radius: f32,
    /// Depth of each tip from its end of the axis: the cells that are meristem.
    pub embryo_tip: f32,
    /// Length of a cotyledon.
    pub embryo_cotyledon: f32,
    /// Width of a cotyledon.
    pub embryo_cotyledon_width: f32,
    /// Thickness of a cotyledon.
    pub embryo_cotyledon_thick: f32,
    /// Angle between a cotyledon and the axis, in degrees.
    pub embryo_cotyledon_angle: f32,
    /// Radius of the vessel strand (procambium), along the axis and the middle of the cotyledons.
    pub embryo_strand: f32,
    /// How deep under the soil surface the highest cell of the embryo lies.
    pub embryo_depth: f32,
    /// Reserve concentration that keeps a cell half young and makes it grow at half its pace.
    pub reserve_half: f32,
    /// Share of the way a cell moves per step toward being skin or not, as its place says: a cell
    /// on the outside of a plant becomes its skin (the outer layer switches on its own genes,
    /// ATML1, by lying outside), keeps that for a while and hands it to its daughters. 0: no cell
    /// ever becomes skin.
    pub skin_rate: f32,
    /// Share of its walls that must face no other cell (`rules::exposed`) for a cell to become
    /// half skin. Measured 2026-12-03 on a stem: 0.22 to 0.72 on its surface, 0.04 to 0.26 inside.
    pub skin_half: f32,
    /// How sharply a cell becomes skin around `skin_half`, as the exponent of that share: a cell
    /// is skin or is not, like a gene that is on or off.
    pub skin_steep: f32,
    /// Share of the way a cell moves per step toward having the genes of a new organ on or off,
    /// as its place and its auxin say: where the auxin of the skin peaks on the flank of a shoot,
    /// its cells switch on genes that make them proliferate and an organ grows out there
    /// (AINTEGUMENTA and PLETHORA, switched on by auxin through MONOPTEROS: Prasad et al. 2011,
    /// Pinon et al. 2013). A cell that has them on stays young and grows. 0: no cell ever does.
    pub bud_rate: f32,
    /// How far a cell that answers auxin as a new organ (`Cell::bud`) leaves the meristem: its
    /// meristem identity is called down to `1 - bud_leaves * bud` of what it would be, and its
    /// youth comes from the organ's own genes, not from the meristem. Where the auxin of a flank
    /// peaks, MONOPTEROS switches on the genes of the organ, which switch the meristem genes off
    /// (AS1 and AS2 silence KNOX, Byrne et al. 2000, Hay et al. 2006, Heisler et al. 2005), while
    /// AINTEGUMENTA and PLETHORA keep its cells dividing: the primordium grows as an organ that
    /// ends (a leaf), not as a new tip. 0: a bud keeps its cells meristematic (a branch).
    /// PROTOTYPE (2026-12-13), judge and card, off by default.
    pub bud_leaves: f32,
    /// How far the skin makes no relay of its own, as far as it is skin: WUS is made in the
    /// organising centre, under the outer layers, and reaches them only as the protein that moves
    /// up (Mayer et al. 1998, Yadav et al. 2011). 0: a skin cell makes relay like any other.
    /// PROTOTYPE (2026-12-15), judge and card, off by default.
    pub relay_inner: f32,
    /// Auxin concentration at which a young skin cell has those genes half on.
    pub bud_half: f32,
    /// How sharply it switches them on around `bud_half`, as the exponent of the dose.
    pub bud_steep: f32,
    /// How far the relay a cell holds keeps it from answering auxin (WUS switches off the genes of
    /// the auxin response, Ma et al. 2019): 1, a cell full of relay does not answer at all; 0, the
    /// relay changes nothing to it.
    pub relay_dulls: f32,
    /// Auxin concentration at which a cell under the skin carries half of its full set of auxin
    /// pumps: auxin switches on the genes of its own pumps (Vieten et al. 2005), and under the
    /// skin of a shoot tip they come up only where an organ starts (Reinhardt et al. 2003). The
    /// skin carries them all. 0: every cell carries them all.
    pub pin_half: f32,
    /// How far the plate of a dividing cell grows from its centre toward its wall at every
    /// division round (a length). A cell is cut in two only once its plate reaches its wall, so a
    /// wide cell takes longer to divide than a narrow one (see `docs/Mitose par plaque.md`).
    pub plate_speed: f32,
    /// Share of the way to its round shape that a flat face no longer pressed by a neighbour
    /// relaxes at every step: the water inside rounds a wall that nothing holds flat.
    pub face_relax: f32,
    /// How many times faster a cell under the skin grows, minus one, once it answers auxin in
    /// full: where auxin is answered in a shoot tip the walls under the skin soften before
    /// anything grows out (their pectins change, Peaucelle et al. 2011), and a softer wall yields
    /// more to the same pressure. The cell answers as for a new organ (`bud_half`, `bud_steep`,
    /// only as far as it hears cytokinin and as the relay lets it). 0: no wall ever softens.
    pub wall_soft: f32,
    /// How many times more auxin a skin cell holds than an inner cell next to it once the auxin
    /// that leaks between them has settled, minus one: the skin of a shoot tip carries the
    /// carriers that take auxin up from the walls (AUX1 and LAX), which keeps in the skin the
    /// auxin its pumps move around (Bainbridge et al. 2008). 0: auxin settles at the same
    /// concentration in every cell.
    pub skin_takes: f32,
    /// Longest half-length of a cell, in units of `r_div`: a cell that reaches it divides.
    pub max_half_length: f32,
    /// How fast the growth direction of a cell turns away from the way the cell is stretched the
    /// most, per unit of the stress it feels (`Cell::felt`, a move per step): the fibres of a wall
    /// line up with the strongest pull on it, and the cell grows across them (Hamant et al. 2008).
    /// Sound while it stays well below one over that move. 0: off.
    pub stress_align: f32,
    /// Share of the way the stress a cell feels moves per step toward what its neighbours do to it
    /// at that step (`Gathered::press`): the walls of a cell take a load in slowly. 0: the cell
    /// feels nothing of its own.
    pub stress_memory: f32,
    /// Share of the gap between the stress a cell feels and the stress each neighbour feels that
    /// closes per step: the walls of a tissue are one continuous frame, so the stress in them is a
    /// smooth field, where the contacts of one cell with its few neighbours are uneven. Stable
    /// while it stays well below one over the number of neighbours. 0: each cell feels alone.
    pub stress_spread: f32,
    /// Divisions are evaluated every `divide_every` steps (1: each cell divides as soon as it is
    /// ready, which is what real cells do).
    pub divide_every: u32,
    /// Direction in which heavy things fall (unit vector). Part of the environment, not of the cell.
    pub gravity: [f32; 3],
    /// Height of the soil surface above the origin, where the seed starts (environment).
    pub surface: f32,
    /// Push the soil withstands without giving way, as a move per step: in the soil a cell only
    /// moves by what its push exceeds this (solid friction, environment).
    pub soil_grip: f32,
    /// How hard the soil is: a cell whose walls press on the soil rather than on other cells grows
    /// `1 + soil_hardness` times slower (environment).
    pub soil_hardness: f32,
    /// Depth over which the soil dims the light by a factor e (environment).
    pub light_depth: f32,
    /// How much tissue dims the light that crosses it: a dividing cell's diameter of solid tissue
    /// divides it by e^shade (environment, `canopy`; 0: cells cast no shadow).
    pub shade: f32,
}

impl Params {
    /// Radius of the ball that `capacity` cells can fill around the seed, cells of dividing size
    /// with room to spare: what the neighbour grid and the sky must cover. Long mature cells
    /// (`wall_longest`) widen the cells of the grid, not this reach.
    pub fn tissue_radius(&self, capacity: usize) -> f32 {
        1.6 * (capacity as f32).cbrt() * self.r_div * self.max_half_length.max(1.0)
    }

    /// Longest half-length any cell may reach, in units of `r_div` (at least 1): where a young
    /// cell divides, or, while walls harden (`wall_hardens`), where a mature one stops stretching.
    /// The cells of the neighbour grid are sized on it.
    pub fn longest_half(&self) -> f32 {
        let longest = if self.wall_hardens > 0.0 {
            self.max_half_length.max(self.wall_longest)
        } else {
            self.max_half_length
        };
        longest.max(1.0)
    }

    /// Sets one parameter by its name, from text: what a probe reads on its command line.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let bad = |e: &dyn std::fmt::Display| format!("{name}={value}: {e}");
        let rate = match name {
            "seed" => {
                self.seed = value.parse().map_err(|e| bad(&e))?;
                return Ok(());
            }
            "divide_every" => {
                self.divide_every = value.parse().map_err(|e| bad(&e))?;
                return Ok(());
            }
            "r_div" => &mut self.r_div,
            "growth" => &mut self.growth,
            "half_sat" => &mut self.half_sat,
            "mob_rep" => &mut self.mob_rep,
            "mob_adh" => &mut self.mob_adh,
            "reach" => &mut self.reach,
            "diffusion" => &mut self.diffusion,
            "polar" => &mut self.polar,
            "pin_rate" => &mut self.pin_rate,
            "pin_hold" => &mut self.pin_hold,
            "pin_switch" => &mut self.pin_switch,
            "pin_fair" => &mut self.pin_fair,
            "pin_steep" => &mut self.pin_steep,
            "pin_sat" => &mut self.pin_sat,
            "vein_rate" => &mut self.vein_rate,
            "vein_half" => &mut self.vein_half,
            "vein_pumps" => &mut self.vein_pumps,
            "vein_takes" => &mut self.vein_takes,
            "sugar_spread" => &mut self.sugar_spread,
            "sugar_flow" => &mut self.sugar_flow,
            "vein_loads" => &mut self.vein_loads,
            "sap_rounds" => &mut self.sap_rounds,
            "vein_young" => &mut self.vein_young,
            "vein_steep" => &mut self.vein_steep,
            "made_cytoplasm" => &mut self.made_cytoplasm,
            "pin_axis" => &mut self.pin_axis,
            "axis_rate" => &mut self.axis_rate,
            "skin_axis" => &mut self.skin_axis,
            "skin_flat" => &mut self.skin_flat,
            "flux_half" => &mut self.flux_half,
            "pin_leaves" => &mut self.pin_leaves,
            "gravisense" => &mut self.gravisense,
            "grav_skin" => &mut self.grav_skin,
            "statolith_half" => &mut self.statolith_half,
            "production" => &mut self.production,
            "light_production" => &mut self.light_production,
            "young_production" => &mut self.young_production,
            "decay" => &mut self.decay,
            "burn" => &mut self.burn,
            "burn_half" => &mut self.burn_half,
            "ck_light" => &mut self.ck_light,
            "ck_skin" => &mut self.ck_skin,
            "relay_young" => &mut self.relay_young,
            "photo" => &mut self.photo,
            "plastid_young" => &mut self.plastid_young,
            "growth_cost" => &mut self.growth_cost,
            "tor_young" => &mut self.tor_young,
            "starve_holds" => &mut self.starve_holds,
            "tor_relay" => &mut self.tor_relay,
            "tor_gates" => &mut self.tor_gates,
            "commit_half" => &mut self.commit_half,
            "commit_steep" => &mut self.commit_steep,
            "identity_rate" => &mut self.identity_rate,
            "identity_self" => &mut self.identity_self,
            "restraint_inner" => &mut self.restraint_inner,
            "restraint_dual" => &mut self.restraint_dual,
            "ck_diffusion" => &mut self.ck_diffusion,
            "ck_decay" => &mut self.ck_decay,
            "ck_half" => &mut self.ck_half,
            "ck_block" => &mut self.ck_block,
            "ck_brake" => &mut self.ck_brake,
            "auxin_lifts" => &mut self.auxin_lifts,
            "relay_frees" => &mut self.relay_frees,
            "relay_steep" => &mut self.relay_steep,
            "relay_made" => &mut self.relay_made,
            "relay_diffusion" => &mut self.relay_diffusion,
            "relay_decay" => &mut self.relay_decay,
            "skin_represses" => &mut self.skin_represses,
            "repress_diffusion" => &mut self.repress_diffusion,
            "repress_decay" => &mut self.repress_decay,
            "repress_half" => &mut self.repress_half,
            "wall_hardens" => &mut self.wall_hardens,
            "wall_longest" => &mut self.wall_longest,
            "tor_auxin" => &mut self.tor_auxin,
            "pif_stretch" => &mut self.pif_stretch,
            "slide_drag" => &mut self.slide_drag,
            "organ_silences" => &mut self.organ_silences,
            "bud_organ" => &mut self.bud_organ,
            "identity_ck" => &mut self.identity_ck,
            "identity_auxin" => &mut self.identity_auxin,
            "relay_identity" => &mut self.relay_identity,
            "stm_ck" => &mut self.stm_ck,
            "tor_auxin_half" => &mut self.tor_auxin_half,
            "relay_half" => &mut self.relay_half,
            "restraint_made" => &mut self.restraint_made,
            "restraint_diffusion" => &mut self.restraint_diffusion,
            "restraint_decay" => &mut self.restraint_decay,
            "restraint_half" => &mut self.restraint_half,
            "elong" => &mut self.elong,
            "e_half" => &mut self.e_half,
            "e_block" => &mut self.e_block,
            "dark_stretch" => &mut self.dark_stretch,
            "squeeze_hold" => &mut self.squeeze_hold,
            "youth_rate" => &mut self.youth_rate,
            "youth_half" => &mut self.youth_half,
            "seed_reserve" => &mut self.seed_reserve,
            "reserve_half" => &mut self.reserve_half,
            "seed_polarity" => &mut self.seed_polarity,
            "seed_tilt" => &mut self.seed_tilt,
            "embryo" => &mut self.embryo,
            "embryo_root" => &mut self.embryo_root,
            "embryo_hypocotyl" => &mut self.embryo_hypocotyl,
            "embryo_radius" => &mut self.embryo_radius,
            "embryo_tip" => &mut self.embryo_tip,
            "embryo_cotyledon" => &mut self.embryo_cotyledon,
            "embryo_cotyledon_width" => &mut self.embryo_cotyledon_width,
            "embryo_cotyledon_thick" => &mut self.embryo_cotyledon_thick,
            "embryo_cotyledon_angle" => &mut self.embryo_cotyledon_angle,
            "embryo_strand" => &mut self.embryo_strand,
            "embryo_depth" => &mut self.embryo_depth,
            "seed_axis" => &mut self.seed_axis,
            "max_half_length" => &mut self.max_half_length,
            "skin_rate" => &mut self.skin_rate,
            "skin_half" => &mut self.skin_half,
            "skin_steep" => &mut self.skin_steep,
            "bud_rate" => &mut self.bud_rate,
            "bud_leaves" => &mut self.bud_leaves,
            "relay_inner" => &mut self.relay_inner,
            "bud_half" => &mut self.bud_half,
            "bud_steep" => &mut self.bud_steep,
            "pin_half" => &mut self.pin_half,
            "plate_speed" => &mut self.plate_speed,
            "face_relax" => &mut self.face_relax,
            "wall_soft" => &mut self.wall_soft,
            "skin_takes" => &mut self.skin_takes,
            "relay_dulls" => &mut self.relay_dulls,
            "stress_align" => &mut self.stress_align,
            "stress_memory" => &mut self.stress_memory,
            "stress_spread" => &mut self.stress_spread,
            "surface" => &mut self.surface,
            "soil_grip" => &mut self.soil_grip,
            "soil_hardness" => &mut self.soil_hardness,
            "light_depth" => &mut self.light_depth,
            "shade" => &mut self.shade,
            _ => return Err(format!("unknown parameter {name}")),
        };
        *rate = value.parse().map_err(|e| bad(&e))?;
        Ok(())
    }
}

impl Default for Params {
    fn default() -> Self {
        Self {
            seed: 20_261_124,
            r_div: 1.0,
            growth: 0.001,
            half_sat: 10.0,
            mob_rep: 0.1,
            mob_adh: 0.02,
            reach: 1.2,
            diffusion: 0.02,
            polar: 0.3,
            // BALANCE, measured 2026-12-02 on the card at 32768 cells: with pumps that hold their
            // place, the root tip keeps its auxin peak (dose 30 to 45 against 9) and the root goes
            // 59 to 67 deep for 25 to 27 wide on four seeds (35 for 31 with slow pumps that fade,
            // `pin_rate` 0.001 and `pin_hold` 0), one or two young foci in the air. At a `pin_rate`
            // of 0.003 the root is shorter (35 at 16384 cells), at 0.03 a little longer (45).
            pin_rate: 0.01,
            pin_hold: 1.0,
            pin_switch: 1.0,
            pin_fair: 1.0,
            // Off: tried on the surface bench (docs/Banc de surface.md), judge only until adopted.
            pin_steep: 0.0,
            pin_sat: 0.0,
            vein_rate: 0.0,
            vein_half: 0.0,
            vein_pumps: 0.0,
            vein_takes: 0.0,
            sugar_spread: 0.0,
            sugar_flow: 0.0,
            vein_loads: 0.0,
            sap_rounds: 0.0,
            vein_young: 0.0,
            vein_steep: 0.0,
            made_cytoplasm: 0.0,
            pin_axis: 0.0,
            axis_rate: 0.0,
            skin_axis: 0.0,
            skin_flat: 0.0,
            flux_half: 0.01,
            pin_leaves: 0.0,
            gravisense: 0.3,
            grav_skin: 5.0,
            statolith_half: 3.0,
            production: 0.001,
            light_production: 0.0,
            // BALANCE, measured 2026-12-02 on the card at 16384 cells: at 0.005 the auxin peaks of
            // the skin stay low on the stem, at 0.01 they form just under the tip, at 0.02 the tip
            // is lost. With `polar` 0.3 (at 0.1 the skin makes no peak). The pumps hold their place
            // (`pin_hold`): with the polarity of the seed, that holds the stream of auxin down the
            // stem with no gravity pulling it (measured 2026-12-02: 1 young focus in the air against
            // 58 with neither).
            young_production: 0.01,
            decay: 0.001,
            // BALANCE, measured 2026-11-28 on the card at 16000 cells: root 23 wide at 0, 18 at
            // 0.005, 17 here, 14 at 0.02, the stem unchanged (126 high for 30 wide). While the tip
            // of the stem still lived on auxin, 0.02 left no stem at all.
            burn: 0.01,
            burn_half: 10.0,
            // Off in the default genome: measured on 2026-11-25, cytokinin that only diffuses
            // makes no second pole (see docs/contexte/Feuille de route.md).
            // Cytokinin fades within a few cells of the lit skin that makes it: it tells a cell how
            // deep it lies (measured 2026-11-25: fading ten times slower, it was the same all over
            // the stem and the relay switched on everywhere).
            ck_light: 0.3,
            ck_skin: 0.0,
            relay_young: 0.0,
            photo: 0.0,
            plastid_young: 0.0,
            growth_cost: 0.0,
            tor_young: 0.0,
            starve_holds: 0.0,
            tor_relay: 0.0,
            tor_gates: 0.0,
            commit_half: 0.3,
            commit_steep: 0.0,
            identity_rate: 0.0,
            identity_self: 0.0,
            restraint_inner: 0.0,
            restraint_dual: 0.0,
            ck_diffusion: 0.05,
            ck_decay: 0.01,
            ck_half: 1.0,
            ck_block: 1.0,
            // The relay is a switch: a cell keeps heavy brakes on cytokinin until it holds about
            // `relay_frees` of relay, then drops them, so the relay holds itself where it is on.
            // BALANCE, measured 2026-11-28 around these values, one at a time: the tip of the
            // stem is lost at `ck_brake` 18, `relay_made` 0.12 or `restraint_made` 0.2, and
            // triples at 12, 0.18 or 0.05. A narrow window: to be widened.
            ck_brake: 15.0,
            auxin_lifts: 1.0,
            relay_frees: 2.0,
            relay_steep: 4.0,
            relay_made: 0.15,
            relay_diffusion: 0.005,
            relay_decay: 0.01,
            skin_represses: 0.0,
            repress_diffusion: 0.05,
            repress_decay: 0.1,
            repress_half: 1.0,
            wall_hardens: 0.0,
            wall_longest: 6.0,
            tor_auxin: 0.0,
            pif_stretch: 0.0,
            slide_drag: 0.0,
            organ_silences: 0.0,
            bud_organ: 0.0,
            identity_ck: 0.0,
            identity_auxin: 0.0,
            relay_identity: 0.0,
            stm_ck: 0.0,
            tor_auxin_half: 1.0,
            relay_half: 2.0,
            // BALANCE: sets the size of the shoot tip. Measured 2026-12-03 at 32768 cells, step
            // 20000, with the relay holding the auxin answer down (`relay_dulls`): 1800 to 2800
            // cells at 0.12 (stem 36 wide), 800 to 1550 here on four seeds, upright or lying; at 0.2
            // the tip is lost. Before `relay_dulls` (2026-12-02): 640 to 930 at 0.12, lost at 0.16.
            restraint_made: 0.16,
            restraint_diffusion: 0.05,
            restraint_decay: 0.01,
            restraint_half: 1.0,
            // Cells stretch where auxin is moderate, along the auxin that flows through them.
            elong: 0.002,
            e_half: 0.2,
            e_block: 1.0,
            dark_stretch: 0.0,
            squeeze_hold: 1.0,
            youth_rate: 0.01,
            // Auxin keeps a cell young at the dose of a root tip only (10 to 40 there, 0.1 to 0.3
            // in a stem): the tip of the stem owes it nothing. At 3, until 2026-11-28, auxin
            // picked who divided in the stem, a part it does not play in a plant.
            youth_half: 10.0,
            // BALANCE: the embryo is young all over for about six rounds. Measured 2026-11-28:
            // stem 73 high for 18 wide at 16, 97 for 31 here, 98 for 29 at 256; but at 16 the tip
            // is lost once auxin breaks itself down.
            seed_reserve: 64.0,
            reserve_half: 1.0,
            seed_polarity: 1.0,
            seed_tilt: 0.0,
            embryo: 0.0,
            embryo_root: 6.0,
            embryo_hypocotyl: 12.0,
            embryo_radius: 3.0,
            embryo_tip: 2.0,
            embryo_cotyledon: 6.0,
            embryo_cotyledon_width: 4.0,
            embryo_cotyledon_thick: 2.0,
            embryo_cotyledon_angle: 30.0,
            embryo_strand: 1.0,
            embryo_depth: 1.0,
            seed_axis: 1.0,
            max_half_length: 2.25,
            // BALANCE: cells take on the skin identity (measured 2026-12-03 on the card: without it
            // the growth direction of the outer cells leaves the plane of the skin and the tip is
            // lost, 4300 cells at step 24000 against 16000).
            skin_rate: 0.01,
            skin_half: 0.3,
            skin_steep: 4.0,
            // Off in the default genome. Measured 2026-12-03 on the card: switched on, it is the
            // young skin of the root and of the foot of the seedling that answers most (500 to 5000
            // cells in the soil against 10 to 150 near the summit) and the plant swells into a
            // tuber. What tells the flank of a shoot tip from any young skin is still missing.
            bud_rate: 0.0,
            bud_leaves: 0.0,
            relay_inner: 0.0,
            bud_half: 2.0,
            bud_steep: 4.0,
            // Off in the default genome. Measured 2026-12-03 (night) on the card, four seeds, at 1
            // with the new walls of daughters carrying a third of their pumps: the centre of the tip holds four times more auxin than
            // its flank (0.35 against 0.09; 0.12 against 0.34 without), but the skin empties into
            // the inside (0.06, no auxin peak left on it) and one seed in four loses its tip.
            pin_half: 0.0,
            // Set so that the plate is seen crossing a cell (about twenty rounds for a cell of
            // the dividing size), to be revised on the measures of the whole plant.
            plate_speed: 0.05,
            face_relax: 0.05,
            // The two below are off in the default genome: measured the same night, neither makes an
            // organ grow out nor holds four seeds out of four (docs/contexte/Feuille de route.md).
            wall_soft: 0.0,
            skin_takes: 0.0,
            // The relay holds the auxin answer down in full: the tip no longer depends on being
            // empty of auxin to hear cytokinin.
            relay_dulls: 1.0,
            // BALANCE, measured 2026-12-03 on the card, seed upright or lying on its side: long axis
            // of the stem cells along the stem by 0.76 to 0.88 at 2, 0.85 to 0.95 here, the same
            // at 10; at 25 a lying seed loses its tip. Without sharing (`stress_spread` 0) 0.55,
            // which is chance; at a `stress_spread` of 0.005, 0.5 to 0.88.
            stress_align: 5.0,
            // BALANCE, emulated 2026-12-03 on an exported reference plant: with these two the most
            // squeezed direction a cell feels lies along the stem (cosine 0.95 inside, 0.86 in the
            // skin; 0.56 for what one cell reads alone, 0.5 being chance). A faster memory follows
            // the contacts more and the stem less (0.90 and 0.82 at 0.005, 0.86 and 0.78 at 0.01).
            stress_memory: 0.002,
            stress_spread: 0.02,
            divide_every: 1,
            gravity: [0.0, -1.0, 0.0],
            // The seed lies just under the surface: one dividing radius of soil above it.
            surface: 2.0,
            soil_grip: 0.02,
            soil_hardness: 0.3,
            light_depth: 1.0,
            shade: 3.0,
        }
    }
}
