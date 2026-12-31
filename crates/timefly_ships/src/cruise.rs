//! The cruise ships, all of one line, Ocean Circus (a made-up company, as Tony asked, 2026-12-29):
//! its name down the side in red letters, bunting round the rail, and big tops for funnels.
//! [`kit`] gives a ship's hull and colours and [`fit_out`] what stands on it. Five designs, one
//! for each kind of cruise ship there has been:
//!
//! - **Classic** (from 1970): a slim white hull, open boats on the upper deck and one tall funnel
//!   aft with a lounge round it.
//! - **Modern** (from 1990): decks of balconies out to the ship's sides, over the lifeboats.
//! - **Giant** (from 2009): two such blocks with a park between them.
//! - **Expedition**: a small red ship for ice and narrow fjords.
//! - **Sail** (from 1986): a low hull under four masts.
//!
//! Today's modern and giant ships have water slides on top as well ([`super::water_slides`]).

use crate::prelude::*;

use super::kits::{BASE_FORM, DeckDetail, Funnel, HullForm, HullName, Mast, Paint, Rig, VesselKit};
use super::kits::{bare, paint};
use super::meshes::{Body, side_at};
use timefly_core::maritime::Hull;

/// A kind of cruise ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Design {
    Classic,
    Modern,
    Giant,
    Expedition,
    Sail,
}

/// The palette every ship of the line shares, after its hull's own colour.
pub(super) const WHITE: usize = 1;
pub(super) const RED: usize = 2;
const DARK: usize = 3;
const GLOW: usize = 4;
pub(super) const GOLD: usize = 5;
const GLASS: usize = 6;
pub(super) const TEAK: usize = 7;
const GREEN: usize = 8;
/// The water slides' ([`super::water_slides`]).
pub(super) const AQUA: usize = 9;
pub(super) const BLUE: usize = 10;

/// The design of a type of vessel; `None` for one that is no cruise ship.
pub fn of_type(type_id: &str) -> Option<Design> {
    Some(match type_id {
        "classic-cruise-ship" => Design::Classic,
        "cruise-ship" => Design::Modern,
        "giant-cruise-ship" => Design::Giant,
        "expedition-ship" => Design::Expedition,
        "sailing-cruise-ship" => Design::Sail,
        _ => return None,
    })
}

/// The height of a deck, floor to floor (m).
pub(super) const STOREY_M: f32 = 3.1;
/// How far the planks of a top deck lie over its last storey (m).
pub(super) const PLANKS_M: f32 = 1.03;
/// How deep a balcony is (m).
const BALCONY_M: f32 = 1.4;
/// Panels round a big top, red and white by turns.
const PANELS: usize = 12;

/// The hull, the colours, the exhausts and the masts of `design`.
pub fn kit(design: Design) -> VesselKit {
    let white = paint(0.94, 0.94, 0.91, 0.5);
    let red = paint(0.76, 0.075, 0.07, 0.55);
    let expedition = design == Design::Expedition;
    // The deck over the water, the prow's rise, and the lettering's foot and height (m).
    let (deck_m, prow_rise_m, letters) = match design {
        Design::Classic => (9.0, 2.5, [2.6, 4.0]),
        Design::Modern => (12.0, 2.5, [2.8, 6.2]),
        Design::Giant => (14.0, 2.0, [3.2, 7.6]),
        Design::Expedition => (6.0, 2.0, [1.5, 2.6]),
        Design::Sail => (5.0, 2.4, [1.2, 2.1]),
    };
    let mut k = bare(
        HullForm {
            deck_m,
            prow_rise_m,
            stern_rise_m: 0.0,
            flat_to: 0.72,
            chine: 0.86,
            fineness: if design == Design::Classic { 3.0 } else { 4.0 },
            stern: Some([8.0, 0.8]),
            ..BASE_FORM
        },
        if expedition { red } else { white },
    );
    k.detail = DeckDetail::Cruise(design);
    k.colours.extend([
        white,
        red,
        paint(0.06, 0.08, 0.11, 0.6),
        Paint {
            luminous: true,
            ..paint(1.0, 0.78, 0.38, 0.45)
        },
        paint(0.96, 0.56, 0.05, 0.6),
        paint(0.07, 0.24, 0.32, 0.3),
        paint(0.62, 0.47, 0.32, 0.8),
        paint(0.16, 0.38, 0.13, 0.9),
        paint(0.05, 0.66, 0.74, 0.6),
        paint(0.08, 0.27, 0.78, 0.4),
    ]);
    debug_assert_eq!(k.colours.len(), BLUE + 1);
    k.deck_colour = TEAK;
    k.spar_colour = WHITE;
    k.sail_colour = WHITE;
    k.name = Some(HullName {
        word: "OCEAN CIRCUS",
        at: 0.12,
        foot_m: letters[0],
        height_m: letters[1],
        colour: if expedition { WHITE } else { RED },
    });
    k.funnels = tops(design)
        .iter()
        .map(|top| Funnel {
            at: top.at,
            z_share: top.z_share,
            height_m: 2.2,
            radius_m: 0.16 * top.radius_m,
            base_m: top.base_m + top.height_m - 0.8,
            colour: DARK,
        })
        .collect();
    let mast = |at, height_m, radius_m, rig| Mast {
        at,
        height_m,
        radius_m,
        rig,
    };
    k.masts = match design {
        Design::Sail => [0.62, 0.22, -0.18, -0.58]
            .map(|at| mast(at, 50.0, 0.42, Rig::Sloop { height_m: 48.0 }))
            .to_vec(),
        Design::Classic => vec![mast(0.36, 27.0, 0.45, Rig::None)],
        Design::Modern => vec![mast(0.4, 52.0, 0.6, Rig::None)],
        Design::Giant => vec![mast(0.46, 55.0, 0.7, Rig::None)],
        Design::Expedition => vec![mast(0.22, 25.0, 0.4, Rig::None)],
    };
    k
}

/// A funnel dressed as a big top: a striped tent, longer than it is wide.
#[derive(Clone, Copy)]
struct Top {
    /// Its place along the hull and across it, as shares of the half-length and the half-beam.
    at: f32,
    z_share: f32,
    /// Its foot over the hull's deck, and its size (m).
    base_m: f32,
    radius_m: f32,
    height_m: f32,
}

fn tops(design: Design) -> Vec<Top> {
    let top = |at, z_share, storeys: f32, radius_m, height_m| Top {
        at,
        z_share,
        base_m: storeys * STOREY_M,
        radius_m,
        height_m,
    };
    match design {
        Design::Classic => vec![top(-0.42, 0.0, 4.0, 4.6, 20.0)],
        Design::Modern => vec![top(-0.5, 0.0, 12.0, 8.0, 15.0)],
        Design::Giant => [-0.62, 0.62]
            .map(|z| top(-0.34, z, 14.0, 6.5, 14.0))
            .to_vec(),
        Design::Expedition => vec![top(-0.3, 0.0, 4.0, 3.4, 7.0)],
        Design::Sail => vec![top(-0.38, 0.0, 2.0, 2.2, 5.0)],
    }
}

/// What stands on the deck of `design`, with its hull's bunting.
pub(super) fn fit_out(body: &mut Body, design: Design, h: &Hull) {
    let mut f = Fit {
        half_l: h.length_m as f32 / 2.0,
        half_b: h.beam_m as f32 / 2.0,
        deck: body.kit.form.deck_m,
        body,
    };
    match design {
        Design::Classic => classic(&mut f),
        Design::Modern => modern(&mut f),
        Design::Giant => giant(&mut f),
        Design::Expedition => expedition(&mut f),
        Design::Sail => sail(&mut f),
    }
    for top in tops(design) {
        f.big_top(&top);
    }
    f.bunting(h, design == Design::Expedition);
    f.portholes(h);
}

/// A ship as it is fitted out: heights are over its deck.
struct Fit<'a, 'b> {
    body: &'a mut Body<'b>,
    half_l: f32,
    half_b: f32,
    deck: f32,
}

/// A run of decks one over another, between two places along the hull and two across it (m).
#[derive(Clone, Copy)]
struct Decks {
    x: [f32; 2],
    z: [f32; 2],
    /// The first deck and how many there are.
    first: usize,
    count: usize,
    /// How much shorter each is than the one below it, aft and forward (m).
    step: [f32; 2],
    /// How far the corners of the front are cut back (m).
    nose: f32,
    balconies: bool,
}

impl Fit<'_, '_> {
    fn quad(&mut self, colour: usize, corners: [Vec3; 4]) {
        let up = Vec3::Y * self.deck;
        let corners = corners.map(|p| p + up);
        self.body
            .boards(colour)
            .boarded(&corners, &[[0, 1, 2], [0, 2, 3]]);
    }

    fn block(&mut self, colour: usize, centre: [f32; 3], size: [f32; 3]) {
        let centre = Vec3::from(centre) + Vec3::Y * self.deck;
        self.body.boards(colour).block(centre, size.into());
    }

    /// Walls and a roof over a floor whose front corners are cut back by `nose`.
    fn slab(&mut self, colour: usize, x: [f32; 2], z: [f32; 2], y: [f32; 2], nose: f32) {
        let cut = 0.28 * (z[1] - z[0]) * (nose / (nose + 1.0));
        let plan = [
            [x[0], z[0]],
            [x[1] - nose, z[0]],
            [x[1], z[0] + cut],
            [x[1], z[1] - cut],
            [x[1] - nose, z[1]],
            [x[0], z[1]],
        ];
        let n = plan.len();
        let at = |h: f32| plan.map(|[x, z]| Vec3::new(x, self.deck + h, z));
        let points = [at(y[0]), at(y[1])].concat();
        let mut tris = Vec::new();
        for k in 0..n {
            let j = (k + 1) % n;
            tris.extend([[k, n + j, j], [k, n + k, n + j]]);
        }
        tris.extend((1..n - 1).map(|k| [n, n + k + 1, n + k]));
        self.body.boards(colour).boarded(&points, &tris);
    }

    /// Decks of cabins: a white edge to each, dark glass behind it, a light on here and there.
    fn decks(&mut self, d: Decks) {
        for k in 0..d.count {
            let up = k as f32;
            let x = [d.x[0] + up * d.step[0], d.x[1] - up * d.step[1]];
            let y = (d.first + k) as f32 * STOREY_M;
            let inset = if d.balconies { BALCONY_M } else { 0.12 };
            let inner = [d.z[0] + inset, d.z[1] - inset];
            let edge = if d.balconies { 1.1 } else { 1.25 };
            self.slab(
                GLASS,
                [x[0] + 0.6, x[1] - 0.6],
                inner,
                [y, y + STOREY_M],
                d.nose,
            );
            self.slab(WHITE, x, d.z, [y - 0.25, y + edge], d.nose);
            if !d.balconies {
                self.slab(WHITE, x, d.z, [y + 2.35, y + STOREY_M], d.nose);
            }
            let rooms = ((x[1] - x[0] - d.nose - 4.0) / 6.0) as usize;
            for (side, room) in [0, 1]
                .into_iter()
                .flat_map(|s| (0..rooms).map(move |r| (s, r)))
            {
                let out = [-1.0, 1.0][side];
                let from = x[0] + 2.0 + room as f32 * 6.0;
                if d.balconies {
                    // The wall between two balconies.
                    let [near, far] = [inner[side], d.z[side] - out * 0.1];
                    let corner = |z: f32, h: f32| Vec3::new(from, y + h, z);
                    self.quad(
                        WHITE,
                        [
                            corner(near, edge),
                            corner(far, edge),
                            corner(far, STOREY_M - 0.25),
                            corner(near, STOREY_M - 0.25),
                        ],
                    );
                }
                if (room * 7 + (d.first + k) * 3 + side).is_multiple_of(4) {
                    self.window(from + 2.0, y + 1.8, inner[side] + out * 0.05, 1.3);
                }
            }
        }
        let top = (d.first + d.count) as f32 * STOREY_M;
        let up = (d.count - 1) as f32;
        let x = [d.x[0] + up * d.step[0], d.x[1] - up * d.step[1]];
        self.slab(WHITE, x, d.z, [top - 0.25, top + 1.0], d.nose);
        let inside = [d.z[0] + 0.4, d.z[1] - 0.4];
        self.slab(
            TEAK,
            [x[0] + 0.5, x[1] - 0.5],
            inside,
            [top, top + PLANKS_M],
            d.nose,
        );
    }

    /// A lit window on a side.
    fn window(&mut self, x: f32, y: f32, z: f32, half: f32) {
        let corner = |dx: f32, dy: f32| Vec3::new(x + dx, y + dy, z);
        self.quad(
            GLOW,
            [
                corner(-half, -0.5),
                corner(half, -0.5),
                corner(half, 0.5),
                corner(-half, 0.5),
            ],
        );
    }

    /// Lifeboats along both sides, `z` from the middle and `y` up: orange under white tops.
    fn boats(&mut self, x: [f32; 2], count: usize, [y, z]: [f32; 2], [long, wide]: [f32; 2]) {
        let pitch = (x[1] - x[0]) / count as f32;
        for (side, k) in [-1.0, 1.0f32]
            .into_iter()
            .flat_map(|s| (0..count).map(move |k| (s, k)))
        {
            let at = x[0] + (k as f32 + 0.5) * pitch;
            let across = [side * z - wide / 2.0, side * z + wide / 2.0];
            let along = [at - long / 2.0, at + long / 2.0];
            let tall = 0.36 * long;
            self.slab(WHITE, along, across, [y, y + 0.45 * tall], 0.25 * long);
            let lid = [along[0] + 0.3, along[1] - 0.6];
            let over = [across[0] + 0.2, across[1] - 0.2];
            self.slab(GOLD, lid, over, [y + 0.45 * tall, y + tall], 0.25 * long);
        }
    }

    /// The bridge across the ship at the head of deck `level`, its wings out past the sides.
    fn bridge(&mut self, front: f32, level: f32, reach: f32) {
        let y = level * STOREY_M;
        let x = [front - 5.0, front + 1.6];
        let z = [-reach, reach];
        self.slab(WHITE, x, z, [y, y + 1.1], 2.0);
        self.slab(
            GLASS,
            [x[0] + 0.2, x[1] - 0.2],
            [z[0] + 0.2, z[1] - 0.2],
            [y + 1.1, y + 2.3],
            2.0,
        );
        self.slab(WHITE, x, z, [y + 2.3, y + 3.0], 2.0);
    }

    /// A pool with its deck round it.
    fn pool(&mut self, x: f32, y: f32, [long, wide]: [f32; 2]) {
        self.block(WHITE, [x, y + 0.2, 0.0], [long + 3.0, 0.5, wide + 3.0]);
        self.block(GLASS, [x, y + 0.27, 0.0], [long, 0.5, wide]);
    }

    /// A fairground slide winding down round a striped tower.
    fn helter_skelter(&mut self, [x, y, z]: [f32; 3], height: f32) {
        let foot = Vec3::new(x, y, z);
        let radius = 0.2 * height;
        let round = |k: f32, r: f32, h: f32| {
            let (sin, cos) = (std::f32::consts::TAU * k).sin_cos();
            foot + Vec3::new(cos * r, h, sin * r)
        };
        const SIDES: usize = 8;
        for k in 0..SIDES {
            let [a, b] = [k, k + 1].map(|k| k as f32 / SIDES as f32);
            let colour = [RED, WHITE][k % 2];
            let (low, high) = (radius, 0.6 * radius);
            self.quad(
                colour,
                [
                    round(b, low, 0.0),
                    round(a, low, 0.0),
                    round(a, high, height),
                    round(b, high, height),
                ],
            );
            let peak = foot + Vec3::Y * (1.35 * height);
            let eave = 0.9 * radius;
            let cone = [round(b, eave, height), round(a, eave, height), peak, peak];
            self.quad([GOLD, RED][k % 2], cone);
        }
        const STEPS: usize = 20;
        for k in 0..STEPS {
            let [a, b] = [k, k + 1].map(|k| k as f32 / STEPS as f32);
            let at = |s: f32, out: f32| {
                let r = radius * (1.0 - 0.4 * s) + out;
                round(2.0 * s, r, 0.9 * height * s + 0.3)
            };
            self.quad(GOLD, [at(a, 0.0), at(a, 1.7), at(b, 1.7), at(b, 0.0)]);
        }
    }

    /// A funnel dressed as a big top.
    fn big_top(&mut self, top: &Top) {
        let foot = Vec3::new(top.at * self.half_l, top.base_m, top.z_share * self.half_b);
        let round = |k: usize, r: f32, h: f32| {
            let (sin, cos) = (std::f32::consts::TAU * k as f32 / PANELS as f32).sin_cos();
            foot + Vec3::new(1.45 * cos * r, h * top.height_m, sin * r)
        };
        let r = top.radius_m;
        // The wall, the valance over the eave, and the roof in two pitches up to the pipe.
        let rings = [
            (r, 0.0),
            (0.92 * r, 0.52),
            (1.16 * r, 0.5),
            (0.5 * r, 0.76),
            (0.18 * r, 1.0),
        ];
        for k in 0..PANELS {
            let colour = [RED, WHITE][k % 2];
            for pair in rings.windows(2) {
                let [(r0, h0), (r1, h1)] = [pair[0], pair[1]];
                let corners = [
                    round(k + 1, r0, h0),
                    round(k, r0, h0),
                    round(k, r1, h1),
                    round(k + 1, r1, h1),
                ];
                self.quad(colour, corners);
            }
            // The valance's scallop.
            let hang = (round(k, 1.16 * r, 0.42) + round(k + 1, 1.16 * r, 0.42)) / 2.0;
            let [a, b] = [k, k + 1].map(|k| round(k, 1.16 * r, 0.5));
            self.quad([WHITE, GOLD][k % 2], [a, hang, b, b]);
        }
    }

    /// Flags along both sides under the rail, in two colours by turns.
    fn bunting(&mut self, h: &Hull, dark_hull: bool) {
        let form = self.body.kit.form;
        let drop = 0.17 * form.deck_m;
        let step = 1.3 * drop / self.half_l;
        let count = (1.84 / step) as usize;
        for side in [-1.0, 1.0f32] {
            for k in 0..count {
                let u = -0.92 + k as f32 * step;
                let hung = |u: f32, by: f32| {
                    let (rail, down) = side_at(h, &form, u, side);
                    rail + down * by + Vec3::Z * (side * 0.12)
                };
                let colour = match (k % 2, dark_hull) {
                    (0, false) => RED,
                    (0, true) => WHITE,
                    _ => GOLD,
                };
                let flag = [
                    hung(u, 0.25),
                    hung(u + 0.5 * step, 0.25 + drop),
                    hung(u + 0.94 * step, 0.25),
                ];
                self.body.boards(colour).boarded(&flag, &[[0, 1, 2]]);
            }
        }
    }

    /// A row of portholes low on both sides.
    fn portholes(&mut self, h: &Hull) {
        let form = self.body.kit.form;
        let count = (1.5 * self.half_l / 5.0) as usize;
        for (side, k) in [-1.0, 1.0f32]
            .into_iter()
            .flat_map(|s| (0..count).map(move |k| (s, k)))
        {
            let u = -0.8 + 1.5 * (k as f32 + 0.5) / count as f32;
            let half = 0.35 / self.half_l;
            let at = |u: f32, y: f32| {
                let (rail, down) = side_at(h, &form, u, side);
                rail + down * ((rail.y - y) / -down.y) + Vec3::Z * (side * 0.1)
            };
            let y = 0.13 * form.deck_m;
            let corners = [
                at(u - half, y),
                at(u + half, y),
                at(u + half, y + 0.7),
                at(u - half, y + 0.7),
            ];
            let colour = if (k * 5).is_multiple_of(3) {
                GLOW
            } else {
                DARK
            };
            self.body
                .boards(colour)
                .boarded(&corners, &[[0, 1, 2], [0, 2, 3]]);
        }
    }
}

fn classic(f: &mut Fit) {
    let (l, b) = (f.half_l, 0.9 * f.half_b);
    f.decks(Decks {
        x: [-0.72 * l, 0.52 * l],
        z: [-b, b],
        first: 0,
        count: 2,
        step: [3.5, 1.5],
        nose: 6.0,
        balconies: false,
    });
    f.decks(Decks {
        x: [-0.6 * l, 0.47 * l],
        z: [-0.72 * b, 0.72 * b],
        first: 2,
        count: 2,
        step: [4.0, 2.0],
        nose: 5.0,
        balconies: false,
    });
    let boats = [2.0 * STOREY_M + 1.6, 0.88 * b];
    f.boats([-0.42 * l, 0.36 * l], 7, boats, [8.5, 3.0]);
    f.bridge(0.45 * l, 4.0, 0.9 * b);
    f.pool(-0.02 * l, 4.0 * STOREY_M + 1.0, [12.0, 6.0]);
    // The lounge round the funnel, that looks out over everything.
    let (x, y) = (-0.42 * l, 4.0 * STOREY_M + 7.0);
    for (colour, r, h) in [
        (WHITE, 8.2, [0.0, 0.9]),
        (GLASS, 8.0, [0.9, 2.6]),
        (WHITE, 8.6, [2.6, 3.3]),
    ] {
        let foot = Vec3::new(x, f.deck + y, 0.0);
        let [low, high] = h.map(|h| foot + Vec3::Y * h);
        f.body.spars(colour).spar(low, high, r);
    }
}

/// The three decks lifeboats hang beside, drawn in from the ship's sides.
fn promenade(f: &mut Fit, x: [f32; 2], count: usize, boat: [f32; 2]) {
    let b = f.half_b;
    f.decks(Decks {
        x,
        z: [-0.76 * b, 0.76 * b],
        first: 0,
        count: 3,
        step: [0.0, 1.0],
        nose: 7.0,
        balconies: false,
    });
    let hung = [x[0] + 0.12 * (x[1] - x[0]), x[0] + 0.8 * (x[1] - x[0])];
    f.boats(hung, count, [2.6, 0.89 * b], boat);
}

fn modern(f: &mut Fit) {
    let (l, b) = (f.half_l, 0.97 * f.half_b);
    promenade(f, [-0.9 * l, 0.62 * l], 8, [11.5, 4.0]);
    f.decks(Decks {
        x: [-0.88 * l, 0.6 * l],
        z: [-b, b],
        first: 3,
        count: 7,
        step: [1.6, 1.3],
        nose: 7.0,
        balconies: true,
    });
    f.decks(Decks {
        x: [-0.68 * l, 0.5 * l],
        z: [-0.86 * b, 0.86 * b],
        first: 10,
        count: 1,
        step: [0.0, 0.0],
        nose: 8.0,
        balconies: false,
    });
    let roof = 11.0 * STOREY_M;
    f.bridge(0.565 * l, 8.0, 1.12 * b);
    f.pool(0.08 * l, roof + 1.0, [16.0, 8.0]);
    f.pool(-0.16 * l, roof + 1.0, [10.0, 7.0]);
    f.helter_skelter([-0.31 * l, roof + 1.0, 0.0], 13.0);
    // The house the funnel stands on.
    let house = [-0.58 * l, -0.41 * l];
    f.slab(
        WHITE,
        house,
        [-0.6 * b, 0.6 * b],
        [roof, 12.0 * STOREY_M],
        3.0,
    );
}

fn giant(f: &mut Fit) {
    let (l, b) = (f.half_l, 1.12 * f.half_b);
    promenade(f, [-0.92 * l, 0.68 * l], 9, [14.0, 5.4]);
    // A block down each side, and one across the bows that joins them.
    for z in [[-b, -0.36 * b], [0.36 * b, b]] {
        f.decks(Decks {
            x: [-0.94 * l, 0.36 * l],
            z,
            first: 3,
            count: 10,
            step: [0.5, 0.0],
            nose: 0.0,
            balconies: true,
        });
    }
    f.decks(Decks {
        x: [0.34 * l, 0.68 * l],
        z: [-b, b],
        first: 3,
        count: 10,
        step: [0.0, 1.5],
        nose: 9.0,
        balconies: true,
    });
    // The park between them: a lawn, paths and trees, and a pool under a slide at the stern.
    let floor = 3.0 * STOREY_M;
    f.block(
        TEAK,
        [-0.29 * l, floor + 0.6, 0.0],
        [1.26 * l, 1.2, 0.72 * b],
    );
    for z in [-0.2, 0.2] {
        f.block(
            GREEN,
            [-0.12 * l, floor + 1.0, z * b],
            [0.8 * l, 1.0, 0.2 * b],
        );
    }
    for k in 0..14 {
        let x = (-0.5 + k as f32 * 0.058) * l;
        let foot = Vec3::new(x, f.deck + floor + 1.5, [-0.2, 0.2][k % 2] * b);
        let crown = foot + Vec3::Y * 2.0;
        f.body.spars(GREEN).spar(crown, crown + Vec3::Y * 4.5, 2.3);
        f.body.spars(TEAK).spar(foot, crown, 0.3);
    }
    f.pool(-0.82 * l, floor + 1.2, [16.0, 9.0]);
    f.helter_skelter([-0.68 * l, floor + 1.2, 0.0], 17.0);
    let roof = 13.0 * STOREY_M;
    f.bridge(0.62 * l, 9.0, 1.08 * b);
    for z in [-0.68, 0.68] {
        f.block(
            WHITE,
            [-0.34 * l, roof + 2.0, z * b * 0.82],
            [22.0, 3.0, 0.5 * b],
        );
        f.block(GLASS, [0.1 * l, roof + 1.2, z * b], [20.0, 0.6, 0.3 * b]);
    }
    f.slab(
        WHITE,
        [0.4 * l, 0.56 * l],
        [-0.6 * b, 0.6 * b],
        [roof, 14.0 * STOREY_M],
        5.0,
    );
}

fn expedition(f: &mut Fit) {
    let (l, b) = (f.half_l, 0.94 * f.half_b);
    f.decks(Decks {
        x: [-0.62 * l, 0.5 * l],
        z: [-b, b],
        first: 0,
        count: 3,
        step: [5.0, 1.6],
        nose: 5.0,
        balconies: false,
    });
    f.bridge(0.38 * l, 3.0, 1.02 * f.half_b);
    f.slab(
        WHITE,
        [-0.42 * l, 0.36 * l],
        [-0.7 * b, 0.7 * b],
        [3.0 * STOREY_M, 4.0 * STOREY_M],
        3.0,
    );
    f.boats(
        [-0.2 * l, 0.14 * l],
        2,
        [3.0 * STOREY_M + 1.0, 0.88 * b],
        [7.5, 2.4],
    );
    // Rubber boats stacked aft, and the crane that puts them in the water.
    for (k, z) in [-0.5, 0.0, 0.5].into_iter().enumerate() {
        f.block(
            DARK,
            [-0.78 * l, 0.7 + 0.35 * k as f32, z * b],
            [5.2, 1.4, 2.2],
        );
    }
    let foot = Vec3::new(-0.68 * l, f.deck, 0.0);
    let head = foot + Vec3::Y * 7.0;
    f.body.spars(GOLD).spar(foot, head, 0.45);
    f.body
        .spars(GOLD)
        .spar(head, head + Vec3::new(-10.0, 2.0, 0.0), 0.3);
}

fn sail(f: &mut Fit) {
    let (l, b) = (f.half_l, 0.86 * f.half_b);
    f.decks(Decks {
        x: [-0.66 * l, 0.44 * l],
        z: [-b, b],
        first: 0,
        count: 2,
        step: [6.0, 4.0],
        nose: 4.0,
        balconies: false,
    });
    f.bridge(0.34 * l, 2.0, 0.8 * b);
    f.boats(
        [-0.3 * l, 0.16 * l],
        3,
        [2.0 * STOREY_M + 1.0, 0.82 * b],
        [6.5, 2.2],
    );
    f.pool(-0.78 * l, 0.3, [6.0, 4.0]);
}
