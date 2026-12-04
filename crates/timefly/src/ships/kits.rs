//! Parametric vessel kits (M5 plan Task 20): per vessel type, its hull form, masts and rigs,
//! cabins and deckhouses, funnels, paddle wheel, steering oar and colours, read with the type's
//! hull size ([`timefly_core::maritime::Hull`]) by [`super::meshes::kit_geometry`]. The looks
//! follow each type's `look` and citations in `data/culture/maritime.json`; sizes and colours
//! the evidence doesn't give are calls.
//!
//! A type sails only once it has a kit ([`kit`]); the rest wait for theirs.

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
    /// The share of the half-length the bottom runs flat before curving up.
    pub flat_to: f32,
    /// The bottom's half-width as a share of the sheer's.
    pub chine: f32,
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
    /// A battened lug sail fore-and-aft, its head peaked up aft (the junk).
    Lug {
        width_m: f32,
        height_m: f32,
        foot_m: f32,
        battens: u32,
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

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SteeringOar {
    /// Its length as a share of the hull's.
    pub length_share: f32,
}

/// A colour (sRGB) and its roughness.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Paint {
    pub srgb: [f32; 3],
    pub roughness: f32,
}

/// A vessel type's kit (module docs). Colours are indices into `colours`.
#[derive(Clone, Debug, PartialEq)]
pub struct VesselKit {
    pub form: HullForm,
    pub colours: Vec<Paint>,
    pub hull_colour: usize,
    pub spar_colour: usize,
    pub sail_colour: usize,
    pub masts: Vec<Mast>,
    pub cabins: Vec<Cabin>,
    pub funnels: Vec<Funnel>,
    pub paddle_wheel: Option<PaddleWheel>,
    pub steering_oar: Option<SteeringOar>,
    /// A float on booms to starboard, in this colour.
    pub outrigger: Option<usize>,
}

const fn paint(r: f32, g: f32, b: f32, roughness: f32) -> Paint {
    Paint {
        srgb: [r, g, b],
        roughness,
    }
}

/// Tarred or oiled timber.
const DARK_WOOD: Paint = paint(0.36, 0.26, 0.17, 0.85);
/// Undyed cotton or linen.
const COTTON: Paint = paint(0.86, 0.82, 0.71, 0.9);

/// A form with the Harappan boat's lines, to vary per type.
const BASE_FORM: HullForm = HullForm {
    ends: Ends::Pointed,
    deck_m: 0.6,
    deck_drop_m: 0.0,
    prow_rise_m: 2.2,
    stern_rise_m: 2.2,
    rise_power: 3.0,
    fineness: 4.0,
    end_share: 0.06,
    flat_to: 0.6,
    chine: 0.8,
};

/// A kit with only a hull, in `paint`.
fn bare(form: HullForm, hull: Paint) -> VesselKit {
    VesselKit {
        form,
        colours: vec![hull],
        hull_colour: 0,
        spar_colour: 0,
        sail_colour: 0,
        masts: Vec::new(),
        cabins: Vec::new(),
        funnels: Vec::new(),
        paddle_wheel: None,
        steering_oar: None,
        outrigger: None,
    }
}

/// The kit of vessel type `type_id`, if it has one yet.
pub fn kit(type_id: &str) -> Option<VesselKit> {
    Some(match type_id {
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
        // A long, shallow hull with spoon ends, a tall square sail, a deckhouse aft and steering
        // oars.
        "egyptian-plank-boat" => VesselKit {
            colours: vec![
                paint(0.5, 0.35, 0.22, 0.85),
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
                paint(0.5, 0.35, 0.22, 0.85),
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
                paint(0.3, 0.22, 0.15, 0.85),
                paint(0.45, 0.3, 0.2, 0.9),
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
                paint(0.3, 0.22, 0.15, 0.85),
            )
        },
        // A long, shallow white hull with tiers of decks, a pilot house, twin black stacks
        // forward and a red stern wheel.
        "river-paddle-steamer" => VesselKit {
            colours: vec![
                paint(0.88, 0.88, 0.85, 0.7),
                paint(0.08, 0.08, 0.08, 0.8),
                paint(0.6, 0.15, 0.1, 0.8),
            ],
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
                paint(0.88, 0.88, 0.85, 0.7),
            )
        },
        // A hollowed log, low and blunt.
        "dugout-canoe" => bare(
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
            paint(0.32, 0.22, 0.14, 0.9),
        ),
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
