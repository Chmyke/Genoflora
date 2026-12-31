//! The genome: the numbers every cell of the plant shares.
//!
//! Lengths are in diameters of a newborn meristem cell, times in steps. None of these numbers is
//! copied from a real plant: they set what a cell senses and does, never what the plant looks like.

macro_rules! genome {
    ($($(#[$doc:meta])* $name:ident = $value:expr;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct Genome { $($(#[$doc])* pub $name: f32,)* }

        impl Default for Genome {
            fn default() -> Self { Self { $($name: $value,)* } }
        }

        impl Genome {
            /// Every gene with its value, in order.
            pub fn genes(&self) -> Vec<(&'static str, f32)> { vec![$((stringify!($name), self.$name),)*] }

            /// Changes one gene by name.
            pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
                let value: f32 = value.parse().map_err(|_| format!("{name}: `{value}` is not a number"))?;
                match name {
                    $(stringify!($name) => self.$name = value,)*
                    _ => return Err(format!("no gene is called {name}")),
                }
                Ok(())
            }
        }
    };
}

genome! {
    /// Seed of every random draw.
    seed = 1.0;

    // Seed and soil.
    /// Soil over the highest point of the embryo: it always starts wholly buried.
    depth = 4.0;
    /// Tilt of the buried embryo from the vertical, in degrees.
    tilt = 12.0;
    /// How far from there, at most, the seed happens to fall, in degrees, on any side.
    /// Chance of the soil, not of the plant: 0 lays every seed alike.
    lies = 35.0;
    /// How far the embryo is folded in its seed, in degrees: its stem is bent, its cotyledons lie back
    /// towards its root.
    seed_fold = 120.0;
    /// How firmly soil resists being pushed aside, against the pull of the walls.
    soil_holds = 0.001;
    /// Depth where it holds half of that: its own weight packs it, and near the surface it gives way.
    soil_packs = 300.0;
    /// Sugar packed in the seed, in volumes of newborn cells it can build.
    reserve = 150000.0;

    // Centre of a tip: WUS (`centre`) keeps itself on; CLV3 (`restraint`), which it calls, holds
    // it back and travels farther. Together they hold a spot of their own size.
    /// Speed at which the centre state settles.
    centre_rate = 0.02;
    /// Centre a cell must feel in and around itself to keep the state on, without restraint.
    centre_half = 0.3;
    /// Restraint that doubles that need.
    restraint_half = 0.42;
    /// The same in the root, whose pair of signals is another one (CLE40 and WOX5).
    restraint_half_root = 0.55;
    /// Dose of auxin under which the centre of the root hardly holds: it settles where auxin gathers
    /// (PLETHORA).
    centre_auxin = 0.6;
    /// Spread of the centre state to touching cells.
    centre_spread = 0.005;
    /// Making, decay and spread of the restraint.
    restraint_made = 0.12;
    restraint_decay = 0.06;
    restraint_spread = 4.0;

    // Signal of the young skin (cytokinin): it eases the hold of the centre, which so stays at the
    // summit, where the skin closes around it.
    crown_made = 0.04;
    crown_decay = 0.02;
    crown_spread = 0.5;
    /// Dose under which the centre no longer holds.
    crown_half = 0.05;
    crown_eases = 0.3;

    // Stem factor: a protein made by the centre that seeps into the cells around it and is lost
    // slowly (mobile WUS and cytokinin in the shoot, PLETHORA in the root). Its dose keeps young.
    stem_made = 0.15;
    stem_decay = 0.04;
    stem_spread = 0.45;
    /// Dose under which a cell leaves the meristem and starts maturing.
    stem_leave = 0.25;

    // Auxin.
    auxin_made = 0.02;
    auxin_decay = 0.02;
    /// How much faster a root cell breaks auxin down for each usual dose it holds.
    auxin_sheds = 2.0;
    /// The same in the lengthening cells of the stem, whose usual dose it leaves unchanged.
    auxin_sheds_stem = 2.0;
    auxin_spread = 1.0;
    /// Strength of the PIN pumps of young skin.
    pin_pump = 8.0;
    /// How sharply pumps choose the neighbour that responds most to auxin.
    pin_steep = 3.0;
    /// Age at which the skin of the stem stops pumping auxin up to the tip.
    pin_climbs = 0.3;
    /// Share of these pumps that works in the dark, where they leave the membrane: a tip still under
    /// the soil founds no leaf.
    pin_dark = 0.0;
    /// Pumps of the skin of a young organ, turned to the cells underneath.
    pin_vein = 1.0;
    /// Side pumps of elongating cells, turned down by their starch grains; the same in a leaf, which holds
    /// fewer of them.
    pin_gravity = 0.2;
    pin_gravity_leaf = 0.05;
    /// Same pumps at the very tip of the root, where its grains are (columella).
    pin_cap = 1.0;
    /// Pumps of the skin of the root, turned away from its tip (PIN2).
    pin_back = 3.0;
    /// Pumps of the core of the root, turned to its tip (PIN1).
    pin_down = 2.0;
    /// Same pumps, turned by the bend the cell feels in its own axis, for a unit angle from one of its
    /// ends to the other: what brings a leaf back straight.
    pin_bend = 12.0;

    // Organs.
    /// Auxin that turns a young flank cell into the founder of an organ.
    organ_auxin = 4.0;
    /// Share of that auxin that is enough for a cell touching a young organ, and age at which the
    /// organ stops winning cells over.
    organ_join = 0.06;
    organ_open = 0.2;
    /// Signal from the foot of another organ that doubles the auxin it takes to found one.
    organ_apart = 0.08;
    /// Stem factor that deafens a cell to auxin: the centre founds nothing.
    organ_deaf = 0.55;
    /// Speed at which a founder commits.
    organ_rate = 0.05;

    // Two faces: a face identity that keeps itself on and is balanced by a mobile signal, so that
    // an organ holds one upper and one lower side; the side of the centre tips it at birth.
    face_rate = 0.05;
    face_balance = 2.0;
    /// What is left of that balance once the faces are set: enough to move the border between them, too
    /// little to turn a cell among its like.
    face_evens = 0.3;
    face_spread = 1.0;
    face_bias = 1.0;

    // Growth, as rates of length per step.
    grow_young = 0.008;
    /// How much slower the cells of the centre grow.
    grow_centre = 0.6;
    /// How much the slope of the stem factor turns the axis a cell shares with its neighbours.
    heed_tip = 0.6;
    /// Share of that growth that widens the root, away from its centre.
    grow_wide = 0.1;
    /// Stem factor over which a root cell grows as much every way, under which it grows in files.
    grow_files = 1.0;
    /// Lengthening of a cell that just left the meristem: it goes on dividing, and speeds up as it ages up
    /// to the pace of the stem or of the root, which it only keeps by filling with water.
    grow_leaving = 0.024;
    grow_stem = 0.04;
    /// Signal of the tip that halves that lengthening in the dark: the stem lengthens from its base up, and
    /// what bears the cotyledons waits (0: it lengthens all along).
    tip_holds = 0.03;
    grow_root = 0.05;
    /// Lengthening of an organ away from its foot, and widening of its blade.
    grow_leaf = 0.04;
    grow_blade = 0.036;
    /// How much faster a cell of an organ grows both ways once it no longer divides: it fills with water.
    leaf_swells = 1.0;
    /// How much auxin gathered on one side speeds up the lengthening of that side in the shoot, and
    /// slows it down in the root.
    bend_auxin = 0.5;
    bend_root = 4.0;
    /// How much more the hollow side of a bent root lengthens, for a unit angle from one end of a cell to
    /// the other.
    straightens = 15.0;
    /// The same in the stem.
    straightens_stem = 80.0;
    /// Lengthening added in the dark (PIF).
    dark_stretch = 0.8;

    // Ageing: from 0 (just out of the meristem) to 1 (walls set, no growth).
    age_stem = 0.006;
    age_leaf = 0.008;
    age_root = 0.012;
    /// Share of that speed left in the dark.
    age_dark = 0.15;
    /// Age past which a cell of the stem, of the root and of a leaf no longer divides: it only lengthens,
    /// filling with water.
    divide_until = 0.15;
    divide_root = 0.1;
    divide_leaf = 0.25;
    /// Signal of the organ's foot that keeps the blade narrow (petiole).
    foot_spread = 0.8;
    /// How much the same signal slows down ageing.
    foot_holds = 0.97;
    foot_decay = 0.03;
    foot_half = 0.65;
    /// Loss of the same signal in the stem, which sets how far around an organ it is felt, and dose that
    /// halves the growth of the stem there.
    node_decay = 0.08;
    node_half = 0.5;
    /// How much the row of organ cells glued to the stem is kept from lengthening along it.
    foot_tight = 0.7;

    // Walls.
    /// Age past which the walls no longer give way to pressure.
    soft_until = 0.45;
    /// Volume, in newborn cells, at which a cell divides.
    divide_at = 1.6;
    /// Most volume one nucleus can run: growth fades as the cell nears it.
    nucleus = 30.0;
    /// Speed at which a soft cell settles midway between its neighbours, as pressure makes it.
    evening = 0.05;
    /// Speed at which a cell bulges into a gap next to it.
    filling = 0.2;
    /// Speed at which a squeezed cell takes room from its neighbours.
    pressing = 0.2;
    /// Share of its growth a skin cell makes by itself; the body stretches it for the rest.
    skin_free = 0.5;
    /// How firmly the outer wall of the skin resists bending.
    stiffness = 0.2;
    /// Pressure that stops a cell from growing.
    crushed = 0.6;
    /// Nearest and farthest two touching cells can sit, against the sum of their sizes.
    solid = 0.3;
    reach = 1.6;
    /// Speed at which growing walls yield to the stress they carry.
    yielding = 0.1;
    /// Share of that yielding that the fibres of an organ hold back across it.
    fibres = 1.0;

    // Light and sugar.
    /// Light of the sky: 0 is a night without end.
    sky = 1.0;
    /// Light left after one length of soil.
    soil_dims = 0.6;
    /// Light lost from one cell to the next inside the tissue.
    glow_loss = 0.02;
    /// Speed at which lit cells make chlorophyll.
    greening = 0.02;
    sugar_made = 0.06;
    /// Sugar one newborn cell volume of growth costs.
    sugar_cost = 1.0;
    /// Share of that cost for a cell that no longer divides: what it gains is mostly water.
    sugar_water = 0.2;
    /// Upkeep of one living cell per step.
    sugar_upkeep = 0.0004;
    /// Share of the reserve under which growth slows by half.
    sugar_half = 0.05;
}
