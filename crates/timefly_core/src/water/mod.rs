//! Water as those in it meet it: how deep it is and what room it leaves ([`Column`]), what kind it is
//! ([`Water`]), how it dims and hides what is in it ([`murk`], [`daylight`]) and what it runs over
//! ([`bed`]). Pure rules for all who swim: the nymph (`flight::dive`), the animals and what grows on
//! the bed.

pub mod bed;

/// The shallowest water (m) the fly dives into. It was 1.5 m until the owner's shot of
/// 2026-12-24: over a shelf the sea had just flooded, 0.58 m deep, a held descent did nothing and
/// nothing said why.
pub const DIVE_MIN_DEPTH_M: f64 = 0.5;
/// The shallowest the nymph swims in.
pub const SWIM_MIN_DEPTH_M: f64 = 0.35;
/// Water this deep (m) or deeper has room all round the nymph: it is put into such water after a
/// journey through time, if there is any.
pub const ROOMY_DEPTH_M: f64 = 1.5;
/// Water thinner than this (m) is wet ground, which nobody takes for something to dive into.
const WADING_DEPTH_M: f64 = 0.05;
/// The deepest the nymph goes below the surface (m), the light almost gone.
pub const MAX_DEPTH_M: f64 = 50.0;
/// The nymph's height over the bed (m) at its lowest...
pub const BED_CLEARANCE_M: f64 = 0.3;
/// ...and its depth at its highest, both where the water leaves room ([`Column::tightness`]).
pub const SURFACE_CLEARANCE_M: f64 = 0.25;
/// In water shallower than this (m) the nymph and its camera keep nearer the bed and the surface...
const TIGHT_DEPTH_M: f64 = 1.0;
/// ...down to this share of their usual clearances.
pub const TIGHTEST: f64 = 0.4;
/// The water at one point: its bed and its surface (m above sea level).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Column {
    pub bed_m: f64,
    pub level_m: f64,
}

impl Column {
    pub fn depth_m(&self) -> f64 {
        self.level_m - self.bed_m
    }

    /// Whether the fly may dive here.
    pub fn divable(&self) -> bool {
        self.depth_m() >= DIVE_MIN_DEPTH_M
    }

    /// Whether there is enough water here to take for something to dive into.
    pub fn wades(&self) -> bool {
        self.depth_m() >= WADING_DEPTH_M
    }

    /// Whether the nymph has room all round it here.
    pub fn roomy(&self) -> bool {
        self.depth_m() >= ROOMY_DEPTH_M
    }

    /// The share (0 to 1) of its clearances from the bed and the surface that the nymph keeps
    /// here: all of them but in shallow water, where they would leave it no room.
    pub fn tightness(&self) -> f64 {
        (self.depth_m() / TIGHT_DEPTH_M).clamp(TIGHTEST, 1.0)
    }

    /// Whether the nymph can be here at all.
    pub fn swimmable(&self) -> bool {
        self.depth_m() >= SWIM_MIN_DEPTH_M
    }

    /// The lowest the nymph swims here: over the bed, or at [`MAX_DEPTH_M`] in deeper water.
    pub fn floor_m(&self) -> f64 {
        (self.bed_m + BED_CLEARANCE_M * self.tightness()).max(self.level_m - MAX_DEPTH_M)
    }

    /// The highest it swims here: just under the surface.
    pub fn ceiling_m(&self) -> f64 {
        self.level_m - SURFACE_CLEARANCE_M * self.tightness()
    }
}

/// The kind of water, for its colour and how far one sees in it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Water {
    Sea,
    Lake,
    /// A river, with half its width (m).
    River {
        half_width_m: f64,
    },
    /// A city's canal.
    Canal,
}

/// How water looks from inside it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Murk {
    /// How far one sees (m).
    pub sight_m: f64,
    /// The water's colour in full daylight, just under the surface (linear RGB).
    pub colour: [f32; 3],
}

/// How far (m) one sees in a pool as clear as a spring's...
const SPRING_SIGHT_M: f64 = 22.0;
/// ...and its colour (linear RGB).
const SPRING_COLOUR: [f32; 3] = [0.05, 0.25, 0.23];

impl Murk {
    /// This water `share` (0 to 1) of the way to a spring's. Water that is clearer already stays
    /// as it is.
    pub fn cleared(self, share: f64) -> Murk {
        if self.sight_m >= SPRING_SIGHT_M {
            return self;
        }
        let share = share.clamp(0.0, 1.0);
        let colour =
            [0, 1, 2].map(|k| self.colour[k] + (SPRING_COLOUR[k] - self.colour[k]) * share as f32);
        Murk {
            sight_m: self.sight_m + (SPRING_SIGHT_M - self.sight_m) * share,
            colour,
        }
    }
}

/// The murk of `water` where it is `depth_m` deep: a silty big river (about 5 m of sight), a
/// clearer brook, a green lake, a sea that clears away from the shore (to 30 m).
pub fn murk(water: Water, depth_m: f64) -> Murk {
    let mix = |a: [f32; 3], b: [f32; 3], t: f64| {
        let t = t.clamp(0.0, 1.0) as f32;
        [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
    };
    match water {
        Water::Sea => {
            let out = ((depth_m - 2.0) / 28.0).clamp(0.0, 1.0);
            Murk {
                sight_m: 12.0 + 18.0 * out,
                colour: mix([0.05, 0.25, 0.26], [0.02, 0.17, 0.30], out),
            }
        }
        Water::Lake => Murk {
            sight_m: 12.0,
            colour: [0.05, 0.17, 0.12],
        },
        Water::Canal => Murk {
            sight_m: 6.0,
            colour: [0.075, 0.15, 0.075],
        },
        Water::River { half_width_m } => {
            let big = ((half_width_m - 10.0) / 140.0).clamp(0.0, 1.0);
            Murk {
                sight_m: 9.0 - 4.0 * big,
                colour: mix([0.08, 0.17, 0.10], [0.17, 0.14, 0.07], big),
            }
        }
    }
}

/// The depth (m) over which daylight falls to a third...
const DAYLIGHT_DEPTH_M: f64 = 16.0;
/// ...but never below this share: the nymph's eyes open to the dim, or it would pass a ship on the
/// deepest beds unseen.
const DIM_SHARE: f64 = 0.35;

/// The daylight the nymph sees `depth_m` below the surface, over that at the surface.
pub fn daylight(depth_m: f64) -> f64 {
    DIM_SHARE + (1.0 - DIM_SHARE) * (-depth_m.max(0.0) / DAYLIGHT_DEPTH_M).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_river_clears_to_a_spring_and_the_open_sea_stays_as_it_is() {
        let river = murk(Water::River { half_width_m: 80.0 }, 6.0);
        assert_eq!(river.cleared(0.0), river);
        let half = river.cleared(0.5);
        let clear = river.cleared(1.0);
        assert!(river.sight_m < half.sight_m && half.sight_m < clear.sight_m);
        assert_eq!(clear.sight_m, SPRING_SIGHT_M);
        let sea = murk(Water::Sea, 60.0);
        assert_eq!(sea.cleared(1.0), sea);
    }

    #[test]
    fn deep_water_ends_at_the_limit() {
        let abyss = Column {
            bed_m: -4_000.0,
            level_m: 0.0,
        };
        assert_eq!(abyss.floor_m(), -MAX_DEPTH_M);
        assert!(daylight(MAX_DEPTH_M) < 0.4 && daylight(0.0) == 1.0);
        // Water it may dive into, it can swim in.
        const { assert!(DIVE_MIN_DEPTH_M > SWIM_MIN_DEPTH_M) };
        const { assert!(ROOMY_DEPTH_M > TIGHT_DEPTH_M) };
    }

    #[test]
    fn sight_runs_from_a_silty_river_to_a_clear_sea() {
        let river = murk(
            Water::River {
                half_width_m: 400.0,
            },
            12.0,
        );
        let sea = murk(Water::Sea, 60.0);
        assert_eq!((river.sight_m, sea.sight_m), (5.0, 30.0));
        assert!(murk(Water::Sea, 2.0).sight_m < sea.sight_m);
        // Silt is brown, the open sea blue.
        assert!(river.colour[0] > river.colour[2] && sea.colour[2] > sea.colour[0]);
    }
}
