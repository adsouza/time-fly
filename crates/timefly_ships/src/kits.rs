//! Parametric vessel kits (M5 plan Task 20): per vessel type, its hull form, masts and rigs,
//! cabins and deckhouses, funnels, paddle wheel, steering oar and colours, read with the type's
//! hull size ([`timefly_core::maritime::Hull`]) by [`super::meshes::kit_geometry`]. The looks
//! follow each type's `look` and citations in `data/culture/maritime.json`; sizes and colours
//! the evidence doesn't give are calls.
//!
//! Cargo ships sail for Tijara Tides, a made-up line (Tony, 2026-12-29), and say so down their
//! sides; cruise ships ([`super::cruise`]) for another.
//!
//! A type sails only once it has a kit ([`kit`]); the rest wait for theirs.

use crate::prelude::*;
use timefly_texgen::wood::Wood;

use super::cruise::{self, Design};
use super::timber::Timber;

/// How a hull ends.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Ends {
    /// Drawn in to a point (or nearly) at both ends.
    Pointed,
    /// Square ends closed by a transom (the junk).
    Square,
    /// A round bowl (the quffa).
    Round,
}

/// A hull's shape, as shares and heights over its type's length, beam and draft.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HullForm {
    pub ends: Ends,
    /// The sheer's height above the waterline amidships (m).
    pub deck_m: f32,
    /// How far the deck (or a round hull's floor) lies below the sheer (m).
    pub deck_drop_m: f32,
    /// How far the sheer rises at the prow and at the stern (m), and how sharply (the power of
    /// the share of the half-length).
    pub prow_rise_m: f32,
    pub stern_rise_m: f32,
    pub rise_power: f32,
    /// The half-beam's falloff toward the ends (larger is fuller), and its least share there.
    pub fineness: f32,
    pub end_share: f32,
    /// The falloff and the least share toward the stern, where that isn't the prow's: a flat stern.
    pub stern: Option<[f32; 2]>,
    /// The share of the half-length the bottom runs flat before curving up.
    pub flat_to: f32,
    /// The bottom's half-width as a share of the sheer's.
    pub chine: f32,
    /// The depth (m) of the stem and the sternpost at their tips, where the bottom sweeps up
    /// after the sheer; `None` where it stays down at the waterline.
    pub posts_m: Option<f32>,
}

/// A sail plan on one mast.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Rig {
    None,
    /// A square sail across the hull on a yard.
    Square {
        width_m: f32,
        height_m: f32,
        foot_m: f32,
    },
    /// Square sails stacked in `courses` on one mast, each narrower than the one below (a
    /// full-rigged ship's mast).
    SquareStack {
        width_m: f32,
        height_m: f32,
        foot_m: f32,
        courses: u32,
    },
    /// A battened lug sail fore-and-aft, its head peaked up aft (the junk).
    Lug {
        width_m: f32,
        height_m: f32,
        foot_m: f32,
        battens: u32,
    },
    /// A Bermuda mainsail and fractional jib, scaled together by mast height.
    Sloop {
        height_m: f32,
    },
    /// A four-sided mainsail between a boom of `boom_m` and a gaff peaked up aft, its luff on
    /// the mast; and, when `jib_m` is above zero, a jib tacked that far ahead of the mast.
    Gaff {
        height_m: f32,
        boom_m: f32,
        jib_m: f32,
    },
    /// A triangular sail under a long slanting yard.
    Lateen {
        yard_m: f32,
        foot_m: f32,
        peak_m: f32,
    },
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mast {
    /// Its position along the hull, as a share of the half-length (forward positive).
    pub at: f32,
    pub height_m: f32,
    pub radius_m: f32,
    pub rig: Rig,
}

/// A cabin or deckhouse: a box on the deck.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Cabin {
    /// Its centre along the hull, as a share of the half-length.
    pub at: f32,
    /// Its length and width as shares of the hull's.
    pub length_share: f32,
    pub beam_share: f32,
    pub height_m: f32,
    /// How far above the deck it starts (m): a deckhouse on another.
    pub base_m: f32,
    pub colour: usize,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Funnel {
    pub at: f32,
    /// Its place across the hull, as a share of the half-beam (starboard positive).
    pub z_share: f32,
    pub height_m: f32,
    pub radius_m: f32,
    pub base_m: f32,
    pub colour: usize,
}

/// A stern paddle wheel.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PaddleWheel {
    pub radius_m: f32,
    /// Its width as a share of the beam.
    pub width_share: f32,
    pub colour: usize,
}

/// Banks of oars, one each side.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Oars {
    pub per_side: u32,
    pub length_m: f32,
    /// How far down the side from the rail they are pinned (m): 0 on the rail, more through
    /// ports in the planking.
    pub ports_m: f32,
    /// How far each drops to the water over its length, as a share: less from low ports.
    pub drop_share: f32,
}

/// Shields hung along both rails, lapping one another, in two colours by turns.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Shields {
    pub per_side: u32,
    pub radius_m: f32,
    pub colours: [usize; 2],
    pub boss_colour: usize,
}

/// A dragon's head carved at the stem and its tail at the stern, of the spars' wood.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Dragon {
    /// Its eyes and teeth.
    pub trim_colour: usize,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SteeringOar {
    /// Its length as a share of the hull's.
    pub length_share: f32,
}

/// A name in capitals down both sides of a hull.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HullName {
    pub word: &'static str,
    /// Its middle along the hull, as a share of the half-length.
    pub at: f32,
    /// How high its foot is over the water, and its letters (m).
    pub foot_m: f32,
    pub height_m: f32,
    pub colour: usize,
}

/// A colour (sRGB) and its roughness.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Paint {
    pub srgb: [f32; 3],
    pub roughness: f32,
    pub luminous: bool,
    /// How it lies on wood, if it does.
    pub wood: Option<Coat>,
}

/// What covers a wooden part.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Coat {
    /// Bare, oiled, varnished or tarred: the grain shows.
    Clear,
    /// Paint: only the seams of the boards show.
    Opaque,
}

/// A vessel type's kit (module docs). Colours are indices into `colours`.
#[derive(Clone, Debug, PartialEq)]
pub struct VesselKit {
    pub form: HullForm,
    pub detail: DeckDetail,
    pub colours: Vec<Paint>,
    pub hull_colour: usize,
    pub deck_colour: usize,
    pub spar_colour: usize,
    pub sail_colour: usize,
    pub masts: Vec<Mast>,
    pub cabins: Vec<Cabin>,
    pub funnels: Vec<Funnel>,
    pub paddle_wheel: Option<PaddleWheel>,
    pub steering_oar: Option<SteeringOar>,
    /// A float on booms to starboard, in this colour (the hull narrows to port).
    pub outrigger: Option<usize>,
    /// Two narrow hulls joined by a deck (a double canoe).
    pub twin: bool,
    pub oars: Option<Oars>,
    pub shields: Option<Shields>,
    pub dragon: Option<Dragon>,
    pub name: Option<HullName>,
    /// How a wooden hull is built up, and of what width of plank.
    pub strakes: Timber,
}

impl VesselKit {
    /// The timber of the decks and cabins: planks as wide as the hull's, or the log it is cut
    /// from.
    pub fn boards(&self) -> Timber {
        match self.strakes.wood {
            Wood::Grain => self.strakes,
            _ => carvel(self.strakes.board_m),
        }
    }
}

pub(super) const fn paint(r: f32, g: f32, b: f32, roughness: f32) -> Paint {
    Paint {
        srgb: [r, g, b],
        roughness,
        luminous: false,
        wood: None,
    }
}

/// Wood of this colour.
const fn wood(r: f32, g: f32, b: f32, roughness: f32) -> Paint {
    Paint {
        wood: Some(Coat::Clear),
        ..paint(r, g, b, roughness)
    }
}

/// Wood painted this colour.
const fn painted_wood(r: f32, g: f32, b: f32, roughness: f32) -> Paint {
    Paint {
        wood: Some(Coat::Opaque),
        ..paint(r, g, b, roughness)
    }
}

/// Planks edge to edge, `board_m` wide.
const fn carvel(board_m: f32) -> Timber {
    Timber {
        wood: Wood::Planks,
        board_m,
    }
}

/// Lapped strakes that show `board_m` of their width.
const fn clinker(board_m: f32) -> Timber {
    Timber {
        wood: Wood::Lapped,
        board_m,
    }
}

/// A hollowed log.
const LOG: Timber = Timber {
    wood: Wood::Grain,
    board_m: 0.25,
};

/// Tarred or oiled timber.
const DARK_WOOD: Paint = wood(0.36, 0.26, 0.17, 0.85);
/// Undyed cotton or linen.
const COTTON: Paint = paint(0.86, 0.82, 0.71, 0.9);

/// The line that all cargo ships sail for, from `foot_m` over the water in letters `height_m`
/// high.
const fn tijara_tides(foot_m: f32, height_m: f32, colour: usize) -> Option<HullName> {
    Some(HullName {
        word: "TIJARA TIDES",
        at: 0.0,
        foot_m,
        height_m,
        colour,
    })
}

/// A form with the Harappan boat's lines, to vary per type.
pub(super) const BASE_FORM: HullForm = HullForm {
    ends: Ends::Pointed,
    deck_m: 0.6,
    deck_drop_m: 0.0,
    prow_rise_m: 2.2,
    stern_rise_m: 2.2,
    rise_power: 3.0,
    fineness: 4.0,
    end_share: 0.06,
    stern: None,
    flat_to: 0.6,
    chine: 0.8,
    posts_m: None,
};

/// A kit with only a hull, in `paint`.
pub(super) fn bare(form: HullForm, hull: Paint) -> VesselKit {
    VesselKit {
        form,
        detail: DeckDetail::Plain,
        colours: vec![hull],
        hull_colour: 0,
        deck_colour: 0,
        spar_colour: 0,
        sail_colour: 0,
        masts: Vec::new(),
        cabins: Vec::new(),
        funnels: Vec::new(),
        paddle_wheel: None,
        steering_oar: None,
        outrigger: None,
        twin: false,
        oars: None,
        shields: None,
        dragon: None,
        name: None,
        strakes: carvel(0.24),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DeckDetail {
    Plain,
    Passenger { steam: bool },
    Cruise(Design),
    Pipes,
    Containers,
}

// Passenger kits share a palette layout so the mesh can batch windows and boats.
fn passenger(stacks: &[f32], tiers: usize, radius: f32) -> VesselKit {
    let steam = stacks.len() > 1;
    let white = paint(0.94, 0.93, 0.88, 0.55);
    let black = paint(0.055, 0.075, 0.10, 0.65);
    let stack = if stacks.len() == 4 {
        paint(0.88, 0.61, 0.26, 0.6)
    } else {
        paint(0.74, 0.13, 0.075, 0.6)
    };
    let mut k = bare(
        HullForm {
            deck_m: if steam { 9. } else { 12. },
            prow_rise_m: 2.5,
            stern_rise_m: 1.,
            flat_to: 0.65,
            chine: 0.84,
            fineness: 6.,
            ..BASE_FORM
        },
        black,
    );
    k.detail = DeckDetail::Passenger { steam };
    k.colours = vec![
        black,
        white,
        stack,
        black,
        Paint {
            luminous: true,
            ..paint(1., 0.78, 0.38, 0.45)
        },
        paint(0.94, 0.33, 0.07, 0.6),
    ];
    k.spar_colour = 3;
    let length = if steam { 0.65 } else { 0.79 };
    for tier in 0..tiers {
        let y = tier as f32 * 3.4;
        let span = length - 0.022 * tier as f32;
        let at = if steam {
            0.
        } else {
            -0.06 + 0.016 * tier as f32
        };
        for (base_m, height_m, colour) in [(y, 2.35, 1), (y + 2.35, 1.05, 3)] {
            k.cabins.push(Cabin {
                at,
                length_share: span,
                beam_share: 0.76,
                height_m,
                base_m,
                colour,
            });
        }
    }
    let roof = tiers as f32 * 3.4;
    k.cabins.push(Cabin {
        at: if steam { 0.49 } else { 0.52 },
        length_share: 0.075,
        beam_share: 0.86,
        height_m: 3.,
        base_m: roof,
        colour: 1,
    });
    for &at in stacks {
        let height = if steam { 17. } else { 11. };
        for (base_m, height_m, colour) in [(roof, height, 2), (roof + height, 3., 3)] {
            k.funnels.push(Funnel {
                at,
                z_share: 0.,
                height_m,
                radius_m: radius,
                base_m,
                colour,
            });
        }
    }
    if steam {
        k.masts = [-0.73, 0.74]
            .map(|at| Mast {
                at,
                height_m: roof + 23.,
                radius_m: 0.38,
                rig: Rig::None,
            })
            .to_vec();
    }
    k
}

fn freighter(tanker: bool) -> VesselKit {
    let mut k = bare(
        HullForm {
            deck_m: 8.,
            prow_rise_m: 2.,
            stern_rise_m: 1.,
            fineness: 7.,
            flat_to: 0.8,
            chine: 0.93,
            ..BASE_FORM
        },
        if tanker {
            paint(0.52, 0.105, 0.065, 0.7)
        } else {
            paint(0.13, 0.24, 0.31, 0.7)
        },
    );
    k.colours.extend([
        paint(0.91, 0.91, 0.87, 0.65),
        paint(0.55, 0.58, 0.58, 0.5),
        paint(0.1, 0.12, 0.13, 0.6),
    ]);
    for (at, length_share, beam_share, base_m, height_m, colour) in [
        (-0.74, 0.085, 0.60, 0., 20., 1),
        (-0.73, 0.09, 0.87, 20., 3., 3),
        (-0.73, 0.09, 0.87, 23., 1., 1),
    ] {
        k.cabins.push(Cabin {
            at,
            length_share,
            beam_share,
            height_m,
            base_m,
            colour,
        });
    }
    k.funnels.push(Funnel {
        at: -0.87,
        z_share: 0.,
        height_m: 25.,
        radius_m: 3.,
        base_m: 0.,
        colour: 3,
    });
    k.name = tijara_tides(1.6, 5.2, 1);
    if tanker {
        k.detail = DeckDetail::Pipes;
    } else {
        for i in 0..7 {
            k.cabins.push(Cabin {
                at: -0.51 + i as f32 * 0.2,
                length_share: 0.087,
                beam_share: 0.73,
                height_m: 2.1,
                base_m: 0.,
                colour: 2,
            });
        }
    }
    k
}

/// The cruising yacht carries a glazed cabin under the boom. The dinghy has
/// an open cockpit and high-visibility cloth.
fn sloop(yacht: bool) -> VesselKit {
    let height_m = if yacht { 16.5 } else { 5.5 };
    let white = paint(0.96, 0.97, 0.99, 0.75);
    let hull = if yacht {
        paint(0.06, 0.16, 0.31, 0.4)
    } else {
        paint(0.04, 0.48, 0.84, 0.5)
    };
    let mut k = bare(
        HullForm {
            deck_m: if yacht { 1.1 } else { 0.38 },
            deck_drop_m: if yacht { 0.0 } else { 0.18 },
            prow_rise_m: height_m * 0.022,
            stern_rise_m: 0.0,
            fineness: 2.5,
            ..BASE_FORM
        },
        hull,
    );
    k.colours.extend([white, paint(0.13, 0.22, 0.28, 0.35)]);
    k.spar_colour = 2;
    k.sail_colour = if yacht {
        1
    } else {
        k.colours.push(paint(1.0, 0.36, 0.04, 0.85));
        3
    };
    k.masts.push(Mast {
        at: 0.16,
        height_m,
        radius_m: height_m * 0.006,
        rig: Rig::Sloop { height_m },
    });
    if yacht {
        for (base_m, height_m, colour) in [(0., 0.42, 1), (0.42, 0.23, 2), (0.65, 0.1, 1)] {
            k.cabins.push(Cabin {
                at: -0.1,
                length_share: 0.42,
                beam_share: 0.65,
                height_m,
                base_m,
                colour,
            });
        }
    }
    k
}

/// Before glass fibre: a wooden hull, cream cotton on a gaff (the yacht, with a skylight and a
/// jib) or on a small gaff and jib (the clinker dinghy).
fn wooden_sloop(yacht: bool) -> VesselKit {
    let varnish = wood(0.55, 0.36, 0.18, 0.45);
    let hull = if yacht {
        painted_wood(0.93, 0.92, 0.87, 0.6)
    } else {
        varnish
    };
    let mut k = bare(
        HullForm {
            deck_m: if yacht { 0.9 } else { 0.4 },
            deck_drop_m: if yacht { 0.0 } else { 0.2 },
            prow_rise_m: if yacht { 0.35 } else { 0.12 },
            stern_rise_m: if yacht { 0.1 } else { 0.04 },
            fineness: if yacht { 2.2 } else { 2.6 },
            ..BASE_FORM
        },
        hull,
    );
    k.colours.extend([varnish, COTTON]);
    k.deck_colour = 1;
    k.spar_colour = 1;
    k.sail_colour = 2;
    k.strakes = if yacht { carvel(0.13) } else { clinker(0.11) };
    // The yacht's mast stands well forward with a long boom over the counter; the dinghy's is
    // a third of the way aft of the stem.
    let (at, height_m, boom_m, jib_m) = if yacht {
        (0.3, 13.0, 7.4, 4.0)
    } else {
        (0.35, 5.6, 2.7, 1.3)
    };
    k.masts.push(Mast {
        at,
        height_m,
        radius_m: height_m * 0.012,
        rig: Rig::Gaff {
            height_m,
            boom_m,
            jib_m,
        },
    });
    if yacht {
        k.cabins.push(Cabin {
            at: -0.05,
            length_share: 0.3,
            beam_share: 0.45,
            height_m: 0.35,
            base_m: 0.0,
            colour: 1,
        });
    }
    k
}

/// The kit of vessel type `type_id`, if it has one yet.
pub fn kit(type_id: &str) -> Option<VesselKit> {
    kit_part_1(type_id)
        .or_else(|| kit_part_2(type_id))
        .or_else(|| kit_part_3(type_id))
        .or_else(|| kit_part_4(type_id))
        .or_else(|| cruise::of_type(type_id).map(cruise::kit))
}

fn kit_part_1(type_id: &str) -> Option<VesselKit> {
    Some(match type_id {
        "sailing-dinghy" => sloop(false),
        "sailing-yacht" => sloop(true),
        "wooden-dinghy" => wooden_sloop(false),
        "gaff-yacht" => wooden_sloop(true),
        "mail-liner" => passenger(&[-0.16, 0.16], 2, 2.3),
        "express-liner" => passenger(&[-0.36, -0.12, 0.12, 0.36], 3, 3.7),
        "deco-liner" => passenger(&[-0.32, 0., 0.32], 5, 5.5),
        "atlantic-liner" => passenger(&[-0.36], 8, 6.),
        "oil-tanker" => freighter(true),
        "bulk-carrier" => freighter(false),
        // The Mohenjo-daro tablet and the Lothal models: flat-bottomed, high prow and stern, a
        // cabin amidships, a mast with a square sail, a steering oar.
        "harappan-river-boat" => VesselKit {
            colours: vec![DARK_WOOD, paint(0.62, 0.52, 0.34, 0.95), COTTON],
            sail_colour: 2,
            masts: vec![Mast {
                at: 0.2,
                height_m: 7.0,
                radius_m: 0.1,
                rig: Rig::Square {
                    width_m: 4.2,
                    height_m: 4.0,
                    foot_m: 2.4,
                },
            }],
            cabins: vec![Cabin {
                at: -0.3,
                length_share: 0.25,
                beam_share: 0.65,
                height_m: 1.4,
                base_m: 0.0,
                colour: 1,
            }],
            steering_oar: Some(SteeringOar { length_share: 0.4 }),
            strakes: carvel(0.22),
            ..bare(BASE_FORM, DARK_WOOD)
        },
        // Papyrus bundles, the ends curled up; paddled.
        "nile-reed-skiff" => bare(
            HullForm {
                deck_m: 0.35,
                prow_rise_m: 1.0,
                stern_rise_m: 0.8,
                rise_power: 2.5,
                fineness: 2.5,
                end_share: 0.15,
                flat_to: 0.7,
                chine: 0.9,
                ..BASE_FORM
            },
            paint(0.62, 0.6, 0.36, 0.95),
        ),
        _ => return None,
    })
}

fn kit_part_2(type_id: &str) -> Option<VesselKit> {
    Some(match type_id {
        // A long, shallow hull with spoon ends, a tall square sail, a deckhouse aft and steering
        // oars.
        "egyptian-plank-boat" => VesselKit {
            colours: vec![
                wood(0.5, 0.35, 0.22, 0.85),
                paint(0.7, 0.6, 0.42, 0.95),
                paint(0.9, 0.87, 0.78, 0.9),
            ],
            sail_colour: 2,
            masts: vec![Mast {
                at: 0.15,
                height_m: 9.0,
                radius_m: 0.15,
                rig: Rig::Square {
                    width_m: 6.0,
                    height_m: 5.5,
                    foot_m: 1.8,
                },
            }],
            cabins: vec![Cabin {
                at: -0.35,
                length_share: 0.2,
                beam_share: 0.6,
                height_m: 1.6,
                base_m: 0.0,
                colour: 1,
            }],
            steering_oar: Some(SteeringOar { length_share: 0.3 }),
            strakes: carvel(0.3),
            ..bare(
                HullForm {
                    deck_m: 0.9,
                    prow_rise_m: 1.6,
                    stern_rise_m: 2.0,
                    rise_power: 2.5,
                    fineness: 3.0,
                    end_share: 0.1,
                    flat_to: 0.55,
                    chine: 0.75,
                    ..BASE_FORM
                },
                wood(0.5, 0.35, 0.22, 0.85),
            )
        },
        // Bundled reeds coated in bitumen, the prow curving up high; punted.
        "mesopotamian-reed-boat" => bare(
            HullForm {
                deck_m: 0.45,
                prow_rise_m: 1.6,
                stern_rise_m: 0.6,
                rise_power: 2.5,
                fineness: 2.5,
                end_share: 0.12,
                flat_to: 0.7,
                chine: 0.85,
                ..BASE_FORM
            },
            paint(0.12, 0.1, 0.08, 0.6),
        ),
        // A round basket boat coated in bitumen.
        "quffa" => bare(
            HullForm {
                ends: Ends::Round,
                deck_m: 0.6,
                deck_drop_m: 0.3,
                ..BASE_FORM
            },
            paint(0.15, 0.12, 0.09, 0.7),
        ),
        // Flat-bottomed and square-ended, a high stern, three battened lug sails and a
        // deckhouse aft.
        "chinese-junk" => VesselKit {
            colours: vec![
                wood(0.3, 0.22, 0.15, 0.85),
                wood(0.45, 0.3, 0.2, 0.9),
                paint(0.55, 0.32, 0.2, 0.95),
            ],
            sail_colour: 2,
            masts: vec![
                Mast {
                    at: 0.1,
                    height_m: 18.0,
                    radius_m: 0.3,
                    rig: Rig::Lug {
                        width_m: 11.0,
                        height_m: 12.0,
                        foot_m: 2.0,
                        battens: 6,
                    },
                },
                Mast {
                    at: 0.6,
                    height_m: 13.0,
                    radius_m: 0.25,
                    rig: Rig::Lug {
                        width_m: 7.0,
                        height_m: 8.5,
                        foot_m: 2.0,
                        battens: 5,
                    },
                },
                Mast {
                    at: -0.6,
                    height_m: 9.0,
                    radius_m: 0.2,
                    rig: Rig::Lug {
                        width_m: 4.5,
                        height_m: 5.5,
                        foot_m: 2.5,
                        battens: 4,
                    },
                },
            ],
            cabins: vec![Cabin {
                at: -0.78,
                length_share: 0.18,
                beam_share: 0.8,
                height_m: 2.2,
                base_m: 0.0,
                colour: 1,
            }],
            strakes: carvel(0.28),
            ..bare(
                HullForm {
                    ends: Ends::Square,
                    deck_m: 2.0,
                    prow_rise_m: 1.2,
                    stern_rise_m: 3.5,
                    rise_power: 2.0,
                    fineness: 6.0,
                    end_share: 0.55,
                    flat_to: 0.5,
                    chine: 0.7,
                    ..BASE_FORM
                },
                wood(0.3, 0.22, 0.15, 0.85),
            )
        },
        // A long, shallow white hull with tiers of decks, a pilot house, twin black stacks
        // forward and a red stern wheel.
        "river-paddle-steamer" => VesselKit {
            colours: vec![
                painted_wood(0.88, 0.88, 0.85, 0.7),
                paint(0.08, 0.08, 0.08, 0.8),
                painted_wood(0.6, 0.15, 0.1, 0.8),
                wood(0.5, 0.41, 0.3, 0.85),
            ],
            deck_colour: 3,
            cabins: vec![
                Cabin {
                    at: -0.05,
                    length_share: 0.8,
                    beam_share: 0.95,
                    height_m: 3.0,
                    base_m: 0.0,
                    colour: 0,
                },
                Cabin {
                    at: -0.1,
                    length_share: 0.6,
                    beam_share: 0.8,
                    height_m: 2.8,
                    base_m: 3.0,
                    colour: 0,
                },
                Cabin {
                    at: 0.3,
                    length_share: 0.06,
                    beam_share: 0.25,
                    height_m: 2.2,
                    base_m: 5.8,
                    colour: 0,
                },
            ],
            funnels: [-0.3, 0.3]
                .into_iter()
                .map(|z| Funnel {
                    at: 0.55,
                    z_share: z,
                    height_m: 14.0,
                    radius_m: 0.6,
                    base_m: 0.0,
                    colour: 1,
                })
                .collect(),
            paddle_wheel: Some(PaddleWheel {
                radius_m: 3.5,
                width_share: 0.9,
                colour: 2,
            }),
            strakes: carvel(0.18),
            ..bare(
                HullForm {
                    deck_m: 1.5,
                    prow_rise_m: 0.5,
                    stern_rise_m: 0.2,
                    rise_power: 2.0,
                    fineness: 5.0,
                    end_share: 0.25,
                    flat_to: 0.8,
                    chine: 0.9,
                    ..BASE_FORM
                },
                painted_wood(0.88, 0.88, 0.85, 0.7),
            )
        },
        "cedar-canoe" => VesselKit {
            strakes: LOG,
            ..bare(
                HullForm {
                    deck_m: 0.45,
                    deck_drop_m: 0.22,
                    prow_rise_m: 0.85,
                    stern_rise_m: 0.45,
                    ..BASE_FORM
                },
                DARK_WOOD,
            )
        },
        "taino-canoe" => VesselKit {
            strakes: LOG,
            ..bare(
                HullForm {
                    deck_m: 0.35,
                    deck_drop_m: 0.18,
                    prow_rise_m: 0.32,
                    stern_rise_m: 0.25,
                    ..BASE_FORM
                },
                wood(0.42, 0.29, 0.16, 0.9),
            )
        },
        "umiak" => bare(
            HullForm {
                deck_m: 0.55,
                deck_drop_m: 0.35,
                prow_rise_m: 0.22,
                stern_rise_m: 0.22,
                chine: 0.65,
                ..BASE_FORM
            },
            paint(0.70, 0.58, 0.42, 0.9),
        ),
        "kayak" => bare(
            HullForm {
                deck_m: 0.14,
                prow_rise_m: 0.12,
                stern_rise_m: 0.10,
                fineness: 2.0,
                end_share: 0.025,
                ..BASE_FORM
            },
            paint(0.50, 0.39, 0.28, 0.9),
        ),
        "balsa-raft" => VesselKit {
            colours: vec![wood(0.62, 0.48, 0.30, 0.9), COTTON],
            sail_colour: 1,
            masts: vec![Mast {
                at: 0.1,
                height_m: 6.0,
                radius_m: 0.09,
                rig: Rig::Square {
                    width_m: 4.8,
                    height_m: 3.6,
                    foot_m: 1.4,
                },
            }],
            strakes: carvel(0.45),
            ..bare(
                HullForm {
                    ends: Ends::Square,
                    deck_m: 0.26,
                    prow_rise_m: 0.05,
                    stern_rise_m: 0.0,
                    end_share: 0.90,
                    flat_to: 0.9,
                    chine: 0.95,
                    ..BASE_FORM
                },
                DARK_WOOD,
            )
        },
        // A hollowed log, low and blunt.
        "dugout-canoe" => VesselKit {
            strakes: LOG,
            ..bare(
                HullForm {
                    deck_m: 0.3,
                    prow_rise_m: 0.15,
                    stern_rise_m: 0.1,
                    rise_power: 2.0,
                    fineness: 3.0,
                    end_share: 0.25,
                    flat_to: 0.75,
                    chine: 0.85,
                    ..BASE_FORM
                },
                wood(0.32, 0.22, 0.14, 0.9),
            )
        },
        // Birch bark over cedar ribs, the ends swept up.
        "birchbark-canoe" => bare(
            HullForm {
                deck_m: 0.4,
                prow_rise_m: 0.7,
                stern_rise_m: 0.7,
                rise_power: 4.0,
                fineness: 2.5,
                end_share: 0.08,
                flat_to: 0.6,
                chine: 0.85,
                ..BASE_FORM
            },
            paint(0.82, 0.76, 0.62, 0.9),
        ),
        _ => return None,
    })
}

fn kit_part_3(type_id: &str) -> Option<VesselKit> {
    Some(match type_id {
        // ---- Sea and lake types, sailing the coasts, lanes and lakes. ----
        // A long, low oared galley with a projecting bow, a raised stern, a square sail and a
        // canopy aft (the Thera flotilla).
        "bronze-age-galley" => VesselKit {
            colours: vec![
                wood(0.4, 0.28, 0.18, 0.85),
                paint(0.75, 0.62, 0.4, 0.95),
                paint(0.88, 0.85, 0.75, 0.9),
            ],
            sail_colour: 2,
            masts: vec![Mast {
                at: 0.0,
                height_m: 9.0,
                radius_m: 0.15,
                rig: Rig::Square {
                    width_m: 7.0,
                    height_m: 4.5,
                    foot_m: 2.0,
                },
            }],
            cabins: vec![Cabin {
                at: -0.6,
                length_share: 0.12,
                beam_share: 0.6,
                height_m: 1.2,
                base_m: 0.0,
                colour: 1,
            }],
            oars: Some(Oars {
                per_side: 12,
                length_m: 4.5,
                ports_m: 0.0,
                drop_share: 0.57,
            }),
            steering_oar: Some(SteeringOar { length_share: 0.3 }),
            strakes: carvel(0.2),
            ..bare(
                HullForm {
                    deck_m: 1.0,
                    prow_rise_m: 1.8,
                    stern_rise_m: 2.8,
                    rise_power: 2.5,
                    fineness: 3.0,
                    end_share: 0.08,
                    flat_to: 0.6,
                    chine: 0.7,
                    ..BASE_FORM
                },
                wood(0.4, 0.28, 0.18, 0.85),
            )
        },
        // A beamy round hull with one square sail and a deck cargo of copper ingots (Uluburun).
        "bronze-age-merchant-ship" => VesselKit {
            colours: vec![
                wood(0.42, 0.3, 0.2, 0.85),
                paint(0.55, 0.33, 0.2, 0.6),
                paint(0.88, 0.85, 0.75, 0.9),
            ],
            sail_colour: 2,
            masts: vec![Mast {
                at: 0.05,
                height_m: 10.0,
                radius_m: 0.18,
                rig: Rig::Square {
                    width_m: 8.0,
                    height_m: 5.0,
                    foot_m: 2.4,
                },
            }],
            cabins: vec![Cabin {
                at: -0.15,
                length_share: 0.3,
                beam_share: 0.5,
                height_m: 0.5,
                base_m: 0.0,
                colour: 1,
            }],
            steering_oar: Some(SteeringOar { length_share: 0.3 }),
            strakes: carvel(0.24),
            ..bare(
                HullForm {
                    deck_m: 1.6,
                    prow_rise_m: 1.2,
                    stern_rise_m: 1.6,
                    rise_power: 2.5,
                    fineness: 2.2,
                    end_share: 0.12,
                    flat_to: 0.4,
                    chine: 0.6,
                    ..BASE_FORM
                },
                wood(0.42, 0.3, 0.2, 0.85),
            )
        },
        // A long black oared warship: banks of oars, a curving stern and a square sail.
        "classical-galley" => VesselKit {
            colours: vec![
                wood(0.12, 0.11, 0.1, 0.7),
                COTTON,
                // Only the hull is pitched.
                wood(0.46, 0.34, 0.22, 0.85),
            ],
            deck_colour: 2,
            spar_colour: 2,
            sail_colour: 1,
            masts: vec![Mast {
                at: 0.1,
                height_m: 10.0,
                radius_m: 0.2,
                rig: Rig::Square {
                    width_m: 9.0,
                    height_m: 5.0,
                    foot_m: 2.5,
                },
            }],
            oars: Some(Oars {
                per_side: 20,
                length_m: 5.0,
                ports_m: 0.0,
                drop_share: 0.57,
            }),
            steering_oar: Some(SteeringOar { length_share: 0.25 }),
            strakes: carvel(0.2),
            ..bare(
                HullForm {
                    deck_m: 1.5,
                    prow_rise_m: 1.0,
                    stern_rise_m: 3.0,
                    rise_power: 2.5,
                    fineness: 4.0,
                    end_share: 0.06,
                    flat_to: 0.6,
                    chine: 0.7,
                    ..BASE_FORM
                },
                wood(0.12, 0.11, 0.1, 0.7),
            )
        },
        // A broad round sailing ship: a big square mainsail, a small foresail forward, a
        // goose-neck stern and a cabin aft.
        "classical-merchantman" => VesselKit {
            colours: vec![
                wood(0.45, 0.32, 0.2, 0.85),
                wood(0.62, 0.5, 0.34, 0.9),
                COTTON,
            ],
            sail_colour: 2,
            masts: vec![
                Mast {
                    at: 0.0,
                    height_m: 14.0,
                    radius_m: 0.3,
                    rig: Rig::Square {
                        width_m: 12.0,
                        height_m: 7.0,
                        foot_m: 3.0,
                    },
                },
                Mast {
                    at: 0.8,
                    height_m: 6.0,
                    radius_m: 0.15,
                    rig: Rig::Square {
                        width_m: 3.5,
                        height_m: 2.5,
                        foot_m: 1.5,
                    },
                },
            ],
            cabins: vec![Cabin {
                at: -0.75,
                length_share: 0.12,
                beam_share: 0.6,
                height_m: 1.8,
                base_m: 0.0,
                colour: 1,
            }],
            steering_oar: Some(SteeringOar { length_share: 0.25 }),
            strakes: carvel(0.25),
            ..bare(
                HullForm {
                    deck_m: 2.4,
                    prow_rise_m: 1.5,
                    stern_rise_m: 3.0,
                    rise_power: 2.2,
                    fineness: 2.5,
                    end_share: 0.1,
                    flat_to: 0.45,
                    chine: 0.6,
                    ..BASE_FORM
                },
                wood(0.45, 0.32, 0.2, 0.85),
            )
        },
        // A long, low galley with a spur at the bow, two lateen-rigged masts and a bank of
        // oars each side: the Byzantine dromon and the Venetian and Genoese galleys.
        "medieval-galley" => VesselKit {
            colours: vec![
                wood(0.22, 0.15, 0.1, 0.8),
                paint(0.6, 0.15, 0.1, 0.8),
                COTTON,
            ],
            sail_colour: 2,
            masts: vec![
                Mast {
                    at: 0.25,
                    height_m: 14.0,
                    radius_m: 0.22,
                    rig: Rig::Lateen {
                        yard_m: 18.0,
                        foot_m: 2.0,
                        peak_m: 12.0,
                    },
                },
                Mast {
                    at: -0.2,
                    height_m: 10.0,
                    radius_m: 0.18,
                    rig: Rig::Lateen {
                        yard_m: 12.0,
                        foot_m: 2.0,
                        peak_m: 8.0,
                    },
                },
            ],
            cabins: vec![Cabin {
                at: -0.82,
                length_share: 0.1,
                beam_share: 0.8,
                height_m: 1.6,
                base_m: 0.0,
                colour: 1,
            }],
            oars: Some(Oars {
                per_side: 25,
                length_m: 7.0,
                ports_m: 0.0,
                drop_share: 0.57,
            }),
            strakes: carvel(0.22),
            ..bare(
                HullForm {
                    deck_m: 1.3,
                    prow_rise_m: 1.2,
                    stern_rise_m: 2.0,
                    rise_power: 2.5,
                    fineness: 5.0,
                    end_share: 0.05,
                    flat_to: 0.6,
                    chine: 0.7,
                    ..BASE_FORM
                },
                wood(0.22, 0.15, 0.1, 0.8),
            )
        },
        // A flat-bottomed, square-ended plank barge with one mast and a square sail, steered
        // from the stern: the Blackfriars barge, and the river barges and lighters after it.
        "european-river-barge" => VesselKit {
            colours: vec![DARK_WOOD, paint(0.62, 0.5, 0.36, 0.95)],
            sail_colour: 1,
            masts: vec![Mast {
                at: 0.2,
                height_m: 9.0,
                radius_m: 0.15,
                rig: Rig::Square {
                    width_m: 5.5,
                    height_m: 5.0,
                    foot_m: 1.5,
                },
            }],
            steering_oar: Some(SteeringOar { length_share: 0.25 }),
            strakes: carvel(0.35),
            ..bare(
                HullForm {
                    ends: Ends::Square,
                    deck_m: 0.8,
                    prow_rise_m: 0.5,
                    stern_rise_m: 0.4,
                    rise_power: 2.0,
                    fineness: 2.0,
                    end_share: 0.12,
                    flat_to: 0.8,
                    chine: 0.9,
                    ..BASE_FORM
                },
                DARK_WOOD,
            )
        },
        // A raking prow and a high stern, two lateen sails and a poop aft.
        "dhow" => VesselKit {
            colours: vec![
                wood(0.55, 0.38, 0.22, 0.8),
                wood(0.5, 0.34, 0.2, 0.85),
                COTTON,
            ],
            sail_colour: 2,
            masts: vec![
                Mast {
                    at: 0.15,
                    height_m: 16.0,
                    radius_m: 0.25,
                    rig: Rig::Lateen {
                        yard_m: 16.0,
                        foot_m: 2.0,
                        peak_m: 12.0,
                    },
                },
                Mast {
                    at: -0.55,
                    height_m: 10.0,
                    radius_m: 0.18,
                    rig: Rig::Lateen {
                        yard_m: 8.0,
                        foot_m: 2.0,
                        peak_m: 7.0,
                    },
                },
            ],
            cabins: vec![Cabin {
                at: -0.8,
                length_share: 0.15,
                beam_share: 0.8,
                height_m: 1.5,
                base_m: 0.0,
                colour: 1,
            }],
            strakes: carvel(0.24),
            ..bare(
                HullForm {
                    deck_m: 2.0,
                    prow_rise_m: 2.2,
                    stern_rise_m: 2.8,
                    rise_power: 2.0,
                    fineness: 3.0,
                    end_share: 0.06,
                    flat_to: 0.5,
                    chine: 0.6,
                    ..BASE_FORM
                },
                wood(0.55, 0.38, 0.22, 0.8),
            )
        },
        // A slim hull with a float on booms and a crab-claw sail (drawn as a lateen).
        "outrigger-canoe" => VesselKit {
            colours: vec![
                wood(0.45, 0.32, 0.2, 0.85),
                wood(0.4, 0.3, 0.2, 0.9),
                paint(0.75, 0.65, 0.45, 0.95),
            ],
            sail_colour: 2,
            outrigger: Some(1),
            masts: vec![Mast {
                at: 0.0,
                height_m: 6.0,
                radius_m: 0.08,
                rig: Rig::Lateen {
                    yard_m: 7.0,
                    foot_m: 0.8,
                    peak_m: 5.0,
                },
            }],
            strakes: carvel(0.3),
            ..bare(
                HullForm {
                    deck_m: 0.5,
                    prow_rise_m: 0.8,
                    stern_rise_m: 0.8,
                    rise_power: 3.0,
                    fineness: 2.5,
                    end_share: 0.05,
                    flat_to: 0.6,
                    chine: 0.8,
                    ..BASE_FORM
                },
                wood(0.45, 0.32, 0.2, 0.85),
            )
        },
        // Two hulls joined by a deck with a shelter, two crab-claw sails.
        "polynesian-voyaging-canoe" => VesselKit {
            colours: vec![
                wood(0.4, 0.28, 0.18, 0.85),
                wood(0.55, 0.42, 0.28, 0.9),
                paint(0.62, 0.52, 0.34, 0.95),
                paint(0.75, 0.65, 0.45, 0.95),
            ],
            spar_colour: 1,
            sail_colour: 3,
            twin: true,
            masts: [0.25, -0.25]
                .into_iter()
                .map(|at| Mast {
                    at,
                    height_m: 8.0,
                    radius_m: 0.12,
                    rig: Rig::Lateen {
                        yard_m: 8.0,
                        foot_m: 1.0,
                        peak_m: 6.5,
                    },
                })
                .collect(),
            cabins: vec![Cabin {
                at: 0.0,
                length_share: 0.15,
                beam_share: 0.5,
                height_m: 1.3,
                base_m: 0.2,
                colour: 2,
            }],
            strakes: carvel(0.3),
            ..bare(
                HullForm {
                    deck_m: 0.9,
                    prow_rise_m: 1.4,
                    stern_rise_m: 1.2,
                    rise_power: 3.0,
                    fineness: 2.5,
                    end_share: 0.05,
                    flat_to: 0.6,
                    chine: 0.8,
                    ..BASE_FORM
                },
                wood(0.4, 0.28, 0.18, 0.85),
            )
        },
        // A long, low clinker hull, its stem and stern sweeping up into a carved dragon's head
        // and tail, oars through ports under a row of yellow and black shields, and a broad red
        // square sail.
        "norse-longship" => VesselKit {
            colours: vec![
                wood(0.3, 0.22, 0.15, 0.85),
                paint(0.7, 0.25, 0.2, 0.9),
                painted_wood(0.8, 0.6, 0.16, 0.8),
                painted_wood(0.07, 0.07, 0.075, 0.8),
                paint(0.42, 0.42, 0.43, 0.5),
            ],
            sail_colour: 1,
            masts: vec![Mast {
                at: 0.0,
                height_m: 12.0,
                radius_m: 0.2,
                rig: Rig::Square {
                    width_m: 10.0,
                    height_m: 7.0,
                    foot_m: 2.0,
                },
            }],
            oars: Some(Oars {
                per_side: 16,
                length_m: 4.5,
                ports_m: 0.62,
                drop_share: 0.28,
            }),
            shields: Some(Shields {
                per_side: 32,
                radius_m: 0.45,
                colours: [2, 3],
                boss_colour: 4,
            }),
            dragon: Some(Dragon { trim_colour: 2 }),
            steering_oar: Some(SteeringOar { length_share: 0.18 }),
            strakes: clinker(0.25),
            ..bare(
                HullForm {
                    deck_m: 1.1,
                    deck_drop_m: 0.45,
                    prow_rise_m: 2.6,
                    stern_rise_m: 2.4,
                    rise_power: 8.0,
                    fineness: 2.4,
                    end_share: 0.05,
                    flat_to: 0.55,
                    chine: 0.6,
                    posts_m: Some(0.42),
                    ..BASE_FORM
                },
                wood(0.3, 0.22, 0.15, 0.85),
            )
        },
        // A deep, broad cargo ship with an open hold of goods and a square sail.
        "norse-knarr" => VesselKit {
            colours: vec![
                wood(0.33, 0.24, 0.16, 0.85),
                paint(0.5, 0.4, 0.28, 0.9),
                paint(0.85, 0.8, 0.68, 0.9),
            ],
            sail_colour: 2,
            masts: vec![Mast {
                at: 0.05,
                height_m: 11.0,
                radius_m: 0.2,
                rig: Rig::Square {
                    width_m: 8.0,
                    height_m: 6.0,
                    foot_m: 2.0,
                },
            }],
            cabins: vec![Cabin {
                at: -0.15,
                length_share: 0.25,
                beam_share: 0.6,
                height_m: 0.8,
                base_m: 0.0,
                colour: 1,
            }],
            steering_oar: Some(SteeringOar { length_share: 0.2 }),
            strakes: clinker(0.25),
            ..bare(
                HullForm {
                    deck_m: 1.6,
                    prow_rise_m: 2.4,
                    stern_rise_m: 2.2,
                    rise_power: 3.0,
                    fineness: 2.5,
                    end_share: 0.05,
                    flat_to: 0.5,
                    chine: 0.6,
                    ..BASE_FORM
                },
                wood(0.33, 0.24, 0.16, 0.85),
            )
        },
        // A tall, flat-bottomed clinker hull with a straight raked stem and sternpost (low ends,
        // little sheer), one mast with a broad square sail and a castle aft (the Bremen cog).
        "cog" => VesselKit {
            colours: vec![
                wood(0.34, 0.25, 0.16, 0.85),
                wood(0.45, 0.33, 0.21, 0.85),
                paint(0.86, 0.82, 0.7, 0.9),
            ],
            sail_colour: 2,
            masts: vec![Mast {
                at: 0.1,
                height_m: 18.0,
                radius_m: 0.3,
                rig: Rig::Square {
                    width_m: 11.0,
                    height_m: 10.0,
                    foot_m: 3.5,
                },
            }],
            cabins: vec![
                Cabin {
                    at: -0.78,
                    length_share: 0.22,
                    beam_share: 0.9,
                    height_m: 2.4,
                    base_m: 0.0,
                    colour: 1,
                },
                Cabin {
                    at: 0.85,
                    length_share: 0.12,
                    beam_share: 0.7,
                    height_m: 1.2,
                    base_m: 0.0,
                    colour: 1,
                },
            ],
            strakes: clinker(0.4),
            ..bare(
                HullForm {
                    deck_m: 3.2,
                    prow_rise_m: 1.2,
                    stern_rise_m: 1.4,
                    rise_power: 1.5,
                    fineness: 1.8,
                    end_share: 0.08,
                    flat_to: 0.75,
                    chine: 0.85,
                    ..BASE_FORM
                },
                wood(0.34, 0.25, 0.16, 0.85),
            )
        },
        _ => return None,
    })
}

fn kit_part_4(type_id: &str) -> Option<VesselKit> {
    Some(match type_id {
        // A light hull with a raised stern, three masts of lateen sails (the caravela latina).
        "caravel" => VesselKit {
            colours: vec![wood(0.36, 0.26, 0.17, 0.85), COTTON],
            sail_colour: 1,
            masts: vec![
                Mast {
                    at: 0.3,
                    height_m: 12.0,
                    radius_m: 0.22,
                    rig: Rig::Lateen {
                        yard_m: 10.0,
                        foot_m: 2.0,
                        peak_m: 8.0,
                    },
                },
                Mast {
                    at: 0.0,
                    height_m: 15.0,
                    radius_m: 0.24,
                    rig: Rig::Lateen {
                        yard_m: 13.0,
                        foot_m: 2.0,
                        peak_m: 10.0,
                    },
                },
                Mast {
                    at: -0.5,
                    height_m: 9.0,
                    radius_m: 0.18,
                    rig: Rig::Lateen {
                        yard_m: 7.0,
                        foot_m: 2.0,
                        peak_m: 7.0,
                    },
                },
            ],
            cabins: vec![Cabin {
                at: -0.8,
                length_share: 0.2,
                beam_share: 0.85,
                height_m: 1.8,
                base_m: 0.0,
                colour: 0,
            }],
            strakes: carvel(0.25),
            ..bare(
                HullForm {
                    deck_m: 2.2,
                    prow_rise_m: 1.6,
                    stern_rise_m: 2.6,
                    rise_power: 2.0,
                    fineness: 2.6,
                    end_share: 0.08,
                    flat_to: 0.5,
                    chine: 0.6,
                    ..BASE_FORM
                },
                wood(0.36, 0.26, 0.17, 0.85),
            )
        },
        // A full-rigged ship with castles fore and aft: square sails stacked on the fore and
        // main masts, a lateen on the mizzen.
        "european-sailing-ship" => VesselKit {
            colours: vec![wood(0.32, 0.22, 0.14, 0.85), paint(0.88, 0.85, 0.76, 0.9)],
            sail_colour: 1,
            masts: vec![
                Mast {
                    at: 0.55,
                    height_m: 22.0,
                    radius_m: 0.35,
                    rig: Rig::SquareStack {
                        width_m: 10.0,
                        height_m: 5.5,
                        foot_m: 3.0,
                        courses: 3,
                    },
                },
                Mast {
                    at: 0.05,
                    height_m: 26.0,
                    radius_m: 0.4,
                    rig: Rig::SquareStack {
                        width_m: 12.0,
                        height_m: 6.0,
                        foot_m: 3.0,
                        courses: 3,
                    },
                },
                Mast {
                    at: -0.55,
                    height_m: 16.0,
                    radius_m: 0.3,
                    rig: Rig::Lateen {
                        yard_m: 12.0,
                        foot_m: 3.0,
                        peak_m: 9.0,
                    },
                },
            ],
            cabins: vec![
                Cabin {
                    at: -0.78,
                    length_share: 0.2,
                    beam_share: 0.85,
                    height_m: 3.0,
                    base_m: 0.0,
                    colour: 0,
                },
                Cabin {
                    at: 0.8,
                    length_share: 0.15,
                    beam_share: 0.75,
                    height_m: 2.0,
                    base_m: 0.0,
                    colour: 0,
                },
            ],
            strakes: carvel(0.28),
            ..bare(
                HullForm {
                    deck_m: 3.0,
                    prow_rise_m: 3.0,
                    stern_rise_m: 5.5,
                    rise_power: 2.0,
                    fineness: 3.0,
                    end_share: 0.1,
                    flat_to: 0.45,
                    chine: 0.55,
                    ..BASE_FORM
                },
                wood(0.32, 0.22, 0.14, 0.85),
            )
        },
        // A long black hull, white deckhouses and bridge, two tall funnels and two masts.
        "steamship" => VesselKit {
            colours: vec![paint(0.1, 0.1, 0.1, 0.6), paint(0.9, 0.9, 0.88, 0.7)],
            masts: [0.6, -0.6]
                .into_iter()
                .map(|at| Mast {
                    at,
                    height_m: 20.0,
                    radius_m: 0.3,
                    rig: Rig::None,
                })
                .collect(),
            cabins: vec![
                Cabin {
                    at: 0.05,
                    length_share: 0.35,
                    beam_share: 0.6,
                    height_m: 3.0,
                    base_m: 0.0,
                    colour: 1,
                },
                Cabin {
                    at: 0.25,
                    length_share: 0.06,
                    beam_share: 0.7,
                    height_m: 2.5,
                    base_m: 3.0,
                    colour: 1,
                },
            ],
            funnels: [0.02, -0.12]
                .into_iter()
                .map(|at| Funnel {
                    at,
                    z_share: 0.0,
                    height_m: 12.0,
                    radius_m: 2.0,
                    base_m: 3.0,
                    colour: 0,
                })
                .collect(),
            ..bare(
                HullForm {
                    deck_m: 4.0,
                    prow_rise_m: 1.5,
                    stern_rise_m: 1.0,
                    rise_power: 2.0,
                    fineness: 5.0,
                    end_share: 0.05,
                    flat_to: 0.7,
                    chine: 0.85,
                    ..BASE_FORM
                },
                paint(0.1, 0.1, 0.1, 0.6),
            )
        },
        // A long hull stacked with coloured containers, the bridge and funnel aft.
        "cargo-ship" => VesselKit {
            colours: vec![
                paint(0.15, 0.18, 0.25, 0.6),
                paint(0.92, 0.92, 0.9, 0.7),
                paint(0.65, 0.15, 0.12, 0.7),
                paint(0.15, 0.3, 0.6, 0.7),
                paint(0.2, 0.45, 0.25, 0.7),
                paint(0.8, 0.45, 0.12, 0.7),
            ],
            detail: DeckDetail::Containers,
            name: tijara_tides(2.4, 7.8, 1),
            cabins: vec![
                Cabin {
                    at: -0.78,
                    length_share: 0.06,
                    beam_share: 0.58,
                    height_m: 19.,
                    base_m: 0.,
                    colour: 1,
                },
                Cabin {
                    at: -0.77,
                    length_share: 0.065,
                    beam_share: 0.84,
                    height_m: 2.5,
                    base_m: 19.,
                    colour: 0,
                },
                Cabin {
                    at: -0.77,
                    length_share: 0.065,
                    beam_share: 0.84,
                    height_m: 0.5,
                    base_m: 21.5,
                    colour: 1,
                },
            ],
            funnels: vec![Funnel {
                at: -0.88,
                z_share: 0.0,
                height_m: 26.0,
                radius_m: 3.5,
                base_m: 0.0,
                colour: 0,
            }],
            ..bare(
                HullForm {
                    deck_m: 12.0,
                    prow_rise_m: 3.0,
                    stern_rise_m: 2.0,
                    rise_power: 2.0,
                    fineness: 6.0,
                    end_share: 0.1,
                    flat_to: 0.75,
                    chine: 0.9,
                    ..BASE_FORM
                },
                paint(0.15, 0.18, 0.25, 0.6),
            )
        },
        // A long, low steel hull of covered holds, a white deckhouse and bridge at the stern
        // with a short funnel.
        "river-cargo-ship" => VesselKit {
            colours: vec![
                paint(0.12, 0.12, 0.13, 0.6),
                paint(0.92, 0.92, 0.9, 0.7),
                paint(0.2, 0.4, 0.3, 0.7),
            ],
            name: tijara_tides(0.3, 1.05, 1),
            cabins: [-0.45f32, -0.15, 0.15, 0.45]
                .into_iter()
                .map(|at| Cabin {
                    at,
                    length_share: 0.27,
                    beam_share: 0.85,
                    height_m: 1.2,
                    base_m: 0.0,
                    colour: 2,
                })
                .chain([
                    Cabin {
                        at: -0.86,
                        length_share: 0.1,
                        beam_share: 0.9,
                        height_m: 4.5,
                        base_m: 0.0,
                        colour: 1,
                    },
                    Cabin {
                        at: -0.86,
                        length_share: 0.07,
                        beam_share: 1.0,
                        height_m: 2.4,
                        base_m: 4.5,
                        colour: 1,
                    },
                ])
                .collect(),
            funnels: vec![Funnel {
                at: -0.86,
                z_share: 0.0,
                height_m: 4.5,
                radius_m: 1.4,
                base_m: 6.9,
                colour: 0,
            }],
            ..bare(
                HullForm {
                    deck_m: 1.6,
                    prow_rise_m: 1.2,
                    stern_rise_m: 0.4,
                    rise_power: 3.0,
                    fineness: 5.0,
                    end_share: 0.08,
                    flat_to: 0.85,
                    chine: 0.95,
                    ..BASE_FORM
                },
                paint(0.12, 0.12, 0.13, 0.6),
            )
        },
        // A long, low steel barge: one open hold under hatch covers, a small wheelhouse over
        // the cabin aft and a short exhaust stack.
        "motor-barge" => VesselKit {
            colours: vec![
                paint(0.15, 0.17, 0.2, 0.6),
                paint(0.9, 0.9, 0.88, 0.7),
                paint(0.35, 0.22, 0.12, 0.7),
            ],
            cabins: vec![
                Cabin {
                    at: 0.05,
                    length_share: 0.7,
                    beam_share: 0.85,
                    height_m: 0.7,
                    base_m: 0.0,
                    colour: 2,
                },
                Cabin {
                    at: -0.86,
                    length_share: 0.12,
                    beam_share: 0.9,
                    height_m: 1.6,
                    base_m: 0.0,
                    colour: 1,
                },
                Cabin {
                    at: -0.86,
                    length_share: 0.08,
                    beam_share: 0.6,
                    height_m: 1.5,
                    base_m: 1.6,
                    colour: 1,
                },
            ],
            funnels: vec![Funnel {
                at: -0.94,
                z_share: 0.3,
                height_m: 2.0,
                radius_m: 0.2,
                base_m: 1.6,
                colour: 0,
            }],
            ..bare(
                HullForm {
                    deck_m: 1.0,
                    prow_rise_m: 0.4,
                    stern_rise_m: 0.2,
                    rise_power: 3.0,
                    fineness: 2.5,
                    end_share: 0.06,
                    flat_to: 0.9,
                    chine: 0.95,
                    ..BASE_FORM
                },
                paint(0.15, 0.17, 0.2, 0.6),
            )
        },
        // A tall white hull with passenger decks, the bridge forward and a funnel aft.
        "ferry" => VesselKit {
            colours: vec![paint(0.92, 0.92, 0.92, 0.6), paint(0.15, 0.25, 0.55, 0.6)],
            cabins: vec![
                Cabin {
                    at: -0.05,
                    length_share: 0.75,
                    beam_share: 0.95,
                    height_m: 10.0,
                    base_m: 0.0,
                    colour: 0,
                },
                Cabin {
                    at: -0.05,
                    length_share: 0.55,
                    beam_share: 0.85,
                    height_m: 5.0,
                    base_m: 10.0,
                    colour: 0,
                },
                Cabin {
                    at: 0.25,
                    length_share: 0.06,
                    beam_share: 1.0,
                    height_m: 3.0,
                    base_m: 15.0,
                    colour: 0,
                },
            ],
            funnels: vec![Funnel {
                at: -0.55,
                z_share: 0.0,
                height_m: 8.0,
                radius_m: 3.0,
                base_m: 15.0,
                colour: 1,
            }],
            ..bare(
                HullForm {
                    deck_m: 8.0,
                    prow_rise_m: 2.0,
                    stern_rise_m: 0.5,
                    rise_power: 2.0,
                    fineness: 4.0,
                    end_share: 0.2,
                    flat_to: 0.7,
                    chine: 0.85,
                    ..BASE_FORM
                },
                paint(0.92, 0.92, 0.92, 0.6),
            )
        },
        // Thick bundles of totora reed, the ends upturned and pointed.
        "totora-reed-boat" => bare(
            HullForm {
                deck_m: 0.5,
                prow_rise_m: 1.3,
                stern_rise_m: 0.9,
                rise_power: 2.5,
                fineness: 2.2,
                end_share: 0.12,
                flat_to: 0.65,
                chine: 0.85,
                ..BASE_FORM
            },
            paint(0.72, 0.64, 0.4, 0.95),
        ),
        _ => return None,
    })
}

/// The mouths of the funnels of `kit` that smoke, on a hull of this `length` (m): only working steam
/// funnels do. The last stacks on the four- and three-funnel designs represent ventilation and
/// service spaces.
pub fn exhausts(kit: &VesselKit, length: f32) -> Vec<Vec3> {
    if !matches!(kit.detail, DeckDetail::Passenger { steam: true }) {
        return vec![];
    }
    let (stacks, remainder) = kit.funnels.as_chunks::<2>();
    debug_assert!(remainder.is_empty());
    let skip = usize::from(stacks.len() > 2);
    stacks
        .iter()
        .skip(skip)
        .map(|[_, cap]| {
            Vec3::new(
                cap.at * length * 0.5,
                kit.form.deck_m + cap.base_m + cap.height_m,
                0.,
            )
        })
        .collect()
}
